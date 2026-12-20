# Записи 853001–854000

[По модулям](README.md) · [Предыдущий том](symbols-0853.md) · [Следующий том](symbols-0855.md)

<a id="sym-853001"></a>

## BezierInterp

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/DisplacementMapBlending.usf, строка 26 · function

```
float4 BezierInterp(float4 P0,float4 P1,float4 P2,float4 P3,float Alpha)
```

AST · строки 26–36

```
28 Объявляет — float4 P01 = lerp(P0, P1, Alpha);
29 Объявляет — float4 P12 = lerp(P1, P2, Alpha);
30 Объявляет — float4 P23 = lerp(P2, P3, Alpha);
31 Объявляет — float4 P012 = lerp(P01, P12, Alpha);
32 Объявляет — float4 P123 = lerp(P12, P23, Alpha);
33 Объявляет — float4 P0123 = lerp(P012, P123, Alpha);
35 Возвращает P0123
```

<a id="sym-853002"></a>

## EvalAtTwoPoints

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/DisplacementMapBlending.usf, строка 38 · function

```
float4 EvalAtTwoPoints(float EvalTime,float Time0,float Time1,float4 Value0,float4 Value1,float Tangent0,float Tangent1)
```

AST · строки 38–61

```
40 Если (Time0 == Time1)
42   Возвращает Value0
45 Объявляет — float OneThird = 1.0f / 3.0f;
47 Объявляет — float Diff = Time1 - Time0;
48 Объявляет — float Alpha = (EvalTime - Time0) / Diff;
50 Объявляет — float4 DeltaValue = Value1 - Value0;
51 Объявляет — float4 TangentScale = DeltaValue / Diff;
52 Объявляет — float4 ScaledTangent0 = Tangent0 * TangentScale;
53 Объявляет — float4 ScaledTangent1 = Tangent1 * TangentScale;
55 Объявляет — float4 P0 = Value0;
56 Объявляет — float4 P3 = Value1;
57 Объявляет — float4 P1 = P0 + (ScaledTangent0 * Diff * OneThird);
58 Объявляет — float4 P2 = P3 - (ScaledTangent1 * Diff * OneThird);
60 Возвращает BezierInterp(P0, P1, P2, P3, Alpha)
```

<a id="sym-853003"></a>

## CoonsPatchBlend

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/DisplacementMapBlending.usf, строка 63 · function

```
float4 CoonsPatchBlend(float X,float Y,float4 Values[4])
```

AST · строки 63–87

```
65 Объявляет — float Alpha = 0.0;
66 Если (PatchCorners[0].x != PatchCorners[1].x)
68   Записывает в Alpha значение (X - PatchCorners[0].x) / (PatchCorners[1].x - PatchCorners[0].x)
71 Объявляет — float Beta = 0.0;
72 Если (PatchCorners[0].y != PatchCorners[3].y)
74   Записывает в Beta значение (Y - PatchCorners[0].y) / (PatchCorners[3].y - PatchCorners[0].y)
77 Объявляет — float4 X0Curve = EvalAtTwoPoints(X, PatchCorners[0].x, PatchCorners[1].x, Values[0], Values[1], PatchCorners[0].z, PatchCorners[1].z);
78 Объявляет — float4 X1Curve = EvalAtTwoPoints(X, PatchCorners[3].x, PatchCorners[2].x, Values[3], Values[2], PatchCorners[3].z, PatchCorners[2].z);
79 Объявляет — float4 Y0Curve = EvalAtTwoPoints(Y, PatchCorners[0].y, PatchCorners[3].y, Values[0], Values[3], PatchCorners[0].w, PatchCorners[3].w);
80 Объявляет — float4 Y1Curve = EvalAtTwoPoints(Y, PatchCorners[1].y, PatchCorners[2].y, Values[1], Values[2], PatchCorners[1].w, PatchCorners[2].w);
82 Объявляет — float4 Lx = lerp(X0Curve, X1Curve, Beta);
83 Объявляет — float4 Ly = lerp(Y0Curve, Y1Curve, Alpha);
84 Объявляет — float4 B = lerp(lerp(Values[0], Values[1], Alpha), lerp(Values[3], Values[2], Alpha), Beta);
86 Возвращает Lx + Ly - B
```

<a id="sym-853004"></a>

## ToOverscannedSpace

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/FillSTDisplacementMap.usf, строка 18 · function

```
float2 ToOverscannedSpace(float2 UV)
```

AST · строки 18–21

```
20 Возвращает (UV - float2(0.5, 0.5)) / Overscan + float2(0.5, 0.5)
```

<a id="sym-853005"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/RecenterSTDisplacementMaps.usf, строка 6 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-853006"></a>

## ShouldCrop

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/RecenterSTDisplacementMaps.usf, строка 13 · function

```
bool ShouldCrop(float2 UV)
```

AST · строки 13–18

```
16 Объявляет — float2 OverscannedInvSize = Overscan * STMapInvSize;
17 Возвращает UV.x + 2 * OverscannedInvSize.x < 0.0 || UV.x - 2 * OverscannedInvSize.x > 1.0 || UV.y + 2 * OverscannedInvSize.y < 0.0 || UV.y - 2 * OverscannedInvSize.y > 1.0
```

<a id="sym-853007"></a>

## SphericalDistort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/SphericalDistortion.usf, строка 25 · function

```
float2 SphericalDistort(float2 InputUV)
```

AST · строки 25–58

```
29 Объявляет — float x_prime = (InputUV.x - 0.5) / FocalLength.x;
30 Объявляет — float y_prime = (InputUV.y - 0.5) / FocalLength.y;
32 Объявляет — float x_prime2 = x_prime * x_prime;
33 Объявляет — float y_prime2 = y_prime * y_prime;
35 Объявляет — float r2 = x_prime2 + y_prime2;
36 Объявляет — float r4 = r2 * r2;
37 Объявляет — float r6 = r2 * r2 * r2;
40 Объявляет — float dr = 1 + K1 * r2 + K2 * r4 + K3 * r6;
43 Объявляет — float dtx = 2 * P1 * x_prime * y_prime + P2 * (r2 + 2 * x_prime2);
44 Объявляет — float dty = P1 * (r2 + 2 * y_prime2) + 2 * P2 * x_prime * y_prime;
47 Объявляет — float x_double_prime = (x_prime * dr) + dtx;
48 Объявляет — float y_double_prime = (y_prime * dr) + dty;
50 Объявляет — float x_undistort = (FocalLength.x * x_double_prime) + ImageCenter.x;
51 Объявляет — float y_undistort = (FocalLength.y * y_double_prime) + ImageCenter.y;
53 Объявляет — float2 result;
54 Записывает в result.x значение x_undistort
55 Записывает в result.y значение y_undistort
57 Возвращает result
```

<a id="sym-853008"></a>

## Distort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/SphericalDistortion.usf, строка 60 · function

```
float2 Distort(float2 InputUV)
```

Возвращает результат SphericalDistort с аргументами InputUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает SphericalDistort(InputUV)
```

<a id="sym-853009"></a>

## IsDistortionWellOriented

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/SphericalDistortion.usf, строка 65 · function

```
bool IsDistortionWellOriented(float2 InputUV,float2 DistortedUV,float2 UVOffset)
```

AST · строки 65–76

```
67 Объявляет — float2 DistortedXOffset = Distort(InputUV + UVOffset * int2(1, 0));
68 Объявляет — float2 DistortedYOffset = Distort(InputUV + UVOffset * int2(0, 1));
70 Объявляет — float2 XOffset = DistortedXOffset - DistortedUV;
71 Объявляет — float2 YOffset = DistortedYOffset - DistortedUV;
73 Объявляет — bool bIsFrontFacing = (XOffset.x * YOffset.y - XOffset.y * YOffset.x) >= 0;
74 Объявляет — bool bIsRightSideUp = (XOffset.x * UVOffset.x) >= 0 && (YOffset.y * UVOffset.y) >= 0;
75 Возвращает bIsFrontFacing && bIsRightSideUp
```

<a id="sym-853010"></a>

## TryDistort

Plugins/VirtualProduction/CameraCalibrationCore/Shaders/Private/SphericalDistortion.usf, строка 78 · function

```
float2 TryDistort(float2 InputUV)
```

AST · строки 78–87

```
80 Объявляет — float2 DistortedPosition = Distort(InputUV);
81 Объявляет — float2 UVOffset = 0.5 * ThreadIdToUV;
82 Объявляет — bool bIsOrientedWell = IsDistortionWellOriented(InputUV, DistortedPosition, UVOffset) && IsDistortionWellOriented(InputUV, DistortedPosition, -UVOffset);
86 Возвращает lerp(InputUV, DistortedPosition, bIsOrientedWell)
```

<a id="sym-853011"></a>

## FAnamorphicDistortionCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 37 · prototype

```
FAnamorphicDistortionCS::DECLARE_GLOBAL_SHADER(FAnamorphicDistortionCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853012"></a>

## FAnamorphicDistortionCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 38 · prototype

```
FAnamorphicDistortionCS::SHADER_USE_PARAMETER_STRUCT(FAnamorphicDistortionCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853013"></a>

## FAnamorphicDistortionCS::SHADER_PARAMETER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 41 · function

```
FParameters, FAnamorphicDistortionCS::SHADER_PARAMETER(FVector2f,ThreadIdToUV)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 41–51

```
50 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-853014"></a>

## FAnamorphicDistortionCS::ShouldCompilePermutation

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 53 · function

```
bool FAnamorphicDistortionCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 53–56

```
55 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-853015"></a>

## UAnamorphicLensDistortionModelHandler::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 61 · function

```
void UAnamorphicLensDistortionModelHandler::InitializeHandler()
```

AST · строки 61–64

```
63 Записывает в LensModelClass значение UAnamorphicLensModel::StaticClass()
```

<a id="sym-853016"></a>

## UAnamorphicLensDistortionModelHandler::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 66 · function

```
FVector2D UAnamorphicLensDistortionModelHandler::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

AST · строки 66–122

```
69 Объявляет — const FVector2D FilmbackSize = FVector2D(CameraFilmback.SensorWidth * AnamorphicParameters.PixelAspect, CameraFilmback.SensorHeight);
72 Если (FMath::IsNearlyZero(FilmbackSize.X) || FMath::IsNearlyZero(FilmbackSize.Y) || FMath::IsNearlyZero(AnamorphicParameters.PixelAspect))
74   Возвращает InScreenUV
78 Объявляет — const double FilmbackRadius = (0.5) * sqrt(FilmbackSize.X * FilmbackSize.X + FilmbackSize.Y * FilmbackSize.Y);
80 Объявляет — const double MountAngleRadians = FMath::DegreesToRadians(AnamorphicParameters.LensRotation);
81 Объявляет — const double CosMountAngle = FMath::Cos(MountAngleRadians);
82 Объявляет — const double SinMountAngle = FMath::Sin(MountAngleRadians);
85 Объявляет — FVector2D DNCoordinates = (InScreenUV - 0.5f) * (FilmbackSize / FilmbackRadius);
88 Объявляет — FVector2D DNRotatedCoordinates;
89 Записывает в DNRotatedCoordinates.X значение (DNCoordinates.X * CosMountAngle) + (DNCoordinates.Y * SinMountAngle)
90 Записывает в DNRotatedCoordinates.Y значение (DNCoordinates.Y * CosMountAngle) - (DNCoordinates.X * SinMountAngle)
93 Записывает в DNRotatedCoordinates.X значение DNRotatedCoordinates.X / AnamorphicParameters.PixelAspect
95 Объявляет — FVector2D DNCoordinatesDistorted = DNRotatedCoordinates;
98 Объявляет — constexpr uint32 NumIterations = 10;
99 Цикл — for(int i = 0; i < NumIterations; i++)
101   Объявляет — const double DNRadiusSq = (DNCoordinatesDistorted.X * DNCoordinatesDistorted.X) + (DNCoordinatesDistorted.Y * DNCoordinatesDistorted.Y);
102   Объявляет — const double DNRadius4th = DNRadiusSq * DNRadiusSq;
103   Объявляет — const double Phi = FMath::Atan2(DNCoordinatesDistorted.Y, DNCoordinatesDistorted.X);
105   Объявляет — const double DistX = (1 + (AnamorphicParameters.CX02 * DNRadiusSq) + (AnamorphicParameters.CX04 * DNRadius4th) + (AnamorphicParameters.CX22 * DNRadiusSq * FMath::Cos(2 * Phi)) + (AnamorphicParameters.CX24 * DNRadius4th * FMath::Cos(2 * Phi)) + (AnamorphicParameters.CX44 * DNRadius4th * FMath::Cos(4 * Phi)));
106   Объявляет — const double DistY = (1 + (AnamorphicParameters.CY02 * DNRadiusSq) + (AnamorphicParameters.CY04 * DNRadius4th) + (AnamorphicParameters.CY22 * DNRadiusSq * FMath::Cos(2 * Phi)) + (AnamorphicParameters.CY24 * DNRadius4th * FMath::Cos(2 * Phi)) + (AnamorphicParameters.CY44 * DNRadius4th * FMath::Cos(4 * Phi)));
108   Записывает в DNCoordinatesDistorted.X значение (DNRotatedCoordinates.X / DistX) / AnamorphicParameters.SqueezeX
109   Записывает в DNCoordinatesDistorted.Y значение (DNRotatedCoordinates.Y / DistY) / AnamorphicParameters.SqueezeY
113 Записывает в DNCoordinates.X значение (DNCoordinatesDistorted.X * CosMountAngle) - (DNCoordinatesDistorted.Y * SinMountAngle)
114 Записывает в DNCoordinates.Y значение (DNCoordinatesDistorted.Y * CosMountAngle) + (DNCoordinatesDistorted.X * SinMountAngle)
117 Записывает в DNCoordinates.X значение DNCoordinates.X * AnamorphicParameters.PixelAspect
120 Объявляет — const FVector2D DistortedUV = ((DNCoordinates * FilmbackRadius) / FilmbackSize) + 0.5f;
121 Возвращает DistortedUV
```

<a id="sym-853017"></a>

## UAnamorphicLensDistortionModelHandler::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 124 · function

```
FVector2D UAnamorphicLensDistortionModelHandler::ComputeUndistortedUV(const FVector2D & InScreenUV) const
```

AST · строки 124–175

```
129 Объявляет — const FVector2D FilmbackSize = FVector2D(CameraFilmback.SensorWidth * AnamorphicParameters.PixelAspect, CameraFilmback.SensorHeight);
132 Если (FMath::IsNearlyZero(FilmbackSize.X) || FMath::IsNearlyZero(FilmbackSize.Y) || FMath::IsNearlyZero(AnamorphicParameters.PixelAspect))
134   Возвращает InScreenUV
137 Объявляет — const double FilmbackRadius = 0.5f * FMath::Sqrt((FilmbackSize.X * FilmbackSize.X) + (FilmbackSize.Y * FilmbackSize.Y));
139 Объявляет — const double MountAngleRadians = FMath::DegreesToRadians(AnamorphicParameters.LensRotation);
140 Объявляет — const double CosMountAngle = FMath::Cos(MountAngleRadians);
141 Объявляет — const double SinMountAngle = FMath::Sin(MountAngleRadians);
144 Объявляет — FVector2D DNCoordinates = (InScreenUV - 0.5f) * (FilmbackSize / FilmbackRadius);
147 Записывает в DNCoordinates.X значение DNCoordinates.X / AnamorphicParameters.PixelAspect
150 Объявляет — FVector2D DNRotatedCoordinates;
151 Записывает в DNRotatedCoordinates.X значение (DNCoordinates.X * CosMountAngle) + (DNCoordinates.Y * SinMountAngle)
152 Записывает в DNRotatedCoordinates.Y значение (DNCoordinates.Y * CosMountAngle) - (DNCoordinates.X * SinMountAngle)
155 Объявляет — const double DNRadiusSq = (DNRotatedCoordinates.X * DNRotatedCoordinates.X) + (DNRotatedCoordinates.Y * DNRotatedCoordinates.Y);
156 Объявляет — const double DNRadius4th = DNRadiusSq * DNRadiusSq;
157 Объявляет — const double Phi = FMath::Atan2(DNRotatedCoordinates.Y, DNRotatedCoordinates.X);
159 Объявляет — FVector2D DNCoordinatesDistorted;
160 Записывает в DNCoordinatesDistorted.X значение DNRotatedCoordinates.X * (1 + (AnamorphicParameters.CX02 * DNRadiusSq) + (AnamorphicParameters.CX04 * DNRadius4th) + (AnamorphicParameters.CX22 * DNRadiusSq * FMath::Cos(2 * Phi)) + (AnamorphicParameters.CX24 * DNRadius4th * FMath::Cos(2 * Phi)) + (AnamorphicParameters.CX44 * DNRadius4th * FMath::Cos(4 * Phi)))
161 Записывает в DNCoordinatesDistorted.Y значение DNRotatedCoordinates.Y * (1 + (AnamorphicParameters.CY02 * DNRadiusSq) + (AnamorphicParameters.CY04 * DNRadius4th) + (AnamorphicParameters.CY22 * DNRadiusSq * FMath::Cos(2 * Phi)) + (AnamorphicParameters.CY24 * DNRadius4th * FMath::Cos(2 * Phi)) + (AnamorphicParameters.CY44 * DNRadius4th * FMath::Cos(4 * Phi)))
164 Записывает в DNCoordinatesDistorted.X значение DNCoordinatesDistorted.X * AnamorphicParameters.PixelAspect * AnamorphicParameters.SqueezeX
165 Записывает в DNCoordinatesDistorted.Y значение DNCoordinatesDistorted.Y * AnamorphicParameters.SqueezeY
168 Записывает в DNCoordinates.X значение (DNCoordinatesDistorted.X * CosMountAngle) - (DNCoordinatesDistorted.Y * SinMountAngle)
169 Записывает в DNCoordinates.Y значение (DNCoordinatesDistorted.Y * CosMountAngle) + (DNCoordinatesDistorted.X * SinMountAngle)
172 Объявляет — const FVector2D DistortedUV = ((DNCoordinates * FilmbackRadius) / FilmbackSize) + 0.5f;
174 Возвращает DistortedUV
```

<a id="sym-853018"></a>

## UAnamorphicLensDistortionModelHandler::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 177 · function

```
void UAnamorphicLensDistortionModelHandler::InitDistortionMaterials()
```

AST · строки 177–201

```
179 Если (DistortionPostProcessMID == nullptr)
181   Объявляет — UMaterialInterface* DistortionMaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultDistortionMaterial(this->StaticClass());
182   Записывает в DistortionPostProcessMID значение UMaterialInstanceDynamic::Create(DistortionMaterialParent, this)
185 Если (UndistortionDisplacementMapMID == nullptr)
187   Объявляет — UMaterialInterface* MaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultUndistortionDisplacementMaterial(this->StaticClass());
188   Записывает в UndistortionDisplacementMapMID значение UMaterialInstanceDynamic::Create(MaterialParent, this)
191 Если (DistortionDisplacementMapMID == nullptr)
193   Объявляет — UMaterialInterface* MaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultDistortionDisplacementMaterial(this->StaticClass());
194   Записывает в DistortionDisplacementMapMID значение UMaterialInstanceDynamic::Create(MaterialParent, this)
197 Вызывает DistortionPostProcessMID->SetTextureParameterValue("UndistortionDisplacementMap", UndistortionDisplacementMapRT)
198 Вызывает DistortionPostProcessMID->SetTextureParameterValue("DistortionDisplacementMap", DistortionDisplacementMapRT)
200 Вызывает SetDistortionState(CurrentState)
```

<a id="sym-853019"></a>

## UAnamorphicLensDistortionModelHandler::UpdateMaterialParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 203 · function

```
void UAnamorphicLensDistortionModelHandler::UpdateMaterialParameters()
```

AST · строки 203–233

```
206 Объявляет — const auto SetDistortionMaterialParameters = [this](UMaterialInstanceDynamic* const MID) { MID->SetScalarParameterValue("pixel_aspect", AnamorphicParameters.PixelAspect); MID->SetScalarParameterValue("w_fb", CameraFilmback.SensorWidth * AnamorphicParameters.PixelAspect); MID->SetScalarParameterValue("h_fb", CameraFilmback.SensorHeight); MID->SetScalarParameterValue("cx02", AnamorphicParameters.CX02); MID->SetScalarParameterValue("cx04", AnamorphicParameters.CX04); MID->SetScalarParameterValue("cx22", AnamorphicParameters.CX22); MID->SetScalarParameterValue("cx24", AnamorphicParameters.CX24); MID->SetScalarParameterValue("cx44", AnamorphicParameters.CX44); MID->SetScalarParameterValue("cy02", AnamorphicParameters.CY02); MID->SetScalarParameterValue("cy04", AnamorphicParameters.CY04); MID->SetScalarParameterValue("cy22", AnamorphicParameters.CY22); MID->SetScalarParameterValue("cy24", AnamorphicParameters.CY24); MID->SetScalarParameterValue("cy44", AnamorphicParameters.CY44); MID->SetScalarParameterValue("sx", AnamorphicParameters.SqueezeX); MID->SetScalarParameterValue("sy", AnamorphicParameters.SqueezeY); MID->SetScalarParameterValue("phi_mnt", AnamorphicParameters.LensRotation); };
231 Вызывает SetDistortionMaterialParameters(UndistortionDisplacementMapMID)
232 Вызывает SetDistortionMaterialParameters(DistortionDisplacementMapMID)
```

<a id="sym-853020"></a>

## UAnamorphicLensDistortionModelHandler::UpdateMaterialParameters::__anon131cb2120102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 207 · function

```
UAnamorphicLensDistortionModelHandler::UpdateMaterialParameters::__anon131cb2120102(UMaterialInstanceDynamic* const MID)
```

Лямбда AST · строки 207–229

```
206 Захват лямбды — [this]
208 Вызывает MID->SetScalarParameterValue("pixel_aspect", AnamorphicParameters.PixelAspect)
210 Вызывает MID->SetScalarParameterValue("w_fb", CameraFilmback.SensorWidth * AnamorphicParameters.PixelAspect)
211 Вызывает MID->SetScalarParameterValue("h_fb", CameraFilmback.SensorHeight)
213 Вызывает MID->SetScalarParameterValue("cx02", AnamorphicParameters.CX02)
214 Вызывает MID->SetScalarParameterValue("cx04", AnamorphicParameters.CX04)
215 Вызывает MID->SetScalarParameterValue("cx22", AnamorphicParameters.CX22)
216 Вызывает MID->SetScalarParameterValue("cx24", AnamorphicParameters.CX24)
217 Вызывает MID->SetScalarParameterValue("cx44", AnamorphicParameters.CX44)
219 Вызывает MID->SetScalarParameterValue("cy02", AnamorphicParameters.CY02)
220 Вызывает MID->SetScalarParameterValue("cy04", AnamorphicParameters.CY04)
221 Вызывает MID->SetScalarParameterValue("cy22", AnamorphicParameters.CY22)
222 Вызывает MID->SetScalarParameterValue("cy24", AnamorphicParameters.CY24)
223 Вызывает MID->SetScalarParameterValue("cy44", AnamorphicParameters.CY44)
225 Вызывает MID->SetScalarParameterValue("sx", AnamorphicParameters.SqueezeX)
226 Вызывает MID->SetScalarParameterValue("sy", AnamorphicParameters.SqueezeY)
228 Вызывает MID->SetScalarParameterValue("phi_mnt", AnamorphicParameters.LensRotation)
```

<a id="sym-853021"></a>

## UAnamorphicLensDistortionModelHandler::InterpretDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 235 · function

```
void UAnamorphicLensDistortionModelHandler::InterpretDistortionParameters()
```

AST · строки 235–238

```
237 Вызывает LensModelClass->GetDefaultObject<ULensModel>()->FromArray<FAnamorphicDistortionParameters>(CurrentState.DistortionInfo.Parameters, AnamorphicParameters)
```

<a id="sym-853022"></a>

## UAnamorphicLensDistortionModelHandler::GetDistortionShaderPath

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 240 · function

```
FString UAnamorphicLensDistortionModelHandler::GetDistortionShaderPath() const
```

Возвращает результат TEXT с аргументами "/Plugin/CameraCalibrationCore/Private/AnamorphicDistortion.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает TEXT("/Plugin/CameraCalibrationCore/Private/AnamorphicDistortion.usf")
```

<a id="sym-853023"></a>

## UAnamorphicLensDistortionModelHandler::ExecuteDistortionShader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/AnamorphicLensDistortionModelHandler.cpp, строка 246 · function

```
void UAnamorphicLensDistortionModelHandler::ExecuteDistortionShader(FRDGBuilder & GraphBuilder,const FLensDistortionState & InCurrentState,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMap) const
```

AST · строки 246–317

```
248 Объявляет — FIntPoint DistortionMapResolution = OutDistortionMap->Desc.Extent;
251 Если (DistortionMapResolution.X <= 0 || DistortionMapResolution.Y <= 0)
253   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "AnamorphicLensDistortionModelHandler: Skipping distortion shader execution due to invalid distortion map dimensions (%dx%d)", DistortionMapResolution.X, DistortionMapResolution.Y)
256   Завершает вызов без значения
259 Объявляет — FAnamorphicDistortionCS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FAnamorphicDistortionCS::FParameters>();
261 Записывает в ShaderParams->OutDistortionMap значение GraphBuilder.CreateUAV(OutDistortionMap)
262 Записывает в ShaderParams->ThreadIdToUV значение FVector2f(1.0f) / FVector2f(DistortionMapResolution)
263 Записывает в ShaderParams->InverseOverscan значение InverseOverscan
264 Записывает в ShaderParams->CameraOverscan значение CameraOverscan
268 Если (InCurrentState.DistortionInfo.Parameters.Num() == 14)
270   Объявляет — const float PixelAspect = InCurrentState.DistortionInfo.Parameters[0];
271   Записывает в ShaderParams->AnamorphicDistortionParams.FilmbackSize значение FVector2f(SensorSize.X * PixelAspect, SensorSize.Y)
272   Записывает в ShaderParams->AnamorphicDistortionParams.PixelAspect значение PixelAspect
273   Записывает в ShaderParams->AnamorphicDistortionParams.CX02 значение InCurrentState.DistortionInfo.Parameters[1]
274   Записывает в ShaderParams->AnamorphicDistortionParams.CX04 значение InCurrentState.DistortionInfo.Parameters[2]
275   Записывает в ShaderParams->AnamorphicDistortionParams.CX22 значение InCurrentState.DistortionInfo.Parameters[3]
276   Записывает в ShaderParams->AnamorphicDistortionParams.CX24 значение InCurrentState.DistortionInfo.Parameters[4]
277   Записывает в ShaderParams->AnamorphicDistortionParams.CX44 значение InCurrentState.DistortionInfo.Parameters[5]
278   Записывает в ShaderParams->AnamorphicDistortionParams.CY02 значение InCurrentState.DistortionInfo.Parameters[6]
279   Записывает в ShaderParams->AnamorphicDistortionParams.CY04 значение InCurrentState.DistortionInfo.Parameters[7]
280   Записывает в ShaderParams->AnamorphicDistortionParams.CY22 значение InCurrentState.DistortionInfo.Parameters[8]
281   Записывает в ShaderParams->AnamorphicDistortionParams.CY24 значение InCurrentState.DistortionInfo.Parameters[9]
282   Записывает в ShaderParams->AnamorphicDistortionParams.CY44 значение InCurrentState.DistortionInfo.Parameters[10]
283   Записывает в ShaderParams->AnamorphicDistortionParams.Squeeze значение FVector2f(InCurrentState.DistortionInfo.Parameters[11], InCurrentState.DistortionInfo.Parameters[12])
284   Записывает в ShaderParams->AnamorphicDistortionParams.LensRotation значение InCurrentState.DistortionInfo.Parameters[13]
286 Иначе
288   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "AnamorphicLensDistortionModelHandler: Invalid parameter count (%d), expected exactly 14. Using default values.", InCurrentState.DistortionInfo.Parameters.Num() )
293   Записывает в ShaderParams->AnamorphicDistortionParams.FilmbackSize значение FVector2f(SensorSize.X, SensorSize.Y)
294   Записывает в ShaderParams->AnamorphicDistortionParams.PixelAspect значение 1.0f
295   Записывает в ShaderParams->AnamorphicDistortionParams.CX02 значение 0.0f
296   Записывает в ShaderParams->AnamorphicDistortionParams.CX04 значение 0.0f
297   Записывает в ShaderParams->AnamorphicDistortionParams.CX22 значение 0.0f
298   Записывает в ShaderParams->AnamorphicDistortionParams.CX24 значение 0.0f
299   Записывает в ShaderParams->AnamorphicDistortionParams.CX44 значение 0.0f
300   Записывает в ShaderParams->AnamorphicDistortionParams.CY02 значение 0.0f
301   Записывает в ShaderParams->AnamorphicDistortionParams.CY04 значение 0.0f
302   Записывает в ShaderParams->AnamorphicDistortionParams.CY22 значение 0.0f
303   Записывает в ShaderParams->AnamorphicDistortionParams.CY24 значение 0.0f
304   Записывает в ShaderParams->AnamorphicDistortionParams.CY44 значение 0.0f
305   Записывает в ShaderParams->AnamorphicDistortionParams.Squeeze значение FVector2f(1.0f, 1.0f)
306   Записывает в ShaderParams->AnamorphicDistortionParams.LensRotation значение 0.0f
310 Объявляет — TShaderMapRef<FAnamorphicDistortionCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
311 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("AnamorphicDistortionDisplacementMap"), ComputeShader, ShaderParams, FIntVector(FMath::DivideAndRoundUp(DistortionMapResolution.X, 8), FMath::DivideAndRoundUp(DistortionMapResolution.Y, 8), 1))
```

<a id="sym-853024"></a>

## UBrownConradyDULensDistortionModelHandler::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyDULensDistortionModelHandler.cpp, строка 11 · function

```
void UBrownConradyDULensDistortionModelHandler::InitializeHandler()
```

AST · строки 11–15

```
14 Записывает в LensModelClass значение UBrownConradyDULensModel::StaticClass()
```

<a id="sym-853025"></a>

## UBrownConradyDULensDistortionModelHandler::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyDULensDistortionModelHandler.cpp, строка 17 · function

```
FVector2D UBrownConradyDULensDistortionModelHandler::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

Возвращает результат Super::ComputeUndistortedUV с аргументами InScreenUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–22

```
21 Возвращает Super::ComputeUndistortedUV(InScreenUV)
```

<a id="sym-853026"></a>

## UBrownConradyDULensDistortionModelHandler::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyDULensDistortionModelHandler.cpp, строка 24 · function

```
FVector2D UBrownConradyDULensDistortionModelHandler::ComputeUndistortedUV(const FVector2D & InScreenUV) const
```

Возвращает результат Super::ComputeDistortedUV с аргументами InScreenUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–29

```
28 Возвращает Super::ComputeDistortedUV(InScreenUV)
```

<a id="sym-853027"></a>

## UBrownConradyDULensDistortionModelHandler::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyDULensDistortionModelHandler.cpp, строка 31 · function

```
void UBrownConradyDULensDistortionModelHandler::InitDistortionMaterials()
```

AST · строки 31–56

```
34 Если (DistortionPostProcessMID == nullptr)
36   Объявляет — UMaterialInterface* DistortionMaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultDistortionMaterial(UBrownConradyDULensDistortionModelHandler::StaticClass());
37   Записывает в DistortionPostProcessMID значение UMaterialInstanceDynamic::Create(DistortionMaterialParent, this)
40 Если (UndistortionDisplacementMapMID == nullptr)
42   Объявляет — UMaterialInterface* MaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultUndistortionDisplacementMaterial(UBrownConradyDULensDistortionModelHandler::StaticClass());
43   Записывает в UndistortionDisplacementMapMID значение UMaterialInstanceDynamic::Create(MaterialParent, this)
46 Если (DistortionDisplacementMapMID == nullptr)
48   Объявляет — UMaterialInterface* MaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultDistortionDisplacementMaterial(UBrownConradyDULensDistortionModelHandler::StaticClass());
49   Записывает в DistortionDisplacementMapMID значение UMaterialInstanceDynamic::Create(MaterialParent, this)
52 Вызывает DistortionPostProcessMID->SetTextureParameterValue("UndistortionDisplacementMap", UndistortionDisplacementMapRT)
53 Вызывает DistortionPostProcessMID->SetTextureParameterValue("DistortionDisplacementMap", DistortionDisplacementMapRT)
55 Вызывает SetDistortionState(CurrentState)
```

<a id="sym-853028"></a>

## FBrownConradyUDDistortionCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 34 · prototype

```
FBrownConradyUDDistortionCS::DECLARE_GLOBAL_SHADER(FBrownConradyUDDistortionCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853029"></a>

## FBrownConradyUDDistortionCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 35 · prototype

```
FBrownConradyUDDistortionCS::SHADER_USE_PARAMETER_STRUCT(FBrownConradyUDDistortionCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853030"></a>

## FBrownConradyUDDistortionCS::SHADER_PARAMETER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 38 · function

```
FParameters, FBrownConradyUDDistortionCS::SHADER_PARAMETER(FVector2f,ThreadIdToUV)
```

Границы Ctags · строки 38–49

```
48 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-853031"></a>

## UBrownConradyUDLensDistortionModelHandler::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 54 · function

```
void UBrownConradyUDLensDistortionModelHandler::InitializeHandler()
```

AST · строки 54–57

```
56 Записывает в LensModelClass значение UBrownConradyUDLensModel::StaticClass()
```

<a id="sym-853032"></a>

## UBrownConradyUDLensDistortionModelHandler::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 59 · function

```
FVector2D UBrownConradyUDLensDistortionModelHandler::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

AST · строки 59–96

```
61 Объявляет — const FVector2D FxFy = CurrentState.FocalLengthInfo.FxFy;
62 Объявляет — const FVector2D CxCy = CurrentState.ImageCenter.PrincipalPoint;
64 Если (FMath::IsNearlyZero(FxFy.X) || FMath::IsNearlyZero(FxFy.Y))
66   Возвращает InScreenUV
70 Объявляет — FVector2D X = (InScreenUV - FVector2D(0.5f, 0.5f)) / FxFy;
72 Объявляет — const float R2 = X.X * X.X + X.Y * X.Y;
73 Объявляет — const float R4 = R2 * R2;
74 Объявляет — const float R6 = R4 * R2;
76 Объявляет — const float RadialNumerator = 1.0f + BrownConradyUDParameters.K1 * R2 + BrownConradyUDParameters.K2 * R4 + BrownConradyUDParameters.K3 * R6;
81 Объявляет — const float RadialDenominator = 1.0f + BrownConradyUDParameters.K4 * R2 + BrownConradyUDParameters.K5 * R4 + BrownConradyUDParameters.K6 * R6;
86 Объявляет — const float Radial = FMath::IsNearlyZero(RadialDenominator, KINDA_SMALL_NUMBER) ? RadialNumerator : (RadialNumerator / RadialDenominator);
88 Объявляет — const FVector2D Tangential( BrownConradyUDParameters.P2 * (R2 + 2.0f * X.X * X.X) + 2.0f * BrownConradyUDParameters.P1 * X.X * X.Y, BrownConradyUDParameters.P1 * (R2 + 2.0f * X.Y * X.Y) + 2.0f * BrownConradyUDParameters.P2 * X.X * X.Y );
93 Записывает в X значение X * Radial + Tangential
95 Возвращает X * FxFy + CxCy
```

<a id="sym-853033"></a>

## UBrownConradyUDLensDistortionModelHandler::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 98 · function

```
FVector2D UBrownConradyUDLensDistortionModelHandler::ComputeUndistortedUV(const FVector2D & DistortedUV) const
```

AST · строки 98–144

```
100 Объявляет — const FVector2D FxFy = CurrentState.FocalLengthInfo.FxFy;
101 Объявляет — const FVector2D CxCy = CurrentState.ImageCenter.PrincipalPoint;
103 Если (FMath::IsNearlyZero(FxFy.X) || FMath::IsNearlyZero(FxFy.Y))
105   Возвращает DistortedUV
108 Объявляет — const FVector2D Pd = (DistortedUV - CxCy) / FxFy;
110 Объявляет — FVector2D P = Pd;
112 Объявляет — constexpr int32 MaxIters = 10;
114 Цикл — for (int32 It = 0; It < MaxIters; ++It)
116   Объявляет — const float R2 = P.X * P.X + P.Y * P.Y;
117   Объявляет — const float R4 = R2 * R2;
118   Объявляет — const float R6 = R4 * R2;
120   Объявляет — const float RadialNumerator = 1.0f + BrownConradyUDParameters.K1 * R2 + BrownConradyUDParameters.K2 * R4 + BrownConradyUDParameters.K3 * R6;
125   Объявляет — const float RadialDenominator = 1.0f + BrownConradyUDParameters.K4 * R2 + BrownConradyUDParameters.K5 * R4 + BrownConradyUDParameters.K6 * R6;
130   Объявляет — const float Radial = FMath::IsNearlyZero(RadialDenominator, KINDA_SMALL_NUMBER) ? RadialNumerator : (RadialNumerator / RadialDenominator);
132   Объявляет — const FVector2D Tangential( BrownConradyUDParameters.P2 * (R2 + 2.0f * P.X * P.X) + 2.0f * BrownConradyUDParameters.P1 * P.X * P.Y, BrownConradyUDParameters.P1 * (R2 + 2.0f * P.Y * P.Y) + 2.0f * BrownConradyUDParameters.P2 * P.X * P.Y );
137   Объявляет — const float InvRadial = FMath::IsNearlyZero(Radial, KINDA_SMALL_NUMBER) ? 1.0f : (1.0f / Radial);
139   Записывает в P значение (Pd - Tangential) * InvRadial
143 Возвращает P * FxFy + FVector2D(0.5f, 0.5f)
```

<a id="sym-853034"></a>

## UBrownConradyUDLensDistortionModelHandler::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 146 · function

```
void UBrownConradyUDLensDistortionModelHandler::InitDistortionMaterials()
```

AST · строки 146–170

```
148 Если (DistortionPostProcessMID == nullptr)
150   Объявляет — UMaterialInterface* DistortionMaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultDistortionMaterial(this->StaticClass());
151   Записывает в DistortionPostProcessMID значение UMaterialInstanceDynamic::Create(DistortionMaterialParent, this)
154 Если (UndistortionDisplacementMapMID == nullptr)
156   Объявляет — UMaterialInterface* MaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultUndistortionDisplacementMaterial(this->StaticClass());
157   Записывает в UndistortionDisplacementMapMID значение UMaterialInstanceDynamic::Create(MaterialParent, this)
160 Если (DistortionDisplacementMapMID == nullptr)
162   Объявляет — UMaterialInterface* MaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultDistortionDisplacementMaterial(this->StaticClass());
163   Записывает в DistortionDisplacementMapMID значение UMaterialInstanceDynamic::Create(MaterialParent, this)
166 Вызывает DistortionPostProcessMID->SetTextureParameterValue("UndistortionDisplacementMap", UndistortionDisplacementMapRT)
167 Вызывает DistortionPostProcessMID->SetTextureParameterValue("DistortionDisplacementMap", DistortionDisplacementMapRT)
169 Вызывает SetDistortionState(CurrentState)
```

<a id="sym-853035"></a>

## UBrownConradyUDLensDistortionModelHandler::UpdateMaterialParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 172 · function

```
void UBrownConradyUDLensDistortionModelHandler::UpdateMaterialParameters()
```

AST · строки 172–195

```
175 Объявляет — const auto SetDistortionMaterialParameters = [this](UMaterialInstanceDynamic* const MID) { MID->SetScalarParameterValue("k1", BrownConradyUDParameters.K1); MID->SetScalarParameterValue("k2", BrownConradyUDParameters.K2); MID->SetScalarParameterValue("k3", BrownConradyUDParameters.K3); MID->SetScalarParameterValue("k4", BrownConradyUDParameters.K4); MID->SetScalarParameterValue("k5", BrownConradyUDParameters.K5); MID->SetScalarParameterValue("k6", BrownConradyUDParameters.K6); MID->SetScalarParameterValue("p1", BrownConradyUDParameters.P1); MID->SetScalarParameterValue("p2", BrownConradyUDParameters.P2); MID->SetScalarParameterValue("cx", CurrentState.ImageCenter.PrincipalPoint.X); MID->SetScalarParameterValue("cy", CurrentState.ImageCenter.PrincipalPoint.Y); MID->SetScalarParameterValue("fx", CurrentState.FocalLengthInfo.FxFy.X); MID->SetScalarParameterValue("fy", CurrentState.FocalLengthInfo.FxFy.Y); };
193 Вызывает SetDistortionMaterialParameters(UndistortionDisplacementMapMID)
194 Вызывает SetDistortionMaterialParameters(DistortionDisplacementMapMID)
```

<a id="sym-853036"></a>

## UBrownConradyUDLensDistortionModelHandler::UpdateMaterialParameters::__anonee23b6210102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 176 · function

```
UBrownConradyUDLensDistortionModelHandler::UpdateMaterialParameters::__anonee23b6210102(UMaterialInstanceDynamic* const MID)
```

Лямбда AST · строки 176–191

```
175 Захват лямбды — [this]
177 Вызывает MID->SetScalarParameterValue("k1", BrownConradyUDParameters.K1)
178 Вызывает MID->SetScalarParameterValue("k2", BrownConradyUDParameters.K2)
179 Вызывает MID->SetScalarParameterValue("k3", BrownConradyUDParameters.K3)
180 Вызывает MID->SetScalarParameterValue("k4", BrownConradyUDParameters.K4)
181 Вызывает MID->SetScalarParameterValue("k5", BrownConradyUDParameters.K5)
182 Вызывает MID->SetScalarParameterValue("k6", BrownConradyUDParameters.K6)
183 Вызывает MID->SetScalarParameterValue("p1", BrownConradyUDParameters.P1)
184 Вызывает MID->SetScalarParameterValue("p2", BrownConradyUDParameters.P2)
186 Вызывает MID->SetScalarParameterValue("cx", CurrentState.ImageCenter.PrincipalPoint.X)
187 Вызывает MID->SetScalarParameterValue("cy", CurrentState.ImageCenter.PrincipalPoint.Y)
189 Вызывает MID->SetScalarParameterValue("fx", CurrentState.FocalLengthInfo.FxFy.X)
190 Вызывает MID->SetScalarParameterValue("fy", CurrentState.FocalLengthInfo.FxFy.Y)
```

<a id="sym-853037"></a>

## UBrownConradyUDLensDistortionModelHandler::InterpretDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 197 · function

```
void UBrownConradyUDLensDistortionModelHandler::InterpretDistortionParameters()
```

AST · строки 197–200

```
199 Вызывает LensModelClass->GetDefaultObject<ULensModel>()->FromArray<FBrownConradyUDDistortionParameters>(CurrentState.DistortionInfo.Parameters, BrownConradyUDParameters)
```

<a id="sym-853038"></a>

## UBrownConradyUDLensDistortionModelHandler::GetDistortionShaderPath

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 202 · function

```
FString UBrownConradyUDLensDistortionModelHandler::GetDistortionShaderPath() const
```

Возвращает результат TEXT с аргументами "/Plugin/CameraCalibrationCore/Private/BrownConradyUDDistortion.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает TEXT("/Plugin/CameraCalibrationCore/Private/BrownConradyUDDistortion.usf")
```

<a id="sym-853039"></a>

## UBrownConradyUDLensDistortionModelHandler::ExecuteDistortionShader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/BrownConradyUDLensDistortionModelHandler.cpp, строка 208 · function

```
void UBrownConradyUDLensDistortionModelHandler::ExecuteDistortionShader(FRDGBuilder & GraphBuilder,const FLensDistortionState & InCurrentState,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMap) const
```

AST · строки 208–270

```
210 Объявляет — FIntPoint DistortionMapResolution = OutDistortionMap->Desc.Extent;
213 Если (DistortionMapResolution.X <= 0 || DistortionMapResolution.Y <= 0)
215   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "BrownConradyUDLensDistortionModelHandler: Skipping distortion shader execution due to invalid distortion map dimensions (%dx%d)", DistortionMapResolution.X, DistortionMapResolution.Y)
218   Завершает вызов без значения
221 Объявляет — FBrownConradyUDDistortionCS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FBrownConradyUDDistortionCS::FParameters>();
223 Записывает в ShaderParams->OutDistortionMap значение GraphBuilder.CreateUAV(OutDistortionMap)
224 Записывает в ShaderParams->ThreadIdToUV значение FVector2f(1.0f) / FVector2f(DistortionMapResolution)
225 Записывает в ShaderParams->InverseOverscan значение InverseOverscan
226 Записывает в ShaderParams->CameraOverscan значение CameraOverscan
230 Записывает в ShaderParams->BrownConradyUDDistortionParams.ImageCenter значение FVector2f(InCurrentState.ImageCenter.PrincipalPoint)
231 Записывает в ShaderParams->BrownConradyUDDistortionParams.FocalLength значение FVector2f(InCurrentState.FocalLengthInfo.FxFy)
232 Записывает в ShaderParams->bIsUD значение (GetClass() == UBrownConradyUDLensDistortionModelHandler::StaticClass())
235 Если (InCurrentState.DistortionInfo.Parameters.Num() == 8)
237   Записывает в ShaderParams->BrownConradyUDDistortionParams.K1 значение InCurrentState.DistortionInfo.Parameters[0]
238   Записывает в ShaderParams->BrownConradyUDDistortionParams.K2 значение InCurrentState.DistortionInfo.Parameters[1]
239   Записывает в ShaderParams->BrownConradyUDDistortionParams.K3 значение InCurrentState.DistortionInfo.Parameters[2]
240   Записывает в ShaderParams->BrownConradyUDDistortionParams.K4 значение InCurrentState.DistortionInfo.Parameters[3]
241   Записывает в ShaderParams->BrownConradyUDDistortionParams.K5 значение InCurrentState.DistortionInfo.Parameters[4]
242   Записывает в ShaderParams->BrownConradyUDDistortionParams.K6 значение InCurrentState.DistortionInfo.Parameters[5]
243   Записывает в ShaderParams->BrownConradyUDDistortionParams.P1 значение InCurrentState.DistortionInfo.Parameters[6]
244   Записывает в ShaderParams->BrownConradyUDDistortionParams.P2 значение InCurrentState.DistortionInfo.Parameters[7]
246 Иначе
248   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "BrownConradyUDLensDistortionModelHandler: Invalid parameter count (%d), expected exactly 8. Using default values.", InCurrentState.DistortionInfo.Parameters.Num() )
253   Записывает в ShaderParams->BrownConradyUDDistortionParams.K1 значение 0.0f
254   Записывает в ShaderParams->BrownConradyUDDistortionParams.K2 значение 0.0f
255   Записывает в ShaderParams->BrownConradyUDDistortionParams.K3 значение 0.0f
256   Записывает в ShaderParams->BrownConradyUDDistortionParams.K4 значение 0.0f
257   Записывает в ShaderParams->BrownConradyUDDistortionParams.K5 значение 0.0f
258   Записывает в ShaderParams->BrownConradyUDDistortionParams.K6 значение 0.0f
259   Записывает в ShaderParams->BrownConradyUDDistortionParams.P1 значение 0.0f
260   Записывает в ShaderParams->BrownConradyUDDistortionParams.P2 значение 0.0f
263 Объявляет — TShaderMapRef<FBrownConradyUDDistortionCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
264 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("BrownConradyUDDistortionDisplacementMap"), ComputeShader, ShaderParams, FIntVector(FMath::DivideAndRoundUp(DistortionMapResolution.X, 8), FMath::DivideAndRoundUp(DistortionMapResolution.Y, 8), 1))
```

<a id="sym-853040"></a>

## FCalibratedMapDerivedDataCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 20 · prototype

```
FCalibratedMapDerivedDataCS::DECLARE_GLOBAL_SHADER(FCalibratedMapDerivedDataCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853041"></a>

## FCalibratedMapDerivedDataCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 28 · prototype

```
FCalibratedMapDerivedDataCS::SHADER_USE_PARAMETER_STRUCT(FCalibratedMapDerivedDataCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853042"></a>

## FCalibratedMapDerivedDataCS::ShouldCompilePermutation

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 44 · function

```
bool FCalibratedMapDerivedDataCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 44–47

```
46 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-853043"></a>

## FCalibratedMapProcessor::FCalibratedMapProcessor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 54 · function

```
FCalibratedMapProcessor::FCalibratedMapProcessor()
```

AST · строки 54–63

```
56 Вызывает RunningJobs.Reserve(JobCount)
57 Цикл — for(int32 Index = 0; Index < JobCount; ++Index)
59   Объявляет — TSharedPtr<FDerivedDistortionDataJob> NewJob = MakeShared<FDerivedDistortionDataJob>();
60   Записывает в NewJob->Readback значение MakePimpl<FRHIGPUBufferReadback>(*FString::Printf(TEXT("DerivedDistortionDataJobReadback_%02d"), Index))
61   Вызывает AvailableJobs.Enqueue(NewJob)
```

<a id="sym-853044"></a>

## FCalibratedMapProcessor::~FCalibratedMapProcessor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 65 · function

```
FCalibratedMapProcessor::~FCalibratedMapProcessor()
```

AST · строки 65–73

```
67 Вызывает FlushRenderingCommands()
69 Объявляет — FScopeLock Lock(&RunningJobsCriticalSection);
70 Вызывает RunningJobs.Empty()
71 Вызывает CompletedJobs.Empty()
72 Вызывает AvailableJobs.Empty()
```

<a id="sym-853045"></a>

## FCalibratedMapProcessor::Update

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 75 · function

```
void FCalibratedMapProcessor::Update()
```

AST · строки 75–117

```
78 Объявляет — TSharedPtr<FDerivedDistortionDataJob> CompletedJob = nullptr;
79 Цикл с условием — while (CompletedJobs.Dequeue(CompletedJob))
81   Вызывает CompletedJob->JobArgs.JobCompletedCallback.ExecuteIfBound(CompletedJob->Output)
83   Вызывает AvailableJobs.Enqueue(CompletedJob)
87 Цикл с условием — while (PendingJobs.Peek())
90   Объявляет — TSharedPtr<FDerivedDistortionDataJob> NewJob = nullptr;
91   Если (AvailableJobs.Dequeue(NewJob))
94     Объявляет — FDerivedDistortionDataJobArgs PendingJob;
97     Вызывает verify(PendingJobs.Dequeue(PendingJob))
99     Вызывает NewJob->Output.Reset()
100     Записывает в NewJob->Output.Focus значение PendingJob.Focus
101     Записывает в NewJob->Output.Zoom значение PendingJob.Zoom
102     Записывает в NewJob->JobArgs значение MoveTemp(PendingJob)
103     Вызывает ExecuteJob(MoveTemp(NewJob))
105   Иначе
108     Выходит из ближайшего цикла или switch — break;
112 Вызывает ENQUEUE_RENDER_COMMAND(FCalibratedMapProcessor_Update_RenderThread)( [this](FRHICommandListImmediate& RHICmdList) { Update_RenderThread(); })
```

<a id="sym-853046"></a>

## FCalibratedMapProcessor::Update::__anon5fa7c4890102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 114 · function

```
FCalibratedMapProcessor::Update::__anon5fa7c4890102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [this]
115 Вызывает Update_RenderThread()
```

<a id="sym-853047"></a>

## FCalibratedMapProcessor::PushDerivedDistortionDataJob

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 119 · function

```
bool FCalibratedMapProcessor::PushDerivedDistortionDataJob(FDerivedDistortionDataJobArgs && JobArgs)
```

AST · строки 119–147

```
122 Если (!JobArgs.JobCompletedCallback.IsBound() || !JobArgs.SourceDistortionMap.IsValid() || !JobArgs.OutputUndistortionDisplacementMap.IsValid() || !JobArgs.OutputDistortionDisplacementMap.IsValid())
127   Возвращает false
130 Объявляет — TSharedPtr<FDerivedDistortionDataJob> NewJob = nullptr;
131 Если (AvailableJobs.Dequeue(NewJob))
133   Вызывает NewJob->Output.Reset()
134   Записывает в NewJob->Output.Focus значение JobArgs.Focus
135   Записывает в NewJob->Output.Zoom значение JobArgs.Zoom
136   Записывает в NewJob->JobArgs значение MoveTemp(JobArgs)
137   Вызывает ExecuteJob(NewJob)
140 Если (NewJob == nullptr)
143   Вызывает PendingJobs.Enqueue(MoveTemp(JobArgs))
146 Возвращает true
```

<a id="sym-853048"></a>

## FCalibratedMapProcessor::ExecuteJob

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 149 · function

```
void FCalibratedMapProcessor::ExecuteJob(TSharedPtr<FDerivedDistortionDataJob> Job)
```

AST · строки 149–234

```
151 Вызывает check(Job)
154 Объявляет — UTexture* SourceTexture = Job->JobArgs.SourceDistortionMap.Get();
155 Объявляет — UTextureRenderTarget2D* DestinationUndistortionTexture = Job->JobArgs.OutputUndistortionDisplacementMap.Get();
156 Объявляет — UTextureRenderTarget2D* DestinationDistortionTexture = Job->JobArgs.OutputDistortionDisplacementMap.Get();
157 Если (SourceTexture == nullptr || DestinationUndistortionTexture == nullptr || DestinationDistortionTexture == nullptr || SourceTexture->GetResource() == nullptr || DestinationUndistortionTexture->GetResource() == nullptr || DestinationDistortionTexture->GetResource() == nullptr)
164   Записывает в Job->State значение EDerivedDistortionDataJobState::Completed
165   Записывает в Job->Output.Result значение EDerivedDistortionDataResult::Error
166   Вызывает CompletedJobs.Enqueue(Job)
167   Завершает вызов без значения
170 Объявляет — FTextureResource* SourceDistortionMap = SourceTexture->GetResource();
171 Объявляет — FTextureResource* DestinationUndistortionDisplacementMap = DestinationUndistortionTexture->GetResource();
172 Объявляет — FTextureResource* DestinationDistortionDisplacementMap = DestinationDistortionTexture->GetResource();
175 Объявляет — FScopeLock Lock(&RunningJobsCriticalSection);
176 Вызывает RunningJobs.Add(Job)
179 Вызывает ENQUEUE_RENDER_COMMAND(FCalibratedMapProcessor_ComputeDerivedDistortionData)( [DestinationUndistortionDisplacementMap, DestinationDistortionDisplacementMap, SourceDistortionMap, Job](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); const FRDGTextureRef SourceSTMap = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceDistortionMap->TextureRHI, TEXT("SourceSTMap"))); const FRDGTextureRef UndistortionDisplacementMap = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationUndistortionDisplacementMap->TextureRHI, TEXT("UndistortionDestinationDisplacementMap"))); const FRDGTextureRef DistortionDisplacementMap = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationDistortionDisplacementMap->TextureRHI, TEXT("DistortionDestinationDisplacementMap"))); const int32 EntriesCount = Job->Output.EdgePointCount; const int32 ReadbackDataByteCount = Job->Output.EdgePointsDistortedUVs.GetTypeSize(); FRDGBufferDesc EdgePointsDistortedUVDesc = FRDGBufferDesc::CreateBufferDesc(ReadbackDataByteCount, EntriesCount); EdgePointsDistortedUVDesc.Usage = static_cast<EBufferUsageFlags>(EdgePointsDistortedUVDesc.Usage | BUF_SourceCopy); const FRDGBufferRef EdgePointsBuffer = GraphBuilder.CreateBuffer(EdgePointsDistortedUVDesc, TEXT("EdgePointsBuffer")); FCalibratedMapDerivedDataCS::FParameters* Parameters = GraphBuilder.AllocParameters<FCalibratedMapDerivedDataCS::FParameters>(); Parameters->DistortionSTMap = SourceSTMap; Parameters->DistortionSTMapSampler = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI(); Parameters->TexelSize = FVector2f(1.0f / UndistortionDisplacementMap->Desc.Extent.X, 1.0f / UndistortionDisplacementMap->Desc.Extent.Y); Parameters->TextureSize = FIntPoint(UndistortionDisplacementMap->Desc.Extent.X, UndistortionDisplacementMap->Desc.Extent.Y); //Create UAVs for compute shader outputs Parameters->OutDistortedUV = GraphBuilder.CreateUAV(FRDGBufferUAVDesc(EdgePointsBuffer, PF_G32R32F)); Parameters->OutUndistortionDisplacementMap = GraphBuilder.CreateUAV(UndistortionDisplacementMap); Parameters->OutDistortionDisplacementMap = GraphBuilder.CreateUAV(DistortionDisplacementMap); FCalibratedMapDerivedDataCS::FPermutationDomain PermutationVector; PermutationVector.Set<FCalibratedMapDerivedDataCS::FMapPixelOrigin>(Job->JobArgs.Format.PixelOrigin); PermutationVector.Set<FCalibratedMapDerivedDataCS::FUndistortionChannels>(Job->JobArgs.Format.UndistortionChannels); PermutationVector.Set<FCalibratedMapDerivedDataCS::FDistortionChannels>(Job->JobArgs.Format.DistortionChannels); FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FCalibratedMapDerivedDataCS> ComputeShader(GlobalShaderMap, PermutationVector); GraphBuilder.AddPass( RDG_EVENT_NAME("LensFileSTMapConversion"), Parameters, ERDGPassFlags::Compute, [Parameters, ComputeShader](FRDGAsyncTask, FRHICommandList& RHICmdList) { const FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(Parameters->TextureSize, FComputeShaderUtils::kGolden2DGroupSize); FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *Parameters, GroupCount); } ); //We need to access the data related to points on the edge to compute overscan factor AddEnqueueCopyPass(GraphBuilder, Job->Readback.Get(), EdgePointsBuffer, ReadbackDataByteCount * EntriesCount); //Kick graph GraphBuilder.Execute(); //Once graph is kicked, mark the job as waiting Job->State = EDerivedDistortionDataJobState::AwaitingResult; })
```

<a id="sym-853049"></a>

## FCalibratedMapProcessor::ExecuteJob::__anon5fa7c4890202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 181 · function

```
FCalibratedMapProcessor::ExecuteJob::__anon5fa7c4890202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 181–232

```
180 Захват лямбды — [DestinationUndistortionDisplacementMap, DestinationDistortionDisplacementMap, SourceDistortionMap, Job]
182 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
184 Объявляет — const FRDGTextureRef SourceSTMap = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceDistortionMap->TextureRHI, TEXT("SourceSTMap")));
185 Объявляет — const FRDGTextureRef UndistortionDisplacementMap = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationUndistortionDisplacementMap->TextureRHI, TEXT("UndistortionDestinationDisplacementMap")));
186 Объявляет — const FRDGTextureRef DistortionDisplacementMap = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationDistortionDisplacementMap->TextureRHI, TEXT("DistortionDestinationDisplacementMap")));
188 Объявляет — const int32 EntriesCount = Job->Output.EdgePointCount;
189 Объявляет — const int32 ReadbackDataByteCount = Job->Output.EdgePointsDistortedUVs.GetTypeSize();
190 Объявляет — FRDGBufferDesc EdgePointsDistortedUVDesc = FRDGBufferDesc::CreateBufferDesc(ReadbackDataByteCount, EntriesCount);
191 Записывает в EdgePointsDistortedUVDesc.Usage значение static_cast<EBufferUsageFlags>(EdgePointsDistortedUVDesc.Usage | BUF_SourceCopy)
192 Объявляет — const FRDGBufferRef EdgePointsBuffer = GraphBuilder.CreateBuffer(EdgePointsDistortedUVDesc, TEXT("EdgePointsBuffer"));
194 Объявляет — FCalibratedMapDerivedDataCS::FParameters* Parameters = GraphBuilder.AllocParameters<FCalibratedMapDerivedDataCS::FParameters>();
195 Записывает в Parameters->DistortionSTMap значение SourceSTMap
196 Записывает в Parameters->DistortionSTMapSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
197 Записывает в Parameters->TexelSize значение FVector2f(1.0f / UndistortionDisplacementMap->Desc.Extent.X, 1.0f / UndistortionDisplacementMap->Desc.Extent.Y)
198 Записывает в Parameters->TextureSize значение FIntPoint(UndistortionDisplacementMap->Desc.Extent.X, UndistortionDisplacementMap->Desc.Extent.Y)
201 Записывает в Parameters->OutDistortedUV значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(EdgePointsBuffer, PF_G32R32F))
202 Записывает в Parameters->OutUndistortionDisplacementMap значение GraphBuilder.CreateUAV(UndistortionDisplacementMap)
203 Записывает в Parameters->OutDistortionDisplacementMap значение GraphBuilder.CreateUAV(DistortionDisplacementMap)
205 Объявляет — FCalibratedMapDerivedDataCS::FPermutationDomain PermutationVector;
206 Вызывает PermutationVector.Set<FCalibratedMapDerivedDataCS::FMapPixelOrigin>(Job->JobArgs.Format.PixelOrigin)
207 Вызывает PermutationVector.Set<FCalibratedMapDerivedDataCS::FUndistortionChannels>(Job->JobArgs.Format.UndistortionChannels)
208 Вызывает PermutationVector.Set<FCalibratedMapDerivedDataCS::FDistortionChannels>(Job->JobArgs.Format.DistortionChannels)
210 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
211 Объявляет — TShaderMapRef<FCalibratedMapDerivedDataCS> ComputeShader(GlobalShaderMap, PermutationVector);
213 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("LensFileSTMapConversion"), Parameters, ERDGPassFlags::Compute, [Parameters, ComputeShader](FRDGAsyncTask, FRHICommandList& RHICmdList) { const FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(Parameters->TextureSize, FComputeShaderUtils::kGolden2DGroupSize); FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *Parameters, GroupCount); } )
225 Вызывает AddEnqueueCopyPass(GraphBuilder, Job->Readback.Get(), EdgePointsBuffer, ReadbackDataByteCount * EntriesCount)
228 Вызывает GraphBuilder.Execute()
231 Записывает в Job->State значение EDerivedDistortionDataJobState::AwaitingResult
```

<a id="sym-853050"></a>

## FCalibratedMapProcessor::ExecuteJob::__anon5fa7c4890202::__anon5fa7c4890302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 218 · function

```
FCalibratedMapProcessor::ExecuteJob::__anon5fa7c4890202::__anon5fa7c4890302(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 218–221

```
217 Захват лямбды — [Parameters, ComputeShader]
219 Объявляет — const FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(Parameters->TextureSize, FComputeShaderUtils::kGolden2DGroupSize);
220 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *Parameters, GroupCount)
```

<a id="sym-853051"></a>

## FCalibratedMapProcessor::Update_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.cpp, строка 238 · function

```
void FCalibratedMapProcessor::Update_RenderThread()
```

AST · строки 238–284

```
240 Объявляет — TArray<TSharedPtr<FDerivedDistortionDataJob>, TInlineAllocator<JobCount>> ToComplete;
242 Объявляет — FScopeLock Lock(&RunningJobsCriticalSection);
243 Цикл — for (auto It = RunningJobs.CreateIterator(); It; ++It)
245   Объявляет — TSharedPtr<FDerivedDistortionDataJob> CompletedJob = *It;
246   Если (CompletedJob->State == EDerivedDistortionDataJobState::AwaitingResult)
248     Если (CompletedJob->Readback->IsReady())
250       Вызывает ToComplete.Add(CompletedJob)
251       Вызывает It.RemoveCurrent()
258 Перебор — for(TSharedPtr<FDerivedDistortionDataJob>& CompletedJob : ToComplete)
260   Объявляет — constexpr int32 EntriesCount = FDerivedDistortionDataJobOutput::EdgePointCount;
261   Объявляет — const int32 ReadbackDataByteCount = CompletedJob->Output.EdgePointsDistortedUVs.GetTypeSize();
262   Объявляет — const FVector2f* EdgePointsDistortedUV = static_cast<const FVector2f*>(CompletedJob->Readback->Lock(EntriesCount * ReadbackDataByteCount));
264   Если (EdgePointsDistortedUV)
266     Цикл — for (int32 Index = 0; Index < CompletedJob->Output.EdgePointsDistortedUVs.Num(); ++Index)
268       Объявляет — const FVector2f DistortedUV = EdgePointsDistortedUV[Index];
269       Записывает в CompletedJob->Output.EdgePointsDistortedUVs[Index] значение FVector2D(DistortedUV.X, DistortedUV.Y)
270       Записывает в CompletedJob->Output.Result значение EDerivedDistortionDataResult::Success
273   Иначе
275     Вызывает UE_LOGF(LogCameraCalibrationCore, Error, "Failed to retrieve edge points distorted UVs")
276     Записывает в CompletedJob->Output.Result значение EDerivedDistortionDataResult::Error
279   Вызывает CompletedJob->Readback->Unlock()
281   Записывает в CompletedJob->State значение EDerivedDistortionDataJobState::Completed
282   Вызывает CompletedJobs.Enqueue(CompletedJob)
```

<a id="sym-853052"></a>

## FDerivedDistortionDataJobOutput::FDerivedDistortionDataJobOutput

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.h, строка 59 · function

```
FDerivedDistortionDataJobOutput::FDerivedDistortionDataJobOutput()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Reset()
```

<a id="sym-853053"></a>

## FDerivedDistortionDataJobOutput::Reset

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.h, строка 65 · function

```
void FDerivedDistortionDataJobOutput::Reset()
```

AST · строки 65–69

```
67 Записывает в Result значение EDerivedDistortionDataResult::Error
68 Вызывает EdgePointsDistortedUVs.SetNumZeroed(EdgePointCount)
```

<a id="sym-853054"></a>

## FCalibratedMapProcessor::FCalibratedMapProcessor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.h, строка 120 · prototype

```
FCalibratedMapProcessor::FCalibratedMapProcessor()
```

[Разбор связанной реализации](symbols-0854.md#sym-853043)

<a id="sym-853055"></a>

## FCalibratedMapProcessor::Update

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.h, строка 124 · prototype

```
void FCalibratedMapProcessor::Update()
```

[Разбор связанной реализации](symbols-0854.md#sym-853045)

Комментарий исходника

```
~ Begin ICalibratedMapProcessor interface
```

<a id="sym-853056"></a>

## FCalibratedMapProcessor::PushDerivedDistortionDataJob

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.h, строка 125 · prototype

```
bool FCalibratedMapProcessor::PushDerivedDistortionDataJob(FDerivedDistortionDataJobArgs && JobArgs)
```

[Разбор связанной реализации](symbols-0854.md#sym-853047)

<a id="sym-853057"></a>

## FCalibratedMapProcessor::ExecuteJob

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.h, строка 131 · prototype

```
void FCalibratedMapProcessor::ExecuteJob(TSharedPtr<FDerivedDistortionDataJob> Job)
```

[Разбор связанной реализации](symbols-0854.md#sym-853048)

Комментарий исходника

```
Execute job by queuing on render thread
```

<a id="sym-853058"></a>

## FCalibratedMapProcessor::Update_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibratedMapProcessor.h, строка 134 · prototype

```
void FCalibratedMapProcessor::Update_RenderThread()
```

[Разбор связанной реализации](symbols-0854.md#sym-853051)

Комментарий исходника

```
Verify if any running jobs are done doing readback and convert to completed
```

<a id="sym-853059"></a>

## UCalibrationPointComponent::UCalibrationPointComponent

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 10 · function

```
UCalibrationPointComponent::UCalibrationPointComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
14 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
```

<a id="sym-853060"></a>

## UCalibrationPointComponent::OnRegister

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 17 · function

```
void UCalibrationPointComponent::OnRegister()
```

AST · строки 17–23

```
19 Вызывает Super::OnRegister()
22 Вызывает RebuildVertices()
```

<a id="sym-853061"></a>

## UCalibrationPointComponent::GetWorldLocation

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 25 · function

```
bool UCalibrationPointComponent::GetWorldLocation(const FString & InPointName,FVector & OutLocation) const
```

AST · строки 25–63

```
27 Объявляет — FString ComponentName;
28 Объявляет — FString SubpointName;
30 Объявляет — const bool bWasNamespaced = InPointName.Split(TEXT("::"), &ComponentName, &SubpointName);
32 Если (bWasNamespaced)
35   Если (ComponentName != GetName())
37     Возвращает false
40 Иначе
43   Если (InPointName == GetName())
45     Записывает в OutLocation значение GetComponentLocation()
46     Возвращает true
49   Записывает в SubpointName значение InPointName
52 Перебор — for (const auto& Elem : SubPoints)
54   Если (Elem.Key == SubpointName)
56     Объявляет — const FTransform SubPointTransform(FRotator(0, 0, 0), Elem.Value, FVector(1.0f));
57     Записывает в OutLocation значение (SubPointTransform * GetComponentTransform()).GetLocation()
58     Возвращает true
62 Возвращает false
```

<a id="sym-853062"></a>

## UCalibrationPointComponent::NamespacedSubpointName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 65 · function

```
bool UCalibrationPointComponent::NamespacedSubpointName(const FString & InSubpointName,FString & OutNamespacedName) const
```

AST · строки 65–70

```
67 Записывает в OutNamespacedName значение FString::Printf(TEXT("%s::%s"), *GetName(), *InSubpointName)
69 Возвращает InSubpointName.Len() > 0
```

<a id="sym-853063"></a>

## UCalibrationPointComponent::GetNamespacedPointNames

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 72 · function

```
void UCalibrationPointComponent::GetNamespacedPointNames(TArray<FString> & OutNamespacedNames) const
```

AST · строки 72–85

```
75 Вызывает OutNamespacedNames.Add(GetName())
77 Перебор — for (const auto& Elem : SubPoints)
79   Объявляет — FString NamespacedName;
80   Если (NamespacedSubpointName(Elem.Key, NamespacedName))
82     Вызывает OutNamespacedNames.Add(NamespacedName)
```

<a id="sym-853064"></a>

## UCalibrationPointComponent::PostEditChangeProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 88 · function

```
void UCalibrationPointComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 88–93

```
90 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
92 Вызывает RebuildVertices()
```

<a id="sym-853065"></a>

## UCalibrationPointComponent::RebuildVertices

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 96 · function

```
void UCalibrationPointComponent::RebuildVertices()
```

AST · строки 96–323

```
98 Вызывает ClearAllMeshSections()
101 Если (!bVisualizePointsInEditor || FApp::IsGame())
103   Завершает вызов без значения
106 Объявляет — TArray<FVector> Vertices;
107 Объявляет — TArray<int32> Triangles;
108 Объявляет — TArray<FLinearColor> VertexColors;
127 Объявляет — auto AddPyramidVerticesForPoint = [&](const FVector& Location, const FTransform Transform) { // Top view // // 3 // / \ // 1---2 // // Side view // // 1---2 // \ / // 0 // Vertices const float Side = 1.0f; const float H = Side * FMath::Sqrt(3.0f) / 2.0f; const int32 BaseIndex = Vertices.Num(); Vertices.Add(FVector( 0, 0, 0)); // 0 Vertices.Add(FVector( -H / 3, -Side / 2, 1.5 * Side)); // 1 Vertices.Add(FVector( -H / 3, Side / 2, 1.5 * Side)); // 2 Vertices.Add(FVector(2 * H / 3, 0, 1.5 * Side)); // 3 for (int32 VertexIdx = BaseIndex; VertexIdx < Vertices.Num(); ++VertexIdx) { Vertices[VertexIdx] = Location + PointVisualizationScale * Transform.TransformVector(Vertices[VertexIdx]); } // Triangles (CCW when looking at face) Triangles.Add(BaseIndex + 0); Triangles.Add(BaseIndex + 2); Triangles.Add(BaseIndex + 1); Triangles.Add(BaseIndex + 0); Triangles.Add(BaseIndex + 3); Triangles.Add(BaseIndex + 2); Triangles.Add(BaseIndex + 0); Triangles.Add(BaseIndex + 1); Triangles.Add(BaseIndex + 3); Triangles.Add(BaseIndex + 1); Triangles.Add(BaseIndex + 2); Triangles.Add(BaseIndex + 3); // Colors const FLinearColor CenterColor (FVector(200, 150, 44) / 255); const FLinearColor Vertex1Color(FVector( 32, 76, 9) / 255); const FLinearColor Vertex2Color(FVector( 9, 65, 76) / 255); const FLinearColor Vertex3Color(FVector( 76, 9, 75) / 255); VertexColors.Add(CenterColor); VertexColors.Add(Vertex1Color); VertexColors.Add(Vertex2Color); VertexColors.Add(Vertex3Color); };
178 Объявляет — auto AddPyramidMeshForPoint = [&](const FVector& Location) { // This will build a mesh composed of a shape repeated 4 times, each in one of the 4 directions // of the vertices of a triangular pyramid, from its center. const float H = FMath::Sqrt(3.0f) / 2.0f; const FVector Pyramid0( 0, 0, 1); const FVector Pyramid1( -H / 3, -0.5, -H / 2); const FVector Pyramid2( -H / 3, 0.5, -H / 2); const FVector Pyramid3(2 * H / 3, 0, -H / 2); // The 4 directions const TArray<FTransform> Transforms = { FTransform::Identity, FTransform(FQuat::FindBetweenVectors(Pyramid0, Pyramid1)), FTransform(FQuat::FindBetweenVectors(Pyramid0, Pyramid2)), FTransform(FQuat::FindBetweenVectors(Pyramid0, Pyramid3)), }; // The 4 repetitions of the shape, each with a different orientation for (const FTransform& Transform : Transforms) { AddPyramidVerticesForPoint(Location, Transform); } };
206 Объявляет — auto AddCubeMeshForPoint = [&](const FVector& Location) { // Left-view Front-view Right-view Back-view // // 4---0 0---1 1---6 6---4 // | | | | | | | | // 5---3 3---2 2---7 7---5 // // Top-view Bot-view // // 4---6 3---2 // | | | | // 0---1 5---7 // const int32 BaseIndex = Vertices.Num(); // Vertices Vertices.Add(FVector(-1, -1, 1) / 2); // 0 Vertices.Add(FVector(-1, 1, 1) / 2); // 1 Vertices.Add(FVector(-1, 1, -1) / 2); // 2 Vertices.Add(FVector(-1, -1, -1) / 2); // 3 Vertices.Add(FVector( 1, -1, 1) / 2); // 4 Vertices.Add(FVector( 1, -1, -1) / 2); // 5 Vertices.Add(FVector( 1, 1, 1) / 2); // 6 Vertices.Add(FVector( 1, 1, -1) / 2); // 7 // Colors { const FLinearColor Color(FVector(1, 0, 1)); for (int32 VertexIdx = BaseIndex; VertexIdx < Vertices.Num(); ++VertexIdx) { VertexColors.Add(Color); } } // Apply scale and translate to point location. for (int32 VertexIdx = BaseIndex; VertexIdx < Vertices.Num(); ++VertexIdx) { Vertices[VertexIdx] = Location + PointVisualizationScale * Vertices[VertexIdx]; } // Triangles (CCW when looking at face) // Front Triangles.Add(BaseIndex + 0); Triangles.Add(BaseIndex + 3); Triangles.Add(BaseIndex + 2); Triangles.Add(BaseIndex + 0); Triangles.Add(BaseIndex + 2); Triangles.Add(BaseIndex + 1); // Left Triangles.Add(BaseIndex + 4); Triangles.Add(BaseIndex + 3); Triangles.Add(BaseIndex + 0); Triangles.Add(BaseIndex + 4); Triangles.Add(BaseIndex + 5); Triangles.Add(BaseIndex + 3); // Right Triangles.Add(BaseIndex + 1); Triangles.Add(BaseIndex + 7); Triangles.Add(BaseIndex + 6); Triangles.Add(BaseIndex + 1); Triangles.Add(BaseIndex + 2); Triangles.Add(BaseIndex + 7); // Back Triangles.Add(BaseIndex + 6); Triangles.Add(BaseIndex + 5); Triangles.Add(BaseIndex + 4); Triangles.Add(BaseIndex + 6); Triangles.Add(BaseIndex + 7); Triangles.Add(BaseIndex + 5); // Top Triangles.Add(BaseIndex + 4); Triangles.Add(BaseIndex + 1); Triangles.Add(BaseIndex + 6); Triangles.Add(BaseIndex + 4); Triangles.Add(BaseIndex + 0); Triangles.Add(BaseIndex + 1); // Bottom Triangles.Add(BaseIndex + 3); Triangles.Add(BaseIndex + 7); Triangles.Add(BaseIndex + 2); Triangles.Add(BaseIndex + 3); Triangles.Add(BaseIndex + 5); Triangles.Add(BaseIndex + 7); };
277 Объявляет — auto AddMeshForPoint = [&](const FVector& Location) { switch (VisualizationShape) { case CalibrationPointVisualizationCube: AddCubeMeshForPoint(Location); break; case CalibrationPointVisualizationPyramid: AddPyramidMeshForPoint(Location); break; default: break; } };
295 Объявляет — const FVector OriginPoint(0.0f);
296 Вызывает AddMeshForPoint(OriginPoint)
299 Перебор — for (const auto& Elem : SubPoints)
301   Вызывает AddMeshForPoint(Elem.Value)
304 Объявляет — const int32 SectionIndex = 0;
305 Объявляет — const TArray<FVector> Normals;
306 Объявляет — const TArray<FVector2D> UV0;
307 Объявляет — const TArray<FProcMeshTangent> Tangents;
308 Объявляет — const bool bCreateCollision = false;
310 Вызывает CreateMeshSection_LinearColor(SectionIndex, Vertices, Triangles, Normals, UV0, VertexColors, Tangents, bCreateCollision)
311 Вызывает SetMeshSectionVisible(SectionIndex, true)
314 Если (!GetMaterial(SectionIndex))
316   Объявляет — const FString MaterialPath = TEXT("/CameraCalibrationCore/Materials/M_VertexColors.M_VertexColors");
318   Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(FSoftObjectPath(MaterialPath).TryLoad()))
320     Вызывает SetMaterial(SectionIndex, MaterialInterface)
```

<a id="sym-853066"></a>

## UCalibrationPointComponent::RebuildVertices::__anon01f751050102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 128 · function

```
UCalibrationPointComponent::RebuildVertices::__anon01f751050102(const FVector& Location, const FTransform Transform)
```

Лямбда AST · строки 128–176

```
127 Захват лямбды — [&]
143 Объявляет — const float Side = 1.0f;
144 Объявляет — const float H = Side * FMath::Sqrt(3.0f) / 2.0f;
146 Объявляет — const int32 BaseIndex = Vertices.Num();
148 Вызывает Vertices.Add(FVector( 0, 0, 0))
149 Вызывает Vertices.Add(FVector( -H / 3, -Side / 2, 1.5 * Side))
150 Вызывает Vertices.Add(FVector( -H / 3, Side / 2, 1.5 * Side))
151 Вызывает Vertices.Add(FVector(2 * H / 3, 0, 1.5 * Side))
153 Цикл — for (int32 VertexIdx = BaseIndex; VertexIdx < Vertices.Num(); ++VertexIdx)
155   Записывает в Vertices[VertexIdx] значение Location + PointVisualizationScale * Transform.TransformVector(Vertices[VertexIdx])
160 Вызывает Triangles.Add(BaseIndex + 0)
160 Вызывает Triangles.Add(BaseIndex + 2)
160 Вызывает Triangles.Add(BaseIndex + 1)
161 Вызывает Triangles.Add(BaseIndex + 0)
161 Вызывает Triangles.Add(BaseIndex + 3)
161 Вызывает Triangles.Add(BaseIndex + 2)
162 Вызывает Triangles.Add(BaseIndex + 0)
162 Вызывает Triangles.Add(BaseIndex + 1)
162 Вызывает Triangles.Add(BaseIndex + 3)
163 Вызывает Triangles.Add(BaseIndex + 1)
163 Вызывает Triangles.Add(BaseIndex + 2)
163 Вызывает Triangles.Add(BaseIndex + 3)
167 Объявляет — const FLinearColor CenterColor (FVector(200, 150, 44) / 255);
168 Объявляет — const FLinearColor Vertex1Color(FVector( 32, 76, 9) / 255);
169 Объявляет — const FLinearColor Vertex2Color(FVector( 9, 65, 76) / 255);
170 Объявляет — const FLinearColor Vertex3Color(FVector( 76, 9, 75) / 255);
172 Вызывает VertexColors.Add(CenterColor)
173 Вызывает VertexColors.Add(Vertex1Color)
174 Вызывает VertexColors.Add(Vertex2Color)
175 Вызывает VertexColors.Add(Vertex3Color)
```

<a id="sym-853067"></a>

## UCalibrationPointComponent::RebuildVertices::__anon01f751050202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 179 · function

```
UCalibrationPointComponent::RebuildVertices::__anon01f751050202(const FVector& Location)
```

Лямбда AST · строки 179–204

```
178 Захват лямбды — [&]
183 Объявляет — const float H = FMath::Sqrt(3.0f) / 2.0f;
185 Объявляет — const FVector Pyramid0( 0, 0, 1);
186 Объявляет — const FVector Pyramid1( -H / 3, -0.5, -H / 2);
187 Объявляет — const FVector Pyramid2( -H / 3, 0.5, -H / 2);
188 Объявляет — const FVector Pyramid3(2 * H / 3, 0, -H / 2);
191 Объявляет — const TArray<FTransform> Transforms = { FTransform::Identity, FTransform(FQuat::FindBetweenVectors(Pyramid0, Pyramid1)), FTransform(FQuat::FindBetweenVectors(Pyramid0, Pyramid2)), FTransform(FQuat::FindBetweenVectors(Pyramid0, Pyramid3)), };
200 Перебор — for (const FTransform& Transform : Transforms)
202   Вызывает AddPyramidVerticesForPoint(Location, Transform)
```

<a id="sym-853068"></a>

## UCalibrationPointComponent::RebuildVertices::__anon01f751050302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 207 · function

```
UCalibrationPointComponent::RebuildVertices::__anon01f751050302(const FVector& Location)
```

Лямбда AST · строки 207–275

```
206 Захват лямбды — [&]
221 Объявляет — const int32 BaseIndex = Vertices.Num();
225 Вызывает Vertices.Add(FVector(-1, -1, 1) / 2)
226 Вызывает Vertices.Add(FVector(-1, 1, 1) / 2)
227 Вызывает Vertices.Add(FVector(-1, 1, -1) / 2)
228 Вызывает Vertices.Add(FVector(-1, -1, -1) / 2)
229 Вызывает Vertices.Add(FVector( 1, -1, 1) / 2)
230 Вызывает Vertices.Add(FVector( 1, -1, -1) / 2)
231 Вызывает Vertices.Add(FVector( 1, 1, 1) / 2)
232 Вызывает Vertices.Add(FVector( 1, 1, -1) / 2)
236 Объявляет — const FLinearColor Color(FVector(1, 0, 1));
238 Цикл — for (int32 VertexIdx = BaseIndex; VertexIdx < Vertices.Num(); ++VertexIdx)
240   Вызывает VertexColors.Add(Color)
245 Цикл — for (int32 VertexIdx = BaseIndex; VertexIdx < Vertices.Num(); ++VertexIdx)
247   Записывает в Vertices[VertexIdx] значение Location + PointVisualizationScale * Vertices[VertexIdx]
253 Вызывает Triangles.Add(BaseIndex + 0)
253 Вызывает Triangles.Add(BaseIndex + 3)
253 Вызывает Triangles.Add(BaseIndex + 2)
254 Вызывает Triangles.Add(BaseIndex + 0)
254 Вызывает Triangles.Add(BaseIndex + 2)
254 Вызывает Triangles.Add(BaseIndex + 1)
257 Вызывает Triangles.Add(BaseIndex + 4)
257 Вызывает Triangles.Add(BaseIndex + 3)
257 Вызывает Triangles.Add(BaseIndex + 0)
258 Вызывает Triangles.Add(BaseIndex + 4)
258 Вызывает Triangles.Add(BaseIndex + 5)
258 Вызывает Triangles.Add(BaseIndex + 3)
261 Вызывает Triangles.Add(BaseIndex + 1)
261 Вызывает Triangles.Add(BaseIndex + 7)
261 Вызывает Triangles.Add(BaseIndex + 6)
262 Вызывает Triangles.Add(BaseIndex + 1)
262 Вызывает Triangles.Add(BaseIndex + 2)
262 Вызывает Triangles.Add(BaseIndex + 7)
265 Вызывает Triangles.Add(BaseIndex + 6)
265 Вызывает Triangles.Add(BaseIndex + 5)
265 Вызывает Triangles.Add(BaseIndex + 4)
266 Вызывает Triangles.Add(BaseIndex + 6)
266 Вызывает Triangles.Add(BaseIndex + 7)
266 Вызывает Triangles.Add(BaseIndex + 5)
269 Вызывает Triangles.Add(BaseIndex + 4)
269 Вызывает Triangles.Add(BaseIndex + 1)
269 Вызывает Triangles.Add(BaseIndex + 6)
270 Вызывает Triangles.Add(BaseIndex + 4)
270 Вызывает Triangles.Add(BaseIndex + 0)
270 Вызывает Triangles.Add(BaseIndex + 1)
273 Вызывает Triangles.Add(BaseIndex + 3)
273 Вызывает Triangles.Add(BaseIndex + 7)
273 Вызывает Triangles.Add(BaseIndex + 2)
274 Вызывает Triangles.Add(BaseIndex + 3)
274 Вызывает Triangles.Add(BaseIndex + 5)
274 Вызывает Triangles.Add(BaseIndex + 7)
```

<a id="sym-853069"></a>

## UCalibrationPointComponent::RebuildVertices::__anon01f751050402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CalibrationPointComponent.cpp, строка 278 · function

```
UCalibrationPointComponent::RebuildVertices::__anon01f751050402(const FVector& Location)
```

Лямбда AST · строки 278–292

```
277 Захват лямбды — [&]
279 Выбор ветви — switch (VisualizationShape)
281   Ветка CalibrationPointVisualizationCube
282     Вызывает AddCubeMeshForPoint(Location)
283     Выходит из ближайшего цикла или switch — break;
285   Ветка CalibrationPointVisualizationPyramid
286     Вызывает AddPyramidMeshForPoint(Location)
287     Выходит из ближайшего цикла или switch — break;
289   Ветка default
290     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-853070"></a>

## ACameraCalibrationCharucoBoard::ACameraCalibrationCharucoBoard

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 16 · function

```
ACameraCalibrationCharucoBoard::ACameraCalibrationCharucoBoard()
```

AST · строки 16–68

```
19 Записывает в Root значение CreateDefaultSubobject<USceneComponent>(TEXT("Root"))
20 Вызывает SetRootComponent(Root)
21 Вызывает RootComponent->SetVisibility(true)
24 Записывает в BoardMeshComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("BoardMesh"))
25 Вызывает BoardMeshComponent->SetupAttachment(RootComponent)
28 Записывает в TopLeft значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("TopLeft"))
29 Записывает в TopRight значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("TopRight"))
30 Записывает в BottomLeft значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("BottomLeft"))
31 Записывает в BottomRight значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("BottomRight"))
32 Записывает в Center значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("Center"))
34 Вызывает TopLeft ->SetupAttachment(RootComponent)
35 Вызывает TopRight ->SetupAttachment(RootComponent)
36 Вызывает BottomLeft ->SetupAttachment(RootComponent)
37 Вызывает BottomRight->SetupAttachment(RootComponent)
38 Вызывает Center ->SetupAttachment(RootComponent)
41 Записывает в ArucoDictionary значение EArucoDictionaryShadow::DICT_4X4_50
44 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> CubeMeshFinder(TEXT("/Engine/BasicShapes/Cube"));
45 Если (CubeMeshFinder.Succeeded())
47   Записывает в BoardMesh значение CubeMeshFinder.Object
51 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> MaterialFinder(TEXT("/CameraCalibrationCore/Materials/M_CharucoBoard"));
52 Если (MaterialFinder.Succeeded())
54   Записывает в BoardMaterial значение MaterialFinder.Object
56 Иначе
60   Вызывает UE_LOGF(LogCameraCalibrationCore, Error, "Failed to load M_CharucoBoard")
62   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> FallbackFinder(TEXT("/Engine/BasicShapes/BasicShapeMaterial"));
63   Если (FallbackFinder.Succeeded())
65     Записывает в BoardMaterial значение FallbackFinder.Object
```

<a id="sym-853071"></a>

## ACameraCalibrationCharucoBoard::OnConstruction

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 70 · function

```
void ACameraCalibrationCharucoBoard::OnConstruction(const FTransform & Transform)
```

AST · строки 70–74

```
72 Вызывает Super::OnConstruction(Transform)
73 Вызывает Rebuild()
```

<a id="sym-853072"></a>

## ACameraCalibrationCharucoBoard::PostEditChangeProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 77 · function

```
void ACameraCalibrationCharucoBoard::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 77–99

```
79 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
81 Если (PropertyChangedEvent.Property)
83   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
86   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, NumCornerRows) || PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, NumCornerCols) || PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, SquareSideLength) || PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, MarkerSizeRatio) || PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, ArucoDictionary) || PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, Thickness) || PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, BoardMesh) || PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, BoardMaterial) || PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCharucoBoard, MaxTextureResolution))
96     Вызывает Rebuild()
```

<a id="sym-853073"></a>

## ACameraCalibrationCharucoBoard::Rebuild

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 102 · function

```
void ACameraCalibrationCharucoBoard::Rebuild()
```

AST · строки 102–109

```
104 Вызывает Modify()
106 Вызывает CreateBoardMesh()
107 Вызывает GenerateCharucoTexture()
108 Вызывает UpdateCalibrationPointPositions()
```

<a id="sym-853074"></a>

## ACameraCalibrationCharucoBoard::ClearGeneratedMeshComponent

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 111 · function

```
void ACameraCalibrationCharucoBoard::ClearGeneratedMeshComponent()
```

AST · строки 111–120

```
114 Если (BoardMeshComponent)
116   Вызывает RemoveInstanceComponent(BoardMeshComponent)
117   Вызывает BoardMeshComponent->DestroyComponent()
118   Записывает в BoardMeshComponent значение nullptr
```

<a id="sym-853075"></a>

## ACameraCalibrationCharucoBoard::CreateBoardMesh

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 122 · function

```
void ACameraCalibrationCharucoBoard::CreateBoardMesh()
```

AST · строки 122–149

```
124 Если (!BoardMesh || !BoardMeshComponent)
126   Завершает вызов без значения
130 Вызывает BoardMeshComponent->SetStaticMesh(BoardMesh)
133 Объявляет — float BoardWidth = (NumCornerCols + 1) * SquareSideLength;
134 Объявляет — float BoardHeight = (NumCornerRows + 1) * SquareSideLength;
137 Вызывает BoardMeshComponent->SetRelativeScale3D(FVector(Thickness / 100.0f, BoardWidth / 100.0f, BoardHeight / 100.0f))
141 Вызывает BoardMeshComponent->SetRelativeLocation(FVector(0.0f, BoardWidth / 2.0f, BoardHeight / 2.0f))
144 Если (BoardMaterial)
146   Записывает в DynamicBoardMaterial значение UMaterialInstanceDynamic::Create(BoardMaterial, this)
147   Вызывает BoardMeshComponent->SetMaterial(0, DynamicBoardMaterial)
```

<a id="sym-853076"></a>

## ACameraCalibrationCharucoBoard::GenerateCharucoTexture

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 151 · function

```
void ACameraCalibrationCharucoBoard::GenerateCharucoTexture()
```

AST · строки 151–212

```
155 Объявляет — FCharucoBoardConfigShadow Config;
157 Записывает в Config.SquaresX значение NumCornerCols + 1
158 Записывает в Config.SquaresY значение NumCornerRows + 1
159 Записывает в Config.SquareSize значение SquareSideLength
160 Записывает в Config.MarkerSize значение SquareSideLength * MarkerSizeRatio
161 Записывает в Config.Dictionary значение ArucoDictionary
164 Объявляет — FIntPoint AdjustedResolution(MaxTextureResolution, MaxTextureResolution);
166 Если (Config.SquaresY > 0)
168   Объявляет — float AspectRatio = float(Config.SquaresX) / float(Config.SquaresY);
170   Если (AspectRatio >= 1.0f)
173     Записывает в AdjustedResolution.X значение MaxTextureResolution
174     Записывает в AdjustedResolution.Y значение FMath::RoundToInt(MaxTextureResolution / AspectRatio)
176   Иначе
176     Если (AspectRatio > 0.0f)
179       Записывает в AdjustedResolution.Y значение MaxTextureResolution
180       Записывает в AdjustedResolution.X значение FMath::RoundToInt(MaxTextureResolution * AspectRatio)
185 Если (UCameraCalibrationSubsystem* Subsystem = GEngine ? GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>() : nullptr)
187   Записывает в CharucoBoardTexture значение Subsystem->GenerateCharucoBoardTexture(Config, AdjustedResolution, 0)
189 Иначе
191   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "CameraCalibrationSubsystem not available")
192   Записывает в CharucoBoardTexture значение nullptr
195 Если (!CharucoBoardTexture)
197   Вызывает UE_LOGF(LogCameraCalibrationCore, Error, "Failed to create Charuco texture")
198   Завершает вызов без значения
202 Если (CharucoBoardTexture && DynamicBoardMaterial)
204   Вызывает DynamicBoardMaterial->SetTextureParameterValue(TEXT("Texture"), CharucoBoardTexture)
206 Иначе
208   Вызывает UE_LOGF(LogCameraCalibrationCore, Error, "Cannot apply texture - CharucoBoardTexture: %ls, DynamicBoardMaterial: %ls", CharucoBoardTexture ? TEXT("Valid") : TEXT("NULL"), DynamicBoardMaterial ? TEXT("Valid") : TEXT("NULL"))
```

<a id="sym-853077"></a>

## ACameraCalibrationCharucoBoard::UpdateCalibrationPointPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 214 · function

```
void ACameraCalibrationCharucoBoard::UpdateCalibrationPointPositions()
```

AST · строки 214–246

```
219 Если (TopLeft)
221   Вызывает TopLeft->SetRelativeLocation(FVector(0, SquareSideLength, (NumCornerRows) * SquareSideLength))
224 Если (TopRight)
226   Вызывает TopRight->SetRelativeLocation(FVector(0, NumCornerCols * SquareSideLength, (NumCornerRows) * SquareSideLength))
229 Если (BottomLeft)
231   Вызывает BottomLeft->SetRelativeLocation(FVector(0, SquareSideLength, SquareSideLength))
234 Если (BottomRight)
236   Вызывает BottomRight->SetRelativeLocation(FVector(0, NumCornerCols * SquareSideLength, SquareSideLength))
239 Если (Center)
242   Объявляет — float CenterY = (NumCornerCols + 1) * 0.5f * SquareSideLength;
243   Объявляет — float CenterZ = (NumCornerRows + 1) * 0.5f * SquareSideLength;
244   Вызывает Center->SetRelativeLocation(FVector(0, CenterY, CenterZ))
```

<a id="sym-853078"></a>

## ACameraCalibrationCharucoBoard::GetNumCorners

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 248 · function

```
int32 ACameraCalibrationCharucoBoard::GetNumCorners() const
```

AST · строки 248–251

```
250 Возвращает NumCornerCols * NumCornerRows
```

<a id="sym-853079"></a>

## ACameraCalibrationCharucoBoard::GetCornerPosition

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCharucoBoard.cpp, строка 253 · function

```
FVector ACameraCalibrationCharucoBoard::GetCornerPosition(int32 CornerId) const
```

AST · строки 253–269

```
255 Если (CornerId < 0 || CornerId >= NumCornerCols * NumCornerRows)
257   Возвращает FVector::ZeroVector
260 Объявляет — int32 Row = CornerId / NumCornerCols;
261 Объявляет — int32 Col = CornerId % NumCornerCols;
265 Объявляет — FVector LocalPosition = SquareSideLength * FVector(0, Col + 1, Row + 1);
268 Возвращает GetActorTransform().TransformPosition(LocalPosition)
```

<a id="sym-853080"></a>

## ACameraCalibrationCheckerboard::ACameraCalibrationCheckerboard

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCheckerboard.cpp, строка 13 · function

```
ACameraCalibrationCheckerboard::ACameraCalibrationCheckerboard()
```

AST · строки 13–63

```
13 Инициализирует — : AActor()
15 Записывает в Root значение CreateDefaultSubobject<USceneComponent>(TEXT("Root"))
16 Записывает в RootComponent значение Root
17 Вызывает RootComponent->SetVisibility(true)
19 Записывает в TopLeft значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("TopLeft"))
20 Записывает в TopRight значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("TopRight"))
21 Записывает в BottomLeft значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("BottomLeft"))
22 Записывает в BottomRight значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("BottomRight"))
23 Записывает в Center значение CreateDefaultSubobject<UCalibrationPointComponent>(TEXT("Center"))
25 Вызывает TopLeft ->SetupAttachment(RootComponent)
26 Вызывает TopRight ->SetupAttachment(RootComponent)
27 Вызывает BottomLeft ->SetupAttachment(RootComponent)
28 Вызывает BottomRight->SetupAttachment(RootComponent)
29 Вызывает Center ->SetupAttachment(RootComponent)
31 Если (!CubeMesh)
33   Объявляет — ConstructorHelpers::FObjectFinder<UStaticMesh> CubeFinder(TEXT("StaticMesh'/Engine/BasicShapes/Cube.Cube'"), LOAD_Quiet | LOAD_NoWarn);
35   Если (CubeFinder.Succeeded())
37     Записывает в CubeMesh значение CubeFinder.Object
42 Если (!OddCubeMaterial)
44   Объявляет — ConstructorHelpers::FObjectFinder<UMaterialInterface> MaterialFinder(TEXT("Material'/CameraCalibrationCore/Materials/M_DefaultOddSquare.M_DefaultOddSquare'"), LOAD_Quiet | LOAD_NoWarn);
46   Если (MaterialFinder.Succeeded())
48     Записывает в OddCubeMaterial значение MaterialFinder.Object
53 Если (!EvenCubeMaterial)
55   Объявляет — ConstructorHelpers::FObjectFinder<UMaterialInterface> MaterialFinder(TEXT("Material'/CameraCalibrationCore/Materials/M_DefaultEvenSquare.M_DefaultEvenSquare'"), LOAD_Quiet | LOAD_NoWarn);
57   Если (MaterialFinder.Succeeded())
59     Записывает в EvenCubeMaterial значение MaterialFinder.Object
```

<a id="sym-853081"></a>

## ACameraCalibrationCheckerboard::PostEditChangeProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCheckerboard.cpp, строка 66 · function

```
void ACameraCalibrationCheckerboard::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 66–83

```
68 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
70 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
72 Если ( (PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCheckerboard, NumCornerRows)) || (PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCheckerboard, NumCornerCols)) || (PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCheckerboard, SquareSideLength)) || (PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCheckerboard, Thickness)) || (PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCheckerboard, CubeMesh)) || (PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCheckerboard, OddCubeMaterial)) || (PropertyName == GET_MEMBER_NAME_CHECKED(ACameraCalibrationCheckerboard, EvenCubeMaterial)) )
81   Вызывает Rebuild()
```

<a id="sym-853082"></a>

## ACameraCalibrationCheckerboard::OnConstruction

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCheckerboard.cpp, строка 86 · function

```
void ACameraCalibrationCheckerboard::OnConstruction(const FTransform & Transform)
```

AST · строки 86–90

```
88 Вызывает Super::OnConstruction(Transform)
89 Вызывает Rebuild()
```

<a id="sym-853083"></a>

## ACameraCalibrationCheckerboard::ClearInstanceCheckeboardMeshComponents

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCheckerboard.cpp, строка 92 · function

```
void ACameraCalibrationCheckerboard::ClearInstanceCheckeboardMeshComponents()
```

AST · строки 92–108

```
95 Объявляет — TArray<UActorComponent*> CachedComponents = GetInstanceComponents();
98 Перебор — for (UActorComponent* CachedComponent : ReverseIterate(CachedComponents))
100   Если (UStaticMeshComponent* CachedMeshComponent = Cast<UStaticMeshComponent>(CachedComponent))
102     Если (CachedMeshComponent->GetStaticMesh() == CubeMesh)
104       Вызывает CachedMeshComponent->DestroyComponent()
```

<a id="sym-853084"></a>

## ACameraCalibrationCheckerboard::Rebuild

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCheckerboard.cpp, строка 110 · function

```
void ACameraCalibrationCheckerboard::Rebuild()
```

AST · строки 110–197

```
112 Вызывает Modify()
115 Вызывает ClearInstanceCheckeboardMeshComponents()
117 Если (!CubeMesh)
119   Завершает вызов без значения
123 Объявляет — const float BasicCubeLength = 100.0f;
126 Объявляет — const FVector BasicCubeOrigin(50.0f, 50.0f, 50.0f);
129 Цикл — for (int32 RowIdx = 0; RowIdx < NumCornerRows+1; ++RowIdx)
131   Цикл — for (int32 ColIdx = 0; ColIdx < NumCornerCols+1; ++ColIdx)
133     Объявляет — FTransform RelativeTransform = FTransform::Identity;
135     Вызывает RelativeTransform.SetScale3D(FVector(Thickness, SquareSideLength, SquareSideLength) / BasicCubeLength)
136     Вызывает RelativeTransform.SetLocation(FVector(Thickness, SquareSideLength * ColIdx, SquareSideLength * RowIdx) - BasicCubeOrigin * RelativeTransform.GetScale3D())
138     Объявляет — UStaticMeshComponent* CubeComponent = NewObject<UStaticMeshComponent>(this);
140     Если (!CubeComponent)
142       Выходит из ближайшего цикла или switch — break;
145     Вызывает AddInstanceComponent(CubeComponent)
147     Вызывает CubeComponent->OnComponentCreated()
148     Вызывает CubeComponent->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
149     Вызывает CubeComponent->SetRelativeTransform(RelativeTransform)
150     Вызывает CubeComponent->RegisterComponent()
151     Вызывает CubeComponent->SetStaticMesh(CubeMesh)
153     Объявляет — bool bIsEven = !((RowIdx + ColIdx) % 2);
155     Если (bIsEven)
157       Если (EvenCubeMaterial)
159         Вызывает CubeComponent->SetMaterial(0, EvenCubeMaterial)
162     Иначе
162       Если (OddCubeMaterial)
164         Вызывает CubeComponent->SetMaterial(0, OddCubeMaterial)
167     Вызывает CubeComponent->SetVisibility(true)
173 Если (TopLeft)
175   Вызывает TopLeft->SetRelativeLocation(SquareSideLength * FVector(0, 0, NumCornerRows-1))
178 Если (TopRight)
180   Вызывает TopRight->SetRelativeLocation(SquareSideLength * FVector(0, NumCornerCols-1, NumCornerRows-1))
183 Если (BottomLeft)
185   Вызывает BottomLeft->SetRelativeLocation(SquareSideLength * FVector(0, 0, 0))
188 Если (BottomRight)
190   Вызывает BottomRight->SetRelativeLocation(SquareSideLength * FVector(0, NumCornerCols-1, 0))
193 Если (Center)
195   Вызывает Center->SetRelativeLocation(0.5f * SquareSideLength * FVector(0, NumCornerCols-1, NumCornerRows-1))
```

<a id="sym-853085"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCameraCalibrationCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-853086"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogCameraCalibrationCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-853087"></a>

## FCameraCalibrationCoreModule::StartupModule

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.cpp, строка 34 · function

```
void FCameraCalibrationCoreModule::StartupModule()
```

AST · строки 34–41

```
36 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("CameraCalibrationCore"))->GetBaseDir(), TEXT("Shaders"));
37 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/CameraCalibrationCore"), PluginShaderDir)
39 Вызывает ApplyStartupLensFile()
40 Вызывает RegisterDistortionModels()
```

<a id="sym-853088"></a>

## FCameraCalibrationCoreModule::ShutdownModule

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.cpp, строка 43 · function

```
void FCameraCalibrationCoreModule::ShutdownModule()
```

AST · строки 43–51

```
45 Вызывает UnregisterDistortionModels()
47 Если (PostEngineInitHandle.IsValid())
49   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
```

<a id="sym-853089"></a>

## FCameraCalibrationCoreModule::ApplyStartupLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.cpp, строка 53 · function

```
void FCameraCalibrationCoreModule::ApplyStartupLensFile()
```

AST · строки 53–116

```
55 Объявляет — auto ApplyLensFile = [this]() { ULensFile* StartupLensFile = nullptr; // Try to load from CVar { const FString LensFileName = CVarStartupLensFile.GetValueOnGameThread(); if (LensFileName.Len()) { if (UObject* Object = StaticLoadObject(ULensFile::StaticClass(), nullptr, *LensFileName)) { StartupLensFile = CastChecked<ULensFile>(Object); } if (StartupLensFile) { UE_LOGF(LogCameraCalibrationCore, Display, "Loading Lens File specified in CVar CameraCalibration.StartupLensFile: '%ls'", *LensFileName); } } } #if WITH_EDITOR // Try to load user settings if (StartupLensFile == nullptr) { StartupLensFile = GetDefault<UCameraCalibrationEditorSettings>()->GetUserLensFile(); if (StartupLensFile) { UE_LOGF(LogCameraCalibrationCore, Display, "Loading Lens File specified in user settings: '%ls'", *StartupLensFile->GetName()); } } #endif // Try loading default lens file from project settings if (StartupLensFile == nullptr) { StartupLensFile = GetDefault<UCameraCalibrationSettings>()->GetStartupLensFile(); if (StartupLensFile) { UE_LOGF(LogCameraCalibrationCore, Display, "Loading Lens File specified in project settings: '%ls'", *StartupLensFile->GetName()); } } UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>(); check(SubSystem); SubSystem->SetDefaultLensFile(StartupLensFile); };
105 Если (FApp::CanEverRender())
107   Если (GEngine && GEngine->IsInitialized())
109     Вызывает ApplyLensFile()
111   Иначе
113     Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda(ApplyLensFile)
```

<a id="sym-853090"></a>

## FCameraCalibrationCoreModule::ApplyStartupLensFile::__anond93a66600102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.cpp, строка 56 · function

```
FCameraCalibrationCoreModule::ApplyStartupLensFile::__anond93a66600102()
```

Лямбда AST · строки 56–103

```
55 Захват лямбды — [this]
57 Объявляет — ULensFile* StartupLensFile = nullptr;
61 Объявляет — const FString LensFileName = CVarStartupLensFile.GetValueOnGameThread();
63 Если (LensFileName.Len())
65   Если (UObject* Object = StaticLoadObject(ULensFile::StaticClass(), nullptr, *LensFileName))
67     Записывает в StartupLensFile значение CastChecked<ULensFile>(Object)
70   Если (StartupLensFile)
72     Вызывает UE_LOGF(LogCameraCalibrationCore, Display, "Loading Lens File specified in CVar CameraCalibration.StartupLensFile: '%ls'", *LensFileName)
77 Ветка препроцессора — #if WITH_EDITOR
79   Если (StartupLensFile == nullptr)
81     Записывает в StartupLensFile значение GetDefault<UCameraCalibrationEditorSettings>()->GetUserLensFile()
82     Если (StartupLensFile)
84       Вызывает UE_LOGF(LogCameraCalibrationCore, Display, "Loading Lens File specified in user settings: '%ls'", *StartupLensFile->GetName())
90 Если (StartupLensFile == nullptr)
92   Записывает в StartupLensFile значение GetDefault<UCameraCalibrationSettings>()->GetStartupLensFile()
94   Если (StartupLensFile)
96     Вызывает UE_LOGF(LogCameraCalibrationCore, Display, "Loading Lens File specified in project settings: '%ls'", *StartupLensFile->GetName())
100 Объявляет — UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
101 Вызывает check(SubSystem)
102 Вызывает SubSystem->SetDefaultLensFile(StartupLensFile)
```

<a id="sym-853091"></a>

## FCameraCalibrationCoreModule::RegisterDistortionModels

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.cpp, строка 118 · function

```
void FCameraCalibrationCoreModule::RegisterDistortionModels()
```

AST · строки 118–141

```
120 Объявляет — auto RegisterModels = [this]() { // Register all lens models defined in this module UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>(); SubSystem->RegisterDistortionModel(USphericalLensModel::StaticClass()); SubSystem->RegisterDistortionModel(UAnamorphicLensModel::StaticClass()); SubSystem->RegisterDistortionModel(UBrownConradyUDLensModel::StaticClass()); SubSystem->RegisterDistortionModel(UBrownConradyDULensModel::StaticClass()); };
130 Если (FApp::CanEverRender())
132   Если (GEngine && GEngine->IsInitialized())
134     Вызывает RegisterModels()
136   Иначе
138     Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterModels)
```

<a id="sym-853092"></a>

## FCameraCalibrationCoreModule::RegisterDistortionModels::__anond93a66600202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.cpp, строка 121 · function

```
FCameraCalibrationCoreModule::RegisterDistortionModels::__anond93a66600202()
```

Лямбда AST · строки 121–128

```
120 Захват лямбды — [this]
123 Объявляет — UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
124 Вызывает SubSystem->RegisterDistortionModel(USphericalLensModel::StaticClass())
125 Вызывает SubSystem->RegisterDistortionModel(UAnamorphicLensModel::StaticClass())
126 Вызывает SubSystem->RegisterDistortionModel(UBrownConradyUDLensModel::StaticClass())
127 Вызывает SubSystem->RegisterDistortionModel(UBrownConradyDULensModel::StaticClass())
```

<a id="sym-853093"></a>

## FCameraCalibrationCoreModule::UnregisterDistortionModels

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.cpp, строка 143 · function

```
void FCameraCalibrationCoreModule::UnregisterDistortionModels()
```

AST · строки 143–156

```
145 Если (GEngine)
148   Если (UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>())
150     Вызывает SubSystem->UnregisterDistortionModel(USphericalLensModel::StaticClass())
151     Вызывает SubSystem->UnregisterDistortionModel(UAnamorphicLensModel::StaticClass())
152     Вызывает SubSystem->UnregisterDistortionModel(UBrownConradyUDLensModel::StaticClass())
153     Вызывает SubSystem->UnregisterDistortionModel(UBrownConradyDULensModel::StaticClass())
```

<a id="sym-853094"></a>

## FCameraCalibrationCoreModule::StartupModule

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.h, строка 14 · prototype

```
void FCameraCalibrationCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0854.md#sym-853087)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-853095"></a>

## FCameraCalibrationCoreModule::ShutdownModule

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.h, строка 15 · prototype

```
void FCameraCalibrationCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0854.md#sym-853088)

<a id="sym-853096"></a>

## FCameraCalibrationCoreModule::ApplyStartupLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.h, строка 19 · prototype

```
void FCameraCalibrationCoreModule::ApplyStartupLensFile()
```

[Разбор связанной реализации](symbols-0854.md#sym-853089)

<a id="sym-853097"></a>

## FCameraCalibrationCoreModule::RegisterDistortionModels

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.h, строка 20 · prototype

```
void FCameraCalibrationCoreModule::RegisterDistortionModels()
```

[Разбор связанной реализации](symbols-0854.md#sym-853091)

<a id="sym-853098"></a>

## FCameraCalibrationCoreModule::UnregisterDistortionModels

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationCoreModule.h, строка 21 · prototype

```
void FCameraCalibrationCoreModule::UnregisterDistortionModels()
```

[Разбор связанной реализации](symbols-0854.md#sym-853093)

<a id="sym-853099"></a>

## UCameraCalibrationSettings::UCameraCalibrationSettings

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 15 · function

```
UCameraCalibrationSettings::UCameraCalibrationSettings()
```

AST · строки 15–57

```
18 Вызывает DefaultUndistortionDisplacementMaterials.Add(USphericalLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_SphericalUndistortionDisplacementMap.M_SphericalUndistortionDisplacementMap"))))
19 Вызывает DefaultDistortionDisplacementMaterials.Add(USphericalLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_SphericalDistortionDisplacementMap.M_SphericalDistortionDisplacementMap"))))
20 Вызывает DefaultDistortionMaterials.Add(USphericalLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_DistortionPostProcess.M_DistortionPostProcess"))))
23 Вызывает DefaultUndistortionDisplacementMaterials.Add(UAnamorphicLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_AnamorphicUndistortionDisplacementMap.M_AnamorphicUndistortionDisplacementMap"))))
24 Вызывает DefaultDistortionDisplacementMaterials.Add(UAnamorphicLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_AnamorphicDistortionDisplacementMap.M_AnamorphicDistortionDisplacementMap"))))
25 Вызывает DefaultDistortionMaterials.Add(UAnamorphicLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_DistortionPostProcess.M_DistortionPostProcess"))))
28 Вызывает DefaultUndistortionDisplacementMaterials.Add(UBrownConradyUDLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_BrownConradyUDUndistortionDisplacementMap.M_BrownConradyUDUndistortionDisplacementMap"))))
29 Вызывает DefaultDistortionDisplacementMaterials.Add(UBrownConradyUDLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_BrownConradyUDDistortionDisplacementMap.M_BrownConradyUDDistortionDisplacementMap"))))
30 Вызывает DefaultDistortionMaterials.Add(UBrownConradyUDLensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_DistortionPostProcess.M_DistortionPostProcess"))))
33 Вызывает DefaultUndistortionDisplacementMaterials.Add(UBrownConradyDULensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_BrownConradyDUUndistortionDisplacementMap.M_BrownConradyDUUndistortionDisplacementMap"))))
34 Вызывает DefaultDistortionDisplacementMaterials.Add(UBrownConradyDULensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_BrownConradyDUDistortionDisplacementMap.M_BrownConradyDUDistortionDisplacementMap"))))
35 Вызывает DefaultDistortionMaterials.Add(UBrownConradyDULensDistortionModelHandler::StaticClass(), TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/CameraCalibrationCore/Materials/M_DistortionPostProcess.M_DistortionPostProcess"))))
38 Записывает в SceneViewExtensionPriority значение 100 + 10
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Объявляет — auto InitOverlayOverrides = [this]() { if (UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>()) { for (const FName& OverlayName : SubSystem->GetOverlayMaterialNames()) { if (!CalibrationOverlayMaterialOverrides.Contains(OverlayName)) { CalibrationOverlayMaterialOverrides.Add(OverlayName, nullptr); } } } };
55   Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda(InitOverlayOverrides)
```

<a id="sym-853100"></a>

## UCameraCalibrationSettings::UCameraCalibrationSettings::__anon35a74fa20102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 42 · function

```
UCameraCalibrationSettings::UCameraCalibrationSettings::__anon35a74fa20102()
```

Лямбда AST · строки 42–53

```
41 Захват лямбды — [this]
43 Если (UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>())
45   Перебор — for (const FName& OverlayName : SubSystem->GetOverlayMaterialNames())
47     Если (!CalibrationOverlayMaterialOverrides.Contains(OverlayName))
49       Вызывает CalibrationOverlayMaterialOverrides.Add(OverlayName, nullptr)
```

<a id="sym-853101"></a>

## UCameraCalibrationSettings::GetCategoryName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 59 · function

```
FName UCameraCalibrationSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("Plugins")
```

<a id="sym-853102"></a>

## UCameraCalibrationSettings::GetSectionText

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 65 · function

```
FText UCameraCalibrationSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "CameraCalibrationPlugin", "CameraCalibrationSettingsSection", "Camera Calibration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает NSLOCTEXT("CameraCalibrationPlugin", "CameraCalibrationSettingsSection", "Camera Calibration")
```

<a id="sym-853103"></a>

## UCameraCalibrationSettings::GetSectionName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 70 · function

```
FName UCameraCalibrationSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Camera Calibration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TEXT("Camera Calibration")
```

<a id="sym-853104"></a>

## UCameraCalibrationSettings::GetStartupLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 77 · function

```
ULensFile * UCameraCalibrationSettings::GetStartupLensFile() const
```

Возвращает результат StartupLensFile.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает StartupLensFile.LoadSynchronous()
```

<a id="sym-853105"></a>

## UCameraCalibrationSettings::GetDefaultUndistortionDisplacementMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 82 · function

```
UMaterialInterface * UCameraCalibrationSettings::GetDefaultUndistortionDisplacementMaterial(const TSubclassOf<ULensDistortionModelHandlerBase> & InModelHandler) const
```

AST · строки 82–90

```
84 Объявляет — const TSoftObjectPtr<UMaterialInterface>* UndistortionDisplacementMaterial = DefaultUndistortionDisplacementMaterials.Find(InModelHandler);
85 Если (!UndistortionDisplacementMaterial)
87   Возвращает nullptr
89 Возвращает UndistortionDisplacementMaterial->LoadSynchronous()
```

<a id="sym-853106"></a>

## UCameraCalibrationSettings::GetDefaultDistortionDisplacementMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 92 · function

```
UMaterialInterface * UCameraCalibrationSettings::GetDefaultDistortionDisplacementMaterial(const TSubclassOf<ULensDistortionModelHandlerBase> & InModelHandler) const
```

AST · строки 92–100

```
94 Объявляет — const TSoftObjectPtr<UMaterialInterface>* DistortionDisplacementMaterial = DefaultDistortionDisplacementMaterials.Find(InModelHandler);
95 Если (!DistortionDisplacementMaterial)
97   Возвращает nullptr
99 Возвращает DistortionDisplacementMaterial->LoadSynchronous()
```

<a id="sym-853107"></a>

## UCameraCalibrationSettings::GetDefaultDistortionMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 102 · function

```
UMaterialInterface * UCameraCalibrationSettings::GetDefaultDistortionMaterial(const TSubclassOf<ULensDistortionModelHandlerBase> & InModelHandler) const
```

AST · строки 102–110

```
104 Объявляет — const TSoftObjectPtr<UMaterialInterface>* DistortionMaterial = DefaultDistortionMaterials.Find(InModelHandler);
105 Если (!DistortionMaterial)
107   Возвращает nullptr
109 Возвращает DistortionMaterial->LoadSynchronous()
```

<a id="sym-853108"></a>

## UCameraCalibrationSettings::PostEditChangeChainProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 113 · function

```
void UCameraCalibrationSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 113–125

```
115 Объявляет — const FEditPropertyChain::TDoubleLinkedListNode* ActiveMemberNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode();
116 Объявляет — const FProperty* MemberProperty = ActiveMemberNode ? ActiveMemberNode->GetValue() : nullptr;
117 Если (!MemberProperty || MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UCameraCalibrationSettings, DisplacementMapResolution))
119   Вызывает DisplacementMapResolutionChangedDelegate.Broadcast(DisplacementMapResolution)
121 Если (!MemberProperty || MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UCameraCalibrationSettings, CalibrationInputTolerance))
123   Вызывает CalibrationInputToleranceChangedDelegate.Broadcast(CalibrationInputTolerance)
```

<a id="sym-853109"></a>

## UCameraCalibrationSettings::GetCalibrationOverlayMaterialOverrideNames

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 127 · function

```
TArray<FName> UCameraCalibrationSettings::GetCalibrationOverlayMaterialOverrideNames() const
```

AST · строки 127–134

```
129 Объявляет — TArray<FName> OutKeys;
130 Ветка препроцессора — #if WITH_EDITORONLY_DATA
131   Вызывает CalibrationOverlayMaterialOverrides.GetKeys(OutKeys)
133 Возвращает OutKeys
```

<a id="sym-853110"></a>

## UCameraCalibrationSettings::GetCalibrationOverlayMaterialOverride

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 136 · function

```
UMaterialInterface * UCameraCalibrationSettings::GetCalibrationOverlayMaterialOverride(const FName OverlayName) const
```

AST · строки 136–148

```
138 Ветка препроцессора — #if WITH_EDITORONLY_DATA
139   Объявляет — const TSoftObjectPtr<UMaterialInterface>* OverlayMaterial = CalibrationOverlayMaterialOverrides.Find(OverlayName);
140   Если (!OverlayMaterial)
142     Возвращает nullptr
144   Возвращает OverlayMaterial->LoadSynchronous()
145   Ветка препроцессора — #else
146     Возвращает nullptr
```

<a id="sym-853111"></a>

## UCameraCalibrationSettings::OnDisplacementMapResolutionChanged

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 150 · function

```
FOnDisplacementMapResolutionChanged & UCameraCalibrationSettings::OnDisplacementMapResolutionChanged()
```

Границы Ctags · строки 150–153

```
152 Возвращает DisplacementMapResolutionChangedDelegate
```

<a id="sym-853112"></a>

## UCameraCalibrationSettings::OnCalibrationInputToleranceChanged

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 155 · function

```
FOnCalibrationInputToleranceChanged & UCameraCalibrationSettings::OnCalibrationInputToleranceChanged()
```

Границы Ctags · строки 155–158

```
157 Возвращает CalibrationInputToleranceChangedDelegate
```

<a id="sym-853113"></a>

## UCameraCalibrationEditorSettings::UCameraCalibrationEditorSettings

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 161 · function

```
UCameraCalibrationEditorSettings::UCameraCalibrationEditorSettings()
```

AST · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-853114"></a>

## UCameraCalibrationEditorSettings::GetCategoryName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 165 · function

```
FName UCameraCalibrationEditorSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает TEXT("Plugins")
```

<a id="sym-853115"></a>

## UCameraCalibrationEditorSettings::GetSectionText

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 171 · function

```
FText UCameraCalibrationEditorSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "CameraCalibrationEditorPlugin", "CameraCalibrationEditorSettingsSection", "Camera Calibration Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает NSLOCTEXT("CameraCalibrationEditorPlugin", "CameraCalibrationEditorSettingsSection", "Camera Calibration Editor")
```

<a id="sym-853116"></a>

## UCameraCalibrationEditorSettings::GetSectionName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 176 · function

```
FName UCameraCalibrationEditorSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Camera Calibration Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает TEXT("Camera Calibration Editor")
```

<a id="sym-853117"></a>

## UCameraCalibrationEditorSettings::GetUserLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 182 · function

```
ULensFile * UCameraCalibrationEditorSettings::GetUserLensFile() const
```

AST · строки 182–189

```
184 Ветка препроцессора — #if WITH_EDITOR
185   Возвращает UserLensFile.LoadSynchronous()
186   Ветка препроцессора — #else
187     Возвращает nullptr
```

<a id="sym-853118"></a>

## UCameraCalibrationEditorSettings::SetUserLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSettings.cpp, строка 191 · function

```
void UCameraCalibrationEditorSettings::SetUserLensFile(ULensFile * InLensFile)
```

AST · строки 191–197

```
193 Ветка препроцессора — #if WITH_EDITOR
194   Записывает в UserLensFile значение InLensFile
195   Вызывает SaveConfig()
```

<a id="sym-853119"></a>

## UCameraCalibrationSubsystem::GetDefaultLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 25 · function

```
ULensFile * UCameraCalibrationSubsystem::GetDefaultLensFile() const
```

AST · строки 25–28

```
27 Возвращает DefaultLensFile
```

<a id="sym-853120"></a>

## UCameraCalibrationSubsystem::SetDefaultLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 30 · function

```
void UCameraCalibrationSubsystem::SetDefaultLensFile(ULensFile * NewDefaultLensFile)
```

Выполняет присваивание DefaultLensFile из NewDefaultLensFile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–34

```
33 Записывает в DefaultLensFile значение NewDefaultLensFile
```

<a id="sym-853121"></a>

## UCameraCalibrationSubsystem::GetLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 36 · function

```
ULensFile * UCameraCalibrationSubsystem::GetLensFile(const FLensFilePicker & Picker) const
```

AST · строки 36–46

```
38 Если (Picker.bUseDefaultLensFile)
40   Возвращает GetDefaultLensFile()
42 Иначе
44   Возвращает Picker.LensFile
```

<a id="sym-853122"></a>

## UCameraCalibrationSubsystem::GetDistortionModelHandlers

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 48 · function

```
TArray<ULensDistortionModelHandlerBase * > UCameraCalibrationSubsystem::GetDistortionModelHandlers(UCineCameraComponent * Component)
```

AST · строки 48–53

```
51 Объявляет — TArray<ULensDistortionModelHandlerBase*> Handlers;
52 Возвращает Handlers
```

<a id="sym-853123"></a>

## UCameraCalibrationSubsystem::FindDistortionModelHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 56 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ULensDistortionModelHandlerBase * UCameraCalibrationSubsystem::FindDistortionModelHandler(FDistortionHandlerPicker & DistortionHandlerPicker,bool bUpdatePicker) const
```

AST · строки 56–61

```
59 Объявляет — TArray<ULensDistortionModelHandlerBase*> Handlers;
60 Возвращает nullptr
```

<a id="sym-853124"></a>

## UCameraCalibrationSubsystem::FindOrCreateDistortionModelHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 63 · function

```
ULensDistortionModelHandlerBase * UCameraCalibrationSubsystem::FindOrCreateDistortionModelHandler(FDistortionHandlerPicker & DistortionHandlerPicker,const TSubclassOf<ULensModel> LensModelClass)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–67

```
66 Возвращает nullptr
```

<a id="sym-853125"></a>

## UCameraCalibrationSubsystem::UnregisterDistortionModelHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 70 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UCameraCalibrationSubsystem::UnregisterDistortionModelHandler(UCineCameraComponent * Component,ULensDistortionModelHandlerBase * Handler)
```

AST · строки 70–73

```
71 Пустое тело функции.
```

<a id="sym-853126"></a>

## UCameraCalibrationSubsystem::RegisterDistortionModel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 75 · function

```
void UCameraCalibrationSubsystem::RegisterDistortionModel(TSubclassOf<ULensModel> LensModel)
```

AST · строки 75–83

```
79 Объявляет — const FName ModelName = LensModel->GetDefaultObject<ULensModel>()->GetModelName();
80 Объявляет — const FString ModelNameStr = ModelName.ToString().ToLower();
82 Вызывает LensModelMap.Add(FName(*ModelNameStr), LensModel)
```

<a id="sym-853127"></a>

## UCameraCalibrationSubsystem::UnregisterDistortionModel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 85 · function

```
void UCameraCalibrationSubsystem::UnregisterDistortionModel(TSubclassOf<ULensModel> LensModel)
```

AST · строки 85–91

```
87 Объявляет — const FName ModelName = LensModel->GetDefaultObject<ULensModel>()->GetModelName();
88 Объявляет — const FString ModelNameStr = ModelName.ToString().ToLower();
90 Вызывает LensModelMap.Remove(FName(*ModelNameStr))
```

<a id="sym-853128"></a>

## UCameraCalibrationSubsystem::RegisterOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 93 · function

```
void UCameraCalibrationSubsystem::RegisterOverlayMaterial(const FName & MaterialName,const FSoftObjectPath & MaterialPath)
```

AST · строки 93–96

```
95 Вызывает RegisteredOverlayMaterials.Add(MaterialName, TSoftObjectPtr<UMaterialInterface>(MaterialPath))
```

<a id="sym-853129"></a>

## UCameraCalibrationSubsystem::UnregisterOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 98 · function

```
void UCameraCalibrationSubsystem::UnregisterOverlayMaterial(const FName & MaterialName)
```

Передаёт управление RegisteredOverlayMaterials.Remove с аргументами MaterialName. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает RegisteredOverlayMaterials.Remove(MaterialName)
```

<a id="sym-853130"></a>

## UCameraCalibrationSubsystem::GetRegisteredLensModel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 103 · function

```
TSubclassOf<ULensModel> UCameraCalibrationSubsystem::GetRegisteredLensModel(FName ModelName) const
```

AST · строки 103–116

```
107 Объявляет — const FString ModelNameStr = ModelName.ToString().ToLower();
108 Объявляет — const FName LowercaseModelName = FName(*ModelNameStr);
110 Если (LensModelMap.Contains(LowercaseModelName))
112   Возвращает LensModelMap[LowercaseModelName]
115 Возвращает nullptr
```

<a id="sym-853131"></a>

## UCameraCalibrationSubsystem::GetCameraNodalOffsetAlgo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 118 · function

```
TSubclassOf<UCameraNodalOffsetAlgo> UCameraCalibrationSubsystem::GetCameraNodalOffsetAlgo(FName Name) const
```

AST · строки 118–125

```
120 Если (CameraNodalOffsetAlgosMap.Contains(Name))
122   Возвращает CameraNodalOffsetAlgosMap[Name]
124 Возвращает nullptr
```

<a id="sym-853132"></a>

## UCameraCalibrationSubsystem::GetCameraNodalOffsetAlgos

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 127 · function

```
TArray<FName> UCameraCalibrationSubsystem::GetCameraNodalOffsetAlgos() const
```

AST · строки 127–132

```
129 Объявляет — TArray<FName> OutKeys;
130 Вызывает CameraNodalOffsetAlgosMap.GetKeys(OutKeys)
131 Возвращает OutKeys
```

<a id="sym-853133"></a>

## UCameraCalibrationSubsystem::GetCameraImageCenterAlgo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 134 · function

```
TSubclassOf<UCameraImageCenterAlgo> UCameraCalibrationSubsystem::GetCameraImageCenterAlgo(FName Name) const
```

AST · строки 134–141

```
136 Если (CameraImageCenterAlgosMap.Contains(Name))
138   Возвращает CameraImageCenterAlgosMap[Name]
140 Возвращает nullptr
```

<a id="sym-853134"></a>

## UCameraCalibrationSubsystem::GetCameraImageCenterAlgos

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 143 · function

```
TArray<FName> UCameraCalibrationSubsystem::GetCameraImageCenterAlgos() const
```

AST · строки 143–148

```
145 Объявляет — TArray<FName> OutKeys;
146 Вызывает CameraImageCenterAlgosMap.GetKeys(OutKeys)
147 Возвращает OutKeys
```

<a id="sym-853135"></a>

## UCameraCalibrationSubsystem::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 150 · function

```
UMaterialInterface * UCameraCalibrationSubsystem::GetOverlayMaterial(const FName & OverlayName) const
```

AST · строки 150–162

```
152 Ветка препроцессора — #if WITH_EDITOR
153   Если (UMaterialInterface* DefaultMaterial = GetDefault<UCameraCalibrationSettings>()->GetCalibrationOverlayMaterialOverride(OverlayName))
155     Возвращает DefaultMaterial
159 Объявляет — const TSoftObjectPtr<UMaterialInterface> OverlayMaterial = RegisteredOverlayMaterials.FindRef(OverlayName);
161 Возвращает OverlayMaterial.LoadSynchronous()
```

<a id="sym-853136"></a>

## UCameraCalibrationSubsystem::GetOverlayMaterialNames

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 164 · function

```
TArray<FName> UCameraCalibrationSubsystem::GetOverlayMaterialNames() const
```

AST · строки 164–179

```
167 Объявляет — TSet<FName> OverlayNames;
169 Объявляет — TArray<FName> OutKeys;
170 Вызывает RegisteredOverlayMaterials.GetKeys(OutKeys)
172 Вызывает OverlayNames.Append(OutKeys)
174 Ветка препроцессора — #if WITH_EDITOR
175   Вызывает OverlayNames.Append(GetDefault<UCameraCalibrationSettings>()->GetCalibrationOverlayMaterialOverrideNames())
178 Возвращает OverlayNames.Array()
```

<a id="sym-853137"></a>

## UCameraCalibrationSubsystem::GetCameraCalibrationStep

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 181 · function

```
TSubclassOf<UCameraCalibrationStep> UCameraCalibrationSubsystem::GetCameraCalibrationStep(FName Name) const
```

AST · строки 181–188

```
183 Если (CameraCalibrationStepsMap.Contains(Name))
185   Возвращает CameraCalibrationStepsMap[Name]
187 Возвращает nullptr
```

<a id="sym-853138"></a>

## UCameraCalibrationSubsystem::GetCameraCalibrationSteps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 190 · function

```
TArray<FName> UCameraCalibrationSubsystem::GetCameraCalibrationSteps() const
```

AST · строки 190–195

```
192 Объявляет — TArray<FName> OutKeys;
193 Вызывает CameraCalibrationStepsMap.GetKeys(OutKeys)
194 Возвращает OutKeys
```

<a id="sym-853139"></a>

## UCameraCalibrationSubsystem::SetLensDistortionSVEState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 197 · function

```
void UCameraCalibrationSubsystem::SetLensDistortionSVEState(ACameraActor * CameraActor,FDisplacementMapBlendingParams DistortionState,ULensDistortionModelHandlerBase * LensDistortionHandler,EDistortionRenderingMode InRenderingMode)
```

Передаёт управление SceneViewExtension->UpdateDistortionState_AnyThread с аргументами CameraActor, DistortionState, LensDistortionHandler, InRenderingMode. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает SceneViewExtension->UpdateDistortionState_AnyThread(CameraActor, DistortionState, LensDistortionHandler, InRenderingMode)
```

<a id="sym-853140"></a>

## UCameraCalibrationSubsystem::ClearLensDistortionSVEState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 202 · function

```
void UCameraCalibrationSubsystem::ClearLensDistortionSVEState(ACameraActor * CameraActor)
```

Передаёт управление SceneViewExtension->ClearDistortionState_AnyThread с аргументами CameraActor. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает SceneViewExtension->ClearDistortionState_AnyThread(CameraActor)
```

<a id="sym-853141"></a>

## UCameraCalibrationSubsystem::GetSceneViewExtension

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 207 · function

```
const TSharedPtr<FLensDistortionSceneViewExtension,ESPMode::ThreadSafe> & UCameraCalibrationSubsystem::GetSceneViewExtension() const
```

Границы Ctags · строки 207–210

```
209 Возвращает SceneViewExtension
```

<a id="sym-853142"></a>

## UCameraCalibrationSubsystem::SetCharucoBoardTextureGenerator

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 212 · function

```
void UCameraCalibrationSubsystem::SetCharucoBoardTextureGenerator(FGenerateCharucoBoardDelegate InDelegate)
```

Выполняет присваивание CharucoBoardTextureGenerator из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–215

```
214 Записывает в CharucoBoardTextureGenerator значение InDelegate
```

<a id="sym-853143"></a>

## UCameraCalibrationSubsystem::GenerateCharucoBoardTexture

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 217 · function

```
UTexture2D * UCameraCalibrationSubsystem::GenerateCharucoBoardTexture(const FCharucoBoardConfigShadow & BoardConfig,FIntPoint ImageSize,int32 MarginSize)
```

AST · строки 217–228

```
219 Если (CharucoBoardTextureGenerator.IsBound())
221   Возвращает CharucoBoardTextureGenerator.Execute(BoardConfig, ImageSize, MarginSize)
223 Иначе
225   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "Charuco board texture generator not registered. OpenCV dependency may not be available.")
226   Возвращает nullptr
```

<a id="sym-853144"></a>

## UCameraCalibrationSubsystem::Initialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 230 · function

```
void UCameraCalibrationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 230–279

```
232 Вызывает Super::Initialize(Collection)
234 Записывает в SceneViewExtension значение FSceneViewExtensions::NewExtension<FLensDistortionSceneViewExtension>()
236 Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda([&]() { // Find Image Center Algos { TArray<TSubclassOf<UCameraImageCenterAlgo>> Algos; for (TObjectIterator<UClass> AlgoIt; AlgoIt; ++AlgoIt) { if (AlgoIt->IsChildOf(UCameraImageCenterAlgo::StaticClass()) && !AlgoIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated)) { const UCameraImageCenterAlgo* Algo = CastChecked<UCameraImageCenterAlgo>(AlgoIt->GetDefaultObject()); CameraImageCenterAlgosMap.Add(Algo->FriendlyName(), TSubclassOf<UCameraImageCenterAlgo>(*AlgoIt)); } } } // Find Nodal Offset Algos { TArray<TSubclassOf<UCameraNodalOffsetAlgo>> Algos; for (TObjectIterator<UClass> AlgoIt; AlgoIt; ++AlgoIt) { if (AlgoIt->IsChildOf(UCameraNodalOffsetAlgo::StaticClass()) && !AlgoIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated)) { const UCameraNodalOffsetAlgo* Algo = CastChecked<UCameraNodalOffsetAlgo>(AlgoIt->GetDefaultObject()); CameraNodalOffsetAlgosMap.Add(Algo->FriendlyName(), TSubclassOf<UCameraNodalOffsetAlgo>(*AlgoIt)); } } } // Find Calibration Steps { TArray<TSubclassOf<UCameraCalibrationStep>> Steps; for (TObjectIterator<UClass> StepIt; StepIt; ++StepIt) { if (StepIt->IsChildOf(UCameraCalibrationStep::StaticClass()) && !StepIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated)) { CameraCalibrationStepsMap.Add(StepIt->GetFName(), TSubclassOf<UCameraCalibrationStep>(*StepIt)); } } } })
```

<a id="sym-853145"></a>

## UCameraCalibrationSubsystem::Initialize::__anon46aba0800102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 237 · function

```
UCameraCalibrationSubsystem::Initialize::__anon46aba0800102()
```

Лямбда AST · строки 237–278

```
236 Захват лямбды — [&]
240 Объявляет — TArray<TSubclassOf<UCameraImageCenterAlgo>> Algos;
242 Цикл — for (TObjectIterator<UClass> AlgoIt; AlgoIt; ++AlgoIt)
244   Если (AlgoIt->IsChildOf(UCameraImageCenterAlgo::StaticClass()) && !AlgoIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
246     Объявляет — const UCameraImageCenterAlgo* Algo = CastChecked<UCameraImageCenterAlgo>(AlgoIt->GetDefaultObject());
247     Вызывает CameraImageCenterAlgosMap.Add(Algo->FriendlyName(), TSubclassOf<UCameraImageCenterAlgo>(*AlgoIt))
254 Объявляет — TArray<TSubclassOf<UCameraNodalOffsetAlgo>> Algos;
256 Цикл — for (TObjectIterator<UClass> AlgoIt; AlgoIt; ++AlgoIt)
258   Если (AlgoIt->IsChildOf(UCameraNodalOffsetAlgo::StaticClass()) && !AlgoIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
260     Объявляет — const UCameraNodalOffsetAlgo* Algo = CastChecked<UCameraNodalOffsetAlgo>(AlgoIt->GetDefaultObject());
261     Вызывает CameraNodalOffsetAlgosMap.Add(Algo->FriendlyName(), TSubclassOf<UCameraNodalOffsetAlgo>(*AlgoIt))
268 Объявляет — TArray<TSubclassOf<UCameraCalibrationStep>> Steps;
270 Цикл — for (TObjectIterator<UClass> StepIt; StepIt; ++StepIt)
272   Если (StepIt->IsChildOf(UCameraCalibrationStep::StaticClass()) && !StepIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
274     Вызывает CameraCalibrationStepsMap.Add(StepIt->GetFName(), TSubclassOf<UCameraCalibrationStep>(*StepIt))
```

<a id="sym-853146"></a>

## UCameraCalibrationSubsystem::Deinitialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationSubsystem.cpp, строка 281 · function

```
void UCameraCalibrationSubsystem::Deinitialize()
```

AST · строки 281–297

```
283 Вызывает SceneViewExtension.Reset()
284 Записывает в SceneViewExtension значение nullptr
286 Вызывает LensModelMap.Empty(0)
287 Вызывает CameraImageCenterAlgosMap.Empty(0)
288 Вызывает CameraNodalOffsetAlgosMap.Empty(0)
289 Вызывает CameraCalibrationStepsMap.Empty(0)
291 Если (PostEngineInitHandle.IsValid())
293   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
296 Вызывает Super::Deinitialize()
```

<a id="sym-853147"></a>

## FCameraCalibrationUtils::IsNearlyEqual

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/CameraCalibrationUtils.cpp, строка 8 · function

```
bool FCameraCalibrationUtils::IsNearlyEqual(const FTransform & A,const FTransform & B,float MaxLocationDelta,float MaxAngleDeltaDegrees)
```

AST · строки 8–29

```
12 Объявляет — const float LocationDeltaInCm = (B.GetLocation() - A.GetLocation()).Size();
14 Если (LocationDeltaInCm > MaxLocationDelta)
16   Возвращает false
21 Объявляет — const float AngularDistanceRadians = FMath::Abs(A.GetRotation().AngularDistance(B.GetRotation()));
23 Если (AngularDistanceRadians > FMath::DegreesToRadians(MaxAngleDeltaDegrees))
25   Возвращает false
28 Возвращает true
```

<a id="sym-853148"></a>

## FUndistortImagePointsCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/DistortionRenderingUtils.cpp, строка 20 · prototype

```
FUndistortImagePointsCS::DECLARE_GLOBAL_SHADER(FUndistortImagePointsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853149"></a>

## FUndistortImagePointsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/DistortionRenderingUtils.cpp, строка 22 · prototype

```
FUndistortImagePointsCS::SHADER_USE_PARAMETER_STRUCT(FUndistortImagePointsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853150"></a>

## FUndistortImagePointsCS::ShouldCompilePermutation

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/DistortionRenderingUtils.cpp, строка 33 · function

```
bool FUndistortImagePointsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 33–36

```
35 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-853151"></a>

## DistortionRenderingUtils::UndistortImagePoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/DistortionRenderingUtils.cpp, строка 44 · function

```
void DistortionRenderingUtils::UndistortImagePoints(UTextureRenderTarget2D * DistortionMap,TArray<FVector2D> ImagePoints,TArray<FVector2D> & OutUndistortedPoints)
```

AST · строки 44–63

```
47 Объявляет — TArray<FVector2f> ImagePointsFloat;
48 Вызывает ImagePointsFloat.Reserve(ImagePoints.Num())
49 Перебор — for (FVector2D Point : ImagePoints)
51   Вызывает ImagePointsFloat.Add(FVector2f(Point.X, Point.Y))
54 Объявляет — TArray<FVector2f> UndistortedPointsFloat;
55 Вызывает UndistortImagePoints(DistortionMap, ImagePointsFloat, UndistortedPointsFloat)
58 Вызывает OutUndistortedPoints.Reserve(UndistortedPointsFloat.Num())
59 Перебор — for (FVector2f Point : UndistortedPointsFloat)
61   Вызывает OutUndistortedPoints.Add(FVector2D(Point.X, Point.Y))
```

<a id="sym-853152"></a>

## DistortionRenderingUtils::UndistortImagePoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/DistortionRenderingUtils.cpp, строка 65 · function

```
void DistortionRenderingUtils::UndistortImagePoints(UTextureRenderTarget2D * DistortionMap,TArray<FVector2f> ImagePoints,TArray<FVector2f> & OutUndistortedPoints)
```

AST · строки 65–144

```
67 Если ((DistortionMap == nullptr) || (ImagePoints.Num() < 1))
69   Завершает вызов без значения
72 Объявляет — const int32 NumPoints = ImagePoints.Num();
73 Объявляет — const FTextureRenderTargetResource* const DistortionMapResource = DistortionMap->GameThread_GetRenderTargetResource();
76 Вызывает OutUndistortedPoints.SetNum(NumPoints)
78 Вызывает ENQUEUE_RENDER_COMMAND(DistortionRenderingUtils_UndistortImagePoints)( [DistortionMapResource, NumPoints, Points = MoveTemp(ImagePoints), &OutUndistortedPoints](FRHICommandListImmediate& RHICmdList) { // Set up parameters FUndistortImagePointsCS::FParameters Parameters; Parameters.DistortionMap = DistortionMapResource->TextureRHI; Parameters.DistortionMapSampler = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI(); TResourceArray<FVector2f> EmptyBuffer; EmptyBuffer.AddZeroed(NumPoints); const uint32 BufferSize = sizeof(FVector2f) * NumPoints; // Create an SRV for the input buffer of image points FBufferRHIRef InputPointsBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("ImagePointsInitialData"), EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource, MakeConstArrayView(Points) ); FShaderResourceViewRHIRef InputPointsSRV = RHICmdList.CreateShaderResourceView(InputPointsBuffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(InputPointsBuffer)); Parameters.InputPoints = InputPointsSRV; // Create a RWBuffer to use as a UAV for the output buffer of undistorted points FRWBuffer UndistortedPointsBuffer; UndistortedPointsBuffer.Initialize(RHICmdList, TEXT("UndistortedPointsBuffer"), sizeof(FVector2f), NumPoints, PF_G32R32F, ERHIAccess::UAVCompute, BUF_SourceCopy | BUF_UnorderedAccess, &EmptyBuffer); Parameters.UndistortedPoints = UndistortedPointsBuffer.UAV; // Dispatch compute shader TShaderMapRef<FUndistortImagePointsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel)); FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumPoints, 1, 1)); // Copy the undistorted points buffer to a staging buffer to read it back on the CPU RHICmdList.Transition(FRHITransitionInfo(UndistortedPointsBuffer.UAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc)); FStagingBufferRHIRef DestinationStagingBuffer = RHICreateStagingBuffer(); RHICmdList.CopyToStagingBuffer(UndistortedPointsBuffer.Buffer, DestinationStagingBuffer, 0, BufferSize); // Wait to ensure that the staging buffer is ready to read RHICmdList.SubmitAndBlockUntilGPUIdle(); // Copy data out of the staging buffer FVector2f* UndistortedPointData = static_cast<FVector2f*>(DestinationStagingBuffer->Lock(0, BufferSize)); if (UndistortedPointData) { for (int32 Index = 0; Index < NumPoints; ++Index) { OutUndistortedPoints[Index] = UndistortedPointData[Index]; } } else { UE_LOGF(LogCameraCalibrationCore, Warning, "DistortionRenderingUtils::UndistortImagePoints: Failed to read undistorted points from GPU, so filling with zeroes."); for (int32 Index = 0; Index < NumPoints; ++Index) { OutUndistortedPoints[Index] = FVector2f::ZeroVector; } } DestinationStagingBuffer->Unlock(); })
143 Вызывает FlushRenderingCommands()
```

<a id="sym-853153"></a>

## DistortionRenderingUtils::UndistortImagePoints::__anon210b11be0102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/DistortionRenderingUtils.cpp, строка 80 · function

```
DistortionRenderingUtils::UndistortImagePoints::__anon210b11be0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 80–140

```
79 Захват лямбды — [DistortionMapResource, NumPoints, Points = MoveTemp(ImagePoints), &OutUndistortedPoints]
82 Объявляет — FUndistortImagePointsCS::FParameters Parameters;
83 Записывает в Parameters.DistortionMap значение DistortionMapResource->TextureRHI
84 Записывает в Parameters.DistortionMapSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
86 Объявляет — TResourceArray<FVector2f> EmptyBuffer;
87 Вызывает EmptyBuffer.AddZeroed(NumPoints)
89 Объявляет — const uint32 BufferSize = sizeof(FVector2f) * NumPoints;
92 Объявляет — FBufferRHIRef InputPointsBuffer = UE::RHIResourceUtils::CreateBufferFromArray( RHICmdList, TEXT("ImagePointsInitialData"), EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource, MakeConstArrayView(Points) );
99 Объявляет — FShaderResourceViewRHIRef InputPointsSRV = RHICmdList.CreateShaderResourceView(InputPointsBuffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(InputPointsBuffer));
100 Записывает в Parameters.InputPoints значение InputPointsSRV
103 Объявляет — FRWBuffer UndistortedPointsBuffer;
104 Вызывает UndistortedPointsBuffer.Initialize(RHICmdList, TEXT("UndistortedPointsBuffer"), sizeof(FVector2f), NumPoints, PF_G32R32F, ERHIAccess::UAVCompute, BUF_SourceCopy | BUF_UnorderedAccess, &EmptyBuffer)
105 Записывает в Parameters.UndistortedPoints значение UndistortedPointsBuffer.UAV
108 Объявляет — TShaderMapRef<FUndistortImagePointsCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
109 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(NumPoints, 1, 1))
112 Вызывает RHICmdList.Transition(FRHITransitionInfo(UndistortedPointsBuffer.UAV, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
113 Объявляет — FStagingBufferRHIRef DestinationStagingBuffer = RHICreateStagingBuffer();
114 Вызывает RHICmdList.CopyToStagingBuffer(UndistortedPointsBuffer.Buffer, DestinationStagingBuffer, 0, BufferSize)
117 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
120 Объявляет — FVector2f* UndistortedPointData = static_cast<FVector2f*>(DestinationStagingBuffer->Lock(0, BufferSize));
122 Если (UndistortedPointData)
124   Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
126     Записывает в OutUndistortedPoints[Index] значение UndistortedPointData[Index]
129 Иначе
131   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "DistortionRenderingUtils::UndistortImagePoints: Failed to read undistorted points from GPU, so filling with zeroes.")
133   Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
135     Записывает в OutUndistortedPoints[Index] значение FVector2f::ZeroVector
139 Вызывает DestinationStagingBuffer->Unlock()
```

<a id="sym-853154"></a>

## UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnInitialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/GameplayCameras/LensCalibrationCameraNode.cpp, строка 23 · prototype

```
void UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-853155"></a>

## UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnRun

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/GameplayCameras/LensCalibrationCameraNode.cpp, строка 24 · prototype

```
void UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0854.md#sym-853158)

<a id="sym-853156"></a>

## UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnAddReferencedObjects

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/GameplayCameras/LensCalibrationCameraNode.cpp, строка 25 · prototype

```
void UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0854.md#sym-853159)

<a id="sym-853157"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/GameplayCameras/LensCalibrationCameraNode.cpp, строка 33 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FLensCalibrationCameraNodeEvaluator)
```

Границы Ctags · строки 33–55

```
37 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
39 Объявляет — const ULensCalibrationCameraNode* LensCalibrationNode = GetCameraNodeAs<ULensCalibrationCameraNode>();
40 Если (LensCalibrationNode->LensFile)
42   Записывает в LensFile значение LensCalibrationNode->LensFile
44   Если (TSubclassOf<ULensDistortionModelHandlerBase> DistortionHandlerClass = ULensModel::GetHandlerClass(LensFile->LensInfo.LensModel))
46     Объявляет — UObject* OuterObject = Params.EvaluationContext->GetOwner();
47     Если (!OuterObject)
49       Записывает в OuterObject значение GetTransientPackage()
52     Записывает в DistortionHandler значение NewObject<ULensDistortionModelHandlerBase>(OuterObject, DistortionHandlerClass, NAME_None, RF_Transient)
```

<a id="sym-853158"></a>

## UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnRun

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/GameplayCameras/LensCalibrationCameraNode.cpp, строка 57 · function

```
void UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 57–110

```
59 Объявляет — FCameraPose& CameraPose = OutResult.CameraPose;
61 Объявляет — FVector2d SensorDimensions(CameraPose.GetSensorWidth(), CameraPose.GetSensorHeight());
62 Если (SensorDimensions.X <= 0.f || SensorDimensions.Y <= 0.f)
65   Записывает в SensorDimensions значение LensFile->LensInfo.SensorDimensions
68 Объявляет — float FocalLength = CameraPose.GetFocalLength();
69 Если (FocalLength <= 0.f)
74   Вызывает ensure(CameraPose.GetFieldOfView() > 0.f)
76   Записывает в FocalLength значение 0.5f * SensorDimensions.X / FMath::Tan(FMath::DegreesToRadians(0.5f * CameraPose.GetFieldOfView()))
80 Если (LensFile)
82   Объявляет — FFocalLengthInfo FocalLengthInfo;
83   Если (LensFile->EvaluateFocalLength(CameraPose.GetFocusDistance(), FocalLength, FocalLengthInfo))
86     Объявляет — const float InterpolatedFocalLength = FocalLengthInfo.FxFy.X * SensorDimensions.X;
87     Если (InterpolatedFocalLength > 0.f)
89       Вызывает CameraPose.SetFocalLength(InterpolatedFocalLength)
95 Если (DistortionHandler)
97   Если (LensFile->EvaluateDistortionData(CameraPose.GetFocusDistance(), FocalLength, SensorDimensions, DistortionHandler))
99     Объявляет — FPostProcessSettings& PostProcessSettings = OutResult.PostProcessSettings.Get();
100     Вызывает PostProcessSettings.AddBlendable(DistortionHandler->GetDistortionMID(), 1.0f)
104     Объявляет — const float DistortionOverscan = FMath::Clamp(DistortionHandler->GetOverscanFactor() - 1.0f, 0.0f, 1.0f);
107     Вызывает CameraPose.SetOverscan(DistortionOverscan)
```

<a id="sym-853159"></a>

## UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnAddReferencedObjects

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/GameplayCameras/LensCalibrationCameraNode.cpp, строка 112 · function

```
void UE::Cameras::FLensCalibrationCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 112–116

```
114 Вызывает Collector.AddReferencedObject(LensFile)
115 Вызывает Collector.AddReferencedObject(DistortionHandler)
```

<a id="sym-853160"></a>

## ULensCalibrationCameraNode::OnBuildEvaluator

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/GameplayCameras/LensCalibrationCameraNode.cpp, строка 120 · function

```
FCameraNodeEvaluatorPtr ULensCalibrationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 120–124

```
122 Объявляет — using namespace UE::Cameras;
123 Возвращает Builder.BuildEvaluator<FLensCalibrationCameraNodeEvaluator>()
```

<a id="sym-853161"></a>

## FLensDistortionState::operator ==

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 13 · function

```
bool FLensDistortionState::operator ==(const FLensDistortionState & Other) const
```

AST · строки 13–18

```
15 Возвращает ((DistortionInfo.Parameters == Other.DistortionInfo.Parameters) && (FocalLengthInfo.FxFy == Other.FocalLengthInfo.FxFy) && (ImageCenter.PrincipalPoint == Other.ImageCenter.PrincipalPoint))
```

<a id="sym-853162"></a>

## ULensDistortionModelHandlerBase::ULensDistortionModelHandlerBase

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 20 · function

```
ULensDistortionModelHandlerBase::ULensDistortionModelHandlerBase()
```

AST · строки 20–28

```
22 Если (!HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
24   Ветка препроцессора — #if WITH_EDITOR
25     Вызывает GetMutableDefault<UCameraCalibrationSettings>()->OnDisplacementMapResolutionChanged().AddUObject(this, &ULensDistortionModelHandlerBase::CreateDisplacementMaps)
```

<a id="sym-853163"></a>

## ULensDistortionModelHandlerBase::GetPreferredRenderingMode

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 30 · function

```
EDistortionRenderingMode ULensDistortionModelHandlerBase::GetPreferredRenderingMode() const
```

AST · строки 30–34

```
33 Возвращает IsForwardDistorting() ? EDistortionRenderingMode::TemporalSuperResolution : EDistortionRenderingMode::PassAfterTonemap
```

<a id="sym-853164"></a>

## ULensDistortionModelHandlerBase::IsModelSupported

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 36 · function

```
bool ULensDistortionModelHandlerBase::IsModelSupported(const TSubclassOf<ULensModel> & ModelToSupport) const
```

AST · строки 36–39

```
38 Возвращает (LensModelClass == ModelToSupport)
```

<a id="sym-853165"></a>

## ULensDistortionModelHandlerBase::SetDistortionState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 41 · function

```
void ULensDistortionModelHandlerBase::SetDistortionState(const FLensDistortionState & InNewState)
```

AST · строки 41–51

```
44 Если (CurrentState != InNewState)
46   Записывает в CurrentState значение InNewState
47   Вызывает InterpretDistortionParameters()
49   Записывает в bIsDirty значение true
```

<a id="sym-853166"></a>

## ULensDistortionModelHandlerBase::SetCameraFilmback

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 53 · function

```
void ULensDistortionModelHandlerBase::SetCameraFilmback(const FCameraFilmbackSettings & InCameraFilmback)
```

AST · строки 53–62

```
55 Если (CameraFilmback != InCameraFilmback)
57   Записывает в CameraFilmback значение InCameraFilmback
58   Вызывает InterpretDistortionParameters()
60   Записывает в bIsDirty значение true
```

<a id="sym-853167"></a>

## ULensDistortionModelHandlerBase::PostInitProperties

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 64 · function

```
void ULensDistortionModelHandlerBase::PostInitProperties()
```

AST · строки 64–84

```
66 Вызывает Super::PostInitProperties()
69 Если (!GetClass()->HasAnyClassFlags(CLASS_Abstract))
71   Вызывает InitializeHandler()
74 Если (!HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
76   Если (LensModelClass)
78     Вызывает LensModelClass->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(CurrentState.DistortionInfo.Parameters)
81   Объявляет — const FIntPoint DisplacementMapResolution = GetDefault<UCameraCalibrationSettings>()->GetDisplacementMapResolution();
82   Вызывает CreateDisplacementMaps(DisplacementMapResolution)
```

<a id="sym-853168"></a>

## ULensDistortionModelHandlerBase::CreateDisplacementMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 86 · function

```
void ULensDistortionModelHandlerBase::CreateDisplacementMaps(const FIntPoint DisplacementMapResolution)
```

AST · строки 86–114

```
89 Объявляет — const auto SetupDisplacementMap = [this, DisplacementMapResolution](UTextureRenderTarget2D* const DisplacementMap) { DisplacementMap->RenderTargetFormat = ETextureRenderTargetFormat::RTF_RG16f; DisplacementMap->ClearColor = FLinearColor::Black; DisplacementMap->Filter = TF_Bilinear; DisplacementMap->AddressX = TA_Clamp; DisplacementMap->AddressY = TA_Clamp; DisplacementMap->bAutoGenerateMips = false; DisplacementMap->InitAutoFormat(DisplacementMapResolution.X, DisplacementMapResolution.Y); DisplacementMap->UpdateResourceImmediate(true); };
102 Записывает в UndistortionDisplacementMapRT значение NewObject<UTextureRenderTarget2D>(this, MakeUniqueObjectName(this, UTextureRenderTarget2D::StaticClass(), TEXT("UndistortionDisplacementMapRT")))
103 Вызывает SetupDisplacementMap(UndistortionDisplacementMapRT)
106 Записывает в DistortionDisplacementMapRT значение NewObject<UTextureRenderTarget2D>(this, MakeUniqueObjectName(this, UTextureRenderTarget2D::StaticClass(), TEXT("DistortionDisplacementMapRT")))
107 Вызывает SetupDisplacementMap(DistortionDisplacementMapRT)
109 Если (DistortionPostProcessMID)
111   Вызывает DistortionPostProcessMID->SetTextureParameterValue("UndistortionDisplacementMap", UndistortionDisplacementMapRT)
112   Вызывает DistortionPostProcessMID->SetTextureParameterValue("DistortionDisplacementMap", DistortionDisplacementMapRT)
```

<a id="sym-853169"></a>

## ULensDistortionModelHandlerBase::CreateDisplacementMaps::__anon8fee1c6b0102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 90 · function

```
ULensDistortionModelHandlerBase::CreateDisplacementMaps::__anon8fee1c6b0102(UTextureRenderTarget2D* const DisplacementMap)
```

Лямбда AST · строки 90–99

```
89 Захват лямбды — [this, DisplacementMapResolution]
91 Записывает в DisplacementMap->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RG16f
92 Записывает в DisplacementMap->ClearColor значение FLinearColor::Black
93 Записывает в DisplacementMap->Filter значение TF_Bilinear
94 Записывает в DisplacementMap->AddressX значение TA_Clamp
95 Записывает в DisplacementMap->AddressY значение TA_Clamp
96 Записывает в DisplacementMap->bAutoGenerateMips значение false
97 Вызывает DisplacementMap->InitAutoFormat(DisplacementMapResolution.X, DisplacementMapResolution.Y)
98 Вызывает DisplacementMap->UpdateResourceImmediate(true)
```

<a id="sym-853170"></a>

## ULensDistortionModelHandlerBase::PostEditChangeChainProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 117 · function

```
void ULensDistortionModelHandlerBase::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 117–133

```
119 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName();
120 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(ULensDistortionModelHandlerBase, CurrentState))
123   Если (!DistortionPostProcessMID || !UndistortionDisplacementMapMID || !DistortionDisplacementMapMID)
125     Вызывает InitDistortionMaterials()
128   Записывает в bIsDirty значение true
129   Вызывает InterpretDistortionParameters()
130   Вызывает SetOverscanFactor(ComputeOverscanFactor())
131   Вызывает ProcessCurrentDistortion()
```

<a id="sym-853171"></a>

## ULensDistortionModelHandlerBase::SetOverscanFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 136 · function

```
void ULensDistortionModelHandlerBase::SetOverscanFactor(float InOverscanFactor)
```

AST · строки 136–148

```
138 Если (!DistortionPostProcessMID || !UndistortionDisplacementMapMID || !DistortionDisplacementMapMID)
140   Вызывает InitDistortionMaterials()
143 Записывает в OverscanFactor значение InOverscanFactor
144 Если (DistortionPostProcessMID)
146   Вызывает DistortionPostProcessMID->SetScalarParameterValue("overscan_factor", OverscanFactor)
```

<a id="sym-853172"></a>

## ULensDistortionModelHandlerBase::ComputeOverscanFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 150 · function

```
float ULensDistortionModelHandlerBase::ComputeOverscanFactor() const
```

AST · строки 150–191

```
161 Объявляет — const TArray<FVector2D> DistortedUVs = { FVector2D(0.0f, 0.0f), FVector2D(0.5f, 0.0f), FVector2D(1.0f, 0.0f), FVector2D(1.0f, 0.5f), FVector2D(1.0f, 1.0f), FVector2D(0.5f, 1.0f), FVector2D(0.0f, 1.0f), FVector2D(0.0f, 0.5f) };
173 Объявляет — TArray<float> OverscanFactors;
174 Вызывает OverscanFactors.Reserve(DistortedUVs.Num())
175 Перебор — for (const FVector2D& DistortedUV : DistortedUVs)
177   Объявляет — const FVector2D UndistortedUV = ComputeUndistortedUV(DistortedUV);
178   Объявляет — const float OverscanX = (DistortedUV.X != 0.5f) ? (UndistortedUV.X - 0.5f) / (DistortedUV.X - 0.5f) : 1.0f;
179   Объявляет — const float OverscanY = (DistortedUV.Y != 0.5f) ? (UndistortedUV.Y - 0.5f) / (DistortedUV.Y - 0.5f) : 1.0f;
180   Вызывает OverscanFactors.Add(FMath::Max(OverscanX, OverscanY))
183 Объявляет — float NewOverscan = 1.0f;
184 Объявляет — float* MaxOverscanFactor = Algo::MaxElement(OverscanFactors);
185 Если (MaxOverscanFactor != nullptr)
187   Записывает в NewOverscan значение FMath::Max(*MaxOverscanFactor, 1.0f)
190 Возвращает NewOverscan
```

<a id="sym-853173"></a>

## ULensDistortionModelHandlerBase::ComputeInverseOverscanFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 193 · function

```
float ULensDistortionModelHandlerBase::ComputeInverseOverscanFactor() const
```

AST · строки 193–234

```
204 Объявляет — const TArray<FVector2D> UndistortedUVs = { FVector2D(0.0f, 0.0f), FVector2D(0.5f, 0.0f), FVector2D(1.0f, 0.0f), FVector2D(1.0f, 0.5f), FVector2D(1.0f, 1.0f), FVector2D(0.5f, 1.0f), FVector2D(0.0f, 1.0f), FVector2D(0.0f, 0.5f) };
216 Объявляет — TArray<float> OverscanFactors;
217 Вызывает OverscanFactors.Reserve(UndistortedUVs.Num())
218 Перебор — for (const FVector2D& UndistortedUV : UndistortedUVs)
220   Объявляет — const FVector2D DistortedUV = ComputeDistortedUV(UndistortedUV);
221   Объявляет — const float OverscanX = (UndistortedUV.X != 0.5f) ? (DistortedUV.X - 0.5f) / (UndistortedUV.X - 0.5f) : 1.0f;
222   Объявляет — const float OverscanY = (UndistortedUV.Y != 0.5f) ? (DistortedUV.Y - 0.5f) / (UndistortedUV.Y - 0.5f) : 1.0f;
223   Вызывает OverscanFactors.Add(FMath::Max(OverscanX, OverscanY))
226 Объявляет — float NewOverscan = 1.0f;
227 Объявляет — float* MaxOverscanFactor = Algo::MaxElement(OverscanFactors);
228 Если (MaxOverscanFactor != nullptr)
230   Записывает в NewOverscan значение FMath::Max(*MaxOverscanFactor, 1.0f)
233 Возвращает NewOverscan
```

<a id="sym-853174"></a>

## ULensDistortionModelHandlerBase::GetDistortedUVs

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 236 · function

```
TArray<FVector2D> ULensDistortionModelHandlerBase::GetDistortedUVs(TConstArrayView<FVector2D> UndistortedUVs) const
```

AST · строки 236–246

```
238 Объявляет — TArray<FVector2D> DistortedUVs;
239 Вызывает DistortedUVs.Reserve(UndistortedUVs.Num())
240 Перебор — for (const FVector2D& UndistortedUV : UndistortedUVs)
242   Объявляет — const FVector2D DistortedUV = ComputeDistortedUV(UndistortedUV);
243   Вызывает DistortedUVs.Add(DistortedUV)
245 Возвращает DistortedUVs
```

<a id="sym-853175"></a>

## ULensDistortionModelHandlerBase::DrawUndistortionDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 248 · function

```
bool ULensDistortionModelHandlerBase::DrawUndistortionDisplacementMap(UTextureRenderTarget2D * DestinationTexture)
```

AST · строки 248–266

```
250 Если (DestinationTexture == nullptr)
252   Возвращает false
255 Если (!DistortionPostProcessMID || !UndistortionDisplacementMapMID)
257   Вызывает InitDistortionMaterials()
260 Вызывает UpdateMaterialParameters()
263 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, DestinationTexture, UndistortionDisplacementMapMID)
265 Возвращает true
```

<a id="sym-853176"></a>

## ULensDistortionModelHandlerBase::DrawDistortionDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 268 · function

```
bool ULensDistortionModelHandlerBase::DrawDistortionDisplacementMap(UTextureRenderTarget2D * DestinationTexture)
```

AST · строки 268–286

```
270 Если (DestinationTexture == nullptr)
272   Возвращает false
275 Если (!DistortionPostProcessMID || !DistortionDisplacementMapMID)
277   Вызывает InitDistortionMaterials()
280 Вызывает UpdateMaterialParameters()
283 Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, DestinationTexture, DistortionDisplacementMapMID)
285 Возвращает true
```

<a id="sym-853177"></a>

## ULensDistortionModelHandlerBase::IsDisplacementMapMaterialReady

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 288 · function

```
bool ULensDistortionModelHandlerBase::IsDisplacementMapMaterialReady(UMaterialInstanceDynamic * MID)
```

AST · строки 288–307

```
290 Объявляет — EShaderPlatform ShaderPlatform = GetWorld() ? GetFeatureLevelShaderPlatform_Checked(GetWorld()->GetFeatureLevel()) : GMaxRHIShaderPlatform;
292 Если (FMaterialResource* MaterialResource = MID->GetMaterialResource(ShaderPlatform))
294   Если (MaterialResource->IsGameThreadShaderMapComplete())
296     Возвращает true
299   Ветка препроцессора — #if WITH_EDITOR
300     Вызывает MaterialResource->SubmitCompileJobs_GameThread(EShaderCompileJobPriority::ForceLocal)
303   Возвращает MaterialResource->IsGameThreadShaderMapComplete()
306 Возвращает false
```

<a id="sym-853178"></a>

## ULensDistortionModelHandlerBase::ProcessCurrentDistortion

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionModelHandlerBase.cpp, строка 309 · function

```
void ULensDistortionModelHandlerBase::ProcessCurrentDistortion()
```

AST · строки 309–352

```
311 Объявляет — bool bAreMaterialsReady = true;
312 Если (!UndistortionDisplacementMapMID || !DistortionDisplacementMapMID)
314   Вызывает InitDistortionMaterials()
317 Если (UndistortionDisplacementMapMID && !IsDisplacementMapMaterialReady(UndistortionDisplacementMapMID))
319   Записывает в bAreMaterialsReady значение false
322 Если (DistortionDisplacementMapMID && !IsDisplacementMapMaterialReady(DistortionDisplacementMapMID))
324   Записывает в bAreMaterialsReady значение false
327 Если (!bAreMaterialsReady)
329   Завершает вызов без значения
332 Если (bIsDirty)
334   Записывает в bIsDirty значение false
336   Вызывает InterpretDistortionParameters()
338   Вызывает UpdateMaterialParameters()
341   Если (UndistortionDisplacementMapMID)
343     Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, UndistortionDisplacementMapRT, UndistortionDisplacementMapMID)
347   Если (DistortionDisplacementMapMID)
349     Вызывает UKismetRenderingLibrary::DrawMaterialToRenderTarget(this, DistortionDisplacementMapRT, DistortionDisplacementMapMID)
```

<a id="sym-853179"></a>

## FLensDistortionSceneViewExtension::FLensDistortionSceneViewExtension

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 30 · function

```
FLensDistortionSceneViewExtension::FLensDistortionSceneViewExtension(const FAutoRegister & AutoRegister)
```

AST · строки 30–33

```
31 Инициализирует — : FSceneViewExtensionBase(AutoRegister)
32 Пустое тело функции.
```

<a id="sym-853180"></a>

## FLensDistortionSceneViewExtension::UpdateDistortionState_AnyThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 35 · function

```
void FLensDistortionSceneViewExtension::UpdateDistortionState_AnyThread(ACameraActor * CameraActor,FDisplacementMapBlendingParams DistortionState,ULensDistortionModelHandlerBase * LensDistortionHandler,EDistortionRenderingMode InRenderingMode)
```

AST · строки 35–55

```
37 Объявляет — FScopeLock ScopeLock(&DistortionStateMapCriticalSection);
39 Объявляет — FCameraDistortionProxy CamProxy;
40 Записывает в CamProxy.Params значение DistortionState
41 Записывает в CamProxy.LensDistortionHandler значение LensDistortionHandler
42 Записывает в CamProxy.RenderingMode значение InRenderingMode
44 Если (UCameraComponent* Component = CameraActor->GetCameraComponent())
46   Записывает в CamProxy.CameraOverscan значение Component->Overscan + 1.0f
48   Если (UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(Component))
50     Записывает в CamProxy.FilmbackSettings значение CineCameraComponent->Filmback
54 Вызывает DistortionStateMap.Add(CameraActor->GetUniqueID(), MoveTemp(CamProxy))
```

<a id="sym-853181"></a>

## FLensDistortionSceneViewExtension::HasDistortionState_AnyThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 57 · function

```
bool FLensDistortionSceneViewExtension::HasDistortionState_AnyThread() const
```

AST · строки 57–61

```
59 Объявляет — FScopeLock ScopeLock(&DistortionStateMapCriticalSection);
60 Возвращает DistortionStateMap.Num() > 0
```

<a id="sym-853182"></a>

## FLensDistortionSceneViewExtension::GetRenderingMode_AnyThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 63 · function

```
TOptional<EDistortionRenderingMode> FLensDistortionSceneViewExtension::GetRenderingMode_AnyThread(uint32 InViewActorID) const
```

AST · строки 63–72

```
65 Объявляет — FScopeLock ScopeLock(&DistortionStateMapCriticalSection);
66 Если (const FCameraDistortionProxy* Proxy = DistortionStateMap.Find(InViewActorID))
68   Возвращает Proxy->RenderingMode
71 Возвращает {}
```

<a id="sym-853183"></a>

## FLensDistortionSceneViewExtension::ClearDistortionState_AnyThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 74 · function

```
void FLensDistortionSceneViewExtension::ClearDistortionState_AnyThread(ACameraActor * CameraActor)
```

AST · строки 74–78

```
76 Объявляет — FScopeLock ScopeLock(&DistortionStateMapCriticalSection);
77 Вызывает DistortionStateMap.Remove(CameraActor->GetUniqueID())
```

<a id="sym-853184"></a>

## FBlendDistortionDisplacementMapCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 83 · prototype

```
FBlendDistortionDisplacementMapCS::DECLARE_GLOBAL_SHADER(FBlendDistortionDisplacementMapCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853185"></a>

## FBlendDistortionDisplacementMapCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 84 · prototype

```
FBlendDistortionDisplacementMapCS::SHADER_USE_PARAMETER_STRUCT(FBlendDistortionDisplacementMapCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853186"></a>

## FBlendDistortionDisplacementMapCS::SHADER_PARAMETER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 90 · function

```
FParameters, FBlendDistortionDisplacementMapCS::SHADER_PARAMETER(FVector2f,ThreadIdToUV)
```

Границы Ctags · строки 90–107

```
106 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-853187"></a>

## FCropDistortionDisplacementMapCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 114 · prototype

```
FCropDistortionDisplacementMapCS::DECLARE_GLOBAL_SHADER(FCropDistortionDisplacementMapCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853188"></a>

## FCropDistortionDisplacementMapCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 115 · prototype

```
FCropDistortionDisplacementMapCS::SHADER_USE_PARAMETER_STRUCT(FCropDistortionDisplacementMapCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853189"></a>

## FInvertDisplacementVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 139 · prototype

```
FInvertDisplacementVS::DECLARE_GLOBAL_SHADER(FInvertDisplacementVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853190"></a>

## FInvertDisplacementVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 140 · prototype

```
FInvertDisplacementVS::SHADER_USE_PARAMETER_STRUCT(FInvertDisplacementVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853191"></a>

## FInvertDisplacementPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 147 · prototype

```
FInvertDisplacementPS::DECLARE_GLOBAL_SHADER(FInvertDisplacementPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853192"></a>

## FInvertDisplacementPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 148 · prototype

```
FInvertDisplacementPS::SHADER_USE_PARAMETER_STRUCT(FInvertDisplacementPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853193"></a>

## FFillSTDisplacementMapVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 168 · prototype

```
FFillSTDisplacementMapVS::DECLARE_GLOBAL_SHADER(FFillSTDisplacementMapVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853194"></a>

## FFillSTDisplacementMapVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 169 · prototype

```
FFillSTDisplacementMapVS::SHADER_USE_PARAMETER_STRUCT(FFillSTDisplacementMapVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853195"></a>

## FFillSTDisplacementMapPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 176 · prototype

```
FFillSTDisplacementMapPS::DECLARE_GLOBAL_SHADER(FFillSTDisplacementMapPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853196"></a>

## FFillSTDisplacementMapPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 177 · prototype

```
FFillSTDisplacementMapPS::SHADER_USE_PARAMETER_STRUCT(FFillSTDisplacementMapPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853197"></a>

## FRecenterSTDisplacementMapPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 195 · prototype

```
FRecenterSTDisplacementMapPS::DECLARE_GLOBAL_SHADER(FRecenterSTDisplacementMapPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853198"></a>

## FRecenterSTDisplacementMapPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 196 · prototype

```
FRecenterSTDisplacementMapPS::SHADER_USE_PARAMETER_STRUCT(FRecenterSTDisplacementMapPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853199"></a>

## FLensDistortionSceneViewExtension::DrawDisplacementMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 202 · function

```
void FLensDistortionSceneViewExtension::DrawDisplacementMap_RenderThread(FRDGBuilder & GraphBuilder,const FLensDistortionState & CurrentState,ULensDistortionModelHandlerBase * ModelHandler,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMapWithOverscan) const
```

AST · строки 202–222

```
204 Если (CurrentState.DistortionInfo.Parameters.IsEmpty())
206   Записывает в OutDistortionMapWithOverscan значение GSystemTextures.GetBlackDummy(GraphBuilder)
207   Завершает вызов без значения
211 Если (!ModelHandler)
213   Вызывает UE_LOGF(LogTemp, Warning, "No model handler available in DrawDisplacementMap_RenderThread, using dummy texture")
214   Записывает в OutDistortionMapWithOverscan значение GSystemTextures.GetBlackDummy(GraphBuilder)
215   Завершает вызов без значения
218 Объявляет — FIntPoint DistortionMapResolution = OutDistortionMapWithOverscan->Desc.Extent;
221 Вызывает ModelHandler->ExecuteDistortionShader(GraphBuilder, CurrentState, InverseOverscan, CameraOverscan, SensorSize, OutDistortionMapWithOverscan)
```

<a id="sym-853200"></a>

## FLensDistortionSceneViewExtension::CropDisplacementMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 224 · function

```
void FLensDistortionSceneViewExtension::CropDisplacementMap_RenderThread(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InDistortionMapWithOverscan,FRDGTextureRef & OutDistortionMap) const
```

AST · строки 224–241

```
226 Объявляет — FCropDistortionDisplacementMapCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCropDistortionDisplacementMapCS::FParameters>();
228 Записывает в PassParameters->InDistortionMapWithOverscan значение GraphBuilder.CreateSRV(InDistortionMapWithOverscan)
229 Записывает в PassParameters->OutDistortionMap значение GraphBuilder.CreateUAV(OutDistortionMap)
231 Объявляет — FIntPoint LUTResolution = OutDistortionMap->Desc.Extent;
232 Записывает в PassParameters->OverscanOffset значение (InDistortionMapWithOverscan->Desc.Extent - OutDistortionMap->Desc.Extent) / 2
234 Объявляет — TShaderMapRef<FCropDistortionDisplacementMapCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
235 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CropDistortionDisplacementMap"), ComputeShader, PassParameters, FIntVector(FMath::DivideAndRoundUp(LUTResolution.X, 8), FMath::DivideAndRoundUp(LUTResolution.Y, 8), 1))
```

<a id="sym-853201"></a>

## FLensDistortionSceneViewExtension::BlendDisplacementMaps_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 243 · function

```
void FLensDistortionSceneViewExtension::BlendDisplacementMaps_RenderThread(FRDGBuilder & GraphBuilder,const FDisplacementMapBlendingParams & BlendState,ULensDistortionModelHandlerBase * ModelHandler,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMapWithOverscan) const
```

AST · строки 243–324

```
245 Объявляет — FBlendDistortionDisplacementMapCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FBlendDistortionDisplacementMapCS::FParameters>();
249 Объявляет — FRDGTextureRef Distortion1 = GraphBuilder.CreateTexture(OutDistortionMapWithOverscan->Desc, TEXT("DistortingDisplacement1"));
250 Вызывает DrawDisplacementMap_RenderThread(GraphBuilder, BlendState.States[0], ModelHandler, InverseOverscan, CameraOverscan, SensorSize, Distortion1)
251 Записывает в PassParameters->InputDistortionMap1 значение GraphBuilder.CreateSRV(Distortion1)
255 Если (BlendState.BlendType != EDisplacementMapBlendType::OneFocusOneZoom)
257   Объявляет — FRDGTextureRef Distortion2 = GraphBuilder.CreateTexture(OutDistortionMapWithOverscan->Desc, TEXT("DistortingDisplacement2"));
258   Вызывает DrawDisplacementMap_RenderThread(GraphBuilder, BlendState.States[1], ModelHandler, InverseOverscan, CameraOverscan, SensorSize, Distortion2)
259   Записывает в PassParameters->InputDistortionMap2 значение GraphBuilder.CreateSRV(Distortion2)
263 Если (BlendState.BlendType == EDisplacementMapBlendType::TwoFocusTwoZoom)
265   Объявляет — FRDGTextureRef Distortion3 = GraphBuilder.CreateTexture(OutDistortionMapWithOverscan->Desc, TEXT("DistortingDisplacement3"));
266   Объявляет — FRDGTextureRef Distortion4 = GraphBuilder.CreateTexture(OutDistortionMapWithOverscan->Desc, TEXT("DistortingDisplacement4"));
268   Вызывает DrawDisplacementMap_RenderThread(GraphBuilder, BlendState.States[2], ModelHandler, InverseOverscan, CameraOverscan, SensorSize, Distortion3)
269   Вызывает DrawDisplacementMap_RenderThread(GraphBuilder, BlendState.States[3], ModelHandler, InverseOverscan, CameraOverscan, SensorSize, Distortion4)
271   Записывает в PassParameters->InputDistortionMap3 значение GraphBuilder.CreateSRV(Distortion3)
272   Записывает в PassParameters->InputDistortionMap4 значение GraphBuilder.CreateSRV(Distortion4)
275 Записывает в PassParameters->OverscanDistortionMap значение GraphBuilder.CreateUAV(OutDistortionMapWithOverscan)
276 Записывает в PassParameters->SourceTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
278 Объявляет — const FIntPoint DistortionMapResolution = OutDistortionMapWithOverscan->Desc.Extent;
279 Записывает в PassParameters->ThreadIdToUV значение FVector2f(1.0f / DistortionMapResolution.X, 1.0f / DistortionMapResolution.Y)
281 Записывает в PassParameters->FxFyScale значение FVector2f(BlendState.FxFyScale)
284 Записывает в PassParameters->EvalFocus значение BlendState.EvalFocus
285 Записывает в PassParameters->EvalZoom значение BlendState.EvalZoom
287 Объявляет — FBlendDistortionDisplacementMapCS::FPermutationDomain PermutationVector;
288 Если (BlendState.BlendType == EDisplacementMapBlendType::OneFocusOneZoom)
290   Вызывает PermutationVector.Set<FBlendDistortionDisplacementMapCS::FBlendType>(0)
292 Иначе
292   Если (BlendState.BlendType == EDisplacementMapBlendType::TwoFocusOneZoom)
294     Вызывает PermutationVector.Set<FBlendDistortionDisplacementMapCS::FBlendType>(1)
295     Записывает в PassParameters->PatchCorners[0] значение BlendState.PatchCorners[0].ToVector()
296     Записывает в PassParameters->PatchCorners[1] значение BlendState.PatchCorners[1].ToVector()
297     Записывает в PassParameters->PatchCorners[2] значение FVector4f::Zero()
298     Записывает в PassParameters->PatchCorners[3] значение FVector4f::Zero()
300   Иначе
300     Если (BlendState.BlendType == EDisplacementMapBlendType::OneFocusTwoZoom)
302       Вызывает PermutationVector.Set<FBlendDistortionDisplacementMapCS::FBlendType>(2)
303       Записывает в PassParameters->PatchCorners[0] значение BlendState.PatchCorners[0].ToVector()
304       Записывает в PassParameters->PatchCorners[1] значение BlendState.PatchCorners[1].ToVector()
305       Записывает в PassParameters->PatchCorners[2] значение FVector4f::Zero()
306       Записывает в PassParameters->PatchCorners[3] значение FVector4f::Zero()
308     Иначе
308       Если (BlendState.BlendType == EDisplacementMapBlendType::TwoFocusTwoZoom)
310         Вызывает PermutationVector.Set<FBlendDistortionDisplacementMapCS::FBlendType>(3)
311         Записывает в PassParameters->PatchCorners[0] значение BlendState.PatchCorners[0].ToVector()
312         Записывает в PassParameters->PatchCorners[1] значение BlendState.PatchCorners[1].ToVector()
313         Записывает в PassParameters->PatchCorners[2] значение BlendState.PatchCorners[2].ToVector()
314         Записывает в PassParameters->PatchCorners[3] значение BlendState.PatchCorners[3].ToVector()
317 Объявляет — TShaderMapRef<FBlendDistortionDisplacementMapCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
318 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("BlendDistortionDisplacementMap"), ComputeShader, PassParameters, FIntVector(FMath::DivideAndRoundUp(DistortionMapResolution.X, 8), FMath::DivideAndRoundUp(DistortionMapResolution.Y, 8), 1))
```

<a id="sym-853202"></a>

## FLensDistortionSceneViewExtension::InvertDistortionMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 326 · function

```
void FLensDistortionSceneViewExtension::InvertDistortionMap_RenderThread(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InDistortionMap,float InInverseOverscan,FRDGTextureRef & OutUndistortionMap) const
```

AST · строки 326–414

```
328 Объявляет — FInvertDisplacementParameters* PassParameters = GraphBuilder.AllocParameters<FInvertDisplacementParameters>();
330 Объявляет — FScreenPassRenderTarget Output;
331 Записывает в Output.Texture значение OutUndistortionMap
332 Записывает в Output.ViewRect значение FIntRect(FIntPoint(0, 0), OutUndistortionMap->Desc.Extent)
333 Записывает в Output.LoadAction значение ERenderTargetLoadAction::EClear
334 Вызывает Output.UpdateVisualizeTextureExtent()
336 Объявляет — const int32 NumSquares = FMath::Clamp(CVarLensDistortionInvertGridDensity.GetValueOnRenderThread(), 64, 255);
337 Объявляет — FIntPoint GridDimensions = FIntPoint(NumSquares);
340 Записывает в GridDimensions значение FIntPoint(FMath::CeilToInt(GridDimensions.X * InInverseOverscan), FMath::CeilToInt(GridDimensions.Y * InInverseOverscan))
342 Записывает в PassParameters->GridDimensions значение GridDimensions
344 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
346 Записывает в PassParameters->DistortionMap значение GraphBuilder.CreateSRV(InDistortionMap)
347 Записывает в PassParameters->DistortionMapSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
349 Записывает в PassParameters->OverscanFactor значение float(InDistortionMap->Desc.Extent.X) / float(OutUndistortionMap->Desc.Extent.X)
350 Записывает в PassParameters->PixelToUV значение FVector2f(1.0f) / FVector2f(OutUndistortionMap->Desc.Extent)
351 Записывает в PassParameters->PixelToOverscanUV значение FVector2f(1.0f) / FVector2f(InDistortionMap->Desc.Extent)
353 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("InvertDistortionDisplacementMap"), PassParameters, ERDGPassFlags::Raster, [PassParameters, GridDimensions, Output](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(Output.ViewRect.Min.X, Output.ViewRect.Min.Y, 0.0f, Output.ViewRect.Max.X, Output.ViewRect.Max.Y, 1.0f); TShaderMapRef<FInvertDisplacementVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel)); TShaderMapRef<FInvertDisplacementPS> PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel)); SetScreenPassPipelineState(RHICmdList, FScreenPassPipelineState(VertexShader, PixelShader)); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), *PassParameters); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters(); RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters); // No vertex buffer is needed because we compute it in the VS RHICmdList.SetStreamSource(0, NULL, 0); // The following code for setting up this index buffer based on FTesselatedScreenRectangleIndexBuffer::InitRHI() TArray<uint32> IndexBuffer; const uint32 Width = GridDimensions.X; const uint32 Height = GridDimensions.Y; const uint32 NumVertices = (Width + 1) * (Height + 1); const uint32 NumTriangles = Width * Height * 2; const uint32 NumIndices = NumTriangles * 3; IndexBuffer.AddUninitialized(NumIndices); uint32* IndexBufferData = (uint32*)IndexBuffer.GetData(); for (uint32 IndexY = 0; IndexY < Height; ++IndexY) { for (uint32 IndexX = 0; IndexX < Width; ++IndexX) { // left top to bottom right in reading order uint32 Index00 = IndexX + IndexY * (Width + 1); uint32 Index10 = Index00 + 1; uint32 Index01 = Index00 + (Width + 1); uint32 Index11 = Index01 + 1; // triangle A *IndexBufferData++ = Index00; *IndexBufferData++ = Index01; *IndexBufferData++ = Index10; // triangle B *IndexBufferData++ = Index11; *IndexBufferData++ = Index10; *IndexBufferData++ = Index01; } } // Create index buffer. Fill buffer with initial data upon creation FBufferRHIRef IndexBufferRHI = UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("InvertDistortionMapIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(IndexBuffer)); RHICmdList.DrawIndexedPrimitive(IndexBufferRHI, 0, 0, NumVertices, 0, NumTriangles, 1); })
```

<a id="sym-853203"></a>

## FLensDistortionSceneViewExtension::InvertDistortionMap_RenderThread::__anon93a125870102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 358 · function

```
FLensDistortionSceneViewExtension::InvertDistortionMap_RenderThread::__anon93a125870102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 358–413

```
357 Захват лямбды — [PassParameters, GridDimensions, Output]
359 Вызывает RHICmdList.SetViewport(Output.ViewRect.Min.X, Output.ViewRect.Min.Y, 0.0f, Output.ViewRect.Max.X, Output.ViewRect.Max.Y, 1.0f)
361 Объявляет — TShaderMapRef<FInvertDisplacementVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
362 Объявляет — TShaderMapRef<FInvertDisplacementPS> PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
364 Вызывает SetScreenPassPipelineState(RHICmdList, FScreenPassPipelineState(VertexShader, PixelShader))
365 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), *PassParameters)
366 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
368 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
369 Вызывает RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters)
372 Вызывает RHICmdList.SetStreamSource(0, NULL, 0)
375 Объявляет — TArray<uint32> IndexBuffer;
377 Объявляет — const uint32 Width = GridDimensions.X;
378 Объявляет — const uint32 Height = GridDimensions.Y;
379 Объявляет — const uint32 NumVertices = (Width + 1) * (Height + 1);
380 Объявляет — const uint32 NumTriangles = Width * Height * 2;
381 Объявляет — const uint32 NumIndices = NumTriangles * 3;
383 Вызывает IndexBuffer.AddUninitialized(NumIndices)
385 Объявляет — uint32* IndexBufferData = (uint32*)IndexBuffer.GetData();
387 Цикл — for (uint32 IndexY = 0; IndexY < Height; ++IndexY)
389   Цикл — for (uint32 IndexX = 0; IndexX < Width; ++IndexX)
392     Объявляет — uint32 Index00 = IndexX + IndexY * (Width + 1);
393     Объявляет — uint32 Index10 = Index00 + 1;
394     Объявляет — uint32 Index01 = Index00 + (Width + 1);
395     Объявляет — uint32 Index11 = Index01 + 1;
398     Записывает в *IndexBufferData++ значение Index00
399     Записывает в *IndexBufferData++ значение Index01
400     Записывает в *IndexBufferData++ значение Index10
403     Записывает в *IndexBufferData++ значение Index11
404     Записывает в *IndexBufferData++ значение Index10
405     Записывает в *IndexBufferData++ значение Index01
410 Объявляет — FBufferRHIRef IndexBufferRHI = UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("InvertDistortionMapIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(IndexBuffer));
412 Вызывает RHICmdList.DrawIndexedPrimitive(IndexBufferRHI, 0, 0, NumVertices, 0, NumTriangles, 1)
```

<a id="sym-853204"></a>

## FLensDistortionSceneViewExtension::FillSTDisplacementMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 416 · function

```
void FLensDistortionSceneViewExtension::FillSTDisplacementMap_RenderThread(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InUndisplacementMap,float InOverscan,FRDGTextureRef & OutFilledDisplacementMap) const
```

AST · строки 416–501

```
418 Объявляет — FFillSTDisplacementMapParameters* PassParameters = GraphBuilder.AllocParameters<FFillSTDisplacementMapParameters>();
420 Объявляет — FScreenPassRenderTarget Output;
421 Записывает в Output.Texture значение OutFilledDisplacementMap
422 Записывает в Output.ViewRect значение FIntRect(FIntPoint(0, 0), OutFilledDisplacementMap->Desc.Extent)
423 Записывает в Output.LoadAction значение ERenderTargetLoadAction::EClear
424 Вызывает Output.UpdateVisualizeTextureExtent()
426 Объявляет — const int32 NumSquares = FMath::Clamp(CVarLensDistortionInvertGridDensity.GetValueOnRenderThread(), 64, 255);
427 Объявляет — const FIntPoint GridDimensions = FIntPoint(NumSquares);
429 Записывает в PassParameters->GridDimensions значение GridDimensions
431 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
433 Записывает в PassParameters->UndisplacementMap значение GraphBuilder.CreateSRV(InUndisplacementMap)
434 Записывает в PassParameters->UndisplacementMapSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
436 Записывает в PassParameters->Overscan значение InOverscan
437 Записывает в PassParameters->PixelToUV значение FVector2f(1.0f) / FVector2f(InUndisplacementMap->Desc.Extent)
438 Записывает в PassParameters->PixelToOverscannedUV значение FVector2f(1.0f) / FVector2f(OutFilledDisplacementMap->Desc.Extent)
440 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("FillSTDisplacementMap"), PassParameters, ERDGPassFlags::Raster, [PassParameters, GridDimensions, Output](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(Output.ViewRect.Min.X, Output.ViewRect.Min.Y, 0.0f, Output.ViewRect.Max.X, Output.ViewRect.Max.Y, 1.0f); TShaderMapRef<FFillSTDisplacementMapVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel)); TShaderMapRef<FFillSTDisplacementMapPS> PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel)); SetScreenPassPipelineState(RHICmdList, FScreenPassPipelineState(VertexShader, PixelShader)); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), *PassParameters); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters(); RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters); // No vertex buffer is needed because we compute it in the VS RHICmdList.SetStreamSource(0, NULL, 0); // The following code for setting up this index buffer based on FTesselatedScreenRectangleIndexBuffer::InitRHI() TArray<uint32> IndexBuffer; const uint32 Width = GridDimensions.X; const uint32 Height = GridDimensions.Y; const uint32 NumVertices = (Width + 1) * (Height + 1); const uint32 NumTriangles = Width * Height * 2; const uint32 NumIndices = NumTriangles * 3; IndexBuffer.AddUninitialized(NumIndices); uint32* IndexBufferData = (uint32*)IndexBuffer.GetData(); for (uint32 IndexY = 0; IndexY < Height; ++IndexY) { for (uint32 IndexX = 0; IndexX < Width; ++IndexX) { // left top to bottom right in reading order uint32 Index00 = IndexX + IndexY * (Width + 1); uint32 Index10 = Index00 + 1; uint32 Index01 = Index00 + (Width + 1); uint32 Index11 = Index01 + 1; // triangle A *IndexBufferData++ = Index00; *IndexBufferData++ = Index01; *IndexBufferData++ = Index10; // triangle B *IndexBufferData++ = Index11; *IndexBufferData++ = Index10; *IndexBufferData++ = Index01; } } // Create index buffer. Fill buffer with initial data upon creation FBufferRHIRef IndexBufferRHI = UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("InvertDistortionMapIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(IndexBuffer)); RHICmdList.DrawIndexedPrimitive(IndexBufferRHI, 0, 0, NumVertices, 0, NumTriangles, 1); })
```

<a id="sym-853205"></a>

## FLensDistortionSceneViewExtension::FillSTDisplacementMap_RenderThread::__anon93a125870202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 445 · function

```
FLensDistortionSceneViewExtension::FillSTDisplacementMap_RenderThread::__anon93a125870202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 445–500

```
444 Захват лямбды — [PassParameters, GridDimensions, Output]
446 Вызывает RHICmdList.SetViewport(Output.ViewRect.Min.X, Output.ViewRect.Min.Y, 0.0f, Output.ViewRect.Max.X, Output.ViewRect.Max.Y, 1.0f)
448 Объявляет — TShaderMapRef<FFillSTDisplacementMapVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
449 Объявляет — TShaderMapRef<FFillSTDisplacementMapPS> PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
451 Вызывает SetScreenPassPipelineState(RHICmdList, FScreenPassPipelineState(VertexShader, PixelShader))
452 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), *PassParameters)
453 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
455 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
456 Вызывает RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters)
459 Вызывает RHICmdList.SetStreamSource(0, NULL, 0)
462 Объявляет — TArray<uint32> IndexBuffer;
464 Объявляет — const uint32 Width = GridDimensions.X;
465 Объявляет — const uint32 Height = GridDimensions.Y;
466 Объявляет — const uint32 NumVertices = (Width + 1) * (Height + 1);
467 Объявляет — const uint32 NumTriangles = Width * Height * 2;
468 Объявляет — const uint32 NumIndices = NumTriangles * 3;
470 Вызывает IndexBuffer.AddUninitialized(NumIndices)
472 Объявляет — uint32* IndexBufferData = (uint32*)IndexBuffer.GetData();
474 Цикл — for (uint32 IndexY = 0; IndexY < Height; ++IndexY)
476   Цикл — for (uint32 IndexX = 0; IndexX < Width; ++IndexX)
479     Объявляет — uint32 Index00 = IndexX + IndexY * (Width + 1);
480     Объявляет — uint32 Index10 = Index00 + 1;
481     Объявляет — uint32 Index01 = Index00 + (Width + 1);
482     Объявляет — uint32 Index11 = Index01 + 1;
485     Записывает в *IndexBufferData++ значение Index00
486     Записывает в *IndexBufferData++ значение Index01
487     Записывает в *IndexBufferData++ значение Index10
490     Записывает в *IndexBufferData++ значение Index11
491     Записывает в *IndexBufferData++ значение Index10
492     Записывает в *IndexBufferData++ значение Index01
497 Объявляет — FBufferRHIRef IndexBufferRHI = UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("InvertDistortionMapIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(IndexBuffer));
499 Вызывает RHICmdList.DrawIndexedPrimitive(IndexBufferRHI, 0, 0, NumVertices, 0, NumTriangles, 1)
```

<a id="sym-853206"></a>

## FLensDistortionSceneViewExtension::RecenterSTDisplacementMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 503 · function

```
void FLensDistortionSceneViewExtension::RecenterSTDisplacementMap_RenderThread(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InDisplacementMap,float InOverscan,FRDGTextureRef & OutRecenteredDisplacementMap) const
```

AST · строки 503–543

```
505 Объявляет — FScreenPassRenderTarget Output;
506 Записывает в Output.Texture значение OutRecenteredDisplacementMap
507 Записывает в Output.ViewRect значение FIntRect(FIntPoint(0, 0), OutRecenteredDisplacementMap->Desc.Extent)
508 Записывает в Output.LoadAction значение ERenderTargetLoadAction::EClear
509 Вызывает Output.UpdateVisualizeTextureExtent()
511 Объявляет — FRecenterSTDisplacementMapPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FRecenterSTDisplacementMapPS::FParameters>();
512 Записывает в PassParameters->STMapInvSize значение FVector2f(1.0f / InDisplacementMap->Desc.Extent.X, 1.0f / InDisplacementMap->Desc.Extent.Y)
513 Записывает в PassParameters->STMap значение GraphBuilder.CreateSRV(InDisplacementMap)
514 Записывает в PassParameters->STMapSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
515 Записывает в PassParameters->Overscan значение InOverscan
516 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
518 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
519 Объявляет — TShaderMapRef<FScreenPassVS> ScreenPassVS(GlobalShaderMap);
520 Объявляет — TShaderMapRef<FRecenterSTDisplacementMapPS> DistortImageShader(GlobalShaderMap);
522 Объявляет — FRHIBlendState* DefaultBlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
523 Объявляет — const FScreenPassTextureViewport OutViewport(OutRecenteredDisplacementMap->Desc.Extent);
525 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("RecenterSTDisplacementMap"), PassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [ScreenPassVS, DistortImageShader, OutViewport, PassParameters, DefaultBlendState](FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawScreenPass( RHICmdList, FScreenPassViewInfo(), OutViewport, OutViewport, FScreenPassPipelineState(ScreenPassVS, DistortImageShader, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, DistortImageShader, DistortImageShader.GetPixelShader(), *PassParameters); }); })
```

<a id="sym-853207"></a>

## FLensDistortionSceneViewExtension::RecenterSTDisplacementMap_RenderThread::__anon93a125870302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 530 · function

```
FLensDistortionSceneViewExtension::RecenterSTDisplacementMap_RenderThread::__anon93a125870302(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 530–542

```
529 Захват лямбды — [ScreenPassVS, DistortImageShader, OutViewport, PassParameters, DefaultBlendState]
531 Вызывает DrawScreenPass( RHICmdList, FScreenPassViewInfo(), OutViewport, OutViewport, FScreenPassPipelineState(ScreenPassVS, DistortImageShader, DefaultBlendState), EScreenPassDrawFlags::None, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, DistortImageShader, DistortImageShader.GetPixelShader(), *PassParameters); })
```

<a id="sym-853208"></a>

## FLensDistortionSceneViewExtension::RecenterSTDisplacementMap_RenderThread::__anon93a125870302::__anon93a125870402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 539 · function

```
FLensDistortionSceneViewExtension::RecenterSTDisplacementMap_RenderThread::__anon93a125870302::__anon93a125870402(FRHICommandList&)
```

Лямбда AST · строки 539–541

```
538 Захват лямбды — [&]
540 Вызывает SetShaderParameters(RHICmdList, DistortImageShader, DistortImageShader.GetPixelShader(), *PassParameters)
```

<a id="sym-853209"></a>

## FLensDistortionSceneViewExtension::GetPriority

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 546 · function

```
int32 FLensDistortionSceneViewExtension::GetPriority() const
```

AST · строки 546–549

```
548 Возвращает GetDefault<UCameraCalibrationSettings>()->GetSceneViewExtensionPriority()
```

<a id="sym-853210"></a>

## FLensDistortionSceneViewExtension::PreRenderView_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 551 · function

```
void FLensDistortionSceneViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 551–559

```
553 Объявляет — FLensDistortionLUT ViewDistortionLUT;
555 Если (RenderViewDistortionLUT(GraphBuilder, InView.ViewActor.ActorUniqueId, ViewDistortionLUT))
557   Вызывает LensDistortion::SetLUTUnsafe(InView, ViewDistortionLUT)
```

<a id="sym-853211"></a>

## FLensDistortionSceneViewExtension::RenderViewDistortionLUT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 561 · function

```
bool FLensDistortionSceneViewExtension::RenderViewDistortionLUT(FRDGBuilder & GraphBuilder,uint32 InViewActorID,FLensDistortionLUT & ViewDistortionLUT) const
```

AST · строки 561–692

```
563 Объявляет — FScopeLock ScopeLock(&DistortionStateMapCriticalSection);
564 Объявляет — const FCameraDistortionProxy* Proxy = DistortionStateMap.Find(InViewActorID);
565 Если (!Proxy)
567   Возвращает false
570 Если (Proxy->RenderingMode != EDistortionRenderingMode::TemporalSuperResolution)
572   Возвращает false
575 Объявляет — FVector2D SensorSize = FVector2D(Proxy->FilmbackSettings.SensorWidth, Proxy->FilmbackSettings.SensorHeight);
576 Объявляет — FDisplacementMapBlendingParams BlendState = Proxy->Params;
578 Объявляет — TStrongObjectPtr<ULensDistortionModelHandlerBase> ModelHandler = Proxy->LensDistortionHandler.Pin();
580 Объявляет — bool bIsSTMap = false;
581 Объявляет — bool bForwardDistort = true;
582 Объявляет — float RawInverseOverscan = 1.0f;
583 Объявляет — FTextureRHIRef UndistortionMapTextureRef = nullptr;
584 Объявляет — FTextureRHIRef DistortionMapTextureRef = nullptr;
586 Если (ModelHandler.IsValid())
588   Если (!Proxy->Params.States[0].DistortionInfo.Parameters.Num())
590     Записывает в bIsSTMap значение true
592     Записывает в UndistortionMapTextureRef значение ModelHandler->GetDistortionDisplacementMap()->GetResource()->GetTexture2DRHI()
593     Записывает в DistortionMapTextureRef значение ModelHandler->GetUndistortionDisplacementMap()->GetResource()->GetTexture2DRHI()
596   Записывает в bForwardDistort значение ModelHandler->IsForwardDistorting()
597   Записывает в RawInverseOverscan значение bForwardDistort ? ModelHandler->ComputeOverscanFactor() : ModelHandler->ComputeInverseOverscanFactor()
600 Если (bIsSTMap)
607   Объявляет — FRDGTextureRef OriginalUndistortionMap = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(UndistortionMapTextureRef, TEXT("OriginalUndistortionDisplacementMap")));
609   Объявляет — FRDGTextureRef OriginalDistortionMap = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DistortionMapTextureRef, TEXT("OriginalDistortionDisplacementMap")));
611   Объявляет — FRDGTextureDesc FilledDistortionMapDesc = FRDGTextureDesc::Create2D( OriginalDistortionMap->Desc.Extent, PF_G32R32F, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable);
617   Объявляет — FRDGTextureDesc FilledUndistortionMapDesc = FRDGTextureDesc::Create2D( OriginalUndistortionMap->Desc.Extent, PF_G32R32F, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable);
623   Записывает в ViewDistortionLUT.DistortingDisplacementTexture значение GraphBuilder.CreateTexture(FilledDistortionMapDesc, TEXT("DistortionDisplacementMap"))
624   Записывает в ViewDistortionLUT.UndistortingDisplacementTexture значение GraphBuilder.CreateTexture(FilledUndistortionMapDesc, TEXT("UndistortionDisplacementMap"))
628   Объявляет — FRDGTextureRef ForwardTexture = Proxy->CameraOverscan > 1.0f ? OriginalUndistortionMap : OriginalDistortionMap;
629   Объявляет — FRDGTextureRef ForwardTextureOut = Proxy->CameraOverscan > 1.0f ? ViewDistortionLUT.UndistortingDisplacementTexture : ViewDistortionLUT.DistortingDisplacementTexture;
630   Объявляет — FRDGTextureRef InverseTextureOut = Proxy->CameraOverscan > 1.0f ? ViewDistortionLUT.DistortingDisplacementTexture : ViewDistortionLUT.UndistortingDisplacementTexture;
633   Объявляет — const float OverscanAdjustment = 0.98f;
634   Вызывает FillSTDisplacementMap_RenderThread(GraphBuilder, ForwardTexture, Proxy->CameraOverscan * OverscanAdjustment, InverseTextureOut)
635   Вызывает RecenterSTDisplacementMap_RenderThread(GraphBuilder, ForwardTexture, Proxy->CameraOverscan * OverscanAdjustment, ForwardTextureOut)
637   Записывает в ViewDistortionLUT.DistortionOverscan значение Proxy->CameraOverscan * OverscanAdjustment
638   Записывает в ViewDistortionLUT.DistortionGridDimensions значение FIntPoint(32 * Proxy->CameraOverscan, 20 * Proxy->CameraOverscan)
640   Возвращает true
643 Вызывает ScopeLock.Unlock()
646 Объявляет — const FIntPoint DisplacementMapResolution = FIntPoint(256, 256);
649 Объявляет — FRDGTextureDesc ForwardDistortionMapDesc = FRDGTextureDesc::Create2D( DisplacementMapResolution, PF_G32R32F, FClearValueBinding::None, TexCreate_ShaderResource | TexCreate_UAV);
655 Объявляет — FRDGTextureDesc InverseDistortionMapDesc = FRDGTextureDesc::Create2D( DisplacementMapResolution, PF_G32R32F, FClearValueBinding::Black, TexCreate_ShaderResource | TexCreate_RenderTargetable);
662 Объявляет — FRDGTextureDesc DistortionMapDesc = bForwardDistort ? ForwardDistortionMapDesc : InverseDistortionMapDesc;
663 Объявляет — FRDGTextureDesc UndistortionMapDesc = bForwardDistort ? InverseDistortionMapDesc : ForwardDistortionMapDesc;
665 Записывает в ViewDistortionLUT.DistortingDisplacementTexture значение GraphBuilder.CreateTexture(DistortionMapDesc, TEXT("DistortionDisplacementMap"))
666 Записывает в ViewDistortionLUT.UndistortingDisplacementTexture значение GraphBuilder.CreateTexture(UndistortionMapDesc, TEXT("UndistortionDisplacementMap"))
667 Объявляет — float InverseOverscan = FMath::Clamp(RawInverseOverscan, 0.0f, 2.0f);
670 Объявляет — const FIntPoint OverscanResolution = FIntPoint(FMath::CeilToInt(InverseOverscan * 32) * 8);
671 Записывает в InverseOverscan значение float(OverscanResolution.X) / float(DisplacementMapResolution.X)
674 Объявляет — FRDGTextureDesc OverscanDesc = FRDGTextureDesc::Create2D( OverscanResolution, PF_G32R32F, FClearValueBinding::None, TexCreate_ShaderResource | TexCreate_UAV);
680 Объявляет — FRDGTextureRef DistortionMapWithOverscan = GraphBuilder.CreateTexture(OverscanDesc, TEXT("DistortionMapWithOverscan"));
684 Объявляет — FRDGTextureRef ForwardDistortionMap = bForwardDistort ? ViewDistortionLUT.DistortingDisplacementTexture : ViewDistortionLUT.UndistortingDisplacementTexture;
685 Объявляет — FRDGTextureRef InverseDistortionMap = bForwardDistort ? ViewDistortionLUT.UndistortingDisplacementTexture : ViewDistortionLUT.DistortingDisplacementTexture;
687 Вызывает BlendDisplacementMaps_RenderThread(GraphBuilder, BlendState, ModelHandler.Get(), InverseOverscan, Proxy->CameraOverscan, SensorSize, DistortionMapWithOverscan)
688 Вызывает InvertDistortionMap_RenderThread(GraphBuilder, DistortionMapWithOverscan, InverseOverscan, InverseDistortionMap)
689 Вызывает CropDisplacementMap_RenderThread(GraphBuilder, DistortionMapWithOverscan, ForwardDistortionMap)
691 Возвращает true
```

<a id="sym-853212"></a>

## FLensDistortionSceneViewExtension::SubscribeToPostProcessingPass

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 694 · function

```
void FLensDistortionSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & InView,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 694–714

```
696 Если (PassId == EPostProcessingPass::Tonemap)
698   Объявляет — FScopeLock ScopeLock(&DistortionStateMapCriticalSection);
700   Объявляет — const FCameraDistortionProxy* Proxy = DistortionStateMap.Find(InView.ViewActor.ActorUniqueId);
702   Если (Proxy && Proxy->RenderingMode == EDistortionRenderingMode::PassAfterTonemap)
704     Объявляет — TStrongObjectPtr<ULensDistortionModelHandlerBase> ModelHandler = Proxy->LensDistortionHandler.Pin();
706     Если (ModelHandler.IsValid())
708       Объявляет — UMaterialInterface* LensDistortionMaterial = ModelHandler->GetDistortionMID();
710       Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FLensDistortionSceneViewExtension::PostProcessPassAfterTonemap_RenderThread, LensDistortionMaterial))
```

<a id="sym-853213"></a>

## FLensDistortionSceneViewExtension::PostProcessPassAfterTonemap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensDistortionSceneViewExtension.cpp, строка 716 · function

```
FScreenPassTexture FLensDistortionSceneViewExtension::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessMaterialInputs & InOutInputs,UMaterialInterface * LensDistortionMaterial)
```

AST · строки 716–727

```
718 Если (IsValid(LensDistortionMaterial))
721   Возвращает AddPostProcessMaterialPass(GraphBuilder, InView, InOutInputs, LensDistortionMaterial)
723 Иначе
725   Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-853214"></a>

## LensFileUtils::CreateDisplacementMapRenderTarget

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 30 · function

```
UTextureRenderTarget2D * LensFileUtils::CreateDisplacementMapRenderTarget(UObject * Outer,const FIntPoint DisplacementMapResolution)
```

AST · строки 30–54

```
32 Вызывает check(Outer)
34 Объявляет — UTextureRenderTarget2D* NewRenderTarget2D = NewObject<UTextureRenderTarget2D>(Outer, MakeUniqueObjectName(Outer, UTextureRenderTarget2D::StaticClass(), TEXT("LensDisplacementMap")), RF_Public);
35 Записывает в NewRenderTarget2D->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RG16f
36 Записывает в NewRenderTarget2D->ClearColor значение FLinearColor(0.5f, 0.5f, 0.5f, 0.5f)
37 Записывает в NewRenderTarget2D->Filter значение TF_Bilinear
38 Записывает в NewRenderTarget2D->AddressX значение TA_Clamp
39 Записывает в NewRenderTarget2D->AddressY значение TA_Clamp
40 Записывает в NewRenderTarget2D->bAutoGenerateMips значение false
41 Записывает в NewRenderTarget2D->bCanCreateUAV значение true
42 Вызывает NewRenderTarget2D->InitAutoFormat(DisplacementMapResolution.X, DisplacementMapResolution.Y)
43 Вызывает NewRenderTarget2D->UpdateResourceImmediate(true)
47 Вызывает ENQUEUE_RENDER_COMMAND(FlushRHIThreadToUpdateTextureRenderTargetReference)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
53 Возвращает NewRenderTarget2D
```

<a id="sym-853215"></a>

## LensFileUtils::CreateDisplacementMapRenderTarget::__anon9d983af20102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 49 · function

```
LensFileUtils::CreateDisplacementMapRenderTarget::__anon9d983af20102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-853216"></a>

## LensFileUtils::EvalAtTwoPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 56 · function

```
float LensFileUtils::EvalAtTwoPoints(const float EvalTime,const float Time0,const float Time1,const float Value0,const float Value1,const float Tangent0,const float Tangent1)
```

AST · строки 56–78

```
58 Если (FMath::IsNearlyEqual(Time0, Time1))
60   Возвращает Value0
63 Объявляет — constexpr float OneThird = 1.0f / 3.0f;
65 Объявляет — const float CurveDiff = Time1 - Time0;
66 Объявляет — const float CurveAlpha = (EvalTime - Time0) / CurveDiff;
68 Объявляет — const float DeltaInput = Value1 - Value0;
69 Объявляет — const float CurveDelta = DeltaInput / CurveDiff;
70 Объявляет — const float CurveTan0 = Tangent0 * CurveDelta;
71 Объявляет — const float CurveTan1 = Tangent1 * CurveDelta;
73 Объявляет — const float P0 = Value0;
74 Объявляет — const float P3 = Value1;
75 Объявляет — const float P1 = P0 + (CurveTan0 * CurveDiff * OneThird);
76 Объявляет — const float P2 = P3 - (CurveTan1 * CurveDiff * OneThird);
77 Возвращает UE::Curves::BezierInterp(P0, P1, P2, P3, CurveAlpha)
```

<a id="sym-853217"></a>

## LensFileUtils::FindWeightsAndInterp

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 80 · function

```
void LensFileUtils::FindWeightsAndInterp(float InEvalTime,TConstArrayView<float> InTimes,TConstArrayView<float> InTangents,TOptional<float> LerpFactor,TConstArrayView<float> Inputs,float & Output)
```

AST · строки 80–113

```
82 Объявляет — const int32 CurveCount = InTimes.Num();
83 Вызывает check(CurveCount == 2 || CurveCount == 4)
85 Объявляет — const int32 ResultCount = InTimes.Num() / 2;
87 Объявляет — TArray<float, TInlineAllocator<4>> BezierResults;
88 Вызывает BezierResults.SetNumZeroed(ResultCount)
90 Цикл — for (int32 CurveIndex = 0; CurveIndex < InTimes.Num(); CurveIndex += 2)
92   Записывает в BezierResults[CurveIndex / 2] значение EvalAtTwoPoints(InEvalTime , InTimes[CurveIndex + 0] , InTimes[CurveIndex + 1] , Inputs[CurveIndex + 0] , Inputs[CurveIndex + 1] , InTangents[CurveIndex + 0] , InTangents[CurveIndex + 1])
101 Если (LerpFactor.IsSet())
103   Вызывает check(BezierResults.Num() == 2)
105   Объявляет — const float BlendFactor = LerpFactor.GetValue();
106   Записывает в Output значение FMath::Lerp(BezierResults[0], BezierResults[1], BlendFactor)
108 Иначе
110   Вызывает check(BezierResults.Num() == 1)
111   Записывает в Output значение BezierResults[0]
```

<a id="sym-853218"></a>

## LensFileUtils::FindWeightsAndInterp

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 115 · function

```
void LensFileUtils::FindWeightsAndInterp(float InEvalTime,TConstArrayView<float> InTimes,TConstArrayView<float> InTangents,TOptional<float> LerpFactor,TConstArrayView<TConstArrayView<float>> Inputs,TArray<float> & Output)
```

AST · строки 115–166

```
117 Объявляет — const int32 CurveCount = InTimes.Num();
118 Вызывает check(CurveCount == 2 || CurveCount == 4)
120 Объявляет — constexpr float OneThird = 1.0f / 3.0f;
121 Объявляет — const int32 ResultCount = InTimes.Num() / 2;
122 Объявляет — const int32 InputCount = Inputs[0].Num();
124 Объявляет — TArray<TArray<float, TInlineAllocator<10>>, TInlineAllocator<4>> BezierResults;
125 Вызывает BezierResults.SetNumZeroed(ResultCount)
126 Перебор — for(TArray<float, TInlineAllocator<10>>& Result: BezierResults)
128   Вызывает Result.SetNumZeroed(InputCount)
131 Цикл — for(int32 CurveIndex = 0; CurveIndex < InTimes.Num(); CurveIndex += 2)
133   Объявляет — TArray<float, TInlineAllocator<10>>& ResultContainer = BezierResults[CurveIndex/2];
135   Объявляет — TConstArrayView<float> Inputs0 = Inputs[CurveIndex+0];
136   Объявляет — TConstArrayView<float> Inputs1 = Inputs[CurveIndex+1];
138   Цикл — for(int32 InputIndex = 0; InputIndex < Inputs0.Num(); ++InputIndex)
140     Записывает в ResultContainer[InputIndex] значение EvalAtTwoPoints(InEvalTime , InTimes[CurveIndex + 0] , InTimes[CurveIndex + 1] , Inputs0[InputIndex] , Inputs1[InputIndex] , InTangents[CurveIndex + 0] , InTangents[CurveIndex + 1])
150 Если (LerpFactor.IsSet())
152   Вызывает check(BezierResults.Num() == 2)
154   Объявляет — const float BlendFactor = LerpFactor.GetValue();
155   Вызывает Output.SetNumUninitialized(InputCount)
156   Цикл — for(int32 InputIndex = 0; InputIndex < BezierResults[0].Num(); ++InputIndex)
158     Записывает в Output[InputIndex] значение FMath::Lerp(BezierResults[0][InputIndex], BezierResults[1][InputIndex], BlendFactor)
161 Иначе
163   Вызывает check(BezierResults.Num() == 1)
164   Записывает в Output значение MoveTemp(BezierResults[0])
```

<a id="sym-853219"></a>

## ULensFile::ULensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 181 · function

```
ULensFile::ULensFile()
```

AST · строки 181–197

```
182 Инициализирует — : FTickableGameObject(ETickableTickType::Never)
184 Записывает в LensInfo.LensModel значение USphericalLensModel::StaticClass()
186 Если (!HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
188   Записывает в CalibratedMapProcessor значение MakeUnique<FCalibratedMapProcessor>()
189   Ветка препроцессора — #if WITH_EDITOR
190     Объявляет — UCameraCalibrationSettings* DefaultSettings = GetMutableDefault<UCameraCalibrationSettings>();
191     Вызывает DefaultSettings->OnDisplacementMapResolutionChanged().AddUObject(this, &ULensFile::UpdateDisplacementMapResolution)
192     Вызывает DefaultSettings->OnCalibrationInputToleranceChanged().AddUObject(this, &ULensFile::UpdateInputTolerance)
194     Вызывает UpdateInputTolerance(DefaultSettings->GetCalibrationInputTolerance())
```

<a id="sym-853220"></a>

## ULensFile::Serialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 199 · function

```
void ULensFile::Serialize(FArchive & Ar)
```

AST · строки 199–214

```
201 Вызывает Super::Serialize(Ar)
203 Вызывает Ar.UsingCustomVersion(FLensFileObjectVersion::GUID)
205 Ветка препроцессора — #if WITH_EDITOR
206   Если (Ar.IsLoading())
208     Если (Ar.CustomVer(FLensFileObjectVersion::GUID) < FLensFileObjectVersion::EditableFocusCurves)
210       Вызывает BuildLensTableFocusCurves()
```

<a id="sym-853221"></a>

## ULensFile::PostEditChangeChainProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 218 · function

```
void ULensFile::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 218–256

```
220 Если (PropertyChangedEvent.Property != nullptr)
222   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
223   Объявляет — FName ActiveMemberName;
224   Объявляет — FProperty* ActiveMemberProperty = nullptr;
225   Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode() && PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue())
227     Записывает в ActiveMemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
228     Записывает в ActiveMemberName значение ActiveMemberProperty->GetFName()
231   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FSTMapInfo, DistortionMap))
234     Если (ActiveMemberProperty)
239   Иначе
239     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLensInfo, LensModel))
241       Вызывает OnLensFileModelChangedDelegate.Broadcast(LensInfo.LensModel)
244       Вызывает LensDataTableUtils::EmptyTable(DistortionTable)
245       Вызывает LensDataTableUtils::EmptyTable(FocalLengthTable)
247     Иначе
247       Если (ActiveMemberName == GET_MEMBER_NAME_CHECKED(ULensFile, LensInfo))
250         Записывает в LensInfo.SensorDimensions.X значение FMath::Max(LensInfo.SensorDimensions.X, 1.0f)
251         Записывает в LensInfo.SensorDimensions.Y значение FMath::Max(LensInfo.SensorDimensions.Y, 1.0f)
255 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-853222"></a>

## ULensFile::EvaluateDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 260 · function

```
bool ULensFile::EvaluateDistortionParameters(float InFocus,float InZoom,FDistortionInfo & OutEvaluatedValue) const
```

AST · строки 260–282

```
262 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULensFile::EvaluateDistortionParameters)
264 Операция — using FBlendParams = LensInterpolationUtils::FDistortionMapBlendParams<FDistortionTable>;
265 Операция — using FBlendResults = LensInterpolationUtils::FDistortionMapBlendResults;
267 Объявляет — FBlendParams Params;
268 Записывает в Params.bGenerateBlendedDistortionParams значение true
269 Записывает в Params.GetInterpolatedImageCenter значение FBlendParams::FGetInterpolatedImageCenter::CreateUObject(this, &ULensFile::EvaluateImageCenterParameters)
270 Записывает в Params.GetInterpolatedFocalLength значение FBlendParams::FGetInterpolatedFocalLength::CreateUObject(this, &ULensFile::EvaluateFocalLength)
272 Вызывает LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(Params.DefaultDistortionParams)
274 Объявляет — FBlendResults Results = LensInterpolationUtils::DistortionMapBlend(DistortionTable, InFocus, InZoom, Params);
275 Если (!Results.bValid || !Results.BlendedDistortionParams.IsSet())
277   Возвращает false
280 Записывает в OutEvaluatedValue значение Results.BlendedDistortionParams.GetValue()
281 Возвращает true
```

<a id="sym-853223"></a>

## ULensFile::EvaluateFocalLength

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 284 · function

```
bool ULensFile::EvaluateFocalLength(float InFocus,float InZoom,FFocalLengthInfo & OutEvaluatedValue) const
```

AST · строки 284–300

```
286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULensFile::EvaluateFocalLength)
288 Объявляет — constexpr int32 NumParams = 2;
289 Объявляет — TArray<float> BlendedParameters;
290 Если (LensInterpolationUtils::IndexedParameterBlend(FocalLengthTable.FocusPoints, FocalLengthTable.FocusCurves, InFocus, InZoom, NumParams, BlendedParameters))
292   Вызывает ensure(BlendedParameters.Num() == NumParams)
293   Записывает в OutEvaluatedValue.FxFy.X значение BlendedParameters[FFocalLengthTable::FParameters::Fx]
294   Записывает в OutEvaluatedValue.FxFy.Y значение BlendedParameters[FFocalLengthTable::FParameters::Fy]
296   Возвращает true
299 Возвращает false
```

<a id="sym-853224"></a>

## ULensFile::EvaluateImageCenterParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 302 · function

```
bool ULensFile::EvaluateImageCenterParameters(float InFocus,float InZoom,FImageCenterInfo & OutEvaluatedValue) const
```

AST · строки 302–318

```
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULensFile::EvaluateImageCenterParameters)
306 Объявляет — constexpr int32 NumParams = 2;
307 Объявляет — TArray<float> BlendedParameters;
308 Если (LensInterpolationUtils::IndexedParameterBlend(ImageCenterTable.FocusPoints, ImageCenterTable.FocusCurves, InFocus, InZoom, NumParams, BlendedParameters))
310   Вызывает ensure(BlendedParameters.Num() == NumParams)
311   Записывает в OutEvaluatedValue.PrincipalPoint.X значение BlendedParameters[FImageCenterTable::FParameters::Cx]
312   Записывает в OutEvaluatedValue.PrincipalPoint.Y значение BlendedParameters[FImageCenterTable::FParameters::Cy]
314   Возвращает true
317 Возвращает false
```

<a id="sym-853225"></a>

## ULensFile::EvaluateDistortionData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 320 · function

```
bool ULensFile::EvaluateDistortionData(float InFocus,float InZoom,FVector2D InFilmback,ULensDistortionModelHandlerBase * InLensHandler) const
```

AST · строки 320–367

```
322 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULensFile::EvaluateDistortionData)
324 Если (InLensHandler == nullptr)
326   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "Can't evaluate LensFile '%ls' - Invalid Lens Handler", *GetName())
327   Возвращает false
330 Если (InLensHandler->GetUndistortionDisplacementMap() == nullptr)
332   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "Can't evaluate LensFile '%ls' - Invalid undistortion displacement map in LensHandler '%ls'", *GetName(), *InLensHandler->GetName())
333   Возвращает false
336 Если (InLensHandler->GetDistortionDisplacementMap() == nullptr)
338   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "Can't evaluate LensFile '%ls' - Invalid distortion displacement map in LensHandler '%ls'", *GetName(), *InLensHandler->GetName())
339   Возвращает false
342 Если (LensInfo.LensModel == nullptr)
344   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "Can't evaluate LensFile '%ls' - Invalid Lens Model", *GetName())
345   Вызывает SetupNoDistortionOutput(InLensHandler)
346   Возвращает false
349 Если (InLensHandler->IsModelSupported(LensInfo.LensModel) == false)
351   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "Can't evaluate LensFile '%ls' - LensHandler '%ls' doesn't support lens model '%ls'", *GetName(), *InLensHandler->GetName(), *LensInfo.LensModel.GetDefaultObject()->GetModelName().ToString())
352   Вызывает SetupNoDistortionOutput(InLensHandler)
353   Возвращает false
356 Если (DataMode == ELensDataMode::Parameters)
358   Возвращает EvaluateDistortionForParameters(InFocus, InZoom, InFilmback, InLensHandler)
360 Иначе
363   Вызывает check(DataMode == ELensDataMode::STMap)
365   Возвращает EvaluateDistortionForSTMaps(InFocus, InZoom, InFilmback, InLensHandler)
```

<a id="sym-853226"></a>

## ULensFile::ComputeOverscan

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 369 · function

```
float ULensFile::ComputeOverscan(const FDistortionData & DerivedData,FVector2D PrincipalPoint) const
```

AST · строки 369–392

```
372 Если (UndistortedUVs.Num() != DerivedData.DistortedUVs.Num())
374   Возвращает 1.0f
377 Объявляет — TArray<float, TInlineAllocator<8>> OverscanFactors;
378 Вызывает OverscanFactors.Reserve(UndistortedUVs.Num())
379 Цикл — for (int32 Index = 0; Index < UndistortedUVs.Num(); ++Index)
381   Объявляет — const FVector2D& UndistortedUV = UndistortedUVs[Index];
382   Объявляет — const FVector2D& DistortedUV = DerivedData.DistortedUVs[Index] + (PrincipalPoint - FVector2D(0.5f, 0.5f)) * 2.0f;
383   Объявляет — const float OverscanX = (UndistortedUV.X != 0.5f) ? (DistortedUV.X - 0.5f) / (UndistortedUV.X - 0.5f) : 1.0f;
384   Объявляет — const float OverscanY = (UndistortedUV.Y != 0.5f) ? (DistortedUV.Y - 0.5f) / (UndistortedUV.Y - 0.5f) : 1.0f;
385   Вызывает OverscanFactors.Add(FMath::Max(OverscanX, OverscanY))
388 Объявляет — float* MaxOverscanFactor = Algo::MaxElement(OverscanFactors);
389 Объявляет — const float FoundOverscan = MaxOverscanFactor ? *MaxOverscanFactor : 1.0f;
391 Возвращает FoundOverscan
```

<a id="sym-853227"></a>

## ULensFile::SetupNoDistortionOutput

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 394 · function

```
void ULensFile::SetupNoDistortionOutput(ULensDistortionModelHandlerBase * LensHandler) const
```

AST · строки 394–399

```
396 Вызывает LensFileRendering::ClearDisplacementMap(LensHandler->GetUndistortionDisplacementMap())
397 Вызывает LensFileRendering::ClearDisplacementMap(LensHandler->GetDistortionDisplacementMap())
398 Вызывает LensHandler->SetOverscanFactor(1.0f)
```

<a id="sym-853228"></a>

## ULensFile::GetBlendState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 401 · function

```
void ULensFile::GetBlendState(float InFocus,float InZoom,FVector2D InFilmback,FDisplacementMapBlendingParams & OutBlendState)
```

AST · строки 401–418

```
403 Операция — using FBlendParams = LensInterpolationUtils::FDistortionMapBlendParams<FDistortionTable>;
404 Операция — using FBlendResults = LensInterpolationUtils::FDistortionMapBlendResults;
406 Объявляет — FBlendParams Params;
407 Записывает в Params.bGenerateBlendingParams значение true
408 Записывает в Params.GetInterpolatedImageCenter значение FBlendParams::FGetInterpolatedImageCenter::CreateUObject(this, &ULensFile::EvaluateImageCenterParameters)
409 Записывает в Params.GetInterpolatedFocalLength значение FBlendParams::FGetInterpolatedFocalLength::CreateUObject(this, &ULensFile::EvaluateFocalLength)
411 Объявляет — FBlendResults Results = LensInterpolationUtils::DistortionMapBlend(DistortionTable, InFocus, InZoom, Params);
413 Если (Results.bValid && Results.BlendingParams.IsSet())
415   Записывает в OutBlendState значение Results.BlendingParams.GetValue()
416   Записывает в OutBlendState.FxFyScale значение FVector2D(InFilmback.X / LensInfo.SensorDimensions.X, InFilmback.Y / LensInfo.SensorDimensions.Y)
```

<a id="sym-853229"></a>

## ULensFile::EvaluateDistortionForParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 420 · function

```
bool ULensFile::EvaluateDistortionForParameters(float InFocus,float InZoom,FVector2D InFilmback,ULensDistortionModelHandlerBase * InLensHandler) const
```

AST · строки 420–522

```
422 Операция — using FBlendParams = LensInterpolationUtils::FDistortionMapBlendParams<FDistortionTable>;
423 Операция — using FBlendResults = LensInterpolationUtils::FDistortionMapBlendResults;
425 Объявляет — FCameraFilmbackSettings CameraFilmback;
426 Записывает в CameraFilmback.SensorWidth значение InFilmback.X
427 Записывает в CameraFilmback.SensorHeight значение InFilmback.Y
429 Объявляет — const FVector2D FxFyScale = FVector2D(LensInfo.SensorDimensions.X / CameraFilmback.SensorWidth, LensInfo.SensorDimensions.Y / CameraFilmback.SensorHeight);
432 Объявляет — FLensDistortionState InterpolatedState;
433 Вызывает EvaluateImageCenterParameters(InFocus, InZoom, InterpolatedState.ImageCenter)
434 Вызывает EvaluateFocalLength(InFocus, InZoom, InterpolatedState.FocalLengthInfo)
435 Обновляет InterpolatedState.FocalLengthInfo.FxFy операцией *= с FxFyScale
437 Объявляет — FBlendParams Params;
438 Записывает в Params.bGenerateBlendingParams значение true
439 Записывает в Params.bGenerateBlendedDistortionParams значение true
440 Записывает в Params.bGenerateDistortionMaps значение true
441 Записывает в Params.bGenerateBlendedOverscan значение true
442 Записывает в Params.UndistortedMaps значение UndistortionDisplacementMapHolders
443 Записывает в Params.DistortedMaps значение DistortionDisplacementMapHolders
444 Записывает в Params.GetInterpolatedImageCenter значение FBlendParams::FGetInterpolatedImageCenter::CreateUObject(this, &ULensFile::EvaluateImageCenterParameters)
445 Записывает в Params.GetInterpolatedFocalLength значение FBlendParams::FGetInterpolatedFocalLength::CreateUObject(this, &ULensFile::EvaluateFocalLength)
447 Вызывает LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(Params.DefaultDistortionParams)
449 Записывает в Params.ProcessDisplacementMaps значение FBlendParams::FProcessDisplacementMaps::CreateLambda( [InLensHandler, &CameraFilmback, &FxFyScale](const FLensDistortionState& InDistortionState, UTextureRenderTarget2D* InUndistortionMap, UTextureRenderTarget2D* InDistortionMap) { FLensDistortionState FinalDistortionState(InDistortionState); FinalDistortionState.FocalLengthInfo.FxFy *= FxFyScale; InLensHandler->SetDistortionState(FinalDistortionState); InLensHandler->SetCameraFilmback(CameraFilmback); InLensHandler->DrawUndistortionDisplacementMap(InUndistortionMap); InLensHandler->DrawDistortionDisplacementMap(InDistortionMap); } )
463 Записывает в Params.GetOverscan значение FBlendParams::FGetOverscan::CreateLambda( [InLensHandler, &CameraFilmback, &FxFyScale] (const FDistortionFocusPoint& FocusPoint, float Zoom, const FLensDistortionState& InDistortionState) { FLensDistortionState FinalDistortionState(InDistortionState); FinalDistortionState.FocalLengthInfo.FxFy *= FxFyScale; InLensHandler->SetDistortionState(FinalDistortionState); InLensHandler->SetCameraFilmback(CameraFilmback); return InLensHandler->ComputeOverscanFactor(); } )
477 Объявляет — FBlendResults Results = LensInterpolationUtils::DistortionMapBlend(DistortionTable, InFocus, InZoom, Params);
478 Если (!Results.bValid || !Results.BlendedDistortionParams.IsSet())
484   Вызывает LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(InterpolatedState.DistortionInfo.Parameters)
487   Вызывает InLensHandler->SetDistortionState(InterpolatedState)
488   Вызывает InLensHandler->SetCameraFilmback(CameraFilmback)
490   Вызывает InLensHandler->SetOverscanFactor(1.0f)
493   Вызывает InLensHandler->ProcessCurrentDistortion()
494   Возвращает true
497 Записывает в InterpolatedState.DistortionInfo.Parameters значение Results.BlendedDistortionParams->Parameters
500 Вызывает InLensHandler->SetDistortionState(InterpolatedState)
501 Вызывает InLensHandler->SetCameraFilmback(CameraFilmback)
504 Вызывает LensFileRendering::DrawBlendedDisplacementMap(InLensHandler->GetUndistortionDisplacementMap() , Results.BlendingParams.GetValue() , UndistortionDisplacementMapHolders[0] , UndistortionDisplacementMapHolders[1] , UndistortionDisplacementMapHolders[2] , UndistortionDisplacementMapHolders[3])
512 Вызывает LensFileRendering::DrawBlendedDisplacementMap(InLensHandler->GetDistortionDisplacementMap() , Results.BlendingParams.GetValue() , DistortionDisplacementMapHolders[0] , DistortionDisplacementMapHolders[1] , DistortionDisplacementMapHolders[2] , DistortionDisplacementMapHolders[3])
519 Вызывает InLensHandler->SetOverscanFactor(Results.BlendedOverscan.Get(1.0f))
521 Возвращает true
```

<a id="sym-853230"></a>

## ULensFile::EvaluateDistortionForParameters::__anon9d983af20202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 451 · function

```
ULensFile::EvaluateDistortionForParameters::__anon9d983af20202(const FLensDistortionState& InDistortionState, UTextureRenderTarget2D* InUndistortionMap, UTextureRenderTarget2D* InDistortionMap)
```

Лямбда AST · строки 451–460

```
450 Захват лямбды — [InLensHandler, &CameraFilmback, &FxFyScale]
452 Объявляет — FLensDistortionState FinalDistortionState(InDistortionState);
453 Обновляет FinalDistortionState.FocalLengthInfo.FxFy операцией *= с FxFyScale
455 Вызывает InLensHandler->SetDistortionState(FinalDistortionState)
456 Вызывает InLensHandler->SetCameraFilmback(CameraFilmback)
458 Вызывает InLensHandler->DrawUndistortionDisplacementMap(InUndistortionMap)
459 Вызывает InLensHandler->DrawDistortionDisplacementMap(InDistortionMap)
```

<a id="sym-853231"></a>

## ULensFile::EvaluateDistortionForParameters::__anon9d983af20302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 466 · function

```
ULensFile::EvaluateDistortionForParameters::__anon9d983af20302(const FDistortionFocusPoint& FocusPoint, float Zoom, const FLensDistortionState& InDistortionState)
```

Лямбда AST · строки 466–474

```
464 Захват лямбды — [InLensHandler, &CameraFilmback, &FxFyScale]
467 Объявляет — FLensDistortionState FinalDistortionState(InDistortionState);
468 Обновляет FinalDistortionState.FocalLengthInfo.FxFy операцией *= с FxFyScale
470 Вызывает InLensHandler->SetDistortionState(FinalDistortionState)
471 Вызывает InLensHandler->SetCameraFilmback(CameraFilmback)
473 Возвращает InLensHandler->ComputeOverscanFactor()
```

<a id="sym-853232"></a>

## ULensFile::EvaluateDistortionForSTMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 524 · function

```
bool ULensFile::EvaluateDistortionForSTMaps(float InFocus,float InZoom,FVector2D InFilmback,ULensDistortionModelHandlerBase * InLensHandler) const
```

AST · строки 524–612

```
526 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULensFile::EvaluateDistortionForSTMaps)
528 Операция — using FBlendParams = LensInterpolationUtils::FDistortionMapBlendParams<FSTMapTable>;
529 Операция — using FBlendResults = LensInterpolationUtils::FDistortionMapBlendResults;
531 Если (DerivedDataInFlightCount > 0)
533   Вызывает UE_LOGF(LogCameraCalibrationCore, Verbose, "Can't evaluate LensFile '%ls' - %d data points still being computed. Clearing render target for no distortion", *GetName(), DerivedDataInFlightCount)
534   Вызывает SetupNoDistortionOutput(InLensHandler)
535   Возвращает true
538 Если (((LensInfo.SensorDimensions.X + UE_DOUBLE_KINDA_SMALL_NUMBER) < InFilmback.X) || ((LensInfo.SensorDimensions.Y + UE_DOUBLE_KINDA_SMALL_NUMBER) < InFilmback.Y))
540   Вызывает UE_LOG(LogCameraCalibrationCore, Verbose , TEXT("Can't evaluate LensFile '%s' - The filmback used to generate the calibrated ST Maps is smaller than" \ "the filmback of the camera that distortion is being applied to. There is not enough distortion information available in the ST Maps.") , *GetName())
544   Вызывает SetupNoDistortionOutput(InLensHandler)
545   Возвращает false
548 Объявляет — FCameraFilmbackSettings CameraFilmback;
549 Записывает в CameraFilmback.SensorWidth значение InFilmback.X
550 Записывает в CameraFilmback.SensorHeight значение InFilmback.Y
552 Объявляет — const FVector2D FxFyScale = FVector2D(InFilmback.X / LensInfo.SensorDimensions.X, InFilmback.Y / LensInfo.SensorDimensions.Y);
555 Объявляет — FLensDistortionState InterpolatedState;
556 Вызывает EvaluateImageCenterParameters(InFocus, InZoom, InterpolatedState.ImageCenter)
557 Вызывает EvaluateFocalLength(InFocus, InZoom, InterpolatedState.FocalLengthInfo)
558 Обновляет InterpolatedState.FocalLengthInfo.FxFy операцией *= с FxFyScale
560 Объявляет — FBlendParams Params;
561 Записывает в Params.bGenerateBlendingParams значение true
562 Записывает в Params.bGenerateDistortionMaps значение true
563 Записывает в Params.bGenerateBlendedOverscan значение true
565 Записывает в Params.GetOverscan значение FBlendParams::FGetOverscan::CreateLambda( [this] (const FSTMapFocusPoint& FocusPoint, float Zoom, const FLensDistortionState& InDistortionState) { if (const FSTMapZoomPoint* ZoomPoint = FocusPoint.GetZoomPoint(Zoom)) { return ComputeOverscan(ZoomPoint->DerivedDistortionData.DistortionData, InDistortionState.ImageCenter.PrincipalPoint); } return 1.0f; })
577 Объявляет — FBlendResults Results = LensInterpolationUtils::DistortionMapBlend(STMapTable, InFocus, InZoom, Params);
578 Если (!Results.bValid || !Results.UndistortedMaps.IsSet() || !Results.DistortedMaps.IsSet())
580   Вызывает UE_LOGF(LogCameraCalibrationCore, Verbose, "Can't evaluate LensFile '%ls' - No calibrated maps", *GetName())
581   Вызывает SetupNoDistortionOutput(InLensHandler)
582   Возвращает true
585 Объявляет — FDisplacementMapBlendingParams& BlendingParams = Results.BlendingParams.GetValue();
586 Записывает в BlendingParams.FxFyScale значение FxFyScale
587 Записывает в BlendingParams.PrincipalPoint значение InterpolatedState.ImageCenter.PrincipalPoint
590 Вызывает LensFileRendering::DrawBlendedDisplacementMap(InLensHandler->GetUndistortionDisplacementMap() , BlendingParams , Results.UndistortedMaps.GetValue()[0] , Results.UndistortedMaps.GetValue()[1] , Results.UndistortedMaps.GetValue()[2] , Results.UndistortedMaps.GetValue()[3])
598 Вызывает LensFileRendering::DrawBlendedDisplacementMap(InLensHandler->GetDistortionDisplacementMap() , BlendingParams , Results.DistortedMaps.GetValue()[0] , Results.DistortedMaps.GetValue()[1] , Results.DistortedMaps.GetValue()[2] , Results.DistortedMaps.GetValue()[3])
606 Вызывает InLensHandler->SetDistortionState(MoveTemp(InterpolatedState))
607 Вызывает InLensHandler->SetCameraFilmback(CameraFilmback)
609 Вызывает InLensHandler->SetOverscanFactor(Results.BlendedOverscan.Get(1.0f))
611 Возвращает true
```

<a id="sym-853233"></a>

## ULensFile::EvaluateDistortionForSTMaps::__anon9d983af20402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 568 · function

```
ULensFile::EvaluateDistortionForSTMaps::__anon9d983af20402(const FSTMapFocusPoint& FocusPoint, float Zoom, const FLensDistortionState& InDistortionState)
```

Лямбда AST · строки 568–575

```
566 Захват лямбды — [this]
569 Если (const FSTMapZoomPoint* ZoomPoint = FocusPoint.GetZoomPoint(Zoom))
571   Возвращает ComputeOverscan(ZoomPoint->DerivedDistortionData.DistortionData, InDistortionState.ImageCenter.PrincipalPoint)
574 Возвращает 1.0f
```

<a id="sym-853234"></a>

## ULensFile::EvaluateNodalPointOffset

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 614 · function

```
bool ULensFile::EvaluateNodalPointOffset(float InFocus,float InZoom,FNodalPointOffset & OutEvaluatedValue) const
```

AST · строки 614–639

```
616 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULensFile::EvaluateNodalPointOffset)
618 Объявляет — constexpr int32 NumParams = 6;
619 Объявляет — TArray<float> BlendedParameters;
620 Если (LensInterpolationUtils::IndexedParameterBlend(NodalOffsetTable.FocusPoints, NodalOffsetTable.FocusCurves, InFocus, InZoom, NumParams, BlendedParameters))
622   Вызывает ensure(BlendedParameters.Num() == NumParams)
624   Объявляет — FVector Location;
625   Объявляет — FRotator Rotation;
627   Цикл — for (int32 Index = 0; Index < 3; ++Index)
629     Записывает в Location[Index] значение BlendedParameters[Index]
630     Вызывает Rotation.SetComponentForAxis(static_cast<EAxis::Type>(Index + 1), BlendedParameters[Index + 3])
633   Записывает в OutEvaluatedValue.LocationOffset значение Location
634   Записывает в OutEvaluatedValue.RotationOffset значение FQuat(Rotation)
635   Возвращает true
638 Возвращает false
```

<a id="sym-853235"></a>

## ULensFile::HasFocusEncoderMapping

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 641 · function

```
bool ULensFile::HasFocusEncoderMapping() const
```

AST · строки 641–644

```
643 Возвращает EncodersTable.Focus.GetNumKeys() > 0
```

<a id="sym-853236"></a>

## ULensFile::EvaluateNormalizedFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 646 · function

```
float ULensFile::EvaluateNormalizedFocus(float InNormalizedValue) const
```

Возвращает результат EncodersTable.Focus.Eval с аргументами InNormalizedValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает EncodersTable.Focus.Eval(InNormalizedValue)
```

<a id="sym-853237"></a>

## ULensFile::HasIrisEncoderMapping

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 651 · function

```
bool ULensFile::HasIrisEncoderMapping() const
```

AST · строки 651–654

```
653 Возвращает EncodersTable.Iris.GetNumKeys() > 0
```

<a id="sym-853238"></a>

## ULensFile::EvaluateNormalizedIris

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 656 · function

```
float ULensFile::EvaluateNormalizedIris(float InNormalizedValue) const
```

Возвращает результат EncodersTable.Iris.Eval с аргументами InNormalizedValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает EncodersTable.Iris.Eval(InNormalizedValue)
```

<a id="sym-853239"></a>

## ULensFile::OnDistortionDerivedDataJobCompleted

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 661 · function

```
void ULensFile::OnDistortionDerivedDataJobCompleted(const FDerivedDistortionDataJobOutput & JobOutput)
```

AST · строки 661–680

```
664 Операция — --DerivedDataInFlightCount
666 Если (FSTMapFocusPoint* FocusPoint = STMapTable.GetFocusPoint(JobOutput.Focus))
668   Если (FSTMapZoomPoint* ZoomPoint = FocusPoint->GetZoomPoint(JobOutput.Zoom))
670     Если (JobOutput.Result == EDerivedDistortionDataResult::Success)
672       Записывает в ZoomPoint->DerivedDistortionData.DistortionData.DistortedUVs значение JobOutput.EdgePointsDistortedUVs
674     Иначе
676       Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "Could not derive distortion data for calibrated map point with Focus = '%0.2f' and Zoom = '%0.2f' on LensFile '%ls'", FocusPoint->Focus, ZoomPoint->Zoom, *GetName())
```

<a id="sym-853240"></a>

## ULensFile::UpdateInputTolerance

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 682 · function

```
void ULensFile::UpdateInputTolerance(const float NewTolerance)
```

Выполняет присваивание InputTolerance из NewTolerance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 682–685

```
684 Записывает в InputTolerance значение NewTolerance
```

<a id="sym-853241"></a>

## ULensFile::GetDistortionPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 687 · function

```
TArray<FDistortionPointInfo> ULensFile::GetDistortionPoints() const
```

AST · строки 687–690

```
689 Возвращает LensDataTableUtils::GetAllPointsInfo<FDistortionPointInfo>(DistortionTable)
```

<a id="sym-853242"></a>

## ULensFile::GetFocalLengthPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 692 · function

```
TArray<FFocalLengthPointInfo> ULensFile::GetFocalLengthPoints() const
```

AST · строки 692–695

```
694 Возвращает LensDataTableUtils::GetAllPointsInfo<FFocalLengthPointInfo>(FocalLengthTable)
```

<a id="sym-853243"></a>

## ULensFile::GetSTMapPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 697 · function

```
TArray<FSTMapPointInfo> ULensFile::GetSTMapPoints() const
```

AST · строки 697–700

```
699 Возвращает LensDataTableUtils::GetAllPointsInfo<FSTMapPointInfo>(STMapTable)
```

<a id="sym-853244"></a>

## ULensFile::GetImageCenterPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 702 · function

```
TArray<FImageCenterPointInfo> ULensFile::GetImageCenterPoints() const
```

AST · строки 702–705

```
704 Возвращает LensDataTableUtils::GetAllPointsInfo<FImageCenterPointInfo>(ImageCenterTable)
```

<a id="sym-853245"></a>

## ULensFile::GetNodalOffsetPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 707 · function

```
TArray<FNodalOffsetPointInfo> ULensFile::GetNodalOffsetPoints() const
```

AST · строки 707–710

```
709 Возвращает LensDataTableUtils::GetAllPointsInfo<FNodalOffsetPointInfo>(NodalOffsetTable)
```

<a id="sym-853246"></a>

## ULensFile::GetDistortionPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 712 · function

```
bool ULensFile::GetDistortionPoint(const float InFocus,const float InZoom,FDistortionInfo & OutDistortionInfo) const
```

Возвращает результат DistortionTable.GetPoint с аргументами InFocus, InZoom, OutDistortionInfo, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает DistortionTable.GetPoint(InFocus, InZoom, OutDistortionInfo, InputTolerance)
```

<a id="sym-853247"></a>

## ULensFile::GetFocalLengthPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 717 · function

```
bool ULensFile::GetFocalLengthPoint(const float InFocus,const float InZoom,FFocalLengthInfo & OutFocalLengthInfo) const
```

Возвращает результат FocalLengthTable.GetPoint с аргументами InFocus, InZoom, OutFocalLengthInfo, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает FocalLengthTable.GetPoint(InFocus, InZoom, OutFocalLengthInfo, InputTolerance)
```

<a id="sym-853248"></a>

## ULensFile::GetImageCenterPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 722 · function

```
bool ULensFile::GetImageCenterPoint(const float InFocus,const float InZoom,FImageCenterInfo & OutImageCenterInfo) const
```

Возвращает результат ImageCenterTable.GetPoint с аргументами InFocus, InZoom, OutImageCenterInfo, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–725

```
724 Возвращает ImageCenterTable.GetPoint(InFocus, InZoom, OutImageCenterInfo, InputTolerance)
```

<a id="sym-853249"></a>

## ULensFile::GetNodalOffsetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 727 · function

```
bool ULensFile::GetNodalOffsetPoint(const float InFocus,const float InZoom,FNodalPointOffset & OutNodalPointOffset) const
```

Возвращает результат NodalOffsetTable.GetPoint с аргументами InFocus, InZoom, OutNodalPointOffset, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–730

```
729 Возвращает NodalOffsetTable.GetPoint(InFocus, InZoom, OutNodalPointOffset, InputTolerance)
```

<a id="sym-853250"></a>

## ULensFile::GetSTMapPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 732 · function

```
bool ULensFile::GetSTMapPoint(const float InFocus,const float InZoom,FSTMapInfo & OutSTMapInfo) const
```

Возвращает результат STMapTable.GetPoint с аргументами InFocus, InZoom, OutSTMapInfo, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает STMapTable.GetPoint(InFocus, InZoom, OutSTMapInfo, InputTolerance)
```

<a id="sym-853251"></a>

## ULensFile::AddDistortionPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 737 · function

```
void ULensFile::AddDistortionPoint(float NewFocus,float NewZoom,const FDistortionInfo & NewDistortionPoint,const FFocalLengthInfo & NewFocalLength)
```

AST · строки 737–741

```
739 Объявляет — const bool bPointAdded = DistortionTable.AddPoint(NewFocus, NewZoom, NewDistortionPoint, InputTolerance, false);
740 Вызывает FocalLengthTable.AddPoint(NewFocus, NewZoom, NewFocalLength, InputTolerance, bPointAdded)
```

<a id="sym-853252"></a>

## ULensFile::AddFocalLengthPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 743 · function

```
void ULensFile::AddFocalLengthPoint(float NewFocus,float NewZoom,const FFocalLengthInfo & NewFocalLength)
```

Передаёт управление FocalLengthTable.AddPoint с аргументами NewFocus, NewZoom, NewFocalLength, InputTolerance, false. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает FocalLengthTable.AddPoint(NewFocus, NewZoom, NewFocalLength, InputTolerance, false)
```

<a id="sym-853253"></a>

## ULensFile::AddImageCenterPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 748 · function

```
void ULensFile::AddImageCenterPoint(float NewFocus,float NewZoom,const FImageCenterInfo & NewImageCenterPoint)
```

Передаёт управление ImageCenterTable.AddPoint с аргументами NewFocus, NewZoom, NewImageCenterPoint, InputTolerance, false. Сам вызов записан как отдельная инструкция.

AST · строки 748–751

```
750 Вызывает ImageCenterTable.AddPoint(NewFocus, NewZoom, NewImageCenterPoint, InputTolerance, false)
```

<a id="sym-853254"></a>

## ULensFile::AddNodalOffsetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 753 · function

```
void ULensFile::AddNodalOffsetPoint(float NewFocus,float NewZoom,const FNodalPointOffset & NewNodalOffsetPoint)
```

Передаёт управление NodalOffsetTable.AddPoint с аргументами NewFocus, NewZoom, NewNodalOffsetPoint, InputTolerance, false. Сам вызов записан как отдельная инструкция.

AST · строки 753–756

```
755 Вызывает NodalOffsetTable.AddPoint(NewFocus, NewZoom, NewNodalOffsetPoint, InputTolerance, false)
```

<a id="sym-853255"></a>

## ULensFile::AddSTMapPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 758 · function

```
void ULensFile::AddSTMapPoint(float NewFocus,float NewZoom,const FSTMapInfo & NewPoint)
```

Передаёт управление STMapTable.AddPoint с аргументами NewFocus, NewZoom, NewPoint, InputTolerance, false. Сам вызов записан как отдельная инструкция.

AST · строки 758–761

```
760 Вызывает STMapTable.AddPoint(NewFocus, NewZoom, NewPoint, InputTolerance, false)
```

<a id="sym-853256"></a>

## ULensFile::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 778 · function

```
void ULensFile::RemoveFocusPoint(ELensDataCategory InDataCategory,float InFocus)
```

AST с фрагментами · строки 778–797

```
780 Выбор ветви — switch(InDataCategory)
782   Вызывает SWITCH_FUNCTION_ON_BASE_LENS_TABLES(InDataCategory, RemoveFocusPoint(InFocus))
784   Ветка ELensDataCategory::Focus
786     Вызывает EncodersTable.RemoveFocusPoint(InFocus)
787     Выходит из ближайшего цикла или switch — break;
789   Ветка ELensDataCategory::Iris
791     Вызывает EncodersTable.RemoveIrisPoint(InFocus)
792     Выходит из ближайшего цикла или switch — break;
794   Ветка default
```

<a id="sym-853257"></a>

## ULensFile::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 799 · function

```
bool ULensFile::HasFocusPoint(ELensDataCategory InDataCategory,float InFocus) const
```

AST с фрагментами · строки 799–813

```
801 Выбор ветви — switch(InDataCategory)
803   Вызывает SWITCH_FUNCTION_RETVAL_ON_BASE_LENS_TABLES(InDataCategory, HasFocusPoint(InFocus, InputTolerance))
806   Ветка ELensDataCategory::Focus
807   Ветка ELensDataCategory::Iris
808   Ветка default
810     Возвращает false
```

<a id="sym-853258"></a>

## ULensFile::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 815 · function

```
void ULensFile::ChangeFocusPoint(ELensDataCategory InDataCategory,float InExistingFocus,float InNewFocus)
```

AST с фрагментами · строки 815–827

```
817 Выбор ветви — switch(InDataCategory)
819   Вызывает SWITCH_FUNCTION_ON_BASE_LENS_TABLES(InDataCategory, ChangeFocusPoint(InExistingFocus, InNewFocus, InputTolerance))
822   Ветка ELensDataCategory::Focus
823   Ветка ELensDataCategory::Iris
824   Ветка default
```

<a id="sym-853259"></a>

## ULensFile::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 829 · function

```
void ULensFile::MergeFocusPoint(ELensDataCategory InDataCategory,float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints)
```

AST с фрагментами · строки 829–841

```
831 Выбор ветви — switch(InDataCategory)
833   Вызывает SWITCH_FUNCTION_ON_BASE_LENS_TABLES(InDataCategory, MergeFocusPoint(InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance))
836   Ветка ELensDataCategory::Focus
837   Ветка ELensDataCategory::Iris
838   Ветка default
```

<a id="sym-853260"></a>

## ULensFile::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 843 · function

```
void ULensFile::RemoveZoomPoint(ELensDataCategory InDataCategory,float InFocus,float InZoom)
```

AST с фрагментами · строки 843–855

```
845 Выбор ветви — switch(InDataCategory)
847   Вызывает SWITCH_FUNCTION_ON_BASE_LENS_TABLES(InDataCategory, RemoveZoomPoint(InFocus, InZoom))
850   Ветка ELensDataCategory::Focus
851   Ветка ELensDataCategory::Iris
852   Ветка default
```

<a id="sym-853261"></a>

## ULensFile::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 857 · function

```
bool ULensFile::HasZoomPoint(ELensDataCategory InDataCategory,float InFocus,float InZoom)
```

AST с фрагментами · строки 857–871

```
859 Выбор ветви — switch(InDataCategory)
861   Вызывает SWITCH_FUNCTION_RETVAL_ON_BASE_LENS_TABLES(InDataCategory, HasZoomPoint(InFocus, InZoom, InputTolerance))
864   Ветка ELensDataCategory::Focus
865   Ветка ELensDataCategory::Iris
866   Ветка default
868     Возвращает false
```

<a id="sym-853262"></a>

## ULensFile::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 873 · function

```
void ULensFile::ChangeZoomPoint(ELensDataCategory InDataCategory,float InFocus,float InExistingZoom,float InNewZoom)
```

AST с фрагментами · строки 873–885

```
875 Выбор ветви — switch(InDataCategory)
877   Вызывает SWITCH_FUNCTION_ON_BASE_LENS_TABLES(InDataCategory, ChangeZoomPoint(InFocus, InExistingZoom, InNewZoom, InputTolerance))
880   Ветка ELensDataCategory::Focus
881   Ветка ELensDataCategory::Iris
882   Ветка default
```

<a id="sym-853263"></a>

## ULensFile::ClearAll

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 887 · function

```
void ULensFile::ClearAll()
```

AST · строки 887–895

```
889 Вызывает EncodersTable.ClearAll()
890 Вызывает LensDataTableUtils::EmptyTable(DistortionTable)
891 Вызывает LensDataTableUtils::EmptyTable(FocalLengthTable)
892 Вызывает LensDataTableUtils::EmptyTable(STMapTable)
893 Вызывает LensDataTableUtils::EmptyTable(ImageCenterTable)
894 Вызывает LensDataTableUtils::EmptyTable(NodalOffsetTable)
```

<a id="sym-853264"></a>

## ULensFile::ClearData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 897 · function

```
void ULensFile::ClearData(ELensDataCategory InDataCategory)
```

AST · строки 897–940

```
899 Выбор ветви — switch(InDataCategory)
901   Ветка ELensDataCategory::Distortion
903     Вызывает LensDataTableUtils::EmptyTable(DistortionTable)
904     Выходит из ближайшего цикла или switch — break;
906   Ветка ELensDataCategory::ImageCenter
908     Вызывает LensDataTableUtils::EmptyTable(ImageCenterTable)
909     Выходит из ближайшего цикла или switch — break;
911   Ветка ELensDataCategory::Zoom
913     Вызывает LensDataTableUtils::EmptyTable(FocalLengthTable)
914     Выходит из ближайшего цикла или switch — break;
916   Ветка ELensDataCategory::STMap
918     Вызывает LensDataTableUtils::EmptyTable(STMapTable)
919     Выходит из ближайшего цикла или switch — break;
921   Ветка ELensDataCategory::NodalOffset
923     Вызывает LensDataTableUtils::EmptyTable(NodalOffsetTable)
924     Выходит из ближайшего цикла или switch — break;
926   Ветка ELensDataCategory::Focus
928     Вызывает EncodersTable.Focus.Reset()
929     Выходит из ближайшего цикла или switch — break;
931   Ветка ELensDataCategory::Iris
933     Вызывает EncodersTable.Iris.Reset()
934     Выходит из ближайшего цикла или switch — break;
936   Ветка default
```

<a id="sym-853265"></a>

## ULensFile::HasSamples

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 942 · function

```
bool ULensFile::HasSamples(ELensDataCategory InDataCategory) const
```

AST · строки 942–945

```
944 Возвращает GetTotalPointNum(InDataCategory) > 0 ? true : false
```

<a id="sym-853266"></a>

## ULensFile::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 947 · function

```
int32 ULensFile::GetTotalPointNum(ELensDataCategory InDataCategory) const
```

AST · строки 947–984

```
949 Выбор ветви — switch(InDataCategory)
951   Ветка ELensDataCategory::Distortion
953     Возвращает DistortionTable.GetTotalPointNum()
955   Ветка ELensDataCategory::ImageCenter
957     Возвращает ImageCenterTable.GetTotalPointNum()
959   Ветка ELensDataCategory::Zoom
961     Возвращает FocalLengthTable.GetTotalPointNum()
963   Ветка ELensDataCategory::STMap
965     Возвращает STMapTable.GetTotalPointNum()
967   Ветка ELensDataCategory::NodalOffset
969     Возвращает NodalOffsetTable.GetTotalPointNum()
971   Ветка ELensDataCategory::Focus
973     Возвращает EncodersTable.GetNumFocusPoints()
975   Ветка ELensDataCategory::Iris
977     Возвращает EncodersTable.GetNumIrisPoints()
979   Ветка default
981     Возвращает -1
```

<a id="sym-853267"></a>

## ULensFile::GetDataTable

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 986 · function

```
const FBaseLensTable * ULensFile::GetDataTable(ELensDataCategory InDataCategory) const
```

AST · строки 986–1018

```
988 Выбор ветви — switch(InDataCategory)
990   Ветка ELensDataCategory::Distortion
992     Возвращает &DistortionTable
994   Ветка ELensDataCategory::ImageCenter
996     Возвращает &ImageCenterTable
998   Ветка ELensDataCategory::Zoom
1000     Возвращает &FocalLengthTable
1002   Ветка ELensDataCategory::STMap
1004     Возвращает &STMapTable
1006   Ветка ELensDataCategory::NodalOffset
1008     Возвращает &NodalOffsetTable
1010   Ветка ELensDataCategory::Focus
1011   Ветка ELensDataCategory::Iris
1012   Ветка default
1015     Возвращает nullptr
```

<a id="sym-853268"></a>

## ULensFile::GetDataTable

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1020 · function

```
FBaseLensTable * ULensFile::GetDataTable(ELensDataCategory InDataCategory)
```

AST · строки 1020–1023

```
1022 Возвращает const_cast<FBaseLensTable*>(const_cast<const ULensFile*>(this)->GetDataTable(InDataCategory))
```

<a id="sym-853269"></a>

## ULensFile::PostInitProperties

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1025 · function

```
void ULensFile::PostInitProperties()
```

AST · строки 1025–1050

```
1027 Вызывает Super::PostInitProperties()
1029 Если (!HasAnyFlags(RF_ClassDefaultObject))
1033   Вызывает SetTickableTickType(ETickableTickType::Conditional)
1035   Объявляет — const FIntPoint DisplacementMapResolution = GetDefault<UCameraCalibrationSettings>()->GetDisplacementMapResolution();
1036   Вызывает CreateIntermediateDisplacementMaps(DisplacementMapResolution)
1040 Записывает в DistortionTable.LensFile значение FocalLengthTable.LensFile = ImageCenterTable.LensFile = NodalOffsetTable.LensFile = STMapTable.LensFile = this
1044 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1045   Если (!HasAnyFlags(RF_ClassDefaultObject))
1047     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
```

<a id="sym-853270"></a>

## ULensFile::Tick

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1052 · function

```
void ULensFile::Tick(float DeltaTime)
```

AST · строки 1052–1060

```
1054 Если (CalibratedMapProcessor)
1056   Вызывает CalibratedMapProcessor->Update()
1059 Вызывает UpdateDerivedData()
```

<a id="sym-853271"></a>

## ULensFile::UpdateDisplacementMapResolution

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1062 · function

```
void ULensFile::UpdateDisplacementMapResolution(const FIntPoint NewDisplacementMapResolution)
```

AST · строки 1062–1077

```
1064 Вызывает CreateIntermediateDisplacementMaps(NewDisplacementMapResolution)
1067 Если (DataMode == ELensDataMode::STMap)
1069   Перебор — for (FSTMapFocusPoint& FocusPoint : STMapTable.GetFocusPoints())
1071     Перебор — for (FSTMapZoomPoint& ZoomPoint : FocusPoint.ZoomPoints)
1073       Записывает в ZoomPoint.DerivedDistortionData.bIsDirty значение true
```

<a id="sym-853272"></a>

## ULensFile::GetStatId

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1079 · function

```
TStatId ULensFile::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами ULensFile, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1079–1082

```
1081 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(ULensFile, STATGROUP_Tickables)
```

<a id="sym-853273"></a>

## ULensFile::UpdateDerivedData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1084 · function

```
void ULensFile::UpdateDerivedData()
```

AST · строки 1084–1148

```
1086 Если (DataMode == ELensDataMode::STMap)
1088   Перебор — for(FSTMapFocusPoint& FocusPoint : STMapTable.GetFocusPoints())
1090     Перебор — for (FSTMapZoomPoint& ZoomPoint : FocusPoint.ZoomPoints)
1092       Если (ZoomPoint.DerivedDistortionData.bIsDirty)
1095         Если (ZoomPoint.STMapInfo.DistortionMap == nullptr)
1097           Записывает в ZoomPoint.DerivedDistortionData.bIsDirty значение false
1098           Переходит к следующей итерации — continue;
1102         Если (ZoomPoint.STMapInfo.DistortionMap->GetResource() == nullptr || ZoomPoint.STMapInfo.DistortionMap->GetResource()->IsProxy())
1105           Переходит к следующей итерации — continue;
1108         Объявляет — const FIntPoint CurrentDisplacementMapResolution = GetDefault<UCameraCalibrationSettings>()->GetDisplacementMapResolution();
1111         Если ((ZoomPoint.DerivedDistortionData.UndistortionDisplacementMap == nullptr) || (ZoomPoint.DerivedDistortionData.UndistortionDisplacementMap->SizeX != CurrentDisplacementMapResolution.X) || (ZoomPoint.DerivedDistortionData.UndistortionDisplacementMap->SizeY != CurrentDisplacementMapResolution.Y))
1116           Записывает в ZoomPoint.DerivedDistortionData.UndistortionDisplacementMap значение LensFileUtils::CreateDisplacementMapRenderTarget(this, CurrentDisplacementMapResolution)
1120         Если ((ZoomPoint.DerivedDistortionData.DistortionDisplacementMap == nullptr) || (ZoomPoint.DerivedDistortionData.DistortionDisplacementMap->SizeX != CurrentDisplacementMapResolution.X) || (ZoomPoint.DerivedDistortionData.DistortionDisplacementMap->SizeY != CurrentDisplacementMapResolution.Y))
1124           Записывает в ZoomPoint.DerivedDistortionData.DistortionDisplacementMap значение LensFileUtils::CreateDisplacementMapRenderTarget(this, CurrentDisplacementMapResolution)
1127         Вызывает check(ZoomPoint.DerivedDistortionData.UndistortionDisplacementMap)
1128         Вызывает check(ZoomPoint.DerivedDistortionData.DistortionDisplacementMap)
1130         Объявляет — FDerivedDistortionDataJobArgs JobArgs;
1131         Записывает в JobArgs.Focus значение FocusPoint.Focus
1132         Записывает в JobArgs.Zoom значение ZoomPoint.Zoom
1133         Записывает в JobArgs.Format значение ZoomPoint.STMapInfo.MapFormat
1134         Записывает в JobArgs.SourceDistortionMap значение ZoomPoint.STMapInfo.DistortionMap
1135         Записывает в JobArgs.OutputUndistortionDisplacementMap значение ZoomPoint.DerivedDistortionData.UndistortionDisplacementMap
1136         Записывает в JobArgs.OutputDistortionDisplacementMap значение ZoomPoint.DerivedDistortionData.DistortionDisplacementMap
1137         Вызывает JobArgs.JobCompletedCallback.BindUObject(this, &ULensFile::OnDistortionDerivedDataJobCompleted)
1138         Если (CalibratedMapProcessor->PushDerivedDistortionDataJob(MoveTemp(JobArgs)))
1140           Операция — ++DerivedDataInFlightCount
1141           Записывает в ZoomPoint.DerivedDistortionData.bIsDirty значение false
```

<a id="sym-853274"></a>

## ULensFile::CreateIntermediateDisplacementMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1150 · function

```
void ULensFile::CreateIntermediateDisplacementMaps(const FIntPoint DisplacementMapResolution)
```

AST · строки 1150–1161

```
1152 Вызывает UndistortionDisplacementMapHolders.Reset(DisplacementMapHolderCount)
1153 Вызывает DistortionDisplacementMapHolders.Reset(DisplacementMapHolderCount)
1154 Цикл — for (int32 Index = 0; Index < DisplacementMapHolderCount; ++Index)
1156   Объявляет — UTextureRenderTarget2D* NewUndistortionMap = LensFileUtils::CreateDisplacementMapRenderTarget(GetTransientPackage(), DisplacementMapResolution);
1157   Объявляет — UTextureRenderTarget2D* NewDistortionMap = LensFileUtils::CreateDisplacementMapRenderTarget(GetTransientPackage(), DisplacementMapResolution);
1158   Вызывает UndistortionDisplacementMapHolders.Add(NewUndistortionMap)
1159   Вызывает DistortionDisplacementMapHolders.Add(NewDistortionMap)
```

<a id="sym-853275"></a>

## FLensFilePicker::GetLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1163 · function

```
ULensFile * FLensFilePicker::GetLensFile() const
```

AST · строки 1163–1174

```
1165 Если (bUseDefaultLensFile)
1167   Объявляет — UCameraCalibrationSubsystem* SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
1168   Возвращает SubSystem->GetDefaultLensFile()
1170 Иначе
1172   Возвращает LensFile
```

<a id="sym-853276"></a>

## ULensFile::BuildLensTableFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFile.cpp, строка 1177 · function

```
void ULensFile::BuildLensTableFocusCurves()
```

AST · строки 1177–1184

```
1179 Вызывает FocalLengthTable.BuildFocusCurves()
1180 Вызывает DistortionTable.BuildFocusCurves()
1181 Вызывает ImageCenterTable.BuildFocusCurves()
1182 Вызывает STMapTable.BuildFocusCurves()
1183 Вызывает NodalOffsetTable.BuildFocusCurves()
```

<a id="sym-853277"></a>

## FDisplacementMapBlendPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFileRendering.cpp, строка 20 · prototype

```
FDisplacementMapBlendPS::DECLARE_GLOBAL_SHADER(FDisplacementMapBlendPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853278"></a>

## FDisplacementMapBlendPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFileRendering.cpp, строка 21 · prototype

```
FDisplacementMapBlendPS::SHADER_USE_PARAMETER_STRUCT(FDisplacementMapBlendPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853279"></a>

## FDisplacementMapBlendPS::SHADER_PARAMETER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFileRendering.cpp, строка 28 · function

```
FParameters, FDisplacementMapBlendPS::SHADER_PARAMETER(float,EvalFocus)
```

Границы Ctags · строки 28–47

```
46 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-853280"></a>

## LensFileRendering::ClearDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFileRendering.cpp, строка 55 · function

```
void LensFileRendering::ClearDisplacementMap(UTextureRenderTarget2D * OutRenderTarget)
```

AST · строки 55–74

```
57 Если (OutRenderTarget != nullptr)
59   Объявляет — const FTextureRenderTargetResource* const DestinationTextureResource = OutRenderTarget->GameThread_GetRenderTargetResource();
61   Вызывает ENQUEUE_RENDER_COMMAND(LensFileRendering_ClearDisplacementMap)( [DestinationTextureResource](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); const FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationTextureResource->TextureRHI, TEXT("OutputDisplacement"))); FLinearColor NoDistortionColor(0.0f, 0.0f, 0.0f, 0.0f); AddClearRenderTargetPass(GraphBuilder, OutputTexture, NoDistortionColor); GraphBuilder.Execute(); })
```

<a id="sym-853281"></a>

## LensFileRendering::ClearDisplacementMap::__anonb4890f500102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFileRendering.cpp, строка 63 · function

```
LensFileRendering::ClearDisplacementMap::__anonb4890f500102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 63–72

```
62 Захват лямбды — [DestinationTextureResource]
64 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
66 Объявляет — const FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationTextureResource->TextureRHI, TEXT("OutputDisplacement")));
68 Объявляет — FLinearColor NoDistortionColor(0.0f, 0.0f, 0.0f, 0.0f);
69 Вызывает AddClearRenderTargetPass(GraphBuilder, OutputTexture, NoDistortionColor)
71 Вызывает GraphBuilder.Execute()
```

<a id="sym-853282"></a>

## LensFileRendering::DrawBlendedDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFileRendering.cpp, строка 76 · function

```
bool LensFileRendering::DrawBlendedDisplacementMap(UTextureRenderTarget2D * OutRenderTarget,const FDisplacementMapBlendingParams & BlendParams,UTextureRenderTarget2D * SourceTextureOne,UTextureRenderTarget2D * SourceTextureTwo,UTextureRenderTarget2D * SourceTextureThree,UTextureRenderTarget2D * SourceTextureFour)
```

AST · строки 76–215

```
84 Если (SourceTextureOne == nullptr || OutRenderTarget == nullptr)
86   Возвращает false
90 Выбор ветви — switch (BlendParams.BlendType)
92   Ветка EDisplacementMapBlendType::TwoFocusOneZoom
93   Ветка EDisplacementMapBlendType::OneFocusTwoZoom
95     Если (SourceTextureTwo == nullptr)
97       Возвращает false
99     Выходит из ближайшего цикла или switch — break;
101   Ветка EDisplacementMapBlendType::TwoFocusTwoZoom
103     Если (SourceTextureTwo == nullptr || SourceTextureThree == nullptr || SourceTextureFour == nullptr)
105       Возвращает false
107     Выходит из ближайшего цикла или switch — break;
109   Ветка default
111     Выходит из ближайшего цикла или switch — break;
116 Объявляет — const FTextureRenderTargetResource* const SourceTextureOneResource = SourceTextureOne->GameThread_GetRenderTargetResource();
117 Объявляет — const FTextureRenderTargetResource* const SourceTextureTwoResource = SourceTextureTwo ? SourceTextureTwo->GameThread_GetRenderTargetResource() : nullptr;
118 Объявляет — const FTextureRenderTargetResource* const SourceTextureThreeResource = SourceTextureThree? SourceTextureThree->GameThread_GetRenderTargetResource() : nullptr;
119 Объявляет — const FTextureRenderTargetResource* const SourceTextureFourResource = SourceTextureFour ? SourceTextureFour->GameThread_GetRenderTargetResource() : nullptr;
120 Объявляет — const FTextureRenderTargetResource* const DestinationTextureResource = OutRenderTarget->GameThread_GetRenderTargetResource();
122 Вызывает ENQUEUE_RENDER_COMMAND(LensFileRendering_DrawBlendedDisplacementMap)( [SourceTextureOneResource, SourceTextureTwoResource, SourceTextureThreeResource, SourceTextureFourResource, BlendParams = BlendParams, DestinationTextureResource](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); FDisplacementMapBlendPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FDisplacementMapBlendPS::FParameters>(); //Setup always used parameters FRDGTextureRef TextureOne = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureOneResource->TextureRHI, TEXT("DisplacementMapOne"))); FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationTextureResource->TextureRHI, TEXT("OutputDisplacement"))); PassParameters->OutputTextureExtent = OutputTexture->Desc.Extent; PassParameters->SourceTextureSampler = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI(); PassParameters->SourceTextureOne = TextureOne; PassParameters->FxFyScale = FVector2f(BlendParams.FxFyScale); // LWC_TODO: Precision loss PassParameters->PrincipalPoint = FVector2f(BlendParams.PrincipalPoint); // LWC_TODO: Precision loss //Setup parameters based on blending type FDisplacementMapBlendPS::FPermutationDomain PermutationVector; switch(BlendParams.BlendType) { case EDisplacementMapBlendType::TwoFocusOneZoom: { PermutationVector.Set<FDisplacementMapBlendPS::FBlendType>(1); check(SourceTextureTwoResource); const FRDGTextureRef TextureTwo = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureTwoResource->TextureRHI, TEXT("DisplacementMapTwo"))); PassParameters->EvalFocus = BlendParams.EvalFocus; PassParameters->EvalZoom = BlendParams.EvalZoom; PassParameters->PatchCorners[0] = BlendParams.PatchCorners[0].ToVector(); PassParameters->PatchCorners[1] = BlendParams.PatchCorners[1].ToVector(); PassParameters->PatchCorners[2] = FVector4f::Zero(); PassParameters->PatchCorners[3] = FVector4f::Zero(); PassParameters->SourceTextureTwo = TextureTwo; break; } case EDisplacementMapBlendType::OneFocusTwoZoom: { PermutationVector.Set<FDisplacementMapBlendPS::FBlendType>(2); check(SourceTextureTwoResource); const FRDGTextureRef TextureTwo = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureTwoResource->TextureRHI, TEXT("DisplacementMapTwo"))); PassParameters->EvalFocus = BlendParams.EvalFocus; PassParameters->EvalZoom = BlendParams.EvalZoom; PassParameters->PatchCorners[0] = BlendParams.PatchCorners[0].ToVector(); PassParameters->PatchCorners[1] = BlendParams.PatchCorners[1].ToVector(); PassParameters->PatchCorners[2] = FVector4f::Zero(); PassParameters->PatchCorners[3] = FVector4f::Zero(); PassParameters->SourceTextureTwo = TextureTwo; break; } case EDisplacementMapBlendType::TwoFocusTwoZoom: { PermutationVector.Set<FDisplacementMapBlendPS::FBlendType>(3); check(SourceTextureTwoResource && SourceTextureThreeResource && SourceTextureFourResource); const FRDGTextureRef TextureTwo = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureTwoResource->TextureRHI, TEXT("DisplacementMapTwo"))); const FRDGTextureRef TextureThree = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureThreeResource->TextureRHI, TEXT("DisplacementMapThree"))); const FRDGTextureRef TextureFour = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureFourResource->TextureRHI, TEXT("DisplacementMapFour"))); PassParameters->EvalFocus = BlendParams.EvalFocus; PassParameters->EvalZoom = BlendParams.EvalZoom; PassParameters->PatchCorners[0] = BlendParams.PatchCorners[0].ToVector(); PassParameters->PatchCorners[1] = BlendParams.PatchCorners[1].ToVector(); PassParameters->PatchCorners[2] = BlendParams.PatchCorners[2].ToVector(); PassParameters->PatchCorners[3] = BlendParams.PatchCorners[3].ToVector(); PassParameters->SourceTextureTwo = TextureTwo; PassParameters->SourceTextureThree = TextureThree; PassParameters->SourceTextureFour = TextureFour; break; } case EDisplacementMapBlendType::OneFocusOneZoom: default: { PermutationVector.Set<FDisplacementMapBlendPS::FBlendType>(0); break; } } FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); const TShaderMapRef<FDisplacementMapBlendPS> PixelShader(GlobalShaderMap, PermutationVector); FScreenPassRenderTarget SceneColorRenderTarget(OutputTexture, ERenderTargetLoadAction::ELoad); PassParameters->RenderTargets[0] = SceneColorRenderTarget.GetRenderTargetBinding(); FPixelShaderUtils::AddFullscreenPass( GraphBuilder , GlobalShaderMap , RDG_EVENT_NAME("BlendingLensDisplacementMap") , PixelShader , PassParameters , FIntRect(0, 0, OutputTexture->Desc.Extent.X, OutputTexture->Desc.Extent.Y)); GraphBuilder.Execute(); })
214 Возвращает true
```

<a id="sym-853283"></a>

## LensFileRendering::DrawBlendedDisplacementMap::__anonb4890f500202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensFileRendering.cpp, строка 124 · function

```
LensFileRendering::DrawBlendedDisplacementMap::__anonb4890f500202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 124–212

```
123 Захват лямбды — [SourceTextureOneResource, SourceTextureTwoResource, SourceTextureThreeResource, SourceTextureFourResource, BlendParams = BlendParams, DestinationTextureResource]
125 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
127 Объявляет — FDisplacementMapBlendPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FDisplacementMapBlendPS::FParameters>();
130 Объявляет — FRDGTextureRef TextureOne = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureOneResource->TextureRHI, TEXT("DisplacementMapOne")));
131 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationTextureResource->TextureRHI, TEXT("OutputDisplacement")));
132 Записывает в PassParameters->OutputTextureExtent значение OutputTexture->Desc.Extent
133 Записывает в PassParameters->SourceTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
134 Записывает в PassParameters->SourceTextureOne значение TextureOne
135 Записывает в PassParameters->FxFyScale значение FVector2f(BlendParams.FxFyScale)
136 Записывает в PassParameters->PrincipalPoint значение FVector2f(BlendParams.PrincipalPoint)
139 Объявляет — FDisplacementMapBlendPS::FPermutationDomain PermutationVector;
140 Выбор ветви — switch(BlendParams.BlendType)
142   Ветка EDisplacementMapBlendType::TwoFocusOneZoom
144     Вызывает PermutationVector.Set<FDisplacementMapBlendPS::FBlendType>(1)
145     Вызывает check(SourceTextureTwoResource)
146     Объявляет — const FRDGTextureRef TextureTwo = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureTwoResource->TextureRHI, TEXT("DisplacementMapTwo")));
147     Записывает в PassParameters->EvalFocus значение BlendParams.EvalFocus
148     Записывает в PassParameters->EvalZoom значение BlendParams.EvalZoom
149     Записывает в PassParameters->PatchCorners[0] значение BlendParams.PatchCorners[0].ToVector()
150     Записывает в PassParameters->PatchCorners[1] значение BlendParams.PatchCorners[1].ToVector()
151     Записывает в PassParameters->PatchCorners[2] значение FVector4f::Zero()
152     Записывает в PassParameters->PatchCorners[3] значение FVector4f::Zero()
153     Записывает в PassParameters->SourceTextureTwo значение TextureTwo
154     Выходит из ближайшего цикла или switch — break;
156   Ветка EDisplacementMapBlendType::OneFocusTwoZoom
158     Вызывает PermutationVector.Set<FDisplacementMapBlendPS::FBlendType>(2)
159     Вызывает check(SourceTextureTwoResource)
160     Объявляет — const FRDGTextureRef TextureTwo = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureTwoResource->TextureRHI, TEXT("DisplacementMapTwo")));
161     Записывает в PassParameters->EvalFocus значение BlendParams.EvalFocus
162     Записывает в PassParameters->EvalZoom значение BlendParams.EvalZoom
163     Записывает в PassParameters->PatchCorners[0] значение BlendParams.PatchCorners[0].ToVector()
164     Записывает в PassParameters->PatchCorners[1] значение BlendParams.PatchCorners[1].ToVector()
165     Записывает в PassParameters->PatchCorners[2] значение FVector4f::Zero()
166     Записывает в PassParameters->PatchCorners[3] значение FVector4f::Zero()
167     Записывает в PassParameters->SourceTextureTwo значение TextureTwo
168     Выходит из ближайшего цикла или switch — break;
170   Ветка EDisplacementMapBlendType::TwoFocusTwoZoom
172     Вызывает PermutationVector.Set<FDisplacementMapBlendPS::FBlendType>(3)
173     Вызывает check(SourceTextureTwoResource && SourceTextureThreeResource && SourceTextureFourResource)
174     Объявляет — const FRDGTextureRef TextureTwo = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureTwoResource->TextureRHI, TEXT("DisplacementMapTwo")));
175     Объявляет — const FRDGTextureRef TextureThree = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureThreeResource->TextureRHI, TEXT("DisplacementMapThree")));
176     Объявляет — const FRDGTextureRef TextureFour = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTextureFourResource->TextureRHI, TEXT("DisplacementMapFour")));
177     Записывает в PassParameters->EvalFocus значение BlendParams.EvalFocus
178     Записывает в PassParameters->EvalZoom значение BlendParams.EvalZoom
179     Записывает в PassParameters->PatchCorners[0] значение BlendParams.PatchCorners[0].ToVector()
180     Записывает в PassParameters->PatchCorners[1] значение BlendParams.PatchCorners[1].ToVector()
181     Записывает в PassParameters->PatchCorners[2] значение BlendParams.PatchCorners[2].ToVector()
182     Записывает в PassParameters->PatchCorners[3] значение BlendParams.PatchCorners[3].ToVector()
183     Записывает в PassParameters->SourceTextureTwo значение TextureTwo
184     Записывает в PassParameters->SourceTextureThree значение TextureThree
185     Записывает в PassParameters->SourceTextureFour значение TextureFour
187     Выходит из ближайшего цикла или switch — break;
189   Ветка EDisplacementMapBlendType::OneFocusOneZoom
190   Ветка default
192     Вызывает PermutationVector.Set<FDisplacementMapBlendPS::FBlendType>(0)
193     Выходит из ближайшего цикла или switch — break;
197 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
198 Объявляет — const TShaderMapRef<FDisplacementMapBlendPS> PixelShader(GlobalShaderMap, PermutationVector);
200 Объявляет — FScreenPassRenderTarget SceneColorRenderTarget(OutputTexture, ERenderTargetLoadAction::ELoad);
201 Записывает в PassParameters->RenderTargets[0] значение SceneColorRenderTarget.GetRenderTargetBinding()
203 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder , GlobalShaderMap , RDG_EVENT_NAME("BlendingLensDisplacementMap") , PixelShader , PassParameters , FIntRect(0, 0, OutputTexture->Desc.Extent.X, OutputTexture->Desc.Extent.Y))
211 Вызывает GraphBuilder.Execute()
```

<a id="sym-853284"></a>

## LensInterpolationUtils::InterpolateProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 14 · prototype

```
void LensInterpolationUtils::InterpolateProperty(FProperty * Property,float InBlendWeight,const void * InFrameDataA,const void * InFrameDataB,void * OutFrameData)
```

[Разбор связанной реализации](symbols-0854.md#sym-853287)

<a id="sym-853285"></a>

## LensInterpolationUtils::Interpolate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 17 · function

```
void LensInterpolationUtils::Interpolate(const FStructProperty * StructProperty,float InBlendWeight,const void * DataA,const void * DataB,void * DataResult)
```

AST · строки 17–25

```
19 Объявляет — const Type* ValuePtrA = StructProperty->ContainerPtrToValuePtr<Type>(DataA);
20 Объявляет — const Type* ValuePtrB = StructProperty->ContainerPtrToValuePtr<Type>(DataB);
21 Объявляет — Type* ValuePtrResult = StructProperty->ContainerPtrToValuePtr<Type>(DataResult);
23 Объявляет — Type ValueResult = BlendValue(InBlendWeight, *ValuePtrA, *ValuePtrB);
24 Вызывает StructProperty->CopySingleValue(ValuePtrResult, &ValueResult)
```

<a id="sym-853286"></a>

## LensInterpolationUtils::Interpolate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 27 · function

```
void LensInterpolationUtils::Interpolate(const UStruct * InStruct,float InBlendWeight,const void * InFrameDataA,const void * InFrameDataB,void * OutFrameData)
```

AST · строки 27–71

```
29 Цикл — for (TFieldIterator<FProperty> Itt(InStruct); Itt; ++Itt)
31   Объявляет — FProperty* Property = *Itt;
33   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
36     Цикл — for (int32 DimIndex = 0; DimIndex < ArrayProperty->ArrayDim; ++DimIndex)
38       Объявляет — const void* Data0 = ArrayProperty->ContainerPtrToValuePtr<const void>(InFrameDataA, DimIndex);
39       Объявляет — const void* Data1 = ArrayProperty->ContainerPtrToValuePtr<const void>(InFrameDataB, DimIndex);
40       Объявляет — void* DataResult = ArrayProperty->ContainerPtrToValuePtr<void>(OutFrameData, DimIndex);
42       Объявляет — FScriptArrayHelper ArrayHelperA(ArrayProperty, Data0);
43       Объявляет — FScriptArrayHelper ArrayHelperB(ArrayProperty, Data1);
44       Объявляет — FScriptArrayHelper ArrayHelperResult(ArrayProperty, DataResult);
46       Объявляет — const int32 MinValue = FMath::Min(ArrayHelperA.Num(), ArrayHelperB.Num());
47       Вызывает ArrayHelperResult.Resize(MinValue)
49       Цикл — for (int32 ArrayIndex = 0; ArrayIndex < MinValue; ++ArrayIndex)
51         Вызывает InterpolateProperty(ArrayProperty->Inner, InBlendWeight, ArrayHelperA.GetRawPtr(ArrayIndex), ArrayHelperB.GetRawPtr(ArrayIndex), ArrayHelperResult.GetRawPtr(ArrayIndex))
55   Иначе
55     Если (Property->ArrayDim > 1)
57       Цикл — for (int32 DimIndex = 0; DimIndex < Property->ArrayDim; ++DimIndex)
59         Объявляет — const void* Data0 = Property->ContainerPtrToValuePtr<const void>(InFrameDataA, DimIndex);
60         Объявляет — const void* Data1 = Property->ContainerPtrToValuePtr<const void>(InFrameDataB, DimIndex);
61         Объявляет — void* DataResult = Property->ContainerPtrToValuePtr<void>(OutFrameData, DimIndex);
63         Вызывает InterpolateProperty(Property, InBlendWeight, Data0, Data1, DataResult)
66     Иначе
68       Вызывает InterpolateProperty(Property, InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
```

<a id="sym-853287"></a>

## LensInterpolationUtils::InterpolateProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 73 · function

```
void LensInterpolationUtils::InterpolateProperty(FProperty * Property,float InBlendWeight,const void * InDataA,const void * InDataB,void * OutData)
```

AST · строки 73–132

```
75 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
77   Если (StructProperty->Struct->GetFName() == NAME_Vector)
79     Вызывает Interpolate<FVector>(StructProperty, InBlendWeight, InDataA, InDataB, OutData)
81   Иначе
81     Если (StructProperty->Struct->GetFName() == NAME_Vector2D)
83       Вызывает Interpolate<FVector2D>(StructProperty, InBlendWeight, InDataA, InDataB, OutData)
85     Иначе
85       Если (StructProperty->Struct->GetFName() == NAME_Vector4)
87         Вызывает Interpolate<FVector4>(StructProperty, InBlendWeight, InDataA, InDataB, OutData)
89       Иначе
89         Если (StructProperty->Struct->GetFName() == NAME_Rotator)
91           Вызывает Interpolate<FRotator>(StructProperty, InBlendWeight, InDataA, InDataB, OutData)
93         Иначе
93           Если (StructProperty->Struct->GetFName() == NAME_Quat)
95             Вызывает Interpolate<FQuat>(StructProperty, InBlendWeight, InDataA, InDataB, OutData)
97           Иначе
99             Объявляет — const void* Data0 = StructProperty->ContainerPtrToValuePtr<const void>(InDataA);
100             Объявляет — const void* Data1 = StructProperty->ContainerPtrToValuePtr<const void>(InDataB);
101             Объявляет — void* DataResult = StructProperty->ContainerPtrToValuePtr<void>(OutData);
102             Вызывает Interpolate(StructProperty->Struct, InBlendWeight, Data0, Data1, DataResult)
105 Иначе
105   Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
107     Если (NumericProperty->IsFloatingPoint())
109       Объявляет — const void* Data0 = NumericProperty->ContainerPtrToValuePtr<const void>(InDataA);
110       Объявляет — const double Value0 = NumericProperty->GetFloatingPointPropertyValue(Data0);
111       Объявляет — const void* Data1 = NumericProperty->ContainerPtrToValuePtr<const void>(InDataB);
112       Объявляет — const double Value1 = NumericProperty->GetFloatingPointPropertyValue(Data1);
114       Объявляет — const double ValueResult = BlendValue(InBlendWeight, Value0, Value1);
116       Объявляет — void* DataResult = NumericProperty->ContainerPtrToValuePtr<void>(OutData);
117       Вызывает NumericProperty->SetFloatingPointPropertyValue(DataResult, ValueResult)
119     Иначе
119       Если (NumericProperty->IsInteger() && !NumericProperty->IsEnum())
121         Объявляет — const void* Data0 = NumericProperty->ContainerPtrToValuePtr<const void>(InDataA);
122         Объявляет — const int64 Value0 = NumericProperty->GetSignedIntPropertyValue(Data0);
123         Объявляет — const void* Data1 = NumericProperty->ContainerPtrToValuePtr<const void>(InDataB);
124         Объявляет — const int64 Value1 = NumericProperty->GetSignedIntPropertyValue(Data1);
126         Объявляет — const int64 ValueResult = BlendValue(InBlendWeight, Value0, Value1);
128         Объявляет — void* DataResult = NumericProperty->ContainerPtrToValuePtr<void>(OutData);
129         Вызывает NumericProperty->SetIntPropertyValue(DataResult, ValueResult)
```

<a id="sym-853288"></a>

## LensInterpolationUtils::GetBlendFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 134 · function

```
float LensInterpolationUtils::GetBlendFactor(float InValue,float ValueA,float ValueB)
```

AST · строки 134–148

```
137 Записывает в InValue значение FMath::Clamp(InValue, ValueA, ValueB)
139 Объявляет — const float Divider = ValueB - ValueA;
140 Если (!FMath::IsNearlyZero(Divider))
142   Возвращает (InValue - ValueA) / Divider
144 Иначе
146   Возвращает 1.0f
```

<a id="sym-853289"></a>

## LensInterpolationUtils::FTangentBezierCurve::Eval

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 150 · function

```
float LensInterpolationUtils::FTangentBezierCurve::Eval(float InX)
```

AST · строки 150–169

```
152 Если (FMath::IsNearlyEqual(X0, X1))
154   Возвращает Y0
157 Объявляет — constexpr float OneThird = 1.0f / 3.0f;
159 Объявляет — const float DeltaX = X1 - X0;
160 Объявляет — const float DeltaY = Y1 - Y0;
161 Объявляет — const float Alpha = (InX - X0) / DeltaX;
162 Объявляет — const float TangentScale = DeltaY / DeltaX;
164 Объявляет — const float P0 = Y0;
165 Объявляет — const float P3 = Y1;
166 Объявляет — const float P1 = P0 + (Tangent0 * TangentScale * DeltaX * OneThird);
167 Объявляет — const float P2 = P3 - (Tangent1 * TangentScale * DeltaX * OneThird);
168 Возвращает UE::Curves::BezierInterp(P0, P1, P2, P3, Alpha)
```

<a id="sym-853290"></a>

## LensInterpolationUtils::FTangentBezierCurve::EvalTangent

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 171 · function

```
float LensInterpolationUtils::FTangentBezierCurve::EvalTangent(float InX)
```

AST · строки 171–192

```
173 Если (FMath::IsNearlyEqual(X0, X1))
175   Возвращает Tangent0
178 Если (FMath::IsNearlyEqual(Y0, Y1))
180   Возвращает 0.0f
183 Объявляет — const float DeltaX = X1 - X0;
184 Объявляет — const float DeltaY = Y1 - Y0;
185 Объявляет — const float Alpha = (InX - X0) / DeltaX;
187 Объявляет — const float T0 = Tangent0 * DeltaY;
188 Объявляет — const float T2 = (3.0f - (Tangent1 + Tangent0)) * DeltaY;
189 Объявляет — const float T3 = Tangent1 * DeltaY;
191 Возвращает FMath::Lerp(FMath::Lerp(T0, T2, Alpha), FMath::Lerp(T2, T3, Alpha), Alpha) / DeltaY
```

<a id="sym-853291"></a>

## LensInterpolationUtils::FTangentBezierCurve::MultiEval

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 194 · function

```
TArray<float> LensInterpolationUtils::FTangentBezierCurve::MultiEval(float InX,const TArray<float> & InY0s,const TArray<float> & InY1s)
```

AST · строки 194–210

```
196 Вызывает check(InY0s.Num() == InY1s.Num())
198 Объявляет — TArray<float> Results;
199 Вызывает Results.AddZeroed(InY0s.Num())
201 Цикл — for (int32 Index = 0; Index < InY0s.Num(); ++Index)
203   Записывает в Y0 значение InY0s[Index]
204   Записывает в Y1 значение InY1s[Index]
206   Записывает в Results[Index] значение Eval(InX)
209 Возвращает Results
```

<a id="sym-853292"></a>

## LensInterpolationUtils::FCoonsPatch::Blend

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 212 · function

```
float LensInterpolationUtils::FCoonsPatch::Blend(const FVector2D & InPoint)
```

AST · строки 212–239

```
214 Объявляет — float Alpha = 0.0;
215 Если (!FMath::IsNearlyEqual(X0, X1))
217   Записывает в Alpha значение (InPoint.X - X0) / (X1 - X0)
220 Объявляет — float Beta = 0.0;
221 Если (!FMath::IsNearlyEqual(Y0, Y1))
223   Записывает в Beta значение (InPoint.Y - Y0) / (Y1 - Y0)
229 Объявляет — const float P00 = X0Curve.Eval(X0) + Y0Curve.Eval(Y0);
230 Объявляет — const float P01 = X0Curve.Eval(X1) + Y1Curve.Eval(Y0);
231 Объявляет — const float P10 = X1Curve.Eval(X0) + Y0Curve.Eval(Y1);
232 Объявляет — const float P11 = X1Curve.Eval(X1) + Y1Curve.Eval(Y1);
234 Объявляет — const float Lx = FMath::Lerp(X0Curve.Eval(InPoint.X), X1Curve.Eval(InPoint.X), Beta);
235 Объявляет — const float Ly = FMath::Lerp(Y0Curve.Eval(InPoint.Y), Y1Curve.Eval(InPoint.Y), Alpha);
236 Объявляет — const float B = FMath::BiLerp(P00, P01, P10, P11, Alpha, Beta);
238 Возвращает Lx + Ly - 0.5 * B
```

<a id="sym-853293"></a>

## LensInterpolationUtils::FTangentBezierCoonsPatch::Blend

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 241 · function

```
float LensInterpolationUtils::FTangentBezierCoonsPatch::Blend(const FVector2D & InPoint)
```

AST · строки 241–269

```
243 Объявляет — float Alpha = 0.0f;
244 Если (!FMath::IsNearlyEqual(YCurves[0].Coordinate, YCurves[1].Coordinate))
246   Записывает в Alpha значение (InPoint.X - YCurves[0].Coordinate) / (YCurves[1].Coordinate - YCurves[0].Coordinate)
249 Объявляет — float Beta = 0.0f;
250 Если (!FMath::IsNearlyEqual(XCurves[0].Coordinate, XCurves[1].Coordinate))
252   Записывает в Beta значение (InPoint.Y - XCurves[0].Coordinate) / (XCurves[1].Coordinate - XCurves[0].Coordinate)
255 Объявляет — const float Lx = FMath::Lerp(XCurves[0].TangentCurve.Eval(InPoint.X), XCurves[0].TangentCurve.Eval(InPoint.X), Beta);
256 Объявляет — const float Ly = FMath::Lerp(YCurves[0].TangentCurve.Eval(InPoint.Y), YCurves[0].TangentCurve.Eval(InPoint.Y), Alpha);
258 Объявляет — float PatchCorners[4];
259 Цикл — for (int32 Index = 0; Index < 4; ++Index)
261   Объявляет — const int32 XIndex = Index / 2;
262   Объявляет — const int32 YIndex = FMath::WrapExclusive(Index + 1, 0, 4) / 2;
264   Записывает в PatchCorners[Index] значение 0.5f * (XCurves[XIndex].TangentCurve.Eval(YCurves[YIndex].Coordinate) + YCurves[YIndex].TangentCurve.Eval(XCurves[XIndex].Coordinate))
267 Объявляет — const float B = FMath::BiLerp(PatchCorners[0], PatchCorners[1], PatchCorners[3], PatchCorners[2], Alpha, Beta);
268 Возвращает Lx + Ly - B
```

<a id="sym-853294"></a>

## LensInterpolationUtils::GetTangentCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 271 · function

```
FTangentBezierCurve LensInterpolationUtils::GetTangentCurve(const FRichCurve & Curve,float Time,float MinTime,float MaxTime)
```

AST · строки 271–328

```
273 Объявляет — FTangentBezierCurve OutCurve(MinTime, MaxTime, 0.0, 0.0, 0.0, 0.0);
275 Объявляет — const int32 NumKeys = Curve.GetNumKeys();
276 Если (NumKeys == 0)
278   Возвращает OutCurve
281 Если (Time < Curve.Keys[0].Time)
283   Записывает в OutCurve.X1 значение Curve.Keys[0].Time
284   Возвращает OutCurve
286 Если (Time >= Curve.Keys[NumKeys - 1].Time)
288   Записывает в OutCurve.X0 значение Curve.Keys[NumKeys - 1].Time
289   Возвращает OutCurve
293 Объявляет — int32 Start = 0;
294 Объявляет — int32 End = NumKeys - 1;
296 Цикл с условием — while (Start < End)
298   Объявляет — const int32 TestPos = Start + (End-Start) / 2;
299   Если (Time >= Curve.Keys[TestPos].Time)
301     Записывает в Start значение TestPos + 1
303   Иначе
305     Записывает в End значение TestPos
309 Объявляет — const FRichCurveKey& Prev = Curve.Keys[Start - 1];
310 Объявляет — const FRichCurveKey& Next = Curve.Keys[Start];
312 Записывает в OutCurve.X0 значение Prev.Time
313 Записывает в OutCurve.X1 значение Next.Time
315 Если (Prev.InterpMode == ERichCurveInterpMode::RCIM_Cubic)
317   Записывает в OutCurve.Tangent0 значение Prev.LeaveTangent
318   Записывает в OutCurve.Tangent1 значение Next.ArriveTangent
320 Иначе
322   Объявляет — float Slope = (Next.Value - Prev.Value) / (Next.Time - Prev.Time);
323   Записывает в OutCurve.Tangent0 значение Slope
324   Записывает в OutCurve.Tangent1 значение Slope
327 Возвращает OutCurve
```

<a id="sym-853295"></a>

## LensInterpolationUtils::GetDistortionInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 331 · function

```
TOptional<FDistortionInfo> LensInterpolationUtils::GetDistortionInfo(const FDistortionFocusPoint & FocusPoint,float Zoom)
```

AST · строки 331–340

```
333 Объявляет — FDistortionInfo DistortionInfo;
334 Если (FocusPoint.GetPoint(Zoom, DistortionInfo))
336   Возвращает DistortionInfo
339 Возвращает TOptional<FDistortionInfo>()
```

<a id="sym-853296"></a>

## LensInterpolationUtils::GetDisplacementMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 343 · function

```
void LensInterpolationUtils::GetDisplacementMaps(const FSTMapFocusPoint & FocusPoint,float Zoom,UTextureRenderTarget2D * & OutUndistortedMap,UTextureRenderTarget2D * & OutDistortedMap)
```

AST · строки 343–350

```
345 Если (const FSTMapZoomPoint* ZoomPoint = FocusPoint.GetZoomPoint(Zoom))
347   Записывает в OutUndistortedMap значение ZoomPoint->DerivedDistortionData.UndistortionDisplacementMap
348   Записывает в OutDistortedMap значение ZoomPoint->DerivedDistortionData.DistortionDisplacementMap
```

<a id="sym-853297"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 353 · function

```
void LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults(float InFocus,float InZoom,FDistortionMapBlendResults & OutResults) const
```

AST · строки 353–389

```
355 Если (bGenerateBlendingParams)
357   Записывает в OutResults.bValid значение true
359   Записывает в OutResults.BlendingParams значение FDisplacementMapBlendingParams()
360   Записывает в OutResults.BlendingParams->EvalFocus значение InFocus
361   Записывает в OutResults.BlendingParams->EvalZoom значение InZoom
364 Если (bGenerateBlendedDistortionParams)
366   Записывает в OutResults.bValid значение true
368   Записывает в OutResults.BlendedDistortionParams значение FDistortionInfo()
369   Записывает в OutResults.BlendedDistortionParams->Parameters значение DefaultDistortionParams
372 Если (bGenerateDistortionMaps)
374   Если (ProcessDisplacementMaps.IsBound() && UndistortedMaps.Num() == 4 && DistortedMaps.Num() == 4)
376     Записывает в OutResults.bValid значение true
378     Записывает в OutResults.UndistortedMaps значение UndistortedMaps
379     Записывает в OutResults.DistortedMaps значение DistortedMaps
383 Если (bGenerateBlendedOverscan && GetOverscan.IsBound())
385   Записывает в OutResults.bValid значение true
387   Записывает в OutResults.BlendedOverscan значение 1.0f
```

<a id="sym-853298"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.cpp, строка 392 · function

```
void LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults(float InFocus,float InZoom,FDistortionMapBlendResults & OutResults) const
```

AST · строки 392–419

```
394 Если (bGenerateBlendingParams)
396   Записывает в OutResults.bValid значение true
398   Записывает в OutResults.BlendingParams значение FDisplacementMapBlendingParams()
399   Записывает в OutResults.BlendingParams->EvalFocus значение InFocus
400   Записывает в OutResults.BlendingParams->EvalZoom значение InZoom
403 Если (bGenerateDistortionMaps)
405   Записывает в OutResults.bValid значение true
407   Записывает в OutResults.UndistortedMaps значение TArray<UTextureRenderTarget2D*>()
408   Записывает в OutResults.DistortedMaps значение TArray<UTextureRenderTarget2D*>()
409   Вызывает OutResults.UndistortedMaps->AddZeroed(4)
410   Вызывает OutResults.DistortedMaps->AddZeroed(4)
413 Если (bGenerateBlendedOverscan && GetOverscan.IsBound())
415   Записывает в OutResults.bValid значение true
417   Записывает в OutResults.BlendedOverscan значение 1.0f
```

<a id="sym-853299"></a>

## LensInterpolationUtils::BlendValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 20 · function

```
Type LensInterpolationUtils::BlendValue(float InBlendWeight,const Type & A,const Type & B)
```

Возвращает результат FMath::Lerp с аргументами A, B, InBlendWeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FMath::Lerp(A, B, InBlendWeight)
```

<a id="sym-853300"></a>

## LensInterpolationUtils::Interpolate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 25 · prototype

```
void LensInterpolationUtils::Interpolate(const UStruct * InStruct,float InBlendWeight,const void * InFrameDataA,const void * InFrameDataB,void * OutFrameData)
```

[Разбор связанной реализации](symbols-0854.md#sym-853286)

<a id="sym-853301"></a>

## LensInterpolationUtils::Interpolate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 28 · function

```
void LensInterpolationUtils::Interpolate(float InBlendWeight,const Type * InFrameDataA,const Type * InFrameDataB,Type * OutFrameData)
```

AST · строки 28–31

```
30 Вызывает Interpolate(Type::StaticStruct(), InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
```

<a id="sym-853302"></a>

## LensInterpolationUtils::GetBlendFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 33 · prototype

```
float LensInterpolationUtils::GetBlendFactor(float InValue,float ValueA,float ValueB)
```

[Разбор связанной реализации](symbols-0854.md#sym-853288)

<a id="sym-853303"></a>

## LensInterpolationUtils::FTangentBezierCurve::FTangentBezierCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 38 · function

```
LensInterpolationUtils::FTangentBezierCurve::FTangentBezierCurve(float InX0,float InX1,float InY0,float InY1,float InTangent0,float InTangent1)
```

AST · строки 38–46

```
39 Инициализирует — : X0(InX0) , X1(InX1) , Y0(InY0) , Y1(InY1) , Tangent0(InTangent0) , Tangent1(InTangent1)
46 Пустое тело функции.
```

<a id="sym-853304"></a>

## LensInterpolationUtils::FTangentBezierCurve::Eval

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 49 · prototype

```
float LensInterpolationUtils::FTangentBezierCurve::Eval(float InX)
```

[Разбор связанной реализации](symbols-0854.md#sym-853289)

Комментарий исходника

```
Evaluates the Bezier curve at the specified x value
```

<a id="sym-853305"></a>

## LensInterpolationUtils::FTangentBezierCurve::EvalTangent

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 52 · prototype

```
float LensInterpolationUtils::FTangentBezierCurve::EvalTangent(float InX)
```

[Разбор связанной реализации](symbols-0854.md#sym-853290)

Комментарий исходника

```
Evaluates the tangent of the Bezier curve at the specified x value
```

<a id="sym-853306"></a>

## LensInterpolationUtils::FTangentBezierCurve::MultiEval

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 55 · prototype

```
TArray<float> LensInterpolationUtils::FTangentBezierCurve::MultiEval(float InX,const TArray<float> & InY0s,const TArray<float> & InY1s)
```

[Разбор связанной реализации](symbols-0854.md#sym-853291)

Комментарий исходника

```
Evaluates the Bezier curve for each of the provided y values at the specified x value
```

<a id="sym-853307"></a>

## LensInterpolationUtils::FCoonsPatch::FCoonsPatch

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 83 · function

```
LensInterpolationUtils::FCoonsPatch::FCoonsPatch(const FRichCurve & X0Curve,const FRichCurve & X1Curve,const FRichCurve & Y0Curve,const FRichCurve & Y1Curve,float X0,float X1,float Y0,float Y1)
```

AST · строки 83–92

```
84 Инициализирует — : X0Curve(X0Curve) , X1Curve(X1Curve) , Y0Curve(Y0Curve) , Y1Curve(Y1Curve) , X0(X0) , X1(X1) , Y0(Y0) , Y1(Y1)
92 Пустое тело функции.
```

<a id="sym-853308"></a>

## LensInterpolationUtils::FCoonsPatch::Blend

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 95 · prototype

```
float LensInterpolationUtils::FCoonsPatch::Blend(const FVector2D & InPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853292)

Комментарий исходника

```
Computes the value of the patch at the specified point by blending between the four edge curves
```

<a id="sym-853309"></a>

## LensInterpolationUtils::FTangentBezierCoonsPatch::FPatchCurve::FPatchCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 138 · function

```
LensInterpolationUtils::FTangentBezierCoonsPatch::FPatchCurve::FPatchCurve(FTangentBezierCurve InTangentCurve,float InCoordinate)
```

AST · строки 138–141

```
139 Инициализирует — : TangentCurve(InTangentCurve) , Coordinate(InCoordinate)
141 Пустое тело функции.
```

<a id="sym-853310"></a>

## LensInterpolationUtils::FTangentBezierCoonsPatch::FTangentBezierCoonsPatch

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 144 · function

```
LensInterpolationUtils::FTangentBezierCoonsPatch::FTangentBezierCoonsPatch(const FPatchCurve & X0Curve,const FPatchCurve & X1Curve,const FPatchCurve & Y0Curve,const FPatchCurve & Y1Curve)
```

AST · строки 144–147

```
145 Инициализирует — : XCurves { X0Curve, X1Curve } , YCurves { Y0Curve, Y1Curve }
147 Пустое тело функции.
```

<a id="sym-853311"></a>

## LensInterpolationUtils::FTangentBezierCoonsPatch::Blend

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 150 · prototype

```
float LensInterpolationUtils::FTangentBezierCoonsPatch::Blend(const FVector2D & InPoint)
```

[Разбор связанной реализации](symbols-0854.md#sym-853293)

Комментарий исходника

```
Computes the value of the patch at the specified point by blending between the four edge curves
```

<a id="sym-853312"></a>

## LensInterpolationUtils::GetTangentCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 167 · prototype

```
FTangentBezierCurve LensInterpolationUtils::GetTangentCurve(const FRichCurve & Curve,float Time,float MinTime,float MaxTime)
```

[Разбор связанной реализации](symbols-0854.md#sym-853294)

Комментарий исходника

```
Constructs an appropriate tangent curve by seeking the nearest defined points that the specified Time is between
@param Curve The curve to find defined points from
@param Time The time value to find bounding points for
@param MinTime If no defined point can be found less than Time, use this time value as the minimum
@param MaxTime If no defined point can be found greater than Time, use this time value as the maximum
@return A tangent Bezier curve that can be interpolated on
```

<a id="sym-853313"></a>

## LensInterpolationUtils::IndexedParameterBlend

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 171 · function

```
bool LensInterpolationUtils::IndexedParameterBlend(const TArray<FocusPointType> & FocusPoints,const TArray<FocusCurveType> & FocusCurves,float InFocus,float InZoom,int32 NumParameters,TArray<float> & OutBlendedParameters)
```

AST · строки 171–236

```
173 Если (FocusPoints.Num() <= 0)
175   Возвращает false
178 Объявляет — const LensDataTableUtils::FPointNeighbors PointNeighbors = LensDataTableUtils::FindFocusPoints(InFocus, TConstArrayView<FocusPointType>(FocusPoints));
179 Объявляет — const LensDataTableUtils::FPointNeighbors CurveNeighbors = LensDataTableUtils::FindFocusCurves(InZoom, TConstArrayView<FocusCurveType>(FocusCurves));
180 Если (PointNeighbors.IsSinglePoint())
183   Цикл — for (int32 Index = 0; Index < NumParameters; ++Index)
185     Объявляет — const FRichCurve* Curve = FocusPoints[PointNeighbors.PreviousIndex].GetCurveForParameter(Index);
186     Если (!Curve)
188       Возвращает false
191     Вызывает OutBlendedParameters.Add(Curve->Eval(InZoom))
194   Возвращает true
197 Если (CurveNeighbors.IsSinglePoint())
200   Цикл — for (int32 Index = 0; Index < NumParameters; ++Index)
202     Объявляет — const FRichCurve* Curve = FocusCurves[CurveNeighbors.PreviousIndex].GetCurveForParameter(Index);
203     Если (!Curve)
205       Возвращает false
208     Вызывает OutBlendedParameters.Add(Curve->Eval(InFocus))
211   Возвращает true
214 Объявляет — const float X0 = FocusCurves[CurveNeighbors.PreviousIndex].Zoom;
215 Объявляет — const float X1 = FocusCurves[CurveNeighbors.NextIndex].Zoom;
216 Объявляет — const float Y0 = FocusPoints[PointNeighbors.PreviousIndex].Focus;
217 Объявляет — const float Y1 = FocusPoints[PointNeighbors.NextIndex].Focus;
219 Цикл — for (int32 Index = 0; Index < NumParameters; ++Index)
221   Объявляет — const FRichCurve* X0Curve = FocusPoints[PointNeighbors.PreviousIndex].GetCurveForParameter(Index);
222   Объявляет — const FRichCurve* X1Curve = FocusPoints[PointNeighbors.NextIndex].GetCurveForParameter(Index);
223   Объявляет — const FRichCurve* Y0Curve = FocusCurves[CurveNeighbors.PreviousIndex].GetCurveForParameter(Index);
224   Объявляет — const FRichCurve* Y1Curve = FocusCurves[CurveNeighbors.NextIndex].GetCurveForParameter(Index);
226   Если (!X0Curve || !X1Curve || !Y0Curve || !Y1Curve)
228     Возвращает false
231   Объявляет — FCoonsPatch CoonsPatch(*X0Curve, *X1Curve, *Y0Curve, *Y1Curve, X0, X1, Y0, Y1);
232   Вызывает OutBlendedParameters.Add(CoonsPatch.Blend(FVector2D(InZoom, InFocus)))
235 Возвращает true
```

<a id="sym-853314"></a>

## LensInterpolationUtils::GetDistortionInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 240 · function

```
TOptional<FDistortionInfo> LensInterpolationUtils::GetDistortionInfo(const typename TableType::FocusPointType & FocusPoint,float Zoom)
```

AST · строки 240–240

```
240 Возвращает TOptional<FDistortionInfo>()
```

<a id="sym-853315"></a>

## LensInterpolationUtils::GetDistortionInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 244 · prototype

```
TOptional<FDistortionInfo> LensInterpolationUtils::GetDistortionInfo(const FDistortionFocusPoint & FocusPoint,float Zoom)
```

[Разбор связанной реализации](symbols-0854.md#sym-853295)

Комментарий исходника

```
Template specialization of GetDistortionInfo for FDistortionTable
```

<a id="sym-853316"></a>

## LensInterpolationUtils::GetDisplacementMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 248 · function

```
void LensInterpolationUtils::GetDisplacementMaps(const typename TableType::FocusPointType & FocusPoint,float Zoom,UTextureRenderTarget2D * & OutUndistortedMap,UTextureRenderTarget2D * & OutDistortedMap)
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-853317"></a>

## LensInterpolationUtils::GetDisplacementMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 252 · prototype

```
void LensInterpolationUtils::GetDisplacementMaps(const FSTMapFocusPoint & FocusPoint,float Zoom,UTextureRenderTarget2D * & OutUndistortedMap,UTextureRenderTarget2D * & OutDistortedMap)
```

[Разбор связанной реализации](symbols-0854.md#sym-853296)

Комментарий исходника

```
Template specialization of GetDisplacementMaps for FSTMapTable
```

<a id="sym-853318"></a>

## LensInterpolationUtils::GetOnCurveFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 256 · function

```
LensDataTableUtils::FPointNeighbors LensInterpolationUtils::GetOnCurveFocusPoints(const TConstArrayView<typename TableType::FocusPointType> & FocusPoints,float PrevFocus,float NextFocus)
```

AST · строки 256–277

```
258 Объявляет — LensDataTableUtils::FPointNeighbors Result;
260 Объявляет — int32 PrevIndex = FocusPoints.IndexOfByPredicate([PrevFocus](const typename TableType::FocusPointType& FocusPoint) { return FMath::IsNearlyEqual(FocusPoint.Focus, PrevFocus); });
264 Объявляет — int32 NextIndex = FocusPoints.IndexOfByPredicate([NextFocus](const typename TableType::FocusPointType& FocusPoint) { return FMath::IsNearlyEqual(FocusPoint.Focus, NextFocus); });
269 Если (FocusPoints.IsValidIndex(PrevIndex) || FocusPoints.IsValidIndex(NextIndex))
272   Записывает в Result.PreviousIndex значение FocusPoints.IsValidIndex(PrevIndex) ? PrevIndex : NextIndex
273   Записывает в Result.NextIndex значение FocusPoints.IsValidIndex(NextIndex) ? NextIndex : PrevIndex
276 Возвращает Result
```

<a id="sym-853319"></a>

## LensInterpolationUtils::GetOnCurveFocusPoints::__anonf92560900102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 261 · function

```
LensInterpolationUtils::GetOnCurveFocusPoints::__anonf92560900102(const typename TableType::FocusPointType& FocusPoint)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [PrevFocus]
262 Возвращает FMath::IsNearlyEqual(FocusPoint.Focus, PrevFocus)
```

<a id="sym-853320"></a>

## LensInterpolationUtils::GetOnCurveFocusPoints::__anonf92560900202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 265 · function

```
LensInterpolationUtils::GetOnCurveFocusPoints::__anonf92560900202(const typename TableType::FocusPointType& FocusPoint)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [NextFocus]
266 Возвращает FMath::IsNearlyEqual(FocusPoint.Focus, NextFocus)
```

<a id="sym-853321"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 311 · prototype

```
LensInterpolationUtils::FDistortionMapBlendParams::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FGetInterpolatedImageCenter,float,float,FImageCenterInfo &)
```

Явное объявление · строки 311–311

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetInterpolatedImageCenter,float,float,FImageCenterInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-853322"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 316 · prototype

```
LensInterpolationUtils::FDistortionMapBlendParams::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FGetInterpolatedFocalLength,float,float,FFocalLengthInfo &)
```

Явное объявление · строки 316–316

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetInterpolatedFocalLength,float,float,FFocalLengthInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-853323"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::DECLARE_DELEGATE_ThreeParams

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 321 · prototype

```
LensInterpolationUtils::FDistortionMapBlendParams::DECLARE_DELEGATE_ThreeParams(FProcessDisplacementMaps,const FLensDistortionState &,UTextureRenderTarget2D *,UTextureRenderTarget2D *)
```

Явное объявление · строки 321–321

```
Объявляет одноадресный делегат. Аргументы объявления — (FProcessDisplacementMaps,const FLensDistortionState &,UTextureRenderTarget2D *,UTextureRenderTarget2D *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-853324"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 326 · prototype

```
LensInterpolationUtils::FDistortionMapBlendParams::DECLARE_DELEGATE_RetVal_ThreeParams(float,FGetOverscan,const FocusPointType &,float,const FLensDistortionState &)
```

Явное объявление · строки 326–326

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FGetOverscan,const FocusPointType &,float,const FLensDistortionState &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-853325"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 364 · function

```
void LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults(float InFocus,float InZoom,FDistortionMapBlendResults & OutResults) const
```

AST · строки 364–364

```
364 Пустое тело функции.
```

<a id="sym-853326"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 368 · prototype

```
void LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults(float InFocus,float InZoom,FDistortionMapBlendResults & OutResults) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0854.md#sym-853297) · [вариант 2](symbols-0854.md#sym-853298) · [вариант 3](symbols-0854.md#sym-853325)

<a id="sym-853327"></a>

## LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 371 · prototype

```
void LensInterpolationUtils::FDistortionMapBlendParams::InitializeResults(float InFocus,float InZoom,FDistortionMapBlendResults & OutResults) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0854.md#sym-853297) · [вариант 2](symbols-0854.md#sym-853298) · [вариант 3](symbols-0854.md#sym-853325)

<a id="sym-853328"></a>

## LensInterpolationUtils::DistortionMapBlend

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 375 · function

```
FDistortionMapBlendResults LensInterpolationUtils::DistortionMapBlend(const TableType & Table,float InFocus,float InZoom,const FDistortionMapBlendParams<TableType> & InParams)
```

AST · строки 375–799

```
377 Объявляет — FDistortionMapBlendResults Results;
379 Операция — using FocusPointType = typename TableType::FocusPointType;
380 Операция — using FocusCurveType = typename TableType::FocusCurveType;
382 Объявляет — TConstArrayView<FocusPointType> FocusPoints = Table.GetFocusPoints();
383 Объявляет — TConstArrayView<FocusCurveType> FocusCurves = Table.GetFocusCurves();
385 Если (FocusPoints.Num() <= 0)
387   Возвращает Results
390 Вызывает InParams.InitializeResults(InFocus, InZoom, Results)
391 Если (!Results.bValid)
394   Возвращает Results
397 Объявляет — const LensDataTableUtils::FPointNeighbors PointNeighbors = LensDataTableUtils::FindFocusPoints(InFocus, FocusPoints);
398 Объявляет — const LensDataTableUtils::FPointNeighbors CurveNeighbors = LensDataTableUtils::FindFocusCurves(InZoom, FocusCurves);
400 Объявляет — const FocusPointType& PrevFocusPoint = FocusPoints[PointNeighbors.PreviousIndex];
401 Объявляет — const FocusPointType& NextFocusPoint = FocusPoints[PointNeighbors.NextIndex];
402 Объявляет — const FocusCurveType& PrevFocusCurve = FocusCurves[CurveNeighbors.PreviousIndex];
403 Объявляет — const FocusCurveType& NextFocusCurve = FocusCurves[CurveNeighbors.NextIndex];
405 Операция — struct FCurveEndpoints { FDistortionInfo X0; FDistortionInfo X1; }
413 Объявляет — auto CreateCurveEndpoints = [&InParams](TOptional<FDistortionInfo> InX0, TOptional<FDistortionInfo> InX1) { if (InX0.IsSet() && InX1.IsSet()) { return FCurveEndpoints { InX0.GetValue(), InX1.GetValue() }; } if (InX0.IsSet()) { return FCurveEndpoints { InX0.GetValue(), InX0.GetValue() }; } if (InX1.IsSet()) { return FCurveEndpoints { InX1.GetValue(), InX1.GetValue() }; } FCurveEndpoints DefaultEndpoints; DefaultEndpoints.X0.Parameters = InParams.DefaultDistortionParams; DefaultEndpoints.X1.Parameters = InParams.DefaultDistortionParams; return DefaultEndpoints; };
438 Если (PointNeighbors.IsSinglePoint() && CurveNeighbors.IsSinglePoint() && PrevFocusPoint.MapBlendingCurve.FindKey(PrevFocusCurve.Zoom) != FKeyHandle::Invalid())
442   Объявляет — FLensDistortionState InterpolationState;
444   Объявляет — FDistortionInfo DefaultInfo;
445   Записывает в DefaultInfo.Parameters значение InParams.DefaultDistortionParams
447   Записывает в InterpolationState.DistortionInfo значение GetDistortionInfo<TableType>(PrevFocusPoint, PrevFocusCurve.Zoom).Get(DefaultInfo)
449   Если (InParams.GetInterpolatedImageCenter.IsBound())
451     Вызывает InParams.GetInterpolatedImageCenter.Execute(PrevFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationState.ImageCenter)
454   Если (InParams.GetInterpolatedFocalLength.IsBound())
456     Вызывает InParams.GetInterpolatedFocalLength.Execute(PrevFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationState.FocalLengthInfo)
459   Если (Results.BlendingParams.IsSet())
461     Записывает в Results.BlendingParams->BlendType значение EDisplacementMapBlendType::OneFocusOneZoom
462     Записывает в Results.BlendingParams->States[0] значение InterpolationState
465   Если (Results.BlendedDistortionParams.IsSet())
467     Записывает в Results.BlendedDistortionParams значение InterpolationState.DistortionInfo
470   Если (Results.UndistortedMaps.IsSet())
472     Вызывает GetDisplacementMaps<TableType>(PrevFocusPoint, PrevFocusCurve.Zoom, (*Results.UndistortedMaps)[0], (*Results.DistortedMaps)[0])
474     Если (InParams.ProcessDisplacementMaps.IsBound())
476       Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationState, (*Results.UndistortedMaps)[0], (*Results.DistortedMaps)[0])
480   Если (Results.BlendedOverscan.IsSet())
482     Записывает в Results.BlendedOverscan значение InParams.GetOverscan.Execute(PrevFocusPoint, PrevFocusCurve.Zoom, InterpolationState)
485 Иначе
485   Если (PointNeighbors.IsSinglePoint())
487     Объявляет — FTangentBezierCurve BlendCurve = GetTangentCurve(PrevFocusPoint.MapBlendingCurve, InZoom, PrevFocusCurve.Zoom, NextFocusCurve.Zoom);
488     Объявляет — FCurveEndpoints CurveEndpoints = CreateCurveEndpoints( GetDistortionInfo<TableType>(PrevFocusPoint, BlendCurve.X0), GetDistortionInfo<TableType>(PrevFocusPoint, BlendCurve.X1));
492     Объявляет — FLensDistortionState InterpolationStates[2];
493     Записывает в InterpolationStates[0].DistortionInfo значение CurveEndpoints.X0
494     Записывает в InterpolationStates[1].DistortionInfo значение CurveEndpoints.X1
496     Если (InParams.GetInterpolatedImageCenter.IsBound())
498       Вызывает InParams.GetInterpolatedImageCenter.Execute(PrevFocusPoint.Focus, BlendCurve.X0, InterpolationStates[0].ImageCenter)
499       Вызывает InParams.GetInterpolatedImageCenter.Execute(PrevFocusPoint.Focus, BlendCurve.X1, InterpolationStates[1].ImageCenter)
502     Если (InParams.GetInterpolatedFocalLength.IsBound())
504       Вызывает InParams.GetInterpolatedFocalLength.Execute(PrevFocusPoint.Focus, BlendCurve.X0, InterpolationStates[0].FocalLengthInfo)
505       Вызывает InParams.GetInterpolatedFocalLength.Execute(PrevFocusPoint.Focus, BlendCurve.X1, InterpolationStates[1].FocalLengthInfo)
508     Если (Results.BlendingParams.IsSet())
510       Записывает в Results.BlendingParams->BlendType значение EDisplacementMapBlendType::OneFocusTwoZoom
512       Записывает в Results.BlendingParams->PatchCorners[0] значение FDisplacementMapBlendPatchCorner(BlendCurve.X0, PrevFocusPoint.Focus, BlendCurve.Tangent0, 0.0)
513       Записывает в Results.BlendingParams->PatchCorners[1] значение FDisplacementMapBlendPatchCorner(BlendCurve.X1, PrevFocusPoint.Focus, BlendCurve.Tangent1, 0.0)
515       Записывает в Results.BlendingParams->States[0] значение InterpolationStates[0]
516       Записывает в Results.BlendingParams->States[1] значение InterpolationStates[1]
519     Если (Results.BlendedDistortionParams.IsSet())
521       Записывает в Results.BlendedDistortionParams->Parameters значение BlendCurve.MultiEval(InZoom, InterpolationStates[0].DistortionInfo.Parameters, InterpolationStates[0].DistortionInfo.Parameters)
524     Если (Results.UndistortedMaps.IsSet())
526       Вызывает GetDisplacementMaps<TableType>(PrevFocusPoint, BlendCurve.X0, (*Results.UndistortedMaps)[0], (*Results.DistortedMaps)[0])
527       Вызывает GetDisplacementMaps<TableType>(PrevFocusPoint, BlendCurve.X1, (*Results.UndistortedMaps)[1], (*Results.DistortedMaps)[1])
529       Если (InParams.ProcessDisplacementMaps.IsBound())
531         Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationStates[0], (*Results.UndistortedMaps)[0], (*Results.DistortedMaps)[0])
532         Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationStates[1], (*Results.UndistortedMaps)[1], (*Results.DistortedMaps)[1])
536     Если (Results.BlendedOverscan.IsSet())
538       Записывает в BlendCurve.Y0 значение InParams.GetOverscan.Execute(PrevFocusPoint, BlendCurve.X0, InterpolationStates[0])
539       Записывает в BlendCurve.Y1 значение InParams.GetOverscan.Execute(PrevFocusPoint, BlendCurve.X1, InterpolationStates[1])
541       Записывает в Results.BlendedOverscan значение BlendCurve.Eval(InZoom)
544   Иначе
544     Если (CurveNeighbors.IsSinglePoint())
546       Объявляет — FTangentBezierCurve BlendCurve = GetTangentCurve(PrevFocusCurve.MapBlendingCurve, InFocus, PrevFocusPoint.Focus, NextFocusPoint.Focus);
550       Объявляет — LensDataTableUtils::FPointNeighbors OnCurvePointNeighbors = GetOnCurveFocusPoints<TableType>(FocusPoints, BlendCurve.X0, BlendCurve.X1);
552       Объявляет — const FocusPointType& OnCurvePrevFocusPoint = FocusPoints[OnCurvePointNeighbors.PreviousIndex];
553       Объявляет — const FocusPointType& OnCurveNextFocusPoint = FocusPoints[OnCurvePointNeighbors.NextIndex];
555       Объявляет — FCurveEndpoints CurveEndpoints = CreateCurveEndpoints( GetDistortionInfo<TableType>(OnCurvePrevFocusPoint, PrevFocusCurve.Zoom), GetDistortionInfo<TableType>(OnCurveNextFocusPoint, PrevFocusCurve.Zoom));
559       Объявляет — FLensDistortionState InterpolationStates[2];
560       Записывает в InterpolationStates[0].DistortionInfo значение CurveEndpoints.X0
561       Записывает в InterpolationStates[1].DistortionInfo значение CurveEndpoints.X1
563       Если (InParams.GetInterpolatedImageCenter.IsBound())
565         Вызывает InParams.GetInterpolatedImageCenter.Execute(OnCurvePrevFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationStates[0].ImageCenter)
566         Вызывает InParams.GetInterpolatedImageCenter.Execute(OnCurveNextFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationStates[1].ImageCenter)
569       Если (InParams.GetInterpolatedFocalLength.IsBound())
571         Вызывает InParams.GetInterpolatedFocalLength.Execute(OnCurvePrevFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationStates[0].FocalLengthInfo)
572         Вызывает InParams.GetInterpolatedFocalLength.Execute(OnCurveNextFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationStates[1].FocalLengthInfo)
575       Если (Results.BlendingParams.IsSet())
577         Записывает в Results.BlendingParams->BlendType значение EDisplacementMapBlendType::TwoFocusOneZoom
579         Записывает в Results.BlendingParams->PatchCorners[0] значение FDisplacementMapBlendPatchCorner(PrevFocusCurve.Zoom, OnCurvePrevFocusPoint.Focus, 0.0f, BlendCurve.Tangent0)
580         Записывает в Results.BlendingParams->PatchCorners[1] значение FDisplacementMapBlendPatchCorner(PrevFocusCurve.Zoom, OnCurveNextFocusPoint.Focus, 0.0f, BlendCurve.Tangent1)
582         Записывает в Results.BlendingParams->States[0] значение InterpolationStates[0]
583         Записывает в Results.BlendingParams->States[1] значение InterpolationStates[1]
586       Если (Results.BlendedDistortionParams.IsSet())
588         Записывает в Results.BlendedDistortionParams->Parameters значение BlendCurve.MultiEval(InFocus, InterpolationStates[0].DistortionInfo.Parameters, InterpolationStates[1].DistortionInfo.Parameters)
591       Если (Results.UndistortedMaps.IsSet())
593         Вызывает GetDisplacementMaps<TableType>(OnCurvePrevFocusPoint, PrevFocusCurve.Zoom, (*Results.UndistortedMaps)[0], (*Results.DistortedMaps)[0])
594         Вызывает GetDisplacementMaps<TableType>(OnCurveNextFocusPoint, PrevFocusCurve.Zoom, (*Results.UndistortedMaps)[1], (*Results.DistortedMaps)[1])
596         Если (InParams.ProcessDisplacementMaps.IsBound())
598           Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationStates[0], (*Results.UndistortedMaps)[0], (*Results.DistortedMaps)[0])
599           Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationStates[1], (*Results.UndistortedMaps)[1], (*Results.DistortedMaps)[1])
603       Если (Results.BlendedOverscan.IsSet())
605         Записывает в BlendCurve.Y0 значение InParams.GetOverscan.Execute(OnCurvePrevFocusPoint, PrevFocusCurve.Zoom, InterpolationStates[0])
606         Записывает в BlendCurve.Y1 значение InParams.GetOverscan.Execute(OnCurveNextFocusPoint, PrevFocusCurve.Zoom, InterpolationStates[1])
608         Записывает в Results.BlendedOverscan значение BlendCurve.Eval(InFocus)
611     Иначе
621       Объявляет — FTangentBezierCoonsPatch CoonsPatch ( FTangentBezierCoonsPatch::FPatchCurve(GetTangentCurve(PrevFocusPoint.MapBlendingCurve, InZoom, PrevFocusCurve.Zoom, NextFocusCurve.Zoom), PrevFocusPoint.Focus), FTangentBezierCoonsPatch::FPatchCurve(GetTangentCurve(NextFocusPoint.MapBlendingCurve, InZoom, PrevFocusCurve.Zoom, NextFocusCurve.Zoom), NextFocusPoint.Focus), FTangentBezierCoonsPatch::FPatchCurve(GetTangentCurve(PrevFocusCurve.MapBlendingCurve, InFocus, PrevFocusPoint.Focus, NextFocusPoint.Focus), PrevFocusCurve.Zoom), FTangentBezierCoonsPatch::FPatchCurve(GetTangentCurve(NextFocusCurve.MapBlendingCurve, InFocus, PrevFocusPoint.Focus, NextFocusPoint.Focus), NextFocusCurve.Zoom) );
632       Записывает в CoonsPatch.XCurves[0].TangentCurve.Y0 значение CoonsPatch.XCurves[0].TangentCurve.X0
633       Записывает в CoonsPatch.XCurves[0].TangentCurve.Y1 значение CoonsPatch.XCurves[0].TangentCurve.X1
634       Записывает в CoonsPatch.XCurves[1].TangentCurve.Y0 значение CoonsPatch.XCurves[1].TangentCurve.X0
635       Записывает в CoonsPatch.XCurves[1].TangentCurve.Y1 значение CoonsPatch.XCurves[1].TangentCurve.X1
636       Записывает в CoonsPatch.YCurves[0].TangentCurve.Y0 значение CoonsPatch.YCurves[0].TangentCurve.X0
637       Записывает в CoonsPatch.YCurves[0].TangentCurve.Y1 значение CoonsPatch.YCurves[0].TangentCurve.X1
638       Записывает в CoonsPatch.YCurves[1].TangentCurve.Y0 значение CoonsPatch.YCurves[1].TangentCurve.X0
639       Записывает в CoonsPatch.YCurves[1].TangentCurve.Y1 значение CoonsPatch.YCurves[1].TangentCurve.X1
641       Объявляет — float XTangents[4] = { CoonsPatch.XCurves[0].TangentCurve.EvalTangent(PrevFocusCurve.Zoom), CoonsPatch.XCurves[0].TangentCurve.EvalTangent(NextFocusCurve.Zoom), CoonsPatch.XCurves[1].TangentCurve.EvalTangent(NextFocusCurve.Zoom), CoonsPatch.XCurves[1].TangentCurve.EvalTangent(PrevFocusCurve.Zoom) };
649       Объявляет — float YTangents[4] = { CoonsPatch.YCurves[0].TangentCurve.EvalTangent(PrevFocusPoint.Focus), CoonsPatch.YCurves[1].TangentCurve.EvalTangent(PrevFocusPoint.Focus), CoonsPatch.YCurves[1].TangentCurve.EvalTangent(NextFocusPoint.Focus), CoonsPatch.YCurves[0].TangentCurve.EvalTangent(NextFocusPoint.Focus) };
657       Объявляет — LensDataTableUtils::FPointNeighbors PrevCurvePointNeighbors = GetOnCurveFocusPoints<TableType>(FocusPoints, CoonsPatch.YCurves[0].TangentCurve.X0, CoonsPatch.YCurves[0].TangentCurve.X1);
658       Объявляет — LensDataTableUtils::FPointNeighbors NextCurvePointNeighbors = GetOnCurveFocusPoints<TableType>(FocusPoints, CoonsPatch.YCurves[1].TangentCurve.X0, CoonsPatch.YCurves[1].TangentCurve.X1);
660       Объявляет — const FocusPointType& PrevCurvePrevFocusPoint = FocusPoints[PrevCurvePointNeighbors.PreviousIndex];
661       Объявляет — const FocusPointType& PrevCurveNextFocusPoint = FocusPoints[PrevCurvePointNeighbors.NextIndex];
662       Объявляет — const FocusPointType& NextCurvePrevFocusPoint = FocusPoints[NextCurvePointNeighbors.PreviousIndex];
663       Объявляет — const FocusPointType& NextCurveNextFocusPoint = FocusPoints[NextCurvePointNeighbors.NextIndex];
665       Объявляет — FLensDistortionState InterpolationStates[4];
666       Объявляет — FDistortionInfo InterpolatedDistortionInfo;
669       Объявляет — FCurveEndpoints XCurveEndpoints[2] = { CreateCurveEndpoints( GetDistortionInfo<TableType>(PrevFocusPoint, CoonsPatch.XCurves[0].TangentCurve.X0), GetDistortionInfo<TableType>(PrevFocusPoint, CoonsPatch.XCurves[0].TangentCurve.X1) ), CreateCurveEndpoints( GetDistortionInfo<TableType>(NextFocusPoint, CoonsPatch.XCurves[1].TangentCurve.X0), GetDistortionInfo<TableType>(NextFocusPoint, CoonsPatch.XCurves[1].TangentCurve.X1) ) };
681       Объявляет — FCurveEndpoints YCurveEndpoints[2] = { CreateCurveEndpoints( GetDistortionInfo<TableType>(PrevCurvePrevFocusPoint, PrevFocusCurve.Zoom), GetDistortionInfo<TableType>(PrevCurveNextFocusPoint, PrevFocusCurve.Zoom) ), CreateCurveEndpoints( GetDistortionInfo<TableType>(NextCurvePrevFocusPoint, NextFocusCurve.Zoom), GetDistortionInfo<TableType>(NextCurveNextFocusPoint, NextFocusCurve.Zoom) ) };
693       Объявляет — const int32 NumParams = InParams.DefaultDistortionParams.Num();
694       Вызывает InterpolationStates[0].DistortionInfo.Parameters.AddZeroed(NumParams)
695       Вызывает InterpolationStates[1].DistortionInfo.Parameters.AddZeroed(NumParams)
696       Вызывает InterpolationStates[2].DistortionInfo.Parameters.AddZeroed(NumParams)
697       Вызывает InterpolationStates[3].DistortionInfo.Parameters.AddZeroed(NumParams)
698       Вызывает InterpolatedDistortionInfo.Parameters.AddZeroed(NumParams)
700       Цикл — for (int Index = 0; Index < NumParams; ++Index)
702         Записывает в CoonsPatch.XCurves[0].TangentCurve.Y0 значение XCurveEndpoints[0].X0.Parameters[Index]
703         Записывает в CoonsPatch.XCurves[0].TangentCurve.Y1 значение XCurveEndpoints[0].X1.Parameters[Index]
704         Записывает в CoonsPatch.XCurves[1].TangentCurve.Y0 значение XCurveEndpoints[1].X0.Parameters[Index]
705         Записывает в CoonsPatch.XCurves[1].TangentCurve.Y1 значение XCurveEndpoints[1].X1.Parameters[Index]
707         Записывает в CoonsPatch.YCurves[0].TangentCurve.Y0 значение YCurveEndpoints[0].X0.Parameters[Index]
708         Записывает в CoonsPatch.YCurves[0].TangentCurve.Y1 значение YCurveEndpoints[0].X1.Parameters[Index]
709         Записывает в CoonsPatch.YCurves[1].TangentCurve.Y0 значение YCurveEndpoints[1].X0.Parameters[Index]
710         Записывает в CoonsPatch.YCurves[1].TangentCurve.Y1 значение YCurveEndpoints[1].X1.Parameters[Index]
712         Записывает в InterpolationStates[0].DistortionInfo.Parameters[Index] значение CoonsPatch.Blend(FVector2D(PrevFocusCurve.Zoom, PrevFocusPoint.Focus))
713         Записывает в InterpolationStates[1].DistortionInfo.Parameters[Index] значение CoonsPatch.Blend(FVector2D(NextFocusCurve.Zoom, PrevFocusPoint.Focus))
714         Записывает в InterpolationStates[2].DistortionInfo.Parameters[Index] значение CoonsPatch.Blend(FVector2D(NextFocusCurve.Zoom, NextFocusPoint.Focus))
715         Записывает в InterpolationStates[3].DistortionInfo.Parameters[Index] значение CoonsPatch.Blend(FVector2D(PrevFocusCurve.Zoom, NextFocusPoint.Focus))
717         Записывает в InterpolatedDistortionInfo.Parameters[Index] значение CoonsPatch.Blend(FVector2D(InZoom, InFocus))
720       Если (InParams.GetInterpolatedImageCenter.IsBound())
722         Вызывает InParams.GetInterpolatedImageCenter.Execute(PrevFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationStates[0].ImageCenter)
723         Вызывает InParams.GetInterpolatedImageCenter.Execute(PrevFocusPoint.Focus, NextFocusCurve.Zoom, InterpolationStates[1].ImageCenter)
724         Вызывает InParams.GetInterpolatedImageCenter.Execute(NextFocusPoint.Focus, NextFocusCurve.Zoom, InterpolationStates[2].ImageCenter)
725         Вызывает InParams.GetInterpolatedImageCenter.Execute(NextFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationStates[3].ImageCenter)
728       Если (InParams.GetInterpolatedFocalLength.IsBound())
730         Вызывает InParams.GetInterpolatedFocalLength.Execute(PrevFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationStates[0].FocalLengthInfo)
731         Вызывает InParams.GetInterpolatedFocalLength.Execute(PrevFocusPoint.Focus, NextFocusCurve.Zoom, InterpolationStates[1].FocalLengthInfo)
732         Вызывает InParams.GetInterpolatedFocalLength.Execute(NextFocusPoint.Focus, NextFocusCurve.Zoom, InterpolationStates[2].FocalLengthInfo)
733         Вызывает InParams.GetInterpolatedFocalLength.Execute(NextFocusPoint.Focus, PrevFocusCurve.Zoom, InterpolationStates[3].FocalLengthInfo)
736       Если (Results.BlendingParams.IsSet())
738         Записывает в Results.BlendingParams->BlendType значение EDisplacementMapBlendType::TwoFocusTwoZoom
740         Записывает в Results.BlendingParams->PatchCorners[0] значение FDisplacementMapBlendPatchCorner(PrevFocusCurve.Zoom, PrevFocusPoint.Focus, XTangents[0], YTangents[0])
741         Записывает в Results.BlendingParams->PatchCorners[1] значение FDisplacementMapBlendPatchCorner(NextFocusCurve.Zoom, PrevFocusPoint.Focus, XTangents[1], YTangents[1])
742         Записывает в Results.BlendingParams->PatchCorners[2] значение FDisplacementMapBlendPatchCorner(NextFocusCurve.Zoom, NextFocusPoint.Focus, XTangents[2], YTangents[2])
743         Записывает в Results.BlendingParams->PatchCorners[3] значение FDisplacementMapBlendPatchCorner(PrevFocusCurve.Zoom, NextFocusPoint.Focus, XTangents[3], YTangents[3])
745         Записывает в Results.BlendingParams->States[0] значение InterpolationStates[0]
746         Записывает в Results.BlendingParams->States[1] значение InterpolationStates[1]
747         Записывает в Results.BlendingParams->States[2] значение InterpolationStates[2]
748         Записывает в Results.BlendingParams->States[3] значение InterpolationStates[3]
751       Если (Results.BlendedDistortionParams.IsSet())
753         Записывает в Results.BlendedDistortionParams значение InterpolatedDistortionInfo
756       Если (Results.UndistortedMaps.IsSet())
758         Вызывает GetDisplacementMaps<TableType>(PrevFocusPoint, PrevFocusCurve.Zoom, (*Results.UndistortedMaps)[0], (*Results.DistortedMaps)[0])
759         Вызывает GetDisplacementMaps<TableType>(PrevFocusPoint, NextFocusCurve.Zoom, (*Results.UndistortedMaps)[1], (*Results.DistortedMaps)[1])
760         Вызывает GetDisplacementMaps<TableType>(NextFocusPoint, NextFocusCurve.Zoom, (*Results.UndistortedMaps)[2], (*Results.DistortedMaps)[2])
761         Вызывает GetDisplacementMaps<TableType>(NextFocusPoint, PrevFocusCurve.Zoom, (*Results.UndistortedMaps)[3], (*Results.DistortedMaps)[3])
763         Если (InParams.ProcessDisplacementMaps.IsBound())
765           Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationStates[0], (*Results.UndistortedMaps)[0], (*Results.DistortedMaps)[0])
766           Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationStates[1], (*Results.UndistortedMaps)[1], (*Results.DistortedMaps)[1])
767           Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationStates[2], (*Results.UndistortedMaps)[2], (*Results.DistortedMaps)[2])
768           Вызывает InParams.ProcessDisplacementMaps.Execute(InterpolationStates[3], (*Results.UndistortedMaps)[3], (*Results.DistortedMaps)[3])
772       Если (Results.BlendedOverscan.IsSet())
778         Объявляет — float Overscans[4] = { InParams.GetOverscan.Execute(PrevFocusPoint, PrevFocusCurve.Zoom, InterpolationStates[0]), InParams.GetOverscan.Execute(PrevFocusPoint, NextFocusCurve.Zoom, InterpolationStates[1]), InParams.GetOverscan.Execute(NextFocusPoint, NextFocusCurve.Zoom, InterpolationStates[2]), InParams.GetOverscan.Execute(NextFocusPoint, PrevFocusCurve.Zoom, InterpolationStates[3]), };
786         Объявляет — FTangentBezierCoonsPatch OverscanCoonsPatch ( FTangentBezierCoonsPatch::FPatchCurve(FTangentBezierCurve(PrevFocusCurve.Zoom, NextFocusCurve.Zoom, Overscans[0], Overscans[1], XTangents[0], XTangents[1]), PrevFocusPoint.Focus), FTangentBezierCoonsPatch::FPatchCurve(FTangentBezierCurve(PrevFocusCurve.Zoom, NextFocusCurve.Zoom, Overscans[3], Overscans[2], XTangents[3], XTangents[2]), NextFocusPoint.Focus), FTangentBezierCoonsPatch::FPatchCurve(FTangentBezierCurve(PrevFocusPoint.Focus, NextFocusPoint.Focus, Overscans[0], Overscans[3], YTangents[0], YTangents[3]), PrevFocusCurve.Zoom), FTangentBezierCoonsPatch::FPatchCurve(FTangentBezierCurve(PrevFocusPoint.Focus, NextFocusPoint.Focus, Overscans[1], Overscans[2], YTangents[1], YTangents[2]), NextFocusCurve.Zoom) );
794         Записывает в Results.BlendedOverscan значение OverscanCoonsPatch.Blend(FVector2D(InZoom, InFocus))
798 Возвращает Results
```

<a id="sym-853329"></a>

## LensInterpolationUtils::DistortionMapBlend::__anonf92560900302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/LensInterpolationUtils.h, строка 414 · function

```
LensInterpolationUtils::DistortionMapBlend::__anonf92560900302(TOptional<FDistortionInfo> InX0, TOptional<FDistortionInfo> InX1)
```

Лямбда AST · строки 414–436

```
413 Захват лямбды — [&InParams]
415 Если (InX0.IsSet() && InX1.IsSet())
417   Возвращает FCurveEndpoints { InX0.GetValue(), InX1.GetValue() }
420 Если (InX0.IsSet())
422   Возвращает FCurveEndpoints { InX0.GetValue(), InX0.GetValue() }
425 Если (InX1.IsSet())
427   Возвращает FCurveEndpoints { InX1.GetValue(), InX1.GetValue() }
430 Объявляет — FCurveEndpoints DefaultEndpoints;
432 Записывает в DefaultEndpoints.X0.Parameters значение InParams.DefaultDistortionParams
433 Записывает в DefaultEndpoints.X1.Parameters значение InParams.DefaultDistortionParams
435 Возвращает DefaultEndpoints
```

<a id="sym-853330"></a>

## UAnamorphicLensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/AnamorphicLensModel.cpp, строка 7 · function

```
UScriptStruct * UAnamorphicLensModel::GetParameterStruct() const
```

Возвращает результат FAnamorphicDistortionParameters::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FAnamorphicDistortionParameters::StaticStruct()
```

<a id="sym-853331"></a>

## UAnamorphicLensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/AnamorphicLensModel.cpp, строка 12 · function

```
FName UAnamorphicLensModel::GetModelName() const
```

Возвращает результат FName с аргументами "3DE4 Anamorphic Standard Degree 4". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FName("3DE4 Anamorphic Standard Degree 4")
```

<a id="sym-853332"></a>

## UAnamorphicLensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/AnamorphicLensModel.cpp, строка 17 · function

```
FName UAnamorphicLensModel::GetShortModelName() const
```

Возвращает результат TEXT с аргументами "3DE4 Anamorphic Standard Degree 4". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("3DE4 Anamorphic Standard Degree 4")
```

<a id="sym-853333"></a>

## UBrownConradyDULensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/BrownConradyDULensModel.cpp, строка 7 · function

```
UScriptStruct * UBrownConradyDULensModel::GetParameterStruct() const
```

Возвращает результат FBrownConradyUDDistortionParameters::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–11

```
10 Возвращает FBrownConradyUDDistortionParameters::StaticStruct()
```

<a id="sym-853334"></a>

## UBrownConradyDULensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/BrownConradyDULensModel.cpp, строка 13 · function

```
FName UBrownConradyDULensModel::GetModelName() const
```

Возвращает результат FName с аргументами "Brown-Conrady D-U". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FName("Brown-Conrady D-U")
```

<a id="sym-853335"></a>

## UBrownConradyDULensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/BrownConradyDULensModel.cpp, строка 18 · function

```
FName UBrownConradyDULensModel::GetShortModelName() const
```

Возвращает результат FName с аргументами "Brown-Conrady D-U". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FName("Brown-Conrady D-U")
```

<a id="sym-853336"></a>

## UBrownConradyUDLensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/BrownConradyUDLensModel.cpp, строка 7 · function

```
UScriptStruct * UBrownConradyUDLensModel::GetParameterStruct() const
```

Возвращает результат FBrownConradyUDDistortionParameters::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FBrownConradyUDDistortionParameters::StaticStruct()
```

<a id="sym-853337"></a>

## UBrownConradyUDLensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/BrownConradyUDLensModel.cpp, строка 12 · function

```
FName UBrownConradyUDLensModel::GetModelName() const
```

Возвращает результат FName с аргументами "Brown-Conrady U-D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FName("Brown-Conrady U-D")
```

<a id="sym-853338"></a>

## UBrownConradyUDLensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/BrownConradyUDLensModel.cpp, строка 17 · function

```
FName UBrownConradyUDLensModel::GetShortModelName() const
```

Возвращает результат TEXT с аргументами "Brown-Conrady U-D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("Brown-Conrady U-D")
```

<a id="sym-853339"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/LensModel.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLensModel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-853340"></a>

## ULensModel::GetParameterDisplayNames

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/LensModel.cpp, строка 17 · function

```
TArray<FText> ULensModel::GetParameterDisplayNames() const
```

AST · строки 17–36

```
19 Объявляет — TArray<FText> ParameterNames;
21 Объявляет — UScriptStruct* TypeStruct = GetParameterStruct();
23 Цикл — for (TFieldIterator<FProperty> It(TypeStruct); It; ++It)
25   Если (FFloatProperty* Property = CastField<FFloatProperty>(*It))
27     Вызывает ParameterNames.Add(Property->GetDisplayNameText())
29   Иначе
31     Вызывает UE_LOGF(LogLensModel, Warning, "Property '%ls' was skipped because its type was not float", *(It->GetNameCPP()))
35 Возвращает ParameterNames
```

<a id="sym-853341"></a>

## ULensModel::GetDefaultParameterArray

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/LensModel.cpp, строка 40 · function

```
void ULensModel::GetDefaultParameterArray(TArray<float> & OutParameterValues) const
```

AST · строки 40–44

```
42 Объявляет — FStructOnScope StructOnScope{ GetParameterStruct() };
43 Вызывает ToArray<FStructOnScope>(StructOnScope, OutParameterValues)
```

<a id="sym-853342"></a>

## ULensModel::GetNumParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/LensModel.cpp, строка 46 · function

```
uint32 ULensModel::GetNumParameters() const
```

AST · строки 46–64

```
48 Объявляет — UScriptStruct* TypeStruct = GetParameterStruct();
50 Объявляет — uint32 NumParameters = 0;
51 Цикл — for (TFieldIterator<FProperty> It(TypeStruct); It; ++It)
53   Если (FFloatProperty* Property = CastField<FFloatProperty>(*It))
55     Операция — ++NumParameters
57   Иначе
59     Вызывает UE_LOGF(LogLensModel, Warning, "Property '%ls' was skipped because its type was not float", *(It->GetNameCPP()))
63 Возвращает NumParameters
```

<a id="sym-853343"></a>

## ULensModel::GetHandlerClass

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/LensModel.cpp, строка 66 · function

```
TSubclassOf<ULensDistortionModelHandlerBase> ULensModel::GetHandlerClass(TSubclassOf<ULensModel> LensModel)
```

AST · строки 66–83

```
68 Если (LensModel)
71   Цикл — for (TObjectIterator<UClass> It; It; ++It)
73     Если (It->IsChildOf(ULensDistortionModelHandlerBase::StaticClass()) && !It->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
75       Если (It->GetDefaultObject<ULensDistortionModelHandlerBase>()->IsModelSupported(LensModel))
77         Возвращает *It
82 Возвращает nullptr
```

<a id="sym-853344"></a>

## ULensModel::ToArray_Internal

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/LensModel.cpp, строка 85 · function

```
void ULensModel::ToArray_Internal(const UScriptStruct * TypeStruct,const void * SrcData,TArray<float> & DstArray) const
```

AST · строки 85–106

```
87 Если (TypeStruct != GetParameterStruct())
89   Вызывает UE_LOGF(LogLensModel, Error, "TypeStruct does not match the distortion parameter struct supported by this model")
90   Завершает вызов без значения
93 Вызывает DstArray.Reset(GetNumParameters())
94 Цикл — for (TFieldIterator<FProperty> It(TypeStruct); It; ++It)
96   Если (FFloatProperty* Prop = CastField<FFloatProperty>(*It))
98     Объявляет — const float* Tmp = Prop->ContainerPtrToValuePtr<float>(SrcData);
99     Вызывает DstArray.Add(*Tmp)
101   Иначе
103     Вызывает UE_LOGF(LogLensModel, Warning, "Property '%ls' was skipped because its type was not float", *(It->GetNameCPP()))
```

<a id="sym-853345"></a>

## ULensModel::FromArray_Internal

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/LensModel.cpp, строка 108 · function

```
void ULensModel::FromArray_Internal(UScriptStruct * TypeStruct,const TArray<float> & SrcArray,void * DstData)
```

AST · строки 108–134

```
110 Если (TypeStruct != GetParameterStruct())
112   Вызывает UE_LOGF(LogLensModel, Error, "TypeStruct does not match the distortion parameter struct supported by this model")
113   Завершает вызов без значения
116 Если (SrcArray.Num() != GetNumParameters())
118   Завершает вызов без значения
121 Объявляет — uint32 Index = 0;
122 Цикл — for (TFieldIterator<FProperty> It(TypeStruct); It; ++It)
124   Если (FFloatProperty* Prop = CastField<FFloatProperty>(*It))
126     Вызывает Prop->SetPropertyValue_InContainer(DstData, SrcArray[Index])
127     Операция — ++Index
129   Иначе
131     Вызывает UE_LOGF(LogLensModel, Warning, "Property '%ls' was skipped because its type was not float", *(It->GetNameCPP()))
```

<a id="sym-853346"></a>

## USphericalLensModel::GetParameterStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/SphericalLensModel.cpp, строка 7 · function

```
UScriptStruct * USphericalLensModel::GetParameterStruct() const
```

Возвращает результат FSphericalDistortionParameters::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FSphericalDistortionParameters::StaticStruct()
```

<a id="sym-853347"></a>

## USphericalLensModel::GetModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/SphericalLensModel.cpp, строка 12 · function

```
FName USphericalLensModel::GetModelName() const
```

Возвращает результат FName с аргументами "Spherical Lens Model". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FName("Spherical Lens Model")
```

<a id="sym-853348"></a>

## USphericalLensModel::GetShortModelName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Models/SphericalLensModel.cpp, строка 17 · function

```
FName USphericalLensModel::GetShortModelName() const
```

Возвращает результат TEXT с аргументами "Spherical". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("Spherical")
```

<a id="sym-853349"></a>

## FCrosshairOverlayPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/OverlayRendering.cpp, строка 18 · prototype

```
FCrosshairOverlayPS::DECLARE_GLOBAL_SHADER(FCrosshairOverlayPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853350"></a>

## FCrosshairOverlayPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/OverlayRendering.cpp, строка 19 · prototype

```
FCrosshairOverlayPS::SHADER_USE_PARAMETER_STRUCT(FCrosshairOverlayPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853351"></a>

## OverlayRendering::DrawCrosshairOverlay

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/OverlayRendering.cpp, строка 39 · function

```
bool OverlayRendering::DrawCrosshairOverlay(UTextureRenderTarget2D * OutRenderTarget,const FCrosshairOverlayParams & CrosshairParams)
```

AST · строки 39–85

```
41 Если (OutRenderTarget == nullptr)
43   Возвращает false
46 Объявляет — const FTextureRenderTargetResource* const DestinationTextureResource = OutRenderTarget->GameThread_GetRenderTargetResource();
48 Если (!DestinationTextureResource)
50   Возвращает false
53 Вызывает ENQUEUE_RENDER_COMMAND(OverlayRendering_CrosshairOverlay)( [DestinationTextureResource, CrosshairParams](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); FCrosshairOverlayPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCrosshairOverlayPS::FParameters>(); FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationTextureResource->TextureRHI, TEXT("OutputOverlay"))); PassParameters->OutputTextureExtent = OutputTexture->Desc.Extent; PassParameters->PrincipalPoint = CrosshairParams.PrincipalPoint; PassParameters->LengthInPixels = CrosshairParams.LengthInPixels; PassParameters->GapSizeInPixels = CrosshairParams.GapSizeInPixels; PassParameters->OutputColor = CrosshairParams.CrosshairColor; FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); const TShaderMapRef<FCrosshairOverlayPS> PixelShader(GlobalShaderMap); FScreenPassRenderTarget SceneColorRenderTarget(OutputTexture, ERenderTargetLoadAction::ELoad); PassParameters->RenderTargets[0] = SceneColorRenderTarget.GetRenderTargetBinding(); FPixelShaderUtils::AddFullscreenPass( GraphBuilder , GlobalShaderMap , RDG_EVENT_NAME("CrosshairOverlay") , PixelShader , PassParameters , FIntRect(0, 0, OutputTexture->Desc.Extent.X, OutputTexture->Desc.Extent.Y)); GraphBuilder.Execute(); })
84 Возвращает true
```

<a id="sym-853352"></a>

## OverlayRendering::DrawCrosshairOverlay::__anone762de200102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/OverlayRendering.cpp, строка 55 · function

```
OverlayRendering::DrawCrosshairOverlay::__anone762de200102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 55–82

```
54 Захват лямбды — [DestinationTextureResource, CrosshairParams]
56 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
58 Объявляет — FCrosshairOverlayPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCrosshairOverlayPS::FParameters>();
60 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationTextureResource->TextureRHI, TEXT("OutputOverlay")));
61 Записывает в PassParameters->OutputTextureExtent значение OutputTexture->Desc.Extent
62 Записывает в PassParameters->PrincipalPoint значение CrosshairParams.PrincipalPoint
63 Записывает в PassParameters->LengthInPixels значение CrosshairParams.LengthInPixels
64 Записывает в PassParameters->GapSizeInPixels значение CrosshairParams.GapSizeInPixels
65 Записывает в PassParameters->OutputColor значение CrosshairParams.CrosshairColor
67 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
68 Объявляет — const TShaderMapRef<FCrosshairOverlayPS> PixelShader(GlobalShaderMap);
70 Объявляет — FScreenPassRenderTarget SceneColorRenderTarget(OutputTexture, ERenderTargetLoadAction::ELoad);
71 Записывает в PassParameters->RenderTargets[0] значение SceneColorRenderTarget.GetRenderTargetBinding()
73 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder , GlobalShaderMap , RDG_EVENT_NAME("CrosshairOverlay") , PixelShader , PassParameters , FIntRect(0, 0, OutputTexture->Desc.Extent.X, OutputTexture->Desc.Extent.Y))
81 Вызывает GraphBuilder.Execute()
```

<a id="sym-853353"></a>

## FSphericalDistortionCS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 31 · prototype

```
FSphericalDistortionCS::DECLARE_GLOBAL_SHADER(FSphericalDistortionCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-853354"></a>

## FSphericalDistortionCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 32 · prototype

```
FSphericalDistortionCS::SHADER_USE_PARAMETER_STRUCT(FSphericalDistortionCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-853355"></a>

## FSphericalDistortionCS::SHADER_PARAMETER

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 35 · function

```
FParameters, FSphericalDistortionCS::SHADER_PARAMETER(FVector2f,ThreadIdToUV)
```

Границы Ctags · строки 35–45

```
44 Возвращает GetMaxSupportedFeatureLevel(Parameters.Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-853356"></a>

## USphericalLensDistortionModelHandler::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 50 · function

```
void USphericalLensDistortionModelHandler::InitializeHandler()
```

AST · строки 50–53

```
52 Записывает в LensModelClass значение USphericalLensModel::StaticClass()
```

<a id="sym-853357"></a>

## USphericalLensDistortionModelHandler::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 55 · function

```
FVector2D USphericalLensDistortionModelHandler::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

AST · строки 55–85

```
57 Объявляет — const FVector2D FxFy = CurrentState.FocalLengthInfo.FxFy;
58 Объявляет — const FVector2D CxCy = CurrentState.ImageCenter.PrincipalPoint;
60 Если (FMath::IsNearlyZero(FxFy.X) || FMath::IsNearlyZero(FxFy.Y))
62   Возвращает InScreenUV
66 Объявляет — FVector2D X = (InScreenUV - FVector2D(0.5f, 0.5f)) / FxFy;
68 Объявляет — const float R2 = X.X * X.X + X.Y * X.Y;
69 Объявляет — const float R4 = R2 * R2;
70 Объявляет — const float R6 = R4 * R2;
72 Объявляет — const float Radial = 1.0f + SphericalParameters.K1 * R2 + SphericalParameters.K2 * R4 + SphericalParameters.K3 * R6;
77 Объявляет — const FVector2D Tangential( SphericalParameters.P2 * (R2 + 2.0f * X.X * X.X) + 2.0f * SphericalParameters.P1 * X.X * X.Y, SphericalParameters.P1 * (R2 + 2.0f * X.Y * X.Y) + 2.0f * SphericalParameters.P2 * X.X * X.Y );
82 Записывает в X значение X * Radial + Tangential
84 Возвращает X * FxFy + CxCy
```

<a id="sym-853358"></a>

## USphericalLensDistortionModelHandler::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 87 · function

```
FVector2D USphericalLensDistortionModelHandler::ComputeUndistortedUV(const FVector2D & DistortedUV) const
```

AST · строки 87–126

```
89 Объявляет — const FVector2D FxFy = CurrentState.FocalLengthInfo.FxFy;
90 Объявляет — const FVector2D CxCy = CurrentState.ImageCenter.PrincipalPoint;
92 Если (FMath::IsNearlyZero(FxFy.X) || FMath::IsNearlyZero(FxFy.Y))
94   Возвращает DistortedUV
97 Объявляет — const FVector2D Pd = (DistortedUV - CxCy) / FxFy;
99 Объявляет — FVector2D P = Pd;
101 Объявляет — constexpr int32 MaxIters = 5;
103 Цикл — for (int32 It = 0; It < MaxIters; ++It)
105   Объявляет — const float R2 = P.X * P.X + P.Y * P.Y;
106   Объявляет — const float R4 = R2 * R2;
107   Объявляет — const float R6 = R4 * R2;
109   Объявляет — const float Radial = 1.0f + SphericalParameters.K1 * R2 + SphericalParameters.K2 * R4 + SphericalParameters.K3 * R6;
114   Объявляет — const FVector2D Tangential( SphericalParameters.P2 * (R2 + 2.0f * P.X * P.X) + 2.0f * SphericalParameters.P1 * P.X * P.Y, SphericalParameters.P1 * (R2 + 2.0f * P.Y * P.Y) + 2.0f * SphericalParameters.P2 * P.X * P.Y );
119   Объявляет — const float InvRadial = FMath::IsNearlyZero(Radial, KINDA_SMALL_NUMBER) ? 1.0f : (1.0f / Radial);
121   Записывает в P значение (Pd - Tangential) * InvRadial
125 Возвращает P * FxFy + FVector2D(0.5f, 0.5f)
```

<a id="sym-853359"></a>

## USphericalLensDistortionModelHandler::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 128 · function

```
void USphericalLensDistortionModelHandler::InitDistortionMaterials()
```

AST · строки 128–152

```
130 Если (DistortionPostProcessMID == nullptr)
132   Объявляет — UMaterialInterface* DistortionMaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultDistortionMaterial(this->StaticClass());
133   Записывает в DistortionPostProcessMID значение UMaterialInstanceDynamic::Create(DistortionMaterialParent, this)
136 Если (UndistortionDisplacementMapMID == nullptr)
138   Объявляет — UMaterialInterface* MaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultUndistortionDisplacementMaterial(this->StaticClass());
139   Записывает в UndistortionDisplacementMapMID значение UMaterialInstanceDynamic::Create(MaterialParent, this)
142 Если (DistortionDisplacementMapMID == nullptr)
144   Объявляет — UMaterialInterface* MaterialParent = GetDefault<UCameraCalibrationSettings>()->GetDefaultDistortionDisplacementMaterial(this->StaticClass());
145   Записывает в DistortionDisplacementMapMID значение UMaterialInstanceDynamic::Create(MaterialParent, this)
148 Вызывает DistortionPostProcessMID->SetTextureParameterValue("UndistortionDisplacementMap", UndistortionDisplacementMapRT)
149 Вызывает DistortionPostProcessMID->SetTextureParameterValue("DistortionDisplacementMap", DistortionDisplacementMapRT)
151 Вызывает SetDistortionState(CurrentState)
```

<a id="sym-853360"></a>

## USphericalLensDistortionModelHandler::UpdateMaterialParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 154 · function

```
void USphericalLensDistortionModelHandler::UpdateMaterialParameters()
```

AST · строки 154–174

```
157 Объявляет — const auto SetDistortionMaterialParameters = [this](UMaterialInstanceDynamic* const MID) { MID->SetScalarParameterValue("k1", SphericalParameters.K1); MID->SetScalarParameterValue("k2", SphericalParameters.K2); MID->SetScalarParameterValue("k3", SphericalParameters.K3); MID->SetScalarParameterValue("p1", SphericalParameters.P1); MID->SetScalarParameterValue("p2", SphericalParameters.P2); MID->SetScalarParameterValue("cx", CurrentState.ImageCenter.PrincipalPoint.X); MID->SetScalarParameterValue("cy", CurrentState.ImageCenter.PrincipalPoint.Y); MID->SetScalarParameterValue("fx", CurrentState.FocalLengthInfo.FxFy.X); MID->SetScalarParameterValue("fy", CurrentState.FocalLengthInfo.FxFy.Y); };
172 Вызывает SetDistortionMaterialParameters(UndistortionDisplacementMapMID)
173 Вызывает SetDistortionMaterialParameters(DistortionDisplacementMapMID)
```

<a id="sym-853361"></a>

## USphericalLensDistortionModelHandler::UpdateMaterialParameters::__anonec92e3ab0102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 158 · function

```
USphericalLensDistortionModelHandler::UpdateMaterialParameters::__anonec92e3ab0102(UMaterialInstanceDynamic* const MID)
```

Лямбда AST · строки 158–170

```
157 Захват лямбды — [this]
159 Вызывает MID->SetScalarParameterValue("k1", SphericalParameters.K1)
160 Вызывает MID->SetScalarParameterValue("k2", SphericalParameters.K2)
161 Вызывает MID->SetScalarParameterValue("k3", SphericalParameters.K3)
162 Вызывает MID->SetScalarParameterValue("p1", SphericalParameters.P1)
163 Вызывает MID->SetScalarParameterValue("p2", SphericalParameters.P2)
165 Вызывает MID->SetScalarParameterValue("cx", CurrentState.ImageCenter.PrincipalPoint.X)
166 Вызывает MID->SetScalarParameterValue("cy", CurrentState.ImageCenter.PrincipalPoint.Y)
168 Вызывает MID->SetScalarParameterValue("fx", CurrentState.FocalLengthInfo.FxFy.X)
169 Вызывает MID->SetScalarParameterValue("fy", CurrentState.FocalLengthInfo.FxFy.Y)
```

<a id="sym-853362"></a>

## USphericalLensDistortionModelHandler::InterpretDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 176 · function

```
void USphericalLensDistortionModelHandler::InterpretDistortionParameters()
```

AST · строки 176–179

```
178 Вызывает LensModelClass->GetDefaultObject<ULensModel>()->FromArray<FSphericalDistortionParameters>(CurrentState.DistortionInfo.Parameters, SphericalParameters)
```

<a id="sym-853363"></a>

## USphericalLensDistortionModelHandler::GetDistortionShaderPath

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 181 · function

```
FString USphericalLensDistortionModelHandler::GetDistortionShaderPath() const
```

Возвращает результат TEXT с аргументами "/Plugin/CameraCalibrationCore/Private/SphericalDistortion.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает TEXT("/Plugin/CameraCalibrationCore/Private/SphericalDistortion.usf")
```

<a id="sym-853364"></a>

## USphericalLensDistortionModelHandler::ExecuteDistortionShader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/SphericalLensDistortionModelHandler.cpp, строка 187 · function

```
void USphericalLensDistortionModelHandler::ExecuteDistortionShader(FRDGBuilder & GraphBuilder,const FLensDistortionState & InCurrentState,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMap) const
```

AST · строки 187–242

```
189 Объявляет — FIntPoint DistortionMapResolution = OutDistortionMap->Desc.Extent;
192 Если (DistortionMapResolution.X <= 0 || DistortionMapResolution.Y <= 0)
194   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "SphericalLensDistortionModelHandler: Skipping distortion shader execution due to invalid distortion map dimensions (%dx%d)", DistortionMapResolution.X, DistortionMapResolution.Y)
197   Завершает вызов без значения
200 Объявляет — FSphericalDistortionCS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FSphericalDistortionCS::FParameters>();
202 Записывает в ShaderParams->OutDistortionMap значение GraphBuilder.CreateUAV(OutDistortionMap)
203 Записывает в ShaderParams->ThreadIdToUV значение FVector2f(1.0f) / FVector2f(DistortionMapResolution)
204 Записывает в ShaderParams->InverseOverscan значение InverseOverscan
205 Записывает в ShaderParams->CameraOverscan значение CameraOverscan
209 Записывает в ShaderParams->SphericalDistortionParams.ImageCenter значение FVector2f(InCurrentState.ImageCenter.PrincipalPoint)
210 Записывает в ShaderParams->SphericalDistortionParams.FocalLength значение FVector2f(InCurrentState.FocalLengthInfo.FxFy)
213 Если (InCurrentState.DistortionInfo.Parameters.Num() == 5)
215   Записывает в ShaderParams->SphericalDistortionParams.K1 значение InCurrentState.DistortionInfo.Parameters[0]
216   Записывает в ShaderParams->SphericalDistortionParams.K2 значение InCurrentState.DistortionInfo.Parameters[1]
217   Записывает в ShaderParams->SphericalDistortionParams.K3 значение InCurrentState.DistortionInfo.Parameters[2]
218   Записывает в ShaderParams->SphericalDistortionParams.P1 значение InCurrentState.DistortionInfo.Parameters[3]
219   Записывает в ShaderParams->SphericalDistortionParams.P2 значение InCurrentState.DistortionInfo.Parameters[4]
221 Иначе
223   Вызывает UE_LOGF(LogCameraCalibrationCore, Warning, "SphericalLensDistortionModelHandler: Invalid parameter count (%d), expected exactly 5. Using default values.", InCurrentState.DistortionInfo.Parameters.Num() )
228   Записывает в ShaderParams->SphericalDistortionParams.K1 значение 0.0f
229   Записывает в ShaderParams->SphericalDistortionParams.K2 значение 0.0f
230   Записывает в ShaderParams->SphericalDistortionParams.K3 значение 0.0f
231   Записывает в ShaderParams->SphericalDistortionParams.P1 значение 0.0f
232   Записывает в ShaderParams->SphericalDistortionParams.P2 значение 0.0f
235 Объявляет — TShaderMapRef<FSphericalDistortionCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
236 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("SphericalDistortionDisplacementMap"), ComputeShader, ShaderParams, FIntVector(FMath::DivideAndRoundUp(DistortionMapResolution.X, 8), FMath::DivideAndRoundUp(DistortionMapResolution.Y, 8), 1))
```

<a id="sym-853365"></a>

## FBaseFocusCurve::AddPointToCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 8 · function

```
FKeyHandle FBaseFocusCurve::AddPointToCurve(FRichCurve & InCurve,float InFocus,float InValue,float InputTolerance,FKeyHandle InOptionalKeyHandle)
```

AST · строки 8–21

```
10 Объявляет — const FKeyHandle ExistingKeyHandle = SetPointInCurve(InCurve, InFocus, InValue, InputTolerance);
11 Если (ExistingKeyHandle != FKeyHandle::Invalid())
13   Возвращает ExistingKeyHandle
16 Объявляет — const FKeyHandle NewKeyHandle = InCurve.AddKey(InFocus, InValue, false, InOptionalKeyHandle);
17 Вызывает InCurve.SetKeyTangentMode(NewKeyHandle, ERichCurveTangentMode::RCTM_None)
18 Вызывает InCurve.SetKeyInterpMode(NewKeyHandle, RCIM_Linear)
20 Возвращает NewKeyHandle
```

<a id="sym-853366"></a>

## FBaseFocusCurve::SetPointInCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 23 · function

```
FKeyHandle FBaseFocusCurve::SetPointInCurve(FRichCurve & InCurve,float InFocus,float InValue,float InputTolerance)
```

AST · строки 23–32

```
25 Объявляет — const FKeyHandle KeyHandle = InCurve.FindKey(InFocus, InputTolerance);
26 Если (KeyHandle != FKeyHandle::Invalid())
28   Вызывает InCurve.SetKeyValue(KeyHandle, InValue)
31 Возвращает KeyHandle
```

<a id="sym-853367"></a>

## FBaseFocusCurve::DeletePointFromCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 34 · function

```
void FBaseFocusCurve::DeletePointFromCurve(FRichCurve & InCurve,float InFocus,float InputTolerance)
```

AST · строки 34–41

```
36 Объявляет — const FKeyHandle KeyHandle = InCurve.FindKey(InFocus, InputTolerance);
37 Если (KeyHandle != FKeyHandle::Invalid())
39   Вызывает InCurve.DeleteKey(KeyHandle)
```

<a id="sym-853368"></a>

## FBaseFocusCurve::ChangeFocusInCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 43 · function

```
void FBaseFocusCurve::ChangeFocusInCurve(FRichCurve & InCurve,float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 43–50

```
45 Объявляет — const FKeyHandle KeyHandle = InCurve.FindKey(InExistingFocus, InputTolerance);
46 Если (KeyHandle != FKeyHandle::Invalid())
48   Вызывает InCurve.SetKeyTime(KeyHandle, InNewFocus)
```

<a id="sym-853369"></a>

## FBaseFocusCurve::MergeFocusInCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 52 · function

```
void FBaseFocusCurve::MergeFocusInCurve(FRichCurve & InCurve,float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance)
```

AST · строки 52–68

```
54 Объявляет — const FKeyHandle KeyHandle = InCurve.FindKey(InExistingFocus, InputTolerance);
55 Если (KeyHandle != FKeyHandle::Invalid())
57   Объявляет — const FKeyHandle CxNewHandle = InCurve.FindKey(InNewFocus, InputTolerance);
58   Если (CxNewHandle != FKeyHandle::Invalid() && bReplaceExisting)
60     Записывает в InCurve.Keys[InCurve.GetIndexSafe(CxNewHandle)] значение InCurve.GetKey(KeyHandle)
61     Вызывает InCurve.DeleteKey(KeyHandle)
63   Иначе
63     Если (CxNewHandle == FKeyHandle::Invalid())
65       Вызывает InCurve.SetKeyTime(KeyHandle, InNewFocus)
```

<a id="sym-853370"></a>

## FBaseLensTable::CopyCurveKeys

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 70 · function

```
void FBaseLensTable::CopyCurveKeys(const FRichCurve & InSourceCurve,FRichCurve & InDestCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 70–83

```
72 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
74   Объявляет — const FKeyHandle Handle = InKeys[Index];
75   Объявляет — const int32 KeyIndex = InSourceCurve.GetIndexSafe(Handle);
76   Если (KeyIndex != INDEX_NONE)
78     Записывает в InDestCurve.Keys[KeyIndex] значение InSourceCurve.GetKey(Handle)
82 Вызывает InDestCurve.AutoSetTangents()
```

<a id="sym-853371"></a>

## FBaseLensTable::PropagateCurveValuesToCrossCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 85 · function

```
void FBaseLensTable::PropagateCurveValuesToCrossCurves(const FRichCurve & InCurve,float InCrossCurveTime,TFunctionRef<FRichCurve * (float)> GetCurveFn)
```

AST · строки 85–98

```
87 Цикл — for (auto Iter(InCurve.GetKeyIterator()); Iter; ++Iter)
89   Если (FRichCurve* CrossCurve = GetCurveFn(Iter->Time))
91     Объявляет — const FKeyHandle KeyHandle = CrossCurve->FindKey(InCrossCurveTime);
92     Если (KeyHandle != FKeyHandle::Invalid())
94       Вызывает CrossCurve->SetKeyValue(KeyHandle, Iter->Value)
```

<a id="sym-853372"></a>

## FBaseLensTable::GetFriendlyPointName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 100 · function

```
FName FBaseLensTable::GetFriendlyPointName(ELensDataCategory InCategory)
```

AST · строки 100–112

```
102 Выбор ветви — switch (InCategory)
104   Ветка ELensDataCategory::Zoom
104     Возвращает TEXT("Focal Length")
105   Ветка ELensDataCategory::Distortion
105     Возвращает TEXT("Distortion Parameters")
106   Ветка ELensDataCategory::ImageCenter
106     Возвращает TEXT("Image Center")
107   Ветка ELensDataCategory::STMap
107     Возвращает TEXT("ST Map")
108   Ветка ELensDataCategory::NodalOffset
108     Возвращает TEXT("Nodal Offset")
111 Возвращает TEXT("")
```

<a id="sym-853373"></a>

## FBaseLensTable::ForEachFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 114 · function

```
void FBaseLensTable::ForEachFocusPoint(FFocusPointCallback InCallback,const float InFocus,float InputTolerance) const
```

AST · строки 114–125

```
116 Вызывает ForEachPoint([this, InCallback, InFocus, InputTolerance](const FBaseFocusPoint& InFocusPoint) { if (!FMath::IsNearlyEqual(InFocusPoint.GetFocus(), InFocus, InputTolerance)) { return; } InCallback(InFocusPoint); })
```

<a id="sym-853374"></a>

## FBaseLensTable::ForEachFocusPoint::__anon7817ebbf0102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 117 · function

```
FBaseLensTable::ForEachFocusPoint::__anon7817ebbf0102(const FBaseFocusPoint& InFocusPoint)
```

Лямбда AST · строки 117–124

```
116 Захват лямбды — [this, InCallback, InFocus, InputTolerance]
118 Если (!FMath::IsNearlyEqual(InFocusPoint.GetFocus(), InFocus, InputTolerance))
120   Завершает вызов без значения
123 Вызывает InCallback(InFocusPoint)
```

<a id="sym-853375"></a>

## FBaseLensTable::ForEachLinkedFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 127 · function

```
void FBaseLensTable::ForEachLinkedFocusPoint(FLinkedFocusPointCallback InCallback,const float InFocus,float InputTolerance) const
```

AST · строки 127–153

```
129 Если (!ensure(LensFile.IsValid()))
131   Завершает вызов без значения
134 Объявляет — const TMap<ELensDataCategory, FLinkPointMetadata> LinkedCategories = GetLinkedCategories();
135 Перебор — for (const TPair<ELensDataCategory, FLinkPointMetadata>& LinkedCategoryPair : LinkedCategories)
137   Объявляет — const FBaseLensTable* const LinkDataTable = LensFile->GetDataTable(LinkedCategoryPair.Key);
138   Если (!ensure(LinkDataTable))
140     Завершает вызов без значения
143   Вызывает LinkDataTable->ForEachPoint([this, InCallback, InFocus, InputTolerance, LinkedCategoryPair](const FBaseFocusPoint& InFocusPoint) { if (!FMath::IsNearlyEqual(InFocusPoint.GetFocus(), InFocus, InputTolerance)) { return; } InCallback(InFocusPoint, LinkedCategoryPair.Key, LinkedCategoryPair.Value); })
```

<a id="sym-853376"></a>

## FBaseLensTable::ForEachLinkedFocusPoint::__anon7817ebbf0202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 144 · function

```
FBaseLensTable::ForEachLinkedFocusPoint::__anon7817ebbf0202(const FBaseFocusPoint& InFocusPoint)
```

Лямбда AST · строки 144–151

```
143 Захват лямбды — [this, InCallback, InFocus, InputTolerance, LinkedCategoryPair]
145 Если (!FMath::IsNearlyEqual(InFocusPoint.GetFocus(), InFocus, InputTolerance))
147   Завершает вызов без значения
150 Вызывает InCallback(InFocusPoint, LinkedCategoryPair.Key, LinkedCategoryPair.Value)
```

<a id="sym-853377"></a>

## FBaseLensTable::HasLinkedFocusValues

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 155 · function

```
bool FBaseLensTable::HasLinkedFocusValues(const float InFocus,float InputTolerance) const
```

AST · строки 155–178

```
157 Если (!ensure(LensFile.IsValid()))
159   Возвращает false
162 Объявляет — const TMap<ELensDataCategory, FLinkPointMetadata> LinkedCategories = GetLinkedCategories();
163 Перебор — for (const TPair<ELensDataCategory, FLinkPointMetadata>& LinkedCategoryPair : LinkedCategories)
165   Объявляет — const FBaseLensTable* const LinkDataTable = LensFile->GetDataTable(LinkedCategoryPair.Key);
166   Если (!ensure(LinkDataTable))
168     Возвращает false
171   Если (LinkDataTable->DoesFocusPointExists(InFocus, InputTolerance))
173     Возвращает true
177 Возвращает false
```

<a id="sym-853378"></a>

## FBaseLensTable::HasLinkedZoomValues

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 180 · function

```
bool FBaseLensTable::HasLinkedZoomValues(const float InFocus,const float InZoomPoint,float InputTolerance) const
```

AST · строки 180–203

```
182 Если (!ensure(LensFile.IsValid()))
184   Возвращает false
187 Объявляет — const TMap<ELensDataCategory, FLinkPointMetadata> LinkedCategories = GetLinkedCategories();
188 Перебор — for (const TPair<ELensDataCategory, FLinkPointMetadata>& LinkedCategoryPair : LinkedCategories)
190   Объявляет — const FBaseLensTable* const LinkDataTable = LensFile->GetDataTable(LinkedCategoryPair.Key);
191   Если (!ensure(LinkDataTable))
193     Возвращает false
196   Если (LinkDataTable->DoesZoomPointExists(InFocus, InZoomPoint, InputTolerance))
198     Возвращает true
202 Возвращает false
```

<a id="sym-853379"></a>

## FBaseLensTable::IsFocusBetweenNeighbor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/BaseLensTable.cpp, строка 205 · function

```
bool FBaseLensTable::IsFocusBetweenNeighbor(const float InFocusPoint,const float InFocusValueToEvaluate) const
```

AST · строки 205–272

```
207 Объявляет — const int32 PointNum = GetFocusPointNum();
210 Если (PointNum == 1)
212   Возвращает true
215 Объявляет — TOptional<float> MinValue;
216 Объявляет — TOptional<float> MaxValue;
219 Цикл — for (int32 PointIndex = 0; PointIndex < PointNum; ++PointIndex)
221   Если (const FBaseFocusPoint* const FocusPoint = GetBaseFocusPoint(PointIndex))
224     Если (FMath::IsNearlyEqual(FocusPoint->GetFocus(), InFocusPoint))
227       Объявляет — const int32 MaxIndex = (PointIndex + 1);
228       Объявляет — const int32 MinIndex = (PointIndex - 1);
231       Если (MinIndex >= 0 && MinIndex < PointNum)
233         Записывает в MinValue значение GetBaseFocusPoint(MinIndex)->GetFocus()
236       Иначе
238         Записывает в MinValue значение FocusPoint->GetFocus()
242       Если (MaxIndex < PointNum && PointNum >= 0)
244         Записывает в MaxValue значение GetBaseFocusPoint(MaxIndex)->GetFocus()
247       Иначе
249         Записывает в MaxValue значение FocusPoint->GetFocus()
253       Выходит из ближайшего цикла или switch — break;
259 Если (!MinValue.IsSet() || !MaxValue.IsSet() || FMath::IsNearlyEqual(MinValue.GetValue(), MaxValue.GetValue()))
261   Возвращает false
265 Если ((MinValue.GetValue() < InFocusValueToEvaluate || FMath::IsNearlyEqual(MinValue.GetValue(), InFocusValueToEvaluate)) && (MaxValue.GetValue() > InFocusValueToEvaluate || FMath::IsNearlyEqual(MaxValue.GetValue(), InFocusValueToEvaluate)))
268   Возвращает true
271 Возвращает false
```

<a id="sym-853380"></a>

## FDistortionFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 10 · function

```
int32 FDistortionFocusPoint::GetNumPoints() const
```

Возвращает результат MapBlendingCurve.GetNumKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает MapBlendingCurve.GetNumKeys()
```

<a id="sym-853381"></a>

## FDistortionFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 15 · function

```
float FDistortionFocusPoint::GetZoom(int32 Index) const
```

AST · строки 15–18

```
17 Возвращает MapBlendingCurve.Keys[Index].Time
```

<a id="sym-853382"></a>

## FDistortionFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 20 · function

```
bool FDistortionFocusPoint::GetPoint(float InZoom,FDistortionInfo & OutData,float InputTolerance) const
```

AST · строки 20–34

```
22 Объявляет — const FKeyHandle Handle = MapBlendingCurve.FindKey(InZoom, InputTolerance);
23 Если (Handle != FKeyHandle::Invalid())
25   Объявляет — const int32 PointIndex = MapBlendingCurve.GetIndexSafe(Handle);
26   Вызывает check(ZoomPoints.IsValidIndex(PointIndex))
28   Записывает в OutData значение ZoomPoints[PointIndex].DistortionInfo
30   Возвращает true
33 Возвращает false
```

<a id="sym-853383"></a>

## FDistortionFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 36 · function

```
bool FDistortionFocusPoint::AddPoint(float InZoom,const FDistortionInfo & InData,float InputTolerance,bool)
```

AST · строки 36–57

```
38 Если (SetPoint(InZoom, InData, InputTolerance))
40   Возвращает true
44 Объявляет — const FKeyHandle NewKeyHandle = MapBlendingCurve.AddKey(InZoom, InZoom);
45 Вызывает MapBlendingCurve.SetKeyTangentMode(NewKeyHandle, ERichCurveTangentMode::RCTM_Auto)
46 Вызывает MapBlendingCurve.SetKeyInterpMode(NewKeyHandle, RCIM_Cubic)
49 Объявляет — const int32 KeyIndex = MapBlendingCurve.GetIndexSafe(NewKeyHandle);
50 Объявляет — FDistortionZoomPoint NewZoomPoint;
51 Записывает в NewZoomPoint.Zoom значение InZoom
52 Записывает в NewZoomPoint.DistortionInfo значение InData
53 Вызывает ZoomPoints.Insert(MoveTemp(NewZoomPoint), KeyIndex)
56 Возвращает true
```

<a id="sym-853384"></a>

## FDistortionFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 59 · function

```
bool FDistortionFocusPoint::SetPoint(float InZoom,const FDistortionInfo & InData,float InputTolerance)
```

AST · строки 59–74

```
61 Объявляет — const FKeyHandle Handle = MapBlendingCurve.FindKey(InZoom, InputTolerance);
62 Если (Handle != FKeyHandle::Invalid())
64   Объявляет — const int32 PointIndex = MapBlendingCurve.GetIndexSafe(Handle);
65   Вызывает check(ZoomPoints.IsValidIndex(PointIndex))
68   Записывает в ZoomPoints[PointIndex].DistortionInfo значение InData
70   Возвращает true
73 Возвращает false
```

<a id="sym-853385"></a>

## FDistortionFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 76 · function

```
void FDistortionFocusPoint::RemovePoint(float InZoomValue)
```

AST · строки 76–89

```
78 Объявляет — const int32 FoundIndex = ZoomPoints.IndexOfByPredicate([InZoomValue](const FDistortionZoomPoint& Point) { return FMath::IsNearlyEqual(Point.Zoom, InZoomValue); });
79 Если (FoundIndex != INDEX_NONE)
81   Вызывает ZoomPoints.RemoveAt(FoundIndex)
84 Объявляет — const FKeyHandle KeyHandle = MapBlendingCurve.FindKey(InZoomValue);
85 Если (KeyHandle != FKeyHandle::Invalid())
87   Вызывает MapBlendingCurve.DeleteKey(KeyHandle)
```

<a id="sym-853386"></a>

## FDistortionFocusPoint::RemovePoint::__anon7f0f99d50102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 78 · function

```
FDistortionFocusPoint::RemovePoint::__anon7f0f99d50102(const FDistortionZoomPoint& Point)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [InZoomValue]
78 Возвращает FMath::IsNearlyEqual(Point.Zoom, InZoomValue)
```

<a id="sym-853387"></a>

## FDistortionFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 91 · function

```
bool FDistortionFocusPoint::IsEmpty() const
```

Возвращает результат MapBlendingCurve.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает MapBlendingCurve.IsEmpty()
```

<a id="sym-853388"></a>

## FDistortionFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 96 · function

```
const FRichCurve * FDistortionFocusPoint::GetCurveForParameter(int32 InParameterIndex) const
```

AST · строки 96–104

```
98 Если (InParameterIndex != FDistortionTable::FParameters::Aggregate)
100   Возвращает nullptr
103 Возвращает &MapBlendingCurve
```

<a id="sym-853389"></a>

## FDistortionFocusPoint::SetParameterValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 106 · function

```
void FDistortionFocusPoint::SetParameterValue(int32 InZoomIndex,float InZoomValue,int32 InParameterIndex,float InParameterValue)
```

AST · строки 106–116

```
109 Если (ZoomPoints.IsValidIndex(InZoomIndex))
111   Если (ensure(FMath::IsNearlyEqual(ZoomPoints[InZoomIndex].Zoom, InZoomValue)))
113     Записывает в ZoomPoints[InZoomIndex].DistortionInfo.Parameters[InParameterIndex] значение InParameterValue
```

<a id="sym-853390"></a>

## FDistortionFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 118 · function

```
void FDistortionFocusCurve::AddPoint(float InFocus,const FDistortionInfo & InData,float InputTolerance)
```

Передаёт управление AddPointToCurve с аргументами MapBlendingCurve, InFocus, InFocus, InputTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает AddPointToCurve(MapBlendingCurve, InFocus, InFocus, InputTolerance)
```

<a id="sym-853391"></a>

## FDistortionFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 123 · function

```
void FDistortionFocusCurve::SetPoint(float InFocus,const FDistortionInfo & InData,float InputTolerance)
```

AST · строки 123–126

```
124 Пустое тело функции.
```

<a id="sym-853392"></a>

## FDistortionFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 128 · function

```
void FDistortionFocusCurve::RemovePoint(float InFocus,float InputTolerance)
```

Передаёт управление DeletePointFromCurve с аргументами MapBlendingCurve, InFocus, InputTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает DeletePointFromCurve(MapBlendingCurve, InFocus, InputTolerance)
```

<a id="sym-853393"></a>

## FDistortionFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 133 · function

```
void FDistortionFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance)
```

Передаёт управление ChangeFocusInCurve с аргументами MapBlendingCurve, InExistingFocus, InNewFocus, InputTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает ChangeFocusInCurve(MapBlendingCurve, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853394"></a>

## FDistortionFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 138 · function

```
void FDistortionFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance)
```

Передаёт управление MergeFocusInCurve с аргументами MapBlendingCurve, InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает MergeFocusInCurve(MapBlendingCurve, InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance)
```

<a id="sym-853395"></a>

## FDistortionFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 143 · function

```
bool FDistortionFocusCurve::IsEmpty() const
```

AST · строки 143–146

```
145 Возвращает !MapBlendingCurve.GetNumKeys()
```

<a id="sym-853396"></a>

## FDistortionFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 148 · function

```
const FRichCurve * FDistortionFocusCurve::GetCurveForParameter(int32 InParameterIndex) const
```

AST · строки 148–156

```
150 Если (InParameterIndex != FDistortionTable::FParameters::Aggregate)
152   Возвращает nullptr
155 Возвращает &MapBlendingCurve
```

<a id="sym-853397"></a>

## FDistortionTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 158 · function

```
int32 FDistortionTable::GetTotalPointNum() const
```

Возвращает результат LensDataTableUtils::GetTotalPointNum с аргументами FocusPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает LensDataTableUtils::GetTotalPointNum(FocusPoints)
```

<a id="sym-853398"></a>

## FDistortionTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 163 · function

```
UScriptStruct * FDistortionTable::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает StaticStruct()
```

<a id="sym-853399"></a>

## FDistortionTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 168 · function

```
bool FDistortionTable::BuildParameterCurveAtFocus(float InFocus,int32 ParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 168–191

```
170 Если (const FDistortionFocusPoint* ThisFocusPoints = GetFocusPoint(InFocus))
173   Перебор — for (const FDistortionZoomPoint& ZoomPoint : ThisFocusPoints->ZoomPoints)
175     Если (ZoomPoint.DistortionInfo.Parameters.IsValidIndex(ParameterIndex))
177       Объявляет — const FKeyHandle Handle = OutCurve.AddKey(ZoomPoint.Zoom, ZoomPoint.DistortionInfo.Parameters[ParameterIndex]);
178       Вызывает OutCurve.SetKeyInterpMode(Handle, RCIM_Linear)
180     Иначе
182       Записывает в OutCurve значение ThisFocusPoints->MapBlendingCurve
183       Возвращает true
187   Возвращает true
190 Возвращает false
```

<a id="sym-853400"></a>

## FDistortionTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 193 · function

```
bool FDistortionTable::BuildParameterCurveAtZoom(float InZoom,int32 InParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 193–228

```
195 Если (InParameterIndex == FParameters::Aggregate)
197   Объявляет — const FDistortionFocusCurve* Curve = GetFocusCurve(InZoom);
198   Если (!Curve)
200     Возвращает false
203   Записывает в OutCurve значение Curve->MapBlendingCurve
204   Возвращает true
207 Перебор — for (const FDistortionFocusPoint& FocusPoint : FocusPoints)
209   Объявляет — FDistortionInfo ZoomPoint;
210   Если (FocusPoint.GetPoint(InZoom, ZoomPoint))
212     Объявляет — float Value = 0.0;
213     Если (!ZoomPoint.Parameters.IsValidIndex(InParameterIndex))
215       Возвращает false
218     Записывает в Value значение ZoomPoint.Parameters[InParameterIndex]
220     Объявляет — const FKeyHandle NewKeyHandle = OutCurve.AddKey(FocusPoint.Focus, Value);
221     Объявляет — FRichCurveKey& NewKey = OutCurve.GetKey(NewKeyHandle);
222     Записывает в NewKey.TangentMode значение ERichCurveTangentMode::RCTM_None
223     Записывает в NewKey.InterpMode значение ERichCurveInterpMode::RCIM_Linear
227 Возвращает true
```

<a id="sym-853401"></a>

## FDistortionTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 230 · function

```
void FDistortionTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 230–254

```
232 Если (FDistortionFocusPoint* FocusPoint = GetFocusPoint(InFocus))
234   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
236     Объявляет — const FKeyHandle Handle = InKeys[Index];
237     Объявляет — const int32 KeyIndex = InSourceCurve.GetIndexSafe(Handle);
238     Если (KeyIndex != INDEX_NONE)
241       Объявляет — const FRichCurveKey& Key = InSourceCurve.GetKey(Handle);
243       Если (InParameterIndex == FParameters::Aggregate)
245         Записывает в FocusPoint->MapBlendingCurve.Keys[KeyIndex] значение Key
247       Иначе
249         Вызывает FocusPoint->SetParameterValue(KeyIndex, Key.Time, InParameterIndex, Key.Value)
```

<a id="sym-853402"></a>

## FDistortionTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 256 · function

```
void FDistortionTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 256–294

```
260 Если (InParameterIndex == FParameters::Aggregate)
262   Объявляет — FDistortionFocusCurve* Curve = GetFocusCurve(InZoom);
263   Если (!Curve)
265     Завершает вызов без значения
268   Вызывает CopyCurveKeys(InSourceCurve, Curve->MapBlendingCurve, InKeys)
269   Завершает вызов без значения
274 Перебор — for (const FKeyHandle& KeyHandle : InKeys)
276   Объявляет — const FRichCurveKey& Key = InSourceCurve.GetKey(KeyHandle);
277   Если (FDistortionFocusPoint* FocusPoint = GetFocusPoint(Key.Time))
279     Объявляет — FDistortionInfo ZoomPoint;
280     Если (!FocusPoint->GetPoint(InZoom, ZoomPoint))
282       Переходит к следующей итерации — continue;
285     Если (!ZoomPoint.Parameters.IsValidIndex(InParameterIndex))
287       Завершает вызов без значения
290     Записывает в ZoomPoint.Parameters[InParameterIndex] значение Key.Value
291     Вызывает FocusPoint->SetPoint(InZoom, ZoomPoint)
```

<a id="sym-853403"></a>

## FDistortionTable::CanEditCurveKeyPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 296 · function

```
bool FDistortionTable::CanEditCurveKeyPositions(int32 InParameterIndex) const
```

Результат определяет оператор != для левого операнда InParameterIndex и правого операнда FParameters::Aggregate.

AST · строки 296–299

```
298 Возвращает InParameterIndex != FParameters::Aggregate
```

<a id="sym-853404"></a>

## FDistortionTable::CanEditCurveKeyAttributes

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 301 · function

```
bool FDistortionTable::CanEditCurveKeyAttributes(int32 InParameterIndex) const
```

Результат определяет оператор == для левого операнда InParameterIndex и правого операнда FParameters::Aggregate.

AST · строки 301–304

```
303 Возвращает InParameterIndex == FParameters::Aggregate
```

<a id="sym-853405"></a>

## FDistortionTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 306 · function

```
FText FDistortionTable::GetParameterValueLabel(int32 InParameterIndex) const
```

AST · строки 306–314

```
308 Если (InParameterIndex != FParameters::Aggregate)
310   Возвращает NSLOCTEXT("FDistortionTable", "ParameterValueLabel", "(unitless)")
313 Возвращает FText()
```

<a id="sym-853406"></a>

## FDistortionTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 316 · function

```
const FDistortionFocusPoint * FDistortionTable::GetFocusPoint(float InFocus,float InputTolerance) const
```

AST · строки 316–319

```
318 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FDistortionFocusPoint& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); })
```

<a id="sym-853407"></a>

## FDistortionTable::GetFocusPoint::__anon7f0f99d50202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 318 · function

```
FDistortionTable::GetFocusPoint::__anon7f0f99d50202(const FDistortionFocusPoint& Point)
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [InFocus, InputTolerance]
318 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853408"></a>

## FDistortionTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 321 · function

```
FDistortionFocusPoint * FDistortionTable::GetFocusPoint(float InFocus,float InputTolerance)
```

AST · строки 321–324

```
323 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FDistortionFocusPoint& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); })
```

<a id="sym-853409"></a>

## FDistortionTable::GetFocusPoint::__anon7f0f99d50302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 323 · function

```
FDistortionTable::GetFocusPoint::__anon7f0f99d50302(const FDistortionFocusPoint& Point)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [InFocus, InputTolerance]
323 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853410"></a>

## FDistortionTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 326 · function

```
const FDistortionFocusCurve * FDistortionTable::GetFocusCurve(float InZoom,float InputTolerance) const
```

AST · строки 326–329

```
328 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FDistortionFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853411"></a>

## FDistortionTable::GetFocusCurve::__anon7f0f99d50402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 328 · function

```
FDistortionTable::GetFocusCurve::__anon7f0f99d50402(const FDistortionFocusCurve& Curve)
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [InZoom, InputTolerance]
328 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853412"></a>

## FDistortionTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 331 · function

```
FDistortionFocusCurve * FDistortionTable::GetFocusCurve(float InZoom,float InputTolerance)
```

AST · строки 331–334

```
333 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FDistortionFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853413"></a>

## FDistortionTable::GetFocusCurve::__anon7f0f99d50502

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 333 · function

```
FDistortionTable::GetFocusCurve::__anon7f0f99d50502(const FDistortionFocusCurve& Curve)
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [InZoom, InputTolerance]
333 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853414"></a>

## FDistortionTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 336 · function

```
void FDistortionTable::ForEachPoint(FFocusPointCallback InCallback) const
```

AST · строки 336–342

```
338 Перебор — for (const FDistortionFocusPoint& Point : FocusPoints)
340   Вызывает InCallback(Point)
```

<a id="sym-853415"></a>

## FDistortionTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 344 · function

```
TConstArrayView<FDistortionFocusPoint> FDistortionTable::GetFocusPoints() const
```

AST · строки 344–347

```
346 Возвращает FocusPoints
```

<a id="sym-853416"></a>

## FDistortionTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 349 · function

```
TArray<FDistortionFocusPoint> & FDistortionTable::GetFocusPoints()
```

Границы Ctags · строки 349–352

```
351 Возвращает FocusPoints
```

<a id="sym-853417"></a>

## FDistortionTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 354 · function

```
TConstArrayView<FDistortionFocusCurve> FDistortionTable::GetFocusCurves() const
```

AST · строки 354–357

```
356 Возвращает FocusCurves
```

<a id="sym-853418"></a>

## FDistortionTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 359 · function

```
TArray<FDistortionFocusCurve> & FDistortionTable::GetFocusCurves()
```

Границы Ctags · строки 359–362

```
361 Возвращает FocusCurves
```

<a id="sym-853419"></a>

## FDistortionTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 364 · function

```
void FDistortionTable::RemoveFocusPoint(float InFocus)
```

AST · строки 364–368

```
366 Вызывает LensDataTableUtils::RemoveFocusPoint(FocusPoints, InFocus)
367 Вызывает LensDataTableUtils::RemoveFocusFromFocusCurves(FocusCurves, InFocus)
```

<a id="sym-853420"></a>

## FDistortionTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 370 · function

```
bool FDistortionTable::HasFocusPoint(float InFocus,float InputTolerance) const
```

Возвращает результат DoesFocusPointExists с аргументами InFocus, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает DoesFocusPointExists(InFocus, InputTolerance)
```

<a id="sym-853421"></a>

## FDistortionTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 375 · function

```
void FDistortionTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 375–379

```
377 Вызывает LensDataTableUtils::ChangeFocusPoint(FocusPoints, InExistingFocus, InNewFocus, InputTolerance)
378 Вызывает LensDataTableUtils::ChangeFocusInFocusCurves(FocusCurves, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853422"></a>

## FDistortionTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 381 · function

```
void FDistortionTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance)
```

AST · строки 381–385

```
383 Вызывает LensDataTableUtils::MergeFocusPoint(FocusPoints, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
384 Вызывает LensDataTableUtils::MergeFocusInFocusCurves(FocusCurves, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
```

<a id="sym-853423"></a>

## FDistortionTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 387 · function

```
void FDistortionTable::RemoveZoomPoint(float InFocus,float InZoom)
```

AST · строки 387–391

```
389 Вызывает LensDataTableUtils::RemoveZoomPoint(FocusPoints, InFocus, InZoom)
390 Вызывает LensDataTableUtils::RemoveZoomFromFocusCurves(FocusCurves, InFocus, InZoom)
```

<a id="sym-853424"></a>

## FDistortionTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 393 · function

```
bool FDistortionTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance)
```

Возвращает результат DoesZoomPointExists с аргументами InFocus, InZoom, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает DoesZoomPointExists(InFocus, InZoom, InputTolerance)
```

<a id="sym-853425"></a>

## FDistortionTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 398 · function

```
void FDistortionTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance)
```

AST · строки 398–409

```
400 Вызывает LensDataTableUtils::ChangeZoomPoint(FocusPoints, InFocus, InExistingZoom, InNewZoom, InputTolerance)
402 Объявляет — FDistortionInfo Data;
403 Если (!GetPoint(InFocus, InNewZoom, Data, InputTolerance))
405   Завершает вызов без значения
408 Вызывает LensDataTableUtils::ChangeZoomInFocusCurves(FocusCurves, InFocus, InExistingZoom, InNewZoom, Data, InputTolerance)
```

<a id="sym-853426"></a>

## FDistortionTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 411 · function

```
bool FDistortionTable::DoesFocusPointExists(float InFocus,float InputTolerance) const
```

AST · строки 411–419

```
413 Если (GetFocusPoint(InFocus, InputTolerance) != nullptr)
415   Возвращает true
418 Возвращает false
```

<a id="sym-853427"></a>

## FDistortionTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 421 · function

```
bool FDistortionTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance) const
```

AST · строки 421–430

```
423 Объявляет — FDistortionInfo DistortionInfo;
424 Если (GetPoint(InFocus, InZoom, DistortionInfo, InputTolerance))
426   Возвращает true
429 Возвращает false
```

<a id="sym-853428"></a>

## FDistortionTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 432 · function

```
const FBaseFocusPoint * FDistortionTable::GetBaseFocusPoint(int32 InIndex) const
```

AST · строки 432–440

```
434 Если (FocusPoints.IsValidIndex(InIndex))
436   Возвращает &FocusPoints[InIndex]
439 Возвращает nullptr
```

<a id="sym-853429"></a>

## FDistortionTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 442 · function

```
TMap<ELensDataCategory,FLinkPointMetadata> FDistortionTable::GetLinkedCategories() const
```

AST · строки 442–451

```
444 Объявляет — static TMap<ELensDataCategory, FLinkPointMetadata> LinkedToCategories = { {ELensDataCategory::Zoom, {true}}, {ELensDataCategory::ImageCenter, {true}}, {ELensDataCategory::NodalOffset, {false}}, };
450 Возвращает LinkedToCategories
```

<a id="sym-853430"></a>

## FDistortionTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 453 · function

```
bool FDistortionTable::AddPoint(float InFocus,float InZoom,const FDistortionInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

AST · строки 453–462

```
455 Если (!LensDataTableUtils::AddPoint(FocusPoints, InFocus, InZoom, InData, InputTolerance, bIsCalibrationPoint))
457   Возвращает false
460 Вызывает LensDataTableUtils::AddPointToFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
461 Возвращает true
```

<a id="sym-853431"></a>

## FDistortionTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 464 · function

```
bool FDistortionTable::GetPoint(const float InFocus,const float InZoom,FDistortionInfo & OutData,float InputTolerance) const
```

AST · строки 464–478

```
466 Если (const FDistortionFocusPoint* DistortionFocusPoint = GetFocusPoint(InFocus, InputTolerance))
468   Объявляет — FDistortionInfo DistortionInfo;
469   Если (DistortionFocusPoint->GetPoint(InZoom, DistortionInfo, InputTolerance))
472     Записывает в OutData значение DistortionInfo
473     Возвращает true
477 Возвращает false
```

<a id="sym-853432"></a>

## FDistortionTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 480 · function

```
bool FDistortionTable::SetPoint(float InFocus,float InZoom,const FDistortionInfo & InData,float InputTolerance)
```

AST · строки 480–489

```
482 Если (!LensDataTableUtils::SetPoint(*this, InFocus, InZoom, InData, InputTolerance))
484   Возвращает false
487 Вызывает LensDataTableUtils::SetPointInFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
488 Возвращает true
```

<a id="sym-853433"></a>

## FDistortionTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/DistortionParametersTable.cpp, строка 491 · function

```
void FDistortionTable::BuildFocusCurves()
```

AST · строки 491–496

```
494 Вызывает FocusCurves.Empty()
495 Вызывает LensDataTableUtils::BuildFocusCurves(FocusPoints, FocusCurves)
```

<a id="sym-853434"></a>

## FEncodersTable::GetNumFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 9 · function

```
int32 FEncodersTable::GetNumFocusPoints() const
```

Возвращает результат Focus.GetNumKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает Focus.GetNumKeys()
```

<a id="sym-853435"></a>

## FEncodersTable::GetFocusInput

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 14 · function

```
float FEncodersTable::GetFocusInput(int32 Index) const
```

AST · строки 14–23

```
16 Если (!ensure(Focus.Keys.IsValidIndex(Index)))
18   Вызывает UE_LOGF(LogCameraCalibrationCore, Error, "Invalid focus keys index: %d", Index)
19   Возвращает 0.f
22 Возвращает Focus.Keys[Index].Time
```

<a id="sym-853436"></a>

## FEncodersTable::GetFocusValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 25 · function

```
float FEncodersTable::GetFocusValue(int32 Index) const
```

AST · строки 25–34

```
27 Если (!ensure(Focus.Keys.IsValidIndex(Index)))
29   Вызывает UE_LOGF(LogCameraCalibrationCore, Error, "Invalid focus keys index: %d", Index)
30   Возвращает 0.f
33 Возвращает Focus.Keys[Index].Value
```

<a id="sym-853437"></a>

## FEncodersTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 36 · function

```
bool FEncodersTable::RemoveFocusPoint(float InRawFocus)
```

AST · строки 36–46

```
38 Объявляет — const FKeyHandle FoundKey = Focus.FindKey(InRawFocus);
39 Если (FoundKey != FKeyHandle::Invalid())
41   Вызывает Focus.DeleteKey(FoundKey)
42   Возвращает true
45 Возвращает false
```

<a id="sym-853438"></a>

## FEncodersTable::GetNumIrisPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 48 · function

```
int32 FEncodersTable::GetNumIrisPoints() const
```

Возвращает результат Iris.GetNumKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Iris.GetNumKeys()
```

<a id="sym-853439"></a>

## FEncodersTable::GetIrisInput

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 53 · function

```
float FEncodersTable::GetIrisInput(int32 Index) const
```

AST · строки 53–62

```
55 Если (!ensure(Iris.Keys.IsValidIndex(Index)))
57   Вызывает UE_LOGF(LogCameraCalibrationCore, Error, "Invalid iris keys index: %d", Index)
58   Возвращает 0.f
61 Возвращает Iris.Keys[Index].Time
```

<a id="sym-853440"></a>

## FEncodersTable::GetIrisValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 64 · function

```
float FEncodersTable::GetIrisValue(int32 Index) const
```

AST · строки 64–73

```
66 Если (!ensure(Iris.Keys.IsValidIndex(Index)))
68   Вызывает UE_LOGF(LogCameraCalibrationCore, Error, "Invalid iris keys index: %d", Index)
69   Возвращает 0.f
72 Возвращает Iris.Keys[Index].Value
```

<a id="sym-853441"></a>

## FEncodersTable::RemoveIrisPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 75 · function

```
bool FEncodersTable::RemoveIrisPoint(float InRawIris)
```

AST · строки 75–85

```
77 Объявляет — const FKeyHandle FoundKey = Iris.FindKey(InRawIris);
78 Если (FoundKey != FKeyHandle::Invalid())
80   Вызывает Iris.DeleteKey(FoundKey)
81   Возвращает true
84 Возвращает false
```

<a id="sym-853442"></a>

## FEncodersTable::ClearAll

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/EncodersTable.cpp, строка 87 · function

```
void FEncodersTable::ClearAll()
```

AST · строки 87–91

```
89 Вызывает Focus.Reset()
90 Вызывает Iris.Reset()
```

<a id="sym-853443"></a>

## FFocalLengthFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 10 · function

```
int32 FFocalLengthFocusPoint::GetNumPoints() const
```

Возвращает результат Fx.GetNumKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Fx.GetNumKeys()
```

<a id="sym-853444"></a>

## FFocalLengthFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 15 · function

```
float FFocalLengthFocusPoint::GetZoom(int32 Index) const
```

AST · строки 15–18

```
17 Возвращает Fx.Keys[Index].Time
```

<a id="sym-853445"></a>

## FFocalLengthFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 20 · function

```
bool FFocalLengthFocusPoint::GetPoint(float InZoom,FFocalLengthInfo & OutData,float InputTolerance) const
```

AST с фрагментами · строки 20–36

```
22 Объявляет — const FKeyHandle FxHandle = Fx.FindKey(InZoom, InputTolerance);
23 Если (FxHandle != FKeyHandle::Invalid())
25   Объявляет — const FKeyHandle FyHandle = Fy.FindKey(InZoom, InputTolerance);
26   Объявляет — const int32 PointIndex = Fx.GetIndexSafe(FxHandle);
27   Записывает в check(FyHandle != FKeyHandle::Invalid() && ZoomPoints.IsValidIndex(PointIndex)) OutData.FxFy.X значение Fx.GetKeyValue(FxHandle)
30   Записывает в OutData.FxFy.Y значение Fy.GetKeyValue(FyHandle)
32   Возвращает true
35 Возвращает false
```

<a id="sym-853446"></a>

## FFocalLengthFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 38 · function

```
bool FFocalLengthFocusPoint::AddPoint(float InZoom,const FFocalLengthInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

AST · строки 38–63

```
40 Если (SetPoint(InZoom, InData, InputTolerance))
42   Возвращает true
46 Объявляет — const FKeyHandle NewKeyHandle = Fx.AddKey(InZoom, InData.FxFy.X);
47 Вызывает Fx.SetKeyTangentMode(NewKeyHandle, ERichCurveTangentMode::RCTM_Auto)
48 Вызывает Fx.SetKeyInterpMode(NewKeyHandle, RCIM_Cubic)
50 Вызывает Fy.AddKey(InZoom, InData.FxFy.Y, false, NewKeyHandle)
51 Вызывает Fy.SetKeyTangentMode(NewKeyHandle, ERichCurveTangentMode::RCTM_Auto)
52 Вызывает Fy.SetKeyInterpMode(NewKeyHandle, RCIM_Cubic)
54 Объявляет — const int32 KeyIndex = Fx.GetIndexSafe(NewKeyHandle);
55 Объявляет — FFocalLengthZoomPoint NewFocalLengthPoint;
56 Записывает в NewFocalLengthPoint.Zoom значение InZoom
57 Записывает в NewFocalLengthPoint.bIsCalibrationPoint значение bIsCalibrationPoint
58 Записывает в NewFocalLengthPoint.FocalLengthInfo.FxFy значение InData.FxFy
59 Вызывает ZoomPoints.Insert(MoveTemp(NewFocalLengthPoint), KeyIndex)
62 Возвращает true
```

<a id="sym-853447"></a>

## FFocalLengthFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 65 · function

```
bool FFocalLengthFocusPoint::SetPoint(float InZoom,const FFocalLengthInfo & InData,float InputTolerance)
```

AST с фрагментами · строки 65–82

```
67 Объявляет — const FKeyHandle FxHandle = Fx.FindKey(InZoom, InputTolerance);
68 Если (FxHandle != FKeyHandle::Invalid())
70   Объявляет — const FKeyHandle FyHandle = Fy.FindKey(InZoom, InputTolerance);
71   Объявляет — const int32 PointIndex = Fx.GetIndexSafe(FxHandle);
72   Вызывает check(FyHandle != FKeyHandle::Invalid() && ZoomPoints.IsValidIndex(PointIndex)) Fx.SetKeyValue(FxHandle, InData.FxFy.X)
75   Вызывает Fy.SetKeyValue(FyHandle, InData.FxFy.Y)
76   Записывает в ZoomPoints[PointIndex].FocalLengthInfo значение InData
78   Возвращает true
81 Возвращает false
```

<a id="sym-853448"></a>

## FFocalLengthFocusPoint::IsCalibrationPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 84 · function

```
bool FFocalLengthFocusPoint::IsCalibrationPoint(float InZoom,float InputTolerance)
```

AST с фрагментами · строки 84–96

```
86 Объявляет — const FKeyHandle FxHandle = Fx.FindKey(InZoom, InputTolerance);
87 Если (FxHandle != FKeyHandle::Invalid())
89   Объявляет — const int32 PointIndex = Fx.GetIndexSafe(FxHandle);
90   Вызывает check(ZoomPoints.IsValidIndex(PointIndex))
92   Возвращает ZoomPoints[PointIndex].bIsCalibrationPoint
95 Возвращает false
```

<a id="sym-853449"></a>

## FFocalLengthFocusPoint::GetValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 98 · function

```
bool FFocalLengthFocusPoint::GetValue(int32 Index,FFocalLengthInfo & OutData) const
```

AST · строки 98–108

```
100 Если (ZoomPoints.IsValidIndex(Index))
102   Записывает в OutData значение ZoomPoints[Index].FocalLengthInfo
104   Возвращает true
107 Возвращает false
```

<a id="sym-853450"></a>

## FFocalLengthFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 110 · function

```
void FFocalLengthFocusPoint::RemovePoint(float InZoomValue)
```

AST · строки 110–129

```
112 Объявляет — const int32 FoundIndex = ZoomPoints.IndexOfByPredicate([InZoomValue](const FFocalLengthZoomPoint& Point) { return FMath::IsNearlyEqual(Point.Zoom, InZoomValue); });
113 Если (FoundIndex != INDEX_NONE)
115   Вызывает ZoomPoints.RemoveAt(FoundIndex)
118 Объявляет — const FKeyHandle FxHandle = Fx.FindKey(InZoomValue);
119 Если (FxHandle != FKeyHandle::Invalid())
121   Вызывает Fx.DeleteKey(FxHandle)
124 Объявляет — const FKeyHandle FyHandle = Fy.FindKey(InZoomValue);
125 Если (FyHandle != FKeyHandle::Invalid())
127   Вызывает Fy.DeleteKey(FyHandle)
```

<a id="sym-853451"></a>

## FFocalLengthFocusPoint::RemovePoint::__anonf2b753f90102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 112 · function

```
FFocalLengthFocusPoint::RemovePoint::__anonf2b753f90102(const FFocalLengthZoomPoint& Point)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [InZoomValue]
112 Возвращает FMath::IsNearlyEqual(Point.Zoom, InZoomValue)
```

<a id="sym-853452"></a>

## FFocalLengthFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 131 · function

```
bool FFocalLengthFocusPoint::IsEmpty() const
```

Возвращает результат Fx.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Fx.IsEmpty()
```

<a id="sym-853453"></a>

## FFocalLengthFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 136 · function

```
const FRichCurve * FFocalLengthFocusPoint::GetCurveForParameter(int32 InParameterIndex) const
```

AST · строки 136–152

```
138 Если (FFocalLengthTable::FParameters::IsValid(InParameterIndex))
140   Если (InParameterIndex == FFocalLengthTable::FParameters::Fx)
142     Возвращает &Fx
145   Если (InParameterIndex == FFocalLengthTable::FParameters::Fy)
147     Возвращает &Fy
151 Возвращает nullptr
```

<a id="sym-853454"></a>

## FFocalLengthFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 154 · function

```
FRichCurve * FFocalLengthFocusPoint::GetCurveForParameter(int32 InParameterIndex)
```

AST · строки 154–157

```
156 Возвращает const_cast<FRichCurve*>(const_cast<const FFocalLengthFocusPoint*>(this)->GetCurveForParameter(InParameterIndex))
```

<a id="sym-853455"></a>

## FFocalLengthFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 159 · function

```
void FFocalLengthFocusCurve::AddPoint(float InFocus,const FFocalLengthInfo & InData,float InputTolerance)
```

AST · строки 159–163

```
161 Объявляет — const FKeyHandle KeyHandle = AddPointToCurve(Fx, InFocus, InData.FxFy.X, InputTolerance);
162 Вызывает AddPointToCurve(Fy, InFocus, InData.FxFy.Y, InputTolerance, KeyHandle)
```

<a id="sym-853456"></a>

## FFocalLengthFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 165 · function

```
void FFocalLengthFocusCurve::SetPoint(float InFocus,const FFocalLengthInfo & InData,float InputTolerance)
```

AST · строки 165–169

```
167 Вызывает SetPointInCurve(Fx, InFocus, InData.FxFy.X, InputTolerance)
168 Вызывает SetPointInCurve(Fy, InFocus, InData.FxFy.Y, InputTolerance)
```

<a id="sym-853457"></a>

## FFocalLengthFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 171 · function

```
void FFocalLengthFocusCurve::RemovePoint(float InFocus,float InputTolerance)
```

AST · строки 171–175

```
173 Вызывает DeletePointFromCurve(Fx, InFocus, InputTolerance)
174 Вызывает DeletePointFromCurve(Fy, InFocus, InputTolerance)
```

<a id="sym-853458"></a>

## FFocalLengthFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 177 · function

```
void FFocalLengthFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 177–181

```
179 Вызывает ChangeFocusInCurve(Fx, InExistingFocus, InNewFocus, InputTolerance)
180 Вызывает ChangeFocusInCurve(Fy, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853459"></a>

## FFocalLengthFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 183 · function

```
void FFocalLengthFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance)
```

AST · строки 183–187

```
185 Вызывает MergeFocusInCurve(Fx, InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance)
186 Вызывает MergeFocusInCurve(Fy, InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance)
```

<a id="sym-853460"></a>

## FFocalLengthFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 189 · function

```
bool FFocalLengthFocusCurve::IsEmpty() const
```

AST · строки 189–192

```
191 Возвращает !Fx.GetNumKeys() && !Fy.GetNumKeys()
```

<a id="sym-853461"></a>

## FFocalLengthFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 194 · function

```
const FRichCurve * FFocalLengthFocusCurve::GetCurveForParameter(int32 InParameterIndex) const
```

AST · строки 194–210

```
196 Если (FFocalLengthTable::FParameters::IsValid(InParameterIndex))
198   Если (InParameterIndex == FFocalLengthTable::FParameters::Fx)
200     Возвращает &Fx
203   Если (InParameterIndex == FFocalLengthTable::FParameters::Fy)
205     Возвращает &Fy
209 Возвращает nullptr
```

<a id="sym-853462"></a>

## FFocalLengthFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 212 · function

```
FRichCurve * FFocalLengthFocusCurve::GetCurveForParameter(int32 InParameterIndex)
```

AST · строки 212–215

```
214 Возвращает const_cast<FRichCurve*>(const_cast<const FFocalLengthFocusCurve*>(this)->GetCurveForParameter(InParameterIndex))
```

<a id="sym-853463"></a>

## FFocalLengthTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 217 · function

```
bool FFocalLengthTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance) const
```

AST · строки 217–226

```
219 Объявляет — FFocalLengthInfo FocalLengthInfo;
220 Если (GetPoint(InFocus, InZoom, FocalLengthInfo, InputTolerance))
222   Возвращает true
225 Возвращает false
```

<a id="sym-853464"></a>

## FFocalLengthTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 228 · function

```
const FBaseFocusPoint * FFocalLengthTable::GetBaseFocusPoint(int32 InIndex) const
```

AST · строки 228–236

```
230 Если (FocusPoints.IsValidIndex(InIndex))
232   Возвращает &FocusPoints[InIndex]
235 Возвращает nullptr
```

<a id="sym-853465"></a>

## FFocalLengthTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 239 · function

```
TMap<ELensDataCategory,FLinkPointMetadata> FFocalLengthTable::GetLinkedCategories() const
```

AST · строки 239–249

```
241 Объявляет — static TMap<ELensDataCategory, FLinkPointMetadata> LinkedToCategories = { {ELensDataCategory::Distortion, {true}}, {ELensDataCategory::ImageCenter, {true}}, {ELensDataCategory::STMap, {true}}, {ELensDataCategory::NodalOffset, {false}}, };
248 Возвращает LinkedToCategories
```

<a id="sym-853466"></a>

## FFocalLengthTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 251 · function

```
int32 FFocalLengthTable::GetTotalPointNum() const
```

Возвращает результат LensDataTableUtils::GetTotalPointNum с аргументами FocusPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает LensDataTableUtils::GetTotalPointNum(FocusPoints)
```

<a id="sym-853467"></a>

## FFocalLengthTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 256 · function

```
UScriptStruct * FFocalLengthTable::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает StaticStruct()
```

<a id="sym-853468"></a>

## FFocalLengthTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 261 · function

```
bool FFocalLengthTable::BuildParameterCurveAtFocus(float InFocus,int32 ParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 261–307

```
263 Если (!FParameters::IsValidOrAggregate(ParameterIndex))
265   Возвращает false
268 Объявляет — const FFocalLengthFocusPoint* FocusPoint = GetFocusPoint(InFocus);
269 Если (!FocusPoint)
271   Возвращает false
274 Если (ParameterIndex == FParameters::Aggregate)
277   Объявляет — const FRichCurve& ActiveCurve = FocusPoint->Fx;
278   Объявляет — auto HandleIter = ActiveCurve.GetKeyHandleIterator();
279   Перебор — for (const FRichCurveKey& Key : ActiveCurve.GetConstRefOfKeys())
281     Объявляет — ULensFile* LensFilePtr = GetLensFile();
282     Объявляет — const float Scale = LensFilePtr ? LensFilePtr->LensInfo.SensorDimensions.X : 1.0f;
283     Вызывает OutCurve.AddKey(Key.Time, Key.Value * Scale, false, *HandleIter)
285     Объявляет — FRichCurveKey& NewKey = OutCurve.GetKey(*HandleIter);
286     Записывает в NewKey.TangentMode значение Key.TangentMode
287     Записывает в NewKey.InterpMode значение Key.InterpMode
288     Записывает в NewKey.ArriveTangent значение Key.ArriveTangent * Scale
289     Записывает в NewKey.LeaveTangent значение Key.LeaveTangent * Scale
290     Операция — ++HandleIter
293   Возвращает true
295 Иначе
295   Если (ParameterIndex == FParameters::Fx)
297     Записывает в OutCurve значение FocusPoint->Fx
298     Возвращает true
300   Иначе
300     Если (ParameterIndex == FParameters::Fy)
302       Записывает в OutCurve значение FocusPoint->Fy
303       Возвращает true
306 Возвращает false
```

<a id="sym-853469"></a>

## FFocalLengthTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 309 · function

```
bool FFocalLengthTable::BuildParameterCurveAtZoom(float InZoom,int32 InParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 309–355

```
311 Если (!FParameters::IsValidOrAggregate(InParameterIndex))
313   Возвращает false
316 Объявляет — const FFocalLengthFocusCurve* FocusCurve = GetFocusCurve(InZoom);
317 Если (!FocusCurve)
319   Возвращает false
322 Если (InParameterIndex == FParameters::Aggregate)
325   Объявляет — const FRichCurve& ActiveCurve = FocusCurve->Fx;
326   Объявляет — auto HandleIter = ActiveCurve.GetKeyHandleIterator();
327   Перебор — for (const FRichCurveKey& Key : ActiveCurve.GetConstRefOfKeys())
329     Объявляет — ULensFile* LensFilePtr = GetLensFile();
330     Объявляет — const float Scale = LensFilePtr ? LensFilePtr->LensInfo.SensorDimensions.X : 1.0f;
331     Вызывает OutCurve.AddKey(Key.Time, Key.Value * Scale, false, *HandleIter)
333     Объявляет — FRichCurveKey& NewKey = OutCurve.GetKey(*HandleIter);
334     Записывает в NewKey.TangentMode значение Key.TangentMode
335     Записывает в NewKey.InterpMode значение Key.InterpMode
336     Записывает в NewKey.ArriveTangent значение Key.ArriveTangent * Scale
337     Записывает в NewKey.LeaveTangent значение Key.LeaveTangent * Scale
338     Операция — ++HandleIter
341   Возвращает true
343 Иначе
343   Если (InParameterIndex == FParameters::Fx)
345     Записывает в OutCurve значение FocusCurve->Fx
346     Возвращает true
348   Иначе
348     Если (InParameterIndex == FParameters::Fy)
350       Записывает в OutCurve значение FocusCurve->Fy
351       Возвращает true
354 Возвращает false
```

<a id="sym-853470"></a>

## FFocalLengthTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 357 · function

```
void FFocalLengthTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 357–426

```
359 Если (!FParameters::IsValidOrAggregate(InParameterIndex))
361   Завершает вызов без значения
364 Объявляет — FFocalLengthFocusPoint* FocusPoint = GetFocusPoint(InFocus);
365 Если (!FocusPoint)
367   Завершает вызов без значения
370 Объявляет — FRichCurve* ActiveCurve = nullptr;
371 Объявляет — float Scale = 1.0f;
372 Объявляет — int32 FxFyIndex = InParameterIndex;
373 Если (InParameterIndex == FParameters::Aggregate)
375   Записывает в ActiveCurve значение &FocusPoint->Fx
377   Если (ULensFile* LensFilePtr = GetLensFile())
379     Записывает в Scale значение 1.0f / LensFilePtr->LensInfo.SensorDimensions.X
382   Записывает в FxFyIndex значение 0
384 Иначе
386   Записывает в ActiveCurve значение FocusPoint->GetCurveForParameter(InParameterIndex)
389 Если (!ActiveCurve)
391   Завершает вызов без значения
394 Перебор — for (const FKeyHandle& KeyHandle : InKeys)
396   Объявляет — const int32 KeyIndex = InSourceCurve.GetIndexSafe(KeyHandle);
397   Если (KeyIndex != INDEX_NONE)
399     Если (ensure(ActiveCurve->Keys.IsValidIndex(KeyIndex) && FocusPoint->ZoomPoints.IsValidIndex(KeyIndex)))
401       Объявляет — const FRichCurveKey& SourceKey = InSourceCurve.GetKey(KeyHandle);
402       Объявляет — FRichCurveKey& DestinationKey = ActiveCurve->Keys[KeyIndex];
404       Записывает в DestinationKey.Value значение SourceKey.Value * Scale
405       Записывает в DestinationKey.InterpMode значение SourceKey.InterpMode
406       Записывает в DestinationKey.ArriveTangent значение SourceKey.ArriveTangent * Scale
407       Записывает в DestinationKey.LeaveTangent значение SourceKey.LeaveTangent * Scale
408       Записывает в DestinationKey.TangentMode значение SourceKey.TangentMode
410       Записывает в FocusPoint->ZoomPoints[KeyIndex].FocalLengthInfo.FxFy[FxFyIndex] значение SourceKey.Value * Scale
415 Вызывает ActiveCurve->AutoSetTangents()
417 Вызывает PropagateCurveValuesToCrossCurves(*ActiveCurve, InFocus, [this, InParameterIndex](float InZoom)->FRichCurve* { if (FFocalLengthFocusCurve* Curve = GetFocusCurve(InZoom)) { return Curve->GetCurveForParameter(InParameterIndex); } return nullptr; })
```

<a id="sym-853471"></a>

## FFocalLengthTable::SetParameterCurveKeysAtFocus::__anonf2b753f90202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 418 · function

```
FRichCurve * FFocalLengthTable::SetParameterCurveKeysAtFocus::__anonf2b753f90202(float InZoom)
```

Лямбда AST · строки 418–425

```
417 Захват лямбды — [this, InParameterIndex]
419 Если (FFocalLengthFocusCurve* Curve = GetFocusCurve(InZoom))
421   Возвращает Curve->GetCurveForParameter(InParameterIndex)
424 Возвращает nullptr
```

<a id="sym-853472"></a>

## FFocalLengthTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 428 · function

```
void FFocalLengthTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 428–504

```
430 Если (!FParameters::IsValidOrAggregate(InParameterIndex))
432   Завершает вызов без значения
435 Объявляет — FFocalLengthFocusCurve* FocusCurve = GetFocusCurve(InZoom);
436 Если (!FocusCurve)
438   Завершает вызов без значения
441 Объявляет — FRichCurve* ActiveCurve = nullptr;
442 Объявляет — float Scale = 1.0f;
443 Объявляет — int32 FxFyIndex = InParameterIndex;
444 Если (InParameterIndex == FParameters::Aggregate)
446   Записывает в ActiveCurve значение &FocusCurve->Fx
448   Если (ULensFile* LensFilePtr = GetLensFile())
450     Записывает в Scale значение 1.0f / LensFilePtr->LensInfo.SensorDimensions.X
453   Записывает в FxFyIndex значение 0
455 Иначе
457   Записывает в ActiveCurve значение FocusCurve->GetCurveForParameter(InParameterIndex)
460 Если (!ActiveCurve)
462   Завершает вызов без значения
465 Перебор — for (const FKeyHandle& KeyHandle : InKeys)
467   Объявляет — const int32 KeyIndex = InSourceCurve.GetIndexSafe(KeyHandle);
468   Если (KeyIndex != INDEX_NONE)
470     Если (ensure(ActiveCurve->Keys.IsValidIndex(KeyIndex)))
472       Объявляет — const FRichCurveKey& SourceKey = InSourceCurve.GetKey(KeyHandle);
473       Объявляет — FRichCurveKey& DestinationKey = ActiveCurve->Keys[KeyIndex];
475       Записывает в DestinationKey.Value значение SourceKey.Value * Scale
476       Записывает в DestinationKey.InterpMode значение SourceKey.InterpMode
477       Записывает в DestinationKey.ArriveTangent значение SourceKey.ArriveTangent * Scale
478       Записывает в DestinationKey.LeaveTangent значение SourceKey.LeaveTangent * Scale
479       Записывает в DestinationKey.TangentMode значение SourceKey.TangentMode
481       Если (FFocalLengthFocusPoint* FocusPoint = GetFocusPoint(SourceKey.Time))
483         Объявляет — FFocalLengthInfo ZoomPoint;
484         Если (FocusPoint->GetPoint(InZoom, ZoomPoint))
486           Записывает в ZoomPoint.FxFy[FxFyIndex] значение InSourceCurve.GetKeyValue(KeyHandle) * Scale
487           Вызывает FocusPoint->SetPoint(InZoom, ZoomPoint)
489           Если (InParameterIndex == FParameters::Fy)
491             Вызывает FocusPoint->Fy.AutoSetTangents()
493           Иначе
495             Вызывает FocusPoint->Fx.AutoSetTangents()
503 Вызывает ActiveCurve->AutoSetTangents()
```

<a id="sym-853473"></a>

## FFocalLengthTable::GetCurveKeyPositionRange

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 506 · function

```
TRange<double> FFocalLengthTable::GetCurveKeyPositionRange(int32 InParameterIndex) const
```

AST · строки 506–525

```
508 Объявляет — TRange<double> Range = FBaseLensTable::GetCurveKeyPositionRange(InParameterIndex);
510 Если (!FParameters::IsValidOrAggregate(InParameterIndex))
512   Возвращает Range
515 Если (InParameterIndex == FParameters::Aggregate)
517   Вызывает Range.SetLowerBoundValue(1.0)
519 Иначе
519   Если (ULensFile* LensFilePtr = GetLensFile())
521     Вызывает Range.SetLowerBoundValue(1.0 / LensFilePtr->LensInfo.SensorDimensions[InParameterIndex])
524 Возвращает Range
```

<a id="sym-853474"></a>

## FFocalLengthTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 527 · function

```
FText FFocalLengthTable::GetParameterValueLabel(int32 InParameterIndex) const
```

AST · строки 527–540

```
529 Если (!FParameters::IsValidOrAggregate(InParameterIndex))
531   Возвращает FText()
534 Если (InParameterIndex == FParameters::Aggregate)
536   Возвращает NSLOCTEXT("FFocalLengthTable", "ParameterValueMMLabel", "(mm)")
539 Возвращает NSLOCTEXT("FFocalLengthTable", "ParameterValueNormalizedLabel", "(normalized)")
```

<a id="sym-853475"></a>

## FFocalLengthTable::GetParameterValueUnitLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 542 · function

```
FText FFocalLengthTable::GetParameterValueUnitLabel(int32 InParameterIndex) const
```

AST · строки 542–550

```
544 Если (InParameterIndex == FParameters::Aggregate)
546   Возвращает NSLOCTEXT("FFocalLengthTable", "ParameterUnitLabel", "mm")
549 Возвращает FText()
```

<a id="sym-853476"></a>

## FFocalLengthTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 552 · function

```
const FFocalLengthFocusPoint * FFocalLengthTable::GetFocusPoint(float InFocus,float InputTolerance) const
```

AST · строки 552–555

```
554 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FFocalLengthFocusPoint& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); })
```

<a id="sym-853477"></a>

## FFocalLengthTable::GetFocusPoint::__anonf2b753f90302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 554 · function

```
FFocalLengthTable::GetFocusPoint::__anonf2b753f90302(const FFocalLengthFocusPoint& Point)
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — [InFocus, InputTolerance]
554 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853478"></a>

## FFocalLengthTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 557 · function

```
FFocalLengthFocusPoint * FFocalLengthTable::GetFocusPoint(float InFocus,float InputTolerance)
```

AST · строки 557–560

```
559 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FFocalLengthFocusPoint& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); })
```

<a id="sym-853479"></a>

## FFocalLengthTable::GetFocusPoint::__anonf2b753f90402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 559 · function

```
FFocalLengthTable::GetFocusPoint::__anonf2b753f90402(const FFocalLengthFocusPoint& Point)
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — [InFocus, InputTolerance]
559 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853480"></a>

## FFocalLengthTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 562 · function

```
const FFocalLengthFocusCurve * FFocalLengthTable::GetFocusCurve(float InZoom,float InputTolerance) const
```

AST · строки 562–565

```
564 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FFocalLengthFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853481"></a>

## FFocalLengthTable::GetFocusCurve::__anonf2b753f90502

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 564 · function

```
FFocalLengthTable::GetFocusCurve::__anonf2b753f90502(const FFocalLengthFocusCurve& Curve)
```

Лямбда AST · строки 564–564

```
564 Захват лямбды — [InZoom, InputTolerance]
564 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853482"></a>

## FFocalLengthTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 567 · function

```
FFocalLengthFocusCurve * FFocalLengthTable::GetFocusCurve(float InZoom,float InputTolerance)
```

AST · строки 567–570

```
569 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FFocalLengthFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853483"></a>

## FFocalLengthTable::GetFocusCurve::__anonf2b753f90602

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 569 · function

```
FFocalLengthTable::GetFocusCurve::__anonf2b753f90602(const FFocalLengthFocusCurve& Curve)
```

Лямбда AST · строки 569–569

```
569 Захват лямбды — [InZoom, InputTolerance]
569 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853484"></a>

## FFocalLengthTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 572 · function

```
TConstArrayView<FFocalLengthFocusPoint> FFocalLengthTable::GetFocusPoints() const
```

AST · строки 572–575

```
574 Возвращает FocusPoints
```

<a id="sym-853485"></a>

## FFocalLengthTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 577 · function

```
TArray<FFocalLengthFocusPoint> & FFocalLengthTable::GetFocusPoints()
```

Границы Ctags · строки 577–580

```
579 Возвращает FocusPoints
```

<a id="sym-853486"></a>

## FFocalLengthTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 582 · function

```
TConstArrayView<FFocalLengthFocusCurve> FFocalLengthTable::GetFocusCurves() const
```

AST · строки 582–585

```
584 Возвращает FocusCurves
```

<a id="sym-853487"></a>

## FFocalLengthTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 587 · function

```
TArray<FFocalLengthFocusCurve> & FFocalLengthTable::GetFocusCurves()
```

Границы Ctags · строки 587–590

```
589 Возвращает FocusCurves
```

<a id="sym-853488"></a>

## FFocalLengthTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 592 · function

```
void FFocalLengthTable::ForEachPoint(FFocusPointCallback InCallback) const
```

AST · строки 592–598

```
594 Перебор — for (const FFocalLengthFocusPoint& Point : FocusPoints)
596   Вызывает InCallback(Point)
```

<a id="sym-853489"></a>

## FFocalLengthTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 600 · function

```
void FFocalLengthTable::RemoveFocusPoint(float InFocus)
```

AST · строки 600–604

```
602 Вызывает LensDataTableUtils::RemoveFocusPoint(FocusPoints, InFocus)
603 Вызывает LensDataTableUtils::RemoveFocusFromFocusCurves(FocusCurves, InFocus)
```

<a id="sym-853490"></a>

## FFocalLengthTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 606 · function

```
bool FFocalLengthTable::HasFocusPoint(float InFocus,float InputTolerance) const
```

Возвращает результат DoesFocusPointExists с аргументами InFocus, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает DoesFocusPointExists(InFocus, InputTolerance)
```

<a id="sym-853491"></a>

## FFocalLengthTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 611 · function

```
void FFocalLengthTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 611–615

```
613 Вызывает LensDataTableUtils::ChangeFocusPoint(FocusPoints, InExistingFocus, InNewFocus, InputTolerance)
614 Вызывает LensDataTableUtils::ChangeFocusInFocusCurves(FocusCurves, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853492"></a>

## FFocalLengthTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 617 · function

```
void FFocalLengthTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance)
```

AST · строки 617–621

```
619 Вызывает LensDataTableUtils::MergeFocusPoint(FocusPoints, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
620 Вызывает LensDataTableUtils::MergeFocusInFocusCurves(FocusCurves, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
```

<a id="sym-853493"></a>

## FFocalLengthTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 623 · function

```
void FFocalLengthTable::RemoveZoomPoint(float InFocus,float InZoom)
```

AST · строки 623–627

```
625 Вызывает LensDataTableUtils::RemoveZoomPoint(FocusPoints, InFocus, InZoom)
626 Вызывает LensDataTableUtils::RemoveZoomFromFocusCurves(FocusCurves, InFocus, InZoom)
```

<a id="sym-853494"></a>

## FFocalLengthTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 629 · function

```
bool FFocalLengthTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance)
```

Возвращает результат DoesZoomPointExists с аргументами InFocus, InZoom, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает DoesZoomPointExists(InFocus, InZoom, InputTolerance)
```

<a id="sym-853495"></a>

## FFocalLengthTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 634 · function

```
void FFocalLengthTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance)
```

AST · строки 634–645

```
636 Вызывает LensDataTableUtils::ChangeZoomPoint(FocusPoints, InFocus, InExistingZoom, InNewZoom, InputTolerance)
638 Объявляет — FFocalLengthInfo Data;
639 Если (!GetPoint(InFocus, InNewZoom, Data, InputTolerance))
641   Завершает вызов без значения
644 Вызывает LensDataTableUtils::ChangeZoomInFocusCurves(FocusCurves, InFocus, InExistingZoom, InNewZoom, Data, InputTolerance)
```

<a id="sym-853496"></a>

## FFocalLengthTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 647 · function

```
bool FFocalLengthTable::DoesFocusPointExists(float InFocus,float InputTolerance) const
```

AST · строки 647–655

```
649 Если (GetFocusPoint(InFocus, InputTolerance) != nullptr)
651   Возвращает true
654 Возвращает false
```

<a id="sym-853497"></a>

## FFocalLengthTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 657 · function

```
bool FFocalLengthTable::AddPoint(float InFocus,float InZoom,const FFocalLengthInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

AST · строки 657–666

```
659 Если (!LensDataTableUtils::AddPoint(FocusPoints, InFocus, InZoom, InData, InputTolerance, bIsCalibrationPoint))
661   Возвращает false
664 Вызывает LensDataTableUtils::AddPointToFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
665 Возвращает true
```

<a id="sym-853498"></a>

## FFocalLengthTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 668 · function

```
bool FFocalLengthTable::GetPoint(const float InFocus,const float InZoom,FFocalLengthInfo & OutData,float InputTolerance) const
```

AST · строки 668–679

```
670 Если (const FFocalLengthFocusPoint* FocalLengthFocusPoint = GetFocusPoint(InFocus, InputTolerance))
672   Если (FocalLengthFocusPoint->GetPoint(InZoom, OutData, InputTolerance))
674     Возвращает true
678 Возвращает false
```

<a id="sym-853499"></a>

## FFocalLengthTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 681 · function

```
bool FFocalLengthTable::SetPoint(float InFocus,float InZoom,const FFocalLengthInfo & InData,float InputTolerance)
```

AST · строки 681–690

```
683 Если (!LensDataTableUtils::SetPoint(*this, InFocus, InZoom, InData, InputTolerance))
685   Возвращает false
688 Вызывает LensDataTableUtils::SetPointInFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
689 Возвращает true
```

<a id="sym-853500"></a>

## FFocalLengthTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/FocalLengthTable.cpp, строка 692 · function

```
void FFocalLengthTable::BuildFocusCurves()
```

AST · строки 692–697

```
695 Вызывает FocusCurves.Empty()
696 Вызывает LensDataTableUtils::BuildFocusCurves(FocusPoints, FocusCurves)
```

<a id="sym-853501"></a>

## FImageCenterFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 10 · function

```
int32 FImageCenterFocusPoint::GetNumPoints() const
```

Возвращает результат Cx.GetNumKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Cx.GetNumKeys()
```

<a id="sym-853502"></a>

## FImageCenterFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 15 · function

```
float FImageCenterFocusPoint::GetZoom(int32 Index) const
```

AST · строки 15–18

```
17 Возвращает Cx.Keys[Index].Time
```

<a id="sym-853503"></a>

## FImageCenterFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 20 · function

```
bool FImageCenterFocusPoint::GetPoint(float InZoom,FImageCenterInfo & OutData,float InputTolerance) const
```

AST · строки 20–36

```
22 Объявляет — const FKeyHandle CxHandle = Cx.FindKey(InZoom, InputTolerance);
23 Если (CxHandle != FKeyHandle::Invalid())
25   Объявляет — const FKeyHandle CyHandle = Cy.FindKey(InZoom, InputTolerance);
26   Вызывает check(CyHandle != FKeyHandle::Invalid())
28   Записывает в OutData.PrincipalPoint.X значение Cx.GetKeyValue(CxHandle)
29   Записывает в OutData.PrincipalPoint.Y значение Cy.GetKeyValue(CyHandle)
31   Возвращает true
35 Возвращает false
```

<a id="sym-853504"></a>

## FImageCenterFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 38 · function

```
bool FImageCenterFocusPoint::AddPoint(float InZoom,const FImageCenterInfo & InData,float InputTolerance,bool)
```

AST · строки 38–56

```
40 Если (SetPoint(InZoom, InData, InputTolerance))
42   Возвращает true
46 Объявляет — const FKeyHandle NewKeyHandle = Cx.AddKey(InZoom, InData.PrincipalPoint.X);
47 Вызывает Cx.SetKeyTangentMode(NewKeyHandle, ERichCurveTangentMode::RCTM_Auto)
48 Вызывает Cx.SetKeyInterpMode(NewKeyHandle, RCIM_Cubic)
50 Вызывает Cy.AddKey(InZoom, InData.PrincipalPoint.Y, false, NewKeyHandle)
51 Вызывает Cy.SetKeyTangentMode(NewKeyHandle, ERichCurveTangentMode::RCTM_Auto)
52 Вызывает Cy.SetKeyInterpMode(NewKeyHandle, RCIM_Cubic)
55 Возвращает true
```

<a id="sym-853505"></a>

## FImageCenterFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 58 · function

```
bool FImageCenterFocusPoint::SetPoint(float InZoom,const FImageCenterInfo & InData,float InputTolerance)
```

AST · строки 58–72

```
60 Объявляет — const FKeyHandle CxHandle = Cx.FindKey(InZoom, InputTolerance);
61 Если (CxHandle != FKeyHandle::Invalid())
63   Объявляет — const FKeyHandle CyHandle = Cy.FindKey(InZoom, InputTolerance);
64   Вызывает check(CyHandle != FKeyHandle::Invalid())
65   Вызывает Cx.SetKeyValue(CxHandle, InData.PrincipalPoint.X)
66   Вызывает Cy.SetKeyValue(CyHandle, InData.PrincipalPoint.Y)
68   Возвращает true
71 Возвращает false
```

<a id="sym-853506"></a>

## FImageCenterFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 74 · function

```
void FImageCenterFocusPoint::RemovePoint(float InZoomValue)
```

AST · строки 74–88

```
76 Объявляет — const FKeyHandle CxKeyHandle = Cx.FindKey(InZoomValue);
77 Если (CxKeyHandle != FKeyHandle::Invalid())
79   Вызывает Cx.DeleteKey(CxKeyHandle)
82 Объявляет — const FKeyHandle CyKeyHandle = Cy.FindKey(InZoomValue);
83 Если (CyKeyHandle != FKeyHandle::Invalid())
85   Вызывает Cy.DeleteKey(CyKeyHandle)
```

<a id="sym-853507"></a>

## FImageCenterFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 90 · function

```
bool FImageCenterFocusPoint::IsEmpty() const
```

Возвращает результат Cx.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Cx.IsEmpty()
```

<a id="sym-853508"></a>

## FImageCenterFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 95 · function

```
const FRichCurve * FImageCenterFocusPoint::GetCurveForParameter(int32 InParameterIndex) const
```

AST · строки 95–111

```
97 Если (FImageCenterTable::FParameters::IsValid(InParameterIndex))
99   Если (InParameterIndex == FImageCenterTable::FParameters::Cx)
101     Возвращает &Cx
104   Если (InParameterIndex == FImageCenterTable::FParameters::Cy)
106     Возвращает &Cy
110 Возвращает nullptr
```

<a id="sym-853509"></a>

## FImageCenterFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 113 · function

```
FRichCurve * FImageCenterFocusPoint::GetCurveForParameter(int32 InParameterIndex)
```

AST · строки 113–116

```
115 Возвращает const_cast<FRichCurve*>(const_cast<const FImageCenterFocusPoint*>(this)->GetCurveForParameter(InParameterIndex))
```

<a id="sym-853510"></a>

## FImageCenterFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 118 · function

```
void FImageCenterFocusCurve::AddPoint(float InFocus,const FImageCenterInfo & InData,float InputTolerance)
```

AST · строки 118–122

```
120 Объявляет — const FKeyHandle KeyHandle = AddPointToCurve(Cx, InFocus, InData.PrincipalPoint.X, InputTolerance);
121 Вызывает AddPointToCurve(Cy, InFocus, InData.PrincipalPoint.Y, InputTolerance, KeyHandle)
```

<a id="sym-853511"></a>

## FImageCenterFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 124 · function

```
void FImageCenterFocusCurve::SetPoint(float InFocus,const FImageCenterInfo & InData,float InputTolerance)
```

AST · строки 124–128

```
126 Вызывает SetPointInCurve(Cx, InFocus, InData.PrincipalPoint.X, InputTolerance)
127 Вызывает SetPointInCurve(Cy, InFocus, InData.PrincipalPoint.Y, InputTolerance)
```

<a id="sym-853512"></a>

## FImageCenterFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 130 · function

```
void FImageCenterFocusCurve::RemovePoint(float InFocus,float InputTolerance)
```

AST · строки 130–134

```
132 Вызывает DeletePointFromCurve(Cx, InFocus, InputTolerance)
133 Вызывает DeletePointFromCurve(Cy, InFocus, InputTolerance)
```

<a id="sym-853513"></a>

## FImageCenterFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 136 · function

```
void FImageCenterFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 136–140

```
138 Вызывает ChangeFocusInCurve(Cx, InExistingFocus, InNewFocus, InputTolerance)
139 Вызывает ChangeFocusInCurve(Cy, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853514"></a>

## FImageCenterFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 142 · function

```
void FImageCenterFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance)
```

AST · строки 142–146

```
144 Вызывает MergeFocusInCurve(Cx, InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance)
145 Вызывает MergeFocusInCurve(Cy, InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance)
```

<a id="sym-853515"></a>

## FImageCenterFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 148 · function

```
bool FImageCenterFocusCurve::IsEmpty() const
```

AST · строки 148–151

```
150 Возвращает !Cx.GetNumKeys() && !Cy.GetNumKeys()
```

<a id="sym-853516"></a>

## FImageCenterFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 153 · function

```
const FRichCurve * FImageCenterFocusCurve::GetCurveForParameter(int32 InParameterIndex) const
```

AST · строки 153–169

```
155 Если (FImageCenterTable::FParameters::IsValid(InParameterIndex))
157   Если (InParameterIndex == FImageCenterTable::FParameters::Cx)
159     Возвращает &Cx
162   Если (InParameterIndex == FImageCenterTable::FParameters::Cy)
164     Возвращает &Cy
168 Возвращает nullptr
```

<a id="sym-853517"></a>

## FImageCenterFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 171 · function

```
FRichCurve * FImageCenterFocusCurve::GetCurveForParameter(int32 InParameterIndex)
```

AST · строки 171–174

```
173 Возвращает const_cast<FRichCurve*>(const_cast<const FImageCenterFocusCurve*>(this)->GetCurveForParameter(InParameterIndex))
```

<a id="sym-853518"></a>

## FImageCenterTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 176 · function

```
void FImageCenterTable::ForEachPoint(FFocusPointCallback InCallback) const
```

AST · строки 176–182

```
178 Перебор — for (const FImageCenterFocusPoint& Point : FocusPoints)
180   Вызывает InCallback(Point)
```

<a id="sym-853519"></a>

## FImageCenterTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 184 · function

```
bool FImageCenterTable::DoesFocusPointExists(float InFocus,float InputTolerance) const
```

AST · строки 184–192

```
186 Если (GetFocusPoint(InFocus, InputTolerance) != nullptr)
188   Возвращает true
191 Возвращает false
```

<a id="sym-853520"></a>

## FImageCenterTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 194 · function

```
int32 FImageCenterTable::GetTotalPointNum() const
```

Возвращает результат LensDataTableUtils::GetTotalPointNum с аргументами FocusPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает LensDataTableUtils::GetTotalPointNum(FocusPoints)
```

<a id="sym-853521"></a>

## FImageCenterTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 199 · function

```
UScriptStruct * FImageCenterTable::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает StaticStruct()
```

<a id="sym-853522"></a>

## FImageCenterTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 204 · function

```
bool FImageCenterTable::BuildParameterCurveAtFocus(float InFocus,int32 ParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 204–226

```
206 Если (!FParameters::IsValid(ParameterIndex))
208   Возвращает false
211 Если (const FImageCenterFocusPoint* FocusPoint = GetFocusPoint(InFocus))
213   Если (ParameterIndex == FParameters::Cx)
215     Записывает в OutCurve значение FocusPoint->Cx
217   Иначе
219     Записывает в OutCurve значение FocusPoint->Cy
222   Возвращает true
225 Возвращает false
```

<a id="sym-853523"></a>

## FImageCenterTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 228 · function

```
bool FImageCenterTable::BuildParameterCurveAtZoom(float InZoom,int32 InParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 228–250

```
230 Если (!FParameters::IsValid(InParameterIndex))
232   Возвращает false
235 Если (const FImageCenterFocusCurve* FocusCurve = GetFocusCurve(InZoom))
237   Если (InParameterIndex == FParameters::Cx)
239     Записывает в OutCurve значение FocusCurve->Cx
241   Иначе
243     Записывает в OutCurve значение FocusCurve->Cy
246   Возвращает true
249 Возвращает false
```

<a id="sym-853524"></a>

## FImageCenterTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 252 · function

```
void FImageCenterTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 252–272

```
254 Если (!FParameters::IsValid(InParameterIndex))
256   Завершает вызов без значения
259 Если (FImageCenterFocusPoint* FocusPoint = GetFocusPoint(InFocus))
261   Вызывает CopyCurveKeys(InSourceCurve, *FocusPoint->GetCurveForParameter(InParameterIndex), InKeys)
262   Вызывает PropagateCurveValuesToCrossCurves(*FocusPoint->GetCurveForParameter(InParameterIndex), InFocus, [this, InParameterIndex](float InZoom)->FRichCurve* { if (FImageCenterFocusCurve* Curve = GetFocusCurve(InZoom)) { return Curve->GetCurveForParameter(InParameterIndex); } return nullptr; })
```

<a id="sym-853525"></a>

## FImageCenterTable::SetParameterCurveKeysAtFocus::__anon4bc6ffd60102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 263 · function

```
FRichCurve * FImageCenterTable::SetParameterCurveKeysAtFocus::__anon4bc6ffd60102(float InZoom)
```

Лямбда AST · строки 263–270

```
262 Захват лямбды — [this, InParameterIndex]
264 Если (FImageCenterFocusCurve* Curve = GetFocusCurve(InZoom))
266   Возвращает Curve->GetCurveForParameter(InParameterIndex)
269 Возвращает nullptr
```

<a id="sym-853526"></a>

## FImageCenterTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 274 · function

```
void FImageCenterTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 274–294

```
276 Если (!FParameters::IsValid(InParameterIndex))
278   Завершает вызов без значения
281 Если (FImageCenterFocusCurve* FocusCurve = GetFocusCurve(InZoom))
283   Вызывает CopyCurveKeys(InSourceCurve, *FocusCurve->GetCurveForParameter(InParameterIndex), InKeys)
284   Вызывает PropagateCurveValuesToCrossCurves(*FocusCurve->GetCurveForParameter(InParameterIndex), InZoom, [this, InParameterIndex](float InFocus)->FRichCurve* { if (FImageCenterFocusPoint* FocusPoint = GetFocusPoint(InFocus)) { return FocusPoint->GetCurveForParameter(InParameterIndex); } return nullptr; })
```

<a id="sym-853527"></a>

## FImageCenterTable::SetParameterCurveKeysAtZoom::__anon4bc6ffd60202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 285 · function

```
FRichCurve * FImageCenterTable::SetParameterCurveKeysAtZoom::__anon4bc6ffd60202(float InFocus)
```

Лямбда AST · строки 285–292

```
284 Захват лямбды — [this, InParameterIndex]
286 Если (FImageCenterFocusPoint* FocusPoint = GetFocusPoint(InFocus))
288   Возвращает FocusPoint->GetCurveForParameter(InParameterIndex)
291 Возвращает nullptr
```

<a id="sym-853528"></a>

## FImageCenterTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 296 · function

```
FText FImageCenterTable::GetParameterValueLabel(int32 InParameterIndex) const
```

AST · строки 296–299

```
298 Возвращает NSLOCTEXT("FImageCenterTable", "ParameterValueLabel", "(normalized)")
```

<a id="sym-853529"></a>

## FImageCenterTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 301 · function

```
const FImageCenterFocusPoint * FImageCenterTable::GetFocusPoint(float InFocus,float InputTolerance) const
```

AST · строки 301–304

```
303 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FImageCenterFocusPoint& Points) { return FMath::IsNearlyEqual(Points.Focus, InFocus, InputTolerance); })
```

<a id="sym-853530"></a>

## FImageCenterTable::GetFocusPoint::__anon4bc6ffd60302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 303 · function

```
FImageCenterTable::GetFocusPoint::__anon4bc6ffd60302(const FImageCenterFocusPoint& Points)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [InFocus, InputTolerance]
303 Возвращает FMath::IsNearlyEqual(Points.Focus, InFocus, InputTolerance)
```

<a id="sym-853531"></a>

## FImageCenterTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 306 · function

```
FImageCenterFocusPoint * FImageCenterTable::GetFocusPoint(float InFocus,float InputTolerance)
```

AST · строки 306–309

```
308 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FImageCenterFocusPoint& Points) { return FMath::IsNearlyEqual(Points.Focus, InFocus, InputTolerance); })
```

<a id="sym-853532"></a>

## FImageCenterTable::GetFocusPoint::__anon4bc6ffd60402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 308 · function

```
FImageCenterTable::GetFocusPoint::__anon4bc6ffd60402(const FImageCenterFocusPoint& Points)
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [InFocus, InputTolerance]
308 Возвращает FMath::IsNearlyEqual(Points.Focus, InFocus, InputTolerance)
```

<a id="sym-853533"></a>

## FImageCenterTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 311 · function

```
const FImageCenterFocusCurve * FImageCenterTable::GetFocusCurve(float InZoom,float InputTolerance) const
```

AST · строки 311–314

```
313 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FImageCenterFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853534"></a>

## FImageCenterTable::GetFocusCurve::__anon4bc6ffd60502

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 313 · function

```
FImageCenterTable::GetFocusCurve::__anon4bc6ffd60502(const FImageCenterFocusCurve& Curve)
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [InZoom, InputTolerance]
313 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853535"></a>

## FImageCenterTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 316 · function

```
FImageCenterFocusCurve * FImageCenterTable::GetFocusCurve(float InZoom,float InputTolerance)
```

AST · строки 316–319

```
318 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FImageCenterFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853536"></a>

## FImageCenterTable::GetFocusCurve::__anon4bc6ffd60602

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 318 · function

```
FImageCenterTable::GetFocusCurve::__anon4bc6ffd60602(const FImageCenterFocusCurve& Curve)
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [InZoom, InputTolerance]
318 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853537"></a>

## FImageCenterTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 321 · function

```
TConstArrayView<FImageCenterFocusPoint> FImageCenterTable::GetFocusPoints() const
```

AST · строки 321–324

```
323 Возвращает FocusPoints
```

<a id="sym-853538"></a>

## FImageCenterTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 326 · function

```
TArray<FImageCenterFocusPoint> & FImageCenterTable::GetFocusPoints()
```

Границы Ctags · строки 326–329

```
328 Возвращает FocusPoints
```

<a id="sym-853539"></a>

## FImageCenterTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 331 · function

```
TConstArrayView<FImageCenterFocusCurve> FImageCenterTable::GetFocusCurves() const
```

AST · строки 331–334

```
333 Возвращает FocusCurves
```

<a id="sym-853540"></a>

## FImageCenterTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 336 · function

```
TArray<FImageCenterFocusCurve> & FImageCenterTable::GetFocusCurves()
```

Границы Ctags · строки 336–339

```
338 Возвращает FocusCurves
```

<a id="sym-853541"></a>

## FImageCenterTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 341 · function

```
bool FImageCenterTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance) const
```

AST · строки 341–350

```
343 Объявляет — FImageCenterInfo ImageCenterInfo;
344 Если (GetPoint(InFocus, InZoom, ImageCenterInfo, InputTolerance))
346   Возвращает true
349 Возвращает false
```

<a id="sym-853542"></a>

## FImageCenterTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 352 · function

```
const FBaseFocusPoint * FImageCenterTable::GetBaseFocusPoint(int32 InIndex) const
```

AST · строки 352–360

```
354 Если (FocusPoints.IsValidIndex(InIndex))
356   Возвращает &FocusPoints[InIndex]
359 Возвращает nullptr
```

<a id="sym-853543"></a>

## FImageCenterTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 362 · function

```
TMap<ELensDataCategory,FLinkPointMetadata> FImageCenterTable::GetLinkedCategories() const
```

AST · строки 362–372

```
364 Объявляет — static TMap<ELensDataCategory, FLinkPointMetadata> LinkedToCategories = { {ELensDataCategory::Distortion, {true}}, {ELensDataCategory::Zoom, {true}}, {ELensDataCategory::STMap, {true}}, {ELensDataCategory::NodalOffset, {false}}, };
371 Возвращает LinkedToCategories
```

<a id="sym-853544"></a>

## FImageCenterTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 374 · function

```
void FImageCenterTable::RemoveFocusPoint(float InFocus)
```

AST · строки 374–378

```
376 Вызывает LensDataTableUtils::RemoveFocusPoint(FocusPoints, InFocus)
377 Вызывает LensDataTableUtils::RemoveFocusFromFocusCurves(FocusCurves, InFocus)
```

<a id="sym-853545"></a>

## FImageCenterTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 380 · function

```
bool FImageCenterTable::HasFocusPoint(float InFocus,float InputTolerance) const
```

Возвращает результат DoesFocusPointExists с аргументами InFocus, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает DoesFocusPointExists(InFocus, InputTolerance)
```

<a id="sym-853546"></a>

## FImageCenterTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 385 · function

```
void FImageCenterTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 385–389

```
387 Вызывает LensDataTableUtils::ChangeFocusPoint(FocusPoints, InExistingFocus, InNewFocus, InputTolerance)
388 Вызывает LensDataTableUtils::ChangeFocusInFocusCurves(FocusCurves, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853547"></a>

## FImageCenterTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 391 · function

```
void FImageCenterTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance)
```

AST · строки 391–395

```
393 Вызывает LensDataTableUtils::MergeFocusPoint(FocusPoints, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
394 Вызывает LensDataTableUtils::MergeFocusInFocusCurves(FocusCurves, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
```

<a id="sym-853548"></a>

## FImageCenterTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 397 · function

```
void FImageCenterTable::RemoveZoomPoint(float InFocus,float InZoom)
```

AST · строки 397–401

```
399 Вызывает LensDataTableUtils::RemoveZoomPoint(FocusPoints, InFocus, InZoom)
400 Вызывает LensDataTableUtils::RemoveZoomFromFocusCurves(FocusCurves, InFocus, InZoom)
```

<a id="sym-853549"></a>

## FImageCenterTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 403 · function

```
bool FImageCenterTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance)
```

Возвращает результат DoesZoomPointExists с аргументами InFocus, InZoom, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает DoesZoomPointExists(InFocus, InZoom, InputTolerance)
```

<a id="sym-853550"></a>

## FImageCenterTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 408 · function

```
void FImageCenterTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance)
```

AST · строки 408–419

```
410 Вызывает LensDataTableUtils::ChangeZoomPoint(FocusPoints, InFocus, InExistingZoom, InNewZoom, InputTolerance)
412 Объявляет — FImageCenterInfo Data;
413 Если (!GetPoint(InFocus, InNewZoom, Data, InputTolerance))
415   Завершает вызов без значения
418 Вызывает LensDataTableUtils::ChangeZoomInFocusCurves(FocusCurves, InFocus, InExistingZoom, InNewZoom, Data, InputTolerance)
```

<a id="sym-853551"></a>

## FImageCenterTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 421 · function

```
bool FImageCenterTable::AddPoint(float InFocus,float InZoom,const FImageCenterInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

AST · строки 421–431

```
424 Если (!LensDataTableUtils::AddPoint(FocusPoints, InFocus, InZoom, InData, InputTolerance, bIsCalibrationPoint))
426   Возвращает false
429 Вызывает LensDataTableUtils::AddPointToFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
430 Возвращает true
```

<a id="sym-853552"></a>

## FImageCenterTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 433 · function

```
bool FImageCenterTable::GetPoint(const float InFocus,const float InZoom,FImageCenterInfo & OutData,float InputTolerance) const
```

AST · строки 433–447

```
435 Если (const FImageCenterFocusPoint* FocalLengthFocusPoint = GetFocusPoint(InFocus, InputTolerance))
437   Объявляет — FImageCenterInfo ImageCenterInfo;
438   Если (FocalLengthFocusPoint->GetPoint(InZoom, ImageCenterInfo, InputTolerance))
441     Записывает в OutData значение ImageCenterInfo
442     Возвращает true
446 Возвращает false
```

<a id="sym-853553"></a>

## FImageCenterTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 449 · function

```
bool FImageCenterTable::SetPoint(float InFocus,float InZoom,const FImageCenterInfo & InData,float InputTolerance)
```

AST · строки 449–459

```
451 Если (!LensDataTableUtils::SetPoint(*this, InFocus, InZoom, InData, InputTolerance))
453   Возвращает false
456 Вызывает LensDataTableUtils::SetPointInFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
458 Возвращает true
```

<a id="sym-853554"></a>

## FImageCenterTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/ImageCenterTable.cpp, строка 461 · function

```
void FImageCenterTable::BuildFocusCurves()
```

AST · строки 461–466

```
464 Вызывает FocusCurves.Empty()
465 Вызывает LensDataTableUtils::BuildFocusCurves(FocusPoints, FocusCurves)
```

<a id="sym-853555"></a>

## LensDataTableUtils::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 15 · function

```
void LensDataTableUtils::RemoveFocusPoint(TArray<FocusPointType> & Container,float InFocus)
```

AST · строки 15–22

```
17 Объявляет — const int32 FoundIndex = Container.IndexOfByPredicate([InFocus](const FocusPointType& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus); });
18 Если (FoundIndex != INDEX_NONE)
20   Вызывает Container.RemoveAt(FoundIndex)
```

<a id="sym-853556"></a>

## LensDataTableUtils::RemoveFocusPoint::__anon3ce4d69a0102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 17 · function

```
LensDataTableUtils::RemoveFocusPoint::__anon3ce4d69a0102(const FocusPointType& Point)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [InFocus]
17 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus)
```

<a id="sym-853557"></a>

## LensDataTableUtils::RemoveFocusFromFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 25 · function

```
void LensDataTableUtils::RemoveFocusFromFocusCurves(TArray<FocusCurveType> & InFocusCurves,float InFocus)
```

AST · строки 25–33

```
27 Перебор — for (FocusCurveType& Curve : InFocusCurves)
29   Вызывает Curve.RemovePoint(InFocus, UE_SMALL_NUMBER)
32 Вызывает InFocusCurves.RemoveAll([](FocusCurveType InCurve) { return InCurve.IsEmpty(); })
```

<a id="sym-853558"></a>

## LensDataTableUtils::RemoveFocusFromFocusCurves::__anon3ce4d69a0202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 32 · function

```
LensDataTableUtils::RemoveFocusFromFocusCurves::__anon3ce4d69a0202(FocusCurveType InCurve)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает InCurve.IsEmpty()
```

<a id="sym-853559"></a>

## LensDataTableUtils::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 37 · function

```
void LensDataTableUtils::ChangeFocusPoint(TArray<FocusPointType> & Container,float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 37–48

```
39 Объявляет — const int32 FoundIndex = Container.IndexOfByPredicate([InExistingFocus, InputTolerance](const FocusPointType& Point) { return FMath::IsNearlyEqual(Point.Focus, InExistingFocus, InputTolerance); });
44 Если (FoundIndex != INDEX_NONE)
46   Записывает в Container[FoundIndex].Focus значение InNewFocus
```

<a id="sym-853560"></a>

## LensDataTableUtils::ChangeFocusPoint::__anon3ce4d69a0302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 40 · function

```
LensDataTableUtils::ChangeFocusPoint::__anon3ce4d69a0302(const FocusPointType& Point)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [InExistingFocus, InputTolerance]
41 Возвращает FMath::IsNearlyEqual(Point.Focus, InExistingFocus, InputTolerance)
```

<a id="sym-853561"></a>

## LensDataTableUtils::ChangeFocusInFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 51 · function

```
void LensDataTableUtils::ChangeFocusInFocusCurves(TArray<FocusCurveType> & InFocusCurves,float InExistingFocus,float InNewFocus,float InputTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 51–57

```
53 Перебор — for (FocusCurveType& Curve : InFocusCurves)
55   Вызывает Curve.ChangeFocus(InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853562"></a>

## LensDataTableUtils::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 61 · function

```
void LensDataTableUtils::MergeFocusPoint(TArray<FocusPointType> & Container,float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 61–110

```
63 Объявляет — const int32 SrcIndex = Container.IndexOfByPredicate([InSrcFocus, InputTolerance](const FocusPointType& Point) { return FMath::IsNearlyEqual(Point.Focus, InSrcFocus, InputTolerance); });
68 Объявляет — const int32 DestIndex = Container.IndexOfByPredicate([InDestFocus, InputTolerance](const FocusPointType& Point) { return FMath::IsNearlyEqual(Point.Focus, InDestFocus, InputTolerance); });
73 Если (SrcIndex != INDEX_NONE)
75   Если (DestIndex != INDEX_NONE)
77     Объявляет — FocusPointType& SrcPoint = Container[SrcIndex];
78     Объявляет — FocusPointType& DestPoint = Container[DestIndex];
80     Цикл — for (int32 Index = 0; Index < SrcPoint.GetNumPoints(); ++Index)
82       Объявляет — float Zoom = SrcPoint.GetZoom(Index);
84       Объявляет — typename FocusPointType::PointType SrcData;
85       Вызывает SrcPoint.GetPoint(Zoom, SrcData)
86       Объявляет — bool bIsCalibrationPoint = SrcPoint.IsCalibrationPoint(Zoom);
88       Объявляет — typename FocusPointType::PointType DestData;
89       Если (DestPoint.GetPoint(Zoom, DestData))
91         Если (!bReplaceExistingZoomPoints)
93           Переходит к следующей итерации — continue;
96         Вызывает DestPoint.RemovePoint(Zoom)
99       Вызывает DestPoint.AddPoint(Zoom, SrcData, InputTolerance, bIsCalibrationPoint)
102     Вызывает RemoveFocusPoint(Container, InSrcFocus)
104   Иначе
107     Вызывает ChangeFocusPoint(Container, InSrcFocus, InDestFocus)
```

<a id="sym-853563"></a>

## LensDataTableUtils::MergeFocusPoint::__anon3ce4d69a0402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 64 · function

```
LensDataTableUtils::MergeFocusPoint::__anon3ce4d69a0402(const FocusPointType& Point)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [InSrcFocus, InputTolerance]
65 Возвращает FMath::IsNearlyEqual(Point.Focus, InSrcFocus, InputTolerance)
```

<a id="sym-853564"></a>

## LensDataTableUtils::MergeFocusPoint::__anon3ce4d69a0502

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 69 · function

```
LensDataTableUtils::MergeFocusPoint::__anon3ce4d69a0502(const FocusPointType& Point)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [InDestFocus, InputTolerance]
70 Возвращает FMath::IsNearlyEqual(Point.Focus, InDestFocus, InputTolerance)
```

<a id="sym-853565"></a>

## LensDataTableUtils::MergeFocusInFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 113 · function

```
void LensDataTableUtils::MergeFocusInFocusCurves(TArray<FocusCurveType> & InFocusCurves,float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 113–119

```
115 Перебор — for (FocusCurveType& Curve : InFocusCurves)
117   Вызывает Curve.MergeFocus(InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
```

<a id="sym-853566"></a>

## LensDataTableUtils::GetAllPointsInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 123 · function

```
TArray<FPointInfoType> LensDataTableUtils::GetAllPointsInfo(const FDataTableType & InTable)
```

AST · строки 123–149

```
125 Объявляет — TArray<FPointInfoType> PointsInfoType;
127 Перебор — for (const typename FDataTableType::FocusPointType& Point : InTable.FocusPoints)
130   Объявляет — const float FocusValue = Point.Focus;
133   Объявляет — const int32 ZoomPointsNum = Point.GetNumPoints();
134   Цикл — for (int32 ZoomPointIndex = 0; ZoomPointIndex < ZoomPointsNum; ++ZoomPointIndex)
137     Объявляет — const float ZoomValue = Point.GetZoom(ZoomPointIndex);
140     Объявляет — typename FPointInfoType::TypeInfo PointInfo;
141     Вызывает ensure(InTable.GetPoint(FocusValue, ZoomValue, PointInfo))
144     Вызывает PointsInfoType.Add({FocusValue, ZoomValue, MoveTemp(PointInfo)})
148 Возвращает PointsInfoType
```

<a id="sym-853567"></a>

## LensDataTableUtils::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 153 · function

```
void LensDataTableUtils::RemoveZoomPoint(TArray<FocusPointType> & Container,float InFocus,float InZoom)
```

AST · строки 153–167

```
155 Объявляет — bool bIsEmpty = false;
156 Объявляет — const int32 FoundIndex = Container.IndexOfByPredicate([InFocus](const FocusPointType& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus); });
157 Если (FoundIndex != INDEX_NONE)
159   Вызывает Container[FoundIndex].RemovePoint(InZoom)
160   Записывает в bIsEmpty значение Container[FoundIndex].IsEmpty()
163 Если (bIsEmpty)
165   Вызывает Container.RemoveAt(FoundIndex)
```

<a id="sym-853568"></a>

## LensDataTableUtils::RemoveZoomPoint::__anon3ce4d69a0602

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 156 · function

```
LensDataTableUtils::RemoveZoomPoint::__anon3ce4d69a0602(const FocusPointType& Point)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [InFocus]
156 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus)
```

<a id="sym-853569"></a>

## LensDataTableUtils::RemoveZoomFromFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 170 · function

```
void LensDataTableUtils::RemoveZoomFromFocusCurves(TArray<FocusCurveType> & FocusCurves,float InFocus,float InZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 170–186

```
172 Объявляет — const int32 CurveIndex = FocusCurves.IndexOfByPredicate([InZoom, InputTolerance](const FocusCurveType& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); });
177 Если (CurveIndex != INDEX_NONE)
179   Вызывает FocusCurves[CurveIndex].RemovePoint(InFocus, InputTolerance)
180   Если (FocusCurves[CurveIndex].IsEmpty())
183     Вызывает FocusCurves.RemoveAt(CurveIndex)
```

<a id="sym-853570"></a>

## LensDataTableUtils::RemoveZoomFromFocusCurves::__anon3ce4d69a0702

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 173 · function

```
LensDataTableUtils::RemoveZoomFromFocusCurves::__anon3ce4d69a0702(const FocusCurveType& Curve)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [InZoom, InputTolerance]
174 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853571"></a>

## LensDataTableUtils::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 190 · function

```
void LensDataTableUtils::ChangeZoomPoint(TArray<FocusPointType> & Container,float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 190–207

```
192 Объявляет — const int32 FoundIndex = Container.IndexOfByPredicate([InFocus, InputTolerance](const FocusPointType& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); });
197 Если (FoundIndex != INDEX_NONE)
199   Объявляет — typename FocusPointType::PointType PointData;
200   Вызывает Container[FoundIndex].GetPoint(InExistingZoom, PointData)
202   Объявляет — bool bIsCalibrationPoint = Container[FoundIndex].IsCalibrationPoint(InExistingZoom);
204   Вызывает Container[FoundIndex].RemovePoint(InExistingZoom)
205   Вызывает Container[FoundIndex].AddPoint(InNewZoom, PointData, InputTolerance, bIsCalibrationPoint)
```

<a id="sym-853572"></a>

## LensDataTableUtils::ChangeZoomPoint::__anon3ce4d69a0802

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 193 · function

```
LensDataTableUtils::ChangeZoomPoint::__anon3ce4d69a0802(const FocusPointType& Point)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [InFocus, InputTolerance]
194 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853573"></a>

## LensDataTableUtils::ChangeZoomInFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 210 · function

```
void LensDataTableUtils::ChangeZoomInFocusCurves(TArray<FocusCurveType> & FocusCurves,float InFocus,float InExistingZoom,float InNewZoom,const DataType & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 210–230

```
212 Вызывает RemoveZoomFromFocusCurves(FocusCurves, InFocus, InExistingZoom, InputTolerance)
214 Объявляет — const int32 NewCurveIndex = FocusCurves.IndexOfByPredicate([InNewZoom, InputTolerance](const FocusCurveType& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InNewZoom, InputTolerance); });
219 Если (NewCurveIndex != INDEX_NONE)
221   Вызывает FocusCurves[NewCurveIndex].AddPoint(InFocus, InData, InputTolerance)
222   Завершает вызов без значения
226 Объявляет — FocusCurveType NewCurve;
227 Записывает в NewCurve.Zoom значение InNewZoom
228 Вызывает NewCurve.AddPoint(InFocus, InData, InputTolerance)
229 Вызывает FocusCurves.Add(NewCurve)
```

<a id="sym-853574"></a>

## LensDataTableUtils::ChangeZoomInFocusCurves::__anon3ce4d69a0902

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 215 · function

```
LensDataTableUtils::ChangeZoomInFocusCurves::__anon3ce4d69a0902(const FocusCurveType& Curve)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [InNewZoom, InputTolerance]
216 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InNewZoom, InputTolerance)
```

<a id="sym-853575"></a>

## LensDataTableUtils::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 234 · function

```
bool LensDataTableUtils::AddPoint(TArray<FocusPointType> & InContainer,float InFocus,float InZoom,const DataType & InData,float InputTolerance,bool bIsCalibrationPoint)
```

AST · строки 234–259

```
236 Объявляет — int32 PointIndex = 0;
237 Цикл — for (; PointIndex < InContainer.Num(); ++PointIndex)
239   Объявляет — FocusPointType& FocusPoint = InContainer[PointIndex];
240   Если (FMath::IsNearlyEqual(FocusPoint.Focus, InFocus, InputTolerance))
242     Возвращает FocusPoint.AddPoint(InZoom, InData, InputTolerance, bIsCalibrationPoint)
244   Иначе
244     Если (InFocus < FocusPoint.Focus)
246       Выходит из ближайшего цикла или switch — break;
250 Объявляет — FocusPointType NewFocusPoint;
251 Записывает в NewFocusPoint.Focus значение InFocus
252 Объявляет — const bool bSuccess = NewFocusPoint.AddPoint(InZoom, InData, InputTolerance, bIsCalibrationPoint);
253 Если (bSuccess)
255   Вызывает InContainer.Insert(MoveTemp(NewFocusPoint), PointIndex)
258 Возвращает bSuccess
```

<a id="sym-853576"></a>

## LensDataTableUtils::AddPointToFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 263 · function

```
void LensDataTableUtils::AddPointToFocusCurve(TArray<FocusCurveType> & InContainer,float InFocus,float InZoom,const DataType & InData,float InputTolerance)
```

AST · строки 263–286

```
265 Объявляет — int32 CurveIndex = 0;
266 Цикл — for (; CurveIndex < InContainer.Num(); ++CurveIndex)
268   Объявляет — FocusCurveType& FocusCurve = InContainer[CurveIndex];
269   Если (FMath::IsNearlyEqual(FocusCurve.Zoom, InZoom, InputTolerance))
271     Вызывает FocusCurve.AddPoint(InFocus, InData, InputTolerance)
272     Завершает вызов без значения
275   Если (InZoom < FocusCurve.Zoom)
277     Выходит из ближайшего цикла или switch — break;
282 Объявляет — FocusCurveType NewCurve;
283 Записывает в NewCurve.Zoom значение InZoom
284 Вызывает NewCurve.AddPoint(InFocus, InData, InputTolerance)
285 Вызывает InContainer.Insert(MoveTemp(NewCurve), CurveIndex)
```

<a id="sym-853577"></a>

## LensDataTableUtils::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 289 · function

```
bool LensDataTableUtils::SetPoint(TableType & InTable,float InFocus,float InZoom,const DataType & InData,float InputTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 289–301

```
291 Цикл — for (int32 PointIndex = 0; PointIndex < InTable.FocusPoints.Num() && InTable.FocusPoints[PointIndex].Focus <= InFocus; ++PointIndex)
293   Объявляет — typename TableType::FocusPointType& FocusPoint = InTable.FocusPoints[PointIndex];
294   Если (FMath::IsNearlyEqual(FocusPoint.Focus, InFocus, InputTolerance))
296     Возвращает FocusPoint.SetPoint(InZoom, InData)
300 Возвращает false
```

<a id="sym-853578"></a>

## LensDataTableUtils::SetPointInFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 305 · function

```
void LensDataTableUtils::SetPointInFocusCurve(TArray<FocusCurveType> & InContainer,float InFocus,float InZoom,const DataType & InData,float InputTolerance)
```

AST · строки 305–321

```
307 Цикл — for (int32 CurveIndex = 0; CurveIndex < InContainer.Num(); ++CurveIndex)
309   Объявляет — FocusCurveType& FocusCurve = InContainer[CurveIndex];
310   Если (FMath::IsNearlyEqual(FocusCurve.Zoom, InZoom, InputTolerance))
312     Вызывает FocusCurve.SetPoint(InFocus, InData, InputTolerance)
313     Завершает вызов без значения
316   Если (InZoom < FocusCurve.Zoom)
318     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-853579"></a>

## LensDataTableUtils::EmptyTable

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 325 · function

```
void LensDataTableUtils::EmptyTable(Type & InTable)
```

AST · строки 325–329

```
327 Вызывает InTable.FocusPoints.Empty(0)
328 Вызывает InTable.FocusCurves.Empty(0)
```

<a id="sym-853580"></a>

## LensDataTableUtils::FPointNeighbors::IsSinglePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 334 · function

```
bool LensDataTableUtils::FPointNeighbors::IsSinglePoint() const
```

Результат определяет оператор == для левого операнда PreviousIndex и правого операнда NextIndex.

AST · строки 334–334

```
334 Возвращает PreviousIndex == NextIndex
```

<a id="sym-853581"></a>

## LensDataTableUtils::FindFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 342 · function

```
FPointNeighbors LensDataTableUtils::FindFocusPoints(float InFocus,TConstArrayView<Type> Container)
```

AST · строки 342–376

```
344 Объявляет — FPointNeighbors Neighbors;
345 Если (Container.Num() <= 0)
347   Возвращает Neighbors
350 Цикл — for (int32 Index = 0; Index < Container.Num(); ++Index)
352   Объявляет — const Type& Point = Container[Index];
353   Если (Point.Focus > InFocus)
355     Записывает в Neighbors.NextIndex значение Index
356     Записывает в Neighbors.PreviousIndex значение FMath::Max(Index - 1, 0)
357     Выходит из ближайшего цикла или switch — break;
359   Иначе
359     Если (FMath::IsNearlyEqual(Point.Focus, InFocus))
362       Записывает в Neighbors.NextIndex значение Index
363       Записывает в Neighbors.PreviousIndex значение Index
364       Выходит из ближайшего цикла или switch — break;
369 Если (Neighbors.PreviousIndex == INDEX_NONE && Neighbors.NextIndex == INDEX_NONE)
371   Записывает в Neighbors.NextIndex значение Container.Num() - 1
372   Записывает в Neighbors.PreviousIndex значение Container.Num() - 1
375 Возвращает Neighbors
```

<a id="sym-853582"></a>

## LensDataTableUtils::FindFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 379 · function

```
FPointNeighbors LensDataTableUtils::FindFocusCurves(float InZoom,TConstArrayView<Type> Container)
```

AST · строки 379–414

```
381 Объявляет — FPointNeighbors Neighbors;
382 Если (Container.Num() <= 0)
384   Возвращает Neighbors
387 Цикл — for (int32 Index = 0; Index < Container.Num(); ++Index)
389   Объявляет — const Type& Curve = Container[Index];
390   Если (Curve.Zoom > InZoom)
392     Записывает в Neighbors.NextIndex значение Index
393     Записывает в Neighbors.PreviousIndex значение FMath::Max(Index - 1, 0)
394     Выходит из ближайшего цикла или switch — break;
397   Если (FMath::IsNearlyEqual(Curve.Zoom, InZoom))
400     Записывает в Neighbors.NextIndex значение Index
401     Записывает в Neighbors.PreviousIndex значение Index
402     Выходит из ближайшего цикла или switch — break;
407 Если (Neighbors.PreviousIndex == INDEX_NONE && Neighbors.NextIndex == INDEX_NONE)
409   Записывает в Neighbors.NextIndex значение Container.Num() - 1
410   Записывает в Neighbors.PreviousIndex значение Container.Num() - 1
413 Возвращает Neighbors
```

<a id="sym-853583"></a>

## LensDataTableUtils::FindZoomPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 418 · function

```
FPointNeighbors LensDataTableUtils::FindZoomPoints(float InZoom,const TArray<Type> & Container)
```

AST · строки 418–452

```
420 Объявляет — FPointNeighbors Neighbors;
421 Если (Container.Num() <= 0)
423   Возвращает Neighbors
426 Цикл — for (int32 Index = 0; Index < Container.Num(); ++Index)
428   Объявляет — const Type& Point = Container[Index];
429   Если (Point.Zoom > InZoom)
431     Записывает в Neighbors.NextIndex значение Index
432     Записывает в Neighbors.PreviousIndex значение FMath::Max(Index - 1, 0)
433     Выходит из ближайшего цикла или switch — break;
435   Иначе
435     Если (FMath::IsNearlyEqual(Point.Zoom, InZoom))
438       Записывает в Neighbors.NextIndex значение Index
439       Записывает в Neighbors.PreviousIndex значение Index
440       Выходит из ближайшего цикла или switch — break;
445 Если (Neighbors.PreviousIndex == INDEX_NONE && Neighbors.NextIndex == INDEX_NONE)
447   Записывает в Neighbors.NextIndex значение Container.Num() - 1
448   Записывает в Neighbors.PreviousIndex значение Container.Num() - 1
451 Возвращает Neighbors
```

<a id="sym-853584"></a>

## LensDataTableUtils::GetPointValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 458 · function

```
bool LensDataTableUtils::GetPointValue(float InFocus,float InZoom,TConstArrayView<FocusPointType> Container,DataType & OutData)
```

AST · строки 458–485

```
460 Объявляет — const FPointNeighbors FocusNeighbors = FindFocusPoints(InFocus, Container);
462 Если (FocusNeighbors.PreviousIndex != FocusNeighbors.NextIndex)
464   Возвращает false
467 Если (FocusNeighbors.PreviousIndex == INDEX_NONE)
469   Возвращает false
472 Объявляет — const FPointNeighbors ZoomNeighbors = FindZoomPoints(InZoom, Container[FocusNeighbors.PreviousIndex].ZoomPoints);
474 Если (ZoomNeighbors.PreviousIndex != ZoomNeighbors.NextIndex)
476   Возвращает false
479 Если (ZoomNeighbors.PreviousIndex == INDEX_NONE)
481   Возвращает false
484 Возвращает Container[FocusNeighbors.PreviousIndex].GetValue(ZoomNeighbors.PreviousIndex, OutData)
```

<a id="sym-853585"></a>

## LensDataTableUtils::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 489 · function

```
int32 LensDataTableUtils::GetTotalPointNum(const TArray<FocusPointType> & Container)
```

AST · строки 489–499

```
491 Объявляет — int32 PointNum = 0;
493 Перебор — for (const FocusPointType& Point : Container)
495   Обновляет PointNum операцией += с Point.GetNumPoints()
498 Возвращает PointNum
```

<a id="sym-853586"></a>

## LensDataTableUtils::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/LensTableUtils.h, строка 502 · function

```
void LensDataTableUtils::BuildFocusCurves(const TArray<FocusPointType> & InPoints,TArray<FocusCurveType> & OutCurves)
```

AST · строки 502–543

```
504 Перебор — for (const FocusPointType& FocusPoint : InPoints)
506   Цикл — for (int32 Index = 0; Index < FocusPoint.GetNumPoints(); ++Index)
508     Объявляет — const float Zoom = FocusPoint.GetZoom(Index);
510     Объявляет — typename FocusPointType::PointType PointData;
511     Если (FocusPoint.GetPoint(Zoom, PointData))
513       Объявляет — int32 ExistingCurveIndex = 0;
514       Цикл — for (; ExistingCurveIndex < OutCurves.Num(); ++ExistingCurveIndex)
516         Объявляет — FocusCurveType& Curve = OutCurves[ExistingCurveIndex];
517         Если (FMath::IsNearlyEqual(Curve.Zoom, Zoom))
519           Вызывает Curve.AddPoint(FocusPoint.Focus, PointData)
520           Выходит из ближайшего цикла или switch — break;
523         Если (Zoom < Curve.Zoom)
525           Объявляет — FocusCurveType NewCurve;
526           Записывает в NewCurve.Zoom значение Zoom
527           Вызывает NewCurve.AddPoint(FocusPoint.Focus, PointData)
528           Вызывает OutCurves.Insert(NewCurve, ExistingCurveIndex)
529           Выходит из ближайшего цикла или switch — break;
533       Если (ExistingCurveIndex == OutCurves.Num())
535         Объявляет — FocusCurveType NewCurve;
536         Записывает в NewCurve.Zoom значение Zoom
537         Вызывает NewCurve.AddPoint(FocusPoint.Focus, PointData)
538         Вызывает OutCurves.Add(NewCurve)
```

<a id="sym-853587"></a>

## FNodalOffsetFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 11 · function

```
int32 FNodalOffsetFocusPoint::GetNumPoints() const
```

AST · строки 11–14

```
13 Возвращает LocationOffset[0].GetNumKeys()
```

<a id="sym-853588"></a>

## FNodalOffsetFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 16 · function

```
float FNodalOffsetFocusPoint::GetZoom(int32 Index) const
```

AST · строки 16–19

```
18 Возвращает LocationOffset[0].Keys[Index].Time
```

<a id="sym-853589"></a>

## FNodalOffsetFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 21 · function

```
bool FNodalOffsetFocusPoint::GetPoint(float InZoom,FNodalPointOffset & OutData,float InputTolerance) const
```

AST · строки 21–53

```
23 Цикл — for(int32 Index = 0; Index < LocationDimension; ++Index)
25   Объявляет — FKeyHandle Handle = LocationOffset[Index].FindKey(InZoom, InputTolerance);
26   Если (Handle != FKeyHandle::Invalid())
28     Записывает в OutData.LocationOffset[Index] значение LocationOffset[Index].GetKeyValue(Handle)
30   Иначе
32     Возвращает false
36 Объявляет — FRotator Rotator;
37 Цикл — for(int32 Index = 0; Index < RotationDimension; ++Index)
39   Объявляет — FKeyHandle Handle = RotationOffset[Index].FindKey(InZoom, InputTolerance);
40   Если (Handle != FKeyHandle::Invalid())
42     Вызывает Rotator.SetComponentForAxis(static_cast<EAxis::Type>(Index+1), RotationOffset[Index].GetKeyValue(Handle))
44   Иначе
46     Возвращает false
50 Записывает в OutData.RotationOffset значение Rotator.Quaternion()
52 Возвращает true
```

<a id="sym-853590"></a>

## FNodalOffsetFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 55 · function

```
bool FNodalOffsetFocusPoint::AddPoint(float InZoom,const FNodalPointOffset & InData,float InputTolerance,bool)
```

AST · строки 55–88

```
57 Цикл — for(int32 Index = 0; Index < LocationDimension; ++Index)
59   Объявляет — FKeyHandle Handle = LocationOffset[Index].FindKey(InZoom, InputTolerance);
60   Если (Handle != FKeyHandle::Invalid())
62     Вызывает LocationOffset[Index].SetKeyValue(Handle, InData.LocationOffset[Index])
64   Иначе
66     Записывает в Handle значение LocationOffset[Index].AddKey(InZoom, InData.LocationOffset[Index])
67     Вызывает LocationOffset[Index].SetKeyTangentMode(Handle, ERichCurveTangentMode::RCTM_Auto)
68     Вызывает LocationOffset[Index].SetKeyInterpMode(Handle, RCIM_Cubic)
72 Объявляет — const FRotator NewRotator = InData.RotationOffset.Rotator();
73 Цикл — for(int32 Index = 0; Index < RotationDimension; ++Index)
75   Объявляет — FKeyHandle Handle = RotationOffset[Index].FindKey(InZoom, InputTolerance);
76   Если (Handle != FKeyHandle::Invalid())
78     Вызывает RotationOffset[Index].SetKeyValue(Handle, NewRotator.GetComponentForAxis(static_cast<EAxis::Type>(Index+1)))
80   Иначе
82     Записывает в Handle значение RotationOffset[Index].AddKey(InZoom, NewRotator.GetComponentForAxis(static_cast<EAxis::Type>(Index+1)))
83     Вызывает RotationOffset[Index].SetKeyTangentMode(Handle, ERichCurveTangentMode::RCTM_Auto)
84     Вызывает RotationOffset[Index].SetKeyInterpMode(Handle, RCIM_Cubic)
87 Возвращает true
```

<a id="sym-853591"></a>

## FNodalOffsetFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 90 · function

```
bool FNodalOffsetFocusPoint::SetPoint(float InZoom,const FNodalPointOffset & InData,float InputTolerance)
```

AST · строки 90–119

```
92 Цикл — for(int32 Index = 0; Index < LocationDimension; ++Index)
94   Объявляет — FKeyHandle Handle = LocationOffset[Index].FindKey(InZoom, InputTolerance);
95   Если (Handle != FKeyHandle::Invalid())
97     Вызывает LocationOffset[Index].SetKeyValue(Handle, InData.LocationOffset[Index])
99   Иначе
101     Возвращает false
105 Объявляет — const FRotator NewRotator = InData.RotationOffset.Rotator();
106 Цикл — for(int32 Index = 0; Index < RotationDimension; ++Index)
108   Объявляет — FKeyHandle Handle = RotationOffset[Index].FindKey(InZoom, InputTolerance);
109   Если (Handle != FKeyHandle::Invalid())
111     Вызывает RotationOffset[Index].SetKeyValue(Handle, NewRotator.GetComponentForAxis(static_cast<EAxis::Type>(Index+1)))
113   Иначе
115     Возвращает false
118 Возвращает true
```

<a id="sym-853592"></a>

## FNodalOffsetFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 121 · function

```
void FNodalOffsetFocusPoint::RemovePoint(float InZoomValue)
```

AST · строки 121–140

```
123 Цикл — for(int32 Index = 0; Index < LocationDimension; ++Index)
125   Объявляет — const FKeyHandle KeyHandle = LocationOffset[Index].FindKey(InZoomValue);
126   Если (KeyHandle != FKeyHandle::Invalid())
128     Вызывает LocationOffset[Index].DeleteKey(KeyHandle)
132 Цикл — for(int32 Index = 0; Index < RotationDimension; ++Index)
134   Объявляет — const FKeyHandle KeyHandle = RotationOffset[Index].FindKey(InZoomValue);
135   Если (KeyHandle != FKeyHandle::Invalid())
137     Вызывает RotationOffset[Index].DeleteKey(KeyHandle)
```

<a id="sym-853593"></a>

## FNodalOffsetFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 142 · function

```
bool FNodalOffsetFocusPoint::IsEmpty() const
```

AST · строки 142–145

```
144 Возвращает LocationOffset[0].IsEmpty()
```

<a id="sym-853594"></a>

## FNodalOffsetFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 147 · function

```
const FRichCurve * FNodalOffsetFocusPoint::GetCurveForParameter(int32 InParameterIndex) const
```

AST · строки 147–167

```
149 Если (FNodalOffsetTable::FParameters::IsValidComposed(InParameterIndex))
151   Объявляет — int32 Parameter;
152   Объявляет — EAxis::Type Axis;
153   Вызывает FNodalOffsetTable::FParameters::Decompose(InParameterIndex, Parameter, Axis)
155   Если (Parameter == FNodalOffsetTable::FParameters::Location)
157     Возвращает &LocationOffset[Axis - 1]
160   Если (Parameter == FNodalOffsetTable::FParameters::Rotation)
162     Возвращает &RotationOffset[Axis - 1]
166 Возвращает nullptr
```

<a id="sym-853595"></a>

## FNodalOffsetFocusPoint::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 169 · function

```
FRichCurve * FNodalOffsetFocusPoint::GetCurveForParameter(int32 InParameterIndex)
```

AST · строки 169–172

```
171 Возвращает const_cast<FRichCurve*>(const_cast<const FNodalOffsetFocusPoint*>(this)->GetCurveForParameter(InParameterIndex))
```

<a id="sym-853596"></a>

## FNodalOffsetFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 174 · function

```
void FNodalOffsetFocusCurve::AddPoint(float InFocus,const FNodalPointOffset & InData,float InputTolerance)
```

AST · строки 174–186

```
176 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::LocationDimension; ++Index)
178   Вызывает AddPointToCurve(LocationOffset[Index], InFocus, InData.LocationOffset[Index], InputTolerance)
181 Объявляет — const FRotator NewRotator = InData.RotationOffset.Rotator();
182 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::RotationDimension; ++Index)
184   Вызывает AddPointToCurve(RotationOffset[Index], InFocus, NewRotator.GetComponentForAxis(static_cast<EAxis::Type>(Index+1)), InputTolerance)
```

<a id="sym-853597"></a>

## FNodalOffsetFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 188 · function

```
void FNodalOffsetFocusCurve::SetPoint(float InFocus,const FNodalPointOffset & InData,float InputTolerance)
```

AST · строки 188–200

```
190 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::LocationDimension; ++Index)
192   Вызывает SetPointInCurve(LocationOffset[Index], InFocus, InData.LocationOffset[Index], InputTolerance)
195 Объявляет — const FRotator NewRotator = InData.RotationOffset.Rotator();
196 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::RotationDimension; ++Index)
198   Вызывает SetPointInCurve(RotationOffset[Index], InFocus, NewRotator.GetComponentForAxis(static_cast<EAxis::Type>(Index+1)), InputTolerance)
```

<a id="sym-853598"></a>

## FNodalOffsetFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 202 · function

```
void FNodalOffsetFocusCurve::RemovePoint(float InFocus,float InputTolerance)
```

AST · строки 202–213

```
204 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::LocationDimension; ++Index)
206   Вызывает DeletePointFromCurve(LocationOffset[Index], InFocus, InputTolerance)
209 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::RotationDimension; ++Index)
211   Вызывает DeletePointFromCurve(RotationOffset[Index], InFocus, InputTolerance)
```

<a id="sym-853599"></a>

## FNodalOffsetFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 215 · function

```
void FNodalOffsetFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 215–226

```
217 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::LocationDimension; ++Index)
219   Вызывает ChangeFocusInCurve(LocationOffset[Index], InExistingFocus, InNewFocus, InputTolerance)
222 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::RotationDimension; ++Index)
224   Вызывает ChangeFocusInCurve(RotationOffset[Index], InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853600"></a>

## FNodalOffsetFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 228 · function

```
void FNodalOffsetFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance)
```

AST · строки 228–239

```
230 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::LocationDimension; ++Index)
232   Вызывает MergeFocusInCurve(LocationOffset[Index], InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance)
235 Цикл — for (int32 Index = 0; Index < FNodalOffsetFocusPoint::RotationDimension; ++Index)
237   Вызывает MergeFocusInCurve(RotationOffset[Index], InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance)
```

<a id="sym-853601"></a>

## FNodalOffsetFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 241 · function

```
bool FNodalOffsetFocusCurve::IsEmpty() const
```

AST · строки 241–244

```
243 Возвращает !LocationOffset[0].GetNumKeys()
```

<a id="sym-853602"></a>

## FNodalOffsetFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 246 · function

```
const FRichCurve * FNodalOffsetFocusCurve::GetCurveForParameter(int32 InParameterIndex) const
```

AST · строки 246–266

```
248 Если (FNodalOffsetTable::FParameters::IsValidComposed(InParameterIndex))
250   Объявляет — int32 Parameter;
251   Объявляет — EAxis::Type Axis;
252   Вызывает FNodalOffsetTable::FParameters::Decompose(InParameterIndex, Parameter, Axis)
254   Если (Parameter == FNodalOffsetTable::FParameters::Location)
256     Возвращает &LocationOffset[Axis - 1]
259   Если (Parameter == FNodalOffsetTable::FParameters::Rotation)
261     Возвращает &RotationOffset[Axis - 1]
265 Возвращает nullptr
```

<a id="sym-853603"></a>

## FNodalOffsetFocusCurve::GetCurveForParameter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 268 · function

```
FRichCurve * FNodalOffsetFocusCurve::GetCurveForParameter(int32 InParameterIndex)
```

AST · строки 268–271

```
270 Возвращает const_cast<FRichCurve*>(const_cast<const FNodalOffsetFocusCurve*>(this)->GetCurveForParameter(InParameterIndex))
```

<a id="sym-853604"></a>

## FNodalOffsetTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 273 · function

```
bool FNodalOffsetTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance) const
```

AST · строки 273–282

```
275 Объявляет — FNodalPointOffset NodalPointOffset;
276 Если (GetPoint(InFocus, InZoom, NodalPointOffset, InputTolerance))
278   Возвращает true
281 Возвращает false
```

<a id="sym-853605"></a>

## FNodalOffsetTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 284 · function

```
const FBaseFocusPoint * FNodalOffsetTable::GetBaseFocusPoint(int32 InIndex) const
```

AST · строки 284–292

```
286 Если (FocusPoints.IsValidIndex(InIndex))
288   Возвращает &FocusPoints[InIndex]
291 Возвращает nullptr
```

<a id="sym-853606"></a>

## FNodalOffsetTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 294 · function

```
TMap<ELensDataCategory,FLinkPointMetadata> FNodalOffsetTable::GetLinkedCategories() const
```

AST · строки 294–304

```
296 Объявляет — static TMap<ELensDataCategory, FLinkPointMetadata> LinkedToCategories = { {ELensDataCategory::Distortion, {false}}, {ELensDataCategory::Zoom, {false}}, {ELensDataCategory::STMap, {false}}, {ELensDataCategory::ImageCenter, {false}}, };
303 Возвращает LinkedToCategories
```

<a id="sym-853607"></a>

## FNodalOffsetTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 306 · function

```
int32 FNodalOffsetTable::GetTotalPointNum() const
```

Возвращает результат LensDataTableUtils::GetTotalPointNum с аргументами FocusPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает LensDataTableUtils::GetTotalPointNum(FocusPoints)
```

<a id="sym-853608"></a>

## FNodalOffsetTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 311 · function

```
UScriptStruct * FNodalOffsetTable::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает StaticStruct()
```

<a id="sym-853609"></a>

## FNodalOffsetTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 316 · function

```
bool FNodalOffsetTable::BuildParameterCurveAtFocus(float InFocus,int32 InParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 316–342

```
318 Если (!FParameters::IsValidComposed(InParameterIndex))
320   Возвращает false
323 Объявляет — int32 Parameter;
324 Объявляет — EAxis::Type Axis;
325 Вызывает FParameters::Decompose(InParameterIndex, Parameter, Axis)
327 Если (const FNodalOffsetFocusPoint* FocusPoint = GetFocusPoint(InFocus))
329   Если (Parameter == FParameters::Location)
331     Записывает в OutCurve значение FocusPoint->LocationOffset[Axis - 1]
333   Иначе
335     Записывает в OutCurve значение FocusPoint->RotationOffset[Axis - 1]
338   Возвращает true
341 Возвращает false
```

<a id="sym-853610"></a>

## FNodalOffsetTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 344 · function

```
bool FNodalOffsetTable::BuildParameterCurveAtZoom(float InZoom,int32 InParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 344–370

```
346 Если (!FParameters::IsValidComposed(InParameterIndex))
348   Возвращает false
351 Объявляет — int32 Parameter;
352 Объявляет — EAxis::Type Axis;
353 Вызывает FParameters::Decompose(InParameterIndex, Parameter, Axis)
355 Если (const FNodalOffsetFocusCurve* FocusCurve = GetFocusCurve(InZoom))
357   Если (Parameter == FParameters::Location)
359     Записывает в OutCurve значение FocusCurve->LocationOffset[Axis - 1]
361   Иначе
363     Записывает в OutCurve значение FocusCurve->RotationOffset[Axis - 1]
366   Возвращает true
369 Возвращает false
```

<a id="sym-853611"></a>

## FNodalOffsetTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 372 · function

```
void FNodalOffsetTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 372–392

```
374 Если (!FParameters::IsValidComposed(InParameterIndex))
376   Завершает вызов без значения
379 Если (FNodalOffsetFocusPoint* FocusPoint = GetFocusPoint(InFocus))
381   Вызывает CopyCurveKeys(InSourceCurve, *FocusPoint->GetCurveForParameter(InParameterIndex), InKeys)
382   Вызывает PropagateCurveValuesToCrossCurves(*FocusPoint->GetCurveForParameter(InParameterIndex), InFocus, [this, InParameterIndex](float InZoom)->FRichCurve* { if (FNodalOffsetFocusCurve* Curve = GetFocusCurve(InZoom)) { return Curve->GetCurveForParameter(InParameterIndex); } return nullptr; })
```

<a id="sym-853612"></a>

## FNodalOffsetTable::SetParameterCurveKeysAtFocus::__anon979daf470102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 383 · function

```
FRichCurve * FNodalOffsetTable::SetParameterCurveKeysAtFocus::__anon979daf470102(float InZoom)
```

Лямбда AST · строки 383–390

```
382 Захват лямбды — [this, InParameterIndex]
384 Если (FNodalOffsetFocusCurve* Curve = GetFocusCurve(InZoom))
386   Возвращает Curve->GetCurveForParameter(InParameterIndex)
389 Возвращает nullptr
```

<a id="sym-853613"></a>

## FNodalOffsetTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 394 · function

```
void FNodalOffsetTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 394–414

```
396 Если (!FParameters::IsValidComposed(InParameterIndex))
398   Завершает вызов без значения
401 Если (FNodalOffsetFocusCurve* FocusCurve = GetFocusCurve(InZoom))
403   Вызывает CopyCurveKeys(InSourceCurve, *FocusCurve->GetCurveForParameter(InParameterIndex), InKeys)
404   Вызывает PropagateCurveValuesToCrossCurves(*FocusCurve->GetCurveForParameter(InParameterIndex), InZoom, [this, InParameterIndex](float InFocus)->FRichCurve* { if (FNodalOffsetFocusPoint* Point = GetFocusPoint(InFocus)) { return Point->GetCurveForParameter(InParameterIndex); } return nullptr; })
```

<a id="sym-853614"></a>

## FNodalOffsetTable::SetParameterCurveKeysAtZoom::__anon979daf470202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 405 · function

```
FRichCurve * FNodalOffsetTable::SetParameterCurveKeysAtZoom::__anon979daf470202(float InFocus)
```

Лямбда AST · строки 405–412

```
404 Захват лямбды — [this, InParameterIndex]
406 Если (FNodalOffsetFocusPoint* Point = GetFocusPoint(InFocus))
408   Возвращает Point->GetCurveForParameter(InParameterIndex)
411 Возвращает nullptr
```

<a id="sym-853615"></a>

## FNodalOffsetTable::GetParameterValueLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 416 · function

```
FText FNodalOffsetTable::GetParameterValueLabel(int32 InParameterIndex) const
```

AST · строки 416–435

```
418 Если (!FParameters::IsValidComposed(InParameterIndex))
420   Возвращает FText()
423 Объявляет — int32 Parameter;
424 Объявляет — EAxis::Type Axis;
425 Вызывает FParameters::Decompose(InParameterIndex, Parameter, Axis)
427 Если (Parameter == FParameters::Location)
429   Возвращает NSLOCTEXT("FNodalOffsetTable", "LocationParameterValueLabel", "(cm)")
431 Иначе
433   Возвращает NSLOCTEXT("FNodalOffsetTable", "RotationParameterValueLabel", "(deg)")
```

<a id="sym-853616"></a>

## FNodalOffsetTable::GetParameterValueUnitLabel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 437 · function

```
FText FNodalOffsetTable::GetParameterValueUnitLabel(int32 InParameterIndex) const
```

AST · строки 437–456

```
439 Если (!FParameters::IsValidComposed(InParameterIndex))
441   Возвращает FText()
444 Объявляет — int32 Parameter;
445 Объявляет — EAxis::Type Axis;
446 Вызывает FParameters::Decompose(InParameterIndex, Parameter, Axis)
448 Если (Parameter == FParameters::Location)
450   Возвращает NSLOCTEXT("FNodalOffsetTable", "LocationParameterUnitLabel", "cm")
452 Иначе
454   Возвращает NSLOCTEXT("FNodalOffsetTable", "RotationParameterUnitLabel", "deg")
```

<a id="sym-853617"></a>

## FNodalOffsetTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 458 · function

```
const FNodalOffsetFocusPoint * FNodalOffsetTable::GetFocusPoint(float InFocus,float InputTolerance) const
```

AST · строки 458–461

```
460 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FNodalOffsetFocusPoint& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); })
```

<a id="sym-853618"></a>

## FNodalOffsetTable::GetFocusPoint::__anon979daf470302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 460 · function

```
FNodalOffsetTable::GetFocusPoint::__anon979daf470302(const FNodalOffsetFocusPoint& Point)
```

Лямбда AST · строки 460–460

```
460 Захват лямбды — [InFocus, InputTolerance]
460 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853619"></a>

## FNodalOffsetTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 463 · function

```
FNodalOffsetFocusPoint * FNodalOffsetTable::GetFocusPoint(float InFocus,float InputTolerance)
```

AST · строки 463–466

```
465 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FNodalOffsetFocusPoint& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); })
```

<a id="sym-853620"></a>

## FNodalOffsetTable::GetFocusPoint::__anon979daf470402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 465 · function

```
FNodalOffsetTable::GetFocusPoint::__anon979daf470402(const FNodalOffsetFocusPoint& Point)
```

Лямбда AST · строки 465–465

```
465 Захват лямбды — [InFocus, InputTolerance]
465 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853621"></a>

## FNodalOffsetTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 468 · function

```
const FNodalOffsetFocusCurve * FNodalOffsetTable::GetFocusCurve(float InZoom,float InputTolerance) const
```

AST · строки 468–471

```
470 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FNodalOffsetFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853622"></a>

## FNodalOffsetTable::GetFocusCurve::__anon979daf470502

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 470 · function

```
FNodalOffsetTable::GetFocusCurve::__anon979daf470502(const FNodalOffsetFocusCurve& Curve)
```

Лямбда AST · строки 470–470

```
470 Захват лямбды — [InZoom, InputTolerance]
470 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853623"></a>

## FNodalOffsetTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 473 · function

```
FNodalOffsetFocusCurve * FNodalOffsetTable::GetFocusCurve(float InZoom,float InputTolerance)
```

AST · строки 473–476

```
475 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FNodalOffsetFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853624"></a>

## FNodalOffsetTable::GetFocusCurve::__anon979daf470602

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 475 · function

```
FNodalOffsetTable::GetFocusCurve::__anon979daf470602(const FNodalOffsetFocusCurve& Curve)
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — [InZoom, InputTolerance]
475 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853625"></a>

## FNodalOffsetTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 478 · function

```
TConstArrayView<FNodalOffsetFocusPoint> FNodalOffsetTable::GetFocusPoints() const
```

AST · строки 478–481

```
480 Возвращает FocusPoints
```

<a id="sym-853626"></a>

## FNodalOffsetTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 483 · function

```
TArray<FNodalOffsetFocusPoint> & FNodalOffsetTable::GetFocusPoints()
```

Границы Ctags · строки 483–486

```
485 Возвращает FocusPoints
```

<a id="sym-853627"></a>

## FNodalOffsetTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 488 · function

```
TConstArrayView<FNodalOffsetFocusCurve> FNodalOffsetTable::GetFocusCurves() const
```

AST · строки 488–491

```
490 Возвращает FocusCurves
```

<a id="sym-853628"></a>

## FNodalOffsetTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 493 · function

```
TArray<FNodalOffsetFocusCurve> & FNodalOffsetTable::GetFocusCurves()
```

Границы Ctags · строки 493–496

```
495 Возвращает FocusCurves
```

<a id="sym-853629"></a>

## FNodalOffsetTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 498 · function

```
void FNodalOffsetTable::ForEachPoint(FFocusPointCallback InCallback) const
```

AST · строки 498–504

```
500 Перебор — for (const FNodalOffsetFocusPoint& Point : FocusPoints)
502   Вызывает InCallback(Point)
```

<a id="sym-853630"></a>

## FNodalOffsetTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 506 · function

```
void FNodalOffsetTable::RemoveFocusPoint(float InFocus)
```

AST · строки 506–510

```
508 Вызывает LensDataTableUtils::RemoveFocusPoint(FocusPoints, InFocus)
509 Вызывает LensDataTableUtils::RemoveFocusFromFocusCurves(FocusCurves, InFocus)
```

<a id="sym-853631"></a>

## FNodalOffsetTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 512 · function

```
bool FNodalOffsetTable::HasFocusPoint(float InFocus,float InputTolerance) const
```

Возвращает результат DoesFocusPointExists с аргументами InFocus, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает DoesFocusPointExists(InFocus, InputTolerance)
```

<a id="sym-853632"></a>

## FNodalOffsetTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 517 · function

```
void FNodalOffsetTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 517–521

```
519 Вызывает LensDataTableUtils::ChangeFocusPoint(FocusPoints, InExistingFocus, InNewFocus, InputTolerance)
520 Вызывает LensDataTableUtils::ChangeFocusInFocusCurves(FocusCurves, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853633"></a>

## FNodalOffsetTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 523 · function

```
void FNodalOffsetTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance)
```

AST · строки 523–527

```
525 Вызывает LensDataTableUtils::MergeFocusPoint(FocusPoints, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
526 Вызывает LensDataTableUtils::MergeFocusInFocusCurves(FocusCurves, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
```

<a id="sym-853634"></a>

## FNodalOffsetTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 529 · function

```
void FNodalOffsetTable::RemoveZoomPoint(float InFocus,float InZoom)
```

AST · строки 529–533

```
531 Вызывает LensDataTableUtils::RemoveZoomPoint(FocusPoints, InFocus, InZoom)
532 Вызывает LensDataTableUtils::RemoveZoomFromFocusCurves(FocusCurves, InFocus, InZoom)
```

<a id="sym-853635"></a>

## FNodalOffsetTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 535 · function

```
bool FNodalOffsetTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance)
```

Возвращает результат DoesZoomPointExists с аргументами InFocus, InZoom, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает DoesZoomPointExists(InFocus, InZoom, InputTolerance)
```

<a id="sym-853636"></a>

## FNodalOffsetTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 540 · function

```
void FNodalOffsetTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance)
```

AST · строки 540–551

```
542 Вызывает LensDataTableUtils::ChangeZoomPoint(FocusPoints, InFocus, InExistingZoom, InNewZoom, InputTolerance)
544 Объявляет — FNodalPointOffset Data;
545 Если (!GetPoint(InFocus, InNewZoom, Data, InputTolerance))
547   Завершает вызов без значения
550 Вызывает LensDataTableUtils::ChangeZoomInFocusCurves(FocusCurves, InFocus, InExistingZoom, InNewZoom, Data, InputTolerance)
```

<a id="sym-853637"></a>

## FNodalOffsetTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 553 · function

```
bool FNodalOffsetTable::DoesFocusPointExists(float InFocus,float InputTolerance) const
```

AST · строки 553–561

```
555 Если (GetFocusPoint(InFocus, InputTolerance) != nullptr)
557   Возвращает true
560 Возвращает false
```

<a id="sym-853638"></a>

## FNodalOffsetTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 563 · function

```
bool FNodalOffsetTable::AddPoint(float InFocus,float InZoom,const FNodalPointOffset & InData,float InputTolerance,bool bIsCalibrationPoint)
```

AST · строки 563–572

```
565 Если (!LensDataTableUtils::AddPoint(FocusPoints, InFocus, InZoom, InData, InputTolerance, bIsCalibrationPoint))
567   Возвращает false
570 Вызывает LensDataTableUtils::AddPointToFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
571 Возвращает true
```

<a id="sym-853639"></a>

## FNodalOffsetTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 574 · function

```
bool FNodalOffsetTable::GetPoint(const float InFocus,const float InZoom,FNodalPointOffset & OutData,float InputTolerance) const
```

AST · строки 574–588

```
576 Если (const FNodalOffsetFocusPoint* NodalOffsetFocusPoint = GetFocusPoint(InFocus, InputTolerance))
578   Объявляет — FNodalPointOffset NodalPointOffset;
579   Если (NodalOffsetFocusPoint->GetPoint(InZoom, NodalPointOffset, InputTolerance))
582     Записывает в OutData значение NodalPointOffset
583     Возвращает true
587 Возвращает false
```

<a id="sym-853640"></a>

## FNodalOffsetTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 590 · function

```
bool FNodalOffsetTable::SetPoint(float InFocus,float InZoom,const FNodalPointOffset & InData,float InputTolerance)
```

AST · строки 590–600

```
592 Если (!LensDataTableUtils::SetPoint(*this, InFocus, InZoom, InData, InputTolerance))
594   Возвращает false
597 Вызывает LensDataTableUtils::SetPointInFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
599 Возвращает true
```

<a id="sym-853641"></a>

## FNodalOffsetTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/NodalOffsetTable.cpp, строка 602 · function

```
void FNodalOffsetTable::BuildFocusCurves()
```

AST · строки 602–607

```
605 Вызывает FocusCurves.Empty()
606 Вызывает LensDataTableUtils::BuildFocusCurves(FocusPoints, FocusCurves)
```

<a id="sym-853642"></a>

## FSTMapFocusPoint::GetNumPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 11 · function

```
int32 FSTMapFocusPoint::GetNumPoints() const
```

Возвращает результат MapBlendingCurve.GetNumKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает MapBlendingCurve.GetNumKeys()
```

<a id="sym-853643"></a>

## FSTMapFocusPoint::GetZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 16 · function

```
float FSTMapFocusPoint::GetZoom(int32 Index) const
```

AST · строки 16–19

```
18 Возвращает MapBlendingCurve.Keys[Index].Time
```

<a id="sym-853644"></a>

## FSTMapFocusPoint::GetZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 21 · function

```
const FSTMapZoomPoint * FSTMapFocusPoint::GetZoomPoint(float InZoom) const
```

AST · строки 21–24

```
23 Возвращает ZoomPoints.FindByPredicate([InZoom](const FSTMapZoomPoint& Point) { return FMath::IsNearlyEqual(Point.Zoom, InZoom); })
```

<a id="sym-853645"></a>

## FSTMapFocusPoint::GetZoomPoint::__anon55d730170102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 23 · function

```
FSTMapFocusPoint::GetZoomPoint::__anon55d730170102(const FSTMapZoomPoint& Point)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [InZoom]
23 Возвращает FMath::IsNearlyEqual(Point.Zoom, InZoom)
```

<a id="sym-853646"></a>

## FSTMapFocusPoint::GetZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 26 · function

```
FSTMapZoomPoint * FSTMapFocusPoint::GetZoomPoint(float InZoom)
```

AST · строки 26–29

```
28 Возвращает ZoomPoints.FindByPredicate([InZoom](const FSTMapZoomPoint& Point) { return FMath::IsNearlyEqual(Point.Zoom, InZoom); })
```

<a id="sym-853647"></a>

## FSTMapFocusPoint::GetZoomPoint::__anon55d730170202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 28 · function

```
FSTMapFocusPoint::GetZoomPoint::__anon55d730170202(const FSTMapZoomPoint& Point)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [InZoom]
28 Возвращает FMath::IsNearlyEqual(Point.Zoom, InZoom)
```

<a id="sym-853648"></a>

## FSTMapFocusPoint::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 31 · function

```
bool FSTMapFocusPoint::GetPoint(float InZoom,FSTMapInfo & OutData,float) const
```

AST · строки 31–40

```
33 Если (const FSTMapZoomPoint* STMapZoomPoint = GetZoomPoint(InZoom))
35   Записывает в OutData значение STMapZoomPoint->STMapInfo
36   Возвращает true
39 Возвращает false
```

<a id="sym-853649"></a>

## FSTMapFocusPoint::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 42 · function

```
bool FSTMapFocusPoint::AddPoint(float InZoom,const FSTMapInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

AST · строки 42–75

```
44 Объявляет — const FKeyHandle Handle = MapBlendingCurve.FindKey(InZoom, InputTolerance);
45 Если (Handle != FKeyHandle::Invalid())
47   Объявляет — const int32 PointIndex = MapBlendingCurve.GetIndexSafe(Handle);
48   Если (ensure(ZoomPoints.IsValidIndex(PointIndex)))
51     Записывает в ZoomPoints[PointIndex].STMapInfo значение InData
52     Записывает в ZoomPoints[PointIndex].DerivedDistortionData.bIsDirty значение true
54   Иначе
56     Возвращает false
59 Иначе
62   Объявляет — const FKeyHandle NewKeyHandle = MapBlendingCurve.AddKey(InZoom, InZoom);
63   Вызывает MapBlendingCurve.SetKeyTangentMode(NewKeyHandle, ERichCurveTangentMode::RCTM_Auto)
64   Вызывает MapBlendingCurve.SetKeyInterpMode(NewKeyHandle, RCIM_Cubic)
66   Объявляет — const int32 KeyIndex = MapBlendingCurve.GetIndexSafe(NewKeyHandle);
67   Объявляет — FSTMapZoomPoint NewZoomPoint;
68   Записывает в NewZoomPoint.Zoom значение InZoom
69   Записывает в NewZoomPoint.STMapInfo значение InData
70   Записывает в NewZoomPoint.bIsCalibrationPoint значение bIsCalibrationPoint
71   Вызывает ZoomPoints.Insert(MoveTemp(NewZoomPoint), KeyIndex)
74 Возвращает true
```

<a id="sym-853650"></a>

## FSTMapFocusPoint::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 77 · function

```
bool FSTMapFocusPoint::SetPoint(float InZoom,const FSTMapInfo & InData,float InputTolerance)
```

AST · строки 77–93

```
79 Объявляет — const FKeyHandle Handle = MapBlendingCurve.FindKey(InZoom, InputTolerance);
80 Если (Handle != FKeyHandle::Invalid())
82   Объявляет — const int32 PointIndex = MapBlendingCurve.GetIndexSafe(Handle);
83   Если (ensure(ZoomPoints.IsValidIndex(PointIndex)))
86     Записывает в ZoomPoints[PointIndex].STMapInfo значение InData
87     Записывает в ZoomPoints[PointIndex].DerivedDistortionData.bIsDirty значение true
88     Возвращает true
92 Возвращает false
```

<a id="sym-853651"></a>

## FSTMapFocusPoint::IsCalibrationPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 95 · function

```
bool FSTMapFocusPoint::IsCalibrationPoint(float InZoom,float InputTolerance)
```

AST · строки 95–108

```
97 Объявляет — const FKeyHandle Handle = MapBlendingCurve.FindKey(InZoom, InputTolerance);
98 Если (Handle != FKeyHandle::Invalid())
100   Объявляет — const int32 PointIndex = MapBlendingCurve.GetIndexSafe(Handle);
101   Если (ensure(ZoomPoints.IsValidIndex(PointIndex)))
103     Возвращает ZoomPoints[PointIndex].bIsCalibrationPoint
107 Возвращает false
```

<a id="sym-853652"></a>

## FSTMapFocusPoint::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 110 · function

```
void FSTMapFocusPoint::RemovePoint(float InZoomValue)
```

AST · строки 110–123

```
112 Объявляет — const int32 FoundIndex = ZoomPoints.IndexOfByPredicate([InZoomValue](const FSTMapZoomPoint& Point) { return FMath::IsNearlyEqual(Point.Zoom, InZoomValue); });
113 Если (FoundIndex != INDEX_NONE)
115   Вызывает ZoomPoints.RemoveAt(FoundIndex)
118 Объявляет — const FKeyHandle KeyHandle = MapBlendingCurve.FindKey(InZoomValue);
119 Если (KeyHandle != FKeyHandle::Invalid())
121   Вызывает MapBlendingCurve.DeleteKey(KeyHandle)
```

<a id="sym-853653"></a>

## FSTMapFocusPoint::RemovePoint::__anon55d730170302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 112 · function

```
FSTMapFocusPoint::RemovePoint::__anon55d730170302(const FSTMapZoomPoint& Point)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [InZoomValue]
112 Возвращает FMath::IsNearlyEqual(Point.Zoom, InZoomValue)
```

<a id="sym-853654"></a>

## FSTMapFocusPoint::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 125 · function

```
bool FSTMapFocusPoint::IsEmpty() const
```

Возвращает результат MapBlendingCurve.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает MapBlendingCurve.IsEmpty()
```

<a id="sym-853655"></a>

## FSTMapFocusCurve::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 130 · function

```
void FSTMapFocusCurve::AddPoint(float InFocus,const FSTMapInfo & InData,float InputTolerance)
```

Передаёт управление AddPointToCurve с аргументами MapBlendingCurve, InFocus, InFocus, InputTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает AddPointToCurve(MapBlendingCurve, InFocus, InFocus, InputTolerance)
```

<a id="sym-853656"></a>

## FSTMapFocusCurve::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 135 · function

```
void FSTMapFocusCurve::SetPoint(float InFocus,const FSTMapInfo & InData,float InputTolerance)
```

AST · строки 135–138

```
136 Пустое тело функции.
```

<a id="sym-853657"></a>

## FSTMapFocusCurve::RemovePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 140 · function

```
void FSTMapFocusCurve::RemovePoint(float InFocus,float InputTolerance)
```

Передаёт управление DeletePointFromCurve с аргументами MapBlendingCurve, InFocus, InputTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает DeletePointFromCurve(MapBlendingCurve, InFocus, InputTolerance)
```

<a id="sym-853658"></a>

## FSTMapFocusCurve::ChangeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 145 · function

```
void FSTMapFocusCurve::ChangeFocus(float InExistingFocus,float InNewFocus,float InputTolerance)
```

Передаёт управление ChangeFocusInCurve с аргументами MapBlendingCurve, InExistingFocus, InNewFocus, InputTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает ChangeFocusInCurve(MapBlendingCurve, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853659"></a>

## FSTMapFocusCurve::MergeFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 150 · function

```
void FSTMapFocusCurve::MergeFocus(float InExistingFocus,float InNewFocus,bool bReplaceExisting,float InputTolerance)
```

Передаёт управление MergeFocusInCurve с аргументами MapBlendingCurve, InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает MergeFocusInCurve(MapBlendingCurve, InExistingFocus, InNewFocus, bReplaceExisting, InputTolerance)
```

<a id="sym-853660"></a>

## FSTMapFocusCurve::IsEmpty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 155 · function

```
bool FSTMapFocusCurve::IsEmpty() const
```

AST · строки 155–158

```
157 Возвращает !MapBlendingCurve.GetNumKeys()
```

<a id="sym-853661"></a>

## FSTMapTable::ForEachPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 160 · function

```
void FSTMapTable::ForEachPoint(FFocusPointCallback InCallback) const
```

AST · строки 160–166

```
162 Перебор — for (const FSTMapFocusPoint& Point : FocusPoints)
164   Вызывает InCallback(Point)
```

<a id="sym-853662"></a>

## FSTMapTable::DoesFocusPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 168 · function

```
bool FSTMapTable::DoesFocusPointExists(float InFocus,float InputTolerance) const
```

AST · строки 168–176

```
170 Если (GetFocusPoint(InFocus, InputTolerance) != nullptr)
172   Возвращает true
175 Возвращает false
```

<a id="sym-853663"></a>

## FSTMapTable::DoesZoomPointExists

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 178 · function

```
bool FSTMapTable::DoesZoomPointExists(float InFocus,float InZoom,float InputTolerance) const
```

AST · строки 178–187

```
180 Объявляет — FSTMapInfo STMapInfo;
181 Если (GetPoint(InFocus, InZoom, STMapInfo, InputTolerance))
183   Возвращает true
186 Возвращает false
```

<a id="sym-853664"></a>

## FSTMapTable::GetBaseFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 189 · function

```
const FBaseFocusPoint * FSTMapTable::GetBaseFocusPoint(int32 InIndex) const
```

AST · строки 189–197

```
191 Если (FocusPoints.IsValidIndex(InIndex))
193   Возвращает &FocusPoints[InIndex]
196 Возвращает nullptr
```

<a id="sym-853665"></a>

## FSTMapTable::GetTotalPointNum

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 199 · function

```
int32 FSTMapTable::GetTotalPointNum() const
```

Возвращает результат LensDataTableUtils::GetTotalPointNum с аргументами FocusPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает LensDataTableUtils::GetTotalPointNum(FocusPoints)
```

<a id="sym-853666"></a>

## FSTMapTable::GetScriptStruct

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 204 · function

```
UScriptStruct * FSTMapTable::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает StaticStruct()
```

<a id="sym-853667"></a>

## FSTMapTable::BuildParameterCurveAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 209 · function

```
bool FSTMapTable::BuildParameterCurveAtFocus(float InFocus,int32 InParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 209–218

```
211 Если (const FSTMapFocusPoint* FocusPoint = GetFocusPoint(InFocus))
213   Записывает в OutCurve значение FocusPoint->MapBlendingCurve
214   Возвращает true
217 Возвращает false
```

<a id="sym-853668"></a>

## FSTMapTable::BuildParameterCurveAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 220 · function

```
bool FSTMapTable::BuildParameterCurveAtZoom(float InZoom,int32 InParameterIndex,FRichCurve & OutCurve) const
```

AST · строки 220–229

```
222 Если (const FSTMapFocusCurve* FocusCurve = GetFocusCurve(InZoom))
224   Записывает в OutCurve значение FocusCurve->MapBlendingCurve
225   Возвращает true
228 Возвращает false
```

<a id="sym-853669"></a>

## FSTMapTable::SetParameterCurveKeysAtFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 231 · function

```
void FSTMapTable::SetParameterCurveKeysAtFocus(float InFocus,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 231–237

```
233 Если (FSTMapFocusPoint* FocusPoint = GetFocusPoint(InFocus))
235   Вызывает CopyCurveKeys(InSourceCurve, FocusPoint->MapBlendingCurve, InKeys)
```

<a id="sym-853670"></a>

## FSTMapTable::SetParameterCurveKeysAtZoom

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 239 · function

```
void FSTMapTable::SetParameterCurveKeysAtZoom(float InZoom,int32 InParameterIndex,const FRichCurve & InSourceCurve,TArrayView<const FKeyHandle> InKeys)
```

AST · строки 239–245

```
241 Если (FSTMapFocusCurve* FocusCurve = GetFocusCurve(InZoom))
243   Вызывает CopyCurveKeys(InSourceCurve, FocusCurve->MapBlendingCurve, InKeys)
```

<a id="sym-853671"></a>

## FSTMapTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 247 · function

```
const FSTMapFocusPoint * FSTMapTable::GetFocusPoint(float InFocus,float InputTolerance) const
```

AST · строки 247–250

```
249 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FSTMapFocusPoint& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); })
```

<a id="sym-853672"></a>

## FSTMapTable::GetFocusPoint::__anon55d730170402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 249 · function

```
FSTMapTable::GetFocusPoint::__anon55d730170402(const FSTMapFocusPoint& Point)
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [InFocus, InputTolerance]
249 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853673"></a>

## FSTMapTable::GetFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 252 · function

```
FSTMapFocusPoint * FSTMapTable::GetFocusPoint(float InFocus,float InputTolerance)
```

AST · строки 252–255

```
254 Возвращает FocusPoints.FindByPredicate([InFocus, InputTolerance](const FSTMapFocusPoint& Point) { return FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance); })
```

<a id="sym-853674"></a>

## FSTMapTable::GetFocusPoint::__anon55d730170502

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 254 · function

```
FSTMapTable::GetFocusPoint::__anon55d730170502(const FSTMapFocusPoint& Point)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — [InFocus, InputTolerance]
254 Возвращает FMath::IsNearlyEqual(Point.Focus, InFocus, InputTolerance)
```

<a id="sym-853675"></a>

## FSTMapTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 257 · function

```
const FSTMapFocusCurve * FSTMapTable::GetFocusCurve(float InZoom,float InputTolerance) const
```

AST · строки 257–260

```
259 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FSTMapFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853676"></a>

## FSTMapTable::GetFocusCurve::__anon55d730170602

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 259 · function

```
FSTMapTable::GetFocusCurve::__anon55d730170602(const FSTMapFocusCurve& Curve)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [InZoom, InputTolerance]
259 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853677"></a>

## FSTMapTable::GetFocusCurve

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 262 · function

```
FSTMapFocusCurve * FSTMapTable::GetFocusCurve(float InZoom,float InputTolerance)
```

AST · строки 262–265

```
264 Возвращает FocusCurves.FindByPredicate([InZoom, InputTolerance](const FSTMapFocusCurve& Curve) { return FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance); })
```

<a id="sym-853678"></a>

## FSTMapTable::GetFocusCurve::__anon55d730170702

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 264 · function

```
FSTMapTable::GetFocusCurve::__anon55d730170702(const FSTMapFocusCurve& Curve)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [InZoom, InputTolerance]
264 Возвращает FMath::IsNearlyEqual(Curve.Zoom, InZoom, InputTolerance)
```

<a id="sym-853679"></a>

## FSTMapTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 267 · function

```
TConstArrayView<FSTMapFocusPoint> FSTMapTable::GetFocusPoints() const
```

AST · строки 267–270

```
269 Возвращает FocusPoints
```

<a id="sym-853680"></a>

## FSTMapTable::GetFocusPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 272 · function

```
TArrayView<FSTMapFocusPoint> FSTMapTable::GetFocusPoints()
```

AST · строки 272–275

```
274 Возвращает FocusPoints
```

<a id="sym-853681"></a>

## FSTMapTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 277 · function

```
TConstArrayView<FSTMapFocusCurve> FSTMapTable::GetFocusCurves() const
```

AST · строки 277–280

```
279 Возвращает FocusCurves
```

<a id="sym-853682"></a>

## FSTMapTable::GetFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 282 · function

```
TArray<FSTMapFocusCurve> & FSTMapTable::GetFocusCurves()
```

Границы Ctags · строки 282–285

```
284 Возвращает FocusCurves
```

<a id="sym-853683"></a>

## FSTMapTable::RemoveFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 287 · function

```
void FSTMapTable::RemoveFocusPoint(float InFocus)
```

AST · строки 287–291

```
289 Вызывает LensDataTableUtils::RemoveFocusPoint(FocusPoints, InFocus)
290 Вызывает LensDataTableUtils::RemoveFocusFromFocusCurves(FocusCurves, InFocus)
```

<a id="sym-853684"></a>

## FSTMapTable::HasFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 293 · function

```
bool FSTMapTable::HasFocusPoint(float InFocus,float InputTolerance) const
```

Возвращает результат DoesFocusPointExists с аргументами InFocus, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает DoesFocusPointExists(InFocus, InputTolerance)
```

<a id="sym-853685"></a>

## FSTMapTable::ChangeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 298 · function

```
void FSTMapTable::ChangeFocusPoint(float InExistingFocus,float InNewFocus,float InputTolerance)
```

AST · строки 298–302

```
300 Вызывает LensDataTableUtils::ChangeFocusPoint(FocusPoints, InExistingFocus, InNewFocus, InputTolerance)
301 Вызывает LensDataTableUtils::ChangeFocusInFocusCurves(FocusCurves, InExistingFocus, InNewFocus, InputTolerance)
```

<a id="sym-853686"></a>

## FSTMapTable::MergeFocusPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 304 · function

```
void FSTMapTable::MergeFocusPoint(float InSrcFocus,float InDestFocus,bool bReplaceExistingZoomPoints,float InputTolerance)
```

AST · строки 304–308

```
306 Вызывает LensDataTableUtils::MergeFocusPoint(FocusPoints, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
307 Вызывает LensDataTableUtils::MergeFocusInFocusCurves(FocusCurves, InSrcFocus, InDestFocus, bReplaceExistingZoomPoints, InputTolerance)
```

<a id="sym-853687"></a>

## FSTMapTable::RemoveZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 310 · function

```
void FSTMapTable::RemoveZoomPoint(float InFocus,float InZoom)
```

AST · строки 310–314

```
312 Вызывает LensDataTableUtils::RemoveZoomPoint(FocusPoints, InFocus, InZoom)
313 Вызывает LensDataTableUtils::RemoveZoomFromFocusCurves(FocusCurves, InFocus, InZoom)
```

<a id="sym-853688"></a>

## FSTMapTable::HasZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 316 · function

```
bool FSTMapTable::HasZoomPoint(float InFocus,float InZoom,float InputTolerance)
```

Возвращает результат DoesZoomPointExists с аргументами InFocus, InZoom, InputTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает DoesZoomPointExists(InFocus, InZoom, InputTolerance)
```

<a id="sym-853689"></a>

## FSTMapTable::ChangeZoomPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 321 · function

```
void FSTMapTable::ChangeZoomPoint(float InFocus,float InExistingZoom,float InNewZoom,float InputTolerance)
```

AST · строки 321–332

```
323 Вызывает LensDataTableUtils::ChangeZoomPoint(FocusPoints, InFocus, InExistingZoom, InNewZoom, InputTolerance)
325 Объявляет — FSTMapInfo Data;
326 Если (!GetPoint(InFocus, InNewZoom, Data, InputTolerance))
328   Завершает вызов без значения
331 Вызывает LensDataTableUtils::ChangeZoomInFocusCurves(FocusCurves, InFocus, InExistingZoom, InNewZoom, Data, InputTolerance)
```

<a id="sym-853690"></a>

## FSTMapTable::GetLinkedCategories

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 334 · function

```
TMap<ELensDataCategory,FLinkPointMetadata> FSTMapTable::GetLinkedCategories() const
```

AST · строки 334–343

```
336 Объявляет — static TMap<ELensDataCategory, FLinkPointMetadata> LinkedToCategories = { {ELensDataCategory::Zoom, {true}}, {ELensDataCategory::ImageCenter, {true}}, {ELensDataCategory::NodalOffset, {false}}, };
342 Возвращает LinkedToCategories
```

<a id="sym-853691"></a>

## FSTMapTable::AddPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 345 · function

```
bool FSTMapTable::AddPoint(float InFocus,float InZoom,const FSTMapInfo & InData,float InputTolerance,bool bIsCalibrationPoint)
```

AST · строки 345–355

```
348 Если (!LensDataTableUtils::AddPoint(FocusPoints, InFocus, InZoom, InData, InputTolerance, bIsCalibrationPoint))
350   Возвращает false
353 Вызывает LensDataTableUtils::AddPointToFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
354 Возвращает true
```

<a id="sym-853692"></a>

## FSTMapTable::GetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 357 · function

```
bool FSTMapTable::GetPoint(const float InFocus,const float InZoom,FSTMapInfo & OutData,float InputTolerance) const
```

AST · строки 357–371

```
359 Если (const FSTMapFocusPoint* STMapFocusPoint = GetFocusPoint(InFocus, InputTolerance))
361   Объявляет — FSTMapInfo SMapInfo;
362   Если (STMapFocusPoint->GetPoint(InZoom, SMapInfo, InputTolerance))
365     Записывает в OutData значение SMapInfo
366     Возвращает true
370 Возвращает false
```

<a id="sym-853693"></a>

## FSTMapTable::SetPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 373 · function

```
bool FSTMapTable::SetPoint(float InFocus,float InZoom,const FSTMapInfo & InData,float InputTolerance)
```

AST · строки 373–383

```
375 Если (!LensDataTableUtils::SetPoint(*this, InFocus, InZoom, InData, InputTolerance))
377   Возвращает false
380 Вызывает LensDataTableUtils::SetPointInFocusCurve(FocusCurves, InFocus, InZoom, InData, InputTolerance)
382 Возвращает true
```

<a id="sym-853694"></a>

## FSTMapTable::BuildFocusCurves

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tables/STMapTable.cpp, строка 385 · function

```
void FSTMapTable::BuildFocusCurves()
```

AST · строки 385–390

```
388 Вызывает FocusCurves.Empty()
389 Вызывает LensDataTableUtils::BuildFocusCurves(FocusPoints, FocusCurves)
```

<a id="sym-853695"></a>

## CameraCalibrationTestUtil::FLensData::FLensData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 40 · prototype

```
CameraCalibrationTestUtil::FLensData::FLensData()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-853696"></a>

## CameraCalibrationTestUtil::FLensData::FLensData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 41 · function

```
CameraCalibrationTestUtil::FLensData::FLensData(float InFocus,float InZoom,FDistortionInfo InDistortionInfo,FImageCenterInfo InImageCenter,FFocalLengthInfo InFocalLength)
```

AST · строки 41–47

```
42 Инициализирует — : Focus(InFocus) , Zoom(InZoom) , Distortion(InDistortionInfo) , ImageCenter(InImageCenter) , FocalLength(InFocalLength)
47 Пустое тело функции.
```

<a id="sym-853697"></a>

## CameraCalibrationTestUtil::GetFirstWorld

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 91 · function

```
UWorld * CameraCalibrationTestUtil::GetFirstWorld()
```

AST · строки 91–119

```
93 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
95   Ветка препроцессора — #if WITH_EDITOR
96     Если (GIsEditor)
98       Если (Context.WorldType == EWorldType::Editor)
100         Возвращает Context.World()
103     Иначе
105       Если (Context.World() != nullptr)
107         Возвращает Context.World()
110     Ветка препроцессора — #else
111       Если (Context.World() != nullptr)
113         Возвращает Context.World()
118 Возвращает nullptr
```

<a id="sym-853698"></a>

## CameraCalibrationTestUtil::SafeGetNumberFromJson

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 122 · function

```
bool CameraCalibrationTestUtil::SafeGetNumberFromJson(const TSharedPtr<FJsonObject> & JsonObj,const FString & FieldName,float & OutValue,float DefaultValue=0.0f)
```

AST · строки 122–143

```
124 Если (!JsonObj.IsValid())
126   Вызывает UE_LOGF(LogTemp, Warning, "Invalid JSON object when getting field '%ls'", *FieldName)
127   Записывает в OutValue значение DefaultValue
128   Возвращает false
131 Объявляет — double TempValue;
132 Если (JsonObj->TryGetNumberField(FieldName, TempValue))
134   Записывает в OutValue значение static_cast<float>(TempValue)
135   Возвращает true
137 Иначе
139   Вызывает UE_LOGF(LogTemp, Warning, "Field '%ls' is not a valid number in JSON, using default value %f", *FieldName, DefaultValue)
140   Записывает в OutValue значение DefaultValue
141   Возвращает false
```

<a id="sym-853699"></a>

## CameraCalibrationTestUtil::SafeGetNumberFromJsonValue

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 146 · function

```
bool CameraCalibrationTestUtil::SafeGetNumberFromJsonValue(const TSharedPtr<FJsonValue> & JsonValue,float & OutValue,float DefaultValue=0.0f)
```

AST · строки 146–167

```
148 Если (!JsonValue.IsValid())
150   Вызывает UE_LOGF(LogTemp, Warning, "Invalid JSON value when parsing number")
151   Записывает в OutValue значение DefaultValue
152   Возвращает false
155 Объявляет — double TempValue;
156 Если (JsonValue->TryGetNumber(TempValue))
158   Записывает в OutValue значение static_cast<float>(TempValue)
159   Возвращает true
161 Иначе
163   Вызывает UE_LOGF(LogTemp, Warning, "JSON value is not a valid number, using default value %f", DefaultValue)
164   Записывает в OutValue значение DefaultValue
165   Возвращает false
```

<a id="sym-853700"></a>

## CameraCalibrationTestUtil::GetTestReferenceFilePath

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 170 · function

```
FString CameraCalibrationTestUtil::GetTestReferenceFilePath(const FString & TestName)
```

AST · строки 170–180

```
172 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("CameraCalibrationCore"));
173 Если (!Plugin.IsValid())
175   Возвращает FString()
178 Объявляет — FString PluginDir = Plugin->GetBaseDir();
179 Возвращает PluginDir / TEXT("Tests") / TEXT("References") / (TestName + TEXT(".json"))
```

<a id="sym-853701"></a>

## CameraCalibrationTestUtil::SaveTestReference

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 184 · function

```
bool CameraCalibrationTestUtil::SaveTestReference(const FString & TestName,const FString & SectionName,TConstArrayView<T> Values)
```

AST · строки 184–246

```
186 Объявляет — FString FilePath = GetTestReferenceFilePath(TestName);
187 Если (FilePath.IsEmpty())
189   Возвращает false
193 Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(FilePath), true)
197 Объявляет — TSharedPtr<FJsonObject> RootObject;
198 Объявляет — FString ExistingContent;
200 Если (FFileHelper::LoadFileToString(ExistingContent, *FilePath))
202   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ExistingContent);
203   Вызывает FJsonSerializer::Deserialize(Reader, RootObject)
206 Если (!RootObject.IsValid())
208   Записывает в RootObject значение MakeShareable(new FJsonObject)
213 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonValues;
215 Перебор — for (const T& Value : Values)
217   Если (std::is_same_v<T, float> || std::is_same_v<T, double>)
219     Вызывает JsonValues.Add(MakeShareable(new FJsonValueNumber(Value)))
221   Иначе
221     Если (std::is_same_v<T, FVector2D::FReal>)
223       Вызывает JsonValues.Add(MakeShareable(new FJsonValueNumber(static_cast<double>(Value))))
227 Вызывает RootObject->SetArrayField(SectionName, JsonValues)
231 Объявляет — FString OutputString;
232 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
234 Вызывает FJsonSerializer::Serialize(RootObject.ToSharedRef(), Writer)
236 Если (FFileHelper::SaveStringToFile(OutputString, *FilePath))
238   Вызывает UE_LOGF(LogTemp, Log, "Saved test reference data to: %ls", *FilePath)
239   Возвращает true
241 Иначе
243   Вызывает UE_LOGF(LogTemp, Error, "Failed to save test reference data to: %ls", *FilePath)
244   Возвращает false
```

<a id="sym-853702"></a>

## CameraCalibrationTestUtil::LoadTestReference

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 250 · function

```
bool CameraCalibrationTestUtil::LoadTestReference(const FString & TestName,const FString & SectionName,TArray<T> & OutValues)
```

AST · строки 250–315

```
252 Объявляет — FString FilePath = GetTestReferenceFilePath(TestName);
254 Если (FilePath.IsEmpty())
256   Возвращает false
259 Объявляет — FString FileContent;
261 Если (!FFileHelper::LoadFileToString(FileContent, *FilePath))
263   Возвращает false
266 Объявляет — TSharedPtr<FJsonObject> RootObject;
267 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContent);
269 Если (!FJsonSerializer::Deserialize(Reader, RootObject) || !RootObject.IsValid())
271   Возвращает false
274 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonValues;
276 Если (!RootObject->TryGetArrayField(SectionName, JsonValues))
278   Возвращает false
281 Вызывает OutValues.Empty()
283 Перебор — for (const TSharedPtr<FJsonValue>& JsonValue : *JsonValues)
285   Если (std::is_same_v<T, float>)
287     Объявляет — double DoubleValue;
289     Если (JsonValue->TryGetNumber(DoubleValue))
291       Вызывает OutValues.Add(static_cast<float>(DoubleValue))
294   Иначе
294     Если (std::is_same_v<T, double>)
296       Объявляет — double DoubleValue;
298       Если (JsonValue->TryGetNumber(DoubleValue))
300         Вызывает OutValues.Add(DoubleValue)
303     Иначе
303       Если (std::is_same_v<T, FVector2D::FReal>)
305         Объявляет — double DoubleValue;
307         Если (JsonValue->TryGetNumber(DoubleValue))
309           Вызывает OutValues.Add(static_cast<FVector2D::FReal>(DoubleValue))
314 Возвращает OutValues.Num() > 0
```

<a id="sym-853703"></a>

## CameraCalibrationTestUtil::LensDataToJson

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 319 · function

```
TSharedPtr<FJsonObject> CameraCalibrationTestUtil::LensDataToJson(const FLensData & LensData)
```

AST · строки 319–352

```
321 Объявляет — TSharedPtr<FJsonObject> LensDataObj = MakeShareable(new FJsonObject);
322 Вызывает LensDataObj->SetNumberField(TEXT("focus"), LensData.Focus)
323 Вызывает LensDataObj->SetNumberField(TEXT("zoom"), LensData.Zoom)
326 Объявляет — TSharedPtr<FJsonObject> DistortionObj = MakeShareable(new FJsonObject);
327 Объявляет — TArray<TSharedPtr<FJsonValue>> DistortionParams;
328 Перебор — for (float Param : LensData.Distortion.Parameters)
330   Вызывает DistortionParams.Add(MakeShareable(new FJsonValueNumber(Param)))
332 Вызывает DistortionObj->SetArrayField(TEXT("parameters"), DistortionParams)
333 Вызывает LensDataObj->SetObjectField(TEXT("distortion"), DistortionObj)
336 Объявляет — TSharedPtr<FJsonObject> ImageCenterObj = MakeShareable(new FJsonObject);
337 Объявляет — TSharedPtr<FJsonObject> PrincipalPointObj = MakeShareable(new FJsonObject);
338 Вызывает PrincipalPointObj->SetNumberField(TEXT("x"), LensData.ImageCenter.PrincipalPoint.X)
339 Вызывает PrincipalPointObj->SetNumberField(TEXT("y"), LensData.ImageCenter.PrincipalPoint.Y)
340 Вызывает ImageCenterObj->SetObjectField(TEXT("principalPoint"), PrincipalPointObj)
341 Вызывает LensDataObj->SetObjectField(TEXT("imageCenter"), ImageCenterObj)
344 Объявляет — TSharedPtr<FJsonObject> FocalLengthObj = MakeShareable(new FJsonObject);
345 Объявляет — TSharedPtr<FJsonObject> FxFyObj = MakeShareable(new FJsonObject);
346 Вызывает FxFyObj->SetNumberField(TEXT("x"), LensData.FocalLength.FxFy.X)
347 Вызывает FxFyObj->SetNumberField(TEXT("y"), LensData.FocalLength.FxFy.Y)
348 Вызывает FocalLengthObj->SetObjectField(TEXT("fxFy"), FxFyObj)
349 Вызывает LensDataObj->SetObjectField(TEXT("focalLength"), FocalLengthObj)
351 Возвращает LensDataObj
```

<a id="sym-853704"></a>

## CameraCalibrationTestUtil::JsonToLensData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 355 · function

```
FLensData CameraCalibrationTestUtil::JsonToLensData(const TSharedPtr<FJsonObject> & JsonObj)
```

AST · строки 355–415

```
357 Объявляет — FLensData LensData;
358 Вызывает SafeGetNumberFromJson(JsonObj, TEXT("focus"), LensData.Focus)
359 Вызывает SafeGetNumberFromJson(JsonObj, TEXT("zoom"), LensData.Zoom)
362 Объявляет — const TSharedPtr<FJsonObject>* DistortionObj;
363 Если (JsonObj->TryGetObjectField(TEXT("distortion"), DistortionObj))
365   Объявляет — const TArray<TSharedPtr<FJsonValue>>* DistortionParams;
366   Если ((*DistortionObj)->TryGetArrayField(TEXT("parameters"), DistortionParams))
368     Перебор — for (const TSharedPtr<FJsonValue>& Param : *DistortionParams)
370       Объявляет — float ParamValue;
371       Если (SafeGetNumberFromJsonValue(Param, ParamValue))
373         Вызывает LensData.Distortion.Parameters.Add(ParamValue)
375       Иначе
378         Вызывает LensData.Distortion.Parameters.Add(0.0f)
385 Объявляет — const TSharedPtr<FJsonObject>* ImageCenterObj;
386 Если (JsonObj->TryGetObjectField(TEXT("imageCenter"), ImageCenterObj))
388   Объявляет — const TSharedPtr<FJsonObject>* PrincipalPointObj;
389   Если ((*ImageCenterObj)->TryGetObjectField(TEXT("principalPoint"), PrincipalPointObj))
391     Объявляет — float X, Y;
392     Вызывает SafeGetNumberFromJson(*PrincipalPointObj, TEXT("x"), X)
393     Вызывает SafeGetNumberFromJson(*PrincipalPointObj, TEXT("y"), Y)
394     Записывает в LensData.ImageCenter.PrincipalPoint.X значение X
395     Записывает в LensData.ImageCenter.PrincipalPoint.Y значение Y
400 Объявляет — const TSharedPtr<FJsonObject>* FocalLengthObj;
401 Если (JsonObj->TryGetObjectField(TEXT("focalLength"), FocalLengthObj))
403   Объявляет — const TSharedPtr<FJsonObject>* FxFyObj;
404   Если ((*FocalLengthObj)->TryGetObjectField(TEXT("fxFy"), FxFyObj))
406     Объявляет — float X, Y;
407     Вызывает SafeGetNumberFromJson(*FxFyObj, TEXT("x"), X)
408     Вызывает SafeGetNumberFromJson(*FxFyObj, TEXT("y"), Y)
409     Записывает в LensData.FocalLength.FxFy.X значение X
410     Записывает в LensData.FocalLength.FxFy.Y значение Y
414 Возвращает LensData
```

<a id="sym-853705"></a>

## CameraCalibrationTestUtil::SaveTestSuite

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 418 · function

```
bool CameraCalibrationTestUtil::SaveTestSuite(const FString & TestName,const FTestSuite & TestSuite)
```

AST · строки 418–487

```
420 Объявляет — FString FilePath = GetTestReferenceFilePath(TestName);
421 Если (FilePath.IsEmpty())
423   Возвращает false
427 Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(FilePath), true)
430 Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShareable(new FJsonObject);
431 Вызывает RootObject->SetStringField(TEXT("suiteName"), TestSuite.SuiteName)
434 Объявляет — TArray<TSharedPtr<FJsonValue>> CalibrationDataArray;
435 Перебор — for (const FLensData& LensData : TestSuite.CalibrationData)
437   Вызывает CalibrationDataArray.Add(MakeShareable(new FJsonValueObject(LensDataToJson(LensData))))
439 Вызывает RootObject->SetArrayField(TEXT("calibrationData"), CalibrationDataArray)
441 Объявляет — TArray<TSharedPtr<FJsonValue>> TestCaseArray;
442 Перебор — for (const FTestCase& TestCase : TestSuite.TestCases)
444   Объявляет — TSharedPtr<FJsonObject> TestCaseObj = MakeShareable(new FJsonObject);
445   Вызывает TestCaseObj->SetStringField(TEXT("name"), TestCase.Name)
446   Вызывает TestCaseObj->SetNumberField(TEXT("focus"), TestCase.Focus)
447   Вызывает TestCaseObj->SetNumberField(TEXT("zoom"), TestCase.Zoom)
448   Вызывает TestCaseObj->SetStringField(TEXT("dataType"), TestCase.DataType)
449   Вызывает TestCaseObj->SetStringField(TEXT("evaluationMethod"), TestCase.EvaluationMethod)
452   Объявляет — auto FloatArrayToJson = [](const TArray<float>& FloatArray) -> TArray<TSharedPtr<FJsonValue>> { TArray<TSharedPtr<FJsonValue>> JsonArray; for (float Value : FloatArray) { JsonArray.Add(MakeShareable(new FJsonValueNumber(Value))); } return JsonArray; };
464   Вызывает TestCaseObj->SetArrayField(TEXT("expectedResult"), FloatArrayToJson(TestCase.ExpectedResult))
466   Вызывает TestCaseArray.Add(MakeShareable(new FJsonValueObject(TestCaseObj)))
469 Вызывает RootObject->SetArrayField(TEXT("testCases"), TestCaseArray)
473 Объявляет — FString OutputString;
474 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
475 Вызывает FJsonSerializer::Serialize(RootObject.ToSharedRef(), Writer)
477 Если (FFileHelper::SaveStringToFile(OutputString, *FilePath))
479   Вызывает UE_LOGF(LogTemp, Log, "Saved test suite to: %ls", *FilePath)
480   Возвращает true
482 Иначе
484   Вызывает UE_LOGF(LogTemp, Error, "Failed to save test suite to: %ls", *FilePath)
485   Возвращает false
```

<a id="sym-853706"></a>

## CameraCalibrationTestUtil::SaveTestSuite::__anon67b12bdd0102

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 453 · function

```
TArray<TSharedPtr<FJsonValue>> CameraCalibrationTestUtil::SaveTestSuite::__anon67b12bdd0102(const TArray<float>& FloatArray)
```

Лямбда AST · строки 453–460

```
452 Захват лямбды — []
454 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonArray;
455 Перебор — for (float Value : FloatArray)
457   Вызывает JsonArray.Add(MakeShareable(new FJsonValueNumber(Value)))
459 Возвращает JsonArray
```

<a id="sym-853707"></a>

## CameraCalibrationTestUtil::LoadTestSuite

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 490 · function

```
bool CameraCalibrationTestUtil::LoadTestSuite(const FString & TestName,FTestSuite & OutTestSuite)
```

AST · строки 490–579

```
492 Объявляет — FString FilePath = GetTestReferenceFilePath(TestName);
493 Если (FilePath.IsEmpty())
495   Возвращает false
498 Объявляет — FString FileContent;
499 Если (!FFileHelper::LoadFileToString(FileContent, *FilePath))
501   Возвращает false
504 Объявляет — TSharedPtr<FJsonObject> RootObject;
505 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContent);
506 Если (!FJsonSerializer::Deserialize(Reader, RootObject) || !RootObject.IsValid())
508   Возвращает false
512 Записывает в OutTestSuite.SuiteName значение RootObject->GetStringField(TEXT("suiteName"))
515 Объявляет — const TArray<TSharedPtr<FJsonValue>>* CalibrationDataArray;
516 Если (RootObject->TryGetArrayField(TEXT("calibrationData"), CalibrationDataArray))
518   Вызывает OutTestSuite.CalibrationData.Empty()
519   Перебор — for (const TSharedPtr<FJsonValue>& CalibrationValue : *CalibrationDataArray)
521     Объявляет — const TSharedPtr<FJsonObject>* CalibrationObj;
522     Если (CalibrationValue->TryGetObject(CalibrationObj))
524       Вызывает OutTestSuite.CalibrationData.Add(JsonToLensData(*CalibrationObj))
530 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TestCaseArray;
531 Если (!RootObject->TryGetArrayField(TEXT("testCases"), TestCaseArray))
533   Возвращает false
537 Объявляет — auto JsonArrayToFloatArray = [](const TArray<TSharedPtr<FJsonValue>>& JsonArray, TArray<float>& OutArray) { OutArray.Empty(); for (const TSharedPtr<FJsonValue>& JsonValue : JsonArray) { double DoubleValue; if (JsonValue->TryGetNumber(DoubleValue)) { OutArray.Add(static_cast<float>(DoubleValue)); } } };
550 Вызывает OutTestSuite.TestCases.Empty()
552 Перебор — for (const TSharedPtr<FJsonValue>& JsonValue : *TestCaseArray)
554   Объявляет — const TSharedPtr<FJsonObject>* TestCaseObj;
555   Если (!JsonValue->TryGetObject(TestCaseObj))
557     Переходит к следующей итерации — continue;
560   Объявляет — FTestCase TestCase;
561   Записывает в TestCase.Name значение (*TestCaseObj)->GetStringField(TEXT("name"))
562   Вызывает SafeGetNumberFromJson(*TestCaseObj, TEXT("focus"), TestCase.Focus)
563   Вызывает SafeGetNumberFromJson(*TestCaseObj, TEXT("zoom"), TestCase.Zoom)
564   Записывает в TestCase.DataType значение (*TestCaseObj)->GetStringField(TEXT("dataType"))
565   Записывает в TestCase.EvaluationMethod значение (*TestCaseObj)->GetStringField(TEXT("evaluationMethod"))
569   Объявляет — const TArray<TSharedPtr<FJsonValue>>* SourceArray;
570   Если ((*TestCaseObj)->TryGetArrayField(TEXT("expectedResult"), SourceArray))
572     Вызывает JsonArrayToFloatArray(*SourceArray, TestCase.ExpectedResult)
575   Вызывает OutTestSuite.TestCases.Add(TestCase)
578 Возвращает OutTestSuite.TestCases.Num() > 0
```

<a id="sym-853708"></a>

## CameraCalibrationTestUtil::LoadTestSuite::__anon67b12bdd0202

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 538 · function

```
CameraCalibrationTestUtil::LoadTestSuite::__anon67b12bdd0202(const TArray<TSharedPtr<FJsonValue>>& JsonArray, TArray<float>& OutArray)
```

Лямбда AST · строки 538–548

```
537 Захват лямбды — []
539 Вызывает OutArray.Empty()
540 Перебор — for (const TSharedPtr<FJsonValue>& JsonValue : JsonArray)
542   Объявляет — double DoubleValue;
543   Если (JsonValue->TryGetNumber(DoubleValue))
545     Вызывает OutArray.Add(static_cast<float>(DoubleValue))
```

<a id="sym-853709"></a>

## CameraCalibrationTestUtil::ExecuteTestCase

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 582 · function

```
void CameraCalibrationTestUtil::ExecuteTestCase(FAutomationTestBase & Test,const FTestCase & TestCase,const TArray<float> & ActualResult)
```

AST · строки 582–591

```
584 Вызывает Test.TestEqual(FString::Printf(TEXT("%s array size"), *TestCase.Name), ActualResult.Num(), TestCase.ExpectedResult.Num())
586 Объявляет — int32 NumToCheck = FMath::Min(ActualResult.Num(), TestCase.ExpectedResult.Num());
587 Цикл — for (int32 Index = 0; Index < NumToCheck; ++Index)
589   Вызывает Test.TestEqual(FString::Printf(TEXT("%s[%d]"), *TestCase.Name, Index), ActualResult[Index], TestCase.ExpectedResult[Index])
```

<a id="sym-853710"></a>

## CameraCalibrationTestUtil::BuildLensFileFromCalibrationData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 594 · function

```
ULensFile * CameraCalibrationTestUtil::BuildLensFileFromCalibrationData(const TArray<FLensData> & CalibrationData)
```

AST · строки 594–624

```
596 Объявляет — ULensFile* LensFile = NewObject<ULensFile>();
597 Если (!LensFile)
599   Возвращает nullptr
603 Записывает в LensFile->LensInfo.SensorDimensions значение FVector2D(36.0f, 20.25f)
606 Перебор — for (const FLensData& Data : CalibrationData)
609   Вызывает LensFile->DistortionTable.AddPoint(Data.Focus, Data.Zoom, Data.Distortion, 0.0f, true)
612   Вызывает LensFile->ImageCenterTable.AddPoint(Data.Focus, Data.Zoom, Data.ImageCenter, 0.0f, true)
615   Вызывает LensFile->FocalLengthTable.AddPoint(Data.Focus, Data.Zoom, Data.FocalLength, 0.0f, true)
619 Вызывает LensFile->DistortionTable.BuildFocusCurves()
620 Вызывает LensFile->ImageCenterTable.BuildFocusCurves()
621 Вызывает LensFile->FocalLengthTable.BuildFocusCurves()
623 Возвращает LensFile
```

<a id="sym-853711"></a>

## CameraCalibrationTestUtil::RunTestSuite

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 628 · function

```
void CameraCalibrationTestUtil::RunTestSuite(FAutomationTestBase & Test,const FString & TestName,ULensFile * ExternalLensFile,USphericalLensDistortionModelHandler * Handler)
```

AST · строки 628–709

```
630 Объявляет — FTestSuite TestSuite;
631 Если (!LoadTestSuite(TestName, TestSuite))
633   Вызывает Test.AddError(FString::Printf(TEXT("Failed to load test suite: %s. Run with CameraCalibrationCore.GenerateTestReferences=1 to generate test definitions."), *TestName))
634   Завершает вызов без значения
638 Объявляет — ULensFile* LensFile = nullptr;
639 Если (TestSuite.CalibrationData.Num() > 0)
641   Записывает в LensFile значение BuildLensFileFromCalibrationData(TestSuite.CalibrationData)
642   Если (!LensFile)
644     Вызывает Test.AddError(FString::Printf(TEXT("Failed to build LensFile from calibration data for test suite: %s"), *TestName))
645     Завершает вызов без значения
647   Вызывает Test.AddInfo(FString::Printf(TEXT("Built LensFile from %d calibration points for complete test isolation"), TestSuite.CalibrationData.Num()))
649 Иначе
652   Записывает в LensFile значение ExternalLensFile
653   Если (!LensFile)
655     Вызывает Test.AddError(FString::Printf(TEXT("No calibration data found in test suite and no external LensFile provided: %s"), *TestName))
656     Завершает вызов без значения
660 Вызывает UE_LOGF(LogTemp, Log, "Running test suite '%ls' with %d test cases", *TestSuite.SuiteName, TestSuite.TestCases.Num())
662 Перебор — for (const FTestCase& TestCase : TestSuite.TestCases)
664   Объявляет — TArray<float> ActualResult;
667   Если (TestCase.DataType == TEXT("Distortion"))
669     Объявляет — FDistortionInfo DistortionInfo;
670     Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(DistortionInfo.Parameters)
671     Вызывает LensFile->EvaluateDistortionParameters(TestCase.Focus, TestCase.Zoom, DistortionInfo)
672     Записывает в ActualResult значение DistortionInfo.Parameters
674     Если (TestCase.EvaluationMethod == TEXT("Handler") && Handler)
676       Вызывает LensFile->EvaluateDistortionData(TestCase.Focus, TestCase.Zoom, LensFile->LensInfo.SensorDimensions, Handler)
677       Записывает в ActualResult значение Handler->GetCurrentDistortionState().DistortionInfo.Parameters
680   Иначе
680     Если (TestCase.DataType == TEXT("ImageCenter"))
682       Объявляет — FImageCenterInfo ImageCenter;
683       Вызывает LensFile->EvaluateImageCenterParameters(TestCase.Focus, TestCase.Zoom, ImageCenter)
684       Записывает в ActualResult значение {static_cast<float>(ImageCenter.PrincipalPoint.X), static_cast<float>(ImageCenter.PrincipalPoint.Y)}
686       Если (TestCase.EvaluationMethod == TEXT("Handler") && Handler)
688         Вызывает LensFile->EvaluateDistortionData(TestCase.Focus, TestCase.Zoom, LensFile->LensInfo.SensorDimensions, Handler)
689         Объявляет — const FVector2D& HandlerCenter = Handler->GetCurrentDistortionState().ImageCenter.PrincipalPoint;
690         Записывает в ActualResult значение {static_cast<float>(HandlerCenter.X), static_cast<float>(HandlerCenter.Y)}
693     Иначе
693       Если (TestCase.DataType == TEXT("FocalLength"))
695         Объявляет — FFocalLengthInfo FocalLength;
696         Вызывает LensFile->EvaluateFocalLength(TestCase.Focus, TestCase.Zoom, FocalLength)
697         Записывает в ActualResult значение {static_cast<float>(FocalLength.FxFy.X), static_cast<float>(FocalLength.FxFy.Y)}
699         Если (TestCase.EvaluationMethod == TEXT("Handler") && Handler)
701           Вызывает LensFile->EvaluateDistortionData(TestCase.Focus, TestCase.Zoom, LensFile->LensInfo.SensorDimensions, Handler)
702           Объявляет — const FVector2D& HandlerFocal = Handler->GetCurrentDistortionState().FocalLengthInfo.FxFy;
703           Записывает в ActualResult значение {static_cast<float>(HandlerFocal.X), static_cast<float>(HandlerFocal.Y)}
707   Вызывает ExecuteTestCase(Test, TestCase, ActualResult)
```

<a id="sym-853712"></a>

## CameraCalibrationTestUtil::CreateTestCase

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 712 · function

```
FTestCase CameraCalibrationTestUtil::CreateTestCase(const FString & Name,float Focus,float Zoom,const FString & DataType,const FString & EvaluationMethod,const TArray<float> & ActualResult)
```

AST · строки 712–722

```
714 Объявляет — FTestCase TestCase;
715 Записывает в TestCase.Name значение Name
716 Записывает в TestCase.Focus значение Focus
717 Записывает в TestCase.Zoom значение Zoom
718 Записывает в TestCase.DataType значение DataType
719 Записывает в TestCase.EvaluationMethod значение EvaluationMethod
720 Записывает в TestCase.ExpectedResult значение ActualResult
721 Возвращает TestCase
```

<a id="sym-853713"></a>

## CameraCalibrationTestUtil::GenerateTestSuite

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 725 · function

```
void CameraCalibrationTestUtil::GenerateTestSuite(FAutomationTestBase & Test,const FString & TestName,ULensFile * LensFile,USphericalLensDistortionModelHandler * Handler,const TArray<FLensData> & InputData)
```

AST · строки 725–1009

```
727 Объявляет — FTestSuite TestSuite;
728 Записывает в TestSuite.SuiteName значение TestName
729 Записывает в TestSuite.CalibrationData значение InputData
732 Объявляет — const FLensData& Input0 = InputData[0];
733 Объявляет — const FLensData& Input1 = InputData[1];
734 Объявляет — const FLensData& Input2 = InputData[2];
735 Объявляет — const FLensData& Input3 = InputData[3];
738 Цикл — for (int32 InputIndex = 0; InputIndex < InputData.Num(); ++InputIndex)
740   Объявляет — const FLensData& Input = InputData[InputIndex];
743   Объявляет — FDistortionInfo EvaluatedDistortion;
744   Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(EvaluatedDistortion.Parameters)
745   Объявляет — FImageCenterInfo EvaluatedImageCenter;
746   Объявляет — FFocalLengthInfo EvaluatedFocalLength;
748   Вызывает LensFile->EvaluateDistortionParameters(Input.Focus, Input.Zoom, EvaluatedDistortion)
749   Вызывает LensFile->EvaluateImageCenterParameters(Input.Focus, Input.Zoom, EvaluatedImageCenter)
750   Вызывает LensFile->EvaluateFocalLength(Input.Focus, Input.Zoom, EvaluatedFocalLength)
751   Вызывает LensFile->EvaluateDistortionData(Input.Focus, Input.Zoom, LensFile->LensInfo.SensorDimensions, Handler)
754   Вызывает TestSuite.TestCases.Add(CreateTestCase( FString::Printf(TEXT("ExactCorner_Distortion_Focus%d_Zoom%d"), (int32)(Input.Focus * 10), (int32)(Input.Zoom * 10)), Input.Focus, Input.Zoom, TEXT("Distortion"), TEXT("LensFile"), EvaluatedDistortion.Parameters ))
760   Вызывает TestSuite.TestCases.Add(CreateTestCase( FString::Printf(TEXT("ExactCorner_ImageCenter_Focus%d_Zoom%d"), (int32)(Input.Focus * 10), (int32)(Input.Zoom * 10)), Input.Focus, Input.Zoom, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(EvaluatedImageCenter.PrincipalPoint.X), static_cast<float>(EvaluatedImageCenter.PrincipalPoint.Y)} ))
766   Вызывает TestSuite.TestCases.Add(CreateTestCase( FString::Printf(TEXT("ExactCorner_FocalLength_Focus%d_Zoom%d"), (int32)(Input.Focus * 10), (int32)(Input.Zoom * 10)), Input.Focus, Input.Zoom, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(EvaluatedFocalLength.FxFy.X), static_cast<float>(EvaluatedFocalLength.FxFy.Y)} ))
773   Вызывает TestSuite.TestCases.Add(CreateTestCase( FString::Printf(TEXT("ExactCorner_HandlerDistortion_Focus%d_Zoom%d"), (int32)(Input.Focus * 10), (int32)(Input.Zoom * 10)), Input.Focus, Input.Zoom, TEXT("Distortion"), TEXT("Handler"), Handler->GetCurrentDistortionState().DistortionInfo.Parameters ))
781 Объявляет — FDistortionInfo BlendedDistortion;
782 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
783 Объявляет — FImageCenterInfo BlendedImageCenter;
784 Объявляет — FFocalLengthInfo BlendedFocalLength;
787 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
788 Вызывает LensFile->EvaluateDistortionParameters(Input0.Focus, 0.25f, BlendedDistortion)
789 Вызывает LensFile->EvaluateImageCenterParameters(Input0.Focus, 0.25f, BlendedImageCenter)
790 Вызывает LensFile->EvaluateFocalLength(Input0.Focus, 0.25f, BlendedFocalLength)
792 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_Distortion_Focus0_Zoom025"), Input0.Focus, 0.25f, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
798 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_ImageCenter_Focus0_Zoom025"), Input0.Focus, 0.25f, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
807 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
808 Вызывает LensFile->EvaluateDistortionParameters(Input0.Focus, 0.75f, BlendedDistortion)
809 Вызывает LensFile->EvaluateImageCenterParameters(Input0.Focus, 0.75f, BlendedImageCenter)
810 Вызывает LensFile->EvaluateFocalLength(Input0.Focus, 0.75f, BlendedFocalLength)
812 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_Distortion_Focus0_Zoom075"), Input0.Focus, 0.75f, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
818 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_ImageCenter_Focus0_Zoom075"), Input0.Focus, 0.75f, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
824 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_FocalLength_Focus0_Zoom075"), Input0.Focus, 0.75f, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(BlendedFocalLength.FxFy.X), static_cast<float>(BlendedFocalLength.FxFy.Y)} ))
831 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
832 Вызывает LensFile->EvaluateDistortionParameters(Input2.Focus, 0.25f, BlendedDistortion)
833 Вызывает LensFile->EvaluateImageCenterParameters(Input2.Focus, 0.25f, BlendedImageCenter)
834 Вызывает LensFile->EvaluateFocalLength(Input2.Focus, 0.25f, BlendedFocalLength)
836 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_Distortion_Focus1_Zoom025"), Input2.Focus, 0.25f, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
842 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_ImageCenter_Focus1_Zoom025"), Input2.Focus, 0.25f, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
848 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_FocalLength_Focus1_Zoom025"), Input2.Focus, 0.25f, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(BlendedFocalLength.FxFy.X), static_cast<float>(BlendedFocalLength.FxFy.Y)} ))
857 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
858 Вызывает LensFile->EvaluateDistortionParameters(0.25f, Input0.Zoom, BlendedDistortion)
859 Вызывает LensFile->EvaluateImageCenterParameters(0.25f, Input0.Zoom, BlendedImageCenter)
860 Вызывает LensFile->EvaluateFocalLength(0.25f, Input0.Zoom, BlendedFocalLength)
862 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_Distortion_Focus025_Zoom0"), 0.25f, Input0.Zoom, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
868 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_ImageCenter_Focus025_Zoom0"), 0.25f, Input0.Zoom, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
874 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_FocalLength_Focus025_Zoom0"), 0.25f, Input0.Zoom, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(BlendedFocalLength.FxFy.X), static_cast<float>(BlendedFocalLength.FxFy.Y)} ))
881 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
882 Вызывает LensFile->EvaluateDistortionParameters(0.75f, Input1.Zoom, BlendedDistortion)
883 Вызывает LensFile->EvaluateImageCenterParameters(0.75f, Input1.Zoom, BlendedImageCenter)
884 Вызывает LensFile->EvaluateFocalLength(0.75f, Input1.Zoom, BlendedFocalLength)
886 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_Distortion_Focus075_Zoom1"), 0.75f, Input1.Zoom, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
892 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_ImageCenter_Focus075_Zoom1"), 0.75f, Input1.Zoom, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
898 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("SingleCurve_FocalLength_Focus075_Zoom1"), 0.75f, Input1.Zoom, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(BlendedFocalLength.FxFy.X), static_cast<float>(BlendedFocalLength.FxFy.Y)} ))
905 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
906 Вызывает LensFile->EvaluateDistortionParameters(0.25f, 0.25f, BlendedDistortion)
907 Вызывает LensFile->EvaluateImageCenterParameters(0.25f, 0.25f, BlendedImageCenter)
908 Вызывает LensFile->EvaluateFocalLength(0.25f, 0.25f, BlendedFocalLength)
910 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_Distortion_Focus025_Zoom025"), 0.25f, 0.25f, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
916 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_ImageCenter_Focus025_Zoom025"), 0.25f, 0.25f, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
922 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_FocalLength_Focus025_Zoom025"), 0.25f, 0.25f, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(BlendedFocalLength.FxFy.X), static_cast<float>(BlendedFocalLength.FxFy.Y)} ))
929 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
930 Вызывает LensFile->EvaluateDistortionParameters(0.75f, 0.25f, BlendedDistortion)
931 Вызывает LensFile->EvaluateImageCenterParameters(0.75f, 0.25f, BlendedImageCenter)
932 Вызывает LensFile->EvaluateFocalLength(0.75f, 0.25f, BlendedFocalLength)
934 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_Distortion_Focus075_Zoom025"), 0.75f, 0.25f, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
940 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_ImageCenter_Focus075_Zoom025"), 0.75f, 0.25f, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
946 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_FocalLength_Focus075_Zoom025"), 0.75f, 0.25f, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(BlendedFocalLength.FxFy.X), static_cast<float>(BlendedFocalLength.FxFy.Y)} ))
953 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
954 Вызывает LensFile->EvaluateDistortionParameters(0.25f, 0.75f, BlendedDistortion)
955 Вызывает LensFile->EvaluateImageCenterParameters(0.25f, 0.75f, BlendedImageCenter)
956 Вызывает LensFile->EvaluateFocalLength(0.25f, 0.75f, BlendedFocalLength)
958 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_Distortion_Focus025_Zoom075"), 0.25f, 0.75f, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
964 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_ImageCenter_Focus025_Zoom075"), 0.25f, 0.75f, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
970 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_FocalLength_Focus025_Zoom075"), 0.25f, 0.75f, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(BlendedFocalLength.FxFy.X), static_cast<float>(BlendedFocalLength.FxFy.Y)} ))
977 Вызывает LensFile->LensInfo.LensModel->GetDefaultObject<ULensModel>()->GetDefaultParameterArray(BlendedDistortion.Parameters)
978 Вызывает LensFile->EvaluateDistortionParameters(0.5f, 0.5f, BlendedDistortion)
979 Вызывает LensFile->EvaluateImageCenterParameters(0.5f, 0.5f, BlendedImageCenter)
980 Вызывает LensFile->EvaluateFocalLength(0.5f, 0.5f, BlendedFocalLength)
982 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_Distortion_Focus05_Zoom05"), 0.5f, 0.5f, TEXT("Distortion"), TEXT("LensFile"), BlendedDistortion.Parameters ))
988 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_ImageCenter_Focus05_Zoom05"), 0.5f, 0.5f, TEXT("ImageCenter"), TEXT("LensFile"), {static_cast<float>(BlendedImageCenter.PrincipalPoint.X), static_cast<float>(BlendedImageCenter.PrincipalPoint.Y)} ))
994 Вызывает TestSuite.TestCases.Add(CreateTestCase( TEXT("DualCurve_FocalLength_Focus05_Zoom05"), 0.5f, 0.5f, TEXT("FocalLength"), TEXT("LensFile"), {static_cast<float>(BlendedFocalLength.FxFy.X), static_cast<float>(BlendedFocalLength.FxFy.Y)} ))
1001 Если (SaveTestSuite(TestName, TestSuite))
1003   Вызывает Test.AddInfo(FString::Printf(TEXT("Generated %d test cases for suite '%s'"), TestSuite.TestCases.Num(), *TestSuite.SuiteName))
1005 Иначе
1007   Вызывает Test.AddError(FString::Printf(TEXT("Failed to save test suite '%s' to disk"), *TestSuite.SuiteName))
```

<a id="sym-853714"></a>

## CameraCalibrationTestUtil::TestEvaluationResult

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1012 · function

```
void CameraCalibrationTestUtil::TestEvaluationResult(FAutomationTestBase & Test,TConstArrayView<T> InExpected,TConstArrayView<T> InResult)
```

AST · строки 1012–1018

```
1014 Цикл — for(int32 Index = 0; Index < InResult.Num(); ++Index)
1016   Вызывает Test.TestEqual(FString::Printf(TEXT("Parameter[%d] should be equal to %0.2f"), Index, InExpected[Index]), InResult[Index], InExpected[Index])
```

<a id="sym-853715"></a>

## CameraCalibrationTestUtil::TestDualCurveEvaluationResultWithReference

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1022 · function

```
void CameraCalibrationTestUtil::TestDualCurveEvaluationResultWithReference(FAutomationTestBase & Test,const FString & TestName,const FString & SectionName,TConstArrayView<T> InResult,T InBlendingFactor,TConstArrayView<T> InLerpSource1,TConstArrayView<T> InLerpSource2,TConstArrayView<T> InLerpSource3,TConstArrayView<T> InLerpSource4)
```

AST · строки 1022–1057

```
1024 Объявляет — bool bGenerateReferences = CVarCameraCalibrationGenerateTestReferences.GetValueOnAnyThread();
1026 Если (bGenerateReferences)
1029   Если (SaveTestReference(TestName, SectionName, InResult))
1031     Вызывает Test.AddInfo(FString::Printf(TEXT("Generated reference data for %s::%s"), *TestName, *SectionName))
1033   Иначе
1035     Вызывает Test.AddError(FString::Printf(TEXT("Failed to save reference data for %s::%s"), *TestName, *SectionName))
1038 Иначе
1041   Объявляет — TArray<T> ReferenceValues;
1042   Если (LoadTestReference(TestName, SectionName, ReferenceValues))
1044     Вызывает Test.TestEqual(FString::Printf(TEXT("%s::%s array size"), *TestName, *SectionName), InResult.Num(), ReferenceValues.Num())
1046     Объявляет — int32 NumToCheck = FMath::Min(InResult.Num(), ReferenceValues.Num());
1047     Цикл — for(int32 Index = 0; Index < NumToCheck; ++Index)
1049       Вызывает Test.TestEqual(FString::Printf(TEXT("%s::%s[%d]"), *TestName, *SectionName, Index), InResult[Index], ReferenceValues[Index])
1052   Иначе
1054     Вызывает Test.AddError(FString::Printf(TEXT("Failed to load reference data for %s::%s. Run with CameraCalibrationCore.GenerateTestReferences=1 to generate reference data."), *TestName, *SectionName))
```

<a id="sym-853716"></a>

## CameraCalibrationTestUtil::TestSingleCurveEvaluationResultWithReference

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1061 · function

```
void CameraCalibrationTestUtil::TestSingleCurveEvaluationResultWithReference(FAutomationTestBase & Test,const FString & TestName,const FString & SectionName,TConstArrayView<T> InResult,T InBlendingFactor,TConstArrayView<T> InLerpSource1,TConstArrayView<T> InLerpSource2)
```

AST · строки 1061–1096

```
1063 Объявляет — const bool bGenerateReferences = CVarCameraCalibrationGenerateTestReferences.GetValueOnAnyThread();
1065 Если (bGenerateReferences)
1068   Если (SaveTestReference(TestName, SectionName, InResult))
1070     Вызывает Test.AddInfo(FString::Printf(TEXT("Generated reference data for %s::%s"), *TestName, *SectionName))
1072   Иначе
1074     Вызывает Test.AddError(FString::Printf(TEXT("Failed to save reference data for %s::%s"), *TestName, *SectionName))
1077 Иначе
1080   Объявляет — TArray<T> ReferenceValues;
1081   Если (LoadTestReference(TestName, SectionName, ReferenceValues))
1083     Вызывает Test.TestEqual(FString::Printf(TEXT("%s::%s array size"), *TestName, *SectionName), InResult.Num(), ReferenceValues.Num())
1085     Объявляет — int32 NumToCheck = FMath::Min(InResult.Num(), ReferenceValues.Num());
1086     Цикл — for(int32 Index = 0; Index < NumToCheck; ++Index)
1088       Вызывает Test.TestEqual(FString::Printf(TEXT("%s::%s[%d]"), *TestName, *SectionName, Index), InResult[Index], ReferenceValues[Index])
1091   Иначе
1093     Вызывает Test.AddError(FString::Printf(TEXT("Failed to load reference data for %s::%s. Run with CameraCalibrationCore.GenerateTestReferences=1 to generate reference data."), *TestName, *SectionName))
```

<a id="sym-853717"></a>

## CameraCalibrationTestUtil::TestDistortionParameterCurveBlending

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1098 · function

```
void CameraCalibrationTestUtil::TestDistortionParameterCurveBlending(FAutomationTestBase & Test)
```

AST · строки 1098–1187

```
1100 Объявляет — UWorld* ValidWorld = GetFirstWorld();
1101 Если (ValidWorld == nullptr)
1103   Завершает вызов без значения
1107 Объявляет — const TCHAR* LensFileName = TEXT("AutomationTestLensFile");
1108 Объявляет — ULensFile* LensFile = NewObject<ULensFile>(GetTransientPackage(), LensFileName);
1111 Записывает в LensFile->LensInfo.SensorDimensions значение FVector2D(36.0f, 20.25f)
1113 Объявляет — const TCHAR* HandlerName = TEXT("AutomationTestLensHandler");
1114 Объявляет — USphericalLensDistortionModelHandler* ProducedLensDistortionHandler = NewObject<USphericalLensDistortionModelHandler>(ValidWorld, HandlerName, RF_Transient);
1115 Вызывает ensure(ProducedLensDistortionHandler)
1117 Если (ProducedLensDistortionHandler == nullptr)
1119   Завершает вызов без значения
1122 Объявляет — const bool bGenerateTestSuite = CVarCameraCalibrationGenerateTestReferences.GetValueOnAnyThread();
1124 Объявляет — constexpr int32 InputCount = 4;
1125 Объявляет — FLensData InputData[InputCount] = { // Input0 FLensData( 0.0f, // focus 0.0f, // zoom {{TArray<float>({1.0f, -1.0f, 0.0f, 0.0f, 0.0f})}}, // distortion {FVector2D(8.0f, 7.0f)}, // image center {FVector2D(3.0f, 2.0f)} // focal length ), // Input1 FLensData( 0.0f, // focus 1.0f, // zoom {{TArray<float>({2.0f, 0.0f, 0.0f, 0.0f, 1.0f})}}, // distortion {FVector2D(9.0f, 8.0f)}, // image center {FVector2D(5.0f, 3.0f)} // focal length ), // Input2 FLensData( 1.0f, // focus 0.0f, // zoom {{TArray<float>({0.0f, 1.0f, 0.0f, 0.0f, -2.0f})}}, // distortion {FVector2D(2.0f, 4.0f)}, // image center {FVector2D(4.0f, 6.0f)} // focal length ), // Input3 FLensData( 1.0f, // focus 1.0f, // zoom {{TArray<float>({1.0f, 2.0f, 0.0f, 0.0f, 0.0f})}}, // distortion {FVector2D(4.0f, 7.0f)}, // image center {FVector2D(9.0f, 8.0f)} // focal length ) };
1165 Объявляет — TArray<FLensData> InputDataArray;
1166 Цикл — for(int32 InputIndex = 0; InputIndex < InputCount; ++InputIndex)
1169   Объявляет — const FLensData& Input = InputData[InputIndex];
1170   Вызывает LensFile->AddDistortionPoint(Input.Focus, Input.Zoom, Input.Distortion, Input.FocalLength)
1171   Вызывает LensFile->AddImageCenterPoint(Input.Focus, Input.Zoom, Input.ImageCenter)
1172   Вызывает InputDataArray.Add(Input)
1175 Если (bGenerateTestSuite)
1178   Вызывает GenerateTestSuite(Test, TEXT("DistortionParameterCurveBlending"), LensFile, ProducedLensDistortionHandler, InputDataArray)
1179   Завершает вызов без значения
1181 Иначе
1184   Вызывает RunTestSuite(Test, TEXT("DistortionParameterCurveBlending"), LensFile, ProducedLensDistortionHandler)
1185   Завершает вызов без значения
```

<a id="sym-853718"></a>

## CameraCalibrationTestUtil::TestLensFileAddPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1189 · function

```
void CameraCalibrationTestUtil::TestLensFileAddPoints(FAutomationTestBase & Test)
```

AST · строки 1189–1262

```
1192 Объявляет — const TCHAR* LensFileName = TEXT("AddPointsTestLensFile");
1193 Объявляет — ULensFile* LensFile = NewObject<ULensFile>(GetTransientPackage(), LensFileName);
1195 Объявляет — FDistortionInfo TestDistortionParams;
1196 Записывает в TestDistortionParams.Parameters значение TArray<float>({ 0.0f, 0.0f, 0.0f, 0.0f, 0.0f })
1198 Объявляет — FFocalLengthInfo TestFocalLength;
1199 Записывает в TestFocalLength.FxFy значение FVector2D(1.0f, 1.777f)
1201 Объявляет — TArray<FDistortionFocusPoint>& FocusPoints = LensFile->DistortionTable.GetFocusPoints();
1204 Вызывает LensFile->ClearAll()
1205 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Focus Points")), FocusPoints.Num(), 0)
1208 Вызывает LensFile->AddDistortionPoint(0.0f, 0.0f, TestDistortionParams, TestFocalLength)
1209 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Focus Points")), FocusPoints.Num(), 1)
1210 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[0].ZoomPoints.Num(), 1)
1213 Вызывает LensFile->AddDistortionPoint(0.0f, 0.5f, TestDistortionParams, TestFocalLength)
1214 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Focus Points")), FocusPoints.Num(), 1)
1215 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[0].ZoomPoints.Num(), 2)
1218 Вызывает LensFile->AddDistortionPoint(0.0f, 0.5f, TestDistortionParams, TestFocalLength)
1219 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Focus Points")), FocusPoints.Num(), 1)
1220 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[0].ZoomPoints.Num(), 2)
1223 Вызывает LensFile->AddDistortionPoint(0.0f, 0.49f, TestDistortionParams, TestFocalLength)
1224 Вызывает LensFile->AddDistortionPoint(0.0f, 0.4999f, TestDistortionParams, TestFocalLength)
1225 Вызывает LensFile->AddDistortionPoint(0.0f, 0.5001f, TestDistortionParams, TestFocalLength)
1226 Вызывает LensFile->AddDistortionPoint(0.0f, 0.51f, TestDistortionParams, TestFocalLength)
1227 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Focus Points")), FocusPoints.Num(), 1)
1228 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[0].ZoomPoints.Num(), 4)
1231 Вызывает LensFile->AddDistortionPoint(1.0f, 0.0f, TestDistortionParams, TestFocalLength)
1232 Вызывает LensFile->AddDistortionPoint(1.0f, 0.5f, TestDistortionParams, TestFocalLength)
1233 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Focus Points")), FocusPoints.Num(), 2)
1234 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[0].ZoomPoints.Num(), 4)
1235 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[1].ZoomPoints.Num(), 2)
1238 Вызывает LensFile->AddDistortionPoint(0.5f, 0.0f, TestDistortionParams, TestFocalLength)
1239 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Focus Points")), FocusPoints.Num(), 3)
1240 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[0].ZoomPoints.Num(), 4)
1241 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[1].ZoomPoints.Num(), 1)
1242 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[2].ZoomPoints.Num(), 2)
1245 Вызывает LensFile->AddDistortionPoint(0.5001f, 0.25f, TestDistortionParams, TestFocalLength)
1246 Вызывает LensFile->AddDistortionPoint(0.4999f, 0.5f, TestDistortionParams, TestFocalLength)
1247 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Focus Points")), FocusPoints.Num(), 3)
1248 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[0].ZoomPoints.Num(), 4)
1249 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[1].ZoomPoints.Num(), 3)
1250 Вызывает Test.TestEqual(FString::Printf(TEXT("Num Zoom Points")), FocusPoints[2].ZoomPoints.Num(), 2)
1253 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[0]")), FocusPoints[0].ZoomPoints[0].Zoom, 0.0f)
1254 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[1]")), FocusPoints[0].ZoomPoints[1].Zoom, 0.49f)
1255 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[2]")), FocusPoints[0].ZoomPoints[2].Zoom, 0.5f)
1256 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[3]")), FocusPoints[0].ZoomPoints[3].Zoom, 0.51f)
1257 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[0]")), FocusPoints[1].ZoomPoints[0].Zoom, 0.0f)
1258 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[1]")), FocusPoints[1].ZoomPoints[1].Zoom, 0.25f)
1259 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[2]")), FocusPoints[1].ZoomPoints[2].Zoom, 0.5f)
1260 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[0]")), FocusPoints[2].ZoomPoints[0].Zoom, 0.0f)
1261 Вызывает Test.TestEqual(FString::Printf(TEXT("FocusPoints[0], ZoomPoints[1]")), FocusPoints[2].ZoomPoints[1].Zoom, 0.5f)
```

<a id="sym-853719"></a>

## CameraCalibrationTestUtil::TestRemoveSinglePoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1280 · function

```
void CameraCalibrationTestUtil::TestRemoveSinglePoint(FAutomationTestBase & Test,ULensFile * InLensFile,ELensDataCategory InDataCategory,typename TClassFunPtrType<false,ULensFile,void (float,float,const FPointType &)>::Type InFunc)
```

AST с фрагментами · строки 1280–1295

```
1284 Объявляет — UEnum* Enum = StaticEnum<ELensDataCategory>();
1285 Объявляет — const FString EnumString = Enum ? Enum->GetNameByIndex(static_cast<uint8>(InDataCategory)).ToString() : "";
1287 Вызывает Test.AddInfo(FString::Printf(TEXT("Remove %s"), *EnumString))
1288 Объявляет — const FPointType PointInfo;
1289 Объявляет — const float FocusValue = 0.12f;
1290 Объявляет — const float ZoomValue = 0.91f;
1291 Вызывает (InLensFile->*InFunc)(FocusValue, ZoomValue, PointInfo)
1292 Вызывает InLensFile->RemoveZoomPoint(InDataCategory, FocusValue, ZoomValue)
1293 Объявляет — const int32 PointsNum = InLensFile->GetTotalPointNum(InDataCategory);
1294 Вызывает Test.TestEqual(TEXT("Num Zoom Points"), PointsNum, 0)
```

<a id="sym-853720"></a>

## CameraCalibrationTestUtil::TestLensFileRemovePoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1297 · function

```
void CameraCalibrationTestUtil::TestLensFileRemovePoints(FAutomationTestBase & Test)
```

AST · строки 1297–1376

```
1299 Объявляет — constexpr auto LensFileName = TEXT("RemovePointsTestLensFile");
1300 Объявляет — ULensFile* LensFile = NewObject<ULensFile>(GetTransientPackage(), LensFileName);
1302 Вызывает Test.AddInfo(TEXT("Remove ELensDataCategory::Focus"))
1304 Объявляет — constexpr float FocusKeyTimeValue = 0.12f;
1305 Объявляет — constexpr float FocusKeyMappingValue = 0.91f;
1306 Вызывает LensFile->EncodersTable.Focus.AddKey(FocusKeyTimeValue, FocusKeyMappingValue)
1307 Вызывает Test.TestEqual(TEXT("Time Value Should be the same"), LensFile->EncodersTable.GetFocusInput(0), FocusKeyTimeValue)
1308 Вызывает LensFile->EncodersTable.RemoveFocusPoint(FocusKeyTimeValue)
1309 Вызывает Test.TestEqual(TEXT("Num Focus Points"), LensFile->EncodersTable.GetNumFocusPoints(), 0)
1312 Вызывает Test.AddInfo(TEXT("Remove ELensDataCategory::Iris"))
1314 Объявляет — constexpr float IrisKeyTimeValue = 0.12f;
1315 Объявляет — constexpr float IrisKeyMappingValue = 0.91f;
1316 Вызывает LensFile->EncodersTable.Iris.AddKey(IrisKeyTimeValue, IrisKeyMappingValue)
1317 Вызывает Test.TestEqual(TEXT("Time Value should be the same"), LensFile->EncodersTable.GetIrisInput(0), IrisKeyTimeValue)
1318 Вызывает LensFile->EncodersTable.RemoveIrisPoint(IrisKeyTimeValue)
1319 Вызывает Test.TestEqual(TEXT("Num Iris Points"), LensFile->EncodersTable.GetNumIrisPoints(), 0)
1322 Вызывает Test.AddInfo(TEXT("Remove all point ELensDataCategory::Zoom"))
1324 Объявляет — const FFocalLengthInfo FocalLengthInfo;
1325 Объявляет — const float FocusValue = 0.12f;
1326 Объявляет — const float ZoomValue1 = 0.191f;
1327 Объявляет — const float ZoomValue2 = 0.91f;
1328 Вызывает LensFile->AddFocalLengthPoint(FocusValue, ZoomValue1, FocalLengthInfo)
1329 Вызывает LensFile->AddFocalLengthPoint(FocusValue, ZoomValue2, FocalLengthInfo)
1330 Вызывает LensFile->RemoveFocusPoint(ELensDataCategory::Zoom, FocusValue)
1331 Объявляет — const int32 PointsNum = LensFile->GetTotalPointNum(ELensDataCategory::Zoom);
1332 Вызывает Test.TestEqual(TEXT("Num Zoom Points"), PointsNum, 0)
1335 Вызывает Test.AddInfo(TEXT("Remove ELensDataCategory::Distortion"))
1337 Объявляет — const FFocalLengthInfo FocalLengthInfo;
1338 Объявляет — const FDistortionInfo DistortionPoint;
1339 Объявляет — const float FocusValue = 0.12f;
1340 Объявляет — const float ZoomValue = 0.191f;
1341 Вызывает LensFile->AddDistortionPoint(FocusValue, ZoomValue, DistortionPoint, FocalLengthInfo)
1342 Вызывает LensFile->RemoveZoomPoint(ELensDataCategory::Distortion, FocusValue, ZoomValue)
1343 Объявляет — const int32 DistortionPointsNum = LensFile->GetTotalPointNum(ELensDataCategory::Distortion);
1344 Объявляет — int32 FocalLengthPointsNum = LensFile->GetTotalPointNum(ELensDataCategory::Zoom);
1345 Вызывает Test.TestEqual(TEXT("Num Distortion Points"), DistortionPointsNum, 0)
1346 Вызывает Test.TestEqual(TEXT("Num FocalLength Points"), FocalLengthPointsNum, 1)
1347 Вызывает LensFile->RemoveZoomPoint(ELensDataCategory::Zoom, FocusValue, ZoomValue)
1348 Записывает в FocalLengthPointsNum значение LensFile->GetTotalPointNum(ELensDataCategory::Zoom)
1349 Вызывает Test.TestEqual(TEXT("Num FocalLength Points"), FocalLengthPointsNum, 0)
1352 Вызывает Test.AddInfo(TEXT("Remove ELensDataCategory::Distortion, add focal length before add distortion point"))
1354 Объявляет — const FFocalLengthInfo FocalLengthInfo;
1355 Объявляет — const FDistortionInfo DistortionPoint;
1356 Объявляет — const float FocusValue = 0.12f;
1357 Объявляет — const float ZoomValue = 0.191f;
1358 Вызывает LensFile->AddFocalLengthPoint(FocusValue, ZoomValue, FocalLengthInfo)
1359 Вызывает LensFile->AddDistortionPoint(FocusValue, ZoomValue, DistortionPoint, FocalLengthInfo)
1360 Объявляет — int32 FocalLengthPointsNum = LensFile->GetTotalPointNum(ELensDataCategory::Zoom);
1361 Вызывает Test.TestEqual(TEXT("Num FocalLength Points"), FocalLengthPointsNum, 1)
1362 Вызывает LensFile->RemoveZoomPoint(ELensDataCategory::Distortion, FocusValue, ZoomValue)
1363 Объявляет — const int32 DistortionPointsNum = LensFile->GetTotalPointNum(ELensDataCategory::Distortion);
1364 Записывает в FocalLengthPointsNum значение LensFile->GetTotalPointNum(ELensDataCategory::Zoom)
1365 Вызывает Test.TestEqual(TEXT("Num Distortion Points"), DistortionPointsNum, 0)
1366 Вызывает Test.TestEqual(TEXT("Num FocalLength Points"), FocalLengthPointsNum, 1)
1367 Вызывает LensFile->RemoveZoomPoint(ELensDataCategory::Zoom, FocusValue, ZoomValue)
1368 Записывает в FocalLengthPointsNum значение LensFile->GetTotalPointNum(ELensDataCategory::Zoom)
1369 Вызывает Test.TestEqual(TEXT("Num FocalLength Points"), FocalLengthPointsNum, 0)
1372 Вызывает TestRemoveSinglePoint<FFocalLengthInfo>(Test, LensFile, ELensDataCategory::Zoom, &ULensFile::AddFocalLengthPoint)
1373 Вызывает TestRemoveSinglePoint<FImageCenterInfo>(Test, LensFile, ELensDataCategory::ImageCenter, &ULensFile::AddImageCenterPoint)
1374 Вызывает TestRemoveSinglePoint<FNodalPointOffset>(Test, LensFile, ELensDataCategory::NodalOffset, &ULensFile::AddNodalOffsetPoint)
1375 Вызывает TestRemoveSinglePoint<FSTMapInfo>(Test, LensFile, ELensDataCategory::STMap, &ULensFile::AddSTMapPoint)
```

<a id="sym-853721"></a>

## FTestCameraCalibrationCore::Define

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1380 · function

```
DEFINE_SPEC (FTestCameraCalibrationCore,"Plugins.CameraCalibrationCore",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FTestCameraCalibrationCore::Define()
```

AST · строки 1380–1396

```
1382 Вызывает It("DistortionParameterCurveBlending", [this]() { CameraCalibrationTestUtil::TestDistortionParameterCurveBlending(*this); })
1387 Вызывает It("LensFileAddPoints", [this]() { CameraCalibrationTestUtil::TestLensFileAddPoints(*this); })
1392 Вызывает It("LensFileRemovePoints", [this]() { CameraCalibrationTestUtil::TestLensFileRemovePoints(*this); })
```

<a id="sym-853722"></a>

## FTestCameraCalibrationCore::Define::__anon67b12bdd0302

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1383 · function

```
FTestCameraCalibrationCore::Define::__anon67b12bdd0302()
```

Лямбда AST · строки 1383–1385

```
1382 Захват лямбды — [this]
1384 Вызывает CameraCalibrationTestUtil::TestDistortionParameterCurveBlending(*this)
```

<a id="sym-853723"></a>

## FTestCameraCalibrationCore::Define::__anon67b12bdd0402

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1388 · function

```
FTestCameraCalibrationCore::Define::__anon67b12bdd0402()
```

Лямбда AST · строки 1388–1390

```
1387 Захват лямбды — [this]
1389 Вызывает CameraCalibrationTestUtil::TestLensFileAddPoints(*this)
```

<a id="sym-853724"></a>

## FTestCameraCalibrationCore::Define::__anon67b12bdd0502

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Private/Tests/TestDistortionMapping.cpp, строка 1393 · function

```
FTestCameraCalibrationCore::Define::__anon67b12bdd0502()
```

Лямбда AST · строки 1393–1395

```
1392 Захват лямбды — [this]
1394 Вызывает CameraCalibrationTestUtil::TestLensFileRemovePoints(*this)
```

<a id="sym-853725"></a>

## UAnamorphicLensDistortionModelHandler::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 21 · prototype

```
UE_API void UAnamorphicLensDistortionModelHandler::InitializeHandler()
```

[Разбор связанной реализации](symbols-0854.md#sym-853015)

Комментарий исходника

```
~ Begin ULensDistortionModelHandlerBase interface
```

<a id="sym-853726"></a>

## UAnamorphicLensDistortionModelHandler::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 22 · prototype

```
UE_API FVector2D UAnamorphicLensDistortionModelHandler::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853016)

<a id="sym-853727"></a>

## UAnamorphicLensDistortionModelHandler::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 23 · prototype

```
UE_API FVector2D UAnamorphicLensDistortionModelHandler::ComputeUndistortedUV(const FVector2D & InScreenUV) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853017)

<a id="sym-853728"></a>

## UAnamorphicLensDistortionModelHandler::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 24 · prototype

```
UE_API void UAnamorphicLensDistortionModelHandler::InitDistortionMaterials()
```

[Разбор связанной реализации](symbols-0854.md#sym-853018)

<a id="sym-853729"></a>

## UAnamorphicLensDistortionModelHandler::UpdateMaterialParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 25 · prototype

```
UE_API void UAnamorphicLensDistortionModelHandler::UpdateMaterialParameters()
```

[Разбор связанной реализации](symbols-0854.md#sym-853019)

<a id="sym-853730"></a>

## UAnamorphicLensDistortionModelHandler::InterpretDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 26 · prototype

```
UE_API void UAnamorphicLensDistortionModelHandler::InterpretDistortionParameters()
```

[Разбор связанной реализации](symbols-0854.md#sym-853021)

<a id="sym-853731"></a>

## UAnamorphicLensDistortionModelHandler::GetDistortionShaderPath

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 27 · prototype

```
UE_API FString UAnamorphicLensDistortionModelHandler::GetDistortionShaderPath() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853022)

<a id="sym-853732"></a>

## UAnamorphicLensDistortionModelHandler::ExecuteDistortionShader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 28 · prototype

```
UE_API void UAnamorphicLensDistortionModelHandler::ExecuteDistortionShader(class FRDGBuilder & GraphBuilder,const FLensDistortionState & InCurrentState,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMap) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853023)

<a id="sym-853733"></a>

## UAnamorphicLensDistortionModelHandler::IsForwardDistorting

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/AnamorphicLensDistortionModelHandler.h, строка 29 · function

```
bool UAnamorphicLensDistortionModelHandler::IsForwardDistorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-853734"></a>

## UBrownConradyDULensDistortionModelHandler::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyDULensDistortionModelHandler.h, строка 23 · prototype

```
UE_API void UBrownConradyDULensDistortionModelHandler::InitializeHandler()
```

[Разбор связанной реализации](symbols-0854.md#sym-853024)

Комментарий исходника

```
~ Begin ULensDistortionModelHandlerBase interface
```

<a id="sym-853735"></a>

## UBrownConradyDULensDistortionModelHandler::IsForwardDistorting

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyDULensDistortionModelHandler.h, строка 24 · function

```
bool UBrownConradyDULensDistortionModelHandler::IsForwardDistorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-853736"></a>

## UBrownConradyDULensDistortionModelHandler::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyDULensDistortionModelHandler.h, строка 25 · prototype

```
UE_API FVector2D UBrownConradyDULensDistortionModelHandler::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853025)

<a id="sym-853737"></a>

## UBrownConradyDULensDistortionModelHandler::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyDULensDistortionModelHandler.h, строка 26 · prototype

```
UE_API FVector2D UBrownConradyDULensDistortionModelHandler::ComputeUndistortedUV(const FVector2D & InScreenUV) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853026)

<a id="sym-853738"></a>

## UBrownConradyDULensDistortionModelHandler::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyDULensDistortionModelHandler.h, строка 27 · prototype

```
UE_API void UBrownConradyDULensDistortionModelHandler::InitDistortionMaterials()
```

[Разбор связанной реализации](symbols-0854.md#sym-853027)

<a id="sym-853739"></a>

## UBrownConradyUDLensDistortionModelHandler::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyUDLensDistortionModelHandler.h, строка 21 · prototype

```
UE_API void UBrownConradyUDLensDistortionModelHandler::InitializeHandler()
```

[Разбор связанной реализации](symbols-0854.md#sym-853031)

Комментарий исходника

```
~ Begin ULensDistortionModelHandlerBase interface
```

<a id="sym-853740"></a>

## UBrownConradyUDLensDistortionModelHandler::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyUDLensDistortionModelHandler.h, строка 22 · prototype

```
UE_API FVector2D UBrownConradyUDLensDistortionModelHandler::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853032)

<a id="sym-853741"></a>

## UBrownConradyUDLensDistortionModelHandler::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyUDLensDistortionModelHandler.h, строка 23 · prototype

```
UE_API FVector2D UBrownConradyUDLensDistortionModelHandler::ComputeUndistortedUV(const FVector2D & InScreenUV) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853033)

<a id="sym-853742"></a>

## UBrownConradyUDLensDistortionModelHandler::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyUDLensDistortionModelHandler.h, строка 24 · prototype

```
UE_API void UBrownConradyUDLensDistortionModelHandler::InitDistortionMaterials()
```

[Разбор связанной реализации](symbols-0854.md#sym-853034)

<a id="sym-853743"></a>

## UBrownConradyUDLensDistortionModelHandler::UpdateMaterialParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyUDLensDistortionModelHandler.h, строка 25 · prototype

```
UE_API void UBrownConradyUDLensDistortionModelHandler::UpdateMaterialParameters()
```

[Разбор связанной реализации](symbols-0854.md#sym-853035)

<a id="sym-853744"></a>

## UBrownConradyUDLensDistortionModelHandler::InterpretDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyUDLensDistortionModelHandler.h, строка 26 · prototype

```
UE_API void UBrownConradyUDLensDistortionModelHandler::InterpretDistortionParameters()
```

[Разбор связанной реализации](symbols-0854.md#sym-853037)

<a id="sym-853745"></a>

## UBrownConradyUDLensDistortionModelHandler::GetDistortionShaderPath

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyUDLensDistortionModelHandler.h, строка 27 · prototype

```
UE_API FString UBrownConradyUDLensDistortionModelHandler::GetDistortionShaderPath() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853038)

<a id="sym-853746"></a>

## UBrownConradyUDLensDistortionModelHandler::ExecuteDistortionShader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/BrownConradyUDLensDistortionModelHandler.h, строка 28 · prototype

```
UE_API void UBrownConradyUDLensDistortionModelHandler::ExecuteDistortionShader(class FRDGBuilder & GraphBuilder,const FLensDistortionState & InCurrentState,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMap) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853039)

<a id="sym-853747"></a>

## UCalibrationPointComponent::UCalibrationPointComponent

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CalibrationPointComponent.h, строка 36 · prototype

```
UE_API UCalibrationPointComponent::UCalibrationPointComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0854.md#sym-853059)

<a id="sym-853748"></a>

## UCalibrationPointComponent::OnRegister

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CalibrationPointComponent.h, строка 39 · prototype

```
UE_API void UCalibrationPointComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0854.md#sym-853060)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-853749"></a>

## UCalibrationPointComponent::PostEditChangeProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CalibrationPointComponent.h, строка 44 · prototype

```
UE_API void UCalibrationPointComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0854.md#sym-853064)

<a id="sym-853750"></a>

## UCalibrationPointComponent::GetWorldLocation

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CalibrationPointComponent.h, строка 77 · prototype

```
UE_API bool UCalibrationPointComponent::GetWorldLocation(const FString & InPointName,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853061)

Комментарий исходника

```
Returns the World location of the subpoint (or the component) specified by name 

@param InPointName Name of the point or subpoint. If not namespaced the component name will have priority over subpoint name.
@param OutLocation World location of the specified subpoint.

@return True if successful.
```

<a id="sym-853751"></a>

## UCalibrationPointComponent::NamespacedSubpointName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CalibrationPointComponent.h, строка 88 · prototype

```
UE_API bool UCalibrationPointComponent::NamespacedSubpointName(const FString & InSubpointName,FString & OutNamespacedName) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853062)

Комментарий исходника

```
Namespaces the given subpoint name. Does not check that the subpoint exists.

@param InSubpointName Name of the subpoint to namespace
@param OutNamespacedName The output namespaced subpoint name

@return True if successful
```

<a id="sym-853752"></a>

## UCalibrationPointComponent::GetNamespacedPointNames

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CalibrationPointComponent.h, строка 96 · prototype

```
UE_API void UCalibrationPointComponent::GetNamespacedPointNames(TArray<FString> & OutNamespacedNames) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853063)

Комментарий исходника

```
Gathers the namespaced names of the subpoints and the component itself.

@param OutNamespacedNames Array of names to be filled out by this function. Will not empty it.
```

<a id="sym-853753"></a>

## UCalibrationPointComponent::RebuildVertices

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CalibrationPointComponent.h, строка 100 · prototype

```
UE_API void UCalibrationPointComponent::RebuildVertices()
```

[Разбор связанной реализации](symbols-0854.md#sym-853065)

Комментарий исходника

```
Rebuilds the point visualization.
```

<a id="sym-853754"></a>

## ACameraCalibrationCharucoBoard::ACameraCalibrationCharucoBoard

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 79 · prototype

```
UE_API ACameraCalibrationCharucoBoard::ACameraCalibrationCharucoBoard()
```

[Разбор связанной реализации](symbols-0854.md#sym-853070)

<a id="sym-853755"></a>

## ACameraCalibrationCharucoBoard::Rebuild

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 84 · prototype

```
UE_API void ACameraCalibrationCharucoBoard::Rebuild()
```

[Разбор связанной реализации](symbols-0854.md#sym-853073)

Комментарий исходника

```
Rebuilds the board mesh and generates the Charuco pattern texture
```

<a id="sym-853756"></a>

## ACameraCalibrationCharucoBoard::GetCharucoBoardTexture

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 88 · function

```
UTexture2D * ACameraCalibrationCharucoBoard::GetCharucoBoardTexture() const
```

AST · строки 88–88

```
88 Возвращает CharucoBoardTexture
```

<a id="sym-853757"></a>

## ACameraCalibrationCharucoBoard::GetNumCorners

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 92 · prototype

```
UE_API int32 ACameraCalibrationCharucoBoard::GetNumCorners() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853078)

Комментарий исходника

```
Get the total number of corners in the Charuco board
```

<a id="sym-853758"></a>

## ACameraCalibrationCharucoBoard::GetCornerPosition

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 96 · prototype

```
UE_API FVector ACameraCalibrationCharucoBoard::GetCornerPosition(int32 CornerId) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853079)

Комментарий исходника

```
Get the 3D position of a specific corner by its ID
```

<a id="sym-853759"></a>

## ACameraCalibrationCharucoBoard::OnConstruction

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 99 · prototype

```
UE_API void ACameraCalibrationCharucoBoard::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0854.md#sym-853071)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-853760"></a>

## ACameraCalibrationCharucoBoard::PostEditChangeProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 101 · prototype

```
UE_API void ACameraCalibrationCharucoBoard::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0854.md#sym-853072)

<a id="sym-853761"></a>

## ACameraCalibrationCharucoBoard::CreateBoardMesh

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 107 · prototype

```
void ACameraCalibrationCharucoBoard::CreateBoardMesh()
```

[Разбор связанной реализации](symbols-0854.md#sym-853075)

Комментарий исходника

```
Creates the board mesh
```

<a id="sym-853762"></a>

## ACameraCalibrationCharucoBoard::GenerateCharucoTexture

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 110 · prototype

```
void ACameraCalibrationCharucoBoard::GenerateCharucoTexture()
```

[Разбор связанной реализации](symbols-0854.md#sym-853076)

Комментарий исходника

```
Generates the Charuco pattern texture
```

<a id="sym-853763"></a>

## ACameraCalibrationCharucoBoard::UpdateCalibrationPointPositions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 113 · prototype

```
void ACameraCalibrationCharucoBoard::UpdateCalibrationPointPositions()
```

[Разбор связанной реализации](symbols-0854.md#sym-853077)

Комментарий исходника

```
Positions the calibration point components
```

<a id="sym-853764"></a>

## ACameraCalibrationCharucoBoard::ClearGeneratedMeshComponent

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCharucoBoard.h, строка 116 · prototype

```
void ACameraCalibrationCharucoBoard::ClearGeneratedMeshComponent()
```

[Разбор связанной реализации](symbols-0854.md#sym-853074)

Комментарий исходника

```
Clears generated mesh component
```

<a id="sym-853765"></a>

## ACameraCalibrationCheckerboard::ACameraCalibrationCheckerboard

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCheckerboard.h, строка 27 · prototype

```
UE_API ACameraCalibrationCheckerboard::ACameraCalibrationCheckerboard()
```

[Разбор связанной реализации](symbols-0854.md#sym-853080)

<a id="sym-853766"></a>

## ACameraCalibrationCheckerboard::Rebuild

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCheckerboard.h, строка 33 · prototype

```
UE_API void ACameraCalibrationCheckerboard::Rebuild()
```

[Разбор связанной реализации](symbols-0854.md#sym-853084)

Комментарий исходника

```
Rebuilds the instanced components that make up this checkerboard
```

<a id="sym-853767"></a>

## ACameraCalibrationCheckerboard::OnConstruction

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCheckerboard.h, строка 36 · prototype

```
UE_API void ACameraCalibrationCheckerboard::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0854.md#sym-853082)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-853768"></a>

## ACameraCalibrationCheckerboard::PostEditChangeProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCheckerboard.h, строка 38 · prototype

```
UE_API void ACameraCalibrationCheckerboard::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0854.md#sym-853081)

<a id="sym-853769"></a>

## ACameraCalibrationCheckerboard::ClearInstanceCheckeboardMeshComponents

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationCheckerboard.h, строка 44 · prototype

```
void ACameraCalibrationCheckerboard::ClearInstanceCheckeboardMeshComponents()
```

[Разбор связанной реализации](symbols-0854.md#sym-853083)

Комментарий исходника

```
Removes mesh components that make up the checkerboard
```

<a id="sym-853770"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisplacementMapResolutionChanged,const FIntPoint NewDisplacementMapResolution)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisplacementMapResolutionChanged,const FIntPoint NewDisplacementMapResolution). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-853771"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCalibrationInputToleranceChanged,const float NewTolerance)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCalibrationInputToleranceChanged,const float NewTolerance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-853772"></a>

## UCameraCalibrationSettings::UCameraCalibrationSettings

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 28 · prototype

```
UE_API UCameraCalibrationSettings::UCameraCalibrationSettings()
```

[Разбор связанной реализации](symbols-0854.md#sym-853099)

<a id="sym-853773"></a>

## UCameraCalibrationSettings::GetCategoryName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 31 · prototype

```
UE_API FName UCameraCalibrationSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853101)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-853774"></a>

## UCameraCalibrationSettings::GetSectionText

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 33 · prototype

```
UE_API FText UCameraCalibrationSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853102)

<a id="sym-853775"></a>

## UCameraCalibrationSettings::GetSectionName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 34 · prototype

```
UE_API FName UCameraCalibrationSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853103)

<a id="sym-853776"></a>

## UCameraCalibrationSettings::PostEditChangeChainProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 39 · prototype

```
UE_API void UCameraCalibrationSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0854.md#sym-853108)

<a id="sym-853777"></a>

## UCameraCalibrationSettings::GetCalibrationOverlayMaterialOverrideNames

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 42 · prototype

```
UE_API TArray<FName> UCameraCalibrationSettings::GetCalibrationOverlayMaterialOverrideNames() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853109)

Комментарий исходника

```
Get the list of calibration overlay override names
```

<a id="sym-853778"></a>

## UCameraCalibrationSettings::GetCalibrationOverlayMaterialOverride

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 45 · prototype

```
UE_API UMaterialInterface * UCameraCalibrationSettings::GetCalibrationOverlayMaterialOverride(const FName OverlayName) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853110)

Комментарий исходника

```
Get the override MaterialInterface associated with the input overlay name
```

<a id="sym-853779"></a>

## UCameraCalibrationSettings::OnDisplacementMapResolutionChanged

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 48 · prototype

```
UE_API FOnDisplacementMapResolutionChanged & UCameraCalibrationSettings::OnDisplacementMapResolutionChanged()
```

[Разбор связанной реализации](symbols-0854.md#sym-853111)

Комментарий исходника

```
Gets a multicast delegate which is called whenever the displacement map resolution project setting changes
```

<a id="sym-853780"></a>

## UCameraCalibrationSettings::OnCalibrationInputToleranceChanged

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 51 · prototype

```
UE_API FOnCalibrationInputToleranceChanged & UCameraCalibrationSettings::OnCalibrationInputToleranceChanged()
```

[Разбор связанной реализации](symbols-0854.md#sym-853112)

Комментарий исходника

```
Gets a multicast delegate which is called whenever the displacement map resolution project setting changes
```

<a id="sym-853781"></a>

## UCameraCalibrationSettings::GetStartupLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 61 · prototype

```
UE_API ULensFile * UCameraCalibrationSettings::GetStartupLensFile() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853104)

Комментарий исходника

```
Get the default startup lens file.

@return The lens file, or nullptr if not set.
```

<a id="sym-853782"></a>

## UCameraCalibrationSettings::GetDisplacementMapResolution

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 64 · function

```
FIntPoint UCameraCalibrationSettings::GetDisplacementMapResolution() const
```

AST · строки 64–64

```
64 Возвращает DisplacementMapResolution
```

<a id="sym-853783"></a>

## UCameraCalibrationSettings::GetCalibrationInputTolerance

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 67 · function

```
float UCameraCalibrationSettings::GetCalibrationInputTolerance() const
```

AST · строки 67–67

```
67 Возвращает CalibrationInputTolerance
```

<a id="sym-853784"></a>

## UCameraCalibrationSettings::GetCheckerboardDetectionTimeout

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 70 · function

```
float UCameraCalibrationSettings::GetCheckerboardDetectionTimeout() const
```

AST · строки 70–70

```
70 Возвращает CheckerboardDetectionTimeout
```

<a id="sym-853785"></a>

## UCameraCalibrationSettings::GetDefaultUndistortionDisplacementMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 73 · prototype

```
UE_API UMaterialInterface * UCameraCalibrationSettings::GetDefaultUndistortionDisplacementMaterial(const TSubclassOf<ULensDistortionModelHandlerBase> & InModelHandler) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853105)

Комментарий исходника

```
Get the default MaterialInterface used by the input Model Handler class to write the undistortion displacement map
```

<a id="sym-853786"></a>

## UCameraCalibrationSettings::GetDefaultDistortionDisplacementMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 76 · prototype

```
UE_API UMaterialInterface * UCameraCalibrationSettings::GetDefaultDistortionDisplacementMaterial(const TSubclassOf<ULensDistortionModelHandlerBase> & InModelHandler) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853106)

Комментарий исходника

```
Get the default MaterialInterface used by the input Model Handler class to write the distortion displacement map
```

<a id="sym-853787"></a>

## UCameraCalibrationSettings::GetDefaultDistortionMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 79 · prototype

```
UE_API UMaterialInterface * UCameraCalibrationSettings::GetDefaultDistortionMaterial(const TSubclassOf<ULensDistortionModelHandlerBase> & InModelHandler) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853107)

Комментарий исходника

```
Get the default MaterialInterface used by the input Model Handler class to apply the post-process lens distortion effect
```

<a id="sym-853788"></a>

## UCameraCalibrationSettings::IsCalibrationDatasetImportExportEnabled

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 82 · function

```
bool UCameraCalibrationSettings::IsCalibrationDatasetImportExportEnabled() const
```

AST · строки 82–82

```
82 Возвращает bEnableCalibrationDatasetImportExport
```

<a id="sym-853789"></a>

## UCameraCalibrationSettings::GetSceneViewExtensionPriority

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 85 · function

```
int32 UCameraCalibrationSettings::GetSceneViewExtensionPriority() const
```

AST · строки 85–85

```
85 Возвращает SceneViewExtensionPriority
```

<a id="sym-853790"></a>

## FLensDataCategoryEditorColor::GetColorForCategory

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 156 · function

```
FColor FLensDataCategoryEditorColor::GetColorForCategory(const ELensDataCategory InCategory) const
```

AST · строки 156–177

```
158 Выбор ветви — switch (InCategory)
159   Ветка ELensDataCategory::Focus
160     Возвращает Focus
161   Ветка ELensDataCategory::Iris
162     Возвращает Iris
163   Ветка ELensDataCategory::Zoom
164     Возвращает Zoom
165   Ветка ELensDataCategory::Distortion
166     Возвращает Distortion
167   Ветка ELensDataCategory::ImageCenter
168     Возвращает ImageCenter
169   Ветка ELensDataCategory::STMap
170     Возвращает STMap
171   Ветка ELensDataCategory::NodalOffset
172     Возвращает NodalOffset
173   Ветка default
174     Вызывает checkNoEntry()
175     Возвращает FColor::Black
```

<a id="sym-853791"></a>

## UCameraCalibrationEditorSettings::UCameraCalibrationEditorSettings

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 220 · prototype

```
UE_API UCameraCalibrationEditorSettings::UCameraCalibrationEditorSettings()
```

[Разбор связанной реализации](symbols-0854.md#sym-853113)

<a id="sym-853792"></a>

## UCameraCalibrationEditorSettings::GetCategoryName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 223 · prototype

```
UE_API FName UCameraCalibrationEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853114)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-853793"></a>

## UCameraCalibrationEditorSettings::GetSectionText

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 225 · prototype

```
UE_API FText UCameraCalibrationEditorSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853115)

<a id="sym-853794"></a>

## UCameraCalibrationEditorSettings::GetSectionName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 226 · prototype

```
UE_API FName UCameraCalibrationEditorSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853116)

<a id="sym-853795"></a>

## UCameraCalibrationEditorSettings::GetUserLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 291 · prototype

```
UE_API ULensFile * UCameraCalibrationEditorSettings::GetUserLensFile() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853117)

Комментарий исходника

```
Get the lens file used by the engine when in the editor and standalone.

@return The lens file, or nullptr if not set.
```

<a id="sym-853796"></a>

## UCameraCalibrationEditorSettings::SetUserLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSettings.h, строка 294 · prototype

```
UE_API void UCameraCalibrationEditorSettings::SetUserLensFile(ULensFile * InLensFile)
```

[Разбор связанной реализации](symbols-0854.md#sym-853118)

Комментарий исходника

```
Set the lens file used by the engine when in the editor and standalone.
```

<a id="sym-853797"></a>

## UCameraCalibrationStep::Initialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 30 · function

```
void UCameraCalibrationStep::Initialize(TWeakPtr<FCameraCalibrationStepsController> InCameraCalibrationStepController)
```

Границы Ctags · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-853798"></a>

## UCameraCalibrationStep::Shutdown

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 33 · function

```
void UCameraCalibrationStep::Shutdown()
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-853799"></a>

## UCameraCalibrationStep::Tick

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 36 · function

```
void UCameraCalibrationStep::Tick(float DeltaTime)
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-853800"></a>

## UCameraCalibrationStep::OnViewportClicked

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 39 · function

```
bool UCameraCalibrationStep::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-853801"></a>

## UCameraCalibrationStep::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 42 · function

```
bool UCameraCalibrationStep::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-853802"></a>

## UCameraCalibrationStep::OnViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 45 · function

```
bool UCameraCalibrationStep::OnViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-853803"></a>

## UCameraCalibrationStep::BuildUI

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 48 · function

```
TSharedRef<SWidget> UCameraCalibrationStep::BuildUI()
```

Возвращает результат SNew с аргументами SVerticalBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает SNew(SVerticalBox)
```

<a id="sym-853804"></a>

## UCameraCalibrationStep::FriendlyName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 51 · function

```
FName UCameraCalibrationStep::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Invalid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает TEXT("Invalid")
```

<a id="sym-853805"></a>

## UCameraCalibrationStep::DependsOnStep

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 54 · function

```
bool UCameraCalibrationStep::DependsOnStep(UCameraCalibrationStep * Step) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-853806"></a>

## UCameraCalibrationStep::GetOverlayMID

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 57 · function

```
UMaterialInstanceDynamic * UCameraCalibrationStep::GetOverlayMID() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–57

```
57 Возвращает nullptr
```

<a id="sym-853807"></a>

## UCameraCalibrationStep::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 60 · function

```
bool UCameraCalibrationStep::IsOverlayEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-853808"></a>

## UCameraCalibrationStep::Activate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 63 · function

```
void UCameraCalibrationStep::Activate()
```

Границы Ctags · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-853809"></a>

## UCameraCalibrationStep::Deactivate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 66 · function

```
void UCameraCalibrationStep::Deactivate()
```

Границы Ctags · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-853810"></a>

## UCameraCalibrationStep::IsActive

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 69 · function

```
bool UCameraCalibrationStep::IsActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-853811"></a>

## UCameraCalibrationStep::GetCameraCalibrationStepsController

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationStep.h, строка 72 · function

```
FCameraCalibrationStepsController * UCameraCalibrationStep::GetCameraCalibrationStepsController() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-853812"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 28 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(UTexture2D *,FGenerateCharucoBoardDelegate,const FCharucoBoardConfigShadow &,FIntPoint,int32)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (UTexture2D *,FGenerateCharucoBoardDelegate,const FCharucoBoardConfigShadow &,FIntPoint,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-853813"></a>

## UCameraCalibrationSubsystem::GetDefaultLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 42 · prototype

```
UE_API ULensFile * UCameraCalibrationSubsystem::GetDefaultLensFile() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853119)

Комментарий исходника

```
Get the default lens file.
```

<a id="sym-853814"></a>

## UCameraCalibrationSubsystem::SetDefaultLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 46 · prototype

```
UE_API void UCameraCalibrationSubsystem::SetDefaultLensFile(ULensFile * NewDefaultLensFile)
```

[Разбор связанной реализации](symbols-0854.md#sym-853120)

Комментарий исходника

```
Get the default lens file.
```

<a id="sym-853815"></a>

## UCameraCalibrationSubsystem::GetLensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 50 · prototype

```
UE_API ULensFile * UCameraCalibrationSubsystem::GetLensFile(const FLensFilePicker & Picker) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853121)

Комментарий исходника

```
Facilitator around the picker to get the desired lens file.
```

<a id="sym-853816"></a>

## UCameraCalibrationSubsystem::GetDistortionModelHandlers

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 54 · prototype

```
UE_API TArray<ULensDistortionModelHandlerBase * > UCameraCalibrationSubsystem::GetDistortionModelHandlers(UCineCameraComponent * Component)
```

[Разбор связанной реализации](symbols-0854.md#sym-853122)

<a id="sym-853817"></a>

## UCameraCalibrationSubsystem::FindDistortionModelHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 59 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API ULensDistortionModelHandlerBase * UCameraCalibrationSubsystem::FindDistortionModelHandler(FDistortionHandlerPicker & DistortionHandlerPicker,bool bUpdatePicker=true) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853123)

<a id="sym-853818"></a>

## UCameraCalibrationSubsystem::FindOrCreateDistortionModelHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 63 · prototype

```
UE_API ULensDistortionModelHandlerBase * UCameraCalibrationSubsystem::FindOrCreateDistortionModelHandler(FDistortionHandlerPicker & DistortionHandlerPicker,const TSubclassOf<ULensModel> LensModelClass)
```

[Разбор связанной реализации](symbols-0854.md#sym-853124)

<a id="sym-853819"></a>

## UCameraCalibrationSubsystem::UnregisterDistortionModelHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 68 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void UCameraCalibrationSubsystem::UnregisterDistortionModelHandler(UCineCameraComponent * Component,ULensDistortionModelHandlerBase * Handler)
```

[Разбор связанной реализации](symbols-0854.md#sym-853125)

<a id="sym-853820"></a>

## UCameraCalibrationSubsystem::GetRegisteredLensModel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 72 · prototype

```
UE_API TSubclassOf<ULensModel> UCameraCalibrationSubsystem::GetRegisteredLensModel(FName ModelName) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853130)

Комментарий исходника

```
Return the ULensModel subclass that was registered with the input model name
```

<a id="sym-853821"></a>

## UCameraCalibrationSubsystem::GetCameraNodalOffsetAlgo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 76 · prototype

```
UE_API TSubclassOf<UCameraNodalOffsetAlgo> UCameraCalibrationSubsystem::GetCameraNodalOffsetAlgo(FName Name) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853131)

Комментарий исходника

```
Returns the nodal offset algorithm by name
```

<a id="sym-853822"></a>

## UCameraCalibrationSubsystem::GetCameraNodalOffsetAlgos

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 80 · prototype

```
UE_API TArray<FName> UCameraCalibrationSubsystem::GetCameraNodalOffsetAlgos() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853132)

Комментарий исходника

```
Returns an array with the names of the available nodal offset algorithms
```

<a id="sym-853823"></a>

## UCameraCalibrationSubsystem::GetCameraImageCenterAlgo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 84 · prototype

```
UE_API TSubclassOf<UCameraImageCenterAlgo> UCameraCalibrationSubsystem::GetCameraImageCenterAlgo(FName Name) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853133)

Комментарий исходника

```
Returns the image center algorithm by name
```

<a id="sym-853824"></a>

## UCameraCalibrationSubsystem::GetCameraImageCenterAlgos

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 88 · prototype

```
UE_API TArray<FName> UCameraCalibrationSubsystem::GetCameraImageCenterAlgos() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853134)

Комментарий исходника

```
Returns an array with the names of the available image center algorithms
```

<a id="sym-853825"></a>

## UCameraCalibrationSubsystem::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 92 · prototype

```
UE_API UMaterialInterface * UCameraCalibrationSubsystem::GetOverlayMaterial(const FName & OverlayName) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853135)

Комментарий исходника

```
Returns the overlay material associated with the input overlay name
```

<a id="sym-853826"></a>

## UCameraCalibrationSubsystem::GetOverlayMaterialNames

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 100 · prototype

```
UE_API TArray<FName> UCameraCalibrationSubsystem::GetOverlayMaterialNames() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853136)

Комментарий исходника

```
Returns a list of all overlays known to the subsystem
This includes the default overlays listed in the camera calibration settings 
as well as any of overlays that have been registered with this subsystem
```

<a id="sym-853827"></a>

## UCameraCalibrationSubsystem::GetCameraCalibrationSteps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 104 · prototype

```
UE_API TArray<FName> UCameraCalibrationSubsystem::GetCameraCalibrationSteps() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853138)

Комментарий исходника

```
Returns an array with the names of the available camera calibration steps
```

<a id="sym-853828"></a>

## UCameraCalibrationSubsystem::GetCameraCalibrationStep

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 108 · prototype

```
UE_API TSubclassOf<UCameraCalibrationStep> UCameraCalibrationSubsystem::GetCameraCalibrationStep(FName Name) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853137)

Комментарий исходника

```
Returns the camera calibration step by name
```

<a id="sym-853829"></a>

## UCameraCalibrationSubsystem::Deinitialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 112 · prototype

```
UE_API void UCameraCalibrationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0854.md#sym-853146)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-853830"></a>

## UCameraCalibrationSubsystem::Initialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 113 · prototype

```
UE_API void UCameraCalibrationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0854.md#sym-853144)

<a id="sym-853831"></a>

## UCameraCalibrationSubsystem::RegisterDistortionModel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 117 · prototype

```
UE_API void UCameraCalibrationSubsystem::RegisterDistortionModel(TSubclassOf<ULensModel> LensModel)
```

[Разбор связанной реализации](symbols-0854.md#sym-853126)

Комментарий исходника

```
Add a new Lens Model to the registered model map
```

<a id="sym-853832"></a>

## UCameraCalibrationSubsystem::UnregisterDistortionModel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 120 · prototype

```
UE_API void UCameraCalibrationSubsystem::UnregisterDistortionModel(TSubclassOf<ULensModel> LensModel)
```

[Разбор связанной реализации](symbols-0854.md#sym-853127)

Комментарий исходника

```
Remove a Lens Model from the registered model map
```

<a id="sym-853833"></a>

## UCameraCalibrationSubsystem::RegisterOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 123 · prototype

```
UE_API void UCameraCalibrationSubsystem::RegisterOverlayMaterial(const FName & MaterialName,const FSoftObjectPath & MaterialPath)
```

[Разбор связанной реализации](symbols-0854.md#sym-853128)

Комментарий исходника

```
Register a new overlay material name and path that can be queried from camera calibration tools
```

<a id="sym-853834"></a>

## UCameraCalibrationSubsystem::UnregisterOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 126 · prototype

```
UE_API void UCameraCalibrationSubsystem::UnregisterOverlayMaterial(const FName & MaterialName)
```

[Разбор связанной реализации](symbols-0854.md#sym-853129)

Комментарий исходника

```
Unregister an overlay material
```

<a id="sym-853835"></a>

## UCameraCalibrationSubsystem::SetLensDistortionSVEState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 129 · prototype

```
UE_API void UCameraCalibrationSubsystem::SetLensDistortionSVEState(ACameraActor * CameraActor,FDisplacementMapBlendingParams DistortionState,ULensDistortionModelHandlerBase * LensDistortionHandler,EDistortionRenderingMode InRenderingMode)
```

[Разбор связанной реализации](symbols-0854.md#sym-853139)

Комментарий исходника

```
Adds the input distortion state, rendering mode and blending parameters to the Lens Distortion Scene View Extension for the input camera actor.
```

<a id="sym-853836"></a>

## UCameraCalibrationSubsystem::ClearLensDistortionSVEState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 132 · prototype

```
UE_API void UCameraCalibrationSubsystem::ClearLensDistortionSVEState(ACameraActor * CameraActor)
```

[Разбор связанной реализации](symbols-0854.md#sym-853140)

Комментарий исходника

```
Removes all distortion state from the Lens Distortion Scene View Extension for the input camera actor
```

<a id="sym-853837"></a>

## UCameraCalibrationSubsystem::GetSceneViewExtension

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 135 · prototype

```
UE_API const TSharedPtr<FLensDistortionSceneViewExtension,ESPMode::ThreadSafe> & UCameraCalibrationSubsystem::GetSceneViewExtension() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853141)

Комментарий исходника

```
Get lens distortion scene view extension.
```

<a id="sym-853838"></a>

## UCameraCalibrationSubsystem::SetCharucoBoardTextureGenerator

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 138 · prototype

```
UE_API void UCameraCalibrationSubsystem::SetCharucoBoardTextureGenerator(FGenerateCharucoBoardDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0854.md#sym-853142)

Комментарий исходника

```
Set the delegate for generating Charuco board textures
```

<a id="sym-853839"></a>

## UCameraCalibrationSubsystem::GenerateCharucoBoardTexture

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationSubsystem.h, строка 141 · prototype

```
UE_API UTexture2D * UCameraCalibrationSubsystem::GenerateCharucoBoardTexture(const FCharucoBoardConfigShadow & BoardConfig,FIntPoint ImageSize,int32 MarginSize=10)
```

[Разбор связанной реализации](symbols-0854.md#sym-853143)

Комментарий исходника

```
Generate a Charuco board texture using the registered delegate (if available)
```

<a id="sym-853840"></a>

## FDistortionHandlerPicker::~FDistortionHandlerPicker

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationTypes.h, строка 104 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDistortionHandlerPicker::~FDistortionHandlerPicker()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-853841"></a>

## FCameraCalibrationUtils::IsNearlyEqual

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraCalibrationUtils.h, строка 16 · prototype

```
UE_API bool FCameraCalibrationUtils::IsNearlyEqual(const FTransform & A,const FTransform & B,float MaxLocationDelta=2.0f,float MaxAngleDegrees=2.0f)
```

[Разбор связанной реализации](symbols-0854.md#sym-853147)

Комментарий исходника

```
Compares two transforms and returns true if they are nearly equal in distance and angle
```

<a id="sym-853842"></a>

## UCameraImageCenterAlgo::Initialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 32 · function

```
void UCameraImageCenterAlgo::Initialize(UImageCenterTool * InImageCenterTool)
```

Границы Ctags · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-853843"></a>

## UCameraImageCenterAlgo::Shutdown

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 35 · function

```
void UCameraImageCenterAlgo::Shutdown()
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-853844"></a>

## UCameraImageCenterAlgo::Activate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 38 · function

```
void UCameraImageCenterAlgo::Activate()
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-853845"></a>

## UCameraImageCenterAlgo::Deactivate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 41 · function

```
void UCameraImageCenterAlgo::Deactivate()
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-853846"></a>

## UCameraImageCenterAlgo::IsActive

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 44 · function

```
bool UCameraImageCenterAlgo::IsActive() const
```

AST · строки 44–44

```
44 Возвращает bIsActive
```

<a id="sym-853847"></a>

## UCameraImageCenterAlgo::Tick

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 47 · function

```
void UCameraImageCenterAlgo::Tick(float DeltaTime)
```

Границы Ctags · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-853848"></a>

## UCameraImageCenterAlgo::OnViewportClicked

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 50 · function

```
bool UCameraImageCenterAlgo::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-853849"></a>

## UCameraImageCenterAlgo::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 53 · function

```
bool UCameraImageCenterAlgo::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-853850"></a>

## UCameraImageCenterAlgo::BuildUI

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 56 · function

```
TSharedRef<SWidget> UCameraImageCenterAlgo::BuildUI()
```

AST · строки 56–56

```
56 Возвращает SNullWidget::NullWidget
```

<a id="sym-853851"></a>

## UCameraImageCenterAlgo::HasImageCenterChanged

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 59 · function

```
bool UCameraImageCenterAlgo::HasImageCenterChanged()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-853852"></a>

## UCameraImageCenterAlgo::FriendlyName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 62 · function

```
FName UCameraImageCenterAlgo::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Invalid Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает TEXT("Invalid Name")
```

<a id="sym-853853"></a>

## UCameraImageCenterAlgo::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 65 · function

```
UMaterialInterface * UCameraImageCenterAlgo::GetOverlayMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 65–65

```
65 Возвращает nullptr
```

<a id="sym-853854"></a>

## UCameraImageCenterAlgo::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 68 · function

```
bool UCameraImageCenterAlgo::IsOverlayEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-853855"></a>

## UCameraImageCenterAlgo::OnSavedImageCenter

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 71 · function

```
void UCameraImageCenterAlgo::OnSavedImageCenter()
```

Границы Ctags · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-853856"></a>

## UCameraImageCenterAlgo::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraImageCenterAlgo.h, строка 74 · function

```
TSharedRef<SWidget> UCameraImageCenterAlgo::BuildHelpWidget()
```

AST · строки 74–74

```
74 Возвращает SNew(STextBlock).Text(FText::FromString(TEXT("Coming soon!")))
```

<a id="sym-853857"></a>

## UCameraLensDistortionAlgo::Initialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 42 · function

```
void UCameraLensDistortionAlgo::Initialize(ULensDistortionTool * InTool)
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-853858"></a>

## UCameraLensDistortionAlgo::Shutdown

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 45 · function

```
void UCameraLensDistortionAlgo::Shutdown()
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-853859"></a>

## UCameraLensDistortionAlgo::Tick

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 48 · function

```
void UCameraLensDistortionAlgo::Tick(float DeltaTime)
```

Границы Ctags · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-853860"></a>

## UCameraLensDistortionAlgo::SupportsModel

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 51 · function

```
bool UCameraLensDistortionAlgo::SupportsModel(const TSubclassOf<ULensModel> & LensModel) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-853861"></a>

## UCameraLensDistortionAlgo::OnViewportClicked

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 54 · function

```
bool UCameraLensDistortionAlgo::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-853862"></a>

## UCameraLensDistortionAlgo::BuildUI

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 57 · function

```
TSharedRef<SWidget> UCameraLensDistortionAlgo::BuildUI()
```

AST · строки 57–57

```
57 Возвращает SNullWidget::NullWidget
```

<a id="sym-853863"></a>

## UCameraLensDistortionAlgo::FriendlyName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 60 · function

```
FName UCameraLensDistortionAlgo::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Invalid Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает TEXT("Invalid Name")
```

<a id="sym-853864"></a>

## UCameraLensDistortionAlgo::ShortName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 63 · function

```
FName UCameraLensDistortionAlgo::ShortName() const
```

Возвращает результат TEXT с аргументами "Invalid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает TEXT("Invalid")
```

<a id="sym-853865"></a>

## UCameraLensDistortionAlgo::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 66 · function

```
UMaterialInterface * UCameraLensDistortionAlgo::GetOverlayMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–66

```
66 Возвращает nullptr
```

<a id="sym-853866"></a>

## UCameraLensDistortionAlgo::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 69 · function

```
bool UCameraLensDistortionAlgo::IsOverlayEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-853867"></a>

## UCameraLensDistortionAlgo::OnDistortionSavedToLens

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 72 · function

```
void UCameraLensDistortionAlgo::OnDistortionSavedToLens()
```

Границы Ctags · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-853868"></a>

## UCameraLensDistortionAlgo::GetLensDistortion

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 75 · function

```
bool UCameraLensDistortionAlgo::GetLensDistortion(float & OutFocus,float & OutZoom,FDistortionInfo & OutDistortionInfo,FFocalLengthInfo & OutFocalLengthInfo,FImageCenterInfo & OutImageCenterInfo,TSubclassOf<ULensModel> & OutLensModel,double & OutError,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–86

```
85 Возвращает false
```

<a id="sym-853869"></a>

## UCameraLensDistortionAlgo::BeginCalibration

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 89 · function

```
FDistortionCalibrationTask UCameraLensDistortionAlgo::BeginCalibration(FText & OutErrorMessage)
```

AST · строки 89–89

```
89 Возвращает {}
```

<a id="sym-853870"></a>

## UCameraLensDistortionAlgo::CancelCalibration

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 92 · function

```
void UCameraLensDistortionAlgo::CancelCalibration()
```

Границы Ctags · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-853871"></a>

## UCameraLensDistortionAlgo::GetCalibrationStatus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 95 · function

```
bool UCameraLensDistortionAlgo::GetCalibrationStatus(FText & StatusText) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-853872"></a>

## UCameraLensDistortionAlgo::SupportsAsyncCalibration

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 101 · function

```
bool UCameraLensDistortionAlgo::SupportsAsyncCalibration()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-853873"></a>

## UCameraLensDistortionAlgo::HasCalibrationData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 104 · function

```
bool UCameraLensDistortionAlgo::HasCalibrationData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-853874"></a>

## UCameraLensDistortionAlgo::PreImportCalibrationData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 107 · function

```
void UCameraLensDistortionAlgo::PreImportCalibrationData()
```

Границы Ctags · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-853875"></a>

## UCameraLensDistortionAlgo::ImportSessionData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 110 · function

```
void UCameraLensDistortionAlgo::ImportSessionData(const TSharedRef<FJsonObject> & SessionDataObject)
```

Границы Ctags · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-853876"></a>

## UCameraLensDistortionAlgo::ImportCalibrationRow

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 117 · function

```
int32 UCameraLensDistortionAlgo::ImportCalibrationRow(const TSharedRef<FJsonObject> & CalibrationRowObject,const FImage & RowImage)
```

AST · строки 117–117

```
117 Возвращает -1
```

<a id="sym-853877"></a>

## UCameraLensDistortionAlgo::PostImportCalibrationData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 120 · function

```
void UCameraLensDistortionAlgo::PostImportCalibrationData()
```

Границы Ctags · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-853878"></a>

## UCameraLensDistortionAlgo::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraLensDistortionAlgo.h, строка 123 · function

```
TSharedRef<SWidget> UCameraLensDistortionAlgo::BuildHelpWidget()
```

AST · строки 123–123

```
123 Возвращает SNew(STextBlock).Text(FText::FromString(TEXT("Coming soon!")))
```

<a id="sym-853879"></a>

## UCameraNodalOffsetAlgo::Initialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 35 · function

```
void UCameraNodalOffsetAlgo::Initialize(UNodalOffsetTool * InNodalOffsetTool)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-853880"></a>

## UCameraNodalOffsetAlgo::Shutdown

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 38 · function

```
void UCameraNodalOffsetAlgo::Shutdown()
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-853881"></a>

## UCameraNodalOffsetAlgo::Tick

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 41 · function

```
void UCameraNodalOffsetAlgo::Tick(float DeltaTime)
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-853882"></a>

## UCameraNodalOffsetAlgo::OnViewportClicked

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 44 · function

```
bool UCameraNodalOffsetAlgo::OnViewportClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-853883"></a>

## UCameraNodalOffsetAlgo::OnViewportInputKey

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 47 · function

```
bool UCameraNodalOffsetAlgo::OnViewportInputKey(const FKey & InKey,const EInputEvent & InEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-853884"></a>

## UCameraNodalOffsetAlgo::OnViewportMarqueeSelect

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 50 · function

```
bool UCameraNodalOffsetAlgo::OnViewportMarqueeSelect(FVector2D StartPosition,FVector2D EndPosition)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-853885"></a>

## UCameraNodalOffsetAlgo::BuildUI

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 53 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgo::BuildUI()
```

AST · строки 53–53

```
53 Возвращает SNullWidget::NullWidget
```

<a id="sym-853886"></a>

## UCameraNodalOffsetAlgo::GetNodalOffset

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 56 · function

```
bool UCameraNodalOffsetAlgo::GetNodalOffset(FNodalPointOffset & OutNodalOffset,float & OutFocus,float & OutZoom,float & OutError,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-853887"></a>

## UCameraNodalOffsetAlgo::FriendlyName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 59 · function

```
FName UCameraNodalOffsetAlgo::FriendlyName() const
```

Возвращает результат TEXT с аргументами "Invalid Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает TEXT("Invalid Name")
```

<a id="sym-853888"></a>

## UCameraNodalOffsetAlgo::ShortName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 62 · function

```
FName UCameraNodalOffsetAlgo::ShortName() const
```

Возвращает результат TEXT с аргументами "Invalid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает TEXT("Invalid")
```

<a id="sym-853889"></a>

## UCameraNodalOffsetAlgo::GetOverlayMaterial

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 65 · function

```
UMaterialInterface * UCameraNodalOffsetAlgo::GetOverlayMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 65–65

```
65 Возвращает nullptr
```

<a id="sym-853890"></a>

## UCameraNodalOffsetAlgo::IsOverlayEnabled

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 68 · function

```
bool UCameraNodalOffsetAlgo::IsOverlayEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-853891"></a>

## UCameraNodalOffsetAlgo::OnSavedNodalOffset

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 71 · function

```
void UCameraNodalOffsetAlgo::OnSavedNodalOffset()
```

Границы Ctags · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-853892"></a>

## UCameraNodalOffsetAlgo::HasCalibrationData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 74 · function

```
bool UCameraNodalOffsetAlgo::HasCalibrationData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-853893"></a>

## UCameraNodalOffsetAlgo::PreImportCalibrationData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 77 · function

```
void UCameraNodalOffsetAlgo::PreImportCalibrationData()
```

Границы Ctags · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-853894"></a>

## UCameraNodalOffsetAlgo::ImportSessionData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 80 · function

```
void UCameraNodalOffsetAlgo::ImportSessionData(const TSharedRef<FJsonObject> & SessionDataObject)
```

Границы Ctags · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-853895"></a>

## UCameraNodalOffsetAlgo::ImportCalibrationRow

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 87 · function

```
int32 UCameraNodalOffsetAlgo::ImportCalibrationRow(const TSharedRef<FJsonObject> & CalibrationRowObject,const FImage & RowImage)
```

AST · строки 87–87

```
87 Возвращает -1
```

<a id="sym-853896"></a>

## UCameraNodalOffsetAlgo::PostImportCalibrationData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 90 · function

```
void UCameraNodalOffsetAlgo::PostImportCalibrationData()
```

Границы Ctags · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-853897"></a>

## UCameraNodalOffsetAlgo::BuildHelpWidget

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/CameraNodalOffsetAlgo.h, строка 93 · function

```
TSharedRef<SWidget> UCameraNodalOffsetAlgo::BuildHelpWidget()
```

AST · строки 93–93

```
93 Возвращает SNew(STextBlock).Text(FText::FromString(TEXT("Coming soon!")))
```

<a id="sym-853898"></a>

## DistortionRenderingUtils::UndistortImagePoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/DistortionRenderingUtils.h, строка 13 · prototype

```
void DistortionRenderingUtils::UndistortImagePoints(UTextureRenderTarget2D * DistortionMap,TArray<FVector2D> ImagePoints,TArray<FVector2D> & OutUndistortedPoints)
```

[Разбор связанной реализации](symbols-0854.md#sym-853151)

<a id="sym-853899"></a>

## DistortionRenderingUtils::UndistortImagePoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/DistortionRenderingUtils.h, строка 16 · prototype

```
void DistortionRenderingUtils::UndistortImagePoints(UTextureRenderTarget2D * DistortionMap,TArray<FVector2f> ImagePoints,TArray<FVector2f> & OutUndistortedPoints)
```

[Разбор связанной реализации](symbols-0854.md#sym-853152)

Комментарий исходника

```
Undistort the input array of 2D image points using the input displacement map
```

<a id="sym-853900"></a>

## ULensCalibrationCameraNode::OnBuildEvaluator

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/GameplayCameras/LensCalibrationCameraNode.h, строка 22 · prototype

```
FCameraNodeEvaluatorPtr ULensCalibrationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853160)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-853901"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/ICalibratedMapProcessor.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDerivedDistortionJobCompleted,const FDerivedDistortionDataJobOutput &)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDerivedDistortionJobCompleted,const FDerivedDistortionDataJobOutput &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-853902"></a>

## ICalibratedMapProcessor::~ICalibratedMapProcessor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/ICalibratedMapProcessor.h, строка 21 · prototype

```
ICalibratedMapProcessor::~ICalibratedMapProcessor()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-853903"></a>

## ICalibratedMapProcessor::Update

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/ICalibratedMapProcessor.h, строка 24 · prototype

```
void ICalibratedMapProcessor::Update()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-853904"></a>

## ICalibratedMapProcessor::PushDerivedDistortionDataJob

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/ICalibratedMapProcessor.h, строка 27 · prototype

```
bool ICalibratedMapProcessor::PushDerivedDistortionDataJob(FDerivedDistortionDataJobArgs && JobArgs)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-853905"></a>

## FLensInfo::operator ==

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 26 · function

```
bool FLensInfo::operator ==(const FLensInfo & Other) const
```

AST · строки 26–33

```
28 Возвращает LensModelName == Other.LensModelName && LensSerialNumber == Other.LensSerialNumber && LensModel == Other.LensModel && ImageDimensions == Other.ImageDimensions && SensorDimensions == Other.SensorDimensions
```

<a id="sym-853906"></a>

## FCameraFeedInfo::GetDimensions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 76 · function

```
FIntPoint FCameraFeedInfo::GetDimensions() const
```

AST · строки 76–79

```
78 Возвращает Dimensions
```

<a id="sym-853907"></a>

## FCameraFeedInfo::SetDimensions

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 81 · function

```
void FCameraFeedInfo::SetDimensions(FIntPoint InDimensions,bool bMarkAsOverridden=false)
```

AST · строки 81–97

```
83 Записывает в Dimensions значение InDimensions
84 Записывает в bIsOverridden значение bMarkAsOverridden
87 Если (Dimensions.X == 0 || Dimensions.Y == 0)
89   Записывает в AspectRatio значение 0.0f
90   Записывает в bIsValid значение false
92 Иначе
94   Записывает в AspectRatio значение Dimensions.X / (float)Dimensions.Y
95   Записывает в bIsValid значение true
```

<a id="sym-853908"></a>

## FCameraFeedInfo::GetAspectRatio

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 99 · function

```
float FCameraFeedInfo::GetAspectRatio() const
```

AST · строки 99–102

```
101 Возвращает AspectRatio
```

<a id="sym-853909"></a>

## FCameraFeedInfo::Invalidate

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 104 · function

```
void FCameraFeedInfo::Invalidate()
```

AST · строки 104–109

```
106 Записывает в Dimensions значение FIntPoint(0, 0)
107 Записывает в AspectRatio значение 0.0f
108 Записывает в bIsValid значение false
```

<a id="sym-853910"></a>

## FCameraFeedInfo::IsValid

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 111 · function

```
bool FCameraFeedInfo::IsValid() const
```

AST · строки 111–114

```
113 Возвращает bIsValid
```

<a id="sym-853911"></a>

## FCameraFeedInfo::IsOverridden

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 116 · function

```
bool FCameraFeedInfo::IsOverridden() const
```

AST · строки 116–119

```
118 Возвращает bIsOverridden
```

<a id="sym-853912"></a>

## FDataTablePointInfoBase::FDataTablePointInfoBase

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 266 · function

```
FDataTablePointInfoBase::FDataTablePointInfoBase()
```

AST · строки 266–269

```
267 Инициализирует — : Focus(0.f) , Zoom(0.f)
269 Пустое тело функции.
```

<a id="sym-853913"></a>

## FDataTablePointInfoBase::FDataTablePointInfoBase

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 271 · function

```
FDataTablePointInfoBase::FDataTablePointInfoBase(const float InFocus,const float InZoom)
```

AST · строки 271–274

```
272 Инициализирует — : Focus(InFocus) , Zoom(InZoom)
274 Пустое тело функции.
```

<a id="sym-853914"></a>

## FDistortionPointInfo::FDistortionPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 296 · function

```
FDistortionPointInfo::FDistortionPointInfo()
```

AST · строки 296–298

```
297 Инициализирует — : FDataTablePointInfoBase()
298 Пустое тело функции.
```

<a id="sym-853915"></a>

## FDistortionPointInfo::FDistortionPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 300 · function

```
FDistortionPointInfo::FDistortionPointInfo(const float InFocus,const float InZoom,const FDistortionInfo & InDistortionInfo)
```

AST · строки 300–303

```
301 Инициализирует — : FDataTablePointInfoBase(InFocus, InZoom) , DistortionInfo(InDistortionInfo)
303 Пустое тело функции.
```

<a id="sym-853916"></a>

## FFocalLengthPointInfo::FFocalLengthPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 321 · function

```
FFocalLengthPointInfo::FFocalLengthPointInfo()
```

AST · строки 321–323

```
322 Инициализирует — : FDataTablePointInfoBase()
323 Пустое тело функции.
```

<a id="sym-853917"></a>

## FFocalLengthPointInfo::FFocalLengthPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 325 · function

```
FFocalLengthPointInfo::FFocalLengthPointInfo(const float InFocus,const float InZoom,const TypeInfo & InFocalLengthInfo)
```

AST · строки 325–328

```
326 Инициализирует — : FDataTablePointInfoBase(InFocus, InZoom) , FocalLengthInfo(InFocalLengthInfo)
328 Пустое тело функции.
```

<a id="sym-853918"></a>

## FSTMapPointInfo::FSTMapPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 345 · function

```
FSTMapPointInfo::FSTMapPointInfo()
```

AST · строки 345–347

```
346 Инициализирует — : FDataTablePointInfoBase()
347 Пустое тело функции.
```

<a id="sym-853919"></a>

## FSTMapPointInfo::FSTMapPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 349 · function

```
FSTMapPointInfo::FSTMapPointInfo(const float InFocus,const float InZoom,const TypeInfo & InSTMapInfo)
```

AST · строки 349–352

```
350 Инициализирует — : FDataTablePointInfoBase(InFocus, InZoom) , STMapInfo(InSTMapInfo)
352 Пустое тело функции.
```

<a id="sym-853920"></a>

## FImageCenterPointInfo::FImageCenterPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 369 · function

```
FImageCenterPointInfo::FImageCenterPointInfo()
```

AST · строки 369–371

```
370 Инициализирует — : FDataTablePointInfoBase()
371 Пустое тело функции.
```

<a id="sym-853921"></a>

## FImageCenterPointInfo::FImageCenterPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 373 · function

```
FImageCenterPointInfo::FImageCenterPointInfo(const float InFocus,const float InZoom,const TypeInfo & InImageCenterInfo)
```

AST · строки 373–376

```
374 Инициализирует — : FDataTablePointInfoBase(InFocus, InZoom) , ImageCenterInfo(InImageCenterInfo)
376 Пустое тело функции.
```

<a id="sym-853922"></a>

## FNodalOffsetPointInfo::FNodalOffsetPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 393 · function

```
FNodalOffsetPointInfo::FNodalOffsetPointInfo()
```

AST · строки 393–395

```
394 Инициализирует — : FDataTablePointInfoBase()
395 Пустое тело функции.
```

<a id="sym-853923"></a>

## FNodalOffsetPointInfo::FNodalOffsetPointInfo

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensData.h, строка 397 · function

```
FNodalOffsetPointInfo::FNodalOffsetPointInfo(const float InFocus,const float InZoom,const TypeInfo & InNodalPointOffset)
```

AST · строки 397–400

```
398 Инициализирует — : FDataTablePointInfoBase(InFocus, InZoom) , NodalPointOffset(InNodalPointOffset)
400 Пустое тело функции.
```

<a id="sym-853924"></a>

## FLensDistortionState::operator ==

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 41 · prototype

```
UE_API bool FLensDistortionState::operator ==(const FLensDistortionState & Other) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853161)

<a id="sym-853925"></a>

## FLensDistortionState::operator !=

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 42 · function

```
bool FLensDistortionState::operator !=(const FLensDistortionState & Other) const
```

AST · строки 42–42

```
42 Возвращает !(*this == Other)
```

<a id="sym-853926"></a>

## ULensDistortionModelHandlerBase::ULensDistortionModelHandlerBase

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 52 · prototype

```
UE_API ULensDistortionModelHandlerBase::ULensDistortionModelHandlerBase()
```

[Разбор связанной реализации](symbols-0854.md#sym-853162)

<a id="sym-853927"></a>

## ULensDistortionModelHandlerBase::IsModelSupported

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 56 · prototype

```
UE_API bool ULensDistortionModelHandlerBase::IsModelSupported(const TSubclassOf<ULensModel> & ModelToSupport) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853164)

Комментарий исходника

```
Returns true if the input model is supported by this model handler, false otherwise.
```

<a id="sym-853928"></a>

## ULensDistortionModelHandlerBase::SetDistortionState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 60 · prototype

```
UE_API void ULensDistortionModelHandlerBase::SetDistortionState(const FLensDistortionState & InNewState)
```

[Разбор связанной реализации](symbols-0854.md#sym-853165)

Комментарий исходника

```
Update the lens distortion state, recompute the overscan factor, and set all material parameters
```

<a id="sym-853929"></a>

## ULensDistortionModelHandlerBase::GetUndistortionDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 64 · function

```
UTextureRenderTarget2D * ULensDistortionModelHandlerBase::GetUndistortionDisplacementMap() const
```

AST · строки 64–64

```
64 Возвращает UndistortionDisplacementMapRT
```

<a id="sym-853930"></a>

## ULensDistortionModelHandlerBase::GetDistortionDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 68 · function

```
UTextureRenderTarget2D * ULensDistortionModelHandlerBase::GetDistortionDisplacementMap() const
```

AST · строки 68–68

```
68 Возвращает DistortionDisplacementMapRT
```

<a id="sym-853931"></a>

## ULensDistortionModelHandlerBase::PostInitProperties

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 72 · prototype

```
UE_API void ULensDistortionModelHandlerBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0854.md#sym-853167)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-853932"></a>

## ULensDistortionModelHandlerBase::PostEditChangeChainProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 75 · prototype

```
UE_API void ULensDistortionModelHandlerBase::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0854.md#sym-853170)

<a id="sym-853933"></a>

## ULensDistortionModelHandlerBase::GetCurrentDistortionState

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 80 · function

```
FLensDistortionState ULensDistortionModelHandlerBase::GetCurrentDistortionState() const
```

AST · строки 80–80

```
80 Возвращает CurrentState
```

<a id="sym-853934"></a>

## ULensDistortionModelHandlerBase::SetCameraFilmback

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 83 · prototype

```
UE_API void ULensDistortionModelHandlerBase::SetCameraFilmback(const FCameraFilmbackSettings & InCameraFilmback)
```

[Разбор связанной реализации](symbols-0854.md#sym-853166)

Комментарий исходника

```
Specify the filmback settings of the CineCamera that is being used for distortion
```

<a id="sym-853935"></a>

## ULensDistortionModelHandlerBase::GetDistortionMID

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 86 · function

```
UMaterialInstanceDynamic * ULensDistortionModelHandlerBase::GetDistortionMID() const
```

AST · строки 86–86

```
86 Возвращает DistortionPostProcessMID
```

<a id="sym-853936"></a>

## ULensDistortionModelHandlerBase::GetLensModelClass

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 89 · function

```
const TSubclassOf<ULensModel> & ULensDistortionModelHandlerBase::GetLensModelClass() const
```

Границы Ctags · строки 89–89

```
89 Возвращает LensModelClass
```

<a id="sym-853937"></a>

## ULensDistortionModelHandlerBase::GetDistortionProducerID

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 92 · function

```
FGuid ULensDistortionModelHandlerBase::GetDistortionProducerID() const
```

AST · строки 92–92

```
92 Возвращает DistortionProducerID
```

<a id="sym-853938"></a>

## ULensDistortionModelHandlerBase::SetDistortionProducerID

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 95 · function

```
void ULensDistortionModelHandlerBase::SetDistortionProducerID(const FGuid & InDistortionProducerID)
```

Выполняет присваивание DistortionProducerID из InDistortionProducerID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в DistortionProducerID значение InDistortionProducerID
```

<a id="sym-853939"></a>

## ULensDistortionModelHandlerBase::GetDisplayName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 98 · function

```
FString ULensDistortionModelHandlerBase::GetDisplayName() const
```

AST · строки 98–98

```
98 Возвращает DisplayName
```

<a id="sym-853940"></a>

## ULensDistortionModelHandlerBase::SetDisplayName

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 101 · function

```
void ULensDistortionModelHandlerBase::SetDisplayName(FString InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в DisplayName значение InDisplayName
```

<a id="sym-853941"></a>

## ULensDistortionModelHandlerBase::GetPrincipalPoint

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 104 · function

```
FVector2D ULensDistortionModelHandlerBase::GetPrincipalPoint() const
```

AST · строки 104–104

```
104 Возвращает CurrentState.ImageCenter.PrincipalPoint
```

<a id="sym-853942"></a>

## ULensDistortionModelHandlerBase::GetFxFy

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 107 · function

```
FVector2D ULensDistortionModelHandlerBase::GetFxFy() const
```

AST · строки 107–107

```
107 Возвращает CurrentState.FocalLengthInfo.FxFy
```

<a id="sym-853943"></a>

## ULensDistortionModelHandlerBase::SetOverscanFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 110 · prototype

```
UE_API void ULensDistortionModelHandlerBase::SetOverscanFactor(float OverscanFactor)
```

[Разбор связанной реализации](symbols-0854.md#sym-853171)

Комментарий исходника

```
Updates overscan factor and applies to material instances
```

<a id="sym-853944"></a>

## ULensDistortionModelHandlerBase::GetOverscanFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 113 · function

```
float ULensDistortionModelHandlerBase::GetOverscanFactor() const
```

AST · строки 113–113

```
113 Возвращает OverscanFactor
```

<a id="sym-853945"></a>

## ULensDistortionModelHandlerBase::ComputeOverscanFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 116 · prototype

```
UE_API float ULensDistortionModelHandlerBase::ComputeOverscanFactor() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853172)

Комментарий исходника

```
Use the current distortion state to compute the overscan factor needed such that all distorted UVs will fall into the valid range of [0,1]
```

<a id="sym-853946"></a>

## ULensDistortionModelHandlerBase::ComputeInverseOverscanFactor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 119 · prototype

```
UE_API float ULensDistortionModelHandlerBase::ComputeInverseOverscanFactor() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853173)

Комментарий исходника

```
Use the current distortion state to compute the overscan factor needed when undistorting a distorted image
```

<a id="sym-853947"></a>

## ULensDistortionModelHandlerBase::GetDistortedUVs

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 122 · prototype

```
UE_API TArray<FVector2D> ULensDistortionModelHandlerBase::GetDistortedUVs(TConstArrayView<FVector2D> UndistortedUVs) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853174)

Комментарий исходника

```
Computes the distorted version of UndistortedUVs based on the current state
```

<a id="sym-853948"></a>

## ULensDistortionModelHandlerBase::DrawUndistortionDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 125 · prototype

```
UE_API bool ULensDistortionModelHandlerBase::DrawUndistortionDisplacementMap(UTextureRenderTarget2D * DestinationTexture)
```

[Разбор связанной реализации](symbols-0854.md#sym-853175)

Комментарий исходника

```
Draw the undistortion displacement map associated with the current state to the DestinationTexture
```

<a id="sym-853949"></a>

## ULensDistortionModelHandlerBase::DrawDistortionDisplacementMap

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 128 · prototype

```
UE_API bool ULensDistortionModelHandlerBase::DrawDistortionDisplacementMap(UTextureRenderTarget2D * DestinationTexture)
```

[Разбор связанной реализации](symbols-0854.md#sym-853176)

Комментарий исходника

```
Draw the distortion displacement map associated with the current state to the DestinationTexture
```

<a id="sym-853950"></a>

## ULensDistortionModelHandlerBase::ProcessCurrentDistortion

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 131 · prototype

```
UE_API void ULensDistortionModelHandlerBase::ProcessCurrentDistortion()
```

[Разбор связанной реализации](symbols-0854.md#sym-853178)

Комментарий исходника

```
Draws the current distortion state to the internal displacement map
```

<a id="sym-853951"></a>

## ULensDistortionModelHandlerBase::CreateDisplacementMaps

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 134 · prototype

```
UE_API void ULensDistortionModelHandlerBase::CreateDisplacementMaps(const FIntPoint DisplacementMapResolution)
```

[Разбор связанной реализации](symbols-0854.md#sym-853168)

Комментарий исходника

```
Create two displacement maps, for distortion and undistortion, using the input resolution
```

<a id="sym-853952"></a>

## ULensDistortionModelHandlerBase::ExecuteDistortionShader

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 137 · function

```
void ULensDistortionModelHandlerBase::ExecuteDistortionShader(class FRDGBuilder & GraphBuilder,const FLensDistortionState & InCurrentState,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMap) const
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-853953"></a>

## ULensDistortionModelHandlerBase::IsForwardDistorting

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 140 · function

```
bool ULensDistortionModelHandlerBase::IsForwardDistorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–140

```
140 Возвращает true
```

<a id="sym-853954"></a>

## ULensDistortionModelHandlerBase::GetPreferredRenderingMode

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 148 · prototype

```
UE_API EDistortionRenderingMode ULensDistortionModelHandlerBase::GetPreferredRenderingMode() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853163)

Комментарий исходника

```
Returns the preferred rendering mode for this lens model.
By default, reverse distorting models prefer PPM for accuracy, forward distorting models prefer SVE.
Override this to customize the preference for specific lens models.
Return Preferred to use the default behavior based on IsForwardDistorting().
```

<a id="sym-853955"></a>

## ULensDistortionModelHandlerBase::InitializeHandler

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 152 · prototype

```
void ULensDistortionModelHandlerBase::InitializeHandler()
```

Явное объявление · строки 152–152

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-853956"></a>

## ULensDistortionModelHandlerBase::ComputeDistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 155 · prototype

```
FVector2D ULensDistortionModelHandlerBase::ComputeDistortedUV(const FVector2D & InScreenUV) const
```

Явное объявление · строки 155–155

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-853957"></a>

## ULensDistortionModelHandlerBase::ComputeUndistortedUV

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 158 · prototype

```
FVector2D ULensDistortionModelHandlerBase::ComputeUndistortedUV(const FVector2D & InScreenUV) const
```

Явное объявление · строки 158–158

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-853958"></a>

## ULensDistortionModelHandlerBase::InitDistortionMaterials

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 161 · prototype

```
void ULensDistortionModelHandlerBase::InitDistortionMaterials()
```

Явное объявление · строки 161–161

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-853959"></a>

## ULensDistortionModelHandlerBase::UpdateMaterialParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 164 · prototype

```
void ULensDistortionModelHandlerBase::UpdateMaterialParameters()
```

Явное объявление · строки 164–164

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-853960"></a>

## ULensDistortionModelHandlerBase::InterpretDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 167 · prototype

```
void ULensDistortionModelHandlerBase::InterpretDistortionParameters()
```

Явное объявление · строки 167–167

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-853961"></a>

## ULensDistortionModelHandlerBase::GetDistortionShaderPath

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 170 · function

```
FString ULensDistortionModelHandlerBase::GetDistortionShaderPath() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает FString()
```

<a id="sym-853962"></a>

## ULensDistortionModelHandlerBase::IsDisplacementMapMaterialReady

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionModelHandlerBase.h, строка 174 · prototype

```
UE_API bool ULensDistortionModelHandlerBase::IsDisplacementMapMaterialReady(UMaterialInstanceDynamic * MID)
```

[Разбор связанной реализации](symbols-0854.md#sym-853177)

Комментарий исходника

```
Tests whether the input material's shaders have been compiled, indicating the material can be used for drawing
```

<a id="sym-853963"></a>

## FLensDistortionSceneViewExtension::FLensDistortionSceneViewExtension

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 19 · prototype

```
FLensDistortionSceneViewExtension::FLensDistortionSceneViewExtension(const FAutoRegister & AutoRegister)
```

[Разбор связанной реализации](symbols-0854.md#sym-853179)

<a id="sym-853964"></a>

## FLensDistortionSceneViewExtension::GetPriority

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 22 · prototype

```
int32 FLensDistortionSceneViewExtension::GetPriority() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853209)

Комментарий исходника

```
~ Begin ISceneViewExtension interface
```

<a id="sym-853965"></a>

## FLensDistortionSceneViewExtension::PreRenderView_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 23 · prototype

```
void FLensDistortionSceneViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0854.md#sym-853210)

<a id="sym-853966"></a>

## FLensDistortionSceneViewExtension::SubscribeToPostProcessingPass

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 24 · prototype

```
void FLensDistortionSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & InView,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

[Разбор связанной реализации](symbols-0854.md#sym-853212)

<a id="sym-853967"></a>

## FLensDistortionSceneViewExtension::RenderViewDistortionLUT

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 28 · prototype

```
bool FLensDistortionSceneViewExtension::RenderViewDistortionLUT(FRDGBuilder & GraphBuilder,uint32 InViewActorID,FLensDistortionLUT & ViewDistortionLUT) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853211)

Комментарий исходника

```
Render forward & inverse displacement maps and return the engine lens distortion LUT.
```

<a id="sym-853968"></a>

## FLensDistortionSceneViewExtension::UpdateDistortionState_AnyThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 32 · prototype

```
void FLensDistortionSceneViewExtension::UpdateDistortionState_AnyThread(ACameraActor * CameraActor,FDisplacementMapBlendingParams DistortionState,ULensDistortionModelHandlerBase * LensDistortionHandler,EDistortionRenderingMode InRenderingMode)
```

[Разбор связанной реализации](symbols-0854.md#sym-853180)

Комментарий исходника

```
Update the distortion state and blending params for the input camera
```

<a id="sym-853969"></a>

## FLensDistortionSceneViewExtension::HasDistortionState_AnyThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 35 · prototype

```
bool FLensDistortionSceneViewExtension::HasDistortionState_AnyThread() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853181)

Комментарий исходника

```
Returns true if any distortion state has been registered.
```

<a id="sym-853970"></a>

## FLensDistortionSceneViewExtension::GetRenderingMode_AnyThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 38 · prototype

```
TOptional<EDistortionRenderingMode> FLensDistortionSceneViewExtension::GetRenderingMode_AnyThread(uint32 InViewActorID) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853182)

Комментарий исходника

```
Returns the registered distortion rendering mode for the given view actor, or unset if no proxy exists.
```

<a id="sym-853971"></a>

## FLensDistortionSceneViewExtension::ClearDistortionState_AnyThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 41 · prototype

```
void FLensDistortionSceneViewExtension::ClearDistortionState_AnyThread(ACameraActor * CameraActor)
```

[Разбор связанной реализации](symbols-0854.md#sym-853183)

Комментарий исходника

```
Remove the distortion state and blending params for the input camera
```

<a id="sym-853972"></a>

## FLensDistortionSceneViewExtension::DrawDisplacementMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 45 · prototype

```
void FLensDistortionSceneViewExtension::DrawDisplacementMap_RenderThread(FRDGBuilder & GraphBuilder,const FLensDistortionState & CurrentState,class ULensDistortionModelHandlerBase * ModelHandler,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMapWithOverscan) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853199)

Комментарий исходника

```
Use the input distortion state to draw a distortion displacement map
```

<a id="sym-853973"></a>

## FLensDistortionSceneViewExtension::BlendDisplacementMaps_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 48 · prototype

```
void FLensDistortionSceneViewExtension::BlendDisplacementMaps_RenderThread(FRDGBuilder & GraphBuilder,const FDisplacementMapBlendingParams & BlendState,class ULensDistortionModelHandlerBase * ModelHandler,float InverseOverscan,float CameraOverscan,const FVector2D & SensorSize,FRDGTextureRef & OutDistortionMapWithOverscan) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853201)

Комментарий исходника

```
Use the input blend parameters to draw multiple displacement maps and blend them together into a final distortion displacement map
```

<a id="sym-853974"></a>

## FLensDistortionSceneViewExtension::CropDisplacementMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 51 · prototype

```
void FLensDistortionSceneViewExtension::CropDisplacementMap_RenderThread(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InDistortionMapWithOverscan,FRDGTextureRef & OutDistortionMap) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853200)

Комментарий исходника

```
Crop the input overscanned distortion map to the original requested resolution
```

<a id="sym-853975"></a>

## FLensDistortionSceneViewExtension::InvertDistortionMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 54 · prototype

```
void FLensDistortionSceneViewExtension::InvertDistortionMap_RenderThread(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InDistortionMap,float InInverseOverscan,FRDGTextureRef & OutUndistortionMap) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853202)

Комментарий исходника

```
Invert the input distortion map to generate a matching undistortion map (with no overscan)
```

<a id="sym-853976"></a>

## FLensDistortionSceneViewExtension::FillSTDisplacementMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 57 · prototype

```
void FLensDistortionSceneViewExtension::FillSTDisplacementMap_RenderThread(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InUndisplacementMap,float InOverscan,FRDGTextureRef & OutFilledDisplacementMap) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853204)

Комментарий исходника

```
Performs a warp grid inverse of the specified distortion map to fill up its inverse to the specified overscan amount
```

<a id="sym-853977"></a>

## FLensDistortionSceneViewExtension::RecenterSTDisplacementMap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 60 · prototype

```
void FLensDistortionSceneViewExtension::RecenterSTDisplacementMap_RenderThread(FRDGBuilder & GraphBuilder,const FRDGTextureRef & InDisplacementMap,float InOverscan,FRDGTextureRef & OutRecenteredDisplacementMap) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853206)

Комментарий исходника

```
Recenters the specified distortion map within an overscanned map, filling the overscanned region with zeros
```

<a id="sym-853978"></a>

## FLensDistortionSceneViewExtension::PostProcessPassAfterTonemap_RenderThread

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensDistortionSceneViewExtension.h, строка 63 · prototype

```
FScreenPassTexture FLensDistortionSceneViewExtension::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPostProcessMaterialInputs & Inputs,UMaterialInterface * LensDistortionMaterial)
```

[Разбор связанной реализации](symbols-0854.md#sym-853213)

Комментарий исходника

```
Post-process pass where we optionally apply the distortion material.
```

<a id="sym-853979"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnLensFileModelChanged,const TSubclassOf<ULensModel> &)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLensFileModelChanged,const TSubclassOf<ULensModel> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-853980"></a>

## ULensFile::ULensFile

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 74 · prototype

```
UE_API ULensFile::ULensFile()
```

[Разбор связанной реализации](symbols-0854.md#sym-853219)

<a id="sym-853981"></a>

## ULensFile::Serialize

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 77 · prototype

```
UE_API void ULensFile::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0854.md#sym-853220)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-853982"></a>

## ULensFile::PostEditChangeChainProperty

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 80 · prototype

```
UE_API void ULensFile::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0854.md#sym-853221)

<a id="sym-853983"></a>

## ULensFile::PostInitProperties

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 83 · prototype

```
UE_API void ULensFile::PostInitProperties()
```

[Разбор связанной реализации](symbols-0854.md#sym-853269)

<a id="sym-853984"></a>

## ULensFile::IsTickableInEditor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 87 · function

```
bool ULensFile::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-853985"></a>

## ULensFile::Tick

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 88 · prototype

```
UE_API void ULensFile::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0854.md#sym-853270)

<a id="sym-853986"></a>

## ULensFile::GetStatId

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 89 · prototype

```
UE_API TStatId ULensFile::GetStatId() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853272)

<a id="sym-853987"></a>

## ULensFile::EvaluateDistortionParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 94 · prototype

```
UE_API bool ULensFile::EvaluateDistortionParameters(float InFocus,float InZoom,FDistortionInfo & OutEvaluatedValue) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853222)

Комментарий исходника

```
Returns interpolated distortion parameters
```

<a id="sym-853988"></a>

## ULensFile::EvaluateFocalLength

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 98 · prototype

```
UE_API bool ULensFile::EvaluateFocalLength(float InFocus,float InZoom,FFocalLengthInfo & OutEvaluatedValue) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853223)

Комментарий исходника

```
Returns interpolated focal length
```

<a id="sym-853989"></a>

## ULensFile::EvaluateImageCenterParameters

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 102 · prototype

```
UE_API bool ULensFile::EvaluateImageCenterParameters(float InFocus,float InZoom,FImageCenterInfo & OutEvaluatedValue) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853224)

Комментарий исходника

```
Returns interpolated image center parameters based on input focus and zoom
```

<a id="sym-853990"></a>

## ULensFile::EvaluateDistortionData

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 106 · prototype

```
UE_API bool ULensFile::EvaluateDistortionData(float InFocus,float InZoom,FVector2D InFilmback,ULensDistortionModelHandlerBase * InLensHandler) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853225)

Комментарий исходника

```
Draws the distortion map based on evaluation point
```

<a id="sym-853991"></a>

## ULensFile::EvaluateNodalPointOffset

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 110 · prototype

```
UE_API bool ULensFile::EvaluateNodalPointOffset(float InFocus,float InZoom,FNodalPointOffset & OutEvaluatedValue) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853234)

Комментарий исходника

```
Returns interpolated nodal point offset based on input focus and zoom
```

<a id="sym-853992"></a>

## ULensFile::HasFocusEncoderMapping

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 114 · prototype

```
UE_API bool ULensFile::HasFocusEncoderMapping() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853235)

Комментарий исходника

```
Whether focus encoder mapping is configured
```

<a id="sym-853993"></a>

## ULensFile::EvaluateNormalizedFocus

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 118 · prototype

```
UE_API float ULensFile::EvaluateNormalizedFocus(float InNormalizedValue) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853236)

Комментарий исходника

```
Returns interpolated focus based on input normalized value and mapping
```

<a id="sym-853994"></a>

## ULensFile::HasIrisEncoderMapping

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 122 · prototype

```
UE_API bool ULensFile::HasIrisEncoderMapping() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853237)

Комментарий исходника

```
Whether iris encoder mapping is configured
```

<a id="sym-853995"></a>

## ULensFile::EvaluateNormalizedIris

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 126 · prototype

```
UE_API float ULensFile::EvaluateNormalizedIris(float InNormalizedValue) const
```

[Разбор связанной реализации](symbols-0854.md#sym-853238)

Комментарий исходника

```
Returns interpolated iris based on input normalized value and mapping
```

<a id="sym-853996"></a>

## ULensFile::OnDistortionDerivedDataJobCompleted

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 129 · prototype

```
UE_API void ULensFile::OnDistortionDerivedDataJobCompleted(const FDerivedDistortionDataJobOutput & JobOutput)
```

[Разбор связанной реализации](symbols-0854.md#sym-853239)

Комментарий исходника

```
Callbacked when stmap derived data has completed
```

<a id="sym-853997"></a>

## ULensFile::UpdateDisplacementMapResolution

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 132 · prototype

```
UE_API void ULensFile::UpdateDisplacementMapResolution(const FIntPoint NewDisplacementMapResolution)
```

[Разбор связанной реализации](symbols-0854.md#sym-853271)

Комментарий исходника

```
Update the resolution used for intermediate blending displacement maps and for STMap derived data
```

<a id="sym-853998"></a>

## ULensFile::UpdateInputTolerance

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 135 · prototype

```
UE_API void ULensFile::UpdateInputTolerance(const float NewTolerance)
```

[Разбор связанной реализации](symbols-0854.md#sym-853240)

Комментарий исходника

```
Update the input tolerance used when adding points to calibration tables
```

<a id="sym-853999"></a>

## ULensFile::GetDistortionPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 139 · prototype

```
UE_API TArray<FDistortionPointInfo> ULensFile::GetDistortionPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853241)

Комментарий исходника

```
Gets all Distortion points struct with focus, zoom and info
```

<a id="sym-854000"></a>

## ULensFile::GetFocalLengthPoints

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/Public/LensFile.h, строка 143 · prototype

```
UE_API TArray<FFocalLengthPointInfo> ULensFile::GetFocalLengthPoints() const
```

[Разбор связанной реализации](symbols-0854.md#sym-853242)

Комментарий исходника

```
Gets all Focal Length points struct with focus, zoom and info
```

