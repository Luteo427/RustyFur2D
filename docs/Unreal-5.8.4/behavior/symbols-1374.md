# Записи 1373001–1374000

[По модулям](README.md) · [Предыдущий том](symbols-1373.md) · [Следующий том](symbols-1375.md)

<a id="sym-1373001"></a>

## FProxyMaterialCompiler::DDX

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1187 · function

```
int32 FProxyMaterialCompiler::DDX(int32 X)
```

Возвращает результат Compiler->DDX с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1187–1187

```
1187 Возвращает Compiler->DDX(X)
```

<a id="sym-1373002"></a>

## FProxyMaterialCompiler::DDY

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1188 · function

```
int32 FProxyMaterialCompiler::DDY(int32 X)
```

Возвращает результат Compiler->DDY с аргументами X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1188

```
1188 Возвращает Compiler->DDY(X)
```

<a id="sym-1373003"></a>

## FProxyMaterialCompiler::AntialiasedTextureMask

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1190 · function

```
int32 FProxyMaterialCompiler::AntialiasedTextureMask(int32 Tex,int32 UV,float Threshold,uint8 Channel)
```

Возвращает результат Compiler->AntialiasedTextureMask с аргументами Tex, UV, Threshold, Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1190–1193

```
1192 Возвращает Compiler->AntialiasedTextureMask(Tex, UV, Threshold, Channel)
```

<a id="sym-1373004"></a>

## FProxyMaterialCompiler::Sobol

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1195 · function

```
int32 FProxyMaterialCompiler::Sobol(int32 Cell,int32 Index,int32 Seed)
```

Возвращает результат Compiler->Sobol с аргументами Cell, Index, Seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1195–1195

```
1195 Возвращает Compiler->Sobol(Cell, Index, Seed)
```

<a id="sym-1373005"></a>

## FProxyMaterialCompiler::TemporalSobol

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1196 · function

```
int32 FProxyMaterialCompiler::TemporalSobol(int32 Index,int32 Seed)
```

Возвращает результат Compiler->TemporalSobol с аргументами Index, Seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1196

```
1196 Возвращает Compiler->TemporalSobol(Index, Seed)
```

<a id="sym-1373006"></a>

## FProxyMaterialCompiler::Noise

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1197 · function

```
int32 FProxyMaterialCompiler::Noise(int32 Position,EPositionOrigin PositionOrigin,float Scale,int32 Quality,uint8 NoiseFunction,bool bTurbulence,int32 Levels,float OutputMin,float OutputMax,float LevelScale,int32 FilterWidth,bool bTiling,uint32 TileSize)
```

Возвращает результат Compiler->Noise с аргументами Position, PositionOrigin, Scale, Quality, NoiseFunction, bTurbulence, Levels, OutputMin, OutputMax, LevelScale, FilterWidth, bTiling, TileSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1197–1200

```
1199 Возвращает Compiler->Noise(Position, PositionOrigin, Scale, Quality, NoiseFunction, bTurbulence, Levels, OutputMin, OutputMax, LevelScale, FilterWidth, bTiling, TileSize)
```

<a id="sym-1373007"></a>

## FProxyMaterialCompiler::VectorNoise

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1201 · function

```
int32 FProxyMaterialCompiler::VectorNoise(int32 Position,EPositionOrigin PositionOrigin,int32 Quality,uint8 NoiseFunction,bool bTiling,uint32 TileSize)
```

Возвращает результат Compiler->VectorNoise с аргументами Position, PositionOrigin, Quality, NoiseFunction, bTiling, TileSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1201–1204

```
1203 Возвращает Compiler->VectorNoise(Position, PositionOrigin, Quality, NoiseFunction, bTiling, TileSize)
```

<a id="sym-1373008"></a>

## FProxyMaterialCompiler::ScalarBlueNoise

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1205 · function

```
int32 FProxyMaterialCompiler::ScalarBlueNoise()
```

Возвращает результат Compiler->ScalarBlueNoise без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1205–1205

```
1205 Возвращает Compiler->ScalarBlueNoise()
```

<a id="sym-1373009"></a>

## FProxyMaterialCompiler::BlackBody

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1207 · function

```
int32 FProxyMaterialCompiler::BlackBody(int32 Temp)
```

Возвращает результат Compiler->BlackBody с аргументами Temp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1207–1207

```
1207 Возвращает Compiler->BlackBody(Temp)
```

<a id="sym-1373010"></a>

## FProxyMaterialCompiler::DistanceToNearestSurface

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1208 · function

```
int32 FProxyMaterialCompiler::DistanceToNearestSurface(int32 PositionArg,EPositionOrigin PositionOrigin)
```

Возвращает результат Compiler->DistanceToNearestSurface с аргументами PositionArg, PositionOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1208

```
1208 Возвращает Compiler->DistanceToNearestSurface(PositionArg, PositionOrigin)
```

<a id="sym-1373011"></a>

## FProxyMaterialCompiler::DistanceFieldGradient

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1209 · function

```
int32 FProxyMaterialCompiler::DistanceFieldGradient(int32 PositionArg,EPositionOrigin PositionOrigin)
```

Возвращает результат Compiler->DistanceFieldGradient с аргументами PositionArg, PositionOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1209–1209

```
1209 Возвращает Compiler->DistanceFieldGradient(PositionArg, PositionOrigin)
```

<a id="sym-1373012"></a>

## FProxyMaterialCompiler::DistanceFieldApproxAO

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1210 · function

```
int32 FProxyMaterialCompiler::DistanceFieldApproxAO(int32 PositionArg,EPositionOrigin PositionOrigin,int32 NormalArg,int32 BaseDistanceArg,int32 RadiusArg,uint32 NumSteps,float StepScale)
```

Возвращает результат Compiler->DistanceFieldApproxAO с аргументами PositionArg, PositionOrigin, NormalArg, BaseDistanceArg, RadiusArg, NumSteps, StepScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1210

```
1210 Возвращает Compiler->DistanceFieldApproxAO(PositionArg, PositionOrigin, NormalArg, BaseDistanceArg, RadiusArg, NumSteps, StepScale)
```

<a id="sym-1373013"></a>

## FProxyMaterialCompiler::ProcessPhysicsField

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1211 · function

```
int32 FProxyMaterialCompiler::ProcessPhysicsField(int32 PositionArg,EPositionOrigin PositionOrigin,const int32 OutputType,const int32 TargetIndex,const bool bSampleField)
```

Возвращает результат Compiler->ProcessPhysicsField с аргументами PositionArg, PositionOrigin, OutputType, TargetIndex, bSampleField. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1211–1211

```
1211 Возвращает Compiler->ProcessPhysicsField(PositionArg, PositionOrigin, OutputType, TargetIndex, bSampleField)
```

<a id="sym-1373014"></a>

## FProxyMaterialCompiler::PerInstanceRandom

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1212 · function

```
int32 FProxyMaterialCompiler::PerInstanceRandom()
```

Возвращает результат Compiler->PerInstanceRandom без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1212

```
1212 Возвращает Compiler->PerInstanceRandom()
```

<a id="sym-1373015"></a>

## FProxyMaterialCompiler::PerInstanceFadeAmount

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1213 · function

```
int32 FProxyMaterialCompiler::PerInstanceFadeAmount()
```

Возвращает результат Compiler->PerInstanceFadeAmount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1213

```
1213 Возвращает Compiler->PerInstanceFadeAmount()
```

<a id="sym-1373016"></a>

## FProxyMaterialCompiler::PerInstanceCustomData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1214 · function

```
int32 FProxyMaterialCompiler::PerInstanceCustomData(int32 DataIndex,int32 DefaultValueIndex)
```

Возвращает результат Compiler->PerInstanceCustomData с аргументами DataIndex, DefaultValueIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1214–1214

```
1214 Возвращает Compiler->PerInstanceCustomData(DataIndex, DefaultValueIndex)
```

<a id="sym-1373017"></a>

## FProxyMaterialCompiler::PerInstanceCustomData3Vector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1215 · function

```
int32 FProxyMaterialCompiler::PerInstanceCustomData3Vector(int32 DataIndex,int32 DefaultValueIndex)
```

Возвращает результат Compiler->PerInstanceCustomData3Vector с аргументами DataIndex, DefaultValueIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1215

```
1215 Возвращает Compiler->PerInstanceCustomData3Vector(DataIndex, DefaultValueIndex)
```

<a id="sym-1373018"></a>

## FProxyMaterialCompiler::DepthOfFieldFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1216 · function

```
int32 FProxyMaterialCompiler::DepthOfFieldFunction(int32 Depth,int32 FunctionValueIndex)
```

Возвращает результат Compiler->DepthOfFieldFunction с аргументами Depth, FunctionValueIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1216–1219

```
1218 Возвращает Compiler->DepthOfFieldFunction(Depth, FunctionValueIndex)
```

<a id="sym-1373019"></a>

## FProxyMaterialCompiler::PostVolumeUserFlagTestFunction

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1221 · function

```
int32 FProxyMaterialCompiler::PostVolumeUserFlagTestFunction(int32 Input)
```

Возвращает результат Compiler->PostVolumeUserFlagTestFunction с аргументами Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1221–1221

```
1221 Возвращает Compiler->PostVolumeUserFlagTestFunction(Input)
```

<a id="sym-1373020"></a>

## FProxyMaterialCompiler::GetHairUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1222 · function

```
int32 FProxyMaterialCompiler::GetHairUV()
```

Возвращает результат Compiler->GetHairUV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1222–1222

```
1222 Возвращает Compiler->GetHairUV()
```

<a id="sym-1373021"></a>

## FProxyMaterialCompiler::GetHairDimensions

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1223 · function

```
int32 FProxyMaterialCompiler::GetHairDimensions()
```

Возвращает результат Compiler->GetHairDimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1223–1223

```
1223 Возвращает Compiler->GetHairDimensions()
```

<a id="sym-1373022"></a>

## FProxyMaterialCompiler::GetHairSeed

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1224 · function

```
int32 FProxyMaterialCompiler::GetHairSeed()
```

Возвращает результат Compiler->GetHairSeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1224

```
1224 Возвращает Compiler->GetHairSeed()
```

<a id="sym-1373023"></a>

## FProxyMaterialCompiler::GetHairClumpID

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1225 · function

```
int32 FProxyMaterialCompiler::GetHairClumpID()
```

Возвращает результат Compiler->GetHairClumpID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1225

```
1225 Возвращает Compiler->GetHairClumpID()
```

<a id="sym-1373024"></a>

## FProxyMaterialCompiler::GetHairTangent

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1226 · function

```
int32 FProxyMaterialCompiler::GetHairTangent(bool bUseTangentSpace)
```

Возвращает результат Compiler->GetHairTangent с аргументами bUseTangentSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1226

```
1226 Возвращает Compiler->GetHairTangent(bUseTangentSpace)
```

<a id="sym-1373025"></a>

## FProxyMaterialCompiler::GetHairRootUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1227 · function

```
int32 FProxyMaterialCompiler::GetHairRootUV()
```

Возвращает результат Compiler->GetHairRootUV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1227–1227

```
1227 Возвращает Compiler->GetHairRootUV()
```

<a id="sym-1373026"></a>

## FProxyMaterialCompiler::GetHairBaseColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1228 · function

```
int32 FProxyMaterialCompiler::GetHairBaseColor()
```

Возвращает результат Compiler->GetHairBaseColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1228

```
1228 Возвращает Compiler->GetHairBaseColor()
```

<a id="sym-1373027"></a>

## FProxyMaterialCompiler::GetHairRoughness

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1229 · function

```
int32 FProxyMaterialCompiler::GetHairRoughness()
```

Возвращает результат Compiler->GetHairRoughness без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1229

```
1229 Возвращает Compiler->GetHairRoughness()
```

<a id="sym-1373028"></a>

## FProxyMaterialCompiler::GetHairAO

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1230 · function

```
int32 FProxyMaterialCompiler::GetHairAO()
```

Возвращает результат Compiler->GetHairAO без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1230–1230

```
1230 Возвращает Compiler->GetHairAO()
```

<a id="sym-1373029"></a>

## FProxyMaterialCompiler::GetHairDepth

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1231 · function

```
int32 FProxyMaterialCompiler::GetHairDepth()
```

Возвращает результат Compiler->GetHairDepth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1231–1231

```
1231 Возвращает Compiler->GetHairDepth()
```

<a id="sym-1373030"></a>

## FProxyMaterialCompiler::GetHairCoverage

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1232 · function

```
int32 FProxyMaterialCompiler::GetHairCoverage()
```

Возвращает результат Compiler->GetHairCoverage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1232–1232

```
1232 Возвращает Compiler->GetHairCoverage()
```

<a id="sym-1373031"></a>

## FProxyMaterialCompiler::GetHairAuxilaryData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1233 · function

```
int32 FProxyMaterialCompiler::GetHairAuxilaryData()
```

Возвращает результат Compiler->GetHairAuxilaryData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1233–1233

```
1233 Возвращает Compiler->GetHairAuxilaryData()
```

<a id="sym-1373032"></a>

## FProxyMaterialCompiler::GetHairAtlasUVs

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1234 · function

```
int32 FProxyMaterialCompiler::GetHairAtlasUVs()
```

Возвращает результат Compiler->GetHairAtlasUVs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1234–1234

```
1234 Возвращает Compiler->GetHairAtlasUVs()
```

<a id="sym-1373033"></a>

## FProxyMaterialCompiler::GetHairGroupIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1235 · function

```
int32 FProxyMaterialCompiler::GetHairGroupIndex()
```

Возвращает результат Compiler->GetHairGroupIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1235–1235

```
1235 Возвращает Compiler->GetHairGroupIndex()
```

<a id="sym-1373034"></a>

## FProxyMaterialCompiler::GetHairColorFromMelanin

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1236 · function

```
int32 FProxyMaterialCompiler::GetHairColorFromMelanin(int32 Melanin,int32 Redness,int32 DyeColor)
```

Возвращает результат Compiler->GetHairColorFromMelanin с аргументами Melanin, Redness, DyeColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1236–1236

```
1236 Возвращает Compiler->GetHairColorFromMelanin(Melanin, Redness, DyeColor)
```

<a id="sym-1373035"></a>

## FProxyMaterialCompiler::RotateScaleOffsetTexCoords

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1238 · function

```
int32 FProxyMaterialCompiler::RotateScaleOffsetTexCoords(int32 TexCoordCodeIndex,int32 RotationScale,int32 Offset)
```

Возвращает результат Compiler->RotateScaleOffsetTexCoords с аргументами TexCoordCodeIndex, RotationScale, Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1238–1241

```
1240 Возвращает Compiler->RotateScaleOffsetTexCoords(TexCoordCodeIndex, RotationScale, Offset)
```

<a id="sym-1373036"></a>

## FProxyMaterialCompiler::SpeedTree

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1243 · function

```
int32 FProxyMaterialCompiler::SpeedTree(int32 GeometryArg,int32 WindArg,int32 LODArg,float BillboardThreshold,bool bAccurateWindVelocities,bool bExtraBend,int32 ExtraBendArg)
```

Возвращает результат Compiler->SpeedTree с аргументами GeometryArg, WindArg, LODArg, BillboardThreshold, bAccurateWindVelocities, bExtraBend, ExtraBendArg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1246

```
1245 Возвращает Compiler->SpeedTree(GeometryArg, WindArg, LODArg, BillboardThreshold, bAccurateWindVelocities, bExtraBend, ExtraBendArg)
```

<a id="sym-1373037"></a>

## FProxyMaterialCompiler::AtmosphericFogColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1248 · function

```
int32 FProxyMaterialCompiler::AtmosphericFogColor(int32 WorldPosition,EPositionOrigin PositionOrigin)
```

Возвращает результат Compiler->AtmosphericFogColor с аргументами WorldPosition, PositionOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1251

```
1250 Возвращает Compiler->AtmosphericFogColor(WorldPosition, PositionOrigin)
```

<a id="sym-1373038"></a>

## FProxyMaterialCompiler::AtmosphericLightVector

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1253 · function

```
int32 FProxyMaterialCompiler::AtmosphericLightVector()
```

Возвращает результат Compiler->AtmosphericLightVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1253–1256

```
1255 Возвращает Compiler->AtmosphericLightVector()
```

<a id="sym-1373039"></a>

## FProxyMaterialCompiler::AtmosphericLightColor

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1258 · function

```
int32 FProxyMaterialCompiler::AtmosphericLightColor()
```

Возвращает результат Compiler->AtmosphericLightColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1258–1261

```
1260 Возвращает Compiler->AtmosphericLightColor()
```

<a id="sym-1373040"></a>

## FProxyMaterialCompiler::SkyAtmosphereLightIlluminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1263 · function

```
int32 FProxyMaterialCompiler::SkyAtmosphereLightIlluminance(int32 WorldPosition,EPositionOrigin PositionOrigin,int32 LightIndex)
```

Возвращает результат Compiler->SkyAtmosphereLightIlluminance с аргументами WorldPosition, PositionOrigin, LightIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1263–1266

```
1265 Возвращает Compiler->SkyAtmosphereLightIlluminance(WorldPosition, PositionOrigin, LightIndex)
```

<a id="sym-1373041"></a>

## FProxyMaterialCompiler::SkyAtmosphereLightIlluminanceOnGround

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1268 · function

```
int32 FProxyMaterialCompiler::SkyAtmosphereLightIlluminanceOnGround(int32 LightIndex)
```

Возвращает результат Compiler->SkyAtmosphereLightIlluminanceOnGround с аргументами LightIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает Compiler->SkyAtmosphereLightIlluminanceOnGround(LightIndex)
```

<a id="sym-1373042"></a>

## FProxyMaterialCompiler::SkyAtmosphereLightDirection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1273 · function

```
int32 FProxyMaterialCompiler::SkyAtmosphereLightDirection(int32 LightIndex)
```

Возвращает результат Compiler->SkyAtmosphereLightDirection с аргументами LightIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1273–1276

```
1275 Возвращает Compiler->SkyAtmosphereLightDirection(LightIndex)
```

<a id="sym-1373043"></a>

## FProxyMaterialCompiler::SkyAtmosphereLightDiskLuminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1278 · function

```
int32 FProxyMaterialCompiler::SkyAtmosphereLightDiskLuminance(int32 LightIndex,int32 OverrideAtmosphereLightDiscCosHalfApexAngle)
```

Возвращает результат Compiler->SkyAtmosphereLightDiskLuminance с аргументами LightIndex, OverrideAtmosphereLightDiscCosHalfApexAngle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1278–1281

```
1280 Возвращает Compiler->SkyAtmosphereLightDiskLuminance(LightIndex, OverrideAtmosphereLightDiscCosHalfApexAngle)
```

<a id="sym-1373044"></a>

## FProxyMaterialCompiler::SkyAtmosphereViewLuminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1283 · function

```
int32 FProxyMaterialCompiler::SkyAtmosphereViewLuminance(int32 WorldDirectionOverrideCodeChunk)
```

Возвращает результат Compiler->SkyAtmosphereViewLuminance с аргументами WorldDirectionOverrideCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1283–1286

```
1285 Возвращает Compiler->SkyAtmosphereViewLuminance(WorldDirectionOverrideCodeChunk)
```

<a id="sym-1373045"></a>

## FProxyMaterialCompiler::SkyAtmosphereAerialPerspective

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1288 · function

```
int32 FProxyMaterialCompiler::SkyAtmosphereAerialPerspective(int32 WorldPosition,EPositionOrigin PositionOrigin)
```

Возвращает результат Compiler->SkyAtmosphereAerialPerspective с аргументами WorldPosition, PositionOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1288–1291

```
1290 Возвращает Compiler->SkyAtmosphereAerialPerspective(WorldPosition, PositionOrigin)
```

<a id="sym-1373046"></a>

## FProxyMaterialCompiler::SkyAtmosphereDistantLightScatteredLuminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1293 · function

```
int32 FProxyMaterialCompiler::SkyAtmosphereDistantLightScatteredLuminance()
```

Возвращает результат Compiler->SkyAtmosphereDistantLightScatteredLuminance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1293–1296

```
1295 Возвращает Compiler->SkyAtmosphereDistantLightScatteredLuminance()
```

<a id="sym-1373047"></a>

## FProxyMaterialCompiler::SkyLightEnvMapSample

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1298 · function

```
int32 FProxyMaterialCompiler::SkyLightEnvMapSample(int32 DirectionCodeChunk,int32 RoughnessCodeChunk)
```

Возвращает результат Compiler->SkyLightEnvMapSample с аргументами DirectionCodeChunk, RoughnessCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1298–1301

```
1300 Возвращает Compiler->SkyLightEnvMapSample(DirectionCodeChunk, RoughnessCodeChunk)
```

<a id="sym-1373048"></a>

## FProxyMaterialCompiler::MainDirectionalLightIlluminance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1303 · function

```
int32 FProxyMaterialCompiler::MainDirectionalLightIlluminance()
```

Возвращает результат Compiler->MainDirectionalLightIlluminance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1303–1306

```
1305 Возвращает Compiler->MainDirectionalLightIlluminance()
```

<a id="sym-1373049"></a>

## FProxyMaterialCompiler::MainDirectionalLightDirection

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1308 · function

```
int32 FProxyMaterialCompiler::MainDirectionalLightDirection()
```

Возвращает результат Compiler->MainDirectionalLightDirection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1308–1311

```
1310 Возвращает Compiler->MainDirectionalLightDirection()
```

<a id="sym-1373050"></a>

## FProxyMaterialCompiler::GetCloudSampleAltitude

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1313 · function

```
int32 FProxyMaterialCompiler::GetCloudSampleAltitude()
```

Возвращает результат Compiler->GetCloudSampleAltitude без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1313–1316

```
1315 Возвращает Compiler->GetCloudSampleAltitude()
```

<a id="sym-1373051"></a>

## FProxyMaterialCompiler::GetCloudSampleAltitudeInLayer

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1318 · function

```
int32 FProxyMaterialCompiler::GetCloudSampleAltitudeInLayer()
```

Возвращает результат Compiler->GetCloudSampleAltitudeInLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1318–1321

```
1320 Возвращает Compiler->GetCloudSampleAltitudeInLayer()
```

<a id="sym-1373052"></a>

## FProxyMaterialCompiler::GetCloudSampleNormAltitudeInLayer

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1323 · function

```
int32 FProxyMaterialCompiler::GetCloudSampleNormAltitudeInLayer()
```

Возвращает результат Compiler->GetCloudSampleNormAltitudeInLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1323–1326

```
1325 Возвращает Compiler->GetCloudSampleNormAltitudeInLayer()
```

<a id="sym-1373053"></a>

## FProxyMaterialCompiler::GetCloudSampleShadowSampleDistance

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1328 · function

```
int32 FProxyMaterialCompiler::GetCloudSampleShadowSampleDistance()
```

Возвращает результат Compiler->GetCloudSampleShadowSampleDistance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1328–1331

```
1330 Возвращает Compiler->GetCloudSampleShadowSampleDistance()
```

<a id="sym-1373054"></a>

## FProxyMaterialCompiler::GetVolumeSampleConservativeDensity

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1333 · function

```
int32 FProxyMaterialCompiler::GetVolumeSampleConservativeDensity()
```

Возвращает результат Compiler->GetVolumeSampleConservativeDensity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1333–1336

```
1335 Возвращает Compiler->GetVolumeSampleConservativeDensity()
```

<a id="sym-1373055"></a>

## FProxyMaterialCompiler::GetCloudEmptySpaceSkippingSphereCenterWorldPosition

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1338 · function

```
int32 FProxyMaterialCompiler::GetCloudEmptySpaceSkippingSphereCenterWorldPosition()
```

Возвращает результат Compiler->GetCloudEmptySpaceSkippingSphereCenterWorldPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1338–1341

```
1340 Возвращает Compiler->GetCloudEmptySpaceSkippingSphereCenterWorldPosition()
```

<a id="sym-1373056"></a>

## FProxyMaterialCompiler::GetCloudEmptySpaceSkippingSphereRadius

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1343 · function

```
int32 FProxyMaterialCompiler::GetCloudEmptySpaceSkippingSphereRadius()
```

Возвращает результат Compiler->GetCloudEmptySpaceSkippingSphereRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1343–1346

```
1345 Возвращает Compiler->GetCloudEmptySpaceSkippingSphereRadius()
```

<a id="sym-1373057"></a>

## FProxyMaterialCompiler::SceneDepthWithoutWater

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1348 · function

```
int32 FProxyMaterialCompiler::SceneDepthWithoutWater(int32 Offset,int32 ViewportUV,bool bUseOffset,float FallbackDepth)
```

Возвращает результат Compiler->SceneDepthWithoutWater с аргументами Offset, ViewportUV, bUseOffset, FallbackDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1351

```
1350 Возвращает Compiler->SceneDepthWithoutWater(Offset, ViewportUV, bUseOffset, FallbackDepth)
```

<a id="sym-1373058"></a>

## FProxyMaterialCompiler::CustomPrimitiveData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1353 · function

```
int32 FProxyMaterialCompiler::CustomPrimitiveData(int32 OutputIndex,EMaterialValueType Type)
```

Возвращает результат Compiler->CustomPrimitiveData с аргументами OutputIndex, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1353–1356

```
1355 Возвращает Compiler->CustomPrimitiveData(OutputIndex, Type)
```

<a id="sym-1373059"></a>

## FProxyMaterialCompiler::ShadingModel

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1358 · function

```
int32 FProxyMaterialCompiler::ShadingModel(EMaterialShadingModel InSelectedShadingModel)
```

Возвращает результат Compiler->ShadingModel с аргументами InSelectedShadingModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1358–1361

```
1360 Возвращает Compiler->ShadingModel(InSelectedShadingModel)
```

<a id="sym-1373060"></a>

## FProxyMaterialCompiler::MapARPassthroughCameraUV

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1363 · function

```
int32 FProxyMaterialCompiler::MapARPassthroughCameraUV(int32 UV)
```

Возвращает результат Compiler->MapARPassthroughCameraUV с аргументами UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1363–1366

```
1365 Возвращает Compiler->MapARPassthroughCameraUV(UV)
```

<a id="sym-1373061"></a>

## FProxyMaterialCompiler::EyeAdaptation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1368 · function

```
int32 FProxyMaterialCompiler::EyeAdaptation()
```

Возвращает результат Compiler->EyeAdaptation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1371

```
1370 Возвращает Compiler->EyeAdaptation()
```

<a id="sym-1373062"></a>

## FProxyMaterialCompiler::EyeAdaptationInverse

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1373 · function

```
int32 FProxyMaterialCompiler::EyeAdaptationInverse(int32 LightValueArg,int32 AlphaArg)
```

Возвращает результат Compiler->EyeAdaptationInverse с аргументами LightValueArg, AlphaArg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1373–1376

```
1375 Возвращает Compiler->EyeAdaptationInverse(LightValueArg, AlphaArg)
```

<a id="sym-1373063"></a>

## FProxyMaterialCompiler::IsDevelopmentFeatureEnabled

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1378 · function

```
bool FProxyMaterialCompiler::IsDevelopmentFeatureEnabled(const FName & FeatureName) const
```

Возвращает результат Compiler->IsDevelopmentFeatureEnabled с аргументами FeatureName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1378–1381

```
1380 Возвращает Compiler->IsDevelopmentFeatureEnabled(FeatureName)
```

<a id="sym-1373064"></a>

## FProxyMaterialCompiler::DefaultMaterialAttributes

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1383 · function

```
int32 FProxyMaterialCompiler::DefaultMaterialAttributes()
```

Возвращает результат Compiler->DefaultMaterialAttributes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1383–1386

```
1385 Возвращает Compiler->DefaultMaterialAttributes()
```

<a id="sym-1373065"></a>

## FProxyMaterialCompiler::SetMaterialAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1388 · function

```
int32 FProxyMaterialCompiler::SetMaterialAttribute(int32 MaterialAttributes,int32 Value,const FGuid & AttributeID)
```

Возвращает результат Compiler->SetMaterialAttribute с аргументами MaterialAttributes, Value, AttributeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1388–1391

```
1390 Возвращает Compiler->SetMaterialAttribute(MaterialAttributes, Value, AttributeID)
```

<a id="sym-1373066"></a>

## FProxyMaterialCompiler::BeginScope

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1393 · function

```
int32 FProxyMaterialCompiler::BeginScope()
```

Возвращает результат Compiler->BeginScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1393–1396

```
1395 Возвращает Compiler->BeginScope()
```

<a id="sym-1373067"></a>

## FProxyMaterialCompiler::BeginScope_If

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1398 · function

```
int32 FProxyMaterialCompiler::BeginScope_If(int32 Condition)
```

Возвращает результат Compiler->BeginScope_If с аргументами Condition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1398–1401

```
1400 Возвращает Compiler->BeginScope_If(Condition)
```

<a id="sym-1373068"></a>

## FProxyMaterialCompiler::BeginScope_Else

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1403 · function

```
int32 FProxyMaterialCompiler::BeginScope_Else()
```

Возвращает результат Compiler->BeginScope_Else без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1403–1406

```
1405 Возвращает Compiler->BeginScope_Else()
```

<a id="sym-1373069"></a>

## FProxyMaterialCompiler::BeginScope_For

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1408 · function

```
int32 FProxyMaterialCompiler::BeginScope_For(const UMaterialExpression * Expression,int32 StartIndex,int32 EndIndex,int32 IndexStep)
```

Возвращает результат Compiler->BeginScope_For с аргументами Expression, StartIndex, EndIndex, IndexStep. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1408–1411

```
1410 Возвращает Compiler->BeginScope_For(Expression, StartIndex, EndIndex, IndexStep)
```

<a id="sym-1373070"></a>

## FProxyMaterialCompiler::EndScope

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1413 · function

```
int32 FProxyMaterialCompiler::EndScope()
```

Возвращает результат Compiler->EndScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1413–1416

```
1415 Возвращает Compiler->EndScope()
```

<a id="sym-1373071"></a>

## FProxyMaterialCompiler::ForLoopIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1418 · function

```
int32 FProxyMaterialCompiler::ForLoopIndex(const UMaterialExpression * Expression)
```

Возвращает результат Compiler->ForLoopIndex с аргументами Expression. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1418–1421

```
1420 Возвращает Compiler->ForLoopIndex(Expression)
```

<a id="sym-1373072"></a>

## FProxyMaterialCompiler::ReturnMaterialAttributes

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1423 · function

```
int32 FProxyMaterialCompiler::ReturnMaterialAttributes(int32 MaterialAttributes)
```

Возвращает результат Compiler->ReturnMaterialAttributes с аргументами MaterialAttributes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1423–1426

```
1425 Возвращает Compiler->ReturnMaterialAttributes(MaterialAttributes)
```

<a id="sym-1373073"></a>

## FProxyMaterialCompiler::SetLocal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1428 · function

```
int32 FProxyMaterialCompiler::SetLocal(const FName & LocalName,int32 Value)
```

Возвращает результат Compiler->SetLocal с аргументами LocalName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1428–1431

```
1430 Возвращает Compiler->SetLocal(LocalName, Value)
```

<a id="sym-1373074"></a>

## FProxyMaterialCompiler::GetLocal

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1433 · function

```
int32 FProxyMaterialCompiler::GetLocal(const FName & LocalName)
```

Возвращает результат Compiler->GetLocal с аргументами LocalName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1433–1436

```
1435 Возвращает Compiler->GetLocal(LocalName)
```

<a id="sym-1373075"></a>

## FProxyMaterialCompiler::NeuralOutput

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1438 · function

```
int32 FProxyMaterialCompiler::NeuralOutput(int32 ViewportUV,uint32 NeuralIndexType)
```

Возвращает результат Compiler->NeuralOutput с аргументами ViewportUV, NeuralIndexType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1438–1441

```
1440 Возвращает Compiler->NeuralOutput(ViewportUV, NeuralIndexType)
```

<a id="sym-1373076"></a>

## FProxyMaterialCompiler::SubstrateCreateAndRegisterNullMaterial

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1443 · function

```
int32 FProxyMaterialCompiler::SubstrateCreateAndRegisterNullMaterial()
```

Возвращает результат Compiler->SubstrateCreateAndRegisterNullMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1443–1446

```
1445 Возвращает Compiler->SubstrateCreateAndRegisterNullMaterial()
```

<a id="sym-1373077"></a>

## FProxyMaterialCompiler::SubstrateSlabBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1448 · function

```
int32 FProxyMaterialCompiler::SubstrateSlabBSDF(int32 DiffuseAlbedo,int32 F0,int32 F90,int32 Roughness,int32 Anisotropy,int32 SSSProfileId,int32 SSSMFP,int32 SSSMFPScale,int32 SSSPhaseAniso,int32 SSSType,int32 EmissiveColor,int32 SecondRoughness,int32 SecondRoughnessWeight,int32 SecondRoughnessAsSimpleClearCoat,int32 ClearCoatBottomNormal,int32 FuzzAmount,int32 FuzzColor,int32 FuzzRoughness,int32 Thickness,int32 GlintValue,int32 GlintUV,int32 SpecularProfileId,bool bIsAtTheBottomOfTopology,int32 Normal,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateSlabBSDF с аргументами  DiffuseAlbedo, F0, F90, Roughness, Anisotropy, SSSProfileId, SSSMFP, SSSMFPScale, SSSPhaseAniso, SSSType, EmissiveColor, SecondRoughness, SecondRoughnessWeight, SecondRoughnessAsSimpleClearCoat, ClearCoatBottomNormal, FuzzAmount, FuzzColor, FuzzRoughness, Thickness, GlintValue, GlintUV, SpecularProfileId, bIsAtTheBottomOfTopology, Normal, Tangent, SharedLocalBasisIndexMacro, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1448–1475

```
1462 Возвращает Compiler->SubstrateSlabBSDF( DiffuseAlbedo, F0, F90, Roughness, Anisotropy, SSSProfileId, SSSMFP, SSSMFPScale, SSSPhaseAniso, SSSType, EmissiveColor, SecondRoughness, SecondRoughnessWeight, SecondRoughnessAsSimpleClearCoat, ClearCoatBottomNormal, FuzzAmount, FuzzColor, FuzzRoughness, Thickness, GlintValue, GlintUV, SpecularProfileId, bIsAtTheBottomOfTopology, Normal, Tangent, SharedLocalBasisIndexMacro, PromoteToOperator)
```

<a id="sym-1373078"></a>

## FProxyMaterialCompiler::SubstrateConversionFromLegacy

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1477 · function

```
int32 FProxyMaterialCompiler::SubstrateConversionFromLegacy(bool bHasDynamicShadingModels,int32 BaseColor,int32 Specular,int32 Metallic,int32 Roughness,int32 Anisotropy,int32 SubSurfaceColor,int32 SubSurfaceProfileId,int32 ClearCoat,int32 ClearCoatRoughness,int32 EmissiveColor,int32 Opacity,int32 ThinTranslucentTransmittanceColor,int32 ThinTranslucentSurfaceCoverage,int32 WaterScatteringCoefficients,int32 WaterAbsorptionCoefficients,int32 WaterPhaseG,int32 ColorScaleBehindWater,int32 ShadingModel,int32 Normal,int32 Tangent,const FString & SharedLocalBasisIndexMacro,int32 ClearCoat_Normal,int32 ClearCoat_Tangent,const FString & ClearCoat_SharedLocalBasisIndexMacro,int32 CustomTangent_Tangent,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateConversionFromLegacy с аргументами  bHasDynamicShadingModels, BaseColor, Specular, Metallic, Roughness, Anisotropy, SubSurfaceColor, SubSurfaceProfileId, ClearCoat, ClearCoatRoughness, EmissiveColor, Opacity, ThinTranslucentTransmittanceColor, ThinTranslucentSurfaceCoverage, WaterScatteringCoefficients, WaterAbsorptionCoefficients, WaterPhaseG, ColorScaleBehindWater, ShadingModel, Normal, Tangent, SharedLocalBasisIndexMacro, ClearCoat_Normal, ClearCoat_Tangent, ClearCoat_SharedLocalBasisIndexMacro, CustomTangent_Tangent, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1477–1510

```
1494 Возвращает Compiler->SubstrateConversionFromLegacy( bHasDynamicShadingModels, BaseColor, Specular, Metallic, Roughness, Anisotropy, SubSurfaceColor, SubSurfaceProfileId, ClearCoat, ClearCoatRoughness, EmissiveColor, Opacity, ThinTranslucentTransmittanceColor, ThinTranslucentSurfaceCoverage, WaterScatteringCoefficients, WaterAbsorptionCoefficients, WaterPhaseG, ColorScaleBehindWater, ShadingModel, Normal, Tangent, SharedLocalBasisIndexMacro, ClearCoat_Normal, ClearCoat_Tangent, ClearCoat_SharedLocalBasisIndexMacro, CustomTangent_Tangent, PromoteToOperator)
```

<a id="sym-1373079"></a>

## FProxyMaterialCompiler::SubstrateVolumetricFogCloudBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1512 · function

```
int32 FProxyMaterialCompiler::SubstrateVolumetricFogCloudBSDF(int32 Albedo,int32 Extinction,int32 EmissiveColor,int32 AmbientOcclusion,bool bEmissiveOnly)
```

Возвращает результат Compiler->SubstrateVolumetricFogCloudBSDF с аргументами Albedo, Extinction, EmissiveColor, AmbientOcclusion, bEmissiveOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1512–1515

```
1514 Возвращает Compiler->SubstrateVolumetricFogCloudBSDF(Albedo, Extinction, EmissiveColor, AmbientOcclusion, bEmissiveOnly)
```

<a id="sym-1373080"></a>

## FProxyMaterialCompiler::SubstrateUnlitBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1517 · function

```
int32 FProxyMaterialCompiler::SubstrateUnlitBSDF(int32 EmissiveColor,int32 TransmittanceColor,int32 Normal,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateUnlitBSDF с аргументами EmissiveColor, TransmittanceColor, Normal, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1517–1520

```
1519 Возвращает Compiler->SubstrateUnlitBSDF(EmissiveColor, TransmittanceColor, Normal, PromoteToOperator)
```

<a id="sym-1373081"></a>

## FProxyMaterialCompiler::SubstrateUIBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1522 · function

```
int32 FProxyMaterialCompiler::SubstrateUIBSDF(int32 EmissiveColor,int32 Opacity,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateUIBSDF с аргументами EmissiveColor, Opacity, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1522–1525

```
1524 Возвращает Compiler->SubstrateUIBSDF(EmissiveColor, Opacity, PromoteToOperator)
```

<a id="sym-1373082"></a>

## FProxyMaterialCompiler::SubstrateHairBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1527 · function

```
int32 FProxyMaterialCompiler::SubstrateHairBSDF(int32 BaseColor,int32 Scatter,int32 Specular,int32 Roughness,int32 Backlit,int32 EmissiveColor,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateHairBSDF с аргументами BaseColor, Scatter, Specular, Roughness, Backlit, EmissiveColor, Tangent, SharedLocalBasisIndexMacro, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1527–1530

```
1529 Возвращает Compiler->SubstrateHairBSDF(BaseColor, Scatter, Specular, Roughness, Backlit, EmissiveColor, Tangent, SharedLocalBasisIndexMacro, PromoteToOperator)
```

<a id="sym-1373083"></a>

## FProxyMaterialCompiler::SubstrateEyeBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1532 · function

```
int32 FProxyMaterialCompiler::SubstrateEyeBSDF(int32 DiffuseAlbedo,int32 Roughness,int32 IrisMask,int32 IrisDistance,int32 IrisNormal,int32 IrisPlaneNormal,int32 SSSProfileId,int32 EmissiveColor,int32 CorneaNormal,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateEyeBSDF с аргументами DiffuseAlbedo, Roughness, IrisMask, IrisDistance, IrisNormal, IrisPlaneNormal, SSSProfileId, EmissiveColor, CorneaNormal, SharedLocalBasisIndexMacro, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1532–1535

```
1534 Возвращает Compiler->SubstrateEyeBSDF(DiffuseAlbedo, Roughness, IrisMask, IrisDistance, IrisNormal, IrisPlaneNormal, SSSProfileId, EmissiveColor, CorneaNormal, SharedLocalBasisIndexMacro, PromoteToOperator)
```

<a id="sym-1373084"></a>

## FProxyMaterialCompiler::SubstrateSingleLayerWaterBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1537 · function

```
int32 FProxyMaterialCompiler::SubstrateSingleLayerWaterBSDF(int32 BaseColor,int32 Metallic,int32 Specular,int32 Roughness,int32 EmissiveColor,int32 TopMaterialOpacity,int32 WaterAlbedo,int32 WaterExtinction,int32 WaterPhaseG,int32 ColorScaleBehindWater,int32 Normal,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateSingleLayerWaterBSDF с аргументами  BaseColor, Metallic, Specular, Roughness, EmissiveColor, TopMaterialOpacity, WaterAlbedo, WaterExtinction, WaterPhaseG, ColorScaleBehindWater, Normal, SharedLocalBasisIndexMacro, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1537–1544

```
1541 Возвращает Compiler->SubstrateSingleLayerWaterBSDF( BaseColor, Metallic, Specular, Roughness, EmissiveColor, TopMaterialOpacity, WaterAlbedo, WaterExtinction, WaterPhaseG, ColorScaleBehindWater, Normal, SharedLocalBasisIndexMacro, PromoteToOperator)
```

<a id="sym-1373085"></a>

## FProxyMaterialCompiler::SubstrateToonBSDF

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1546 · function

```
int32 FProxyMaterialCompiler::SubstrateToonBSDF(int32 ToonProfileId,int32 BaseColor,int32 Metallic,int32 Specular,int32 Roughness,int32 EmissiveColor,int32 Normal,int32 PatternUVs,int32 Anisotropy,int32 Tangent,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateToonBSDF с аргументами  ToonProfileId, BaseColor, Metallic, Specular, Roughness, EmissiveColor, Normal, PatternUVs, Anisotropy, Tangent, SharedLocalBasisIndexMacro, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1546–1561

```
1554 Возвращает Compiler->SubstrateToonBSDF( ToonProfileId, BaseColor, Metallic, Specular, Roughness, EmissiveColor, Normal, PatternUVs, Anisotropy, Tangent, SharedLocalBasisIndexMacro, PromoteToOperator)
```

<a id="sym-1373086"></a>

## FProxyMaterialCompiler::SubstrateHorizontalMixing

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1563 · function

```
int32 FProxyMaterialCompiler::SubstrateHorizontalMixing(int32 Background,int32 Foreground,int32 Mix,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

Возвращает результат Compiler->SubstrateHorizontalMixing с аргументами Background, Foreground, Mix, OperatorIndex, MaxDistanceFromLeaves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1563–1566

```
1565 Возвращает Compiler->SubstrateHorizontalMixing(Background, Foreground, Mix, OperatorIndex, MaxDistanceFromLeaves)
```

<a id="sym-1373087"></a>

## FProxyMaterialCompiler::SubstrateHorizontalMixingParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1568 · function

```
int32 FProxyMaterialCompiler::SubstrateHorizontalMixingParameterBlending(int32 Background,int32 Foreground,int32 HorizontalMixCodeChunk,int32 NormalMixCodeChunk,const FString & SharedLocalBasisIndexMacro,int32 BackgroundBSDFNormalCodeChunk,int32 ForegroundBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateHorizontalMixingParameterBlending с аргументами Background, Foreground, HorizontalMixCodeChunk, NormalMixCodeChunk, SharedLocalBasisIndexMacro, BackgroundBSDFNormalCodeChunk, ForegroundBSDFNormalCodeChunk, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1568–1571

```
1570 Возвращает Compiler->SubstrateHorizontalMixingParameterBlending(Background, Foreground, HorizontalMixCodeChunk, NormalMixCodeChunk, SharedLocalBasisIndexMacro, BackgroundBSDFNormalCodeChunk, ForegroundBSDFNormalCodeChunk, PromoteToOperator)
```

<a id="sym-1373088"></a>

## FProxyMaterialCompiler::SubstrateVerticalLayering

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1573 · function

```
int32 FProxyMaterialCompiler::SubstrateVerticalLayering(int32 Top,int32 Base,int32 Thickness,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

Возвращает результат Compiler->SubstrateVerticalLayering с аргументами Top, Base, Thickness, OperatorIndex, MaxDistanceFromLeaves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1573–1576

```
1575 Возвращает Compiler->SubstrateVerticalLayering(Top, Base, Thickness, OperatorIndex, MaxDistanceFromLeaves)
```

<a id="sym-1373089"></a>

## FProxyMaterialCompiler::SubstrateVerticalLayeringParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1578 · function

```
int32 FProxyMaterialCompiler::SubstrateVerticalLayeringParameterBlending(int32 Top,int32 Base,int32 Thickness,const FString & SharedLocalBasisIndexMacro,int32 TopBSDFNormalCodeChunk,int32 BaseBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateVerticalLayeringParameterBlending с аргументами Top, Base, Thickness, SharedLocalBasisIndexMacro, TopBSDFNormalCodeChunk, BaseBSDFNormalCodeChunk, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1578–1581

```
1580 Возвращает Compiler->SubstrateVerticalLayeringParameterBlending(Top, Base, Thickness, SharedLocalBasisIndexMacro, TopBSDFNormalCodeChunk, BaseBSDFNormalCodeChunk, PromoteToOperator)
```

<a id="sym-1373090"></a>

## FProxyMaterialCompiler::SubstrateAdd

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1583 · function

```
int32 FProxyMaterialCompiler::SubstrateAdd(int32 A,int32 B,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

Возвращает результат Compiler->SubstrateAdd с аргументами A, B, OperatorIndex, MaxDistanceFromLeaves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1583–1586

```
1585 Возвращает Compiler->SubstrateAdd(A, B, OperatorIndex, MaxDistanceFromLeaves)
```

<a id="sym-1373091"></a>

## FProxyMaterialCompiler::SubstrateAddParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1588 · function

```
int32 FProxyMaterialCompiler::SubstrateAddParameterBlending(int32 A,int32 B,int32 AMixWeight,const FString & SharedLocalBasisIndexMacro,int32 ABSDFNormalCodeChunk,int32 BBSDFNormalCodeChunk,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateAddParameterBlending с аргументами A, B, AMixWeight, SharedLocalBasisIndexMacro, ABSDFNormalCodeChunk, BBSDFNormalCodeChunk, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1588–1591

```
1590 Возвращает Compiler->SubstrateAddParameterBlending(A, B, AMixWeight, SharedLocalBasisIndexMacro, ABSDFNormalCodeChunk, BBSDFNormalCodeChunk, PromoteToOperator)
```

<a id="sym-1373092"></a>

## FProxyMaterialCompiler::SubstrateWeight

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1593 · function

```
int32 FProxyMaterialCompiler::SubstrateWeight(int32 A,int32 Weight,int OperatorIndex,uint32 MaxDistanceFromLeaves)
```

Возвращает результат Compiler->SubstrateWeight с аргументами A, Weight, OperatorIndex, MaxDistanceFromLeaves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1593–1596

```
1595 Возвращает Compiler->SubstrateWeight(A, Weight, OperatorIndex, MaxDistanceFromLeaves)
```

<a id="sym-1373093"></a>

## FProxyMaterialCompiler::SubstrateThinFilm

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1597 · function

```
int32 FProxyMaterialCompiler::SubstrateThinFilm(int32 NormalCodeChunk,int32 SpecularColorCodeChunk,int32 EdgeSpecularColorCodeChunk,int32 ThicknessCodeChunk,int32 IORCodeChunk,int32 OutputIndex)
```

Возвращает результат Compiler->SubstrateThinFilm с аргументами NormalCodeChunk, SpecularColorCodeChunk, EdgeSpecularColorCodeChunk, ThicknessCodeChunk, IORCodeChunk, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1597–1600

```
1599 Возвращает Compiler->SubstrateThinFilm(NormalCodeChunk, SpecularColorCodeChunk, EdgeSpecularColorCodeChunk, ThicknessCodeChunk, IORCodeChunk, OutputIndex)
```

<a id="sym-1373094"></a>

## FProxyMaterialCompiler::SubstrateWeightParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1602 · function

```
int32 FProxyMaterialCompiler::SubstrateWeightParameterBlending(int32 A,int32 Weight,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateWeightParameterBlending с аргументами A, Weight, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1602–1605

```
1604 Возвращает Compiler->SubstrateWeightParameterBlending(A, Weight, PromoteToOperator)
```

<a id="sym-1373095"></a>

## FProxyMaterialCompiler::SubstrateTransmittanceToMFP

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1607 · function

```
int32 FProxyMaterialCompiler::SubstrateTransmittanceToMFP(int32 TransmittanceColor,int32 DesiredThickness,int32 OutputIndex)
```

Возвращает результат Compiler->SubstrateTransmittanceToMFP с аргументами TransmittanceColor, DesiredThickness, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1607–1610

```
1609 Возвращает Compiler->SubstrateTransmittanceToMFP(TransmittanceColor, DesiredThickness, OutputIndex)
```

<a id="sym-1373096"></a>

## FProxyMaterialCompiler::SubstrateSelectParameterBlending

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1612 · function

```
int32 FProxyMaterialCompiler::SubstrateSelectParameterBlending(int32 A,int32 B,int32 SelectValue,const FString & SharedLocalBasisIndexMacro,FSubstrateOperator * PromoteToOperator)
```

Возвращает результат Compiler->SubstrateSelectParameterBlending с аргументами A, B, SelectValue, SharedLocalBasisIndexMacro, PromoteToOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1612–1615

```
1614 Возвращает Compiler->SubstrateSelectParameterBlending(A, B, SelectValue, SharedLocalBasisIndexMacro, PromoteToOperator)
```

<a id="sym-1373097"></a>

## FProxyMaterialCompiler::SubstrateMetalnessToDiffuseAlbedoF0

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1617 · function

```
int32 FProxyMaterialCompiler::SubstrateMetalnessToDiffuseAlbedoF0(int32 BaseColor,int32 Specular,int32 Metallic,int32 OutputIndex)
```

Возвращает результат Compiler->SubstrateMetalnessToDiffuseAlbedoF0 с аргументами BaseColor, Specular, Metallic, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1617–1620

```
1619 Возвращает Compiler->SubstrateMetalnessToDiffuseAlbedoF0(BaseColor, Specular, Metallic, OutputIndex)
```

<a id="sym-1373098"></a>

## FProxyMaterialCompiler::SubstrateHazinessToSecondaryRoughness

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1622 · function

```
int32 FProxyMaterialCompiler::SubstrateHazinessToSecondaryRoughness(int32 BaseRoughness,int32 Haziness,int32 OutputIndex)
```

Возвращает результат Compiler->SubstrateHazinessToSecondaryRoughness с аргументами BaseRoughness, Haziness, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1622–1625

```
1624 Возвращает Compiler->SubstrateHazinessToSecondaryRoughness(BaseRoughness, Haziness, OutputIndex)
```

<a id="sym-1373099"></a>

## FProxyMaterialCompiler::SubstrateCompilePreview

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1627 · function

```
int32 FProxyMaterialCompiler::SubstrateCompilePreview(int32 SubstrateDataCodeChunk)
```

Возвращает результат Compiler->SubstrateCompilePreview с аргументами SubstrateDataCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1627–1630

```
1629 Возвращает Compiler->SubstrateCompilePreview(SubstrateDataCodeChunk)
```

<a id="sym-1373100"></a>

## FProxyMaterialCompiler::SubstrateSkipsOpacityEvaluation

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1632 · function

```
bool FProxyMaterialCompiler::SubstrateSkipsOpacityEvaluation()
```

Возвращает результат Compiler->SubstrateSkipsOpacityEvaluation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1632–1635

```
1634 Возвращает Compiler->SubstrateSkipsOpacityEvaluation()
```

<a id="sym-1373101"></a>

## FProxyMaterialCompiler::SubstrateTreeStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1637 · function

```
FGuid FProxyMaterialCompiler::SubstrateTreeStackPush(UMaterialExpression * Expression,uint32 InputIndex)
```

Возвращает результат Compiler->SubstrateTreeStackPush с аргументами Expression, InputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1637–1640

```
1639 Возвращает Compiler->SubstrateTreeStackPush(Expression, InputIndex)
```

<a id="sym-1373102"></a>

## FProxyMaterialCompiler::SubstrateTreeStackGetPathUniqueId

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1641 · function

```
FGuid FProxyMaterialCompiler::SubstrateTreeStackGetPathUniqueId()
```

Возвращает результат Compiler->SubstrateTreeStackGetPathUniqueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1641–1644

```
1643 Возвращает Compiler->SubstrateTreeStackGetPathUniqueId()
```

<a id="sym-1373103"></a>

## FProxyMaterialCompiler::SubstrateTreeStackGetParentPathUniqueId

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1645 · function

```
FGuid FProxyMaterialCompiler::SubstrateTreeStackGetParentPathUniqueId()
```

Возвращает результат Compiler->SubstrateTreeStackGetParentPathUniqueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1645–1648

```
1647 Возвращает Compiler->SubstrateTreeStackGetParentPathUniqueId()
```

<a id="sym-1373104"></a>

## FProxyMaterialCompiler::SubstrateTreeStackPop

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1649 · function

```
void FProxyMaterialCompiler::SubstrateTreeStackPop()
```

Передаёт управление Compiler->SubstrateTreeStackPop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1649–1652

```
1651 Вызывает Compiler->SubstrateTreeStackPop()
```

<a id="sym-1373105"></a>

## FProxyMaterialCompiler::GetSubstrateTreeOutOfStackDepthOccurred

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1653 · function

```
bool FProxyMaterialCompiler::GetSubstrateTreeOutOfStackDepthOccurred()
```

Возвращает результат Compiler->GetSubstrateTreeOutOfStackDepthOccurred без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1653–1656

```
1655 Возвращает Compiler->GetSubstrateTreeOutOfStackDepthOccurred()
```

<a id="sym-1373106"></a>

## FProxyMaterialCompiler::SubstrateThicknessStackGetThicknessIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1658 · function

```
int32 FProxyMaterialCompiler::SubstrateThicknessStackGetThicknessIndex()
```

Возвращает результат Compiler->SubstrateThicknessStackGetThicknessIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1658–1661

```
1660 Возвращает Compiler->SubstrateThicknessStackGetThicknessIndex()
```

<a id="sym-1373107"></a>

## FProxyMaterialCompiler::SubstrateThicknessStackGetThicknessCode

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1662 · function

```
int32 FProxyMaterialCompiler::SubstrateThicknessStackGetThicknessCode(int32 Index)
```

Возвращает результат Compiler->SubstrateThicknessStackGetThicknessCode с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1662–1665

```
1664 Возвращает Compiler->SubstrateThicknessStackGetThicknessCode(Index)
```

<a id="sym-1373108"></a>

## FProxyMaterialCompiler::SubstrateThicknessStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1666 · function

```
int32 FProxyMaterialCompiler::SubstrateThicknessStackPush(UMaterialExpression * Expression,FScalarMaterialInput * Input)
```

Возвращает результат Compiler->SubstrateThicknessStackPush с аргументами Expression, Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1666–1669

```
1668 Возвращает Compiler->SubstrateThicknessStackPush(Expression, Input)
```

<a id="sym-1373109"></a>

## FProxyMaterialCompiler::SubstrateThicknessStackPush

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1670 · function

```
int32 FProxyMaterialCompiler::SubstrateThicknessStackPush(UMaterialExpression * Expression,FExpressionInput * Input)
```

Возвращает результат Compiler->SubstrateThicknessStackPush с аргументами Expression, Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1670–1673

```
1672 Возвращает Compiler->SubstrateThicknessStackPush(Expression, Input)
```

<a id="sym-1373110"></a>

## FProxyMaterialCompiler::SubstrateThicknessStackPop

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1674 · function

```
void FProxyMaterialCompiler::SubstrateThicknessStackPop()
```

Передаёт управление Compiler->SubstrateThicknessStackPop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1674–1677

```
1676 Вызывает Compiler->SubstrateThicknessStackPop()
```

<a id="sym-1373111"></a>

## FProxyMaterialCompiler::GetSubstrateTranslatorData

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1678 · function

```
struct:FSubstrateTranslatorDataInterface & FProxyMaterialCompiler::GetSubstrateTranslatorData()
```

Возвращает результат Compiler->GetSubstrateTranslatorData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1678–1681

```
1680 Возвращает Compiler->GetSubstrateTranslatorData()
```

<a id="sym-1373112"></a>

## FProxyMaterialCompiler::SubstrateCompilationRegisterOperator

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1683 · function

```
FSubstrateOperator & FProxyMaterialCompiler::SubstrateCompilationRegisterOperator(int32 OperatorType,FGuid SubstrateExpressionGuid,FGuid ChildMaterialExpressionGuid,UMaterialExpression * Parent,FGuid SubstrateParentExpressionGuid,bool bUseParameterBlending=false)
```

Возвращает результат Compiler->SubstrateCompilationRegisterOperator с аргументами OperatorType, SubstrateExpressionGuid, ChildMaterialExpressionGuid, Parent, SubstrateParentExpressionGuid, bUseParameterBlending. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1683–1686

```
1685 Возвращает Compiler->SubstrateCompilationRegisterOperator(OperatorType, SubstrateExpressionGuid, ChildMaterialExpressionGuid, Parent, SubstrateParentExpressionGuid, bUseParameterBlending)
```

<a id="sym-1373113"></a>

## FProxyMaterialCompiler::SubstrateCompilationGetOperator

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1688 · function

```
FSubstrateOperator & FProxyMaterialCompiler::SubstrateCompilationGetOperator(FGuid SubstrateExpressionGuid)
```

Возвращает результат Compiler->SubstrateCompilationGetOperator с аргументами SubstrateExpressionGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1688–1691

```
1690 Возвращает Compiler->SubstrateCompilationGetOperator(SubstrateExpressionGuid)
```

<a id="sym-1373114"></a>

## FProxyMaterialCompiler::SubstrateCompilationGetOperatorFromIndex

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1693 · function

```
FSubstrateOperator * FProxyMaterialCompiler::SubstrateCompilationGetOperatorFromIndex(int32 OperatorIndex)
```

Возвращает результат Compiler->SubstrateCompilationGetOperatorFromIndex с аргументами OperatorIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1693–1696

```
1695 Возвращает Compiler->SubstrateCompilationGetOperatorFromIndex(OperatorIndex)
```

<a id="sym-1373115"></a>

## FProxyMaterialCompiler::SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1699 · function

```
int32 FProxyMaterialCompiler::SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 ACodeChunk,int32 BCodeChunk)
```

Возвращает результат Compiler->SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk с аргументами ACodeChunk, BCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1699–1702

```
1701 Возвращает Compiler->SubstrateAddParameterBlendingBSDFCoverageToNormalMixCodeChunk(ACodeChunk, BCodeChunk)
```

<a id="sym-1373116"></a>

## FProxyMaterialCompiler::SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1704 · function

```
int32 FProxyMaterialCompiler::SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 TopCodeChunk)
```

Возвращает результат Compiler->SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk с аргументами TopCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1704–1707

```
1706 Возвращает Compiler->SubstrateVerticalLayeringParameterBlendingBSDFCoverageToNormalMixCodeChunk(TopCodeChunk)
```

<a id="sym-1373117"></a>

## FProxyMaterialCompiler::SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1709 · function

```
int32 FProxyMaterialCompiler::SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk(int32 BackgroundCodeChunk,int32 ForegroundCodeChunk,int32 HorizontalMixCodeChunk)
```

Возвращает результат Compiler->SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk с аргументами BackgroundCodeChunk, ForegroundCodeChunk, HorizontalMixCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1709–1712

```
1711 Возвращает Compiler->SubstrateHorizontalMixingParameterBlendingBSDFCoverageToNormalMixCodeChunk(BackgroundCodeChunk, ForegroundCodeChunk, HorizontalMixCodeChunk)
```

<a id="sym-1373118"></a>

## FProxyMaterialCompiler::SubstrateCompilationInfoRegisterSharedLocalBasis

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1714 · function

```
FSubstrateRegisteredSharedLocalBasis FProxyMaterialCompiler::SubstrateCompilationInfoRegisterSharedLocalBasis(int32 NormalCodeChunk)
```

Возвращает результат Compiler->SubstrateCompilationInfoRegisterSharedLocalBasis с аргументами NormalCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1714–1717

```
1716 Возвращает Compiler->SubstrateCompilationInfoRegisterSharedLocalBasis(NormalCodeChunk)
```

<a id="sym-1373119"></a>

## FProxyMaterialCompiler::SubstrateCompilationInfoRegisterSharedLocalBasis

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1719 · function

```
FSubstrateRegisteredSharedLocalBasis FProxyMaterialCompiler::SubstrateCompilationInfoRegisterSharedLocalBasis(int32 NormalCodeChunk,int32 TangentCodeChunk)
```

Возвращает результат Compiler->SubstrateCompilationInfoRegisterSharedLocalBasis с аргументами NormalCodeChunk, TangentCodeChunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1719–1722

```
1721 Возвращает Compiler->SubstrateCompilationInfoRegisterSharedLocalBasis(NormalCodeChunk, TangentCodeChunk)
```

<a id="sym-1373120"></a>

## FProxyMaterialCompiler::GetSubstrateSharedLocalBasisIndexMacro

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1724 · function

```
FString FProxyMaterialCompiler::GetSubstrateSharedLocalBasisIndexMacro(const FSubstrateRegisteredSharedLocalBasis & SharedLocalBasis)
```

Возвращает результат Compiler->GetSubstrateSharedLocalBasisIndexMacro с аргументами SharedLocalBasis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1724–1727

```
1726 Возвращает Compiler->GetSubstrateSharedLocalBasisIndexMacro(SharedLocalBasis)
```

<a id="sym-1373121"></a>

## FScopedMaterialCompilerAttribute::FScopedMaterialCompilerAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1738 · function

```
FScopedMaterialCompilerAttribute::FScopedMaterialCompilerAttribute(FMaterialCompiler * InCompiler,const FGuid & InAttributeID)
```

AST · строки 1738–1744

```
1739 Инициализирует — : Compiler(InCompiler) , AttributeID(InAttributeID)
1742 Вызывает check(Compiler)
1743 Вызывает Compiler->PushMaterialAttribute(AttributeID)
```

<a id="sym-1373122"></a>

## FScopedMaterialCompilerAttribute::~FScopedMaterialCompilerAttribute

Source/Runtime/Engine/Public/MaterialCompiler.h, строка 1746 · function

```
FScopedMaterialCompilerAttribute::~FScopedMaterialCompilerAttribute()
```

AST · строки 1746–1749

```
1748 Вызывает verify(AttributeID == Compiler->PopMaterialAttribute())
```

<a id="sym-1373123"></a>

## MaterialDomainString

Source/Runtime/Engine/Public/MaterialDomain.h, строка 32 · prototype

```
FString MaterialDomainString(EMaterialDomain MaterialDomain)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333788)

<a id="sym-1373124"></a>

## FExpressionInput::FExpressionInput

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 50 · function

```
FExpressionInput::FExpressionInput()
```

AST · строки 50–59

```
51 Инициализирует — : OutputIndex(0) , Mask(0) , MaskR(0) , MaskG(0) , MaskB(0) , MaskA(0)
58 Записывает в Expression значение nullptr
```

<a id="sym-1373125"></a>

## FExpressionInput::Serialize

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 62 · prototype

```
bool FExpressionInput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337836)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1373126"></a>

## FExpressionInput::Compile

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 65 · prototype

```
int32 FExpressionInput::Compile(class FMaterialCompiler * Compiler)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337830)

<a id="sym-1373127"></a>

## FExpressionInput::IsConnected

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 72 · function

```
bool FExpressionInput::IsConnected() const
```

AST · строки 72–75

```
74 Возвращает (nullptr != Expression)
```

<a id="sym-1373128"></a>

## FExpressionInput::IsConstant

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 78 · function

```
bool FExpressionInput::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1373129"></a>

## FExpressionInput::Connect

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 81 · prototype

```
void FExpressionInput::Connect(int32 InOutputIndex,class UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337831)

Комментарий исходника

```
Connects output of InExpression to this input
```

<a id="sym-1373130"></a>

## FExpressionInput::GetTracedInput

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 84 · prototype

```
FExpressionInput FExpressionInput::GetTracedInput() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337832)

Комментарий исходника

```
If this input goes through reroute nodes or other paths that should not affect code, trace back on the input chain.
```

<a id="sym-1373131"></a>

## FExpressionInput::SetMask

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 87 · function

```
void FExpressionInput::SetMask(int32 UseMask,int32 R,int32 G,int32 B,int32 A)
```

AST · строки 87–94

```
89 Записывает в Mask значение UseMask
90 Записывает в MaskR значение R
91 Записывает в MaskG значение G
92 Записывает в MaskB значение B
93 Записывает в MaskA значение A
```

<a id="sym-1373132"></a>

## FExpressionInput::GetConnectedOutput

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 97 · prototype

```
FExpressionOutput * FExpressionInput::GetConnectedOutput() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337833)

Комментарий исходника

```
Returns the connected expression output if this input is connected to one,	nullptr otherwise.
```

<a id="sym-1373133"></a>

## FExpressionOutput::FExpressionOutput

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 126 · function

```
FExpressionOutput::FExpressionOutput(int32 InMask=0,int32 InMaskR=0,int32 InMaskG=0,int32 InMaskB=0,int32 InMaskA=0)
```

AST · строки 126–132

```
127 Инициализирует — : Mask(InMask) , MaskR(InMaskR) , MaskG(InMaskG) , MaskB(InMaskB) , MaskA(InMaskA)
132 Пустое тело функции.
```

<a id="sym-1373134"></a>

## FExpressionOutput::FExpressionOutput

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 134 · function

```
FExpressionOutput::FExpressionOutput(FName InOutputName,int32 InMask=0,int32 InMaskR=0,int32 InMaskG=0,int32 InMaskB=0,int32 InMaskA=0)
```

AST · строки 134–141

```
135 Инициализирует — : OutputName(InOutputName) , Mask(InMask) , MaskR(InMaskR) , MaskG(InMaskG) , MaskB(InMaskB) , MaskA(InMaskA)
141 Пустое тело функции.
```

<a id="sym-1373135"></a>

## FExpressionOutput::SetMask

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 144 · function

```
void FExpressionOutput::SetMask(int32 UseMask,int32 R,int32 G,int32 B,int32 A)
```

AST · строки 144–151

```
146 Записывает в Mask значение UseMask
147 Записывает в MaskR значение R
148 Записывает в MaskG значение G
149 Записывает в MaskB значение B
150 Записывает в MaskA значение A
```

<a id="sym-1373136"></a>

## FMaterialInput::FMaterialInput

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 160 · function

```
FMaterialInput::FMaterialInput()
```

AST · строки 160–164

```
162 Записывает в UseConstant значение 0
163 Записывает в Constant значение {}
```

<a id="sym-1373137"></a>

## FMaterialInput::IsConstant

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 167 · function

```
bool FMaterialInput::IsConstant() const
```

AST · строки 167–167

```
167 Возвращает UseConstant
```

<a id="sym-1373138"></a>

## FColorMaterialInput::CompileWithDefault

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 177 · prototype

```
int32 FColorMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337853)

<a id="sym-1373139"></a>

## FColorMaterialInput::Serialize

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 180 · prototype

```
bool FColorMaterialInput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337837)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1373140"></a>

## FColorMaterialInput::DefaultValueChanged

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 181 · prototype

```
void FColorMaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337844)

<a id="sym-1373141"></a>

## FColorMaterialInput::GetDefaultValue

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 182 · prototype

```
FString FColorMaterialInput::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337845)

<a id="sym-1373142"></a>

## FScalarMaterialInput::CompileWithDefault

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 200 · prototype

```
int32 FScalarMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337854)

<a id="sym-1373143"></a>

## FScalarMaterialInput::Serialize

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 203 · prototype

```
bool FScalarMaterialInput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337838)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1373144"></a>

## FScalarMaterialInput::DefaultValueChanged

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 204 · prototype

```
void FScalarMaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337846)

<a id="sym-1373145"></a>

## FScalarMaterialInput::GetDefaultValue

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 205 · prototype

```
FString FScalarMaterialInput::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337847)

<a id="sym-1373146"></a>

## FShadingModelMaterialInput::CompileWithDefault

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 222 · prototype

```
int32 FShadingModelMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337855)

<a id="sym-1373147"></a>

## FShadingModelMaterialInput::Serialize

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 225 · prototype

```
bool FShadingModelMaterialInput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337839)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1373148"></a>

## FShadingModelMaterialInput::DefaultValueChanged

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 226 · prototype

```
void FShadingModelMaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373149"></a>

## FShadingModelMaterialInput::GetDefaultValue

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 227 · prototype

```
FString FShadingModelMaterialInput::GetDefaultValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1373150"></a>

## FSubstrateMaterialInput::CompileWithDefault

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 243 · prototype

```
int32 FSubstrateMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337856)

<a id="sym-1373151"></a>

## FSubstrateMaterialInput::Serialize

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 246 · prototype

```
bool FSubstrateMaterialInput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337840)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1373152"></a>

## FSubstrateMaterialInput::DefaultValueChanged

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 247 · prototype

```
void FSubstrateMaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373153"></a>

## FSubstrateMaterialInput::GetDefaultValue

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 248 · prototype

```
FString FSubstrateMaterialInput::GetDefaultValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1373154"></a>

## FVectorMaterialInput::CompileWithDefault

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 264 · prototype

```
int32 FVectorMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337857)

<a id="sym-1373155"></a>

## FVectorMaterialInput::Serialize

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 267 · prototype

```
bool FVectorMaterialInput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337841)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1373156"></a>

## FVectorMaterialInput::DefaultValueChanged

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 268 · prototype

```
void FVectorMaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337850)

<a id="sym-1373157"></a>

## FVectorMaterialInput::GetDefaultValue

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 269 · prototype

```
FString FVectorMaterialInput::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337851)

<a id="sym-1373158"></a>

## FVector2MaterialInput::CompileWithDefault

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 286 · prototype

```
int32 FVector2MaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337858)

<a id="sym-1373159"></a>

## FVector2MaterialInput::Serialize

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 289 · prototype

```
bool FVector2MaterialInput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337842)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1373160"></a>

## FVector2MaterialInput::DefaultValueChanged

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 290 · prototype

```
void FVector2MaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337848)

<a id="sym-1373161"></a>

## FVector2MaterialInput::GetDefaultValue

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 291 · prototype

```
FString FVector2MaterialInput::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337849)

<a id="sym-1373162"></a>

## FMaterialAttributesInput::FMaterialAttributesInput

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 307 · function

```
FMaterialAttributesInput::FMaterialAttributesInput()
```

AST · строки 307–312

```
308 Инициализирует — : PropertyConnectedMask(0)
311 Операция — static_assert((uint64)(MP_MaterialAttributes)-1 < (8 * sizeof(PropertyConnectedMask)), "PropertyConnectedMask cannot contain entire EMaterialProperty enumeration.");
```

<a id="sym-1373163"></a>

## FMaterialAttributesInput::CompileWithDefault

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 315 · prototype

```
int32 FMaterialAttributesInput::CompileWithDefault(class FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337859)

<a id="sym-1373164"></a>

## FMaterialAttributesInput::IsConnected

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 316 · function

```
bool FMaterialAttributesInput::IsConnected(EMaterialProperty Property)
```

AST · строки 316–316

```
316 Возвращает ((PropertyConnectedMask >> (uint64)Property) & 0x1) != 0
```

<a id="sym-1373165"></a>

## FMaterialAttributesInput::IsConnected

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 317 · function

```
bool FMaterialAttributesInput::IsConnected() const
```

Возвращает результат FExpressionInput::IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает FExpressionInput::IsConnected()
```

<a id="sym-1373166"></a>

## FMaterialAttributesInput::SetConnectedProperty

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 318 · function

```
void FMaterialAttributesInput::SetConnectedProperty(EMaterialProperty Property,bool bIsConnected)
```

AST · строки 318–321

```
320 Записывает в PropertyConnectedMask значение bIsConnected ? PropertyConnectedMask | (1ull << (uint64)Property) : PropertyConnectedMask & ~(1ull << (uint64)Property)
```

<a id="sym-1373167"></a>

## FMaterialAttributesInput::Serialize

Source/Runtime/Engine/Public/MaterialExpressionIO.h, строка 325 · prototype

```
bool FMaterialAttributesInput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337843)

Комментарий исходника

```
ICPPStructOps interface
```

<a id="sym-1373168"></a>

## FMaterialExpressionSettings::Get

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 17 · prototype

```
FMaterialExpressionSettings * FMaterialExpressionSettings::Get()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334245)

Комментарий исходника

```
Gets singleton instance
```

<a id="sym-1373169"></a>

## FMaterialExpressionSettings::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 20 · prototype

```
FMaterialExpressionSettings::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsClassPathAllowed,const FTopLevelAssetPath &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsClassPathAllowed,const FTopLevelAssetPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1373170"></a>

## FMaterialExpressionSettings::RegisterIsClassPathAllowedDelegate

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 22 · prototype

```
void FMaterialExpressionSettings::RegisterIsClassPathAllowedDelegate(const FName OwnerName,FOnIsClassPathAllowed Delegate)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334246)

<a id="sym-1373171"></a>

## FMaterialExpressionSettings::UnregisterIsClassPathAllowedDelegate

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 23 · prototype

```
void FMaterialExpressionSettings::UnregisterIsClassPathAllowedDelegate(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334247)

<a id="sym-1373172"></a>

## FMaterialExpressionSettings::IsClassPathAllowed

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 24 · prototype

```
bool FMaterialExpressionSettings::IsClassPathAllowed(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334248)

<a id="sym-1373173"></a>

## FMaterialExpressionSettings::HasClassPathFiltering

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 25 · prototype

```
bool FMaterialExpressionSettings::HasClassPathFiltering() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334249)

<a id="sym-1373174"></a>

## FMaterialExpressionSettings::FMaterialExpressionSettings

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 28 · prototype

```
FMaterialExpressionSettings::FMaterialExpressionSettings()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1373175"></a>

## FMaterialExpressionSettings::~FMaterialExpressionSettings

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 29 · prototype

```
FMaterialExpressionSettings::~FMaterialExpressionSettings()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1373176"></a>

## IsExpressionClassPermitted

Source/Runtime/Engine/Public/MaterialExpressionSettings.h, строка 41 · prototype

```
bool IsExpressionClassPermitted(const UClass * const Class)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334250)

Комментарий исходника

```
Returns whether the specified class of material expression is permitted.
For instance, custom expressions are not permitted in certain UE editor configurations for client generated materials.
```

<a id="sym-1373177"></a>

## FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 50 · prototype

```
FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext(TUniqueFunction<void (const void * Data,uint64 Size)> && HashFunction,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337551)

Комментарий исходника

```
Construct a Context that is emitting variables into a binary-formatted shader DDC key or into a material
dependencies hash function.
```

<a id="sym-1373178"></a>

## FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 53 · prototype

```
FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext(FString & InResultString,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337552)

Комментарий исходника

```
Construct a Context that is emitting variables into a text-formatted shader DDC key.
```

<a id="sym-1373179"></a>

## FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 55 · prototype

```
FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext(FCbWriter & InWriter,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337553)

Комментарий исходника

```
Construct a Context that is saving data to compact binary.
```

<a id="sym-1373180"></a>

## FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 57 · prototype

```
FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext(FCbObjectView LoadRoot,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337554)

Комментарий исходника

```
Construct a Context that is loading data from compact binary.
```

<a id="sym-1373181"></a>

## FMaterialKeyGeneratorContext::~FMaterialKeyGeneratorContext

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 58 · prototype

```
FMaterialKeyGeneratorContext::~FMaterialKeyGeneratorContext()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337555)

<a id="sym-1373182"></a>

## FMaterialKeyGeneratorContext::AddFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 61 · prototype

```
void FMaterialKeyGeneratorContext::AddFlags(EMaterialKeyInclude Flags)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373209)

Комментарий исходника

```
Add include flags. @see EMaterialKeyInclude.
```

<a id="sym-1373183"></a>

## FMaterialKeyGeneratorContext::RemoveFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 63 · prototype

```
void FMaterialKeyGeneratorContext::RemoveFlags(EMaterialKeyInclude Flags)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373210)

Комментарий исходника

```
Remove include flags. @see EMaterialKeyInclude.
```

<a id="sym-1373184"></a>

## FMaterialKeyGeneratorContext::SetFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 65 · prototype

```
void FMaterialKeyGeneratorContext::SetFlags(EMaterialKeyInclude Flags,bool bIncluded)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373211)

Комментарий исходника

```
Add or remove include flags, depending on the value of bIncluded. @see EMaterialKeyInclude.
```

<a id="sym-1373185"></a>

## FMaterialKeyGeneratorContext::HasAllFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 67 · prototype

```
bool FMaterialKeyGeneratorContext::HasAllFlags(EMaterialKeyInclude Flags) const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373212)

Комментарий исходника

```
Report whether all requested flags are included. @see EMaterialKeyInclude.
```

<a id="sym-1373186"></a>

## FMaterialKeyGeneratorContext::GetFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 69 · prototype

```
EMaterialKeyInclude FMaterialKeyGeneratorContext::GetFlags() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373213)

Комментарий исходника

```
Return the list of include flags. @see EMaterialKeyInclude.
```

<a id="sym-1373187"></a>

## FMaterialKeyGeneratorContext::GetMode

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 72 · prototype

```
EMode FMaterialKeyGeneratorContext::GetMode() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373214)

Комментарий исходника

```
Return the mode the Context is operating in. See also the Is functions that returns true when in each mode.
```

<a id="sym-1373188"></a>

## FMaterialKeyGeneratorContext::IsEmitting

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 74 · prototype

```
bool FMaterialKeyGeneratorContext::IsEmitting() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373215)

Комментарий исходника

```
True iff the Context is in emit mode - creating DDC key or hashing material dependencies.
```

<a id="sym-1373189"></a>

## FMaterialKeyGeneratorContext::IsRecording

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 76 · prototype

```
bool FMaterialKeyGeneratorContext::IsRecording() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373216)

Комментарий исходника

```
True iff the Context is in either IsSaving or IsLoading mode.
```

<a id="sym-1373190"></a>

## FMaterialKeyGeneratorContext::IsSaving

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 78 · prototype

```
bool FMaterialKeyGeneratorContext::IsSaving() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373217)

Комментарий исходника

```
True iff the Context is saving to compact binary.
```

<a id="sym-1373191"></a>

## FMaterialKeyGeneratorContext::IsLoading

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 80 · prototype

```
bool FMaterialKeyGeneratorContext::IsLoading() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373218)

Комментарий исходника

```
True iff the Context is loading from compact binary.
```

<a id="sym-1373192"></a>

## FMaterialKeyGeneratorContext::GetShaderPlatform

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 82 · prototype

```
EShaderPlatform FMaterialKeyGeneratorContext::GetShaderPlatform() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373219)

Комментарий исходника

```
The ShaderPlatform provided by the caller.
```

<a id="sym-1373193"></a>

## FMaterialKeyGeneratorContext::GetShaderFormat

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 84 · prototype

```
FName FMaterialKeyGeneratorContext::GetShaderFormat() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373220)

Комментарий исходника

```
The ShaderFormat that corresponds to the ShaderPlatform provided by the caller.
```

<a id="sym-1373194"></a>

## FMaterialKeyGeneratorContext::RecordAndEmit

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 92 · prototype

```
void FMaterialKeyGeneratorContext::RecordAndEmit(FUtf8StringView Name,T && Data)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373221)

Комментарий исходника

```
Output function used by all three modes. The given data is either saved, loaded, or emitted. If saving or
loading, the Name is used as the id for the data. If emitting the Name is not used.
The name is scoped by the object level defined by RecordObjectStart/RecordObjectEnd.
```

<a id="sym-1373195"></a>

## FMaterialKeyGeneratorContext::Record

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 99 · prototype

```
void FMaterialKeyGeneratorContext::Record(FUtf8StringView Name,T && Data)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373222)

Комментарий исходника

```
When saving or loading, save the given Data with the given name. When emitting, this function is a noop.
The name is scoped by the object level defined by RecordObjectStart/RecordObjectEnd.
```

<a id="sym-1373196"></a>

## FMaterialKeyGeneratorContext::RecordObjectStart

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 104 · prototype

```
void FMaterialKeyGeneratorContext::RecordObjectStart(FUtf8StringView Name)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337557)

Комментарий исходника

```
When saving or loading, start a new object scope with the given name. When emitting, this function is a noop.
The name is scoped in the parent object level defined by previous calls to RecordObjectStart/RecordObjectEnd.
```

<a id="sym-1373197"></a>

## FMaterialKeyGeneratorContext::RecordObjectEnd

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 109 · prototype

```
void FMaterialKeyGeneratorContext::RecordObjectEnd()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337558)

Комментарий исходника

```
When saving or loading, end the object scope started by the last call to RecordObjectStart, and return to the
parent object scope. When emitting, this function is a noop.
```

<a id="sym-1373198"></a>

## FMaterialKeyGeneratorContext::PostLoad

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 111 · prototype

```
void FMaterialKeyGeneratorContext::PostLoad(TFunctionRef<void ()> Action)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373223)

Комментарий исходника

```
When loading, execute the given function. In all other modes, this function is a noop.
```

<a id="sym-1373199"></a>

## FMaterialKeyGeneratorContext::Emit

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 118 · prototype

```
void FMaterialKeyGeneratorContext::Emit(T && Data)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373224)

Комментарий исходника

```
When emitting, append the given Data to the ShaderKeyGenerator, using operator<<. In all other modes, this
function is a noop.
```

<a id="sym-1373200"></a>

## FMaterialKeyGeneratorContext::EmitFunc

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 120 · prototype

```
void FMaterialKeyGeneratorContext::EmitFunc(TFunctionRef<void (FShaderKeyGenerator &)> Callback)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373225)

Комментарий исходника

```
When emitting, call Callback with the ShaderKeyGenerator. In all other modes, this function is a noop.
```

<a id="sym-1373201"></a>

## FMaterialKeyGeneratorContext::EmitDebugText

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 122 · prototype

```
void FMaterialKeyGeneratorContext::EmitDebugText(FStringView Data)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373226)

Комментарий исходника

```
When emitting, call the ShaderKeyGenerator's AppendDebugText. In all other modes, this function is a noop.
```

<a id="sym-1373202"></a>

## FMaterialKeyGeneratorContext::EmitSeparator

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 124 · prototype

```
void FMaterialKeyGeneratorContext::EmitSeparator()
```

[Разбор связанной реализации](symbols-1374.md#sym-1373227)

Комментарий исходника

```
When emitting, call the ShaderKeyGenerator's AppendSeparator. In all other modes, this function is a noop.
```

<a id="sym-1373203"></a>

## FMaterialKeyGeneratorContext::EmitBoolInt

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 126 · prototype

```
void FMaterialKeyGeneratorContext::EmitBoolInt(bool Data)
```

[Разбор связанной реализации](symbols-1374.md#sym-1373228)

Комментарий исходника

```
When emitting, call the ShaderKeyGenerator's AppendBoolInt. In all other modes, this function is a noop.
```

<a id="sym-1373204"></a>

## FMaterialKeyGeneratorContext::GetKeyGenIfEmitting

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 128 · prototype

```
FShaderKeyGenerator * FMaterialKeyGeneratorContext::GetKeyGenIfEmitting()
```

[Разбор связанной реализации](symbols-1374.md#sym-1373229)

Комментарий исходника

```
When emitting, return pointer to the ShaderKeyGenerator. In all other modes, returns nullptr.
```

<a id="sym-1373205"></a>

## FMaterialKeyGeneratorContext::GetKeyGenIfEmittingChecked

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 130 · prototype

```
FShaderKeyGenerator & FMaterialKeyGeneratorContext::GetKeyGenIfEmittingChecked()
```

[Разбор связанной реализации](symbols-1374.md#sym-1373230)

Комментарий исходника

```
Must only be called when emitting; fails assertion if not. Returns reference to the ShaderKeyGenerator.
```

<a id="sym-1373206"></a>

## FMaterialKeyGeneratorContext::HasLoadError

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 133 · prototype

```
bool FMaterialKeyGeneratorContext::HasLoadError() const
```

[Разбор связанной реализации](symbols-1374.md#sym-1373231)

Комментарий исходника

```
When loading, report whether any Record function reported an error. In all other modes, always returns true.
```

<a id="sym-1373207"></a>

## FMaterialKeyGeneratorContext::GetCurrentObject

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 136 · prototype

```
FCbObjectView FMaterialKeyGeneratorContext::GetCurrentObject()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337556)

<a id="sym-1373208"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 152 · prototype

```
ENUM_CLASS_FLAGS(EMaterialKeyInclude)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1373209"></a>

## FMaterialKeyGeneratorContext::AddFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 158 · function

```
void FMaterialKeyGeneratorContext::AddFlags(EMaterialKeyInclude Flags)
```

Передаёт управление EnumAddFlags с аргументами IncludeFlags, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает EnumAddFlags(IncludeFlags, Flags)
```

<a id="sym-1373210"></a>

## FMaterialKeyGeneratorContext::RemoveFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 163 · function

```
void FMaterialKeyGeneratorContext::RemoveFlags(EMaterialKeyInclude Flags)
```

Передаёт управление EnumRemoveFlags с аргументами IncludeFlags, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает EnumRemoveFlags(IncludeFlags, Flags)
```

<a id="sym-1373211"></a>

## FMaterialKeyGeneratorContext::SetFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 168 · function

```
void FMaterialKeyGeneratorContext::SetFlags(EMaterialKeyInclude Flags,bool bIncluded)
```

AST · строки 168–178

```
170 Если (bIncluded)
172   Вызывает AddFlags(Flags)
174 Иначе
176   Вызывает RemoveFlags(Flags)
```

<a id="sym-1373212"></a>

## FMaterialKeyGeneratorContext::HasAllFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 180 · function

```
bool FMaterialKeyGeneratorContext::HasAllFlags(EMaterialKeyInclude Flags) const
```

Возвращает результат EnumHasAllFlags с аргументами IncludeFlags, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает EnumHasAllFlags(IncludeFlags, Flags)
```

<a id="sym-1373213"></a>

## FMaterialKeyGeneratorContext::GetFlags

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 185 · function

```
EMaterialKeyInclude FMaterialKeyGeneratorContext::GetFlags() const
```

AST · строки 185–188

```
187 Возвращает IncludeFlags
```

<a id="sym-1373214"></a>

## FMaterialKeyGeneratorContext::GetMode

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 190 · function

```
FMaterialKeyGeneratorContext::EMode FMaterialKeyGeneratorContext::GetMode() const
```

AST · строки 190–193

```
192 Возвращает Mode
```

<a id="sym-1373215"></a>

## FMaterialKeyGeneratorContext::IsEmitting

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 195 · function

```
bool FMaterialKeyGeneratorContext::IsEmitting() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда EMode::Emitting.

AST · строки 195–198

```
197 Возвращает Mode == EMode::Emitting
```

<a id="sym-1373216"></a>

## FMaterialKeyGeneratorContext::IsRecording

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 200 · function

```
bool FMaterialKeyGeneratorContext::IsRecording() const
```

AST · строки 200–203

```
202 Возвращает (Mode == EMode::Saving) | (Mode == EMode::Loading)
```

<a id="sym-1373217"></a>

## FMaterialKeyGeneratorContext::IsSaving

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 205 · function

```
bool FMaterialKeyGeneratorContext::IsSaving() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда EMode::Saving.

AST · строки 205–208

```
207 Возвращает Mode == EMode::Saving
```

<a id="sym-1373218"></a>

## FMaterialKeyGeneratorContext::IsLoading

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 210 · function

```
bool FMaterialKeyGeneratorContext::IsLoading() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда EMode::Loading.

AST · строки 210–213

```
212 Возвращает Mode == EMode::Loading
```

<a id="sym-1373219"></a>

## FMaterialKeyGeneratorContext::GetShaderPlatform

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 215 · function

```
EShaderPlatform FMaterialKeyGeneratorContext::GetShaderPlatform() const
```

AST · строки 215–218

```
217 Возвращает ShaderPlatform
```

<a id="sym-1373220"></a>

## FMaterialKeyGeneratorContext::GetShaderFormat

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 220 · function

```
FName FMaterialKeyGeneratorContext::GetShaderFormat() const
```

AST · строки 220–223

```
222 Возвращает ShaderFormat
```

<a id="sym-1373221"></a>

## FMaterialKeyGeneratorContext::RecordAndEmit

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 226 · function

```
void FMaterialKeyGeneratorContext::RecordAndEmit(FUtf8StringView Name,T && Data)
```

AST · строки 226–230

```
228 Вызывает Record(Name, Data)
229 Вызывает Emit(Data)
```

<a id="sym-1373222"></a>

## FMaterialKeyGeneratorContext::Record

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 233 · function

```
void FMaterialKeyGeneratorContext::Record(FUtf8StringView Name,T && Data)
```

AST · строки 233–252

```
235 Выбор ветви — switch (Mode)
237   Ветка EMode::Emitting
238     Выходит из ближайшего цикла или switch — break;
239   Ветка EMode::Saving
240     Операция — *Writer << Name << Data
241     Выходит из ближайшего цикла или switch — break;
242   Ветка EMode::Loading
243     Если (!LoadFromCompactBinary(GetCurrentObject()[Name], Data))
245       Записывает в bHasLoadError значение true
247     Выходит из ближайшего цикла или switch — break;
248   Ветка default
249     Вызывает checkNoEntry()
250     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1373223"></a>

## FMaterialKeyGeneratorContext::PostLoad

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 254 · function

```
void FMaterialKeyGeneratorContext::PostLoad(TFunctionRef<void ()> Action)
```

AST · строки 254–260

```
256 Если (Mode == EMode::Loading)
258   Вызывает Action()
```

<a id="sym-1373224"></a>

## FMaterialKeyGeneratorContext::Emit

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 263 · function

```
void FMaterialKeyGeneratorContext::Emit(T && Data)
```

AST · строки 263–269

```
265 Если (Mode == EMode::Emitting)
267   Операция — KeyGen << Data
```

<a id="sym-1373225"></a>

## FMaterialKeyGeneratorContext::EmitFunc

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 271 · function

```
void FMaterialKeyGeneratorContext::EmitFunc(TFunctionRef<void (FShaderKeyGenerator &)> Callback)
```

AST · строки 271–277

```
273 Если (Mode == EMode::Emitting)
275   Вызывает Callback(KeyGen)
```

<a id="sym-1373226"></a>

## FMaterialKeyGeneratorContext::EmitDebugText

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 279 · function

```
void FMaterialKeyGeneratorContext::EmitDebugText(FStringView Data)
```

AST · строки 279–285

```
281 Если (Mode == EMode::Emitting)
283   Вызывает KeyGen.AppendDebugText(Data)
```

<a id="sym-1373227"></a>

## FMaterialKeyGeneratorContext::EmitSeparator

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 287 · function

```
void FMaterialKeyGeneratorContext::EmitSeparator()
```

AST · строки 287–293

```
289 Если (Mode == EMode::Emitting)
291   Вызывает KeyGen.AppendSeparator()
```

<a id="sym-1373228"></a>

## FMaterialKeyGeneratorContext::EmitBoolInt

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 295 · function

```
void FMaterialKeyGeneratorContext::EmitBoolInt(bool Data)
```

AST · строки 295–301

```
297 Если (Mode == EMode::Emitting)
299   Вызывает KeyGen.AppendBoolInt(Data)
```

<a id="sym-1373229"></a>

## FMaterialKeyGeneratorContext::GetKeyGenIfEmitting

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 303 · function

```
FShaderKeyGenerator * FMaterialKeyGeneratorContext::GetKeyGenIfEmitting()
```

AST · строки 303–310

```
305 Если (Mode == EMode::Emitting)
307   Возвращает &KeyGen
309 Возвращает nullptr
```

<a id="sym-1373230"></a>

## FMaterialKeyGeneratorContext::GetKeyGenIfEmittingChecked

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 312 · function

```
FShaderKeyGenerator & FMaterialKeyGeneratorContext::GetKeyGenIfEmittingChecked()
```

Границы Ctags · строки 312–316

```
314 Вызывает check(Mode == EMode::Emitting)
315 Возвращает KeyGen
```

<a id="sym-1373231"></a>

## FMaterialKeyGeneratorContext::HasLoadError

Source/Runtime/Engine/Public/MaterialKeyGeneratorContext.h, строка 318 · function

```
bool FMaterialKeyGeneratorContext::HasLoadError() const
```

AST · строки 318–321

```
320 Возвращает Mode != EMode::Loading || bHasLoadError
```

<a id="sym-1373232"></a>

## TMaterialRecursionGuard::TMaterialRecursionGuard

Source/Runtime/Engine/Public/MaterialRecursionGuard.h, строка 12 · prototype

```
TMaterialRecursionGuard::TMaterialRecursionGuard()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1373233"></a>

## TMaterialRecursionGuard::TMaterialRecursionGuard

Source/Runtime/Engine/Public/MaterialRecursionGuard.h, строка 13 · function

```
TMaterialRecursionGuard::TMaterialRecursionGuard(const TMaterialRecursionGuard & Parent)
```

AST · строки 13–17

```
14 Инициализирует — : Value(nullptr) , PreviousLink(&Parent)
16 Пустое тело функции.
```

<a id="sym-1373234"></a>

## TMaterialRecursionGuard::Set

Source/Runtime/Engine/Public/MaterialRecursionGuard.h, строка 19 · function

```
void TMaterialRecursionGuard::Set(const T * InValue)
```

AST · строки 19–23

```
21 Вызывает check(Value == nullptr)
22 Записывает в Value значение InValue
```

<a id="sym-1373235"></a>

## TMaterialRecursionGuard::Contains

Source/Runtime/Engine/Public/MaterialRecursionGuard.h, строка 25 · function

```
bool TMaterialRecursionGuard::Contains(const T * InValue)
```

AST · строки 25–37

```
27 Объявляет — TMaterialRecursionGuard const* Link = this;
28 Тело цикла — do
30   Если (Link->Value == InValue)
32     Возвращает true
34   Записывает в Link значение Link->PreviousLink
28 Условие продолжения — (Link)
36 Возвращает false
```

<a id="sym-1373236"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 42 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FString,FShadingModelToStringDelegate,EMaterialShadingModel)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FShadingModelToStringDelegate,EMaterialShadingModel). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1373237"></a>

## GetShadingModelFieldString

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 48 · prototype

```
FString GetShadingModelFieldString(FMaterialShadingModelField ShadingModels,const FShadingModelToStringDelegate & Delegate,const FString & Delimiter=" ")
```

Комментарий исходника

```
Converts an FMaterialShadingModelField to a string description, base on the passed in delegate.
```

<a id="sym-1373238"></a>

## GetShadingModelFieldString

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 51 · prototype

```
FString GetShadingModelFieldString(FMaterialShadingModelField ShadingModels)
```

Комментарий исходника

```
Converts an FMaterialShadingModelField to a string description, base on a default function.
```

<a id="sym-1373239"></a>

## GetBlendModeString

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 54 · prototype

```
FString GetBlendModeString(EBlendMode BlendMode)
```

Комментарий исходника

```
Converts an EBlendMode to a string description.
```

<a id="sym-1373240"></a>

## GetMaterialShaderMapKeyString

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 57 · prototype

```
FString GetMaterialShaderMapKeyString(const FMaterialShaderMapId & ShaderMapId,const FConservativeShaderParameters & ShaderParameters,EShaderPlatform Platform,bool bIncludeKeyStringShaderDependencies=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373241"></a>

## RecordOrEmitMaterialShaderMapKey

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 63 · prototype

```
void RecordOrEmitMaterialShaderMapKey(FMaterialKeyGeneratorContext & Context,FMaterialShaderMapId & ShaderMapId,FConservativeShaderParameters & ShaderParameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 215](symbols-1338.md#sym-1337644)

<a id="sym-1373242"></a>

## RecordOrEmitMaterialShaderMapKey

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 70 · prototype

```
void RecordOrEmitMaterialShaderMapKey(FMaterialKeyGeneratorContext & Context,const FMaterialShaderMapId & ShaderMapId,const FConservativeShaderParameters & ShaderParameters)
```

Употребления имени в той же области · [строка 215](symbols-1338.md#sym-1337644)

Комментарий исходника

```
Alternate arguments for RecordOrEmitMaterialShaderMapKey: Support being called with const&
when emitting or saving.
```

<a id="sym-1373243"></a>

## UpdateMaterialShaderCompilingStats

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 77 · prototype

```
void UpdateMaterialShaderCompilingStats(const FMaterial * Material)
```

Комментарий исходника

```
Called for every material shader to update the appropriate stats.
```

<a id="sym-1373244"></a>

## DumpMaterialStats

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 84 · prototype

```
void DumpMaterialStats(EShaderPlatform Platform)
```

Комментарий исходника

```
Dump material stats for a given platform.

@param	Platform	Platform to dump stats for.
```

<a id="sym-1373245"></a>

## FMaterialShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 97 · function

```
FMaterialShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType(const FShaderType * InType,int32 InPermutationId,const FShaderCompilerOutput & CompilerOutput,const FUniformExpressionSet & InUniformExpressionSet,uint64 InMaterialShaderMapHash,const FShaderPipelineType * InShaderPipeline,const FVertexFactoryType * InVertexFactoryType,const FString & InDebugDescription)
```

AST · строки 97–118

```
107 Инициализирует — : FGlobalShaderType::CompiledShaderInitializerType( InType, nullptr, InPermutationId, CompilerOutput, InMaterialShaderMapHash, InShaderPipeline, InVertexFactoryType ) , UniformExpressionSet(InUniformExpressionSet) , DebugDescription(InDebugDescription)
118 Пустое тело функции.
```

<a id="sym-1373246"></a>

## FMaterialShaderType::BeginCompileShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 128 · prototype

```
void FMaterialShaderType::BeginCompileShader(EShaderCompileJobPriority Priority,uint32 ShaderMapJobId,int32 PermutationId,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,TArray<TRefCountPtr<FShaderCommonCompileJob>> & NewJobs,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension) const
```

Комментарий исходника

```
Enqueues a compilation for a new shader of this type.
@param Material - The material to link the shader with.
```

<a id="sym-1373247"></a>

## FMaterialShaderType::BeginCompileShaderPipeline

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 143 · prototype

```
void FMaterialShaderType::BeginCompileShaderPipeline(EShaderCompileJobPriority Priority,uint32 ShaderMapJobId,EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,const FShaderPipelineType * ShaderPipeline,TArray<TRefCountPtr<FShaderCommonCompileJob>> & NewJobs,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2719](symbols-1338.md#sym-1337740) · [строка 4120](symbols-1339.md#sym-1338158)

<a id="sym-1373248"></a>

## FMaterialShaderType::FinishCompileShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 163 · prototype

```
FShader * FMaterialShaderType::FinishCompileShader(const FUniformExpressionSet & UniformExpressionSet,uint64 MaterialShaderMapHash,const FShaderCompileJob & CurrentJob,const FShaderPipelineType * ShaderPipeline,const FString & InDebugDescription) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337718)

Комментарий исходника

```
Either creates a new instance of this type or returns an equivalent existing shader.
@param Material - The material to link the shader with.
@param CurrentJob - Compile job that was enqueued by BeginCompileShader.
```

<a id="sym-1373249"></a>

## FMaterialShaderType::ShouldCompilePermutation

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 178 · prototype

```
bool FMaterialShaderType::ShouldCompilePermutation(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,int32 PermutationId,EShaderPermutationFlags Flags) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337719)

Комментарий исходника

```
Checks if the shader type should be cached for a particular platform and material.
@param Platform - The platform to check.
@param Material - The material to check.
@return True if this shader type should be cached.
```

<a id="sym-1373250"></a>

## FMaterialShaderType::ShouldCompilePipeline

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 180 · prototype

```
bool FMaterialShaderType::ShouldCompilePipeline(const FShaderPipelineType * ShaderPipelineType,EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,EShaderPermutationFlags Flags)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337720)

<a id="sym-1373251"></a>

## FMaterialShaderType::SetupCompileEnvironment

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 188 · prototype

```
void FMaterialShaderType::SetupCompileEnvironment(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,int32 PermutationId,EShaderPermutationFlags Flags,FShaderCompilerEnvironment & Environment) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337721)

Комментарий исходника

```
Sets up the environment used to compile an instance of this shader type.
@param Platform - Platform to compile for.
@param Environment - The shader compile environment that the function modifies.
```

<a id="sym-1373252"></a>

## FMaterialShaderTypes::FMaterialShaderTypes

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 198 · function

```
FMaterialShaderTypes::FMaterialShaderTypes()
```

AST · строки 198–198

```
198 Инициализирует — : PipelineType(nullptr)
198 Вызывает FMemory::Memzero(ShaderType)
198 Вызывает FMemory::Memzero(PermutationId)
```

<a id="sym-1373253"></a>

## FMaterialShaderTypes::AddShaderType

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 200 · function

```
const FShaderType * FMaterialShaderTypes::AddShaderType(const FShaderType * InType,int32 InPermutationId=0)
```

AST · строки 200–207

```
202 Объявляет — const EShaderFrequency Frequency = InType->GetFrequency();
203 Вызывает check(ShaderType[Frequency] == nullptr)
204 Записывает в ShaderType[Frequency] значение InType
205 Записывает в PermutationId[Frequency] значение InPermutationId
206 Возвращает InType
```

<a id="sym-1373254"></a>

## FMaterialShaderTypes::AddShaderType

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 210 · function

```
const FShaderType * FMaterialShaderTypes::AddShaderType(int32 InPermutationId=0)
```

AST · строки 210–213

```
212 Возвращает AddShaderType(&ShaderType::GetStaticType(), InPermutationId)
```

<a id="sym-1373255"></a>

## FMaterialShaders::FMaterialShaders

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 222 · function

```
FMaterialShaders::FMaterialShaders()
```

AST · строки 222–222

```
222 Инициализирует — : ShaderMap(nullptr), Pipeline(nullptr)
222 Вызывает FMemory::Memzero(Shaders)
```

<a id="sym-1373256"></a>

## FMaterialShaders::TryGetPipeline

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 224 · function

```
bool FMaterialShaders::TryGetPipeline(FShaderPipelineRef & OutPipeline) const
```

AST · строки 224–232

```
226 Если (Pipeline)
228   Записывает в OutPipeline значение FShaderPipelineRef(Pipeline, *ShaderMap)
229   Возвращает true
231 Возвращает false
```

<a id="sym-1373257"></a>

## FMaterialShaders::TryGetShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 235 · function

```
bool FMaterialShaders::TryGetShader(EShaderFrequency InFrequency,TShaderRef<ShaderType> & OutShader) const
```

AST · строки 235–249

```
237 Объявляет — FShader* Shader = Shaders[InFrequency];
238 Если (Shader)
240   Вызывает checkSlow(Shader->GetFrequency() == InFrequency)
241   Записывает в OutShader значение TShaderRef<ShaderType>(static_cast<ShaderType*>(Shader), *ShaderMap)
246   Возвращает true
248 Возвращает false
```

<a id="sym-1373258"></a>

## FMaterialShaders::TryGetShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 252 · function

```
bool FMaterialShaders::TryGetShader(EShaderFrequency InFrequency,TShaderRef<ShaderType> * OutShader) const
```

AST · строки 252–267

```
254 Объявляет — FShader* Shader = Shaders[InFrequency];
255 Если (Shader)
257   Вызывает checkSlow(Shader->GetFrequency() == InFrequency)
258   Вызывает check(OutShader)
259   Записывает в *OutShader значение TShaderRef<ShaderType>(static_cast<ShaderType*>(Shader), *ShaderMap)
264   Возвращает true
266 Возвращает false
```

<a id="sym-1373259"></a>

## FMaterialShaders::TryGetVertexShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 269 · function

```
bool FMaterialShaders::TryGetVertexShader(TShaderRef<ShaderType> & OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Vertex, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает TryGetShader(SF_Vertex, OutShader)
```

<a id="sym-1373260"></a>

## FMaterialShaders::TryGetPixelShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 270 · function

```
bool FMaterialShaders::TryGetPixelShader(TShaderRef<ShaderType> & OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Pixel, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает TryGetShader(SF_Pixel, OutShader)
```

<a id="sym-1373261"></a>

## FMaterialShaders::TryGetGeometryShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 271 · function

```
bool FMaterialShaders::TryGetGeometryShader(TShaderRef<ShaderType> & OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Geometry, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает TryGetShader(SF_Geometry, OutShader)
```

<a id="sym-1373262"></a>

## FMaterialShaders::TryGetMeshShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 272 · function

```
bool FMaterialShaders::TryGetMeshShader(TShaderRef<ShaderType> & OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Mesh, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает TryGetShader(SF_Mesh, OutShader)
```

<a id="sym-1373263"></a>

## FMaterialShaders::TryGetComputeShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 273 · function

```
bool FMaterialShaders::TryGetComputeShader(TShaderRef<ShaderType> & OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Compute, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает TryGetShader(SF_Compute, OutShader)
```

<a id="sym-1373264"></a>

## FMaterialShaders::TryGetVertexShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 275 · function

```
bool FMaterialShaders::TryGetVertexShader(TShaderRef<ShaderType> * OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Vertex, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает TryGetShader(SF_Vertex, OutShader)
```

<a id="sym-1373265"></a>

## FMaterialShaders::TryGetPixelShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 276 · function

```
bool FMaterialShaders::TryGetPixelShader(TShaderRef<ShaderType> * OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Pixel, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает TryGetShader(SF_Pixel, OutShader)
```

<a id="sym-1373266"></a>

## FMaterialShaders::TryGetGeometryShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 277 · function

```
bool FMaterialShaders::TryGetGeometryShader(TShaderRef<ShaderType> * OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Geometry, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает TryGetShader(SF_Geometry, OutShader)
```

<a id="sym-1373267"></a>

## FMaterialShaders::TryGetMeshShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 278 · function

```
bool FMaterialShaders::TryGetMeshShader(TShaderRef<ShaderType> * OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Mesh, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает TryGetShader(SF_Mesh, OutShader)
```

<a id="sym-1373268"></a>

## FMaterialShaders::TryGetComputeShader

Source/Runtime/Engine/Public/MaterialShaderType.h, строка 279 · function

```
bool FMaterialShaders::TryGetComputeShader(TShaderRef<ShaderType> * OutShader) const
```

Возвращает результат TryGetShader с аргументами SF_Compute, OutShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает TryGetShader(SF_Compute, OutShader)
```

<a id="sym-1373269"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/MaterialShared.h, строка 118 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMaterial,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1373270"></a>

## GetMaterialQualityLevelName

Source/Runtime/Engine/Public/MaterialShared.h, строка 121 · prototype

```
void GetMaterialQualityLevelName(EMaterialQualityLevel::Type InMaterialQualityLevel,FString & OutName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337819)

Комментарий исходника

```
Creates a string that represents the given quality level.
```

<a id="sym-1373271"></a>

## GetMaterialQualityLevelFName

Source/Runtime/Engine/Public/MaterialShared.h, строка 122 · prototype

```
FName GetMaterialQualityLevelFName(EMaterialQualityLevel::Type InMaterialQualityLevel)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337820)

<a id="sym-1373272"></a>

## IsSubsurfaceShadingModel

Source/Runtime/Engine/Public/MaterialShared.h, строка 124 · function

```
bool IsSubsurfaceShadingModel(FMaterialShadingModelField ShadingModel)
```

AST · строки 124–129

```
126 Возвращает ShadingModel.HasShadingModel(MSM_Subsurface) || ShadingModel.HasShadingModel(MSM_PreintegratedSkin) || ShadingModel.HasShadingModel(MSM_SubsurfaceProfile) || ShadingModel.HasShadingModel(MSM_TwoSidedFoliage) || ShadingModel.HasShadingModel(MSM_Cloth) || ShadingModel.HasShadingModel(MSM_Eye)
```

<a id="sym-1373273"></a>

## UseSubsurfaceProfile

Source/Runtime/Engine/Public/MaterialShared.h, строка 131 · function

```
bool UseSubsurfaceProfile(FMaterialShadingModelField ShadingModel)
```

AST · строки 131–134

```
133 Возвращает ShadingModel.HasShadingModel(MSM_SubsurfaceProfile) || ShadingModel.HasShadingModel(MSM_Eye)
```

<a id="sym-1373274"></a>

## GetUseSubsurfaceProfileShadingModelMask

Source/Runtime/Engine/Public/MaterialShared.h, строка 136 · function

```
uint32 GetUseSubsurfaceProfileShadingModelMask()
```

AST · строки 136–139

```
138 Возвращает (1u << MSM_SubsurfaceProfile) | (1u << MSM_Eye) | (Substrate::IsSubstrateEnabled() ? (1u << MSM_PreintegratedSkin) : 0u)
```

<a id="sym-1373275"></a>

## AllowDitheredLODTransition

Source/Runtime/Engine/Public/MaterialShared.h, строка 142 · prototype

```
bool AllowDitheredLODTransition(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337816)

<a id="sym-1373276"></a>

## AllowDitheredLODTransition

Source/Runtime/Engine/Public/MaterialShared.h, строка 145 · prototype

```
bool AllowDitheredLODTransition(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337817)

Комментарий исходника

```
Whether to allow dithered LOD transitions for a specific shader platform.
```

<a id="sym-1373277"></a>

## IsOpaqueBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 148 · prototype

```
bool IsOpaqueBlendMode(EBlendMode BlendMode)
```

Комментарий исходника

```
Blend modes utility functions
```

<a id="sym-1373278"></a>

## IsOpaqueBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 149 · prototype

```
bool IsOpaqueBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373279"></a>

## IsOpaqueBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 150 · prototype

```
bool IsOpaqueBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373280"></a>

## IsOpaqueBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 151 · prototype

```
bool IsOpaqueBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373281"></a>

## IsOpaqueOrMaskedBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 153 · prototype

```
bool IsOpaqueOrMaskedBlendMode(EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373282"></a>

## IsOpaqueOrMaskedBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 154 · prototype

```
bool IsOpaqueOrMaskedBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373283"></a>

## IsOpaqueOrMaskedBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 155 · prototype

```
bool IsOpaqueOrMaskedBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373284"></a>

## IsOpaqueOrMaskedBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 156 · prototype

```
bool IsOpaqueOrMaskedBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373285"></a>

## IsMaskedBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 158 · prototype

```
bool IsMaskedBlendMode(EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373286"></a>

## IsMaskedBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 159 · prototype

```
bool IsMaskedBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373287"></a>

## IsMaskedBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 160 · prototype

```
bool IsMaskedBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373288"></a>

## IsMaskedBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 161 · prototype

```
bool IsMaskedBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373289"></a>

## IsTranslucentOnlyBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 163 · prototype

```
bool IsTranslucentOnlyBlendMode(EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373290"></a>

## IsTranslucentOnlyBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 164 · prototype

```
bool IsTranslucentOnlyBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373291"></a>

## IsTranslucentOnlyBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 165 · prototype

```
bool IsTranslucentOnlyBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373292"></a>

## IsTranslucentOnlyBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 166 · prototype

```
bool IsTranslucentOnlyBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373293"></a>

## IsTranslucentBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 168 · prototype

```
bool IsTranslucentBlendMode(EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373294"></a>

## IsTranslucentBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 169 · prototype

```
bool IsTranslucentBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373295"></a>

## IsTranslucentBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 170 · prototype

```
bool IsTranslucentBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373296"></a>

## IsTranslucentBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 171 · prototype

```
bool IsTranslucentBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373297"></a>

## IsAlphaHoldoutBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 173 · prototype

```
bool IsAlphaHoldoutBlendMode(EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373298"></a>

## IsAlphaHoldoutBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 174 · prototype

```
bool IsAlphaHoldoutBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373299"></a>

## IsAlphaHoldoutBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 175 · prototype

```
bool IsAlphaHoldoutBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373300"></a>

## IsAlphaHoldoutBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 176 · prototype

```
bool IsAlphaHoldoutBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373301"></a>

## IsModulateBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 178 · prototype

```
bool IsModulateBlendMode(EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373302"></a>

## IsModulateBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 179 · prototype

```
bool IsModulateBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373303"></a>

## IsModulateBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 180 · prototype

```
bool IsModulateBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373304"></a>

## IsModulateBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 181 · prototype

```
bool IsModulateBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373305"></a>

## IsAdditiveBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 183 · prototype

```
bool IsAdditiveBlendMode(EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373306"></a>

## IsAdditiveBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 184 · prototype

```
bool IsAdditiveBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373307"></a>

## IsAdditiveBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 185 · prototype

```
bool IsAdditiveBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373308"></a>

## IsAdditiveBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 186 · prototype

```
bool IsAdditiveBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373309"></a>

## IsAlphaCompositeBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 188 · prototype

```
bool IsAlphaCompositeBlendMode(EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373310"></a>

## IsAlphaCompositeBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 189 · prototype

```
bool IsAlphaCompositeBlendMode(const FMaterial & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373311"></a>

## IsAlphaCompositeBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 190 · prototype

```
bool IsAlphaCompositeBlendMode(const UMaterialInterface & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373312"></a>

## IsAlphaCompositeBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 191 · prototype

```
bool IsAlphaCompositeBlendMode(const FMaterialShaderParameters & In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1373313"></a>

## IsUsingNewMaterialTranslatorPrototype

Source/Runtime/Engine/Public/MaterialShared.h, строка 193 · prototype

```
bool IsUsingNewMaterialTranslatorPrototype()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337793)

<a id="sym-1373314"></a>

## GetCmdLineFilterShaderFormats

Source/Runtime/Engine/Public/MaterialShared.h, строка 197 · prototype

```
void GetCmdLineFilterShaderFormats(TArray<FName> & InOutShderFormats)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337822)

<a id="sym-1373315"></a>

## GetCmdLineMaterialQualityToCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 205 · prototype

```
int32 GetCmdLineMaterialQualityToCache()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337823)

Комментарий исходника

```
What material quality level should we explicitly cook for? 
@returns Quality level or INDEX_NONE if the switch was not specified.

@note: -CacheMaterialQuality=
```

<a id="sym-1373316"></a>

## GetNumComponents

Source/Runtime/Engine/Public/MaterialShared.h, строка 210 · function

```
uint32 GetNumComponents(EMaterialValueType Type)
```

AST · строки 210–232

```
212 Выбор ветви — switch (Type)
214   Ветка MCT_UInt
215   Ветка MCT_UInt1
216   Ветка MCT_Float
217   Ветка MCT_Float1
217     Возвращает 1
218   Ветка MCT_UInt2
219   Ветка MCT_Float2
219     Возвращает 2
220   Ветка MCT_UInt3
221   Ветка MCT_Float3
221     Возвращает 3
222   Ветка MCT_UInt4
223   Ветка MCT_Float4
223     Возвращает 4
224   Ветка MCT_LWCScalar
224     Возвращает 1
225   Ветка MCT_LWCVector2
225     Возвращает 2
226   Ветка MCT_LWCVector3
226     Возвращает 3
227   Ветка MCT_LWCVector4
227     Возвращает 4
228   Ветка MCT_StaticBool
228     Возвращает 1
229   Ветка MCT_Bool
229     Возвращает 1
230   Ветка default
230     Возвращает 0
```

<a id="sym-1373317"></a>

## IsMaterialValueType

Source/Runtime/Engine/Public/MaterialShared.h, строка 234 · function

```
bool IsMaterialValueType(EMaterialValueType InType,EMaterialValueType InCompare)
```

AST · строки 234–237

```
236 Возвращает (InType & InCompare) != 0
```

<a id="sym-1373318"></a>

## IsLWCType

Source/Runtime/Engine/Public/MaterialShared.h, строка 239 · function

```
bool IsLWCType(EMaterialValueType InType)
```

Возвращает результат IsMaterialValueType с аргументами InType, MCT_LWCType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает IsMaterialValueType(InType, MCT_LWCType)
```

<a id="sym-1373319"></a>

## IsFloatNumericType

Source/Runtime/Engine/Public/MaterialShared.h, строка 244 · function

```
bool IsFloatNumericType(EMaterialValueType InType)
```

AST · строки 244–247

```
246 Возвращает IsMaterialValueType(InType, EMaterialValueType(MCT_Float | MCT_LWCType))
```

<a id="sym-1373320"></a>

## IsUIntNumericType

Source/Runtime/Engine/Public/MaterialShared.h, строка 249 · function

```
bool IsUIntNumericType(EMaterialValueType InType)
```

Возвращает результат IsMaterialValueType с аргументами InType, MCT_UInt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает IsMaterialValueType(InType, MCT_UInt)
```

<a id="sym-1373321"></a>

## IsNumericType

Source/Runtime/Engine/Public/MaterialShared.h, строка 254 · function

```
bool IsNumericType(EMaterialValueType InType)
```

AST · строки 254–258

```
257 Возвращает IsMaterialValueType(InType, EMaterialValueType(MCT_Float | MCT_LWCType | MCT_UInt | MCT_ShadingModel))
```

<a id="sym-1373322"></a>

## IsPrimitiveType

Source/Runtime/Engine/Public/MaterialShared.h, строка 260 · function

```
bool IsPrimitiveType(EMaterialValueType InType)
```

AST · строки 260–264

```
263 Возвращает IsMaterialValueType(InType, EMaterialValueType(MCT_Float | MCT_LWCType | MCT_UInt | MCT_ShadingModel | MCT_Bool | MCT_StaticBool))
```

<a id="sym-1373323"></a>

## MakeNonLWCType

Source/Runtime/Engine/Public/MaterialShared.h, строка 266 · function

```
EMaterialValueType MakeNonLWCType(EMaterialValueType Type)
```

AST · строки 266–276

```
268 Выбор ветви — switch (Type)
270   Ветка MCT_LWCScalar
270     Возвращает MCT_Float1
271   Ветка MCT_LWCVector2
271     Возвращает MCT_Float2
272   Ветка MCT_LWCVector3
272     Возвращает MCT_Float3
273   Ветка MCT_LWCVector4
273     Возвращает MCT_Float4
274   Ветка default
274     Возвращает Type
```

<a id="sym-1373324"></a>

## MakeLWCType

Source/Runtime/Engine/Public/MaterialShared.h, строка 278 · function

```
EMaterialValueType MakeLWCType(EMaterialValueType Type)
```

AST · строки 278–289

```
280 Выбор ветви — switch (Type)
282   Ветка MCT_Float
282     Возвращает MCT_LWCScalar
283   Ветка MCT_Float1
283     Возвращает MCT_LWCScalar
284   Ветка MCT_Float2
284     Возвращает MCT_LWCVector2
285   Ветка MCT_Float3
285     Возвращает MCT_LWCVector3
286   Ветка MCT_Float4
286     Возвращает MCT_LWCVector4
287   Ветка default
287     Возвращает Type
```

<a id="sym-1373325"></a>

## FMaterialCompileTargetParameters::FMaterialCompileTargetParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 335 · function

```
FMaterialCompileTargetParameters::FMaterialCompileTargetParameters(EShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel,const ITargetPlatform * InTargetPlatform)
```

AST · строки 335–337

```
336 Инициализирует — : ShaderPlatform(InShaderPlatform), FeatureLevel(InFeatureLevel), TargetPlatform(InTargetPlatform)
337 Пустое тело функции.
```

<a id="sym-1373326"></a>

## FMaterialRenderContext::FMaterialRenderContext

Source/Runtime/Engine/Public/MaterialShared.h, строка 360 · prototype

```
FMaterialRenderContext::FMaterialRenderContext(const FMaterialRenderProxy * InMaterialRenderProxy,const FMaterial & InMaterial,const FSceneView * InView)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338165)

Комментарий исходника

```
Constructor
```

<a id="sym-1373327"></a>

## FMaterialRenderContext::FMaterialRenderContext

Source/Runtime/Engine/Public/MaterialShared.h, строка 365 · function

```
FMaterialRenderContext::FMaterialRenderContext(const FMaterialRenderProxy * InMaterialRenderProxy,const FMaterial & InMaterial,bool bInShowSelection)
```

AST · строки 365–372

```
369 Инициализирует — : MaterialRenderProxy(InMaterialRenderProxy) , Material(InMaterial) , bShowSelection(bInShowSelection)
372 Пустое тело функции.
```

<a id="sym-1373328"></a>

## FMaterialRenderContext::GetTextureParameterValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 374 · prototype

```
void FMaterialRenderContext::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,int32 TextureIndex,const UTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338342)

<a id="sym-1373329"></a>

## FMaterialRenderContext::GetTextureParameterValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 375 · prototype

```
void FMaterialRenderContext::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,int32 TextureIndex,const URuntimeVirtualTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338343)

<a id="sym-1373330"></a>

## FMaterialRenderContext::GetTextureParameterValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 376 · prototype

```
void FMaterialRenderContext::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,int32 TextureIndex,const USparseVolumeTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338344)

<a id="sym-1373331"></a>

## FMaterialRenderContext::GetTextureCollectionParameterValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 377 · prototype

```
void FMaterialRenderContext::GetTextureCollectionParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,int32 TextureCollectionIndex,const UTextureCollection * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338345)

<a id="sym-1373332"></a>

## FMaterialRenderContext::GetExternalTextureGuid

Source/Runtime/Engine/Public/MaterialShared.h, строка 378 · prototype

```
FGuid FMaterialRenderContext::GetExternalTextureGuid(const FGuid & ExternalTextureGuid,const FName & ParameterName,int32 SourceTextureIndex) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338341)

<a id="sym-1373333"></a>

## FMaterialVirtualTextureStack::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 385 · prototype

```
FMaterialVirtualTextureStack::DECLARE_TYPE_LAYOUT(FMaterialVirtualTextureStack,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373334"></a>

## FMaterialVirtualTextureStack::FMaterialVirtualTextureStack

Source/Runtime/Engine/Public/MaterialShared.h, строка 387 · prototype

```
FMaterialVirtualTextureStack::FMaterialVirtualTextureStack()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338166)

<a id="sym-1373335"></a>

## FMaterialVirtualTextureStack::FMaterialVirtualTextureStack

Source/Runtime/Engine/Public/MaterialShared.h, строка 389 · prototype

```
FMaterialVirtualTextureStack::FMaterialVirtualTextureStack(int32 InPreallocatedStackTextureIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338167)

Комментарий исходника

```
Construct with a texture index when this references a preallocated VT stack (for example when we are using a URuntimeVirtualTexture).
```

<a id="sym-1373336"></a>

## FMaterialVirtualTextureStack::AddLayer

Source/Runtime/Engine/Public/MaterialShared.h, строка 392 · prototype

```
uint32 FMaterialVirtualTextureStack::AddLayer()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338168)

Комментарий исходника

```
Add space for a layer in the stack. Returns an index that can be used for SetLayer().
```

<a id="sym-1373337"></a>

## FMaterialVirtualTextureStack::SetLayer

Source/Runtime/Engine/Public/MaterialShared.h, строка 394 · prototype

```
uint32 FMaterialVirtualTextureStack::SetLayer(int32 LayerIndex,int32 UniformExpressionIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338169)

Комментарий исходника

```
Set an expression index at a layer in the stack.
```

<a id="sym-1373338"></a>

## FMaterialVirtualTextureStack::GetNumLayers

Source/Runtime/Engine/Public/MaterialShared.h, строка 396 · function

```
uint32 FMaterialVirtualTextureStack::GetNumLayers() const
```

AST · строки 396–396

```
396 Возвращает NumLayers
```

<a id="sym-1373339"></a>

## FMaterialVirtualTextureStack::AreLayersFull

Source/Runtime/Engine/Public/MaterialShared.h, строка 398 · function

```
bool FMaterialVirtualTextureStack::AreLayersFull() const
```

Результат определяет оператор == для левого операнда NumLayers и правого операнда VIRTUALTEXTURE_SPACE_MAXLAYERS.

AST · строки 398–398

```
398 Возвращает NumLayers == VIRTUALTEXTURE_SPACE_MAXLAYERS
```

<a id="sym-1373340"></a>

## FMaterialVirtualTextureStack::FindLayer

Source/Runtime/Engine/Public/MaterialShared.h, строка 400 · prototype

```
int32 FMaterialVirtualTextureStack::FindLayer(int32 UniformExpressionIndex) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338170)

Комментарий исходника

```
Find the layer in the stack that was set with this expression index.
```

<a id="sym-1373341"></a>

## FMaterialVirtualTextureStack::IsPreallocatedStack

Source/Runtime/Engine/Public/MaterialShared.h, строка 403 · function

```
bool FMaterialVirtualTextureStack::IsPreallocatedStack() const
```

Результат определяет оператор != для левого операнда PreallocatedStackTextureIndex и правого операнда INDEX_NONE.

AST · строки 403–403

```
403 Возвращает PreallocatedStackTextureIndex != INDEX_NONE
```

<a id="sym-1373342"></a>

## FMaterialVirtualTextureStack::GetTextureValues

Source/Runtime/Engine/Public/MaterialShared.h, строка 405 · prototype

```
void FMaterialVirtualTextureStack::GetTextureValues(const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,UTexture const ** OutValues) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338171)

Комментарий исходника

```
Get the array of UTexture objects for the expressions that in the layers of this stack. Can return nullptr objects for layers that don't hold UTexture2D references.
```

<a id="sym-1373343"></a>

## FMaterialVirtualTextureStack::GetTextureValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 407 · prototype

```
void FMaterialVirtualTextureStack::GetTextureValue(const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,const URuntimeVirtualTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338172)

Комментарий исходника

```
Get the URuntimeVirtualTexture object if one was used to initialize this stack.
```

<a id="sym-1373344"></a>

## FMaterialVirtualTextureStack::GetTextureValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 409 · prototype

```
void FMaterialVirtualTextureStack::GetTextureValue(const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,const USparseVolumeTexture * & OutValue) const
```

Комментарий исходника

```
Get the USparseVolumeTexture object if one was used to initialize this stack.
```

<a id="sym-1373345"></a>

## FMaterialVirtualTextureStack::Serialize

Source/Runtime/Engine/Public/MaterialShared.h, строка 411 · prototype

```
void FMaterialVirtualTextureStack::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338173)

<a id="sym-1373346"></a>

## operator <<

Source/Runtime/Engine/Public/MaterialShared.h, строка 413 · function

```
FArchive & operator <<(FArchive & Ar,FMaterialVirtualTextureStack & Stack)
```

Границы Ctags · строки 413–417

```
415 Вызывает Stack.Serialize(Ar)
416 Возвращает Ar
```

<a id="sym-1373347"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 419 · function

```
bool operator ==(const FMaterialVirtualTextureStack & Lhs,const FMaterialVirtualTextureStack & Rhs)
```

AST · строки 419–434

```
421 Если (Lhs.PreallocatedStackTextureIndex != Rhs.PreallocatedStackTextureIndex || Lhs.NumLayers != Rhs.NumLayers)
423   Возвращает false
425 Цикл — for (uint32 i = 0u; i < Lhs.NumLayers; ++i)
427   Если (Lhs.LayerUniformExpressionIndices[i] != Rhs.LayerUniformExpressionIndices[i])
429     Возвращает false
433 Возвращает true
```

<a id="sym-1373348"></a>

## operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 436 · function

```
bool operator !=(const FMaterialVirtualTextureStack & Lhs,const FMaterialVirtualTextureStack & Rhs)
```

AST · строки 436–439

```
438 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373349"></a>

## FMaterialVirtualTextureStack::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 442 · prototype

```
FMaterialVirtualTextureStack::LAYOUT_FIELD(uint32,NumLayers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Number of layers that have been allocated in this stack.
```

<a id="sym-1373350"></a>

## FMaterialVirtualTextureStack::LAYOUT_ARRAY

Source/Runtime/Engine/Public/MaterialShared.h, строка 444 · prototype

```
FMaterialVirtualTextureStack::LAYOUT_ARRAY(int32,LayerUniformExpressionIndices,VIRTUALTEXTURE_SPACE_MAXLAYERS)
```

[Одноимённые определения макроса](macros.md#macro-1506)

Комментарий исходника

```
Indices of the expressions that were set to layers in this stack.
```

<a id="sym-1373351"></a>

## FMaterialVirtualTextureStack::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 446 · prototype

```
FMaterialVirtualTextureStack::LAYOUT_FIELD(int32,PreallocatedStackTextureIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Index of a texture reference if we create a stack from a single known texture that has it's own layer stack.
```

<a id="sym-1373352"></a>

## FMaterialVirtualTextureStack::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 447 · prototype

```
FMaterialVirtualTextureStack::LAYOUT_FIELD_EDITORONLY(EShaderFrequencyMask,ShaderFrequencyMask)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373353"></a>

## FMaterialCacheTagStack::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 452 · prototype

```
FMaterialCacheTagStack::DECLARE_TYPE_LAYOUT(FMaterialCacheTagStack,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373354"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 455 · function

```
bool operator ==(const FMaterialCacheTagStack & Lhs,const FMaterialCacheTagStack & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.TagGuid и правого операнда Rhs.TagGuid.

AST · строки 455–459

```
458 Возвращает Lhs.TagGuid == Rhs.TagGuid
```

<a id="sym-1373355"></a>

## operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 461 · function

```
bool operator !=(const FMaterialCacheTagStack & Lhs,const FMaterialCacheTagStack & Rhs)
```

AST · строки 461–464

```
463 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373356"></a>

## FMaterialCacheTagStack::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 466 · prototype

```
FMaterialCacheTagStack::LAYOUT_FIELD(FGuid,TagGuid)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373357"></a>

## FMaterialCacheTagStack::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 467 · prototype

```
FMaterialCacheTagStack::LAYOUT_FIELD_EDITORONLY(EShaderFrequencyMask,ShaderFrequencyMask)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373358"></a>

## FMaterialUniformParameterEvaluation::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 480 · prototype

```
FMaterialUniformParameterEvaluation::DECLARE_TYPE_LAYOUT(FMaterialUniformParameterEvaluation,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373359"></a>

## FMaterialUniformParameterEvaluation::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 482 · prototype

```
FMaterialUniformParameterEvaluation::LAYOUT_FIELD(uint16,ParameterIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373360"></a>

## FMaterialUniformParameterEvaluation::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 483 · prototype

```
FMaterialUniformParameterEvaluation::LAYOUT_FIELD(uint16,BufferOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373361"></a>

## FMaterialUniformParameterEvaluation::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 484 · prototype

```
FMaterialUniformParameterEvaluation::LAYOUT_FIELD(uint16,ComponentCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373362"></a>

## FMaterialUniformPreshaderHeader::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 489 · prototype

```
FMaterialUniformPreshaderHeader::DECLARE_TYPE_LAYOUT(FMaterialUniformPreshaderHeader,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373363"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 491 · function

```
bool operator ==(const FMaterialUniformPreshaderHeader & Lhs,const FMaterialUniformPreshaderHeader & Rhs)
```

AST · строки 491–497

```
493 Возвращает Lhs.Type == Rhs.Type && Lhs.BufferOffset == Rhs.BufferOffset && Lhs.OpcodeOffset == Rhs.OpcodeOffset && Lhs.OpcodeSize == Rhs.OpcodeSize
```

<a id="sym-1373364"></a>

## operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 498 · function

```
bool operator !=(const FMaterialUniformPreshaderHeader & Lhs,const FMaterialUniformPreshaderHeader & Rhs)
```

AST · строки 498–501

```
500 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373365"></a>

## FMaterialUniformPreshaderHeader::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 503 · prototype

```
FMaterialUniformPreshaderHeader::LAYOUT_FIELD(UE::Shader::EValueType,Type)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373366"></a>

## FMaterialUniformPreshaderHeader::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 504 · prototype

```
FMaterialUniformPreshaderHeader::LAYOUT_FIELD(uint16,BufferOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373367"></a>

## FMaterialUniformPreshaderHeader::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 505 · prototype

```
FMaterialUniformPreshaderHeader::LAYOUT_FIELD(uint32,OpcodeOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373368"></a>

## FMaterialUniformPreshaderHeader::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 506 · prototype

```
FMaterialUniformPreshaderHeader::LAYOUT_FIELD(uint32,OpcodeSize)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373369"></a>

## FMaterialNumericParameterInfo::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 511 · prototype

```
FMaterialNumericParameterInfo::DECLARE_TYPE_LAYOUT(FMaterialNumericParameterInfo,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373370"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 514 · function

```
bool operator ==(const FMaterialNumericParameterInfo & Lhs,const FMaterialNumericParameterInfo & Rhs)
```

AST · строки 514–517

```
516 Возвращает Lhs.ParameterInfo == Rhs.ParameterInfo && Lhs.ParameterType == Rhs.ParameterType && Lhs.DefaultValueOffset == Rhs.DefaultValueOffset
```

<a id="sym-1373371"></a>

## operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 518 · function

```
bool operator !=(const FMaterialNumericParameterInfo & Lhs,const FMaterialNumericParameterInfo & Rhs)
```

AST · строки 518–521

```
520 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373372"></a>

## FMaterialNumericParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 523 · prototype

```
FMaterialNumericParameterInfo::LAYOUT_FIELD(FHashedMaterialParameterInfo,ParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373373"></a>

## FMaterialNumericParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 524 · prototype

```
FMaterialNumericParameterInfo::LAYOUT_FIELD(EMaterialParameterType,ParameterType)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373374"></a>

## FMaterialNumericParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 525 · prototype

```
FMaterialNumericParameterInfo::LAYOUT_FIELD(uint32,DefaultValueOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373375"></a>

## FMaterialTextureParameterInfo::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 545 · prototype

```
FMaterialTextureParameterInfo::DECLARE_TYPE_LAYOUT(FMaterialTextureParameterInfo,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373376"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 547 · function

```
bool operator ==(const FMaterialTextureParameterInfo & Lhs,const FMaterialTextureParameterInfo & Rhs)
```

AST · строки 547–551

```
550 Возвращает Lhs.ParameterInfo == Rhs.ParameterInfo && Lhs.TextureIndex == Rhs.TextureIndex && Lhs.SamplerSource == Rhs.SamplerSource && Lhs.VirtualTextureLayerIndex == Rhs.VirtualTextureLayerIndex
```

<a id="sym-1373377"></a>

## operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 552 · function

```
bool operator !=(const FMaterialTextureParameterInfo & Lhs,const FMaterialTextureParameterInfo & Rhs)
```

AST · строки 552–555

```
554 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373378"></a>

## FMaterialTextureParameterInfo::GetParameterName

Source/Runtime/Engine/Public/MaterialShared.h, строка 557 · function

```
FName FMaterialTextureParameterInfo::GetParameterName() const
```

Возвращает результат ScriptNameToName с аргументами ParameterInfo.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–557

```
557 Возвращает ScriptNameToName(ParameterInfo.Name)
```

<a id="sym-1373379"></a>

## FMaterialTextureParameterInfo::GetGameThreadTextureValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 559 · prototype

```
void FMaterialTextureParameterInfo::GetGameThreadTextureValue(const UMaterialInterface * MaterialInterface,const FMaterial & Material,UTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338417)

<a id="sym-1373380"></a>

## FMaterialTextureParameterInfo::GetGameThreadTextureValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 560 · prototype

```
void FMaterialTextureParameterInfo::GetGameThreadTextureValue(const UMaterialInterface * MaterialInterface,const FMaterial & Material,USparseVolumeTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338418)

<a id="sym-1373381"></a>

## FMaterialTextureParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 562 · prototype

```
FMaterialTextureParameterInfo::LAYOUT_FIELD(FHashedMaterialParameterInfo,ParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373382"></a>

## FMaterialTextureParameterInfo::LAYOUT_FIELD_INITIALIZED

Source/Runtime/Engine/Public/MaterialShared.h, строка 563 · prototype

```
FMaterialTextureParameterInfo::LAYOUT_FIELD_INITIALIZED(int32,TextureIndex,INDEX_NONE)
```

[Одноимённые определения макроса](macros.md#macro-1510)

<a id="sym-1373383"></a>

## FMaterialTextureParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 564 · prototype

```
FMaterialTextureParameterInfo::LAYOUT_FIELD(TEnumAsByte<ESamplerSourceMode>,SamplerSource)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373384"></a>

## FMaterialTextureParameterInfo::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 566 · prototype

```
FMaterialTextureParameterInfo::LAYOUT_FIELD_EDITORONLY(EShaderFrequencyMask,ShaderFrequencyMask)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373385"></a>

## FMaterialTextureCollectionParameterInfo::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 571 · prototype

```
FMaterialTextureCollectionParameterInfo::DECLARE_TYPE_LAYOUT(FMaterialTextureCollectionParameterInfo,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373386"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 573 · function

```
bool operator ==(const FMaterialTextureCollectionParameterInfo & Lhs,const FMaterialTextureCollectionParameterInfo & Rhs)
```

AST · строки 573–577

```
576 Возвращает Lhs.ParameterInfo == Rhs.ParameterInfo && Lhs.TextureCollectionIndex == Rhs.TextureCollectionIndex && Lhs.bIsVirtualCollection == Rhs.bIsVirtualCollection
```

<a id="sym-1373387"></a>

## operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 578 · function

```
bool operator !=(const FMaterialTextureCollectionParameterInfo & Lhs,const FMaterialTextureCollectionParameterInfo & Rhs)
```

AST · строки 578–581

```
580 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373388"></a>

## FMaterialTextureCollectionParameterInfo::GetGameThreadTextureCollectionValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 583 · prototype

```
void FMaterialTextureCollectionParameterInfo::GetGameThreadTextureCollectionValue(const UMaterialInterface * MaterialInterface,const FMaterial & Material,UTextureCollection * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338420)

<a id="sym-1373389"></a>

## FMaterialTextureCollectionParameterInfo::GetTextureCollection

Source/Runtime/Engine/Public/MaterialShared.h, строка 584 · prototype

```
void FMaterialTextureCollectionParameterInfo::GetTextureCollection(const FMaterialRenderContext & Context,const UTextureCollection * & OutTextureCollection) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338419)

<a id="sym-1373390"></a>

## FMaterialTextureCollectionParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 586 · prototype

```
FMaterialTextureCollectionParameterInfo::LAYOUT_FIELD(FHashedMaterialParameterInfo,ParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373391"></a>

## FMaterialTextureCollectionParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 587 · prototype

```
FMaterialTextureCollectionParameterInfo::LAYOUT_FIELD(int32,TextureCollectionIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373392"></a>

## FMaterialTextureCollectionParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 588 · prototype

```
FMaterialTextureCollectionParameterInfo::LAYOUT_FIELD(bool,bIsVirtualCollection)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373393"></a>

## FMaterialTextureCollectionParameterInfo::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 589 · prototype

```
FMaterialTextureCollectionParameterInfo::LAYOUT_FIELD_EDITORONLY(EShaderFrequencyMask,ShaderFrequencyMask)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373394"></a>

## FMaterialExternalTextureParameterInfo::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 594 · prototype

```
FMaterialExternalTextureParameterInfo::DECLARE_TYPE_LAYOUT(FMaterialExternalTextureParameterInfo,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373395"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 596 · function

```
bool operator ==(const FMaterialExternalTextureParameterInfo & Lhs,const FMaterialExternalTextureParameterInfo & Rhs)
```

AST · строки 596–600

```
599 Возвращает Lhs.SourceTextureIndex == Rhs.SourceTextureIndex && Lhs.ExternalTextureGuid == Rhs.ExternalTextureGuid && Lhs.ParameterName == Rhs.ParameterName
```

<a id="sym-1373396"></a>

## operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 601 · function

```
bool operator !=(const FMaterialExternalTextureParameterInfo & Lhs,const FMaterialExternalTextureParameterInfo & Rhs)
```

AST · строки 601–604

```
603 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373397"></a>

## FMaterialExternalTextureParameterInfo::GetExternalTexture

Source/Runtime/Engine/Public/MaterialShared.h, строка 606 · prototype

```
bool FMaterialExternalTextureParameterInfo::GetExternalTexture(const FMaterialRenderContext & Context,FTextureRHIRef & OutTextureRHI,FSamplerStateRHIRef & OutSamplerStateRHI) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338421)

<a id="sym-1373398"></a>

## FMaterialExternalTextureParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 608 · prototype

```
FMaterialExternalTextureParameterInfo::LAYOUT_FIELD(FScriptName,ParameterName)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373399"></a>

## FMaterialExternalTextureParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 609 · prototype

```
FMaterialExternalTextureParameterInfo::LAYOUT_FIELD(FGuid,ExternalTextureGuid)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373400"></a>

## FMaterialExternalTextureParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 610 · prototype

```
FMaterialExternalTextureParameterInfo::LAYOUT_FIELD(int32,SourceTextureIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373401"></a>

## FMaterialExternalTextureParameterInfo::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 611 · prototype

```
FMaterialExternalTextureParameterInfo::LAYOUT_FIELD_EDITORONLY(EShaderFrequencyMask,ShaderFrequencyMask)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373402"></a>

## FUniformParameterOverrides::SetNumericOverride

Source/Runtime/Engine/Public/MaterialShared.h, строка 617 · prototype

```
void FUniformParameterOverrides::SetNumericOverride(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,const UE::Shader::FValue & Value)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338348)

<a id="sym-1373403"></a>

## FUniformParameterOverrides::ClearNumericOverride

Source/Runtime/Engine/Public/MaterialShared.h, строка 618 · prototype

```
void FUniformParameterOverrides::ClearNumericOverride(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338349)

<a id="sym-1373404"></a>

## FUniformParameterOverrides::GetNumericOverride

Source/Runtime/Engine/Public/MaterialShared.h, строка 619 · prototype

```
bool FUniformParameterOverrides::GetNumericOverride(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,UE::Shader::FValue & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338350)

<a id="sym-1373405"></a>

## FUniformParameterOverrides::SetTextureOverride

Source/Runtime/Engine/Public/MaterialShared.h, строка 621 · prototype

```
void FUniformParameterOverrides::SetTextureOverride(EMaterialTextureParameterType Type,const FMaterialTextureParameterInfo & ParameterInfo,UTexture * Texture)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338351)

<a id="sym-1373406"></a>

## FUniformParameterOverrides::GetTextureOverride_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 622 · prototype

```
UTexture * FUniformParameterOverrides::GetTextureOverride_GameThread(EMaterialTextureParameterType Type,const FMaterialTextureParameterInfo & ParameterInfo) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338353)

<a id="sym-1373407"></a>

## FUniformParameterOverrides::GetTextureOverride_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 623 · prototype

```
UTexture * FUniformParameterOverrides::GetTextureOverride_RenderThread(EMaterialTextureParameterType Type,const FMaterialTextureParameterInfo & ParameterInfo) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338354)

<a id="sym-1373408"></a>

## FUniformParameterOverrides::operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 631 · function

```
bool FUniformParameterOverrides::operator ==(const FNumericParameterKey & Lhs,const FNumericParameterKey & Rhs)
```

AST · строки 631–634

```
633 Возвращает Lhs.ParameterInfo == Rhs.ParameterInfo && Lhs.ParameterType == Rhs.ParameterType
```

<a id="sym-1373409"></a>

## FUniformParameterOverrides::operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 635 · function

```
bool FUniformParameterOverrides::operator !=(const FNumericParameterKey & Lhs,const FNumericParameterKey & Rhs)
```

AST · строки 635–638

```
637 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373410"></a>

## FUniformParameterOverrides::GetTypeHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 639 · function

```
uint32 FUniformParameterOverrides::GetTypeHash(const FNumericParameterKey & Value)
```

AST · строки 639–642

```
641 Возвращает HashCombine(GetTypeHash(Value.ParameterInfo), GetTypeHash(Value.ParameterType))
```

<a id="sym-1373411"></a>

## FUniformParameterOverrides::operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 652 · function

```
bool FUniformParameterOverrides::operator ==(const FTextureParameterKey & Lhs,const FTextureParameterKey & Rhs)
```

AST · строки 652–655

```
654 Возвращает Lhs.ParameterInfo == Rhs.ParameterInfo && Lhs.TextureIndex == Rhs.TextureIndex
```

<a id="sym-1373412"></a>

## FUniformParameterOverrides::operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 656 · function

```
bool FUniformParameterOverrides::operator !=(const FTextureParameterKey & Lhs,const FTextureParameterKey & Rhs)
```

AST · строки 656–659

```
658 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1373413"></a>

## FUniformParameterOverrides::GetTypeHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 660 · function

```
uint32 FUniformParameterOverrides::GetTypeHash(const FTextureParameterKey & Value)
```

AST · строки 660–663

```
662 Возвращает HashCombine(GetTypeHash(Value.ParameterInfo), GetTypeHash(Value.TextureIndex))
```

<a id="sym-1373414"></a>

## FCompactionMetaDataSegment::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 673 · prototype

```
FCompactionMetaDataSegment::DECLARE_TYPE_LAYOUT(FCompactionMetaDataSegment,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373415"></a>

## FCompactionMetaDataSegment::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 675 · prototype

```
FCompactionMetaDataSegment::LAYOUT_FIELD(uint16,SrcOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373416"></a>

## FCompactionMetaDataSegment::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 676 · prototype

```
FCompactionMetaDataSegment::LAYOUT_FIELD(uint16,DestOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373417"></a>

## FCompactionMetaDataSegment::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 677 · prototype

```
FCompactionMetaDataSegment::LAYOUT_FIELD(uint16,SizeToCopy)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373418"></a>

## FCompactUniformExpressionSet::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 684 · prototype

```
FCompactUniformExpressionSet::DECLARE_TYPE_LAYOUT(FCompactUniformExpressionSet,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373419"></a>

## FCompactUniformExpressionSet::FCompactUniformExpressionSet

Source/Runtime/Engine/Public/MaterialShared.h, строка 686 · function

```
FCompactUniformExpressionSet::FCompactUniformExpressionSet()
```

AST · строки 686–686

```
686 Инициализирует — : UniformPreshaderBufferSize(0u)
686 Пустое тело функции.
```

<a id="sym-1373420"></a>

## FCompactUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 688 · prototype

```
FCompactUniformExpressionSet::LAYOUT_FIELD(FRHIUniformBufferLayoutInitializer,UniformBufferLayoutInitializer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373421"></a>

## FCompactUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 689 · prototype

```
FCompactUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FCompactionMetaDataSegment>,CompactionSegments)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373422"></a>

## FCompactUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 690 · prototype

```
FCompactUniformExpressionSet::LAYOUT_FIELD(uint32,UniformPreshaderBufferSize)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373423"></a>

## FUniformExpressionSet::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 696 · prototype

```
FUniformExpressionSet::DECLARE_TYPE_LAYOUT(FUniformExpressionSet,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373424"></a>

## FUniformExpressionSet::FUniformExpressionSet

Source/Runtime/Engine/Public/MaterialShared.h, строка 698 · function

```
FUniformExpressionSet::FUniformExpressionSet()
```

AST · строки 698–698

```
698 Инициализирует — : UniformPreshaderBufferSize(0u)
698 Пустое тело функции.
```

<a id="sym-1373425"></a>

## FUniformExpressionSet::IsEmpty

Source/Runtime/Engine/Public/MaterialShared.h, строка 700 · prototype

```
bool FUniformExpressionSet::IsEmpty() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338355)

<a id="sym-1373426"></a>

## FUniformExpressionSet::operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 701 · prototype

```
bool FUniformExpressionSet::operator ==(const FUniformExpressionSet & ReferenceSet) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338356)

<a id="sym-1373427"></a>

## FUniformExpressionSet::GetSummaryString

Source/Runtime/Engine/Public/MaterialShared.h, строка 702 · prototype

```
FString FUniformExpressionSet::GetSummaryString() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338357)

<a id="sym-1373428"></a>

## FUniformExpressionSet::CreateBufferStructs

Source/Runtime/Engine/Public/MaterialShared.h, строка 705 · prototype

```
TArray<FShaderParametersMetadata * > FUniformExpressionSet::CreateBufferStructs(EShaderPrecisionModifier::Type ParameterPrecision)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338364)

<a id="sym-1373429"></a>

## FUniformExpressionSet::SetParameterCollections

Source/Runtime/Engine/Public/MaterialShared.h, строка 708 · prototype

```
void FUniformExpressionSet::SetParameterCollections(TConstArrayView<const class UMaterialParameterCollection * > Collections)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338358)

<a id="sym-1373430"></a>

## FUniformExpressionSet::FillUniformBuffer

Source/Runtime/Engine/Public/MaterialShared.h, строка 710 · prototype

```
void FUniformExpressionSet::FillUniformBuffer(const FMaterialRenderContext & MaterialRenderContext,const FUniformExpressionCache & UniformExpressionCache,const FRHIUniformBufferLayout * UniformBufferLayout,uint8 * TempBuffer,int TempBufferSize) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338388)

<a id="sym-1373431"></a>

## FUniformExpressionSet::FillUniformBuffer

Source/Runtime/Engine/Public/MaterialShared.h, строка 712 · prototype

```
void FUniformExpressionSet::FillUniformBuffer(const FMaterialRenderContext & MaterialRenderContext,TConstArrayView<IAllocatedVirtualTexture * > AllocatedVTs,const FRHIUniformBufferLayout * UniformBufferLayout,uint8 * TempBuffer,int TempBufferSize) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338391)

<a id="sym-1373432"></a>

## FUniformExpressionSet::CompactUniformBuffer

Source/Runtime/Engine/Public/MaterialShared.h, строка 714 · prototype

```
void FUniformExpressionSet::CompactUniformBuffer(uint8 * DestBuffer,int32 DestBufferSize,const uint8 * SrcBuffer,int32 SrcBufferSize,const FCompactUniformExpressionSet & CompactUniforms)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338389)

<a id="sym-1373433"></a>

## FUniformExpressionSet::GetReferencedTexture2DRHIHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 717 · prototype

```
uint32 FUniformExpressionSet::GetReferencedTexture2DRHIHash(const FMaterialRenderContext & MaterialRenderContext) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338392)

Комментарий исходника

```
Get a combined hash of all referenced Texture2D's underlying RHI textures, going through TextureReferences. Can be used to tell if any texture has gone through texture streaming mip changes recently.
```

<a id="sym-1373434"></a>

## FUniformExpressionSet::HasExternalTextureExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 719 · function

```
bool FUniformExpressionSet::HasExternalTextureExpressions() const
```

AST · строки 719–722

```
721 Возвращает UniformExternalTextureParameters.Num() > 0
```

<a id="sym-1373435"></a>

## FUniformExpressionSet::GetUniformBufferLayoutInitializer

Source/Runtime/Engine/Public/MaterialShared.h, строка 724 · function

```
const FRHIUniformBufferLayoutInitializer & FUniformExpressionSet::GetUniformBufferLayoutInitializer() const
```

Границы Ctags · строки 724–727

```
726 Возвращает UniformBufferLayoutInitializer
```

<a id="sym-1373436"></a>

## FUniformExpressionSet::GetDefaultParameterValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 729 · function

```
UE::Shader::FValue FUniformExpressionSet::GetDefaultParameterValue(EMaterialParameterType Type,uint32 Offset) const
```

AST · строки 729–732

```
731 Возвращает UE::Shader::FValue::FromMemoryImage(GetShaderValueType(Type), DefaultValues.GetData() + Offset)
```

<a id="sym-1373437"></a>

## FUniformExpressionSet::GetDefaultParameterData

Source/Runtime/Engine/Public/MaterialShared.h, строка 734 · function

```
const uint8 * FUniformExpressionSet::GetDefaultParameterData(uint32 Offset) const
```

AST · строки 734–737

```
736 Возвращает DefaultValues.GetData() + Offset
```

<a id="sym-1373438"></a>

## FUniformExpressionSet::GetNumericParameter

Source/Runtime/Engine/Public/MaterialShared.h, строка 739 · function

```
const FMaterialNumericParameterInfo & FUniformExpressionSet::GetNumericParameter(uint32 Index) const
```

Возвращает результат индексирования UniformNumericParameters значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа UniformNumericParameters.

Границы Ctags · строки 739–739

```
739 Возвращает UniformNumericParameters[Index]
```

<a id="sym-1373439"></a>

## FUniformExpressionSet::GetTextureParameter

Source/Runtime/Engine/Public/MaterialShared.h, строка 740 · function

```
const FMaterialTextureParameterInfo & FUniformExpressionSet::GetTextureParameter(EMaterialTextureParameterType Type,int32 Index) const
```

Границы Ctags · строки 740–740

```
740 Возвращает UniformTextureParameters[(uint32)Type][Index]
```

<a id="sym-1373440"></a>

## FUniformExpressionSet::GetTextureCollectionParameter

Source/Runtime/Engine/Public/MaterialShared.h, строка 741 · function

```
const FMaterialTextureCollectionParameterInfo & FUniformExpressionSet::GetTextureCollectionParameter(int32 Index) const
```

Возвращает результат индексирования UniformTextureCollectionParameters значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа UniformTextureCollectionParameters.

Границы Ctags · строки 741–741

```
741 Возвращает UniformTextureCollectionParameters[Index]
```

<a id="sym-1373441"></a>

## FUniformExpressionSet::GetNumTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 743 · function

```
int32 FUniformExpressionSet::GetNumTextures(EMaterialTextureParameterType Type) const
```

AST · строки 743–743

```
743 Возвращает UniformTextureParameters[(uint32)Type].Num()
```

<a id="sym-1373442"></a>

## FUniformExpressionSet::AddTextureShaderFrequencyMask

Source/Runtime/Engine/Public/MaterialShared.h, строка 745 · function

```
void FUniformExpressionSet::AddTextureShaderFrequencyMask(EMaterialTextureParameterType Type,int32 Index,EShaderFrequencyMask Mask)
```

AST · строки 745–748

```
747 Обновляет UniformTextureParameters[(int32)Type][Index].ShaderFrequencyMask операцией |= с Mask
```

<a id="sym-1373443"></a>

## FUniformExpressionSet::GetGameThreadTextureValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 750 · prototype

```
void FUniformExpressionSet::GetGameThreadTextureValue(EMaterialTextureParameterType Type,int32 Index,const UMaterialInterface * MaterialInterface,const FMaterial & Material,UTexture * & OutValue,bool bAllowOverride=true) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338382)

<a id="sym-1373444"></a>

## FUniformExpressionSet::GetTextureValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 751 · prototype

```
void FUniformExpressionSet::GetTextureValue(EMaterialTextureParameterType Type,int32 Index,const FMaterialRenderContext & Context,const FMaterial & Material,const UTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338383)

<a id="sym-1373445"></a>

## FUniformExpressionSet::GetTextureValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 752 · prototype

```
void FUniformExpressionSet::GetTextureValue(int32 Index,const FMaterialRenderContext & Context,const FMaterial & Material,const URuntimeVirtualTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338384)

<a id="sym-1373446"></a>

## FUniformExpressionSet::GetTextureValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 753 · prototype

```
void FUniformExpressionSet::GetTextureValue(int32 Index,const FMaterialRenderContext & Context,const FMaterial & Material,const USparseVolumeTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338385)

<a id="sym-1373447"></a>

## FUniformExpressionSet::GetNumTextureCollections

Source/Runtime/Engine/Public/MaterialShared.h, строка 755 · function

```
int32 FUniformExpressionSet::GetNumTextureCollections() const
```

Возвращает результат UniformTextureCollectionParameters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–755

```
755 Возвращает UniformTextureCollectionParameters.Num()
```

<a id="sym-1373448"></a>

## FUniformExpressionSet::GetGameThreadTextureCollectionValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 756 · prototype

```
void FUniformExpressionSet::GetGameThreadTextureCollectionValue(int32 Index,const UMaterialInterface * MaterialInterface,const FMaterial & Material,UTextureCollection * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338387)

<a id="sym-1373449"></a>

## FUniformExpressionSet::GetTextureCollectionValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 757 · prototype

```
void FUniformExpressionSet::GetTextureCollectionValue(int32 Index,const FMaterialRenderContext & Context,const FMaterial & Material,const UTextureCollection * & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338386)

<a id="sym-1373450"></a>

## FUniformExpressionSet::FindOrAddTextureParameter

Source/Runtime/Engine/Public/MaterialShared.h, строка 759 · prototype

```
int32 FUniformExpressionSet::FindOrAddTextureParameter(EMaterialTextureParameterType Type,const FMaterialTextureParameterInfo & Info)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338370)

<a id="sym-1373451"></a>

## FUniformExpressionSet::FindOrAddTextureCollectionParameter

Source/Runtime/Engine/Public/MaterialShared.h, строка 760 · prototype

```
int32 FUniformExpressionSet::FindOrAddTextureCollectionParameter(const FMaterialTextureCollectionParameterInfo & Info)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338371)

<a id="sym-1373452"></a>

## FUniformExpressionSet::FindOrAddExternalTextureParameter

Source/Runtime/Engine/Public/MaterialShared.h, строка 761 · prototype

```
int32 FUniformExpressionSet::FindOrAddExternalTextureParameter(const FMaterialExternalTextureParameterInfo & Info)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338372)

<a id="sym-1373453"></a>

## FUniformExpressionSet::FindOrAddNumericParameter

Source/Runtime/Engine/Public/MaterialShared.h, строка 762 · prototype

```
int32 FUniformExpressionSet::FindOrAddNumericParameter(EMaterialParameterType Type,const FMaterialParameterInfo & ParameterInfo,uint32 DefaultValueOffset)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338373)

<a id="sym-1373454"></a>

## FUniformExpressionSet::AddDefaultParameterValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 763 · prototype

```
uint32 FUniformExpressionSet::AddDefaultParameterValue(const UE::Shader::FValue & Value)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338374)

<a id="sym-1373455"></a>

## FUniformExpressionSet::AddNumericParameterEvaluation

Source/Runtime/Engine/Public/MaterialShared.h, строка 767 · prototype

```
void FUniformExpressionSet::AddNumericParameterEvaluation(uint32 ParameterIndex,uint32 BufferOffset,uint32 ComponentCount)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338375)

Комментарий исходника

```
Adds a new direct parameter evaluation for parameter with specified index (returned by FindOrAddNumericParameter)
BufferOffset is the location in the uniform buffer in which to evaluate the parameter (in multiple of float components).
```

<a id="sym-1373456"></a>

## FUniformExpressionSet::FixupNumericParameterEvaluations

Source/Runtime/Engine/Public/MaterialShared.h, строка 771 · prototype

```
void FUniformExpressionSet::FixupNumericParameterEvaluations(TConstArrayView<uint16> Remap,TConstArrayView<uint8> UniformComponentCount)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338376)

Комментарий исходника

```
Fixes up numeric parameter evaluation indices to offsets in the output buffer, using the given remapping table.
Also, optionally fixes up component counts.
```

<a id="sym-1373457"></a>

## FUniformExpressionSet::AllocateFromUniformBuffer

Source/Runtime/Engine/Public/MaterialShared.h, строка 776 · prototype

```
uint32 FUniformExpressionSet::AllocateFromUniformBuffer(uint32 NumOfFloat4s)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338377)

Комментарий исходника

```
Allocates the specified number of float4s in the uniform buffer and returns the index
of the first newly allocated float4 in the buffer.
Note: multiply returned value by sizeof(float4) to know the byte offset in the buffer.
```

<a id="sym-1373458"></a>

## FUniformExpressionSet::GetUniformBufferSize

Source/Runtime/Engine/Public/MaterialShared.h, строка 779 · function

```
uint32 FUniformExpressionSet::GetUniformBufferSize() const
```

AST · строки 779–779

```
779 Возвращает UniformPreshaderBufferSize
```

<a id="sym-1373459"></a>

## FUniformExpressionSet::GetPreshaderData

Source/Runtime/Engine/Public/MaterialShared.h, строка 782 · function

```
UE::Shader::FPreshaderData & FUniformExpressionSet::GetPreshaderData()
```

Границы Ctags · строки 782–782

```
782 Возвращает UniformPreshaderData
```

<a id="sym-1373460"></a>

## FUniformExpressionSet::GetPreshaderData

Source/Runtime/Engine/Public/MaterialShared.h, строка 783 · function

```
const UE::Shader::FPreshaderData & FUniformExpressionSet::GetPreshaderData() const
```

Границы Ctags · строки 783–783

```
783 Возвращает UniformPreshaderData
```

<a id="sym-1373461"></a>

## FUniformExpressionSet::GetTemporaryBufferSize

Source/Runtime/Engine/Public/MaterialShared.h, строка 786 · function

```
uint32 FUniformExpressionSet::GetTemporaryBufferSize() const
```

AST · строки 786–786

```
786 Возвращает UniformPreshaderData.Preshader2TemporarySize
```

<a id="sym-1373462"></a>

## FUniformExpressionSet::GetMaterialCacheTagStacks

Source/Runtime/Engine/Public/MaterialShared.h, строка 788 · function

```
TConstArrayView<FMaterialCacheTagStack> FUniformExpressionSet::GetMaterialCacheTagStacks() const
```

AST · строки 788–788

```
788 Возвращает MaterialCacheTagStacks
```

<a id="sym-1373463"></a>

## FUniformExpressionSet::GetVTStacks

Source/Runtime/Engine/Public/MaterialShared.h, строка 790 · function

```
TConstArrayView<FMaterialVirtualTextureStack> FUniformExpressionSet::GetVTStacks() const
```

AST · строки 790–790

```
790 Возвращает VTStacks
```

<a id="sym-1373464"></a>

## FUniformExpressionSet::GetVTStack

Source/Runtime/Engine/Public/MaterialShared.h, строка 791 · function

```
const FMaterialVirtualTextureStack & FUniformExpressionSet::GetVTStack(int32 Index) const
```

Возвращает результат индексирования VTStacks значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа VTStacks.

Границы Ctags · строки 791–791

```
791 Возвращает VTStacks[Index]
```

<a id="sym-1373465"></a>

## FUniformExpressionSet::AddVTStack

Source/Runtime/Engine/Public/MaterialShared.h, строка 792 · prototype

```
int32 FUniformExpressionSet::AddVTStack(int32 InPreallocatedStackTextureIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338378)

<a id="sym-1373466"></a>

## FUniformExpressionSet::AddVTLayer

Source/Runtime/Engine/Public/MaterialShared.h, строка 793 · prototype

```
int32 FUniformExpressionSet::AddVTLayer(int32 StackIndex,int32 TextureIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338379)

<a id="sym-1373467"></a>

## FUniformExpressionSet::SetVTLayer

Source/Runtime/Engine/Public/MaterialShared.h, строка 794 · prototype

```
void FUniformExpressionSet::SetVTLayer(int32 StackIndex,int32 VTLayerIndex,int32 TextureIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338380)

<a id="sym-1373468"></a>

## FUniformExpressionSet::WriteUniformPreshaderEntry

Source/Runtime/Engine/Public/MaterialShared.h, строка 800 · prototype

```
void FUniformExpressionSet::WriteUniformPreshaderEntry(uint32 BufferOffset,UE::Shader::EValueType EntryType,const TFunction<void (UE::Shader::FPreshaderData &)> & EntryGenerator)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338381)

Комментарий исходника

```
Writes a new uniform preshader entry.
@param BufferOffset Specifies the location in the preshader buffer where the result of the preshader instruction will be written to. See FMaterialUniformPreshaderHeader::BufferOffset.
@param EntryType Specifies the value type of the preshader instruction output. See FMaterialUniformPreshaderHeader::Type.
@param EntryGenerator Callback that writes the preshader opcodes.
```

<a id="sym-1373469"></a>

## FUniformExpressionSet::CountTextureCollections

Source/Runtime/Engine/Public/MaterialShared.h, строка 802 · prototype

```
void FUniformExpressionSet::CountTextureCollections(uint32 & BindlessCollections,uint32 & VirtualCollections) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337796)

<a id="sym-1373470"></a>

## FUniformExpressionSet::GetCompactUniformsVS

Source/Runtime/Engine/Public/MaterialShared.h, строка 804 · function

```
const FCompactUniformExpressionSet * FUniformExpressionSet::GetCompactUniformsVS() const
```

AST · строки 804–808

```
806 Вызывает check(CompactUniformsVSOptional.Num() <= 1)
807 Возвращает CompactUniformsVSOptional.IsEmpty() ? nullptr : &CompactUniformsVSOptional[0]
```

<a id="sym-1373471"></a>

## FUniformExpressionSet::GetCompactUniformsVS

Source/Runtime/Engine/Public/MaterialShared.h, строка 810 · function

```
FCompactUniformExpressionSet * FUniformExpressionSet::GetCompactUniformsVS()
```

AST · строки 810–814

```
812 Вызывает check(CompactUniformsVSOptional.Num() <= 1)
813 Возвращает CompactUniformsVSOptional.IsEmpty() ? nullptr : &CompactUniformsVSOptional[0]
```

<a id="sym-1373472"></a>

## FUniformExpressionSet::CreateCompactUniformsVS

Source/Runtime/Engine/Public/MaterialShared.h, строка 816 · function

```
FCompactUniformExpressionSet * FUniformExpressionSet::CreateCompactUniformsVS()
```

AST · строки 816–821

```
818 Вызывает CompactUniformsVSOptional.Empty()
819 Вызывает CompactUniformsVSOptional.Add(FCompactUniformExpressionSet())
820 Возвращает &CompactUniformsVSOptional[0]
```

<a id="sym-1373473"></a>

## FUniformExpressionSet::EmptyCompactUniformsVS

Source/Runtime/Engine/Public/MaterialShared.h, строка 823 · function

```
void FUniformExpressionSet::EmptyCompactUniformsVS()
```

Передаёт управление CompactUniformsVSOptional.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 823–826

```
825 Вызывает CompactUniformsVSOptional.Empty()
```

<a id="sym-1373474"></a>

## FUniformExpressionSet::FVTPackedStackAndLayerIndex::FVTPackedStackAndLayerIndex

Source/Runtime/Engine/Public/MaterialShared.h, строка 831 · function

```
FUniformExpressionSet::FVTPackedStackAndLayerIndex::FVTPackedStackAndLayerIndex(uint16 InStackIndex,uint16 InLayerIndex)
```

AST · строки 831–831

```
831 Инициализирует — : StackIndex(InStackIndex), LayerIndex(InLayerIndex)
831 Пустое тело функции.
```

<a id="sym-1373475"></a>

## FUniformExpressionSet::GetVTStackAndLayerIndex

Source/Runtime/Engine/Public/MaterialShared.h, строка 841 · prototype

```
FVTPackedStackAndLayerIndex FUniformExpressionSet::GetVTStackAndLayerIndex(int32 UniformExpressionIndex) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338368)

<a id="sym-1373476"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 851 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FMaterialUniformParameterEvaluation>,UniformParameterEvaluations)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373477"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 852 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FMaterialUniformPreshaderHeader>,UniformPreshaders)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373478"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 853 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FMaterialNumericParameterInfo>,UniformNumericParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373479"></a>

## FUniformExpressionSet::LAYOUT_ARRAY

Source/Runtime/Engine/Public/MaterialShared.h, строка 854 · prototype

```
FUniformExpressionSet::LAYOUT_ARRAY(TMemoryImageArray<FMaterialTextureParameterInfo>,UniformTextureParameters,NumMaterialTextureParameterTypes)
```

[Одноимённые определения макроса](macros.md#macro-1506)

<a id="sym-1373480"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 855 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FMaterialExternalTextureParameterInfo>,UniformExternalTextureParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373481"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 856 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FMaterialTextureCollectionParameterInfo>,UniformTextureCollectionParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373482"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 857 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(uint32,UniformPreshaderBufferSize)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373483"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 859 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(UE::Shader::FPreshaderData,UniformPreshaderData)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373484"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 860 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<uint8>,DefaultValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373485"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 863 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FMaterialVirtualTextureStack>,VTStacks)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Virtual texture stacks found during compilation
```

<a id="sym-1373486"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 866 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FMaterialCacheTagStack>,MaterialCacheTagStacks)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Material cache tag stacks found during translation
```

<a id="sym-1373487"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 871 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(FRHIUniformBufferLayoutInitializer,UniformBufferLayoutInitializer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373488"></a>

## FUniformExpressionSet::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 875 · prototype

```
FUniformExpressionSet::LAYOUT_FIELD(TMemoryImageArray<FCompactUniformExpressionSet>,CompactUniformsVSOptional)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Using TMemoryImageArray here because CompactUniformsVS is optional for now, and we don't want to bloat FUniformExpressionSet when disabled
FUniformExpressionSet are getting copied with shadermaps, so things are usually copied by value, so having a pointer makes things trickier
```

<a id="sym-1373489"></a>

## FMaterialCompilationOutput::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 885 · prototype

```
FMaterialCompilationOutput::DECLARE_TYPE_LAYOUT(FMaterialCompilationOutput,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373490"></a>

## FMaterialCompilationOutput::FMaterialCompilationOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 887 · function

```
FMaterialCompilationOutput::FMaterialCompilationOutput()
```

AST · строки 887–928

```
887 Инициализирует — : UsedSceneTextures(0), UsedPathTracingBufferTextures(0), #if WITH_EDITOR EstimatedNumTextureSamplesVS(0), EstimatedNumTextureSamplesPS(0), EstimatedNumVirtualTextureLookups(0), NumUsedUVScalars(0), NumUsedCustomInterpolatorScalars(0), NumVirtualTextureFeedbackRequests(0), #endif SubstrateMaterialCompilationOutput(), UsedDBufferTextures(0), RuntimeVirtualTextureOutputAttributeMask(0), bNeedsSceneTextures(false), bUsesDBufferTextureLookup(false), bUsesEyeAdaptation(false), bModifiesMeshPosition(false), bUsesWorldPositionOffset(false), bUsesTemporalResponsiveness(false), bUsesMotionVectorWorldOffset(false), bUsesGlobalDistanceField(false), bUsesPixelDepthOffset(false), bUsesDistanceCullFade(false), bUsesPerInstanceCustomData(false), bUsesVertexInterpolator(false), bHasRuntimeVirtualTextureOutputNode(false), bUsesAnisotropy(false), bIsLightFunctionAtlasCompatible(false), bUsesDisplacement(false), bUsedWithNeuralNetworks(false), bUsesCustomizedUVs(false), bUsesOpacityMask(false), bUsesCustomHLSLPixelDiscard(false), bUsesOpacity(false)
923 Ветка препроцессора — #if WITH_EDITOR
924   Вызывает FMemory::Memzero(EstimatedLWCFuncUsagesVS)
925   Вызывает FMemory::Memzero(EstimatedLWCFuncUsagesPS)
926   Вызывает FMemory::Memzero(EstimatedLWCFuncUsagesCS)
```

<a id="sym-1373491"></a>

## FMaterialCompilationOutput::IsSceneTextureUsed

Source/Runtime/Engine/Public/MaterialShared.h, строка 930 · function

```
bool FMaterialCompilationOutput::IsSceneTextureUsed(ESceneTextureId TexId) const
```

AST · строки 930–930

```
930 Возвращает (UsedSceneTextures & (1 << TexId)) != 0
```

<a id="sym-1373492"></a>

## FMaterialCompilationOutput::SetIsSceneTextureUsed

Source/Runtime/Engine/Public/MaterialShared.h, строка 932 · function

```
void FMaterialCompilationOutput::SetIsSceneTextureUsed(ESceneTextureId TexId)
```

AST · строки 932–939

```
935 Если (TexId < PPI_UserSceneTexture0)
937   Обновляет UsedSceneTextures операцией |= с (1 << TexId)
```

<a id="sym-1373493"></a>

## FMaterialCompilationOutput::FindOrAddUserSceneTexture

Source/Runtime/Engine/Public/MaterialShared.h, строка 943 · prototype

```
int32 FMaterialCompilationOutput::FindOrAddUserSceneTexture(FName UserSceneTexture)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338269)

Комментарий исходника

```
Returns Id for a user scene texture input, or INDEX_NONE if allocation fails.
```

<a id="sym-1373494"></a>

## FMaterialCompilationOutput::FindUserSceneTexture

Source/Runtime/Engine/Public/MaterialShared.h, строка 946 · prototype

```
int32 FMaterialCompilationOutput::FindUserSceneTexture(FName UserSceneTexture) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338270)

Комментарий исходника

```
Returns Id for a user scene texture input, or INDEX_NONE if not found.
```

<a id="sym-1373495"></a>

## FMaterialCompilationOutput::GetNumPostProcessInputsUsed

Source/Runtime/Engine/Public/MaterialShared.h, строка 950 · prototype

```
int32 FMaterialCompilationOutput::GetNumPostProcessInputsUsed() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338271)

Комментарий исходника

```
Returns number of post process inputs used, between PostProcessInput SceneTexture nodes and UserSceneTexture nodes.  If this exceeds
kPostProcessMaterialInputCountMax, compile should be failed (number is returned rather than bool for error reporting purposes).
```

<a id="sym-1373496"></a>

## FMaterialCompilationOutput::SetIsDBufferTextureUsed

Source/Runtime/Engine/Public/MaterialShared.h, строка 953 · function

```
void FMaterialCompilationOutput::SetIsDBufferTextureUsed(int32 TextureIndex)
```

AST · строки 953–953

```
953 Обновляет UsedDBufferTextures операцией |= с (1 << TextureIndex)
```

<a id="sym-1373497"></a>

## FMaterialCompilationOutput::SetIsDBufferTextureLookupUsed

Source/Runtime/Engine/Public/MaterialShared.h, строка 954 · function

```
void FMaterialCompilationOutput::SetIsDBufferTextureLookupUsed(bool bValue)
```

Выполняет присваивание bUsesDBufferTextureLookup из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 954–954

```
954 Записывает в bUsesDBufferTextureLookup значение bValue
```

<a id="sym-1373498"></a>

## FMaterialCompilationOutput::SetIsPathTracingBufferTextureUsed

Source/Runtime/Engine/Public/MaterialShared.h, строка 956 · function

```
void FMaterialCompilationOutput::SetIsPathTracingBufferTextureUsed(int32 TexId)
```

AST · строки 956–956

```
956 Обновляет UsedPathTracingBufferTextures операцией |= с (1 << TexId)
```

<a id="sym-1373499"></a>

## FMaterialCompilationOutput::RequiresSceneColorCopy

Source/Runtime/Engine/Public/MaterialShared.h, строка 959 · function

```
bool FMaterialCompilationOutput::RequiresSceneColorCopy() const
```

Возвращает результат IsSceneTextureUsed с аргументами PPI_SceneColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 959–959

```
959 Возвращает IsSceneTextureUsed(PPI_SceneColor)
```

<a id="sym-1373500"></a>

## FMaterialCompilationOutput::GetGBufferMask

Source/Runtime/Engine/Public/MaterialShared.h, строка 962 · function

```
uint32 FMaterialCompilationOutput::GetGBufferMask()
```

AST · строки 962–984

```
964 Возвращает (1u << PPI_DiffuseColor) | (1u << PPI_SpecularColor) | (1u << PPI_SubsurfaceColor) | (1u << PPI_BaseColor) | (1u << PPI_Specular) | (1u << PPI_Metallic) | (1u << PPI_WorldNormal) | (1u << PPI_WorldTangent) | (1u << PPI_Opacity) | (1u << PPI_Roughness) | (1u << PPI_Anisotropy) | (1u << PPI_MaterialAO) | (1u << PPI_DecalMask) | (1u << PPI_ShadingModelColor) | (1u << PPI_ShadingModelID) | (1u << PPI_StoredBaseColor) | (1u << PPI_StoredSpecular) | (1u << PPI_Velocity) | (1u << PPI_IsFirstPerson)
```

<a id="sym-1373501"></a>

## FMaterialCompilationOutput::NeedsGBuffer

Source/Runtime/Engine/Public/MaterialShared.h, строка 987 · function

```
bool FMaterialCompilationOutput::NeedsGBuffer() const
```

AST · строки 987–990

```
989 Возвращает UsedSceneTextures & GetGBufferMask()
```

<a id="sym-1373502"></a>

## FMaterialCompilationOutput::UsesSceneDepthLookup

Source/Runtime/Engine/Public/MaterialShared.h, строка 993 · function

```
bool FMaterialCompilationOutput::UsesSceneDepthLookup() const
```

Возвращает результат IsSceneTextureUsed с аргументами PPI_SceneDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–993

```
993 Возвращает IsSceneTextureUsed(PPI_SceneDepth)
```

<a id="sym-1373503"></a>

## FMaterialCompilationOutput::UsesVelocitySceneTexture

Source/Runtime/Engine/Public/MaterialShared.h, строка 996 · function

```
bool FMaterialCompilationOutput::UsesVelocitySceneTexture() const
```

Возвращает результат IsSceneTextureUsed с аргументами PPI_Velocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 996–996

```
996 Возвращает IsSceneTextureUsed(PPI_Velocity)
```

<a id="sym-1373504"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 998 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD(FUniformExpressionSet,UniformExpressionSet)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373505"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1001 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD(TMemoryImageArray<FScriptName>,UserSceneTextureInputs)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
User scene texture inputs to this material, these will use slots not taken up by the UsedSceneTextures bitfield below
```

<a id="sym-1373506"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1004 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD(uint32,UsedSceneTextures)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Bitfield of the ESceneTextures used
```

<a id="sym-1373507"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1007 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD(uint8,UsedPathTracingBufferTextures)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Bitfield of the EPathTracingBufferTextureId used
```

<a id="sym-1373508"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1010 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint16,EstimatedNumTextureSamplesVS)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Number of times SampleTexture is called, excludes custom nodes.
```

<a id="sym-1373509"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1011 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint16,EstimatedNumTextureSamplesPS)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373510"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1019 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint16,EstimatedNumVirtualTextureLookups)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Number of virtual texture lookups performed, excludes direct invocation in shaders (for example VT lightmaps)
```

<a id="sym-1373511"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1022 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,NumUsedUVScalars)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Number of used custom UV scalars.
```

<a id="sym-1373512"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1025 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,NumUsedCustomInterpolatorScalars)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Number of used custom vertex interpolation scalars.
```

<a id="sym-1373513"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1028 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD_EDITORONLY(uint8,NumVirtualTextureFeedbackRequests)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Number of feedback requests used for virtual texturing.
```

<a id="sym-1373514"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1031 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD(FSubstrateMaterialCompilationOutput,SubstrateMaterialCompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The Substrate material layout
```

<a id="sym-1373515"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1034 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD(uint8,UsedDBufferTextures)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Bitfield of used DBuffer textures .
```

<a id="sym-1373516"></a>

## FMaterialCompilationOutput::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1037 · prototype

```
FMaterialCompilationOutput::LAYOUT_FIELD(uint8,RuntimeVirtualTextureOutputAttributeMask)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Bitfield of runtime virtual texture output attributes.
```

<a id="sym-1373517"></a>

## FMaterialShaderParametersBase::FMaterialShaderParametersBase

Source/Runtime/Engine/Public/MaterialShared.h, строка 1257 · prototype

```
FMaterialShaderParametersBase::FMaterialShaderParametersBase(const FMaterial * InMaterial=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338258)

<a id="sym-1373518"></a>

## FMaterialShaderParametersBase::Save

Source/Runtime/Engine/Public/MaterialShared.h, строка 1262 · prototype

```
void FMaterialShaderParametersBase::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338265)

Комментарий исходника

```
Compact binary API with hidden friend operator<<
```

<a id="sym-1373519"></a>

## FMaterialShaderParametersBase::TryLoad

Source/Runtime/Engine/Public/MaterialShared.h, строка 1263 · prototype

```
bool FMaterialShaderParametersBase::TryLoad(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338266)

<a id="sym-1373520"></a>

## operator <<

Source/Runtime/Engine/Public/MaterialShared.h, строка 1264 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FMaterialShaderParametersBase & Value)
```

Границы Ctags · строки 1264–1268

```
1266 Вызывает Value.Save(Writer)
1267 Возвращает Writer
```

<a id="sym-1373521"></a>

## FMaterialShaderParameters::FMaterialShaderParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 1279 · prototype

```
FMaterialShaderParameters::FMaterialShaderParameters(const FMaterial * InMaterial=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338259)

<a id="sym-1373522"></a>

## FMaterialShaderParameters::InitializeShaderLayoutParamsFromMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 1282 · prototype

```
void FMaterialShaderParameters::InitializeShaderLayoutParamsFromMaterial(const FMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338260)

<a id="sym-1373523"></a>

## FMaterialShaderParameters::InitializeShaderLayoutParamsFromCompOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 1283 · prototype

```
void FMaterialShaderParameters::InitializeShaderLayoutParamsFromCompOutput(const FMaterial * InMaterial,const FMaterialCompilationOutput & InCompilationOutput)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338261)

<a id="sym-1373524"></a>

## FCompilationShaderParameters::FCompilationShaderParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 1289 · prototype

```
FCompilationShaderParameters::FCompilationShaderParameters(const FMaterial * InMaterial,const FMaterialCompilationOutput & InCompilationOutput)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338262)

<a id="sym-1373525"></a>

## FConservativeShaderParameters::FConservativeShaderParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 1295 · prototype

```
FConservativeShaderParameters::FConservativeShaderParameters()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338263)

<a id="sym-1373526"></a>

## FConservativeShaderParameters::FConservativeShaderParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 1296 · prototype

```
FConservativeShaderParameters::FConservativeShaderParameters(const FMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338264)

<a id="sym-1373527"></a>

## FConservativeShaderParameters::Record

Source/Runtime/Engine/Public/MaterialShared.h, строка 1299 · prototype

```
void FConservativeShaderParameters::Record(FMaterialKeyGeneratorContext & Context)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338268)

<a id="sym-1373528"></a>

## FMaterialShaderMapId::FMaterialShaderMapId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1403 · function

```
FMaterialShaderMapId::FMaterialShaderMapId()
```

AST · строки 1403–1412

```
1404 Инициализирует — : QualityLevel(EMaterialQualityLevel::High) , FeatureLevel(ERHIFeatureLevel::SM5) #if WITH_EDITOR , Usage(EMaterialShaderMapUsage::Default) , bIsCookedId(false) , bUsingNewHLSLGenerator(false) , SubstrateCompilationConfig()
1412 Пустое тело функции.
```

<a id="sym-1373529"></a>

## FMaterialShaderMapId::~FMaterialShaderMapId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1414 · prototype

```
FMaterialShaderMapId::~FMaterialShaderMapId()
```

Явное объявление · строки 1414–1414

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1373530"></a>

## FMaterialShaderMapId::SetShaderDependencies

Source/Runtime/Engine/Public/MaterialShared.h, строка 1417 · prototype

```
void FMaterialShaderMapId::SetShaderDependencies(const TArray<FShaderType * > & ShaderTypes,const TArray<const FShaderPipelineType * > & ShaderPipelineTypes,const TArray<FVertexFactoryType * > & VFTypes,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337714)

<a id="sym-1373531"></a>

## FMaterialShaderMapId::Serialize

Source/Runtime/Engine/Public/MaterialShared.h, строка 1420 · prototype

```
void FMaterialShaderMapId::Serialize(FArchive & Ar,bool bLoadingCooked)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337702)

<a id="sym-1373532"></a>

## FMaterialShaderMapId::IsCookedId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1422 · function

```
bool FMaterialShaderMapId::IsCookedId() const
```

AST · строки 1422–1429

```
1424 Ветка препроцессора — #if WITH_EDITOR
1425   Возвращает bIsCookedId
1426   Ветка препроцессора — #else
1427     Возвращает true
```

<a id="sym-1373533"></a>

## FMaterialShaderMapId::IsValid

Source/Runtime/Engine/Public/MaterialShared.h, строка 1431 · function

```
bool FMaterialShaderMapId::IsValid() const
```

AST · строки 1431–1438

```
1433 Ветка препроцессора — #if WITH_EDITOR
1434   Возвращает !IsCookedId() ? BaseMaterialId.IsValid() : (CookedShaderMapIdHash != 0u)
1435   Ветка препроцессора — #else
1436     Возвращает (CookedShaderMapIdHash != 0u)
```

<a id="sym-1373534"></a>

## GetTypeHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 1440 · function

```
uint32 GetTypeHash(const FMaterialShaderMapId & Ref)
```

AST · строки 1440–1448

```
1442 Ветка препроцессора — #if WITH_EDITOR
1443   Возвращает !Ref.IsCookedId() ? Ref.BaseMaterialId.A : (uint32)(Ref.CookedShaderMapIdHash)
1444   Ветка препроцессора — #else
1446     Возвращает (uint32)Ref.CookedShaderMapIdHash
```

<a id="sym-1373535"></a>

## FMaterialShaderMapId::GetSizeBytes

Source/Runtime/Engine/Public/MaterialShared.h, строка 1450 · function

```
SIZE_T FMaterialShaderMapId::GetSizeBytes() const
```

AST с фрагментами · строки 1450–1461

```
1452 Возвращает sizeof(*this)
1453 Ветка препроцессора — #if WITH_EDITOR
1454   Операция — + ReferencedFunctions.GetAllocatedSize() + ReferencedParameterCollections.GetAllocatedSize() + ShaderTypeDependencies.GetAllocatedSize() + ShaderPipelineTypeDependencies.GetAllocatedSize() + VertexFactoryTypeDependencies.GetAllocatedSize()
1460 Операция — ;
```

<a id="sym-1373536"></a>

## FMaterialShaderMapId::GetMaterialHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 1466 · function

```
void FMaterialShaderMapId::GetMaterialHash(FSHAHash & OutHash,bool bWithStaticParameters) const
```

AST · строки 1466–1470

```
1468 Объявляет — uint64 NewHash = GetMaterialHash(bWithStaticParameters);
1469 Записывает в OutHash значение FSHA1::HashBuffer(&NewHash, sizeof(NewHash))
```

<a id="sym-1373537"></a>

## FMaterialShaderMapId::GetMaterialHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 1472 · prototype

```
uint64 FMaterialShaderMapId::GetMaterialHash(bool bWithStaticParameters) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337703)

<a id="sym-1373538"></a>

## FMaterialShaderMapId::GetMaterialHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 1474 · function

```
uint64 FMaterialShaderMapId::GetMaterialHash() const
```

Возвращает результат GetMaterialHash с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1474–1477

```
1476 Возвращает GetMaterialHash(true)
```

<a id="sym-1373539"></a>

## FMaterialShaderMapId::Equals

Source/Runtime/Engine/Public/MaterialShared.h, строка 1480 · prototype

```
bool FMaterialShaderMapId::Equals(const FMaterialShaderMapId & ReferenceSet,bool bWithStaticParameters) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337704)

<a id="sym-1373540"></a>

## FMaterialShaderMapId::operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 1488 · function

```
bool FMaterialShaderMapId::operator ==(const FMaterialShaderMapId & ReferenceSet) const
```

Возвращает результат Equals с аргументами ReferenceSet, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1488–1491

```
1490 Возвращает Equals(ReferenceSet, true)
```

<a id="sym-1373541"></a>

## FMaterialShaderMapId::operator !=

Source/Runtime/Engine/Public/MaterialShared.h, строка 1493 · function

```
bool FMaterialShaderMapId::operator !=(const FMaterialShaderMapId & ReferenceSet) const
```

AST · строки 1493–1496

```
1495 Возвращает !Equals(ReferenceSet, true)
```

<a id="sym-1373542"></a>

## FMaterialShaderMapId::IsContentValid

Source/Runtime/Engine/Public/MaterialShared.h, строка 1499 · prototype

```
bool FMaterialShaderMapId::IsContentValid() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337705)

Комментарий исходника

```
Ensure content is valid - for example overrides are set deterministically for serialization and sorting
```

<a id="sym-1373543"></a>

## FMaterialShaderMapId::GetPermutationFlags

Source/Runtime/Engine/Public/MaterialShared.h, строка 1501 · function

```
EShaderPermutationFlags FMaterialShaderMapId::GetPermutationFlags() const
```

Возвращает результат GetShaderPermutationFlags с аргументами LayoutParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1501–1501

```
1501 Возвращает GetShaderPermutationFlags(LayoutParams)
```

<a id="sym-1373544"></a>

## FMaterialShaderMapId::UpdateFromParameterSet

Source/Runtime/Engine/Public/MaterialShared.h, строка 1505 · prototype

```
void FMaterialShaderMapId::UpdateFromParameterSet(const FStaticParameterSet & StaticParameters)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337706)

Комментарий исходника

```
Updates the Id's static parameter set data. Reset the override parameters for deterministic serialization *and* comparison
```

<a id="sym-1373545"></a>

## FMaterialShaderMapId::AppendKeyString

Source/Runtime/Engine/Public/MaterialShared.h, строка 1508 · prototype

```
void FMaterialShaderMapId::AppendKeyString(FString & KeyString,bool bIncludeSourceAndMaterialState=true,bool bIncludeKeyStringShaderDependencies=true) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337711)

Комментарий исходника

```
Appends string representations of this Id to a key string.
```

<a id="sym-1373546"></a>

## FMaterialShaderMapId::RecordAndEmit

Source/Runtime/Engine/Public/MaterialShared.h, строка 1510 · prototype

```
void FMaterialShaderMapId::RecordAndEmit(FMaterialKeyGeneratorContext & Context)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337712)

<a id="sym-1373547"></a>

## FMaterialShaderMapId::GetStaticSwitchParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 1512 · function

```
const TArray<FStaticSwitchParameter> & FMaterialShaderMapId::GetStaticSwitchParameters() const
```

Границы Ctags · строки 1512–1512

```
1512 Возвращает StaticSwitchParameters
```

<a id="sym-1373548"></a>

## FMaterialShaderMapId::GetStaticComponentMaskParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 1513 · function

```
const TArray<FStaticComponentMaskParameter> & FMaterialShaderMapId::GetStaticComponentMaskParameters() const
```

Границы Ctags · строки 1513–1513

```
1513 Возвращает StaticComponentMaskParameters
```

<a id="sym-1373549"></a>

## FMaterialShaderMapId::GetTerrainLayerWeightParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 1514 · function

```
const TArray<FStaticTerrainLayerWeightParameter> & FMaterialShaderMapId::GetTerrainLayerWeightParameters() const
```

Границы Ctags · строки 1514–1514

```
1514 Возвращает TerrainLayerWeightParameters
```

<a id="sym-1373550"></a>

## FMaterialShaderMapId::GetMaterialLayersId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1515 · function

```
const TOptional<FMaterialLayersFunctions::ID> & FMaterialShaderMapId::GetMaterialLayersId() const
```

Границы Ctags · строки 1515–1515

```
1515 Возвращает MaterialLayersId
```

<a id="sym-1373551"></a>

## FMaterialShaderMapId::ContainsShaderType

Source/Runtime/Engine/Public/MaterialShared.h, строка 1518 · prototype

```
bool FMaterialShaderMapId::ContainsShaderType(const FShaderType * ShaderType,int32 PermutationId) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338234)

Комментарий исходника

```
Returns true if the requested shader type is a dependency of this shader map Id.
```

<a id="sym-1373552"></a>

## FMaterialShaderMapId::ContainsShaderPipelineType

Source/Runtime/Engine/Public/MaterialShared.h, строка 1521 · prototype

```
bool FMaterialShaderMapId::ContainsShaderPipelineType(const FShaderPipelineType * ShaderPipelineType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338235)

Комментарий исходника

```
Returns true if the requested shader type is a dependency of this shader map Id.
```

<a id="sym-1373553"></a>

## FMaterialShaderMapId::ContainsVertexFactoryType

Source/Runtime/Engine/Public/MaterialShared.h, строка 1524 · prototype

```
bool FMaterialShaderMapId::ContainsVertexFactoryType(const FVertexFactoryType * VFType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338236)

Комментарий исходника

```
Returns true if the requested vertex factory type is a dependency of this shader map Id.
```

<a id="sym-1373554"></a>

## FMaterialShaderMapId::AppendStaticParameters

Source/Runtime/Engine/Public/MaterialShared.h, строка 1529 · prototype

```
void FMaterialShaderMapId::AppendStaticParameters(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337710)

<a id="sym-1373555"></a>

## FMeshMaterialShaderMap::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 1538 · prototype

```
FMeshMaterialShaderMap::DECLARE_TYPE_LAYOUT(FMeshMaterialShaderMap,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373556"></a>

## FMeshMaterialShaderMap::FMeshMaterialShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1540 · function

```
FMeshMaterialShaderMap::FMeshMaterialShaderMap(EShaderPlatform InPlatform,const FHashedName & InVertexFactoryTypeName)
```

AST · строки 1540–1543

```
1541 Инициализирует — : FShaderMapContent(InPlatform) , VertexFactoryTypeName(InVertexFactoryTypeName)
1543 Пустое тело функции.
```

<a id="sym-1373557"></a>

## FMeshMaterialShaderMap::GetVertexFactoryTypeName

Source/Runtime/Engine/Public/MaterialShared.h, строка 1546 · function

```
const FHashedName & FMeshMaterialShaderMap::GetVertexFactoryTypeName() const
```

Границы Ctags · строки 1546–1546

```
1546 Возвращает VertexFactoryTypeName
```

<a id="sym-1373558"></a>

## FMeshMaterialShaderMap::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1550 · prototype

```
FMeshMaterialShaderMap::LAYOUT_FIELD(FHashedName,VertexFactoryTypeName)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The vertex factory type these shaders are for.
```

<a id="sym-1373559"></a>

## FMaterialProcessedSource::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 1555 · prototype

```
FMaterialProcessedSource::DECLARE_TYPE_LAYOUT(FMaterialProcessedSource,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373560"></a>

## FMaterialProcessedSource::FMaterialProcessedSource

Source/Runtime/Engine/Public/MaterialShared.h, строка 1557 · function

```
FMaterialProcessedSource::FMaterialProcessedSource()
```

AST · строки 1557–1557

```
1557 Пустое тело функции.
```

<a id="sym-1373561"></a>

## FMaterialProcessedSource::FMaterialProcessedSource

Source/Runtime/Engine/Public/MaterialShared.h, строка 1558 · function

```
FMaterialProcessedSource::FMaterialProcessedSource(const FHashedName & InName,const TCHAR * InSource)
```

AST · строки 1558–1558

```
1558 Инициализирует — : Name(InName), Source(InSource)
1558 Пустое тело функции.
```

<a id="sym-1373562"></a>

## FMaterialProcessedSource::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1560 · prototype

```
FMaterialProcessedSource::LAYOUT_FIELD(FHashedName,Name)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373563"></a>

## FMaterialProcessedSource::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1561 · prototype

```
FMaterialProcessedSource::LAYOUT_FIELD(FMemoryImageString,Source)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373564"></a>

## FMaterialShaderMapContent::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/MaterialShared.h, строка 1567 · prototype

```
FMaterialShaderMapContent::DECLARE_TYPE_LAYOUT(FMaterialShaderMapContent,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1373565"></a>

## FMaterialShaderMapContent::FMaterialShaderMapContent

Source/Runtime/Engine/Public/MaterialShared.h, строка 1571 · function

```
FMaterialShaderMapContent::FMaterialShaderMapContent(EShaderPlatform InPlatform=EShaderPlatform::SP_NumPlatforms)
```

AST · строки 1571–1571

```
1571 Инициализирует — : FShaderMapContent(InPlatform)
1571 Пустое тело функции.
```

<a id="sym-1373566"></a>

## FMaterialShaderMapContent::~FMaterialShaderMapContent

Source/Runtime/Engine/Public/MaterialShared.h, строка 1572 · prototype

```
FMaterialShaderMapContent::~FMaterialShaderMapContent()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337773)

<a id="sym-1373567"></a>

## FMaterialShaderMapContent::GetNumShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 1574 · function

```
uint32 FMaterialShaderMapContent::GetNumShaders() const
```

AST · строки 1574–1582

```
1576 Объявляет — uint32 NumShaders = Super::GetNumShaders();
1577 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : OrderedMeshShaderMaps)
1579   Обновляет NumShaders операцией += с MeshShaderMap->GetNumShaders()
1581 Возвращает NumShaders
```

<a id="sym-1373568"></a>

## FMaterialShaderMapContent::GetNumShaderPipelines

Source/Runtime/Engine/Public/MaterialShared.h, строка 1584 · function

```
uint32 FMaterialShaderMapContent::GetNumShaderPipelines() const
```

AST · строки 1584–1592

```
1586 Объявляет — uint32 NumPipelines = Super::GetNumShaderPipelines();
1587 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : OrderedMeshShaderMaps)
1589   Обновляет NumPipelines операцией += с MeshShaderMap->GetNumShaderPipelines()
1591 Возвращает NumPipelines
```

<a id="sym-1373569"></a>

## FMaterialShaderMapContent::Finalize

Source/Runtime/Engine/Public/MaterialShared.h, строка 1594 · prototype

```
void FMaterialShaderMapContent::Finalize(const FShaderMapResourceCode * Code)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337732)

<a id="sym-1373570"></a>

## FMaterialShaderMapContent::FProjectMeshShaderMapToKey::operator ()

Source/Runtime/Engine/Public/MaterialShared.h, строка 1599 · function

```
const FHashedName & FMaterialShaderMapContent::FProjectMeshShaderMapToKey::operator ()(const FMeshMaterialShaderMap * InShaderMap)
```

Возвращает результат InShaderMap->GetVertexFactoryTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1599–1599

```
1599 Возвращает InShaderMap->GetVertexFactoryTypeName()
```

<a id="sym-1373571"></a>

## FMaterialShaderMapContent::GetMeshShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1602 · prototype

```
const FMeshMaterialShaderMap * FMaterialShaderMapContent::GetMeshShaderMap(const FHashedName & VertexFactoryTypeName) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337774)

<a id="sym-1373572"></a>

## FMaterialShaderMapContent::AcquireMeshShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1603 · prototype

```
FMeshMaterialShaderMap * FMaterialShaderMapContent::AcquireMeshShaderMap(const FHashedName & VertexFactoryTypeName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337775)

<a id="sym-1373573"></a>

## FMaterialShaderMapContent::AddMeshShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1605 · prototype

```
void FMaterialShaderMapContent::AddMeshShaderMap(const FHashedName & VertexFactoryTypeName,FMeshMaterialShaderMap * MeshShaderMap)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337776)

<a id="sym-1373574"></a>

## FMaterialShaderMapContent::RemoveMeshShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1606 · prototype

```
void FMaterialShaderMapContent::RemoveMeshShaderMap(const FHashedName & VertexFactoryTypeName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337777)

<a id="sym-1373575"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1609 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD(TMemoryImageArray<TMemoryImagePtr<FMeshMaterialShaderMap>>,OrderedMeshShaderMaps)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The material's mesh shader maps, indexed by VFType->GetId(), for fast lookup at runtime.
```

<a id="sym-1373576"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1612 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD(FMaterialCompilationOutput,MaterialCompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Uniform expressions generated from the material compile.
```

<a id="sym-1373577"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1614 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD(FShaderHash,ShaderContentHash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373578"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1616 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD(FScriptName,UserSceneTextureOutput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373579"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD

Source/Runtime/Engine/Public/MaterialShared.h, строка 1619 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD(FScriptName,ResolutionRelativeToInput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1373580"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1621 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD_EDITORONLY(TMemoryImageArray<FMaterialProcessedSource>,ShaderProcessedSource)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373581"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1622 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD_EDITORONLY(FMemoryImageString,FriendlyName)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373582"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1623 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD_EDITORONLY(FMemoryImageString,DebugDescription)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373583"></a>

## FMaterialShaderMapContent::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Engine/Public/MaterialShared.h, строка 1624 · prototype

```
FMaterialShaderMapContent::LAYOUT_FIELD_EDITORONLY(FMemoryImageString,MaterialPath)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1373584"></a>

## FMaterialShaderMap::FindId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1641 · prototype

```
TRefCountPtr<FMaterialShaderMap> FMaterialShaderMap::FindId(const FMaterialShaderMapId & ShaderMapId,EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337722)

Комментарий исходника

```
Finds the shader map for a material.
@param ShaderMapId - The static parameter set and other properties identifying the shader map
@param Platform - The platform to lookup for
@return NULL if no cached shader map was found.
```

<a id="sym-1373585"></a>

## FMaterialShaderMap::FindCompilingShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1644 · prototype

```
FMaterialShaderMap * FMaterialShaderMap::FindCompilingShaderMap(uint32 CompilingId)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337734)

<a id="sym-1373586"></a>

## FMaterialShaderMap::GetAllOutdatedTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 1647 · prototype

```
void FMaterialShaderMap::GetAllOutdatedTypes(TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337723)

Комментарий исходника

```
Gets outdated types from all loaded material shader maps
```

<a id="sym-1373587"></a>

## FMaterialShaderMap::LoadFromDerivedDataCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 1654 · prototype

```
void FMaterialShaderMap::LoadFromDerivedDataCache(const FMaterial * Material,const FMaterialShaderMapId & ShaderMapId,EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,TRefCountPtr<FMaterialShaderMap> & InOutShaderMap,FString & OutDDCKeyDesc)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337724)

Комментарий исходника

```
Attempts to load the shader map for the given material from the Derived Data Cache.
If InOutShaderMap is valid, attempts to load the individual missing shaders instead.
Returns (via OutDDCKeyDesc parameter) a helpful string to debug the DDC key and parameters
```

<a id="sym-1373588"></a>

## FMaterialShaderMap::FAsyncLoadContext::~FAsyncLoadContext

Source/Runtime/Engine/Public/MaterialShared.h, строка 1659 · prototype

```
FMaterialShaderMap::FAsyncLoadContext::~FAsyncLoadContext()
```

Явное объявление · строки 1659–1659

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1373589"></a>

## FMaterialShaderMap::FAsyncLoadContext::IsReady

Source/Runtime/Engine/Public/MaterialShared.h, строка 1660 · prototype

```
bool FMaterialShaderMap::FAsyncLoadContext::IsReady() const
```

Явное объявление · строки 1660–1660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373590"></a>

## FMaterialShaderMap::FAsyncLoadContext::Get

Source/Runtime/Engine/Public/MaterialShared.h, строка 1661 · prototype

```
TRefCountPtr<FMaterialShaderMap> FMaterialShaderMap::FAsyncLoadContext::Get()
```

Явное объявление · строки 1661–1661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373591"></a>

## FMaterialShaderMap::BeginLoadFromDerivedDataCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 1669 · prototype

```
TSharedRef<FAsyncLoadContext> FMaterialShaderMap::BeginLoadFromDerivedDataCache(const FMaterial * Material,const FMaterialShaderMapId & ShaderMapId,EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,TRefCountPtr<FMaterialShaderMap> & InOutShaderMap,FString & OutDDCKeyDesc)
```

Комментарий исходника

```
Begin an attempts to load the shader map for the given material from the Derived Data Cache.
If InOutShaderMap is valid, attempts to load the individual missing shaders instead.
Returns (via OutDDCKeyDesc parameter) a helpful string to debug the DDC key and parameters
```

<a id="sym-1373592"></a>

## FMaterialShaderMap::FMaterialShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1672 · prototype

```
FMaterialShaderMap::FMaterialShaderMap()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337767)

<a id="sym-1373593"></a>

## FMaterialShaderMap::~FMaterialShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1673 · prototype

```
FMaterialShaderMap::~FMaterialShaderMap()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337768)

<a id="sym-1373594"></a>

## FMaterialShaderMap::AcquireFinalizedClone

Source/Runtime/Engine/Public/MaterialShared.h, строка 1676 · prototype

```
FMaterialShaderMap * FMaterialShaderMap::AcquireFinalizedClone()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337769)

<a id="sym-1373595"></a>

## FMaterialShaderMap::GetFinalizedClone

Source/Runtime/Engine/Public/MaterialShared.h, строка 1677 · prototype

```
FMaterialShaderMap * FMaterialShaderMap::GetFinalizedClone() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337770)

<a id="sym-1373596"></a>

## FMaterialShaderMap::GetShader

Source/Runtime/Engine/Public/MaterialShared.h, строка 1681 · function

```
TShaderRef<FShader> FMaterialShaderMap::GetShader(FShaderType * ShaderType,int32 PermutationId=0) const
```

AST · строки 1681–1685

```
1683 Объявляет — FShader* Shader = GetContent()->GetShader(ShaderType, PermutationId);
1684 Возвращает Shader ? TShaderRef<FShader>(Shader, *this) : TShaderRef<FShader>()
```

<a id="sym-1373597"></a>

## FMaterialShaderMap::GetShader

Source/Runtime/Engine/Public/MaterialShared.h, строка 1686 · function

```
TShaderRef<ShaderType> FMaterialShaderMap::GetShader(int32 PermutationId=0) const
```

AST · строки 1686–1689

```
1688 Возвращает TShaderRef<ShaderType>::Cast(GetShader(&ShaderType::GetStaticType(), PermutationId))
```

<a id="sym-1373598"></a>

## FMaterialShaderMap::GetShader

Source/Runtime/Engine/Public/MaterialShared.h, строка 1690 · function

```
TShaderRef<ShaderType> FMaterialShaderMap::GetShader(const typename ShaderType::FPermutationDomain & PermutationVector) const
```

AST · строки 1690–1693

```
1692 Возвращает TShaderRef<ShaderType>::Cast(GetShader(&ShaderType::GetStaticType(), PermutationVector.ToDimensionValueId()))
```

<a id="sym-1373599"></a>

## FMaterialShaderMap::GetMaxNumInstructionsForShader

Source/Runtime/Engine/Public/MaterialShared.h, строка 1695 · function

```
uint32 FMaterialShaderMap::GetMaxNumInstructionsForShader(FShaderType * ShaderType) const
```

AST · строки 1695–1695

```
1695 Возвращает GetContent()->GetMaxNumInstructionsForShader(*this, ShaderType)
```

<a id="sym-1373600"></a>

## FMaterialShaderMap::SubmitCompileJobs

Source/Runtime/Engine/Public/MaterialShared.h, строка 1700 · prototype

```
int32 FMaterialShaderMap::SubmitCompileJobs(uint32 CompilingShaderMapId,const FMaterial * Material,const TRefCountPtr<FSharedShaderCompilerEnvironment> & MaterialEnvironment,EShaderCompileJobPriority Priority) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337740)

Комментарий исходника

```
Submits compile jobs for this shadermap, returns number of jobs submitted.
```

<a id="sym-1373601"></a>

## FMaterialShaderMap::Compile

Source/Runtime/Engine/Public/MaterialShared.h, строка 1711 · prototype

```
void FMaterialShaderMap::Compile(FMaterial * Material,const FMaterialShaderMapId & ShaderMapId,const TRefCountPtr<FSharedShaderCompilerEnvironment> & MaterialEnvironment,const FMaterialCompilationOutput & InMaterialCompilationOutput,EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337741)

Комментарий исходника

```
Compiles the shaders for a material and caches them in this shader map.
@param Material - The material to compile shaders for.
@param ShaderMapId - the set of static parameters to compile for
@param Platform - The platform to compile to
```

<a id="sym-1373602"></a>

## FMaterialShaderMap::ProcessCompilationResults

Source/Runtime/Engine/Public/MaterialShared.h, строка 1721 · prototype

```
void FMaterialShaderMap::ProcessCompilationResults(const TArray<TRefCountPtr<FShaderCommonCompileJob>> & ICompilationResults,int32 & InOutJobIndex,float & TimeBudget)
```

Комментарий исходника

```
Sorts the incoming compiled jobs into the appropriate mesh shader maps
```

<a id="sym-1373603"></a>

## FMaterialShaderMap::IsComplete

Source/Runtime/Engine/Public/MaterialShared.h, строка 1729 · prototype

```
bool FMaterialShaderMap::IsComplete(const FMaterial * Material,bool bSilent)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337754)

Комментарий исходника

```
Checks whether the material shader map is missing any shader types necessary for the given material.
@param Material - The material which is checked.
@return True if the shader map has all of the shader types necessary.
```

<a id="sym-1373604"></a>

## FMaterialShaderMap::CollectPSOPrecacheData

Source/Runtime/Engine/Public/MaterialShared.h, строка 1734 · prototype

```
FPSOPrecacheDataArray FMaterialShaderMap::CollectPSOPrecacheData(const FMaterialPSOPrecacheParams & PrecacheParams)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337755)

Комментарий исходника

```
Collect all possible PSO's which can be used with this material shader map for given parameters
```

<a id="sym-1373605"></a>

## FMaterialShaderMap::GetShaderSource

Source/Runtime/Engine/Public/MaterialShared.h, строка 1737 · prototype

```
const FMemoryImageString * FMaterialShaderMap::GetShaderSource(const FVertexFactoryType * VertexFactoryType,const FShaderType * ShaderType,int32 PermutationId) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337756)

<a id="sym-1373606"></a>

## FMaterialShaderMap::GetShaderList

Source/Runtime/Engine/Public/MaterialShared.h, строка 1741 · prototype

```
void FMaterialShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337758)

Комментарий исходника

```
Builds a list of the shaders in a shader map.
```

<a id="sym-1373607"></a>

## FMaterialShaderMap::GetShaderList

Source/Runtime/Engine/Public/MaterialShared.h, строка 1744 · prototype

```
void FMaterialShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337759)

Комментарий исходника

```
Builds a list of the shaders in a shader map. Key is FShaderType::TypeName
```

<a id="sym-1373608"></a>

## FMaterialShaderMap::DumpShaderList

Source/Runtime/Engine/Public/MaterialShared.h, строка 1747 · prototype

```
void FMaterialShaderMap::DumpShaderList(FShaderListReport & Out) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337757)

<a id="sym-1373609"></a>

## FMaterialShaderMap::GetShaderPipelineList

Source/Runtime/Engine/Public/MaterialShared.h, строка 1751 · prototype

```
void FMaterialShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337760)

Комментарий исходника

```
Builds a list of the shader pipelines in a shader map.
```

<a id="sym-1373610"></a>

## FMaterialShaderMap::GetShaderNum

Source/Runtime/Engine/Public/MaterialShared.h, строка 1755 · prototype

```
uint32 FMaterialShaderMap::GetShaderNum() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337761)

Комментарий исходника

```
Number of Shaders in Shadermap
```

<a id="sym-1373611"></a>

## FMaterialShaderMap::Register

Source/Runtime/Engine/Public/MaterialShared.h, строка 1758 · prototype

```
void FMaterialShaderMap::Register(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337762)

Комментарий исходника

```
Registers a material shader map in the global map so it can be used by materials.
```

<a id="sym-1373612"></a>

## FMaterialShaderMap::RegisterForODSC

Source/Runtime/Engine/Public/MaterialShared.h, строка 1763 · prototype

```
void FMaterialShaderMap::RegisterForODSC(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337764)

Комментарий исходника

```
Registers a material shader map in the global map so it can be used by materials.
Since the shader maps content can change this will overwrite entries in the global map.
```

<a id="sym-1373613"></a>

## FMaterialShaderMap::AddRef

Source/Runtime/Engine/Public/MaterialShared.h, строка 1766 · prototype

```
void FMaterialShaderMap::AddRef()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337765)

Комментарий исходника

```
Reference counting.
```

<a id="sym-1373614"></a>

## FMaterialShaderMap::Release

Source/Runtime/Engine/Public/MaterialShared.h, строка 1767 · prototype

```
void FMaterialShaderMap::Release()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337766)

<a id="sym-1373615"></a>

## FMaterialShaderMap::Serialize

Source/Runtime/Engine/Public/MaterialShared.h, строка 1770 · prototype

```
bool FMaterialShaderMap::Serialize(FShaderSerializeContext & Ctx)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337771)

Комментарий исходника

```
Serializes the shader map.
```

<a id="sym-1373616"></a>

## FMaterialShaderMap::SaveToDerivedDataCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 1774 · prototype

```
void FMaterialShaderMap::SaveToDerivedDataCache(const FConservativeShaderParameters & ShaderParameters)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337729)

Комментарий исходника

```
Saves this shader map to the derived data cache.
```

<a id="sym-1373617"></a>

## FMaterialShaderMap::SaveForRemoteRecompile

Source/Runtime/Engine/Public/MaterialShared.h, строка 1778 · prototype

```
void FMaterialShaderMap::SaveForRemoteRecompile(FArchive & Ar,const TMap<FString,TArray<TRefCountPtr<FMaterialShaderMap>>> & CompiledShaderMaps)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337730)

Комментарий исходника

```
Serializes a shader map to an archive (used with recompiling shaders for a remote console)
```

<a id="sym-1373618"></a>

## FMaterialShaderMap::LoadForRemoteRecompile

Source/Runtime/Engine/Public/MaterialShared.h, строка 1779 · prototype

```
void FMaterialShaderMap::LoadForRemoteRecompile(FArchive & Ar,EShaderPlatform ShaderPlatform,TArray<UMaterialInterface * > & OutLoadedMaterials)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337731)

<a id="sym-1373619"></a>

## FMaterialShaderMap::GetMaxTextureSamplers

Source/Runtime/Engine/Public/MaterialShared.h, строка 1783 · prototype

```
uint32 FMaterialShaderMap::GetMaxTextureSamplers() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337772)

Комментарий исходника

```
Returns the maximum number of texture samplers used by any shader in this shader map.
```

<a id="sym-1373620"></a>

## FMaterialShaderMap::GetOutdatedTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 1785 · prototype

```
void FMaterialShaderMap::GetOutdatedTypes(TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337783)

<a id="sym-1373621"></a>

## FMaterialShaderMap::SaveShaderStableKeys

Source/Runtime/Engine/Public/MaterialShared.h, строка 1786 · prototype

```
void FMaterialShaderMap::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform,const struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337784)

<a id="sym-1373622"></a>

## FMaterialShaderMap::GetMeshShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1790 · function

```
const FMeshMaterialShaderMap * FMaterialShaderMap::GetMeshShaderMap(const FVertexFactoryType * VertexFactoryType) const
```

AST · строки 1790–1790

```
1790 Возвращает GetContent()->GetMeshShaderMap(VertexFactoryType->GetHashedName())
```

<a id="sym-1373623"></a>

## FMaterialShaderMap::GetMeshShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1791 · function

```
const FMeshMaterialShaderMap * FMaterialShaderMap::GetMeshShaderMap(const FHashedName & VertexFactoryTypeName) const
```

AST · строки 1791–1791

```
1791 Возвращает GetContent()->GetMeshShaderMap(VertexFactoryTypeName)
```

<a id="sym-1373624"></a>

## FMaterialShaderMap::AcquireMeshShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1792 · function

```
FMeshMaterialShaderMap * FMaterialShaderMap::AcquireMeshShaderMap(const FVertexFactoryType * VertexFactoryType)
```

AST · строки 1792–1792

```
1792 Возвращает GetMutableContent()->AcquireMeshShaderMap(VertexFactoryType->GetHashedName())
```

<a id="sym-1373625"></a>

## FMaterialShaderMap::AcquireMeshShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 1793 · function

```
FMeshMaterialShaderMap * FMaterialShaderMap::AcquireMeshShaderMap(const FHashedName & VertexFactoryTypeName)
```

AST · строки 1793–1793

```
1793 Возвращает GetMutableContent()->AcquireMeshShaderMap(VertexFactoryTypeName)
```

<a id="sym-1373626"></a>

## FMaterialShaderMap::GetShaderMapId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1794 · function

```
const FMaterialShaderMapId & FMaterialShaderMap::GetShaderMapId() const
```

Границы Ctags · строки 1794–1794

```
1794 Возвращает ShaderMapId
```

<a id="sym-1373627"></a>

## FMaterialShaderMap::GetShaderContentHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 1795 · function

```
const FShaderHash & FMaterialShaderMap::GetShaderContentHash() const
```

Границы Ctags · строки 1795–1795

```
1795 Возвращает GetContent()->ShaderContentHash
```

<a id="sym-1373628"></a>

## FMaterialShaderMap::AcquireCompilingId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1798 · prototype

```
uint32 FMaterialShaderMap::AcquireCompilingId(const TRefCountPtr<FSharedShaderCompilerEnvironment> & InMaterialEnvironment)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337735)

<a id="sym-1373629"></a>

## FMaterialShaderMap::ReleaseCompilingId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1799 · prototype

```
void FMaterialShaderMap::ReleaseCompilingId()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337736)

<a id="sym-1373630"></a>

## FMaterialShaderMap::GetCompilingId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1800 · function

```
uint32 FMaterialShaderMap::GetCompilingId() const
```

AST · строки 1800–1800

```
1800 Возвращает CompilingId
```

<a id="sym-1373631"></a>

## FMaterialShaderMap::GetPendingCompilerEnvironment

Source/Runtime/Engine/Public/MaterialShared.h, строка 1801 · function

```
const TRefCountPtr<FSharedShaderCompilerEnvironment> & FMaterialShaderMap::GetPendingCompilerEnvironment() const
```

Границы Ctags · строки 1801–1801

```
1801 Возвращает PendingCompilerEnvironment
```

<a id="sym-1373632"></a>

## FMaterialShaderMap::IsCompilationFinalized

Source/Runtime/Engine/Public/MaterialShared.h, строка 1804 · function

```
bool FMaterialShaderMap::IsCompilationFinalized() const
```

AST · строки 1804–1804

```
1804 Возвращает bCompilationFinalized
```

<a id="sym-1373633"></a>

## FMaterialShaderMap::CompiledSuccessfully

Source/Runtime/Engine/Public/MaterialShared.h, строка 1805 · function

```
bool FMaterialShaderMap::CompiledSuccessfully() const
```

AST · строки 1805–1805

```
1805 Возвращает bCompiledSuccessfully
```

<a id="sym-1373634"></a>

## FMaterialShaderMap::SetCompiledSuccessfully

Source/Runtime/Engine/Public/MaterialShared.h, строка 1807 · function

```
void FMaterialShaderMap::SetCompiledSuccessfully(bool bSuccess)
```

Выполняет присваивание bCompiledSuccessfully из bSuccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1807–1807

```
1807 Записывает в bCompiledSuccessfully значение bSuccess
```

<a id="sym-1373635"></a>

## FMaterialShaderMap::AddCompilingDependency

Source/Runtime/Engine/Public/MaterialShared.h, строка 1808 · prototype

```
void FMaterialShaderMap::AddCompilingDependency(FMaterial * Material)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337737)

<a id="sym-1373636"></a>

## FMaterialShaderMap::RemoveCompilingDependency

Source/Runtime/Engine/Public/MaterialShared.h, строка 1809 · prototype

```
void FMaterialShaderMap::RemoveCompilingDependency(FMaterial * Material)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337738)

<a id="sym-1373637"></a>

## FMaterialShaderMap::IsFromODSC

Source/Runtime/Engine/Public/MaterialShared.h, строка 1813 · function

```
bool FMaterialShaderMap::IsFromODSC() const
```

AST · строки 1813–1813

```
1813 Возвращает bIsFromODSC
```

<a id="sym-1373638"></a>

## FMaterialShaderMap::SetIsFromODSC

Source/Runtime/Engine/Public/MaterialShared.h, строка 1814 · function

```
void FMaterialShaderMap::SetIsFromODSC(bool bInIsFromODSC)
```

Выполняет присваивание bIsFromODSC из bInIsFromODSC. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1814–1814

```
1814 Записывает в bIsFromODSC значение bInIsFromODSC
```

<a id="sym-1373639"></a>

## FMaterialShaderMap::GetFriendlyName

Source/Runtime/Engine/Public/MaterialShared.h, строка 1818 · function

```
const TCHAR * FMaterialShaderMap::GetFriendlyName() const
```

AST · строки 1818–1818

```
1818 Возвращает *GetContent()->FriendlyName
```

<a id="sym-1373640"></a>

## FMaterialShaderMap::GetDebugDescription

Source/Runtime/Engine/Public/MaterialShared.h, строка 1819 · function

```
const TCHAR * FMaterialShaderMap::GetDebugDescription() const
```

AST · строки 1819–1819

```
1819 Возвращает *GetContent()->DebugDescription
```

<a id="sym-1373641"></a>

## FMaterialShaderMap::GetMaterialPath

Source/Runtime/Engine/Public/MaterialShared.h, строка 1820 · function

```
const TCHAR * FMaterialShaderMap::GetMaterialPath() const
```

AST · строки 1820–1820

```
1820 Возвращает *GetContent()->MaterialPath
```

<a id="sym-1373642"></a>

## FMaterialShaderMap::GetFriendlyName

Source/Runtime/Engine/Public/MaterialShared.h, строка 1822 · function

```
const TCHAR * FMaterialShaderMap::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1822–1822

```
1822 Возвращает TEXT("")
```

<a id="sym-1373643"></a>

## FMaterialShaderMap::GetDebugDescription

Source/Runtime/Engine/Public/MaterialShared.h, строка 1823 · function

```
const TCHAR * FMaterialShaderMap::GetDebugDescription() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1823–1823

```
1823 Возвращает TEXT("")
```

<a id="sym-1373644"></a>

## FMaterialShaderMap::GetMaterialPath

Source/Runtime/Engine/Public/MaterialShared.h, строка 1824 · function

```
const TCHAR * FMaterialShaderMap::GetMaterialPath() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1824–1824

```
1824 Возвращает TEXT("")
```

<a id="sym-1373645"></a>

## FMaterialShaderMap::GetCompilationOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 1826 · function

```
const FMaterialCompilationOutput & FMaterialShaderMap::GetCompilationOutput() const
```

Границы Ctags · строки 1826–1826

```
1826 Возвращает GetContent()->MaterialCompilationOutput
```

<a id="sym-1373646"></a>

## FMaterialShaderMap::RequiresSceneColorCopy

Source/Runtime/Engine/Public/MaterialShared.h, строка 1827 · function

```
bool FMaterialShaderMap::RequiresSceneColorCopy() const
```

AST · строки 1827–1827

```
1827 Возвращает GetContent()->MaterialCompilationOutput.RequiresSceneColorCopy()
```

<a id="sym-1373647"></a>

## FMaterialShaderMap::NeedsSceneTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 1828 · function

```
bool FMaterialShaderMap::NeedsSceneTextures() const
```

AST · строки 1828–1828

```
1828 Возвращает GetContent()->MaterialCompilationOutput.bNeedsSceneTextures
```

<a id="sym-1373648"></a>

## FMaterialShaderMap::UsesGlobalDistanceField

Source/Runtime/Engine/Public/MaterialShared.h, строка 1829 · function

```
bool FMaterialShaderMap::UsesGlobalDistanceField() const
```

AST · строки 1829–1829

```
1829 Возвращает GetContent()->MaterialCompilationOutput.bUsesGlobalDistanceField
```

<a id="sym-1373649"></a>

## FMaterialShaderMap::UsesWorldPositionOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 1830 · function

```
bool FMaterialShaderMap::UsesWorldPositionOffset() const
```

AST · строки 1830–1830

```
1830 Возвращает GetContent()->MaterialCompilationOutput.bUsesWorldPositionOffset
```

<a id="sym-1373650"></a>

## FMaterialShaderMap::UsesTemporalResponsiveness

Source/Runtime/Engine/Public/MaterialShared.h, строка 1831 · function

```
bool FMaterialShaderMap::UsesTemporalResponsiveness() const
```

AST · строки 1831–1831

```
1831 Возвращает GetContent()->MaterialCompilationOutput.bUsesTemporalResponsiveness
```

<a id="sym-1373651"></a>

## FMaterialShaderMap::UsesMotionVectorWorldOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 1832 · function

```
bool FMaterialShaderMap::UsesMotionVectorWorldOffset() const
```

AST · строки 1832–1832

```
1832 Возвращает GetContent()->MaterialCompilationOutput.bUsesMotionVectorWorldOffset
```

<a id="sym-1373652"></a>

## FMaterialShaderMap::UsesDisplacement

Source/Runtime/Engine/Public/MaterialShared.h, строка 1833 · function

```
bool FMaterialShaderMap::UsesDisplacement() const
```

AST · строки 1833–1833

```
1833 Возвращает GetContent()->MaterialCompilationOutput.bUsesDisplacement
```

<a id="sym-1373653"></a>

## FMaterialShaderMap::NeedsGBuffer

Source/Runtime/Engine/Public/MaterialShared.h, строка 1834 · function

```
bool FMaterialShaderMap::NeedsGBuffer() const
```

AST · строки 1834–1834

```
1834 Возвращает GetContent()->MaterialCompilationOutput.NeedsGBuffer()
```

<a id="sym-1373654"></a>

## FMaterialShaderMap::UsesEyeAdaptation

Source/Runtime/Engine/Public/MaterialShared.h, строка 1835 · function

```
bool FMaterialShaderMap::UsesEyeAdaptation() const
```

AST · строки 1835–1835

```
1835 Возвращает GetContent()->MaterialCompilationOutput.bUsesEyeAdaptation
```

<a id="sym-1373655"></a>

## FMaterialShaderMap::ModifiesMeshPosition

Source/Runtime/Engine/Public/MaterialShared.h, строка 1836 · function

```
bool FMaterialShaderMap::ModifiesMeshPosition() const
```

AST · строки 1836–1836

```
1836 Возвращает GetContent()->MaterialCompilationOutput.bModifiesMeshPosition
```

<a id="sym-1373656"></a>

## FMaterialShaderMap::UsesPixelDepthOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 1837 · function

```
bool FMaterialShaderMap::UsesPixelDepthOffset() const
```

AST · строки 1837–1837

```
1837 Возвращает GetContent()->MaterialCompilationOutput.bUsesPixelDepthOffset
```

<a id="sym-1373657"></a>

## FMaterialShaderMap::UsesSceneDepthLookup

Source/Runtime/Engine/Public/MaterialShared.h, строка 1838 · function

```
bool FMaterialShaderMap::UsesSceneDepthLookup() const
```

AST · строки 1838–1838

```
1838 Возвращает GetContent()->MaterialCompilationOutput.UsesSceneDepthLookup()
```

<a id="sym-1373658"></a>

## FMaterialShaderMap::UsesVelocitySceneTexture

Source/Runtime/Engine/Public/MaterialShared.h, строка 1839 · function

```
bool FMaterialShaderMap::UsesVelocitySceneTexture() const
```

AST · строки 1839–1839

```
1839 Возвращает GetContent()->MaterialCompilationOutput.UsesVelocitySceneTexture()
```

<a id="sym-1373659"></a>

## FMaterialShaderMap::UsesDistanceCullFade

Source/Runtime/Engine/Public/MaterialShared.h, строка 1840 · function

```
bool FMaterialShaderMap::UsesDistanceCullFade() const
```

AST · строки 1840–1840

```
1840 Возвращает GetContent()->MaterialCompilationOutput.bUsesDistanceCullFade
```

<a id="sym-1373660"></a>

## FMaterialShaderMap::UsesAnisotropy

Source/Runtime/Engine/Public/MaterialShared.h, строка 1841 · function

```
bool FMaterialShaderMap::UsesAnisotropy() const
```

AST · строки 1841–1841

```
1841 Возвращает GetContent()->MaterialCompilationOutput.bUsesAnisotropy
```

<a id="sym-1373661"></a>

## FMaterialShaderMap::UsesVertexInterpolator

Source/Runtime/Engine/Public/MaterialShared.h, строка 1842 · function

```
bool FMaterialShaderMap::UsesVertexInterpolator() const
```

AST · строки 1842–1842

```
1842 Возвращает GetContent()->MaterialCompilationOutput.bUsesVertexInterpolator
```

<a id="sym-1373662"></a>

## FMaterialShaderMap::IsLightFunctionAtlasCompatible

Source/Runtime/Engine/Public/MaterialShared.h, строка 1843 · function

```
bool FMaterialShaderMap::IsLightFunctionAtlasCompatible() const
```

AST · строки 1843–1843

```
1843 Возвращает GetContent()->MaterialCompilationOutput.bIsLightFunctionAtlasCompatible
```

<a id="sym-1373663"></a>

## FMaterialShaderMap::GetSubstrateMaterialCompilationOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 1845 · function

```
const FSubstrateMaterialCompilationOutput & FMaterialShaderMap::GetSubstrateMaterialCompilationOutput() const
```

Границы Ctags · строки 1845–1845

```
1845 Возвращает GetContent()->MaterialCompilationOutput.SubstrateMaterialCompilationOutput
```

<a id="sym-1373664"></a>

## FMaterialShaderMap::GetSubstrateMaterialType

Source/Runtime/Engine/Public/MaterialShared.h, строка 1846 · function

```
uint8 FMaterialShaderMap::GetSubstrateMaterialType() const
```

AST · строки 1846–1846

```
1846 Возвращает GetSubstrateMaterialCompilationOutput().SubstrateMaterialType
```

<a id="sym-1373665"></a>

## FMaterialShaderMap::GetSubstrateClosureCount

Source/Runtime/Engine/Public/MaterialShared.h, строка 1847 · function

```
uint8 FMaterialShaderMap::GetSubstrateClosureCount() const
```

AST · строки 1847–1847

```
1847 Возвращает GetSubstrateMaterialCompilationOutput().SubstrateClosureCount
```

<a id="sym-1373666"></a>

## FMaterialShaderMap::GetSubstrateUintPerPixel

Source/Runtime/Engine/Public/MaterialShared.h, строка 1848 · function

```
uint8 FMaterialShaderMap::GetSubstrateUintPerPixel() const
```

AST · строки 1848–1848

```
1848 Возвращает GetSubstrateMaterialCompilationOutput().SubstrateUintPerPixel
```

<a id="sym-1373667"></a>

## FMaterialShaderMap::GetSubstrateMaterialBsdfFeatures

Source/Runtime/Engine/Public/MaterialShared.h, строка 1849 · function

```
ESubstrateBsdfFeature FMaterialShaderMap::GetSubstrateMaterialBsdfFeatures() const
```

AST · строки 1849–1849

```
1849 Возвращает ESubstrateBsdfFeature(GetSubstrateMaterialCompilationOutput().SubstrateMaterialBsdfFeatures)
```

<a id="sym-1373668"></a>

## FMaterialShaderMap::GetSubstrateTileType

Source/Runtime/Engine/Public/MaterialShared.h, строка 1850 · function

```
ESubstrateTileType FMaterialShaderMap::GetSubstrateTileType() const
```

AST · строки 1850–1850

```
1850 Возвращает GetSubstrateTileTypeFromMaterialType(GetSubstrateMaterialCompilationOutput().SubstrateMaterialType)
```

<a id="sym-1373669"></a>

## FMaterialShaderMap::GetNumUsedUVScalars

Source/Runtime/Engine/Public/MaterialShared.h, строка 1853 · function

```
uint32 FMaterialShaderMap::GetNumUsedUVScalars() const
```

AST · строки 1853–1853

```
1853 Возвращает GetContent()->MaterialCompilationOutput.NumUsedUVScalars
```

<a id="sym-1373670"></a>

## FMaterialShaderMap::GetNumUsedCustomInterpolatorScalars

Source/Runtime/Engine/Public/MaterialShared.h, строка 1854 · function

```
uint32 FMaterialShaderMap::GetNumUsedCustomInterpolatorScalars() const
```

AST · строки 1854–1854

```
1854 Возвращает GetContent()->MaterialCompilationOutput.NumUsedCustomInterpolatorScalars
```

<a id="sym-1373671"></a>

## FMaterialShaderMap::GetEstimatedNumTextureSamples

Source/Runtime/Engine/Public/MaterialShared.h, строка 1855 · function

```
void FMaterialShaderMap::GetEstimatedNumTextureSamples(uint32 & VSSamples,uint32 & PSSamples) const
```

AST · строки 1855–1855

```
1855 Записывает в VSSamples значение GetContent()->MaterialCompilationOutput.EstimatedNumTextureSamplesVS
1855 Записывает в PSSamples значение GetContent()->MaterialCompilationOutput.EstimatedNumTextureSamplesPS
```

<a id="sym-1373672"></a>

## FMaterialShaderMap::GetEstimatedNumVirtualTextureLookups

Source/Runtime/Engine/Public/MaterialShared.h, строка 1856 · function

```
uint32 FMaterialShaderMap::GetEstimatedNumVirtualTextureLookups() const
```

AST · строки 1856–1856

```
1856 Возвращает GetContent()->MaterialCompilationOutput.EstimatedNumVirtualTextureLookups
```

<a id="sym-1373673"></a>

## FMaterialShaderMap::GetEstimatedLWCFuncUsages

Source/Runtime/Engine/Public/MaterialShared.h, строка 1858 · function

```
void FMaterialShaderMap::GetEstimatedLWCFuncUsages(FLWCUsagesArray & UsagesVS,FLWCUsagesArray & UsagesPS,FLWCUsagesArray & UsagesCS) const
```

AST · строки 1858–1863

```
1860 Вызывает CopyAssignItems(UsagesVS.GetData(), GetContent()->MaterialCompilationOutput.EstimatedLWCFuncUsagesVS, (int)ELWCFunctionKind::Max)
1861 Вызывает CopyAssignItems(UsagesPS.GetData(), GetContent()->MaterialCompilationOutput.EstimatedLWCFuncUsagesPS, (int)ELWCFunctionKind::Max)
1862 Вызывает CopyAssignItems(UsagesCS.GetData(), GetContent()->MaterialCompilationOutput.EstimatedLWCFuncUsagesCS, (int)ELWCFunctionKind::Max)
```

<a id="sym-1373674"></a>

## FMaterialShaderMap::GetEstimatedLWCFuncUsageComplexity

Source/Runtime/Engine/Public/MaterialShared.h, строка 1864 · prototype

```
void FMaterialShaderMap::GetEstimatedLWCFuncUsageComplexity(uint32 & LWCComplexityVS,uint32 & LWCComplexityPS,uint32 & LWCComplexityCS) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337778)

<a id="sym-1373675"></a>

## FMaterialShaderMap::GetNumPreshaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 1865 · function

```
uint32 FMaterialShaderMap::GetNumPreshaders() const
```

AST · строки 1865–1865

```
1865 Возвращает GetContent()->MaterialCompilationOutput.UniformExpressionSet.UniformPreshaders.Num()
```

<a id="sym-1373676"></a>

## FMaterialShaderMap::GetNumVirtualTextureStacks

Source/Runtime/Engine/Public/MaterialShared.h, строка 1867 · function

```
uint32 FMaterialShaderMap::GetNumVirtualTextureStacks() const
```

AST · строки 1867–1867

```
1867 Возвращает GetContent()->MaterialCompilationOutput.UniformExpressionSet.VTStacks.Num()
```

<a id="sym-1373677"></a>

## FMaterialShaderMap::GetRuntimeVirtualTextureOutputAttributeMask

Source/Runtime/Engine/Public/MaterialShared.h, строка 1868 · function

```
uint8 FMaterialShaderMap::GetRuntimeVirtualTextureOutputAttributeMask() const
```

AST · строки 1868–1868

```
1868 Возвращает GetContent()->MaterialCompilationOutput.RuntimeVirtualTextureOutputAttributeMask
```

<a id="sym-1373678"></a>

## FMaterialShaderMap::UsesSceneTexture

Source/Runtime/Engine/Public/MaterialShared.h, строка 1869 · function

```
bool FMaterialShaderMap::UsesSceneTexture(uint32 TexId) const
```

AST · строки 1869–1869

```
1869 Возвращает (GetContent()->MaterialCompilationOutput.UsedSceneTextures & (1ull << TexId)) != 0
```

<a id="sym-1373679"></a>

## FMaterialShaderMap::GetUserSceneTextureInputs

Source/Runtime/Engine/Public/MaterialShared.h, строка 1870 · function

```
TConstArrayView<FScriptName> FMaterialShaderMap::GetUserSceneTextureInputs() const
```

AST · строки 1870–1870

```
1870 Возвращает GetContent()->MaterialCompilationOutput.UserSceneTextureInputs
```

<a id="sym-1373680"></a>

## FMaterialShaderMap::GetUserSceneTextureOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 1871 · function

```
FScriptName FMaterialShaderMap::GetUserSceneTextureOutput() const
```

AST · строки 1871–1871

```
1871 Возвращает GetContent()->UserSceneTextureOutput
```

<a id="sym-1373681"></a>

## FMaterialShaderMap::GetUserTextureDivisor

Source/Runtime/Engine/Public/MaterialShared.h, строка 1872 · function

```
FIntPoint FMaterialShaderMap::GetUserTextureDivisor() const
```

AST · строки 1872–1872

```
1872 Возвращает FIntPoint(GetContent()->UserTextureDivisorX, GetContent()->UserTextureDivisorY)
```

<a id="sym-1373682"></a>

## FMaterialShaderMap::GetResolutionRelativeToInput

Source/Runtime/Engine/Public/MaterialShared.h, строка 1873 · function

```
FScriptName FMaterialShaderMap::GetResolutionRelativeToInput() const
```

AST · строки 1873–1873

```
1873 Возвращает GetContent()->ResolutionRelativeToInput
```

<a id="sym-1373683"></a>

## FMaterialShaderMap::UsesPathTracingBufferTexture

Source/Runtime/Engine/Public/MaterialShared.h, строка 1875 · function

```
bool FMaterialShaderMap::UsesPathTracingBufferTexture(uint32 TexId) const
```

AST · строки 1875–1875

```
1875 Возвращает (GetContent()->MaterialCompilationOutput.UsedPathTracingBufferTextures & (1ull << TexId)) != 0
```

<a id="sym-1373684"></a>

## FMaterialShaderMap::IsValidForRendering

Source/Runtime/Engine/Public/MaterialShared.h, строка 1877 · function

```
bool FMaterialShaderMap::IsValidForRendering(bool bFailOnInvalid=false) const
```

AST · строки 1877–1890

```
1879 Ветка препроцессора — #if 0
1882   Объявляет — const bool bValid = bCompiledSuccessfully && GetFrozenContentSize() > 0u;
1885 Объявляет — const bool bValid = GetFrozenContentSize() > 0u;
1887 Вызывает checkf(bValid || !bFailOnInvalid, TEXT("FMaterialShaderMap %s invalid for rendering: bCompilationFinalized: %i, bCompiledSuccessfully: %i, bDeletedThroughDeferredCleanup: %i, FrozenContentSize: %d"), GetFriendlyName(), bCompilationFinalized, bCompiledSuccessfully, bDeletedThroughDeferredCleanup ? 1 : 0, GetFrozenContentSize())
1889 Возвращает bValid
```

<a id="sym-1373685"></a>

## FMaterialShaderMap::GetUniformExpressionSet

Source/Runtime/Engine/Public/MaterialShared.h, строка 1892 · function

```
const FUniformExpressionSet & FMaterialShaderMap::GetUniformExpressionSet() const
```

Границы Ctags · строки 1892–1892

```
1892 Возвращает GetContent()->MaterialCompilationOutput.UniformExpressionSet
```

<a id="sym-1373686"></a>

## FMaterialShaderMap::GetUniformBufferLayout

Source/Runtime/Engine/Public/MaterialShared.h, строка 1893 · function

```
const FRHIUniformBufferLayout * FMaterialShaderMap::GetUniformBufferLayout() const
```

AST · строки 1893–1893

```
1893 Возвращает UniformBufferLayout
```

<a id="sym-1373687"></a>

## FMaterialShaderMap::GetUniformBufferLayoutVS

Source/Runtime/Engine/Public/MaterialShared.h, строка 1894 · function

```
const FRHIUniformBufferLayout * FMaterialShaderMap::GetUniformBufferLayoutVS() const
```

AST · строки 1894–1894

```
1894 Возвращает UniformBufferLayoutVS
```

<a id="sym-1373688"></a>

## FMaterialShaderMap::GetNumRefs

Source/Runtime/Engine/Public/MaterialShared.h, строка 1896 · function

```
int32 FMaterialShaderMap::GetNumRefs() const
```

AST · строки 1896–1896

```
1896 Возвращает NumRefs
```

<a id="sym-1373689"></a>

## FMaterialShaderMap::GetRefCount

Source/Runtime/Engine/Public/MaterialShared.h, строка 1897 · function

```
int32 FMaterialShaderMap::GetRefCount() const
```

AST · строки 1897–1897

```
1897 Возвращает NumRefs
```

<a id="sym-1373690"></a>

## FMaterialShaderMap::CountNumShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 1899 · function

```
void FMaterialShaderMap::CountNumShaders(int32 & NumShaders,int32 & NumPipelines) const
```

AST · строки 1899–1912

```
1901 Записывает в NumShaders значение GetContent()->GetNumShaders()
1902 Записывает в NumPipelines значение GetContent()->GetNumShaderPipelines()
1904 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : GetContent()->OrderedMeshShaderMaps)
1906   Если (MeshShaderMap)
1908     Обновляет NumShaders операцией += с MeshShaderMap->GetNumShaders()
1909     Обновляет NumPipelines операцией += с MeshShaderMap->GetNumShaderPipelines()
```

<a id="sym-1373691"></a>

## FMaterialShaderMap::DumpDebugInfo

Source/Runtime/Engine/Public/MaterialShared.h, строка 1913 · prototype

```
void FMaterialShaderMap::DumpDebugInfo(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337780)

<a id="sym-1373692"></a>

## FMaterialShaderMap::InitializeForODSC

Source/Runtime/Engine/Public/MaterialShared.h, строка 1916 · prototype

```
void FMaterialShaderMap::InitializeForODSC(EShaderPlatform TargetShaderPlatform,const FMaterialCompilationOutput & NewCompilationOutput)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337781)

<a id="sym-1373693"></a>

## FMaterialShaderMap::AppendCompileStateDebugInfo

Source/Runtime/Engine/Public/MaterialShared.h, строка 1918 · prototype

```
void FMaterialShaderMap::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337745)

<a id="sym-1373694"></a>

## FMaterialShaderMap::AddCompilingMaterialExternalDependency

Source/Runtime/Engine/Public/MaterialShared.h, строка 1923 · function

```
void FMaterialShaderMap::AddCompilingMaterialExternalDependency()
```

AST · строки 1923–1923

```
1923 Вызывает check(IsInGameThread())
1923 Операция — ++CompilingMaterialNumExternalDependencies
```

<a id="sym-1373695"></a>

## FMaterialShaderMap::RemoveCompilingMaterialExternalDependency

Source/Runtime/Engine/Public/MaterialShared.h, строка 1924 · function

```
void FMaterialShaderMap::RemoveCompilingMaterialExternalDependency()
```

AST · строки 1924–1924

```
1924 Вызывает check(IsInGameThread())
1924 Операция — --CompilingMaterialNumExternalDependencies
1924 Вызывает CheckReleaseCompilingId()
```

<a id="sym-1373696"></a>

## FMaterialShaderMap::CheckReleaseCompilingId

Source/Runtime/Engine/Public/MaterialShared.h, строка 1925 · prototype

```
void FMaterialShaderMap::CheckReleaseCompilingId()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337739)

<a id="sym-1373697"></a>

## FMaterialShaderMap::PostFinalizeContent

Source/Runtime/Engine/Public/MaterialShared.h, строка 1928 · prototype

```
void FMaterialShaderMap::PostFinalizeContent()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337782)

<a id="sym-1373698"></a>

## FMaterialShaderMap::ProcessCompilationResultsForSingleJob

Source/Runtime/Engine/Public/MaterialShared.h, строка 1998 · prototype

```
FShader * FMaterialShaderMap::ProcessCompilationResultsForSingleJob(class FShaderCompileJob * SingleJob,const FShaderPipelineType * ShaderPipeline,uint64 MaterialShaderMapHash)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337743)

<a id="sym-1373699"></a>

## FMaterialShaderMap::ShaderMapResourceExplicitRelease

Source/Runtime/Engine/Public/MaterialShared.h, строка 2009 · prototype

```
void FMaterialShaderMap::ShaderMapResourceExplicitRelease(const FShaderMapResource * ShaderMapResource)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337785)

Комментарий исходника

```
Iterate over global MaterialShaderMap cache and remove MaterialShaderMap which reference FShaderMapResource argument
```

<a id="sym-1373700"></a>

## FMaterialExpressionKey::FMaterialExpressionKey

Source/Runtime/Engine/Public/MaterialShared.h, строка 2064 · function

```
FMaterialExpressionKey::FMaterialExpressionKey(UMaterialExpression * InExpression,int32 InOutputIndex)
```

AST · строки 2064–2069

```
2064 Инициализирует — : Expression(InExpression), OutputIndex(InOutputIndex), MaterialAttributeID(FGuid(0,0,0,0)), bCompilingPreviousFrameKey(false)
2069 Пустое тело функции.
```

<a id="sym-1373701"></a>

## FMaterialExpressionKey::FMaterialExpressionKey

Source/Runtime/Engine/Public/MaterialShared.h, строка 2071 · function

```
FMaterialExpressionKey::FMaterialExpressionKey(UMaterialExpression * InExpression,int32 InOutputIndex,const FGuid & InMaterialAttributeID,bool bInCompilingPreviousFrameKey)
```

AST · строки 2071–2076

```
2071 Инициализирует — : Expression(InExpression), OutputIndex(InOutputIndex), MaterialAttributeID(InMaterialAttributeID), bCompilingPreviousFrameKey(bInCompilingPreviousFrameKey)
2076 Пустое тело функции.
```

<a id="sym-1373702"></a>

## operator ==

Source/Runtime/Engine/Public/MaterialShared.h, строка 2079 · function

```
bool operator ==(const FMaterialExpressionKey & X,const FMaterialExpressionKey & Y)
```

AST · строки 2079–2082

```
2081 Возвращает X.Expression == Y.Expression && X.OutputIndex == Y.OutputIndex && X.MaterialAttributeID == Y.MaterialAttributeID && X.bCompilingPreviousFrameKey == Y.bCompilingPreviousFrameKey
```

<a id="sym-1373703"></a>

## GetTypeHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 2084 · function

```
uint32 GetTypeHash(const FMaterialExpressionKey & ExpressionKey)
```

Возвращает результат PointerHash с аргументами ExpressionKey.Expression. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2084–2087

```
2086 Возвращает PointerHash(ExpressionKey.Expression)
```

<a id="sym-1373704"></a>

## FMaterialFunctionCompileState::FMaterialFunctionCompileState

Source/Runtime/Engine/Public/MaterialShared.h, строка 2094 · function

```
FMaterialFunctionCompileState::FMaterialFunctionCompileState(UMaterialExpressionMaterialFunctionCall * InFunctionCall)
```

AST · строки 2094–2096

```
2095 Инициализирует — : FunctionCall(InFunctionCall)
2096 Пустое тело функции.
```

<a id="sym-1373705"></a>

## FMaterialFunctionCompileState::~FMaterialFunctionCompileState

Source/Runtime/Engine/Public/MaterialShared.h, строка 2098 · function

```
FMaterialFunctionCompileState::~FMaterialFunctionCompileState()
```

Передаёт управление ClearSharedFunctionStates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2098–2101

```
2100 Вызывает ClearSharedFunctionStates()
```

<a id="sym-1373706"></a>

## FMaterialFunctionCompileState::FindOrAddSharedFunctionState

Source/Runtime/Engine/Public/MaterialShared.h, строка 2103 · function

```
FMaterialFunctionCompileState * FMaterialFunctionCompileState::FindOrAddSharedFunctionState(FMaterialExpressionKey & ExpressionKey,class UMaterialExpressionMaterialFunctionCall * SharedFunctionCall)
```

AST · строки 2103–2110

```
2105 Если (FMaterialFunctionCompileState** ExistingState = SharedFunctionStates.Find(ExpressionKey))
2107   Возвращает *ExistingState
2109 Возвращает SharedFunctionStates.Add(ExpressionKey, new FMaterialFunctionCompileState(SharedFunctionCall))
```

<a id="sym-1373707"></a>

## FMaterialFunctionCompileState::ClearSharedFunctionStates

Source/Runtime/Engine/Public/MaterialShared.h, строка 2112 · function

```
void FMaterialFunctionCompileState::ClearSharedFunctionStates()
```

AST · строки 2112–2121

```
2114 Цикл — for (auto SavedStateIt = SharedFunctionStates.CreateIterator(); SavedStateIt; ++SavedStateIt)
2116   Объявляет — FMaterialFunctionCompileState* SavedState = SavedStateIt.Value();
2117   Вызывает SavedState->ClearSharedFunctionStates()
2118   Операция — delete SavedState
2120 Вызывает SharedFunctionStates.Empty()
```

<a id="sym-1373708"></a>

## FMaterialFunctionCompileState::Reset

Source/Runtime/Engine/Public/MaterialShared.h, строка 2123 · function

```
void FMaterialFunctionCompileState::Reset()
```

AST · строки 2123–2128

```
2125 Вызывает ExpressionStack.Empty()
2126 Вызывает ExpressionCodeMap.Empty()
2127 Вызывает ClearSharedFunctionStates()
```

<a id="sym-1373709"></a>

## IsAllowedExpressionType

Source/Runtime/Engine/Public/MaterialShared.h, строка 2147 · prototype

```
bool IsAllowedExpressionType(const UClass * Class,const bool bMaterialFunction)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334529)

Комментарий исходника

```
Returns whether the given expression class is allowed.
```

<a id="sym-1373710"></a>

## ConvertToMultilineToolTip

Source/Runtime/Engine/Public/MaterialShared.h, строка 2150 · prototype

```
void ConvertToMultilineToolTip(const FString & InToolTip,const int32 TargetLineLength,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334530)

Комментарий исходника

```
Parses a string into multiple lines, for use with tooltips.
```

<a id="sym-1373711"></a>

## GetMaterialValueTypeDescriptions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2154 · prototype

```
void GetMaterialValueTypeDescriptions(const uint32 MaterialValueType,TArray<FText> & OutDescriptions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334531)

Комментарий исходника

```
Given a combination of EMaterialValueType flags, get text descriptions of all types
```

<a id="sym-1373712"></a>

## GetMaterialValueTypeDescriptions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2155 · prototype

```
void GetMaterialValueTypeDescriptions(const EMaterialValueType MaterialValueType,TArray<FText> & OutDescriptions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334532)

<a id="sym-1373713"></a>

## CanConnectMaterialValueTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2159 · prototype

```
bool CanConnectMaterialValueTypes(const uint32 InputType,const uint32 OutputType)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334533)

Комментарий исходника

```
Check whether a combination of EMaterialValueType flags can be connected
```

<a id="sym-1373714"></a>

## CanConnectMaterialValueTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2160 · prototype

```
bool CanConnectMaterialValueTypes(const EMaterialValueType InputType,const EMaterialValueType OutputType)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334534)

<a id="sym-1373715"></a>

## FMaterial::AddRef

Source/Runtime/Engine/Public/MaterialShared.h, строка 2173 · prototype

```
uint32 FMaterial::AddRef() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338115)

<a id="sym-1373716"></a>

## FMaterial::Release

Source/Runtime/Engine/Public/MaterialShared.h, строка 2174 · prototype

```
uint32 FMaterial::Release() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338116)

<a id="sym-1373717"></a>

## FMaterial::GetRefCount

Source/Runtime/Engine/Public/MaterialShared.h, строка 2175 · function

```
uint32 FMaterial::GetRefCount() const
```

AST · строки 2175–2175

```
2175 Возвращает uint32(NumDebugRefs.GetValue())
```

<a id="sym-1373718"></a>

## FMaterial::SetShaderMapsOnMaterialResources

Source/Runtime/Engine/Public/MaterialShared.h, строка 2185 · prototype

```
void FMaterial::SetShaderMapsOnMaterialResources(const TMap<TRefCountPtr<FMaterial>,TRefCountPtr<FMaterialShaderMap>> & MaterialsToUpdate)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338247)

Комментарий исходника

```
Sets shader maps on the specified materials without blocking.
```

<a id="sym-1373719"></a>

## FMaterial::DeferredDelete

Source/Runtime/Engine/Public/MaterialShared.h, строка 2187 · prototype

```
void FMaterial::DeferredDelete(FMaterial * Material)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338119)

<a id="sym-1373720"></a>

## FMaterial::DeleteMaterialsOnRenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2189 · prototype

```
void FMaterial::DeleteMaterialsOnRenderThread(TArray<TRefCountPtr<FMaterial>> & MaterialsRenderThread)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338121)

<a id="sym-1373721"></a>

## FMaterial::DeferredDeleteArray

Source/Runtime/Engine/Public/MaterialShared.h, строка 2192 · function

```
void FMaterial::DeferredDeleteArray(TArray<TRefCountPtr<TMaterial>> & Materials)
```

AST · строки 2192–2207

```
2194 Если (Materials.Num() > 0)
2196   Объявляет — TArray<TRefCountPtr<FMaterial>> MaterialsRenderThread;
2197   Перебор — for (TRefCountPtr<TMaterial>& Material : Materials)
2199     Объявляет — FMaterial* MaterialToDestroy = Material.GetReference();
2200     Вызывает MaterialToDestroy->PrepareDestroy_GameThread()
2201     Вызывает MaterialsRenderThread.Emplace(MoveTemp(Material))
2204   Вызывает Materials.Empty()
2205   Вызывает DeleteMaterialsOnRenderThread(MaterialsRenderThread)
```

<a id="sym-1373722"></a>

## FMaterial::DeferredDeleteArray

Source/Runtime/Engine/Public/MaterialShared.h, строка 2210 · function

```
void FMaterial::DeferredDeleteArray(TArray<TMaterial * > & Materials)
```

AST · строки 2210–2224

```
2212 Если (Materials.Num() > 0)
2214   Объявляет — TArray<TRefCountPtr<FMaterial>> MaterialsRenderThread;
2215   Перебор — for (FMaterial* Material : Materials)
2217     Вызывает Material->PrepareDestroy_GameThread()
2218     Вызывает MaterialsRenderThread.Emplace(Material)
2221   Вызывает Materials.Empty()
2222   Вызывает DeleteMaterialsOnRenderThread(MaterialsRenderThread)
```

<a id="sym-1373723"></a>

## FMaterial::FMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 2229 · function

```
FMaterial::FMaterial()
```

AST · строки 2229–2243

```
2229 Инициализирует — : RenderingThreadShaderMap(NULL), QualityLevel(EMaterialQualityLevel::Num), FeatureLevel(ERHIFeatureLevel::Num), #if WITH_EDITOR ShaderPlatform(EShaderPlatform::SP_NumPlatforms), #endif bContainsInlineShaders(false), bLoadedCookedShaderMapId(false), bAllowPixelDepthOffset(true)
2240 Ветка препроцессора — #if UE_CHECK_FMATERIAL_LIFETIME
2241   Записывает в bOwnerBeginDestroyed значение false
```

<a id="sym-1373724"></a>

## FMaterial::~FMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 2248 · prototype

```
FMaterial::~FMaterial()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338123)

Комментарий исходника

```
Destructor
```

<a id="sym-1373725"></a>

## FMaterial::PrepareDestroy_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2254 · prototype

```
bool FMaterial::PrepareDestroy_GameThread()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338117)

Комментарий исходника

```
Prepares to destroy the material, must be called from game thread
Returns 'true' if PrepareDestroy_RenderThread() is required
```

<a id="sym-1373726"></a>

## FMaterial::PrepareDestroy_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2259 · prototype

```
void FMaterial::PrepareDestroy_RenderThread()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338118)

Комментарий исходника

```
Prepares to destroy the material, must be called from render thread, only if PrepareDestroy_GameThread() returned true
```

<a id="sym-1373727"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2266 · prototype

```
bool FMaterial::CacheShaders(EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338125)

Комментарий исходника

```
Caches the material shaders for this material on the given platform.
This is used by material resources of UMaterials.
```

<a id="sym-1373728"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2267 · prototype

```
bool FMaterial::CacheShaders(EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338126)

<a id="sym-1373729"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2274 · prototype

```
bool FMaterial::CacheShaders(const FMaterialShaderMapId & ShaderMapId,EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1339.md#sym-1338128) · [вариант 2](symbols-1339.md#sym-1338142)

Комментарий исходника

```
Caches the material shaders for the given static parameter set and platform.
This is used by material resources of UMaterialInstances.
```

<a id="sym-1373730"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2275 · prototype

```
bool FMaterial::CacheShaders(const FMaterialShaderMapId & ShaderMapId,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338143)

<a id="sym-1373731"></a>

## FMaterial::BeginCacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2284 · prototype

```
void FMaterial::BeginCacheShaders(EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr,TUniqueFunction<void (bool bSuccess)> && CompletionCallback=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338138)

Комментарий исходника

```
Begins caching the material shaders for the given static parameter set and platform.
This is used by material resources of UMaterials.
```

<a id="sym-1373732"></a>

## FMaterial::BeginCacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2285 · prototype

```
void FMaterial::BeginCacheShaders(EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr,TUniqueFunction<void (bool bSuccess)> && CompletionCallback=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338139)

<a id="sym-1373733"></a>

## FMaterial::BeginCacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2292 · prototype

```
void FMaterial::BeginCacheShaders(const FMaterialShaderMapId & ShaderMapId,EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr,TUniqueFunction<void (bool bSuccess)> && CompletionCallback=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338127)

Комментарий исходника

```
Begins caching the material shaders for the given static parameter set and platform.
This is used by material resources of UMaterialInstances.
```

<a id="sym-1373734"></a>

## FMaterial::BeginCacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2293 · prototype

```
void FMaterial::BeginCacheShaders(const FMaterialShaderMapId & ShaderMapId,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr,TUniqueFunction<void (bool bSuccess)> && CompletionCallback=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338129)

<a id="sym-1373735"></a>

## FMaterial::IsCachingShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2298 · prototype

```
bool FMaterial::IsCachingShaders() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338140)

Комментарий исходника

```
Returns whether or not a material caching is still pending.
```

<a id="sym-1373736"></a>

## FMaterial::FinishCacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2303 · prototype

```
bool FMaterial::FinishCacheShaders() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338141)

Комментарий исходника

```
Finishes any pending material caching.
```

<a id="sym-1373737"></a>

## FMaterial::CacheGivenTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2313 · prototype

```
void FMaterial::CacheGivenTypes(EShaderPlatform ShaderPlatform,const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > & PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338144)

Комментарий исходника

```
Submits local compile jobs for the exact given shader types and vertex factory type combination.
@note CacheShaders() should be called first to prepare the resource for compilation.
@note The arrays of shader types, pipeline types and vertex factory types must match.
@note Entries in the PipelineTypes and ShaderTypes arrays can contain null entries.
@note These compile jobs are submitted async and it is up to client code to block on results if needed.
```

<a id="sym-1373738"></a>

## FMaterial::CacheGivenTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2314 · prototype

```
void FMaterial::CacheGivenTypes(const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > & PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338145)

<a id="sym-1373739"></a>

## FMaterial::AppendCompileStateDebugInfo

Source/Runtime/Engine/Public/MaterialShared.h, строка 2316 · prototype

```
void FMaterial::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338112)

<a id="sym-1373740"></a>

## FMaterial::CollectPSOs

Source/Runtime/Engine/Public/MaterialShared.h, строка 2323 · prototype

```
FGraphEventArray FMaterial::CollectPSOs(ERHIFeatureLevel::Type InFeatureLevel,const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const FPSOPrecacheParams & PreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338134)

Комментарий исходника

```
Collect all possible PSO's  which can be used with this material for given parameters - PSOs will be async precached
```

<a id="sym-1373741"></a>

## FMaterial::CollectPSOs

Source/Runtime/Engine/Public/MaterialShared.h, строка 2324 · prototype

```
FGraphEventArray FMaterial::CollectPSOs(const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const FPSOPrecacheParams & PreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338135)

<a id="sym-1373742"></a>

## FMaterial::GetMaterialPSOPrecacheRequestIDs

Source/Runtime/Engine/Public/MaterialShared.h, строка 2329 · prototype

```
TArray<FMaterialPSOPrecacheRequestID> FMaterial::GetMaterialPSOPrecacheRequestIDs() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338136)

Комментарий исходника

```
Collect all PSO request information already done for this material
```

<a id="sym-1373743"></a>

## FMaterial::ClearPrecachedPSORequestIDs

Source/Runtime/Engine/Public/MaterialShared.h, строка 2334 · prototype

```
void FMaterial::ClearPrecachedPSORequestIDs()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338137)

Комментарий исходника

```
Clear all cached PSO data because manager has been reset
```

<a id="sym-1373744"></a>

## FMaterial::ShouldCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 2346 · prototype

```
bool FMaterial::ShouldCache(EShaderPlatform Platform,const FShaderType * ShaderType,const FVertexFactoryType * VertexFactoryType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338151)

Комментарий исходника

```
Should the shader for this material with the given platform, shader type and vertex 
factory type combination be compiled

@param ShaderType	Which shader is being compiled
@param VertexFactory	Which vertex factory is being compiled (can be NULL)

@return true if the shader should be compiled
```

<a id="sym-1373745"></a>

## FMaterial::ShouldCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 2347 · prototype

```
bool FMaterial::ShouldCache(const FShaderType * ShaderType,const FVertexFactoryType * VertexFactoryType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338152)

<a id="sym-1373746"></a>

## FMaterial::ShouldCachePipeline

Source/Runtime/Engine/Public/MaterialShared.h, строка 2350 · prototype

```
bool FMaterial::ShouldCachePipeline(EShaderPlatform Platform,const FShaderPipelineType * PipelineType,const FVertexFactoryType * VertexFactoryType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338153)

<a id="sym-1373747"></a>

## FMaterial::ShouldCachePipeline

Source/Runtime/Engine/Public/MaterialShared.h, строка 2351 · prototype

```
bool FMaterial::ShouldCachePipeline(const FShaderPipelineType * PipelineType,const FVertexFactoryType * VertexFactoryType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338154)

<a id="sym-1373748"></a>

## FMaterial::LegacySerialize

Source/Runtime/Engine/Public/MaterialShared.h, строка 2354 · prototype

```
void FMaterial::LegacySerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337937)

Комментарий исходника

```
Serializes the material.
```

<a id="sym-1373749"></a>

## FMaterial::SerializeInlineShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2357 · prototype

```
void FMaterial::SerializeInlineShaderMap(FArchive & Ar,const FName & SerializingAsset=NAME_None)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337938)

Комментарий исходника

```
Serializes the shader map inline in this material, including any shader dependencies.
```

<a id="sym-1373750"></a>

## FMaterial::RegisterInlineShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2360 · prototype

```
void FMaterial::RegisterInlineShaderMap(bool bLoadingCooked)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337939)

Комментарий исходника

```
Serializes the shader map inline in this material, including any shader dependencies.
```

<a id="sym-1373751"></a>

## FMaterial::ReleaseShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2363 · prototype

```
void FMaterial::ReleaseShaderMap()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337951)

Комментарий исходника

```
Releases this material's shader map.  Must only be called on materials not exposed to the rendering thread!
```

<a id="sym-1373752"></a>

## FMaterial::DiscardShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2366 · prototype

```
void FMaterial::DiscardShaderMap()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337953)

Комментарий исходника

```
Discards loaded shader maps if the application can't render
```

<a id="sym-1373753"></a>

## FMaterial::GetShaderMapId

Source/Runtime/Engine/Public/MaterialShared.h, строка 2381 · function

```
void FMaterial::GetShaderMapId(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,FMaterialShaderMapId & OutId) const
```

Передаёт управление BuildShaderMapId с аргументами OutId, TargetPlatform. Сам вызов записан как отдельная инструкция.

AST · строки 2381–2385

```
2384 Вызывает BuildShaderMapId(OutId, TargetPlatform)
```

<a id="sym-1373754"></a>

## FMaterial::BuildShaderMapId

Source/Runtime/Engine/Public/MaterialShared.h, строка 2389 · function

```
void FMaterial::BuildShaderMapId(FMaterialShaderMapId & OutId,EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,EMaterialKeyInclude IncludeFlags=EMaterialKeyInclude::All) const
```

Передаёт управление BuildShaderMapId с аргументами OutId, TargetPlatform, IncludeFlags. Сам вызов записан как отдельная инструкция.

AST · строки 2389–2393

```
2392 Вызывает BuildShaderMapId(OutId, TargetPlatform, IncludeFlags)
```

<a id="sym-1373755"></a>

## FMaterial::BuildShaderMapId

Source/Runtime/Engine/Public/MaterialShared.h, строка 2395 · function

```
void FMaterial::BuildShaderMapId(FMaterialShaderMapId & OutId,const ITargetPlatform * TargetPlatform,EMaterialKeyInclude IncludeFlags=EMaterialKeyInclude::All) const
```

AST · строки 2395–2401

```
2398 Вызывает BuildShaderMapIdOverride({ .OutId = &OutId, .Platform = GetShaderPlatform(), .TargetPlatform = TargetPlatform, .IncludeFlags = IncludeFlags, .BaseMaterialPath = GetBaseMaterialPathName()} )
```

<a id="sym-1373756"></a>

## FMaterial::BuildShaderMapIdOverride

Source/Runtime/Engine/Public/MaterialShared.h, строка 2407 · prototype

```
void FMaterial::BuildShaderMapIdOverride(const FBuildShaderMapIdArgs & Args) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337860)

Комментарий исходника

```
The function that should be override by subclasses that want to modify either the DDC key or the
IncrementalCook key.
```

<a id="sym-1373757"></a>

## FMaterial::GetStaticParameterSet

Source/Runtime/Engine/Public/MaterialShared.h, строка 2413 · prototype

```
void FMaterial::GetStaticParameterSet(EShaderPlatform Platform,FStaticParameterSet & OutSet) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337861)

<a id="sym-1373758"></a>

## FMaterial::GetStaticParameterSet

Source/Runtime/Engine/Public/MaterialShared.h, строка 2414 · prototype

```
void FMaterial::GetStaticParameterSet(FStaticParameterSet & OutSet) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337862)

<a id="sym-1373759"></a>

## FMaterial::GetMaterialDomain

Source/Runtime/Engine/Public/MaterialShared.h, строка 2416 · prototype

```
EMaterialDomain FMaterial::GetMaterialDomain() const
```

Явное объявление · строки 2416–2416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373760"></a>

## FMaterial::IsTwoSided

Source/Runtime/Engine/Public/MaterialShared.h, строка 2417 · prototype

```
bool FMaterial::IsTwoSided() const
```

Явное объявление · строки 2417–2417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373761"></a>

## FMaterial::IsThinSurface

Source/Runtime/Engine/Public/MaterialShared.h, строка 2418 · prototype

```
bool FMaterial::IsThinSurface() const
```

Явное объявление · строки 2418–2418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373762"></a>

## FMaterial::IsDitheredLODTransition

Source/Runtime/Engine/Public/MaterialShared.h, строка 2419 · prototype

```
bool FMaterial::IsDitheredLODTransition() const
```

Явное объявление · строки 2419–2419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373763"></a>

## FMaterial::IsTranslucencyWritingCustomDepth

Source/Runtime/Engine/Public/MaterialShared.h, строка 2420 · function

```
bool FMaterial::IsTranslucencyWritingCustomDepth() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2420–2420

```
2420 Возвращает false
```

<a id="sym-1373764"></a>

## FMaterial::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Public/MaterialShared.h, строка 2421 · function

```
bool FMaterial::IsTranslucencyWritingVelocity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2421–2421

```
2421 Возвращает false
```

<a id="sym-1373765"></a>

## FMaterial::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Public/MaterialShared.h, строка 2422 · function

```
bool FMaterial::IsTranslucencyVelocityFromDepth() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2422–2422

```
2422 Возвращает false
```

<a id="sym-1373766"></a>

## FMaterial::IsTranslucencyWritingFrontLayerTransparency

Source/Runtime/Engine/Public/MaterialShared.h, строка 2423 · function

```
bool FMaterial::IsTranslucencyWritingFrontLayerTransparency() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2423–2423

```
2423 Возвращает false
```

<a id="sym-1373767"></a>

## FMaterial::IsTangentSpaceNormal

Source/Runtime/Engine/Public/MaterialShared.h, строка 2424 · function

```
bool FMaterial::IsTangentSpaceNormal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2424–2424

```
2424 Возвращает false
```

<a id="sym-1373768"></a>

## FMaterial::ShouldGenerateSphericalParticleNormals

Source/Runtime/Engine/Public/MaterialShared.h, строка 2425 · function

```
bool FMaterial::ShouldGenerateSphericalParticleNormals() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2425–2425

```
2425 Возвращает false
```

<a id="sym-1373769"></a>

## FMaterial::ShouldDisableDepthTest

Source/Runtime/Engine/Public/MaterialShared.h, строка 2426 · function

```
bool FMaterial::ShouldDisableDepthTest() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2426–2426

```
2426 Возвращает false
```

<a id="sym-1373770"></a>

## FMaterial::ShouldWriteOnlyAlpha

Source/Runtime/Engine/Public/MaterialShared.h, строка 2427 · function

```
bool FMaterial::ShouldWriteOnlyAlpha() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2427–2427

```
2427 Возвращает false
```

<a id="sym-1373771"></a>

## FMaterial::ShouldEnableResponsiveAA

Source/Runtime/Engine/Public/MaterialShared.h, строка 2428 · function

```
bool FMaterial::ShouldEnableResponsiveAA() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2428–2428

```
2428 Возвращает false
```

<a id="sym-1373772"></a>

## FMaterial::ShouldDoSSR

Source/Runtime/Engine/Public/MaterialShared.h, строка 2429 · function

```
bool FMaterial::ShouldDoSSR() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2429–2429

```
2429 Возвращает false
```

<a id="sym-1373773"></a>

## FMaterial::ShouldDoContactShadows

Source/Runtime/Engine/Public/MaterialShared.h, строка 2430 · function

```
bool FMaterial::ShouldDoContactShadows() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2430–2430

```
2430 Возвращает false
```

<a id="sym-1373774"></a>

## FMaterial::HasPixelAnimation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2431 · function

```
bool FMaterial::HasPixelAnimation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2431–2431

```
2431 Возвращает false
```

<a id="sym-1373775"></a>

## FMaterial::UsesTemporalResponsiveness

Source/Runtime/Engine/Public/MaterialShared.h, строка 2432 · function

```
bool FMaterial::UsesTemporalResponsiveness() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2432–2432

```
2432 Возвращает false
```

<a id="sym-1373776"></a>

## FMaterial::UsesMotionVectorWorldOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 2433 · function

```
bool FMaterial::UsesMotionVectorWorldOffset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2433–2433

```
2433 Возвращает false
```

<a id="sym-1373777"></a>

## FMaterial::IsLightFunction

Source/Runtime/Engine/Public/MaterialShared.h, строка 2434 · prototype

```
bool FMaterial::IsLightFunction() const
```

Явное объявление · строки 2434–2434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373778"></a>

## FMaterial::IsUsedWithEditorCompositing

Source/Runtime/Engine/Public/MaterialShared.h, строка 2435 · function

```
bool FMaterial::IsUsedWithEditorCompositing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2435–2435

```
2435 Возвращает false
```

<a id="sym-1373779"></a>

## FMaterial::IsDeferredDecal

Source/Runtime/Engine/Public/MaterialShared.h, строка 2436 · prototype

```
bool FMaterial::IsDeferredDecal() const
```

Явное объявление · строки 2436–2436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373780"></a>

## FMaterial::IsUIMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 2437 · prototype

```
bool FMaterial::IsUIMaterial() const
```

Явное объявление · строки 2437–2437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373781"></a>

## FMaterial::IsVolumetricPrimitive

Source/Runtime/Engine/Public/MaterialShared.h, строка 2438 · prototype

```
bool FMaterial::IsVolumetricPrimitive() const
```

Явное объявление · строки 2438–2438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373782"></a>

## FMaterial::IsWireframe

Source/Runtime/Engine/Public/MaterialShared.h, строка 2439 · prototype

```
bool FMaterial::IsWireframe() const
```

Явное объявление · строки 2439–2439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373783"></a>

## FMaterial::IsPostProcessMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 2440 · function

```
bool FMaterial::IsPostProcessMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2440–2440

```
2440 Возвращает false
```

<a id="sym-1373784"></a>

## FMaterial::IsSpecialEngineMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 2441 · prototype

```
bool FMaterial::IsSpecialEngineMaterial() const
```

Явное объявление · строки 2441–2441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373785"></a>

## FMaterial::IsUsedWithSkeletalMesh

Source/Runtime/Engine/Public/MaterialShared.h, строка 2442 · function

```
bool FMaterial::IsUsedWithSkeletalMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2442–2442

```
2442 Возвращает false
```

<a id="sym-1373786"></a>

## FMaterial::IsUsedWithLandscape

Source/Runtime/Engine/Public/MaterialShared.h, строка 2443 · function

```
bool FMaterial::IsUsedWithLandscape() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2443–2443

```
2443 Возвращает false
```

<a id="sym-1373787"></a>

## FMaterial::IsUsedWithParticleSystem

Source/Runtime/Engine/Public/MaterialShared.h, строка 2444 · function

```
bool FMaterial::IsUsedWithParticleSystem() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2444–2444

```
2444 Возвращает false
```

<a id="sym-1373788"></a>

## FMaterial::IsUsedWithParticleSprites

Source/Runtime/Engine/Public/MaterialShared.h, строка 2445 · function

```
bool FMaterial::IsUsedWithParticleSprites() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2445–2445

```
2445 Возвращает false
```

<a id="sym-1373789"></a>

## FMaterial::IsUsedWithBeamTrails

Source/Runtime/Engine/Public/MaterialShared.h, строка 2446 · function

```
bool FMaterial::IsUsedWithBeamTrails() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2446–2446

```
2446 Возвращает false
```

<a id="sym-1373790"></a>

## FMaterial::IsUsedWithMeshParticles

Source/Runtime/Engine/Public/MaterialShared.h, строка 2447 · function

```
bool FMaterial::IsUsedWithMeshParticles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2447–2447

```
2447 Возвращает false
```

<a id="sym-1373791"></a>

## FMaterial::IsUsedWithNiagaraSprites

Source/Runtime/Engine/Public/MaterialShared.h, строка 2448 · function

```
bool FMaterial::IsUsedWithNiagaraSprites() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2448–2448

```
2448 Возвращает false
```

<a id="sym-1373792"></a>

## FMaterial::IsUsedWithNiagaraRibbons

Source/Runtime/Engine/Public/MaterialShared.h, строка 2449 · function

```
bool FMaterial::IsUsedWithNiagaraRibbons() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2449–2449

```
2449 Возвращает false
```

<a id="sym-1373793"></a>

## FMaterial::IsUsedWithNiagaraMeshParticles

Source/Runtime/Engine/Public/MaterialShared.h, строка 2450 · function

```
bool FMaterial::IsUsedWithNiagaraMeshParticles() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2450–2450

```
2450 Возвращает false
```

<a id="sym-1373794"></a>

## FMaterial::IsUsedWithStaticLighting

Source/Runtime/Engine/Public/MaterialShared.h, строка 2451 · function

```
bool FMaterial::IsUsedWithStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2451–2451

```
2451 Возвращает false
```

<a id="sym-1373795"></a>

## FMaterial::IsUsedWithMorphTargets

Source/Runtime/Engine/Public/MaterialShared.h, строка 2452 · function

```
bool FMaterial::IsUsedWithMorphTargets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2452–2452

```
2452 Возвращает false
```

<a id="sym-1373796"></a>

## FMaterial::IsUsedWithSplineMeshes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2453 · function

```
bool FMaterial::IsUsedWithSplineMeshes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2453–2453

```
2453 Возвращает false
```

<a id="sym-1373797"></a>

## FMaterial::IsUsedWithInstancedStaticMeshes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2454 · function

```
bool FMaterial::IsUsedWithInstancedStaticMeshes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2454–2454

```
2454 Возвращает false
```

<a id="sym-1373798"></a>

## FMaterial::IsUsedWithGeometryCollections

Source/Runtime/Engine/Public/MaterialShared.h, строка 2455 · function

```
bool FMaterial::IsUsedWithGeometryCollections() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2455–2455

```
2455 Возвращает false
```

<a id="sym-1373799"></a>

## FMaterial::IsUsedWithAPEXCloth

Source/Runtime/Engine/Public/MaterialShared.h, строка 2456 · function

```
bool FMaterial::IsUsedWithAPEXCloth() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2456–2456

```
2456 Возвращает false
```

<a id="sym-1373800"></a>

## FMaterial::IsUsedWithNanite

Source/Runtime/Engine/Public/MaterialShared.h, строка 2457 · function

```
bool FMaterial::IsUsedWithNanite() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2457–2457

```
2457 Возвращает false
```

<a id="sym-1373801"></a>

## FMaterial::IsUsedWithVoxels

Source/Runtime/Engine/Public/MaterialShared.h, строка 2458 · function

```
bool FMaterial::IsUsedWithVoxels() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2458–2458

```
2458 Возвращает false
```

<a id="sym-1373802"></a>

## FMaterial::IsUsedWithCurves

Source/Runtime/Engine/Public/MaterialShared.h, строка 2459 · function

```
bool FMaterial::IsUsedWithCurves() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2459–2459

```
2459 Возвращает false
```

<a id="sym-1373803"></a>

## FMaterial::IsUsedWithVolumetricCloud

Source/Runtime/Engine/Public/MaterialShared.h, строка 2460 · function

```
bool FMaterial::IsUsedWithVolumetricCloud() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2460–2460

```
2460 Возвращает false
```

<a id="sym-1373804"></a>

## FMaterial::IsUsedWithHeterogeneousVolumes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2461 · function

```
bool FMaterial::IsUsedWithHeterogeneousVolumes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2461–2461

```
2461 Возвращает false
```

<a id="sym-1373805"></a>

## FMaterial::SamplesMaterialCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 2462 · function

```
bool FMaterial::SamplesMaterialCache() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2462–2462

```
2462 Возвращает false
```

<a id="sym-1373806"></a>

## FMaterial::HasMaterialCacheOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 2463 · function

```
bool FMaterial::HasMaterialCacheOutput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2463–2463

```
2463 Возвращает false
```

<a id="sym-1373807"></a>

## FMaterial::IsUsedWithUI

Source/Runtime/Engine/Public/MaterialShared.h, строка 2464 · function

```
bool FMaterial::IsUsedWithUI() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2464–2464

```
2464 Возвращает false
```

<a id="sym-1373808"></a>

## FMaterial::IsUsedWithGeometryCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 2465 · function

```
bool FMaterial::IsUsedWithGeometryCache() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2465–2465

```
2465 Возвращает false
```

<a id="sym-1373809"></a>

## FMaterial::IsUsedWithWater

Source/Runtime/Engine/Public/MaterialShared.h, строка 2466 · function

```
bool FMaterial::IsUsedWithWater() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2466–2466

```
2466 Возвращает false
```

<a id="sym-1373810"></a>

## FMaterial::IsUsedWithHairStrands

Source/Runtime/Engine/Public/MaterialShared.h, строка 2467 · function

```
bool FMaterial::IsUsedWithHairStrands() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2467–2467

```
2467 Возвращает false
```

<a id="sym-1373811"></a>

## FMaterial::IsUsedWithLidarPointCloud

Source/Runtime/Engine/Public/MaterialShared.h, строка 2468 · function

```
bool FMaterial::IsUsedWithLidarPointCloud() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2468–2468

```
2468 Возвращает false
```

<a id="sym-1373812"></a>

## FMaterial::IsUsedWithVirtualHeightfieldMesh

Source/Runtime/Engine/Public/MaterialShared.h, строка 2469 · function

```
bool FMaterial::IsUsedWithVirtualHeightfieldMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2469–2469

```
2469 Возвращает false
```

<a id="sym-1373813"></a>

## FMaterial::IsUsedWithNeuralNetworks

Source/Runtime/Engine/Public/MaterialShared.h, строка 2470 · function

```
bool FMaterial::IsUsedWithNeuralNetworks() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2470–2470

```
2470 Возвращает false
```

<a id="sym-1373814"></a>

## FMaterial::IsUsedWithMeshDeformer

Source/Runtime/Engine/Public/MaterialShared.h, строка 2471 · function

```
bool FMaterial::IsUsedWithMeshDeformer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2471–2471

```
2471 Возвращает false
```

<a id="sym-1373815"></a>

## FMaterial::IsUsedWithInstancedSkinnedMesh

Source/Runtime/Engine/Public/MaterialShared.h, строка 2472 · function

```
bool FMaterial::IsUsedWithInstancedSkinnedMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2472–2472

```
2472 Возвращает false
```

<a id="sym-1373816"></a>

## FMaterial::IsUsedWithStaticMesh

Source/Runtime/Engine/Public/MaterialShared.h, строка 2473 · function

```
bool FMaterial::IsUsedWithStaticMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2473–2473

```
2473 Возвращает true
```

<a id="sym-1373817"></a>

## FMaterial::HasAnyUsage

Source/Runtime/Engine/Public/MaterialShared.h, строка 2474 · function

```
bool FMaterial::HasAnyUsage() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2474–2474

```
2474 Возвращает true
```

<a id="sym-1373818"></a>

## FMaterial::IsFullyRough

Source/Runtime/Engine/Public/MaterialShared.h, строка 2475 · function

```
bool FMaterial::IsFullyRough() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2475–2475

```
2475 Возвращает false
```

<a id="sym-1373819"></a>

## FMaterial::GetForceCompatibleWithLightFunctionAtlas

Source/Runtime/Engine/Public/MaterialShared.h, строка 2476 · function

```
bool FMaterial::GetForceCompatibleWithLightFunctionAtlas() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2476–2476

```
2476 Возвращает false
```

<a id="sym-1373820"></a>

## FMaterial::UseNormalCurvatureToRoughness

Source/Runtime/Engine/Public/MaterialShared.h, строка 2477 · function

```
bool FMaterial::UseNormalCurvatureToRoughness() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2477–2477

```
2477 Возвращает false
```

<a id="sym-1373821"></a>

## FMaterial::GetMaterialFloatPrecisionMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 2478 · function

```
enum:EMaterialFloatPrecisionMode FMaterial::GetMaterialFloatPrecisionMode() const
```

AST · строки 2478–2478

```
2478 Возвращает EMaterialFloatPrecisionMode::MFPM_Default
```

<a id="sym-1373822"></a>

## FMaterial::IsUsingAlphaToCoverage

Source/Runtime/Engine/Public/MaterialShared.h, строка 2479 · function

```
bool FMaterial::IsUsingAlphaToCoverage() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2479–2479

```
2479 Возвращает false
```

<a id="sym-1373823"></a>

## FMaterial::IsUsingPreintegratedGFForSimpleIBL

Source/Runtime/Engine/Public/MaterialShared.h, строка 2480 · function

```
bool FMaterial::IsUsingPreintegratedGFForSimpleIBL() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2480–2480

```
2480 Возвращает false
```

<a id="sym-1373824"></a>

## FMaterial::IsUsingHQForwardReflections

Source/Runtime/Engine/Public/MaterialShared.h, строка 2481 · function

```
bool FMaterial::IsUsingHQForwardReflections() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2481–2481

```
2481 Возвращает false
```

<a id="sym-1373825"></a>

## FMaterial::GetForwardBlendsSkyLightCubemaps

Source/Runtime/Engine/Public/MaterialShared.h, строка 2482 · function

```
bool FMaterial::GetForwardBlendsSkyLightCubemaps() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2482–2482

```
2482 Возвращает false
```

<a id="sym-1373826"></a>

## FMaterial::IsUsingPlanarForwardReflections

Source/Runtime/Engine/Public/MaterialShared.h, строка 2483 · function

```
bool FMaterial::IsUsingPlanarForwardReflections() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2483–2483

```
2483 Возвращает false
```

<a id="sym-1373827"></a>

## FMaterial::IsNonmetal

Source/Runtime/Engine/Public/MaterialShared.h, строка 2484 · function

```
bool FMaterial::IsNonmetal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2484–2484

```
2484 Возвращает false
```

<a id="sym-1373828"></a>

## FMaterial::UseLmDirectionality

Source/Runtime/Engine/Public/MaterialShared.h, строка 2485 · function

```
bool FMaterial::UseLmDirectionality() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2485–2485

```
2485 Возвращает true
```

<a id="sym-1373829"></a>

## FMaterial::IsMasked

Source/Runtime/Engine/Public/MaterialShared.h, строка 2486 · prototype

```
bool FMaterial::IsMasked() const
```

Явное объявление · строки 2486–2486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373830"></a>

## FMaterial::IsDitherMasked

Source/Runtime/Engine/Public/MaterialShared.h, строка 2487 · function

```
bool FMaterial::IsDitherMasked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2487–2487

```
2487 Возвращает false
```

<a id="sym-1373831"></a>

## FMaterial::AllowNegativeEmissiveColor

Source/Runtime/Engine/Public/MaterialShared.h, строка 2488 · function

```
bool FMaterial::AllowNegativeEmissiveColor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2488–2488

```
2488 Возвращает false
```

<a id="sym-1373832"></a>

## FMaterial::GetBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 2489 · prototype

```
enum:EBlendMode FMaterial::GetBlendMode() const
```

Явное объявление · строки 2489–2489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373833"></a>

## FMaterial::GetRefractionMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 2490 · prototype

```
enum:ERefractionMode FMaterial::GetRefractionMode() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337863)

<a id="sym-1373834"></a>

## FMaterial::GetRootNodeOverridesDefaultRefraction

Source/Runtime/Engine/Public/MaterialShared.h, строка 2492 · prototype

```
bool FMaterial::GetRootNodeOverridesDefaultRefraction() const
```

Явное объявление · строки 2492–2492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373835"></a>

## FMaterial::GetShadingModels

Source/Runtime/Engine/Public/MaterialShared.h, строка 2493 · prototype

```
FMaterialShadingModelField FMaterial::GetShadingModels() const
```

Явное объявление · строки 2493–2493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373836"></a>

## FMaterial::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Public/MaterialShared.h, строка 2494 · prototype

```
bool FMaterial::IsShadingModelFromMaterialExpression() const
```

Явное объявление · строки 2494–2494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373837"></a>

## FMaterial::GetTranslucencyLightingMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 2495 · function

```
enum:ETranslucencyLightingMode FMaterial::GetTranslucencyLightingMode() const
```

AST · строки 2495–2495

```
2495 Возвращает TLM_VolumetricNonDirectional
```

<a id="sym-1373838"></a>

## FMaterial::GetOpacityMaskClipValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 2496 · prototype

```
float FMaterial::GetOpacityMaskClipValue() const
```

Явное объявление · строки 2496–2496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373839"></a>

## FMaterial::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Public/MaterialShared.h, строка 2497 · prototype

```
bool FMaterial::GetCastDynamicShadowAsMasked() const
```

Явное объявление · строки 2497–2497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373840"></a>

## FMaterial::IsDistorted

Source/Runtime/Engine/Public/MaterialShared.h, строка 2498 · function

```
bool FMaterial::IsDistorted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2498–2498

```
2498 Возвращает false
```

<a id="sym-1373841"></a>

## FMaterial::GetRefractionCoverageMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 2499 · function

```
ERefractionCoverageMode FMaterial::GetRefractionCoverageMode() const
```

AST · строки 2499–2499

```
2499 Возвращает RCM_CoverageIgnored
```

<a id="sym-1373842"></a>

## FMaterial::GetPixelDepthOffsetMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 2500 · function

```
EPixelDepthOffsetMode FMaterial::GetPixelDepthOffsetMode() const
```

AST · строки 2500–2500

```
2500 Возвращает PDOM_Legacy
```

<a id="sym-1373843"></a>

## FMaterial::GetTranslucencyDirectionalLightingIntensity

Source/Runtime/Engine/Public/MaterialShared.h, строка 2501 · function

```
float FMaterial::GetTranslucencyDirectionalLightingIntensity() const
```

AST · строки 2501–2501

```
2501 Возвращает 1.0f
```

<a id="sym-1373844"></a>

## FMaterial::GetTranslucentShadowDensityScale

Source/Runtime/Engine/Public/MaterialShared.h, строка 2502 · function

```
float FMaterial::GetTranslucentShadowDensityScale() const
```

AST · строки 2502–2502

```
2502 Возвращает 1.0f
```

<a id="sym-1373845"></a>

## FMaterial::GetTranslucentSelfShadowDensityScale

Source/Runtime/Engine/Public/MaterialShared.h, строка 2503 · function

```
float FMaterial::GetTranslucentSelfShadowDensityScale() const
```

AST · строки 2503–2503

```
2503 Возвращает 1.0f
```

<a id="sym-1373846"></a>

## FMaterial::GetTranslucentSelfShadowSecondDensityScale

Source/Runtime/Engine/Public/MaterialShared.h, строка 2504 · function

```
float FMaterial::GetTranslucentSelfShadowSecondDensityScale() const
```

AST · строки 2504–2504

```
2504 Возвращает 1.0f
```

<a id="sym-1373847"></a>

## FMaterial::GetTranslucentSelfShadowSecondOpacity

Source/Runtime/Engine/Public/MaterialShared.h, строка 2505 · function

```
float FMaterial::GetTranslucentSelfShadowSecondOpacity() const
```

AST · строки 2505–2505

```
2505 Возвращает 1.0f
```

<a id="sym-1373848"></a>

## FMaterial::GetTranslucentBackscatteringExponent

Source/Runtime/Engine/Public/MaterialShared.h, строка 2506 · function

```
float FMaterial::GetTranslucentBackscatteringExponent() const
```

AST · строки 2506–2506

```
2506 Возвращает 1.0f
```

<a id="sym-1373849"></a>

## FMaterial::GetDisplacementScaling

Source/Runtime/Engine/Public/MaterialShared.h, строка 2507 · function

```
FDisplacementScaling FMaterial::GetDisplacementScaling() const
```

Возвращает результат FDisplacementScaling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2507–2507

```
2507 Возвращает FDisplacementScaling()
```

<a id="sym-1373850"></a>

## FMaterial::IsDisplacementFadeEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 2508 · function

```
bool FMaterial::IsDisplacementFadeEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2508–2508

```
2508 Возвращает false
```

<a id="sym-1373851"></a>

## FMaterial::GetDisplacementFadeRange

Source/Runtime/Engine/Public/MaterialShared.h, строка 2509 · function

```
FDisplacementFadeRange FMaterial::GetDisplacementFadeRange() const
```

Возвращает результат FDisplacementFadeRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2509–2509

```
2509 Возвращает FDisplacementFadeRange()
```

<a id="sym-1373852"></a>

## FMaterial::IsTranslucencyAfterDOFEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 2510 · function

```
bool FMaterial::IsTranslucencyAfterDOFEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2510–2510

```
2510 Возвращает false
```

<a id="sym-1373853"></a>

## FMaterial::IsTranslucencyAfterMotionBlurEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 2511 · function

```
bool FMaterial::IsTranslucencyAfterMotionBlurEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2511–2511

```
2511 Возвращает false
```

<a id="sym-1373854"></a>

## FMaterial::IsDualBlendingEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 2513 · function

```
bool FMaterial::IsDualBlendingEnabled(EShaderPlatform Platform) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2513–2513

```
2513 Возвращает false
```

<a id="sym-1373855"></a>

## FMaterial::IsDualBlendingEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 2514 · function

```
bool FMaterial::IsDualBlendingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2514–2514

```
2514 Возвращает false
```

<a id="sym-1373856"></a>

## FMaterial::IsMobileSeparateTranslucencyEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 2515 · function

```
bool FMaterial::IsMobileSeparateTranslucencyEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2515–2515

```
2515 Возвращает false
```

<a id="sym-1373857"></a>

## FMaterial::GetTranslucentMultipleScatteringExtinction

Source/Runtime/Engine/Public/MaterialShared.h, строка 2516 · function

```
FLinearColor FMaterial::GetTranslucentMultipleScatteringExtinction() const
```

AST · строки 2516–2516

```
2516 Возвращает FLinearColor::White
```

<a id="sym-1373858"></a>

## FMaterial::GetTranslucentShadowStartOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 2517 · function

```
float FMaterial::GetTranslucentShadowStartOffset() const
```

AST · строки 2517–2517

```
2517 Возвращает 0.0f
```

<a id="sym-1373859"></a>

## FMaterial::GetRefractionDepthBiasValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 2518 · function

```
float FMaterial::GetRefractionDepthBiasValue() const
```

AST · строки 2518–2518

```
2518 Возвращает 0.0f
```

<a id="sym-1373860"></a>

## FMaterial::ShouldApplyFogging

Source/Runtime/Engine/Public/MaterialShared.h, строка 2519 · function

```
bool FMaterial::ShouldApplyFogging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2519–2519

```
2519 Возвращает false
```

<a id="sym-1373861"></a>

## FMaterial::ShouldApplyCloudFogging

Source/Runtime/Engine/Public/MaterialShared.h, строка 2520 · function

```
bool FMaterial::ShouldApplyCloudFogging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2520–2520

```
2520 Возвращает false
```

<a id="sym-1373862"></a>

## FMaterial::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 2521 · function

```
bool FMaterial::ShouldAlwaysEvaluateWorldPositionOffset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2521–2521

```
2521 Возвращает false
```

<a id="sym-1373863"></a>

## FMaterial::ComputeFogPerPixel

Source/Runtime/Engine/Public/MaterialShared.h, строка 2522 · function

```
bool FMaterial::ComputeFogPerPixel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2522–2522

```
2522 Возвращает false
```

<a id="sym-1373864"></a>

## FMaterial::IsSky

Source/Runtime/Engine/Public/MaterialShared.h, строка 2523 · function

```
bool FMaterial::IsSky() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2523–2523

```
2523 Возвращает false
```

<a id="sym-1373865"></a>

## FMaterial::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Public/MaterialShared.h, строка 2524 · function

```
bool FMaterial::HasSubstrateRoughnessTracking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2524–2524

```
2524 Возвращает true
```

<a id="sym-1373866"></a>

## FMaterial::AllowTranslucentLocalLightShadow

Source/Runtime/Engine/Public/MaterialShared.h, строка 2525 · function

```
bool FMaterial::AllowTranslucentLocalLightShadow() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2525–2525

```
2525 Возвращает false
```

<a id="sym-1373867"></a>

## FMaterial::GetTranslucentLocalLightShadowQuality

Source/Runtime/Engine/Public/MaterialShared.h, строка 2526 · function

```
float FMaterial::GetTranslucentLocalLightShadowQuality() const
```

AST · строки 2526–2526

```
2526 Возвращает 0.f
```

<a id="sym-1373868"></a>

## FMaterial::GetTranslucentDirectionalLightShadowQuality

Source/Runtime/Engine/Public/MaterialShared.h, строка 2527 · function

```
float FMaterial::GetTranslucentDirectionalLightShadowQuality() const
```

AST · строки 2527–2527

```
2527 Возвращает 0.f
```

<a id="sym-1373869"></a>

## FMaterial::GetFriendlyName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2528 · prototype

```
FString FMaterial::GetFriendlyName() const
```

Явное объявление · строки 2528–2528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373870"></a>

## FMaterial::GetAssetName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2530 · function

```
FString FMaterial::GetAssetName() const
```

Возвращает результат GetFriendlyName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2530–2530

```
2530 Возвращает GetFriendlyName()
```

<a id="sym-1373871"></a>

## FMaterial::GetUniqueAssetName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2536 · prototype

```
FString FMaterial::GetUniqueAssetName(EShaderPlatform Platform,const FMaterialShaderMapId & ShaderMapId) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338131)

Комментарий исходника

```
Similar to GetFriendlyName, but appends a hash of shader map ID portion of the DDC key (excluding source file hashes) to differentiate materials/material 
instances that would collide when considering the base material name alone (this name is used when creating debug output paths for disambiguation).
```

<a id="sym-1373872"></a>

## FMaterial::GetUniqueAssetName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2537 · prototype

```
FString FMaterial::GetUniqueAssetName(const FMaterialShaderMapId & ShaderMapId) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338132)

<a id="sym-1373873"></a>

## FMaterial::GetUniqueAssetName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2541 · function

```
FString FMaterial::GetUniqueAssetName(EShaderPlatform Platform,const FMaterialShaderMapId & ShaderMapId) const
```

Возвращает результат GetAssetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2541–2541

```
2541 Возвращает GetAssetName()
```

<a id="sym-1373874"></a>

## FMaterial::GetUniqueAssetName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2542 · function

```
FString FMaterial::GetUniqueAssetName(const FMaterialShaderMapId & ShaderMapId) const
```

Возвращает результат GetAssetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2542–2542

```
2542 Возвращает GetAssetName()
```

<a id="sym-1373875"></a>

## FMaterial::HasVertexPositionOffsetConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2544 · function

```
bool FMaterial::HasVertexPositionOffsetConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2544–2544

```
2544 Возвращает false
```

<a id="sym-1373876"></a>

## FMaterial::HasPixelDepthOffsetConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2545 · function

```
bool FMaterial::HasPixelDepthOffsetConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2545–2545

```
2545 Возвращает false
```

<a id="sym-1373877"></a>

## FMaterial::GetMaterialDecalResponse

Source/Runtime/Engine/Public/MaterialShared.h, строка 2546 · function

```
uint32 FMaterial::GetMaterialDecalResponse() const
```

AST · строки 2546–2546

```
2546 Возвращает 0
```

<a id="sym-1373878"></a>

## FMaterial::HasBaseColorConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2547 · function

```
bool FMaterial::HasBaseColorConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2547–2547

```
2547 Возвращает false
```

<a id="sym-1373879"></a>

## FMaterial::HasNormalConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2548 · function

```
bool FMaterial::HasNormalConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2548–2548

```
2548 Возвращает false
```

<a id="sym-1373880"></a>

## FMaterial::HasRoughnessConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2549 · function

```
bool FMaterial::HasRoughnessConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2549–2549

```
2549 Возвращает false
```

<a id="sym-1373881"></a>

## FMaterial::HasSpecularConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2550 · function

```
bool FMaterial::HasSpecularConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2550–2550

```
2550 Возвращает false
```

<a id="sym-1373882"></a>

## FMaterial::HasMetallicConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2551 · function

```
bool FMaterial::HasMetallicConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2551–2551

```
2551 Возвращает false
```

<a id="sym-1373883"></a>

## FMaterial::HasEmissiveColorConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2552 · function

```
bool FMaterial::HasEmissiveColorConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2552–2552

```
2552 Возвращает false
```

<a id="sym-1373884"></a>

## FMaterial::HasAnisotropyConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2553 · function

```
bool FMaterial::HasAnisotropyConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2553–2553

```
2553 Возвращает false
```

<a id="sym-1373885"></a>

## FMaterial::HasAmbientOcclusionConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2554 · function

```
bool FMaterial::HasAmbientOcclusionConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2554–2554

```
2554 Возвращает false
```

<a id="sym-1373886"></a>

## FMaterial::HasMaterialPropertyConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2555 · function

```
bool FMaterial::HasMaterialPropertyConnected(EMaterialProperty In) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2555–2555

```
2555 Возвращает false
```

<a id="sym-1373887"></a>

## FMaterial::HasDisplacementConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 2556 · function

```
bool FMaterial::HasDisplacementConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2556–2556

```
2556 Возвращает false
```

<a id="sym-1373888"></a>

## FMaterial::IsSubstrateMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 2557 · function

```
bool FMaterial::IsSubstrateMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2557–2557

```
2557 Возвращает false
```

<a id="sym-1373889"></a>

## FMaterial::RequiresSynchronousCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2558 · function

```
bool FMaterial::RequiresSynchronousCompilation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2558–2558

```
2558 Возвращает false
```

<a id="sym-1373890"></a>

## FMaterial::IsDefaultMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 2559 · function

```
bool FMaterial::IsDefaultMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2559–2559

```
2559 Возвращает false
```

<a id="sym-1373891"></a>

## FMaterial::GetNumCustomizedUVs

Source/Runtime/Engine/Public/MaterialShared.h, строка 2560 · function

```
int32 FMaterial::GetNumCustomizedUVs() const
```

AST · строки 2560–2560

```
2560 Возвращает 0
```

<a id="sym-1373892"></a>

## FMaterial::GetNumMaterialCacheTags

Source/Runtime/Engine/Public/MaterialShared.h, строка 2561 · function

```
int32 FMaterial::GetNumMaterialCacheTags() const
```

AST · строки 2561–2561

```
2561 Возвращает 0
```

<a id="sym-1373893"></a>

## FMaterial::GetBlendableLocation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2562 · function

```
int32 FMaterial::GetBlendableLocation() const
```

AST · строки 2562–2562

```
2562 Возвращает 0
```

<a id="sym-1373894"></a>

## FMaterial::GetBlendablePriority

Source/Runtime/Engine/Public/MaterialShared.h, строка 2563 · function

```
int32 FMaterial::GetBlendablePriority() const
```

AST · строки 2563–2563

```
2563 Возвращает 0
```

<a id="sym-1373895"></a>

## FMaterial::GetBlendableOutputAlpha

Source/Runtime/Engine/Public/MaterialShared.h, строка 2564 · function

```
bool FMaterial::GetBlendableOutputAlpha() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2564–2564

```
2564 Возвращает false
```

<a id="sym-1373896"></a>

## FMaterial::GetDisablePreExposureScale

Source/Runtime/Engine/Public/MaterialShared.h, строка 2565 · function

```
bool FMaterial::GetDisablePreExposureScale() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2565–2565

```
2565 Возвращает false
```

<a id="sym-1373897"></a>

## FMaterial::IsStencilTestEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 2566 · function

```
bool FMaterial::IsStencilTestEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2566–2566

```
2566 Возвращает false
```

<a id="sym-1373898"></a>

## FMaterial::GetStencilRefValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 2567 · function

```
uint32 FMaterial::GetStencilRefValue() const
```

AST · строки 2567–2567

```
2567 Возвращает 0
```

<a id="sym-1373899"></a>

## FMaterial::GetStencilCompare

Source/Runtime/Engine/Public/MaterialShared.h, строка 2568 · function

```
uint32 FMaterial::GetStencilCompare() const
```

AST · строки 2568–2568

```
2568 Возвращает 0
```

<a id="sym-1373900"></a>

## FMaterial::HasPerInstanceCustomData

Source/Runtime/Engine/Public/MaterialShared.h, строка 2569 · function

```
bool FMaterial::HasPerInstanceCustomData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2569–2569

```
2569 Возвращает false
```

<a id="sym-1373901"></a>

## FMaterial::HasPerInstanceRandom

Source/Runtime/Engine/Public/MaterialShared.h, строка 2570 · function

```
bool FMaterial::HasPerInstanceRandom() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2570–2570

```
2570 Возвращает false
```

<a id="sym-1373902"></a>

## FMaterial::HasVertexInterpolator

Source/Runtime/Engine/Public/MaterialShared.h, строка 2571 · function

```
bool FMaterial::HasVertexInterpolator() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2571–2571

```
2571 Возвращает false
```

<a id="sym-1373903"></a>

## FMaterial::HasRuntimeVirtualTextureOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 2572 · function

```
bool FMaterial::HasRuntimeVirtualTextureOutput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2572–2572

```
2572 Возвращает false
```

<a id="sym-1373904"></a>

## FMaterial::HasFirstPersonOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 2573 · function

```
bool FMaterial::HasFirstPersonOutput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2573–2573

```
2573 Возвращает false
```

<a id="sym-1373905"></a>

## FMaterial::CastsRayTracedShadows

Source/Runtime/Engine/Public/MaterialShared.h, строка 2574 · function

```
bool FMaterial::CastsRayTracedShadows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2574–2574

```
2574 Возвращает true
```

<a id="sym-1373906"></a>

## FMaterial::IsTessellationEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 2575 · function

```
bool FMaterial::IsTessellationEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2575–2575

```
2575 Возвращает false
```

<a id="sym-1373907"></a>

## FMaterial::HasRenderTracePhysicalMaterialOutputs

Source/Runtime/Engine/Public/MaterialShared.h, строка 2576 · function

```
bool FMaterial::HasRenderTracePhysicalMaterialOutputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2576–2576

```
2576 Возвращает false
```

<a id="sym-1373908"></a>

## FMaterial::GetPreshaderGap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2577 · function

```
uint16 FMaterial::GetPreshaderGap() const
```

AST · строки 2577–2577

```
2577 Возвращает 0
```

<a id="sym-1373909"></a>

## FMaterial::GetShadingRate

Source/Runtime/Engine/Public/MaterialShared.h, строка 2578 · function

```
EMaterialShadingRate FMaterial::GetShadingRate() const
```

AST · строки 2578–2578

```
2578 Возвращает MSR_1x1
```

<a id="sym-1373910"></a>

## FMaterial::GetNeuralProfileId

Source/Runtime/Engine/Public/MaterialShared.h, строка 2579 · function

```
int32 FMaterial::GetNeuralProfileId() const
```

AST · строки 2579–2579

```
2579 Возвращает INDEX_NONE
```

<a id="sym-1373911"></a>

## FMaterial::IsVariableRateShadingAllowed

Source/Runtime/Engine/Public/MaterialShared.h, строка 2580 · function

```
bool FMaterial::IsVariableRateShadingAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2580–2580

```
2580 Возвращает true
```

<a id="sym-1373912"></a>

## FMaterial::GetShaderTags

Source/Runtime/Engine/Public/MaterialShared.h, строка 2581 · function

```
void FMaterial::GetShaderTags(TArray<FName> & OutShaderTags) const
```

Границы Ctags · строки 2581–2581

```
2581 Пустое тело функции.
```

<a id="sym-1373913"></a>

## FMaterial::GetMaterialTranslateValidationFlags

Source/Runtime/Engine/Public/MaterialShared.h, строка 2582 · function

```
EMaterialTranslateValidationFlags FMaterial::GetMaterialTranslateValidationFlags() const
```

AST · строки 2582–2582

```
2582 Возвращает EMaterialTranslateValidationFlags::None
```

<a id="sym-1373914"></a>

## FMaterial::IsPersistent

Source/Runtime/Engine/Public/MaterialShared.h, строка 2587 · prototype

```
bool FMaterial::IsPersistent() const
```

Явное объявление · строки 2587–2587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1373915"></a>

## FMaterial::GetMaterialInterface

Source/Runtime/Engine/Public/MaterialShared.h, строка 2588 · function

```
UMaterialInterface * FMaterial::GetMaterialInterface() const
```

AST · строки 2588–2588

```
2588 Возвращает NULL
```

<a id="sym-1373916"></a>

## FMaterial::GetOwnerFName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2590 · prototype

```
FName FMaterial::GetOwnerFName() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337940)

Комментарий исходника

```
For tracking ownership data
```

<a id="sym-1373917"></a>

## FMaterial::IsPreview

Source/Runtime/Engine/Public/MaterialShared.h, строка 2592 · function

```
bool FMaterial::IsPreview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2592–2592

```
2592 Возвращает false
```

<a id="sym-1373918"></a>

## FMaterial::GetCachedExpressionData

Source/Runtime/Engine/Public/MaterialShared.h, строка 2594 · prototype

```
const FMaterialCachedExpressionData & FMaterial::GetCachedExpressionData() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337864)

<a id="sym-1373919"></a>

## FMaterial::IsRequiredComplete

Source/Runtime/Engine/Public/MaterialShared.h, строка 2597 · prototype

```
bool FMaterial::IsRequiredComplete() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337865)

Комментарий исходника

```
Is the material required to be complete? Default materials, special engine materials, etc
```

<a id="sym-1373920"></a>

## FMaterial::NotifyCompilationFinished

Source/Runtime/Engine/Public/MaterialShared.h, строка 2603 · function

```
void FMaterial::NotifyCompilationFinished()
```

AST · строки 2603–2603

```
2603 Пустое тело функции.
```

<a id="sym-1373921"></a>

## FMaterial::CancelCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2608 · prototype

```
void FMaterial::CancelCompilation()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337868)

Комментарий исходника

```
Cancels all outstanding compilation jobs for this material.
```

<a id="sym-1373922"></a>

## FMaterial::FinishCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2613 · prototype

```
void FMaterial::FinishCompilation()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337869)

Комментарий исходника

```
Blocks until compilation has completed. Returns immediately if a compilation is not outstanding.
```

<a id="sym-1373923"></a>

## FMaterial::FinishCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2618 · prototype

```
void FMaterial::FinishCompilation(const TCHAR * MaterialName,const TArray<FMaterial * > & MaterialsToCompile)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337870)

Комментарий исходника

```
Blocks until compilation has completed. Returns immediately if a compilation is not outstanding.
```

<a id="sym-1373924"></a>

## FMaterial::IsCompilationFinished

Source/Runtime/Engine/Public/MaterialShared.h, строка 2625 · prototype

```
bool FMaterial::IsCompilationFinished() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337867)

Комментарий исходника

```
Checks if the compilation for this shader is finished

@return returns true if compilation is complete false otherwise
```

<a id="sym-1373925"></a>

## FMaterial::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Public/MaterialShared.h, строка 2628 · prototype

```
bool FMaterial::IsUsingNewHLSLGenerator() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337871)

Комментарий исходника

```
Is the material using the new (WIP) HLSL generator?
```

<a id="sym-1373926"></a>

## FMaterial::GetSubstrateCompilationConfig

Source/Runtime/Engine/Public/MaterialShared.h, строка 2631 · prototype

```
const FSubstrateCompilationConfig & FMaterial::GetSubstrateCompilationConfig() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337872)

Комментарий исходника

```
Get to the Substrate compilation config
```

<a id="sym-1373927"></a>

## FMaterial::SetSubstrateCompilationConfig

Source/Runtime/Engine/Public/MaterialShared.h, строка 2633 · prototype

```
void FMaterial::SetSubstrateCompilationConfig(FSubstrateCompilationConfig & SubstrateCompilationConfig)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337873)

Комментарий исходника

```
Set the Substrate compilation config
```

<a id="sym-1373928"></a>

## FMaterial::HasValidGameThreadShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2642 · prototype

```
bool FMaterial::HasValidGameThreadShaderMap() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337874)

Комментарий исходника

```
Checks if there is a valid GameThreadShaderMap, that is, the material can be rendered as intended.

@return returns true if there is a GameThreadShaderMap.
```

<a id="sym-1373929"></a>

## FMaterial::ShouldCastDynamicShadows

Source/Runtime/Engine/Public/MaterialShared.h, строка 2645 · function

```
bool FMaterial::ShouldCastDynamicShadows() const
```

AST · строки 2645–2652

```
2647 Объявляет — const EBlendMode BlendMode = GetBlendMode();
2648 Возвращает !GetShadingModels().HasOnlyShadingModel(MSM_SingleLayerWater) && (IsOpaqueBlendMode(BlendMode) || IsMaskedBlendMode(BlendMode) || (IsTranslucentOnlyBlendMode(BlendMode) && GetCastDynamicShadowAsMasked()))
```

<a id="sym-1373930"></a>

## FMaterial::GetQualityLevel

Source/Runtime/Engine/Public/MaterialShared.h, строка 2655 · function

```
EMaterialQualityLevel::Type FMaterial::GetQualityLevel() const
```

AST · строки 2655–2658

```
2657 Возвращает QualityLevel
```

<a id="sym-1373931"></a>

## FMaterial::GetUniformExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2665 · prototype

```
const FUniformExpressionSet & FMaterial::GetUniformExpressions() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337876)

Комментарий исходника

```
Accessors.
```

<a id="sym-1373932"></a>

## FMaterial::GetUniformTextureExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2666 · prototype

```
TArrayView<const FMaterialTextureParameterInfo> FMaterial::GetUniformTextureExpressions(EMaterialTextureParameterType Type) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337877)

<a id="sym-1373933"></a>

## FMaterial::GetUniformTextureCollectionExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2667 · prototype

```
TConstArrayView<FMaterialTextureCollectionParameterInfo> FMaterial::GetUniformTextureCollectionExpressions() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337878)

<a id="sym-1373934"></a>

## FMaterial::GetUniformNumericParameterExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2668 · prototype

```
TArrayView<const FMaterialNumericParameterInfo> FMaterial::GetUniformNumericParameterExpressions() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337879)

<a id="sym-1373935"></a>

## FMaterial::GetUniform2DTextureExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2670 · function

```
TArrayView<const FMaterialTextureParameterInfo> FMaterial::GetUniform2DTextureExpressions() const
```

Возвращает результат GetUniformTextureExpressions с аргументами EMaterialTextureParameterType::Standard2D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2670–2670

```
2670 Возвращает GetUniformTextureExpressions(EMaterialTextureParameterType::Standard2D)
```

<a id="sym-1373936"></a>

## FMaterial::GetUniformCubeTextureExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2671 · function

```
TArrayView<const FMaterialTextureParameterInfo> FMaterial::GetUniformCubeTextureExpressions() const
```

Возвращает результат GetUniformTextureExpressions с аргументами EMaterialTextureParameterType::Cube. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2671–2671

```
2671 Возвращает GetUniformTextureExpressions(EMaterialTextureParameterType::Cube)
```

<a id="sym-1373937"></a>

## FMaterial::GetUniform2DArrayTextureExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2672 · function

```
TArrayView<const FMaterialTextureParameterInfo> FMaterial::GetUniform2DArrayTextureExpressions() const
```

Возвращает результат GetUniformTextureExpressions с аргументами EMaterialTextureParameterType::Array2D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2672–2672

```
2672 Возвращает GetUniformTextureExpressions(EMaterialTextureParameterType::Array2D)
```

<a id="sym-1373938"></a>

## FMaterial::GetUniformVolumeTextureExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2673 · function

```
TArrayView<const FMaterialTextureParameterInfo> FMaterial::GetUniformVolumeTextureExpressions() const
```

Возвращает результат GetUniformTextureExpressions с аргументами EMaterialTextureParameterType::Volume. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2673–2673

```
2673 Возвращает GetUniformTextureExpressions(EMaterialTextureParameterType::Volume)
```

<a id="sym-1373939"></a>

## FMaterial::GetUniformVirtualTextureExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2674 · function

```
TArrayView<const FMaterialTextureParameterInfo> FMaterial::GetUniformVirtualTextureExpressions() const
```

Возвращает результат GetUniformTextureExpressions с аргументами EMaterialTextureParameterType::Virtual. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2674–2674

```
2674 Возвращает GetUniformTextureExpressions(EMaterialTextureParameterType::Virtual)
```

<a id="sym-1373940"></a>

## FMaterial::GetUniformSparseVolumeTextureExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2675 · function

```
TArrayView<const FMaterialTextureParameterInfo> FMaterial::GetUniformSparseVolumeTextureExpressions() const
```

Возвращает результат GetUniformTextureExpressions с аргументами EMaterialTextureParameterType::SparseVolume. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2675–2675

```
2675 Возвращает GetUniformTextureExpressions(EMaterialTextureParameterType::SparseVolume)
```

<a id="sym-1373941"></a>

## FMaterial::GetCompileErrors

Source/Runtime/Engine/Public/MaterialShared.h, строка 2678 · function

```
const TArray<FString> & FMaterial::GetCompileErrors() const
```

Границы Ctags · строки 2678–2678

```
2678 Возвращает CompileErrors
```

<a id="sym-1373942"></a>

## FMaterial::SetCompileErrors

Source/Runtime/Engine/Public/MaterialShared.h, строка 2679 · function

```
void FMaterial::SetCompileErrors(const TArray<FString> & InCompileErrors)
```

Выполняет присваивание CompileErrors из InCompileErrors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2679–2679

```
2679 Записывает в CompileErrors значение InCompileErrors
```

<a id="sym-1373943"></a>

## FMaterial::GetErrorExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2680 · function

```
const TArray<UMaterialExpression * > & FMaterial::GetErrorExpressions() const
```

Возвращает результат ObjectPtrDecay с аргументами ErrorExpressions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2680–2680

```
2680 Возвращает ObjectPtrDecay(ErrorExpressions)
```

<a id="sym-1373944"></a>

## FMaterial::GetLegacyId

Source/Runtime/Engine/Public/MaterialShared.h, строка 2681 · function

```
const FGuid & FMaterial::GetLegacyId() const
```

Границы Ctags · строки 2681–2681

```
2681 Возвращает Id_DEPRECATED
```

<a id="sym-1373945"></a>

## FMaterial::GetDebugGroupName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2682 · function

```
const FString & FMaterial::GetDebugGroupName() const
```

Границы Ctags · строки 2682–2682

```
2682 Возвращает DebugGroupName
```

<a id="sym-1373946"></a>

## FMaterial::GetFeatureLevel

Source/Runtime/Engine/Public/MaterialShared.h, строка 2685 · function

```
const FStaticFeatureLevel FMaterial::GetFeatureLevel() const
```

AST · строки 2685–2685

```
2685 Вызывает checkSlow(FeatureLevel != ERHIFeatureLevel::Num)
2685 Возвращает FeatureLevel
```

<a id="sym-1373947"></a>

## FMaterial::GetShaderPlatform

Source/Runtime/Engine/Public/MaterialShared.h, строка 2686 · function

```
const EShaderPlatform FMaterial::GetShaderPlatform() const
```

AST · строки 2686–2693

```
2688 Ветка препроцессора — #if WITH_EDITOR
2689   Вызывает checkSlow(ShaderPlatform != EShaderPlatform::SP_NumPlatforms)
2689   Возвращает ShaderPlatform
2690   Ветка препроцессора — #else
2691     Возвращает GMaxRHIShaderPlatform
```

<a id="sym-1373948"></a>

## FMaterial::GetUsesDynamicParameter

Source/Runtime/Engine/Public/MaterialShared.h, строка 2694 · function

```
bool FMaterial::GetUsesDynamicParameter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2694–2698

```
2697 Возвращает true
```

<a id="sym-1373949"></a>

## FMaterial::RequiresSceneColorCopy_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2699 · prototype

```
bool FMaterial::RequiresSceneColorCopy_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337880)

<a id="sym-1373950"></a>

## FMaterial::RequiresSceneColorCopy_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2700 · prototype

```
bool FMaterial::RequiresSceneColorCopy_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337881)

<a id="sym-1373951"></a>

## FMaterial::NeedsSceneTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 2701 · prototype

```
bool FMaterial::NeedsSceneTextures() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337882)

<a id="sym-1373952"></a>

## FMaterial::NeedsGBuffer

Source/Runtime/Engine/Public/MaterialShared.h, строка 2702 · prototype

```
bool FMaterial::NeedsGBuffer() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337883)

<a id="sym-1373953"></a>

## FMaterial::UsesEyeAdaptation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2703 · prototype

```
bool FMaterial::UsesEyeAdaptation() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337884)

<a id="sym-1373954"></a>

## FMaterial::UsesGlobalDistanceField_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2704 · prototype

```
bool FMaterial::UsesGlobalDistanceField_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337885)

<a id="sym-1373955"></a>

## FMaterial::MaterialUsesWorldPositionOffset_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2707 · prototype

```
bool FMaterial::MaterialUsesWorldPositionOffset_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337886)

Комментарий исходника

```
Does the material use world position offset.
```

<a id="sym-1373956"></a>

## FMaterial::MaterialUsesWorldPositionOffset_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2708 · prototype

```
bool FMaterial::MaterialUsesWorldPositionOffset_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337887)

<a id="sym-1373957"></a>

## FMaterial::MaterialUsesDisplacement_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2711 · prototype

```
bool FMaterial::MaterialUsesDisplacement_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337888)

Комментарий исходника

```
Does the material use displacement.
```

<a id="sym-1373958"></a>

## FMaterial::MaterialUsesDisplacement_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2712 · prototype

```
bool FMaterial::MaterialUsesDisplacement_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337889)

<a id="sym-1373959"></a>

## FMaterial::MaterialUsesPixelDepthOffset_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2715 · prototype

```
bool FMaterial::MaterialUsesPixelDepthOffset_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337894)

Комментарий исходника

```
Does the material use a pixel depth offset.
```

<a id="sym-1373960"></a>

## FMaterial::MaterialUsesPixelDepthOffset_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2716 · prototype

```
bool FMaterial::MaterialUsesPixelDepthOffset_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337893)

<a id="sym-1373961"></a>

## FMaterial::MaterialUsesTemporalResponsiveness_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2719 · prototype

```
bool FMaterial::MaterialUsesTemporalResponsiveness_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337896)

Комментарий исходника

```
Does the material use temporal responsiveness.
```

<a id="sym-1373962"></a>

## FMaterial::MaterialUsesTemporalResponsiveness_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2720 · prototype

```
bool FMaterial::MaterialUsesTemporalResponsiveness_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337895)

<a id="sym-1373963"></a>

## FMaterial::MaterialUsesMotionVectorWorldOffset_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2723 · prototype

```
bool FMaterial::MaterialUsesMotionVectorWorldOffset_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337898)

Комментарий исходника

```
Does the material use a motion vector offset.
```

<a id="sym-1373964"></a>

## FMaterial::MaterialUsesMotionVectorWorldOffset_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2724 · prototype

```
bool FMaterial::MaterialUsesMotionVectorWorldOffset_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337897)

<a id="sym-1373965"></a>

## FMaterial::MaterialModifiesMeshPosition_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2727 · prototype

```
bool FMaterial::MaterialModifiesMeshPosition_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337890)

Комментарий исходника

```
Does the material modify the mesh position.
```

<a id="sym-1373966"></a>

## FMaterial::MaterialModifiesMeshPosition_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2728 · prototype

```
bool FMaterial::MaterialModifiesMeshPosition_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337891)

<a id="sym-1373967"></a>

## FMaterial::MaterialUsesDistanceCullFade_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2731 · prototype

```
bool FMaterial::MaterialUsesDistanceCullFade_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337899)

Комментарий исходника

```
Does the material use a distance cull fade.
```

<a id="sym-1373968"></a>

## FMaterial::MaterialUsesSceneDepthLookup_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2734 · prototype

```
bool FMaterial::MaterialUsesSceneDepthLookup_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337900)

Комментарий исходника

```
Does the material use a SceneDepth lookup.
```

<a id="sym-1373969"></a>

## FMaterial::MaterialUsesSceneDepthLookup_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2735 · prototype

```
bool FMaterial::MaterialUsesSceneDepthLookup_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337901)

<a id="sym-1373970"></a>

## FMaterial::GetCustomDepthStencilUsageMask_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2738 · prototype

```
uint8 FMaterial::GetCustomDepthStencilUsageMask_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337902)

Комментарий исходника

```
The material usage mask of CustomDepth and CustomStencil
```

<a id="sym-1373971"></a>

## FMaterial::MaterialMayModifyMeshPosition

Source/Runtime/Engine/Public/MaterialShared.h, строка 2741 · prototype

```
bool FMaterial::MaterialMayModifyMeshPosition() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337892)

Комментарий исходника

```
Note: This function is only intended for use in deciding whether or not shader permutations are required before material translation occurs.
```

<a id="sym-1373972"></a>

## FMaterial::GetRuntimeVirtualTextureOutputAttibuteMask_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2744 · prototype

```
uint8 FMaterial::GetRuntimeVirtualTextureOutputAttibuteMask_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337903)

Комментарий исходника

```
Get the runtime virtual texture output attribute mask for the material.
```

<a id="sym-1373973"></a>

## FMaterial::GetRuntimeVirtualTextureOutputAttibuteMask_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2745 · prototype

```
uint8 FMaterial::GetRuntimeVirtualTextureOutputAttibuteMask_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337904)

<a id="sym-1373974"></a>

## FMaterial::MaterialUsesAnisotropy_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2747 · prototype

```
bool FMaterial::MaterialUsesAnisotropy_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337905)

<a id="sym-1373975"></a>

## FMaterial::MaterialUsesAnisotropy_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2748 · prototype

```
bool FMaterial::MaterialUsesAnisotropy_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337906)

<a id="sym-1373976"></a>

## FMaterial::MaterialUsesVertexInterpolator_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2751 · prototype

```
bool FMaterial::MaterialUsesVertexInterpolator_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337907)

Комментарий исходника

```
Returns whether the material uses any Vertex Interpolators(not just contains).
```

<a id="sym-1373977"></a>

## FMaterial::MaterialUsesVertexInterpolator_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2752 · prototype

```
bool FMaterial::MaterialUsesVertexInterpolator_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337908)

<a id="sym-1373978"></a>

## FMaterial::MaterialIsLightFunctionAtlasCompatible_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2755 · prototype

```
bool FMaterial::MaterialIsLightFunctionAtlasCompatible_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337909)

Комментарий исходника

```
Get whether or not the material is compatible with the light function atlas.
```

<a id="sym-1373979"></a>

## FMaterial::MaterialIsLightFunctionAtlasCompatible_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2756 · prototype

```
bool FMaterial::MaterialIsLightFunctionAtlasCompatible_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337910)

<a id="sym-1373980"></a>

## FMaterial::MaterialGetSubstrateMaterialType_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2759 · prototype

```
uint8 FMaterial::MaterialGetSubstrateMaterialType_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337911)

Комментарий исходника

```
Get Substrate material type (single, single, complex slab).
```

<a id="sym-1373981"></a>

## FMaterial::MaterialGetSubstrateMaterialType_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2760 · prototype

```
uint8 FMaterial::MaterialGetSubstrateMaterialType_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337912)

<a id="sym-1373982"></a>

## FMaterial::MaterialGetSubstrateClosureCount_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2763 · prototype

```
uint8 FMaterial::MaterialGetSubstrateClosureCount_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337913)

Комментарий исходника

```
Get Substrate material BSDF count.
```

<a id="sym-1373983"></a>

## FMaterial::MaterialGetSubstrateClosureCount_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2764 · prototype

```
uint8 FMaterial::MaterialGetSubstrateClosureCount_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337914)

<a id="sym-1373984"></a>

## FMaterial::MaterialGetSubstrateUintPerPixel_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2767 · prototype

```
uint8 FMaterial::MaterialGetSubstrateUintPerPixel_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337915)

Комментарий исходника

```
Get Substrate material uint count per pixel.
```

<a id="sym-1373985"></a>

## FMaterial::MaterialGetSubstrateUintPerPixel_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2768 · prototype

```
uint8 FMaterial::MaterialGetSubstrateUintPerPixel_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337916)

<a id="sym-1373986"></a>

## FMaterial::MaterialGetSubstrateTileType_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2771 · prototype

```
ESubstrateTileType FMaterial::MaterialGetSubstrateTileType_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337917)

Комментарий исходника

```
Get Substrate tile type requirement.
```

<a id="sym-1373987"></a>

## FMaterial::MaterialGetSubstrateTileType_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2772 · prototype

```
ESubstrateTileType FMaterial::MaterialGetSubstrateTileType_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337918)

<a id="sym-1373988"></a>

## FMaterial::MaterialGetSubstrateMaterialBsdfFeatures_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2775 · prototype

```
ESubstrateBsdfFeature FMaterial::MaterialGetSubstrateMaterialBsdfFeatures_GameThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337919)

Комментарий исходника

```
Get Substrate material BSDFs features.
```

<a id="sym-1373989"></a>

## FMaterial::MaterialGetSubstrateMaterialBsdfFeatures_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2776 · prototype

```
ESubstrateBsdfFeature FMaterial::MaterialGetSubstrateMaterialBsdfFeatures_RenderThread() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337920)

<a id="sym-1373990"></a>

## FMaterial::GetGameThreadShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2778 · function

```
class:FMaterialShaderMap * FMaterial::GetGameThreadShaderMap() const
```

AST · строки 2778–2782

```
2780 Вызывает checkSlow(IsInGameThread() || IsInParallelGameThread() || IsInAsyncLoadingThread())
2781 Возвращает GameThreadShaderMap
```

<a id="sym-1373991"></a>

## FMaterial::SetGameThreadShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2784 · prototype

```
void FMaterial::SetGameThreadShaderMap(FMaterialShaderMap * InMaterialShaderMap)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337921)

<a id="sym-1373992"></a>

## FMaterial::SetInlineShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2785 · prototype

```
void FMaterial::SetInlineShaderMap(FMaterialShaderMap * InMaterialShaderMap)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337925)

<a id="sym-1373993"></a>

## FMaterial::UpdateInlineShaderMapIsComplete

Source/Runtime/Engine/Public/MaterialShared.h, строка 2786 · prototype

```
void FMaterial::UpdateInlineShaderMapIsComplete()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337923)

<a id="sym-1373994"></a>

## FMaterial::GetRenderingThreadShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2788 · prototype

```
class:FMaterialShaderMap * FMaterial::GetRenderingThreadShaderMap() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337932)

<a id="sym-1373995"></a>

## FMaterial::IsGameThreadShaderMapComplete

Source/Runtime/Engine/Public/MaterialShared.h, строка 2790 · function

```
bool FMaterial::IsGameThreadShaderMapComplete() const
```

AST · строки 2790–2794

```
2792 Вызывает checkSlow(IsInGameThread() || IsInParallelGameThread())
2793 Возвращает bGameThreadShaderMapIsComplete.load(std::memory_order_relaxed)
```

<a id="sym-1373996"></a>

## FMaterial::IsRenderingThreadShaderMapComplete

Source/Runtime/Engine/Public/MaterialShared.h, строка 2796 · function

```
bool FMaterial::IsRenderingThreadShaderMapComplete() const
```

AST · строки 2796–2800

```
2798 Вызывает checkSlow(IsInParallelRenderingThread())
2799 Возвращает bRenderingThreadShaderMapIsComplete.load(std::memory_order_relaxed)
```

<a id="sym-1373997"></a>

## FMaterial::SetRenderingThreadShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 2802 · prototype

```
void FMaterial::SetRenderingThreadShaderMap(TRefCountPtr<FMaterialShaderMap> & InMaterialShaderMap)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337933)

<a id="sym-1373998"></a>

## FMaterial::AddReferencedObjects

Source/Runtime/Engine/Public/MaterialShared.h, строка 2804 · prototype

```
void FMaterial::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337934)

<a id="sym-1373999"></a>

## FMaterial::GetReferencedTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 2806 · prototype

```
TArrayView<const TObjectPtr<UObject>> FMaterial::GetReferencedTextures() const
```

Явное объявление · строки 2806–2806

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374000"></a>

## FMaterial::GetMatDefaultTextureAtIdx

Source/Runtime/Engine/Public/MaterialShared.h, строка 2807 · prototype

```
TObjectPtr<UObject> FMaterial::GetMatDefaultTextureAtIdx(const int32 inIdx) const
```

Явное объявление · строки 2807–2807

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

