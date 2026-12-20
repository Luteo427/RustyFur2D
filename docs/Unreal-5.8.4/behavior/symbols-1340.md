# Записи 1339001–1340000

[По модулям](README.md) · [Предыдущий том](symbols-1339.md) · [Следующий том](symbols-1341.md)

<a id="sym-1339001"></a>

## Substrate::FSubstrateTranslatorData::GeneratePixelInputInitializerHLSLCode

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 260 · prototype

```
void Substrate::FSubstrateTranslatorData::GeneratePixelInputInitializerHLSLCode(FString & OutHLSLCode)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338958)

<a id="sym-1339002"></a>

## Substrate::FSubstrateTranslatorData::GeneratePixelNormalInitializerHLSLCode

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 261 · prototype

```
void Substrate::FSubstrateTranslatorData::GeneratePixelNormalInitializerHLSLCode(FString & OutHLSLCode)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338959)

<a id="sym-1339003"></a>

## Substrate::FSubstrateTranslatorData::GenerateMaterialCompilationOutputAndDefines

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 263 · prototype

```
void Substrate::FSubstrateTranslatorData::GenerateMaterialCompilationOutputAndDefines(bool bOpacityPropertyIsUsed,int32 MaterialExportType,int32 MaterialExportContext,int32 MaterialExportLegacyBlendMode,FString & DescriptionStringCommentForDebug,FSubstrateDefines * OutSubstrateDefines)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338960)

<a id="sym-1339004"></a>

## Substrate::FSubstrateTranslatorData::GetThinTranslucentTransmittanceColor

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 270 · function

```
FExpressionInput * Substrate::FSubstrateTranslatorData::GetThinTranslucentTransmittanceColor()
```

AST · строки 270–270

```
270 Возвращает ThinTranslucentTransmittanceColor
```

<a id="sym-1339005"></a>

## Substrate::FSubstrateTranslatorData::GetThinTranslucentSurfaceCoverage

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 271 · function

```
FExpressionInput * Substrate::FSubstrateTranslatorData::GetThinTranslucentSurfaceCoverage()
```

AST · строки 271–271

```
271 Возвращает ThinTranslucentSurfaceCoverage
```

<a id="sym-1339006"></a>

## Substrate::FSubstrateTranslatorData::GetWaterScatteringCoefficients

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 272 · function

```
FExpressionInput * Substrate::FSubstrateTranslatorData::GetWaterScatteringCoefficients()
```

AST · строки 272–272

```
272 Возвращает WaterScatteringCoefficients
```

<a id="sym-1339007"></a>

## Substrate::FSubstrateTranslatorData::GetWaterAbsorptionCoefficients

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 273 · function

```
FExpressionInput * Substrate::FSubstrateTranslatorData::GetWaterAbsorptionCoefficients()
```

AST · строки 273–273

```
273 Возвращает WaterAbsorptionCoefficients
```

<a id="sym-1339008"></a>

## Substrate::FSubstrateTranslatorData::GetWaterPhaseG

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 274 · function

```
FExpressionInput * Substrate::FSubstrateTranslatorData::GetWaterPhaseG()
```

AST · строки 274–274

```
274 Возвращает WaterPhaseG
```

<a id="sym-1339009"></a>

## Substrate::FSubstrateTranslatorData::GetColorScaleBehindWater

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 275 · function

```
FExpressionInput * Substrate::FSubstrateTranslatorData::GetColorScaleBehindWater()
```

AST · строки 275–275

```
275 Возвращает ColorScaleBehindWater
```

<a id="sym-1339010"></a>

## Substrate::FSubstrateTranslatorData::GetClearCoatNormal

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 276 · function

```
FExpressionInput * Substrate::FSubstrateTranslatorData::GetClearCoatNormal()
```

AST · строки 276–276

```
276 Возвращает ClearCoatNormal
```

<a id="sym-1339011"></a>

## Substrate::FSubstrateTranslatorData::GetCustomTangent

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 277 · function

```
FExpressionInput * Substrate::FSubstrateTranslatorData::GetCustomTangent()
```

AST · строки 277–277

```
277 Возвращает CustomTangent
```

<a id="sym-1339012"></a>

## Substrate::FSubstrateTranslatorData::GetFreeSharedLocalBasesIndex

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 279 · function

```
uint32 Substrate::FSubstrateTranslatorData::GetFreeSharedLocalBasesIndex()
```

AST · строки 279–279

```
279 Возвращает SharedLocalBasesFreeIndex++
```

<a id="sym-1339013"></a>

## Substrate::FSubstrateTranslatorData::GetMaterialShadingModels

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 281 · prototype

```
FMaterialShadingModelField Substrate::FSubstrateTranslatorData::GetMaterialShadingModels()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338952)

<a id="sym-1339014"></a>

## Substrate::FSubstrateTranslatorData::Errorf

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 284 · prototype

```
void Substrate::FSubstrateTranslatorData::Errorf(const FString & Format)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338950)

Комментарий исходника

```
Common fonctions for all translators, that were specific to the legacy translator before.
```

<a id="sym-1339015"></a>

## Substrate::FSubstrateTranslatorData::SubstrateTreeStackGetPathUniqueId

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 286 · prototype

```
FGuid Substrate::FSubstrateTranslatorData::SubstrateTreeStackGetPathUniqueId()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338963)

<a id="sym-1339016"></a>

## Substrate::FSubstrateTranslatorData::SubstrateTreeStackGetParentPathUniqueId

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 287 · prototype

```
FGuid Substrate::FSubstrateTranslatorData::SubstrateTreeStackGetParentPathUniqueId()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338964)

<a id="sym-1339017"></a>

## Substrate::FSubstrateTranslatorData::GetSubstrateTreeOutOfStackDepthOccurred

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 288 · prototype

```
bool Substrate::FSubstrateTranslatorData::GetSubstrateTreeOutOfStackDepthOccurred()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338965)

<a id="sym-1339018"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackGetThicknessIndex

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 290 · prototype

```
int32 Substrate::FSubstrateTranslatorData::SubstrateThicknessStackGetThicknessIndex()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338962)

<a id="sym-1339019"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPush

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 291 · prototype

```
int32 Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPush(UMaterialExpression * Expression,FScalarMaterialInput * Input)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338970)

<a id="sym-1339020"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPush

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 292 · prototype

```
int32 Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPush(UMaterialExpression * Expression,FExpressionInput * Input)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338971)

<a id="sym-1339021"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPop

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 293 · prototype

```
void Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPop()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338972)

<a id="sym-1339022"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackGetExpression

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 294 · prototype

```
FSubstrateTranslatorDataInterface::FSubstrateThicknessExpression * Substrate::FSubstrateTranslatorData::SubstrateThicknessStackGetExpression(int32 Index)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338973)

<a id="sym-1339023"></a>

## Substrate::FSubstrateTranslatorData::SubstrateTreeStackPush

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 296 · prototype

```
FGuid Substrate::FSubstrateTranslatorData::SubstrateTreeStackPush(UMaterialExpression * Expression,uint32 InputIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338974)

<a id="sym-1339024"></a>

## Substrate::FSubstrateTranslatorData::SubstrateTreeStackPop

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 297 · prototype

```
void Substrate::FSubstrateTranslatorData::SubstrateTreeStackPop()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338975)

<a id="sym-1339025"></a>

## Substrate::FSubstrateTranslatorData::SubstrateCompilationRegisterOperator

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 299 · prototype

```
FSubstrateOperator & Substrate::FSubstrateTranslatorData::SubstrateCompilationRegisterOperator(int32 OperatorType,FGuid SubstrateExpressionGuid,FGuid ChildMaterialExpressionGuid,UMaterialExpression * Parent,FGuid SubstrateParentExpressionGuid,bool bUseParameterBlending=false)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338966)

<a id="sym-1339026"></a>

## Substrate::FSubstrateTranslatorData::SubstrateGetDefaultBSDFOperator

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 300 · prototype

```
FSubstrateOperator & Substrate::FSubstrateTranslatorData::SubstrateGetDefaultBSDFOperator(FGuid MaterialExpressionGuid,UMaterialExpression * Parent)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338967)

<a id="sym-1339027"></a>

## Substrate::FSubstrateTranslatorData::SubstrateCompilationGetOperator

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 301 · prototype

```
FSubstrateOperator & Substrate::FSubstrateTranslatorData::SubstrateCompilationGetOperator(FGuid SubstrateExpressionGuid)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338968)

<a id="sym-1339028"></a>

## Substrate::FSubstrateTranslatorData::SubstrateCompilationGetOperatorFromIndex

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 302 · prototype

```
FSubstrateOperator * Substrate::FSubstrateTranslatorData::SubstrateCompilationGetOperatorFromIndex(int32 OperatorIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338969)

<a id="sym-1339029"></a>

## Substrate::FSubstrateTranslatorData::GetCompilerLegacy

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 304 · prototype

```
class:FMaterialCompiler * Substrate::FSubstrateTranslatorData::GetCompilerLegacy()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338976)

<a id="sym-1339030"></a>

## Substrate::FSubstrateTranslatorData::GetCompilerNew

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 305 · prototype

```
class:MIR::FEmitter * Substrate::FSubstrateTranslatorData::GetCompilerNew()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338977)

<a id="sym-1339031"></a>

## Substrate::FSubstrateTranslatorData::PushFunction

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 307 · prototype

```
void Substrate::FSubstrateTranslatorData::PushFunction(class FMaterialFunctionCompileState * FunctionState)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338978)

<a id="sym-1339032"></a>

## Substrate::FSubstrateTranslatorData::PopFunction

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 308 · prototype

```
void Substrate::FSubstrateTranslatorData::PopFunction()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338979)

<a id="sym-1339033"></a>

## Substrate::FSubstrateTranslatorData::GetAssetName

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 310 · function

```
const FString & Substrate::FSubstrateTranslatorData::GetAssetName()
```

Границы Ctags · строки 310–310

```
310 Возвращает AssetName
```

<a id="sym-1339034"></a>

## Substrate::FSubstrateTranslatorData::GetAssetPath

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 311 · function

```
const FString & Substrate::FSubstrateTranslatorData::GetAssetPath()
```

Границы Ctags · строки 311–311

```
311 Возвращает AssetPath
```

<a id="sym-1339035"></a>

## Substrate::FSubstrateTranslatorData::GetCookTargetedMaterialQualityLevel

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 313 · function

```
const EMaterialQualityLevel::Type Substrate::FSubstrateTranslatorData::GetCookTargetedMaterialQualityLevel()
```

AST · строки 313–313

```
313 Возвращает CookTargetedMaterialQualityLevel
```

<a id="sym-1339036"></a>

## TransposeTransforms

Source/Runtime/Engine/Private/Matrix3x4.cpp, строка 5 · function

```
void TransposeTransforms(FMatrix3x4 * DstTransforms,const FMatrix44f * SrcTransforms,int64 Count)
```

AST · строки 5–56

```
7 Ветка препроцессора — #if PLATFORM_ALWAYS_HAS_AVX_2
8   Объявляет — const __m256i Deinterleave = _mm256_setr_epi32(0, 4, 1, 5, 2, 6, 3, 7);
9   Объявляет — int64 TransformIndex = 0;
11   Цикл — for (; TransformIndex + 2 <= Count; TransformIndex += 2)
13     Объявляет — const FMatrix44f& SrcTransformA = SrcTransforms[TransformIndex + 0];
14     Объявляет — const FMatrix44f& SrcTransformB = SrcTransforms[TransformIndex + 1];
15     Объявляет — FMatrix3x4& DstTransformA = DstTransforms[TransformIndex + 0];
16     Объявляет — FMatrix3x4& DstTransformB = DstTransforms[TransformIndex + 1];
18     Объявляет — __m256 InRowA01 = _mm256_loadu_ps(&(SrcTransformA.M[0][0]));
19     Объявляет — __m256 InRowA23 = _mm256_loadu_ps(&(SrcTransformA.M[2][0]));
20     Объявляет — __m256 InRowB01 = _mm256_loadu_ps(&(SrcTransformB.M[0][0]));
21     Объявляет — __m256 InRowB23 = _mm256_loadu_ps(&(SrcTransformB.M[2][0]));
24     Объявляет — __m256 TempA0 = _mm256_unpacklo_ps(InRowA01, InRowA23);
25     Объявляет — __m256 TempA1 = _mm256_unpackhi_ps(InRowA01, InRowA23);
26     Объявляет — __m256 TempB0 = _mm256_unpacklo_ps(InRowB01, InRowB23);
27     Объявляет — __m256 TempB1 = _mm256_unpackhi_ps(InRowB01, InRowB23);
30     Объявляет — __m256 FinalA0 = _mm256_permutevar8x32_ps(TempA0, Deinterleave);
31     Объявляет — __m256 FinalA1 = _mm256_permutevar8x32_ps(TempA1, Deinterleave);
32     Объявляет — __m256 FinalB0 = _mm256_permutevar8x32_ps(TempB0, Deinterleave);
33     Объявляет — __m256 FinalB1 = _mm256_permutevar8x32_ps(TempB1, Deinterleave);
37     Вызывает _mm256_storeu_ps(&(DstTransformA.M[0][0]), FinalA0)
38     Вызывает _mm_storeu_ps(&(DstTransformA.M[2][0]), _mm256_castps256_ps128(FinalA1))
39     Вызывает _mm256_storeu_ps(&(DstTransformB.M[0][0]), FinalB0)
40     Вызывает _mm_storeu_ps(&(DstTransformB.M[2][0]), _mm256_castps256_ps128(FinalB1))
44   Если (TransformIndex < Count)
46     Вызывает TransposeTransform(DstTransforms[TransformIndex], SrcTransforms[TransformIndex])
48   Ветка препроцессора — #else
49     Цикл — for (int64 TransformIndex = 0; TransformIndex < Count; ++TransformIndex)
51       Объявляет — const FMatrix44f& SrcTransform = SrcTransforms[TransformIndex];
52       Объявляет — FMatrix3x4& DstTransform = DstTransforms[TransformIndex];
53       Вызывает TransposeTransform(DstTransform, SrcTransform)
```

<a id="sym-1339037"></a>

## FMegaLightsVisualizationData::Initialize

Source/Runtime/Engine/Private/MegaLightsVisualizationData.cpp, строка 11 · function

```
void FMegaLightsVisualizationData::Initialize()
```

AST · строки 11–83

```
13 Если (!bIsInitialized)
15   Вызывает AddVisualizationMode( TEXT("Overview"), LOCTEXT("Overview", "Overview"), LOCTEXT("OverviewDesc", "All MegaLights view mode tiles overlayed on top"), EModeType::Overview, EModeID::Overview, true)
23   Вызывает AddVisualizationMode( TEXT("ShadowCasters"), LOCTEXT("ShadowCasters", "Shadow Casters"), LOCTEXT("ShadowCastersDesc", "Visualize shadow casters"), EModeType::General, EModeID::ShadowCasters, true)
31   Вызывает AddVisualizationMode( TEXT("ShadowCasterQuality"), LOCTEXT("ShadowCasterQuality", "Shadow Caster Quality"), LOCTEXT("ShadowCasterQualityDesc", "Visualize shadow caster mismatches with scene geometry"), EModeType::General, EModeID::ShadowCasterQuality, true)
39   Вызывает AddVisualizationMode( TEXT("LightComplexity_Opaque"), LOCTEXT("LumenComplexityOpaque", "Opaque"), LOCTEXT("LumenComplexityOpaqueDesc", "Visualizes MegaLights light complexity for opaque pixels"), EModeType::LightComplexity, EModeID::LightComplexity_Opaque, true)
47   Вызывает AddVisualizationMode( TEXT("LightComplexity_HairStrands"), LOCTEXT("LumenComplexityHairStrands", "Hair Strands"), LOCTEXT("LumenComplexityHairStrandsDesc", "Visualizes MegaLights light complexity for hair strands pixels"), EModeType::LightComplexity, EModeID::LightComplexity_HairStrands, true)
55   Вызывает AddVisualizationMode( TEXT("LightComplexity_FrontLayerTranslucency"), LOCTEXT("LumenComplexityFrontLayerTranslucency", "Front Layer Translucency"), LOCTEXT("LumenComplexityFrontLayerTranslucencyDesc", "Visualizes MegaLights light complexity for front layer translucency pixels"), EModeType::LightComplexity, EModeID::LightComplexity_FrontLayerTranslucency, true)
63   Вызывает AddVisualizationMode( TEXT("LightComplexity_Volume"), LOCTEXT("LumenComplexityVolume", "Volume"), LOCTEXT("LumenComplexityVolumeDesc", "Visualizes MegaLights light complexity for the froxel volume"), EModeType::LightComplexity, EModeID::LightComplexity_Volume, true)
71   Вызывает AddVisualizationMode( TEXT("LightComplexity_TranslucencyLightingVolume"), LOCTEXT("LumenComplexityTranslucencyLightingVolume", "Translucency Lighting Volume"), LOCTEXT("LumenComplexityTranslucencyLightingVolumeDesc", "Visualizes MegaLights light complexity for the translucency lighting volume"), EModeType::LightComplexity, EModeID::LightComplexity_TranslucencyLightingVolume, true)
79   Вызывает ConfigureConsoleCommand()
81   Записывает в bIsInitialized значение true
```

<a id="sym-1339038"></a>

## FMegaLightsVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Private/MegaLightsVisualizationData.cpp, строка 85 · function

```
void FMegaLightsVisualizationData::ConfigureConsoleCommand()
```

AST · строки 85–103

```
87 Объявляет — FString AvailableVisualizationModes;
88 Цикл — for (TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
90   Объявляет — const FModeRecord& Record = It.Value();
91   Обновляет AvailableVisualizationModes операцией += с FString("\n  ")
92   Обновляет AvailableVisualizationModes операцией += с Record.ModeString
95 Записывает в ConsoleDocumentationVisualizationMode значение TEXT("When the viewport view-mode is set to 'MegaLights Visualization', this command specifies which of the various channels to display. Values entered other than the allowed values shown below will be ignored.")
96 Обновляет ConsoleDocumentationVisualizationMode операцией += с AvailableVisualizationModes
98 Вызывает IConsoleManager::Get().RegisterConsoleVariable( GetVisualizeConsoleCommandName(), TEXT(""), *ConsoleDocumentationVisualizationMode, ECVF_Cheat)
```

<a id="sym-1339039"></a>

## FMegaLightsVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Private/MegaLightsVisualizationData.cpp, строка 105 · function

```
void FMegaLightsVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,EModeType ModeType,EModeID ModeID,bool DefaultComposited)
```

AST · строки 105–124

```
114 Объявляет — const FName ModeName = FName(ModeString);
116 Объявляет — FModeRecord& Record = ModeMap.Emplace(ModeName);
117 Записывает в Record.ModeString значение FString(ModeString)
118 Записывает в Record.ModeName значение ModeName
119 Записывает в Record.ModeText значение ModeText
120 Записывает в Record.ModeDesc значение ModeDesc
121 Записывает в Record.ModeType значение ModeType
122 Записывает в Record.ModeID значение ModeID
123 Записывает в Record.DefaultComposited значение DefaultComposited
```

<a id="sym-1339040"></a>

## FMegaLightsVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Private/MegaLightsVisualizationData.cpp, строка 126 · function

```
FText FMegaLightsVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

AST · строки 126–136

```
128 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
130   Возвращает Record->ModeText
132 Иначе
134   Возвращает FText::GetEmpty()
```

<a id="sym-1339041"></a>

## FMegaLightsVisualizationData::GetModeID

Source/Runtime/Engine/Private/MegaLightsVisualizationData.cpp, строка 138 · function

```
FMegaLightsVisualizationData::EModeID FMegaLightsVisualizationData::GetModeID(const FName & InModeName) const
```

AST · строки 138–148

```
140 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
142   Возвращает Record->ModeID
144 Иначе
146   Возвращает EModeID::Invalid
```

<a id="sym-1339042"></a>

## FMegaLightsVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Private/MegaLightsVisualizationData.cpp, строка 150 · function

```
bool FMegaLightsVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

AST · строки 150–160

```
152 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
154   Возвращает Record->DefaultComposited
156 Иначе
158   Возвращает false
```

<a id="sym-1339043"></a>

## GetMegaLightsVisualizationData

Source/Runtime/Engine/Private/MegaLightsVisualizationData.cpp, строка 162 · function

```
FMegaLightsVisualizationData & GetMegaLightsVisualizationData()
```

Границы Ctags · строки 162–170

```
164 Если (!GMegaLightsVisualizationData.IsInitialized())
166   Вызывает GMegaLightsVisualizationData.Initialize()
169 Возвращает GMegaLightsVisualizationData
```

<a id="sym-1339044"></a>

## FMemberReference::SetExternalMember

Source/Runtime/Engine/Private/MemberReference.cpp, строка 19 · function

```
void FMemberReference::SetExternalMember(FName InMemberName,TSubclassOf<class UObject> InMemberParentClass)
```

AST · строки 19–30

```
21 Записывает в MemberName значение InMemberName
22 Ветка препроцессора — #if WITH_EDITOR
23   Записывает в MemberParent значение (InMemberParentClass != nullptr) ? InMemberParentClass->GetAuthoritativeClass() : nullptr
24   Ветка препроцессора — #else
25     Записывает в MemberParent значение *InMemberParentClass
27 Вызывает MemberScope.Empty()
28 Записывает в bSelfContext значение false
29 Записывает в bWasDeprecated значение false
```

<a id="sym-1339045"></a>

## FMemberReference::SetExternalMember

Source/Runtime/Engine/Private/MemberReference.cpp, строка 32 · function

```
void FMemberReference::SetExternalMember(FName InMemberName,TSubclassOf<class UObject> InMemberParentClass,const FGuid & InMemberGuid)
```

AST · строки 32–36

```
34 Вызывает SetExternalMember(InMemberName, InMemberParentClass)
35 Записывает в MemberGuid значение InMemberGuid
```

<a id="sym-1339046"></a>

## FMemberReference::SetGlobalField

Source/Runtime/Engine/Private/MemberReference.cpp, строка 38 · function

```
void FMemberReference::SetGlobalField(FName InFieldName,UPackage * InParentPackage)
```

AST · строки 38–45

```
40 Записывает в MemberName значение InFieldName
41 Записывает в MemberParent значение InParentPackage
42 Вызывает MemberScope.Empty()
43 Записывает в bSelfContext значение false
44 Записывает в bWasDeprecated значение false
```

<a id="sym-1339047"></a>

## FMemberReference::SetExternalDelegateMember

Source/Runtime/Engine/Private/MemberReference.cpp, строка 47 · function

```
void FMemberReference::SetExternalDelegateMember(FName InMemberName)
```

Передаёт управление SetExternalMember с аргументами InMemberName, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает SetExternalMember(InMemberName, nullptr)
```

<a id="sym-1339048"></a>

## FMemberReference::SetSelfMember

Source/Runtime/Engine/Private/MemberReference.cpp, строка 52 · function

```
void FMemberReference::SetSelfMember(FName InMemberName)
```

AST · строки 52–59

```
54 Записывает в MemberName значение InMemberName
55 Записывает в MemberParent значение nullptr
56 Вызывает MemberScope.Empty()
57 Записывает в bSelfContext значение true
58 Записывает в bWasDeprecated значение false
```

<a id="sym-1339049"></a>

## FMemberReference::SetSelfMember

Source/Runtime/Engine/Private/MemberReference.cpp, строка 61 · function

```
void FMemberReference::SetSelfMember(FName InMemberName,const FGuid & InMemberGuid)
```

AST · строки 61–65

```
63 Вызывает SetSelfMember(InMemberName)
64 Записывает в MemberGuid значение InMemberGuid
```

<a id="sym-1339050"></a>

## FMemberReference::SetDirect

Source/Runtime/Engine/Private/MemberReference.cpp, строка 67 · function

```
void FMemberReference::SetDirect(const FName InMemberName,const FGuid InMemberGuid,TSubclassOf<class UObject> InMemberParentClass,bool bIsConsideredSelfContext)
```

AST · строки 67–75

```
69 Записывает в MemberName значение InMemberName
70 Записывает в MemberGuid значение InMemberGuid
71 Записывает в bSelfContext значение bIsConsideredSelfContext
72 Записывает в bWasDeprecated значение false
73 Записывает в MemberParent значение InMemberParentClass
74 Вызывает MemberScope.Empty()
```

<a id="sym-1339051"></a>

## FMemberReference::SetGivenSelfScope

Source/Runtime/Engine/Private/MemberReference.cpp, строка 78 · function

```
void FMemberReference::SetGivenSelfScope(const FName InMemberName,const FGuid InMemberGuid,TSubclassOf<class UObject> InMemberParentClass,TSubclassOf<class UObject> SelfScope) const
```

AST · строки 78–94

```
80 Записывает в MemberName значение InMemberName
81 Записывает в MemberGuid значение InMemberGuid
82 Записывает в MemberParent значение (InMemberParentClass != nullptr) ? InMemberParentClass->GetAuthoritativeClass() : nullptr
83 Вызывает MemberScope.Empty()
86 Вызывает ensure(SelfScope)
87 Записывает в bSelfContext значение SelfScope && ((SelfScope->IsChildOf(InMemberParentClass)) || (SelfScope->ClassGeneratedBy == InMemberParentClass->ClassGeneratedBy))
88 Записывает в bWasDeprecated значение false
90 Если (bSelfContext)
92   Записывает в MemberParent значение nullptr
```

<a id="sym-1339052"></a>

## FMemberReference::SetLocalMember

Source/Runtime/Engine/Private/MemberReference.cpp, строка 97 · function

```
void FMemberReference::SetLocalMember(FName InMemberName,UStruct * InScope,const FGuid InMemberGuid)
```

AST · строки 97–100

```
99 Вызывает SetLocalMember(InMemberName, InScope->GetName(), InMemberGuid)
```

<a id="sym-1339053"></a>

## FMemberReference::SetLocalMember

Source/Runtime/Engine/Private/MemberReference.cpp, строка 102 · function

```
void FMemberReference::SetLocalMember(FName InMemberName,FString InScopeName,const FGuid InMemberGuid)
```

AST · строки 102–108

```
104 Записывает в MemberName значение InMemberName
105 Записывает в MemberScope значение InScopeName
106 Записывает в MemberGuid значение InMemberGuid
107 Записывает в bSelfContext значение false
```

<a id="sym-1339054"></a>

## FMemberReference::InvalidateScope

Source/Runtime/Engine/Private/MemberReference.cpp, строка 110 · function

```
void FMemberReference::InvalidateScope()
```

AST · строки 110–123

```
112 Если ( IsSelfContext() )
114   Записывает в MemberParent значение nullptr
116 Иначе
116   Если (IsLocalScope())
118     Вызывает MemberScope.Empty()
121     Записывает в bSelfContext значение true
```

<a id="sym-1339055"></a>

## FMemberReference::IsSparseClassData

Source/Runtime/Engine/Private/MemberReference.cpp, строка 125 · function

```
bool FMemberReference::IsSparseClassData(const UClass * OwningClass) const
```

AST · строки 125–136

```
127 Объявляет — bool bIsSparseClassData = false;
128 Объявляет — UScriptStruct* SparseClassDataStruct = OwningClass ? OwningClass->GetSparseClassDataStruct() : nullptr;
129 Если (SparseClassDataStruct)
131   Объявляет — FProperty* VariableProperty = FindFProperty<FProperty>(SparseClassDataStruct, GetMemberName());
132   Записывает в bIsSparseClassData значение VariableProperty != nullptr
135 Возвращает bIsSparseClassData
```

<a id="sym-1339056"></a>

## FMemberReference::GetReferenceSearchString

Source/Runtime/Engine/Private/MemberReference.cpp, строка 140 · function

```
FString FMemberReference::GetReferenceSearchString(UClass * InFieldOwner) const
```

AST · строки 140–174

```
142 Если (!IsLocalScope())
144   Если (InFieldOwner)
146     Если (MemberGuid.IsValid())
148       Возвращает FString::Printf(TEXT("Nodes(VariableReference(MemberName=+\"%s\" && MemberGuid(A=%i && B=%i && C=%i && D=%i)) || Name=\"(%s)\") || Pins(Binding=\"%s\") || Binding=\"%s\""), *MemberName.ToString(), MemberGuid.A, MemberGuid.B, MemberGuid.C, MemberGuid.D, *MemberName.ToString(), *MemberName.ToString(), *MemberName.ToString())
150     Иначе
152       Объявляет — FString ExportMemberParentName;
153       Записывает в ExportMemberParentName значение InFieldOwner->GetClass()->GetName()
154       Вызывает ExportMemberParentName.AppendChar('\'')
155       Обновляет ExportMemberParentName операцией += с InFieldOwner->GetAuthoritativeClass()->GetPathName()
156       Вызывает ExportMemberParentName.AppendChar('\'')
158       Возвращает FString::Printf(TEXT("Nodes(VariableReference(MemberName=+\"%s\" && (MemberParent=\"%s\" || bSelfContext=true) ) || Name=\"(%s)\") || Pins(Binding=\"%s\") || Binding=\"%s\""), *MemberName.ToString(), *ExportMemberParentName, *MemberName.ToString(), *MemberName.ToString(), *MemberName.ToString())
161   Иначе
161     Если (MemberGuid.IsValid())
163       Возвращает FString::Printf(TEXT("Nodes(VariableReference(MemberName=+\"%s\" && MemberGuid(A=%i && B=%i && C=%i && D=%i)) || Name=\"(%s)\") || Pins(Binding=\"%s\") || Binding=\"%s\""), *MemberName.ToString(), MemberGuid.A, MemberGuid.B, MemberGuid.C, MemberGuid.D, *MemberName.ToString(), *MemberName.ToString(), *MemberName.ToString())
165     Иначе
167       Возвращает FString::Printf(TEXT("Nodes(VariableReference(MemberName=+\"%s\") || Name=\"(%s)\") || Pins(Binding=\"%s\") || Binding=\"%s\""), *MemberName.ToString(), *MemberName.ToString(), *MemberName.ToString(), *MemberName.ToString())
170 Иначе
172   Возвращает FString::Printf(TEXT("Nodes(VariableReference((MemberName=+\"%s\" && MemberScope=+\"%s\"))) || Binding=\"%s\""), *MemberName.ToString(), *GetMemberScopeName(), *MemberName.ToString())
```

<a id="sym-1339057"></a>

## FMemberReference::RefreshLocalVariableName

Source/Runtime/Engine/Private/MemberReference.cpp, строка 176 · function

```
FName FMemberReference::RefreshLocalVariableName(UClass * InSelfScope) const
```

AST · строки 176–192

```
178 Объявляет — TArray<UBlueprint*> Blueprints;
179 Вызывает UBlueprint::GetBlueprintHierarchyFromClass(InSelfScope, Blueprints)
181 Объявляет — FName RenamedMemberName = NAME_None;
182 Цикл — for (int32 BPIndex = 0; BPIndex < Blueprints.Num(); ++BPIndex)
184   Записывает в RenamedMemberName значение FBlueprintEditorUtils::FindLocalVariableNameByGuid(Blueprints[BPIndex], MemberGuid)
185   Если (RenamedMemberName != NAME_None)
187     Записывает в MemberName значение RenamedMemberName
188     Выходит из ближайшего цикла или switch — break;
191 Возвращает RenamedMemberName
```

<a id="sym-1339058"></a>

## FMemberReference::InitFieldRedirectMap

Source/Runtime/Engine/Private/MemberReference.cpp, строка 196 · function

```
void FMemberReference::InitFieldRedirectMap()
```

AST · строки 196–269

```
199 Если (!bFieldRedirectMapInitialized)
201   Если (GConfig)
203     Объявляет — TArray<FCoreRedirect> NewRedirects;
205     Объявляет — const FConfigSection* PackageRedirects = GConfig->GetSection( TEXT("/Script/Engine.Engine"), false, GEngineIni );
206     Цикл — for (FConfigSection::TConstIterator It(*PackageRedirects); It; ++It)
208       Если (It.Key() == TEXT("K2FieldRedirects"))
210         Объявляет — FString OldFieldPathString;
211         Объявляет — FString NewFieldPathString;
213         Вызывает FParse::Value( *It.Value().GetValue(), TEXT("OldFieldName="), OldFieldPathString )
214         Вызывает FParse::Value( *It.Value().GetValue(), TEXT("NewFieldName="), NewFieldPathString )
217         Объявляет — FCoreRedirect* PropertyRedirect = new (NewRedirects) FCoreRedirect(ECoreRedirectFlags::Type_Property, OldFieldPathString, NewFieldPathString);
218         Объявляет — FCoreRedirect* FunctionRedirect = new (NewRedirects) FCoreRedirect(ECoreRedirectFlags::Type_Function, OldFieldPathString, NewFieldPathString);
220       Если (It.Key() == TEXT("K2ParamRedirects"))
223         Объявляет — FName OldParam = NAME_None;
224         Объявляет — FName NewParam = NAME_None;
226         Объявляет — FString OldParamValues;
227         Объявляет — FString NewParamValues;
228         Объявляет — FString CustomValueMapping;
230         Вызывает FParse::Value( *It.Value().GetValue(), TEXT("OldParamName="), OldParam )
231         Вызывает FParse::Value( *It.Value().GetValue(), TEXT("NewParamName="), NewParam )
232         Вызывает FParse::Value( *It.Value().GetValue(), TEXT("OldParamValues="), OldParamValues )
233         Вызывает FParse::Value( *It.Value().GetValue(), TEXT("NewParamValues="), NewParamValues )
234         Вызывает FParse::Value( *It.Value().GetValue(), TEXT("CustomValueMapping="), CustomValueMapping )
236         Объявляет — TArray<FString> OldParamValuesList;
237         Объявляет — TArray<FString> NewParamValuesList;
238         Вызывает OldParamValues.ParseIntoArray(OldParamValuesList, TEXT(";"), false)
239         Вызывает NewParamValues.ParseIntoArray(NewParamValuesList, TEXT(";"), false)
241         Если (OldParamValuesList.Num() != NewParamValuesList.Num())
243           Вызывает UE_LOGF(LogBlueprint, Warning, "Unequal lengths for old and new param values for  param redirect '%ls' to '%ls'.", *(OldParam.ToString()), *(NewParam.ToString()))
246         Если (CustomValueMapping.Len() > 0 && (OldParamValuesList.Num() > 0 || NewParamValuesList.Num() > 0))
248           Вызывает UE_LOGF(LogBlueprint, Warning, "Both Custom and Automatic param value remapping specified for param redirect '%ls' to '%ls'.  Only Custom will be applied.", *(OldParam.ToString()), *(NewParam.ToString()))
251         Объявляет — FCoreRedirect* Redirect = new (NewRedirects) FCoreRedirect(ECoreRedirectFlags::Type_Property, OldParam.ToString(), NewParam.ToString());
253         Цикл — for (int32 i = FMath::Min(OldParamValuesList.Num(), NewParamValuesList.Num()) - 1; i >= 0; --i)
255           Объявляет — int32 CurSize = Redirect->ValueChanges.Num();
256           Вызывает Redirect->ValueChanges.Add(OldParamValuesList[i], NewParamValuesList[i])
257           Если (CurSize == Redirect->ValueChanges.Num())
259             Вызывает UE_LOGF(LogBlueprint, Warning, "Duplicate old param value '%ls' for param redirect '%ls' to '%ls'.", *(OldParamValuesList[i]), *(OldParam.ToString()), *(NewParam.ToString()))
265     Вызывает FCoreRedirects::AddRedirectList(NewRedirects, TEXT("InitFieldRedirectMap"))
266     Записывает в bFieldRedirectMapInitialized значение true
```

<a id="sym-1339059"></a>

## FMemberReference::GetClassToUse

Source/Runtime/Engine/Private/MemberReference.cpp, строка 271 · function

```
UClass * FMemberReference::GetClassToUse(UClass * InClass,bool bUseUpToDateClass)
```

AST · строки 271–281

```
273 Если (bUseUpToDateClass)
275   Возвращает FBlueprintEditorUtils::GetMostUpToDateClass(InClass)
277 Иначе
279   Возвращает InClass
```

<a id="sym-1339060"></a>

## ResolveUFunctionImpl

Source/Runtime/Engine/Private/MemberReference.cpp, строка 285 · function

```
TFieldType * ResolveUFunctionImpl(FName MemberName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 285–288

```
287 Возвращает nullptr
```

<a id="sym-1339061"></a>

## ResolveUFunctionImpl

Source/Runtime/Engine/Private/MemberReference.cpp, строка 291 · function

```
UFunction * ResolveUFunctionImpl(FName MemberName)
```

AST · строки 291–307

```
293 Объявляет — UFunction* ReturnField = nullptr;
294 Объявляет — FString const StringName = MemberName.ToString();
295 Цикл — for (TObjectIterator<UPackage> PackageIt; PackageIt && (ReturnField == nullptr); ++PackageIt)
297   Если (PackageIt->HasAnyPackageFlags(PKG_CompiledIn) == false)
299     Переходит к следующей итерации — continue;
304   Записывает в ReturnField значение FindObject<UFunction>(*PackageIt, *StringName)
306 Возвращает ReturnField
```

<a id="sym-1339062"></a>

## ResolveUField

Source/Runtime/Engine/Private/MemberReference.cpp, строка 310 · function

```
TFieldType * ResolveUField(FFieldClass * InClass,UPackage * TargetPackage,FName MemberName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 310–313

```
312 Возвращает nullptr
```

<a id="sym-1339063"></a>

## ResolveUField

Source/Runtime/Engine/Private/MemberReference.cpp, строка 315 · function

```
TFieldType * ResolveUField(UClass * InClass,UPackage * TargetPackage,FName MemberName)
```

AST · строки 315–318

```
317 Возвращает FindObject<TFieldType>(TargetPackage, *MemberName.ToString())
317 Операция — ;
```

<a id="sym-1339064"></a>

## GetFieldOuter

Source/Runtime/Engine/Private/MemberReference.cpp, строка 321 · function

```
UObject * GetFieldOuter(TFieldType Field)
```

Возвращает результат Field->GetOuter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает Field->GetOuter()
```

<a id="sym-1339065"></a>

## GetFieldOuter

Source/Runtime/Engine/Private/MemberReference.cpp, строка 327 · function

```
UObject * GetFieldOuter(FField * Field)
```

AST · строки 327–330

```
329 Возвращает Field->GetOwner<UObject>()
```

<a id="sym-1339066"></a>

## FMemberReference::ResolveMemberImpl

Source/Runtime/Engine/Private/MemberReference.cpp, строка 333 · function

```
TFieldType * FMemberReference::ResolveMemberImpl(UClass * SelfScope,TFieldTypeClass * FieldClass,const bool bAlwaysFollowRedirects,const bool bIsUFunctionOrMulticastDelegate) const
```

Текст тела в диапазоне Ctags · строки 333–513

```
335 Строка реализации — TFieldType* ReturnField = nullptr;
337 Условие в исходнике — if (bSelfContext && SelfScope == nullptr)
339 Строка реализации — UE_LOGF(LogBlueprint, Warning, "FMemberReference::ResolveMember (%ls) bSelfContext == true, but no scope supplied!", *MemberName.ToString());
343 Условие в исходнике — if (IsLocalScope())
345 Строка реализации — UStruct* MemberScopeStruct = FindUField<UStruct>(SelfScope, *MemberScope);
348 Строка реализации — ReturnField = FindUFieldOrFProperty<TFieldType>(MemberScopeStruct, MemberName, EFieldIterationFlags::IncludeAll);
350 Директива препроцессора — #if WITH_EDITOR
351 Условие в исходнике — if (ReturnField == nullptr)
354 Строка реализации — const FName RenamedMemberName = RefreshLocalVariableName(SelfScope);
355 Условие в исходнике — if (RenamedMemberName != NAME_None)
357 Строка реализации — ReturnField = FindUFieldOrFProperty<TFieldType>(MemberScopeStruct, MemberName, EFieldIterationFlags::IncludeAll);
360 Директива препроцессора — #endif
362 Альтернативная ветвь — else
364 Директива препроцессора — #if WITH_EDITOR
365 Строка реализации — const bool bCanFollowRedirects = !UE::IsSavingPackage();
366 Директива препроцессора — #else
367 Строка реализации — const bool bCanFollowRedirects = bAlwaysFollowRedirects;
368 Директива препроцессора — #endif
371 Строка реализации — UClass* TargetScope = GetScope(SelfScope);
372 Условие в исходнике — if (bCanFollowRedirects && TargetScope)
379 Строка реализации — constexpr bool bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect = true;
380 Строка реализации — ReturnField = static_cast<TFieldType*>(FindRemappedField(FieldClass, TargetScope, MemberName,
381 Строка реализации — bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect));
384 Условие в исходнике — if (ReturnField != nullptr)
387 Строка реализации — MemberName = ReturnField->GetFName();
388 Строка реализации — MemberParent = Cast<UClass>(GetFieldOuter(static_cast<typename TFieldType::BaseFieldClass*>(ReturnField)));
390 Строка реализации — MemberGuid.Invalidate();
391 Строка реализации — UBlueprint::GetGuidFromClassByFieldName<TFieldType>(TargetScope, MemberName, MemberGuid);
393 Условие в исходнике — if (UClass* ParentAsClass = GetMemberParentClass())
395 Директива препроцессора — #if WITH_EDITOR
396 Строка реализации — ParentAsClass = ParentAsClass->GetAuthoritativeClass();
397 Директива препроцессора — #endif
398 Строка реализации — MemberParent = ParentAsClass;
402 Условие в исходнике — if (SelfScope != nullptr &&
403 Строка реализации — (bSelfContext || !bIsUFunctionOrMulticastDelegate))
405 Директива препроцессора — #if WITH_EDITOR
406 Строка реализации — bSelfContext = SelfScope->IsChildOf(ParentAsClass) || SelfScope->ClassGeneratedBy == ParentAsClass->ClassGeneratedBy;
407 Директива препроцессора — #else
408 Строка реализации — bSelfContext = SelfScope->IsChildOf(ParentAsClass);
409 Директива препроцессора — #endif
411 Условие в исходнике — if (bSelfContext)
413 Строка реализации — MemberParent = nullptr;
418 Альтернативная ветвь — else if (TargetScope != nullptr)
420 Директива препроцессора — #if WITH_EDITOR
421 Строка реализации — bool bUseUpToDateClass = SelfScope && SelfScope->GetAuthoritativeClass() != SelfScope;
422 Строка реализации — TargetScope = GetClassToUse(TargetScope, bUseUpToDateClass);
423 Условие в исходнике — if (TargetScope)
424 Директива препроцессора — #endif
426 Строка реализации — auto FindSparseClassDataField = [this, TargetScope]() -> TFieldType*
428 Условие в исходнике — if (UScriptStruct* SparseClassDataStruct = TargetScope->GetSparseClassDataStruct())
430 Возвращает — return FindUFieldOrFProperty<TFieldType>(SparseClassDataStruct, MemberName, EFieldIterationFlags::IncludeAll);
432 Возвращает — return nullptr;
436 Условие в исходнике — if (TFieldType* TargetField = FindUFieldOrFProperty<TFieldType>(TargetScope, MemberName, EFieldIterationFlags::IncludeAll))
438 Условие в исходнике — if (FProperty* TargetProperty = FFieldVariant(TargetField).Get<FProperty>();
439 Строка реализации — TargetProperty && TargetProperty->HasAllPropertyFlags(CPF_Deprecated))
443 Строка реализации — ReturnField = FindSparseClassDataField();
445 Условие в исходнике — if (!ReturnField)
447 Строка реализации — ReturnField = TargetField;
452 Условие в исходнике — if (!ReturnField)
454 Строка реализации — ReturnField = FindSparseClassDataField();
459 Директива препроцессора — #if !WITH_EDITOR
460 Условие в исходнике — if (bAlwaysFollowRedirects)
461 Директива препроцессора — #endif
464 Условие в исходнике — if (ReturnField != nullptr)
466 Строка реализации — UBlueprint::GetGuidFromClassByFieldName<TFieldType>(TargetScope, MemberName, MemberGuid);
470 Альтернативная ветвь — else if (MemberGuid.IsValid())
472 Строка реализации — const FName RenamedMemberName = UBlueprint::GetFieldNameFromClassByGuid<TFieldType>(TargetScope, MemberGuid);
473 Условие в исходнике — if (RenamedMemberName != NAME_None)
475 Строка реализации — MemberName = RenamedMemberName;
476 Строка реализации — ReturnField = FindUFieldOrFProperty<TFieldType>(TargetScope, MemberName, EFieldIterationFlags::IncludeAll);
481 Альтернативная ветвь — else if (UPackage* TargetPackage = GetMemberParentPackage())
483 Строка реализации — ReturnField = ResolveUField<TFieldType>(FieldClass, TargetPackage, MemberName);
490 Альтернативная ветвь — else if (MemberName.ToString().EndsWith(HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX))
492 Строка реализации — ReturnField = ResolveUFunctionImpl<TFieldType>(MemberName);
493 Условие в исходнике — if (ReturnField != nullptr)
495 Строка реализации — UE_LOGF(LogBlueprint, Display, "Generic delegate signature ref (%ls). Explicitly setting it to: '%ls'. Make sure this is correct (there could be multiple native delegate types with this name).", *MemberName.ToString(), *ReturnField->GetPathName());
496 Строка реализации — MemberParent = ReturnField->GetOutermost();
501 Условие в исходнике — if (FProperty* Property = FFieldVariant(ReturnField).Get<FProperty>())
503 Директива препроцессора — #if WITH_EDITORONLY_DATA
505 Строка реализации — static const FName NAME_DeprecatedProperty = "DeprecatedProperty";
506 Строка реализации — bWasDeprecated = Property->HasAnyPropertyFlags(CPF_Deprecated) || Property->HasMetaData(NAME_DeprecatedProperty);
507 Директива препроцессора — #else
508 Строка реализации — bWasDeprecated = Property->HasAnyPropertyFlags(CPF_Deprecated);
509 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
512 Возвращает — return ReturnField;
```

<a id="sym-1339067"></a>

## FMemberReference::ResolveMemberImpl::__anon5cce08df0102

Source/Runtime/Engine/Private/MemberReference.cpp, строка 427 · function

```
TFieldType * FMemberReference::ResolveMemberImpl::__anon5cce08df0102()
```

Лямбда AST · строки 427–433

```
426 Захват лямбды — [this, TargetScope]
428 Если (UScriptStruct* SparseClassDataStruct = TargetScope->GetSparseClassDataStruct())
430   Возвращает FindUFieldOrFProperty<TFieldType>(SparseClassDataStruct, MemberName, EFieldIterationFlags::IncludeAll)
432 Возвращает nullptr
```

<a id="sym-1339068"></a>

## FMemberReference::ResolveMemberProperty

Source/Runtime/Engine/Private/MemberReference.cpp, строка 515 · function

```
FProperty * FMemberReference::ResolveMemberProperty(UClass * SelfScope,const bool bAlwaysFollowRedirects,FFieldClass * FieldClass) const
```

AST · строки 515–518

```
517 Возвращает ResolveMemberImpl<FProperty, FFieldClass>(SelfScope, FieldClass, bAlwaysFollowRedirects, FieldClass == FMulticastDelegateProperty::StaticClass())
```

<a id="sym-1339069"></a>

## FMemberReference::ResolveMemberFunction

Source/Runtime/Engine/Private/MemberReference.cpp, строка 520 · function

```
UFunction * FMemberReference::ResolveMemberFunction(UClass * SelfScope,const bool bAlwaysFollowRedirects) const
```

AST · строки 520–524

```
522 Объявляет — const bool bIsAUFunction = true;
523 Возвращает ResolveMemberImpl<UFunction, UClass>(SelfScope, UFunction::StaticClass(), bAlwaysFollowRedirects, bIsAUFunction)
```

<a id="sym-1339070"></a>

## FindRemappedFieldImpl

Source/Runtime/Engine/Private/MemberReference.cpp, строка 527 · function

```
TFieldType * FindRemappedFieldImpl(FName FieldClassOutermostName,FName FieldClassName,UClass * InitialScope,FName InitialName,bool bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect)
```

AST · строки 527–610

```
530 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FMemberReference::FindRemappedField"), STAT_LinkerLoad_FindRemappedField, STATGROUP_LoadTimeVerbose)
532 Ветка препроцессора — #if WITH_EDITOR
533   Вызывает FMemberReference::InitFieldRedirectMap()
537 Если (FindUFieldOrFProperty<TFieldType>(InitialScope, InitialName))
539   Возвращает nullptr
543 Объявляет — UClass* TestRemapClass = InitialScope;
544 Цикл с условием — while (TestRemapClass != nullptr)
546   Объявляет — UClass* SearchClass = TestRemapClass;
548   Объявляет — FName NewFieldName;
550   Объявляет — FCoreRedirectObjectName OldRedirectName = FCoreRedirectObjectName(InitialName, TestRemapClass->GetFName(), TestRemapClass->GetOutermost()->GetFName());
551   Объявляет — FCoreRedirectObjectName NewRedirectName = FCoreRedirects::GetRedirectedName(FCoreRedirects::GetFlagsForTypeName(FieldClassOutermostName, FieldClassName), OldRedirectName);
553   Если (NewRedirectName != OldRedirectName)
555     Записывает в NewFieldName значение NewRedirectName.ObjectName
557     Если (OldRedirectName.OuterName != NewRedirectName.OuterName)
560       Объявляет — FString ClassName = NewRedirectName.OuterName.ToString();
562       Если ( !NewRedirectName.PackageName.IsNone() )
565         Записывает в ClassName значение FString::Printf(TEXT("%s.%s"), *NewRedirectName.PackageName.ToString(), *NewRedirectName.OuterName.ToString())
566         Записывает в SearchClass значение (UClass*)StaticFindObject(UClass::StaticClass(), nullptr, *ClassName)
568       Иначе
570         Записывает в SearchClass значение FindFirstObject<UClass>(*ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Fatal, TEXT("FindRemappedFieldImpl"))
573       Если (!SearchClass)
575         Вызывает UE_LOGF(LogBlueprint, Log, "UK2Node:  Unable to find updated field name for '%ls' on unknown class '%ls'.", *InitialName.ToString(), *ClassName)
576         Возвращает nullptr
581   Если (NewFieldName != NAME_None)
584     Объявляет — TFieldType* NewField = FindUFieldOrFProperty<TFieldType>(SearchClass, NewFieldName);
585     Если (NewField != nullptr)
587       Если (bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect && TestRemapClass != InitialScope && !InitialScope->IsChildOf(SearchClass))
590         Вызывает UE_LOGF(LogBlueprint, Log, "UK2Node:  Unable to update field. Remapped field '%ls' in not owned by given scope. Scope: '%ls', Owner: '%ls'.", *InitialName.ToString(), *InitialScope->GetName(), *NewFieldName.ToString())
592       Иначе
594         Вызывает UE_LOGF(LogBlueprint, Log, "UK2Node:  Fixed up old field '%ls' to new name '%ls' on class '%ls'.", *InitialName.ToString(), *NewFieldName.ToString(), *SearchClass->GetName())
595         Возвращает NewField
598     Иначе
600       Вызывает UE_LOGF(LogBlueprint, Log, "UK2Node:  Unable to find updated field name for '%ls' on class '%ls'.", *InitialName.ToString(), *SearchClass->GetName())
603     Возвращает nullptr
606   Записывает в TestRemapClass значение TestRemapClass->GetSuperClass()
609 Возвращает nullptr
```

<a id="sym-1339071"></a>

## FMemberReference::FindRemappedField

Source/Runtime/Engine/Private/MemberReference.cpp, строка 612 · function

```
UField * FMemberReference::FindRemappedField(UClass * FieldClass,UClass * InitialScope,FName InitialName,bool bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect)
```

AST · строки 612–617

```
615 Возвращает FindRemappedFieldImpl<UField>(FieldClass->GetOutermost()->GetFName(), FieldClass->GetFName(), InitialScope, InitialName, bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect)
```

<a id="sym-1339072"></a>

## FMemberReference::FindRemappedField

Source/Runtime/Engine/Private/MemberReference.cpp, строка 619 · function

```
FField * FMemberReference::FindRemappedField(FFieldClass * FieldClass,UClass * InitialScope,FName InitialName,bool bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect)
```

AST · строки 619–624

```
622 Возвращает FindRemappedFieldImpl<FField>(GLongCoreUObjectPackageName, FieldClass->GetFName(), InitialScope, InitialName, bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect)
```

<a id="sym-1339073"></a>

## FMeshBatch::IsTranslucent

Source/Runtime/Engine/Private/MeshBatch.cpp, строка 7 · function

```
bool FMeshBatch::IsTranslucent(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 7–11

```
10 Возвращает IsTranslucentBlendMode(MaterialRenderProxy->GetIncompleteMaterialWithFallback(InFeatureLevel))
```

<a id="sym-1339074"></a>

## FMeshBatch::IsDecal

Source/Runtime/Engine/Private/MeshBatch.cpp, строка 13 · function

```
bool FMeshBatch::IsDecal(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 13–18

```
16 Объявляет — const FMaterial& Mat = MaterialRenderProxy->GetIncompleteMaterialWithFallback(InFeatureLevel);
17 Возвращает Mat.IsDeferredDecal()
```

<a id="sym-1339075"></a>

## FMeshBatch::IsDualBlend

Source/Runtime/Engine/Private/MeshBatch.cpp, строка 20 · function

```
bool FMeshBatch::IsDualBlend(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 20–24

```
22 Объявляет — const FMaterial& Mat = MaterialRenderProxy->GetIncompleteMaterialWithFallback(InFeatureLevel);
23 Возвращает Mat.IsDualBlendingEnabled()
```

<a id="sym-1339076"></a>

## FMeshBatch::UseForHairStrands

Source/Runtime/Engine/Private/MeshBatch.cpp, строка 26 · function

```
bool FMeshBatch::UseForHairStrands(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 26–35

```
28 Если (InFeatureLevel != ERHIFeatureLevel::SM5)
30   Возвращает false
33 Объявляет — const FMaterial& Mat = MaterialRenderProxy->GetIncompleteMaterialWithFallback(InFeatureLevel);
34 Возвращает IsCompatibleWithHairStrands(&Mat, InFeatureLevel)
```

<a id="sym-1339077"></a>

## FMeshBatch::IsMasked

Source/Runtime/Engine/Private/MeshBatch.cpp, строка 37 · function

```
bool FMeshBatch::IsMasked(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 37–41

```
40 Возвращает MaterialRenderProxy->GetIncompleteMaterialWithFallback(InFeatureLevel).IsMasked()
```

<a id="sym-1339078"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/MeshBudgetProjectSettings.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshBudget)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1339079"></a>

## FMeshBudgetProjectSettingsUtils::SetLodGroupForStaticMesh

Source/Runtime/Engine/Private/MeshBudgetProjectSettings.cpp, строка 18 · function

```
void FMeshBudgetProjectSettingsUtils::SetLodGroupForStaticMesh(UStaticMesh * StaticMesh)
```

AST · строки 18–76

```
21 Объявляет — static bool bProjectSettingsValidated = false;
23 Объявляет — const UMeshBudgetProjectSettings* MeshBudgetProjectSettings = GetDefault<UMeshBudgetProjectSettings>();
24 Если (!MeshBudgetProjectSettings || !MeshBudgetProjectSettings->bEnableStaticMeshBudget)
26   Завершает вызов без значения
29 Объявляет — const ITargetPlatform* Platform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
30 Вызывает check(Platform)
31 Объявляет — TArray<FName> LodGroupNames;
32 Вызывает Platform->GetStaticMeshLODSettings().GetLODGroupNames(LodGroupNames)
34 Если (StaticMesh->GetLODGroup() != NAME_None)
36   Если (LodGroupNames.Contains(StaticMesh->GetLODGroup()))
39     Завершает вызов без значения
44 Объявляет — const double AssetExtent = StaticMesh->GetBoundingBox().GetExtent().Size();
45 Объявляет — FName ValidBudgetName = NAME_None;
46 Объявляет — double MaxMinimumExtentAssign = -1.0;
47 Перебор — for (const FStaticMeshBudgetInfo& MeshBudgetInfo : MeshBudgetProjectSettings->StaticMeshBudgetInfos)
49   Если (!LodGroupNames.Contains(MeshBudgetInfo.LodGroupName))
51     Если (!bProjectSettingsValidated)
53       Вызывает UE_LOGF(LogMeshBudget, Warning, "MeshBudgetProjectSettings MeshBudgetInfo [%ls] LOD group name do not exist add it to the ini file. Skipping this budget... ", *MeshBudgetInfo.LodGroupName.ToString())
56     Переходит к следующей итерации — continue;
59   Если (MaxMinimumExtentAssign < MeshBudgetInfo.MinimumExtent && AssetExtent >= MeshBudgetInfo.MinimumExtent)
61     Записывает в ValidBudgetName значение MeshBudgetInfo.LodGroupName
62     Записывает в MaxMinimumExtentAssign значение MeshBudgetInfo.MinimumExtent
66 Если (ValidBudgetName != NAME_None)
68   Вызывает StaticMesh->SetLODGroup(ValidBudgetName, false, false)
70 Иначе
70   Если (!bProjectSettingsValidated)
72     Вызывает UE_LOGF(LogMeshBudget, Error, "MeshBudgetProjectSettings Cannot assign any lod group to static mesh, the budget data is not configure properly in the project settings. ")
75 Записывает в bProjectSettingsValidated значение true
```

<a id="sym-1339080"></a>

## CardRepresentationCookStats::__anon574da7520102

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 42 · function

```
CardRepresentationCookStats::__anon574da7520102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Вызывает UsageStats.LogStats(AddStat, TEXT("CardRepresentation.Usage"), TEXT(""))
```

<a id="sym-1339081"></a>

## CreateCardRepresentationTask

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 84 · prototype

```
FAsyncCardRepresentationTask * CreateCardRepresentationTask(const FString & InDDCKey,UStaticMesh * Mesh,UStaticMesh * GenerateSource,FDistanceFieldVolumeData * DistanceFieldData,int32 MaxLumenMeshCards,bool bGenerateDistanceFieldAsIfTwoSided,FSourceMeshDataForDerivedDataTask && OptionalSourceMeshData,TArray<FSignedDistanceFieldBuildPartData> && OptionalPartData,FCardRepresentationData & OutRenderData)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339093)

<a id="sym-1339082"></a>

## MeshCardRepresentation::GetMinDensity

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 95 · function

```
float MeshCardRepresentation::GetMinDensity()
```

AST · строки 95–98

```
97 Возвращает FMath::Clamp(CVarCardRepresentationMinDensity.GetValueOnAnyThread(), 0.0f, 1.0f)
```

<a id="sym-1339083"></a>

## MeshCardRepresentation::GetNormalTreshold

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 100 · function

```
float MeshCardRepresentation::GetNormalTreshold()
```

AST · строки 100–103

```
102 Возвращает FMath::Clamp(CVarCardRepresentationNormalTreshold.GetValueOnAnyThread(), 0.0f, 1.0f)
```

<a id="sym-1339084"></a>

## MeshCardRepresentation::IsDebugMode

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 105 · function

```
bool MeshCardRepresentation::IsDebugMode()
```

AST · строки 105–112

```
107 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
108   Возвращает CVarCardRepresentationDebug.GetValueOnAnyThread() != 0
109   Ветка препроцессора — #else
110     Возвращает false
```

<a id="sym-1339085"></a>

## MeshCardRepresentation::GetDebugSurfelDirection

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 114 · function

```
int32 MeshCardRepresentation::GetDebugSurfelDirection()
```

AST · строки 114–117

```
116 Возвращает FMath::Clamp(CVarCardRepresentationDebugSurfelDirection.GetValueOnAnyThread(), -1, 5)
```

<a id="sym-1339086"></a>

## MeshCardRepresentation::GetAxisAlignedDirection

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 119 · function

```
FVector3f MeshCardRepresentation::GetAxisAlignedDirection(uint32 AxisAlignedDirectionIndex)
```

AST · строки 119–126

```
121 Объявляет — const uint32 AxisIndex = AxisAlignedDirectionIndex / 2;
123 Объявляет — FVector3f Direction(0.0f, 0.0f, 0.0f);
124 Записывает в Direction[AxisIndex] значение AxisAlignedDirectionIndex & 1 ? 1.0f : -1.0f
125 Возвращает Direction
```

<a id="sym-1339087"></a>

## MeshCardRepresentation::GetAxisAlignedDirectionIndex

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 128 · function

```
int32 MeshCardRepresentation::GetAxisAlignedDirectionIndex(const FVector3f & Direction)
```

AST · строки 128–148

```
130 Объявляет — const FVector3f DirectionAbs = Direction.GetAbs();
132 Если (DirectionAbs == FVector3f::XAxisVector)
134   Возвращает Direction.X > 0.0f ? 1 : 0
136 Иначе
136   Если (DirectionAbs == FVector3f::YAxisVector)
138     Возвращает Direction.Y > 0.0f ? 3 : 2
140   Иначе
140     Если (DirectionAbs == FVector3f::ZAxisVector)
142       Возвращает Direction.Z > 0.0f ? 5 : 4
144     Иначе
146       Возвращает INDEX_NONE
```

<a id="sym-1339088"></a>

## MeshCardRepresentation::SetCardsFromBounds

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 150 · function

```
void MeshCardRepresentation::SetCardsFromBounds(FMeshCardsBuildData & CardData,ELumenCardDilationMode DilationMode,bool bCardCoversHalfBounds)
```

AST · строки 150–188

```
152 Вызывает CardData.CardBuildData.SetNum(6)
154 Объявляет — const FVector3f MeshCenter(CardData.Bounds.GetCenter());
155 Объявляет — const FVector3f MeshExtent(CardData.Bounds.GetExtent());
156 Объявляет — const float CardZOffset = 5.f;
158 Цикл — for (uint32 DirectionIndex = 0; DirectionIndex < 6u; ++DirectionIndex)
160   Объявляет — FLumenCardOBBf OBB;
162   Записывает в OBB.AxisZ значение GetAxisAlignedDirection(DirectionIndex)
163   Вызывает OBB.AxisZ.FindBestAxisVectors(OBB.AxisX, OBB.AxisY)
164   Записывает в OBB.AxisX значение FVector3f::CrossProduct(OBB.AxisZ, OBB.AxisY)
165   Вызывает OBB.AxisX.Normalize()
168   Записывает в OBB.Extent.X значение FMath::Abs(OBB.AxisX.Dot(MeshExtent))
169   Записывает в OBB.Extent.Y значение FMath::Abs(OBB.AxisY.Dot(MeshExtent))
170   Записывает в OBB.Extent.Z значение FMath::Abs(OBB.AxisZ.Dot(MeshExtent))
172   Если (bCardCoversHalfBounds)
175     Записывает в OBB.Extent.Z значение OBB.Extent.Z * 0.5f + CardZOffset
176     Записывает в OBB.Origin значение MeshCenter + OBB.Extent.Z * OBB.AxisZ
178   Иначе
180     Обновляет OBB.Extent.Z операцией += с CardZOffset
181     Записывает в OBB.Origin значение MeshCenter + CardZOffset * OBB.AxisZ
184   Записывает в CardData.CardBuildData[DirectionIndex].OBB значение OBB
185   Записывает в CardData.CardBuildData[DirectionIndex].AxisAlignedDirectionIndex значение DirectionIndex
186   Записывает в CardData.CardBuildData[DirectionIndex].DilationMode значение DilationMode
```

<a id="sym-1339089"></a>

## AppendMeshCardConstantsToClassSchema

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 197 · function

```
void AppendMeshCardConstantsToClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 197–208

```
199 Объявляет — const float MinDensity = MeshCardRepresentation::GetMinDensity();
200 Объявляет — const float NormalTreshold = MeshCardRepresentation::GetNormalTreshold();
201 Объявляет — uint8 DebugMode = MeshCardRepresentation::IsDebugMode() ? 1 : 0;
202 Объявляет — FStringView VersionString(CARDREPRESENTATION_DERIVEDDATA_VER);
204 Вызывает Context.Update(&MinDensity, sizeof(MinDensity))
205 Вызывает Context.Update(&NormalTreshold, sizeof(NormalTreshold))
206 Вызывает Context.Update(&DebugMode, sizeof(DebugMode))
207 Вызывает Context.Update(VersionString.GetData(), VersionString.Len() * sizeof(VersionString[0]))
```

<a id="sym-1339090"></a>

## BuildCardRepresentationDerivedDataKey

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 210 · function

```
FString BuildCardRepresentationDerivedDataKey(const FString & InMeshKey,int32 MaxLumenMeshCards)
```

AST · строки 210–222

```
212 Объявляет — const float MinDensity = MeshCardRepresentation::GetMinDensity();
213 Объявляет — const float NormalTreshold = MeshCardRepresentation::GetNormalTreshold();
214 Объявляет — const bool bDebugMode = MeshCardRepresentation::IsDebugMode();
216 Объявляет — static UE::DerivedData::FCacheBucket LegacyBucket(TEXTVIEW("LegacyCARD"), TEXTVIEW("CardRepresentation"));
217 Возвращает FDerivedDataCacheInterface::BuildCacheKey( TEXT("CARD"), *FString::Printf(TEXT("%s_%s%s%.3f_%.3f_%d"), *InMeshKey, CARDREPRESENTATION_DERIVEDDATA_VER, bDebugMode ? TEXT("_DEBUG_") : TEXT(""), MinDensity, NormalTreshold, MaxLumenMeshCards), TEXT(""))
```

<a id="sym-1339091"></a>

## BuildSignedDistanceFieldBuildSectionData

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 224 · prototype

```
void BuildSignedDistanceFieldBuildSectionData(const FMeshSectionInfoMap & SectionInfoMap,uint32 LODIndex,const TArray<FStaticMaterial> & StaticMaterials,const TArray<int32> & MaterialRemap,const FStaticMeshRenderData & RenderData,TArray<FSignedDistanceFieldBuildSectionData> & OutData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 345](symbols-1340.md#sym-1339093)

<a id="sym-1339092"></a>

## BeginCacheMeshCardRepresentationInternal

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 232 · function

```
FAsyncCardRepresentationTask * BeginCacheMeshCardRepresentationInternal(UStaticMesh * StaticMeshAsset,FStaticMeshRenderData & RenderData,const FString & DistanceFieldKey,FSourceMeshDataForDerivedDataTask && OptionalSourceMeshData,TArray<FSignedDistanceFieldBuildPartData> && OptionalPartData,FDistanceFieldVolumeData * DistanceFieldData=nullptr)
```

AST · строки 232–293

```
240 Объявляет — static const auto CVarCards = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MeshCardRepresentation"));
242 Объявляет — FAsyncCardRepresentationTask* NewTask = nullptr;
244 Если (CVarCards->GetValueOnAnyThread() != 0)
246   Если (RenderData.LODResources.IsValidIndex(0))
248     Если (!RenderData.LODResources[0].CardRepresentationData)
250       Записывает в RenderData.LODResources[0].CardRepresentationData значение new FCardRepresentationData()
254     Если (&RenderData == StaticMeshAsset->GetRenderData())
256       Объявляет — const FStaticMeshSourceModel& SourceModel = StaticMeshAsset->GetSourceModel(0);
257       Объявляет — const FMeshBuildSettings& BuildSettings = SourceModel.BuildSettings;
258       Объявляет — FString Key = BuildCardRepresentationDerivedDataKey(DistanceFieldKey, BuildSettings.MaxLumenMeshCards);
261       Если (SourceModel.GetMeshDescriptionBulkData())
263         Обновляет Key операцией += с SourceModel.GetMeshDescriptionBulkData()->GetUnversionedIdString()
266       Объявляет — UStaticMesh* MeshToGenerateFrom = StaticMeshAsset;
268       Записывает в NewTask значение CreateCardRepresentationTask( Key, StaticMeshAsset, MeshToGenerateFrom, DistanceFieldData, BuildSettings.MaxLumenMeshCards, BuildSettings.bGenerateDistanceFieldAsIfTwoSided, MoveTemp(OptionalSourceMeshData), MoveTemp(OptionalPartData), *RenderData.LODResources[0].CardRepresentationData)
279     Иначе
283       Объявляет — FCardRepresentationData* BaseCardRepresentationData = StaticMeshAsset->GetRenderData()->LODResources[0].CardRepresentationData;
284       Если (BaseCardRepresentationData)
286         Записывает в *RenderData.LODResources[0].CardRepresentationData значение *BaseCardRepresentationData
292 Возвращает NewTask
```

<a id="sym-1339093"></a>

## CreateCardRepresentationTask

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 295 · function

```
FAsyncCardRepresentationTask * CreateCardRepresentationTask(const FString & InDDCKey,UStaticMesh * Mesh,UStaticMesh * GenerateSource,FDistanceFieldVolumeData * DistanceFieldData,int32 MaxLumenMeshCards,bool bGenerateDistanceFieldAsIfTwoSided,FSourceMeshDataForDerivedDataTask && OptionalSourceMeshData,TArray<FSignedDistanceFieldBuildPartData> && OptionalPartData,FCardRepresentationData & OutRenderData)
```

AST с фрагментами · строки 295–412

```
306 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationData::CacheDerivedData)
308 Объявляет — TArray<uint8> DerivedData;
310 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = CardRepresentationCookStats::UsageStats.TimeSyncWork())
310 Операция — ;
312 Если (!MeshCardRepresentation::IsDebugMode() && GetDerivedDataCacheRef().GetSynchronous(*InDDCKey, DerivedData, Mesh->GetPathName()))
314   Вызывает COOK_STAT(Timer.AddHit(DerivedData.Num()))
315   Объявляет — FMemoryReader Ar(DerivedData, /*bIsPersistent=*/ true);
316   Операция — Ar << OutRenderData
318   Если (Ar.IsError())
320     Вызывает UE_LOGF(LogStaticMesh, Error, "Error while deserializing Mesh Card derived data for %ls from DDC (key %ls)", *Mesh->GetPathName(), *InDDCKey)
323 Иначе
325   Вызывает check(Mesh && GenerateSource)
330   Объявляет — IMeshBuilderModule& MeshBuilderModule = IMeshBuilderModule::GetForPlatform(GetTargetPlatformManagerRef().GetRunningTargetPlatform());
333   Вызывает COOK_STAT(Timer.TrackCyclesOnly())
334   Объявляет — FAsyncCardRepresentationTask* NewTask = new FAsyncCardRepresentationTask;
335   Записывает в NewTask->DDCKey значение InDDCKey
336   Записывает в NewTask->StaticMesh значение Mesh
337   Записывает в NewTask->GenerateSource значение GenerateSource
338   Записывает в NewTask->DistanceFieldData значение DistanceFieldData
339   Записывает в NewTask->GeneratedCardRepresentation значение new FCardRepresentationData()
340   Записывает в NewTask->MaxLumenMeshCards значение MaxLumenMeshCards
341   Записывает в NewTask->bGenerateDistanceFieldAsIfTwoSided значение bGenerateDistanceFieldAsIfTwoSided
343   Объявляет — const uint32 LODIndex = 0;
345   Вызывает BuildSignedDistanceFieldBuildSectionData(Mesh->GetSectionInfoMap(), LODIndex, Mesh->GetStaticMaterials(), {}, *Mesh->GetRenderData(), NewTask->SectionData)
347   Если (!OptionalPartData.IsEmpty())
349     Записывает в NewTask->PartData значение MoveTemp(OptionalPartData)
351   Иначе
351     Если (Mesh->IsNaniteAssembly())
353       Объявляет — const TArray<TObjectPtr<UStaticMesh>>& PartReferences = Mesh->GetCachedNaniteAssemblyReferences();
354       Объявляет — const int32 NumParts = PartReferences.Num();
356       Объявляет — TArray<FSignedDistanceFieldBuildPartData> PartDatas;
357       Вызывает PartDatas.SetNum(NumParts)
359       Цикл — for (int32 PartIndex = 0; PartIndex < NumParts; ++PartIndex)
361         Объявляет — const TObjectPtr<UStaticMesh>& Ref = PartReferences[PartIndex];
363         Если (Ref)
365           Объявляет — FSignedDistanceFieldBuildPartData& PartData = PartDatas[PartIndex];
367           Объявляет — const FMeshSectionInfoMap& SectionInfoMap = Ref->GetSectionInfoMap();
368           Объявляет — const TArray<FStaticMaterial>& StaticMaterials = Mesh->GetStaticMaterials();
369           Объявляет — const TArray<int32>& MaterialRemap = Mesh->GetNaniteSettings().NaniteAssemblyData.Parts[PartIndex].MaterialRemap;
371           Вызывает BuildSignedDistanceFieldBuildSectionData(SectionInfoMap, LODIndex, StaticMaterials, MaterialRemap, *Mesh->GetRenderData(), PartData.SectionData)
373           Объявляет — FSourceMeshDataForDerivedDataTask& SourceMeshData = PartData.SourceMeshData;
375           Если (!MeshBuilderModule.BuildMeshVertexPositions(Ref, SourceMeshData.TriangleIndices, SourceMeshData.VertexPositions, SourceMeshData.Sections))
377             Вызывает UE_LOGF(LogStaticMesh, Error, "Failed to build static mesh. See previous line(s) for details.")
380         Иначе
382           Вызывает UE_LOGF(LogStaticMesh, Warning, "Nanite Assembly doesn't have a valid part reference. See previous line(s) for details.")
386       Записывает в NewTask->PartData значение PartDatas
390   Если (OptionalSourceMeshData.IsValid())
392     Записывает в NewTask->SourceMeshData значение MoveTemp(OptionalSourceMeshData)
394   Иначе
394     Если (Mesh->IsNaniteEnabled())
396       Если (!MeshBuilderModule.BuildMeshVertexPositions(Mesh, NewTask->SourceMeshData.TriangleIndices, NewTask->SourceMeshData.VertexPositions, NewTask->SourceMeshData.Sections))
398         Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
400           Операция — delete NewTask
401           Возвращает nullptr
404         Вызывает UE_LOGF(LogStaticMesh, Error, "Failed to build static mesh. See previous line(s) for details.")
408   Возвращает NewTask
411 Возвращает nullptr
```

<a id="sym-1339094"></a>

## BeginCacheMeshCardRepresentation

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 414 · function

```
void BeginCacheMeshCardRepresentation(UStaticMesh * StaticMeshAsset,FStaticMeshRenderData & RenderData,const FString & DistanceFieldKey,FSourceMeshDataForDerivedDataTask && OptionalSourceMeshData,TArray<FSignedDistanceFieldBuildPartData> && OptionalPartData)
```

AST · строки 414–427

```
421 Объявляет — FAsyncCardRepresentationTask* NewTask = BeginCacheMeshCardRepresentationInternal(StaticMeshAsset, RenderData, DistanceFieldKey, MoveTemp(OptionalSourceMeshData), MoveTemp(OptionalPartData));
423 Если (NewTask)
425   Вызывает GCardRepresentationAsyncQueue->AddTask(NewTask)
```

<a id="sym-1339095"></a>

## FCardRepresentationData::CacheDerivedData

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 429 · function

```
void FCardRepresentationData::CacheDerivedData(const FString & InDDCKey,UStaticMesh * Mesh,UStaticMesh * GenerateSource,int32 MaxLumenMeshCards,bool bGenerateDistanceFieldAsIfTwoSided,FSourceMeshDataForDerivedDataTask && OptionalSourceMeshData,TArray<FSignedDistanceFieldBuildPartData> && OptionalPartData)
```

AST · строки 429–444

```
438 Объявляет — FAsyncCardRepresentationTask* NewTask = CreateCardRepresentationTask(InDDCKey, Mesh, GenerateSource, nullptr, MaxLumenMeshCards, bGenerateDistanceFieldAsIfTwoSided, MoveTemp(OptionalSourceMeshData), MoveTemp(OptionalPartData), *this);
440 Если (NewTask)
442   Вызывает GCardRepresentationAsyncQueue->AddTask(NewTask)
```

<a id="sym-1339096"></a>

## FMeshCardsBuildData::FitToNewBounds

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 448 · function

```
void FMeshCardsBuildData::FitToNewBounds(const FBox & NewBounds)
```

AST · строки 448–467

```
450 Объявляет — const FVector OldOrigin = Bounds.GetCenter();
451 Объявляет — const FVector OldExtent = Bounds.GetExtent();
452 Объявляет — const FVector NewOrigin = NewBounds.GetCenter();
454 Объявляет — const FVector NewExtent = FVector::Max(NewBounds.GetExtent() + 1.0, FVector::OneVector);
456 Объявляет — const FVector3f OldToNewScale(NewExtent / OldExtent);
458 Перебор — for (FLumenCardBuildData& Card : CardBuildData)
460   Объявляет — const FVector3f CardSpaceScale = Card.OBB.RotateLocalToCard(OldToNewScale).GetAbs();
462   Обновляет Card.OBB.Extent операцией *= с CardSpaceScale
463   Записывает в Card.OBB.Origin значение (Card.OBB.Origin - FVector3f(OldOrigin)) * OldToNewScale + FVector3f(NewOrigin)
466 Записывает в Bounds значение FBox(NewOrigin - NewExtent, NewOrigin + NewExtent)
```

<a id="sym-1339097"></a>

## FCardRepresentationAsyncQueue::FCardRepresentationAsyncQueue

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 477 · function

```
FCardRepresentationAsyncQueue::FCardRepresentationAsyncQueue()
```

AST · строки 477–499

```
478 Инициализирует — : Notification(MakeUnique<FAsyncCompilationNotification>(GetAssetNameFormat()))
480 Ветка препроцессора — #if WITH_EDITOR
481   Записывает в MeshUtilities значение NULL
483   Объявляет — const int32 MaxConcurrency = -1;
485   Объявляет — FQueuedThreadPool* InnerThreadPool = FAssetCompilingManager::Get().GetThreadPool();
486   Ветка препроцессора — #else
487     Объявляет — const int32 MaxConcurrency = 1;
488     Объявляет — FQueuedThreadPool* InnerThreadPool = GThreadPool;
491 Если (InnerThreadPool != nullptr)
493   Записывает в ThreadPool значение MakeUnique<FQueuedThreadPoolWrapper>(InnerThreadPool, MaxConcurrency, [](EQueuedWorkPriority) { return EQueuedWorkPriority::Lowest; })
496 Вызывает FAssetCompilingManager::Get().RegisterManager(this)
498 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddRaw(this, &FCardRepresentationAsyncQueue::OnPostReachabilityAnalysis)
```

<a id="sym-1339098"></a>

## FCardRepresentationAsyncQueue::FCardRepresentationAsyncQueue::__anon574da7520202

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 493 · function

```
FCardRepresentationAsyncQueue::FCardRepresentationAsyncQueue::__anon574da7520202(EQueuedWorkPriority)
```

Лямбда AST · строки 493–493

```
493 Захват лямбды — []
493 Возвращает EQueuedWorkPriority::Lowest
```

<a id="sym-1339099"></a>

## FCardRepresentationAsyncQueue::~FCardRepresentationAsyncQueue

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 501 · function

```
FCardRepresentationAsyncQueue::~FCardRepresentationAsyncQueue()
```

AST · строки 501–505

```
503 Вызывает FAssetCompilingManager::Get().UnregisterManager(this)
504 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
```

<a id="sym-1339100"></a>

## FCardRepresentationAsyncQueue::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 507 · function

```
void FCardRepresentationAsyncQueue::OnPostReachabilityAnalysis()
```

AST · строки 507–512

```
509 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::CancelUnreachableMeshes)
511 Вызывает CancelAndDeleteTaskByPredicate([this](FAsyncCardRepresentationTask* Task) { return IsTaskInvalid(Task); })
```

<a id="sym-1339101"></a>

## FCardRepresentationAsyncQueue::OnPostReachabilityAnalysis::__anon574da7520302

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 511 · function

```
FCardRepresentationAsyncQueue::OnPostReachabilityAnalysis::__anon574da7520302(FAsyncCardRepresentationTask* Task)
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — [this]
511 Возвращает IsTaskInvalid(Task)
```

<a id="sym-1339102"></a>

## FAsyncCardRepresentationTaskWorker::DoWork

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 513 · function

```
void FAsyncCardRepresentationTaskWorker::DoWork()
```

Передаёт управление GCardRepresentationAsyncQueue->Build с аргументами &Task. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает GCardRepresentationAsyncQueue->Build(&Task)
```

<a id="sym-1339103"></a>

## FCardRepresentationAsyncQueue::GetStaticAssetTypeName

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 518 · function

```
FName FCardRepresentationAsyncQueue::GetStaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "UE-MeshCard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает TEXT("UE-MeshCard")
```

<a id="sym-1339104"></a>

## FCardRepresentationAsyncQueue::GetAssetTypeName

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 523 · function

```
FName FCardRepresentationAsyncQueue::GetAssetTypeName() const
```

Возвращает результат GetStaticAssetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает GetStaticAssetTypeName()
```

<a id="sym-1339105"></a>

## FCardRepresentationAsyncQueue::GetAssetNameFormat

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 528 · function

```
FTextFormat FCardRepresentationAsyncQueue::GetAssetNameFormat() const
```

AST · строки 528–531

```
530 Возвращает LOCTEXT("MeshCardNameFormat", "{0}|plural(one=Mesh Card,other=Mesh Cards)")
```

<a id="sym-1339106"></a>

## FCardRepresentationAsyncQueue::GetDependentTypeNames

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 533 · function

```
TArrayView<FName> FCardRepresentationAsyncQueue::GetDependentTypeNames() const
```

AST · строки 533–537

```
535 Объявляет — static FName DependentTypeNames[] = { FDistanceFieldAsyncQueue::GetStaticAssetTypeName() };
536 Возвращает TArrayView<FName>(DependentTypeNames)
```

<a id="sym-1339107"></a>

## FCardRepresentationAsyncQueue::GetNumRemainingAssets

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 539 · function

```
int32 FCardRepresentationAsyncQueue::GetNumRemainingAssets() const
```

Возвращает результат GetNumOutstandingTasks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает GetNumOutstandingTasks()
```

<a id="sym-1339108"></a>

## FCardRepresentationAsyncQueue::FinishAllCompilation

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 544 · function

```
void FCardRepresentationAsyncQueue::FinishAllCompilation()
```

Передаёт управление BlockUntilAllBuildsComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает BlockUntilAllBuildsComplete()
```

<a id="sym-1339109"></a>

## FCardRepresentationAsyncQueue::IsTaskInvalid

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 549 · function

```
bool FCardRepresentationAsyncQueue::IsTaskInvalid(FAsyncCardRepresentationTask * Task) const
```

AST · строки 549–552

```
551 Возвращает (Task->StaticMesh && Task->StaticMesh->IsUnreachable()) || (Task->GenerateSource && Task->GenerateSource->IsUnreachable())
```

<a id="sym-1339110"></a>

## FCardRepresentationAsyncQueue::CancelAndDeleteTaskByPredicate

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 554 · function

```
void FCardRepresentationAsyncQueue::CancelAndDeleteTaskByPredicate(TFunctionRef<bool (FAsyncCardRepresentationTask *)> InShouldCancelPredicate)
```

AST · строки 554–586

```
556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::CancelAndDeleteTaskByPredicate)
558 Объявляет — FScopeLock Lock(&CriticalSection);
560 Если (ReferencedTasks.Num() || PendingTasks.Num() || CompletedTasks.Num())
562   Объявляет — TSet<FAsyncCardRepresentationTask*> Removed;
564   Объявляет — auto RemoveByPredicate = [&InShouldCancelPredicate, &Removed](TSet<FAsyncCardRepresentationTask*>& Tasks) { for (auto It = Tasks.CreateIterator(); It; ++It) { FAsyncCardRepresentationTask* Task = *It; if (InShouldCancelPredicate(Task)) { Removed.Add(Task); It.RemoveCurrent(); } } };
578   Вызывает RemoveByPredicate(PendingTasks)
579   Вызывает RemoveByPredicate(ReferencedTasks)
580   Вызывает RemoveByPredicate(CompletedTasks)
582   Вызывает Lock.Unlock()
584   Вызывает CancelAndDeleteTask(Removed)
```

<a id="sym-1339111"></a>

## FCardRepresentationAsyncQueue::CancelAndDeleteTaskByPredicate::__anon574da7520402

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 566 · function

```
FCardRepresentationAsyncQueue::CancelAndDeleteTaskByPredicate::__anon574da7520402(TSet<FAsyncCardRepresentationTask*>& Tasks)
```

Лямбда AST · строки 566–576

```
565 Захват лямбды — [&InShouldCancelPredicate, &Removed]
567 Цикл — for (auto It = Tasks.CreateIterator(); It; ++It)
569   Объявляет — FAsyncCardRepresentationTask* Task = *It;
570   Если (InShouldCancelPredicate(Task))
572     Вызывает Removed.Add(Task)
573     Вызывает It.RemoveCurrent()
```

<a id="sym-1339112"></a>

## FCardRepresentationAsyncQueue::CancelAndDeleteTask

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 588 · function

```
void FCardRepresentationAsyncQueue::CancelAndDeleteTask(const TSet<FAsyncCardRepresentationTask * > & Tasks)
```

AST · строки 588–630

```
590 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::CancelAndDeleteTask)
594 Перебор — for (FAsyncCardRepresentationTask* Task : Tasks)
596   Если (Task->AsyncTask)
598     Вызывает Task->AsyncTask->Cancel()
602 Перебор — for (FAsyncCardRepresentationTask* Task : Tasks)
604   Если (Task->AsyncTask)
606     Вызывает Task->AsyncTask->EnsureCompletion()
607     Вызывает Task->AsyncTask.Reset()
611 Перебор — for (FAsyncCardRepresentationTask* Task : Tasks)
613   Если (Task->GeneratedCardRepresentation != nullptr)
616     Вызывает BeginCleanup(Task->GeneratedCardRepresentation)
619   Ветка препроцессора — #if DO_GUARD_SLOW
621     Объявляет — FScopeLock Lock(&CriticalSection);
622     Вызывает check(!PendingTasks.Contains(Task))
623     Вызывает check(!ReferencedTasks.Contains(Task))
624     Вызывает check(!CompletedTasks.Contains(Task))
628   Операция — delete Task
```

<a id="sym-1339113"></a>

## FCardRepresentationAsyncQueue::StartBackgroundTask

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 632 · function

```
void FCardRepresentationAsyncQueue::StartBackgroundTask(FAsyncCardRepresentationTask * Task)
```

AST · строки 632–650

```
634 Вызывает check(Task->AsyncTask == nullptr)
636 Объявляет — int64 RequiredMemory = -1;
638 Ветка препроцессора — #if WITH_EDITOR
639   Если (CVarMeshCardRepresentationEstimate.GetValueOnAnyThread())
640     Если (!MeshUtilities)
642       Вызывает FPlatformAtomics::InterlockedCompareExchangePointer((void**)&MeshUtilities, &FModuleManager::Get().LoadModuleChecked<IMeshUtilities>(TEXT("MeshUtilities")), nullptr)
644     Записывает в RequiredMemory значение MeshUtilities->MemoryForGenerateMeshCardRepresentation(Task->SourceMeshData.GetNumIndices())
648 Записывает в Task->AsyncTask значение MakeUnique<FAsyncTask<FAsyncCardRepresentationTaskWorker>>(*Task)
649 Вызывает Task->AsyncTask->StartBackgroundTask(ThreadPool.Get(), EQueuedWorkPriority::Lowest, EQueuedWorkFlags::DoNotRunInsideBusyWait, RequiredMemory, TEXT("Card"))
```

<a id="sym-1339114"></a>

## FCardRepresentationAsyncQueue::RunImmediateTask

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 652 · function

```
void FCardRepresentationAsyncQueue::RunImmediateTask(FAsyncCardRepresentationTask * Task)
```

AST · строки 652–667

```
654 Ветка препроцессора — #if WITH_EDITOR
655   Если (!MeshUtilities)
657     Вызывает FPlatformAtomics::InterlockedCompareExchangePointer((void**)&MeshUtilities, &FModuleManager::Get().LoadModuleChecked<IMeshUtilities>(TEXT("MeshUtilities")), nullptr)
660   Вызывает Build(Task)
663   Объявляет — FScopeLock Lock(&CriticalSection);
664   Вызывает ReferencedTasks.Add(Task)
665   Вызывает CompletedTasks.Add(Task)
```

<a id="sym-1339115"></a>

## FCardRepresentationAsyncQueue::ProcessPendingTasks

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 669 · function

```
void FCardRepresentationAsyncQueue::ProcessPendingTasks()
```

AST · строки 669–685

```
671 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::ProcessPendingTasks)
673 Объявляет — FScopeLock Lock(&CriticalSection);
675 Цикл — for (auto It = PendingTasks.CreateIterator(); It; ++It)
677   Объявляет — FAsyncCardRepresentationTask* Task = *It;
678   Если (Task->GenerateSource == nullptr || Task->GenerateSource->IsCompiling() == false)
681     Вызывает StartBackgroundTask(Task)
682     Вызывает It.RemoveCurrent()
```

<a id="sym-1339116"></a>

## FCardRepresentationAsyncQueue::ProcessPendingTasksForMesh

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 687 · function

```
void FCardRepresentationAsyncQueue::ProcessPendingTasksForMesh(const UStaticMesh * InStaticMesh)
```

AST · строки 687–703

```
689 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::ProcessPendingTasksForMesh)
691 Объявляет — FScopeLock Lock(&CriticalSection);
693 Цикл — for (auto It = PendingTasks.CreateIterator(); It; ++It)
695   Объявляет — FAsyncCardRepresentationTask* Task = *It;
696   Если ((Task->StaticMesh == InStaticMesh || Task->GenerateSource == InStaticMesh) && (Task->GenerateSource == nullptr || Task->GenerateSource->IsCompiling() == false))
699     Вызывает StartBackgroundTask(Task)
700     Вызывает It.RemoveCurrent()
```

<a id="sym-1339117"></a>

## FCardRepresentationAsyncQueue::AddTask

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 705 · function

```
void FCardRepresentationAsyncQueue::AddTask(FAsyncCardRepresentationTask * Task)
```

AST · строки 705–749

```
707 Ветка препроцессора — #if WITH_EDITOR
710   Если (IsTaskInvalid(Task))
712     Вызывает CancelAndDeleteTask({ Task })
713     Завершает вызов без значения
716   Если (!MeshUtilities)
718     Вызывает FPlatformAtomics::InterlockedCompareExchangePointer((void**)&MeshUtilities, &FModuleManager::Get().LoadModuleChecked<IMeshUtilities>(TEXT("MeshUtilities")), nullptr)
721   Объявляет — const bool bUseAsyncBuild = GUseAsyncCardRepresentationBuildQueue || !IsInGameThread();
722   Объявляет — const bool bIsCompiling = Task->GenerateSource->IsCompiling();
725   Объявляет — FScopeLock Lock(&CriticalSection);
726   Вызывает check(!CompletedTasks.Contains(Task))
727   Вызывает ReferencedTasks.Add(Task)
730   Если (bIsCompiling)
732     Вызывает PendingTasks.Add(Task)
734   Иначе
734     Если (bUseAsyncBuild)
738       Вызывает StartBackgroundTask(Task)
742   Если (!bIsCompiling && !bUseAsyncBuild)
744     Вызывает Build(Task)
746   Ветка препроцессора — #else
747     Вызывает UE_LOGF(LogStaticMesh,Fatal,"Tried to build a card representation without editor support (this should have been done during cooking)")
```

<a id="sym-1339118"></a>

## FCardRepresentationAsyncQueue::CancelBuild

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 751 · function

```
void FCardRepresentationAsyncQueue::CancelBuild(UStaticMesh * InStaticMesh)
```

Передаёт управление CancelBuilds с аргументами { InStaticMesh }. Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает CancelBuilds({ InStaticMesh })
```

<a id="sym-1339119"></a>

## FCardRepresentationAsyncQueue::CancelBuilds

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 756 · function

```
void FCardRepresentationAsyncQueue::CancelBuilds(const TSet<UStaticMesh * > & InStaticMeshes)
```

AST · строки 756–766

```
758 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::CancelBuilds)
760 Вызывает CancelAndDeleteTaskByPredicate( [&InStaticMeshes](FAsyncCardRepresentationTask* Task) { return InStaticMeshes.Contains(Task->GenerateSource) || InStaticMeshes.Contains(Task->StaticMesh); } )
```

<a id="sym-1339120"></a>

## FCardRepresentationAsyncQueue::CancelBuilds::__anon574da7520502

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 762 · function

```
FCardRepresentationAsyncQueue::CancelBuilds::__anon574da7520502(FAsyncCardRepresentationTask* Task)
```

Лямбда AST · строки 762–764

```
761 Захват лямбды — [&InStaticMeshes]
763 Возвращает InStaticMeshes.Contains(Task->GenerateSource) || InStaticMeshes.Contains(Task->StaticMesh)
```

<a id="sym-1339121"></a>

## FCardRepresentationAsyncQueue::CancelAllOutstandingBuilds

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 768 · function

```
void FCardRepresentationAsyncQueue::CancelAllOutstandingBuilds()
```

AST · строки 768–780

```
770 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::CancelAllOutstandingBuilds)
772 Объявляет — TSet<FAsyncCardRepresentationTask*> OutstandingTasks;
774 Объявляет — FScopeLock Lock(&CriticalSection);
775 Вызывает PendingTasks.Reset()
776 Записывает в OutstandingTasks значение MoveTemp(ReferencedTasks)
779 Вызывает CancelAndDeleteTask(OutstandingTasks)
```

<a id="sym-1339122"></a>

## FCardRepresentationAsyncQueue::RescheduleBackgroundTask

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 782 · function

```
void FCardRepresentationAsyncQueue::RescheduleBackgroundTask(FAsyncCardRepresentationTask * InTask,EQueuedWorkPriority InPriority)
```

AST · строки 782–788

```
784 Если (InTask->AsyncTask && InTask->AsyncTask->GetPriority() != InPriority)
786   Вызывает InTask->AsyncTask->Reschedule(GThreadPool, InPriority)
```

<a id="sym-1339123"></a>

## FCardRepresentationAsyncQueue::FinishCompilationForObjects

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 790 · function

```
void FCardRepresentationAsyncQueue::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

AST · строки 790–814

```
792 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::FinishCompilationForObjects)
794 Объявляет — TSet<UStaticMesh*> StaticMeshes;
795 Перебор — for (UObject* Object : InObjects)
797   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
799     Вызывает StaticMeshes.Add(StaticMesh)
801   Иначе
801     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Object))
803       Если (StaticMeshComponent->GetStaticMesh())
805         Вызывает StaticMeshes.Add(StaticMeshComponent->GetStaticMesh())
810 Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
812   Вызывает BlockUntilBuildComplete(StaticMesh, false)
```

<a id="sym-1339124"></a>

## FCardRepresentationAsyncQueue::MarkCompilationAsCanceled

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 816 · function

```
void FCardRepresentationAsyncQueue::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

AST · строки 816–844

```
818 Объявляет — TSet<UStaticMesh*> StaticMeshes;
819 Перебор — for (UObject* Object : InObjects)
821   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
823     Вызывает StaticMeshes.Add(StaticMesh)
827 Если (StaticMeshes.Num())
829   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::MarkCompilationAsCanceled)
831   Вызывает CancelAndDeleteTaskByPredicate( [&StaticMeshes](FAsyncCardRepresentationTask* Task) { // Mark canceled is only a hint and should be non-blocking so only remove or cancel tasks that are either not started or already finished. if (Task->AsyncTask == nullptr || Task->AsyncTask->IsDone()) { return StaticMeshes.Contains(Task->GenerateSource) || StaticMeshes.Contains(Task->StaticMesh); } return false; } )
```

<a id="sym-1339125"></a>

## FCardRepresentationAsyncQueue::MarkCompilationAsCanceled::__anon574da7520602

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 833 · function

```
FCardRepresentationAsyncQueue::MarkCompilationAsCanceled::__anon574da7520602(FAsyncCardRepresentationTask* Task)
```

Лямбда AST · строки 833–841

```
832 Захват лямбды — [&StaticMeshes]
835 Если (Task->AsyncTask == nullptr || Task->AsyncTask->IsDone())
837   Возвращает StaticMeshes.Contains(Task->GenerateSource) || StaticMeshes.Contains(Task->StaticMesh)
840 Возвращает false
```

<a id="sym-1339126"></a>

## FCardRepresentationAsyncQueue::GetNumOutstandingTasks

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 846 · function

```
int32 FCardRepresentationAsyncQueue::GetNumOutstandingTasks(const UStaticMesh * InStaticMesh) const
```

AST · строки 846–865

```
848 Объявляет — FScopeLock Lock(&CriticalSection);
849 Если (!ReferencedTasks.Num())
851   Возвращает 0
854 Объявляет — int32 Count = 0;
855 Цикл — for (auto It = ReferencedTasks.CreateConstIterator(); It; ++It)
857   Объявляет — const FAsyncCardRepresentationTask* Task = *It;
858   Если (InStaticMesh == Task->GenerateSource || InStaticMesh == Task->StaticMesh)
860     Операция — ++Count
864 Возвращает Count
```

<a id="sym-1339127"></a>

## FCardRepresentationAsyncQueue::BlockUntilBuildComplete

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 867 · function

```
void FCardRepresentationAsyncQueue::BlockUntilBuildComplete(UStaticMesh * InStaticMesh,bool bWarnIfBlocked)
```

AST с фрагментами · строки 867–966

```
869 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::BlockUntilBuildComplete)
874 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = CardRepresentationCookStats::UsageStats.TimeAsyncWait())
874 Операция — ;
875 Вызывает COOK_STAT(Timer.TrackCyclesOnly())
876 Объявляет — bool bReferenced = false;
877 Объявляет — bool bHadToBlock = false;
878 Объявляет — double StartTime = 0;
880 Ветка препроцессора — #if WITH_EDITOR
881   Вызывает FStaticMeshCompilingManager::Get().FinishCompilation({ InStaticMesh })
882   Если (GDistanceFieldAsyncQueue)
884     Вызывает GDistanceFieldAsyncQueue->BlockUntilBuildComplete(InStaticMesh, bWarnIfBlocked)
888 Объявляет — TSet<UStaticMesh*> RequiredFinishCompilation;
889 Тело цикла — do
891   Вызывает ProcessAsyncTasksForMesh(InStaticMesh)
893   Записывает в bReferenced значение false
896   Объявляет — FScopeLock Lock(&CriticalSection);
897   Перебор — for (FAsyncCardRepresentationTask* Task : ReferencedTasks)
899     Если (Task->StaticMesh == InStaticMesh || Task->GenerateSource == InStaticMesh)
902       Записывает в bReferenced значение true
906       Ветка препроцессора — #if WITH_EDITOR
908         Если (Task->GenerateSource != nullptr && Task->GenerateSource->IsCompiling())
911           Вызывает RequiredFinishCompilation.Add(Task->GenerateSource)
914         Если (Task->StaticMesh != nullptr && Task->StaticMesh->IsCompiling())
917           Вызывает RequiredFinishCompilation.Add(Task->StaticMesh)
921       Вызывает RescheduleBackgroundTask(Task, EQueuedWorkPriority::Blocking)
926   Ветка препроцессора — #if WITH_EDITOR
929     Если (RequiredFinishCompilation.Num())
931       Вызывает FStaticMeshCompilingManager::Get().FinishCompilation(RequiredFinishCompilation.Array())
932       Если (GDistanceFieldAsyncQueue)
934         Перебор — for (UStaticMesh* StaticMesh : RequiredFinishCompilation)
936           Вызывает GDistanceFieldAsyncQueue->BlockUntilBuildComplete(StaticMesh, bWarnIfBlocked)
942   Если (bReferenced)
944     Если (!bHadToBlock)
946       Записывает в StartTime значение FPlatformTime::Seconds()
949     Записывает в bHadToBlock значение true
950     Вызывает FPlatformProcess::Sleep(.01f)
889 Условие продолжения — (bReferenced)
955 Если (bHadToBlock && bWarnIfBlocked #if WITH_EDITOR && !FAutomationTestFramework::Get().GetCurrentTest() // HACK - Don't output this warning during automation test #endif )
962   Вызывает UE_LOGF(LogStaticMesh, Display, "Main thread blocked for %.3fs for async card representation build of %ls to complete!  This can happen if the mesh is rebuilt excessively.", (float)(FPlatformTime::Seconds() - StartTime), *InStaticMesh->GetName())
```

<a id="sym-1339128"></a>

## FCardRepresentationAsyncQueue::BlockUntilAllBuildsComplete

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 968 · function

```
void FCardRepresentationAsyncQueue::BlockUntilAllBuildsComplete()
```

AST с фрагментами · строки 968–998

```
970 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::BlockUntilAllBuildsComplete)
971 Цикл с условием — while (true)
973   Ветка препроцессора — #if WITH_EDITOR
974     Вызывает FStaticMeshCompilingManager::Get().FinishAllCompilation()
975     Если (GDistanceFieldAsyncQueue)
977       Вызывает GDistanceFieldAsyncQueue->BlockUntilAllBuildsComplete()
982   Объявляет — FScopeLock Lock(&CriticalSection);
983   Перебор — for (FAsyncCardRepresentationTask* Task : ReferencedTasks)
985     Вызывает RescheduleBackgroundTask(Task, EQueuedWorkPriority::Blocking)
989   Вызывает ProcessAsyncTasks()
991   Если (GetNumOutstandingTasks() <= 0)
993     Выходит из ближайшего цикла или switch — break;
996   Вызывает FPlatformProcess::Sleep(.01f)
```

<a id="sym-1339129"></a>

## FCardRepresentationAsyncQueue::Build

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 1000 · function

```
void FCardRepresentationAsyncQueue::Build(FAsyncCardRepresentationTask * Task)
```

AST с фрагментами · строки 1000–1043

```
1002 Ветка препроцессора — #if WITH_EDITOR
1003   Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = CardRepresentationCookStats::UsageStats.TimeSyncWork())
1003   Операция — ;
1004   Вызывает COOK_STAT(Timer.TrackCyclesOnly())
1007   Если (Task->StaticMesh && Task->GenerateSource)
1009     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::Build)
1011     Объявляет — const FStaticMeshLODResources& LODModel = Task->GenerateSource->GetRenderData()->LODResources[0];
1013     Объявляет — FMeshDataForDerivedDataTask MeshData;
1014     Записывает в MeshData.SourceMeshData значение &Task->SourceMeshData
1015     Записывает в MeshData.LODModel значение &LODModel
1016     Записывает в MeshData.SectionData значение Task->SectionData
1017     Записывает в MeshData.Bounds значение (FBoxSphereBounds3f)Task->GenerateSource->GetRenderData()->Bounds
1018     Записывает в MeshData.Parts значение Task->PartData
1019     Если (!MeshData.Parts.IsEmpty())
1021       Записывает в MeshData.Nodes значение Task->GenerateSource->GetNaniteSettings().NaniteAssemblyData.Nodes
1024     Записывает в Task->bSuccess значение MeshUtilities->GenerateCardRepresentationData( Task->StaticMesh->GetName(), MeshData, Task->DistanceFieldData ? Task->DistanceFieldData : Task->GenerateSource->GetRenderData()->LODResources[0].DistanceFieldData, Task->MaxLumenMeshCards, Task->bGenerateDistanceFieldAsIfTwoSided, *Task->GeneratedCardRepresentation)
1034   Объявляет — FScopeLock Lock(&CriticalSection);
1036   Если (ReferencedTasks.Contains(Task))
1038     Вызывает CompletedTasks.Add(Task)
```

<a id="sym-1339130"></a>

## FCardRepresentationAsyncQueue::ProcessAsyncTasks

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 1045 · function

```
void FCardRepresentationAsyncQueue::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 1045–1086

```
1047 Ветка препроцессора — #if WITH_EDITOR
1048   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::ProcessAsyncTasks)
1050   Вызывает ProcessPendingTasks()
1052   Объявляет — FObjectCacheContextScope ObjectCacheScope;
1053   Объявляет — const double MaxProcessingTime = 0.016f;
1054   Объявляет — double StartTime = FPlatformTime::Seconds();
1055   Объявляет — bool bMadeProgress = false;
1056   Цикл с условием — while (!bLimitExecutionTime || (FPlatformTime::Seconds() - StartTime) < MaxProcessingTime)
1058     Объявляет — FAsyncCardRepresentationTask* Task = nullptr;
1060     Объявляет — FScopeLock Lock(&CriticalSection);
1061     Если (CompletedTasks.Num() > 0)
1064       Объявляет — auto Iterator = CompletedTasks.CreateIterator();
1065       Записывает в Task значение *Iterator
1066       Вызывает Iterator.RemoveCurrent()
1068       Вызывает verify(ReferencedTasks.Remove(Task))
1072     Если (Task == nullptr)
1074       Выходит из ближайшего цикла или switch — break;
1076     Записывает в bMadeProgress значение true
1078     Вызывает FinalizeAndDeleteTask(Task, ObjectCacheScope)
1081   Если (bMadeProgress)
1083     Вызывает Notification->Update(GetNumRemainingAssets())
```

<a id="sym-1339131"></a>

## FCardRepresentationAsyncQueue::ProcessAsyncTasksForMesh

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 1088 · function

```
void FCardRepresentationAsyncQueue::ProcessAsyncTasksForMesh(const UStaticMesh * InStaticMesh,bool bLimitExecutionTime)
```

AST · строки 1088–1133

```
1090 Ветка препроцессора — #if WITH_EDITOR
1091   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCardRepresentationAsyncQueue::ProcessAsyncTasksForMesh)
1093   Вызывает ProcessPendingTasksForMesh(InStaticMesh)
1095   Объявляет — FObjectCacheContextScope ObjectCacheScope;
1096   Объявляет — const double MaxProcessingTime = 0.016f;
1097   Объявляет — double StartTime = FPlatformTime::Seconds();
1098   Объявляет — bool bMadeProgress = false;
1099   Цикл с условием — while (!bLimitExecutionTime || (FPlatformTime::Seconds() - StartTime) < MaxProcessingTime)
1101     Объявляет — FAsyncCardRepresentationTask* Task = nullptr;
1104     Объявляет — FScopeLock Lock(&CriticalSection);
1105     Цикл — for (auto CompletedTaskIt = CompletedTasks.CreateIterator(); CompletedTaskIt; ++CompletedTaskIt)
1107       Объявляет — FAsyncCardRepresentationTask* TaskToCheck = *CompletedTaskIt;
1109       Если (TaskToCheck != nullptr && (TaskToCheck->StaticMesh == InStaticMesh || TaskToCheck->GenerateSource == InStaticMesh))
1111         Записывает в Task значение TaskToCheck
1112         Вызывает CompletedTaskIt.RemoveCurrent()
1113         Вызывает verify(ReferencedTasks.Remove(Task))
1114         Выходит из ближайшего цикла или switch — break;
1119     Если (Task == nullptr)
1121       Выходит из ближайшего цикла или switch — break;
1123     Записывает в bMadeProgress значение true
1125     Вызывает FinalizeAndDeleteTask(Task, ObjectCacheScope)
1128   Если (bMadeProgress)
1130     Вызывает Notification->Update(GetNumRemainingAssets())
```

<a id="sym-1339132"></a>

## FCardRepresentationAsyncQueue::FinalizeAndDeleteTask

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 1136 · function

```
void FCardRepresentationAsyncQueue::FinalizeAndDeleteTask(FAsyncCardRepresentationTask * InTask,FObjectCacheContextScope & InObjectCacheScope)
```

AST с фрагментами · строки 1136–1207

```
1138 Вызывает check(InTask)
1139 Вызывает check(IsInGameThread())
1141 Если (!InTask->bSuccess)
1143   Вызывает CancelAndDeleteTask(TSet<FAsyncCardRepresentationTask*>({ InTask }))
1144   Завершает вызов без значения
1148 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = CardRepresentationCookStats::UsageStats.TimeSyncWork())
1148 Операция — ;
1150 Если (InTask->AsyncTask)
1152   Вызывает InTask->AsyncTask->EnsureCompletion()
1153   Вызывает InTask->AsyncTask.Reset()
1157 Если (InTask->StaticMesh && InTask->bSuccess)
1159   Вызывает check(!InTask->StaticMesh->IsCompiling())
1161   Объявляет — FStaticMeshRenderData* RenderData = InTask->StaticMesh->GetRenderData();
1162   Объявляет — FCardRepresentationData* OldCardData = RenderData->LODResources[0].CardRepresentationData;
1165   Записывает в RenderData->LODResources[0].CardRepresentationData значение InTask->GeneratedCardRepresentation
1168   Если (RenderData->IsInitialized())
1170     Перебор — for (IStaticMeshComponent* Component : InObjectCacheScope.GetContext().GetStaticMeshComponents(InTask->StaticMesh))
1172       Объявляет — IPrimitiveComponent* PrimitiveComponent = Component->GetPrimitiveComponentInterface();
1174       Если (PrimitiveComponent->IsRegistered() && PrimitiveComponent->IsRenderStateCreated())
1176         Вызывает PrimitiveComponent->MarkRenderStateDirty()
1182   Вызывает BeginCleanup(OldCardData)
1185   Объявляет — FStaticMeshRenderData* PlatformRenderData = RenderData->NextCachedRenderData.Get();
1186   Цикл с условием — while (PlatformRenderData)
1188     Если (PlatformRenderData->LODResources[0].CardRepresentationData)
1190       Записывает в *PlatformRenderData->LODResources[0].CardRepresentationData значение *InTask->GeneratedCardRepresentation
1192     Записывает в PlatformRenderData значение PlatformRenderData->NextCachedRenderData.Get()
1195   Если (!MeshCardRepresentation::IsDebugMode())
1197     Объявляет — TArray<uint8> DerivedData;
1199     Объявляет — FMemoryWriter Ar(DerivedData, /*bIsPersistent=*/ true);
1200     Операция — Ar << *(InTask->StaticMesh->GetRenderData()->LODResources[0].CardRepresentationData)
1201     Вызывает GetDerivedDataCacheRef().Put(*InTask->DDCKey, DerivedData, InTask->StaticMesh->GetPathName())
1202     Вызывает COOK_STAT(Timer.AddMiss(DerivedData.Num()))
1206 Операция — delete InTask
```

<a id="sym-1339133"></a>

## FCardRepresentationAsyncQueue::Shutdown

Source/Runtime/Engine/Private/MeshCardRepresentation.cpp, строка 1210 · function

```
void FCardRepresentationAsyncQueue::Shutdown()
```

AST · строки 1210–1216

```
1212 Вызывает CancelAllOutstandingBuilds()
1214 Вызывает UE_LOGF(LogStaticMesh, Log, "Abandoning remaining async card representation tasks for shutdown")
1215 Вызывает ThreadPool.Reset()
```

<a id="sym-1339134"></a>

## FMeshApproximationSettings::operator ==

Source/Runtime/Engine/Private/MeshMerge/MeshApproximationSettings.cpp, строка 7 · function

```
bool FMeshApproximationSettings::operator ==(const FMeshApproximationSettings & Other) const
```

AST · строки 7–36

```
9 Возвращает OutputType == Other.OutputType && ApproximationAccuracy == Other.ApproximationAccuracy && ClampVoxelDimension == Other.ClampVoxelDimension && bAttemptAutoThickening == Other.bAttemptAutoThickening && TargetMinThicknessMultiplier == Other.TargetMinThicknessMultiplier && BaseCapping == Other.BaseCapping && WindingThreshold == Other.WindingThreshold && bFillGaps == Other.bFillGaps && GapDistance == Other.GapDistance && OcclusionMethod == Other.OcclusionMethod && SimplifyMethod == Other.SimplifyMethod && TargetTriCount == Other.TargetTriCount && TrianglesPerM == Other.TrianglesPerM && GeometricDeviation == Other.GeometricDeviation && bGenerateNaniteEnabledMesh == Other.bGenerateNaniteEnabledMesh && NaniteFallbackTarget == Other.NaniteFallbackTarget && NaniteFallbackPercentTriangles == Other.NaniteFallbackPercentTriangles && NaniteFallbackRelativeError == Other.NaniteFallbackRelativeError && bSupportRayTracing == Other.bSupportRayTracing && bAllowDistanceField == Other.bAllowDistanceField && MultiSamplingAA == Other.MultiSamplingAA && RenderCaptureResolution == Other.RenderCaptureResolution && MaterialSettings == Other.MaterialSettings && CaptureFieldOfView == Other.CaptureFieldOfView && NearPlaneDist == Other.NearPlaneDist && bPrintDebugMessages == Other.bPrintDebugMessages && bEmitFullDebugMesh == Other.bEmitFullDebugMesh
```

<a id="sym-1339135"></a>

## FMeshApproximationSettings::operator !=

Source/Runtime/Engine/Private/MeshMerge/MeshApproximationSettings.cpp, строка 38 · function

```
bool FMeshApproximationSettings::operator !=(const FMeshApproximationSettings & Other) const
```

AST · строки 38–41

```
40 Возвращает !(*this == Other)
```

<a id="sym-1339136"></a>

## FMeshApproximationSettings::PostSerialize

Source/Runtime/Engine/Private/MeshMerge/MeshApproximationSettings.cpp, строка 44 · function

```
void FMeshApproximationSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 44–55

```
46 Если (Ar.IsLoading())
48   Объявляет — FMeshApproximationSettings DefaultObject;
49   Если (NaniteProxyTrianglePercent_DEPRECATED != DefaultObject.NaniteProxyTrianglePercent_DEPRECATED)
51     Записывает в NaniteFallbackTarget значение ENaniteFallbackTarget::Auto
52     Записывает в NaniteFallbackPercentTriangles значение NaniteProxyTrianglePercent_DEPRECATED / 100.0f
```

<a id="sym-1339137"></a>

## FMeshInstancingSettings::FMeshInstancingSettings

Source/Runtime/Engine/Private/MeshMerge/MeshInstancingSettings.cpp, строка 9 · function

```
FMeshInstancingSettings::FMeshInstancingSettings()
```

AST · строки 9–16

```
10 Инициализирует — : ActorClassToUse(AActor::StaticClass()) , InstanceReplacementThreshold(2) , bSkipMeshesWithVertexColors(true) , bUseHLODVolumes(true) , ISMComponentToUse(UInstancedStaticMeshComponent::StaticClass())
15 Пустое тело функции.
```

<a id="sym-1339138"></a>

## FMeshMergingSettings::FMeshMergingSettings

Source/Runtime/Engine/Private/MeshMerge/MeshMergingSettings.cpp, строка 8 · function

```
FMeshMergingSettings::FMeshMergingSettings()
```

AST · строки 8–49

```
9 Инициализирует — : TargetLightMapResolution(256) , GutterSize(2) , LODSelectionType(EMeshLODSelectionType::CalculateLOD) , SpecificLOD(0) , bGenerateLightMapUV(true) , bComputedLightMapResolution(false) , bMergePhysicsData(false) , bMergeMeshSockets(false) , bMergeMaterials(false) , bBakeVertexDataToMesh(false) , bUseVertexDataForBakingMaterial(true) , bUseTextureBinning(false) , bReuseMeshLightmapUVs(true) , bMergeEquivalentMaterials(true) , bUseLandscapeCulling(false) , bIncludeImposters(true) , bSupportRayTracing(true) , bAllowDistanceField(false) , PivotType(EMeshMergePivotType::Automatic) , CustomPivotLocation(FVector::ZeroVector) #if WITH_EDITORONLY_DATA , bImportVertexColors_DEPRECATED(false) , bCalculateCorrectLODModel_DEPRECATED(false) , bExportNormalMap_DEPRECATED(true) , bExportMetallicMap_DEPRECATED(false) , bExportRoughnessMap_DEPRECATED(false) , bExportSpecularMap_DEPRECATED(false) , bCreateMergedMaterial_DEPRECATED(false) , MergedMaterialAtlasResolution_DEPRECATED(1024) , ExportSpecificLOD_DEPRECATED(0) , bGenerateNaniteEnabledMesh_DEPRECATED(false) , NaniteFallbackTrianglePercent_DEPRECATED(100) , bPivotPointAtZero_DEPRECATED(false) #endif , MergeType(EMeshMergeType::MeshMergeType_Default)
45 Перебор — for(EUVOutput& OutputUV : OutputUVs)
47   Записывает в OutputUV значение EUVOutput::OutputChannel
```

<a id="sym-1339139"></a>

## FMeshMergingSettings::PostSerialize

Source/Runtime/Engine/Private/MeshMerge/MeshMergingSettings.cpp, строка 52 · function

```
void FMeshMergingSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 52–106

```
54 Если (Ar.IsLoading())
56   Объявляет — FMeshMergingSettings DefaultObject;
57   Если (bImportVertexColors_DEPRECATED != DefaultObject.bImportVertexColors_DEPRECATED)
59     Записывает в bBakeVertexDataToMesh значение bImportVertexColors_DEPRECATED
62   Если (bExportNormalMap_DEPRECATED != DefaultObject.bExportNormalMap_DEPRECATED)
64     Записывает в MaterialSettings.bNormalMap значение bExportNormalMap_DEPRECATED
67   Если (bExportMetallicMap_DEPRECATED != DefaultObject.bExportMetallicMap_DEPRECATED)
69     Записывает в MaterialSettings.bMetallicMap значение bExportMetallicMap_DEPRECATED
71   Если (bExportRoughnessMap_DEPRECATED != DefaultObject.bExportRoughnessMap_DEPRECATED)
73     Записывает в MaterialSettings.bRoughnessMap значение bExportRoughnessMap_DEPRECATED
75   Если (bExportSpecularMap_DEPRECATED != DefaultObject.bExportSpecularMap_DEPRECATED)
77     Записывает в MaterialSettings.bSpecularMap значение bExportSpecularMap_DEPRECATED
79   Если (MergedMaterialAtlasResolution_DEPRECATED != DefaultObject.MergedMaterialAtlasResolution_DEPRECATED)
81     Записывает в MaterialSettings.TextureSize.X значение MergedMaterialAtlasResolution_DEPRECATED
82     Записывает в MaterialSettings.TextureSize.Y значение MergedMaterialAtlasResolution_DEPRECATED
84   Если (bCalculateCorrectLODModel_DEPRECATED != DefaultObject.bCalculateCorrectLODModel_DEPRECATED)
86     Записывает в LODSelectionType значение EMeshLODSelectionType::CalculateLOD
89   Если (ExportSpecificLOD_DEPRECATED != DefaultObject.ExportSpecificLOD_DEPRECATED)
91     Записывает в SpecificLOD значение ExportSpecificLOD_DEPRECATED
92     Записывает в LODSelectionType значение EMeshLODSelectionType::SpecificLOD
95   Если (bGenerateNaniteEnabledMesh_DEPRECATED)
97     Записывает в NaniteSettings.bEnabled значение true
98     Записывает в NaniteSettings.FallbackPercentTriangles значение NaniteFallbackTrianglePercent_DEPRECATED / 100.0f
101   Если (bPivotPointAtZero_DEPRECATED)
103     Записывает в PivotType значение EMeshMergePivotType::WorldOrigin
```

<a id="sym-1339140"></a>

## FMeshProxySettings::FMeshProxySettings

Source/Runtime/Engine/Private/MeshMerge/MeshProxySettings.cpp, строка 7 · function

```
FMeshProxySettings::FMeshProxySettings()
```

AST · строки 7–44

```
8 Инициализирует — : ScreenSize(300) , VoxelSize(3.f) #if WITH_EDITORONLY_DATA , TextureWidth_DEPRECATED(512) , TextureHeight_DEPRECATED(512) , bExportNormalMap_DEPRECATED(true) , bExportMetallicMap_DEPRECATED(false) , bExportRoughnessMap_DEPRECATED(false) , bExportSpecularMap_DEPRECATED(false) , bBakeVertexData_DEPRECATED(false) , bGenerateNaniteEnabledMesh_DEPRECATED(false) , NaniteProxyTrianglePercent_DEPRECATED(100) #endif , MergeDistance(0) , UnresolvedGeometryColor(FColor::Black) , MaxRayCastDist(20) , HardAngleThreshold(130.f) , LightMapResolution(256) , NormalCalculationMethod(EProxyNormalComputationMethod::AngleWeighted) , LandscapeCullingPrecision(ELandscapeCullingPrecision::Medium) , bCalculateCorrectLODModel(false) , bOverrideVoxelSize(false) , bOverrideTransferDistance(false) , bUseHardAngleThreshold(false) , bComputeLightMapResolution(false) , bRecalculateNormals(true) , bUseLandscapeCulling(false) , bSupportRayTracing(true) , bAllowDistanceField(false) , bReuseMeshLightmapUVs(true) , bGroupIdenticalMeshesForBaking(false) , bCreateCollision(true) , bAllowVertexColors(false) , bGenerateLightmapUVs(false)
43 Записывает в MaterialSettings.MaterialMergeType значение EMaterialMergeType::MaterialMergeType_Simplygon
```

<a id="sym-1339141"></a>

## FMeshProxySettings::operator ==

Source/Runtime/Engine/Private/MeshMerge/MeshProxySettings.cpp, строка 47 · function

```
bool FMeshProxySettings::operator ==(const FMeshProxySettings & Other) const
```

AST · строки 47–74

```
49 Возвращает ScreenSize == Other.ScreenSize && VoxelSize == Other.VoxelSize && MaterialSettings == Other.MaterialSettings && MergeDistance == Other.MergeDistance && UnresolvedGeometryColor == Other.UnresolvedGeometryColor && MaxRayCastDist == Other.MaxRayCastDist && HardAngleThreshold == Other.HardAngleThreshold && LightMapResolution == Other.LightMapResolution && NormalCalculationMethod == Other.NormalCalculationMethod && LandscapeCullingPrecision == Other.LandscapeCullingPrecision && bCalculateCorrectLODModel == Other.bCalculateCorrectLODModel && bOverrideVoxelSize == Other.bOverrideVoxelSize && bOverrideTransferDistance == Other.bOverrideTransferDistance && bUseHardAngleThreshold == Other.bUseHardAngleThreshold && bComputeLightMapResolution == Other.bComputeLightMapResolution && bRecalculateNormals == Other.bRecalculateNormals && bUseLandscapeCulling == Other.bUseLandscapeCulling && bSupportRayTracing == Other.bSupportRayTracing && bAllowDistanceField == Other.bAllowDistanceField && bReuseMeshLightmapUVs == Other.bReuseMeshLightmapUVs && bGroupIdenticalMeshesForBaking == Other.bGroupIdenticalMeshesForBaking && bCreateCollision == Other.bCreateCollision && bAllowVertexColors == Other.bAllowVertexColors && bGenerateLightmapUVs == Other.bGenerateLightmapUVs && NaniteSettings == Other.NaniteSettings
```

<a id="sym-1339142"></a>

## FMeshProxySettings::operator !=

Source/Runtime/Engine/Private/MeshMerge/MeshProxySettings.cpp, строка 77 · function

```
bool FMeshProxySettings::operator !=(const FMeshProxySettings & Other) const
```

AST · строки 77–80

```
79 Возвращает !(*this == Other)
```

<a id="sym-1339143"></a>

## FMeshProxySettings::PostSerialize

Source/Runtime/Engine/Private/MeshMerge/MeshProxySettings.cpp, строка 83 · function

```
void FMeshProxySettings::PostSerialize(const FArchive & Ar)
```

AST · строки 83–95

```
85 Если (Ar.IsLoading())
87   Записывает в MaterialSettings.MaterialMergeType значение EMaterialMergeType::MaterialMergeType_Simplygon
89   Если (bGenerateNaniteEnabledMesh_DEPRECATED)
91     Записывает в NaniteSettings.bEnabled значение true
92     Записывает в NaniteSettings.FallbackPercentTriangles значение NaniteProxyTrianglePercent_DEPRECATED / 100.0f
```

<a id="sym-1339144"></a>

## AMeshMergeCullingVolume::AMeshMergeCullingVolume

Source/Runtime/Engine/Private/MeshMergeCullingVolume.cpp, строка 7 · function

```
AMeshMergeCullingVolume::AMeshMergeCullingVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–14

```
8 Инициализирует — :Super(ObjectInitializer)
10 Записывает в bNotForClientOrServer значение true
12 Записывает в bColored значение true
13 Записывает в BrushColor значение FColor(45, 225, 45)
```

<a id="sym-1339145"></a>

## ShouldProxyUseVertexColorVisualization

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 17 · function

```
bool ShouldProxyUseVertexColorVisualization(FName OwnerName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-1339146"></a>

## MeshPaintVisualize::SetPaintMode

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 31 · function

```
void MeshPaintVisualize::SetPaintMode(EMeshPaintVisualizePaintMode::Type PaintMode)
```

Выполняет присваивание GPaintMode из PaintMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в GPaintMode значение PaintMode
```

<a id="sym-1339147"></a>

## MeshPaintVisualize::SetShowMode

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 36 · function

```
void MeshPaintVisualize::SetShowMode(EMeshPaintVisualizeShowMode::Type ShowMode)
```

Выполняет присваивание GShowMode из ShowMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в GShowMode значение ShowMode
```

<a id="sym-1339148"></a>

## MeshPaintVisualize::GetShowMode

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 41 · function

```
EMeshPaintVisualizeShowMode::Type MeshPaintVisualize::GetShowMode()
```

AST · строки 41–44

```
43 Возвращает GShowMode
```

<a id="sym-1339149"></a>

## MeshPaintVisualize::SetChannelMode

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 46 · function

```
void MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Type ChannelMode)
```

Выполняет присваивание GChannelMode из ChannelMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в GChannelMode значение ChannelMode
```

<a id="sym-1339150"></a>

## MeshPaintVisualize::GetChannelMode

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 51 · function

```
EVertexColorViewMode::Type MeshPaintVisualize::GetChannelMode()
```

AST · строки 51–54

```
53 Возвращает GChannelMode
```

<a id="sym-1339151"></a>

## MeshPaintVisualize::SetTextureAsset

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 56 · function

```
void MeshPaintVisualize::SetTextureAsset(TWeakObjectPtr<UTexture> Texture)
```

AST · строки 56–71

```
58 Записывает в GTextureAsset значение Texture
60 Объявляет — UTexture* TexturePtr = Texture.Get();
61 Объявляет — FTextureResource* TextureResource = TexturePtr != nullptr ? TexturePtr->GetResource() : nullptr;
62 Объявляет — FRHITexture* TextureRHI = TextureResource != nullptr ? TextureResource->GetTexture2DRHI() : nullptr;
63 Если (TextureRHI != GTextureRHI_GameThread)
65   Записывает в GTextureRHI_GameThread значение TextureRHI
66   Вызывает ENQUEUE_RENDER_COMMAND(SetMeshPaintVisualizeTexture)([TextureRHI](FRHICommandListImmediate& RHICmdList) { GTextureRHI_RenderThread = TextureRHI; })
```

<a id="sym-1339152"></a>

## MeshPaintVisualize::SetTextureAsset::__anon17f17e5d0102

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 67 · function

```
MeshPaintVisualize::SetTextureAsset::__anon17f17e5d0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [TextureRHI]
68 Записывает в GTextureRHI_RenderThread значение TextureRHI
```

<a id="sym-1339153"></a>

## MeshPaintVisualize::GetTextureAsset_RenderThread

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 73 · function

```
FRHITexture * MeshPaintVisualize::GetTextureAsset_RenderThread()
```

AST · строки 73–76

```
75 Возвращает GTextureRHI_RenderThread
```

<a id="sym-1339154"></a>

## MeshPaintVisualize::SetTextureCoordinateIndex

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 78 · function

```
void MeshPaintVisualize::SetTextureCoordinateIndex(int32 Index)
```

Выполняет присваивание GTextureCoordinateIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в GTextureCoordinateIndex значение Index
```

<a id="sym-1339155"></a>

## MeshPaintVisualize::GetTextureCoordinateIndex

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 83 · function

```
int32 MeshPaintVisualize::GetTextureCoordinateIndex()
```

AST · строки 83–86

```
85 Возвращает GTextureCoordinateIndex
```

<a id="sym-1339156"></a>

## MeshPaintVisualize::GetMaterialRenderProxy

Source/Runtime/Engine/Private/MeshPaintVisualize.cpp, строка 88 · function

```
FMaterialRenderProxy * MeshPaintVisualize::GetMaterialRenderProxy(bool bIsSelected,bool bIsHovered)
```

AST · строки 88–149

```
90 Объявляет — UMaterial* VertexColorVisualizationMaterial = nullptr;
91 Объявляет — FLinearColor MaterialColor = FLinearColor::White;
93 Выбор ветви — switch (GChannelMode)
95   Ветка EVertexColorViewMode::Color
96     Записывает в VertexColorVisualizationMaterial значение GEngine->VertexColorViewModeMaterial_ColorOnly
97     Записывает в MaterialColor значение FLinearColor(1.0f, 1.0f, 1.0f, 0.0f)
98     Выходит из ближайшего цикла или switch — break;
99   Ветка EVertexColorViewMode::Alpha
100     Записывает в VertexColorVisualizationMaterial значение GEngine->VertexColorViewModeMaterial_AlphaAsColor
101     Записывает в MaterialColor значение FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
102     Выходит из ближайшего цикла или switch — break;
103   Ветка EVertexColorViewMode::Red
104     Записывает в VertexColorVisualizationMaterial значение GEngine->VertexColorViewModeMaterial_RedOnly
105     Записывает в MaterialColor значение FLinearColor(1.0f, 0.0f, 0.0f, 0.0f)
106     Выходит из ближайшего цикла или switch — break;
107   Ветка EVertexColorViewMode::Green
108     Записывает в VertexColorVisualizationMaterial значение GEngine->VertexColorViewModeMaterial_GreenOnly
109     Записывает в MaterialColor значение FLinearColor(0.0f, 1.0f, 0.0f, 0.0f)
110     Выходит из ближайшего цикла или switch — break;
111   Ветка EVertexColorViewMode::Blue
112     Записывает в VertexColorVisualizationMaterial значение GEngine->VertexColorViewModeMaterial_BlueOnly
113     Записывает в MaterialColor значение FLinearColor(0.0f, 0.0f, 1.0f, 0.0f)
114     Выходит из ближайшего цикла или switch — break;
117 Если (GPaintMode == EMeshPaintVisualizePaintMode::VertexColor && VertexColorVisualizationMaterial != nullptr)
119   Возвращает new FColoredMaterialRenderProxy( VertexColorVisualizationMaterial->GetRenderProxy(), GetSelectionColor(FLinearColor::White, bIsSelected, bIsHovered))
124 Если (GPaintMode == EMeshPaintVisualizePaintMode::TextureColor)
126   Возвращает new FColoredMaterialRenderProxy( GEngine->TextureColorViewModeMaterial->GetRenderProxy(), MaterialColor)
131 Ветка препроцессора — #if WITH_EDITORONLY_DATA
132   Если (GPaintMode == EMeshPaintVisualizePaintMode::TextureAsset && GTextureAsset.IsValid() && GEngine->TexturePaintingMaskMaterial)
134     Объявляет — FColoredTexturedMaterialRenderProxy* TextureColorVisualizationMaterialInstance = new FColoredTexturedMaterialRenderProxy( GEngine->TexturePaintingMaskMaterial->GetRenderProxy(), MaterialColor, NAME_Color, GTextureAsset.Get(), NAME_LinearColor);
141     Записывает в TextureColorVisualizationMaterialInstance->UVChannel значение (float)GTextureCoordinateIndex
142     Записывает в TextureColorVisualizationMaterialInstance->UVChannelParamName значение FName("UVChannel")
144     Возвращает TextureColorVisualizationMaterialInstance
148 Возвращает nullptr
```

<a id="sym-1339157"></a>

## FMeshParticleVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 19 · prototype

```
FMeshParticleVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FMeshParticleVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1339158"></a>

## FMeshParticleVertexFactoryShaderParameters::Bind

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 21 · function

```
void FMeshParticleVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 21–24

```
23 Вызывает PrevTransformBuffer.Bind(ParameterMap, TEXT("PrevTransformBuffer"))
```

<a id="sym-1339159"></a>

## FMeshParticleVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 26 · function

```
void FMeshParticleVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 26–45

```
37 Объявляет — const bool bInstanced = true;
38 Объявляет — FMeshParticleVertexFactory* MeshParticleVF = (FMeshParticleVertexFactory*)VertexFactory;
39 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FMeshParticleUniformParameters>(), MeshParticleVF->GetUniformBuffer() )
41 Если (FeatureLevel >= ERHIFeatureLevel::SM5)
43   Вызывает ShaderBindings.Add(PrevTransformBuffer, MeshParticleVF->GetPreviousTransformBufferSRV())
```

<a id="sym-1339160"></a>

## FMeshParticleVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 48 · prototype

```
FMeshParticleVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,PrevTransformBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1339161"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 51 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMeshParticleVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1339162"></a>

## FDummyPrevTransformBuffer::~FDummyPrevTransformBuffer

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 56 · function

```
FDummyPrevTransformBuffer::~FDummyPrevTransformBuffer()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1339163"></a>

## FDummyPrevTransformBuffer::InitRHI

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 58 · function

```
void FDummyPrevTransformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 58–71

```
60 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector4f>(TEXT("FDummyPrevTransformBuffer"), 3) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
65 Записывает в VB значение RHICmdList.CreateBuffer(CreateDesc)
66 Записывает в SRV значение RHICmdList.CreateShaderResourceView( VB, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
```

<a id="sym-1339164"></a>

## FDummyPrevTransformBuffer::ReleaseRHI

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 73 · function

```
void FDummyPrevTransformBuffer::ReleaseRHI()
```

AST · строки 73–77

```
75 Вызывает VB.SafeRelease()
76 Вызывает SRV.SafeRelease()
```

<a id="sym-1339165"></a>

## FDummyPrevTransformBuffer::GetFriendlyName

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 79 · function

```
FString FDummyPrevTransformBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FDummyPrevTransformBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("FDummyPrevTransformBuffer")
```

<a id="sym-1339166"></a>

## FDummyPrevTransformBuffer::GetVB

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 84 · function

```
FRHIBuffer * FDummyPrevTransformBuffer::GetVB() const
```

AST · строки 84–87

```
86 Возвращает VB
```

<a id="sym-1339167"></a>

## FDummyPrevTransformBuffer::GetSRV

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 89 · function

```
FRHIShaderResourceView * FDummyPrevTransformBuffer::GetSRV() const
```

AST · строки 89–92

```
91 Возвращает SRV
```

<a id="sym-1339168"></a>

## FMeshParticleVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 101 · function

```
void FMeshParticleVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,int32 InDynamicVertexStride,int32 InDynamicParameterVertexStride,FDataType & Data,FVertexDeclarationElementList & Elements,FVertexStreamList & InOutStreams)
```

AST · строки 101–179

```
103 Если (Data.bInitialized)
107   Вызывает checkf(InDynamicVertexStride != -1, TEXT("FMeshParticleVertexFactory does not have a valid DynamicVertexStride - likely an empty one was made, but SetStrides was not called"))
108   Объявляет — FVertexStream VertexStream;
109   Записывает в VertexStream.VertexBuffer значение NULL
110   Записывает в VertexStream.Stride значение 0
111   Записывает в VertexStream.Offset значение 0
112   Вызывает InOutStreams.Add(VertexStream)
115   Вызывает Elements.Add(FVertexElement(0, Data.TransformComponent[0].Offset, Data.TransformComponent[0].Type, 8, InDynamicVertexStride, EnumHasAnyFlags(EVertexStreamUsage::Instancing, Data.TransformComponent[0].VertexStreamUsage)))
116   Вызывает Elements.Add(FVertexElement(0, Data.TransformComponent[1].Offset, Data.TransformComponent[1].Type, 9, InDynamicVertexStride, EnumHasAnyFlags(EVertexStreamUsage::Instancing, Data.TransformComponent[1].VertexStreamUsage)))
117   Вызывает Elements.Add(FVertexElement(0, Data.TransformComponent[2].Offset, Data.TransformComponent[2].Type, 10, InDynamicVertexStride, EnumHasAnyFlags(EVertexStreamUsage::Instancing, Data.TransformComponent[2].VertexStreamUsage)))
119   Вызывает Elements.Add(FVertexElement(0, Data.SubUVs.Offset, Data.SubUVs.Type, 11, InDynamicVertexStride, EnumHasAnyFlags(EVertexStreamUsage::Instancing, Data.SubUVs.VertexStreamUsage)))
120   Вызывает Elements.Add(FVertexElement(0, Data.SubUVLerpAndRelTime.Offset, Data.SubUVLerpAndRelTime.Type, 12, InDynamicVertexStride, EnumHasAnyFlags(EVertexStreamUsage::Instancing, Data.SubUVLerpAndRelTime.VertexStreamUsage)))
122   Вызывает Elements.Add(FVertexElement(0, Data.ParticleColorComponent.Offset, Data.ParticleColorComponent.Type, 14, InDynamicVertexStride, EnumHasAnyFlags(EVertexStreamUsage::Instancing, Data.ParticleColorComponent.VertexStreamUsage)))
123   Вызывает Elements.Add(FVertexElement(0, Data.VelocityComponent.Offset, Data.VelocityComponent.Type, 15, InDynamicVertexStride, EnumHasAnyFlags(EVertexStreamUsage::Instancing, Data.VelocityComponent.VertexStreamUsage)))
128   Вызывает checkf(InDynamicParameterVertexStride != -1, TEXT("FMeshParticleVertexFactory does not have a valid DynamicParameterVertexStride - likely an empty one was made, but SetStrides was not called"))
130   Объявляет — FVertexStream VertexStream;
131   Записывает в VertexStream.VertexBuffer значение NULL
132   Записывает в VertexStream.Stride значение 0
133   Записывает в VertexStream.Offset значение 0
134   Вызывает InOutStreams.Add(VertexStream)
136   Вызывает Elements.Add(FVertexElement(1, 0, VET_Float4, 13, InDynamicParameterVertexStride, true))
140 Если (Data.PositionComponent.VertexBuffer != NULL)
142   Вызывает Elements.Add(AccessStreamComponent(Data.PositionComponent, 0, InOutStreams))
146 Объявляет — uint8 TangentBasisAttributes[2] = { 1, 2 };
147 Цикл — for(int32 AxisIndex = 0;AxisIndex < 2;AxisIndex++)
149   Если (Data.TangentBasisComponents[AxisIndex].VertexBuffer != NULL)
151     Вызывает Elements.Add(AccessStreamComponent(Data.TangentBasisComponents[AxisIndex],TangentBasisAttributes[AxisIndex], InOutStreams))
155 Если (Data.ColorComponentsSRV == nullptr)
157   Записывает в Data.ColorComponentsSRV значение GNullColorVertexBuffer.VertexBufferSRV
158   Записывает в Data.ColorIndexMask значение 0
162 Если (Data.ColorComponent.VertexBuffer != NULL)
164   Вызывает Elements.Add(AccessStreamComponent(Data.ColorComponent,3, InOutStreams))
166 Иначе
170   Объявляет — FVertexStreamComponent NullColorComponent(&GNullColorVertexBuffer, 0, 0, VET_Color, EVertexStreamUsage::ManualFetch);
171   Вызывает Elements.Add(AccessStreamComponent(NullColorComponent, 3, InOutStreams))
174 Если (Data.TextureCoordinates.Num())
176   Объявляет — const int32 BaseTexCoordAttribute = 4;
177   Вызывает AddStaticMeshTextureCoordinateElements(BaseTexCoordAttribute, Data.TextureCoordinates, Elements, InOutStreams)
```

<a id="sym-1339169"></a>

## FMeshParticleVertexFactory::InitRHI

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 181 · function

```
void FMeshParticleVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 181–199

```
183 Объявляет — FVertexDeclarationElementList Elements;
184 Вызывает GetVertexElements(GMaxRHIFeatureLevel, DynamicVertexStride, DynamicParameterVertexStride, Data, Elements, Streams)
187 Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)
189   Записывает в PrevTransformBuffer.NumBytes значение 0
190   Записывает в PrevTransformBuffer.Buffer значение GDummyPrevTransformBuffer.GetVB()
191   Записывает в PrevTransformBuffer.SRV значение GDummyPrevTransformBuffer.GetSRV()
194 Если (Streams.Num() > 0)
196   Вызывает InitDeclaration(Elements)
197   Вызывает check(IsValidRef(GetDeclaration()))
```

<a id="sym-1339170"></a>

## FMeshParticleVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 201 · function

```
void FMeshParticleVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,int32 InDynamicVertexStride,int32 InDynamicParameterVertexStride,FDataType & Data,FVertexDeclarationElementList & Elements)
```

AST · строки 201–205

```
203 Объявляет — FVertexStreamList InOutStreams;
204 Вызывает GetVertexElements(FeatureLevel, InDynamicVertexStride, InDynamicParameterVertexStride, Data, Elements, InOutStreams)
```

<a id="sym-1339171"></a>

## FMeshParticleVertexFactory::SetInstanceBuffer

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 207 · function

```
void FMeshParticleVertexFactory::SetInstanceBuffer(const FVertexBuffer * InstanceBuffer,uint32 StreamOffset,uint32 Stride)
```

AST · строки 207–213

```
209 Вызывает ensure(Stride == DynamicVertexStride)
210 Записывает в Streams[0].VertexBuffer значение InstanceBuffer
211 Записывает в Streams[0].Offset значение StreamOffset
212 Записывает в Streams[0].Stride значение Stride
```

<a id="sym-1339172"></a>

## FMeshParticleVertexFactory::SetDynamicParameterBuffer

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 215 · function

```
void FMeshParticleVertexFactory::SetDynamicParameterBuffer(const FVertexBuffer * InDynamicParameterBuffer,uint32 StreamOffset,uint32 Stride)
```

AST · строки 215–231

```
217 Если (InDynamicParameterBuffer)
219   Записывает в Streams[1].VertexBuffer значение InDynamicParameterBuffer
220   Вызывает ensure(Stride == DynamicParameterVertexStride)
221   Записывает в Streams[1].Stride значение DynamicParameterVertexStride
222   Записывает в Streams[1].Offset значение StreamOffset
224 Иначе
226   Записывает в Streams[1].VertexBuffer значение &GNullDynamicParameterVertexBuffer
227   Вызывает ensure(DynamicParameterVertexStride == 0)
228   Записывает в Streams[1].Stride значение 0
229   Записывает в Streams[1].Offset значение 0
```

<a id="sym-1339173"></a>

## FMeshParticleVertexFactory::LockPreviousTransformBuffer

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 233 · function

```
uint8 * FMeshParticleVertexFactory::LockPreviousTransformBuffer(FRHICommandListBase & RHICmdList,uint32 ParticleCount)
```

AST · строки 233–250

```
235 Объявляет — const static uint32 ElementSize = sizeof(FVector4f);
236 Объявляет — const static uint32 ParticleSize = ElementSize * 3;
237 Объявляет — const uint32 AllocationRequest = ParticleCount * ParticleSize;
239 Вызывает check(!PrevTransformBuffer.MappedBuffer)
241 Если (AllocationRequest > PrevTransformBuffer.NumBytes)
243   Вызывает PrevTransformBuffer.Release()
244   Вызывает PrevTransformBuffer.Initialize(RHICmdList, TEXT("PrevTransformBuffer"), ElementSize, ParticleCount * 3, PF_A32B32G32R32F, BUF_Dynamic)
247 Вызывает PrevTransformBuffer.Lock(RHICmdList)
249 Возвращает PrevTransformBuffer.MappedBuffer
```

<a id="sym-1339174"></a>

## FMeshParticleVertexFactory::UnlockPreviousTransformBuffer

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 252 · function

```
void FMeshParticleVertexFactory::UnlockPreviousTransformBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 252–257

```
254 Вызывает check(PrevTransformBuffer.MappedBuffer)
256 Вызывает PrevTransformBuffer.Unlock(RHICmdList)
```

<a id="sym-1339175"></a>

## FMeshParticleVertexFactory::GetPreviousTransformBufferSRV

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 259 · function

```
FRHIShaderResourceView * FMeshParticleVertexFactory::GetPreviousTransformBufferSRV() const
```

AST · строки 259–262

```
261 Возвращает PrevTransformBuffer.SRV
```

<a id="sym-1339176"></a>

## FMeshParticleVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 264 · function

```
void FMeshParticleVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 264–276

```
266 Вызывает FParticleVertexFactoryBase::ModifyCompilationEnvironment(Parameters, OutEnvironment)
269 Вызывает OutEnvironment.SetDefine(TEXT("PARTICLE_MESH_FACTORY"), TEXT("1"))
270 Вызывает OutEnvironment.SetDefine(TEXT("PARTICLE_MESH_INSTANCED"), TEXT("1"))
272 Если (RHISupportsManualVertexFetch(Parameters.Platform))
274   Вызывает OutEnvironment.SetDefineIfUnset(TEXT("MANUAL_VERTEX_FETCH"), TEXT("1"))
```

<a id="sym-1339177"></a>

## FMeshParticleVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 278 · function

```
bool FMeshParticleVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 278–281

```
280 Возвращает (Parameters.MaterialParameters.bIsUsedWithMeshParticles || Parameters.MaterialParameters.bIsSpecialEngineMaterial)
```

<a id="sym-1339178"></a>

## FMeshParticleVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 286 · function

```
void FMeshParticleVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

AST · строки 286–331

```
288 Вызывает check(VertexInputStreamType == EVertexInputStreamType::Default)
293 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float3, 0, 0, false))
296 Вызывает Elements.Add(FVertexElement(1, 0, VET_PackedNormal, 1, 0, false))
297 Вызывает Elements.Add(FVertexElement(2, 4, VET_PackedNormal, 2, 0, false))
300 Вызывает Elements.Add(FVertexElement(3, 0, VET_Color, 3, 0, false))
303 Вызывает Elements.Add(FVertexElement(4, 0, VET_Half4, 4, 0, false))
304 Вызывает Elements.Add(FVertexElement(5, 4, VET_Half4, 5, 0, false))
305 Вызывает Elements.Add(FVertexElement(6, 8, VET_Half4, 6, 0, false))
306 Вызывает Elements.Add(FVertexElement(7, 12, VET_Half4, 7, 0, false))
312 Вызывает Elements.Add(FVertexElement(8, 0, VET_Float4, 8, 0, true))
313 Вызывает Elements.Add(FVertexElement(9, 0, VET_Float4, 9, 0, true))
314 Вызывает Elements.Add(FVertexElement(10, 0, VET_Float4, 10, 0, true))
317 Вызывает Elements.Add(FVertexElement(11, 0, VET_Short4, 11, 0, true))
320 Вызывает Elements.Add(FVertexElement(12, 0, VET_Float2, 12, 0, true))
323 Вызывает Elements.Add(FVertexElement(13, 0, VET_Float4, 13, 0, true))
326 Вызывает Elements.Add(FVertexElement(14, 0, VET_Float4, 14, 0, true))
329 Вызывает Elements.Add(FVertexElement(15, 0, VET_Float4, 15, 0, true))
```

<a id="sym-1339179"></a>

## FMeshParticleVertexFactory::SetData

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 333 · function

```
void FMeshParticleVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FDataType & InData)
```

AST · строки 333–337

```
335 Записывает в Data значение InData
336 Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1339180"></a>

## FMeshParticleVertexFactory::SetData

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 339 · function

```
void FMeshParticleVertexFactory::SetData(const FDataType & InData)
```

AST · строки 339–342

```
341 Вызывает SetData(FRHICommandListImmediate::Get(), InData)
```

<a id="sym-1339181"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/MeshParticleVertexFactory.cpp, строка 344 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FMeshParticleVertexFactory,SF_Vertex,FMeshParticleVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1339182"></a>

## FMeshReductionSettings::FMeshReductionSettings

Source/Runtime/Engine/Private/MeshReductionSettings.cpp, строка 7 · function

```
FMeshReductionSettings::FMeshReductionSettings()
```

AST · строки 7–29

```
8 Инициализирует — : PercentTriangles(1.0f) , MaxNumOfTriangles(MAX_uint32) , PercentVertices(1.0f) , MaxNumOfVerts(MAX_uint32) , MaxDeviation(0.0f) , PixelError(8.0f) , WeldingThreshold(0.0f) , HardAngleThreshold(80.0f) , BaseLODModel(0) , SilhouetteImportance(EMeshFeatureImportance::Normal) , TextureImportance(EMeshFeatureImportance::Normal) , ShadingImportance(EMeshFeatureImportance::Normal) , bRecalculateNormals(false) , bGenerateUniqueLightmapUVs(false) , bKeepSymmetry(false) , bVisibilityAided(false) , bCullOccluded(false) , TerminationCriterion(EStaticMeshReductionTerimationCriterion::Triangles) , VisibilityAggressiveness(EMeshFeatureImportance::Lowest) , VertexColorImportance(EMeshFeatureImportance::Off)
28 Пустое тело функции.
```

<a id="sym-1339183"></a>

## FMeshReductionSettings::operator ==

Source/Runtime/Engine/Private/MeshReductionSettings.cpp, строка 31 · function

```
bool FMeshReductionSettings::operator ==(const FMeshReductionSettings & Other) const
```

AST · строки 31–54

```
33 Возвращает TerminationCriterion == Other.TerminationCriterion && PercentVertices == Other.PercentVertices && PercentTriangles == Other.PercentTriangles && MaxNumOfTriangles == Other.MaxNumOfTriangles && MaxNumOfVerts == Other.MaxNumOfVerts && MaxDeviation == Other.MaxDeviation && PixelError == Other.PixelError && WeldingThreshold == Other.WeldingThreshold && HardAngleThreshold == Other.HardAngleThreshold && SilhouetteImportance == Other.SilhouetteImportance && TextureImportance == Other.TextureImportance && ShadingImportance == Other.ShadingImportance && bRecalculateNormals == Other.bRecalculateNormals && BaseLODModel == Other.BaseLODModel && bGenerateUniqueLightmapUVs == Other.bGenerateUniqueLightmapUVs && bKeepSymmetry == Other.bKeepSymmetry && bVisibilityAided == Other.bVisibilityAided && bCullOccluded == Other.bCullOccluded && VisibilityAggressiveness == Other.VisibilityAggressiveness && VertexColorImportance == Other.VertexColorImportance
```

<a id="sym-1339184"></a>

## FMeshReductionSettings::operator !=

Source/Runtime/Engine/Private/MeshReductionSettings.cpp, строка 56 · function

```
bool FMeshReductionSettings::operator !=(const FMeshReductionSettings & Other) const
```

AST · строки 56–59

```
58 Возвращает !(*this == Other)
```

<a id="sym-1339185"></a>

## UMeshSimplificationSettings::UMeshSimplificationSettings

Source/Runtime/Engine/Private/MeshSimplificationSettings.cpp, строка 20 · function

```
UMeshSimplificationSettings::UMeshSimplificationSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-1339186"></a>

## UMeshSimplificationSettings::GetContainerName

Source/Runtime/Engine/Private/MeshSimplificationSettings.cpp, строка 25 · function

```
FName UMeshSimplificationSettings::GetContainerName() const
```

AST · строки 25–29

```
27 Объявляет — static const FName ContainerName("Project");
28 Возвращает ContainerName
```

<a id="sym-1339187"></a>

## UMeshSimplificationSettings::GetCategoryName

Source/Runtime/Engine/Private/MeshSimplificationSettings.cpp, строка 31 · function

```
FName UMeshSimplificationSettings::GetCategoryName() const
```

AST · строки 31–35

```
33 Объявляет — static const FName EditorCategoryName("Editor");
34 Возвращает EditorCategoryName
```

<a id="sym-1339188"></a>

## UMeshSimplificationSettings::SetMeshReductionModuleName

Source/Runtime/Engine/Private/MeshSimplificationSettings.cpp, строка 37 · function

```
void UMeshSimplificationSettings::SetMeshReductionModuleName(FName InMeshReductionModuleName)
```

AST · строки 37–41

```
39 Записывает в MeshReductionModuleName значение InMeshReductionModuleName
40 Вызывает CVarMeshReductionModule->Set(*MeshReductionModuleName.ToString())
```

<a id="sym-1339189"></a>

## UMeshSimplificationSettings::PostInitProperties

Source/Runtime/Engine/Private/MeshSimplificationSettings.cpp, строка 43 · function

```
void UMeshSimplificationSettings::PostInitProperties()
```

AST · строки 43–65

```
45 Вызывает Super::PostInitProperties()
47 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает FModuleManager::Get().LoadModule("MeshUtilities")
58   Объявляет — IMeshReductionManagerModule& MeshReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
59   Если (IsTemplate())
61     Вызывает FModuleManager::Get().LoadModule("MeshReductionInterface")
62     Вызывает ImportConsoleVariableValues()
```

<a id="sym-1339190"></a>

## UMeshSimplificationSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/MeshSimplificationSettings.cpp, строка 70 · function

```
void UMeshSimplificationSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 70–78

```
72 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
74 Если (PropertyChangedEvent.Property)
76   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1339191"></a>

## FMeshVertexPainter::PaintVerticesSingleColor

Source/Runtime/Engine/Private/MeshVertexPainter/MeshVertexPainter.cpp, строка 11 · function

```
void FMeshVertexPainter::PaintVerticesSingleColor(UStaticMeshComponent * StaticMeshComponent,const FLinearColor & FillColor,bool bConvertToSRGB)
```

AST · строки 11–48

```
13 Если (!StaticMeshComponent || !StaticMeshComponent->GetStaticMesh())
15   Завершает вызов без значения
18 Объявляет — const int32 NumMeshLODs = StaticMeshComponent->GetStaticMesh()->GetNumLODs();
19 Вызывает StaticMeshComponent->SetLODDataCount(NumMeshLODs, NumMeshLODs)
21 Объявляет — const FColor Color = FillColor.ToFColor(bConvertToSRGB);
23 Объявляет — uint32 LODIndex = 0;
24 Перебор — for (FStaticMeshComponentLODInfo& LODInfo : StaticMeshComponent->LODData)
26   Вызывает StaticMeshComponent->RemoveInstanceVertexColorsFromLOD(LODIndex)
27   Вызывает check(LODInfo.OverrideVertexColors == nullptr)
29   Объявляет — const FStaticMeshLODResources& LODModel = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
30   Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LODModel.VertexBuffers.PositionVertexBuffer;
31   Объявляет — const uint32 NumVertices = PositionVertexBuffer.GetNumVertices();
33   Записывает в LODInfo.OverrideVertexColors значение new FColorVertexBuffer
34   Вызывает LODInfo.OverrideVertexColors->InitFromSingleColor(Color, NumVertices)
36   Вызывает BeginInitResource(LODInfo.OverrideVertexColors)
38   Операция — LODIndex++
41 Ветка препроцессора — #if WITH_EDITORONLY_DATA
42   Вызывает StaticMeshComponent->CachePaintedDataIfNecessary()
44 Вызывает StaticMeshComponent->MarkRenderStateDirty()
47 Записывает в StaticMeshComponent->bEnableVertexColorMeshPainting значение false
```

<a id="sym-1339192"></a>

## FMeshVertexPainter::PaintVerticesLerpAlongAxis

Source/Runtime/Engine/Private/MeshVertexPainter/MeshVertexPainter.cpp, строка 50 · function

```
void FMeshVertexPainter::PaintVerticesLerpAlongAxis(UStaticMeshComponent * StaticMeshComponent,const FLinearColor & StartColor,const FLinearColor & EndColor,EVertexPaintAxis Axis,bool bConvertToSRGB)
```

AST · строки 50–117

```
52 Объявляет — TObjectPtr<UStaticMesh> StaticMesh;
53 Если (!StaticMeshComponent || !(StaticMesh = StaticMeshComponent->GetStaticMesh()))
55   Завершает вызов без значения
57 Если (!StaticMesh->bAllowCPUAccess)
59   Ветка препроцессора — #if WITH_EDITOR
60     Вызывает UE_LOGF(LogStaticMesh, Warning, "bAllowCPUAccess should be set to true for StaticMesh '%ls' before calling PaintVerticesLerpAlongAxis(), otherwise the mesh geometry data isn't accessible when packed.", *StaticMesh->GetName())
64     Ветка препроцессора — #else
65       Вызывает UE_LOGF(LogStaticMesh, Error, "bAllowCPUAccess must be set to true for StaticMesh '%ls' before calling PaintVerticesLerpAlongAxis(), otherwise the mesh geometry data isn't accessible when packed.", *StaticMesh->GetName())
69       Завершает вызов без значения
73 Объявляет — const FBoxSphereBounds Bounds = StaticMesh->GetBounds();
74 Объявляет — const FBox Box = Bounds.GetBox();
75 Операция — static_assert(static_cast<int32>(EVertexPaintAxis::X) == 0, "EVertexPaintAxis not correctly defined");
76 Объявляет — const float AxisMin = Box.Min.Component(static_cast<int32>(Axis));
77 Объявляет — const float AxisMax = Box.Max.Component(static_cast<int32>(Axis));
79 Объявляет — const int32 NumMeshLODs = StaticMesh->GetNumLODs();
80 Вызывает StaticMeshComponent->SetLODDataCount(NumMeshLODs, NumMeshLODs)
82 Объявляет — uint32 LODIndex = 0;
83 Перебор — for (FStaticMeshComponentLODInfo& LODInfo : StaticMeshComponent->LODData)
85   Вызывает StaticMeshComponent->RemoveInstanceVertexColorsFromLOD(LODIndex)
86   Вызывает check(LODInfo.OverrideVertexColors == nullptr)
88   Объявляет — const FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[LODIndex];
89   Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LODModel.VertexBuffers.PositionVertexBuffer;
90   Объявляет — const uint32 NumVertices = PositionVertexBuffer.GetNumVertices();
92   Объявляет — TArray<FColor> VertexColors;
93   Вызывает VertexColors.AddZeroed(NumVertices)
95   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
97     Объявляет — const FVector3f& VertexPosition = PositionVertexBuffer.VertexPosition(VertexIndex);
98     Объявляет — const FLinearColor Color = FMath::Lerp(StartColor, EndColor, (VertexPosition.Component(static_cast<int32>(Axis)) - AxisMin) / (AxisMax - AxisMin));
99     Записывает в VertexColors[VertexIndex] значение Color.ToFColor(bConvertToSRGB)
102   Записывает в LODInfo.OverrideVertexColors значение new FColorVertexBuffer
103   Вызывает LODInfo.OverrideVertexColors->InitFromColorArray(VertexColors)
105   Вызывает BeginInitResource(LODInfo.OverrideVertexColors)
107   Операция — LODIndex++
110 Ветка препроцессора — #if WITH_EDITORONLY_DATA
111   Вызывает StaticMeshComponent->CachePaintedDataIfNecessary()
113 Вызывает StaticMeshComponent->MarkRenderStateDirty()
116 Записывает в StaticMeshComponent->bEnableVertexColorMeshPainting значение false
```

<a id="sym-1339193"></a>

## FMeshVertexPainter::RemovePaintedVertices

Source/Runtime/Engine/Private/MeshVertexPainter/MeshVertexPainter.cpp, строка 119 · function

```
void FMeshVertexPainter::RemovePaintedVertices(UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 119–136

```
121 Если (!StaticMeshComponent || !StaticMeshComponent->GetStaticMesh())
123   Завершает вызов без значения
126 Объявляет — uint32 LODIndex = 0;
127 Перебор — for (FStaticMeshComponentLODInfo& LODInfo : StaticMeshComponent->LODData)
129   Вызывает StaticMeshComponent->RemoveInstanceVertexColorsFromLOD(LODIndex)
130   Вызывает check(LODInfo.OverrideVertexColors == nullptr)
131   Операция — LODIndex++
134 Вызывает StaticMeshComponent->MarkRenderStateDirty()
135 Записывает в StaticMeshComponent->bEnableVertexColorMeshPainting значение true
```

<a id="sym-1339194"></a>

## UMeshVertexPainterKismetLibrary::PaintVerticesSingleColor

Source/Runtime/Engine/Private/MeshVertexPainter/MeshVertexPainterKismetLibrary.cpp, строка 9 · function

```
void UMeshVertexPainterKismetLibrary::PaintVerticesSingleColor(UStaticMeshComponent * StaticMeshComponent,const FLinearColor & FillColor,bool bConvertToSRGB)
```

Передаёт управление FMeshVertexPainter::PaintVerticesSingleColor с аргументами StaticMeshComponent, FillColor, bConvertToSRGB. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает FMeshVertexPainter::PaintVerticesSingleColor(StaticMeshComponent, FillColor, bConvertToSRGB)
```

<a id="sym-1339195"></a>

## UMeshVertexPainterKismetLibrary::PaintVerticesLerpAlongAxis

Source/Runtime/Engine/Private/MeshVertexPainter/MeshVertexPainterKismetLibrary.cpp, строка 14 · function

```
void UMeshVertexPainterKismetLibrary::PaintVerticesLerpAlongAxis(UStaticMeshComponent * StaticMeshComponent,const FLinearColor & StartColor,const FLinearColor & EndColor,EVertexPaintAxis Axis,bool bConvertToSRGB)
```

Передаёт управление FMeshVertexPainter::PaintVerticesLerpAlongAxis с аргументами StaticMeshComponent, StartColor, EndColor, Axis, bConvertToSRGB. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FMeshVertexPainter::PaintVerticesLerpAlongAxis(StaticMeshComponent, StartColor, EndColor, Axis, bConvertToSRGB)
```

<a id="sym-1339196"></a>

## UMeshVertexPainterKismetLibrary::RemovePaintedVertices

Source/Runtime/Engine/Private/MeshVertexPainter/MeshVertexPainterKismetLibrary.cpp, строка 19 · function

```
void UMeshVertexPainterKismetLibrary::RemovePaintedVertices(UStaticMeshComponent * StaticMeshComponent)
```

Передаёт управление FMeshVertexPainter::RemovePaintedVertices с аргументами StaticMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FMeshVertexPainter::RemovePaintedVertices(StaticMeshComponent)
```

<a id="sym-1339197"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Misc/StatusLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogGlobalStatus)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1339198"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Model.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogModel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1339199"></a>

## FBspSurf::IsHiddenEd

Source/Runtime/Engine/Private/Model.cpp, строка 32 · function

```
bool FBspSurf::IsHiddenEd() const
```

AST · строки 32–35

```
34 Возвращает bHiddenEdTemporary || bHiddenEdLevel || bHiddenEdLayer
```

<a id="sym-1339200"></a>

## FBspSurf::IsHiddenEdAtStartup

Source/Runtime/Engine/Private/Model.cpp, строка 42 · function

```
bool FBspSurf::IsHiddenEdAtStartup() const
```

AST · строки 42–45

```
44 Возвращает ( ( PolyFlags & PF_HiddenEd ) != 0 )
```

<a id="sym-1339201"></a>

## ModelUpdateHash

Source/Runtime/Engine/Private/Model.cpp, строка 53 · function

```
void ModelUpdateHash(FBlake3 & Builder,const TObjectPtr<T> & Object)
```

AST · строки 53–66

```
57 Объявляет — FString PathName = Object.GetPathName();
58 Если (PathName.IsEmpty())
60   Вызывает Builder.Update(TEXT(""), 0)
62 Иначе
64   Вызывает Builder.Update(*PathName, PathName.Len() * sizeof(PathName[0]))
```

<a id="sym-1339202"></a>

## ModelUpdateHash

Source/Runtime/Engine/Private/Model.cpp, строка 67 · function

```
void ModelUpdateHash(FBlake3 & Builder,UObject * Object)
```

AST · строки 67–80

```
71 Объявляет — FString PathName = Object ? Object->GetPathName() : TEXT("");
72 Если (PathName.IsEmpty())
74   Вызывает Builder.Update(TEXT(""), 0)
76 Иначе
78   Вызывает Builder.Update(*PathName, PathName.Len() * sizeof(PathName[0]))
```

<a id="sym-1339203"></a>

## operator <<

Source/Runtime/Engine/Private/Model.cpp, строка 83 · function

```
FArchive & operator <<(FArchive & Ar,FBspSurf & Surf)
```

Границы Ctags · строки 83–105

```
85 Операция — Ar << Surf.Material
86 Операция — Ar << Surf.PolyFlags
87 Операция — Ar << Surf.pBase << Surf.vNormal
88 Операция — Ar << Surf.vTextureU << Surf.vTextureV
89 Операция — Ar << Surf.iBrushPoly
90 Операция — Ar << Surf.Actor
91 Операция — Ar << Surf.Plane
92 Операция — Ar << Surf.LightMapScale
93 Операция — Ar << Surf.iLightmassIndex
97 Если ( Ar.IsTransacting() )
99   Операция — Ar << Surf.bHiddenEdTemporary
100   Операция — Ar << Surf.bHiddenEdLevel
101   Операция — Ar << Surf.bHiddenEdLayer
104 Возвращает Ar
```

<a id="sym-1339204"></a>

## UpdateHash

Source/Runtime/Engine/Private/Model.cpp, строка 108 · function

```
void UpdateHash(FBlake3 & Builder,const FBspSurf & Surf)
```

AST · строки 108–121

```
110 Вызывает ModelUpdateHash(Builder, Surf.Material)
111 Вызывает Builder.Update(&Surf.PolyFlags, sizeof(Surf.PolyFlags))
112 Вызывает Builder.Update(&Surf.pBase, sizeof(Surf.pBase))
113 Вызывает Builder.Update(&Surf.vNormal, sizeof(Surf.vNormal))
114 Вызывает Builder.Update(&Surf.vTextureU, sizeof(Surf.vTextureU))
115 Вызывает Builder.Update(&Surf.vTextureV, sizeof(Surf.vTextureV))
116 Вызывает Builder.Update(&Surf.iBrushPoly, sizeof(Surf.iBrushPoly))
117 Вызывает ModelUpdateHash(Builder, Surf.Actor)
118 Вызывает Builder.Update(&Surf.Plane, sizeof(Surf.Plane))
119 Вызывает Builder.Update(&Surf.LightMapScale, sizeof(Surf.LightMapScale))
120 Вызывает Builder.Update(&Surf.iLightmassIndex, sizeof(Surf.iLightmassIndex))
```

<a id="sym-1339205"></a>

## FBspSurf::AddReferencedObjects

Source/Runtime/Engine/Private/Model.cpp, строка 124 · function

```
void FBspSurf::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 124–128

```
126 Вызывает Collector.AddReferencedObject( Material )
127 Вызывает Collector.AddReferencedObject( Actor )
```

<a id="sym-1339206"></a>

## operator <<

Source/Runtime/Engine/Private/Model.cpp, строка 130 · function

```
FArchive & operator <<(FArchive & Ar,FPoly & Poly)
```

Границы Ctags · строки 130–144

```
132 Объявляет — int32 LegacyNumVertices = Poly.Vertices.Num();
133 Операция — Ar << Poly.Base << Poly.Normal << Poly.TextureU << Poly.TextureV
134 Операция — Ar << Poly.Vertices
135 Операция — Ar << Poly.PolyFlags
136 Операция — Ar << Poly.Actor << Poly.ItemName
137 Операция — Ar << Poly.Material
138 Операция — Ar << Poly.iLink << Poly.iBrushPoly
139 Операция — Ar << Poly.LightMapScale
140 Операция — Ar << Poly.LightmassSettings
141 Операция — Ar << Poly.RulesetVariation
143 Возвращает Ar
```

<a id="sym-1339207"></a>

## operator <<

Source/Runtime/Engine/Private/Model.cpp, строка 146 · function

```
FArchive & operator <<(FArchive & Ar,FBspNode & N)
```

Границы Ctags · строки 146–178

```
152 Операция — Ar << N.Plane
153 Операция — Ar << N.iVertPool << N.iSurf << N.iVertexIndex << N.ComponentIndex << N.ComponentNodeIndex << N.ComponentElementIndex
160 Операция — Ar << N.iBack << N.iFront << N.iPlane << N.iCollisionBound << N.iZone[0] << N.iZone[1] << N.NumVertices << N.NodeFlags << N.iLeaf[0] << N.iLeaf[1]
171 Если ( Ar.IsLoading() )
174   Обновляет N.NodeFlags операцией &= с ~(NF_IsNew|NF_IsFront|NF_IsBack)
177 Возвращает Ar
```

<a id="sym-1339208"></a>

## operator <<

Source/Runtime/Engine/Private/Model.cpp, строка 180 · function

```
FArchive & operator <<(FArchive & Ar,FZoneProperties & P)
```

Границы Ctags · строки 180–187

```
182 Операция — Ar << P.ZoneActor << P.Connectivity << P.Visibility << P.LastRenderTime
186 Возвращает Ar
```

<a id="sym-1339209"></a>

## operator <<

Source/Runtime/Engine/Private/Model.cpp, строка 196 · function

```
FArchive & operator <<(FArchive & Ar,FModelVertex & V)
```

Границы Ctags · строки 196–218

```
198 Операция — Ar << V.Position
200 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::IncreaseNormalPrecision)
202   Объявляет — FDeprecatedSerializedPackedNormal Temp;
203   Операция — Ar << Temp
204   Записывает в V.TangentX значение Temp
205   Операция — Ar << Temp
206   Записывает в V.TangentZ значение Temp
208 Иначе
210   Операция — Ar << V.TangentX
211   Операция — Ar << V.TangentZ
214 Операция — Ar << V.TexCoord
215 Операция — Ar << V.ShadowTexCoord
217 Возвращает Ar
```

<a id="sym-1339210"></a>

## operator <<

Source/Runtime/Engine/Private/Model.cpp, строка 220 · function

```
FArchive & operator <<(FArchive & Ar,FDepecatedModelVertex & V)
```

Границы Ctags · строки 220–229

```
222 Операция — Ar << V.Position
223 Операция — Ar << V.TangentX
224 Операция — Ar << V.TangentZ
225 Операция — Ar << V.TexCoord
226 Операция — Ar << V.ShadowTexCoord
228 Возвращает Ar
```

<a id="sym-1339211"></a>

## FNodeGroup::~FNodeGroup

Source/Runtime/Engine/Private/Model.cpp, строка 231 · prototype

```
FNodeGroup::~FNodeGroup()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1339212"></a>

## UModel::Serialize

Source/Runtime/Engine/Private/Model.cpp, строка 237 · function

```
void UModel::Serialize(FArchive & Ar)
```

AST · строки 237–368

```
239 Вызывает Super::Serialize( Ar )
241 Объявляет — const int32 StripVertexBufferFlag = 1;
242 Объявляет — FStripDataFlags StripFlags( Ar, GetOuter() && GetOuter()->IsA(ABrush::StaticClass()) ? StripVertexBufferFlag : static_cast<int32>(FStripDataFlags::EStrippedData::None) );
244 Операция — Ar << Bounds
246 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_BSP_UNDO_FIX )
248   Объявляет — TTransArray<FVector3f> OldVectors(this);
249   Объявляет — TTransArray<FVector3f> OldPoints(this);
250   Объявляет — TTransArray<FBspNode> OldNodes(this);
251   Вызывает OldVectors.BulkSerialize(Ar)
252   Вызывает OldPoints.BulkSerialize(Ar)
253   Вызывает OldNodes.BulkSerialize(Ar)
255   Записывает в Vectors значение OldVectors
256   Записывает в Points значение OldPoints
257   Записывает в Nodes значение OldNodes
259 Иначе
261   Вызывает Vectors.BulkSerialize(Ar)
262   Вызывает Points.BulkSerialize(Ar)
263   Вызывает Nodes.BulkSerialize(Ar)
265 Если ( Ar.IsLoading() )
267   Цикл — for( int32 NodeIndex=0; NodeIndex<Nodes.Num(); NodeIndex++ )
269     Обновляет Nodes[NodeIndex].NodeFlags операцией &= с ~(NF_IsNew|NF_IsFront|NF_IsBack)
273 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_BSP_UNDO_FIX )
275   Объявляет — TTransArray<FBspSurf> OldSurfs(this);
276   Объявляет — TTransArray<FVert> OldVerts(this);
278   Операция — Ar << OldSurfs
279   Вызывает OldVerts.BulkSerialize(Ar)
281   Записывает в Surfs значение OldSurfs
282   Записывает в Verts значение OldVerts
284 Иначе
286   Операция — Ar << Surfs
287   Вызывает Verts.BulkSerialize(Ar)
290 Если ( Ar.IsLoading() && Ar.UEVer() < VER_UE4_REMOVE_ZONES_FROM_MODEL)
292   Объявляет — int32 NumZones;
293   Операция — Ar << NumSharedSides << NumZones
295   Объявляет — FZoneProperties DummyZones[FBspNode::MAX_ZONES];
296   Цикл — for( int32 i=0; i<NumZones; i++ )
298     Операция — Ar << DummyZones[i]
301 Иначе
303   Операция — Ar << NumSharedSides
306 Ветка препроцессора — #if WITH_EDITOR
307   Объявляет — bool bHasEditorOnlyData = !Ar.IsFilterEditorOnly();
309   Если ( Ar.UEVer() < VER_UE4_REMOVE_UNUSED_UPOLYS_FROM_UMODEL )
311     Записывает в bHasEditorOnlyData значение true
315   Если ( bHasEditorOnlyData )
317     Операция — Ar << Polys
318     Вызывает LeafHulls.BulkSerialize( Ar )
319     Вызывает Leaves.BulkSerialize( Ar )
321   Ветка препроцессора — #else
322     Объявляет — bool bHasEditorOnlyData = !Ar.IsFilterEditorOnly();
324     Если ( Ar.UEVer() < VER_UE4_REMOVE_UNUSED_UPOLYS_FROM_UMODEL )
326       Записывает в bHasEditorOnlyData значение true
329     Если ((Ar.IsLoading() || Ar.IsSaving()) && bHasEditorOnlyData)
331       Объявляет — UPolys* DummyPolys = NULL;
332       Операция — Ar << DummyPolys
334       Объявляет — TArray<int32> DummyLeafHulls;
335       Вызывает DummyLeafHulls.BulkSerialize( Ar )
337       Объявляет — TArray<FLeaf> DummyLeaves;
338       Вызывает DummyLeaves.BulkSerialize( Ar )
342 Операция — Ar << RootOutside << Linked
344 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_REMOVE_ZONES_FROM_MODEL)
346   Объявляет — TArray<int32> DummyPortalNodes;
347   Вызывает DummyPortalNodes.BulkSerialize( Ar )
350 Операция — Ar << NumUniqueVertices
352 Если ( StripFlags.IsEditorDataStripped() == false || StripFlags.IsClassDataStripped( StripVertexBufferFlag ) == false )
354   Операция — Ar << VertexBuffer
357 Ветка препроцессора — #if WITH_EDITOR
358   Если (GIsEditor)
360     Вызывает CalculateUniqueVertCount()
365 Операция — Ar << LightingGuid
367 Операция — Ar << LightmassSettings
```

<a id="sym-1339213"></a>

## UModel::AddReferencedObjects

Source/Runtime/Engine/Private/Model.cpp, строка 370 · function

```
void UModel::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 370–382

```
372 Объявляет — UModel* This = CastChecked<UModel>(InThis);
373 Ветка препроцессора — #if WITH_EDITOR
374   Вызывает Collector.AddReferencedObject( This->Polys, This )
376 Цикл — for( int32 Index = 0; Index < This->Surfs.Num(); Index++ )
378   Вызывает This->Surfs[ Index ].AddReferencedObjects( Collector )
381 Вызывает Super::AddReferencedObjects( This, Collector )
```

<a id="sym-1339214"></a>

## UModel::CalculateUniqueVertCount

Source/Runtime/Engine/Private/Model.cpp, строка 385 · function

```
void UModel::CalculateUniqueVertCount()
```

AST · строки 385–416

```
387 Записывает в NumUniqueVertices значение Points.Num()
389 Если (NumUniqueVertices == 0 && Polys != NULL)
391   Объявляет — TArray<FVector> UniquePoints;
393   Цикл — for(int32 PolyIndex(0); PolyIndex < Polys->Element.Num(); ++PolyIndex)
395     Цикл — for(int32 VertIndex(0); VertIndex < Polys->Element[PolyIndex].Vertices.Num(); ++VertIndex)
397       Объявляет — bool bAlreadyAdded(false);
398       Цикл — for(int32 UniqueIndex(0); UniqueIndex < UniquePoints.Num(); ++UniqueIndex)
400         Если ((FVector)Polys->Element[PolyIndex].Vertices[VertIndex] == UniquePoints[UniqueIndex])
402           Записывает в bAlreadyAdded значение true
403           Выходит из ближайшего цикла или switch — break;
407       Если (!bAlreadyAdded)
409         Вызывает UniquePoints.Push((FVector)Polys->Element[PolyIndex].Vertices[VertIndex])
414   Записывает в NumUniqueVertices значение UniquePoints.Num()
```

<a id="sym-1339215"></a>

## UModel::PostLoad

Source/Runtime/Engine/Private/Model.cpp, строка 419 · function

```
void UModel::PostLoad()
```

AST · строки 419–454

```
421 Вызывает Super::PostLoad()
423 Если ( FApp::CanEverRender() && !HasAnyFlags(RF_ClassDefaultObject) )
425   Вызывает UpdateVertices()
430 Если ( GIsEditor )
432   Цикл — for ( TArray<FBspSurf>::TIterator SurfIter( Surfs ); SurfIter; ++SurfIter )
434     Объявляет — FBspSurf& CurSurf = *SurfIter;
435     Записывает в CurSurf.bHiddenEdTemporary значение ( ( CurSurf.PolyFlags & PF_HiddenEd ) != 0 )
436     Записывает в CurSurf.bHiddenEdLevel значение 0
437     Ветка препроцессора — #if WITH_EDITOR
438       Записывает в CurSurf.bHiddenEdLayer значение CurSurf.Actor ? CurSurf.Actor->bHiddenEdLayer : 0
439       Ветка препроцессора — #else
440         Записывает в CurSurf.bHiddenEdLayer значение 0
444   Ветка препроцессора — #if WITH_EDITOR
445     Если (ABrush* Owner = Cast<ABrush>(GetOuter()))
447       Записывает в OwnerLocationWhenLastBuilt значение (FVector3f)Owner->GetActorLocation()
448       Записывает в OwnerScaleWhenLastBuilt значение (FVector3f)Owner->GetActorScale()
449       Записывает в OwnerRotationWhenLastBuilt значение Owner->GetActorRotation()
450       Записывает в bCachedOwnerTransformValid значение true
```

<a id="sym-1339216"></a>

## UModel::PreSave

Source/Runtime/Engine/Private/Model.cpp, строка 456 · function

```
void UModel::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 456–467

```
458 Вызывает Super::PreSave(SaveContext)
459 Ветка препроцессора — #if WITH_EDITOR
460   Если (!SaveContext.IsProceduralSave())
464     Записывает в LightingGuid значение ConstructLightingGuid()
```

<a id="sym-1339217"></a>

## UModel::PostEditUndo

Source/Runtime/Engine/Private/Model.cpp, строка 470 · function

```
void UModel::PostEditUndo()
```

AST · строки 470–475

```
472 Записывает в InvalidSurfaces значение true
474 Вызывает Super::PostEditUndo()
```

<a id="sym-1339218"></a>

## UModel::ModifySurf

Source/Runtime/Engine/Private/Model.cpp, строка 477 · function

```
void UModel::ModifySurf(int32 InIndex,bool UpdateBrushes)
```

AST · строки 477–486

```
479 Вызывает Modify(false)
481 Объявляет — FBspSurf& Surf = Surfs[InIndex];
482 Если ( UpdateBrushes && Surf.Actor )
484   Вызывает Surf.Actor->Brush->Modify(false)
```

<a id="sym-1339219"></a>

## UModel::ModifyAllSurfs

Source/Runtime/Engine/Private/Model.cpp, строка 488 · function

```
void UModel::ModifyAllSurfs(bool UpdateBrushes)
```

AST · строки 488–511

```
490 Вызывает Modify(false)
492 Если (UpdateBrushes)
494   Объявляет — TArray<UModel*> Brushes;
495   Вызывает Brushes.Reset(Surfs.Num())
497   Перебор — for (const FBspSurf& Surf : Surfs)
499     Если (Surf.Actor)
501       Вызывает check(Surf.Actor->Brush)
502       Вызывает Brushes.AddUnique(Surf.Actor->Brush)
506   Перебор — for (UModel* Brush: Brushes)
508     Вызывает Brush->Modify(false)
```

<a id="sym-1339220"></a>

## UModel::ModifySelectedSurfs

Source/Runtime/Engine/Private/Model.cpp, строка 513 · function

```
void UModel::ModifySelectedSurfs(bool UpdateBrushes)
```

AST · строки 513–536

```
515 Вызывает Modify(false)
517 Если (UpdateBrushes)
519   Объявляет — TArray<UModel*> Brushes;
520   Вызывает Brushes.Reset(Surfs.Num())
522   Перебор — for (const FBspSurf& Surf : Surfs)
524     Если (Surf.Actor && (Surf.PolyFlags & PF_Selected))
526       Вызывает check(Surf.Actor->Brush)
527       Вызывает Brushes.AddUnique(Surf.Actor->Brush)
531   Перебор — for (UModel* Brush : Brushes)
533     Вызывает Brush->Modify(false)
```

<a id="sym-1339221"></a>

## UModel::HasSelectedSurfaces

Source/Runtime/Engine/Private/Model.cpp, строка 538 · function

```
bool UModel::HasSelectedSurfaces() const
```

AST · строки 538–549

```
540 Перебор — for (const auto& Surface : Surfs)
542   Если (Surface.PolyFlags & PF_Selected)
544     Возвращает true
548 Возвращает false
```

<a id="sym-1339222"></a>

## UModel::Rename

Source/Runtime/Engine/Private/Model.cpp, строка 552 · function

```
bool UModel::Rename(const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 552–566

```
554 Ветка препроцессора — #if WITH_EDITOR
556   Если (NewOuter && Polys && Polys->GetOuter() == GetOuter())
558     Если (Polys->Rename(*MakeUniqueObjectName(NewOuter, Polys->GetClass()).ToString(), NewOuter, Flags) == false)
560       Возвращает false
565 Возвращает Super::Rename( InName, NewOuter, Flags )
```

<a id="sym-1339223"></a>

## UModel::PostDuplicate

Source/Runtime/Engine/Private/Model.cpp, строка 572 · function

```
void UModel::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 572–581

```
574 Вызывает Super::PostDuplicate(bDuplicateForPIE)
575 Ветка препроцессора — #if WITH_EDITOR
576   Если ( Polys )
578     Записывает в Polys значение CastChecked<UPolys>(StaticDuplicateObject( Polys, this ))
```

<a id="sym-1339224"></a>

## UModel::BeginDestroy

Source/Runtime/Engine/Private/Model.cpp, строка 583 · function

```
void UModel::BeginDestroy()
```

AST · строки 583–587

```
585 Вызывает Super::BeginDestroy()
586 Вызывает BeginReleaseResources()
```

<a id="sym-1339225"></a>

## UModel::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Model.cpp, строка 589 · function

```
bool UModel::IsReadyForFinishDestroy()
```

AST · строки 589–592

```
591 Возвращает ReleaseResourcesFence.IsFenceComplete() && Super::IsReadyForFinishDestroy()
```

<a id="sym-1339226"></a>

## UModel::GetResourceSizeEx

Source/Runtime/Engine/Private/Model.cpp, строка 594 · function

```
void UModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 594–604

```
596 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
600 Цикл — for(TMap<UMaterialInterface*,TUniquePtr<FRawIndexBuffer16or32> >::TConstIterator IndexBufferIt(MaterialIndexBuffers);IndexBufferIt;++IndexBufferIt)
602   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(IndexBufferIt->Value->Indices.Num() * sizeof(uint32))
```

<a id="sym-1339227"></a>

## UModel::Modify

Source/Runtime/Engine/Private/Model.cpp, строка 611 · function

```
bool UModel::Modify(bool bAlwaysMarkDirty)
```

AST · строки 611–624

```
613 Объявляет — bool bSavedToTransactionBuffer = Super::Modify(bAlwaysMarkDirty);
618 Если ( Polys )
620   Записывает в bSavedToTransactionBuffer значение Polys->Modify(bAlwaysMarkDirty) || bSavedToTransactionBuffer
623 Возвращает bSavedToTransactionBuffer
```

<a id="sym-1339228"></a>

## UModel::ConstructLightingGuid

Source/Runtime/Engine/Private/Model.cpp, строка 626 · function

```
FGuid UModel::ConstructLightingGuid() const
```

AST · строки 626–714

```
628 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UModel::ConstructLightingGuid)
629 Объявляет — FBlake3 Builder;
637 Вызывает ModelUpdateHash(Builder, Polys)
638 Если (!Nodes.IsEmpty())
640   Операция — static_assert(alignof(FBspNode) <= 1 || sizeof(FBspNode) % alignof(FBspNode) == 0, "We rely on zero padding in arrays");
641   Вызывает checkf(Nodes.Num() < 2 || (int64)&Nodes[1] - (int64)&Nodes[0] == sizeof(Nodes[0]), TEXT("We rely on zero padding in arrays"))
642   Вызывает Builder.Update(Nodes.GetData(), Nodes.Num() * sizeof(Nodes[0]))
644 Если (!Verts.IsEmpty())
646   Операция — static_assert(alignof(FVert) <= 1 || sizeof(FVert) % alignof(FVert) == 0, "We rely on zero padding in arrays");
647   Вызывает checkf(Verts.Num() < 2 || (int64)&Verts[1] - (int64)&Verts[0] == sizeof(Verts[0]), TEXT("We rely on zero padding in arrays"))
648   Вызывает Builder.Update(Verts.GetData(), Verts.Num() * sizeof(Verts[0]))
650 Если (!Vectors.IsEmpty())
652   Операция — static_assert(alignof(FVector3f) <= 1 || sizeof(FVector3f) % alignof(FVector3f) == 0, "We rely on zero padding in arrays");
653   Вызывает checkf(Vectors.Num() < 2 || (int64)&Vectors[1] - (int64)&Vectors[0] == sizeof(Vectors[0]), TEXT("We rely on zero padding in arrays"))
654   Вызывает Builder.Update(Vectors.GetData(), Vectors.Num() * sizeof(Vectors[0]))
656 Если (!Points.IsEmpty())
658   Операция — static_assert(alignof(FVector3f) <= 1 || sizeof(FVector3f) % alignof(FVector3f) == 0, "We rely on zero padding in arrays");
659   Вызывает checkf(Points.Num() < 2 || (int64)&Points[1] - (int64)&Points[0] == sizeof(Points[0]), TEXT("We rely on zero padding in arrays"))
660   Вызывает Builder.Update(Points.GetData(), Points.Num() * sizeof(Points[0]))
662 Перебор — for (const FBspSurf& Value : Surfs)
664   Вызывает UpdateHash(Builder, Value)
666 Если (!LeafHulls.IsEmpty())
668   Операция — static_assert(alignof(int32) <= 1 || sizeof(int32) % alignof(int32) == 0, "We rely on zero padding in arrays");
669   Вызывает checkf(LeafHulls.Num() < 2 || (int64)&LeafHulls[1] - (int64)&LeafHulls[0] == sizeof(LeafHulls[0]), TEXT("We rely on zero padding in arrays"))
670   Вызывает Builder.Update(LeafHulls.GetData(), LeafHulls.Num() * sizeof(LeafHulls[0]))
672 Перебор — for (const FLeaf& Value : Leaves)
674   Вызывает Builder.Update(&Value, sizeof(Value))
676 Перебор — for (const FLightmassPrimitiveSettings& Value : LightmassSettings)
678   Вызывает Builder.Update(&Value, sizeof(Value))
680 Перебор — for (const TPair<UMaterialInterface*, TUniquePtr<FRawIndexBuffer16or32>>& Pair : MaterialIndexBuffers)
682   Вызывает ModelUpdateHash(Builder, Pair.Key)
683   Если (Pair.Value)
685     Перебор — for (const uint32& Value : Pair.Value->Indices)
687       Вызывает Builder.Update(&Value, sizeof(Value))
691 Вызывает UpdateHash(Builder, VertexBuffer)
711 Объявляет — FBlake3Hash Hash = Builder.Finalize();
712 Объявляет — uint32* HashBytes = (uint32*)Hash.GetBytes();
713 Возвращает FGuid(HashBytes[0], HashBytes[1], HashBytes[2], HashBytes[3])
```

<a id="sym-1339229"></a>

## UModel::EmptyModel

Source/Runtime/Engine/Private/Model.cpp, строка 720 · function

```
void UModel::EmptyModel(int32 EmptySurfInfo,int32 EmptyPolys)
```

AST · строки 720–746

```
722 Вызывает Nodes .Empty()
723 Вызывает Verts .Empty()
725 Ветка препроцессора — #if WITH_EDITOR
726   Вызывает Leaves .Empty()
727   Вызывает LeafHulls .Empty()
730 Если ( EmptySurfInfo )
732   Вызывает Vectors.Empty()
733   Вызывает Points.Empty()
734   Вызывает Surfs.Empty()
737 Ветка препроцессора — #if WITH_EDITOR
738   Если ( EmptyPolys )
740     Записывает в Polys значение NewObject<UPolys>(GetOuter(), NAME_None, RF_Transactional)
745 Записывает в NumSharedSides значение 4
```

<a id="sym-1339230"></a>

## UModel::UModel

Source/Runtime/Engine/Private/Model.cpp, строка 751 · function

```
UModel::UModel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 751–766

```
752 Инициализирует — : UObject(ObjectInitializer) , Nodes() , Verts() , Vectors() , Points() , Surfs() , VertexBuffer(this) , InvalidSurfaces(false) , bOnlyRebuildMaterialIndexBuffers(false) #if WITH_EDITOR , bCachedOwnerTransformValid(false)
764 Пустое тело функции.
```

<a id="sym-1339231"></a>

## UModel::UModel

Source/Runtime/Engine/Private/Model.cpp, строка 768 · function

```
UModel::UModel(FVTableHelper & Helper)
```

AST · строки 768–783

```
769 Инициализирует — : Super(Helper) , Nodes() , Verts() , Vectors() , Points() , Surfs() , VertexBuffer(this) , InvalidSurfaces(false) , bOnlyRebuildMaterialIndexBuffers(false) #if WITH_EDITOR , bCachedOwnerTransformValid(false)
781 Пустое тело функции.
```

<a id="sym-1339232"></a>

## UModel::Initialize

Source/Runtime/Engine/Private/Model.cpp, строка 785 · function

```
void UModel::Initialize(ABrush * Owner,bool InRootOutside)
```

AST · строки 785–803

```
787 Записывает в LightingGuid значение FGuid::NewGuid()
788 Записывает в RootOutside значение InRootOutside
789 Вызывает SetFlags( RF_Transactional )
790 Вызывает EmptyModel( 1, 1 )
791 Если ( Owner )
793   Вызывает check(Owner->GetBrushComponent())
794   Записывает в Owner->Brush значение this
795   Ветка препроцессора — #if WITH_EDITOR
796     Вызывает Owner->InitPosRotScale()
799 Если ( GIsEditor && !FApp::IsGame() )
801   Вызывает UpdateVertices()
```

<a id="sym-1339233"></a>

## UModel::Initialize

Source/Runtime/Engine/Private/Model.cpp, строка 805 · function

```
void UModel::Initialize()
```

AST · строки 805–820

```
807 Ветка препроцессора — #if WITH_EDITOR
808   Записывает в LightingLevel значение nullptr
810 Записывает в RootOutside значение true
812 Если (!HasAnyFlags(RF_ClassDefaultObject))
814   Вызывает EmptyModel(1, 0)
815   Если (GIsEditor && !FApp::IsGame())
817     Вызывает UpdateVertices()
```

<a id="sym-1339234"></a>

## UModel::BuildBound

Source/Runtime/Engine/Private/Model.cpp, строка 823 · function

```
void UModel::BuildBound()
```

AST · строки 823–833

```
825 Если ( Polys && Polys->Element.Num() )
827   Объявляет — TArray<FVector> NewPoints;
828   Цикл — for( int32 i=0; i<Polys->Element.Num(); i++ )
829     Цикл — for( int32 j=0; j<Polys->Element[i].Vertices.Num(); j++ )
830       Вызывает NewPoints.Add((FVector)Polys->Element[i].Vertices[j])
831   Записывает в Bounds значение FBoxSphereBounds( NewPoints.GetData(), NewPoints.Num() )
```

<a id="sym-1339235"></a>

## UModel::Transform

Source/Runtime/Engine/Private/Model.cpp, строка 835 · function

```
void UModel::Transform(ABrush * Owner)
```

AST · строки 835–842

```
837 Вызывает check(Owner)
839 Цикл — for( int32 i=0; i<Polys->Element.Num(); i++ )
840   Вызывает Polys->Element[i].Transform((FVector3f)Owner->GetActorLocation())
```

<a id="sym-1339236"></a>

## UModel::ShrinkModel

Source/Runtime/Engine/Private/Model.cpp, строка 844 · function

```
void UModel::ShrinkModel()
```

AST · строки 844–853

```
846 Вызывает Vectors .Shrink()
847 Вызывает Points .Shrink()
848 Вызывает Verts .Shrink()
849 Вызывает Nodes .Shrink()
850 Вызывает Surfs .Shrink()
851 Если ( Polys )
851   Вызывает Polys ->Element.Shrink()
852 Вызывает LeafHulls .Shrink()
```

<a id="sym-1339237"></a>

## UModel::BeginReleaseResources

Source/Runtime/Engine/Private/Model.cpp, строка 857 · function

```
void UModel::BeginReleaseResources()
```

AST · строки 857–871

```
860 Цикл — for(TMap<UMaterialInterface*,TUniquePtr<FRawIndexBuffer16or32> >::TIterator IndexBufferIt(MaterialIndexBuffers);IndexBufferIt;++IndexBufferIt)
862   Вызывает BeginReleaseResource(IndexBufferIt->Value.Get())
866 Вызывает BeginReleaseResource(&VertexBuffer.Buffers.PositionVertexBuffer)
867 Вызывает BeginReleaseResource(&VertexBuffer.Buffers.StaticMeshVertexBuffer)
870 Вызывает ReleaseResourcesFence.BeginFence()
```

<a id="sym-1339238"></a>

## UModel::UpdateVertices

Source/Runtime/Engine/Private/Model.cpp, строка 873 · function

```
void UModel::UpdateVertices()
```

AST · строки 873–906

```
876 Вызывает ReleaseResourcesFence.Wait()
879 Если (!GetOuter() || !GetOuter()->IsA(ABrush::StaticClass()) || !FPlatformProperties::RequiresCookedData())
881   Ветка препроцессора — #if WITH_EDITOR
883     Если ( GIsEditor && !FApp::IsGame() )
885       Объявляет — int32 NumVertices = 0;
887       Записывает в NumVertices значение BuildVertexBuffers()
892       Вызывает check(NumVertices == VertexBuffer.Vertices.Num())
895   Вызывает VertexBuffer.Buffers.InitModelBuffers(VertexBuffer.Vertices)
899   Если (FApp::IsGame() && FPlatformProperties::RequiresCookedData())
901     Вызывает VertexBuffer.Vertices.Empty()
904   Вызывает ReleaseResourcesFence.BeginFence()
```

<a id="sym-1339239"></a>

## UModel::GetCenter

Source/Runtime/Engine/Private/Model.cpp, строка 911 · function

```
FVector UModel::GetCenter()
```

AST · строки 911–934

```
913 Объявляет — FVector Center(0.f);
914 Объявляет — uint32 Cnt = 0;
915 Цикл — for(int32 NodeIndex = 0;NodeIndex < Nodes.Num();NodeIndex++)
917   Объявляет — FBspNode& Node = Nodes[NodeIndex];
918   Объявляет — uint32 NumVerts = (Node.NodeFlags & PF_TwoSided) ? Node.NumVertices / 2 : Node.NumVertices;
919   Цикл — for(uint32 VertexIndex = 0;VertexIndex < NumVerts;VertexIndex++)
921     Объявляет — const FVert& Vert = Verts[Node.iVertPool + VertexIndex];
922     Объявляет — const FVector3f& Position = Points[Vert.pVertex];
923     Обновляет Center операцией += с (FVector)Position
924     Операция — Cnt++
928 Если ( Cnt > 0 )
930   Обновляет Center операцией /= с Cnt
933 Возвращает Center
```

<a id="sym-1339240"></a>

## UModel::BuildVertexBuffers

Source/Runtime/Engine/Private/Model.cpp, строка 941 · function

```
int32 UModel::BuildVertexBuffers()
```

AST · строки 941–1015

```
944 Объявляет — int32 NumVertices = 0;
945 Цикл — for(int32 NodeIndex = 0;NodeIndex < Nodes.Num();NodeIndex++)
947   Объявляет — FBspNode& Node = Nodes[NodeIndex];
948   Объявляет — FBspSurf& Surf = Surfs[Node.iSurf];
949   Записывает в Node.iVertexIndex значение NumVertices
950   Обновляет NumVertices операцией += с (Surf.PolyFlags & PF_TwoSided) ? (Node.NumVertices * 2) : Node.NumVertices
954 Вызывает VertexBuffer.Vertices.Empty(NumVertices)
955 Вызывает VertexBuffer.Vertices.AddUninitialized(NumVertices)
957 Если (NumVertices > 0)
960   Объявляет — FModelVertex* DestVertex = (FModelVertex*)VertexBuffer.Vertices.GetData();
961   Цикл — for(int32 NodeIndex = 0;NodeIndex < Nodes.Num();NodeIndex++)
963     Объявляет — FBspNode& Node = Nodes[NodeIndex];
964     Объявляет — FBspSurf& Surf = Surfs[Node.iSurf];
965     Объявляет — const FVector3f& TextureBase = Points[Surf.pBase];
966     Объявляет — const FVector3f& TextureX = Vectors[Surf.vTextureU];
967     Объявляет — const FVector3f& TextureY = Vectors[Surf.vTextureV];
970     Объявляет — FVector3f TangentX = TextureX;
971     Объявляет — FVector3f TangentY = TextureY;
972     Объявляет — FVector3f TangentZ = Vectors[Surf.vNormal];
973     Вызывает FVector3f::CreateOrthonormalBasis(TangentX,TangentY,TangentZ)
975     Цикл — for(uint32 VertexIndex = 0;VertexIndex < Node.NumVertices;VertexIndex++)
977       Объявляет — const FVert& Vert = Verts[Node.iVertPool + VertexIndex];
978       Объявляет — const FVector3f& Position = Points[Vert.pVertex];
979       Записывает в DestVertex->Position значение Position
980       Записывает в DestVertex->TexCoord.X значение ((Position - TextureBase) | TextureX) / UModel::GetGlobalBSPTexelScale()
981       Записывает в DestVertex->TexCoord.Y значение ((Position - TextureBase) | TextureY) / UModel::GetGlobalBSPTexelScale()
982       Записывает в DestVertex->ShadowTexCoord значение Vert.ShadowTexCoord
983       Записывает в DestVertex->TangentX значение TangentX
984       Записывает в DestVertex->TangentZ значение TangentZ
987       Записывает в DestVertex->TangentZ.W значение GetBasisDeterminantSign((FVector)TangentX, (FVector)TangentY, (FVector)TangentZ )
989       Операция — DestVertex++
992     Если (Surf.PolyFlags & PF_TwoSided)
994       Цикл — for(int32 VertexIndex = Node.NumVertices - 1;VertexIndex >= 0;VertexIndex--)
996         Объявляет — const FVert& Vert = Verts[Node.iVertPool + VertexIndex];
997         Объявляет — const FVector3f& Position = Points[Vert.pVertex];
998         Записывает в DestVertex->Position значение Position
999         Записывает в DestVertex->TexCoord.X значение ((Position - TextureBase) | TextureX) / UModel::GetGlobalBSPTexelScale()
1000         Записывает в DestVertex->TexCoord.Y значение ((Position - TextureBase) | TextureY) / UModel::GetGlobalBSPTexelScale()
1001         Записывает в DestVertex->ShadowTexCoord значение Vert.BackfaceShadowTexCoord
1002         Записывает в DestVertex->TangentX значение TangentX
1003         Записывает в DestVertex->TangentZ значение -TangentZ
1006         Записывает в DestVertex->TangentZ.W значение GetBasisDeterminantSign((FVector)TangentX, (FVector)TangentY, (FVector)-TangentZ )
1008         Операция — DestVertex++
1014 Возвращает NumVertices
```

<a id="sym-1339241"></a>

## UModel::ClearLocalMaterialIndexBuffersData

Source/Runtime/Engine/Private/Model.cpp, строка 1022 · function

```
void UModel::ClearLocalMaterialIndexBuffersData()
```

AST · строки 1022–1029

```
1024 Объявляет — TMap<UMaterialInterface*,TUniquePtr<FRawIndexBuffer16or32> >::TIterator MaterialIterator(MaterialIndexBuffers);
1025 Цикл — for(; MaterialIterator; ++MaterialIterator)
1027   Вызывает MaterialIterator->Value->Indices.Empty()
```

<a id="sym-1339242"></a>

## UModel::GetSurfacePlanes

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 15 · function

```
void UModel::GetSurfacePlanes(const AActor * Owner,TArray<FPlane> & OutPlanes)
```

AST · строки 15–34

```
19 Если ( Nodes.Num() )
21   Объявляет — const FMatrix Matrix = // Check for just an Owner matrix Owner ? Owner->ActorToWorld().ToMatrixWithScale() : // BSP is in world space FMatrix::Identity;
26   Объявляет — const FMatrix MatrixTA = Matrix.TransposeAdjoint();
27   Объявляет — const FMatrix::FReal DetM = Matrix.Determinant();
29   Цикл — for (int32 SurfaceIndex = 0; SurfaceIndex < Surfs.Num(); SurfaceIndex++)
31     Вызывает OutPlanes.Add(FPlane(Surfs[SurfaceIndex].Plane).TransformByUsingAdjointT(Matrix, DetM, MatrixTA))
```

<a id="sym-1339243"></a>

## FindNearestVertex

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 45 · function

```
float FindNearestVertex(const UModel & Model,const FVector3f & SourcePoint,FVector3f & DestPoint,float MinRadius,int32 iNode,int32 & pVertex)
```

AST · строки 45–106

```
55 Объявляет — float ResultRadius = -1.f;
56 Цикл с условием — while( iNode != INDEX_NONE )
58   Объявляет — const FBspNode *Node = &Model.Nodes[iNode];
59   Объявляет — const int32 iBack = Node->iBack;
60   Объявляет — const float PlaneDist = Node->Plane.PlaneDot( SourcePoint );
61   Если ( PlaneDist>=-MinRadius && Node->iFront!=INDEX_NONE )
64     Объявляет — const float TempRadius = FindNearestVertex (Model,SourcePoint,DestPoint,MinRadius,Node->iFront,pVertex);
65     Если (TempRadius >= 0.f)
65       Записывает в ResultRadius значение TempRadius
65       Записывает в MinRadius значение TempRadius
65     Операция — ;
67   Если ( PlaneDist>-MinRadius && PlaneDist<=MinRadius )
70     Цикл с условием — while( iNode != INDEX_NONE )
73       Записывает в Node значение &Model.Nodes [iNode]
74       Объявляет — const FBspSurf* Surf = &Model.Surfs [Node->iSurf];
75       Объявляет — const FVector3f *Base = &Model.Points [Surf->pBase];
76       Объявляет — const float TempRadiusSquared = FVector3f::DistSquared( SourcePoint, *Base );
78       Если ( TempRadiusSquared < FMath::Square(MinRadius) )
80         Записывает в pVertex значение Surf->pBase
81         Записывает в ResultRadius значение MinRadius = FMath::Sqrt(TempRadiusSquared)
82         Записывает в DestPoint значение *Base
85       Объявляет — const FVert* VertPool = &Model.Verts[Node->iVertPool];
86       Цикл — for (uint8 B=0; B<Node->NumVertices; B++)
88         Объявляет — const FVector3f *Vertex = &Model.Points[VertPool->pVertex];
89         Объявляет — const float TempRadiusSquared2 = FVector3f::DistSquared( SourcePoint, *Vertex );
90         Если ( TempRadiusSquared2 < FMath::Square(MinRadius) )
92           Записывает в pVertex значение VertPool->pVertex
93           Записывает в ResultRadius значение MinRadius = FMath::Sqrt(TempRadiusSquared2)
94           Записывает в DestPoint значение *Vertex
96         Операция — VertPool++
98       Записывает в iNode значение Node->iPlane
101   Если ( PlaneDist > MinRadius )
102     Выходит из ближайшего цикла или switch — break;
103   Записывает в iNode значение iBack
105 Возвращает ResultRadius
```

<a id="sym-1339244"></a>

## UModel::FindNearestVertex

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 112 · function

```
float UModel::FindNearestVertex(const FVector3f & SourcePoint,FVector3f & DestPoint,float MinRadius,int32 & pVertex) const
```

AST · строки 112–121

```
120 Возвращает Nodes.Num() ? ::FindNearestVertex( *this,SourcePoint,DestPoint,MinRadius,0,pVertex ) : -1.f
```

<a id="sym-1339245"></a>

## ClipNode

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 129 · function

```
int32 ClipNode(const UModel & Model,int32 iNode,const FVector3f & HitLocation)
```

AST · строки 129–165

```
131 Цикл с условием — while (iNode != INDEX_NONE)
133   Объявляет — const FBspNode& Node = Model.Nodes[iNode];
134   Объявляет — int32 NumVertices = Node.NumVertices;
137   Если (NumVertices > 0)
139     Объявляет — int32 iVertPool = Node.iVertPool;
141     Объявляет — FVector PrevPt(Model.Points[Model.Verts[iVertPool + NumVertices - 1].pVertex]);
142     Объявляет — FVector Normal(Model.Surfs[Node.iSurf].Plane);
143     Объявляет — float PrevDot = 0.f;
145     Цикл — for (int32 i = 0; i<NumVertices; i++)
147       Объявляет — FVector Pt(Model.Points[Model.Verts[iVertPool + i].pVertex]);
148       Объявляет — float Dot = FPlane(Pt, Normal ^ (Pt - PrevPt)).PlaneDot((FVector)HitLocation);
150       Если ((Dot < 0.f && PrevDot > 0.f) || (Dot > 0.f && PrevDot < 0.f))
152         Переходит к метке — goto TryNextNode;
154       Записывает в PrevPt значение Pt
155       Записывает в PrevDot значение Dot
158     Возвращает iNode
161   Операция — TryNextNode:;
162   Записывает в iNode значение Node.iPlane
164 Возвращает INDEX_NONE
```

<a id="sym-1339246"></a>

## FindSurf

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 170 · function

```
int32 FindSurf(const UModel & Model,const FVector3f & SourcePoint,int32 iNode,float Tolerance)
```

AST · строки 170–205

```
172 Цикл с условием — while (iNode != INDEX_NONE)
174   Объявляет — const FBspNode *Node = &Model.Nodes[iNode];
175   Объявляет — const int32 iBack = Node->iBack;
176   Объявляет — const float PlaneDist = Node->Plane.PlaneDot(SourcePoint);
177   Если (PlaneDist >= -Tolerance && Node->iFront != INDEX_NONE)
180     Объявляет — int32 Front = FindSurf(Model, SourcePoint, Node->iFront, Tolerance);
181     Если (Front != INDEX_NONE)
183       Возвращает Front
186   Если (PlaneDist > -Tolerance && PlaneDist <= Tolerance)
188     Записывает в iNode значение ClipNode(Model, iNode, SourcePoint)
189     Если (iNode != INDEX_NONE)
191       Возвращает Model.Nodes[iNode].iSurf
193     Иначе
195       Возвращает Tolerance
198   Если (PlaneDist > UE_KINDA_SMALL_NUMBER)
200     Выходит из ближайшего цикла или switch — break;
202   Записывает в iNode значение iBack
204 Возвращает INDEX_NONE
```

<a id="sym-1339247"></a>

## UModel::FindBrush

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 210 · function

```
ABrush * UModel::FindBrush(const FVector3f & SourcePoint) const
```

AST · строки 210–221

```
212 Если (Nodes.Num())
214   Объявляет — int32 iSurf = FindSurf(*this, SourcePoint, 0, 0.1f);
215   Если (iSurf != INDEX_NONE)
217     Возвращает Surfs[iSurf].Actor
220 Возвращает nullptr
```

<a id="sym-1339248"></a>

## PrecomputeSphereFilter

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 230 · function

```
void PrecomputeSphereFilter(UModel & Model,int32 iNode,const FPlane & Sphere)
```

AST · строки 230–252

```
232 Тело цикла — do
234   Объявляет — FBspNode* Node = &Model.Nodes[ iNode ];
235   Обновляет Node->NodeFlags операцией &= с ~(NF_IsFront | NF_IsBack)
236   Объявляет — float Dist = Node->Plane.PlaneDot( (FVector3f)Sphere );
237   Если ( Dist < -Sphere.W )
239     Обновляет Node->NodeFlags операцией |= с NF_IsBack
240     Записывает в iNode значение Node->iBack
242   Иначе
244     Если ( Dist > Sphere.W )
245       Обновляет Node->NodeFlags операцией |= с NF_IsFront
246     Иначе
246       Если ( Node->iBack != INDEX_NONE )
247         Вызывает PrecomputeSphereFilter( Model, Node->iBack, Sphere )
248     Записывает в iNode значение Node->iFront
232 Условие продолжения — ( iNode != INDEX_NONE )
```

<a id="sym-1339249"></a>

## UModel::PrecomputeSphereFilter

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 263 · function

```
void UModel::PrecomputeSphereFilter(const FPlane & Sphere)
```

AST · строки 263–268

```
265 Если ( Nodes.Num() )
266   Вызывает ::PrecomputeSphereFilter( *this, 0, Sphere )
```

<a id="sym-1339250"></a>

## UModel::GetNodeBoundingBox

Source/Runtime/Engine/Private/ModelCollision.cpp, строка 276 · function

```
void UModel::GetNodeBoundingBox(const FBspNode & Node,FBox & OutBox) const
```

AST · строки 276–286

```
278 Вызывает OutBox.Init()
279 Объявляет — const int32 FirstVertexIndex = Node.iVertPool;
280 Цикл — for( int32 VertexIndex=0; VertexIndex<Node.NumVertices; VertexIndex++ )
282   Объявляет — const FVert& ModelVert = Verts[ FirstVertexIndex + VertexIndex ];
283   Объявляет — const FVector3f Vertex = Points[ ModelVert.pVertex ];
284   Обновляет OutBox операцией += с (FVector)Vertex
```

<a id="sym-1339251"></a>

## FBSPSurfaceDescendingTextureSizeSort::Compare

Source/Runtime/Engine/Private/ModelLight.cpp, строка 48 · function

```
int32 FBSPSurfaceDescendingTextureSizeSort::Compare(const FBSPSurfaceStaticLighting * A,const FBSPSurfaceStaticLighting * B)
```

AST · строки 48–51

```
50 Возвращает B->SizeX * B->SizeY - A->SizeX * A->SizeY
```

<a id="sym-1339252"></a>

## SphereOnNode

Source/Runtime/Engine/Private/ModelLight.cpp, строка 62 · function

```
bool SphereOnNode(UModel * Model,uint32 NodeIndex,FVector Point,float Radius)
```

AST · строки 62–84

```
64 Объявляет — FBspNode& Node = Model->Nodes[NodeIndex];
65 Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
67 Цикл — for(uint32 VertexIndex = 0;VertexIndex < Node.NumVertices;VertexIndex++)
70   Объявляет — FVector Edge(Model->Points[Model->Verts[Node.iVertPool + VertexIndex].pVertex] - Model->Points[Model->Verts[Node.iVertPool + ((VertexIndex + Node.NumVertices - 1) % Node.NumVertices)].pVertex]);
71   Объявляет — FVector EdgeNormal = Edge ^ (FVector)Surf.Plane;
72   Объявляет — float VertexDot = Node.Plane.PlaneDot(Model->Points[Model->Verts[Node.iVertPool + VertexIndex].pVertex]);
75   Если (Edge.SizeSquared() < 2.0f*2.0f)
76     Переходит к следующей итерации — continue;
79   Если (FVector::PointPlaneDist(Point, (FVector)Model->Points[Model->Verts[Node.iVertPool + VertexIndex].pVertex],EdgeNormal.GetSafeNormal()) > Radius)
80     Возвращает 0
83 Возвращает 1
```

<a id="sym-1339253"></a>

## FBSPSurfaceStaticLighting::FBSPSurfaceStaticLighting

Source/Runtime/Engine/Private/ModelLight.cpp, строка 86 · function

```
FBSPSurfaceStaticLighting::FBSPSurfaceStaticLighting(const FNodeGroup * InNodeGroup,UModel * InModel,UModelComponent * InComponent)
```

AST · строки 86–116

```
90 Инициализирует — : FStaticLightingTextureMapping( this, InModel, InNodeGroup->SizeX, InNodeGroup->SizeY, 1 ), FStaticLightingMesh( InNodeGroup->TriangleVertexIndices.Num() / 3, InNodeGroup->TriangleVertexIndices.Num() / 3, InNodeGroup->Vertices.Num(), InNodeGroup->Vertices.Num(), 0, true, false, InNodeGroup->RelevantLights, InComponent, InNodeGroup->BoundingBox, InModel->LightingGuid, FGuid() ), NodeGroup(InNodeGroup), bComplete(false), QuantizedData(NULL), Model(InModel)
116 Пустое тело функции.
```

<a id="sym-1339254"></a>

## FBSPSurfaceStaticLighting::GetTriangle

Source/Runtime/Engine/Private/ModelLight.cpp, строка 118 · function

```
void FBSPSurfaceStaticLighting::GetTriangle(int32 TriangleIndex,FStaticLightingVertex & OutV0,FStaticLightingVertex & OutV1,FStaticLightingVertex & OutV2) const
```

AST · строки 118–123

```
120 Записывает в OutV0 значение NodeGroup->Vertices[NodeGroup->TriangleVertexIndices[TriangleIndex * 3 + 0]]
121 Записывает в OutV1 значение NodeGroup->Vertices[NodeGroup->TriangleVertexIndices[TriangleIndex * 3 + 1]]
122 Записывает в OutV2 значение NodeGroup->Vertices[NodeGroup->TriangleVertexIndices[TriangleIndex * 3 + 2]]
```

<a id="sym-1339255"></a>

## FBSPSurfaceStaticLighting::GetTriangleIndices

Source/Runtime/Engine/Private/ModelLight.cpp, строка 125 · function

```
void FBSPSurfaceStaticLighting::GetTriangleIndices(int32 TriangleIndex,int32 & OutI0,int32 & OutI1,int32 & OutI2) const
```

AST · строки 125–130

```
127 Записывает в OutI0 значение NodeGroup->TriangleVertexIndices[TriangleIndex * 3 + 0]
128 Записывает в OutI1 значение NodeGroup->TriangleVertexIndices[TriangleIndex * 3 + 1]
129 Записывает в OutI2 значение NodeGroup->TriangleVertexIndices[TriangleIndex * 3 + 2]
```

<a id="sym-1339256"></a>

## FBSPSurfaceStaticLighting::IntersectLightRay

Source/Runtime/Engine/Private/ModelLight.cpp, строка 132 · function

```
FLightRayIntersection FBSPSurfaceStaticLighting::IntersectLightRay(const FVector & Start,const FVector & End,bool bFindNearestIntersection) const
```

AST · строки 132–157

```
134 Объявляет — FHitResult Result(1.0f);
136 Цикл — for(int32 TriangleIndex = 0;TriangleIndex < NodeGroup->TriangleVertexIndices.Num();TriangleIndex += 3)
138   Объявляет — const int32 I0 = NodeGroup->TriangleVertexIndices[TriangleIndex + 0];
139   Объявляет — const int32 I1 = NodeGroup->TriangleVertexIndices[TriangleIndex + 1];
140   Объявляет — const int32 I2 = NodeGroup->TriangleVertexIndices[TriangleIndex + 2];
142   Объявляет — const FVector& V0 = NodeGroup->Vertices[I0].WorldPosition;
143   Объявляет — const FVector& V1 = NodeGroup->Vertices[I1].WorldPosition;
144   Объявляет — const FVector& V2 = NodeGroup->Vertices[I2].WorldPosition;
146   Если (LineCheckWithTriangle(Result,V2,V1,V0,Start,End,End - Start))
149     Объявляет — FStaticLightingVertex IntersectionVertex;
150     Записывает в IntersectionVertex.WorldPosition значение Start + (End - Start) * Result.Time
151     Записывает в IntersectionVertex.WorldTangentZ значение Result.Normal
152     Возвращает FLightRayIntersection(true,IntersectionVertex)
156 Возвращает FLightRayIntersection(false,FStaticLightingVertex())
```

<a id="sym-1339257"></a>

## FBSPSurfaceStaticLighting::Apply

Source/Runtime/Engine/Private/ModelLight.cpp, строка 160 · function

```
void FBSPSurfaceStaticLighting::Apply(FQuantizedLightmapData * InQuantizedData,const TMap<ULightComponent *,FShadowMapData2D * > & InShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

AST · строки 160–178

```
162 Если (!bComplete)
165   Операция — Model->NumIncompleteNodeGroups--
169 Записывает в ShadowMapData значение InShadowMapData
170 Записывает в QuantizedData значение InQuantizedData
171 Записывает в bComplete значение true
174 Если (Model->NumIncompleteNodeGroups == 0)
176   Вызывает Model->ApplyStaticLighting(LightingContext)
```

<a id="sym-1339258"></a>

## FBSPSurfaceStaticLighting::DebugThisMapping

Source/Runtime/Engine/Private/ModelLight.cpp, строка 180 · function

```
bool FBSPSurfaceStaticLighting::DebugThisMapping() const
```

AST с фрагментами · строки 180–191

```
182 Объявляет — UNREALED_API extern FSelectedLightmapSample GCurrentSelectedLightmapSample;
183 Объявляет — const bool bDebug = GCurrentSelectedLightmapSample.Component && GCurrentSelectedLightmapSample.NodeIndex >= 0 && NodeGroup->Nodes.Contains(GCurrentSelectedLightmapSample.NodeIndex) // Only allow debugging if the lightmap resolution hasn't changed && GCurrentSelectedLightmapSample.MappingSizeX == SizeX && GCurrentSelectedLightmapSample.MappingSizeY == SizeY;
190 Возвращает bDebug
```

<a id="sym-1339259"></a>

## UModelComponent::CreateNewTempElement

Source/Runtime/Engine/Private/ModelLight.cpp, строка 194 · function

```
FModelElement * UModelComponent::CreateNewTempElement(UModelComponent * Component)
```

AST · строки 194–207

```
197 Объявляет — TIndirectArray<FModelElement>* TempElements = TempBSPElements.Find(Component);
198 Если (TempElements == NULL)
200   Записывает в TempElements значение &UModelComponent::TempBSPElements.Add(Component, TIndirectArray<FModelElement>())
204 Объявляет — FModelElement* Element = new FModelElement(Component, NULL);
205 Вызывает TempElements->Add(Element)
206 Возвращает Element
```

<a id="sym-1339260"></a>

## UModelComponent::ApplyTempElements

Source/Runtime/Engine/Private/ModelLight.cpp, строка 210 · function

```
void UModelComponent::ApplyTempElements(bool bLightingWasSuccessful)
```

AST · строки 210–290

```
212 Если (bLightingWasSuccessful)
214   Объявляет — TArray<UModel*> UpdatedModels;
215   Объявляет — TArray<UModelComponent*> UpdatedComponents;
218   Цикл — for (TMap<UModelComponent*, TIndirectArray<FModelElement> >::TIterator It(TempBSPElements); It; ++It)
220     Объявляет — UModelComponent* Component = It.Key();
221     Объявляет — TIndirectArray<FModelElement>& TempElements = It.Value();
224     Записывает в Component->Elements значение TempElements
227     Цикл — for (int32 ElementIndex = 0; ElementIndex < Component->Elements.Num(); ElementIndex++)
229       Объявляет — FModelElement& Element = Component->Elements[ElementIndex];
230       Цикл — for (int32 NodeIndex = 0; NodeIndex < Element.Nodes.Num(); NodeIndex++)
232         Объявляет — FBspNode& Node = Component->Model->Nodes[Element.Nodes[NodeIndex]];
233         Записывает в Node.ComponentElementIndex значение ElementIndex
237     Вызывает UpdatedModels.AddUnique(Component->Model)
238     Вызывает UpdatedComponents.AddUnique(Component)
242   Объявляет — TIndirectArray<FComponentReregisterContext> ComponentContexts;
243   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < UpdatedComponents.Num(); ComponentIndex++)
245     Объявляет — UModelComponent* Component = UpdatedComponents[ComponentIndex];
247     Вызывает ComponentContexts.Add(new FComponentReregisterContext(Component))
251   Цикл — for (int32 ModelIndex = 0; ModelIndex < UpdatedModels.Num(); ModelIndex++)
253     Объявляет — UModel* Model = UpdatedModels[ModelIndex];
254     Цикл — for(TMap<UMaterialInterface*,TUniquePtr<FRawIndexBuffer16or32> >::TIterator IndexBufferIt(Model->MaterialIndexBuffers); IndexBufferIt; ++IndexBufferIt)
256       Вызывает BeginReleaseResource(IndexBufferIt->Value.Get())
261   Вызывает FlushRenderingCommands()
264   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < UpdatedComponents.Num(); ComponentIndex++)
266     Объявляет — UModelComponent* Component = UpdatedComponents[ComponentIndex];
269     Вызывает Component->BuildRenderData()
273   Цикл — for (int32 ModelIndex = 0; ModelIndex < UpdatedModels.Num(); ModelIndex++)
275     Объявляет — UModel* Model = UpdatedModels[ModelIndex];
276     Цикл — for(TMap<UMaterialInterface*,TUniquePtr<FRawIndexBuffer16or32> >::TIterator IndexBufferIt(Model->MaterialIndexBuffers); IndexBufferIt; ++IndexBufferIt)
278       Вызывает BeginInitResource(IndexBufferIt->Value.Get())
282     Вызывает Model->MarkPackageDirty()
289 Вызывает TempBSPElements.Empty()
```

<a id="sym-1339261"></a>

## UModelComponent::GetStaticLightingInfo

Source/Runtime/Engine/Private/ModelLight.cpp, строка 294 · function

```
void UModelComponent::GetStaticLightingInfo(FStaticLightingPrimitiveInfo & OutPrimitiveInfo,const TArray<ULightComponent * > & InRelevantLights,const FLightingBuildOptions & Options)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает check(0)
```

<a id="sym-1339262"></a>

## UModelComponent::AddMapBuildDataGUIDs

Source/Runtime/Engine/Private/ModelLight.cpp, строка 299 · function

```
void UModelComponent::AddMapBuildDataGUIDs(TSet<FGuid> & InGUIDs) const
```

AST · строки 299–305

```
301 Перебор — for (const FModelElement& Element : Elements)
303   Вызывает InGUIDs.Add(Element.MapBuildDataId)
```

<a id="sym-1339263"></a>

## FSurfaceStaticLightingGroup::FSurfaceStaticLightingGroup

Source/Runtime/Engine/Private/ModelLight.cpp, строка 334 · function

```
FSurfaceStaticLightingGroup::FSurfaceStaticLightingGroup(uint32 InSizeX,uint32 InSizeY)
```

AST · строки 334–336

```
334 Инициализирует — : TextureLayout(1,1,InSizeX,InSizeY)
336 Пустое тело функции.
```

<a id="sym-1339264"></a>

## FSurfaceStaticLightingGroup::AddSurface

Source/Runtime/Engine/Private/ModelLight.cpp, строка 343 · function

```
bool FSurfaceStaticLightingGroup::AddSurface(FBSPSurfaceStaticLighting * SurfaceStaticLighting)
```

AST · строки 343–373

```
345 Если ( GAllowLightmapCropping && SurfaceStaticLighting->QuantizedData )
347   Вызывает CropUnmappedTexels( SurfaceStaticLighting->QuantizedData->Data, SurfaceStaticLighting->SizeX, SurfaceStaticLighting->SizeY, SurfaceStaticLighting->MappedRect )
349 Иначе
351   Записывает в SurfaceStaticLighting->MappedRect значение FIntRect( 0, 0, SurfaceStaticLighting->SizeX, SurfaceStaticLighting->SizeY )
355 Объявляет — uint32 PaddedSurfaceBaseX = 0;
356 Объявляет — uint32 PaddedSurfaceBaseY = 0;
357 Если (TextureLayout.AddElement(PaddedSurfaceBaseX,PaddedSurfaceBaseY,SurfaceStaticLighting->MappedRect.Width(),SurfaceStaticLighting->MappedRect.Height()))
360   Объявляет — FSurfaceInfo* SurfaceInfo = new(Surfaces) FSurfaceInfo;
361   Записывает в SurfaceInfo->SurfaceStaticLighting значение SurfaceStaticLighting
363   Записывает в SurfaceInfo->BaseX значение PaddedSurfaceBaseX
364   Записывает в SurfaceInfo->BaseY значение PaddedSurfaceBaseY
366   Возвращает true
368 Иначе
371   Возвращает false
```

<a id="sym-1339265"></a>

## UModelComponent::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Private/ModelLight.cpp, строка 377 · function

```
void UModelComponent::InvalidateLightingCacheDetailed(bool bInvalidateBuildEnqueuedLighting,bool bTranslationOnly)
```

AST · строки 377–391

```
380 Вызывает Modify()
382 Объявляет — FComponentReregisterContext ReregisterContext(this);
384 Вызывает Super::InvalidateLightingCacheDetailed(bInvalidateBuildEnqueuedLighting, bTranslationOnly)
386 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
388   Объявляет — FModelElement& Element = Elements[ElementIndex];
389   Записывает в Element.MapBuildDataId значение FGuid::NewGuid()
```

<a id="sym-1339266"></a>

## UModelComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/ModelLight.cpp, строка 393 · function

```
void UModelComponent::PropagateLightingScenarioChange()
```

AST · строки 393–396

```
395 Объявляет — FComponentRecreateRenderStateContext Context(this);
```

<a id="sym-1339267"></a>

## UModelComponent::GetSurfaceLightMapResolution

Source/Runtime/Engine/Private/ModelLight.cpp, строка 398 · function

```
void UModelComponent::GetSurfaceLightMapResolution(int32 SurfaceIndex,int32 QualityScale,int32 & Width,int32 & Height,FMatrix & WorldToMap,TArray<int32> * GatheredNodes) const
```

AST · строки 398–464

```
400 Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
403 Объявляет — FVector3f MapXf, MapYf;
404 Вызывает Surf.Plane.FindBestAxisVectors(MapXf,MapYf)
405 Объявляет — FVector3d MapX(MapXf), MapY(MapYf);
408 Объявляет — bool bFoundNode = false;
409 Объявляет — FVector2D MinUV(WORLD_MAX,WORLD_MAX);
410 Объявляет — FVector2D MaxUV(-WORLD_MAX,-WORLD_MAX);
413 Цикл — for(int32 NodeIndex = 0; NodeIndex < (GatheredNodes ? GatheredNodes->Num() : Nodes.Num()); NodeIndex++)
415   Объявляет — FBspNode& Node = Model->Nodes[GatheredNodes ? (*GatheredNodes)[NodeIndex] : Nodes[NodeIndex]];
418   Если (GatheredNodes || Node.iSurf == SurfaceIndex)
421     Цикл — for(uint32 VertexIndex = 0;VertexIndex < Node.NumVertices;VertexIndex++)
423       Записывает в bFoundNode значение true
425       Объявляет — FVector3d Position = (FVector3d)Model->Points[Model->Verts[Node.iVertPool + VertexIndex].pVertex];
426       Объявляет — double X = MapX | Position, Y = MapY | Position;
428       Записывает в MinUV.X значение FMath::Min(X,MinUV.X)
429       Записывает в MinUV.Y значение FMath::Min(Y,MinUV.Y)
430       Записывает в MaxUV.X значение FMath::Max(X,MaxUV.X)
431       Записывает в MaxUV.Y значение FMath::Max(Y,MaxUV.Y)
436 Если (bFoundNode)
438   Объявляет — double Scale = Surf.LightMapScale * QualityScale;
439   Записывает в MinUV.X значение FMath::FloorToFloat(MinUV.X / Scale) * Scale
440   Записывает в MinUV.Y значение FMath::FloorToFloat(MinUV.Y / Scale) * Scale
441   Записывает в MaxUV.X значение FMath::CeilToFloat(MaxUV.X / Scale) * Scale
442   Записывает в MaxUV.Y значение FMath::CeilToFloat(MaxUV.Y / Scale) * Scale
446   Объявляет — double UVDx = FMath::Max(Scale, (MaxUV.X - MinUV.X));
447   Объявляет — double UVDy = FMath::Max(Scale, (MaxUV.Y - MinUV.Y));
449   Записывает в Width значение FMath::Clamp(FMath::CeilToInt32((UVDx) / (Surf.LightMapScale * QualityScale)),4,SHADOWMAP_MAX_WIDTH)
450   Записывает в Height значение FMath::Clamp(FMath::CeilToInt32((UVDy) / (Surf.LightMapScale * QualityScale)),4,SHADOWMAP_MAX_HEIGHT)
451   Записывает в WorldToMap значение FMatrix( FPlane(MapX.X / UVDx, MapY.X / UVDy, Surf.Plane.X, 0), FPlane(MapX.Y / UVDx, MapY.Y / UVDy, Surf.Plane.Y, 0), FPlane(MapX.Z / UVDx, MapY.Z / UVDy, Surf.Plane.Z, 0), FPlane(-MinUV.X / UVDx, -MinUV.Y / UVDy, -Surf.Plane.W, 1) )
458 Иначе
460   Записывает в Width значение 0
461   Записывает в Height значение 0
462   Записывает в WorldToMap значение FMatrix::Identity
```

<a id="sym-1339268"></a>

## UModelComponent::GetLightMapResolution

Source/Runtime/Engine/Private/ModelLight.cpp, строка 467 · function

```
bool UModelComponent::GetLightMapResolution(int32 & Width,int32 & Height) const
```

AST · строки 467–482

```
469 Объявляет — int32 LightMapArea = 0;
470 Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < Model->Surfs.Num();SurfaceIndex++)
472   Объявляет — int32 SizeX;
473   Объявляет — int32 SizeY;
474   Объявляет — FMatrix WorldToMap;
475   Вызывает GetSurfaceLightMapResolution(SurfaceIndex, 1, SizeX, SizeY, WorldToMap)
476   Обновляет LightMapArea операцией += с SizeX * SizeY
479 Записывает в Width значение FMath::TruncToInt( FMath::Sqrt( static_cast<float>(LightMapArea) ) )
480 Записывает в Height значение Width
481 Возвращает false
```

<a id="sym-1339269"></a>

## UModelComponent::GetStaticLightMapResolution

Source/Runtime/Engine/Private/ModelLight.cpp, строка 485 · function

```
int32 UModelComponent::GetStaticLightMapResolution() const
```

AST · строки 485–492

```
487 Объявляет — int32 Width;
488 Объявляет — int32 Height;
489 Вызывает GetLightMapResolution(Width, Height)
491 Возвращает FMath::Max<int32>(Width, Height)
```

<a id="sym-1339270"></a>

## UModelComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Private/ModelLight.cpp, строка 495 · function

```
void UModelComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

AST · строки 495–516

```
497 Объявляет — int32 LightMapWidth = 0;
498 Объявляет — int32 LightMapHeight = 0;
499 Вызывает GetLightMapResolution( LightMapWidth, LightMapHeight )
502 Объявляет — const float MIP_FACTOR = 1.33f;
503 Записывает в ShadowMapMemoryUsage значение FMath::TruncToInt( MIP_FACTOR * LightMapWidth * LightMapHeight )
505 Объявляет — UWorld* World = GetWorld();
506 Объявляет — ERHIFeatureLevel::Type FeatureLevel = World ? World->GetFeatureLevel() : GMaxRHIFeatureLevel;
507 Если (AllowHighQualityLightmaps(FeatureLevel))
509   Записывает в LightMapMemoryUsage значение FMath::TruncToInt( NUM_HQ_LIGHTMAP_COEF * MIP_FACTOR * LightMapWidth * LightMapHeight )
511 Иначе
513   Записывает в LightMapMemoryUsage значение FMath::TruncToInt( NUM_LQ_LIGHTMAP_COEF * MIP_FACTOR * LightMapWidth * LightMapHeight / 2 )
515 Завершает вызов без значения
```

<a id="sym-1339271"></a>

## FPlaneKey::FPlaneKey

Source/Runtime/Engine/Private/ModelLight.cpp, строка 528 · function

```
FPlaneKey::FPlaneKey(int32 InX,int32 InY,int32 InZ,int32 InW)
```

AST · строки 528–533

```
529 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , W(InW)
533 Пустое тело функции.
```

<a id="sym-1339272"></a>

## operator ==

Source/Runtime/Engine/Private/ModelLight.cpp, строка 535 · function

```
bool operator ==(const FPlaneKey & A,const FPlaneKey & B)
```

AST · строки 535–538

```
537 Возвращает A.X == B.X && A.Y == B.Y && A.Z == B.Z && A.W == B.W
```

<a id="sym-1339273"></a>

## GetTypeHash

Source/Runtime/Engine/Private/ModelLight.cpp, строка 540 · function

```
uint32 GetTypeHash(const FPlaneKey & Key)
```

AST · строки 540–543

```
542 Возвращает HashCombine(static_cast<uint32>(Key.X), HashCombine(static_cast<uint32>(Key.Y), HashCombine(static_cast<uint32>(Key.Z), static_cast<uint32>(Key.W))))
```

<a id="sym-1339274"></a>

## FPlaneMap::FPlaneMap

Source/Runtime/Engine/Private/ModelLight.cpp, строка 549 · function

```
FPlaneMap::FPlaneMap(float InGranularityXYZ,float InGranularityW,float InThreshold,int32 InitialSize=0)
```

AST · строки 549–555

```
550 Инициализирует — : OneOverGranularityXYZ(1.0f / InGranularityXYZ) , OneOverGranularityW(1.0f / InGranularityW) , Threshold(InThreshold)
554 Вызывает Clear(InitialSize)
```

<a id="sym-1339275"></a>

## FPlaneMap::Clear

Source/Runtime/Engine/Private/ModelLight.cpp, строка 557 · prototype

```
void FPlaneMap::Clear(int32 InitialSize=0)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339278)

<a id="sym-1339276"></a>

## FPlaneMap::AddPlane

Source/Runtime/Engine/Private/ModelLight.cpp, строка 559 · prototype

```
void FPlaneMap::AddPlane(const FPlane & Plane,int32 Index)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339280)

<a id="sym-1339277"></a>

## FPlaneMap::GetMap

Source/Runtime/Engine/Private/ModelLight.cpp, строка 561 · function

```
const TMap<FPlaneKey,FPlaneMapItem> & FPlaneMap::GetMap() const
```

Границы Ctags · строки 561–561

```
561 Возвращает PlaneMap
```

<a id="sym-1339278"></a>

## FPlaneMap::Clear

Source/Runtime/Engine/Private/ModelLight.cpp, строка 572 · function

```
void FPlaneMap::Clear(int32 InitialSize)
```

Передаёт управление PlaneMap.Empty с аргументами InitialSize. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает PlaneMap.Empty(InitialSize)
```

<a id="sym-1339279"></a>

## GetAdjacentIndexIfOverlapping

Source/Runtime/Engine/Private/ModelLight.cpp, строка 582 · function

```
int32 GetAdjacentIndexIfOverlapping(int32 GridIndex,float GridPos,float GridThreshold)
```

AST · строки 582–596

```
584 Если (GridPos - GridIndex < GridThreshold)
586   Возвращает GridIndex - 1
588 Иначе
588   Если (1.0f - (GridPos - GridIndex) < GridThreshold)
590     Возвращает GridIndex + 1
592   Иначе
594     Возвращает GridIndex
```

<a id="sym-1339280"></a>

## FPlaneMap::AddPlane

Source/Runtime/Engine/Private/ModelLight.cpp, строка 598 · function

```
void FPlaneMap::AddPlane(const FPlane & Plane,int32 Index)
```

AST · строки 598–711

```
601 Объявляет — const float GridOffset = 0.12345f;
603 Объявляет — const float AdjustedPlaneX = Plane.X - GridOffset;
604 Объявляет — const float AdjustedPlaneY = Plane.Y - GridOffset;
605 Объявляет — const float AdjustedPlaneZ = Plane.Z - GridOffset;
606 Объявляет — const float AdjustedPlaneW = Plane.W - GridOffset;
608 Объявляет — const float GridX = AdjustedPlaneX * OneOverGranularityXYZ;
609 Объявляет — const float GridY = AdjustedPlaneY * OneOverGranularityXYZ;
610 Объявляет — const float GridZ = AdjustedPlaneZ * OneOverGranularityXYZ;
611 Объявляет — const float GridW = AdjustedPlaneW * OneOverGranularityW;
614 Объявляет — const int32 GridIndexX = FMath::FloorToInt(GridX);
615 Объявляет — const int32 GridIndexY = FMath::FloorToInt(GridY);
616 Объявляет — const int32 GridIndexZ = FMath::FloorToInt(GridZ);
617 Объявляет — const int32 GridIndexW = FMath::FloorToInt(GridW);
619 Вызывает PlaneMap.FindOrAdd(FPlaneKey(GridIndexX, GridIndexY, GridIndexZ, GridIndexW)).Add(Index)
623 Объявляет — const float GridThresholdXYZ = Threshold * OneOverGranularityXYZ;
624 Объявляет — const float GridThresholdW = Threshold * OneOverGranularityW;
625 Объявляет — const int32 NeighbourX = GetAdjacentIndexIfOverlapping(GridIndexX, GridX, GridThresholdXYZ);
626 Объявляет — const int32 NeighbourY = GetAdjacentIndexIfOverlapping(GridIndexY, GridY, GridThresholdXYZ);
627 Объявляет — const int32 NeighbourZ = GetAdjacentIndexIfOverlapping(GridIndexZ, GridZ, GridThresholdXYZ);
628 Объявляет — const int32 NeighbourW = GetAdjacentIndexIfOverlapping(GridIndexW, GridW, GridThresholdW);
630 Объявляет — const bool bOverlapsInX = (NeighbourX != GridIndexX);
631 Объявляет — const bool bOverlapsInY = (NeighbourY != GridIndexY);
632 Объявляет — const bool bOverlapsInZ = (NeighbourZ != GridIndexZ);
633 Объявляет — const bool bOverlapsInW = (NeighbourW != GridIndexW);
635 Если (bOverlapsInX)
637   Вызывает PlaneMap.FindOrAdd(FPlaneKey(NeighbourX, GridIndexY, GridIndexZ, GridIndexW)).Add(Index)
639   Если (bOverlapsInY)
641     Вызывает PlaneMap.FindOrAdd(FPlaneKey(NeighbourX, NeighbourY, GridIndexZ, GridIndexW)).Add(Index)
643     Если (bOverlapsInZ)
645       Вызывает PlaneMap.FindOrAdd(FPlaneKey(NeighbourX, NeighbourY, NeighbourZ, GridIndexW)).Add(Index)
647       Если (bOverlapsInW)
649         Вызывает PlaneMap.FindOrAdd(FPlaneKey(NeighbourX, NeighbourY, NeighbourZ, NeighbourW)).Add(Index)
652     Иначе
652       Если (bOverlapsInW)
654         Вызывает PlaneMap.FindOrAdd(FPlaneKey(NeighbourX, NeighbourY, GridIndexZ, NeighbourW)).Add(Index)
657   Иначе
659     Если (bOverlapsInZ)
661       Вызывает PlaneMap.FindOrAdd(FPlaneKey(NeighbourX, GridIndexY, NeighbourZ, GridIndexW)).Add(Index)
663       Если (bOverlapsInW)
665         Вызывает PlaneMap.FindOrAdd(FPlaneKey(NeighbourX, GridIndexY, NeighbourZ, NeighbourW)).Add(Index)
668     Иначе
668       Если (bOverlapsInW)
670         Вызывает PlaneMap.FindOrAdd(FPlaneKey(NeighbourX, GridIndexY, GridIndexZ, NeighbourW)).Add(Index)
674 Иначе
676   Если (bOverlapsInY)
678     Вызывает PlaneMap.FindOrAdd(FPlaneKey(GridIndexX, NeighbourY, GridIndexZ, GridIndexW)).Add(Index)
680     Если (bOverlapsInZ)
682       Вызывает PlaneMap.FindOrAdd(FPlaneKey(GridIndexX, NeighbourY, NeighbourZ, GridIndexW)).Add(Index)
684       Если (bOverlapsInW)
686         Вызывает PlaneMap.FindOrAdd(FPlaneKey(GridIndexX, NeighbourY, NeighbourZ, NeighbourW)).Add(Index)
689     Иначе
689       Если (bOverlapsInW)
691         Вызывает PlaneMap.FindOrAdd(FPlaneKey(GridIndexX, NeighbourY, GridIndexZ, NeighbourW)).Add(Index)
694   Иначе
696     Если (bOverlapsInZ)
698       Вызывает PlaneMap.FindOrAdd(FPlaneKey(GridIndexX, GridIndexY, NeighbourZ, GridIndexW)).Add(Index)
700       Если (bOverlapsInW)
702         Вызывает PlaneMap.FindOrAdd(FPlaneKey(GridIndexX, GridIndexY, NeighbourZ, NeighbourW)).Add(Index)
705     Иначе
705       Если (bOverlapsInW)
707         Вызывает PlaneMap.FindOrAdd(FPlaneKey(GridIndexX, GridIndexY, GridIndexZ, NeighbourW)).Add(Index)
```

<a id="sym-1339281"></a>

## UModel::GroupAllNodes

Source/Runtime/Engine/Private/ModelLight.cpp, строка 721 · function

```
void UModel::GroupAllNodes(ULevel * Level,const TArray<ULightComponentBase * > & Lights)
```

AST · строки 721–994

```
723 Ветка препроцессора — #if WITH_EDITOR
724   Объявляет — FScopedSlowTask SlowTask(10);
725   Вызывает SlowTask.MakeDialogDelayed(3.0f)
728   Записывает в LightingLevel значение Level
730   Вызывает SlowTask.EnterProgressFrame(1)
733   Объявляет — TMap<int32, TArray<ULightComponent*> > ComponentRelevantLights;
734   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Level->ModelComponents.Num(); ComponentIndex++)
737     Объявляет — TArray<ULightComponent*>* RelevantLights = &ComponentRelevantLights.Add(ComponentIndex, TArray<ULightComponent*>());
740     Цикл — for (int32 LightIndex = 0; LightIndex < Lights.Num(); LightIndex++)
742       Объявляет — ULightComponentBase* LightBase = Lights[LightIndex];
743       Объявляет — ULightComponent* Light = Cast<ULightComponent>(LightBase);
746       Если (Light && (Light->GetVisibleFlag() || (!Light->HasStaticLighting() && Light->AffectsPrimitive(Level->ModelComponents[ComponentIndex]))))
748         Вызывает RelevantLights->Add(Light)
754   Цикл — for (TMap<int32, FNodeGroup*>::TIterator It(NodeGroups); It; ++It)
756     Операция — delete It.Value()
758   Вызывает NodeGroups.Empty()
761   Объявляет — TArray<FNodeGroup*> ParentNodes;
762   Вызывает ParentNodes.Empty(Nodes.Num())
763   Вызывает ParentNodes.AddZeroed(Nodes.Num())
767   Объявляет — const int32 ModelComponentCount = Level->ModelComponents.Num();
768   Объявляет — TArray<bool> HasStaticLightingCache;
769   Вызывает HasStaticLightingCache.AddUninitialized(ModelComponentCount)
770   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ModelComponentCount; ComponentIndex++)
772     Записывает в HasStaticLightingCache[ComponentIndex] значение Level->ModelComponents[ComponentIndex]->HasStaticLighting()
776   Объявляет — const int32 NumLightmassSettings = LightmassSettings.Num();
777   Объявляет — TArray<bool> LightmassSettingsEquality;
778   Цикл — for (int Index1 = 0; Index1 < NumLightmassSettings; Index1++)
780     Цикл — for (int Index2 = 0; Index2 < NumLightmassSettings; Index2++)
782       Вызывает LightmassSettingsEquality.Add(LightmassSettings[Index1] == LightmassSettings[Index2])
789   Объявляет — FPlaneMap PlaneMap(1/16.0f, 50.0f, GLightmassDebugOptions.CoplanarTolerance);
791   Вызывает SlowTask.EnterProgressFrame(1)
793   Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
795     Объявляет — const FBspNode& Node = Nodes[NodeIndex];
797     Если (Node.NumVertices > 0 && HasStaticLightingCache.Num() && HasStaticLightingCache[Node.ComponentIndex])
799       Объявляет — const FBspSurf& Surf = Surfs[Node.iSurf];
800       Вызывает PlaneMap.AddPlane(FPlane(Surf.Plane), NodeIndex)
804   Вызывает SlowTask.EnterProgressFrame(8)
809   Объявляет — FScopedSlowTask InnerTask(PlaneMap.GetMap().Num());
810   Вызывает InnerTask.MakeDialogDelayed(3.0f)
812   Перебор — for (const auto& Pair : PlaneMap.GetMap())
814     Вызывает InnerTask.EnterProgressFrame(1)
816     Объявляет — const auto& PlaneMapItem = Pair.Value;
818     Объявляет — const int32 NumMapNodes = PlaneMapItem.Num();
819     Если (NumMapNodes > 1)
821       Цикл — for (int32 MapIndex1 = 0; MapIndex1 < NumMapNodes - 1; MapIndex1++)
823         Цикл — for (int32 MapIndex2 = MapIndex1 + 1; MapIndex2 < NumMapNodes; MapIndex2++)
825           Объявляет — const int32 NodeIndex1 = PlaneMapItem[MapIndex1];
826           Объявляет — const int32 NodeIndex2 = PlaneMapItem[MapIndex2];
827           Объявляет — const FBspNode& Node1 = Nodes[NodeIndex1];
828           Объявляет — const FBspNode& Node2 = Nodes[NodeIndex2];
829           Объявляет — const FBspSurf& Surf1 = Surfs[Node1.iSurf];
830           Объявляет — const FBspSurf& Surf2 = Surfs[Node2.iSurf];
833           Если (ParentNodes[NodeIndex1] != nullptr && ParentNodes[NodeIndex2] != nullptr && ParentNodes[NodeIndex1] == ParentNodes[NodeIndex2])
835             Переходит к следующей итерации — continue;
839           Объявляет — bool bNodesAreConodes = false;
842           Если (GLightmassDebugOptions.bGatherBSPSurfacesAcrossComponents)
845             Если (Surf1.LightMapScale == Surf2.LightMapScale)
847               Если (LightmassSettingsEquality[Surf1.iLightmassIndex * NumLightmassSettings + Surf2.iLightmassIndex])
849                 Если (Surf1.Plane.Equals(Surf2.Plane, GLightmassDebugOptions.CoplanarTolerance))
855                   Объявляет — FVert* VertPool1 = &Verts[Node1.iVertPool];
856                   Цикл — for (int32 A = 0; A < Node1.NumVertices && !bNodesAreConodes; A++)
858                     Объявляет — FVert* VertPool2 = &Verts[Node2.iVertPool];
859                     Цикл — for (int32 B = 0; B < Node2.NumVertices && !bNodesAreConodes; B++)
862                       Если (VertPool1->pVertex == VertPool2->pVertex)
864                         Записывает в bNodesAreConodes значение true
866                       Операция — VertPool2++
868                     Операция — VertPool1++
876           Иначе
878             Если (Node1.iSurf == Node2.iSurf && Node1.ComponentIndex == Node2.ComponentIndex)
880               Записывает в bNodesAreConodes значение true
885           Если (bNodesAreConodes)
889             Объявляет — FNodeGroup* NodeGroup = NULL;
891             Если (ParentNodes[NodeIndex1] != NULL && ParentNodes[NodeIndex2] != NULL)
893               Записывает в NodeGroup значение ParentNodes[NodeIndex1]
896               Объявляет — FNodeGroup* NodeGroup2 = ParentNodes[NodeIndex2];
897               Цикл — for (int32 NodeIndex = 0; NodeIndex < NodeGroup2->Nodes.Num(); NodeIndex++)
899                 Вызывает NodeGroup->Nodes.Add(NodeGroup2->Nodes[NodeIndex])
901               Цикл — for (int32 LightIndex = 0; LightIndex < NodeGroup2->RelevantLights.Num(); LightIndex++)
903                 Вызывает NodeGroup->RelevantLights.AddUnique(NodeGroup2->RelevantLights[LightIndex])
907               Цикл — for (int32 GroupIndex = 0; GroupIndex < ParentNodes.Num(); GroupIndex++)
909                 Если (ParentNodes[GroupIndex] == NodeGroup2)
911                   Записывает в ParentNodes[GroupIndex] значение NodeGroup
916               Вызывает NodeGroups.Remove(NodeGroup2->Nodes[0])
919               Операция — delete NodeGroup2
921             Иначе
921               Если (ParentNodes[NodeIndex1] != NULL)
923                 Записывает в NodeGroup значение ParentNodes[NodeIndex1]
925               Иначе
925                 Если (ParentNodes[NodeIndex2] != NULL)
927                   Записывает в NodeGroup значение ParentNodes[NodeIndex2]
930                 Иначе
932                   Записывает в NodeGroup значение NodeGroups.Add(NodeIndex1, new FNodeGroup())
936             Цикл — for (int32 WhichNode = 0; WhichNode < 2; WhichNode++)
939               Объявляет — int32 NodeIndex = WhichNode ? NodeIndex2 : NodeIndex1;
942               Записывает в ParentNodes[NodeIndex] значение NodeGroup
945               Если (NodeGroup->Nodes.Find(NodeIndex) == INDEX_NONE)
948                 Вызывает NodeGroup->Nodes.Add(NodeIndex)
951                 Объявляет — TArray<ULightComponent*>* RelevantLights = ComponentRelevantLights.Find(Nodes[NodeIndex].ComponentIndex);
954                 Цикл — for (int32 LightIndex = 0; RelevantLights && LightIndex < RelevantLights->Num(); LightIndex++)
956                   Вызывает NodeGroup->RelevantLights.AddUnique((*RelevantLights)[LightIndex])
968   Цикл — for (int32 NodeIndex = 0; NodeIndex < ParentNodes.Num(); NodeIndex++)
970     Если (ParentNodes[NodeIndex] != NULL)
972       Переходит к следующей итерации — continue;
975     Объявляет — FNodeGroup* NodeGroup = NodeGroups.Add(NodeIndex, new FNodeGroup());
978     Если (NodeGroup->Nodes.Find(NodeIndex) == INDEX_NONE)
981       Вызывает NodeGroup->Nodes.Add(NodeIndex)
984       Объявляет — TArray<ULightComponent*>* RelevantLights = ComponentRelevantLights.Find(Nodes[NodeIndex].ComponentIndex);
987       Цикл — for (int32 LightIndex = 0; RelevantLights && LightIndex < RelevantLights->Num(); LightIndex++)
989         Вызывает NodeGroup->RelevantLights.AddUnique((*RelevantLights)[LightIndex])
```

<a id="sym-1339282"></a>

## UModel::ApplyStaticLighting

Source/Runtime/Engine/Private/ModelLight.cpp, строка 999 · function

```
void UModel::ApplyStaticLighting(const FStaticLightingBuildContext * LightingContext)
```

AST · строки 999–1409

```
1001 Ветка препроцессора — #if WITH_EDITOR
1002   Объявляет — const bool bUseVirtualTextures = UseVirtualTextureLightmap(GMaxRHIShaderPlatform);
1004   Вызывает check(CachedMappings[0]->QuantizedData)
1007   Объявляет — TArray<FSurfaceStaticLightingGroup> SurfaceGroups;
1008   Цикл — for (int32 MappingIndex = 0; MappingIndex < CachedMappings.Num(); MappingIndex++)
1010     Объявляет — FBSPSurfaceStaticLighting* SurfaceStaticLighting = CachedMappings[MappingIndex];
1013     Объявляет — FSurfaceStaticLightingGroup* Group = NULL;
1014     Цикл — for(int32 GroupIndex = 0;GroupIndex < SurfaceGroups.Num();GroupIndex++)
1016       Объявляет — FSurfaceStaticLightingGroup& ExistingGroup = SurfaceGroups[GroupIndex];
1019       Если (ExistingGroup.AddSurface(SurfaceStaticLighting))
1021         Цикл — for(TMap<ULightComponent*,FShadowMapData2D*>::TConstIterator ShadowMapDataIt(SurfaceStaticLighting->ShadowMapData);ShadowMapDataIt;++ShadowMapDataIt)
1023           Вызывает ExistingGroup.ShadowMappedLights.AddUnique(ShadowMapDataIt.Key())
1026         Записывает в Group значение &ExistingGroup
1027         Выходит из ближайшего цикла или switch — break;
1032     Если (!Group)
1035       Объявляет — uint32 TextureSizeX = SHADOWMAP_TEXTURE_WIDTH;
1036       Объявляет — uint32 TextureSizeY = SHADOWMAP_TEXTURE_HEIGHT;
1037       Если (SurfaceStaticLighting->SizeX > SHADOWMAP_TEXTURE_WIDTH || SurfaceStaticLighting->SizeY > SHADOWMAP_TEXTURE_HEIGHT)
1039         Записывает в TextureSizeX значение (SurfaceStaticLighting->SizeX + 3) & ~3
1040         Записывает в TextureSizeY значение (SurfaceStaticLighting->SizeY + 3) & ~3
1044       Записывает в Group значение ::new(SurfaceGroups) FSurfaceStaticLightingGroup(TextureSizeX,TextureSizeY)
1047       Цикл — for(TMap<ULightComponent*,FShadowMapData2D*>::TConstIterator ShadowMapDataIt(SurfaceStaticLighting->ShadowMapData);ShadowMapDataIt;++ShadowMapDataIt)
1049         Вызывает Group->ShadowMappedLights.Add(ShadowMapDataIt.Key())
1053       Вызывает verify(Group->AddSurface(SurfaceStaticLighting))
1058   Цикл — for(int32 GroupIndex = 0;GroupIndex < SurfaceGroups.Num();GroupIndex++)
1060     Объявляет — const FSurfaceStaticLightingGroup& SurfaceGroup = SurfaceGroups[GroupIndex];
1061     Объявляет — const uint32 GroupSizeX = SurfaceGroup.TextureLayout.GetSizeX();
1062     Объявляет — const uint32 GroupSizeY = SurfaceGroup.TextureLayout.GetSizeY();
1065     Объявляет — FQuantizedLightmapData* GroupQuantizedData = new FQuantizedLightmapData;
1066     Записывает в GroupQuantizedData->SizeX значение GroupSizeX
1067     Записывает в GroupQuantizedData->SizeY значение GroupSizeY
1068     Вызывает GroupQuantizedData->Data.Empty(GroupSizeX * GroupSizeY)
1069     Вызывает GroupQuantizedData->Data.AddZeroed(GroupSizeX * GroupSizeY)
1072     Вызывает FMemory::Memzero(GroupQuantizedData->Scale, sizeof(GroupQuantizedData->Scale))
1073     Вызывает FMemory::Memzero(GroupQuantizedData->Add, sizeof(GroupQuantizedData->Add))
1075     Объявляет — float MinCoefficient[NUM_STORED_LIGHTMAP_COEF][4];
1076     Объявляет — float MaxCoefficient[NUM_STORED_LIGHTMAP_COEF][4];
1078     Цикл — for( int32 CoefficientIndex = 0; CoefficientIndex < NUM_STORED_LIGHTMAP_COEF; CoefficientIndex += 2 )
1080       Цикл — for( int32 ColorIndex = 0; ColorIndex < 4; ColorIndex++ )
1083         Записывает в MinCoefficient[ CoefficientIndex ][ ColorIndex ] значение 10000.0f
1084         Записывает в MaxCoefficient[ CoefficientIndex ][ ColorIndex ] значение 0.0f
1087         Записывает в MinCoefficient[ CoefficientIndex + 1 ][ ColorIndex ] значение 10000.0f
1088         Записывает в MaxCoefficient[ CoefficientIndex + 1 ][ ColorIndex ] значение -10000.0f
1092     Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < SurfaceGroup.Surfaces.Num();SurfaceIndex++)
1094       Объявляет — const FBSPSurfaceStaticLighting* SurfaceStaticLighting = SurfaceGroup.Surfaces[SurfaceIndex].SurfaceStaticLighting;
1096       Цикл — for(int32 CoefficientIndex = 0;CoefficientIndex < NUM_STORED_LIGHTMAP_COEF;CoefficientIndex++)
1098         Цикл — for(int32 ColorIndex = 0;ColorIndex < 4;ColorIndex++)
1110           Объявляет — float Scale = SurfaceStaticLighting->QuantizedData->Scale[CoefficientIndex][ColorIndex];
1111           Объявляет — float Add = SurfaceStaticLighting->QuantizedData->Add[CoefficientIndex][ColorIndex];
1112           Объявляет — float Min = Add;
1113           Объявляет — float Max = Scale + Add;
1115           Записывает в MinCoefficient[CoefficientIndex][ColorIndex] значение FMath::Min(MinCoefficient[CoefficientIndex][ColorIndex], Min)
1116           Записывает в MaxCoefficient[CoefficientIndex][ColorIndex] значение FMath::Max(MaxCoefficient[CoefficientIndex][ColorIndex], Max)
1122     Цикл — for(int32 CoefficientIndex = 0;CoefficientIndex < NUM_STORED_LIGHTMAP_COEF;CoefficientIndex++)
1124       Цикл — for(int32 ColorIndex = 0;ColorIndex < 4;ColorIndex++)
1126         Записывает в GroupQuantizedData->Scale[CoefficientIndex][ColorIndex] значение FMath::Max(MaxCoefficient[CoefficientIndex][ColorIndex] - MinCoefficient[CoefficientIndex][ColorIndex], UE_DELTA)
1127         Записывает в GroupQuantizedData->Add[CoefficientIndex][ColorIndex] значение MinCoefficient[CoefficientIndex][ColorIndex]
1132     Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < SurfaceGroup.Surfaces.Num();SurfaceIndex++)
1134       Объявляет — const FSurfaceStaticLightingGroup::FSurfaceInfo& SurfaceInfo = SurfaceGroup.Surfaces[SurfaceIndex];
1135       Объявляет — const FBSPSurfaceStaticLighting* SurfaceStaticLighting = SurfaceInfo.SurfaceStaticLighting;
1137       Обновляет GroupQuantizedData->bHasSkyShadowing операцией |= с SurfaceStaticLighting->QuantizedData->bHasSkyShadowing
1140       Цикл — for(int32 Y = SurfaceStaticLighting->MappedRect.Min.Y; Y < SurfaceStaticLighting->MappedRect.Max.Y; Y++)
1142         Цикл — for(int32 X = SurfaceStaticLighting->MappedRect.Min.X; X < SurfaceStaticLighting->MappedRect.Max.X; X++)
1145           Объявляет — FLightMapCoefficients& SourceSample = SurfaceStaticLighting->QuantizedData->Data[Y * SurfaceStaticLighting->SizeX + X];
1146           Объявляет — FLightMapCoefficients& DestSample = GroupQuantizedData->Data[(SurfaceInfo.BaseY + Y - SurfaceStaticLighting->MappedRect.Min.Y) * GroupSizeX + (SurfaceInfo.BaseX + X - SurfaceStaticLighting->MappedRect.Min.X)];
1149           Записывает в DestSample.Coverage значение SourceSample.Coverage
1154           Объявляет — float LogL = (float)SourceSample.Coefficients[0][3] / 255.0f;
1155           Объявляет — float Residual = (float)SourceSample.Coefficients[1][3] / 255.0f;
1156           Обновляет LogL операцией += с ( Residual - 0.5f ) / 255.0f
1157           Записывает в LogL значение LogL * SurfaceStaticLighting->QuantizedData->Scale[0][3] + SurfaceStaticLighting->QuantizedData->Add[0][3]
1160           Записывает в LogL значение ( LogL - GroupQuantizedData->Add[0][3] ) / GroupQuantizedData->Scale[0][3]
1161           Записывает в Residual значение LogL * 255.0f - FMath::RoundToFloat( LogL * 255.0f ) + 0.5f
1163           Записывает в DestSample.Coefficients[0][3] значение (uint8)FMath::Clamp<int32>( FMath::RoundToInt( LogL * 255.0f ), 0, 255 )
1164           Записывает в DestSample.Coefficients[1][3] значение (uint8)FMath::Clamp<int32>( FMath::RoundToInt( Residual * 255.0f ), 0, 255 )
1168           Цикл — for(int32 CoefficientIndex = 0;CoefficientIndex < NUM_STORED_LIGHTMAP_COEF;CoefficientIndex++)
1171             Цикл — for(int32 ColorIndex = 0;ColorIndex < 3;ColorIndex++)
1174               Объявляет — float Dequantized = (float)SourceSample.Coefficients[CoefficientIndex][ColorIndex] / 255.0f;
1175               Объявляет — const float Exponent = CoefficientIndex == 0 ? 2.0f : 1.0f;
1176               Записывает в Dequantized значение FMath::Pow(Dequantized, Exponent)
1178               Объявляет — const float Unpacked = Dequantized * SurfaceStaticLighting->QuantizedData->Scale[CoefficientIndex][ColorIndex] + SurfaceStaticLighting->QuantizedData->Add[CoefficientIndex][ColorIndex];
1179               Объявляет — const float Repacked = ( Unpacked - GroupQuantizedData->Add[CoefficientIndex][ColorIndex] ) / GroupQuantizedData->Scale[CoefficientIndex][ColorIndex];
1182               Записывает в DestSample.Coefficients[CoefficientIndex][ColorIndex] значение (uint8)FMath::Clamp<int32>( FMath::RoundToInt( FMath::Pow( Repacked, 1.0f / Exponent ) * 255.0f ), 0, 255 )
1186           Цикл — for(int32 ColorIndex = 0;ColorIndex < 4;ColorIndex++)
1188             Записывает в DestSample.SkyOcclusion[ColorIndex] значение SourceSample.SkyOcclusion[ColorIndex]
1191           Записывает в DestSample.AOMaterialMask значение SourceSample.AOMaterialMask
1196       Операция — delete SurfaceStaticLighting->QuantizedData
1200     Объявляет — FBox GroupBox(ForceInit);
1201     Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < SurfaceGroup.Surfaces.Num();SurfaceIndex++)
1203       Объявляет — const FSurfaceStaticLightingGroup::FSurfaceInfo& SurfaceInfo = SurfaceGroup.Surfaces[SurfaceIndex];
1204       Объявляет — const FBSPSurfaceStaticLighting* SurfaceStaticLighting = SurfaceInfo.SurfaceStaticLighting;
1205       Обновляет GroupBox операцией += с SurfaceStaticLighting->BoundingBox
1207     Объявляет — FBoxSphereBounds GroupLightmapBounds( GroupBox );
1210     Объявляет — ELightMapPaddingType PaddingType = GAllowLightmapPadding ? LMPT_PrePadding : LMPT_NoPadding;
1212     Объявляет — const bool bHasNonZeroData = GroupQuantizedData->HasNonZeroData();
1217     Объявляет — const bool bHasRelevantLights = SurfaceGroup.Surfaces.ContainsByPredicate([](const FSurfaceStaticLightingGroup::FSurfaceInfo& SurfaceInfo) { return SurfaceInfo.SurfaceStaticLighting->RelevantLightsGuid.Num() > 0; });
1218     Объявляет — const bool bNeedsLightMap = bHasNonZeroData || SurfaceGroup.ShadowMappedLights.Num() > 0 || bHasRelevantLights || GroupQuantizedData->bHasSkyShadowing;
1220     Объявляет — UMapBuildDataRegistry* Registry = LightingContext->GetOrCreateRegistryForLevel(LightingLevel);
1223     Объявляет — TMap<ULightComponent*,FShadowMapData2D*> GroupShadowMapData;
1224     Цикл — for(int32 LightIndex = 0;LightIndex < SurfaceGroup.ShadowMappedLights.Num();LightIndex++)
1226       Вызывает GroupShadowMapData.Add( SurfaceGroup.ShadowMappedLights[LightIndex], new FQuantizedShadowSignedDistanceFieldData2D(GroupSizeX,GroupSizeY) )
1233     Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < SurfaceGroup.Surfaces.Num();SurfaceIndex++)
1235       Объявляет — const FSurfaceStaticLightingGroup::FSurfaceInfo& SurfaceInfo = SurfaceGroup.Surfaces[SurfaceIndex];
1236       Объявляет — const FBSPSurfaceStaticLighting* SurfaceStaticLighting = SurfaceInfo.SurfaceStaticLighting;
1238       Цикл — for(TMap<ULightComponent*,FShadowMapData2D*>::TConstIterator ShadowMapDataIt(SurfaceStaticLighting->ShadowMapData);ShadowMapDataIt;++ShadowMapDataIt)
1240         Объявляет — FShadowMapData2D* GroupShadowMap = GroupShadowMapData.FindRef(ShadowMapDataIt.Key());
1242         Если ( !GroupShadowMap )
1245           Переходит к следующей итерации — continue;
1248         Объявляет — FShadowMapData2D* SurfaceShadowMap = ShadowMapDataIt.Value();
1250         Объявляет — FQuantizedShadowSignedDistanceFieldData2D* GroupShadowFactorData = (FQuantizedShadowSignedDistanceFieldData2D*)GroupShadowMap;
1253         Объявляет — TArray<FQuantizedSignedDistanceFieldShadowSample> QuantizedData;
1254         Вызывает SurfaceShadowMap->Quantize( QuantizedData )
1257         Цикл — for(int32 Y = SurfaceStaticLighting->MappedRect.Min.Y; Y < SurfaceStaticLighting->MappedRect.Max.Y; Y++)
1259           Цикл — for(int32 X = SurfaceStaticLighting->MappedRect.Min.X; X < SurfaceStaticLighting->MappedRect.Max.X; X++)
1261             Объявляет — const FQuantizedSignedDistanceFieldShadowSample& SourceSample = QuantizedData[Y * SurfaceStaticLighting->SizeX + X];
1262             Объявляет — FQuantizedSignedDistanceFieldShadowSample& DestSample = (*GroupShadowFactorData)(SurfaceInfo.BaseX + X - SurfaceStaticLighting->MappedRect.Min.X, SurfaceInfo.BaseY + Y - SurfaceStaticLighting->MappedRect.Min.Y);
1263             Записывает в DestSample значение SourceSample
1270     Объявляет — FLightMap2D* LightMap = nullptr;
1271     Объявляет — FShadowMap2D* ShadowMap = nullptr;
1273     Если (bNeedsLightMap)
1275       Если (bUseVirtualTextures)
1278         Записывает в LightMap значение FLightMap2D::AllocateLightMap(Registry, GroupQuantizedData, GroupShadowMapData, GroupLightmapBounds, PaddingType, LMF_None)
1280       Иначе
1282         Объявляет — TMap<ULightComponent*, FShadowMapData2D*> EmptyShadowMapData;
1283         Записывает в LightMap значение FLightMap2D::AllocateLightMap(Registry, GroupQuantizedData, EmptyShadowMapData, GroupLightmapBounds, PaddingType, LMF_None)
1287     Если (GroupShadowMapData.Num() && !bUseVirtualTextures)
1289       Записывает в ShadowMap значение FShadowMap2D::AllocateShadowMap( Registry, GroupShadowMapData, GroupLightmapBounds, PaddingType, SMF_None )
1293     Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < SurfaceGroup.Surfaces.Num();SurfaceIndex++)
1295       Объявляет — const FSurfaceStaticLightingGroup::FSurfaceInfo& SurfaceInfo = SurfaceGroup.Surfaces[SurfaceIndex];
1296       Объявляет — const FBSPSurfaceStaticLighting* SurfaceStaticLighting = SurfaceInfo.SurfaceStaticLighting;
1298       Цикл — for(int32 NodeIndex = 0;NodeIndex < SurfaceStaticLighting->NodeGroup->Nodes.Num();NodeIndex++)
1300         Объявляет — const FBspNode& Node = Nodes[SurfaceStaticLighting->NodeGroup->Nodes[NodeIndex]];
1301         Цикл — for(int32 VertexIndex = 0;VertexIndex < Node.NumVertices;VertexIndex++)
1303           Объявляет — FVert& Vert = Verts[Node.iVertPool + VertexIndex];
1304           Объявляет — const FVector3f& WorldPosition = Points[Vert.pVertex];
1305           Объявляет — const FVector4 StaticLightingTextureCoordinate = SurfaceStaticLighting->NodeGroup->WorldToMap.TransformPosition((FVector)WorldPosition);
1307           Объявляет — uint32 PaddedSizeX = SurfaceStaticLighting->SizeX;
1308           Объявляет — uint32 PaddedSizeY = SurfaceStaticLighting->SizeY;
1309           Объявляет — uint32 BaseX = SurfaceInfo.BaseX - SurfaceStaticLighting->MappedRect.Min.X;
1310           Объявляет — uint32 BaseY = SurfaceInfo.BaseY - SurfaceStaticLighting->MappedRect.Min.Y;
1311           Если (GLightmassDebugOptions.bPadMappings && GAllowLightmapPadding)
1313             Если ((PaddedSizeX > 2) && (PaddedSizeY > 2))
1315               Обновляет PaddedSizeX операцией -= с 2
1316               Обновляет PaddedSizeY операцией -= с 2
1317               Обновляет BaseX операцией += с 1
1318               Обновляет BaseY операцией += с 1
1322           Записывает в Vert.ShadowTexCoord.X значение (BaseX + StaticLightingTextureCoordinate.X * PaddedSizeX) / (float)GroupSizeX
1323           Записывает в Vert.ShadowTexCoord.Y значение (BaseY + StaticLightingTextureCoordinate.Y * PaddedSizeY) / (float)GroupSizeY
1329     Объявляет — TArray<UModelComponent*> Components;
1330     Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < SurfaceGroup.Surfaces.Num();SurfaceIndex++)
1332       Объявляет — const FSurfaceStaticLightingGroup::FSurfaceInfo& SurfaceInfo = SurfaceGroup.Surfaces[SurfaceIndex];
1333       Объявляет — const FBSPSurfaceStaticLighting* SurfaceStaticLighting = SurfaceInfo.SurfaceStaticLighting;
1336       Цикл — for(int32 NodeIndex = 0;NodeIndex < SurfaceStaticLighting->NodeGroup->Nodes.Num();NodeIndex++)
1338         Объявляет — const FBspNode& Node = Nodes[SurfaceStaticLighting->NodeGroup->Nodes[NodeIndex]];
1339         Вызывает Components.AddUnique(LightingLevel->ModelComponents[Node.ComponentIndex])
1344     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
1346       Объявляет — UModelComponent* Component = Components[ComponentIndex];
1349       Объявляет — FModelElement* Element = UModelComponent::CreateNewTempElement(Component);
1351       Объявляет — FMeshMapBuildData& MeshBuildData = Registry->AllocateMeshBuildData(Element->MapBuildDataId, true);
1352       Записывает в MeshBuildData.LightMap значение LightMap
1353       Записывает в MeshBuildData.ShadowMap значение ShadowMap
1355       Объявляет — TSet<FGuid> TempIrrelevantLights;
1356       Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < SurfaceGroup.Surfaces.Num();SurfaceIndex++)
1358         Объявляет — const FSurfaceStaticLightingGroup::FSurfaceInfo& SurfaceInfo = SurfaceGroup.Surfaces[SurfaceIndex];
1359         Объявляет — const FBSPSurfaceStaticLighting* SurfaceStaticLighting = SurfaceInfo.SurfaceStaticLighting;
1362         Цикл — for(int32 LightIndex = 0;LightIndex < SurfaceStaticLighting->NodeGroup->RelevantLights.Num();LightIndex++)
1364           Объявляет — ULightComponent* Light = SurfaceStaticLighting->NodeGroup->RelevantLights[LightIndex];
1367           Объявляет — const bool bIsInLightMap = MeshBuildData.LightMap && MeshBuildData.LightMap->ContainsLight(Light->LightGuid);
1368           Объявляет — const bool bIsInShadowMap = MeshBuildData.ShadowMap && MeshBuildData.ShadowMap->ContainsLight(Light->LightGuid);
1369           Если (!bIsInLightMap && !bIsInShadowMap)
1372             Вызывает TempIrrelevantLights.Add(Light->LightGuid)
1377         Цикл — for(int32 NodeIndex = 0;NodeIndex < SurfaceStaticLighting->NodeGroup->Nodes.Num();NodeIndex++)
1379           Объявляет — const int32 ModelNodeIndex = SurfaceStaticLighting->NodeGroup->Nodes[NodeIndex];
1381           Если (Nodes[ModelNodeIndex].ComponentIndex == Component->ComponentIndex)
1383             Вызывает Element->Nodes.Add(SurfaceStaticLighting->NodeGroup->Nodes[NodeIndex])
1389       Цикл — for(TSet<FGuid>::TIterator It(TempIrrelevantLights); It; ++It)
1391         Вызывает MeshBuildData.IrrelevantLights.Add(*It)
1397   Вызывает CachedMappings.Empty()
1400   Цикл — for (TMap<int32, FNodeGroup*>::TIterator It(NodeGroups); It; ++It)
1402     Операция — delete It.Value()
1404   Вызывает NodeGroups.Empty()
1407   Записывает в InvalidSurfaces значение true
```

<a id="sym-1339283"></a>

## UModel::ApplyStaticLighting::__anone0ce27a10102

Source/Runtime/Engine/Private/ModelLight.cpp, строка 1217 · function

```
UModel::ApplyStaticLighting::__anone0ce27a10102(const FSurfaceStaticLightingGroup::FSurfaceInfo& SurfaceInfo)
```

Лямбда AST · строки 1217–1217

```
1217 Захват лямбды — []
1217 Возвращает SurfaceInfo.SurfaceStaticLighting->RelevantLightsGuid.Num() > 0
```

<a id="sym-1339284"></a>

## __anon647877890111::ShouldDrawSurface

Source/Runtime/Engine/Private/ModelRender.cpp, строка 32 · function

```
bool __anon647877890111::ShouldDrawSurface(const FBspSurf & Surf)
```

AST · строки 32–40

```
34 Ветка препроцессора — #if WITH_EDITOR
36   Возвращает (Surf.PolyFlags & PF_Portal) == 0 && !Surf.IsHiddenEd()
37   Ветка препроцессора — #else
38     Возвращает (Surf.PolyFlags & PF_Portal) == 0
```

<a id="sym-1339285"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ModelRender.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogModelComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1339286"></a>

## FModelVertexBuffer::FModelVertexBuffer

Source/Runtime/Engine/Private/ModelRender.cpp, строка 50 · function

```
FModelVertexBuffer::FModelVertexBuffer(UModel * InModel)
```

AST · строки 50–52

```
51 Инициализирует — : Model(InModel)
52 Пустое тело функции.
```

<a id="sym-1339287"></a>

## operator <<

Source/Runtime/Engine/Private/ModelRender.cpp, строка 59 · function

```
FArchive & operator <<(FArchive & Ar,FModelVertexBuffer & B)
```

Границы Ctags · строки 59–89

```
61 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
63 Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::ModelVertexBufferSerialization)
65   Объявляет — TResourceArray<FDepecatedModelVertex, VERTEXBUFFER_ALIGNMENT> DepricatedVertices;
66   Вызывает DepricatedVertices.BulkSerialize(Ar)
67   Вызывает B.Vertices.Reset(DepricatedVertices.Num())
68   Перебор — for (const FDepecatedModelVertex& ModelVertex : DepricatedVertices)
70     Вызывает B.Vertices.Add(ModelVertex)
73 Иначе
73   Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::IncreaseNormalPrecision)
75     Объявляет — TArray<FDepecatedModelVertex> DepricatedVertices;
76     Вызывает DepricatedVertices.BulkSerialize(Ar)
77     Вызывает B.Vertices.Reset(DepricatedVertices.Num())
78     Перебор — for (const FDepecatedModelVertex& ModelVertex : DepricatedVertices)
80       Вызывает B.Vertices.Add(ModelVertex)
83   Иначе
85     Операция — Ar << B.Vertices
88 Возвращает Ar
```

<a id="sym-1339288"></a>

## UpdateHash

Source/Runtime/Engine/Private/ModelRender.cpp, строка 92 · function

```
void UpdateHash(FBlake3 & Builder,const FModelVertexBuffer & B)
```

AST · строки 92–101

```
94 Если (!B.Vertices.IsEmpty())
96   Операция — static_assert(alignof(FModelVertex) <= 1 || sizeof(FModelVertex) % alignof(FModelVertex) == 0, "We rely on zero padding in arrays");
97   Вызывает checkf(B.Vertices.Num() < 2 || (int64)&B.Vertices[1] - (int64)&B.Vertices[0] == sizeof(B.Vertices[0]), TEXT("We rely on zero padding in arrays"))
98   Вызывает Builder.Update(B.Vertices.GetData(), B.Vertices.Num() * sizeof(B.Vertices[0]))
```

<a id="sym-1339289"></a>

## UModelComponent::BuildRenderData

Source/Runtime/Engine/Private/ModelRender.cpp, строка 108 · function

```
void UModelComponent::BuildRenderData()
```

AST · строки 108–201

```
110 Если (IsRunningDedicatedServer())
112   Завершает вызов без значения
115 Объявляет — UModel* TheModel = GetModel();
117 Ветка препроцессора — #if WITH_EDITOR
118   Объявляет — const ULevel* Level = CastChecked<ULevel>(GetOuter());
119   Объявляет — const bool bIsGameWorld = !Level || !Level->OwningWorld || Level->OwningWorld->IsGameWorld();
123 Цикл — for(int32 ElementIndex = 0;ElementIndex < Elements.Num();ElementIndex++)
125   Объявляет — FModelElement& Element = Elements[ElementIndex];
128   Объявляет — TUniquePtr<FRawIndexBuffer16or32>* IndexBufferRef = TheModel->MaterialIndexBuffers.Find(Element.Material);
129   Если (!IndexBufferRef)
131     Записывает в IndexBufferRef значение &TheModel->MaterialIndexBuffers.Emplace(Element.Material,new FRawIndexBuffer16or32())
133   Объявляет — FRawIndexBuffer16or32* const IndexBuffer = IndexBufferRef->Get();
134   Вызывает check(IndexBuffer)
136   Записывает в Element.IndexBuffer значение IndexBuffer
137   Записывает в Element.FirstIndex значение IndexBuffer->Indices.Num()
138   Записывает в Element.NumTriangles значение 0
139   Записывает в Element.MinVertexIndex значение 0xffffffff
140   Записывает в Element.MaxVertexIndex значение 0
141   Вызывает Element.BoundingBox.Init()
142   Цикл — for(int32 NodeIndex = 0;NodeIndex < Element.Nodes.Num();NodeIndex++)
144     Объявляет — const uint16& NodeIdx = Element.Nodes[NodeIndex];
145     Если ( ensureMsgf( TheModel->Nodes.IsValidIndex( NodeIdx ), TEXT( "Invalid Node Index, Idx:%d, Num:%d" ), NodeIdx, TheModel->Nodes.Num() ) )
147       Объявляет — const FBspNode& Node = TheModel->Nodes[NodeIdx];
148       Если (Node.NumVertices == 0)
150         Записывает в Element.MinVertexIndex значение 0
151         Переходит к следующей итерации — continue;
154       Если ( ensureMsgf( TheModel->Surfs.IsValidIndex(Node.iSurf), TEXT("Invalid Surf Index, Idx:%d, Num:%d"), Node.iSurf, TheModel->Surfs.Num() ) )
156         Объявляет — const FBspSurf& Surf = TheModel->Surfs[Node.iSurf];
158         Ветка препроцессора — #if WITH_EDITOR
160           Если (!bIsGameWorld && !ShouldDrawSurface(Surf))
162             Переходит к следующей итерации — continue;
167         Если (Surf.PolyFlags & PF_Portal)
168           Переходит к следующей итерации — continue;
170         Цикл — for(uint32 BackFace = 0; BackFace < (uint32)((Surf.PolyFlags & PF_TwoSided) ? 2 : 1); BackFace++)
172           Цикл — for(int32 VertexIndex = 0; VertexIndex < Node.NumVertices; VertexIndex++)
174             Обновляет Element.BoundingBox операцией += с (FVector)TheModel->Points[TheModel->Verts[Node.iVertPool + VertexIndex].pVertex]
177           Цикл — for(int32 VertexIndex = 2; VertexIndex < Node.NumVertices; VertexIndex++)
179             Вызывает IndexBuffer->Indices.Add(Node.iVertexIndex + Node.NumVertices * BackFace)
180             Вызывает IndexBuffer->Indices.Add(Node.iVertexIndex + Node.NumVertices * BackFace + VertexIndex)
181             Вызывает IndexBuffer->Indices.Add(Node.iVertexIndex + Node.NumVertices * BackFace + VertexIndex - 1)
182             Операция — Element.NumTriangles++
184           Записывает в Element.MinVertexIndex значение FMath::Min(Node.iVertexIndex + Node.NumVertices * BackFace, Element.MinVertexIndex)
185           Записывает в Element.MaxVertexIndex значение FMath::Max(Node.iVertexIndex + Node.NumVertices * BackFace + Node.NumVertices - 1, Element.MaxVertexIndex)
187           Объявляет — uint32 NumModelVertices = TheModel->VertexBuffer.Buffers.StaticMeshVertexBuffer.GetNumVertices();
188           Если (Element.MaxVertexIndex >= NumModelVertices)
190             Вызывает UE_LOGF(LogModelComponent, Log, "Model %ls has elements that reference missing vertices. MaxVertex=%d, NumModelVertices=%d", *GetPathName(), Element.MaxVertexIndex, NumModelVertices)
198   Вызывает IndexBuffer->Indices.Shrink()
199   Вызывает IndexBuffer->ComputeIndexWidth()
```

<a id="sym-1339290"></a>

## FModelSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/ModelRender.cpp, строка 212 · function

```
SIZE_T FModelSceneProxy::GetTypeHash() const
```

AST · строки 212–216

```
214 Объявляет — static size_t UniquePointer;
215 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1339291"></a>

## FModelSceneProxy::FModelSceneProxy

Source/Runtime/Engine/Private/ModelRender.cpp, строка 218 · function

```
FModelSceneProxy::FModelSceneProxy(UModelComponent * InComponent)
```

AST · строки 218–269

```
218 Инициализирует — : FPrimitiveSceneProxy(InComponent), VertexFactory(GetScene().GetFeatureLevel(), "FModelSceneProxy"), Component(InComponent), CollisionResponse(InComponent->GetCollisionResponseToChannels()) #if WITH_EDITOR , CollisionMaterialInstance(GEngine->ShadedLevelColorationUnlitMaterial ? GEngine->ShadedLevelColorationUnlitMaterial->GetRenderProxy() : nullptr, FColor(157,149,223,255))
231 Записывает в bSinglePassGDME значение true
233 Вызывает ENQUEUE_RENDER_COMMAND(InitOrUpdateVertexBufferCmd)([VertexBuffer = &InComponent->GetModel()->VertexBuffer](FRHICommandList& RHICmdList) { if (!VertexBuffer->Buffers.PositionVertexBuffer.IsInitialized()) { VertexBuffer->Buffers.PositionVertexBuffer.InitResource(RHICmdList); } else if (VertexBuffer->RefCount == 0) { // Only allow update when no other FModelSceneProxy's is using the vertex buffer // otherwise their resources will become invalid VertexBuffer->Buffers.PositionVertexBuffer.UpdateRHI(RHICmdList); } if (!VertexBuffer->Buffers.StaticMeshVertexBuffer.IsInitialized()) { VertexBuffer->Buffers.StaticMeshVertexBuffer.InitResource(RHICmdList); } else if (VertexBuffer->RefCount == 0) { VertexBuffer->Buffers.StaticMeshVertexBuffer.UpdateRHI(RHICmdList); } })
255 Вызывает InComponent->GetModel()->VertexBuffer.Buffers.InitModelVF(&VertexFactory)
257 Вызывает OverrideOwnerName(NAME_BSP)
258 Объявляет — const TIndirectArray<FModelElement>& SourceElements = Component->GetElements();
260 Вызывает Elements.Empty(SourceElements.Num())
261 Цикл — for(int32 ElementIndex = 0;ElementIndex < SourceElements.Num();ElementIndex++)
263   Объявляет — const FModelElement& SourceElement = SourceElements[ElementIndex];
264   Объявляет — FElementInfo* Element = new(Elements) FElementInfo(SourceElement, &VertexFactory, ElementIndex);
265   Обновляет MaterialRelevance операцией |= с Element->GetMaterial()->GetRelevance(GetScene().GetShaderPlatform())
268 Записывает в bGoodCandidateForCachedShadowmap значение CacheShadowDepthsFromPrimitivesUsingWPO() || (!MaterialRelevance.bUsesWorldPositionOffset && !MaterialRelevance.bUsesDisplacement)
```

<a id="sym-1339292"></a>

## FModelSceneProxy::FModelSceneProxy::__anon647877890202

Source/Runtime/Engine/Private/ModelRender.cpp, строка 234 · function

```
FModelSceneProxy::FModelSceneProxy::__anon647877890202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 234–254

```
233 Захват лямбды — [VertexBuffer = &InComponent->GetModel()->VertexBuffer]
235 Если (!VertexBuffer->Buffers.PositionVertexBuffer.IsInitialized())
237   Вызывает VertexBuffer->Buffers.PositionVertexBuffer.InitResource(RHICmdList)
239 Иначе
239   Если (VertexBuffer->RefCount == 0)
243     Вызывает VertexBuffer->Buffers.PositionVertexBuffer.UpdateRHI(RHICmdList)
246 Если (!VertexBuffer->Buffers.StaticMeshVertexBuffer.IsInitialized())
248   Вызывает VertexBuffer->Buffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
250 Иначе
250   Если (VertexBuffer->RefCount == 0)
252     Вызывает VertexBuffer->Buffers.StaticMeshVertexBuffer.UpdateRHI(RHICmdList)
```

<a id="sym-1339293"></a>

## FModelSceneProxy::~FModelSceneProxy

Source/Runtime/Engine/Private/ModelRender.cpp, строка 271 · function

```
FModelSceneProxy::~FModelSceneProxy()
```

Передаёт управление VertexFactory.ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-1339294"></a>

## FModelSceneProxy::IsCollisionView

Source/Runtime/Engine/Private/ModelRender.cpp, строка 276 · function

```
bool FModelSceneProxy::IsCollisionView(const FSceneView * View,bool & bDrawCollision) const
```

AST · строки 276–291

```
278 Объявляет — const bool bInCollisionView = View->Family->EngineShowFlags.CollisionVisibility || View->Family->EngineShowFlags.CollisionPawn;
279 Если (bInCollisionView)
282   Записывает в bDrawCollision значение View->Family->EngineShowFlags.CollisionPawn && IsCollisionEnabled() && (CollisionResponse.GetResponse(ECC_Pawn) != ECR_Ignore)
283   Обновляет bDrawCollision операцией |= с View->Family->EngineShowFlags.CollisionVisibility && IsCollisionEnabled() && (CollisionResponse.GetResponse(ECC_Visibility) != ECR_Ignore)
285 Иначе
287   Записывает в bDrawCollision значение false
290 Возвращает bInCollisionView
```

<a id="sym-1339295"></a>

## FModelSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/ModelRender.cpp, строка 293 · function

```
HHitProxy * FModelSceneProxy::CreateHitProxies(UPrimitiveComponent *,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 293–298

```
295 Объявляет — HHitProxy* ModelHitProxy = new HModel(Component, Component->GetModel());
296 Вызывает OutHitProxies.Add(ModelHitProxy)
297 Возвращает ModelHitProxy
```

<a id="sym-1339296"></a>

## FModelSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/ModelRender.cpp, строка 300 · function

```
void FModelSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST с фрагментами · строки 300–506

```
302 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FModelSceneProxy_GetMeshElements)
303 Объявляет — bool bAnySelectedSurfs = false;
305 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
307   Если (VisibilityMap & (1 << ViewIndex))
309     Объявляет — const FSceneView* View = Views[ViewIndex];
312     Объявляет — const FSceneViewFamily& ViewSpecificFamily = *View->Family;
314     Объявляет — bool bShowSelection = GIsEditor && !View->bIsGameView && ViewSpecificFamily.EngineShowFlags.Selection;
315     Объявляет — bool bDynamicBSPTriangles = bShowSelection || IsRichView(ViewSpecificFamily);
316     Объявляет — bool bShowBSPTriangles = ViewSpecificFamily.EngineShowFlags.BSPTriangles;
317     Объявляет — bool bShowBSP = ViewSpecificFamily.EngineShowFlags.BSP;
319     Ветка препроцессора — #if WITH_EDITOR
320       Объявляет — bool bDrawCollision = false;
321       Объявляет — const bool bInCollisionView = IsCollisionView(View, bDrawCollision);
323       Если (bInCollisionView)
325         Записывает в bDynamicBSPTriangles значение true
330     Если (bDynamicBSPTriangles && bShowBSPTriangles && bShowBSP #if WITH_EDITOR && (!bInCollisionView || bDrawCollision) #endif )
336       Объявляет — ESceneDepthPriorityGroup DepthPriorityGroup = (ESceneDepthPriorityGroup)GetDepthPriorityGroup(View);
338       Объявляет — const FMaterialRenderProxy* MatProxyOverride = nullptr;
340       Ветка препроцессора — #if WITH_EDITOR
341         Если (bInCollisionView && AllowDebugViewmodes())
343           Записывает в MatProxyOverride значение &CollisionMaterialInstance
348       Если (bShowSelection)
350         Объявляет — uint32 TotalIndices = 0;
352         Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
354           Объявляет — const FModelElement& ModelElement = Component->GetElements()[ElementIndex];
355           Обновляет TotalIndices операцией += с ModelElement.NumTriangles * 3
358         Если (TotalIndices > 0)
360           Объявляет — FGlobalDynamicIndexBuffer& DynamicIndexBuffer = Collector.GetDynamicIndexBuffer();
361           Объявляет — FGlobalDynamicIndexBuffer::FAllocation IndexAllocation = DynamicIndexBuffer.Allocate<uint32>(TotalIndices);
363           Если (IndexAllocation.IsValid())
365             Объявляет — uint32* Indices = (uint32*)IndexAllocation.Buffer;
366             Объявляет — uint32 FirstIndex = IndexAllocation.FirstIndex;
368             Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
370               Объявляет — const FModelElement& ModelElement = Component->GetElements()[ElementIndex];
372               Если (ModelElement.NumTriangles > 0)
374                 Объявляет — const FElementInfo& ProxyElementInfo = Elements[ElementIndex];
375                 Объявляет — bool bHasSelectedSurfs = false;
376                 Объявляет — bool bHasHoveredSurfs = false;
378                 Цикл — for (uint32 BatchIndex = 0; BatchIndex < 3; BatchIndex++)
384                   Объявляет — const bool bOnlySelectedSurfaces = ( BatchIndex == 1 );
385                   Объявляет — const bool bOnlyHoveredSurfaces = ( BatchIndex == 2 );
387                   Если (bOnlySelectedSurfaces && !bHasSelectedSurfs)
389                     Переходит к следующей итерации — continue;
392                   Если (bOnlyHoveredSurfaces && !bHasHoveredSurfs)
394                     Переходит к следующей итерации — continue;
397                   Объявляет — uint32 MinVertexIndex = MAX_uint32;
398                   Объявляет — uint32 MaxVertexIndex = 0;
399                   Объявляет — uint32 NumIndices = 0;
401                   Цикл — for(int32 NodeIndex = 0;NodeIndex < ModelElement.Nodes.Num();NodeIndex++)
403                     Объявляет — UModel* ComponentModel = Component->GetModel();
404                     Если (ensureMsgf(ComponentModel->Nodes.IsValidIndex(ModelElement.Nodes[NodeIndex]), TEXT("Invalid Node Index, Idx:%d, Num:%d"), ModelElement.Nodes[NodeIndex], ComponentModel->Nodes.Num()))
406                       Объявляет — FBspNode& Node = ComponentModel->Nodes[ModelElement.Nodes[NodeIndex]];
408                       Если (ensureMsgf(ComponentModel->Surfs.IsValidIndex(Node.iSurf), TEXT("Invalid Surf Index, Idx:%d, Num:%d"), Node.iSurf, ComponentModel->Surfs.Num()))
410                         Объявляет — FBspSurf& Surf = ComponentModel->Surfs[Node.iSurf];
412                         Если (!ShouldDrawSurface(Surf))
414                           Переходит к следующей итерации — continue;
417                         Объявляет — const bool bSurfaceSelected = (Surf.PolyFlags & PF_Selected) == PF_Selected;
418                         Объявляет — const bool bSurfaceHovered = !bSurfaceSelected && ((Surf.PolyFlags & PF_Hovered) == PF_Hovered);
419                         Обновляет bHasSelectedSurfs операцией |= с bSurfaceSelected
420                         Обновляет bHasHoveredSurfs операцией |= с bSurfaceHovered
422                         Если (bSurfaceSelected == bOnlySelectedSurfaces && bSurfaceHovered == bOnlyHoveredSurfaces)
424                           Цикл — for (uint32 BackFace = 0; BackFace < (uint32)((Surf.PolyFlags & PF_TwoSided) ? 2 : 1); BackFace++)
426                             Цикл — for (int32 VertexIndex = 2; VertexIndex < Node.NumVertices; VertexIndex++)
428                               Записывает в *Indices++ значение Node.iVertexIndex + Node.NumVertices * BackFace
429                               Записывает в *Indices++ значение Node.iVertexIndex + Node.NumVertices * BackFace + VertexIndex
430                               Записывает в *Indices++ значение Node.iVertexIndex + Node.NumVertices * BackFace + VertexIndex - 1
431                               Обновляет NumIndices операцией += с 3
433                             Записывает в MinVertexIndex значение FMath::Min(Node.iVertexIndex + Node.NumVertices * BackFace,MinVertexIndex)
434                             Записывает в MaxVertexIndex значение FMath::Max(Node.iVertexIndex + Node.NumVertices * BackFace + Node.NumVertices - 1,MaxVertexIndex)
441                   Если (NumIndices > 0)
443                     Объявляет — FMeshBatch& MeshElement = Collector.AllocateMesh();
444                     Объявляет — FMeshBatchElement& BatchElement = MeshElement.Elements[0];
445                     Записывает в BatchElement.IndexBuffer значение IndexAllocation.IndexBuffer
446                     Записывает в MeshElement.VertexFactory значение &VertexFactory
447                     Записывает в MeshElement.MaterialRenderProxy значение (MatProxyOverride != nullptr) ? MatProxyOverride : ProxyElementInfo.GetMaterial()->GetRenderProxy()
448                     Записывает в MeshElement.LCI значение &ProxyElementInfo
449                     Записывает в BatchElement.FirstIndex значение FirstIndex
450                     Записывает в BatchElement.NumPrimitives значение NumIndices / 3
451                     Записывает в BatchElement.MinVertexIndex значение MinVertexIndex
452                     Записывает в BatchElement.MaxVertexIndex значение MaxVertexIndex
453                     Записывает в BatchElement.VertexFactoryUserData значение ProxyElementInfo.GetVertexFactoryUniformBuffer()
454                     Записывает в MeshElement.Type значение PT_TriangleList
455                     Записывает в MeshElement.DepthPriorityGroup значение DepthPriorityGroup
456                     Записывает в MeshElement.bCanApplyViewModeOverrides значение true
457                     Записывает в MeshElement.bUseWireframeSelectionColoring значение false
458                     Записывает в MeshElement.bUseSelectionOutline значение bOnlySelectedSurfaces
459                     Записывает в MeshElement.LODIndex значение 0
460                     Вызывает Collector.AddMesh(ViewIndex, MeshElement)
461                     Обновляет FirstIndex операцией += с NumIndices
465                 Обновляет bAnySelectedSurfs операцией |= с bHasSelectedSurfs
471       Иначе
473         Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
475           Объявляет — const FModelElement& ModelElement = Component->GetElements()[ElementIndex];
477           Если (ModelElement.NumTriangles > 0)
479             Объявляет — FMeshBatch& MeshElement = Collector.AllocateMesh();
480             Объявляет — FMeshBatchElement& BatchElement = MeshElement.Elements[0];
481             Записывает в BatchElement.IndexBuffer значение ModelElement.IndexBuffer
482             Записывает в MeshElement.VertexFactory значение &VertexFactory
483             Записывает в MeshElement.MaterialRenderProxy значение (MatProxyOverride != nullptr) ? MatProxyOverride : Elements[ElementIndex].GetMaterial()->GetRenderProxy()
484             Записывает в MeshElement.LCI значение &Elements[ElementIndex]
485             Записывает в BatchElement.FirstIndex значение ModelElement.FirstIndex
486             Записывает в BatchElement.NumPrimitives значение ModelElement.NumTriangles
487             Записывает в BatchElement.MinVertexIndex значение ModelElement.MinVertexIndex
488             Записывает в BatchElement.MaxVertexIndex значение ModelElement.MaxVertexIndex
489             Записывает в BatchElement.VertexFactoryUserData значение Elements[ElementIndex].GetVertexFactoryUniformBuffer()
490             Записывает в MeshElement.Type значение PT_TriangleList
491             Записывает в MeshElement.DepthPriorityGroup значение DepthPriorityGroup
492             Записывает в MeshElement.bCanApplyViewModeOverrides значение true
493             Записывает в MeshElement.bUseWireframeSelectionColoring значение false
494             Записывает в MeshElement.LODIndex значение 0
495             Вызывает Collector.AddMesh(ViewIndex, MeshElement)
505 Вызывает const_cast<FModelSceneProxy*>(this)->SetSelection_RenderThread(bAnySelectedSurfs,false)
```

<a id="sym-1339297"></a>

## FModelSceneProxy::DrawStaticElements

Source/Runtime/Engine/Private/ModelRender.cpp, строка 508 · function

```
void FModelSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 508–545

```
510 Если (!HasViewDependentDPG())
513   Объявляет — ESceneDepthPriorityGroup PrimitiveDPG = GetStaticDepthPriorityGroup();
515   Вызывает PDI->ReserveMemoryForMeshes(Elements.Num())
517   Цикл — for (int32 ElementIndex = 0;ElementIndex < Elements.Num();ElementIndex++)
519     Объявляет — const FModelElement& ModelElement = Component->GetElements()[ElementIndex];
520     Если (ModelElement.NumTriangles > 0)
522       Объявляет — FMeshBatch MeshElement;
523       Объявляет — FMeshBatchElement& BatchElement = MeshElement.Elements[0];
524       Записывает в BatchElement.IndexBuffer значение ModelElement.IndexBuffer
525       Записывает в MeshElement.VertexFactory значение &VertexFactory
526       Записывает в MeshElement.MaterialRenderProxy значение Elements[ElementIndex].GetMaterial()->GetRenderProxy()
527       Записывает в MeshElement.LCI значение &Elements[ElementIndex]
528       Записывает в BatchElement.FirstIndex значение ModelElement.FirstIndex
529       Записывает в BatchElement.NumPrimitives значение ModelElement.NumTriangles
530       Записывает в BatchElement.MinVertexIndex значение ModelElement.MinVertexIndex
531       Записывает в BatchElement.MaxVertexIndex значение ModelElement.MaxVertexIndex
532       Записывает в BatchElement.VertexFactoryUserData значение Elements[ElementIndex].GetVertexFactoryUniformBuffer()
533       Записывает в MeshElement.Type значение PT_TriangleList
534       Записывает в MeshElement.DepthPriorityGroup значение (uint8)PrimitiveDPG
535       Записывает в MeshElement.LODIndex значение 0
536       Объявляет — const bool bValidIndexBuffer = !BatchElement.IndexBuffer || (BatchElement.IndexBuffer && BatchElement.IndexBuffer->IsInitialized() && BatchElement.IndexBuffer->IndexBufferRHI);
537       Вызывает ensure(bValidIndexBuffer)
538       Если (bValidIndexBuffer)
540         Вызывает PDI->DrawMesh(MeshElement, FLT_MAX)
```

<a id="sym-1339298"></a>

## FModelSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/ModelRender.cpp, строка 547 · function

```
FPrimitiveViewRelevance FModelSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 547–566

```
549 Объявляет — FPrimitiveViewRelevance Result;
550 Записывает в Result.bDrawRelevance значение IsShown(View) && View->Family->EngineShowFlags.BSPTriangles && View->Family->EngineShowFlags.BSP
551 Объявляет — bool bShowSelectedTriangles = GIsEditor && !View->bIsGameView && View->Family->EngineShowFlags.Selection;
552 Объявляет — bool bCollisionView = View->Family->EngineShowFlags.CollisionPawn || View->Family->EngineShowFlags.CollisionVisibility;
553 Если (IsRichView(*View->Family) || HasViewDependentDPG() || bCollisionView || (bShowSelectedTriangles && HasSelectedSurfaces()))
556   Записывает в Result.bDynamicRelevance значение true
558 Иначе
560   Записывает в Result.bStaticRelevance значение true
562 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
563 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
564 Записывает в Result.bVelocityRelevance значение (VelocityIncludeStationaryPrimitives(View->GetShaderPlatform()) || DrawsVelocity()) && Result.bOpaque && Result.bRenderInMainPass
565 Возвращает Result
```

<a id="sym-1339299"></a>

## FModelSceneProxy::CanBeOccluded

Source/Runtime/Engine/Private/ModelRender.cpp, строка 568 · function

```
bool FModelSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 568–571

```
570 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-1339300"></a>

## FModelSceneProxy::GetLightRelevance

Source/Runtime/Engine/Private/ModelRender.cpp, строка 573 · function

```
void FModelSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

AST · строки 573–606

```
576 Записывает в bDynamic значение true
577 Записывает в bRelevant значение false
578 Записывает в bLightMapped значение true
579 Записывает в bShadowMapped значение true
581 Если (Elements.Num() > 0)
583   Цикл — for (int32 ElementIndex = 0;ElementIndex < Elements.Num();ElementIndex++)
585     Объявляет — const FElementInfo& LCI = Elements[ElementIndex];
586     Объявляет — ELightInteractionType InteractionType = LCI.GetInteraction(LightSceneProxy).GetType();
587     Если (InteractionType != LIT_CachedIrrelevant)
589       Записывает в bRelevant значение true
590       Если (InteractionType != LIT_CachedLightMap)
592         Записывает в bLightMapped значение false
594       Если (InteractionType != LIT_Dynamic)
596         Записывает в bDynamic значение false
601 Иначе
603   Записывает в bRelevant значение true
604   Записывает в bLightMapped значение false
```

<a id="sym-1339301"></a>

## FModelSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/ModelRender.cpp, строка 608 · function

```
uint32 FModelSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 608–608

```
608 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-1339302"></a>

## FModelSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/ModelRender.cpp, строка 609 · function

```
uint32 FModelSceneProxy::GetAllocatedSize(void) const
```

AST · строки 609–616

```
611 Объявляет — uint32 AdditionalSize = FPrimitiveSceneProxy::GetAllocatedSize();
613 Обновляет AdditionalSize операцией += с Elements.GetAllocatedSize()
615 Возвращает ( AdditionalSize )
```

<a id="sym-1339303"></a>

## FModelSceneProxy::ShowInBSPSplitViewmode

Source/Runtime/Engine/Private/ModelRender.cpp, строка 618 · function

```
bool FModelSceneProxy::ShowInBSPSplitViewmode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 618–621

```
620 Возвращает true
```

<a id="sym-1339304"></a>

## FModelSceneProxy::HasSelectedSurfaces

Source/Runtime/Engine/Private/ModelRender.cpp, строка 626 · function

```
bool FModelSceneProxy::HasSelectedSurfaces() const
```

AST · строки 626–664

```
628 Ветка препроцессора — #if WITH_EDITOR
629   Если (!ensureMsgf(ABrush::GGeometryRebuildCause == nullptr, TEXT("Attempting to render brushes while they are being updated. Cause: %s"), ABrush::GGeometryRebuildCause))
631     Возвращает false
635 Объявляет — UModel* Model = Component->GetModel();
637 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
639   Объявляет — const FModelElement& ModelElement = Component->GetElements()[ElementIndex];
640   Если (ModelElement.NumTriangles > 0)
642     Цикл — for(int32 NodeIndex = 0;NodeIndex < ModelElement.Nodes.Num();NodeIndex++)
644       Объявляет — uint16 ModelNodeIndex = ModelElement.Nodes[NodeIndex];
647       Если (ensureMsgf(Model->Nodes.IsValidIndex(ModelNodeIndex), TEXT( "Invalid Node Index, Idx:%d, Num:%d" ), ModelNodeIndex, Model->Nodes.Num() ) )
649         Объявляет — FBspNode& Node = Model->Nodes[ModelNodeIndex];
650         Если (ensureMsgf(Model->Surfs.IsValidIndex(Node.iSurf), TEXT( "Invalid Surf Index, Idx:%d, Num:%d" ), Node.iSurf, Model->Surfs.Num() ) )
652           Объявляет — FBspSurf& Surf = Model->Surfs[Node.iSurf];
654           Если (ShouldDrawSurface(Surf) && (Surf.PolyFlags & (PF_Selected | PF_Hovered)) != 0)
656             Возвращает true
663 Возвращает false
```

<a id="sym-1339305"></a>

## FModelSceneProxy::FElementInfo::FElementInfo

Source/Runtime/Engine/Private/ModelRender.cpp, строка 673 · function

```
FModelSceneProxy::FElementInfo::FElementInfo(const FModelElement & InModelElement,const FLocalVertexFactory * InVertexFactory,int32 InElementIndex)
```

AST · строки 673–707

```
674 Инициализирует — : FLightCacheInterface() , Bounds(InModelElement.BoundingBox)
677 Объявляет — const FMeshMapBuildData* MapBuildData = InModelElement.GetMeshMapBuildData();
679 Если (MapBuildData)
681   Вызывает SetLightMap(MapBuildData->LightMap)
682   Вызывает SetShadowMap(MapBuildData->ShadowMap)
683   Вызывает SetResourceCluster(MapBuildData->ResourceCluster)
684   Записывает в IrrelevantLights значение MapBuildData->IrrelevantLights
687 Объявляет — const bool bHasStaticLighting = GetLightMap() != nullptr || GetShadowMap() != nullptr;
690 Записывает в Material значение InModelElement.Material
693 Если (!Material || (bHasStaticLighting && !Material->CheckMaterialUsage(MATUSAGE_StaticLighting)))
695   Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
699 Объявляет — TUniformBufferRef<FLocalVertexFactoryUniformShaderParameters>* UniformBufferPtr = &VertexFactoryUniformBuffer;
701 Вызывает ENQUEUE_RENDER_COMMAND(FElementInfoCreateLocalVFUniformBuffer)( [UniformBufferPtr, VertexFactory = InVertexFactory, ElementIndex = InElementIndex](FRHICommandListImmediate& RHICmdList) { *UniformBufferPtr = CreateLocalVFUniformBuffer(VertexFactory, ElementIndex, nullptr, 0, 0); })
```

<a id="sym-1339306"></a>

## FModelSceneProxy::FElementInfo::FElementInfo::__anon647877890302

Source/Runtime/Engine/Private/ModelRender.cpp, строка 703 · function

```
FModelSceneProxy::FElementInfo::FElementInfo::__anon647877890302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 703–705

```
702 Захват лямбды — [UniformBufferPtr, VertexFactory = InVertexFactory, ElementIndex = InElementIndex]
704 Записывает в *UniformBufferPtr значение CreateLocalVFUniformBuffer(VertexFactory, ElementIndex, nullptr, 0, 0)
```

<a id="sym-1339307"></a>

## FModelSceneProxy::FElementInfo::GetInteraction

Source/Runtime/Engine/Private/ModelRender.cpp, строка 710 · function

```
FLightInteraction FModelSceneProxy::FElementInfo::GetInteraction(const FLightSceneProxy * LightSceneProxy) const
```

AST · строки 710–728

```
712 Объявляет — ELightInteractionType LightInteraction = GetStaticInteraction(LightSceneProxy, IrrelevantLights);
714 Если (LightInteraction != LIT_MAX)
716   Возвращает FLightInteraction(LightInteraction)
720 Если ( LightSceneProxy->AffectsBounds(Bounds) )
722   Возвращает FLightInteraction::Dynamic()
724 Иначе
726   Возвращает FLightInteraction::Irrelevant()
```

<a id="sym-1339308"></a>

## FModelSceneProxy::FElementInfo::GetMaterial

Source/Runtime/Engine/Private/ModelRender.cpp, строка 731 · function

```
UMaterialInterface * FModelSceneProxy::FElementInfo::GetMaterial() const
```

AST · строки 731–731

```
731 Возвращает Material
```

<a id="sym-1339309"></a>

## FModelSceneProxy::FElementInfo::GetVertexFactoryUniformBuffer

Source/Runtime/Engine/Private/ModelRender.cpp, строка 733 · function

```
FRHIUniformBuffer * FModelSceneProxy::FElementInfo::GetVertexFactoryUniformBuffer() const
```

AST · строки 733–733

```
733 Возвращает VertexFactoryUniformBuffer
```

<a id="sym-1339310"></a>

## FModelSceneProxy::FDynamicModelMeshBatch::FDynamicModelMeshBatch

Source/Runtime/Engine/Private/ModelRender.cpp, строка 760 · function

```
FModelSceneProxy::FDynamicModelMeshBatch::FDynamicModelMeshBatch(bool bInIsSelectedBatch)
```

AST · строки 760–765

```
761 Инициализирует — : FMeshBatch() , ModelElementIndex(0) , bIsSelectedBatch( bInIsSelectedBatch )
764 Пустое тело функции.
```

<a id="sym-1339311"></a>

## FModelSceneProxy::GetElementCount

Source/Runtime/Engine/Private/ModelRender.cpp, строка 781 · function

```
int32 FModelSceneProxy::GetElementCount() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает Elements.Num()
```

<a id="sym-1339312"></a>

## FModelSceneProxy::GetElement

Source/Runtime/Engine/Private/ModelRender.cpp, строка 791 · function

```
const FElementInfo * FModelSceneProxy::GetElement(int32 Index) const
```

AST · строки 791–798

```
793 Если (Index < Elements.Num())
795   Возвращает &(Elements[Index])
797 Возвращает nullptr
```

<a id="sym-1339313"></a>

## FModelSceneProxy::GetLCIs

Source/Runtime/Engine/Private/ModelRender.cpp, строка 800 · function

```
void FModelSceneProxy::GetLCIs(FLCIArray & LCIs)
```

AST · строки 800–808

```
802 Вызывает LCIs.Reserve(Elements.Num())
803 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
805   Объявляет — FLightCacheInterface* LCI = &Elements[ElementIndex];
806   Вызывает LCIs.Push(LCI)
```

<a id="sym-1339314"></a>

## UModelComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/ModelRender.cpp, строка 812 · function

```
void UModelComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 812–827

```
814 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ElementIndex++)
816   Объявляет — FModelElement& Element = Elements[ElementIndex];
817   Объявляет — TUniquePtr<FRawIndexBuffer16or32>* IndexBufferRef = Model->MaterialIndexBuffers.Find(Element.Material);
818   Записывает в Element.IndexBuffer значение IndexBufferRef ? IndexBufferRef->Get() : nullptr
821 Если (GetModel())
823   Операция — ++GetModel()->VertexBuffer.RefCount
826 Вызывает Super::CreateRenderState_Concurrent(Context)
```

<a id="sym-1339315"></a>

## UModelComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/ModelRender.cpp, строка 829 · function

```
void UModelComponent::DestroyRenderState_Concurrent()
```

AST · строки 829–837

```
831 Если (GetModel())
833   Операция — --GetModel()->VertexBuffer.RefCount
836 Вызывает Super::DestroyRenderState_Concurrent()
```

<a id="sym-1339316"></a>

## UModelComponent::CreateSceneProxy

Source/Runtime/Engine/Private/ModelRender.cpp, строка 839 · function

```
FPrimitiveSceneProxy * UModelComponent::CreateSceneProxy()
```

AST · строки 839–843

```
841 Объявляет — FPrimitiveSceneProxy* Proxy = ::new FModelSceneProxy(this);
842 Возвращает Proxy
```

<a id="sym-1339317"></a>

## UModelComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/Engine/Private/ModelRender.cpp, строка 845 · function

```
bool UModelComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 845–848

```
847 Возвращает true
```

<a id="sym-1339318"></a>

## UModelComponent::CalcBounds

Source/Runtime/Engine/Private/ModelRender.cpp, строка 850 · function

```
FBoxSphereBounds UModelComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 850–869

```
852 Если (Model)
854   Объявляет — FBox BoundingBox(ForceInit);
855   Цикл — for(int32 NodeIndex = 0;NodeIndex < Nodes.Num();NodeIndex++)
857     Объявляет — FBspNode& Node = Model->Nodes[Nodes[NodeIndex]];
858     Цикл — for(int32 VertexIndex = 0;VertexIndex < Node.NumVertices;VertexIndex++)
860       Обновляет BoundingBox операцией += с (FVector)Model->Points[Model->Verts[Node.iVertPool + VertexIndex].pVertex]
863   Возвращает FBoxSphereBounds(BoundingBox.TransformBy(LocalToWorld))
865 Иначе
867   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
```

<a id="sym-1339319"></a>

## operator <<

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 17 · function

```
FArchive & operator <<(FArchive & Ar,FMorphTargetLODModel & M)
```

Границы Ctags · строки 17–91

```
19 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
20 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
21 Вызывает Ar.UsingCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID)
23 Если (!Ar.IsObjectReferenceCollector())
25   Если (Ar.IsLoading() && Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::AddedMorphTargetSectionIndices)
27     Операция — Ar << M.Vertices << M.NumBaseMeshVerts
28     Записывает в M.bGeneratedByEngine значение false
30   Иначе
30     Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SaveGeneratedMorphTargetByEngine)
32       Операция — Ar << M.Vertices << M.NumBaseMeshVerts << M.SectionIndices
33       Записывает в M.bGeneratedByEngine значение false
35     Иначе
37       Объявляет — bool bVerticesAreStrippedForCookedBuilds = false;
39       Если (Ar.IsPersistent() && (Ar.CustomVer(FUE5SpecialProjectStreamObjectVersion::GUID) >= FUE5SpecialProjectStreamObjectVersion::StripMorphTargetSourceDataForCookedBuilds))
42         Записывает в bVerticesAreStrippedForCookedBuilds значение Ar.IsCooking()
43         Операция — Ar << bVerticesAreStrippedForCookedBuilds
46       Если (bVerticesAreStrippedForCookedBuilds)
48         Записывает в M.NumVertices значение M.Vertices.Num()
49         Операция — Ar << M.NumVertices
51       Иначе
53         Операция — Ar << M.Vertices
55         Если (Ar.IsLoading())
57           Записывает в M.NumVertices значение M.Vertices.Num()
61       Операция — Ar << M.NumBaseMeshVerts << M.SectionIndices << M.bGeneratedByEngine
64   Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MorphTargetCustomImport)
66     Вызывает M.SourceFilename.Empty()
68   Иначе
71     Если (Ar.IsCooking() && Ar.IsSaving())
73       Объявляет — FString EmptySourceFilename;
74       Операция — Ar << EmptySourceFilename
76     Иначе
78       Операция — Ar << M.SourceFilename
83   Если (Ar.IsLoading() && M.SourceFilename.StartsWith(FMorphTargetImportedSourceFileInfo::GeneratedByEnginePrefix))
85     Записывает в M.bGeneratedByEngine значение true
86     Вызывает M.SourceFilename.Empty()
90 Возвращает Ar
```

<a id="sym-1339320"></a>

## UMorphTarget::UMorphTarget

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 97 · function

```
UMorphTarget::UMorphTarget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 97–100

```
98 Инициализирует — : Super(ObjectInitializer)
99 Пустое тело функции.
```

<a id="sym-1339321"></a>

## UMorphTarget::Serialize

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 103 · function

```
void UMorphTarget::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 103–219

```
105 Вызывает LLM_SCOPE(ELLMTag::Animation)
107 Вызывает Super::Serialize( Ar )
108 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
109 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
111 Объявляет — FStripDataFlags StripFlags( Ar );
112 Если ( StripFlags.IsAudioVisualDataStripped() )
114   Завершает вызов без значения
117 Объявляет — bool bCooked = Ar.IsCooking() && Ar.IsPersistent();
118 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MorphTargetCookedCPUDataCompressed)
120   Записывает в bCooked значение false
122 Иначе
124   Операция — Ar << bCooked
128 Операция — Ar << MorphLODModels
130 Если (bCooked)
134   Объявляет — bool bStoreCompressedVertices = Ar.CookingTarget() ? Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::MobileRendering) : false;
136   Операция — Ar << bStoreCompressedVertices
138   Если (bStoreCompressedVertices)
140     Ветка препроцессора — #if WITH_EDITOR
141       Если (Ar.IsCooking() && Ar.IsPersistent())
143         Объявляет — int32 NumLODs = MorphLODModels.Num();
145         Объявляет — static const FSkeletalMeshLODInfo DefaultLODInfo{};
147         Объявляет — float TangentPrecision = UE::MorphTargetVertexCodec::ComputeTangentPrecision();
151         Объявляет — USkeletalMesh* SkeletalMesh = BaseSkelMesh;
152         Если (!SkeletalMesh)
154           Записывает в SkeletalMesh значение Cast<USkeletalMesh>(GetOuter())
157         Операция — Ar << NumLODs
159         Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; LODIndex++)
161           Объявляет — const FMorphTargetLODModel& LODModel = MorphLODModels[LODIndex];
163           Объявляет — TArray<UE::MorphTargetVertexCodec::FDeltaBatchHeader> PackedDeltaHeaders;
164           Объявляет — TArray<uint32> PackedDeltaData;
165           Объявляет — const FSkeletalMeshLODInfo* LODInfo = nullptr;
166           Если (SkeletalMesh)
168             Записывает в LODInfo значение SkeletalMesh->GetLODInfo(LODIndex)
170           Объявляет — float PositionPrecision = UE::MorphTargetVertexCodec::ComputePositionPrecision( LODInfo ? LODInfo->MorphTargetPositionErrorTolerance : DefaultLODInfo.MorphTargetPositionErrorTolerance);
173           Вызывает UE::MorphTargetVertexCodec::Encode(LODModel.Vertices, nullptr, PositionPrecision, TangentPrecision, PackedDeltaHeaders, PackedDeltaData)
176           Операция — Ar << PackedDeltaHeaders
177           Операция — Ar << PackedDeltaData
178           Операция — Ar << PositionPrecision
179           Операция — Ar << TangentPrecision
182       Фрагмент с неоднозначным синтаксисом — else
185     Объявляет — int32 NumLODs = 0;
186     Операция — Ar << NumLODs
188     Ветка препроцессора — #if !WITH_EDITOR
189       Вызывает CompressedLODModels.Reset(NumLODs)
192     Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; LODIndex++)
194       Объявляет — TArray<UE::MorphTargetVertexCodec::FDeltaBatchHeader> PackedDeltaHeaders;
195       Объявляет — TArray<uint32> PackedDeltaData;
196       Объявляет — float PositionPrecision = 0.0f;
197       Объявляет — float TangentPrecision = 0.0f;
199       Операция — Ar << PackedDeltaHeaders
200       Операция — Ar << PackedDeltaData
201       Операция — Ar << PositionPrecision
202       Операция — Ar << TangentPrecision
204       Ветка препроцессора — #if WITH_EDITOR
205         Объявляет — FMorphTargetLODModel& MorphModel = MorphLODModels[LODIndex];
207         Вызывает UE::MorphTargetVertexCodec::Decode(PackedDeltaHeaders, PackedDeltaData, PositionPrecision, TangentPrecision, MorphModel.Vertices)
208         Ветка препроцессора — #else
209           Объявляет — FMorphTargetCompressedLODModel& CompressedModel = CompressedLODModels.AddDefaulted_GetRef();
210           Записывает в CompressedModel.PackedDeltaHeaders значение MoveTemp(PackedDeltaHeaders)
211           Записывает в CompressedModel.PackedDeltaData значение MoveTemp(PackedDeltaData)
212           Записывает в CompressedModel.PositionPrecision значение PositionPrecision
213           Записывает в CompressedModel.TangentPrecision значение TangentPrecision
```

<a id="sym-1339322"></a>

## UMorphTarget::DeclareCustomVersions

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 222 · function

```
void UMorphTarget::DeclareCustomVersions(FArchive & Ar,const UClass * SpecificSubclass)
```

AST · строки 222–227

```
224 Вызывает Super::DeclareCustomVersions(Ar, SpecificSubclass)
225 Объявляет — FMorphTargetLODModel MorphLODModel;
226 Операция — Ar << MorphLODModel
```

<a id="sym-1339323"></a>

## __anon8eeac3c50111::SerializeMorphLODModels

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 232 · function

```
void __anon8eeac3c50111::SerializeMorphLODModels(FMemoryArchive & Ar,TArray<FMorphTargetLODModel> & MorphLODModels)
```

AST · строки 232–251

```
234 Объявляет — int32 MorphLODModelNumber = 0;
235 Если (Ar.IsLoading())
237   Операция — Ar << MorphLODModelNumber
238   Вызывает MorphLODModels.Empty(MorphLODModelNumber)
239   Вызывает MorphLODModels.AddDefaulted(MorphLODModelNumber)
241 Иначе
243   Записывает в MorphLODModelNumber значение MorphLODModels.Num()
244   Операция — Ar << MorphLODModelNumber
247 Цикл — for (int32 MorphIndex = 0; MorphIndex < MorphLODModelNumber; ++MorphIndex)
249   Операция — Ar << MorphLODModels[MorphIndex]
```

<a id="sym-1339324"></a>

## UMorphTarget::SerializeMemoryArchive

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 254 · function

```
void UMorphTarget::SerializeMemoryArchive(FMemoryArchive & Ar)
```

AST · строки 254–259

```
256 Объявляет — FName MorphTargetName = GetFName();
257 Операция — Ar << MorphTargetName
258 Вызывает SerializeMorphLODModels(Ar, MorphLODModels)
```

<a id="sym-1339325"></a>

## FFinishBuildMorphTargetData::LoadFromMemoryArchive

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 262 · function

```
void FFinishBuildMorphTargetData::LoadFromMemoryArchive(FMemoryArchive & Ar)
```

AST · строки 262–283

```
264 Вызывает check(Ar.IsLoading())
266 Если (!ensureMsgf(!bApplyMorphTargetsData, TEXT("Error in FFinishBuildMorphTargetData::LoadFromMemoryArchive. The compilation context morph targets data was already set.")))
268   Вызывает MorphLODModelsPerTargetName.Empty()
269   Записывает в bApplyMorphTargetsData значение false
271 Записывает в bApplyMorphTargetsData значение true
273 Объявляет — int32 MorphTargetNumber = 0;
274 Операция — Ar << MorphTargetNumber
275 Вызывает MorphLODModelsPerTargetName.Reserve(MorphTargetNumber)
276 Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < MorphTargetNumber; ++MorphTargetIndex)
278   Объявляет — FName MorphTargetName = NAME_None;
279   Операция — Ar << MorphTargetName
280   Объявляет — TArray<FMorphTargetLODModel>&MorphLODModels = MorphLODModelsPerTargetName.FindOrAdd(MorphTargetName);
281   Вызывает SerializeMorphLODModels(Ar, MorphLODModels)
```

<a id="sym-1339326"></a>

## UMorphTarget::PostLoad

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 286 · function

```
void UMorphTarget::PostLoad()
```

AST · строки 286–327

```
288 Вызывает Super::PostLoad()
290 Ветка препроцессора — #if WITH_EDITOR
291   Если (GetLinkerCustomVersion(FEditorObjectVersion::GUID) < FEditorObjectVersion::AddedMorphTargetSectionIndices && BaseSkelMesh)
294     Объявляет — const int32 MaxLOD = FMath::Min(BaseSkelMesh->GetImportedModel()->LODModels.Num(), MorphLODModels.Num());
295     Цикл — for (int32 LODIndex = 0; LODIndex < MaxLOD; ++LODIndex)
297       Объявляет — FMorphTargetLODModel& MorphLODModel = MorphLODModels[LODIndex];
298       Вызывает MorphLODModel.SectionIndices.Empty()
299       Объявляет — const FSkeletalMeshLODModel& LODModel = BaseSkelMesh->GetImportedModel()->LODModels[LODIndex];
300       Объявляет — TArray<int32> BaseIndexes;
301       Объявляет — TArray<int32> LastIndexes;
302       Цикл — for (int32 SectionIdx = 0; SectionIdx < LODModel.Sections.Num(); ++SectionIdx)
304         Объявляет — const int32 BaseVertexBufferIndex = LODModel.Sections[SectionIdx].GetVertexBufferIndex();
305         Вызывает BaseIndexes.Add(BaseVertexBufferIndex)
306         Вызывает LastIndexes.Add(BaseVertexBufferIndex + LODModel.Sections[SectionIdx].GetNumVertices())
309       Цикл — for (int32 VertIndex = 0; VertIndex < MorphLODModel.Vertices.Num() && MorphLODModel.SectionIndices.Num() < BaseIndexes.Num(); ++VertIndex)
311         Объявляет — int32 SourceVertexIdx = MorphLODModel.Vertices[VertIndex].SourceIdx;
312         Цикл — for (int32 SectionIdx = 0; SectionIdx < BaseIndexes.Num(); ++SectionIdx)
314           Если (!MorphLODModel.SectionIndices.Contains(SectionIdx))
316             Если (BaseIndexes[SectionIdx] <= SourceVertexIdx && SourceVertexIdx < LastIndexes[SectionIdx])
318               Вызывает MorphLODModel.SectionIndices.AddUnique(SectionIdx)
319               Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1339327"></a>

## UMorphTarget::GetMorphTargetDelta

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 330 · function

```
const FMorphTargetDelta * UMorphTarget::GetMorphTargetDelta(int32 LODIndex,int32 & OutNumDeltas) const
```

AST · строки 330–342

```
332 Если (GetMorphLODModels().IsValidIndex(LODIndex))
335   Объявляет — const FMorphTargetLODModel& MorphModel = GetMorphLODModels()[LODIndex];
336   Записывает в OutNumDeltas значение MorphModel.Vertices.Num()
337   Возвращает MorphModel.Vertices.GetData()
340 Записывает в OutNumDeltas значение 0
341 Возвращает nullptr
```

<a id="sym-1339328"></a>

## UMorphTarget::GetMorphTargetDeltas

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 344 · function

```
TConstArrayView<FMorphTargetDelta> UMorphTarget::GetMorphTargetDeltas(int32 LODIndex) const
```

AST · строки 344–352

```
346 Если (GetMorphLODModels().IsValidIndex(LODIndex))
348   Возвращает GetMorphLODModels()[LODIndex].Vertices
351 Возвращает {}
```

<a id="sym-1339329"></a>

## UMorphTarget::GetDeltaIteratorForLOD

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 356 · function

```
FMorphTargetDeltaIterator UMorphTarget::GetDeltaIteratorForLOD(int32 LODIndex) const
```

AST · строки 356–370

```
358 Если (GetMorphLODModels().IsValidIndex(LODIndex))
360   Ветка препроцессора — #if !WITH_EDITOR
361     Если (CompressedLODModels.IsValidIndex(LODIndex))
363       Возвращает FMorphTargetDeltaIterator(CompressedLODModels[LODIndex])
366   Возвращает FMorphTargetDeltaIterator(GetMorphLODModels()[LODIndex].Vertices)
369 Возвращает {}
```

<a id="sym-1339330"></a>

## UMorphTarget::GetNumDeltasForLOD

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 372 · function

```
int32 UMorphTarget::GetNumDeltasForLOD(int32 LODIndex) const
```

AST · строки 372–384

```
374 Если (GetMorphLODModels().IsValidIndex(LODIndex))
376   Ветка препроцессора — #if WITH_EDITOR
377     Возвращает GetMorphLODModels()[LODIndex].Vertices.Num()
378     Ветка препроцессора — #else
379       Возвращает GetMorphLODModels()[LODIndex].NumVertices
383 Возвращает 0
```

<a id="sym-1339331"></a>

## UMorphTarget::HasDataForLOD

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 386 · function

```
bool UMorphTarget::HasDataForLOD(int32 LODIndex) const
```

AST · строки 386–389

```
388 Возвращает GetNumDeltasForLOD(LODIndex) != 0
```

<a id="sym-1339332"></a>

## UMorphTarget::HasValidData

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 391 · function

```
bool UMorphTarget::HasValidData() const
```

AST с фрагментами · строки 391–409

```
393 Перебор — for (const FMorphTargetLODModel& Model : MorphLODModels)
395   Если (Model.Vertices.Num() > 0)
397     Возвращает true
399   Ветка препроцессора — #if !WITH_EDITOR
401     Объявляет — else if (Model.NumVertices > 0)
403     Возвращает true
408 Возвращает false
```

<a id="sym-1339333"></a>

## UMorphTarget::HasDataForSection

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 411 · function

```
bool UMorphTarget::HasDataForSection(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 411–414

```
413 Возвращает HasDataForLOD(LODIndex) && MorphLODModels[LODIndex].SectionIndices.Contains(SectionIndex)
```

<a id="sym-1339334"></a>

## UMorphTarget::EmptyMorphLODModels

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 416 · function

```
void UMorphTarget::EmptyMorphLODModels()
```

Передаёт управление MorphLODModels.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает MorphLODModels.Empty()
```

<a id="sym-1339335"></a>

## UMorphTarget::IsCustomImported

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 421 · function

```
bool UMorphTarget::IsCustomImported(int32 LODIndex) const
```

AST · строки 421–430

```
423 Если (LODIndex < MorphLODModels.Num())
426   Объявляет — const FMorphTargetLODModel& MorphModel = GetMorphLODModels()[LODIndex];
427   Возвращает !MorphModel.SourceFilename.IsEmpty()
429 Возвращает false
```

<a id="sym-1339336"></a>

## UMorphTarget::GetCustomImportedSourceFilename

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 432 · function

```
const FString & UMorphTarget::GetCustomImportedSourceFilename(int32 LODIndex) const
```

Границы Ctags · строки 432–442

```
434 Если (LODIndex < MorphLODModels.Num())
437   Объявляет — const FMorphTargetLODModel& MorphModel = GetMorphLODModels()[LODIndex];
438   Возвращает MorphModel.SourceFilename
440 Объявляет — static const FString EmptyString;
441 Возвращает EmptyString
```

<a id="sym-1339337"></a>

## UMorphTarget::SetCustomImportedSourceFilename

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 444 · function

```
void UMorphTarget::SetCustomImportedSourceFilename(int32 LODIndex,const FString & InSourceFilename)
```

AST · строки 444–453

```
446 Если (LODIndex < MorphLODModels.Num())
449   Объявляет — FMorphTargetLODModel& MorphModel = GetMorphLODModels()[LODIndex];
450   Записывает в MorphModel.SourceFilename значение InSourceFilename
451   Записывает в MorphModel.bGeneratedByEngine значение false
```

<a id="sym-1339338"></a>

## UMorphTarget::IsGeneratedByEngine

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 455 · function

```
bool UMorphTarget::IsGeneratedByEngine(int32 LODIndex) const
```

AST · строки 455–467

```
457 Если (LODIndex < MorphLODModels.Num())
460   Объявляет — const FMorphTargetLODModel& MorphModel = GetMorphLODModels()[LODIndex];
461   Если (MorphModel.SourceFilename.IsEmpty())
463     Возвращает MorphModel.bGeneratedByEngine
466 Возвращает false
```

<a id="sym-1339339"></a>

## UMorphTarget::SetGeneratedByEngine

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 469 · function

```
void UMorphTarget::SetGeneratedByEngine(int32 LODIndex,bool bInGeneratedByEngine)
```

AST · строки 469–478

```
471 Если (LODIndex < MorphLODModels.Num())
474   Объявляет — FMorphTargetLODModel& MorphModel = GetMorphLODModels()[LODIndex];
475   Вызывает MorphModel.SourceFilename.Empty()
476   Записывает в MorphModel.bGeneratedByEngine значение bInGeneratedByEngine
```

<a id="sym-1339340"></a>

## UMorphTarget::PopulateDeltas

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 482 · function

```
void UMorphTarget::PopulateDeltas(const TArray<FMorphTargetDelta> & Deltas,const int32 LODIndex,const TArray<FSkelMeshSection> & Sections,const bool bCompareNormal,const bool bGeneratedByReductionSetting,const float InPositionThreshold)
```

AST · строки 482–550

```
492 Если (LODIndex >= MorphLODModels.Num())
494   Вызывает MorphLODModels.AddDefaulted(LODIndex - MorphLODModels.Num() + 1)
498 Объявляет — FMorphTargetLODModel& MorphModel = MorphLODModels[LODIndex];
503 Записывает в MorphModel.NumBaseMeshVerts значение Deltas.Num()
506 Вызывает MorphModel.Vertices.Empty(Deltas.Num())
510 Записывает в MorphModel.bGeneratedByEngine значение bGeneratedByReductionSetting
513 Объявляет — const float PositionThresholdSquared = FMath::Square(InPositionThreshold);
514 Перебор — for (const FMorphTargetDelta& Delta : Deltas)
516   Если (Delta.PositionDelta.SizeSquared() > PositionThresholdSquared || ( bCompareNormal && Delta.TangentZDelta.SizeSquared() > 0.01f))
519     Вызывает MorphModel.Vertices.Add(Delta)
520     Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); ++SectionIdx)
522       Если (MorphModel.SectionIndices.Contains(SectionIdx))
524         Переходит к следующей итерации — continue;
526       Объявляет — const uint32 BaseVertexBufferIndex = static_cast<uint32>(Sections[SectionIdx].GetVertexBufferIndex());
527       Объявляет — const uint32 LastVertexBufferIndex = BaseVertexBufferIndex + Sections[SectionIdx].GetNumVertices();
528       Если (BaseVertexBufferIndex <= Delta.SourceIdx && Delta.SourceIdx < LastVertexBufferIndex)
530         Вызывает MorphModel.SectionIndices.AddUnique(SectionIdx)
531         Выходит из ближайшего цикла или switch — break;
540 Вызывает MorphModel.Vertices.Sort( [](const FMorphTargetDelta& A, const FMorphTargetDelta& B) { return A.SourceIdx < B.SourceIdx; } )
548 Вызывает MorphModel.Vertices.Shrink()
549 Записывает в MorphModel.NumVertices значение MorphModel.Vertices.Num()
```

<a id="sym-1339341"></a>

## UMorphTarget::PopulateDeltas::__anon8eeac3c50202

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 542 · function

```
UMorphTarget::PopulateDeltas::__anon8eeac3c50202(const FMorphTargetDelta& A, const FMorphTargetDelta& B)
```

Лямбда AST · строки 542–544

```
541 Захват лямбды — []
543 Возвращает A.SourceIdx < B.SourceIdx
```

<a id="sym-1339342"></a>

## UMorphTarget::RemoveEmptyMorphTargets

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 552 · function

```
void UMorphTarget::RemoveEmptyMorphTargets()
```

AST · строки 552–569

```
555 Цикл — for (int32 CurIndex = MorphLODModels.Num() - 1; CurIndex > 0; --CurIndex)
558   Если (MorphLODModels[CurIndex].Vertices.IsEmpty())
560     Вызывает MorphLODModels.RemoveAt(CurIndex)
562   Иначе
566     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1339343"></a>

## UMorphTarget::CreateFinishBuildMorphTargetData

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 571 · function

```
TUniquePtr<FFinishBuildMorphTargetData> UMorphTarget::CreateFinishBuildMorphTargetData() const
```

AST · строки 571–574

```
573 Возвращает MakeUnique<FFinishBuildMorphTargetData>()
```

<a id="sym-1339344"></a>

## FFinishBuildMorphTargetData::ApplyEditorData

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 576 · function

```
void FFinishBuildMorphTargetData::ApplyEditorData(USkeletalMesh * SkeletalMesh,bool bIsSerializeSaving) const
```

AST · строки 576–711

```
579 Если (!bApplyMorphTargetsData)
581   Завершает вызов без значения
584 Если (SkeletalMesh->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
589   Завершает вызов без значения
601 Если (!IsInGameThread() && !IsInAsyncLoadingThread() && !IsRunningCookCommandlet())
603   Вызывает UE_LOG(LogSkeletalMesh, Log, TEXT("Calling function FFinishBuildMorphTargetData::ApplyEditorData outside of the game thread is not safe and can deadlock or crash."))
607 Вызывает check(!IsGarbageCollectingAndLockingUObjectHashTables())
609 Объявляет — FSkeletalMeshModel * SkelMeshModel = SkeletalMesh->GetImportedModel();
610 Вызывает check(SkelMeshModel)
612 Объявляет — TMap<FName, UMorphTarget*> ExistingMorphTargets;
613 Перебор — for (UMorphTarget* MorphTarget : SkeletalMesh->GetMorphTargets())
615   Вызывает ExistingMorphTargets.Add(MorphTarget->GetFName(), MorphTarget)
618 Объявляет — TArray<UMorphTarget*> ToDeleteMorphTargets;
619 Вызывает ToDeleteMorphTargets.Append(SkeletalMesh->GetMorphTargets())
620 Вызывает SkeletalMesh->GetMorphTargets().Empty()
622 Перебор — for (const TPair<FName, TArray<FMorphTargetLODModel>>& TargetNameAndMorphLODModels : MorphLODModelsPerTargetName)
624   Объявляет — FName MorphTargetName = TargetNameAndMorphLODModels.Key;
625   Объявляет — const TArray<FMorphTargetLODModel>& MorphTargetLODModels = TargetNameAndMorphLODModels.Value;
626   Объявляет — int32 MorphLODModelNumber = MorphTargetLODModels.Num();
628   Объявляет — UMorphTarget * MorphTarget = ExistingMorphTargets.FindRef(MorphTargetName);
629   Если (!MorphTarget)
631     Если (!Algo::AnyOf(MorphTargetLODModels, [](const FMorphTargetLODModel& Model) { return !Model.Vertices.IsEmpty();}))
634       Переходит к следующей итерации — continue;
638     Записывает в MorphTarget значение FindObjectSafe<UMorphTarget>(SkeletalMesh, *MorphTargetName.ToString(), EFindObjectFlags::ExactClass)
639     Если (MorphTarget && MorphTarget->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
641       Записывает в MorphTarget значение nullptr
644     Если (!MorphTarget)
649       Если (!bIsSerializeSaving)
653         Объявляет — TArray<UObject*> SubObjects;
654         Вызывает GetObjectsWithOuter(SkeletalMesh, SubObjects, EGetObjectsFlags::IncludeNestedObjects)
655         Перебор — for (UObject* SubObject : SubObjects)
657           Если (SubObject->GetFName() == MorphTargetName)
659             Если (UMorphTarget* SubMorphTarget = Cast<UMorphTarget>(SubObject))
661               Записывает в MorphTarget значение SubMorphTarget
662               Вызывает MorphTarget->EmptyMorphLODModels()
663               Вызывает MorphTarget->ClearGarbage()
664               Выходит из ближайшего цикла или switch — break;
669         Если (!MorphTarget)
671           Записывает в MorphTarget значение NewObject<UMorphTarget>(SkeletalMesh, MorphTargetName)
673         Вызывает check(MorphTarget)
675       Иначе
677         Вызывает UE_ASSET_LOG(LogSkeletalMesh, Error, SkeletalMesh, TEXT("Cannot cache a skeletal mesh during a serialize if some morph targets need to be created. The solution is to Pre cache the skeletal mesh before the serialization so no morph target get created."))
678         Переходит к следующей итерации — continue;
682   Иначе
684     Вызывает ToDeleteMorphTargets.Remove(MorphTarget)
686   Вызывает MorphTarget->EmptyMorphLODModels()
687   Вызывает SkeletalMesh->GetMorphTargets().Add(MorphTarget)
689   Вызывает MorphTarget->GetMorphLODModels().AddDefaulted(MorphLODModelNumber)
690   Цикл — for (int32 MorphDataIndex = 0; MorphDataIndex < MorphLODModelNumber; ++MorphDataIndex)
692     Записывает в MorphTarget->GetMorphLODModels()[MorphDataIndex] значение MorphTargetLODModels[MorphDataIndex]
696 Вызывает SkeletalMesh->InitMorphTargets()
699 Перебор — for (UMorphTarget* MorphTarget : SkeletalMesh->GetMorphTargets())
701   Объявляет — constexpr EInternalObjectFlags AsyncFlags = EInternalObjectFlags::Async;
702   Вызывает MorphTarget->ClearInternalFlags(AsyncFlags)
705 Перебор — for (UMorphTarget* ToDeleteMorphTarget : ToDeleteMorphTargets)
707   Записывает в ToDeleteMorphTarget->BaseSkelMesh значение nullptr
708   Вызывает ToDeleteMorphTarget->EmptyMorphLODModels()
709   Вызывает ToDeleteMorphTarget->MarkAsGarbage()
```

<a id="sym-1339345"></a>

## FFinishBuildMorphTargetData::ApplyEditorData::__anon8eeac3c50302

Source/Runtime/Engine/Private/MorphTarget.cpp, строка 631 · function

```
FFinishBuildMorphTargetData::ApplyEditorData::__anon8eeac3c50302(const FMorphTargetLODModel& Model)
```

Лямбда AST · строки 631–631

```
631 Захват лямбды — []
631 Возвращает !Model.Vertices.IsEmpty()
```

<a id="sym-1339346"></a>

## Nanite::FScatterUpdates_CS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.cpp, строка 16 · prototype

```
Nanite::FScatterUpdates_CS::DECLARE_GLOBAL_SHADER(FScatterUpdates_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1339347"></a>

## Nanite::FScatterUpdates_CS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.cpp, строка 17 · prototype

```
Nanite::FScatterUpdates_CS::SHADER_USE_PARAMETER_STRUCT(FScatterUpdates_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1339348"></a>

## Nanite::FScatterUpdates_CS::SHADER_PARAMETER

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.cpp, строка 20 · function

```
FParameters, Nanite::FScatterUpdates_CS::SHADER_PARAMETER(uint32,NumUpdates)
```

Возвращает результат DoesPlatformSupportNanite с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–28

```
27 Возвращает DoesPlatformSupportNanite(Parameters.Platform)
```

<a id="sym-1339349"></a>

## Nanite::AddPass_ScatterUpdates

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.cpp, строка 32 · function

```
void Nanite::AddPass_ScatterUpdates(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef DstBufferUAV,const TConstArrayView<FUintVector2> PackedUpdates)
```

AST · строки 32–58

```
34 Объявляет — const uint32 NumUpdates = PackedUpdates.Num();
35 Если (NumUpdates == 0u)
37   Завершает вызов без значения
40 Объявляет — const uint32 NumUpdatesBufferElements = FMath::RoundUpToPowerOfTwo(NumUpdates);
42 Объявляет — FRDGBufferRef UpdatesBuffer = CreateStructuredBuffer( GraphBuilder, TEXT("Nanite.PackedScatterUpdatesBuffer"), PackedUpdates.GetTypeSize(), NumUpdatesBufferElements, PackedUpdates.GetData(), PackedUpdates.NumBytes());
45 Объявляет — FScatterUpdates_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FScatterUpdates_CS::FParameters>();
46 Записывает в PassParameters->NumUpdates значение NumUpdates
47 Записывает в PassParameters->PackedUpdates значение GraphBuilder.CreateSRV(UpdatesBuffer)
48 Записывает в PassParameters->DstBuffer значение DstBufferUAV
50 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FScatterUpdates_CS>();
51 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ScatterUpdates"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(NumUpdates, 64) )
```

<a id="sym-1339350"></a>

## Nanite::FOrderedScatterUpdater::FOrderedScatterUpdater

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.cpp, строка 60 · function

```
Nanite::FOrderedScatterUpdater::FOrderedScatterUpdater(uint32 NumExpectedElements)
```

AST · строки 60–67

```
62 Объявляет — const uint32 NumHashBits = FMath::FloorLog2(NumExpectedElements);
64 Записывает в HashShift значение 32 - NumHashBits
65 Вызывает HashTable.Clear(1 << NumHashBits, NumExpectedElements)
66 Вызывает Updates.Reserve(NumExpectedElements)
```

<a id="sym-1339351"></a>

## Nanite::FOrderedScatterUpdater::ResolveOverwrites

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.cpp, строка 69 · function

```
void Nanite::FOrderedScatterUpdater::ResolveOverwrites(bool bVerify)
```

AST · строки 69–113

```
71 Объявляет — const uint32 NumUpdates = Updates.Num();
73 Объявляет — uint32 WriteIndex = 0;
74 Цикл — for (uint32 ReadIndex = 0; ReadIndex < NumUpdates; ReadIndex++)
76   Объявляет — const FUpdate& Update = Updates[ReadIndex];
78   Объявляет — const uint32 Offset = Update.GetOffset();
81   Объявляет — const uint32 Hash = (Offset * 2654435761u) >> HashShift;
83   Объявляет — uint32 NewIndex = HashTable.First(Hash);
84   Цикл с условием — while (true)
86     Если (!HashTable.IsValid(NewIndex))
88       Записывает в NewIndex значение WriteIndex++
89       Вызывает HashTable.Add(Hash, NewIndex)
90       Выходит из ближайшего цикла или switch — break;
93     Если (Offset == Updates[NewIndex].GetOffset())
95       Если (bVerify)
97         Объявляет — const FUpdate& OldUpdate = Updates[NewIndex];
98         Объявляет — const uint32 OldWriteMask = OldUpdate.WriteMask();
99         Объявляет — const uint32 NewWriteMask = Update.WriteMask();
101         Вызывает check((OldWriteMask & ~NewWriteMask) == 0)
103       Выходит из ближайшего цикла или switch — break;
106     Записывает в NewIndex значение HashTable.Next(NewIndex)
109   Записывает в Updates[NewIndex] значение Update
112 Вызывает Updates.SetNum(WriteIndex, EAllowShrinking::No)
```

<a id="sym-1339352"></a>

## Nanite::FOrderedScatterUpdater::Flush

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.cpp, строка 115 · function

```
void Nanite::FOrderedScatterUpdater::Flush(FRDGBuilder & GraphBuilder,FRDGBufferUAV * UAV)
```

AST · строки 115–125

```
117 Если (Updates.Num() > 0)
119   Операция — static_assert(sizeof(FUpdate) == sizeof(FUintVector2), "FScatterUpdater::FUpdate must be the same size as FUintVector2");
120   Вызывает AddPass_ScatterUpdates(GraphBuilder, UAV, TConstArrayView<FUintVector2>((FUintVector2*)Updates.GetData(), Updates.Num()))
122   Вызывает HashTable.Clear()
123   Вызывает Updates.Reset()
```

<a id="sym-1339353"></a>

## Nanite::FOrderedScatterUpdater::FOrderedScatterUpdater

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 25 · prototype

```
Nanite::FOrderedScatterUpdater::FOrderedScatterUpdater(uint32 NumExpectedElements)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339350)

<a id="sym-1339354"></a>

## Nanite::FOrderedScatterUpdater::Add

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 27 · function

```
void Nanite::FOrderedScatterUpdater::Add(EScatterOp Op,uint32 Offset,uint32 Value)
```

AST · строки 27–32

```
29 Вызывает check(IsAligned(Offset, 4))
31 Вызывает Updates.Add(FUpdate(Op, Offset, Value))
```

<a id="sym-1339355"></a>

## Nanite::FOrderedScatterUpdater::ResolveOverwrites

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 37 · prototype

```
void Nanite::FOrderedScatterUpdater::ResolveOverwrites(bool bVerify)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339351)

Комментарий исходника

```
Call this if there can be multiple updates to the same address.
When executed on the GPU, these updates can otherwise be unordered.
For a given address ResolveOverwrites removes all updates except the last one.
```

<a id="sym-1339356"></a>

## Nanite::FOrderedScatterUpdater::Flush

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 39 · prototype

```
void Nanite::FOrderedScatterUpdater::Flush(FRDGBuilder & GraphBuilder,FRDGBufferUAV * UAV)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339352)

<a id="sym-1339357"></a>

## Nanite::FOrderedScatterUpdater::Num

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 41 · function

```
uint32 Nanite::FOrderedScatterUpdater::Num() const
```

Возвращает результат Updates.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Updates.Num()
```

<a id="sym-1339358"></a>

## Nanite::FOrderedScatterUpdater::FUpdate::FUpdate

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 50 · function

```
Nanite::FOrderedScatterUpdater::FUpdate::FUpdate()
```

AST · строки 50–53

```
50 Инициализирует — : Op_Offset(0xFFFFFFFCu), Value(0u)
52 Пустое тело функции.
```

<a id="sym-1339359"></a>

## Nanite::FOrderedScatterUpdater::FUpdate::FUpdate

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 55 · function

```
Nanite::FOrderedScatterUpdater::FUpdate::FUpdate(EScatterOp InOp,uint32 InOffset,uint32 InValue)
```

AST · строки 55–59

```
55 Инициализирует — : Op_Offset(InOffset | (uint32)InOp), Value(InValue)
58 Пустое тело функции.
```

<a id="sym-1339360"></a>

## Nanite::FOrderedScatterUpdater::FUpdate::GetOp

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 61 · function

```
EScatterOp Nanite::FOrderedScatterUpdater::FUpdate::GetOp() const
```

Возвращает результат EScatterOp с аргументами Op_Offset & 3u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает EScatterOp(Op_Offset & 3u)
```

<a id="sym-1339361"></a>

## Nanite::FOrderedScatterUpdater::FUpdate::GetOffset

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 62 · function

```
uint32 Nanite::FOrderedScatterUpdater::FUpdate::GetOffset() const
```

AST · строки 62–62

```
62 Возвращает Op_Offset & ~3u
```

<a id="sym-1339362"></a>

## Nanite::FOrderedScatterUpdater::FUpdate::GetValue

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 63 · function

```
uint32 Nanite::FOrderedScatterUpdater::FUpdate::GetValue() const
```

AST · строки 63–63

```
63 Возвращает Value
```

<a id="sym-1339363"></a>

## Nanite::FOrderedScatterUpdater::FUpdate::WriteMask

Source/Runtime/Engine/Private/Nanite/NaniteOrderedScatterUpdater.h, строка 65 · function

```
uint32 Nanite::FOrderedScatterUpdater::FUpdate::WriteMask() const
```

AST · строки 65–76

```
67 Выбор ветви — switch (GetOp())
69   Ветка EScatterOp::Or
69     Возвращает Value
70   Ветка EScatterOp::And
70     Возвращает ~Value
71   Ветка EScatterOp::Write
71     Возвращает 0xFFFFFFFFu
72   Ветка default
73     Вызывает check(false)
74     Возвращает 0xFFFFFFFFu
```

<a id="sym-1339364"></a>

## Nanite::FClearStreamingRequestCount_CS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 36 · prototype

```
Nanite::FClearStreamingRequestCount_CS::DECLARE_GLOBAL_SHADER(FClearStreamingRequestCount_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1339365"></a>

## Nanite::FClearStreamingRequestCount_CS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 37 · prototype

```
Nanite::FClearStreamingRequestCount_CS::SHADER_USE_PARAMETER_STRUCT(FClearStreamingRequestCount_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1339366"></a>

## Nanite::FClearStreamingRequestCount_CS::SHADER_PARAMETER_RDG_BUFFER_UAV

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 40 · function

```
FParameters, Nanite::FClearStreamingRequestCount_CS::SHADER_PARAMETER_RDG_BUFFER_UAV(RWStructuredBuffer<FStreamingRequest>,OutStreamingRequests)
```

Возвращает результат DoesPlatformSupportNanite с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–46

```
45 Возвращает DoesPlatformSupportNanite(Parameters.Platform)
```

<a id="sym-1339367"></a>

## Nanite::AddPass_ClearStreamingRequestCount

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 50 · function

```
void Nanite::AddPass_ClearStreamingRequestCount(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef BufferUAVRef)
```

AST · строки 50–68

```
55 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
57 Объявляет — FClearStreamingRequestCount_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FClearStreamingRequestCount_CS::FParameters>();
58 Записывает в PassParameters->OutStreamingRequests значение BufferUAVRef
60 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FClearStreamingRequestCount_CS>();
61 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ClearStreamingRequestCount"), ComputeShader, PassParameters, FIntVector(1, 1, 1) )
```

<a id="sym-1339368"></a>

## Nanite::FReadbackManager::FReadbackManager

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 70 · function

```
Nanite::FReadbackManager::FReadbackManager(uint32 InNumBuffers)
```

AST · строки 70–74

```
70 Инициализирует — : NumBuffers(InNumBuffers)
73 Вызывает ReadbackBuffers.SetNum(NumBuffers)
```

<a id="sym-1339369"></a>

## Nanite::FReadbackManager::PrepareRequestsBuffer

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 76 · function

```
uint32 Nanite::FReadbackManager::PrepareRequestsBuffer(FRDGBuilder & GraphBuilder)
```

AST · строки 76–92

```
78 Объявляет — const uint32 BufferSize = RoundUpToSignificantBits(BufferSizeManager.GetSize(), 2);
80 Если (!RequestsBuffer.IsValid() || RequestsBuffer->Desc.NumElements != BufferSize)
83   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredDesc(sizeof(FGPUStreamingRequest), BufferSize);
84   Записывает в Desc.Usage значение EBufferUsageFlags(Desc.Usage | BUF_SourceCopy)
85   Объявляет — FRDGBufferRef RequestsBufferRef = GraphBuilder.CreateBuffer(Desc, TEXT("Nanite.StreamingRequests"));
87   Вызывает AddPass_ClearStreamingRequestCount(GraphBuilder, GraphBuilder.CreateUAV(RequestsBufferRef))
89   Записывает в RequestsBuffer значение GraphBuilder.ConvertToExternalBuffer(RequestsBufferRef)
91 Возвращает BufferSize
```

<a id="sym-1339370"></a>

## Nanite::FReadbackManager::LockLatest

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 94 · function

```
FGPUStreamingRequest * Nanite::FReadbackManager::LockLatest(uint32 & OutNumStreamingRequestsClamped,uint32 & OutNumStreamingRequests)
```

AST · строки 94–130

```
96 Записывает в OutNumStreamingRequestsClamped значение 0u
97 Записывает в OutNumStreamingRequests значение 0u
98 Вызывает check(LatestBuffer == nullptr)
101 Цикл с условием — while (NumPendingBuffers > 0)
103   Если (ReadbackBuffers[NextReadBufferIndex].Buffer->IsReady())
105     Записывает в LatestBuffer значение &ReadbackBuffers[NextReadBufferIndex]
106     Записывает в NextReadBufferIndex значение (NextReadBufferIndex + 1u) % NumBuffers
107     Операция — NumPendingBuffers--
109   Иначе
111     Выходит из ближайшего цикла или switch — break;
115 Если (LatestBuffer)
117   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LockBuffer)
118   Объявляет — uint32* Ptr = (uint32*)LatestBuffer->Buffer->Lock(LatestBuffer->NumElements * sizeof(FGPUStreamingRequest));
119   Вызывает check(LatestBuffer->NumElements > 0u)
121   Объявляет — const uint32 NumRequests = Ptr[0];
122   Вызывает BufferSizeManager.Update(NumRequests)
124   Записывает в OutNumStreamingRequests значение NumRequests
126   Записывает в OutNumStreamingRequestsClamped значение FMath::Min(NumRequests, LatestBuffer->NumElements - 1u)
127   Возвращает (FGPUStreamingRequest*)Ptr + 1
129 Возвращает nullptr
```

<a id="sym-1339371"></a>

## Nanite::FReadbackManager::Unlock

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 132 · function

```
void Nanite::FReadbackManager::Unlock()
```

AST · строки 132–138

```
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnlockBuffer)
135 Вызывает check(LatestBuffer)
136 Вызывает LatestBuffer->Buffer->Unlock()
137 Записывает в LatestBuffer значение nullptr
```

<a id="sym-1339372"></a>

## Nanite::FReadbackManager::QueueReadback

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 140 · function

```
void Nanite::FReadbackManager::QueueReadback(FRDGBuilder & GraphBuilder)
```

AST · строки 140–181

```
142 Если (NumPendingBuffers == NumBuffers)
145   Завершает вызов без значения
148 Если (!RequestsBuffer)
150   Завершает вызов без значения
153 Объявляет — const uint32 WriteBufferIndex = (NextReadBufferIndex + NumPendingBuffers) % NumBuffers;
154 Объявляет — FReadbackBuffer& ReadbackBuffer = ReadbackBuffers[WriteBufferIndex];
156 Если (ReadbackBuffer.Buffer.IsValid())
159   Вызывает check(ReadbackBuffer.Buffer->IsReady())
160   Вызывает ReadbackBuffer.Buffer->ResetReady()
162 Иначе
164   Записывает в ReadbackBuffer.Buffer значение MakeUnique<FRHIGPUBufferReadback>(TEXT("Nanite.StreamingRequestReadback"))
167 Записывает в ReadbackBuffer.NumElements значение RequestsBuffer->Desc.NumElements
169 Объявляет — FRDGBufferRef RDGRequestsBuffer = GraphBuilder.RegisterExternalBuffer(RequestsBuffer);
171 Вызывает AddReadbackBufferPass(GraphBuilder, RDG_EVENT_NAME("Readback"), RDGRequestsBuffer, [&GPUReadback = ReadbackBuffer.Buffer, RDGRequestsBuffer](FRDGAsyncTask, FRHICommandList& RHICmdList) { GPUReadback->EnqueueCopy(RHICmdList, RDGRequestsBuffer->GetRHI(), 0u); })
177 Вызывает AddPass_ClearStreamingRequestCount(GraphBuilder, GraphBuilder.CreateUAV(RDGRequestsBuffer))
179 Операция — NumPendingBuffers++
180 Операция — BufferVersion++
```

<a id="sym-1339373"></a>

## Nanite::FReadbackManager::QueueReadback::__anon4054d3ed0102

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 173 · function

```
Nanite::FReadbackManager::QueueReadback::__anon4054d3ed0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [&GPUReadback = ReadbackBuffer.Buffer, RDGRequestsBuffer]
174 Вызывает GPUReadback->EnqueueCopy(RHICmdList, RDGRequestsBuffer->GetRHI(), 0u)
```

<a id="sym-1339374"></a>

## Nanite::FReadbackManager::GetStreamingRequestsBuffer

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 183 · function

```
FRDGBuffer * Nanite::FReadbackManager::GetStreamingRequestsBuffer(FRDGBuilder & GraphBuilder) const
```

Возвращает результат GraphBuilder.RegisterExternalBuffer с аргументами RequestsBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает GraphBuilder.RegisterExternalBuffer(RequestsBuffer)
```

<a id="sym-1339375"></a>

## Nanite::FReadbackManager::GetBufferVersion

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 188 · function

```
uint32 Nanite::FReadbackManager::GetBufferVersion() const
```

AST · строки 188–191

```
190 Возвращает BufferVersion
```

<a id="sym-1339376"></a>

## Nanite::FReadbackManager::FBufferSizeManager::FBufferSizeManager

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 193 · function

```
Nanite::FReadbackManager::FBufferSizeManager::FBufferSizeManager()
```

Границы Ctags · строки 193–196

```
195 Пустое тело функции.
```

<a id="sym-1339377"></a>

## Nanite::FReadbackManager::FBufferSizeManager::Update

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 198 · function

```
void Nanite::FReadbackManager::FBufferSizeManager::Update(uint32 NumRequests)
```

Границы Ctags · строки 198–223

```
200 Объявляет — const uint32 Target = uint32(NumRequests * 1.25f);
202 Объявляет — const bool bOverBudget = Target > CurrentSize;
203 Объявляет — const bool bUnderBudget = NumRequests < CurrentSize * 0.5f;
205 Записывает в OverBudgetCounter значение bOverBudget ? (OverBudgetCounter + 1u) : 0u
206 Записывает в UnderBudgetCounter значение bUnderBudget ? (UnderBudgetCounter + 1u) : 0u
208 Если (OverBudgetCounter >= 2u)
210   Записывает в CurrentSize значение FMath::Max(CurrentSize, Target)
212 Иначе
212   Если (UnderBudgetCounter >= 30u)
214     Обновляет CurrentSize операцией *= с 0.98f
217 Объявляет — const int32 LimitMinSize = 4u * 1024;
218 Объявляет — const int32 LimitMaxSize = 1024u * 1024;
219 Объявляет — const int32 MinSize = FMath::Clamp(GNaniteStreamingGPURequestsBufferMinSize, LimitMinSize, LimitMaxSize);
220 Объявляет — const int32 MaxSize = FMath::Clamp(GNaniteStreamingGPURequestsBufferMaxSize, MinSize, LimitMaxSize);
222 Записывает в CurrentSize значение FMath::Clamp(CurrentSize, (float)MinSize, (float)MaxSize)
```

<a id="sym-1339378"></a>

## Nanite::FReadbackManager::FBufferSizeManager::GetSize

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.cpp, строка 225 · function

```
uint32 Nanite::FReadbackManager::FBufferSizeManager::GetSize()
```

Возвращает результат uint32 с аргументами CurrentSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 225–228

```
227 Возвращает uint32(CurrentSize)
```

<a id="sym-1339379"></a>

## Nanite::FReadbackManager::FReadbackManager

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 18 · prototype

```
Nanite::FReadbackManager::FReadbackManager(uint32 InNumBuffers)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339368)

<a id="sym-1339380"></a>

## Nanite::FReadbackManager::PrepareRequestsBuffer

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 20 · prototype

```
uint32 Nanite::FReadbackManager::PrepareRequestsBuffer(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339369)

<a id="sym-1339381"></a>

## Nanite::FReadbackManager::LockLatest

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 22 · prototype

```
struct:FGPUStreamingRequest * Nanite::FReadbackManager::LockLatest(uint32 & OutNumStreamingRequestsClamped,uint32 & OutNumStreamingRequests)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339370)

<a id="sym-1339382"></a>

## Nanite::FReadbackManager::Unlock

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 23 · prototype

```
void Nanite::FReadbackManager::Unlock()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339371)

<a id="sym-1339383"></a>

## Nanite::FReadbackManager::QueueReadback

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 25 · prototype

```
void Nanite::FReadbackManager::QueueReadback(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339372)

<a id="sym-1339384"></a>

## Nanite::FReadbackManager::GetStreamingRequestsBuffer

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 27 · prototype

```
FRDGBuffer * Nanite::FReadbackManager::GetStreamingRequestsBuffer(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339374)

<a id="sym-1339385"></a>

## Nanite::FReadbackManager::GetBufferVersion

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 28 · prototype

```
uint32 Nanite::FReadbackManager::GetBufferVersion() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339375)

<a id="sym-1339386"></a>

## Nanite::FReadbackManager::FBufferSizeManager::FBufferSizeManager

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 40 · prototype

```
Nanite::FReadbackManager::FBufferSizeManager::FBufferSizeManager()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339376)

<a id="sym-1339387"></a>

## Nanite::FReadbackManager::FBufferSizeManager::Update

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 42 · prototype

```
void Nanite::FReadbackManager::FBufferSizeManager::Update(uint32 NumRequests)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339377)

<a id="sym-1339388"></a>

## Nanite::FReadbackManager::FBufferSizeManager::GetSize

Source/Runtime/Engine/Private/Nanite/NaniteReadbackManager.h, строка 43 · prototype

```
uint32 Nanite::FReadbackManager::FBufferSizeManager::GetSize()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339378)

<a id="sym-1339389"></a>

## Nanite::FTranscodePageToGPU_CS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 57 · prototype

```
Nanite::FTranscodePageToGPU_CS::DECLARE_GLOBAL_SHADER(FTranscodePageToGPU_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1339390"></a>

## Nanite::FTranscodePageToGPU_CS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 58 · prototype

```
Nanite::FTranscodePageToGPU_CS::SHADER_USE_PARAMETER_STRUCT(FTranscodePageToGPU_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1339391"></a>

## Nanite::FTranscodePageToGPU_CS::SHADER_PARAMETER

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 65 · function

```
FParameters, Nanite::FTranscodePageToGPU_CS::SHADER_PARAMETER(uint32,StartClusterIndex)
```

Границы Ctags · строки 65–85

```
77 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
79 Если (!UE::ShaderPermutationUtils::ShouldCompileWithWaveSize(Parameters, PermutationVector.Get<FGroupSizeDim>()))
81   Возвращает false
84 Возвращает DoesPlatformSupportNanite(Parameters.Platform)
```

<a id="sym-1339392"></a>

## Nanite::FTranscodePageToGPU_CS::ShouldPrecachePermutation

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 87 · function

```
EShaderPermutationPrecacheRequest Nanite::FTranscodePageToGPU_CS::ShouldPrecachePermutation(const FShaderPermutationParameters & Parameters)
```

AST · строки 87–97

```
89 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
91 Если (!UE::ShaderPermutationUtils::ShouldPrecacheWithWaveSize(Parameters, PermutationVector.Get<FGroupSizeDim>()))
93   Возвращает EShaderPermutationPrecacheRequest::NotUsed
96 Возвращает FGlobalShader::ShouldPrecachePermutation(Parameters)
```

<a id="sym-1339393"></a>

## Nanite::FTranscodePageToGPU_CS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 99 · function

```
void Nanite::FTranscodePageToGPU_CS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 99–107

```
101 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
102 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
104 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
105 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_HLSL2021)
106 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WarningsAsErrors)
```

<a id="sym-1339394"></a>

## Nanite::SelectTranscodeWaveSize

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 111 · function

```
int32 Nanite::SelectTranscodeWaveSize()
```

AST · строки 111–130

```
113 Объявляет — const int32 WaveSizeOverride = CVarNaniteStreamingTranscodeWaveSize.GetValueOnRenderThread();
115 Объявляет — int32 WaveSize = 0;
116 Если (WaveSizeOverride != 0 && WaveSizeOverride >= GRHIMinimumWaveSize && WaveSizeOverride <= GRHIMaximumWaveSize && FMath::IsPowerOfTwo(WaveSizeOverride))
118   Записывает в WaveSize значение WaveSizeOverride
120 Иначе
120   Если (IsRHIDeviceIntel() && 16 >= GRHIMinimumWaveSize && 16 <= GRHIMaximumWaveSize)
122     Записывает в WaveSize значение 16
124   Иначе
126     Записывает в WaveSize значение GRHIMaximumWaveSize
129 Возвращает WaveSize
```

<a id="sym-1339395"></a>

## Nanite::FStreamingPageUploader::FStreamingPageUploader

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 132 · function

```
Nanite::FStreamingPageUploader::FStreamingPageUploader()
```

Передаёт управление ResetState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает ResetState()
```

<a id="sym-1339396"></a>

## Nanite::FStreamingPageUploader::Init

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 137 · function

```
void Nanite::FStreamingPageUploader::Init(FRDGBuilder & GraphBuilder,uint32 InMaxPages,uint32 InMaxPageBytes,uint32 InMaxStreamingPages)
```

AST · строки 137–164

```
139 Вызывает ResetState()
140 Записывает в MaxPages значение InMaxPages
141 Записывает в MaxPageBytes значение FMath::Max(InMaxPageBytes, 16u)
142 Записывает в MaxStreamingPages значение InMaxStreamingPages
145 Если (IsRegistered(GraphBuilder, PageUploadBuffer))
147   Записывает в PageUploadBuffer значение nullptr
148   Записывает в ClusterInstallInfoUploadBuffer значение nullptr
149   Записывает в PageDependenciesBuffer значение nullptr
152 Объявляет — const uint32 PageAllocationSize = FMath::RoundUpToPowerOfTwo(MaxPageBytes);
155 Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateByteAddressUploadDesc(PageAllocationSize);
156 Если (GNaniteStreamingDynamicPageUploadBuffer)
158   Обновляет BufferDesc.Usage операцией |= с EBufferUsageFlags::Dynamic
161 Вызывает AllocatePooledBuffer(BufferDesc, PageUploadBuffer, TEXT("Nanite.PageUploadBuffer"))
163 Записывает в PageDataPtr значение (uint8*)GraphBuilder.RHICmdList.LockBuffer(PageUploadBuffer->GetRHI(), 0, MaxPageBytes, RLM_WriteOnly)
```

<a id="sym-1339397"></a>

## Nanite::FStreamingPageUploader::Add_GetRef

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 166 · function

```
uint8 * Nanite::FStreamingPageUploader::Add_GetRef(uint32 PageSize,uint32 NumClusters,uint32 DstPageOffset,const FPageKey & GPUPageKey,const TArray<uint32> & PageDependencies)
```

AST · строки 166–193

```
168 Вызывает check(IsAligned(PageSize, 4))
169 Вызывает check(IsAligned(DstPageOffset, 4))
171 Объявляет — const uint32 PageIndex = AddedPageInfos.Num();
173 Вызывает check(PageIndex < MaxPages)
174 Вызывает check(NextPageByteOffset + PageSize <= MaxPageBytes)
176 Объявляет — FAddedPageInfo& Info = AddedPageInfos.AddDefaulted_GetRef();
177 Записывает в Info.GPUPageKey значение GPUPageKey
178 Записывает в Info.SrcPageOffset значение NextPageByteOffset
179 Записывает в Info.DstPageOffset значение DstPageOffset
180 Записывает в Info.PageDependenciesOffset значение FlattenedPageDependencies.Num()
181 Записывает в Info.NumPageDependencies значение PageDependencies.Num()
182 Записывает в Info.ClustersOffset значение NextClusterIndex
183 Записывает в Info.NumClusters значение NumClusters
184 Записывает в Info.InstallPassIndex значение 0xFFFFFFFFu
185 Вызывает FlattenedPageDependencies.Append(PageDependencies)
186 Вызывает GPUPageKeyToAddedIndex.Add(GPUPageKey, PageIndex)
188 Объявляет — uint8* ResultPtr = PageDataPtr + NextPageByteOffset;
189 Обновляет NextPageByteOffset операцией += с PageSize
190 Обновляет NextClusterIndex операцией += с NumClusters
192 Возвращает ResultPtr
```

<a id="sym-1339398"></a>

## Nanite::FStreamingPageUploader::Release

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 195 · function

```
void Nanite::FStreamingPageUploader::Release()
```

AST · строки 195–201

```
197 Вызывает ClusterInstallInfoUploadBuffer.SafeRelease()
198 Вызывает PageUploadBuffer.SafeRelease()
199 Вызывает PageDependenciesBuffer.SafeRelease()
200 Вызывает ResetState()
```

<a id="sym-1339399"></a>

## Nanite::FStreamingPageUploader::ResourceUploadTo

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 203 · function

```
void Nanite::FStreamingPageUploader::ResourceUploadTo(FRDGBuilder & GraphBuilder,FRDGBuffer * DstBuffer)
```

AST · строки 203–370

```
205 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "Nanite::Transcode")
206 Вызывает GraphBuilder.RHICmdList.UnlockBuffer(PageUploadBuffer->GetRHI())
208 Объявляет — const uint32 NumPages = AddedPageInfos.Num();
209 Если (NumPages == 0)
211   Вызывает ResetState()
212   Завершает вызов без значения
215 Объявляет — const uint32 ClusterInstallInfoAllocationSize = FMath::RoundUpToPowerOfTwo(NextClusterIndex * sizeof(FPackedClusterInstallInfo));
216 Если (ClusterInstallInfoAllocationSize > TryGetSize(ClusterInstallInfoUploadBuffer))
218   Объявляет — const uint32 BytesPerElement = sizeof(FPackedClusterInstallInfo);
220   Вызывает AllocatePooledBuffer(FRDGBufferDesc::CreateStructuredUploadDesc(BytesPerElement, ClusterInstallInfoAllocationSize / BytesPerElement), ClusterInstallInfoUploadBuffer, TEXT("Nanite.ClusterInstallInfoUploadBuffer"))
223 Объявляет — FPackedClusterInstallInfo* ClusterInstallInfoPtr = (FPackedClusterInstallInfo*)GraphBuilder.RHICmdList.LockBuffer(ClusterInstallInfoUploadBuffer->GetRHI(), 0, ClusterInstallInfoAllocationSize, RLM_WriteOnly);
225 Объявляет — uint32 PageDependenciesAllocationSize = FMath::RoundUpToPowerOfTwo(FMath::Max(FlattenedPageDependencies.Num(), 4096) * sizeof(uint32));
226 Если (PageDependenciesAllocationSize > TryGetSize(PageDependenciesBuffer))
228   Объявляет — const uint32 BytesPerElement = sizeof(uint32);
230   Вызывает AllocatePooledBuffer(FRDGBufferDesc::CreateStructuredUploadDesc(BytesPerElement, PageDependenciesAllocationSize / BytesPerElement), PageDependenciesBuffer, TEXT("Nanite.PageDependenciesBuffer"))
233 Объявляет — uint32* PageDependenciesPtr = (uint32*)GraphBuilder.RHICmdList.LockBuffer(PageDependenciesBuffer->GetRHI(), 0, PageDependenciesAllocationSize, RLM_WriteOnly);
234 Вызывает FMemory::Memcpy(PageDependenciesPtr, FlattenedPageDependencies.GetData(), FlattenedPageDependencies.Num() * sizeof(uint32))
235 Вызывает GraphBuilder.RHICmdList.UnlockBuffer(PageDependenciesBuffer->GetRHI())
240 Вызывает check(PassInfos.Num() == 0)
241 Объявляет — uint32 NumRemainingPages = NumPages;
242 Объявляет — uint32 NumClusters = 0;
243 Объявляет — uint32 NextSortedPageIndex = 0;
244 Цикл с условием — while (NumRemainingPages > 0)
246   Объявляет — const uint32 CurrentPassIndex = PassInfos.Num();
247   Объявляет — uint32 NumPassPages = 0;
248   Объявляет — uint32 NumPassClusters = 0;
249   Перебор — for(FAddedPageInfo& PageInfo : AddedPageInfos)
251     Если (PageInfo.InstallPassIndex < CurrentPassIndex)
252       Переходит к следующей итерации — continue;
254     Объявляет — bool bMissingDependency = false;
255     Цикл — for (uint32 i = 0; i < PageInfo.NumPageDependencies; i++)
257       Объявляет — const uint32 GPUPageIndex = FlattenedPageDependencies[PageInfo.PageDependenciesOffset + i];
258       Объявляет — const FPageKey DependencyGPUPageKey = { PageInfo.GPUPageKey.RuntimeResourceID, GPUPageIndex };
259       Объявляет — const uint32* DependencyAddedIndexPtr = GPUPageKeyToAddedIndex.Find(DependencyGPUPageKey);
263       Если (DependencyAddedIndexPtr && AddedPageInfos[*DependencyAddedIndexPtr].InstallPassIndex >= CurrentPassIndex)
265         Записывает в bMissingDependency значение true
266         Выходит из ближайшего цикла или switch — break;
270     Если (!bMissingDependency)
272       Записывает в PageInfo.InstallPassIndex значение CurrentPassIndex
275       Вызывает check(PageInfo.NumClusters <= NANITE_MAX_CLUSTERS_PER_PAGE)
276       Цикл — for(uint32 i = 0; i < PageInfo.NumClusters; i++)
278         Записывает в ClusterInstallInfoPtr->LocalPageIndex_LocalClusterIndex значение (NextSortedPageIndex << NANITE_MAX_CLUSTERS_PER_PAGE_BITS) | i
279         Записывает в ClusterInstallInfoPtr->SrcPageOffset значение PageInfo.SrcPageOffset
280         Записывает в ClusterInstallInfoPtr->DstPageOffset значение PageInfo.DstPageOffset
281         Записывает в ClusterInstallInfoPtr->PageDependenciesOffset значение PageInfo.PageDependenciesOffset
282         Операция — ClusterInstallInfoPtr++
284       Операция — NextSortedPageIndex++
285       Операция — NumPassPages++
286       Обновляет NumPassClusters операцией += с PageInfo.NumClusters
290   Объявляет — FPassInfo PassInfo;
291   Записывает в PassInfo.NumPages значение NumPassPages
292   Записывает в PassInfo.NumClusters значение NumPassClusters
293   Вызывает PassInfos.Add(PassInfo)
294   Обновляет NumRemainingPages операцией -= с NumPassPages
297 Вызывает GraphBuilder.RHICmdList.UnlockBuffer(ClusterInstallInfoUploadBuffer->GetRHI())
299 Объявляет — FRDGBufferSRV* PageUploadBufferSRV = GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(PageUploadBuffer));
300 Объявляет — FRDGBufferSRV* ClusterInstallInfoUploadBufferSRV = GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(ClusterInstallInfoUploadBuffer));
301 Объявляет — FRDGBufferSRV* PageDependenciesBufferSRV = GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(PageDependenciesBuffer));
302 Объявляет — FRDGBufferUAV* DstBufferUAV = GraphBuilder.CreateUAV(DstBuffer);
305 Объявляет — const bool bAsyncCompute = GSupportsEfficientAsyncCompute && (GNaniteStreamingAsyncCompute != 0) && (GNumExplicitGPUsForRendering == 1);
307 Вызывает check(GRHISupportsWaveOperations)
309 Объявляет — const uint32 PreferredGroupSize = (uint32)SelectTranscodeWaveSize();
311 Объявляет — FTranscodePageToGPU_CS::FPermutationDomain PermutationVector;
312 Вызывает PermutationVector.Set<FTranscodePageToGPU_CS::FGroupSizeDim>(PreferredGroupSize)
316 Объявляет — FTranscodePageToGPU_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FTranscodePageToGPU_CS::FParameters>();
317 Записывает в PassParameters->ClusterInstallInfoBuffer значение ClusterInstallInfoUploadBufferSRV
318 Записывает в PassParameters->PageDependenciesBuffer значение PageDependenciesBufferSRV
319 Записывает в PassParameters->SrcPageBuffer значение PageUploadBufferSRV
320 Записывает в PassParameters->DstPageBuffer значение DstBufferUAV
321 Записывает в PassParameters->StartClusterIndex значение 0
322 Записывает в PassParameters->NumClusters значение NextClusterIndex
323 Записывает в PassParameters->ZeroUniform значение 0
324 Записывает в PassParameters->PageConstants значение FIntVector4(0, MaxStreamingPages, 0, 0)
326 Вызывает PermutationVector.Set<FTranscodePageToGPU_CS::FTranscodePassDim>(NANITE_TRANSCODE_PASS_INDEPENDENT)
327 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FTranscodePageToGPU_CS>(PermutationVector);
329 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("TranscodePageToGPU Independent (ClusterCount: %u, GroupSize: %u)", NextClusterIndex, PreferredGroupSize), bAsyncCompute ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(NextClusterIndex))
339 Объявляет — const uint32 NumPasses = PassInfos.Num();
340 Объявляет — uint32 StartClusterIndex = 0;
342 Цикл — for (uint32 PassIndex = 0; PassIndex < NumPasses; PassIndex++)
344   Объявляет — const FPassInfo& PassInfo = PassInfos[PassIndex];
346   Объявляет — FTranscodePageToGPU_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FTranscodePageToGPU_CS::FParameters>();
347   Записывает в PassParameters->ClusterInstallInfoBuffer значение ClusterInstallInfoUploadBufferSRV
348   Записывает в PassParameters->PageDependenciesBuffer значение PageDependenciesBufferSRV
349   Записывает в PassParameters->SrcPageBuffer значение PageUploadBufferSRV
350   Записывает в PassParameters->DstPageBuffer значение DstBufferUAV
351   Записывает в PassParameters->StartClusterIndex значение StartClusterIndex
352   Записывает в PassParameters->NumClusters значение PassInfo.NumClusters
353   Записывает в PassParameters->ZeroUniform значение 0
354   Записывает в PassParameters->PageConstants значение FIntVector4(0, MaxStreamingPages, 0, 0)
356   Вызывает PermutationVector.Set<FTranscodePageToGPU_CS::FTranscodePassDim>(NANITE_TRANSCODE_PASS_PARENT_DEPENDENT)
357   Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FTranscodePageToGPU_CS>(PermutationVector);
359   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("TranscodePageToGPU Dependent (ClusterOffset: %u, ClusterCount: %u, GroupSize: %u)", StartClusterIndex, PassInfo.NumClusters, PreferredGroupSize), bAsyncCompute ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(PassInfo.NumClusters))
367   Обновляет StartClusterIndex операцией += с PassInfo.NumClusters
369 Вызывает Release()
```

<a id="sym-1339400"></a>

## Nanite::FStreamingPageUploader::ResetState

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.cpp, строка 372 · function

```
void Nanite::FStreamingPageUploader::ResetState()
```

AST · строки 372–383

```
374 Записывает в PageDataPtr значение nullptr
375 Записывает в MaxPages значение 0
376 Записывает в MaxPageBytes значение 0
377 Записывает в NextPageByteOffset значение 0
378 Записывает в NextClusterIndex значение 0
379 Вызывает AddedPageInfos.Reset()
380 Вызывает GPUPageKeyToAddedIndex.Reset()
381 Вызывает FlattenedPageDependencies.Reset()
382 Вызывает PassInfos.Reset()
```

<a id="sym-1339401"></a>

## Nanite::FStreamingPageUploader::FStreamingPageUploader

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.h, строка 35 · prototype

```
Nanite::FStreamingPageUploader::FStreamingPageUploader()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339395)

<a id="sym-1339402"></a>

## Nanite::FStreamingPageUploader::Init

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.h, строка 37 · prototype

```
void Nanite::FStreamingPageUploader::Init(FRDGBuilder & GraphBuilder,uint32 InMaxPages,uint32 InMaxPageBytes,uint32 InMaxStreamingPages)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339396)

<a id="sym-1339403"></a>

## Nanite::FStreamingPageUploader::Add_GetRef

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.h, строка 38 · prototype

```
uint8 * Nanite::FStreamingPageUploader::Add_GetRef(uint32 PageSize,uint32 NumClusters,uint32 DstPageOffset,const FPageKey & GPUPageKey,const TArray<uint32> & PageDependencies)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339397)

<a id="sym-1339404"></a>

## Nanite::FStreamingPageUploader::Release

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.h, строка 40 · prototype

```
void Nanite::FStreamingPageUploader::Release()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339398)

<a id="sym-1339405"></a>

## Nanite::FStreamingPageUploader::ResourceUploadTo

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.h, строка 42 · prototype

```
void Nanite::FStreamingPageUploader::ResourceUploadTo(FRDGBuilder & GraphBuilder,FRDGBuffer * DstBuffer)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339399)

<a id="sym-1339406"></a>

## Nanite::FStreamingPageUploader::ResetState

Source/Runtime/Engine/Private/Nanite/NaniteStreamingPageUploader.h, строка 58 · prototype

```
void Nanite::FStreamingPageUploader::ResetState()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339400)

<a id="sym-1339407"></a>

## Nanite::RoundUpToSignificantBits

Source/Runtime/Engine/Private/Nanite/NaniteStreamingShared.h, строка 22 · function

```
uint32 Nanite::RoundUpToSignificantBits(uint32 x,uint32 NumSignificantBits)
```

AST · строки 22–29

```
24 Вызывает check(NumSignificantBits <= 32)
26 Объявляет — const int32_t Shift = FMath::Max((int32)FMath::CeilLogTwo(x) - (int32)NumSignificantBits, 0);
27 Объявляет — const uint32 Mask = (1u << Shift) - 1u;
28 Возвращает (x + Mask) & ~Mask
```

<a id="sym-1339408"></a>

## AddMaterialRemap

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 14 · function

```
void AddMaterialRemap(TArray<int32> & RemapTable,int32 LocalMaterialIndex,int32 MaterialIndex)
```

AST · строки 14–26

```
16 Объявляет — const int32 NumRemapElements = RemapTable.Num();
17 Если (LocalMaterialIndex >= NumRemapElements)
19   Вызывает RemapTable.SetNumUninitialized(LocalMaterialIndex + 1)
20   Цикл — for (int32 i = NumRemapElements; i < LocalMaterialIndex; ++i)
22     Записывает в RemapTable[i] значение INDEX_NONE
25 Записывает в RemapTable[LocalMaterialIndex] значение MaterialIndex
```

<a id="sym-1339409"></a>

## FNaniteAssemblyDataBuilder::Reset

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 28 · function

```
void FNaniteAssemblyDataBuilder::Reset()
```

AST · строки 28–35

```
30 Записывает в AssemblyData значение FNaniteAssemblyData()
31 Вызывает MaterialSlotGroups.SetNum(1)
32 Вызывает MaterialSlotGroups[0].Reset()
33 Вызывает PartMaterialSlotGroups.Reset()
34 Вызывает BaseMeshMaterialRemap.Reset()
```

<a id="sym-1339410"></a>

## FNaniteAssemblyDataBuilder::AddPart

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 37 · function

```
int32 FNaniteAssemblyDataBuilder::AddPart(const FSoftObjectPath & MeshPath,int32 MaterialSlotGroup)
```

AST · строки 37–47

```
39 Объявляет — int32 NewPartIndex = AssemblyData.Parts.Num();
40 Объявляет — FNaniteAssemblyPart& Part = AssemblyData.Parts.Emplace_GetRef();
41 Записывает в Part.MeshObjectPath значение MeshPath
43 Вызывает PartMaterialSlotGroups.Add(MaterialSlotGroup)
44 Вызывает check(PartMaterialSlotGroups.Num() == AssemblyData.Parts.Num())
46 Возвращает NewPartIndex
```

<a id="sym-1339411"></a>

## FNaniteAssemblyDataBuilder::FindPart

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 49 · function

```
int32 FNaniteAssemblyDataBuilder::FindPart(const FSoftObjectPath & MeshPath)
```

AST · строки 49–57

```
51 Возвращает AssemblyData.Parts.IndexOfByPredicate( [&MeshPath](const FNaniteAssemblyPart& Part) { return Part.MeshObjectPath == MeshPath; } )
```

<a id="sym-1339412"></a>

## FNaniteAssemblyDataBuilder::FindPart::__anon476207380102

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 53 · function

```
FNaniteAssemblyDataBuilder::FindPart::__anon476207380102(const FNaniteAssemblyPart& Part)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [&MeshPath]
54 Возвращает Part.MeshObjectPath == MeshPath
```

<a id="sym-1339413"></a>

## FNaniteAssemblyDataBuilder::FindOrAddPart

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 59 · function

```
int32 FNaniteAssemblyDataBuilder::FindOrAddPart(const FSoftObjectPath & MeshPath,int32 MaterialSlotGroup,bool & bOutNewPart)
```

AST · строки 59–74

```
61 Цикл — for (int32 i = 0; i < AssemblyData.Parts.Num(); ++i)
63   Вызывает check(PartMaterialSlotGroups.IsValidIndex(i))
64   Если (AssemblyData.Parts[i].MeshObjectPath == MeshPath && PartMaterialSlotGroups[i] == MaterialSlotGroup)
67     Записывает в bOutNewPart значение false
68     Возвращает i
72 Записывает в bOutNewPart значение true
73 Возвращает AddPart(MeshPath, MaterialSlotGroup)
```

<a id="sym-1339414"></a>

## FNaniteAssemblyDataBuilder::AddNode

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 76 · function

```
int32 FNaniteAssemblyDataBuilder::AddNode(int32 PartIndex,const FTransform3f & Transform,ENaniteAssemblyNodeTransformSpace TransformSpace,TArrayView<const FNaniteAssemblyBoneInfluence> AttachWeights)
```

AST · строки 76–92

```
82 Вызывает check(AssemblyData.Parts.IsValidIndex(PartIndex))
84 Объявляет — int32 NewNodeIndex = AssemblyData.Nodes.Num();
85 Объявляет — FNaniteAssemblyNode& Node = AssemblyData.Nodes.Emplace_GetRef();
86 Записывает в Node.PartIndex значение PartIndex
87 Записывает в Node.Transform значение Transform
88 Записывает в Node.TransformSpace значение TransformSpace
89 Записывает в Node.BoneInfluences значение AttachWeights
91 Возвращает NewNodeIndex
```

<a id="sym-1339415"></a>

## FNaniteAssemblyDataBuilder::SetNumMaterialSlots

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 94 · function

```
void FNaniteAssemblyDataBuilder::SetNumMaterialSlots(int32 MaterialSlotGroup,int32 NumMaterialSlots)
```

AST · строки 94–129

```
96 Объявляет — FMaterialSlotGroup& MaterialSlots = MaterialSlotGroups[MaterialSlotGroup];
97 Объявляет — int32 PrevNum = MaterialSlots.Num();
98 Вызывает MaterialSlots.SetNum(NumMaterialSlots)
100 Если (PrevNum > NumMaterialSlots)
103   Цикл — for (int32 PartIndex = 0; PartIndex < PartMaterialSlotGroups.Num(); ++PartIndex)
105     Если (PartMaterialSlotGroups[PartIndex] == MaterialSlotGroup)
107       Объявляет — FNaniteAssemblyPart& Part = AssemblyData.Parts[PartIndex];
108       Перебор — for (int32& MaterialIndex : Part.MaterialRemap)
110         Если (MaterialIndex >= NumMaterialSlots)
112           Записывает в MaterialIndex значение INDEX_NONE
118   Если (MaterialSlotGroup == 0)
120     Перебор — for (int32& MaterialIndex : BaseMeshMaterialRemap)
122       Если (MaterialIndex >= NumMaterialSlots)
124         Записывает в MaterialIndex значение INDEX_NONE
```

<a id="sym-1339416"></a>

## FNaniteAssemblyDataBuilder::RemapPartMaterial

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 131 · function

```
void FNaniteAssemblyDataBuilder::RemapPartMaterial(int32 PartIndex,int32 LocalMaterialIndex,int32 MaterialIndex)
```

AST · строки 131–140

```
133 Вызывает check(AssemblyData.Parts.IsValidIndex(PartIndex))
134 Вызывает check(PartMaterialSlotGroups.IsValidIndex(PartIndex))
135 Вызывает check(LocalMaterialIndex >= 0)
136 Вызывает check(MaterialSlotGroups.IsValidIndex(PartMaterialSlotGroups[PartIndex]))
137 Вызывает check(MaterialSlotGroups[PartMaterialSlotGroups[PartIndex]].IsValidIndex(MaterialIndex))
139 Вызывает AddMaterialRemap(AssemblyData.Parts[PartIndex].MaterialRemap, LocalMaterialIndex, MaterialIndex)
```

<a id="sym-1339417"></a>

## FNaniteAssemblyDataBuilder::RemapBaseMeshMaterial

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 142 · function

```
void FNaniteAssemblyDataBuilder::RemapBaseMeshMaterial(int32 LocalMaterialIndex,int32 MaterialIndex)
```

AST · строки 142–148

```
144 Вызывает check(LocalMaterialIndex >= 0)
145 Вызывает check(MaterialSlotGroups[0].IsValidIndex(MaterialIndex))
147 Вызывает AddMaterialRemap(BaseMeshMaterialRemap, LocalMaterialIndex, MaterialIndex)
```

<a id="sym-1339418"></a>

## FNaniteAssemblyDataBuilder::ApplyToStaticMesh

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 150 · function

```
bool FNaniteAssemblyDataBuilder::ApplyToStaticMesh(UStaticMesh & TargetMesh,const UStaticMesh::FCommitMeshDescriptionParams & CommitParams)
```

AST · строки 150–236

```
155 Если (!AssemblyData.IsValid())
158   Возвращает false
162 Объявляет — FMeshDescription* MeshDescription = nullptr;
163 Если (TargetMesh.IsMeshDescriptionValid(0))
166   Записывает в MeshDescription значение TargetMesh.GetSourceModel(0).GetOrCacheMeshDescription()
168 Иначе
170   Если (TargetMesh.GetNumSourceModels() == 0)
172     Вызывает TargetMesh.SetNumSourceModels(1)
175   Записывает в MeshDescription значение TargetMesh.GetSourceModel(0).CreateMeshDescription()
177   Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
178   Вызывает Attributes.Register()
181 Объявляет — FNaniteAssemblyData& TargetAssemblyData = TargetMesh.GetNaniteSettings().NaniteAssemblyData;
182 Записывает в TargetAssemblyData значение AssemblyData
186 Объявляет — TArray<FStaticMaterial>& StaticMaterials = TargetMesh.GetStaticMaterials();
187 Объявляет — TArray<FMaterialSlot> MaterialSlots = FinalizeMaterialSlots( StaticMaterials, TargetAssemblyData, *MeshDescription );
193 Вызывает StaticMaterials.Empty(MaterialSlots.Num())
194 Перебор — for (const auto& Slot : MaterialSlots)
196   Вызывает StaticMaterials.Emplace(Slot.Material.Get(), Slot.Name, Slot.Name)
201 Объявляет — const int32 NumMaterialSlots = TargetMesh.GetStaticMaterials().Num();
202 Объявляет — FMeshSectionInfoMap& SectionInfoMap = TargetMesh.GetSectionInfoMap();
203 Перебор — for (auto& [Key, SectionInfo] : SectionInfoMap.Map)
205   Записывает в SectionInfo.MaterialIndex значение RemapBaseMaterialIndex(SectionInfo.MaterialIndex, NumMaterialSlots)
209 Объявляет — const int32 PrevNumSectionsLOD0 = SectionInfoMap.GetSectionNumber(0);
210 Объявляет — const auto FindSectionWithMaterial = [&SectionInfoMap, PrevNumSectionsLOD0] (int32 MaterialIndex) { for (int32 SectionIndex = 0; SectionIndex < PrevNumSectionsLOD0; ++SectionIndex) { if (SectionInfoMap.Get(0, SectionIndex).MaterialIndex == MaterialIndex) { return true; } } return false; };
222 Объявляет — int32 NextSectionIndex = PrevNumSectionsLOD0;
223 Цикл — for (int32 i = 0; i < NumMaterialSlots; ++i)
225   Если (!FindSectionWithMaterial(i))
227     Вызывает SectionInfoMap.Set(0, NextSectionIndex, FMeshSectionInfo(i))
228     Операция — ++NextSectionIndex
233 Вызывает TargetMesh.CommitMeshDescription(0, CommitParams)
235 Возвращает true
```

<a id="sym-1339419"></a>

## FNaniteAssemblyDataBuilder::ApplyToStaticMesh::__anon476207380202

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 211 · function

```
FNaniteAssemblyDataBuilder::ApplyToStaticMesh::__anon476207380202(int32 MaterialIndex)
```

Лямбда AST · строки 211–221

```
210 Захват лямбды — [&SectionInfoMap, PrevNumSectionsLOD0]
212 Цикл — for (int32 SectionIndex = 0; SectionIndex < PrevNumSectionsLOD0; ++SectionIndex)
214   Если (SectionInfoMap.Get(0, SectionIndex).MaterialIndex == MaterialIndex)
216     Возвращает true
220 Возвращает false
```

<a id="sym-1339420"></a>

## FNaniteAssemblyDataBuilder::ApplyToSkeletalMesh

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 238 · function

```
bool FNaniteAssemblyDataBuilder::ApplyToSkeletalMesh(USkeletalMesh & TargetMesh,const USkeletalMesh::FCommitMeshDescriptionParams & CommitParams)
```

AST · строки 238–320

```
243 Если (!AssemblyData.IsValid())
246   Возвращает false
249 Объявляет — FMeshDescription* MeshDescription = (TargetMesh.GetNumSourceModels() == 0) ? nullptr : TargetMesh.GetSourceModel(0).GetMeshDescription();
251 Если (MeshDescription == nullptr)
254   Возвращает false
257 Объявляет — FNaniteAssemblyData& TargetAssemblyData = TargetMesh.NaniteSettings.NaniteAssemblyData;
258 Записывает в TargetAssemblyData значение AssemblyData
261 Объявляет — TArray<FMaterialSlot> MaterialSlots = FinalizeMaterialSlots( TargetMesh.GetMaterials(), TargetAssemblyData, *MeshDescription );
267 Объявляет — TArray<FSkeletalMaterial> SkeletalMaterials;
268 Вызывает SkeletalMaterials.Reserve(MaterialSlots.Num())
269 Перебор — for (const auto& Slot : MaterialSlots)
271   Вызывает SkeletalMaterials.Emplace(Slot.Material.Get(), Slot.Name, Slot.Name)
273 Вызывает TargetMesh.SetMaterials(SkeletalMaterials)
276 Объявляет — const int32 NumMaterialSlots = TargetMesh.GetMaterials().Num();
277 Цикл — for (int32 LODIndex = 0; LODIndex < TargetMesh.GetLODNum(); ++LODIndex)
279   Объявляет — FSkeletalMeshLODModel& LODModel = TargetMesh.GetImportedModel()->LODModels[LODIndex];
280   Перебор — for (FSkelMeshSection& Section : LODModel.Sections)
282     Записывает в Section.MaterialIndex значение RemapBaseMaterialIndex(Section.MaterialIndex, NumMaterialSlots)
285   Если (FSkeletalMeshLODInfo* LOD = TargetMesh.GetLODInfo(LODIndex))
287     Перебор — for (int32& RemapIndex : LOD->LODMaterialMap)
289       Если (RemapIndex != INDEX_NONE)
291         Записывает в RemapIndex значение RemapBaseMaterialIndex(RemapIndex, NumMaterialSlots)
297 Если (TargetMesh.GetLODNum() > 0)
300   Объявляет — FSkeletalMeshLODModel& LOD0Model = TargetMesh.GetImportedModel()->LODModels[0];
301   Объявляет — FSkeletalMeshLODInfo* LOD0Info = TargetMesh.GetLODInfo(0);
302   Цикл — for (int32 i = 0; i < NumMaterialSlots; ++i)
305     Если (!LOD0Model.Sections.FindByPredicate([i] (const auto& S) { return S.MaterialIndex == i; }))
307       Записывает в LOD0Model.Sections.AddDefaulted_GetRef().MaterialIndex значение i
308       Если (!LOD0Info->LODMaterialMap.IsEmpty())
310         Вызывает LOD0Info->LODMaterialMap.Add(i)
317 Вызывает TargetMesh.CommitMeshDescription(0, CommitParams)
319 Возвращает true
```

<a id="sym-1339421"></a>

## FNaniteAssemblyDataBuilder::ApplyToSkeletalMesh::__anon476207380302

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 305 · function

```
FNaniteAssemblyDataBuilder::ApplyToSkeletalMesh::__anon476207380302(const auto& S)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [i]
305 Возвращает S.MaterialIndex == i
```

<a id="sym-1339422"></a>

## FNaniteAssemblyDataBuilder::RemapBaseMaterialIndex

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 322 · function

```
int32 FNaniteAssemblyDataBuilder::RemapBaseMaterialIndex(int32 MaterialIndex,int32 NumMaterialSlots)
```

AST · строки 322–338

```
324 Если (!BaseMeshMaterialRemap.IsEmpty())
327   Записывает в MaterialIndex значение BaseMeshMaterialRemap.IsValidIndex(MaterialIndex) ? BaseMeshMaterialRemap[MaterialIndex] : 0
331 Если (MaterialIndex < 0 || MaterialIndex >= NumMaterialSlots)
334   Записывает в MaterialIndex значение 0
337 Возвращает MaterialIndex
```

<a id="sym-1339423"></a>

## FNaniteAssemblyDataBuilder::FinalizeMaterialSlots

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 341 · function

```
TArray<FNaniteAssemblyDataBuilder::FMaterialSlot> FNaniteAssemblyDataBuilder::FinalizeMaterialSlots(const TArray<TMaterial> & PreviousMaterials,FNaniteAssemblyData & InOutData,FMeshDescription & InOutMeshDescription)
```

AST · строки 341–457

```
347 Объявляет — TArray<FMaterialSlot> MaterialSlots;
348 Объявляет — FStaticMeshAttributes Attributes(InOutMeshDescription);
349 Объявляет — TPolygonGroupAttributesRef<FName> MaterialSlotNamesAttr = Attributes.GetPolygonGroupMaterialSlotNames();
352 Объявляет — TArray<int32> MaterialSlotGroupOffsets;
353 Вызывает MaterialSlotGroupOffsets.Reserve(MaterialSlotGroups.Num())
354 Перебор — for (auto& MaterialSlotGroup : MaterialSlotGroups)
356   Вызывает MaterialSlotGroupOffsets.Add(MaterialSlots.Num())
357   Вызывает MaterialSlots.Append(MaterialSlotGroup)
361 Цикл — for (int32 PartIndex = 0; PartIndex < PartMaterialSlotGroups.Num(); ++PartIndex)
363   Объявляет — int32 PartSlotGroup = PartMaterialSlotGroups[PartIndex];
364   Если (PartSlotGroup != 0)
366     Объявляет — int32 Offset = MaterialSlotGroupOffsets[PartSlotGroup];
367     Перебор — for (int32& RemapIndex : InOutData.Parts[PartIndex].MaterialRemap)
369       Обновляет RemapIndex операцией += с Offset
375 Если (MaterialSlots.IsEmpty())
376   Вызывает MaterialSlots.AddDefaulted()
380 Цикл — for (int32 SlotIndex = 1; SlotIndex < MaterialSlots.Num(); ++SlotIndex)
382   Объявляет — FMaterialSlot& Slot = MaterialSlots[SlotIndex];
383   Объявляет — int32 MaxNumber = Slot.Name.GetNumber();
384   Объявляет — bool bChangeNumber = false;
385   Цикл — for (int32 i = 0; i < SlotIndex; ++i)
387     Объявляет — const FName Existing = MaterialSlots[i].Name;
388     Если (Slot.Name.GetComparisonIndex() == Existing.GetComparisonIndex())
390       Обновляет bChangeNumber операцией |= с Existing == Slot.Name
391       Записывает в MaxNumber значение FMath::Max(MaxNumber, Existing.GetNumber())
395   Если (bChangeNumber)
397     Вызывает Slot.Name.SetNumber(MaxNumber + 1)
402 Объявляет — const int32 NumMaterialSlots = MaterialSlots.Num();
403 Объявляет — TBitArray<> HandledSlots(false, MaterialSlots.Num());
404 Перебор — for (FPolygonGroupID PolyGroupID : InOutMeshDescription.PolygonGroups().GetElementIDs())
406   Объявляет — const FName PreviousName = MaterialSlotNamesAttr.Get(PolyGroupID);
407   Объявляет — int32 SlotIndex = PreviousMaterials.IndexOfByPredicate( [PreviousName] (const auto& PreviousMaterial) { return PreviousMaterial.ImportedMaterialSlotName == PreviousName; } );
413   Если (SlotIndex != INDEX_NONE)
415     Записывает в SlotIndex значение RemapBaseMaterialIndex(SlotIndex, NumMaterialSlots)
416     Вызывает MaterialSlotNamesAttr.Set(PolyGroupID, MaterialSlots[SlotIndex].Name)
417     Записывает в HandledSlots[SlotIndex] значение true
423 Цикл — for (int32 SlotIndex = 0; SlotIndex < NumMaterialSlots; ++SlotIndex)
425   Если (!HandledSlots[SlotIndex])
427     Вызывает InOutMeshDescription.ReserveNewVertices(3)
428     Вызывает InOutMeshDescription.ReserveNewVertexInstances(3)
429     Вызывает InOutMeshDescription.ReserveNewTriangles(1)
430     Вызывает InOutMeshDescription.ReserveNewPolygonGroups(1)
432     Объявляет — const FPolygonGroupID PolyGroup = InOutMeshDescription.CreatePolygonGroup();
433     Вызывает MaterialSlotNamesAttr.Set(PolyGroup, MaterialSlots[SlotIndex].Name)
435     Объявляет — const FVertexID Verts[] = { InOutMeshDescription.CreateVertex(), InOutMeshDescription.CreateVertex(), InOutMeshDescription.CreateVertex() };
441     Объявляет — const FVertexInstanceID VertInstances[] = { InOutMeshDescription.CreateVertexInstance(Verts[0]), InOutMeshDescription.CreateVertexInstance(Verts[1]), InOutMeshDescription.CreateVertexInstance(Verts[2]) };
447     Объявляет — const FTriangleID Tri = InOutMeshDescription.CreateTriangle(PolyGroup, MakeArrayView(VertInstances, 3));
449     Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
450     Вызывает VertexPositions.Set(Verts[0], FVector3f::Zero())
451     Вызывает VertexPositions.Set(Verts[1], FVector3f::Zero())
452     Вызывает VertexPositions.Set(Verts[2], FVector3f::Zero())
456 Возвращает MaterialSlots
```

<a id="sym-1339424"></a>

## FNaniteAssemblyDataBuilder::FinalizeMaterialSlots::__anon476207380402

Source/Runtime/Engine/Private/NaniteAssemblyDataBuilder.cpp, строка 409 · function

```
FNaniteAssemblyDataBuilder::FinalizeMaterialSlots::__anon476207380402(const auto& PreviousMaterial)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [PreviousName]
410 Возвращает PreviousMaterial.ImportedMaterialSlotName == PreviousName
```

<a id="sym-1339425"></a>

## FNaniteVisualizationData::Initialize

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 27 · function

```
void FNaniteVisualizationData::Initialize()
```

AST · строки 27–78

```
29 Если (!bIsInitialized)
31   Вызывает AddVisualizationMode(TEXT("Overview"), LOCTEXT("Overview", "Overview"), FModeType::Overview, NANITE_VISUALIZE_OVERVIEW, true)
33   Вызывает AddVisualizationMode(TEXT("Mask"), LOCTEXT("Mask", "Mask"), FModeType::Standard, NANITE_VISUALIZE_NANITE_MASK, true)
34   Вызывает AddVisualizationMode(TEXT("Triangles"), LOCTEXT("Triangles", "Triangles"), FModeType::Standard, NANITE_VISUALIZE_TRIANGLES, true)
35   Вызывает AddVisualizationMode(TEXT("Patches"), LOCTEXT("Patches", "Patches"), FModeType::Standard, NANITE_VISUALIZE_PATCHES, true)
36   Вызывает AddVisualizationMode(TEXT("Clusters"), LOCTEXT("Clusters", "Clusters"), FModeType::Standard, NANITE_VISUALIZE_CLUSTERS, true)
37   Вызывает AddVisualizationMode(TEXT("Primitives"), LOCTEXT("Primitives", "Primitives"), FModeType::Standard, NANITE_VISUALIZE_PRIMITIVES, true)
38   Вызывает AddVisualizationMode(TEXT("Instances"), LOCTEXT("Instances", "Instances"), FModeType::Standard, NANITE_VISUALIZE_INSTANCES, true)
39   Вызывает AddVisualizationMode(TEXT("Overdraw"), LOCTEXT("Overdraw", "Overdraw"), FModeType::Standard, NANITE_VISUALIZE_OVERDRAW, false)
40   Вызывает AddVisualizationMode(TEXT("LightmapUV"), LOCTEXT("LightmapUV", "Lightmap UV"), FModeType::Standard, NANITE_VISUALIZE_LIGHTMAP_UVS, true)
41   Вызывает AddVisualizationMode(TEXT("EvaluateWPO"), LOCTEXT("EvaluateWPO", "Evaluate WPO"), FModeType::Standard, NANITE_VISUALIZE_EVALUATE_WORLD_POSITION_OFFSET, true)
42   Вызывает AddVisualizationMode(TEXT("PixelProgrammable"), LOCTEXT("PixelProgrammable", "Pixel Programmable"), FModeType::Standard, NANITE_VISUALIZE_PIXEL_PROGRAMMABLE_RASTER, true)
43   Вызывает AddVisualizationMode(TEXT("Tessellation"), LOCTEXT("Tessellation", "Tessellation"), FModeType::Standard, NANITE_VISUALIZE_TESSELLATION, true)
44   Вызывает AddVisualizationMode(TEXT("RasterBins"), LOCTEXT("RasterBins", "Raster Bins"), FModeType::Standard, NANITE_VISUALIZE_RASTER_BINS, true)
45   Вызывает AddVisualizationMode(TEXT("ShadingBins"), LOCTEXT("ShadingBins", "Shading Bins"), FModeType::Standard, NANITE_VISUALIZE_SHADING_BINS, true)
46   Вызывает AddVisualizationMode(TEXT("ShadowCasters"), LOCTEXT("ShadowCasters", "Shadow Casters"), FModeType::Advanced, NANITE_VISUALIZE_SHADOW_CASTERS, true, false)
47   Вызывает AddVisualizationMode(TEXT("Picking"), LOCTEXT("Picking", "Picking"), FModeType::Advanced, NANITE_VISUALIZE_PICKING, true)
48   Вызывает AddVisualizationMode(TEXT("Groups"), LOCTEXT("Groups", "Groups"), FModeType::Advanced, NANITE_VISUALIZE_GROUPS, true)
49   Вызывает AddVisualizationMode(TEXT("Pages"), LOCTEXT("Pages", "Pages"), FModeType::Advanced, NANITE_VISUALIZE_PAGES, true)
50   Вызывает AddVisualizationMode(TEXT("Hierarchy"), LOCTEXT("Hierarchy", "Hierarchy"), FModeType::Advanced, NANITE_VISUALIZE_HIERARCHY_OFFSET, true)
51   Вызывает AddVisualizationMode(TEXT("RasterMode"), LOCTEXT("RasterMode", "Raster Mode"), FModeType::Advanced, NANITE_VISUALIZE_RASTER_MODE, true)
52   Вызывает AddVisualizationMode(TEXT("SceneZMin"), LOCTEXT("SceneZMin", "Scene Z Min"), FModeType::Advanced, NANITE_VISUALIZE_SCENE_Z_MIN, true)
53   Вызывает AddVisualizationMode(TEXT("SceneZMax"), LOCTEXT("SceneZMax", "Scene Z Max"), FModeType::Advanced, NANITE_VISUALIZE_SCENE_Z_MAX, true)
54   Вызывает AddVisualizationMode(TEXT("SceneZDelta"), LOCTEXT("SceneZDelta", "Scene Z Delta"), FModeType::Advanced, NANITE_VISUALIZE_SCENE_Z_DELTA, true)
55   Вызывает AddVisualizationMode(TEXT("SceneZDecoded"), LOCTEXT("SceneZDecoded", "Scene Z Decoded"), FModeType::Advanced, NANITE_VISUALIZE_SCENE_Z_DECODED, true)
56   Вызывает AddVisualizationMode(TEXT("MaterialCount"), LOCTEXT("MaterialCount", "Material Count"), FModeType::Advanced, NANITE_VISUALIZE_MATERIAL_COUNT, true)
57   Вызывает AddVisualizationMode(TEXT("MaterialMode"), LOCTEXT("MaterialMode", "Material Mode"), FModeType::Advanced, NANITE_VISUALIZE_MATERIAL_MODE, true)
58   Вызывает AddVisualizationMode(TEXT("MaterialIndex"), LOCTEXT("MaterialIndex", "Material Index"), FModeType::Advanced, NANITE_VISUALIZE_MATERIAL_INDEX, true)
59   Вызывает AddVisualizationMode(TEXT("HitProxyID"), LOCTEXT("HitProxyID", "Hit Proxy ID"), FModeType::Advanced, NANITE_VISUALIZE_HIT_PROXY_DEPTH, true)
60   Вызывает AddVisualizationMode(TEXT("LightmapUVIndex"), LOCTEXT("LightmapUVIndex", "Lightmap UV Index"), FModeType::Advanced, NANITE_VISUALIZE_LIGHTMAP_UV_INDEX, true)
61   Вызывает AddVisualizationMode(TEXT("LightmapDataIndex"), LOCTEXT("LightmapDataIndex", "Lightmap Data Index"), FModeType::Advanced, NANITE_VISUALIZE_LIGHTMAP_DATA_INDEX, true)
62   Вызывает AddVisualizationMode(TEXT("PositionBits"), LOCTEXT("PositionBits", "Position Bits"), FModeType::Advanced, NANITE_VISUALIZE_POSITION_BITS, true)
63   Вызывает AddVisualizationMode(TEXT("ShadingWriteMask"), LOCTEXT("ShadingWriteMask", "Shading Write Mask"), FModeType::Advanced, NANITE_VISUALIZE_SHADING_WRITE_MASK, true)
64   Вызывает AddVisualizationMode(TEXT("NoDerivativeOps"), LOCTEXT("NoDerivativeOps", "No Derivative Ops"), FModeType::Advanced, NANITE_VISUALIZE_NO_DERIVATIVE_OPS, true)
65   Вызывает AddVisualizationMode(TEXT("FastClearTiles"), LOCTEXT("FastClearTiles", "Fast Clear Tiles"), FModeType::Advanced, NANITE_VISUALIZE_FAST_CLEAR_TILES, true)
66   Вызывает AddVisualizationMode(TEXT("DisplacementScale"), LOCTEXT("DisplacementScale", "DisplacementScale"), FModeType::Advanced, NANITE_VISUALIZE_DISPLACEMENT_SCALE, true)
67   Вызывает AddVisualizationMode(TEXT("VertexColor"), LOCTEXT("VertexColor", "VertexColor"), FModeType::Advanced, NANITE_VISUALIZE_VERTEX_COLOR, true)
68   Вызывает AddVisualizationMode(TEXT("MeshPaintTexture"), LOCTEXT("MeshPaintTexture", "Mesh Paint Texture"), FModeType::Advanced, NANITE_VISUALIZE_MESH_PAINT_TEXTURE, true)
69   Вызывает AddVisualizationMode(TEXT("Voxels"), LOCTEXT("Voxels", "Voxels"), FModeType::Advanced, NANITE_VISUALIZE_VOXELS, false)
70   Вызывает AddVisualizationMode(TEXT("Assemblies"), LOCTEXT("Assemblies", "Assemblies"), FModeType::Advanced, NANITE_VISUALIZE_ASSEMBLIES, false)
71   Вызывает AddVisualizationMode(TEXT("Skinning"), LOCTEXT("Skinning", "Skinning"), FModeType::Advanced, NANITE_VISUALIZE_SKINNING, false)
72   Вызывает AddVisualizationMode(TEXT("Curves"), LOCTEXT("Curves", "Curves"), FModeType::Advanced, NANITE_VISUALIZE_CURVES, false)
74   Вызывает ConfigureConsoleCommand()
76   Записывает в bIsInitialized значение true
```

<a id="sym-1339426"></a>

## FNaniteVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 80 · function

```
void FNaniteVisualizationData::ConfigureConsoleCommand()
```

AST · строки 80–109

```
82 Объявляет — FString AvailableVisualizationModes;
83 Цикл — for (TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
85   Объявляет — const FModeRecord& Record = It.Value();
86   Обновляет AvailableVisualizationModes операцией += с FString("\n  ")
87   Обновляет AvailableVisualizationModes операцией += с Record.ModeString
90 Записывает в ConsoleDocumentationVisualizationMode значение TEXT("When the viewport view-mode is set to 'Nanite Visualization', this command specifies which of the various channels to display. Values entered other than the allowed values shown below will be ignored.")
91 Обновляет ConsoleDocumentationVisualizationMode операцией += с AvailableVisualizationModes
93 Вызывает IConsoleManager::Get().RegisterConsoleVariable( GetVisualizeConsoleCommandName(), TEXT(""), *ConsoleDocumentationVisualizationMode, ECVF_Cheat)
99 Записывает в ConsoleDocumentationOverviewTargets значение TEXT("Specify the list of modes that can be used in the Nanite visualization overview. Put nothing between the commas to leave a gap.\n\n\tChoose from:\n")
100 Обновляет ConsoleDocumentationOverviewTargets операцией += с AvailableVisualizationModes
102 Вызывает IConsoleManager::Get().RegisterConsoleVariable( GetOverviewConsoleCommandName(), TEXT("Triangles,Clusters,Instances,Primitives,,,,,,,,,Overdraw,ShadingBins,RasterBins,EvaluateWPO"), //TEXT("Triangles,Clusters,Instances,Primitives"), *ConsoleDocumentationOverviewTargets, ECVF_Default )
```

<a id="sym-1339427"></a>

## FNaniteVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 111 · function

```
void FNaniteVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FModeType ModeType,int32 ModeID,bool DefaultComposited,bool bDrawLegend,TArray<FVisualizationDataLegendEntry> && LegendEntries)
```

AST · строки 111–133

```
121 Объявляет — const FName ModeName = FName(ModeString);
123 Объявляет — FModeRecord& Record = ModeMap.Emplace(ModeName);
124 Записывает в Record.ModeString значение FString(ModeString)
125 Записывает в Record.ModeName значение ModeName
126 Записывает в Record.ModeText значение ModeText
127 Записывает в Record.ModeDesc значение FText::GetEmpty()
128 Записывает в Record.ModeType значение ModeType
129 Записывает в Record.ModeID значение ModeID
130 Записывает в Record.DefaultComposited значение DefaultComposited
131 Записывает в Record.bDrawLegend значение bDrawLegend
132 Записывает в Record.LegendEntries значение MoveTemp(LegendEntries)
```

<a id="sym-1339428"></a>

## FNaniteVisualizationData::SetActiveMode

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 135 · function

```
void FNaniteVisualizationData::SetActiveMode(int32 ModeID,const FName & ModeName,bool bDefaultComposited)
```

AST · строки 135–140

```
137 Записывает в ActiveVisualizationModeID значение ModeID
138 Записывает в ActiveVisualizationModeName значение ModeName
139 Записывает в bActiveVisualizationModeComposited значение bDefaultComposited
```

<a id="sym-1339429"></a>

## FNaniteVisualizationData::IsActive

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 142 · function

```
bool FNaniteVisualizationData::IsActive() const
```

AST · строки 142–160

```
144 Если (!IsInitialized())
146   Возвращает false
149 Если (GetActiveModeID() == INDEX_NONE)
151   Возвращает false
154 Если (GetActiveModeID() == NANITE_VISUALIZE_OVERVIEW && bOverviewListEmpty)
156   Возвращает false
159 Возвращает true
```

<a id="sym-1339430"></a>

## FNaniteVisualizationData::Update

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 162 · function

```
bool FNaniteVisualizationData::Update(const FName & InViewMode)
```

AST · строки 162–274

```
164 Объявляет — bool bForceShowFlag = false;
166 Если (IsInitialized())
168   Вызывает SetActiveMode(INDEX_NONE, NAME_None, true)
171   Объявляет — static IConsoleVariable* ICVarOverview = IConsoleManager::Get().FindConsoleVariable(GetOverviewConsoleCommandName());
172   Если (ICVarOverview)
174     Объявляет — FString OverviewModeList = ICVarOverview->GetString();
175     Если (IsDifferentToCurrentOverviewModeList(OverviewModeList))
177       Объявляет — FString Left, Right;
180       Вызывает SetCurrentOverviewModeList(OverviewModeList)
181       Вызывает CurrentOverviewModeNames.Reset()
182       Вызывает CurrentOverviewModeIDs.Reset()
183       Записывает в bOverviewListEmpty значение true
186       Цикл с условием — while (OverviewModeList.Len())
189         Если (!OverviewModeList.Split(TEXT(","), &Left, &Right))
191           Записывает в Left значение OverviewModeList
192           Записывает в Right значение FString()
196         Вызывает Left.TrimStartInline()
198         Объявляет — const FName ModeName = FName(*Left);
199         Объявляет — const int32 ModeID = GetModeID(ModeName);
201         Если (!Left.IsEmpty() && ModeID == INDEX_NONE)
203           Вызывает UE_LOGF(LogNaniteVisualization, Warning, "Unknown Nanite visualization mode '%ls'", *Left)
205         Иначе
207           Если (ModeID == INDEX_NONE)
210             Вызывает CurrentOverviewModeIDs.Emplace(0xFFFFFFFF)
212           Иначе
214             Вызывает CurrentOverviewModeIDs.Emplace(ModeID)
215             Записывает в bOverviewListEmpty значение false
218           Вызывает CurrentOverviewModeNames.Emplace(ModeName)
221         Записывает в OverviewModeList значение Right
227   Если (ActiveVisualizationModeID == INDEX_NONE)
229     Объявляет — static IConsoleVariable* ICVarVisualize = IConsoleManager::Get().FindConsoleVariable(GetVisualizeConsoleCommandName());
230     Если (ICVarVisualize)
232       Объявляет — const FString ConsoleVisualizationMode = ICVarVisualize->GetString();
233       Объявляет — const bool bDisable = ConsoleVisualizationMode == TEXT("off") || ConsoleVisualizationMode == TEXT("none");
235       Если (!ConsoleVisualizationMode.IsEmpty() && !bDisable)
237         Объявляет — const FName ModeName = FName(*ConsoleVisualizationMode);
238         Объявляет — const int32 ModeID = GetModeID(ModeName);
239         Если (ModeID == INDEX_NONE)
241           Если (ConsoleVisualizationMode != CurrentConsoleVisualizationMode)
243             Вызывает UE_LOGF(LogNaniteVisualization, Warning, "Unknown Nanite visualization mode '%ls'", *ConsoleVisualizationMode)
246         Иначе
248           Вызывает SetActiveMode(ModeID, ModeName, GetModeDefaultComposited(ModeName))
249           Записывает в bForceShowFlag значение true
254       Записывает в CurrentConsoleVisualizationMode значение ConsoleVisualizationMode
257   Иначе
259     Вызывает CurrentConsoleVisualizationMode.Reset()
263   Если (ActiveVisualizationModeID == INDEX_NONE && InViewMode != NAME_None)
265     Объявляет — const int32 ModeID = GetModeID(InViewMode);
266     Если (ensure(ModeID != INDEX_NONE))
268       Вызывает SetActiveMode(ModeID, InViewMode, GetModeDefaultComposited(InViewMode))
273 Возвращает bForceShowFlag
```

<a id="sym-1339431"></a>

## FNaniteVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 276 · function

```
FText FNaniteVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

AST · строки 276–286

```
278 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
280   Возвращает Record->ModeText
282 Иначе
284   Возвращает FText::GetEmpty()
```

<a id="sym-1339432"></a>

## FNaniteVisualizationData::ShouldDrawLegend

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 288 · function

```
bool FNaniteVisualizationData::ShouldDrawLegend(const FName & InModeName) const
```

AST · строки 288–298

```
290 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
292   Возвращает Record->bDrawLegend
294 Иначе
296   Возвращает false
```

<a id="sym-1339433"></a>

## FNaniteVisualizationData::GetLegendEntries

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 300 · function

```
TArray<FVisualizationDataLegendEntry> FNaniteVisualizationData::GetLegendEntries(const FName & InModeName) const
```

AST · строки 300–310

```
302 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
304   Возвращает Record->LegendEntries
306 Иначе
308   Возвращает TArray<FVisualizationDataLegendEntry>()
```

<a id="sym-1339434"></a>

## FNaniteVisualizationData::GetModeID

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 312 · function

```
int32 FNaniteVisualizationData::GetModeID(const FName & InModeName) const
```

AST · строки 312–322

```
314 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
316   Возвращает Record->ModeID
318 Иначе
320   Возвращает INDEX_NONE
```

<a id="sym-1339435"></a>

## FNaniteVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 324 · function

```
bool FNaniteVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

AST · строки 324–334

```
326 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
328   Возвращает Record->DefaultComposited
330 Иначе
332   Возвращает false
```

<a id="sym-1339436"></a>

## FNaniteVisualizationData::SetCurrentOverviewModeList

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 336 · function

```
void FNaniteVisualizationData::SetCurrentOverviewModeList(const FString & InNameList)
```

Выполняет присваивание CurrentOverviewModeList из InNameList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–339

```
338 Записывает в CurrentOverviewModeList значение InNameList
```

<a id="sym-1339437"></a>

## FNaniteVisualizationData::IsDifferentToCurrentOverviewModeList

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 341 · function

```
bool FNaniteVisualizationData::IsDifferentToCurrentOverviewModeList(const FString & InNameList)
```

Результат определяет оператор != для левого операнда InNameList и правого операнда CurrentOverviewModeList.

AST · строки 341–344

```
343 Возвращает InNameList != CurrentOverviewModeList
```

<a id="sym-1339438"></a>

## GetNaniteVisualizationData

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 346 · function

```
FNaniteVisualizationData & GetNaniteVisualizationData()
```

Границы Ctags · строки 346–354

```
348 Если (!GNaniteVisualizationData.IsInitialized())
350   Вызывает GNaniteVisualizationData.Initialize()
353 Возвращает GNaniteVisualizationData
```

<a id="sym-1339439"></a>

## FNaniteVisualizationData::Pick

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 356 · function

```
void FNaniteVisualizationData::Pick(UWorld * World)
```

AST · строки 356–402

```
358 Если (!IsActive() || GetActiveModeID() != NANITE_VISUALIZE_PICKING)
360   Завершает вызов без значения
363 Объявляет — FVector2f NaniteDebugMousePos = FVector2f::ZeroVector;
364 Объявляет — FIntPoint NaniteDebugScreenSize = FIntPoint(0, 0);
366 Объявляет — bool bValidPosition = false;
368 Если (World && World->GetNumPlayerControllers() > 0)
370   Объявляет — APlayerController* Controller = World->GetFirstPlayerController();
371   Вызывает Controller->GetMousePosition(NaniteDebugMousePos.X, NaniteDebugMousePos.Y)
372   Вызывает Controller->GetViewportSize(NaniteDebugScreenSize.X, NaniteDebugScreenSize.Y)
373   Записывает в bValidPosition значение true
375 Ветка препроцессора — #if WITH_EDITORONLY_DATA
377   Вложенное определение — else if (GCurrentLevelEditingViewportClient)
390 Если (!bValidPosition || GNanitePickingCrosshair != 0)
392   Записывает в NaniteDebugMousePos.X значение NaniteDebugScreenSize.X >> 1u
393   Записывает в NaniteDebugMousePos.Y значение NaniteDebugScreenSize.Y >> 1u
396 Вызывает ENQUEUE_RENDER_COMMAND(UpdateNaniteDebugPicking)( [this, NaniteDebugMousePos, NaniteDebugScreenSize](FRHICommandList& RHICmdList) { MousePos = NaniteDebugMousePos; ScreenSize = NaniteDebugScreenSize; })
```

<a id="sym-1339440"></a>

## FNaniteVisualizationData::Pick::__anon9d423ea30102

Source/Runtime/Engine/Private/NaniteVisualizationData.cpp, строка 398 · function

```
FNaniteVisualizationData::Pick::__anon9d423ea30102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 398–401

```
397 Захват лямбды — [this, NaniteDebugMousePos, NaniteDebugScreenSize]
399 Записывает в MousePos значение NaniteDebugMousePos
400 Записывает в ScreenSize значение NaniteDebugScreenSize
```

<a id="sym-1339441"></a>

## INavMovementInterface::StopActiveMovement

Source/Runtime/Engine/Private/NavMovementInterface.cpp, строка 9 · function

```
void INavMovementInterface::StopActiveMovement()
```

AST · строки 9–21

```
11 Если (!GetNavMovementProperties()->bStopMovementAbortPaths)
13   Завершает вызов без значения
16 Объявляет — IPathFollowingAgentInterface* PFAgent = GetPathFollowingAgent();
17 Если (PFAgent)
19   Вызывает PFAgent->OnUnableToMove(*Cast<UObject>(this))
```

<a id="sym-1339442"></a>

## INavMovementInterface::StopMovementKeepPathing

Source/Runtime/Engine/Private/NavMovementInterface.cpp, строка 23 · function

```
void INavMovementInterface::StopMovementKeepPathing()
```

AST · строки 23–29

```
25 Объявляет — FNavMovementProperties* NavMovementProperties = GetNavMovementProperties();
26 Записывает в NavMovementProperties->bStopMovementAbortPaths значение false
27 Вызывает StopMovementImmediately()
28 Записывает в NavMovementProperties->bStopMovementAbortPaths значение true
```

<a id="sym-1339443"></a>

## INavMovementInterface::GetNavLocation

Source/Runtime/Engine/Private/NavMovementInterface.cpp, строка 31 · function

```
FVector INavMovementInterface::GetNavLocation() const
```

AST · строки 31–35

```
33 Объявляет — const INavAgentInterface* MyOwner = Cast<INavAgentInterface>(GetOwnerAsObject());
34 Возвращает MyOwner ? MyOwner->GetNavAgentLocation() : FNavigationSystem::InvalidLocation
```

<a id="sym-1339444"></a>

## INavMovementInterface::GetPathFollowingBrakingDistance

Source/Runtime/Engine/Private/NavMovementInterface.cpp, строка 37 · function

```
float INavMovementInterface::GetPathFollowingBrakingDistance(float MaxSpeed) const
```

AST · строки 37–41

```
39 Объявляет — const FNavMovementProperties NavMovementProperties = GetNavMovementProperties();
40 Возвращает NavMovementProperties.bUseFixedBrakingDistanceForPaths ? NavMovementProperties.FixedPathBrakingDistance : MaxSpeed
```

<a id="sym-1339445"></a>

## INavMovementInterface::SetFixedBrakingDistance

Source/Runtime/Engine/Private/NavMovementInterface.cpp, строка 43 · function

```
void INavMovementInterface::SetFixedBrakingDistance(float DistanceToEndOfPath)
```

AST · строки 43–51

```
45 Если (DistanceToEndOfPath > UE_KINDA_SMALL_NUMBER)
47   Объявляет — FNavMovementProperties* NavMovementProperties = GetNavMovementProperties();
48   Записывает в NavMovementProperties->bUseFixedBrakingDistanceForPaths значение true
49   Записывает в NavMovementProperties->FixedPathBrakingDistance значение DistanceToEndOfPath
```

<a id="sym-1339446"></a>

## INavMovementInterface::UseAccelerationForPathFollowing

Source/Runtime/Engine/Private/NavMovementInterface.cpp, строка 53 · function

```
bool INavMovementInterface::UseAccelerationForPathFollowing() const
```

AST · строки 53–56

```
55 Возвращает GetNavMovementProperties().bUseAccelerationForPaths
```

<a id="sym-1339447"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNavigationPoint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1339448"></a>

## ANavigationObjectBase::ANavigationObjectBase

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 16 · function

```
ANavigationObjectBase::ANavigationObjectBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–79

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в CapsuleComponent значение CreateDefaultSubobject<UCapsuleComponent>(TEXT("CollisionCapsule"))
20 Записывает в CapsuleComponent->ShapeColor значение FColor(255, 138, 5, 255)
21 Записывает в CapsuleComponent->bDrawOnlyIfSelected значение true
22 Вызывает CapsuleComponent->InitCapsuleSize(50.0f, 50.0f)
23 Вызывает CapsuleComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
24 Записывает в CapsuleComponent->bShouldCollideWhenPlacing значение true
25 Вызывает CapsuleComponent->SetShouldUpdatePhysicsVolume(true)
26 Записывает в CapsuleComponent->Mobility значение EComponentMobility::Static
27 Записывает в RootComponent значение CapsuleComponent
28 Записывает в bCollideWhenPlacing значение true
29 Записывает в SpawnCollisionHandlingMethod значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding
31 Записывает в GoodSprite значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
33 Записывает в BadSprite значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite2"))
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Если (!IsRunningCommandlet())
39     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> NavigationTextureObject; FName ID_Navigation; FText NAME_Navigation; ConstructorHelpers::FObjectFinderOptional<UTexture2D> BadNavigationTextureObject; FConstructorStatics() : NavigationTextureObject(TEXT("/Engine/EditorResources/S_NavP")) , ID_Navigation(TEXT("Navigation")) , NAME_Navigation(NSLOCTEXT("SpriteCategory", "Navigation", "Navigation")) , BadNavigationTextureObject(TEXT("/Engine/EditorResources/Bad")) { } }
53     Объявляет — static FConstructorStatics ConstructorStatics;
55     Если (GoodSprite)
57       Записывает в GoodSprite->Sprite значение ConstructorStatics.NavigationTextureObject.Get()
58       Вызывает GoodSprite->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
59       Записывает в GoodSprite->bHiddenInGame значение true
60       Записывает в GoodSprite->SpriteInfo.Category значение ConstructorStatics.ID_Navigation
61       Записывает в GoodSprite->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Navigation
62       Вызывает GoodSprite->SetupAttachment(CapsuleComponent)
63       Вызывает GoodSprite->SetUsingAbsoluteScale(true)
64       Записывает в GoodSprite->bIsScreenSizeScaled значение true
67     Если (BadSprite)
69       Записывает в BadSprite->Sprite значение ConstructorStatics.BadNavigationTextureObject.Get()
70       Записывает в BadSprite->bHiddenInGame значение true
71       Записывает в BadSprite->SpriteInfo.Category значение ConstructorStatics.ID_Navigation
72       Записывает в BadSprite->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Navigation
73       Вызывает BadSprite->SetUsingAbsoluteScale(true)
74       Вызывает BadSprite->SetupAttachment(CapsuleComponent)
75       Записывает в BadSprite->bIsScreenSizeScaled значение true
```

<a id="sym-1339449"></a>

## ANavigationObjectBase::ANavigationObjectBase::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 45 · function

```
ANavigationObjectBase::ANavigationObjectBase::FConstructorStatics::FConstructorStatics()
```

AST · строки 45–51

```
46 Инициализирует — : NavigationTextureObject(TEXT("/Engine/EditorResources/S_NavP")) , ID_Navigation(TEXT("Navigation")) , NAME_Navigation(NSLOCTEXT("SpriteCategory", "Navigation", "Navigation")) , BadNavigationTextureObject(TEXT("/Engine/EditorResources/Bad"))
50 Пустое тело функции.
```

<a id="sym-1339450"></a>

## ANavigationObjectBase::GetSimpleCollisionCylinder

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 81 · function

```
void ANavigationObjectBase::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

AST · строки 81–92

```
83 Если (RootComponent == CapsuleComponent && IsRootComponentCollisionRegistered())
86   Вызывает CapsuleComponent->GetScaledCapsuleSize(CollisionRadius, CollisionHalfHeight)
88 Иначе
90   Вызывает Super::GetSimpleCollisionCylinder(CollisionRadius, CollisionHalfHeight)
```

<a id="sym-1339451"></a>

## ANavigationObjectBase::PostEditMove

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 95 · function

```
void ANavigationObjectBase::PostEditMove(bool bFinished)
```

AST · строки 95–110

```
97 Если ( bFinished )
99   Если ( GetWorld()->IsNavigationRebuilt() )
101     Вызывает UE_LOGF(LogNavigationPoint, Log, "PostEditMove Clear paths rebuilt")
105   Вызывает Validate()
108 Вызывает MarkComponentsRenderStateDirty()
109 Вызывает Super::PostEditMove( bFinished )
```

<a id="sym-1339452"></a>

## ANavigationObjectBase::PostEditUndo

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 112 · function

```
void ANavigationObjectBase::PostEditUndo()
```

AST · строки 112–118

```
114 Вызывает Super::PostEditUndo()
117 Вызывает Validate()
```

<a id="sym-1339453"></a>

## ANavigationObjectBase::GetNavPhysicsVolume

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 122 · function

```
class:APhysicsVolume * ANavigationObjectBase::GetNavPhysicsVolume()
```

AST · строки 122–130

```
124 Если ( CapsuleComponent )
126   Возвращает CapsuleComponent->GetPhysicsVolume()
129 Возвращает GetWorld()->GetDefaultPhysicsVolume()
```

<a id="sym-1339454"></a>

## ANavigationObjectBase::ShouldBeBased

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 132 · function

```
bool ANavigationObjectBase::ShouldBeBased()
```

AST · строки 132–136

```
134 Объявляет — APhysicsVolume * PhysicsVolume = GetNavPhysicsVolume();
135 Возвращает ((PhysicsVolume == NULL || !PhysicsVolume->bWaterVolume) && CapsuleComponent)
```

<a id="sym-1339455"></a>

## ANavigationObjectBase::FindBase

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 138 · function

```
void ANavigationObjectBase::FindBase()
```

AST · строки 138–182

```
140 Если ( GetWorld()->HasBegunPlay() )
142   Завершает вызов без значения
145 Если ( ShouldBeBased() )
148   Объявляет — FHitResult Hit(1.f);
150   Объявляет — const float Radius = CapsuleComponent->GetScaledCapsuleRadius();
151   Объявляет — FVector const CollisionSlice(Radius, Radius, 1.f);
154   Объявляет — const FVector TraceStart = GetActorLocation();
155   Объявляет — const FVector TraceEnd = GetActorLocation() - FVector(0.f,0.f, 4.f * CapsuleComponent->GetScaledCapsuleHalfHeight());
157   Вызывает GetWorld()->SweepSingleByObjectType( Hit, TraceStart, TraceEnd, FQuat::Identity, FCollisionObjectQueryParams(ECC_WorldStatic), FCollisionShape::MakeBox(CollisionSlice), FCollisionQueryParams(SCENE_QUERY_STAT(NavFindBase), false))
173   Если (GoodSprite)
175     Вызывает GoodSprite->SetVisibility(true)
177   Если (BadSprite)
179     Вызывает BadSprite->SetVisibility(false)
```

<a id="sym-1339456"></a>

## ANavigationObjectBase::Validate

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 185 · function

```
void ANavigationObjectBase::Validate()
```

AST · строки 185–231

```
187 Если ( ShouldBeBased() && (GoodSprite || BadSprite) )
189   Объявляет — FVector OrigLocation = GetActorLocation();
190   Объявляет — const float Radius = CapsuleComponent->GetScaledCapsuleRadius();
191   Объявляет — FVector const Slice(Radius, Radius, 1.f);
193   Объявляет — bool bResult = true;
196   Объявляет — FHitResult Hit(ForceInit);
197   Объявляет — const FVector TraceStart = GetActorLocation();
198   Объявляет — const FVector TraceEnd = GetActorLocation() - FVector(0.f,0.f, 4.f * CapsuleComponent->GetScaledCapsuleHalfHeight());
199   Вызывает GetWorld()->SweepSingleByChannel(Hit, TraceStart, TraceEnd, FQuat::Identity, ECC_Pawn, FCollisionShape::MakeBox(Slice), FCollisionQueryParams(SCENE_QUERY_STAT(NavObjectBase_Validate),false, this))
200   Если ( Hit.bBlockingHit )
202     Объявляет — const FVector HitLocation = TraceStart + (TraceEnd - TraceStart) * Hit.Time;
203     Объявляет — FVector Dest = HitLocation + FVector(0.f,0.f,CapsuleComponent->GetScaledCapsuleHalfHeight()-2.f);
206     Вызывает TeleportTo( Dest, GetActorRotation(), false, true )
209     Объявляет — FVector NewLocation = GetActorLocation();
210     Записывает в bResult значение ( NewLocation.X == OrigLocation.X && NewLocation.Y == OrigLocation.Y && NewLocation.Z <= OrigLocation.Z )
215     Вызывает TeleportTo( OrigLocation, GetActorRotation(), false, true )
219   Если ( GoodSprite )
221     Вызывает GoodSprite->SetVisibility(bResult)
223   Если ( BadSprite )
225     Вызывает BadSprite->SetVisibility(!bResult)
230 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-1339457"></a>

## ANavigationObjectBase::GetMoveGoalReachTest

Source/Runtime/Engine/Private/NavigationObjectBase.cpp, строка 233 · function

```
void ANavigationObjectBase::GetMoveGoalReachTest(const AActor * MovingActor,const FVector & MoveOffset,FVector & GoalOffset,float & GoalRadius,float & GoalHalfHeight) const
```

AST · строки 233–237

```
235 Записывает в GoalOffset значение FVector::ZeroVector
236 Вызывает GetSimpleCollisionCylinder(GoalRadius, GoalHalfHeight)
```

<a id="sym-1339458"></a>

## ABandwidthTestActor::ABandwidthTestActor

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 13 · function

```
ABandwidthTestActor::ABandwidthTestActor()
```

AST · строки 13–20

```
15 Записывает в bReplicates значение true
16 Записывает в bAlwaysRelevant значение true
17 Вызывает SetReplicatingMovement(false)
19 Записывает в NetDormancy значение DORM_Never
```

<a id="sym-1339459"></a>

## ABandwidthTestActor::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 22 · function

```
void ABandwidthTestActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 22–27

```
24 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
26 Вызывает DOREPLIFETIME(ABandwidthTestActor, BandwidthGenerator)
```

<a id="sym-1339460"></a>

## ABandwidthTestActor::StartGeneratingBandwidth

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 29 · function

```
void ABandwidthTestActor::StartGeneratingBandwidth(float BandwidthInKilobytesPerSec)
```

AST · строки 29–47

```
31 Если (BandwidthInKilobytesPerSec <= 0)
33   Вызывает StopGeneratingBandwidth()
34   Завершает вызов без значения
37 Объявляет — const float ServerTickRate = GEngine->GetMaxTickRate(0.0f, false);
38 Если (ServerTickRate <= 0.0f)
40   Завершает вызов без значения
43 Объявляет — const float KBPerTick = BandwidthInKilobytesPerSec / ServerTickRate;
45 Вызывает BandwidthGenerator.FillBufferForSize( FMath::TruncToInt(KBPerTick*1000.f) )
46 Записывает в BandwidthGenerator.SpikePeriodInSec значение 0.0
```

<a id="sym-1339461"></a>

## ABandwidthTestActor::StopGeneratingBandwidth

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 49 · function

```
void ABandwidthTestActor::StopGeneratingBandwidth()
```

AST · строки 49–53

```
51 Вызывает BandwidthGenerator.FillBufferForSize(0)
52 Записывает в BandwidthGenerator.SpikePeriodInSec значение 0.0
```

<a id="sym-1339462"></a>

## ABandwidthTestActor::StartBandwidthSpike

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 55 · function

```
void ABandwidthTestActor::StartBandwidthSpike(float SpikeInKilobytes,int32 PeriodInMS)
```

AST · строки 55–67

```
57 Если (SpikeInKilobytes > 0.0f && PeriodInMS > 0)
59   Вызывает BandwidthGenerator.FillBufferForSize(FMath::TruncToInt(SpikeInKilobytes*1000.f))
60   Записывает в BandwidthGenerator.SpikePeriodInSec значение PeriodInMS / 1000.0
61   Вызывает BandwidthGenerator.OnSpikePeriod()
63 Иначе
65   Вызывает StopGeneratingBandwidth()
```

<a id="sym-1339463"></a>

## FBandwidthTestGenerator::FillBufferForSize

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 71 · function

```
void FBandwidthTestGenerator::FillBufferForSize(int32 SizeInBytes)
```

AST · строки 71–104

```
73 Объявляет — const int32 NbOfBytes = SizeInBytes;
74 Объявляет — const int32 NbOfKilobytes = SizeInBytes / 1000;
75 Объявляет — const int32 SlackInBytes = SizeInBytes - (NbOfKilobytes * 1000);
77 Вызывает ReplicatedBuffers.SetNum(NbOfKilobytes)
79 Объявляет — auto FillWithRandomData = [](FBandwidthTestItem& ByteBuffer) { // Alloc with true random data to reduce Oodle compression for (uint8& ByteAlloc : ByteBuffer.Kilobyte) { ByteAlloc = (uint8)FMath::RandHelper(UINT8_MAX); } };
89 Объявляет — constexpr int32 BytesInArray = 1000;
90 Перебор — for(FBandwidthTestItem& Buffer : ReplicatedBuffers )
92   Вызывает Buffer.Kilobyte.Reset(BytesInArray)
93   Вызывает Buffer.Kilobyte.AddUninitialized(BytesInArray)
95   Вызывает FillWithRandomData(Buffer)
98 Если (SlackInBytes > 0)
100   Объявляет — FBandwidthTestItem& SlackBuffer = ReplicatedBuffers.AddDefaulted_GetRef();
101   Вызывает SlackBuffer.Kilobyte.AddUninitialized(SlackInBytes)
102   Вызывает FillWithRandomData(SlackBuffer)
```

<a id="sym-1339464"></a>

## FBandwidthTestGenerator::FillBufferForSize::__anon45f5cbbc0102

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 80 · function

```
FBandwidthTestGenerator::FillBufferForSize::__anon45f5cbbc0102(FBandwidthTestItem& ByteBuffer)
```

Лямбда AST · строки 80–86

```
79 Захват лямбды — []
82 Перебор — for (uint8& ByteAlloc : ByteBuffer.Kilobyte)
84   Записывает в ByteAlloc значение (uint8)FMath::RandHelper(UINT8_MAX)
```

<a id="sym-1339465"></a>

## FBandwidthTestGenerator::NetDeltaSerialize

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 106 · function

```
bool FBandwidthTestGenerator::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParams)
```

AST · строки 106–130

```
108 Если (DeltaParams.Writer)
111   Если (SpikePeriodInSec > 0.0)
113     Объявляет — const double CurrentSeconds = FPlatformTime::Seconds();
114     Если (CurrentSeconds < TimeForNextSpike)
116       Возвращает true
120     Вызывает OnSpikePeriod()
123   Перебор — for (FBandwidthTestItem& Buffer : ReplicatedBuffers)
125     Вызывает DeltaParams.Writer->Serialize(Buffer.Kilobyte.GetData(), Buffer.Kilobyte.GetTypeSize()*Buffer.Kilobyte.Num())
129 Возвращает true
```

<a id="sym-1339466"></a>

## FBandwidthTestGenerator::OnSpikePeriod

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 132 · function

```
void FBandwidthTestGenerator::OnSpikePeriod()
```

AST · строки 132–143

```
134 Если (SpikePeriodInSec > 0.0)
136   Объявляет — const double CurrentSeconds = FPlatformTime::Seconds();
137   Записывает в TimeForNextSpike значение CurrentSeconds + SpikePeriodInSec
139 Иначе
141   Записывает в TimeForNextSpike значение 0.0
```

<a id="sym-1339467"></a>

## __anon45f5cbbc0202

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 154 · function

```
__anon45f5cbbc0202(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 154–176

```
153 Захват лямбды — []
155 Если (Args.Num() < 1)
157   Вызывает UE_LOGF(LogConsoleResponse, Display, "Missing some parameters")
158   Завершает вызов без значения
161 Объявляет — float BandwidthInKilobytesPerSec(0);
162 Вызывает LexTryParseString<float>(BandwidthInKilobytesPerSec, *Args[0])
164 Объявляет — bool bActorExists(false);
165 Цикл — for (TActorIterator<ABandwidthTestActor> It(World); It; ++It)
167   Записывает в bActorExists значение true
168   Вызывает It->StartGeneratingBandwidth(BandwidthInKilobytesPerSec)
171 Если (!bActorExists)
173   Объявляет — ABandwidthTestActor* GeneratorActor = Cast<ABandwidthTestActor>(World->SpawnActor(ABandwidthTestActor::StaticClass()));
174   Вызывает GeneratorActor->StartGeneratingBandwidth(BandwidthInKilobytesPerSec)
```

<a id="sym-1339468"></a>

## __anon45f5cbbc0302

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 183 · function

```
__anon45f5cbbc0302(const TArray< FString >& Args, UWorld* World)
```

Лямбда AST · строки 183–208

```
182 Захват лямбды — []
184 Если (Args.Num() < 2)
186   Вызывает UE_LOGF(LogConsoleResponse, Display, "Missing some parameters")
187   Завершает вызов без значения
190 Объявляет — float SpikeInKilobytes(0);
191 Вызывает LexTryParseString<float>(SpikeInKilobytes, *Args[0])
193 Объявляет — int32 PeriodInMS(0);
194 Вызывает LexTryParseString<int32>(PeriodInMS, *Args[1])
196 Объявляет — bool bActorExists(false);
197 Цикл — for (TActorIterator<ABandwidthTestActor> It(World); It; ++It)
199   Записывает в bActorExists значение true
200   Вызывает It->StartBandwidthSpike(SpikeInKilobytes, PeriodInMS)
203 Если (!bActorExists)
205   Объявляет — ABandwidthTestActor* GeneratorActor = Cast<ABandwidthTestActor>(World->SpawnActor(ABandwidthTestActor::StaticClass()));
206   Вызывает GeneratorActor->StartBandwidthSpike(SpikeInKilobytes, PeriodInMS)
```

<a id="sym-1339469"></a>

## __anon45f5cbbc0402

Source/Runtime/Engine/Private/Net/BandwidthTestActor.cpp, строка 211 · function

```
__anon45f5cbbc0402(const TArray< FString >& Args, UWorld* World)
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — []
212 Объявляет — ABandwidthTestActor* GeneratorActor = Cast<ABandwidthTestActor>(World->SpawnActor(ABandwidthTestActor::StaticClass()));
213 Вызывает check(GeneratorActor)
```

<a id="sym-1339470"></a>

## UE::Net::FDefaultFaultHandler::InitFaultRecovery

Source/Runtime/Engine/Private/Net/DefaultFaultHandler.cpp, строка 17 · function

```
void UE::Net::FDefaultFaultHandler::InitFaultRecovery(FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

AST · строки 17–29

```
19 Если (FaultRecovery == nullptr)
21   Записывает в FaultRecovery значение InFaultRecovery
23   Если (FaultRecovery != nullptr)
25     Вызывает FaultRecovery->GetFaultManager().AddResultHandlerPtr(this)
26     Вызывает FaultRecovery->RegisterCounterCategory(ENetFaultCounterCategory::NetworkCorruption, ToInt(ENetFaultCounters::NetConnPacketFault))
```

<a id="sym-1339471"></a>

## UE::Net::FDefaultFaultHandler::HandleNetResult

Source/Runtime/Engine/Private/Net/DefaultFaultHandler.cpp, строка 31 · function

```
EHandleNetResult UE::Net::FDefaultFaultHandler::HandleNetResult(FNetResult && InResult)
```

AST · строки 31–80

```
33 Объявляет — EHandleNetResult ReturnVal = EHandleNetResult::Handled;
34 Объявляет — FNetCloseResult* CastedResult = Cast<ENetCloseResult>(&InResult);
35 Объявляет — ENetCloseResult Result = (CastedResult != nullptr ? CastedResult->GetResult() : ENetCloseResult::Unknown);
36 Объявляет — FEscalationCounter CounterIncrement;
37 Объявляет — ENetFaultCounters TrackedCounter = ENetFaultCounters::Max;
39 Выбор ветви — switch (Result)
42   Ветка ENetCloseResult::ZeroLastByte
43   Ветка ENetCloseResult::ZeroSize
44   Ветка ENetCloseResult::ReadHeaderFail
45   Ветка ENetCloseResult::ReadHeaderExtraFail
46   Ветка ENetCloseResult::BunchChannelNameFail
47   Ветка ENetCloseResult::BunchHeaderOverflow
48   Ветка ENetCloseResult::BunchDataOverflow
50     Записывает в TrackedCounter значение ENetFaultCounters::NetConnPacketFault
51     Операция — CounterIncrement.Counter++
53     Выходит из ближайшего цикла или switch — break;
57   Ветка default
59     Записывает в ReturnVal значение EHandleNetResult::NotHandled
61     Выходит из ближайшего цикла или switch — break;
66 Если (ReturnVal != EHandleNetResult::NotHandled)
68   Если (TrackedCounter != ENetFaultCounters::Max)
71     Объявляет — FEscalationCounter& FrameCounter = FaultRecovery->GetFrameCounter(ToInt(TrackedCounter));
73     Вызывает FrameCounter.AccumulateCounter(CounterIncrement)
75     Записывает в ReturnVal значение FaultRecovery->NotifyHandledFault(MoveTemp(InResult))
79 Возвращает ReturnVal
```

<a id="sym-1339472"></a>

## UDataStreamChannel::UDataStreamChannel

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 54 · function

```
UDataStreamChannel::UDataStreamChannel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–63

```
55 Инициализирует — : UChannel(ObjectInitializer) , WriteRecords(MaxPacketsInFlightCount) , bIsReadyToHandshake(0U) , bHandshakeSent(0U) , bHandshakeComplete(0U)
61 Записывает в ChName значение FName("DataStream")
62 Записывает в bSupportsParallelTick значение true
```

<a id="sym-1339473"></a>

## UDataStreamChannel::InitDataStreamManager

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 65 · function

```
void UDataStreamChannel::InitDataStreamManager()
```

AST · строки 65–82

```
67 Вызывает check(Connection)
69 Если (UReplicationSystem* ReplicationSystem = Connection->Driver->GetReplicationSystem())
71   Записывает в DataStreamManager значение NewObject<UDataStreamManager>()
74   Вызывает ReplicationSystem->InitDataStreamManager(Connection->GetConnectionHandle().GetParentConnectionId(), DataStreamManager)
76   Записывает в bIsReadyToHandshake значение 1U
78 Иначе
80   Записывает в bIsReadyToHandshake значение 0U
```

<a id="sym-1339474"></a>

## UDataStreamChannel::Init

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 84 · function

```
void UDataStreamChannel::Init(UNetConnection * InConnection,int32 InChIndex,EChannelCreateFlags CreateFlags)
```

AST · строки 84–88

```
86 Вызывает Super::Init(InConnection, InChIndex, CreateFlags)
87 Вызывает InitDataStreamManager()
```

<a id="sym-1339475"></a>

## UDataStreamChannel::ReInit

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 90 · function

```
void UDataStreamChannel::ReInit()
```

Передаёт управление InitDataStreamManager без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает InitDataStreamManager()
```

<a id="sym-1339476"></a>

## UDataStreamChannel::CleanUp

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 95 · function

```
bool UDataStreamChannel::CleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

AST · строки 95–107

```
97 Если (IsValid(DataStreamManager))
99   Вызывает DataStreamManager->Deinit()
100   Вызывает DataStreamManager->MarkAsGarbage()
101   Записывает в DataStreamManager значение nullptr
104 Вызывает WriteRecords.Reset()
106 Возвращает Super::CleanUp(bForDestroy, CloseReason)
```

<a id="sym-1339477"></a>

## UDataStreamChannel::ReceivedBunch

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 109 · function

```
void UDataStreamChannel::ReceivedBunch(FInBunch & Bunch)
```

AST с фрагментами · строки 109–173

```
111 Объявляет — using namespace UE::Net;
113 Вызывает IRIS_PROFILER_SCOPE(UDataStreamChannel_ReceivedBunch)
116 Если (!Bunch.GetNumBits())
118   Завершает вызов без значения
122 Если (Bunch.bPartial)
124   Вызывает Bunch.SetAtEnd()
125   Вызывает Bunch.SetError()
126   Завершает вызов без значения
129 Объявляет — FNetBitStreamReader BitReader;
130 Вызывает BitReader.InitBits(Bunch.GetData(), Bunch.GetNumBits())
131 Вызывает BitReader.Seek(Bunch.GetPosBits())
133 Объявляет — FNetSerializationContext SerializationContext(&BitReader);
134 Вызывает SerializationContext.SetPacketId(Connection->InPacketId)
137 Вызывает SerializationContext.SetTraceCollector(Connection->GetInTraceCollector())
139 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
140   Если (Connection->Driver->ShouldReplicateTransactionally())
142     Вызывает UE::RemoteExecutor::ExecuteTransactional(UE::Net::Private::ReceivedBunchTransactionName, [this, &SerializationContext]() { DataStreamManager->ReadData(SerializationContext); })
147   Фрагмент с неоднозначным синтаксисом — else
150 Вызывает DataStreamManager->ReadData(SerializationContext)
154 Вызывает Bunch.SetAtEnd()
157 Если (SerializationContext.HasErrorOrOverflow())
159   Если (SerializationContext.GetErrorHandleContext().IsValid())
161     Объявляет — TNetResult<ENetCloseResult> NetResult(ENetCloseResult::IrisNetRefHandleError, FString::Printf(TEXT("IrisNetRefHandleError=%s"), *SerializationContext.GetErrorHandleContext().ToString()));
162     Вызывает AddToChainResultPtr(Bunch.ExtendedError, MoveTemp(NetResult))
164     Объявляет — UEngineReplicationBridge* ActorBridge = FReplicationSystemUtil::GetActorReplicationBridge(Connection);
165     Если (ActorBridge)
167       Вызывает ActorBridge->SendErrorWithNetRefHandle(UE::Net::ENetRefHandleError::BitstreamCorrupted, SerializationContext.GetErrorHandleContext(), Connection->GetConnectionHandle().GetParentConnectionId())
170   Вызывает Bunch.SetError()
```

<a id="sym-1339478"></a>

## UDataStreamChannel::ReceivedBunch::__anonb518c1d00102

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 143 · function

```
UDataStreamChannel::ReceivedBunch::__anonb518c1d00102()
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [this, &SerializationContext]
144 Вызывает DataStreamManager->ReadData(SerializationContext)
```

<a id="sym-1339479"></a>

## UDataStreamChannel::SendOpenBunch

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 175 · function

```
void UDataStreamChannel::SendOpenBunch()
```

AST · строки 175–200

```
179 Если (!bHandshakeSent && NumOutRec == 0)
182   Объявляет — constexpr int64 MaxBunchBits = 8;
183   Объявляет — FOutBunch OutBunch(MaxBunchBits);
184   Записывает в OutBunch.ChName значение this->ChName
185   Записывает в OutBunch.ChIndex значение this->ChIndex
186   Записывает в OutBunch.Channel значение this
187   Записывает в OutBunch.Next значение nullptr
189   Записывает в OutBunch.bReliable значение true
191   Объявляет — constexpr bool bAllowMerging = false;
192   Объявляет — const FPacketIdRange PacketIds = SendBunch(&OutBunch, bAllowMerging);
194   Если (PacketIds.First != INDEX_NONE)
196     Записывает в bHandshakeSent значение 1U
```

<a id="sym-1339480"></a>

## UDataStreamChannel::PostTickDispatch

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 202 · function

```
void UDataStreamChannel::PostTickDispatch()
```

AST · строки 202–231

```
204 Объявляет — using namespace UE::Net;
206 Если (!Connection->Driver->IsUsingIrisReplication() || !bHandshakeComplete)
208   Завершает вызов без значения
211 Если (IsPacketWindowFull() || !Connection->HasReceivedClientPacket() || (Connection->Handler != nullptr && !Connection->Handler->IsFullyInitialized()))
213   Завершает вызов без значения
217 Если (!IsNetReady())
219   Завершает вызов без значения
222 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
223   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UDataStreamChannel_PostTickDispatch_Write)
226 Вызывает IRIS_PROFILER_SCOPE(UDataStreamChannel_PostTickDispatch)
227 Вызывает LLM_SCOPE_BYTAG(Iris)
229 Вызывает WriteData(EDataStreamWriteMode::PostTickDispatch)
```

<a id="sym-1339481"></a>

## UDataStreamChannel::Tick

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 233 · function

```
void UDataStreamChannel::Tick()
```

AST · строки 233–282

```
235 Объявляет — using namespace UE::Net;
237 Если (!Connection->Driver->IsUsingIrisReplication() || !bIsReadyToHandshake)
239   Завершает вызов без значения
242 Если (IsPacketWindowFull() || !Connection->HasReceivedClientPacket() || (Connection->Handler != nullptr && !Connection->Handler->IsFullyInitialized()))
244   Завершает вызов без значения
248 Если (!IsNetReady())
250   Завершает вызов без значения
254 Если (!bHandshakeComplete)
256   Вызывает SendOpenBunch()
257   Завершает вызов без значения
260 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
261   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UDataStreamChannel_Tick_Write)
264 Вызывает IRIS_PROFILER_SCOPE(UDataStreamChannel_Tick)
265 Вызывает LLM_SCOPE_BYTAG(Iris)
267 Объявляет — const bool bWroteData = WriteData(EDataStreamWriteMode::Full);
269 Ветка препроцессора — #if UE_NET_IRIS_ALLOW_DEBUG_DATA
271   Если (DataStreamManager->HasDebugDataToSend() && !IsPacketWindowFull())
274     Если (bWroteData)
276       Вызывает IRIS_PROFILER_SCOPE(UDataStreamChannel_FlushNet)
277       Вызывает Connection->FlushNet()
279     Вызывает WriteData(EDataStreamWriteMode::DebugData)
```

<a id="sym-1339482"></a>

## UDataStreamChannel::WriteData

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 284 · function

```
bool UDataStreamChannel::WriteData(UE::Net::EDataStreamWriteMode WriteMode)
```

AST · строки 284–475

```
286 Объявляет — using namespace UE::Net;
289 Объявляет — const uint32 MaxBitCount = uint32(Connection->GetMaxSingleBunchSizeBits());
290 Объявляет — const uint32 MaxBytes = FPlatformMath::Min((MaxBitCount/32U)*4U, (uint32)sizeof(BitStreamBuffer));
291 Объявляет — const int64 MaxBunchBits = MaxBytes*8;
294 Объявляет — UDataStream::FBeginWriteParameters BeginWriteParams { .WriteMode = WriteMode, };
299 Объявляет — const SIZE_T RecordCount = WriteRecords.Count();
301 Если (WriteMode == EDataStreamWriteMode::Full)
303   Объявляет — int32 CurrentQueuedBits = Connection->QueuedBits + Connection->SendBuffer.GetNumBits();
306   Если (CurrentQueuedBits < 0)
308     Объявляет — const int32 MaxAllowedPackets = FMath::Min((-CurrentQueuedBits) / MaxBunchBits, UE::Net::Private::GReplicationWriterMaxAllowedPacketsIfNotHugeObject);
310     Записывает в BeginWriteParams.MaxPackets значение (uint32)FMath::Max(MaxAllowedPackets, 1)
313   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
314     Если (NetConnectionHelper::HasDisabledBandwidthThrottling())
316       Записывает в BeginWriteParams.MaxPackets значение 0U
320 Иначе
323   Записывает в BeginWriteParams.MaxPackets значение 1U
326 Вызывает check(Connection)
327 Объявляет — UNetDriver* ConnDriver = Connection->GetDriver();
328 Объявляет — UReplicationSystem* RepSystem = ConnDriver ? ConnDriver->GetReplicationSystem() : nullptr;
329 Вызывает ensure(RepSystem)
332 Объявляет — UE::Net::FScopedNetStatsContext ScopedNetStatsContext(RepSystem);
335 Объявляет — bool bNeedsPreSendFlush = Connection->SendBuffer.GetNumBits() > MAX_PACKET_HEADER_BITS;
337 Объявляет — auto WriteDataFunction = [this, &bNeedsPreSendFlush, &BeginWriteParams, MaxBunchBits, MaxBytes, &ScopedNetStatsContext]() -> UDataStream::EWriteResult { if (bNeedsPreSendFlush) { IRIS_PROFILER_SCOPE(UDataStreamChannel_PreSendBunchAndFlushNet); Connection->FlushNet(); bNeedsPreSendFlush = false; } // Make sure that packet header is written first to ensure that trace data is updated correctly if (Connection->SendBuffer.GetNumBits() == 0U) { Connection->WriteBitsToSendBuffer(nullptr, 0); } FNetBitStreamWriter BitWriter; BitWriter.InitBytes(BitStreamBuffer, MaxBytes); FNetSerializationContext SerializationContext(&BitWriter); SerializationContext.SetPacketId(Connection->OutPacketId); SerializationContext.SetNetStatsContext(ScopedNetStatsContext.GetRawPtr()); #if UE_NET_TRACE_ENABLED // For Iris we can use the connection trace collector as long as we make sure that the packet is prepared FNetTraceCollector* Collector = Connection->GetOutTraceCollector(); SerializationContext.SetTraceCollector(Collector); UE_NET_TRACE_BEGIN_BUNCH(Collector); #endif const FDataStreamRecord* Record = nullptr; const UDataStream::EWriteResult WriteResult = DataStreamManager->WriteData(SerializationContext, Record); if (WriteResult == UDataStream::EWriteResult::NoData || SerializationContext.HasError()) { IRIS_PROFILER_SCOPE(UDataStreamChannel_NoDataSent); // Do not report the bunch UE_NET_TRACE_DISCARD_BUNCH(Collector); if (SerializationContext.HasError()) { FString ErrorMsg = NSLOCTEXT("NetworkErrors", "DataStreamChannelWriteData", "DataStreamChannel failed to write data.").ToString(); Connection->SendCloseReason(ENetCloseResult::HostClosedConnection); FNetControlMessage<NMT_Failure>::Send(Connection, ErrorMsg); Connection->FlushNet(true); Connection->Close(ENetCloseResult::HostClosedConnection); } return UDataStream::EWriteResult::NoData; } // Flush bitstream BitWriter.CommitWrites(); IRIS_PROFILER_SCOPE(UDataStreamChannel_SendBunchAndFlushNet); FOutBunch OutBunch(MaxBunchBits); #if UE_NET_TRACE_ENABLED SetTraceCollector(OutBunch, Collector); #endif OutBunch.ChName = this->ChName; OutBunch.ChIndex = this->ChIndex; OutBunch.Channel = this; OutBunch.Next = nullptr; // Unreliable bunches will be dropped on the receiving side unless the channel is open. OutBunch.bReliable = !OpenAcked; OutBunch.SerializeBits(BitStreamBuffer, BitWriter.GetPosBits()); const int32 PreSendBunchQueuedBits = Connection->QueuedBits + Connection->SendBuffer.GetNumBits(); constexpr bool bAllowMerging = false; const FPacketIdRange PacketIds = SendBunch(&OutBunch, bAllowMerging); // Ugly trick to allow DebugData to not count towards bandwidth limit if (BeginWriteParams.WriteMode == EDataStreamWriteMode::DebugData) { Connection->QueuedBits = PreSendBunchQueuedBits - Connection->SendBuffer.GetNumBits(); } #if UE_NET_TRACE_ENABLED // Since we steal the connection collector, we need to clear it out before the bunch goes out of scope SetTraceCollector(OutBunch, nullptr); #endif if (PacketIds.First == INDEX_NONE) { // Something went wrong. check(PacketIds.First != INDEX_NONE); return UDataStream::EWriteResult::NoData; } FDataStreamChannelRecord ChannelRecord; ChannelRecord.Record = Record; ChannelRecord.PacketId = PacketIds.First; WriteRecords.Enqueue(ChannelRecord); // If we are allowed to write more data, we need to flush bNeedsPreSendFlush = true; return WriteResult; };
441 Если (DataStreamManager->BeginWrite(BeginWriteParams) == UDataStream::EWriteResult::NoData)
443   Возвращает false
446 Объявляет — bool bContinueWriting = false;
447 Тело цикла — do
450   Объявляет — const UDataStream::EWriteResult Result = WriteDataFunction();
452   Если (Result == UDataStream::EWriteResult::HasMoreData && IsNetReady() && !IsPacketWindowFull())
454     Записывает в bContinueWriting значение true
456   Иначе
458     Записывает в bContinueWriting значение false
447 Условие продолжения — (bContinueWriting)
465 Вызывает DataStreamManager->EndWrite()
468 Если (WriteMode == EDataStreamWriteMode::PostTickDispatch && bNeedsPreSendFlush)
470   Вызывает IRIS_PROFILER_SCOPE(UDataStreamChannel_FlushNet)
471   Вызывает Connection->FlushNet()
474 Возвращает WriteRecords.Count() != RecordCount
```

<a id="sym-1339483"></a>

## UDataStreamChannel::WriteData::__anonb518c1d00202

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 338 · function

```
UDataStream::EWriteResult UDataStreamChannel::WriteData::__anonb518c1d00202()
```

Лямбда AST · строки 338–438

```
337 Захват лямбды — [this, &bNeedsPreSendFlush, &BeginWriteParams, MaxBunchBits, MaxBytes, &ScopedNetStatsContext]
339 Если (bNeedsPreSendFlush)
341   Вызывает IRIS_PROFILER_SCOPE(UDataStreamChannel_PreSendBunchAndFlushNet)
342   Вызывает Connection->FlushNet()
343   Записывает в bNeedsPreSendFlush значение false
347 Если (Connection->SendBuffer.GetNumBits() == 0U)
349   Вызывает Connection->WriteBitsToSendBuffer(nullptr, 0)
352 Объявляет — FNetBitStreamWriter BitWriter;
353 Вызывает BitWriter.InitBytes(BitStreamBuffer, MaxBytes)
355 Объявляет — FNetSerializationContext SerializationContext(&BitWriter);
356 Вызывает SerializationContext.SetPacketId(Connection->OutPacketId)
357 Вызывает SerializationContext.SetNetStatsContext(ScopedNetStatsContext.GetRawPtr())
360 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
362   Объявляет — FNetTraceCollector* Collector = Connection->GetOutTraceCollector();
363   Вызывает SerializationContext.SetTraceCollector(Collector)
364   Вызывает UE_NET_TRACE_BEGIN_BUNCH(Collector)
367 Объявляет — const FDataStreamRecord* Record = nullptr;
368 Объявляет — const UDataStream::EWriteResult WriteResult = DataStreamManager->WriteData(SerializationContext, Record);
370 Если (WriteResult == UDataStream::EWriteResult::NoData || SerializationContext.HasError())
372   Вызывает IRIS_PROFILER_SCOPE(UDataStreamChannel_NoDataSent)
374   Вызывает UE_NET_TRACE_DISCARD_BUNCH(Collector)
376   Если (SerializationContext.HasError())
378     Объявляет — FString ErrorMsg = NSLOCTEXT("NetworkErrors", "DataStreamChannelWriteData", "DataStreamChannel failed to write data.").ToString();
379     Вызывает Connection->SendCloseReason(ENetCloseResult::HostClosedConnection)
380     Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, ErrorMsg)
381     Вызывает Connection->FlushNet(true)
382     Вызывает Connection->Close(ENetCloseResult::HostClosedConnection)
385   Возвращает UDataStream::EWriteResult::NoData
389 Вызывает BitWriter.CommitWrites()
391 Вызывает IRIS_PROFILER_SCOPE(UDataStreamChannel_SendBunchAndFlushNet)
393 Объявляет — FOutBunch OutBunch(MaxBunchBits);
394 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
395   Вызывает SetTraceCollector(OutBunch, Collector)
397 Записывает в OutBunch.ChName значение this->ChName
398 Записывает в OutBunch.ChIndex значение this->ChIndex
399 Записывает в OutBunch.Channel значение this
400 Записывает в OutBunch.Next значение nullptr
402 Записывает в OutBunch.bReliable значение !OpenAcked
403 Вызывает OutBunch.SerializeBits(BitStreamBuffer, BitWriter.GetPosBits())
405 Объявляет — const int32 PreSendBunchQueuedBits = Connection->QueuedBits + Connection->SendBuffer.GetNumBits();
407 Объявляет — constexpr bool bAllowMerging = false;
408 Объявляет — const FPacketIdRange PacketIds = SendBunch(&OutBunch, bAllowMerging);
411 Если (BeginWriteParams.WriteMode == EDataStreamWriteMode::DebugData)
413   Записывает в Connection->QueuedBits значение PreSendBunchQueuedBits - Connection->SendBuffer.GetNumBits()
416 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
418   Вызывает SetTraceCollector(OutBunch, nullptr)
421 Если (PacketIds.First == INDEX_NONE)
424   Вызывает check(PacketIds.First != INDEX_NONE)
425   Возвращает UDataStream::EWriteResult::NoData
428 Объявляет — FDataStreamChannelRecord ChannelRecord;
429 Записывает в ChannelRecord.Record значение Record
430 Записывает в ChannelRecord.PacketId значение PacketIds.First
432 Вызывает WriteRecords.Enqueue(ChannelRecord)
435 Записывает в bNeedsPreSendFlush значение true
437 Возвращает WriteResult
```

<a id="sym-1339484"></a>

## UDataStreamChannel::CanStopTicking

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 477 · function

```
bool UDataStreamChannel::CanStopTicking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 477–480

```
479 Возвращает false
```

<a id="sym-1339485"></a>

## UDataStreamChannel::Describe

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 482 · function

```
FString UDataStreamChannel::Describe()
```

AST · строки 482–485

```
484 Возвращает FString("DataStream: ") + UChannel::Describe()
```

<a id="sym-1339486"></a>

## UDataStreamChannel::ReceivedAck

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 487 · function

```
void UDataStreamChannel::ReceivedAck(int32 PacketId)
```

AST · строки 487–506

```
490 Если (!bHandshakeComplete)
492   Если (bHandshakeSent)
494     Записывает в bHandshakeComplete значение 1U
496   Завершает вызов без значения
499 Объявляет — const FDataStreamChannelRecord& ChannelRecord = WriteRecords.Peek();
500 Если (ensureMsgf((uint32)PacketId == ChannelRecord.PacketId, TEXT("PacketId %d != ChannelRecord.PacketId %d, WriteRecords.Num %d"), PacketId, ChannelRecord.PacketId, (int32)WriteRecords.Count()))
502   Вызывает DataStreamManager->ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus::Delivered, static_cast<const FDataStreamRecord*>(ChannelRecord.Record))
503   Вызывает WriteRecords.Pop()
```

<a id="sym-1339487"></a>

## UDataStreamChannel::ReceivedNak

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 508 · function

```
void UDataStreamChannel::ReceivedNak(int32 PacketId)
```

AST · строки 508–526

```
511 Если (!bHandshakeComplete)
514   Вызывает Super::ReceivedNak(PacketId)
515   Завершает вызов без значения
518 Объявляет — const FDataStreamChannelRecord& ChannelRecord = WriteRecords.Peek();
520 Если (ensureMsgf((uint32)PacketId == ChannelRecord.PacketId, TEXT("PacketId %d != ChannelRecord.PacketId %d, WriteRecords.Num %d"), PacketId, ChannelRecord.PacketId, (int32)WriteRecords.Count()))
522   Вызывает DataStreamManager->ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus::Lost, static_cast<const FDataStreamRecord*>(ChannelRecord.Record))
523   Вызывает WriteRecords.Pop()
```

<a id="sym-1339488"></a>

## UDataStreamChannel::IsPacketWindowFull

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 529 · function

```
bool UDataStreamChannel::IsPacketWindowFull() const
```

AST · строки 529–539

```
531 Объявляет — const uint32 IrisPacketSequenceSafetyMarginUnsigned = static_cast<uint32>(FPlatformMath::Max(0, UE::Net::Private::IrisPacketSequenceSafetyMargin));
532 Если (Connection->IsPacketSequenceWindowFull(IrisPacketSequenceSafetyMarginUnsigned))
534   Вызывает UE_LOGF(LogIris, Verbose, "Packet window full.")
535   Возвращает true
538 Возвращает WriteRecords.Count() >= WriteRecords.AllocatedCapacity()
```

<a id="sym-1339489"></a>

## UDataStreamChannel::AddReferencedObjects

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 541 · function

```
void UDataStreamChannel::AddReferencedObjects(UObject * Object,FReferenceCollector & Collector)
```

AST · строки 541–550

```
543 Объявляет — UDataStreamChannel* Channel = CastChecked<UDataStreamChannel>(Object);
544 Если (Channel->DataStreamManager)
546   Вызывает Collector.AddReferencedObject(Channel->DataStreamManager)
549 Вызывает Super::AddReferencedObjects(Channel, Collector)
```

<a id="sym-1339490"></a>

## UDataStreamChannel::AppendExportBunches

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 552 · function

```
void UDataStreamChannel::AppendExportBunches(TArray<FOutBunch * > & OutExportBunches)
```

AST · строки 552–554

```
553 Пустое тело функции.
```

<a id="sym-1339491"></a>

## UDataStreamChannel::GetAdditionalRequiredBunches

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 556 · function

```
TArray<FOutBunch * > UDataStreamChannel::GetAdditionalRequiredBunches(const FOutBunch & OutgoingBunch,EChannelGetAdditionalRequiredBunchesFlags Flags)
```

AST · строки 556–560

```
559 Возвращает TArray<FOutBunch*>{}
```

<a id="sym-1339492"></a>

## UDataStreamChannel::AppendMustBeMappedGuids

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 562 · function

```
void UDataStreamChannel::AppendMustBeMappedGuids(FOutBunch * Bunch)
```

AST · строки 562–564

```
563 Пустое тело функции.
```

<a id="sym-1339493"></a>

## UDataStreamChannel::HasAcknowledgedAllReliableData

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.cpp, строка 566 · function

```
bool UDataStreamChannel::HasAcknowledgedAllReliableData() const
```

AST · строки 566–574

```
568 Если (DataStreamManager)
570   Возвращает DataStreamManager->HasAcknowledgedAllReliableData()
573 Возвращает true
```

<a id="sym-1339494"></a>

## UDataStreamChannel::UDataStreamChannel

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 25 · prototype

```
UDataStreamChannel::UDataStreamChannel(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339472)

<a id="sym-1339495"></a>

## UDataStreamChannel::PostTickDispatch

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 29 · prototype

```
void UDataStreamChannel::PostTickDispatch()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339480)

Комментарий исходника

```
Invoked from NetDriver::PostTickDispatch if we have any data that should be written from PostTickDispatch
```

<a id="sym-1339496"></a>

## UDataStreamChannel::AddReferencedObjects

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 32 · prototype

```
void UDataStreamChannel::AddReferencedObjects(UObject * Object,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339489)

<a id="sym-1339497"></a>

## UDataStreamChannel::Init

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 35 · prototype

```
void UDataStreamChannel::Init(UNetConnection * InConnection,int32 InChIndex,EChannelCreateFlags CreateFlags)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339474)

Комментарий исходника

```
UChannel interface
```

<a id="sym-1339498"></a>

## UDataStreamChannel::ReInit

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 36 · prototype

```
void UDataStreamChannel::ReInit()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339475)

<a id="sym-1339499"></a>

## UDataStreamChannel::CleanUp

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 37 · prototype

```
bool UDataStreamChannel::CleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339476)

<a id="sym-1339500"></a>

## UDataStreamChannel::ReceivedBunch

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 42 · prototype

```
void UDataStreamChannel::ReceivedBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339477)

Комментарий исходника

```
Processes the in bound bunch to extract the data streams
```

<a id="sym-1339501"></a>

## UDataStreamChannel::Tick

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 44 · prototype

```
void UDataStreamChannel::Tick()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339481)

<a id="sym-1339502"></a>

## UDataStreamChannel::CanStopTicking

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 47 · prototype

```
bool UDataStreamChannel::CanStopTicking() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339484)

Комментарий исходника

```
Always ticks
```

<a id="sym-1339503"></a>

## UDataStreamChannel::Describe

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 50 · prototype

```
FString UDataStreamChannel::Describe()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339485)

Комментарий исходника

```
Human readable information about the channel
```

<a id="sym-1339504"></a>

## UDataStreamChannel::AppendExportBunches

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 53 · prototype

```
void UDataStreamChannel::AppendExportBunches(TArray<FOutBunch * > & OutExportBunches)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339490)

Комментарий исходника

```
We do not want to append orphaned exportbunches from other channels
```

<a id="sym-1339505"></a>

## UDataStreamChannel::GetAdditionalRequiredBunches

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 54 · prototype

```
TArray<FOutBunch * > UDataStreamChannel::GetAdditionalRequiredBunches(const FOutBunch & OutgoingBunch,EChannelGetAdditionalRequiredBunchesFlags Flags)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339491)

<a id="sym-1339506"></a>

## UDataStreamChannel::AppendMustBeMappedGuids

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 56 · prototype

```
void UDataStreamChannel::AppendMustBeMappedGuids(FOutBunch * Bunch)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339492)

<a id="sym-1339507"></a>

## UDataStreamChannel::ReceivedAck

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 60 · prototype

```
void UDataStreamChannel::ReceivedAck(int32 PacketId)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339486)

Комментарий исходника

```
Packet delivery status handling
```

<a id="sym-1339508"></a>

## UDataStreamChannel::ReceivedNak

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 61 · prototype

```
void UDataStreamChannel::ReceivedNak(int32 PacketId)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339487)

<a id="sym-1339509"></a>

## UDataStreamChannel::HasAcknowledgedAllReliableData

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 63 · prototype

```
bool UDataStreamChannel::HasAcknowledgedAllReliableData() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339493)

<a id="sym-1339510"></a>

## UDataStreamChannel::InitDataStreamManager

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 66 · prototype

```
void UDataStreamChannel::InitDataStreamManager()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339473)

<a id="sym-1339511"></a>

## UDataStreamChannel::IsPacketWindowFull

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 80 · prototype

```
bool UDataStreamChannel::IsPacketWindowFull() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339488)

<a id="sym-1339512"></a>

## UDataStreamChannel::DiscardAllRecords

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 81 · prototype

```
void UDataStreamChannel::DiscardAllRecords()
```

Реализация для этой записи пока не установлена.

<a id="sym-1339513"></a>

## UDataStreamChannel::SendOpenBunch

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 83 · prototype

```
void UDataStreamChannel::SendOpenBunch()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339479)

<a id="sym-1339514"></a>

## UDataStreamChannel::WriteData

Source/Runtime/Engine/Private/Net/Experimental/Iris/DataStreamChannel.h, строка 85 · prototype

```
bool UDataStreamChannel::WriteData(UE::Net::EDataStreamWriteMode WriteMode)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339482)

<a id="sym-1339515"></a>

## UE::Net::Private::IsActorValidForIrisReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 106 · function

```
bool UE::Net::Private::IsActorValidForIrisReplication(const AActor * Actor)
```

AST · строки 106–109

```
108 Возвращает IsValid(Actor) && !Actor->IsActorBeingDestroyed() && !Actor->IsUnreachable()
```

<a id="sym-1339516"></a>

## UE::Net::Private::ActorReplicationBridgePreUpdateFunction

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 111 · function

```
void UE::Net::Private::ActorReplicationBridgePreUpdateFunction(TArrayView<UObject * > Instances,const UObjectReplicationBridge * Bridge)
```

AST · строки 111–128

```
113 Объявляет — const UEngineReplicationBridge* EngineReplicationBridge = CastChecked<const UEngineReplicationBridge>(Bridge);
114 Если (!EngineReplicationBridge->AllowExecutePreReplication())
116   Завершает вызов без значения
119 Объявляет — UNetDriver* NetDriver = EngineReplicationBridge->GetNetDriver();
120 Перебор — for (UObject* Instance : Instances)
122   Объявляет — AActor* Actor = CastChecked<AActor>(Instance);
123   Если (IsActorValidForIrisReplication(Actor))
125     Вызывает Actor->CallPreReplication(NetDriver)
```

<a id="sym-1339517"></a>

## UE::Net::Private::ShouldIncludeRootObjectInLevelGroups

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 130 · function

```
bool UE::Net::Private::ShouldIncludeRootObjectInLevelGroups(const UObject * RootObject)
```

AST · строки 130–135

```
134 Возвращает !RootObject->IsA<APlayerController>()
```

<a id="sym-1339518"></a>

## UE::Net::LexToString

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 142 · function

```
const TCHAR * UE::Net::LexToString(UE::Net::EStopReplicatingReason Reason)
```

AST · строки 142–172

```
144 Объявляет — using namespace UE::Net;
145 Выбор ветви — switch (Reason)
147   Ветка EStopReplicatingReason::Destroyed
149     Возвращает TEXT("Destroyed")
151   Ветка EStopReplicatingReason::LevelTransition
153     Возвращает TEXT("LevelTransition")
155   Ветка EStopReplicatingReason::EndPlayInEditor
157     Возвращает TEXT("EndPlayInEditor")
159   Ветка EStopReplicatingReason::RemovedFromWorld
161     Возвращает TEXT("RemovedFromWorld")
163   Ветка EStopReplicatingReason::Quit
165     Возвращает TEXT("Quit")
167   Ветка default
169     Возвращает TEXT("Invalid")
```

<a id="sym-1339519"></a>

## FStopReplicatingActorParams::FStopReplicatingActorParams

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 176 · function

```
FStopReplicatingActorParams::FStopReplicatingActorParams(EEndPlayReason::Type InEndPlayReason)
```

AST · строки 176–215

```
178 Объявляет — using namespace UE::Net;
180 Записывает в EndPlayReason значение InEndPlayReason
182 Выбор ветви — switch (EndPlayReason)
184   Ветка EEndPlayReason::Type::Destroyed
186     Записывает в StopReplicatingReason значение EStopReplicatingReason::Destroyed
187     Выходит из ближайшего цикла или switch — break;
189   Ветка EEndPlayReason::Type::LevelTransition
191     Записывает в StopReplicatingReason значение EStopReplicatingReason::LevelTransition
192     Выходит из ближайшего цикла или switch — break;
194   Ветка EEndPlayReason::Type::EndPlayInEditor
196     Записывает в StopReplicatingReason значение EStopReplicatingReason::EndPlayInEditor
197     Выходит из ближайшего цикла или switch — break;
199   Ветка EEndPlayReason::Type::RemovedFromWorld
201     Записывает в StopReplicatingReason значение EStopReplicatingReason::RemovedFromWorld
202     Выходит из ближайшего цикла или switch — break;
204   Ветка EEndPlayReason::Type::Quit
206     Записывает в StopReplicatingReason значение EStopReplicatingReason::Quit
207     Выходит из ближайшего цикла или switch — break;
209   Ветка default
211     Вызывает check(false)
212     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1339520"></a>

## UEngineReplicationBridge::UEngineReplicationBridge

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 217 · function

```
UEngineReplicationBridge::UEngineReplicationBridge()
```

AST · строки 217–226

```
218 Инициализирует — : UObjectReplicationBridge() , ActorFactoryId(UE::Net::InvalidNetObjectFactoryId) , SubObjectFactoryId(UE::Net::InvalidNetObjectFactoryId)
222 Вызывает SetInstancePreUpdateFunction(UE::Net::Private::ActorReplicationBridgePreUpdateFunction)
224 Записывает в ActorFactoryName значение UNetActorFactory::GetFactoryName()
225 Записывает в SubObjectFactoryName значение UNetSubObjectFactory::GetFactoryName()
```

<a id="sym-1339521"></a>

## UEngineReplicationBridge::Initialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 228 · function

```
void UEngineReplicationBridge::Initialize(UReplicationSystem * InReplicationSystem)
```

AST · строки 228–283

```
230 Объявляет — using namespace UE::Net;
232 Вызывает Super::Initialize(InReplicationSystem)
234 Вызывает ensureMsgf(GDefaultUseSubObjectReplicationList, TEXT("Iris requires replicated actors to use registered subobjectslists. Add \n[SystemSettings]\nnet.SubObjects.DefaultUseSubObjectReplicationList=1\n to your DefaultEngine.ini"))
236 Записывает в ActorFactoryId значение FNetObjectFactoryRegistry::GetFactoryIdFromName(ActorFactoryName)
237 Вызывает checkf(ActorFactoryId != InvalidNetObjectFactoryId, TEXT("UNetActorFactory with name %s was not registered"), ToCStr(ActorFactoryName.ToString()))
239 Записывает в SubObjectFactoryId значение FNetObjectFactoryRegistry::GetFactoryIdFromName(SubObjectFactoryName)
240 Вызывает checkf(SubObjectFactoryId != InvalidNetObjectFactoryId, TEXT("UNetSubObjectFactory with name %s was not registered"), ToCStr(SubObjectFactoryName.ToString()))
243 Объявляет — auto ShouldSpatialize = [](const UClass* Class) { if (AActor* CDO = Cast<AActor>(Class->GetDefaultObject())) { return !(CDO->bAlwaysRelevant || CDO->bOnlyRelevantToOwner || CDO->bNetUseOwnerRelevancy); } return false; };
253 Вызывает SetShouldUseDefaultSpatialFilterFunction(ShouldSpatialize)
257 Объявляет — auto ClassesAreRelevantEqual = [](const UClass* Class, const UClass* Subclass) { const AActor* CDO = Cast<AActor>(Class->GetDefaultObject()); const AActor* SubCDO = Cast<AActor>(Subclass->GetDefaultObject()); // Same CDO (nullptr)? if (CDO == SubCDO) { return true; } if (CDO == nullptr || SubCDO == nullptr) { return false; } { return CDO->bAlwaysRelevant == SubCDO->bAlwaysRelevant && CDO->bOnlyRelevantToOwner == SubCDO->bOnlyRelevantToOwner && CDO->bNetUseOwnerRelevancy == SubCDO->bNetUseOwnerRelevancy; } };
279 Вызывает SetShouldSubclassUseSameFilterFunction(ClassesAreRelevantEqual)
282 Записывает в ObjectReferencePackageMap значение NewObject<UIrisObjectReferencePackageMap>()
```

<a id="sym-1339522"></a>

## UEngineReplicationBridge::Initialize::__anon463854bf0102

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 244 · function

```
UEngineReplicationBridge::Initialize::__anon463854bf0102(const UClass* Class)
```

Лямбда AST · строки 244–251

```
243 Захват лямбды — []
245 Если (AActor* CDO = Cast<AActor>(Class->GetDefaultObject()))
247   Возвращает !(CDO->bAlwaysRelevant || CDO->bOnlyRelevantToOwner || CDO->bNetUseOwnerRelevancy)
250 Возвращает false
```

<a id="sym-1339523"></a>

## UEngineReplicationBridge::Initialize::__anon463854bf0202

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 258 · function

```
UEngineReplicationBridge::Initialize::__anon463854bf0202(const UClass* Class, const UClass* Subclass)
```

Лямбда AST · строки 258–277

```
257 Захват лямбды — []
259 Объявляет — const AActor* CDO = Cast<AActor>(Class->GetDefaultObject());
260 Объявляет — const AActor* SubCDO = Cast<AActor>(Subclass->GetDefaultObject());
262 Если (CDO == SubCDO)
264   Возвращает true
267 Если (CDO == nullptr || SubCDO == nullptr)
269   Возвращает false
273 Возвращает CDO->bAlwaysRelevant == SubCDO->bAlwaysRelevant && CDO->bOnlyRelevantToOwner == SubCDO->bOnlyRelevantToOwner && CDO->bNetUseOwnerRelevancy == SubCDO->bNetUseOwnerRelevancy
```

<a id="sym-1339524"></a>

## UEngineReplicationBridge::~UEngineReplicationBridge

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 285 · function

```
UEngineReplicationBridge::~UEngineReplicationBridge()
```

AST · строки 285–287

```
286 Пустое тело функции.
```

<a id="sym-1339525"></a>

## UEngineReplicationBridge::Deinitialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 289 · function

```
void UEngineReplicationBridge::Deinitialize()
```

AST · строки 289–302

```
291 Если (NetDriver)
293   Вызывает NetDriver->OnNetServerMaxTickRateChanged.RemoveAll(this)
294   Вызывает NetDriver->GetOnNetUpdateFrequencyChanged().RemoveAll(this)
295   Записывает в NetDriver значение nullptr
297 Вызывает Super::Deinitialize()
298 Записывает в ObjectReferencePackageMap значение nullptr
299 Записывает в bProtocolMismatchMessageSent значение false
300 Вызывает SentDiagnosticProtocolIds.Empty()
301 Записывает в NumSentDiagnosticMessages значение 0
```

<a id="sym-1339526"></a>

## UEngineReplicationBridge::OnPreSeamlessTravelGarbageCollect

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 304 · function

```
void UEngineReplicationBridge::OnPreSeamlessTravelGarbageCollect()
```

AST · строки 304–308

```
306 Вызывает Super::OnPreSeamlessTravelGarbageCollect()
307 Вызывает ensureMsgf(UE::Net::Private::bAlwaysCreateLevelFilteringGroupsForPersistentLevels, TEXT("Seamless travel requires setting cvar net.Iris.AlwaysCreateLevelFilteringGroupsForPersistentLevels to true"))
```

<a id="sym-1339527"></a>

## UEngineReplicationBridge::StartReplicatingActor

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 310 · function

```
UE::Net::FNetRefHandle UEngineReplicationBridge::StartReplicatingActor(AActor * Actor)
```

AST · строки 310–503

```
312 Объявляет — using namespace UE::Net;
314 Если (!ensureMsgf(Actor == nullptr || !(Actor->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject)), TEXT("Actor %s is a CDO or Archetype and should not be replicated."), ToCStr(GetFullNameSafe(Actor))))
316   Возвращает FNetRefHandle::GetInvalid()
319 Объявляет — const bool bIsNetActor = ULevel::IsNetActor(Actor);
320 Если (!bIsNetActor)
322   Вызывает UE_LOG_BRIDGEID(LogIris, VeryVerbose, TEXT("Actor %s doesn't have a NetRole."), ToCStr(GetFullNameSafe(Actor)))
323   Возвращает FNetRefHandle::GetInvalid()
326 Если (!AllowReplicationOfActorsWithAnyRole())
328   Если (Actor->GetLocalRole() != ROLE_Authority)
330     Вызывает UE_LOG_BRIDGEID(LogIris, VeryVerbose, TEXT("Actor %s NetRole isn't Authority."), ToCStr(GetFullNameSafe(Actor)))
331     Возвращает FNetRefHandle::GetInvalid()
335 Если (Actor->IsActorBeingDestroyed() || !IsValid(Actor) || Actor->IsUnreachable())
337   Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("Actor %s is being destroyed or unreachable and can't be replicated."), ToCStr(GetFullNameSafe(Actor)))
338   Возвращает FNetRefHandle::GetInvalid()
341 Если (!Actor->GetIsReplicated())
343   Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("Actor %s is not supposed to be replicated."), ToCStr(GetFullNameSafe(Actor)))
344   Возвращает FNetRefHandle::GetInvalid()
347 Если (Actor->GetTearOff())
349   Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("Actor %s is torn off and should not be replicated."), ToCStr(GetFullNameSafe(Actor)))
350   Возвращает FNetRefHandle::GetInvalid()
353 Если (!Actor->IsActorInitialized())
355   Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("Actor %s is not initialized and won't be replicated."), ToCStr(GetFullNameSafe(Actor)))
356   Возвращает FNetRefHandle::GetInvalid()
359 Если (!ensureMsgf(Actor->HasActorBegunPlay() || Actor->IsActorBeginningPlay(), TEXT("Actor %s hasn't begun or isn't beginning play in OnReplicationStartedForIris."), ToCStr(GetFullNameSafe(Actor))))
361   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Actor %s hasn't begun or isn't beginning play in OnReplicationStartedForIris."), ToCStr(GetFullNameSafe(Actor)))
362   Возвращает FNetRefHandle::GetInvalid()
365 Если (!NetDriver)
367   Вызывает UE_LOG_BRIDGEID(LogIris, VeryVerbose, TEXT("There's no NetDriver so nothing can be replicated."))
368   Возвращает FNetRefHandle::GetInvalid()
372 Если (!NetDriver->ShouldReplicateActor(Actor))
374   Вызывает UE_LOG_BRIDGEID(LogIris, VeryVerbose, TEXT("Actor %s doesn't want to replicate with NetDriver %s."), ToCStr(GetFullNameSafe(Actor)), ToCStr(NetDriver->GetName()))
375   Возвращает FNetRefHandle::GetInvalid()
379 Объявляет — const ENetDormancy Dormancy = Actor->NetDormancy;
380 Если (Actor->IsNetStartupActor() && (Dormancy == DORM_Initial))
382   Возвращает FNetRefHandle::GetInvalid()
385 Объявляет — FNetRefHandle ExistingHandle = GetReplicatedRefHandle(Actor);
386 Если (ExistingHandle.IsValid())
388   Вызывает CancelDeferredActor(Actor)
390   Возвращает ExistingHandle
393 Если (!Actor->IsUsingRegisteredSubObjectList())
396   Вызывает ensureMsgf(false, TEXT("Actor %s does not replicate subobjects using the registered SubObjectsLists, SubObjects will not replicate properly"), ToCStr(GetFullNameSafe(Actor)))
397   Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("Actor %s does not replicate subobjects using the registered SubObjectsLists, SubObjects will not replicate properly"), ToCStr(GetFullNameSafe(Actor)))
400 Объявляет — FActorReplicationParams ActorParams;
401 Объявляет — AActor::FFillReplicationParamsContext Context;
403 Вызывает Actor->FillReplicationParams(Context, ActorParams)
406 Объявляет — FNetObjectFactoryId FactoryId = ActorFactoryId;
407 Если (ActorParams.NetFactoryName != NAME_None)
409   Объявляет — const FNetObjectFactoryId CustomFactoryId = FNetObjectFactoryRegistry::GetFactoryIdFromName(ActorParams.NetFactoryName);
410   Вызывает ensureMsgf(CustomFactoryId != InvalidNetObjectFactoryId, TEXT("Could not find Factory: %s for Actor: %s"), *ActorParams.NetFactoryName.ToString(), *GetNameSafe(Actor))
412   Записывает в FactoryId значение CustomFactoryId != InvalidNetObjectFactoryId ? CustomFactoryId : ActorFactoryId
415 Объявляет — FNetRefHandle ActorRefHandle = StartReplicatingRootObject(Actor, FactoryId);
417 Если (!ActorRefHandle.IsValid())
419   Объявляет — const bool bIsFrontendProxy = (GetReplicationSystem()->GetProxyType() == EProxyType::Frontend);
424   Вызывает UE_CLOGF(bIsFrontendProxy, LogIris, Warning, "Failed to create NetRefHandle for Actor Named %ls", ToCStr(Actor->GetName()))
427   Вызывает ensureMsgf(bIsFrontendProxy, TEXT("Failed to create NetRefHandle for Actor Named %s"), ToCStr(Actor->GetName()))
429   Возвращает FNetRefHandle::GetInvalid()
432 Вызывает UE_CLOGF(Actor->bAlwaysRelevant, LogIris, Verbose, "StartReplicatingActor of AlwaysRelevant actor %ls", *PrintObjectFromNetRefHandle(ActorRefHandle))
436 Если (Actor->bOnlyRelevantToOwner && !Actor->bAlwaysRelevant)
439   Объявляет — constexpr bool bRequireForceEnabled = true;
440   Объявляет — FName FilterProfile;
441   Объявляет — FNetObjectFilterHandle FilterHandle = GetDynamicFilter(Actor->GetClass(), bRequireForceEnabled, FilterProfile);
443   Если (FilterHandle == InvalidNetObjectFilterHandle)
445     Вызывает GetReplicationSystem()->SetFilter(ActorRefHandle, ToOwnerFilterHandle)
452 Если (Actor->bNetTemporary)
454   Вызывает GetReplicationSystem()->SetIsNetTemporary(ActorRefHandle)
460 Если (Dormancy > DORM_Awake)
462   Вызывает SetObjectWantsToBeDormant(ActorRefHandle, true)
467 Вызывает AddRootObjectToContainerGroup(Actor, Actor->GetLevel())
470 Объявляет — const FSubObjectRegistry& ActorSubObjects = FSubObjectRegistryGetter::GetSubObjects(Actor);
471 Объявляет — const TArray<FReplicatedComponentInfo>& ReplicatedComponents = FSubObjectRegistryGetter::GetReplicatedComponents(Actor);
473 Если (ActorSubObjects.GetRegistryList().Num() != 0 || ReplicatedComponents.Num() != 0)
475   Объявляет — const FSubObjectReplicationParams SubObjectParams { .RootObjectHandle = ActorRefHandle };
477   Перебор — for (const FSubObjectRegistry::FEntry& SubObjectInfo : ActorSubObjects.GetRegistryList())
479     Объявляет — UObject* SubObjectToReplicate = SubObjectInfo.GetSubObject();
480     Если (IsValid(SubObjectToReplicate) && SubObjectInfo.NetCondition != ELifetimeCondition::COND_Never)
482       Объявляет — FNetRefHandle SubObjectRefHandle = Super::StartReplicatingSubObject(SubObjectToReplicate, SubObjectParams, SubObjectFactoryId);
483       Если (SubObjectRefHandle.IsValid())
485         Вызывает UObjectReplicationBridge::SetSubObjectNetCondition(SubObjectRefHandle, SubObjectInfo.NetCondition)
491   Перебор — for (const FReplicatedComponentInfo& RepComponentInfo : ReplicatedComponents)
493     Если (IsValid(RepComponentInfo.Component) && RepComponentInfo.NetCondition != ELifetimeCondition::COND_Never)
495       Вызывает FReplicationSystemUtil::StartReplicatingActorComponent(Actor, RepComponentInfo.Component)
500 Вызывает CancelDeferredActor(Actor)
502 Возвращает ActorRefHandle
```

<a id="sym-1339528"></a>

## UEngineReplicationBridge::StartReplicatingComponent

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 505 · function

```
UE::Net::FNetRefHandle UEngineReplicationBridge::StartReplicatingComponent(FNetRefHandle RootObjectHandle,UActorComponent * SubObject)
```

AST · строки 505–583

```
507 Объявляет — using namespace UE::Net;
509 Если (!RootObjectHandle.IsValid())
511   Возвращает FNetRefHandle::GetInvalid()
514 Объявляет — AActor* Owner = SubObject->GetOwner();
516 Объявляет — FNetRefHandle ReplicatedComponentHandle = GetReplicatedRefHandle(SubObject);
517 Объявляет — const FReplicatedComponentInfo* RepComponentInfo = FSubObjectRegistryGetter::GetReplicatedComponentInfoForComponent(Owner, SubObject);
519 Если (!ReplicatedComponentHandle.IsValid())
521   Если (!IsValid(SubObject) || SubObject->IsUnreachable() || !SubObject->GetIsReplicated() || SubObject->HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject) )
527     Возвращает FNetRefHandle::GetInvalid()
530   Если (!SubObject->IsUsingRegisteredSubObjectList())
532     Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("ActorComponent %s does not replicate subobjects using the registered SubObjectsLists, SubObjects might not replicate properly."), ToCStr(GetFullNameSafe(SubObject)))
535   Если (RepComponentInfo == nullptr || RepComponentInfo->NetCondition == ELifetimeCondition::COND_Never)
537     Возвращает FNetRefHandle::GetInvalid()
542   Объявляет — const FSubObjectReplicationParams Params { .RootObjectHandle = RootObjectHandle, .ChildSubObjectsReplicationOrder = UE::Net::Private::bDefaultReplicateActorComponentSubobjectsAfterComponent ? EChildSubObjectsReplicationOrder::AfterParent : EChildSubObjectsReplicationOrder::BeforeParent };
547   Записывает в ReplicatedComponentHandle значение Super::StartReplicatingSubObject(SubObject, Params, SubObjectFactoryId)
550 Если (!ReplicatedComponentHandle.IsValid())
552   Возвращает FNetRefHandle::GetInvalid()
556 Вызывает SetSubObjectNetCondition(ReplicatedComponentHandle, RepComponentInfo->NetCondition)
560 Объявляет — const FSubObjectReplicationParams Params { .RootObjectHandle = RootObjectHandle, .ParentSubObjectHandle = ReplicatedComponentHandle, };
566 Перебор — for (const FSubObjectRegistry::FEntry& SubObjectInfo : RepComponentInfo->SubObjects.GetRegistryList())
568   Объявляет — UObject* SubObjectToReplicate = SubObjectInfo.GetSubObject();
569   Если (IsValid(SubObjectToReplicate))
571     Объявляет — FNetRefHandle SubObjectHandle = Super::StartReplicatingSubObject(SubObjectToReplicate, Params, SubObjectFactoryId);
572     Если (SubObjectHandle.IsValid())
574       Вызывает SetSubObjectNetCondition(SubObjectHandle, SubObjectInfo.NetCondition)
580 Вызывает CancelDeferredComponent(SubObject)
582 Возвращает ReplicatedComponentHandle
```

<a id="sym-1339529"></a>

## UEngineReplicationBridge::StartReplicatingSubObject

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 585 · function

```
UE::Net::FNetRefHandle UEngineReplicationBridge::StartReplicatingSubObject(UObject * SubObject,const FSubObjectReplicationParams & Params)
```

Возвращает результат Super::StartReplicatingSubObject с аргументами SubObject, Params, SubObjectFactoryId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает Super::StartReplicatingSubObject(SubObject, Params, SubObjectFactoryId)
```

<a id="sym-1339530"></a>

## UEngineReplicationBridge::StopReplicatingActor

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 590 · function

```
void UEngineReplicationBridge::StopReplicatingActor(AActor * Actor,const FStopReplicatingActorParams & Params)
```

AST · строки 590–628

```
592 Объявляет — using namespace UE::Net;
594 Вызывает CancelDeferredActor(Actor)
596 Объявляет — FNetRefHandle RefHandle = GetReplicatedRefHandle(Actor, EGetRefHandleFlags::EvenIfGarbage);
597 Если (!RefHandle.IsValid())
600   Завершает вызов без значения
603 Вызывает UE_LOGF(LogIris, Verbose, "StopReplicatingActor %ls. Reason %ls ", *PrintObjectFromNetRefHandle(RefHandle), LexToString(Params.StopReplicatingReason))
604 Вызывает ensureMsgf(IsValid(Actor), TEXT("StopReplicatingActor called on invalid actor tied to handle: %s."), *PrintObjectFromNetRefHandle(RefHandle))
606 Объявляет — const bool bIsServer = GetReplicationSystem()->IsServer();
607 Объявляет — const bool bIsObjectDestroyed = Params.StopReplicatingReason == EStopReplicatingReason::Destroyed;
610 Если (bIsServer && bIsObjectDestroyed && RefHandle.IsStatic())
612   Объявляет — const UE::Net::FDestructionParameters DestructionParameters { .Location = Actor->GetActorLocation(), .Container = Actor->GetLevel(), .bUseDistanceBasedPrioritization = (Actor->bAlwaysRelevant == false), .NetFactoryId = ActorFactoryId, };
619   Вызывает StoreDestructionInfo(RefHandle, DestructionParameters)
622 Объявляет — EEndReplicationFlags Flags = ConvertToEndReplicationFlags(Params.StopReplicatingReason);
623 Если (Actor->bNetTemporary)
625   Обновляет Flags операцией |= с EEndReplicationFlags::SkipPendingEndReplicationValidation
627 Вызывает StopReplicatingNetRefHandle(RefHandle, Flags)
```

<a id="sym-1339531"></a>

## UEngineReplicationBridge::ConvertToEndReplicationFlags

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 630 · function

```
EEndReplicationFlags UEngineReplicationBridge::ConvertToEndReplicationFlags(UE::Net::EStopReplicatingReason StopReplicatingReason) const
```

AST · строки 630–657

```
632 Объявляет — using namespace UE::Net;
634 Объявляет — EEndReplicationFlags EndReplicationFlags = EEndReplicationFlags::None;
635 Если (StopReplicatingReason == EStopReplicatingReason::Destroyed || StopReplicatingReason == EStopReplicatingReason::ProxyReuse)
637   Обновляет EndReplicationFlags операцией |= с EEndReplicationFlags::Destroy | EEndReplicationFlags::DestroyNetHandle | EEndReplicationFlags::ClearNetPushId
640 Если (StopReplicatingReason == EStopReplicatingReason::ProxyReuse)
642   Обновляет EndReplicationFlags операцией |= с EEndReplicationFlags::ProxyReuse
646 Объявляет — const bool bIsShuttingDown = (StopReplicatingReason == EStopReplicatingReason::EndPlayInEditor) || (StopReplicatingReason == EStopReplicatingReason::Quit) || NetDriver->GetPendingDestruction();
649 Объявляет — const bool bIsStreamingOutLevel = (StopReplicatingReason == EStopReplicatingReason::RemovedFromWorld);
651 Если (bIsShuttingDown || bIsStreamingOutLevel)
653   Обновляет EndReplicationFlags операцией |= с EEndReplicationFlags::SkipPendingEndReplicationValidation
656 Возвращает EndReplicationFlags
```

<a id="sym-1339532"></a>

## UEngineReplicationBridge::StopReplicatingComponent

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 659 · function

```
void UEngineReplicationBridge::StopReplicatingComponent(UActorComponent * ActorComponent,EEndReplicationFlags EndReplicationFlags)
```

AST · строки 659–673

```
661 Объявляет — using namespace UE::Net;
663 Вызывает CancelDeferredComponent(ActorComponent)
665 Объявляет — FNetRefHandle ComponentHandle = GetReplicatedRefHandle(ActorComponent, EGetRefHandleFlags::EvenIfGarbage);
666 Если (ComponentHandle.IsValid())
668   Вызывает UE_LOGF(LogIris, Verbose, "StopReplicatingComponent for %ls %ls.", *GetNameSafe(ActorComponent), *ComponentHandle.ToString())
669   Вызывает ensureMsgf(IsValid(ActorComponent), TEXT("StopReplicatingActor called on invalid component tied to handle: %s."), *ComponentHandle.ToString())
671   Вызывает StopReplicatingNetRefHandle(ComponentHandle, EndReplicationFlags)
```

<a id="sym-1339533"></a>

## UEngineReplicationBridge::GetInitialDependencies

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 675 · function

```
void UEngineReplicationBridge::GetInitialDependencies(FNetRefHandle Handle,FNetDependencyInfoArray & OutDependencies) const
```

AST · строки 675–740

```
677 Объявляет — using namespace UE::Net;
679 Объявляет — uint32 DependencyCount = 0U;
684 Если (Handle.IsDynamic())
686   Объявляет — UObject* Object = GetReplicatedObject(Handle);
687   Если (!Object)
689     Завершает вызов без значения
692   Если (AActor* Actor = Cast<AActor>(Object))
694     Объявляет — UObject* Archetype = nullptr;
695     Объявляет — UObject* ActorLevel = nullptr;
699     Если (UChildActorComponent* CAC = Actor->GetParentComponent())
701       Записывает в Archetype значение CAC->GetSpawnableChildActorTemplate()
703     Если (Archetype == nullptr)
705       Записывает в Archetype значение Actor->GetArchetype()
707     Записывает в ActorLevel значение Actor->GetLevel()
709     Вызывает check( Archetype != nullptr )
710     Вызывает check( Actor->NeedsLoadForClient() )
711     Вызывает check( Archetype->NeedsLoadForClient() )
716     Вызывает OutDependencies.Emplace(FNetDependencyInfo(GetOrCreateObjectReference(Archetype)))
719     Объявляет — const bool bUsePersistentLevel = NetDriver->GetWorld()->PersistentLevel == ActorLevel;
720     Если (!bUsePersistentLevel)
722       Вызывает OutDependencies.Emplace(FNetDependencyInfo(GetOrCreateObjectReference(ActorLevel)))
725   Иначе
730     Если (const bool bIsNameStableForNetworking = Object->IsNameStableForNetworking())
732       Вызывает OutDependencies.Emplace(FNetDependencyInfo(GetOrCreateObjectReference(Object)))
734     Иначе
736       Вызывает OutDependencies.Emplace(FNetDependencyInfo(GetOrCreateObjectReference(Object->GetClass())))
```

<a id="sym-1339534"></a>

## UEngineReplicationBridge::SetNetDriver

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 742 · function

```
void UEngineReplicationBridge::SetNetDriver(UNetDriver * const InNetDriver)
```

AST · строки 742–774

```
744 Если (NetDriver)
746   Вызывает NetDriver->OnNetServerMaxTickRateChanged.RemoveAll(this)
747   Вызывает NetDriver->GetOnNetUpdateFrequencyChanged().RemoveAll(this)
750 Записывает в NetDriver значение InNetDriver
751 Если (InNetDriver != nullptr)
753   Вызывает SetMaxTickRate(static_cast<float>(FPlatformMath::Max(InNetDriver->GetNetServerMaxTickRate(), 0)))
755   Вызывает InNetDriver->OnNetServerMaxTickRateChanged.AddUObject(this, &UEngineReplicationBridge::OnMaxTickRateChanged)
756   Вызывает InNetDriver->GetOnNetUpdateFrequencyChanged().AddUObject(this, &UEngineReplicationBridge::OnNetUpdateFrequencyChanged)
758   Объявляет — const FName RequiredChannelName = UObjectReplicationBridgeConfig::GetConfig()->GetRequiredNetDriverChannelClassName();
760   Если (!RequiredChannelName.IsNone())
762     Объявляет — const bool bRequiredChannelIsConfigured = InNetDriver->ChannelDefinitions.FindByPredicate( [RequiredChannelName](const FChannelDefinition& rhs) { return rhs.ClassName == RequiredChannelName; }) != nullptr;
768     Вызывает checkf(bRequiredChannelIsConfigured, TEXT("ObjectReplication needs the netdriver channel %s to work. Add this channel to the netdriver channel definitions config"), *RequiredChannelName.ToString())
771   Записывает в bAllowExecutePreReplication значение InNetDriver->IsPreReplicationEnabled()
772   Записывает в bAllowReplicationOfActorsWithAnyRole значение InNetDriver->IsReplicationOfActorsWithAnyRoleEnabled()
```

<a id="sym-1339535"></a>

## UEngineReplicationBridge::SetNetDriver::__anon463854bf0302

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 764 · function

```
UEngineReplicationBridge::SetNetDriver::__anon463854bf0302(const FChannelDefinition& rhs)
```

Лямбда AST · строки 764–766

```
763 Захват лямбды — [RequiredChannelName]
765 Возвращает rhs.ClassName == RequiredChannelName
```

<a id="sym-1339536"></a>

## UEngineReplicationBridge::OnMaxTickRateChanged

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 776 · function

```
void UEngineReplicationBridge::OnMaxTickRateChanged(UNetDriver * InNetDriver,int32 NewMaxTickRate,int32 OldMaxTickRate)
```

AST · строки 776–779

```
778 Вызывает SetMaxTickRate(static_cast<float>(FPlatformMath::Max(InNetDriver->GetNetServerMaxTickRate(), 0)))
```

<a id="sym-1339537"></a>

## UEngineReplicationBridge::RemapPathForPIE

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 781 · function

```
bool UEngineReplicationBridge::RemapPathForPIE(uint32 ConnectionId,FString & Str,bool bReading) const
```

AST · строки 781–793

```
783 Если (ConnectionId == UE::Net::InvalidConnectionId)
785   Возвращает GEngine->NetworkRemapPath(static_cast<UNetConnection*>(nullptr), Str, bReading)
787 Иначе
789   Объявляет — UObject* UserData = GetReplicationSystem()->GetConnectionUserData(ConnectionId);
790   Объявляет — UNetConnection* NetConnection = Cast<UNetConnection>(UserData);
791   Возвращает GEngine->NetworkRemapPath(NetConnection, Str, bReading)
```

<a id="sym-1339538"></a>

## UEngineReplicationBridge::ObjectContainerHasFinishedLoading

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 795 · function

```
bool UEngineReplicationBridge::ObjectContainerHasFinishedLoading(UObject * Object) const
```

AST · строки 795–810

```
797 Объявляет — const UWorld* DriverWorld = Object && NetDriver ? NetDriver->GetWorld() : nullptr;
798 Если (DriverWorld)
801   Объявляет — const ULevel* Level = Object->GetTypedOuter<ULevel>();
803   Если (Level != nullptr && Level != DriverWorld->PersistentLevel)
805     Возвращает Level->bIsVisible
809 Возвращает true
```

<a id="sym-1339539"></a>

## UEngineReplicationBridge::Create

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 812 · function

```
UEngineReplicationBridge * UEngineReplicationBridge::Create(UNetDriver * NetDriver)
```

AST · строки 812–818

```
814 Объявляет — UEngineReplicationBridge* Bridge = NewObject<UEngineReplicationBridge>(GetTransientPackage(), UEngineReplicationBridge::StaticClass());
815 Вызывает Bridge->SetNetDriver(NetDriver)
817 Возвращает Bridge
```

<a id="sym-1339540"></a>

## UEngineReplicationBridge::CanCreateDestructionInfo

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 820 · function

```
bool UEngineReplicationBridge::CanCreateDestructionInfo() const
```

AST · строки 820–828

```
822 Если (ensure(NetDriver))
824   Возвращает NetDriver->CanCreateDestructionInfo()
827 Возвращает false
```

<a id="sym-1339541"></a>

## UEngineReplicationBridge::IsClassReplicatedByDefault

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 830 · function

```
bool UEngineReplicationBridge::IsClassReplicatedByDefault(const UClass * Class) const
```

AST · строки 830–839

```
832 Если (Class && Class->IsChildOf(AActor::StaticClass()))
834   Объявляет — const AActor* CDO = Cast<AActor>(Class->GetDefaultObject());
835   Возвращает CDO && CDO->GetIsReplicated()
838 Возвращает Super::IsClassReplicatedByDefault(Class)
```

<a id="sym-1339542"></a>

## UEngineReplicationBridge::WakeUpObjectInstantiatedFromRemote

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 841 · function

```
void UEngineReplicationBridge::WakeUpObjectInstantiatedFromRemote(AActor * Actor) const
```

AST · строки 841–867

```
844 Если (Actor->NetDormancy <= DORM_Awake)
846   Завершает вызов без значения
849 Объявляет — ENetDormancy OldDormancy = Actor->NetDormancy;
850 Записывает в Actor->NetDormancy значение DORM_Awake
852 Если (!NetDriver)
854   Завершает вызов без значения
857 Если (FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(NetDriver->GetWorld()))
859   Перебор — for (FNamedNetDriver& Driver : WorldContext->ActiveNetDrivers)
861     Если (Driver.NetDriver != nullptr && Driver.NetDriver != NetDriver && Driver.NetDriver->ShouldReplicateActor(Actor))
863       Вызывает Driver.NetDriver->NotifyActorClientDormancyChanged(Actor, OldDormancy)
```

<a id="sym-1339543"></a>

## UEngineReplicationBridge::StartReplicatingActorDefer

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 869 · function

```
void UEngineReplicationBridge::StartReplicatingActorDefer(AActor * Instance)
```

AST · строки 869–905

```
871 Если (bIsFlushDeferredRunning)
873   Вызывает UE_LOGF(LogIris, Warning, "Cannot call UEngineReplicationBridge::StartReplicatingActorDefer() for %ls while flushing.", *GetNameSafe(Instance))
874   Завершает вызов без значения
877 Объявляет — FDeferredStartStop* Def = DeferredStartStopCallsActors.Find(Instance);
878 Если (Def == nullptr)
881   Объявляет — const bool bCanCallStart = !GetReplicatedRefHandle(Instance).IsValid();
882   Если (!bCanCallStart)
884     Вызывает UE_LOGF(LogIris, Warning, "UEngineReplicationBridge::StartReplicatingActorDefer: First call for %ls failed because it's already replicating.", *GetNameSafe(Instance))
885     Завершает вызов без значения
888   Записывает в Def значение &DeferredStartStopCallsActors.Add(Instance)
891 Вызывает check(Def)
893 Объявляет — const int32 NewCount = (Def->Count + 1);
896 Если (NewCount <= 1)
898   Записывает в Def->Count значение NewCount
899   Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::StartReplicatingActorDefer: %ls", *GetNameSafe(Instance))
901 Иначе
903   Вызывает UE_LOGF(LogIris, Warning, "UEngineReplicationBridge::StartReplicatingActorDefer: Already deferred this call for %ls", *GetNameSafe(Instance))
```

<a id="sym-1339544"></a>

## UEngineReplicationBridge::StopReplicatingActorDefer

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 907 · function

```
void UEngineReplicationBridge::StopReplicatingActorDefer(AActor * Instance,const FStopReplicatingActorParams & Params)
```

AST · строки 907–944

```
909 Если (bIsFlushDeferredRunning)
911   Вызывает UE_LOGF(LogIris, Warning, "Cannot call UEngineReplicationBridge::StopReplicatingActorDefer() for %ls while flushing.", *GetNameSafe(Instance))
912   Завершает вызов без значения
915 Объявляет — FDeferredStartStop* Def = DeferredStartStopCallsActors.Find(Instance);
916 Если (Def == nullptr)
919   Объявляет — const bool bCanCallStop = GetReplicatedRefHandle(Instance).IsValid();
920   Если (!bCanCallStop)
922     Вызывает UE_CLOGF(Instance->GetIsReplicated(), LogIris, Warning, "UEngineReplicationBridge::StopReplicatingActorDefer: First call for %ls failed because it's already not replicating.", *GetNameSafe(Instance))
923     Завершает вызов без значения
926   Записывает в Def значение &DeferredStartStopCallsActors.Add(Instance)
929 Вызывает check(Def)
931 Объявляет — const int32 NewCount = (Def->Count - 1);
934 Если (NewCount >= -1)
936   Записывает в Def->Count значение NewCount
937   Записывает в Def->StopReplicatingActorParams значение Params
938   Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::StopReplicatingActorDefer: %ls", *GetNameSafe(Instance))
940 Иначе
942   Вызывает UE_LOGF(LogIris, Warning, "UEngineReplicationBridge::StopReplicatingActorDefer: Already deferred this call for %ls", *GetNameSafe(Instance))
```

<a id="sym-1339545"></a>

## UEngineReplicationBridge::StartReplicatingComponentDefer

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 946 · function

```
void UEngineReplicationBridge::StartReplicatingComponentDefer(const UObject * RootObject,UActorComponent * Component)
```

AST · строки 946–983

```
948 Если (bIsFlushDeferredRunning)
950   Вызывает UE_LOGF(LogIris, Warning, "Cannot call UEngineReplicationBridge::StartReplicatingComponentDefer() for %ls while flushing.", *GetNameSafe(Component))
951   Завершает вызов без значения
954 Объявляет — FDeferredStartStop* Def = DeferredStartStopCallsComponents.Find(Component);
955 Если (Def == nullptr)
958   Объявляет — const bool bCanCallStart = !GetReplicatedRefHandle(Component).IsValid();
959   Если (!bCanCallStart)
961     Вызывает UE_LOGF(LogIris, Warning, "UEngineReplicationBridge::StartReplicatingComponentDefer: First call for %ls failed because it's already replicating.", *GetNameSafe(Component))
962     Завершает вызов без значения
965   Записывает в Def значение &DeferredStartStopCallsComponents.Add(Component)
968 Вызывает check(Def)
970 Объявляет — const int32 NewCount = (Def->Count + 1);
973 Если (NewCount <= 1)
975   Записывает в Def->Count значение NewCount
976   Записывает в Def->RootObject значение RootObject
977   Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::StartReplicatingComponentDefer: %ls", *GetNameSafe(Component))
979 Иначе
981   Вызывает UE_LOGF(LogIris, Warning, "UEngineReplicationBridge::StartReplicatingComponentDefer: Already deferred this call for %ls", *GetNameSafe(Component))
```

<a id="sym-1339546"></a>

## UEngineReplicationBridge::StopReplicatingComponentDefer

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 985 · function

```
void UEngineReplicationBridge::StopReplicatingComponentDefer(UActorComponent * Component,EEndReplicationFlags EndReplicationFlags)
```

AST · строки 985–1022

```
987 Если (bIsFlushDeferredRunning)
989   Вызывает UE_LOGF(LogIris, Warning, "Cannot call UEngineReplicationBridge::StopReplicatingComponentDefer() for %ls while flushing.", *GetNameSafe(Component))
990   Завершает вызов без значения
993 Объявляет — FDeferredStartStop* Def = DeferredStartStopCallsComponents.Find(Component);
994 Если (Def == nullptr)
997   Объявляет — const bool bCanCallStop = GetReplicatedRefHandle(Component).IsValid();
998   Если (!bCanCallStop)
1000     Вызывает UE_CLOGF(Component->GetIsReplicated(), LogIris, Warning, "UEngineReplicationBridge::StopReplicatingComponentDefer: First call for %ls failed because it's already not replicating.", *GetNameSafe(Component))
1001     Завершает вызов без значения
1004   Записывает в Def значение &DeferredStartStopCallsComponents.Add(Component)
1007 Вызывает check(Def)
1009 Объявляет — const int32 NewCount = (Def->Count - 1);
1012 Если (NewCount >= -1)
1014   Записывает в Def->Count значение NewCount
1015   Записывает в Def->StopReplicatingComponentFlags значение EndReplicationFlags
1016   Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::StopReplicatingComponentDefer: %ls", *GetNameSafe(Component))
1018 Иначе
1020   Вызывает UE_LOGF(LogIris, Warning, "UEngineReplicationBridge::StopReplicatingComponentDefer: Already deferred this call for %ls", *GetNameSafe(Component))
```

<a id="sym-1339547"></a>

## UEngineReplicationBridge::FlushDeferred

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1024 · function

```
void UEngineReplicationBridge::FlushDeferred()
```

AST · строки 1024–1135

```
1026 Записывает в bIsFlushDeferredRunning значение true
1028 Если (DeferredStartStopCallsActors.Num() > 0 || DeferredStartStopCallsComponents.Num() > 0)
1030   Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::FlushDeferred: Actors=%d Components=%d", DeferredStartStopCallsActors.Num(), DeferredStartStopCallsComponents.Num())
1036 Перебор — for (TPair<TObjectKey<AActor>, FDeferredStartStop>& Pair : DeferredStartStopCallsActors)
1038   Объявляет — TObjectKey ActorKey = Pair.Key;
1039   Объявляет — FDeferredStartStop& Def = Pair.Value;
1042   Если (Def.Count == 0)
1044     Переходит к следующей итерации — continue;
1047   Объявляет — AActor* Actor = ActorKey.ResolveObjectPtr();
1048   Если (!Actor)
1051     Переходит к следующей итерации — continue;
1055   Если (Def.Count > 0)
1057     Объявляет — UE::Net::FNetRefHandle NewNetRefHandle = StartReplicatingActor(Actor);
1058     Если (NewNetRefHandle.IsValid())
1060       Вызывает Actor->OnReplicationStartedForIris(AActor::FOnReplicationStartedParams())
1063     Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::FlushDeferred: Called StartReplicatingActor for %ls (success=%d)", *Actor->GetName(), NewNetRefHandle.IsValid())
1067   Иначе
1067     Если (Def.Count < 0)
1070       Объявляет — FStopReplicatingActorParams StopReplicatingActorParams = Def.StopReplicatingActorParams;
1072       Объявляет — AActor::FOnStopReplicationParams OnStopReplicationParams = { .StopReplicatingParams = StopReplicatingActorParams };
1073       Вызывает Actor->OnStopReplicationForIris(OnStopReplicationParams)
1074       Вызывает StopReplicatingActor(Actor, StopReplicatingActorParams)
1076       Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::FlushDeferred: Called StopReplicatingActor for %ls", *Actor->GetName())
1080 Перебор — for (TPair<TObjectKey<UActorComponent>, FDeferredStartStop>& Pair : DeferredStartStopCallsComponents)
1082   Объявляет — TObjectKey<UActorComponent> ActorComponentKey = Pair.Key;
1083   Объявляет — FDeferredStartStop& Def = Pair.Value;
1086   Если (Def.Count == 0)
1088     Переходит к следующей итерации — continue;
1091   Объявляет — UActorComponent* ActorComponent = ActorComponentKey.ResolveObjectPtr();
1092   Если (!ActorComponent)
1095     Переходит к следующей итерации — continue;
1099   Если (Def.Count > 0)
1101     Объявляет — UObject* RootObject = Def.RootObject.ResolveObjectPtr();
1102     Если (RootObject)
1104       Объявляет — FNetRefHandle RootObjectHandle = GetReplicatedRefHandle(RootObject);
1105       Если (!RootObjectHandle.IsValid())
1107         Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::FlushDeferred: Cannot find handle for component's root object %ls", *RootObject->GetName())
1108         Переходит к следующей итерации — continue;
1111       Объявляет — UE::Net::FNetRefHandle NewNetRefHandle = StartReplicatingComponent(RootObjectHandle, ActorComponent);
1112       Если (NewNetRefHandle.IsValid())
1114         Вызывает ActorComponent->OnReplicationStartedForIris(UActorComponent::FOnReplicationStartedParams())
1117       Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::FlushDeferred: Called StartReplicatingComponent for %ls (success=%d)", *ActorComponent->GetName(), NewNetRefHandle.IsValid())
1122   Иначе
1122     Если (Def.Count < 0)
1124       Вызывает ActorComponent->OnStopReplicationForIris(UActorComponent::FOnStopReplicationParams())
1125       Вызывает StopReplicatingComponent(ActorComponent, Def.StopReplicatingComponentFlags)
1127       Вызывает UE_LOGF(LogIris, Verbose, "UEngineReplicationBridge::FlushDeferred: Called StopReplicatingComponent for %ls", *ActorComponent->GetName())
1131 Записывает в bIsFlushDeferredRunning значение false
1133 Вызывает DeferredStartStopCallsActors.Reset()
1134 Вызывает DeferredStartStopCallsComponents.Reset()
```

<a id="sym-1339548"></a>

## UEngineReplicationBridge::OnProtocolMismatchDetected

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1137 · function

```
void UEngineReplicationBridge::OnProtocolMismatchDetected(FNetRefHandle ObjectHandle,const TArray<uint8> & CDOStateBytes)
```

AST · строки 1137–1157

```
1139 Вызывает Super::OnProtocolMismatchDetected(ObjectHandle, CDOStateBytes)
1142 Если (NetDriver && NetDriver->ServerConnection)
1144   Объявляет — uint64 RawHandleId = ObjectHandle.GetId();
1146   Если (!bProtocolMismatchMessageSent && CDOStateBytes.Num() > 0)
1149     Вызывает FNetControlMessage<NMT_IrisProtocolMismatchWithCDOState>::Send(NetDriver->ServerConnection, RawHandleId, const_cast<TArray<uint8>&>(CDOStateBytes))
1150     Записывает в bProtocolMismatchMessageSent значение true
1152   Иначе
1154     Вызывает FNetControlMessage<NMT_IrisProtocolMismatch>::Send(NetDriver->ServerConnection, RawHandleId)
```

<a id="sym-1339549"></a>

## UEngineReplicationBridge::OnProtocolMismatchReported

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1159 · function

```
void UEngineReplicationBridge::OnProtocolMismatchReported(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<uint8> & ClientCDOStateBytes)
```

AST · строки 1159–1192

```
1161 Вызывает Super::OnProtocolMismatchReported(RefHandle, ConnectionId, ClientCDOStateBytes)
1164 Если (NetDriver && NetDriver->IsServer())
1166   Объявляет — const UObject* ReplicatedObject = GetReplicatedObject(RefHandle);
1169   Объявляет — const UClass* ObjectClass = ReplicatedObject ? ReplicatedObject->GetClass() : nullptr;
1171   Если (IsClassCritical(ObjectClass))
1173     Если (UNetConnection* ClientConnection = NetDriver->GetConnectionByHandle(UE::Net::FConnectionHandle(ConnectionId)))
1175       Объявляет — FString ErrorMsg = FString::Printf(TEXT("Protocol mismatch: %s:%s. Class: %s"), *RefHandle.ToString(), *GetNameSafe(ReplicatedObject), *GetNameSafe(ObjectClass));
1176       Вызывает UE_LOGF(LogIris, Error, "%ls: Closing connection due to: %ls", ToCStr(ClientConnection->Describe()), ToCStr(ErrorMsg))
1178       Объявляет — UE::Net::FNetCloseResult CloseReason = ENetCloseResult::IrisProtocolMismatch;
1179       Вызывает ClientConnection->SendCloseReason(MoveTemp(CloseReason))
1182       Вызывает FNetControlMessage<NMT_Failure>::Send(ClientConnection, ErrorMsg)
1183       Вызывает ClientConnection->FlushNet(true)
1186       Объявляет — UE::Net::FNetCloseResult CloseReason = ENetCloseResult::IrisProtocolMismatch;
1187       Вызывает ClientConnection->Close(MoveTemp(CloseReason))
```

<a id="sym-1339550"></a>

## UEngineReplicationBridge::SendErrorWithNetRefHandle

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1194 · function

```
void UEngineReplicationBridge::SendErrorWithNetRefHandle(UE::Net::ENetRefHandleError ErrorType,FNetRefHandle RefHandle,uint32 ConnectionId,TConstArrayView<const FNetRefHandle> ExtraNetRefHandle,const UE::Net::FNetErrorContext & ErrorContext)
```

AST · строки 1194–1231

```
1196 Если (NetDriver)
1198   Если (UNetConnection* ClientConnection = NetDriver->GetConnectionByHandle(UE::Net::FConnectionHandle(ConnectionId)))
1200     Объявляет — uint64 HandleId = RefHandle.GetId();
1202     Объявляет — TArray<uint64> ArrayIds;
1203     Вызывает ArrayIds.Reserve(ExtraNetRefHandle.Num())
1204     Перебор — for(const FNetRefHandle ExtraHandle : ExtraNetRefHandle)
1206       Вызывает ArrayIds.Emplace(ExtraHandle.GetId())
1209     Объявляет — const FString& DiagnosticMessage = ErrorContext.GetErrorDiagnostic();
1210     Объявляет — const UE::Net::FReplicationProtocolIdentifier ProtocolId = ErrorContext.GetErrorProtocolId();
1212     Объявляет — const bool bAlreadySentForProtocol = SentDiagnosticProtocolIds.Contains(ProtocolId);
1213     Объявляет — const bool bGlobalCapReached = NumSentDiagnosticMessages >= UE::Net::Private::MaxNetRefHandleErrorDiagnosticMessages;
1215     Если (DiagnosticMessage.IsEmpty() || bAlreadySentForProtocol || bGlobalCapReached)
1217       Вызывает FNetControlMessage<NMT_IrisNetRefHandleError>::Send(ClientConnection, ErrorType, HandleId, ArrayIds)
1219     Иначе
1221       Вызывает FNetControlMessage<NMT_IrisNetRefHandleErrorWithDiagnosticMessage>::Send(ClientConnection, ErrorType, HandleId, ArrayIds, const_cast<FString&>(DiagnosticMessage))
1222       Вызывает SentDiagnosticProtocolIds.Add(ProtocolId)
1223       Операция — ++NumSentDiagnosticMessages
1226   Иначе
1228     Вызывает UE_LOGF(LogIris, Error, "UEngineReplicationBridge::SendErrorWithNetRefHandle could not find Connection for id:%u", ConnectionId)
```

<a id="sym-1339551"></a>

## UEngineReplicationBridge::ActorChangedLevel

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1233 · function

```
void UEngineReplicationBridge::ActorChangedLevel(const AActor * Actor,const ULevel * PreviousLevel)
```

AST · строки 1233–1267

```
1235 Если (!UE::Net::Private::bEnableActorLevelChanges)
1237   Завершает вызов без значения
1240 Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("ActorChangedLevel: Actor %s from PreviousLevel %s"), *GetFullNameSafe(Actor), *GetFullNameSafe(PreviousLevel))
1242 Если (!UE::Net::Private::ShouldIncludeRootObjectInLevelGroups(Actor))
1244   Завершает вызов без значения
1248 Если (PreviousLevel)
1250   Объявляет — const UPackage* const PreviousLevelPackage = PreviousLevel->GetOutermost();
1251   Объявляет — const FName PreviousLevelPackageName = PreviousLevelPackage->GetFName();
1253   Объявляет — const UE::Net::FNetRefHandle ActorRefHandle = GetReplicatedRefHandle(Actor);
1254   Объявляет — UE::Net::FNetObjectGroupHandle PreviousContainerGroup = GetContainerGroup(PreviousLevel);
1255   Если (GetReplicationSystem()->IsInGroup(PreviousContainerGroup, ActorRefHandle))
1257     Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("ActorChangedLevel: removing %s from GroupIndex: %u PreviousLevel: %s"), *ActorRefHandle.ToString(), PreviousContainerGroup.GetGroupIndex(), ToCStr(PreviousLevelPackageName.ToString()))
1258     Вызывает GetReplicationSystem()->RemoveFromGroup(PreviousContainerGroup, ActorRefHandle)
1260   Иначе
1260     Если (PreviousContainerGroup.IsValid())
1262       Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("ActorChangedLevel: %s not found in GroupIndex: %u PreviousLevel: %s"), *ActorRefHandle.ToString(), PreviousContainerGroup.GetGroupIndex(), ToCStr(PreviousLevelPackageName.ToString()))
1266 Вызывает AddRootObjectToContainerGroup(Actor, Actor->GetLevel())
```

<a id="sym-1339552"></a>

## UEngineReplicationBridge::OnNetUpdateFrequencyChanged

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1269 · function

```
void UEngineReplicationBridge::OnNetUpdateFrequencyChanged(const AActor * Actor)
```

AST · строки 1269–1280

```
1271 Если (UE::Net::Private::bEnableDynamicNetUpdateFrequency)
1273   Объявляет — const UE::Net::FNetRefHandle ActorHandle = GetReplicatedRefHandle(Actor);
1275   Если (ActorHandle != UE::Net::FNetRefHandle::GetInvalid())
1277     Вызывает SetPollFrequency(ActorHandle, Actor->GetNetUpdateFrequency())
```

<a id="sym-1339553"></a>

## UEngineReplicationBridge::AddRootObjectToLevelGroup

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1283 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UEngineReplicationBridge::AddRootObjectToLevelGroup(const UObject * RootObject,const ULevel * Level)
```

Передаёт управление AddRootObjectToContainerGroup с аргументами RootObject, Level. Сам вызов записан как отдельная инструкция.

AST · строки 1283–1286

```
1285 Вызывает AddRootObjectToContainerGroup(RootObject, Level)
```

<a id="sym-1339554"></a>

## UEngineReplicationBridge::AddRootObjectToContainerGroup

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1289 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEngineReplicationBridge::AddRootObjectToContainerGroup(const UObject * RootObject,const UObject * Container)
```

AST · строки 1289–1355

```
1291 Если (!UE::Net::Private::ShouldIncludeRootObjectInLevelGroups(RootObject))
1293   Завершает вызов без значения
1297 Если (const ULevel* Level = Cast<ULevel>(Container))
1299   Если (UE::Net::Private::bAlwaysCreateLevelFilteringGroupsForPersistentLevels || !Level->IsPersistentLevel() || (Level != NetDriver->GetWorld()->PersistentLevel))
1301     Объявляет — const UPackage* const LevelPackage = Level->GetOutermost();
1302     Объявляет — const FString PackageName = LevelPackage->GetName();
1304     Объявляет — UE::Net::FNetObjectGroupHandle LevelGroup = GetContainerGroup(Level);
1305     Если (!LevelGroup.IsValid())
1310       Объявляет — FString LevelGroupPackageUniqueName = PackageName;
1311       Объявляет — int32 Index = 0;
1312       Цикл с условием — while (GetReplicationSystem()->FindGroup(*LevelGroupPackageUniqueName).IsValid())
1314         Операция — ++Index
1315         Записывает в LevelGroupPackageUniqueName значение FString::Printf(TEXT("%s_%d"), *PackageName, Index)
1318       Записывает в LevelGroup значение CreateContainerGroup(Level, *LevelGroupPackageUniqueName)
1320       Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("Created new GroupIndex: %u for Level: %s using Package Unique Name: %s"), LevelGroup.GetGroupIndex(), ToCStr(PackageName), ToCStr(LevelGroupPackageUniqueName))
1323       Вызывает NetDriver->UpdateGroupFilterStatusForLevel(Level, LevelGroup)
1326     Объявляет — const UE::Net::FNetRefHandle RootObjectRefHandle = GetReplicatedRefHandle(RootObject);
1329     Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("Added %s to GroupIndex: %u Level: %s"), *RootObjectRefHandle.ToString(), LevelGroup.GetGroupIndex(), ToCStr(PackageName))
1330     Вызывает GetReplicationSystem()->AddToGroup(LevelGroup, RootObjectRefHandle)
1333 Иначе
1333   Если (const UPackage* Package = Cast<UPackage>(Container))
1335     Объявляет — UE::Net::FNetObjectGroupHandle ContainerGroup = GetContainerGroup(Package);
1337     Если (!ContainerGroup.IsValid())
1339       Объявляет — const FName ContainerName = Package->GetFName();
1340       Записывает в ContainerGroup значение CreateContainerGroup(Package, ContainerName)
1342       Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("Created new GroupIndex: %u for Level: %s using Package Unique Name: %s"), ContainerGroup.GetGroupIndex(), ToCStr(ContainerName.ToString()), ToCStr(ContainerName.ToString()))
1345     Объявляет — const UE::Net::FNetRefHandle RootObjectRefHandle = GetReplicatedRefHandle(RootObject);
1348     Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("Added %s to GroupIndex: %u Container: %s"), *RootObjectRefHandle.ToString(), ContainerGroup.GetGroupIndex(), ToCStr(Package->GetPackage()->GetName()))
1349     Вызывает GetReplicationSystem()->AddToGroup(ContainerGroup, RootObjectRefHandle)
1351   Иначе
1353     Вызывает ensureMsgf(false, TEXT("Iris requires replicated container group to be a ULevel or a UPackage, Container: %s"), ToCStr(GetFullNameSafe(Container)))
```

<a id="sym-1339555"></a>

## UEngineReplicationBridge::PrintConnectionInfo

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1357 · function

```
FString UEngineReplicationBridge::PrintConnectionInfo(uint32 ConnectionId) const
```

AST · строки 1357–1374

```
1359 Если (NetDriver)
1361   Если (UNetConnection* ClientConnection = NetDriver->GetConnectionByHandle(UE::Net::FConnectionHandle(ConnectionId)))
1363     Возвращает FString::Printf(TEXT("ConnectionId:%u ViewTarget: %s Named: %s"), ConnectionId, *GetNameSafe(ClientConnection->ViewTarget), *ClientConnection->Describe())
1365   Иначе
1367     Возвращает FString::Printf(TEXT("ConnectionId:%u no NetConnection found"), ConnectionId)
1370 Иначе
1372   Возвращает FString::Printf(TEXT("ConnectionId:%u no NetDriver attached"), ConnectionId)
```

<a id="sym-1339556"></a>

## UEngineReplicationBridge::ConsumeNetMetrics

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1376 · function

```
void UEngineReplicationBridge::ConsumeNetMetrics(TArray<FAnalyticsEventAttribute> & OutAttrs)
```

AST · строки 1376–1419

```
1378 Объявляет — using namespace UE::Net;
1380 Объявляет — FNetMetrics MetricsCollector;
1382 Вызывает GetReplicationSystem()->CollectNetMetrics(MetricsCollector)
1384 Объявляет — const TMap<FName, FNetMetric>& Metrics = MetricsCollector.GetMetrics();
1386 Перебор — for (auto& It : Metrics)
1388   Объявляет — FName MetricName = It.Key;
1389   Объявляет — const FNetMetric& Metric = It.Value;
1391   Выбор ветви — switch (Metric.GetDataType())
1393     Ветка FNetMetric::EDataType::Signed
1395       Объявляет — const int32 Value = Metric.GetSigned();
1396       Вызывает OutAttrs.Add(FAnalyticsEventAttribute(MetricName.ToString(), Value))
1397       Выходит из ближайшего цикла или switch — break;
1399     Ветка FNetMetric::EDataType::Unsigned
1401       Объявляет — const uint32 Value = Metric.GetUnsigned();
1402       Вызывает OutAttrs.Add(FAnalyticsEventAttribute(MetricName.ToString(), Value))
1403       Выходит из ближайшего цикла или switch — break;
1405     Ветка FNetMetric::EDataType::Double
1407       Объявляет — const double Value = Metric.GetDouble();
1408       Вызывает OutAttrs.Add(FAnalyticsEventAttribute(MetricName.ToString(), Value))
1409       Выходит из ближайшего цикла или switch — break;
1411     Ветка default
1413       Вызывает checkNoEntry()
1414       Выходит из ближайшего цикла или switch — break;
1418 Вызывает GetReplicationSystem()->ResetNetMetrics()
```

<a id="sym-1339557"></a>

## UEngineReplicationBridge::AllowExecutePreReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1420 · function

```
bool UEngineReplicationBridge::AllowExecutePreReplication() const
```

AST · строки 1420–1423

```
1422 Возвращает bAllowExecutePreReplication
```

<a id="sym-1339558"></a>

## UEngineReplicationBridge::AllowReplicationOfActorsWithAnyRole

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1425 · function

```
bool UEngineReplicationBridge::AllowReplicationOfActorsWithAnyRole() const
```

AST · строки 1425–1428

```
1427 Возвращает bAllowReplicationOfActorsWithAnyRole
```

<a id="sym-1339559"></a>

## UEngineReplicationBridge::CancelDeferredActor

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1430 · function

```
void UEngineReplicationBridge::CancelDeferredActor(AActor * Actor)
```

AST · строки 1430–1439

```
1432 Если (bIsFlushDeferredRunning)
1434   Завершает вызов без значения
1437 Вызывает UE_CLOGF(DeferredStartStopCallsActors.Contains(Actor), LogIris, Verbose, "UEngineReplicationBridge::CancelDeferredActor: Cancelling deferred %ls.", *GetNameSafe(Actor))
1438 Вызывает DeferredStartStopCallsActors.Remove(Actor)
```

<a id="sym-1339560"></a>

## UEngineReplicationBridge::CancelDeferredComponent

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/EngineReplicationBridge.cpp, строка 1441 · function

```
void UEngineReplicationBridge::CancelDeferredComponent(UActorComponent * ActorComponent)
```

AST · строки 1441–1450

```
1443 Если (bIsFlushDeferredRunning)
1445   Завершает вызов без значения
1448 Вызывает UE_CLOGF(DeferredStartStopCallsComponents.Contains(ActorComponent), LogIris, Verbose, "UEngineReplicationBridge::CancelDeferredComponent: Cancelling deferred %ls.", *GetNameSafe(ActorComponent))
1449 Вызывает DeferredStartStopCallsComponents.Remove(ActorComponent)
```

<a id="sym-1339561"></a>

## UE::Net::Private::GetSpawnInfoFlags

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 45 · function

```
EActorNetSpawnInfoFlags UE::Net::Private::GetSpawnInfoFlags()
```

AST · строки 45–83

```
48 Объявляет — constexpr bool bWarnOnFrequentFindCVar = false;
51 Объявляет — EActorNetSpawnInfoFlags Flags = EActorNetSpawnInfoFlags::None;
53 Объявляет — bool bQuantizeActorScaleOnSpawn = false;
54 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("net.QuantizeActorScaleOnSpawn"), bWarnOnFrequentFindCVar);
55 Если (ensure(CVar))
57   Записывает в bQuantizeActorScaleOnSpawn значение CVar->GetBool()
59 Обновляет Flags операцией |= с bQuantizeActorScaleOnSpawn ? EActorNetSpawnInfoFlags::QuantizeScale : EActorNetSpawnInfoFlags::None
63 Объявляет — bool bQuantizeActorLocationOnSpawn = true;
64 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("net.QuantizeActorLocationOnSpawn"), bWarnOnFrequentFindCVar);
65 Если (ensure(CVar))
67   Записывает в bQuantizeActorLocationOnSpawn значение CVar->GetBool()
69 Обновляет Flags операцией |= с bQuantizeActorLocationOnSpawn ? EActorNetSpawnInfoFlags::QuantizeLocation : EActorNetSpawnInfoFlags::None
73 Объявляет — bool bQuantizeActorVelocityOnSpawn = true;
74 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("net.QuantizeActorVelocityOnSpawn"), bWarnOnFrequentFindCVar);
75 Если (ensure(CVar))
77   Записывает в bQuantizeActorVelocityOnSpawn значение CVar->GetBool()
79 Обновляет Flags операцией |= с bQuantizeActorVelocityOnSpawn ? EActorNetSpawnInfoFlags::QuantizeVelocity : EActorNetSpawnInfoFlags::None
82 Возвращает Flags
```

<a id="sym-1339562"></a>

## UNetActorFactory::GetFactoryName

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 92 · function

```
FName UNetActorFactory::GetFactoryName()
```

AST · строки 92–95

```
94 Возвращает UE::Net::Private::NetActorFactoryName
```

<a id="sym-1339563"></a>

## UNetActorFactory::OnInit

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 97 · function

```
void UNetActorFactory::OnInit()
```

AST · строки 97–101

```
99 Вызывает Super::OnInit()
100 Записывает в SpawnInfoFlags значение UE::Net::Private::GetSpawnInfoFlags()
```

<a id="sym-1339564"></a>

## UNetActorFactory::FillRootObjectReplicationParams

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 103 · function

```
void UNetActorFactory::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams)
```

AST · строки 103–150

```
105 Объявляет — using namespace UE::Net;
107 Объявляет — AActor* Actor = Cast<AActor>(Context.Object);
108 Если (!Actor)
110   Вызывает UE_LOGF(LogIris, Error, "UNetActorFactory only supports AActor derived classes. Got %ls", ToCStr(GetNameSafe(Context.Object ? Context.Object->GetClass() : nullptr)))
111   Вызывает ensureMsgf(false, TEXT("UNetActorFactory only supports AActor derived classes. Got %s"), ToCStr(GetNameSafe(Context.Object ? Context.Object->GetClass() : nullptr)))
112   Завершает вызов без значения
115 Объявляет — AActor::FFillReplicationParamsContext ActorParamsContext;
116 Объявляет — FActorReplicationParams ActorParams;
117 Вызывает Actor->FillReplicationParams(ActorParamsContext, ActorParams)
119 Операция — OutParams.bNeedsPreUpdate = true, OutParams.bNeedsWorldLocationUpdate = true, OutParams.bIsDormant = Actor->NetDormancy > DORM_Awake, OutParams.StaticPriority = (Actor->bAlwaysRelevant || Actor->bOnlyRelevantToOwner) ? Actor->NetPriority : 0.0f, OutParams.PollFrequency = Actor->GetNetUpdateFrequency()
125 Ветка препроцессора — #if !UE_BUILD_SHIPPING
126   Вызывает ensureMsgf(!(Actor->bAlwaysRelevant || Actor->bOnlyRelevantToOwner) || OutParams.StaticPriority >= 1.0f, TEXT("Very low NetPriority %.02f for always relevant or owner relevant Actor %s. Set it to 1.0f or higher."), Actor->NetPriority, ToCStr(Actor->GetName()))
130 Если (ActorParams.FilterType != FActorReplicationParams::ConfigFilter)
132   Записывает в OutParams.bUseExplicitDynamicFilter значение true
134   Выбор ветви — switch (ActorParams.FilterType)
136     Ветка FActorReplicationParams::AlwaysRelevant
137       Записывает в OutParams.ExplicitDynamicFilterName значение NAME_None
138       Выходит из ближайшего цикла или switch — break;
140     Ветка FActorReplicationParams::DefaultSpatial
141       Записывает в OutParams.ExplicitDynamicFilterName значение Bridge->GetDefaultSpatialFilterName()
142       Выходит из ближайшего цикла или switch — break;
144     Ветка FActorReplicationParams::ExplicitFilter
145       Вызывает ensureMsgf(!ActorParams.ExplicitDynamicFilterName.IsNone(), TEXT("FActorReplicationParams::ExplicitDynamicFilterName must be defined when FilterType is ExplicitFilter"))
146       Записывает в OutParams.ExplicitDynamicFilterName значение ActorParams.ExplicitDynamicFilterName
147       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1339565"></a>

## UNetActorFactory::CreateAndFillHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 152 · function

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetActorFactory::CreateAndFillHeader(UE::Net::FNetRefHandle Handle)
```

AST · строки 152–189

```
154 Объявляет — using namespace UE::Net;
156 Объявляет — AActor* Actor = Cast<AActor>(Bridge->GetReplicatedObject(Handle));
158 Если (!Actor)
160   Вызывает ensureMsgf(Actor, TEXT("UNetActorFactory::CreateAndFillHeader could not find actor tied to handle: %s"), *Bridge->PrintObjectFromNetRefHandle(Handle))
161   Возвращает nullptr
164 Объявляет — const FNetObjectReference ActorReference = Bridge->GetOrCreateObjectReference(Actor);
166 Объявляет — TUniquePtr<FBaseActorNetCreationHeader> BaseHeader;
169 Если (!ActorReference.GetRefHandle().IsDynamic())
171   Вызывает BaseHeader.Reset(new FStaticActorNetCreationHeader)
173 Иначе
175   Если (Bridge->IsNetRefHandlePreRegistered(Handle))
177     Вызывает BaseHeader.Reset(new FPreRegisteredActorNetCreationHeader)
179   Иначе
181     Вызывает BaseHeader.Reset(new FDynamicActorNetCreationHeader)
186 Объявляет — const bool bSuccess = FillHeader(BaseHeader.Get(), Handle, Actor);
188 Возвращает bSuccess ? MoveTemp(BaseHeader) : nullptr
```

<a id="sym-1339566"></a>

## UNetActorFactory::FillHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 191 · function

```
bool UNetActorFactory::FillHeader(UE::Net::FBaseActorNetCreationHeader * BaseHeader,UE::Net::FNetRefHandle Handle,AActor * Actor)
```

AST · строки 191–282

```
193 Объявляет — using namespace UE::Net;
195 Если (!BaseHeader->IsDynamic())
197   Объявляет — FStaticActorNetCreationHeader* Header = static_cast<FStaticActorNetCreationHeader*>(BaseHeader);
200   Записывает в Header->ObjectReference значение Bridge->GetOrCreateObjectReference(Actor)
200   Операция — ;
202 Иначе
202   Если (BaseHeader->IsPreregistered())
206   Иначе
208     Объявляет — FDynamicActorNetCreationHeader* Header = static_cast<FDynamicActorNetCreationHeader*>(BaseHeader);
211     Объявляет — UObject* Archetype = nullptr;
212     Объявляет — UObject* ActorLevel = nullptr;
216     Если (const UChildActorComponent* CAC = Actor->GetParentComponent())
218       Записывает в Archetype значение CAC->GetSpawnableChildActorTemplate()
221     Если (Archetype == nullptr)
223       Записывает в Archetype значение Actor->GetArchetype()
226     Записывает в ActorLevel значение Actor->GetLevel()
228     Вызывает check(Archetype != nullptr)
229     Вызывает check(Actor->NeedsLoadForClient())
230     Вызывает check(Archetype->NeedsLoadForClient())
232     Объявляет — UEngineReplicationBridge* EngineBridge = CastChecked<UEngineReplicationBridge>(Bridge);
235     Записывает в Header->ArchetypeReference значение Bridge->GetOrCreateObjectReference(Archetype)
236     Записывает в Header->bUsePersistentLevel значение (UE::Net::Private::SerializeNewActorOverrideLevel == 0) || (EngineBridge->GetNetDriver()->GetWorld()->PersistentLevel == ActorLevel)
238     Если (!Header->bUsePersistentLevel)
240       Записывает в Header->LevelReference значение Bridge->GetOrCreateObjectReference(ActorLevel)
243     Если (const USceneComponent* RootComponent = Actor->GetRootComponent())
245       Записывает в Header->SpawnInfo.Location значение FRepMovement::RebaseOntoZeroOrigin(Actor->GetActorLocation(), Actor)
246       Записывает в Header->SpawnInfo.Rotation значение Actor->GetActorRotation()
247       Записывает в Header->SpawnInfo.Scale значение Actor->GetActorScale()
248       Объявляет — FVector Scale = Actor->GetActorScale();
250       Если (USceneComponent* AttachParent = RootComponent->GetAttachParent())
256         Объявляет — FTransform ParentToWorld = AttachParent->GetSocketTransform(RootComponent->GetAttachSocketName());
257         Записывает в Scale значение Scale * ParentToWorld.GetSafeScaleReciprocal(ParentToWorld.GetScale3D())
260       Записывает в Header->SpawnInfo.Scale значение Scale
261       Записывает в Header->SpawnInfo.Velocity значение Actor->GetVelocity()
263     Иначе
265       Вызывает check(!Header->SpawnInfo.Location.ContainsNaN())
271 Объявляет — FOutBunch Bunch(UE::Net::Private::SerializeNewActorMaxBunchSize);
272 Вызывает Actor->OnSerializeNewActor(Bunch)
273 Записывает в BaseHeader->CustomCreationDataBitCount значение IntCastChecked<uint16>(Bunch.GetNumBits())
274 Если (BaseHeader->CustomCreationDataBitCount > 0)
276   Вызывает BaseHeader->CustomCreationData.SetNumZeroed(Align(Bunch.GetNumBytes(), 4))
277   Вызывает FMemory::Memcpy(BaseHeader->CustomCreationData.GetData(), Bunch.GetData(), Bunch.GetNumBytes())
281 Возвращает true
```

<a id="sym-1339567"></a>

## UNetActorFactory::SerializeHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 284 · function

```
bool UNetActorFactory::SerializeHeader(const UE::Net::FCreationHeaderContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

AST · строки 284–303

```
286 Объявляет — using namespace UE::Net;
288 Объявляет — FNetBitStreamWriter* Writer = Context.Serialization.GetBitStreamWriter();
290 Объявляет — const FBaseActorNetCreationHeader* BaseActorHeader = static_cast<const FBaseActorNetCreationHeader*>(Header);
293 Объявляет — const bool bIsDynamic = Writer->WriteBool(BaseActorHeader->IsDynamic());
295 Если (bIsDynamic)
297   Объявляет — const bool bIsPreRegistered = Writer->WriteBool(BaseActorHeader->IsPreregistered());
301 Возвращает BaseActorHeader->Serialize(Context)
```

<a id="sym-1339568"></a>

## UNetActorFactory::CreateAndDeserializeHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 305 · function

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetActorFactory::CreateAndDeserializeHeader(const UE::Net::FCreationHeaderContext & Context)
```

AST · строки 305–337

```
307 Объявляет — using namespace UE::Net;
309 Объявляет — TUniquePtr<FBaseActorNetCreationHeader> Header;
311 Объявляет — FNetBitStreamReader* Writer = Context.Serialization.GetBitStreamReader();
314 Объявляет — const bool bIsDynamic = Writer->ReadBool();
315 Если (bIsDynamic)
317   Объявляет — const bool bIsPreRegistered = Writer->ReadBool();
319   Если (!bIsPreRegistered)
321     Вызывает Header.Reset(new FDynamicActorNetCreationHeader)
323   Иначе
325     Вызывает Header.Reset(new FPreRegisteredActorNetCreationHeader)
328 Иначе
330   Вызывает Header.Reset(new FStaticActorNetCreationHeader)
334 Вызывает Header->Deserialize(Context)
336 Возвращает Header
```

<a id="sym-1339569"></a>

## UNetActorFactory::InstantiateReplicatedObjectFromHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 339 · function

```
UNetObjectFactory::FInstantiateResult UNetActorFactory::InstantiateReplicatedObjectFromHeader(const FInstantiateContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

AST · строки 339–502

```
341 Объявляет — using namespace UE::Net;
342 Объявляет — using namespace UE::Net::Private;
344 Вызывает LLM_SCOPE(ELLMTag::EngineMisc)
345 Вызывает IRIS_PROFILER_SCOPE(NetActorFactory_InstantiateReplicatedObjectFromHeader)
347 Объявляет — UEngineReplicationBridge* ActorBridge = CastChecked<UEngineReplicationBridge>(Bridge);
348 Объявляет — UNetDriver* NetDriver = ActorBridge->GetNetDriver();
350 Объявляет — const FBaseActorNetCreationHeader* BaseHeader = static_cast<const FBaseActorNetCreationHeader*>(Header);
353 Если (!BaseHeader->IsDynamic())
355   Объявляет — const FStaticActorNetCreationHeader* StaticHeader = static_cast<const FStaticActorNetCreationHeader*>(Header);
357   Объявляет — AActor* Actor = Cast<AActor>(ActorBridge->ResolveObjectReference(StaticHeader->ObjectReference, Context.ResolveContext));
358   Если (!Actor)
360     Объявляет — FInstantiateResult InstantiateResult;
361     Если (UE_LOG_ACTIVE(LogIris, Error))
363       Объявляет — const FString FailedObjectReferenceStr = ActorBridge->DescribeObjectReference(StaticHeader->ObjectReference, Context.ResolveContext);
364       Вызывает UE_LOGF(LogIris, Error, "UNetActorFactory::InstantiateNetObjectFromHeader Failed to resolve ObjectReference: %ls . Could not find static actor.", *FailedObjectReferenceStr)
365       Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("Static actor not found. ObjectReference: %s"), *FailedObjectReferenceStr)
367     Возвращает InstantiateResult
370   Вызывает UE_LOGF(LogIris, Verbose, "UNetActorFactory::InstantiateNetObjectFromHeader Found static Actor: %ls using ObjectReference: %ls", ToCStr(Actor->GetPathName()), *ActorBridge->DescribeObjectReference(StaticHeader->ObjectReference, Context.ResolveContext))
372   Объявляет — FInstantiateResult Result { .Instance = Actor };
374   Если (NetDriver->ShouldClientDestroyActor(Actor))
376     Обновляет Result.Flags операцией |= с EReplicationBridgeCreateNetRefHandleResultFlags::AllowDestroyInstanceFromRemote
379   Возвращает Result
383 Если (BaseHeader->IsPreregistered())
387   Объявляет — AActor* FoundActor = Cast<AActor>(Bridge->GetPreRegisteredObject(Context.Handle));
388   Если (!FoundActor)
390     Объявляет — FInstantiateResult InstantiateResult;
391     Если (UE_LOG_ACTIVE(LogIris, Error))
393       Вызывает UE_LOGF(LogIris, Error, "UNetActorFactory::InstantiateReplicatedObjectFromHeader Unable to find pre-registered actor: %ls", *Context.Handle.ToString())
394       Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("Pre-registered actor not found. Handle: %s"), *Context.Handle.ToString())
396     Возвращает InstantiateResult
399   Объявляет — FInstantiateResult Result{ .Instance = FoundActor };
401   Если (NetDriver->ShouldClientDestroyActor(FoundActor))
403     Обновляет Result.Flags операцией |= с EReplicationBridgeCreateNetRefHandleResultFlags::AllowDestroyInstanceFromRemote
406   Возвращает Result
410 Объявляет — const FDynamicActorNetCreationHeader* DynamicHeader = static_cast<const FDynamicActorNetCreationHeader*>(Header);
413 Объявляет — AActor* Archetype = Cast<AActor>(Bridge->ResolveObjectReference(DynamicHeader->ArchetypeReference, Context.ResolveContext));
414 Если (!Archetype)
416   Объявляет — FInstantiateResult InstantiateResult;
417   Если (UE_LOG_ACTIVE(LogIris, Error))
419     Объявляет — const FString FailedArchetypeReferenceStr = Bridge->DescribeObjectReference(DynamicHeader->ArchetypeReference, Context.ResolveContext);
420     Вызывает UE_LOGF(LogIris, Error, "UNetActorFactory::InstantiateNetObjectFromHeader Unable to instantiate actor, failed to resolve archetype: %ls", *FailedArchetypeReferenceStr)
421     Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("Actor archetype not found. Archetype: %s"), *FailedArchetypeReferenceStr)
423   Возвращает InstantiateResult
427 Объявляет — ULevel* Level = nullptr;
428 Если (!DynamicHeader->bUsePersistentLevel)
430   Записывает в Level значение Cast<ULevel>(Bridge->ResolveObjectReference(DynamicHeader->LevelReference, Context.ResolveContext))
433 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Archetype->GetPackage(), ELLMTagSet::Assets)
434 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Archetype->GetClass(), ELLMTagSet::AssetClasses)
435 Вызывает UE_TRACE_METADATA_SCOPE_ASSET(Archetype, Archetype->GetClass())
442 Вызывает check(Level == nullptr || Level->GetWorld() != nullptr)
444 Объявляет — FActorSpawnParameters SpawnInfo;
445 Записывает в SpawnInfo.Template значение Archetype
446 Записывает в SpawnInfo.OverrideLevel значение Level
447 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
448 Записывает в SpawnInfo.bRemoteOwned значение true
449 Записывает в SpawnInfo.bNoFail значение true
451 Объявляет — UWorld* World = NetDriver->GetWorld();
452 Объявляет — FVector SpawnLocation = FRepMovement::RebaseOntoLocalOrigin(DynamicHeader->SpawnInfo.Location, World->OriginLocation);
454 Объявляет — AActor* Actor = World->SpawnActorAbsolute(Archetype->GetClass(), FTransform(DynamicHeader->SpawnInfo.Rotation, SpawnLocation), SpawnInfo);
457 Если (!Actor)
459   Объявляет — FInstantiateResult InstantiateResult;
460   Если (UE_LOG_ACTIVE(LogIris, Error))
462     Объявляет — const FString ArchetypeNameStr = GetNameSafe(Archetype);
463     Объявляет — const FString ObjectReferenceStr = Bridge->DescribeObjectReference(DynamicHeader->ArchetypeReference, Context.ResolveContext);
464     Вызывает ensureMsgf(Actor, TEXT("UNetActorFactory::InstantiateNetObjectFromHeader SpawnActor failed. Used Archetype: %s ObjectReference: %s"), *ArchetypeNameStr, *ObjectReferenceStr)
465     Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("SpawnActor failed. Archetype: %s, ObjectReference: %s"), *ArchetypeNameStr, *ObjectReferenceStr)
467   Иначе
470     Вызывает ensureMsgf(Actor, TEXT("UNetActorFactory::InstantiateNetObjectFromHeader SpawnActor failed. Used Archetype: %s ObjectReference: %s"), *GetNameSafe(Archetype), *Bridge->DescribeObjectReference(DynamicHeader->ArchetypeReference, Context.ResolveContext))
472   Возвращает InstantiateResult
475 Объявляет — static constexpr float Epsilon = UE_KINDA_SMALL_NUMBER;
478 Если (!DynamicHeader->SpawnInfo.Velocity.Equals(DefaultSpawnInfo.Velocity, Epsilon))
480   Вызывает Actor->PostNetReceiveVelocity(DynamicHeader->SpawnInfo.Velocity)
484 Если (!DynamicHeader->SpawnInfo.Scale.Equals(DefaultSpawnInfo.Scale, Epsilon))
486   Вызывает Actor->SetActorRelativeScale3D(DynamicHeader->SpawnInfo.Scale)
489 Объявляет — FInstantiateResult Result { .Instance = Actor };
491 Если (NetDriver->ShouldClientDestroyActor(Actor))
493   Обновляет Result.Flags операцией |= с EReplicationBridgeCreateNetRefHandleResultFlags::AllowDestroyInstanceFromRemote
496 Вызывает UE_LOGF(LogIris, Verbose, "UNetActorFactory::InstantiateNetObjectFromHeader Spawned Actor: %ls using Archetype: %ls", *Actor->GetPathName(), *GetNameSafe(Archetype))
499 Вызывает Actor->SetActorIsPendingPostNetInit(true)
501 Возвращает Result
```

<a id="sym-1339570"></a>

## UNetActorFactory::PostInstantiation

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 504 · function

```
void UNetActorFactory::PostInstantiation(const FPostInstantiationContext & Context)
```

AST · строки 504–535

```
506 Объявляет — using namespace UE::Net;
508 Объявляет — AActor* Actor = CastChecked<AActor>(Context.Instance);
509 Если (!Actor)
511   Завершает вызов без значения
514 Объявляет — UEngineReplicationBridge* ActorBridge = CastChecked<UEngineReplicationBridge>(Bridge);
515 Объявляет — UNetDriver* NetDriver = ActorBridge->GetNetDriver();
517 Объявляет — const FBaseActorNetCreationHeader* BaseHeader = static_cast<const FBaseActorNetCreationHeader*>(Context.Header);
521 Объявляет — UNetConnection* Connection = NetDriver->GetConnectionByHandle(FConnectionHandle(Context.ConnectionId));
522 Объявляет — FInBunch Bunch(Connection, const_cast<uint8*>(BaseHeader->CustomCreationData.GetData()), BaseHeader->CustomCreationDataBitCount);
523 Вызывает Actor->OnActorChannelOpen(Bunch, Connection)
525 Если (Bunch.IsError() || Bunch.GetBitsLeft() != 0)
527   Вызывает UE_LOGF(LogIris, Error, "UNetActorFactory::PostInstantiation deserialization error in OnActorChannelOpen for Actor: %ls", *Actor->GetPathName())
528   Вызывает check(false)
529   Завершает вызов без значения
534 Вызывает ActorBridge->WakeUpObjectInstantiatedFromRemote(Actor)
```

<a id="sym-1339571"></a>

## UNetActorFactory::PostInit

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 537 · function

```
void UNetActorFactory::PostInit(const FPostInitContext & Context)
```

AST · строки 537–557

```
539 Объявляет — AActor* Actor = CastChecked<AActor>(Context.Instance);
540 Если (Actor)
543   Вызывает Actor->SetActorIsPendingPostNetInit(false)
546   Если (Context.Handle.IsDynamic())
548     Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(PostNetInit)
549     Вызывает QUICK_SCOPE_CYCLE_COUNTER(Stat_PostNetInit)
550     Вызывает LLM_SCOPE_BYNAME(TEXT("UObject/NetworkPostInit"))
551     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Actor->GetPackage(), ELLMTagSet::Assets)
552     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Actor->GetClass(), ELLMTagSet::AssetClasses)
553     Вызывает UE_TRACE_METADATA_SCOPE_ASSET(Actor, Actor->GetClass())
554     Вызывает Actor->PostNetInit()
```

<a id="sym-1339572"></a>

## UNetActorFactory::SubObjectCreatedFromReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 559 · function

```
void UNetActorFactory::SubObjectCreatedFromReplication(UE::Net::FNetRefHandle RootObject,UE::Net::FNetRefHandle SubObjectCreated)
```

AST · строки 559–567

```
561 Объявляет — AActor* RootActor = Cast<AActor>(Bridge->GetReplicatedObject(RootObject));
562 Объявляет — UObject* SubObject = Bridge->GetReplicatedObject(SubObjectCreated);
563 Если (IsValid(RootActor) && IsValid(SubObject))
565   Вызывает RootActor->OnSubobjectCreatedFromReplication(SubObject)
```

<a id="sym-1339573"></a>

## UNetActorFactory::SubObjectDetachedFromReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 569 · function

```
void UNetActorFactory::SubObjectDetachedFromReplication(const FDetachContext & Context,const FSubObjectDetachContext & SubObjectContext)
```

AST · строки 569–595

```
571 Объявляет — using namespace UE::Net;
573 Если (!Context.DetachedInstance)
575   Завершает вызов без значения
578 Если (Context.Reason == EDetachReason::TornOff)
580   Завершает вызов без значения
583 Объявляет — const bool bIsStable = Context.DetachedInstance->IsNameStableForNetworking();
584 Объявляет — const bool bWillBeDestroyed = !bIsStable;
586 Если (!bWillBeDestroyed)
588   Завершает вызов без значения
591 Если (AActor* ActorOwner = Cast<AActor>(SubObjectContext.RootObject))
593   Вызывает ActorOwner->OnSubobjectDestroyFromReplication(Context.DetachedInstance)
```

<a id="sym-1339574"></a>

## UNetActorFactory::DetachedFromReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 597 · function

```
void UNetActorFactory::DetachedFromReplication(const FDetachContext & Context,const TOptional<FSubObjectDetachContext> & SubObjectContext)
```

AST · строки 597–632

```
599 Объявляет — using namespace UE::Net;
601 Объявляет — AActor* Actor = Cast<AActor>(Context.DetachedInstance);
602 Если (!Actor)
605   Завершает вызов без значения
608 Объявляет — UEngineReplicationBridge* ActorBridge = CastChecked<UEngineReplicationBridge>(Bridge);
609 Объявляет — UNetDriver* NetDriver = ActorBridge->GetNetDriver();
611 Объявляет — const bool bIsDynamic = !Actor->IsNameStableForNetworking();
612 Объявляет — const bool bCanBeDestroyed = (bIsDynamic || Context.Reason == EDetachReason::StaticDestroyed) && NetDriver->ShouldClientDestroyActor(Actor);
614 Если (Context.Reason == EDetachReason::TornOff)
616   Если (!NetDriver->ShouldClientDestroyTearOffActors())
618     Вызывает NetDriver->ClientSetActorTornOff(Actor)
620   Иначе
620     Если (bCanBeDestroyed)
622       Вызывает Actor->PreDestroyFromReplication()
623       Вызывает Actor->Destroy(true)
626 Иначе
626   Если (bCanBeDestroyed)
629     Вызывает Actor->PreDestroyFromReplication()
630     Вызывает Actor->Destroy(true)
```

<a id="sym-1339575"></a>

## UNetActorFactory::GetWorldInfo

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 634 · function

```
TOptional<UNetActorFactory::FWorldInfoData> UNetActorFactory::GetWorldInfo(const FWorldInfoContext & Context) const
```

AST · строки 634–663

```
636 Объявляет — using namespace UE::Net;
638 Объявляет — const AActor* Actor = Cast<AActor>(Context.Instance);
639 Если (!Actor)
642   Вызывает UE_LOGF( LogIris, VeryVerbose, "UNetActorFactory::GetWorldInfo requested for non-existent actor (likely destroyed): %ls | NetRefHandle: %ls", *GetNameSafe(Context.Instance), *Context.Handle.ToString())
648   Возвращает NullOpt
651 Объявляет — FWorldInfoData OutData;
653 Если (EnumHasAnyFlags(Context.InfoRequested, EWorldInfoRequested::Location))
655   Записывает в OutData.WorldLocation значение Actor->GetActorLocation()
657 Если (EnumHasAnyFlags(Context.InfoRequested, EWorldInfoRequested::CullDistance))
659   Записывает в OutData.CullDistance значение Actor->GetNetCullDistanceSquared() > 0.0f ? FMath::Sqrt(Actor->GetNetCullDistanceSquared()) : 0.0f
662 Возвращает OutData
```

<a id="sym-1339576"></a>

## UE::Net::FBaseActorNetCreationHeader::GetFactorySpawnFlags

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 672 · function

```
EActorNetSpawnInfoFlags UE::Net::FBaseActorNetCreationHeader::GetFactorySpawnFlags(const UNetActorFactory * ActorFactory) const
```

AST · строки 672–675

```
674 Возвращает ActorFactory->SpawnInfoFlags
```

<a id="sym-1339577"></a>

## UE::Net::FBaseActorNetCreationHeader::Serialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 677 · function

```
bool UE::Net::FBaseActorNetCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

AST · строки 677–689

```
679 Объявляет — FNetBitStreamWriter* Writer = Context.Serialization.GetBitStreamWriter();
681 Объявляет — const bool bHasCustomCreationData = Writer->WriteBool(CustomCreationDataBitCount > 0);
682 Если (bHasCustomCreationData)
684   Вызывает Writer->WriteBits(CustomCreationDataBitCount - 1U, 16U)
685   Вызывает Writer->WriteBitStream(reinterpret_cast<const uint32*>(CustomCreationData.GetData()), 0U, CustomCreationDataBitCount)
688 Возвращает Writer->IsOverflown() == false
```

<a id="sym-1339578"></a>

## UE::Net::FBaseActorNetCreationHeader::Deserialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 691 · function

```
bool UE::Net::FBaseActorNetCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

AST · строки 691–704

```
693 Объявляет — FNetBitStreamReader* Reader = Context.Serialization.GetBitStreamReader();
695 Объявляет — const bool bHasCustomCreationData = Reader->ReadBool();
696 Если (bHasCustomCreationData)
698   Записывает в CustomCreationDataBitCount значение 1U + Reader->ReadBits(16U)
699   Вызывает CustomCreationData.SetNumZeroed(((CustomCreationDataBitCount + 31U) & ~31U) >> 3U)
700   Вызывает Reader->ReadBitStream(reinterpret_cast<uint32*>(CustomCreationData.GetData()), CustomCreationDataBitCount)
703 Возвращает Reader->IsOverflown() == false
```

<a id="sym-1339579"></a>

## UE::Net::FStaticActorNetCreationHeader::Serialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 710 · function

```
bool UE::Net::FStaticActorNetCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

AST · строки 710–715

```
712 Вызывает WriteFullNetObjectReference(Context.Serialization, ObjectReference)
714 Возвращает Super::Serialize(Context)
```

<a id="sym-1339580"></a>

## UE::Net::FStaticActorNetCreationHeader::Deserialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 717 · function

```
bool UE::Net::FStaticActorNetCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

AST · строки 717–722

```
719 Вызывает ReadFullNetObjectReference(Context.Serialization, ObjectReference)
721 Возвращает Super::Deserialize(Context)
```

<a id="sym-1339581"></a>

## UE::Net::FStaticActorNetCreationHeader::ToString

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 725 · function

```
FString UE::Net::FStaticActorNetCreationHeader::ToString() const
```

AST · строки 725–733

```
727 Возвращает FString::Printf(TEXT("\n\tFStaticActorNetCreationHeader (ProtocolId:0x%x):\n\t" "ObjectReference=%s\n\t" "CustomCreationData=%u bits"), GetProtocolId(), *ObjectReference.ToString(), CustomCreationDataBitCount)
```

<a id="sym-1339582"></a>

## UE::Net::FDynamicActorNetCreationHeader::Serialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 739 · function

```
bool UE::Net::FDynamicActorNetCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

AST · строки 739–772

```
741 Объявляет — using namespace UE::Net;
742 Объявляет — using namespace UE::Net::Private;
744 Объявляет — const UNetActorFactory* ActorFactory = CastChecked<UNetActorFactory>(Context.Factory);
746 Объявляет — FNetBitStreamWriter* Writer = Context.Serialization.GetBitStreamWriter();
749 Вызывает WriteFullNetObjectReference(Context.Serialization, ArchetypeReference)
752 Если (!Writer->WriteBool(bUsePersistentLevel))
754   Вызывает WriteFullNetObjectReference(Context.Serialization, LevelReference)
757 Объявляет — const EActorNetSpawnInfoFlags SpawnFlags = GetFactorySpawnFlags(ActorFactory);
758 Объявляет — const bool bQuantizeLocation = EnumHasAnyFlags(SpawnFlags, EActorNetSpawnInfoFlags::QuantizeLocation);
759 Объявляет — const bool bQuantizeScale = EnumHasAnyFlags(SpawnFlags, EActorNetSpawnInfoFlags::QuantizeScale);
760 Объявляет — const bool bQuantizeVelocity = EnumHasAnyFlags(SpawnFlags, EActorNetSpawnInfoFlags::QuantizeVelocity);
763 Вызывает WriteConditionallyQuantizedVector(Writer, SpawnInfo.Location, ActorFactory->DefaultSpawnInfo.Location, bQuantizeLocation)
764 Вызывает WriteConditionallyQuantizedVector(Writer, SpawnInfo.Scale, ActorFactory->DefaultSpawnInfo.Scale, bQuantizeScale)
765 Вызывает WriteConditionallyQuantizedVector(Writer, SpawnInfo.Velocity, ActorFactory->DefaultSpawnInfo.Velocity, bQuantizeVelocity)
768 Объявляет — static constexpr float RotationEpsilon = 0.001f;
769 Вызывает WriteRotator(Writer, SpawnInfo.Rotation, ActorFactory->DefaultSpawnInfo.Rotation, RotationEpsilon)
771 Возвращает Super::Serialize(Context)
```

<a id="sym-1339583"></a>

## UE::Net::FDynamicActorNetCreationHeader::Deserialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 774 · function

```
bool UE::Net::FDynamicActorNetCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

AST · строки 774–800

```
776 Объявляет — using namespace UE::Net;
777 Объявляет — using namespace UE::Net::Private;
779 Объявляет — const UNetActorFactory* ActorFactory = CastChecked<UNetActorFactory>(Context.Factory);
781 Объявляет — FNetBitStreamReader* Reader = Context.Serialization.GetBitStreamReader();
784 Вызывает ReadFullNetObjectReference(Context.Serialization, ArchetypeReference)
786 Записывает в bUsePersistentLevel значение Reader->ReadBool()
787 Если (!bUsePersistentLevel)
789   Вызывает ReadFullNetObjectReference(Context.Serialization, LevelReference)
793 Вызывает ReadConditionallyQuantizedVector(Reader, SpawnInfo.Location, ActorFactory->DefaultSpawnInfo.Location)
794 Вызывает ReadConditionallyQuantizedVector(Reader, SpawnInfo.Scale, ActorFactory->DefaultSpawnInfo.Scale)
795 Вызывает ReadConditionallyQuantizedVector(Reader, SpawnInfo.Velocity, ActorFactory->DefaultSpawnInfo.Velocity)
797 Вызывает ReadRotator(Reader, SpawnInfo.Rotation, ActorFactory->DefaultSpawnInfo.Rotation)
799 Возвращает Super::Deserialize(Context)
```

<a id="sym-1339584"></a>

## UE::Net::FDynamicActorNetCreationHeader::ToString

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 803 · function

```
FString UE::Net::FDynamicActorNetCreationHeader::ToString() const
```

AST · строки 803–823

```
805 Возвращает FString::Printf(TEXT("\n\tFDynamicActorNetCreationHeader (ProtocolId:0x%x):\n\t" "ArchetypeReference=%s\n\t" "SpawnInfo.Location=%s\n\t" "SpawnInfo.Rotation=%s\n\t" "SpawnInfo.Scale=%s\n\t" "SpawnInfo.Velocity=%s\n\t" "bUsePersistentLevel=%s\n\t" "LevelReference=%s\n\t" "CustomCreationData=%u bits"), GetProtocolId(), *ArchetypeReference.ToString(), *SpawnInfo.Location.ToCompactString(), *SpawnInfo.Rotation.ToCompactString(), *SpawnInfo.Scale.ToCompactString(), *SpawnInfo.Velocity.ToCompactString(), bUsePersistentLevel?TEXT("True"):TEXT("False"), *LevelReference.ToString(), CustomCreationDataBitCount)
```

<a id="sym-1339585"></a>

## UE::Net::FPreRegisteredActorNetCreationHeader::Serialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 828 · function

```
bool UE::Net::FPreRegisteredActorNetCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

Возвращает результат Super::Serialize с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–832

```
831 Возвращает Super::Serialize(Context)
```

<a id="sym-1339586"></a>

## UE::Net::FPreRegisteredActorNetCreationHeader::Deserialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 834 · function

```
bool UE::Net::FPreRegisteredActorNetCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

Возвращает результат Super::Deserialize с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–838

```
837 Возвращает Super::Deserialize(Context)
```

<a id="sym-1339587"></a>

## UE::Net::FPreRegisteredActorNetCreationHeader::ToString

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetActorFactory.cpp, строка 840 · function

```
FString UE::Net::FPreRegisteredActorNetCreationHeader::ToString() const
```

AST · строки 840–846

```
842 Возвращает FString::Printf(TEXT("\n\tFPreRegisteredActorNetCreationHeader (ProtocolId:0x%x):\n\t" "CustomCreationData=%u bits"), GetProtocolId(), CustomCreationDataBitCount)
```

<a id="sym-1339588"></a>

## UE::Net::InitEngineNetObjectFactories

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetEngineFactories.cpp, строка 19 · function

```
void UE::Net::InitEngineNetObjectFactories()
```

AST · строки 19–30

```
21 Объявляет — using namespace UE::Net::Private;
23 Если (ensure(bAreFactoriesRegistered == false))
25   Вызывает FNetObjectFactoryRegistry::RegisterFactory(UNetActorFactory::StaticClass(), UNetActorFactory::GetFactoryName())
26   Вызывает FNetObjectFactoryRegistry::RegisterFactory(UNetSubObjectFactory::StaticClass(), UNetSubObjectFactory::GetFactoryName())
27   Вызывает FNetObjectFactoryRegistry::RegisterFactory(UNetRootObjectFactory::StaticClass(), UNetRootObjectFactory::GetFactoryName())
28   Записывает в bAreFactoriesRegistered значение true
```

<a id="sym-1339589"></a>

## UE::Net::ShutdownEngineNetObjectFactories

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetEngineFactories.cpp, строка 32 · function

```
void UE::Net::ShutdownEngineNetObjectFactories()
```

AST · строки 32–43

```
34 Объявляет — using namespace UE::Net::Private;
36 Если (bAreFactoriesRegistered)
38   Вызывает FNetObjectFactoryRegistry::UnregisterFactory(UNetActorFactory::GetFactoryName())
39   Вызывает FNetObjectFactoryRegistry::UnregisterFactory(UNetSubObjectFactory::GetFactoryName())
40   Вызывает FNetObjectFactoryRegistry::UnregisterFactory(UNetRootObjectFactory::GetFactoryName())
41   Записывает в bAreFactoriesRegistered значение false
```

<a id="sym-1339590"></a>

## UE::Net::FNetRootObjectAdapter::FNetRootObjectAdapter

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 27 · function

```
UE::Net::FNetRootObjectAdapter::FNetRootObjectAdapter(const FRootObjectSettings & Settings)
```

Передаёт управление Configure с аргументами Settings. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Configure(Settings)
```

<a id="sym-1339591"></a>

## UE::Net::FNetRootObjectAdapter::InitAdapter

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 32 · function

```
void UE::Net::FNetRootObjectAdapter::InitAdapter(UObject * ReplicatedObject)
```

AST · строки 32–54

```
34 Вызывает check(ReplicatedObject)
36 Если (!ReplicatedObject->IsSupportedForNetworking())
38   Вызывает ensureMsgf(false, TEXT("Can't replicate %s unless IsSupportedForNetworking is true"), *GetNameSafe(ReplicatedObject))
39   Завершает вызов без значения
42 Если (ReplicatedObject->IsNameStableForNetworking() && !ReplicatedObject->IsFullNameStableForNetworking())
44   Вызывает UE_LOGF(LogIris, Error, "RootObject %ls is stable, but not all of it's Outer are stable. This is not supported and the object needs to be forced dynamic to be able to replicate autonomously.", *GetNameSafe(ReplicatedObject))
46   Вызывает ensureMsgf(false, TEXT("Cannot replicate %s because it's stable but not all of it's Outers are stable."), *GetNameSafe(ReplicatedObject))
47   Завершает вызов без значения
50 Записывает в WeakReplicatedObject значение ReplicatedObject
51 Вызывает check(WeakReplicatedObject.IsValid())
53 Записывает в bIsInitialized значение true
```

<a id="sym-1339592"></a>

## UE::Net::FNetRootObjectAdapter::DeinitAdapter

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 56 · function

```
void UE::Net::FNetRootObjectAdapter::DeinitAdapter()
```

AST · строки 56–64

```
58 Вызывает ensureMsgf(!bIsReplicating, TEXT("DeinitAdapter on %s called while the object is still replicating. The object will stay in the replication system!"), *GetNameSafe(WeakReplicatedObject.Get()))
60 Вызывает WeakReplicatedObject.Reset()
61 Вызывает WeakLevel.Reset()
63 Записывает в bIsInitialized значение false
```

<a id="sym-1339593"></a>

## UE::Net::FNetRootObjectAdapter::Configure

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 66 · function

```
void UE::Net::FNetRootObjectAdapter::Configure(const FRootObjectSettings & Settings)
```

AST · строки 66–81

```
68 Если (bIsReplicating)
70   Вызывает ensureMsgf(!bIsReplicating, TEXT("Cannot configure: %s after it started replicating"), *GetNameSafe(WeakReplicatedObject.Get()))
71   Завершает вызов без значения
74 Вызывает ensureMsgf(Settings.bIsAlwaysRelevant != Settings.bIsNotRouted, TEXT("Wrong config for: %s. Setting must be either exclusively AlwaysRelevant or bNotRouted."), *GetNameSafe(WeakReplicatedObject.Get()))
76 Записывает в bIsAlwaysRelevant значение Settings.bIsAlwaysRelevant
77 Записывает в bIsNotRouted значение Settings.bIsNotRouted
78 Записывает в bOnlyReplicateWhenLinked значение Settings.bOnlyReplicateWhenLinked
80 Записывает в ExplicitNetFactoryName значение Settings.FactoryName
```

<a id="sym-1339594"></a>

## UE::Net::FNetRootObjectAdapter::SetAttachedLevel

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 83 · function

```
void UE::Net::FNetRootObjectAdapter::SetAttachedLevel(ULevel * InLevel,ELevelValidation LevelValidation)
```

AST · строки 83–114

```
85 Объявляет — TWeakObjectPtr<ULevel> NewWeakLevel(InLevel);
88 Если (NewWeakLevel.IsValid() && NewWeakLevel == WeakLevel)
90   Завершает вызов без значения
93 Если (bIsReplicating)
95   Вызывает ensureMsgf(!bIsReplicating, TEXT("Cannot set attached level after object: %s is replicating"), *GetNameSafe(WeakReplicatedObject.Get()))
96   Завершает вызов без значения
99 Ветка препроцессора — #if DO_ENSURE
100   Если (LevelValidation == ELevelValidation::All)
102     Если (WeakReplicatedObject.IsValid())
104       Объявляет — ULevel* RepObjectLevel = FindLevelForObject(WeakReplicatedObject.Get());
106       Вызывает ensureMsgf(RepObjectLevel == nullptr || RepObjectLevel == InLevel, TEXT("RootObjectAdapter for %s is using level: %s but the object has level: %s as an outer. If that is intentional pass 'IgnoreObjectOuter' to disable this warning."), *GetNameSafe(WeakReplicatedObject.Get()), *GetNameSafe(InLevel->OwningWorld), *GetNameSafe(RepObjectLevel->OwningWorld))
112 Записывает в WeakLevel значение InLevel
113 Вызывает ensureMsgf(InLevel == nullptr || WeakLevel.IsValid(), TEXT("Cannot attach to an invalid level"))
```

<a id="sym-1339595"></a>

## UE::Net::FNetRootObjectAdapter::GetNetFactoryName

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 116 · function

```
FName UE::Net::FNetRootObjectAdapter::GetNetFactoryName() const
```

AST · строки 116–120

```
119 Возвращает ExplicitNetFactoryName.IsNone() ? UNetRootObjectFactory::GetFactoryName() : ExplicitNetFactoryName
```

<a id="sym-1339596"></a>

## UE::Net::FNetRootObjectAdapter::SetNetFactoryName

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 122 · function

```
void UE::Net::FNetRootObjectAdapter::SetNetFactoryName(FName InFactoryName)
```

AST · строки 122–128

```
124 Если (ensureMsgf(!bIsReplicating, TEXT("Cannot change factories after replication started")))
126   Записывает в ExplicitNetFactoryName значение InFactoryName
```

<a id="sym-1339597"></a>

## UE::Net::FNetRootObjectAdapter::ValidateRootObject

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 130 · function

```
bool UE::Net::FNetRootObjectAdapter::ValidateRootObject()
```

AST · строки 130–184

```
132 Если (!bIsInitialized)
134   Вызывает ensureMsgf(false, TEXT("FNetRootObjectAdapter must be initialized before starting replication"))
135   Возвращает false
138 Объявляет — UObject* ReplicatedObject = WeakReplicatedObject.Get();
139 Если (!ReplicatedObject)
141   Вызывает ensureMsgf(false, TEXT("FNetRootObjectAdapter cannot start replication without a valid object"))
142   Возвращает false
147 Объявляет — ULevel* AttachedLevel = WeakLevel.Get();
150 Если (AttachedLevel == nullptr)
152   Объявляет — ULevel* RepObjectLevel = FindLevelForObject(ReplicatedObject);
154   Если (!RepObjectLevel)
156     Вызывает ensureMsgf(false, TEXT("FNetRootObjectAdapter needs a ULevel to replicate object: %s"), *GetNameSafe(ReplicatedObject))
157     Возвращает false
160   Вызывает SetAttachedLevel(RepObjectLevel, ELevelValidation::IgnoreObjectOuter)
164 Объявляет — ULevel* Level = WeakLevel.Get();
165 Если (!Level)
167   Возвращает false
170 Объявляет — UWorld* World = Level->GetWorld();
171 Если (!World)
173   Вызывает ensureMsgf(World, TEXT("Level: %s does not have an owning world"), *GetNameSafe(Level))
174   Возвращает false
177 Если (World->bIsTearingDown)
179   Вызывает UE_LOGF(LogIris, Warning, "%s The world of %ls is being torn down.", __FUNCTION__, *GetNameSafe(ReplicatedObject))
180   Возвращает false
183 Возвращает true
```

<a id="sym-1339598"></a>

## UE::Net::FNetRootObjectAdapter::FindLevelForObject

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 186 · function

```
ULevel * UE::Net::FNetRootObjectAdapter::FindLevelForObject(UObject * InObject) const
```

AST · строки 186–202

```
188 Если (!InObject)
190   Возвращает nullptr
194 Объявляет — UWorld* World = InObject->GetWorld();
195 Если (World && World->PersistentLevel)
197   Возвращает World->PersistentLevel
201 Возвращает InObject->GetTypedOuter<ULevel>()
```

<a id="sym-1339599"></a>

## UE::Net::FNetRootObjectAdapter::StartReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 204 · function

```
void UE::Net::FNetRootObjectAdapter::StartReplication(ULevel * InLevel)
```

AST · строки 204–267

```
206 Если (bIsReplicating)
209   Завершает вызов без значения
212 Если (InLevel)
214   Вызывает SetAttachedLevel(InLevel)
218 Объявляет — const bool bValidForReplication = ValidateRootObject();
220 Если (!bValidForReplication)
222   Завершает вызов без значения
225 Объявляет — UObject* ReplicatedObject = WeakReplicatedObject.Get();
226 Вызывает check(ReplicatedObject)
227 Объявляет — ULevel* Level = WeakLevel.Get();
228 Вызывает check(Level)
229 Объявляет — UWorld* World = Level->GetWorld();
230 Вызывает check(World)
232 Вызывает UE_LOGF(LogIris, Verbose, "%s for: %ls (level: %ls)", __FUNCTION__, *GetNameSafe(ReplicatedObject), *GetNameSafe(Level))
235 Если (World->GetNetDriver() && !World->GetNetDriver()->IsUsingIrisReplication())
237   Вызывает ensureMsgf(false, TEXT("NetRootObjectAdapter is only compatible with the Iris replication system."))
238   Завершает вызов без значения
241 Объявляет — const FName NetFactoryName = GetNetFactoryName();
242 Объявляет — const FNetObjectFactoryId NetFactoryId = FNetObjectFactoryRegistry::GetFactoryIdFromName(NetFactoryName);
243 Если (UNLIKELY(NetFactoryId == InvalidNetObjectFactoryId))
245   Вызывает ensureMsgf(NetFactoryId != InvalidNetObjectFactoryId, TEXT("NetFactory: %s is not a valid factory name"), *NetFactoryName.ToString())
246   Завершает вызов без значения
249 Вызывает FReplicationSystemUtil::ForEachServerBridge(World, [&](UEngineReplicationBridge* Bridge) { const FNetRefHandle NetRefHandle = Bridge->StartReplicatingRootObject(ReplicatedObject, NetFactoryId); if (!NetRefHandle.IsValid()) { UE_LOGF(LogIris, Error, "%s Error starting replication for RootObject: %ls", __FUNCTION__, *GetNameSafe(ReplicatedObject)); ensure(false); return; } bIsReplicating = true; // Setup level filtering Bridge->AddRootObjectToContainerGroup(ReplicatedObject, Level); //TODO: Support a subobject list in the adapter ? })
```

<a id="sym-1339600"></a>

## UE::Net::FNetRootObjectAdapter::StartReplication::__anonc3e0c7650102

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 250 · function

```
UE::Net::FNetRootObjectAdapter::StartReplication::__anonc3e0c7650102(UEngineReplicationBridge* Bridge)
```

Лямбда AST · строки 250–266

```
249 Захват лямбды — [&]
251 Объявляет — const FNetRefHandle NetRefHandle = Bridge->StartReplicatingRootObject(ReplicatedObject, NetFactoryId);
253 Если (!NetRefHandle.IsValid())
255   Вызывает UE_LOGF(LogIris, Error, "%s Error starting replication for RootObject: %ls", __FUNCTION__, *GetNameSafe(ReplicatedObject))
256   Вызывает ensure(false)
257   Завершает вызов без значения
260 Записывает в bIsReplicating значение true
263 Вызывает Bridge->AddRootObjectToContainerGroup(ReplicatedObject, Level)
```

<a id="sym-1339601"></a>

## UE::Net::FNetRootObjectAdapter::StopReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 269 · function

```
void UE::Net::FNetRootObjectAdapter::StopReplication()
```

AST · строки 269–327

```
271 Если (!bIsReplicating)
274   Завершает вызов без значения
277 Объявляет — ULevel* Level = WeakLevel.Get();
278 Если (!Level)
280   Вызывает ensureMsgf(Level, TEXT("StopReplication for %s called after his level was destroyed"), *GetNameSafe(WeakReplicatedObject.Get()))
281   Завершает вызов без значения
284 Объявляет — UWorld* World = Level->GetWorld();
285 Если (!World)
287   Вызывает ensureMsgf(World, TEXT("Level: %s does not have an owning world"), *GetNameSafe(Level))
288   Завершает вызов без значения
291 Объявляет — UObject* ReplicatedObject = WeakReplicatedObject.GetEvenIfUnreachable();
292 Если (!ReplicatedObject)
294   Вызывает UE_CLOGF(!WeakReplicatedObject.IsExplicitlyNull(), LogIris, Warning, "%s failed because the root object was destroyed before StopReplication", __FUNCTION__)
296   Завершает вызов без значения
299 Вызывает UE_LOGF(LogIris, Verbose, "%s for: %ls (level: %ls)", __FUNCTION__, *GetNameSafe(ReplicatedObject), *GetNameSafe(Level))
302 Если (!DependentRootObjects.IsEmpty())
304   Вызывает UE_LOGF(LogIris, Warning, "%s for: %ls while still dependent to %d root objects. Dependencies will be cleared.", __FUNCTION__, *GetNameSafe(ReplicatedObject), DependentRootObjects.Num())
307   Вызывает DependentRootObjects.Empty()
310 Вызывает FReplicationSystemUtil::ForEachServerBridge(World, [&](UEngineReplicationBridge* Bridge) { FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(ReplicatedObject, EGetRefHandleFlags::EvenIfGarbage); if (!RefHandle.IsValid()) { // Already not replicated return; } //TODO: These default flags should probably be automatic or given by the bridge. const EEndReplicationFlags DefaultFlags = EEndReplicationFlags::Destroy | EEndReplicationFlags::DestroyNetHandle | EEndReplicationFlags::ClearNetPushId; // Stop replicating the object Bridge->StopReplicatingNetRefHandle(RefHandle, DefaultFlags); })
326 Записывает в bIsReplicating значение false
```

<a id="sym-1339602"></a>

## UE::Net::FNetRootObjectAdapter::StopReplication::__anonc3e0c7650202

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 311 · function

```
UE::Net::FNetRootObjectAdapter::StopReplication::__anonc3e0c7650202(UEngineReplicationBridge* Bridge)
```

Лямбда AST · строки 311–324

```
310 Захват лямбды — [&]
312 Объявляет — FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(ReplicatedObject, EGetRefHandleFlags::EvenIfGarbage);
313 Если (!RefHandle.IsValid())
316   Завершает вызов без значения
320 Объявляет — const EEndReplicationFlags DefaultFlags = EEndReplicationFlags::Destroy | EEndReplicationFlags::DestroyNetHandle | EEndReplicationFlags::ClearNetPushId;
323 Вызывает Bridge->StopReplicatingNetRefHandle(RefHandle, DefaultFlags)
```

<a id="sym-1339603"></a>

## UE::Net::FNetRootObjectAdapter::RelevantWith

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 329 · function

```
void UE::Net::FNetRootObjectAdapter::RelevantWith(const UObject * OtherReplicatedObject)
```

AST · строки 329–418

```
331 Вызывает check(OtherReplicatedObject)
333 Если (!bIsInitialized)
335   Вызывает ensureMsgf(bIsInitialized, TEXT("RootObjectAdapter cannot replicate unless it's initialized to an object"))
336   Завершает вызов без значения
339 Объявляет — UObject* MyReplicatedObject = WeakReplicatedObject.Get();
340 Если (!MyReplicatedObject)
342   Вызывает ensureMsgf(MyReplicatedObject, TEXT("RootObjectAdapter assigned to a destroyed object. Something went wrong"))
343   Завершает вызов без значения
346 Если (MyReplicatedObject == OtherReplicatedObject)
348   Вызывает ensureMsgf(MyReplicatedObject != OtherReplicatedObject, TEXT("Cannot call RelevantWith on yourself: %s"), *GetNameSafe(MyReplicatedObject))
349   Завершает вызов без значения
352 Объявляет — const bool bValidForReplication = ValidateRootObject();
354 Если (!bValidForReplication)
356   Завершает вызов без значения
359 Объявляет — ULevel* Level = WeakLevel.Get();
360 Вызывает check(Level)
361 Объявляет — UWorld* World = Level->GetWorld();
362 Вызывает check(World)
364 Вызывает UE_LOGF(LogIris, Verbose, "%s for: %ls | Attached to %ls | (level: %ls)", __FUNCTION__, *GetNameSafe(MyReplicatedObject), *GetNameSafe(OtherReplicatedObject), *GetNameSafe(Level))
368 Вызывает FReplicationSystemUtil::ForEachServerBridge(World, [&](UEngineReplicationBridge* Bridge) { // Find the handle of the object we will be dependent to const FNetRefHandle OtherRefHandle = Bridge->GetReplicatedRefHandle(OtherReplicatedObject); if (!OtherRefHandle.IsValid()) { UE_LOGF(LogIris, Error, "%s Cannot replicate: %ls with: %ls because the other object is not replicating", __FUNCTION__, *GetNameSafe(MyReplicatedObject), *GetNameSafe(OtherReplicatedObject)); ensure(false); return; } // Find the handle of it's root object const FNetRefHandle ParentHandle = Bridge->GetRootObjectOfAnyObject(OtherRefHandle); if (!ParentHandle.IsValid()) { UE_LOGF(LogIris, Error, "%s Could not find the root object handle to replicate %ls with %ls", __FUNCTION__, *GetNameSafe(MyReplicatedObject), *GetNameSafe(OtherReplicatedObject)); ensure(false); return; } // Make sure our object is replicating when it first gets associated with another root object. if (!bIsReplicating) { StartReplication(Level); } if (!bIsReplicating) { // Something went wrong return; } // Find our handle const FNetRefHandle MyRefHandle = Bridge->GetReplicatedRefHandle(MyReplicatedObject); if (!MyRefHandle.IsValid()) { return; } const FObjectKey DependentKey = Bridge->GetReplicatedObject(ParentHandle); uint32& RootObjectRefCount = DependentRootObjects.FindOrAdd(DependentKey); ++RootObjectRefCount; // Add the Iris dependency the first time we are linked with that root object if (RootObjectRefCount == 1) { Bridge->AddDependentObject(ParentHandle, MyRefHandle); } })
```

<a id="sym-1339604"></a>

## UE::Net::FNetRootObjectAdapter::RelevantWith::__anonc3e0c7650302

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 369 · function

```
UE::Net::FNetRootObjectAdapter::RelevantWith::__anonc3e0c7650302(UEngineReplicationBridge* Bridge)
```

Лямбда AST · строки 369–417

```
368 Захват лямбды — [&]
371 Объявляет — const FNetRefHandle OtherRefHandle = Bridge->GetReplicatedRefHandle(OtherReplicatedObject);
372 Если (!OtherRefHandle.IsValid())
374   Вызывает UE_LOGF(LogIris, Error, "%s Cannot replicate: %ls with: %ls because the other object is not replicating", __FUNCTION__, *GetNameSafe(MyReplicatedObject), *GetNameSafe(OtherReplicatedObject))
375   Вызывает ensure(false)
376   Завершает вызов без значения
380 Объявляет — const FNetRefHandle ParentHandle = Bridge->GetRootObjectOfAnyObject(OtherRefHandle);
381 Если (!ParentHandle.IsValid())
383   Вызывает UE_LOGF(LogIris, Error, "%s Could not find the root object handle to replicate %ls with %ls", __FUNCTION__, *GetNameSafe(MyReplicatedObject), *GetNameSafe(OtherReplicatedObject))
384   Вызывает ensure(false)
385   Завершает вызов без значения
389 Если (!bIsReplicating)
391   Вызывает StartReplication(Level)
394 Если (!bIsReplicating)
397   Завершает вызов без значения
401 Объявляет — const FNetRefHandle MyRefHandle = Bridge->GetReplicatedRefHandle(MyReplicatedObject);
402 Если (!MyRefHandle.IsValid())
404   Завершает вызов без значения
407 Объявляет — const FObjectKey DependentKey = Bridge->GetReplicatedObject(ParentHandle);
409 Объявляет — uint32& RootObjectRefCount = DependentRootObjects.FindOrAdd(DependentKey);
410 Операция — ++RootObjectRefCount
413 Если (RootObjectRefCount == 1)
415   Вызывает Bridge->AddDependentObject(ParentHandle, MyRefHandle)
```

<a id="sym-1339605"></a>

## UE::Net::FNetRootObjectAdapter::RemoveRelevantWith

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 420 · function

```
void UE::Net::FNetRootObjectAdapter::RemoveRelevantWith(const UObject * OtherReplicatedObject)
```

AST · строки 420–508

```
422 Объявляет — UObject* MyReplicatedObject = WeakReplicatedObject.Get();
423 Если (!MyReplicatedObject)
425   Вызывает ensureMsgf(MyReplicatedObject, TEXT("RootObjectAdapter assigned to a destroyed object. Something went wrong"))
426   Завершает вызов без значения
429 Если (MyReplicatedObject == OtherReplicatedObject)
431   Вызывает ensureMsgf(MyReplicatedObject != OtherReplicatedObject, TEXT("Cannot StopReplicatingWith yourself: %s"), *GetNameSafe(OtherReplicatedObject))
432   Завершает вызов без значения
435 Объявляет — ULevel* Level = WeakLevel.Get();
436 Если (!Level)
438   Вызывает ensureMsgf(Level, TEXT("RootObjectAdapter cannot be replicated without a valid level associated to it: %s."), *GetNameSafe(WeakReplicatedObject.Get()))
439   Завершает вызов без значения
442 Вызывает UE_LOGF(LogIris, Verbose, "%s for: %ls | Dettaching from: %ls | (level: %ls)", __FUNCTION__, *GetNameSafe(MyReplicatedObject), *GetNameSafe(OtherReplicatedObject), *GetNameSafe(Level))
444 Объявляет — UWorld* World = Level->GetWorld();
445 Вызывает check(World)
447 Если (!bIsReplicating)
450   Завершает вызов без значения
454 Вызывает FReplicationSystemUtil::ForEachServerBridge(World, [&](UEngineReplicationBridge* Bridge) { FObjectKey DependentKey; // Find the handle of the object we will be dependent to const FNetRefHandle OtherRefHandle = Bridge->GetReplicatedRefHandle(OtherReplicatedObject); const FNetRefHandle ParentHandle = Bridge->GetRootObjectOfAnyObject(OtherRefHandle); if (ParentHandle.IsValid()) { DependentKey = Bridge->GetReplicatedObject(ParentHandle); } else { // This usually means the other object has stopped replicating before this. // This is not directly a problem because Iris will have removed the links at that time. // But it also means we can't find the root object pointer via Iris
			UE_LOGF(LogIris, VeryVerbose, "%s Could not find root object handle to replicate %ls with %ls", __FUNCTION__, *GetNameSafe(MyReplicatedObject), *GetNameSafe(OtherReplicatedObject));

			DependentKey = OtherReplicatedObject;
		}

		{
			uint32* RootObjectRefCount = DependentRootObjects.Find(DependentKey);

			ensureMsgf(RootObjectRefCount != nullptr, TEXT("Could not find dependent object: %s in dependency map of %s"), *GetNameSafe(DependentKey.ResolveObjectPtr()), *GetNameSafe(MyReplicatedObject));
	
			// Remove the Iris dependency if it's the last reference if (!RootObjectRefCount || (*RootObjectRefCount) <= 1) { // Find our handle const FNetRefHandle MyRefHandle = Bridge->GetReplicatedRefHandle(MyReplicatedObject); ensureMsgf(MyRefHandle.IsValid(), TEXT("No netrefhandle assigned to %s"), *GetNameSafe(MyReplicatedObject)); // Only need to remove the dependency if both objects are still replicating if (MyRefHandle.IsValid() && ParentHandle.IsValid()) { Bridge->RemoveDependentObject(ParentHandle, MyRefHandle); } DependentRootObjects.Remove(DependentKey); } else { --(*RootObjectRefCount); } } })
504 Если (DependentRootObjects.IsEmpty() && bOnlyReplicateWhenLinked)
506   Вызывает StopReplication()
```

<a id="sym-1339606"></a>

## UE::Net::FNetRootObjectAdapter::RemoveRelevantWith::__anonc3e0c7650402

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 455 · function

```
UE::Net::FNetRootObjectAdapter::RemoveRelevantWith::__anonc3e0c7650402(UEngineReplicationBridge* Bridge)
```

Лямбда AST · строки 455–501

```
454 Захват лямбды — [&]
456 Объявляет — FObjectKey DependentKey;
459 Объявляет — const FNetRefHandle OtherRefHandle = Bridge->GetReplicatedRefHandle(OtherReplicatedObject);
460 Объявляет — const FNetRefHandle ParentHandle = Bridge->GetRootObjectOfAnyObject(OtherRefHandle);
462 Если (ParentHandle.IsValid())
464   Записывает в DependentKey значение Bridge->GetReplicatedObject(ParentHandle)
466 Иначе
471   Вызывает UE_LOGF(LogIris, VeryVerbose, "%s Could not find root object handle to replicate %ls with %ls", __FUNCTION__, *GetNameSafe(MyReplicatedObject), *GetNameSafe(OtherReplicatedObject))
473   Записывает в DependentKey значение OtherReplicatedObject
477 Объявляет — uint32* RootObjectRefCount = DependentRootObjects.Find(DependentKey);
479 Вызывает ensureMsgf(RootObjectRefCount != nullptr, TEXT("Could not find dependent object: %s in dependency map of %s"), *GetNameSafe(DependentKey.ResolveObjectPtr()), *GetNameSafe(MyReplicatedObject))
482 Если (!RootObjectRefCount || (*RootObjectRefCount) <= 1)
485   Объявляет — const FNetRefHandle MyRefHandle = Bridge->GetReplicatedRefHandle(MyReplicatedObject);
486   Вызывает ensureMsgf(MyRefHandle.IsValid(), TEXT("No netrefhandle assigned to %s"), *GetNameSafe(MyReplicatedObject))
489   Если (MyRefHandle.IsValid() && ParentHandle.IsValid())
491     Вызывает Bridge->RemoveDependentObject(ParentHandle, MyRefHandle)
494   Вызывает DependentRootObjects.Remove(DependentKey)
496 Иначе
498   Операция — --(*RootObjectRefCount)
```

<a id="sym-1339607"></a>

## UE::Net::FNetRootObjectAdapter::FillRootObjectReplicationParams

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectAdapter.cpp, строка 510 · function

```
void UE::Net::FNetRootObjectAdapter::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams) const
```

AST · строки 510–530

```
512 Записывает в OutParams.bUseClassConfigDynamicFilter значение false
513 Записывает в OutParams.PollFrequency значение UNetRootObjectFactory::GetDefaultNetUpdateFrequency()
515 Если (bIsNotRouted)
517   Записывает в OutParams.bUseExplicitDynamicFilter значение true
518   Записывает в OutParams.ExplicitDynamicFilterName значение UE::Net::Private::NotRoutedFilter
520 Иначе
520   Если (bIsAlwaysRelevant)
522     Записывает в OutParams.bUseExplicitDynamicFilter значение true
523     Записывает в OutParams.ExplicitDynamicFilterName значение NAME_None
525   Иначе
```

<a id="sym-1339608"></a>

## UNetRootObjectFactory::GetDefaultNetUpdateFrequency

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 29 · function

```
float UNetRootObjectFactory::GetDefaultNetUpdateFrequency()
```

AST · строки 29–32

```
31 Возвращает UE::Net::Private::DefaultRootObjectNetUpdateFrequency
```

<a id="sym-1339609"></a>

## UNetRootObjectFactory::GetFactoryName

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 34 · function

```
FName UNetRootObjectFactory::GetFactoryName()
```

AST · строки 34–37

```
36 Возвращает UE::Net::Private::RootObjectFactoryName
```

<a id="sym-1339610"></a>

## UNetRootObjectFactory::OnInit

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 39 · function

```
void UNetRootObjectFactory::OnInit()
```

AST · строки 39–44

```
41 Вызывает Super::OnInit()
43 Записывает в FactoryExtensionInterfaceClass значение UNetRootObjectFactoryExtension::StaticClass()
```

<a id="sym-1339611"></a>

## UNetRootObjectFactory::InstantiateReplicatedObjectFromHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 46 · function

```
UNetObjectFactory::FInstantiateResult UNetRootObjectFactory::InstantiateReplicatedObjectFromHeader(const FInstantiateContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

AST · строки 46–126

```
48 Объявляет — using namespace UE::Net;
50 Объявляет — const FNetRootObjectCreationHeader* RootObjectHeader = static_cast<const FNetRootObjectCreationHeader*>(Header);
53 Если (RootObjectHeader->bIsStable)
55   Объявляет — UObject* RootObjectPtr = Bridge->ResolveObjectReference(RootObjectHeader->Reference, Context.ResolveContext);
57   Если (!RootObjectPtr)
59     Объявляет — FInstantiateResult InstantiateResult;
60     Если (UE_LOG_ACTIVE(LogIris, Error))
62       Объявляет — const FString RootObjectReferenceStr = Bridge->DescribeObjectReference(RootObjectHeader->Reference, Context.ResolveContext);
63       Вызывает UE_LOGF(LogIris, Error, "%s: Failed to resolve stable reference: %ls . Could not find stable object to bind to.", __FUNCTION__, *RootObjectReferenceStr)
64       Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("Stable object not found. Reference: %s"), *RootObjectReferenceStr)
66     Возвращает InstantiateResult
69   Вызывает UE_LOGF(LogIris, Verbose, "%s: Found stable object: %ls with Handle: %ls via: %ls", __FUNCTION__, *GetNameSafe(RootObjectPtr), *Context.Handle.ToString(), *Bridge->DescribeObjectReference(RootObjectHeader->Reference, Context.ResolveContext))
71   Возвращает FInstantiateResult{ .Instance = RootObjectPtr }
75 Если (RootObjectHeader->bIsPreregistered)
79   Объявляет — UObject* RegisteredObject = Bridge->GetPreRegisteredObject(Context.Handle);
80   Если (!RegisteredObject)
82     Объявляет — FInstantiateResult InstantiateResult;
83     Если (UE_LOG_ACTIVE(LogIris, Error))
85       Вызывает UE_LOGF(LogIris, Error, "%s Unable to find pre-registered root object: %ls", __FUNCTION__, *Context.Handle.ToString())
86       Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("Pre-registered object not found. Handle %s"), *Context.Handle.ToString())
88     Возвращает InstantiateResult
91   Вызывает UE_LOGF(LogIris, Verbose, "%s: Found pre-registered object: %ls with Handle: %ls", __FUNCTION__, *GetNameSafe(RegisteredObject), *Context.Handle.ToString())
93   Возвращает FInstantiateResult{ .Instance = RegisteredObject }
99 Объявляет — UObject* Template = Bridge->ResolveObjectReference(RootObjectHeader->Reference, Context.ResolveContext);
100 Если (!Template)
102   Объявляет — FInstantiateResult InstantiateResult;
103   Если (UE_LOG_ACTIVE(LogIris, Error))
105     Объявляет — const FString TemplateReferenceStr = Bridge->DescribeObjectReference(RootObjectHeader->Reference, Context.ResolveContext);
106     Вызывает UE_LOGF(LogIris, Error, "%s Unable to instantiate root object, failed to resolve template: %ls", __FUNCTION__, *TemplateReferenceStr)
107     Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("Dynamic object template not found. TemplateReference: %s"), *TemplateReferenceStr)
109   Возвращает InstantiateResult
112 Объявляет — UObject* DynamicRootObject = NewObject<UObject>(GetTransientPackageAsObject(), Template->GetClass(), NAME_None, RF_NoFlags, Template);
114 Объявляет — FInstantiateResult Result { .Instance = DynamicRootObject, .Template = Template, // Force the template to be used as the default init state source. It's possible GetArchetype() will be different then the template };
121 Обновляет Result.Flags операцией |= с EReplicationBridgeCreateNetRefHandleResultFlags::AllowDestroyInstanceFromRemote
123 Вызывает UE_LOGF(LogIris, Verbose, "%s: Spawned %ls from template: %ls with Handle: %ls", __FUNCTION__, *GetNameSafe(DynamicRootObject), *GetNameSafe(Template), *Context.Handle.ToString())
125 Возвращает Result
```

<a id="sym-1339612"></a>

## UNetRootObjectFactory::DetachedFromReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 128 · function

```
void UNetRootObjectFactory::DetachedFromReplication(const FDetachContext & Context,const TOptional<FSubObjectDetachContext> & SubObjectContext)
```

AST · строки 128–154

```
130 Объявляет — using namespace UE::Net;
132 Вызывает UE_LOGF(LogIris, Verbose, "%s: %ls | Reason: %ls", __FUNCTION__, *GetNameSafe(Context.DetachedInstance), LexToString(Context.Reason))
134 Если (!Context.DetachedInstance)
136   Завершает вызов без значения
139 Если (Context.Reason == EDetachReason::TornOff)
141   Завершает вызов без значения
144 Объявляет — const bool bIsStable = Context.DetachedInstance->IsNameStableForNetworking();
145 Объявляет — const bool bCanBeDestroyed = !bIsStable || Context.Reason == EDetachReason::StaticDestroyed;
147 Если (bCanBeDestroyed)
149   Вызывает Context.DetachedInstance->PreDestroyFromReplication()
152   Вызывает Context.DetachedInstance->MarkAsGarbage()
```

<a id="sym-1339613"></a>

## UNetRootObjectFactory::GetWorldInfo

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 156 · function

```
TOptional<UNetObjectFactory::FWorldInfoData> UNetRootObjectFactory::GetWorldInfo(const FWorldInfoContext & Context) const
```

AST · строки 156–162

```
160 Вызывает ensureMsgf(false, TEXT("UNetRootObjectFactory::GetWorldInfo does not support object: %s with a world location. Classes that want to support spatial filtering need to implement the function in their own factory."), *GetNameSafe(Context.Instance))
161 Возвращает NullOpt
```

<a id="sym-1339614"></a>

## UNetRootObjectFactory::FillRootObjectReplicationParams

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 164 · function

```
void UNetRootObjectFactory::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams)
```

AST · строки 164–180

```
167 Объявляет — INetRootObjectFactoryExtension* FactoryExtension = static_cast<INetRootObjectFactoryExtension*>(Context.Object->GetInterfaceAddress(FactoryExtensionInterfaceClass));
169 Если (FactoryExtension)
171   Вызывает FactoryExtension->FillRootObjectReplicationParams(Context, OutParams)
172   Завершает вызов без значения
176 Вызывает ensureMsgf(false, TEXT("Class %s doesn't have an INetRootObjectFactoryExtension associated with it."), ToCStr(Context.Object->GetClass()->GetName()))
179 Записывает в OutParams.PollFrequency значение UE::Net::Private::DefaultRootObjectNetUpdateFrequency
```

<a id="sym-1339615"></a>

## UNetRootObjectFactory::CreateAndFillHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 182 · function

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetRootObjectFactory::CreateAndFillHeader(UE::Net::FNetRefHandle Handle)
```

AST · строки 182–204

```
184 Объявляет — using namespace UE::Net;
186 Объявляет — UObject* RootObjectPtr = Bridge->GetReplicatedObject(Handle);
188 Если (!RootObjectPtr)
190   Вызывает UE_LOGF(LogIris, Error, "%s: no instance associated with handle: %ls", __FUNCTION__, *Handle.ToString())
191   Возвращает nullptr
194 Объявляет — TUniquePtr<FNetRootObjectCreationHeader> RootObjectHeader(new FNetRootObjectCreationHeader);
196 Объявляет — const bool bSuccess = FillHeader(RootObjectHeader.Get(), Handle, RootObjectPtr);
198 Если (!bSuccess)
200   Возвращает nullptr
203 Возвращает RootObjectHeader
```

<a id="sym-1339616"></a>

## UNetRootObjectFactory::FillHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 206 · function

```
bool UNetRootObjectFactory::FillHeader(UE::Net::FNetRootObjectCreationHeader * RootObjectHeader,UE::Net::FNetRefHandle Handle,const UObject * RootObjectPtr)
```

AST · строки 206–250

```
208 Объявляет — using namespace UE::Net;
210 Объявляет — const FNetObjectReference RootObjectReference = Bridge->GetOrCreateObjectReference(RootObjectPtr);
212 Если (!RootObjectReference.IsValid())
214   Вызывает UE_LOGF(LogIris, Error, "%s: could not create NetReference for %ls (handle: %ls)", __FUNCTION__, *GetNameSafe(RootObjectPtr), *Handle.ToString())
215   Возвращает false
219 Если (Handle.IsStatic() || RootObjectPtr->IsNameStableForNetworking())
221   Записывает в RootObjectHeader->bIsStable значение true
222   Записывает в RootObjectHeader->Reference значение RootObjectReference
224   Возвращает true
228 Если (Bridge->IsNetRefHandlePreRegistered(Handle))
230   Записывает в RootObjectHeader->bIsPreregistered значение true
232   Возвращает true
236 Объявляет — const UObject* Archetype = RootObjectPtr->GetArchetype();
237 Вызывает checkf(Archetype, TEXT("No archetype found for: %s"), *GetNameSafe(RootObjectPtr))
238 Вызывает checkf(Archetype->NeedsLoadForClient(), TEXT("Archetype: %s of object: %s will not exist on the client"), *GetNameSafe(Archetype), *GetNameSafe(RootObjectPtr))
240 Объявляет — const FNetObjectReference ArchetypeReference = Bridge->GetOrCreateObjectReference(Archetype);
241 Если (!ArchetypeReference.IsValid())
243   Вызывает UE_LOGF(LogIris, Error, "%s: could not create NetReference for archetype: %ls", __FUNCTION__, *GetNameSafe(Archetype))
244   Возвращает false
247 Записывает в RootObjectHeader->Reference значение ArchetypeReference
249 Возвращает true
```

<a id="sym-1339617"></a>

## UNetRootObjectFactory::CreateAndDeserializeHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 252 · function

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetRootObjectFactory::CreateAndDeserializeHeader(const UE::Net::FCreationHeaderContext & Context)
```

AST · строки 252–265

```
254 Объявляет — using namespace UE::Net;
256 Объявляет — TUniquePtr<FNetRootObjectCreationHeader> RootObjectHeader(new FNetRootObjectCreationHeader);
257 Объявляет — const bool bSuccess = RootObjectHeader->Deserialize(Context);
259 Если (!bSuccess)
261   Возвращает nullptr
264 Возвращает RootObjectHeader
```

<a id="sym-1339618"></a>

## UNetRootObjectFactory::SerializeHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 267 · function

```
bool UNetRootObjectFactory::SerializeHeader(const UE::Net::FCreationHeaderContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

AST · строки 267–273

```
269 Объявляет — using namespace UE::Net;
271 Объявляет — const FNetRootObjectCreationHeader* RootObjectHeader = static_cast<const FNetRootObjectCreationHeader*>(Header);
272 Возвращает RootObjectHeader->Serialize(Context)
```

<a id="sym-1339619"></a>

## UE::Net::FNetRootObjectCreationHeader::ToString

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 282 · function

```
FString UE::Net::FNetRootObjectCreationHeader::ToString() const
```

AST · строки 282–291

```
284 Возвращает FString::Printf(TEXT("\n\tFNetRootObjectCreationHeader (ProtocolId:0x%x):\n\t" "%s\n\t" "Reference=%s") , GetProtocolId() , bIsStable ? TEXT("Stable") : (bIsPreregistered ? TEXT("Preregistered") : TEXT("Dynamic")) , *Reference.ToString() )
```

<a id="sym-1339620"></a>

## UE::Net::FNetRootObjectCreationHeader::Serialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 293 · function

```
bool UE::Net::FNetRootObjectCreationHeader::Serialize(const UE::Net::FCreationHeaderContext & Context) const
```

AST · строки 293–314

```
295 Объявляет — FNetBitStreamWriter* Writer = Context.Serialization.GetBitStreamWriter();
297 Вызывает Writer->WriteBool(bIsStable)
299 Если (bIsStable)
301   Вызывает WriteFullNetObjectReference(Context.Serialization, Reference)
303 Иначе
305   Вызывает Writer->WriteBool(bIsPreregistered)
307   Если (!bIsPreregistered)
309     Вызывает WriteFullNetObjectReference(Context.Serialization, Reference)
313 Возвращает Writer->IsOverflown() == false
```

<a id="sym-1339621"></a>

## UE::Net::FNetRootObjectCreationHeader::Deserialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetRootObjectFactory.cpp, строка 316 · function

```
bool UE::Net::FNetRootObjectCreationHeader::Deserialize(const UE::Net::FCreationHeaderContext & Context)
```

AST · строки 316–337

```
318 Объявляет — FNetBitStreamReader* Reader = Context.Serialization.GetBitStreamReader();
320 Записывает в bIsStable значение Reader->ReadBool()
322 Если (bIsStable)
324   Вызывает ReadFullNetObjectReference(Context.Serialization, Reference)
326 Иначе
328   Записывает в bIsPreregistered значение Reader->ReadBool()
330   Если (!bIsPreregistered)
332     Вызывает ReadFullNetObjectReference(Context.Serialization, Reference)
336 Возвращает Reader->IsOverflown() == false
```

<a id="sym-1339622"></a>

## UNetSubObjectFactory::GetFactoryName

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 37 · function

```
FName UNetSubObjectFactory::GetFactoryName()
```

AST · строки 37–40

```
39 Возвращает UE::Net::Private::SubObjectFactoryName
```

<a id="sym-1339623"></a>

## UNetSubObjectFactory::CreateAndFillHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 42 · function

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetSubObjectFactory::CreateAndFillHeader(UE::Net::FNetRefHandle Handle)
```

AST · строки 42–73

```
44 Объявляет — using namespace UE::Net;
46 Объявляет — UObject* SubObject = Bridge->GetReplicatedObject(Handle);
47 Если (!SubObject)
49   Вызывает ensureMsgf(SubObject, TEXT("UNetSubObjectFactory::CreateAndFillHeader could not find object tied to handle: %s"), *Bridge->PrintObjectFromNetRefHandle(Handle))
50   Возвращает nullptr
53 Объявляет — FNetObjectReference ObjectRef = Bridge->GetOrCreateObjectReference(SubObject);
55 Если (ObjectRef.GetRefHandle().IsStatic() || SubObject->IsNameStableForNetworking())
58   Объявляет — TUniquePtr<FNetStaticSubObjectCreationHeader> Header(new FNetStaticSubObjectCreationHeader);
59   Записывает в Header->ObjectReference значение ObjectRef
60   Возвращает Header
63 Объявляет — TUniquePtr<FNetDynamicSubObjectCreationHeader> Header(new FNetDynamicSubObjectCreationHeader);
64 Объявляет — FNetDynamicSubObjectCreationHeader* SubObjectHeader = static_cast<FNetDynamicSubObjectCreationHeader*>(Header.Get());
66 Объявляет — const bool bSuccess = FillDynamicHeader(SubObjectHeader, SubObject, Handle);
67 Если (UNLIKELY(!bSuccess))
69   Возвращает nullptr
72 Возвращает Header
```

<a id="sym-1339624"></a>

## UNetSubObjectFactory::FillDynamicHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 75 · function

```
bool UNetSubObjectFactory::FillDynamicHeader(UE::Net::FNetDynamicSubObjectCreationHeader * DynamicHeader,const UObject * SubObject,UE::Net::FNetRefHandle Handle)
```

AST · строки 75–131

```
77 Объявляет — using namespace UE::Net;
78 Объявляет — using namespace UE::Net::Private;
80 Вызывает check(SubObject->NeedsLoadForClient() )
81 Вызывает check(SubObject->GetClass()->NeedsLoadForClient())
85 Объявляет — UObject* Archetype = nullptr;
86 Записывает в Archetype значение SubObject->GetArchetype()
88 Записывает в DynamicHeader->TemplateReference значение Bridge->GetOrCreateObjectReference(Archetype)
90 Если (!DynamicHeader->TemplateReference.GetRefHandle().IsStatic())
92   Вызывает UE_LOGF(LogIris, Error, "Archetype %ls for subobject %ls (%ls) should be a stable name otherwise the client can't use it", *GetNameSafe(Archetype), *Bridge->PrintObjectFromNetRefHandle(Handle), *GetNameSafe(SubObject->GetClass()->GetAuthoritativeClass()))
93   Возвращает false
98 Объявляет — UObject* OuterObject = SubObject->GetOuter();
99 Если (OuterObject == GetTransientPackage())
101   Записывает в DynamicHeader->bOuterIsTransientLevel значение true
103 Иначе
105   Объявляет — FNetRefHandle RootObjectHandle = Bridge->GetRootObjectOfSubObject(Handle);
106   Объявляет — UObject* RootObject = Bridge->GetReplicatedObject(RootObjectHandle);
107   Вызывает check(RootObject)
109   Если (OuterObject == RootObject)
111     Записывает в DynamicHeader->bOuterIsRootObject значение true
113   Иначе
115     Записывает в DynamicHeader->OuterReference значение Bridge->GetOrCreateObjectReference(OuterObject)
118     Если (!DynamicHeader->OuterReference.IsValid())
120       Вызывает UE_CLOGF(bWarnWhenOuterIsReplaced, LogIris, Warning, "UNetSubObjectFactory::CreateAndFillHeader subobject: %ls has an Outer: %ls that is not stable or replicated. Clients will use RootObject: %ls as the Outer instead", *Bridge->PrintObjectFromNetRefHandle(Handle), *GetNameSafe(OuterObject), *GetNameSafe(RootObject))
125       Записывает в DynamicHeader->bOuterIsRootObject значение true
130 Возвращает true
```

<a id="sym-1339625"></a>

## UNetSubObjectFactory::CreateAndDeserializeHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 133 · function

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetSubObjectFactory::CreateAndDeserializeHeader(const UE::Net::FCreationHeaderContext & Context)
```

AST · строки 133–151

```
135 Объявляет — using namespace UE::Net;
137 Объявляет — FNetBitStreamReader* Reader = Context.Serialization.GetBitStreamReader();
139 Если (Reader->ReadBool())
141   Объявляет — TUniquePtr<FNetDynamicSubObjectCreationHeader> Header(new FNetDynamicSubObjectCreationHeader);
142   Вызывает Header->Deserialize(Context)
143   Возвращает Header
145 Иначе
147   Объявляет — TUniquePtr<FNetStaticSubObjectCreationHeader> Header(new FNetStaticSubObjectCreationHeader);
148   Вызывает Header->Deserialize(Context)
149   Возвращает Header
```

<a id="sym-1339626"></a>

## UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 154 · function

```
UNetSubObjectFactory::FInstantiateResult UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader(const FInstantiateContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

AST · строки 154–257

```
156 Объявляет — using namespace UE::Net;
157 Объявляет — using namespace UE::Net::Private;
159 Объявляет — const FNetBaseSubObjectCreationHeader* BaseHeader = static_cast<const FNetBaseSubObjectCreationHeader*>(Header);
161 Если (!BaseHeader->IsDynamic())
163   Объявляет — const FNetStaticSubObjectCreationHeader* SubObjectHeader = static_cast<const FNetStaticSubObjectCreationHeader*>(BaseHeader);
166   Объявляет — UObject* SubObject = Bridge->ResolveObjectReference(SubObjectHeader->ObjectReference, Context.ResolveContext);
168   Если (!SubObject)
170     Объявляет — FInstantiateResult InstantiateResult;
171     Если (UE_LOG_ACTIVE(LogIris, Error))
173       Объявляет — const FString SubObjectReferenceStr = Bridge->DescribeObjectReference(SubObjectHeader->ObjectReference, Context.ResolveContext);
174       Объявляет — const FString OwnerStr = Bridge->PrintObjectFromNetRefHandle(Context.RootObjectOfSubObject);
175       Объявляет — const FString RootObjectStr = GetPathNameSafe(Bridge->GetReplicatedObject(Context.RootObjectOfSubObject));
176       Вызывает UE_LOGF(LogIris, Error, "UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader %ls: Failed to find static or stable name object referenced by SubObject: %ls, Owner: %ls, RootObject: %ls", *Context.Handle.ToString(), *SubObjectReferenceStr, *OwnerStr, *RootObjectStr)
177       Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("Static subobject not found. SubObjectReference: %s, Owner: %s, RootObject: %s"), *SubObjectReferenceStr, *OwnerStr, *RootObjectStr)
179     Возвращает InstantiateResult
182   Вызывает UE_LOGF(LogIris, Verbose, "UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader %ls: Found static or stable name SubObject using path %ls", *Context.Handle.ToString(), ToCStr(SubObject->GetPathName()))
184   Возвращает FInstantiateResult{ .Instance = SubObject }
189 Объявляет — const FNetDynamicSubObjectCreationHeader* SubObjectHeader = static_cast<const FNetDynamicSubObjectCreationHeader*>(Header);
191 Объявляет — UObject* RootObject = Bridge->GetReplicatedObject(Context.RootObjectOfSubObject);
194 Объявляет — UObject* Template = Bridge->ResolveObjectReference(SubObjectHeader->TemplateReference, Context.ResolveContext);
195 Если (!Template)
197   Объявляет — FInstantiateResult InstantiateResult;
198   Если (UE_LOG_ACTIVE(LogIris, Error))
200     Объявляет — const FString TemplateReferenceStr = Bridge->DescribeObjectReference(SubObjectHeader->TemplateReference, Context.ResolveContext);
201     Вызывает UE_LOGF(LogIris, Error, "UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader Unable to resolve template: %ls, cannot instantiate dynamic subobject %ls", *TemplateReferenceStr, *Context.Handle.ToString())
202     Записывает в InstantiateResult.FailureDiagnosticMessage значение FString::Printf(TEXT("Dynamic subobject template not found. TemplateReference: %s"), *TemplateReferenceStr)
205   Вызывает ensure(Template)
207   Возвращает InstantiateResult
211 Объявляет — UObject* OuterObject = nullptr;
212 Если (SubObjectHeader->bOuterIsTransientLevel)
214   Записывает в OuterObject значение GetTransientPackage()
216 Иначе
216   Если (SubObjectHeader->bOuterIsRootObject)
218     Записывает в OuterObject значение RootObject
220   Иначе
222     Записывает в OuterObject значение Bridge->ResolveObjectReference(SubObjectHeader->OuterReference, Context.ResolveContext)
224     Если (!OuterObject)
227       Записывает в OuterObject значение RootObject
229       Вызывает UE_CLOGF(bWarnWhenOuterIsReplaced, LogIris, Warning, "UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader Failed to find Outer %ls for dynamic subobject %ls (template: %ls). Original outer will be replaced with %ls instead.", *Bridge->DescribeObjectReference(SubObjectHeader->OuterReference, Context.ResolveContext), *Context.Handle.ToString(), *GetNameSafe(Template), *GetNameSafe(RootObject))
234 Объявляет — UObject* SubObj = nullptr;
235 Объявляет — UClass* SubObjClass = nullptr;
237 Записывает в SubObjClass значение Template->GetClass()
238 Записывает в SubObj значение NewObject<UObject>(OuterObject, SubObjClass, NAME_None, RF_NoFlags, Template)
241 Вызывает checkf(SubObj != nullptr, TEXT("UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader: Subobject is NULL after instantiating. Class: %s, Outer %s, Actor %s"), *GetNameSafe(SubObjClass), *GetNameSafe(OuterObject), *GetNameSafe(RootObject))
242 Вызывает checkf(!OuterObject || SubObj->IsIn(OuterObject), TEXT("UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader: Subobject is not in Outer. SubObject: %s, Outer %s, Actor %s"), *SubObj->GetName(), *GetNameSafe(OuterObject), *GetNameSafe(RootObject))
244 Объявляет — FInstantiateResult Result { .Instance = SubObj, .Template = Template, // Force the template to be used as the default init state source. It's possible GetArchetype() will be different then the template };
251 Обновляет Result.Flags операцией |= с EReplicationBridgeCreateNetRefHandleResultFlags::ShouldCallSubObjectCreatedFromReplication
254 Обновляет Result.Flags операцией |= с EReplicationBridgeCreateNetRefHandleResultFlags::AllowDestroyInstanceFromRemote
256 Возвращает Result
```

<a id="sym-1339627"></a>

## UNetSubObjectFactory::SerializeHeader

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 259 · function

```
bool UNetSubObjectFactory::SerializeHeader(const UE::Net::FCreationHeaderContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

AST · строки 259–269

```
261 Объявляет — using namespace UE::Net;
262 Объявляет — const FNetBaseSubObjectCreationHeader* SubObjectHeader = static_cast<const FNetBaseSubObjectCreationHeader*>(Header);
264 Объявляет — FNetBitStreamWriter* Writer = Context.Serialization.GetBitStreamWriter();
266 Вызывает Writer->WriteBool(SubObjectHeader->IsDynamic())
268 Возвращает SubObjectHeader->Serialize(Context)
```

<a id="sym-1339628"></a>

## UNetSubObjectFactory::SubObjectCreatedFromReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 271 · function

```
void UNetSubObjectFactory::SubObjectCreatedFromReplication(UE::Net::FNetRefHandle RootObject,UE::Net::FNetRefHandle SubObjectCreated)
```

AST · строки 271–274

```
273 Вызывает ensureMsgf(false, TEXT("NetSubObjectFactory::SubObjectCreatedFromReplication should never be called since subobjects cannot have their own subobject list. RootObject: %s, SubObjectCreated: %s"), *Bridge->PrintObjectFromNetRefHandle(RootObject), *Bridge->PrintObjectFromNetRefHandle(SubObjectCreated))
```

<a id="sym-1339629"></a>

## UNetSubObjectFactory::DetachedFromReplication

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 276 · function

```
void UNetSubObjectFactory::DetachedFromReplication(const FDetachContext & Context,const TOptional<FSubObjectDetachContext> & SubObjectContext)
```

AST · строки 276–314

```
278 Объявляет — using namespace UE::Net;
280 Объявляет — UObject* DetachedSubObject = Context.DetachedInstance;
281 Если (!DetachedSubObject)
284   Завершает вызов без значения
287 Если (Context.Reason == EDetachReason::TornOff)
290   Завершает вызов без значения
293 Если (!SubObjectContext.IsSet())
295   Вызывает ensureMsgf(false, TEXT("The SubObjectContext should always exist for the NetSubObjectFactory"))
296   Завершает вызов без значения
299 Объявляет — const bool bIsStableSubObject = DetachedSubObject->IsNameStableForNetworking();
302 Объявляет — const bool bCanBeDestroyed = !bIsStableSubObject;
306 Если (!bCanBeDestroyed)
309   Завершает вызов без значения
312 Вызывает DetachedSubObject->PreDestroyFromReplication()
313 Вызывает DetachedSubObject->MarkAsGarbage()
```

<a id="sym-1339630"></a>

## UNetSubObjectFactory::GetWorldInfo

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 316 · function

```
TOptional<UNetObjectFactory::FWorldInfoData> UNetSubObjectFactory::GetWorldInfo(const FWorldInfoContext & Context) const
```

AST · строки 316–320

```
318 Вызывает ensureMsgf(false, TEXT("UNetSubObjectFactory::GetWorldInfo called but subobjects should never support this. Instance: %s, NetRefHandle: %s"), *GetNameSafe(Context.Instance), *Bridge->PrintObjectFromNetRefHandle(Context.Handle))
319 Возвращает NullOpt
```

<a id="sym-1339631"></a>

## UNetSubObjectFactory::FillRootObjectReplicationParams

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 322 · function

```
void UNetSubObjectFactory::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams &)
```

AST · строки 322–325

```
324 Вызывает ensureMsgf(false, TEXT("UNetSubObjectFactory::FillRootObjectReplicationParams called but subobjects should never support this. Instance: %s"), *GetNameSafe(Context.Object))
```

<a id="sym-1339632"></a>

## UE::Net::FNetStaticSubObjectCreationHeader::ToString

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 335 · function

```
FString UE::Net::FNetStaticSubObjectCreationHeader::ToString() const
```

AST · строки 335–342

```
337 Возвращает FString::Printf(TEXT("\n\tFNetStaticSubObjectCreationHeader (ProtocolId:0x%x):\n\t" "ObjectReference=%s\n\t"), GetProtocolId(), *ObjectReference.ToString())
```

<a id="sym-1339633"></a>

## UE::Net::FNetStaticSubObjectCreationHeader::Serialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 344 · function

```
bool UE::Net::FNetStaticSubObjectCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

AST · строки 344–348

```
346 Вызывает WriteFullNetObjectReference(Context.Serialization, ObjectReference)
347 Возвращает true
```

<a id="sym-1339634"></a>

## UE::Net::FNetStaticSubObjectCreationHeader::Deserialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 350 · function

```
bool UE::Net::FNetStaticSubObjectCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

AST · строки 350–354

```
352 Вызывает ReadFullNetObjectReference(Context.Serialization, ObjectReference)
353 Возвращает true
```

<a id="sym-1339635"></a>

## UE::Net::FNetDynamicSubObjectCreationHeader::ToString

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 360 · function

```
FString UE::Net::FNetDynamicSubObjectCreationHeader::ToString() const
```

AST · строки 360–375

```
362 Возвращает FString::Printf(TEXT("\n\tFNetDynamicSubObjectCreationHeader (ProtocolId:0x%x):\n\t" "TemplateReference=%s\n\t" "OuterReference=%s\n\t" "bUsePersistenLevel=%u\n\t" "bOuterIsTransientLevel=%u\n\t" "bOuterIsRootObject=%u\n\t"), GetProtocolId(), *TemplateReference.ToString(), *OuterReference.ToString(), bUsePersistentLevel, bOuterIsTransientLevel, bOuterIsRootObject)
```

<a id="sym-1339636"></a>

## UE::Net::FNetDynamicSubObjectCreationHeader::Serialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 377 · function

```
bool UE::Net::FNetDynamicSubObjectCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

AST · строки 377–392

```
379 Объявляет — FNetBitStreamWriter* Writer = Context.Serialization.GetBitStreamWriter();
381 Вызывает WriteFullNetObjectReference(Context.Serialization, TemplateReference)
383 Если (!Writer->WriteBool(bOuterIsTransientLevel))
385   Если (!Writer->WriteBool(bOuterIsRootObject))
387     Вызывает WriteFullNetObjectReference(Context.Serialization, OuterReference)
391 Возвращает true
```

<a id="sym-1339637"></a>

## UE::Net::FNetDynamicSubObjectCreationHeader::Deserialize

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/NetSubObjectFactory.cpp, строка 394 · function

```
bool UE::Net::FNetDynamicSubObjectCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

AST · строки 394–411

```
396 Объявляет — FNetBitStreamReader* Reader = Context.Serialization.GetBitStreamReader();
398 Вызывает ReadFullNetObjectReference(Context.Serialization, TemplateReference)
400 Записывает в bOuterIsTransientLevel значение Reader->ReadBool()
401 Если (!bOuterIsTransientLevel)
403   Записывает в bOuterIsRootObject значение Reader->ReadBool()
404   Если (!bOuterIsRootObject)
406     Вызывает ReadFullNetObjectReference(Context.Serialization, OuterReference)
410 Возвращает true
```

<a id="sym-1339638"></a>

## UE::Net::Private::DoesTypeMatch

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 36 · function

```
bool UE::Net::Private::DoesTypeMatch(FReplicationSystemUtil::EType Type,UReplicationSystem * System)
```

AST · строки 36–61

```
38 Выбор ветви — switch(Type)
40   Ветка FReplicationSystemUtil::EType::Any
42     Возвращает true
45   Ветка FReplicationSystemUtil::EType::Server
47     Возвращает System->IsServer()
50   Ветка FReplicationSystemUtil::EType::Client
52     Возвращает !System->IsServer()
55   Ветка default
57     Вызывает ensureMsgf(false, TEXT("EType entry not handled"))
58     Возвращает false
```

<a id="sym-1339639"></a>

## UE::Net::FReplicationSystemUtil::ForEachBridge

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 67 · function

```
void UE::Net::FReplicationSystemUtil::ForEachBridge(const UWorld * World,TFunctionRef<void (UEngineReplicationBridge *)> Function,EType Type)
```

AST · строки 67–110

```
69 Объявляет — using namespace UE::Net::Private;
71 Если (!World)
73   Завершает вызов без значения
76 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
77 Если (!GameInstance)
79   Завершает вызов без значения
82 Объявляет — UEngine* Engine = GameInstance->GetEngine();
83 Если (!Engine)
85   Завершает вызов без значения
88 Объявляет — const FWorldContext* Context = Engine->GetWorldContextFromWorld(World);
89 Если (!Context)
91   Завершает вызов без значения
94 Перебор — for (const FNamedNetDriver& NamedNetDriver : Context->ActiveNetDrivers)
96   Если (UNetDriver* NetDriver = NamedNetDriver.NetDriver)
98     Если (UReplicationSystem* ReplicationSystem = NetDriver->GetReplicationSystem())
100       Если (DoesTypeMatch(Type, ReplicationSystem))
103         Объявляет — UEngineReplicationBridge* ReplicationBridge = CastChecked<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge());
105         Вызывает Function(ReplicationBridge)
```

<a id="sym-1339640"></a>

## UE::Net::FReplicationSystemUtil::ForEachSystem

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 112 · function

```
void UE::Net::FReplicationSystemUtil::ForEachSystem(const UWorld * World,TFunctionRef<void (UReplicationSystem *)> Function,EType Type)
```

AST · строки 112–152

```
114 Объявляет — using namespace UE::Net::Private;
116 Если (!World)
118   Завершает вызов без значения
121 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
122 Если (!GameInstance)
124   Завершает вызов без значения
127 Объявляет — UEngine* Engine = GameInstance->GetEngine();
128 Если (!Engine)
130   Завершает вызов без значения
133 Объявляет — const FWorldContext* Context = Engine->GetWorldContextFromWorld(World);
134 Если (!Context)
136   Завершает вызов без значения
139 Перебор — for (const FNamedNetDriver& NamedNetDriver : Context->ActiveNetDrivers)
141   Если (UNetDriver* NetDriver = NamedNetDriver.NetDriver)
143     Если (UReplicationSystem* ReplicationSystem = NetDriver->GetReplicationSystem())
145       Если (DoesTypeMatch(Type, ReplicationSystem))
147         Вызывает Function(ReplicationSystem)
```

<a id="sym-1339641"></a>

## UE::Net::FReplicationSystemUtil::ForEachSystemAndBridge

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 154 · function

```
void UE::Net::FReplicationSystemUtil::ForEachSystemAndBridge(const UWorld * World,TFunctionRef<void (UReplicationSystem *,UEngineReplicationBridge *)> Function,EType Type)
```

AST · строки 154–197

```
156 Объявляет — using namespace UE::Net::Private;
158 Если (!World)
160   Завершает вызов без значения
163 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
164 Если (!GameInstance)
166   Завершает вызов без значения
169 Объявляет — UEngine* Engine = GameInstance->GetEngine();
170 Если (!Engine)
172   Завершает вызов без значения
175 Объявляет — const FWorldContext* Context = Engine->GetWorldContextFromWorld(World);
176 Если (!Context)
178   Завершает вызов без значения
181 Перебор — for (const FNamedNetDriver& NamedNetDriver : Context->ActiveNetDrivers)
183   Если (UNetDriver* NetDriver = NamedNetDriver.NetDriver)
185     Если (UReplicationSystem* ReplicationSystem = NetDriver->GetReplicationSystem())
187       Если (DoesTypeMatch(Type, ReplicationSystem))
190         Объявляет — UEngineReplicationBridge* ReplicationBridge = CastChecked<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge());
192         Вызывает Function(ReplicationSystem, ReplicationBridge)
```

<a id="sym-1339642"></a>

## UE::Net::FReplicationSystemUtil::ForEachReplicationSystem

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 199 · function

```
void UE::Net::FReplicationSystemUtil::ForEachReplicationSystem(const UEngine * Engine,const UWorld * World,TFunctionRef<void (UReplicationSystem *)> Function)
```

AST · строки 199–219

```
201 Если (Engine == nullptr || World == nullptr)
203   Завершает вызов без значения
206 Если (const FWorldContext* Context = Engine->GetWorldContextFromWorld(World))
208   Перебор — for (const FNamedNetDriver& NamedNetDriver : Context->ActiveNetDrivers)
210     Если (UNetDriver* NetDriver = NamedNetDriver.NetDriver)
212       Если (UReplicationSystem* ReplicationSystem = NetDriver->GetReplicationSystem())
214         Вызывает Function(ReplicationSystem)
```

<a id="sym-1339643"></a>

## UE::Net::FReplicationSystemUtil::ForEachReplicationSystem

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 221 · function

```
void UE::Net::FReplicationSystemUtil::ForEachReplicationSystem(TFunctionRef<void (UReplicationSystem *)> Function)
```

AST · строки 221–230

```
223 Перебор — for (UReplicationSystem* ReplicationSystem : FReplicationSystemFactory::GetAllReplicationSystems())
225   Если (ReplicationSystem != nullptr)
227     Вызывает Function(ReplicationSystem)
```

<a id="sym-1339644"></a>

## UE::Net::FReplicationSystemUtil::GetReplicationSystem

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 232 · function

```
UReplicationSystem * UE::Net::FReplicationSystemUtil::GetReplicationSystem(const AActor * Actor)
```

AST · строки 232–254

```
234 Если (!Actor)
236   Возвращает nullptr
239 Если (const UNetConnection* NetConnection = Actor->GetNetConnection())
241   Если (NetConnection->Driver)
243     Возвращает NetConnection->Driver->GetReplicationSystem()
247 Объявляет — UNetDriver* NetDriver = Actor->GetNetDriver();
248 Если (!Actor->GetWorld() || !NetDriver)
250   Возвращает nullptr
253 Возвращает NetDriver->GetReplicationSystem()
```

<a id="sym-1339645"></a>

## UE::Net::FReplicationSystemUtil::GetReplicationSystem

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 256 · function

```
UReplicationSystem * UE::Net::FReplicationSystemUtil::GetReplicationSystem(const UNetDriver * NetDriver)
```

AST · строки 256–259

```
258 Возвращает NetDriver ? NetDriver->GetReplicationSystem() : nullptr
```

<a id="sym-1339646"></a>

## UE::Net::FReplicationSystemUtil::GetReplicationSystem

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 261 · function

```
UReplicationSystem * UE::Net::FReplicationSystemUtil::GetReplicationSystem(const UWorld * World)
```

AST · строки 261–265

```
263 Объявляет — UNetDriver* NetDriver = World ? World->GetNetDriver() : nullptr;
264 Возвращает NetDriver ? NetDriver->GetReplicationSystem() : nullptr
```

<a id="sym-1339647"></a>

## UE::Net::FReplicationSystemUtil::GetActorReplicationBridge

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 267 · function

```
UEngineReplicationBridge * UE::Net::FReplicationSystemUtil::GetActorReplicationBridge(const AActor * Actor)
```

AST · строки 267–277

```
269 Если (UReplicationSystem* ReplicationSystem = GetReplicationSystem(Actor))
271   Возвращает Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge())
273 Иначе
275   Возвращает nullptr
```

<a id="sym-1339648"></a>

## UE::Net::FReplicationSystemUtil::GetActorReplicationBridge

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 279 · function

```
UEngineReplicationBridge * UE::Net::FReplicationSystemUtil::GetActorReplicationBridge(const UNetConnection * NetConnection)
```

AST · строки 279–290

```
281 Объявляет — const UNetDriver* Driver = NetConnection ? NetConnection->GetDriver() : nullptr;
282 Если (const UReplicationSystem* ReplicationSystem = Driver ? Driver->GetReplicationSystem() : nullptr)
284   Возвращает Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge())
286 Иначе
288   Возвращает nullptr
```

<a id="sym-1339649"></a>

## UE::Net::FReplicationSystemUtil::GetEngineReplicationBridge

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 292 · function

```
UEngineReplicationBridge * UE::Net::FReplicationSystemUtil::GetEngineReplicationBridge(const UWorld * World)
```

AST · строки 292–296

```
294 Объявляет — UReplicationSystem* ReplicationSystem = GetReplicationSystem(World);
295 Возвращает Cast<UEngineReplicationBridge>(ReplicationSystem ? ReplicationSystem->GetReplicationBridge() : nullptr)
```

<a id="sym-1339650"></a>

## UE::Net::FReplicationSystemUtil::GetNetHandle

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 298 · function

```
FNetHandle UE::Net::FReplicationSystemUtil::GetNetHandle(const UObject * ReplicatedObject)
```

Возвращает результат FNetHandleManager::GetNetHandle с аргументами ReplicatedObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает FNetHandleManager::GetNetHandle(ReplicatedObject)
```

<a id="sym-1339651"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActor

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 303 · function

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActor(AActor * Actor)
```

AST · строки 303–329

```
305 Объявляет — bool bCallReplicationStarted = false;
306 Если (const UWorld* World = Actor->GetWorld())
308   Вызывает ForEachReplicationSystem(GEngine, World, [Actor, &bCallReplicationStarted](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge())) { const FNetRefHandle ReplicatedNetRefHandle = Bridge->StartReplicatingActor(Actor); if (ReplicatedNetRefHandle.IsValid()) { bCallReplicationStarted = true; } } } })
324 Если (bCallReplicationStarted)
326   Объявляет — AActor::FOnReplicationStartedParams Params;
327   Вызывает Actor->OnReplicationStartedForIris(Params)
```

<a id="sym-1339652"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActor::__anon8b36479f0102

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 309 · function

```
UE::Net::FReplicationSystemUtil::StartReplicatingActor::__anon8b36479f0102(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 309–321

```
308 Захват лямбды — [Actor, &bCallReplicationStarted]
310 Если (ReplicationSystem->IsServer())
312   Если (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge()))
314     Объявляет — const FNetRefHandle ReplicatedNetRefHandle = Bridge->StartReplicatingActor(Actor);
315     Если (ReplicatedNetRefHandle.IsValid())
317       Записывает в bCallReplicationStarted значение true
```

<a id="sym-1339653"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActor

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 331 · function

```
void UE::Net::FReplicationSystemUtil::StopReplicatingActor(AActor * Actor,const FStopReplicatingActorParams & StopReplicatingParams)
```

AST · строки 331–351

```
333 Если (!Actor)
335   Завершает вызов без значения
339 Объявляет — AActor::FOnStopReplicationParams OnStopReplicationParams = { .StopReplicatingParams = StopReplicatingParams };
340 Вызывает Actor->OnStopReplicationForIris(OnStopReplicationParams)
344 Вызывает ForEachReplicationSystem([Actor, StopReplicatingParams](UReplicationSystem* ReplicationSystem) { if (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge())) { Bridge->StopReplicatingActor(Actor, StopReplicatingParams); } })
```

<a id="sym-1339654"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActor::__anon8b36479f0202

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 345 · function

```
UE::Net::FReplicationSystemUtil::StopReplicatingActor::__anon8b36479f0202(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 345–350

```
344 Захват лямбды — [Actor, StopReplicatingParams]
346 Если (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge()))
348   Вызывает Bridge->StopReplicatingActor(Actor, StopReplicatingParams)
```

<a id="sym-1339655"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorComponent

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 353 · function

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActorComponent(const AActor * Actor,UActorComponent * ActorComp)
```

AST · строки 353–391

```
355 Объявляет — const FNetHandle ActorHandle = GetNetHandle(Actor);
356 Объявляет — bool bCallReplicationStarted = false;
359 Если (!ActorHandle.IsValid())
361   Завершает вызов без значения
364 Если (const UWorld* World = Actor->GetWorld())
366   Вызывает ForEachReplicationSystem(GEngine, World, [ActorHandle, ActorComp, &bCallReplicationStarted](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge())) { const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle); if (ActorRefHandle.IsValid()) { const FNetRefHandle ComponentHandle = Bridge->StartReplicatingComponent(ActorRefHandle, ActorComp); if (ComponentHandle.IsValid()) { bCallReplicationStarted = true; } } } } })
386 Если (bCallReplicationStarted)
388   Объявляет — UActorComponent::FOnReplicationStartedParams Params;
389   Вызывает ActorComp->OnReplicationStartedForIris(Params)
```

<a id="sym-1339656"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorComponent::__anon8b36479f0302

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 367 · function

```
UE::Net::FReplicationSystemUtil::StartReplicatingActorComponent::__anon8b36479f0302(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 367–383

```
366 Захват лямбды — [ActorHandle, ActorComp, &bCallReplicationStarted]
368 Если (ReplicationSystem->IsServer())
370   Если (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge()))
372     Объявляет — const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle);
373     Если (ActorRefHandle.IsValid())
375       Объявляет — const FNetRefHandle ComponentHandle = Bridge->StartReplicatingComponent(ActorRefHandle, ActorComp);
376       Если (ComponentHandle.IsValid())
378         Записывает в bCallReplicationStarted значение true
```

<a id="sym-1339657"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorSubObject

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 393 · function

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActorSubObject(const AActor * Actor,UObject * ActorSubObject,ELifetimeCondition NetCondition)
```

AST · строки 393–429

```
395 Если (NetCondition == ELifetimeCondition::COND_Never)
397   Завершает вызов без значения
401 Объявляет — const FNetHandle ActorHandle = GetNetHandle(Actor);
402 Если (!ActorHandle.IsValid())
404   Завершает вызов без значения
407 Если (const UWorld* World = Actor->GetWorld())
409   Вызывает ForEachReplicationSystem(GEngine, World, [ActorHandle, ActorSubObject, NetCondition](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>()) { const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle); if (ActorRefHandle.IsValid()) { const UObjectReplicationBridge::FSubObjectReplicationParams Params { .RootObjectHandle = ActorRefHandle }; const FNetRefHandle SubObjectRefHandle = Bridge->StartReplicatingSubObject(ActorSubObject, Params); if (SubObjectRefHandle.IsValid() && NetCondition != ELifetimeCondition::COND_None) { Bridge->SetSubObjectNetCondition(SubObjectRefHandle, NetCondition); } } } } })
```

<a id="sym-1339658"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorSubObject::__anon8b36479f0402

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 410 · function

```
UE::Net::FReplicationSystemUtil::StartReplicatingActorSubObject::__anon8b36479f0402(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 410–427

```
409 Захват лямбды — [ActorHandle, ActorSubObject, NetCondition]
411 Если (ReplicationSystem->IsServer())
413   Если (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>())
415     Объявляет — const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle);
416     Если (ActorRefHandle.IsValid())
418       Объявляет — const UObjectReplicationBridge::FSubObjectReplicationParams Params { .RootObjectHandle = ActorRefHandle };
419       Объявляет — const FNetRefHandle SubObjectRefHandle = Bridge->StartReplicatingSubObject(ActorSubObject, Params);
420       Если (SubObjectRefHandle.IsValid() && NetCondition != ELifetimeCondition::COND_None)
422         Вызывает Bridge->SetSubObjectNetCondition(SubObjectRefHandle, NetCondition)
```

<a id="sym-1339659"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorComponentSubObject

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 431 · function

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActorComponentSubObject(UActorComponent * ActorComponent,UObject * SubObject,ELifetimeCondition NetCondition)
```

AST · строки 431–470

```
433 Объявляет — const AActor* Actor = ActorComponent->GetOwner();
434 Если (Actor && NetCondition != ELifetimeCondition::COND_Never)
436   Объявляет — const FNetHandle ActorHandle = GetNetHandle(Actor);
437   Если (!ActorHandle.IsValid())
439     Завершает вызов без значения
442   Если (const UWorld* World = Actor->GetWorld())
444     Вызывает ForEachReplicationSystem(GEngine, World, [ActorHandle, ActorComponent, SubObject, NetCondition](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>()) { const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle); const FNetRefHandle ActorComponentRefHandle = Bridge->GetReplicatedRefHandle(ActorComponent); if (ActorRefHandle.IsValid() && ActorComponentRefHandle.IsValid()) { const UObjectReplicationBridge::FSubObjectReplicationParams Params { .RootObjectHandle = ActorRefHandle, .ParentSubObjectHandle = ActorComponentRefHandle }; const FNetRefHandle SubObjectRefHandle = Bridge->StartReplicatingSubObject(SubObject, Params); if (SubObjectRefHandle.IsValid() && NetCondition != ELifetimeCondition::COND_None) { Bridge->SetSubObjectNetCondition(SubObjectRefHandle, NetCondition); } } } } })
```

<a id="sym-1339660"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorComponentSubObject::__anon8b36479f0502

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 445 · function

```
UE::Net::FReplicationSystemUtil::StartReplicatingActorComponentSubObject::__anon8b36479f0502(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 445–467

```
444 Захват лямбды — [ActorHandle, ActorComponent, SubObject, NetCondition]
446 Если (ReplicationSystem->IsServer())
448   Если (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>())
450     Объявляет — const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle);
451     Объявляет — const FNetRefHandle ActorComponentRefHandle = Bridge->GetReplicatedRefHandle(ActorComponent);
452     Если (ActorRefHandle.IsValid() && ActorComponentRefHandle.IsValid())
454       Объявляет — const UObjectReplicationBridge::FSubObjectReplicationParams Params { .RootObjectHandle = ActorRefHandle, .ParentSubObjectHandle = ActorComponentRefHandle };
459       Объявляет — const FNetRefHandle SubObjectRefHandle = Bridge->StartReplicatingSubObject(SubObject, Params);
460       Если (SubObjectRefHandle.IsValid() && NetCondition != ELifetimeCondition::COND_None)
462         Вызывает Bridge->SetSubObjectNetCondition(SubObjectRefHandle, NetCondition)
```

<a id="sym-1339661"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActorComponent

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 472 · function

```
void UE::Net::FReplicationSystemUtil::StopReplicatingActorComponent(UActorComponent * ActorComponent)
```

AST · строки 472–491

```
474 Если (!ensure(ActorComponent))
476   Завершает вызов без значения
480 Объявляет — UActorComponent::FOnStopReplicationParams OnStopReplicationParams;
481 Вызывает ActorComponent->OnStopReplicationForIris(OnStopReplicationParams)
483 Вызывает ForEachReplicationSystem([ActorComponent](UReplicationSystem* ReplicationSystem) { if (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge())) { constexpr EEndReplicationFlags EndReplicationFlags = EEndReplicationFlags::DestroyNetHandle | EEndReplicationFlags::ClearNetPushId; Bridge->StopReplicatingComponent(ActorComponent, EndReplicationFlags); } })
```

<a id="sym-1339662"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActorComponent::__anon8b36479f0602

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 484 · function

```
UE::Net::FReplicationSystemUtil::StopReplicatingActorComponent::__anon8b36479f0602(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 484–490

```
483 Захват лямбды — [ActorComponent]
485 Если (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge()))
487   Объявляет — constexpr EEndReplicationFlags EndReplicationFlags = EEndReplicationFlags::DestroyNetHandle | EEndReplicationFlags::ClearNetPushId;
488   Вызывает Bridge->StopReplicatingComponent(ActorComponent, EndReplicationFlags)
```

<a id="sym-1339663"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActorSubObject

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 493 · function

```
void UE::Net::FReplicationSystemUtil::StopReplicatingActorSubObject(const AActor * Actor,UObject * SubObject)
```

AST · строки 493–503

```
495 Вызывает ForEachReplicationSystem([SubObject](UReplicationSystem* ReplicationSystem) { if (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge())) { constexpr EEndReplicationFlags EndReplicationFlags = EEndReplicationFlags::Destroy | EEndReplicationFlags::DestroyNetHandle | EEndReplicationFlags::ClearNetPushId; Bridge->StopReplicatingNetObject(SubObject, EndReplicationFlags); } })
```

<a id="sym-1339664"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActorSubObject::__anon8b36479f0702

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 496 · function

```
UE::Net::FReplicationSystemUtil::StopReplicatingActorSubObject::__anon8b36479f0702(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 496–502

```
495 Захват лямбды — [SubObject]
497 Если (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(ReplicationSystem->GetReplicationBridge()))
499   Объявляет — constexpr EEndReplicationFlags EndReplicationFlags = EEndReplicationFlags::Destroy | EEndReplicationFlags::DestroyNetHandle | EEndReplicationFlags::ClearNetPushId;
500   Вызывает Bridge->StopReplicatingNetObject(SubObject, EndReplicationFlags)
```

<a id="sym-1339665"></a>

## UE::Net::FReplicationSystemUtil::SetNetConditionForActorSubObject

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 505 · function

```
void UE::Net::FReplicationSystemUtil::SetNetConditionForActorSubObject(const AActor * Actor,UObject * SubObject,ELifetimeCondition NetCondition)
```

AST · строки 505–535

```
507 Если (!IsValid(Actor) || !IsValid(SubObject))
509   Завершает вызов без значения
512 Объявляет — const FNetHandle ActorHandle = GetNetHandle(Actor);
513 Если (!ActorHandle.IsValid())
515   Завершает вызов без значения
518 Если (const UWorld* World = Actor->GetWorld())
520   Вызывает ForEachReplicationSystem(GEngine, World, [SubObject, NetCondition](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { const FNetRefHandle SubObjectRefHandle = Bridge->GetReplicatedRefHandle(SubObject); if (SubObjectRefHandle.IsValid()) { Bridge->SetSubObjectNetCondition(SubObjectRefHandle, NetCondition); } } } })
```

<a id="sym-1339666"></a>

## UE::Net::FReplicationSystemUtil::SetNetConditionForActorSubObject::__anon8b36479f0802

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 521 · function

```
UE::Net::FReplicationSystemUtil::SetNetConditionForActorSubObject::__anon8b36479f0802(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 521–533

```
520 Захват лямбды — [SubObject, NetCondition]
522 Если (ReplicationSystem->IsServer())
524   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
526     Объявляет — const FNetRefHandle SubObjectRefHandle = Bridge->GetReplicatedRefHandle(SubObject);
527     Если (SubObjectRefHandle.IsValid())
529       Вызывает Bridge->SetSubObjectNetCondition(SubObjectRefHandle, NetCondition)
```

<a id="sym-1339667"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActorComponentSubObject

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 537 · function

```
void UE::Net::FReplicationSystemUtil::StopReplicatingActorComponentSubObject(UActorComponent * ActorComponent,UObject * SubObject)
```

AST · строки 537–540

```
539 Вызывает StopReplicatingActorSubObject(ActorComponent->GetOwner(), SubObject)
```

<a id="sym-1339668"></a>

## UE::Net::FReplicationSystemUtil::AddDependentActor

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 542 · function

```
void UE::Net::FReplicationSystemUtil::AddDependentActor(const AActor * Parent,AActor * Child,EDependentObjectSchedulingHint SchedulingHint)
```

AST · строки 542–582

```
544 Вызывает check(Parent)
546 Объявляет — const UWorld* World = Parent->GetWorld();
547 Если (!World || !World->GetNetDriver() || !World->GetNetDriver()->IsUsingIrisReplication())
549   Завершает вызов без значения
553 Объявляет — FNetHandle ParentHandle = GetNetHandle(Parent);
554 Если (!ensureMsgf(ParentHandle.IsValid(), TEXT("FReplicationSystemUtil::AddDependentActor Parent %s is not replicated. Cannot attach child %s as dependent"), *GetPathNameSafe(Parent), *GetNameSafe(Child)))
556   Завершает вызов без значения
559 Вызывает ForEachReplicationSystem(GEngine, World, [ParentHandle, Child, SchedulingHint](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>()) { const FNetRefHandle ParentRefHandle = Bridge->GetReplicatedRefHandle(ParentHandle); if (ParentRefHandle.IsValid()) { FNetRefHandle ChildRefHandle = Bridge->GetReplicatedRefHandle(Child); if (!ChildRefHandle.IsValid()) { // Note: direct call to bridge, might be that it should call ReplicationUtil::StartReplicatingActor instead ChildRefHandle = Bridge->StartReplicatingActor(Child); } if (ensureMsgf(ChildRefHandle.IsValid(), TEXT("FReplicationSystemUtil::AddDependentActor Child %s is not replicated"), *GetPathNameSafe(Child))) { Bridge->AddDependentObject(ParentRefHandle, ChildRefHandle, SchedulingHint); } } } } })
```

<a id="sym-1339669"></a>

## UE::Net::FReplicationSystemUtil::AddDependentActor::__anon8b36479f0902

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 560 · function

```
UE::Net::FReplicationSystemUtil::AddDependentActor::__anon8b36479f0902(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 560–581

```
559 Захват лямбды — [ParentHandle, Child, SchedulingHint]
561 Если (ReplicationSystem->IsServer())
563   Если (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>())
565     Объявляет — const FNetRefHandle ParentRefHandle = Bridge->GetReplicatedRefHandle(ParentHandle);
566     Если (ParentRefHandle.IsValid())
568       Объявляет — FNetRefHandle ChildRefHandle = Bridge->GetReplicatedRefHandle(Child);
569       Если (!ChildRefHandle.IsValid())
572         Записывает в ChildRefHandle значение Bridge->StartReplicatingActor(Child)
574       Если (ensureMsgf(ChildRefHandle.IsValid(), TEXT("FReplicationSystemUtil::AddDependentActor Child %s is not replicated"), *GetPathNameSafe(Child)))
576         Вызывает Bridge->AddDependentObject(ParentRefHandle, ChildRefHandle, SchedulingHint)
```

<a id="sym-1339670"></a>

## UE::Net::FReplicationSystemUtil::AddDependentActor

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 584 · function

```
void UE::Net::FReplicationSystemUtil::AddDependentActor(const AActor * Parent,AActor * Child)
```

Передаёт управление AddDependentActor с аргументами Parent, Child, EDependentObjectSchedulingHint::Default. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает AddDependentActor(Parent, Child, EDependentObjectSchedulingHint::Default)
```

<a id="sym-1339671"></a>

## UE::Net::FReplicationSystemUtil::RemoveDependentActor

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 589 · function

```
void UE::Net::FReplicationSystemUtil::RemoveDependentActor(const AActor * Parent,AActor * Child)
```

AST · строки 589–620

```
591 Вызывает check(Parent)
592 Объявляет — const UWorld* World = Parent->GetWorld();
593 Если (!World || !World->GetNetDriver() || !World->GetNetDriver()->IsUsingIrisReplication())
595   Завершает вызов без значения
598 Объявляет — const FNetHandle ParentHandle = GetNetHandle(Parent);
599 Объявляет — const FNetHandle ChildHandle = GetNetHandle(Child);
600 Если (!ParentHandle.IsValid() || !ChildHandle.IsValid())
602   Завершает вызов без значения
605 Вызывает ForEachReplicationSystem(GEngine, World, [ParentHandle, ChildHandle](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { const FNetRefHandle ParentRefHandle = Bridge->GetReplicatedRefHandle(ParentHandle); if (ParentRefHandle.IsValid()) { const FNetRefHandle ChildRefHandle = Bridge->GetReplicatedRefHandle(ChildHandle); Bridge->RemoveDependentObject(ParentRefHandle, ChildRefHandle); } } } })
```

<a id="sym-1339672"></a>

## UE::Net::FReplicationSystemUtil::RemoveDependentActor::__anon8b36479f0a02

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 606 · function

```
UE::Net::FReplicationSystemUtil::RemoveDependentActor::__anon8b36479f0a02(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 606–619

```
605 Захват лямбды — [ParentHandle, ChildHandle]
607 Если (ReplicationSystem->IsServer())
609   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
611     Объявляет — const FNetRefHandle ParentRefHandle = Bridge->GetReplicatedRefHandle(ParentHandle);
612     Если (ParentRefHandle.IsValid())
614       Объявляет — const FNetRefHandle ChildRefHandle = Bridge->GetReplicatedRefHandle(ChildHandle);
615       Вызывает Bridge->RemoveDependentObject(ParentRefHandle, ChildRefHandle)
```

<a id="sym-1339673"></a>

## UE::Net::FReplicationSystemUtil::SetNetConditionForActorComponent

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 622 · function

```
void UE::Net::FReplicationSystemUtil::SetNetConditionForActorComponent(const UActorComponent * ActorComponent,ELifetimeCondition NetCondition)
```

AST · строки 622–653

```
624 Если (!IsValid(ActorComponent))
626   Завершает вызов без значения
629 Объявляет — const AActor* Actor = ActorComponent->GetOwner();
630 Объявляет — const FNetHandle ActorHandle = GetNetHandle(Actor);
631 Если (!ActorHandle.IsValid())
633   Завершает вызов без значения
636 Если (const UWorld* World = Actor->GetWorld())
638   Вызывает ForEachReplicationSystem(GEngine, World, [ActorComponent, NetCondition](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { const FNetRefHandle ActorComponentRefHandle = Bridge->GetReplicatedRefHandle(ActorComponent); if (ActorComponentRefHandle.IsValid()) { Bridge->SetSubObjectNetCondition(ActorComponentRefHandle, NetCondition); } } } })
```

<a id="sym-1339674"></a>

## UE::Net::FReplicationSystemUtil::SetNetConditionForActorComponent::__anon8b36479f0b02

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 639 · function

```
UE::Net::FReplicationSystemUtil::SetNetConditionForActorComponent::__anon8b36479f0b02(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 639–651

```
638 Захват лямбды — [ActorComponent, NetCondition]
640 Если (ReplicationSystem->IsServer())
642   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
644     Объявляет — const FNetRefHandle ActorComponentRefHandle = Bridge->GetReplicatedRefHandle(ActorComponent);
645     Если (ActorComponentRefHandle.IsValid())
647       Вызывает Bridge->SetSubObjectNetCondition(ActorComponentRefHandle, NetCondition)
```

<a id="sym-1339675"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorsInWorldForNetDriver

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 655 · function

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActorsInWorldForNetDriver(UWorld * World,UNetDriver * NetDriver)
```

AST · строки 655–670

```
659 Если (World && World->bIsWorldInitialized)
661   Цикл — for (FActorIterator Iter(World); Iter; ++Iter)
663     Объявляет — AActor* Actor = *Iter;
664     Если (IsValid(Actor) && Actor->HasActorBegunPlay() && NetDriver->ShouldReplicateActor(Actor) && ULevel::IsNetActor(Actor))
666       Вызывает StartReplicatingActor(Actor)
```

<a id="sym-1339676"></a>

## UE::Net::FReplicationSystemUtil::NotifyActorDormancyChange

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 672 · function

```
void UE::Net::FReplicationSystemUtil::NotifyActorDormancyChange(UReplicationSystem * ReplicationSystem,AActor * Actor,ENetDormancy OldDormancyState)
```

AST · строки 672–690

```
674 Если (!ReplicationSystem || !ReplicationSystem->IsServer())
676   Завершает вызов без значения
679 Объявляет — const ENetDormancy Dormancy = Actor->NetDormancy;
680 Объявляет — const bool bIsPendingDormancy = (Dormancy > DORM_Awake);
682 Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
684   Объявляет — const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(Actor);
685   Если (ActorRefHandle.IsValid())
687     Вызывает Bridge->SetObjectWantsToBeDormant(ActorRefHandle, bIsPendingDormancy)
```

<a id="sym-1339677"></a>

## UE::Net::FReplicationSystemUtil::FlushNetDormancy

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 692 · function

```
void UE::Net::FReplicationSystemUtil::FlushNetDormancy(UReplicationSystem * ReplicationSystem,AActor * Actor,bool bWasDormInitial)
```

AST · строки 692–736

```
694 Если (!ReplicationSystem || !ReplicationSystem->IsServer())
696   Завершает вызов без значения
699 Если (!Actor->IsActorInitialized())
701   Вызывает UE_LOGF(LogIris, Verbose, "FReplicationSystemUtil::FlushNetDormancy called on %ls that isn't fully initialized yet. Ignoring.", ToCStr(GetFullNameSafe(Actor)))
702   Завершает вызов без значения
705 Если (!Actor->GetIsReplicated())
707   Вызывает ensureMsgf(Actor->GetIsReplicated(), TEXT("FReplicationSystemUtil::FlushNetDormancy Actor: %s is not replicated"), ToCStr(GetFullNameSafe(Actor)))
708   Завершает вызов без значения
712 Если (bWasDormInitial && (Actor->HasActorBegunPlay() || Actor->IsActorBeginningPlay()))
721   Вызывает StartReplicatingActor(Actor)
724 Объявляет — const FNetHandle ActorHandle = GetNetHandle(Actor);
725 Если (ActorHandle.IsValid())
727   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
729     Объявляет — const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle);
730     Если (ActorRefHandle.IsValid())
732       Вызывает Bridge->NetFlushDormantObject(ActorRefHandle)
```

<a id="sym-1339678"></a>

## UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 738 · function

```
void UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships(const UObject * SubObject,const UWorld * World)
```

AST · строки 738–762

```
740 Если (const UNetworkSubsystem* NetSubsystem = World ? World->GetSubsystem<UNetworkSubsystem>() : nullptr)
742   Объявляет — FObjectKey SubObjectKey(SubObject);
743   Вызывает ForEachReplicationSystem(GEngine, World, [NetSubsystem, SubObject, SubObjectKey](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(SubObject); if (RefHandle.IsValid()) { for (const FName NetGroup : NetSubsystem->GetNetConditionGroupManager().GetSubObjectNetConditionGroups(SubObjectKey)) { FNetObjectGroupHandle SubObjectGroupHandle = ReplicationSystem->GetOrCreateSubObjectFilter(NetGroup); ReplicationSystem->AddToGroup(SubObjectGroupHandle, RefHandle); } } } } })
```

<a id="sym-1339679"></a>

## UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships::__anon8b36479f0c02

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 744 · function

```
UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships::__anon8b36479f0c02(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 744–760

```
743 Захват лямбды — [NetSubsystem, SubObject, SubObjectKey]
745 Если (ReplicationSystem->IsServer())
747   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
749     Объявляет — FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(SubObject);
750     Если (RefHandle.IsValid())
752       Перебор — for (const FName NetGroup : NetSubsystem->GetNetConditionGroupManager().GetSubObjectNetConditionGroups(SubObjectKey))
754         Объявляет — FNetObjectGroupHandle SubObjectGroupHandle = ReplicationSystem->GetOrCreateSubObjectFilter(NetGroup);
755         Вызывает ReplicationSystem->AddToGroup(SubObjectGroupHandle, RefHandle)
```

<a id="sym-1339680"></a>

## UE::Net::FReplicationSystemUtil::RemoveSubObjectGroupMembership

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 764 · function

```
void UE::Net::FReplicationSystemUtil::RemoveSubObjectGroupMembership(const APlayerController * PC,const FName NetGroup)
```

AST · строки 764–779

```
766 Если (IsSpecialNetConditionGroup(NetGroup))
768   Завершает вызов без значения
772 Если (UNetConnection* Conn = PC->GetNetConnection())
774   Если (UReplicationSystem* ReplicationSystem = Conn->GetDriver() ? Conn->GetDriver()->GetReplicationSystem() : nullptr)
776     Вызывает ReplicationSystem->SetSubObjectFilterStatus(NetGroup, Conn->GetConnectionHandle(), ENetFilterStatus::Disallow)
```

<a id="sym-1339681"></a>

## UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 781 · function

```
void UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships(const APlayerController * PC)
```

AST · строки 781–799

```
784 Если (UNetConnection* Conn = PC->GetNetConnection())
786   Если (UReplicationSystem* ReplicationSystem = Conn->GetDriver() ? Conn->GetDriver()->GetReplicationSystem() : nullptr)
788     Объявляет — const FConnectionHandle ConnectionHandle = Conn->GetConnectionHandle();
789     Перебор — for (const FName NetGroup : PC->GetNetConditionGroups())
791       Если (!IsSpecialNetConditionGroup(NetGroup))
793         Объявляет — FNetObjectGroupHandle SubObjectGroupHandle = ReplicationSystem->GetOrCreateSubObjectFilter(NetGroup);
794         Вызывает ReplicationSystem->SetSubObjectFilterStatus(NetGroup, ConnectionHandle, ENetFilterStatus::Allow)
```

<a id="sym-1339682"></a>

## UE::Net::FReplicationSystemUtil::SetReplicationCondition

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 801 · function

```
void UE::Net::FReplicationSystemUtil::SetReplicationCondition(FNetHandle NetHandle,EReplicationCondition Condition,bool bEnableCondition)
```

AST · строки 801–817

```
803 Вызывает ForEachReplicationSystem([NetHandle, Condition, bEnableCondition](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(NetHandle); if (RefHandle.IsValid()) { ReplicationSystem->SetReplicationCondition(RefHandle, Condition, bEnableCondition); } } } })
```

<a id="sym-1339683"></a>

## UE::Net::FReplicationSystemUtil::SetReplicationCondition::__anon8b36479f0d02

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 804 · function

```
UE::Net::FReplicationSystemUtil::SetReplicationCondition::__anon8b36479f0d02(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 804–816

```
803 Захват лямбды — [NetHandle, Condition, bEnableCondition]
805 Если (ReplicationSystem->IsServer())
807   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
809     Объявляет — FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(NetHandle);
810     Если (RefHandle.IsValid())
812       Вызывает ReplicationSystem->SetReplicationCondition(RefHandle, Condition, bEnableCondition)
```

<a id="sym-1339684"></a>

## UE::Net::FReplicationSystemUtil::SetStaticPriority

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 819 · function

```
void UE::Net::FReplicationSystemUtil::SetStaticPriority(const AActor * Actor,float Priority)
```

AST · строки 819–838

```
821 Объявляет — FNetHandle ActorHandle = GetNetHandle(Actor);
822 Если (!ActorHandle.IsValid())
824   Завершает вызов без значения
827 Вызывает ForEachReplicationSystem([ActorHandle, Priority](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle); ReplicationSystem->SetStaticPriority(ActorRefHandle, Priority); } } })
```

<a id="sym-1339685"></a>

## UE::Net::FReplicationSystemUtil::SetStaticPriority::__anon8b36479f0e02

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 828 · function

```
UE::Net::FReplicationSystemUtil::SetStaticPriority::__anon8b36479f0e02(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 828–837

```
827 Захват лямбды — [ActorHandle, Priority]
829 Если (ReplicationSystem->IsServer())
831   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
833     Объявляет — const FNetRefHandle ActorRefHandle = Bridge->GetReplicatedRefHandle(ActorHandle);
834     Вызывает ReplicationSystem->SetStaticPriority(ActorRefHandle, Priority)
```

<a id="sym-1339686"></a>

## UE::Net::FReplicationSystemUtil::SetCullDistanceOverride

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 840 · function

```
void UE::Net::FReplicationSystemUtil::SetCullDistanceOverride(const AActor * Actor,float CullDist)
```

AST · строки 840–862

```
842 Объявляет — FNetHandle ActorHandle = GetNetHandle(Actor);
843 Если (!ActorHandle.IsValid())
845   Завершает вызов без значения
848 Вызывает ForEachReplicationSystem([ActorHandle, CullDist](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(ActorHandle); if (RefHandle.IsValid()) { ReplicationSystem->SetCullDistanceOverride(RefHandle, CullDist); } } } })
```

<a id="sym-1339687"></a>

## UE::Net::FReplicationSystemUtil::SetCullDistanceOverride::__anon8b36479f0f02

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 849 · function

```
UE::Net::FReplicationSystemUtil::SetCullDistanceOverride::__anon8b36479f0f02(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 849–861

```
848 Захват лямбды — [ActorHandle, CullDist]
850 Если (ReplicationSystem->IsServer())
852   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
854     Объявляет — FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(ActorHandle);
855     Если (RefHandle.IsValid())
857       Вызывает ReplicationSystem->SetCullDistanceOverride(RefHandle, CullDist)
```

<a id="sym-1339688"></a>

## UE::Net::FReplicationSystemUtil::ClearCullDistanceOverride

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 864 · function

```
void UE::Net::FReplicationSystemUtil::ClearCullDistanceOverride(const AActor * Actor)
```

AST · строки 864–886

```
866 Объявляет — FNetHandle ActorHandle = GetNetHandle(Actor);
867 Если (!ActorHandle.IsValid())
869   Завершает вызов без значения
872 Вызывает ForEachReplicationSystem([ActorHandle](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(ActorHandle); if (RefHandle.IsValid()) { ReplicationSystem->ClearCullDistanceOverride(RefHandle); } } } })
```

<a id="sym-1339689"></a>

## UE::Net::FReplicationSystemUtil::ClearCullDistanceOverride::__anon8b36479f1002

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 873 · function

```
UE::Net::FReplicationSystemUtil::ClearCullDistanceOverride::__anon8b36479f1002(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 873–885

```
872 Захват лямбды — [ActorHandle]
874 Если (ReplicationSystem->IsServer())
876   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
878     Объявляет — FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(ActorHandle);
879     Если (RefHandle.IsValid())
881       Вызывает ReplicationSystem->ClearCullDistanceOverride(RefHandle)
```

<a id="sym-1339690"></a>

## UE::Net::FReplicationSystemUtil::SetPollFrequency

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 888 · function

```
void UE::Net::FReplicationSystemUtil::SetPollFrequency(const UObject * Object,float PollFrequency)
```

AST · строки 888–910

```
890 Объявляет — FNetHandle NetHandle = GetNetHandle(Object);
891 Если (!NetHandle.IsValid())
893   Завершает вызов без значения
896 Вызывает ForEachReplicationSystem([NetHandle, PollFrequency](UReplicationSystem* ReplicationSystem) { if (ReplicationSystem->IsServer()) { if (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge()) { FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(NetHandle); if (RefHandle.IsValid()) { Bridge->SetPollFrequency(RefHandle, PollFrequency); } } } })
```

<a id="sym-1339691"></a>

## UE::Net::FReplicationSystemUtil::SetPollFrequency::__anon8b36479f1102

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 897 · function

```
UE::Net::FReplicationSystemUtil::SetPollFrequency::__anon8b36479f1102(UReplicationSystem* ReplicationSystem)
```

Лямбда AST · строки 897–909

```
896 Захват лямбды — [NetHandle, PollFrequency]
898 Если (ReplicationSystem->IsServer())
900   Если (UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
902     Объявляет — FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(NetHandle);
903     Если (RefHandle.IsValid())
905       Вызывает Bridge->SetPollFrequency(RefHandle, PollFrequency)
```

<a id="sym-1339692"></a>

## UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorDefer

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 912 · function

```
void UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorDefer(AActor * Actor)
```

AST · строки 912–927

```
914 Если (UWorld* World = Actor->GetWorld())
916   Если (UNetDriver* NetDriver = World->GetNetDriver())
918     Если (UReplicationSystem* ReplicationSystem = NetDriver->GetReplicationSystem())
920       Если (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>())
922         Вызывает Bridge->StartReplicatingActorDefer(Actor)
```

<a id="sym-1339693"></a>

## UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorDefer

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 929 · function

```
void UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorDefer(AActor * Actor,const FStopReplicatingActorParams & StopReplicatingActorParams)
```

AST · строки 929–944

```
931 Если (UWorld* World = Actor->GetWorld())
933   Если (UNetDriver* NetDriver = World->GetNetDriver())
935     Если (UReplicationSystem* ReplicationSystem = NetDriver->GetReplicationSystem())
937       Если (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>())
939         Вызывает Bridge->StopReplicatingActorDefer(Actor, StopReplicatingActorParams)
```

<a id="sym-1339694"></a>

## UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorComponentDefer

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 946 · function

```
void UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorComponentDefer(const AActor * Actor,UActorComponent * ActorComponent)
```

AST · строки 946–961

```
948 Если (UWorld* World = ActorComponent->GetWorld())
950   Если (UNetDriver* NetDriver = World->GetNetDriver())
952     Если (UReplicationSystem* ReplicationSystem = NetDriver->GetReplicationSystem())
954       Если (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>())
956         Вызывает Bridge->StartReplicatingComponentDefer(Actor, ActorComponent)
```

<a id="sym-1339695"></a>

## UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorComponentDefer

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 963 · function

```
void UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorComponentDefer(UActorComponent * ActorComponent,EEndReplicationFlags EndReplicationFlags)
```

AST · строки 963–978

```
965 Если (UWorld* World = ActorComponent->GetWorld())
967   Если (UNetDriver* NetDriver = World->GetNetDriver())
969     Если (UReplicationSystem* ReplicationSystem = NetDriver->GetReplicationSystem())
971       Если (UEngineReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UEngineReplicationBridge>())
973         Вызывает Bridge->StopReplicatingComponentDefer(ActorComponent, EndReplicationFlags)
```

<a id="sym-1339696"></a>

## UE::Net::FDeferredReplicationSystemCalls::FlushDeferred

Source/Runtime/Engine/Private/Net/Iris/ReplicationSystem/ReplicationSystemUtil.cpp, строка 980 · function

```
void UE::Net::FDeferredReplicationSystemCalls::FlushDeferred(UEngineReplicationBridge * Bridge)
```

Передаёт управление Bridge->FlushDeferred без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 980–983

```
982 Вызывает Bridge->FlushDeferred()
```

<a id="sym-1339697"></a>

## FDelinquencyAnalytics::FDelinquencyAnalytics

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 33 · function

```
FDelinquencyAnalytics::FDelinquencyAnalytics(const uint32 InNumberOfTopOffendersToTrack)
```

AST · строки 33–38

```
33 Инициализирует — : TotalTime(0.f), NumberOfTopOffendersToTrack(InNumberOfTopOffendersToTrack)
37 Вызывает TopOffenders.Reserve(NumberOfTopOffendersToTrack)
```

<a id="sym-1339698"></a>

## FDelinquencyAnalytics::FDelinquencyAnalytics

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 40 · function

```
FDelinquencyAnalytics::FDelinquencyAnalytics(FDelinquencyAnalytics && Other)
```

AST · строки 40–47

```
41 Инициализирует — : TopOffenders(MoveTemp(Other.TopOffenders)) , AllDelinquents(MoveTemp(Other.AllDelinquents)) , TotalTime(Other.TotalTime) , NumberOfTopOffendersToTrack(Other.NumberOfTopOffendersToTrack)
46 Вызывает TopOffenders.Reserve(NumberOfTopOffendersToTrack)
```

<a id="sym-1339699"></a>

## FDelinquencyAnalytics::Add

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 49 · function

```
void FDelinquencyAnalytics::Add(FDelinquencyNameTimePair && ToTrack)
```

AST · строки 49–146

```
51 Операция — struct FHelper { static bool Compare(const FDelinquencyNameTimePair& LHS, const FDelinquencyNameTimePair& RHS) { return LHS.TimeSeconds > RHS.TimeSeconds; } }
61 Обновляет TotalTime операцией += с ToTrack.TimeSeconds
68 Если (NumberOfTopOffendersToTrack == 0)
70   Вызывает AllDelinquents.Emplace(MoveTemp(ToTrack))
72 Иначе
72   Если (TopOffenders.Num() == 0)
74     Вызывает TopOffenders.Add(ToTrack)
75     Вызывает AllDelinquents.Emplace(MoveTemp(ToTrack))
76     Завершает вызов без значения
78   Иначе
80     Если (FDelinquencyNameTimePair* AlreadyTracked = AllDelinquents.Find(ToTrack))
83       Если (AlreadyTracked->TimeSeconds >= ToTrack.TimeSeconds)
87         Завершает вызов без значения
89       Иначе
89         Если (TopOffenders.Num() > 0)
91           Объявляет — const float LeastOffensiveTime = TopOffenders.Last().TimeSeconds;
92           Если (AlreadyTracked->TimeSeconds >= LeastOffensiveTime)
99             Объявляет — int32 MaybeOurEntry = Algo::UpperBound<>(TopOffenders, ToTrack, &FHelper::Compare);
100             Цикл с условием — while (true)
105               Если (MaybeOurEntry == TopOffenders.Num() || TopOffenders[MaybeOurEntry].TimeSeconds < AlreadyTracked->TimeSeconds)
111                 Вызывает ensureMsgf(AlreadyTracked->TimeSeconds == LeastOffensiveTime, TEXT("FDelinquencyAnalytics::Add - Unable to find expected entry %s:%f, list may not be sorted!"), *AlreadyTracked->Name.ToString(), AlreadyTracked->TimeSeconds)
112                 Выходит из ближайшего цикла или switch — break;
116               Иначе
116                 Если (TopOffenders[MaybeOurEntry].Name == AlreadyTracked->Name)
118                   Вызывает TopOffenders.RemoveAt(MaybeOurEntry, EAllowShrinking::No)
119                   Выходит из ближайшего цикла или switch — break;
122               Операция — ++MaybeOurEntry
128     Вызывает AllDelinquents.Add(ToTrack)
130     Объявляет — const int32 LocalNumberOfTopOffendersToTrack = static_cast<int32>(NumberOfTopOffendersToTrack);
131     Объявляет — const int32 InsertAt = Algo::UpperBound<>(TopOffenders, ToTrack, &FHelper::Compare);
134     Если (InsertAt < LocalNumberOfTopOffendersToTrack)
137       Если (LocalNumberOfTopOffendersToTrack == TopOffenders.Num())
139         Вызывает TopOffenders.RemoveAt(TopOffenders.Num() - 1, EAllowShrinking::No)
142       Вызывает TopOffenders.InsertUninitialized(InsertAt, 1)
143       Записывает в TopOffenders[InsertAt] значение MoveTemp(ToTrack)
```

<a id="sym-1339700"></a>

## FDelinquencyAnalytics::Add::FHelper::Compare

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 53 · function

```
bool FDelinquencyAnalytics::Add::FHelper::Compare(const FDelinquencyNameTimePair & LHS,const FDelinquencyNameTimePair & RHS)
```

Результат определяет оператор > для левого операнда LHS.TimeSeconds и правого операнда RHS.TimeSeconds.

AST · строки 53–56

```
55 Возвращает LHS.TimeSeconds > RHS.TimeSeconds
```

<a id="sym-1339701"></a>

## FDelinquencyAnalytics::Reset

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 148 · function

```
void FDelinquencyAnalytics::Reset()
```

AST · строки 148–153

```
150 Вызывает TopOffenders.Reset()
151 Вызывает AllDelinquents.Reset()
152 Записывает в TotalTime значение 0
```

<a id="sym-1339702"></a>

## FDelinquencyAnalytics::CountBytes

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 155 · function

```
void FDelinquencyAnalytics::CountBytes(FArchive & Ar) const
```

AST · строки 155–159

```
157 Вызывает TopOffenders.CountBytes(Ar)
158 Вызывает AllDelinquents.CountBytes(Ar)
```

<a id="sym-1339703"></a>

## FNetConnectionSaturationAnalytics::TrackFrame

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 161 · function

```
void FNetConnectionSaturationAnalytics::TrackFrame(const bool bIsSaturated)
```

AST · строки 161–178

```
163 Операция — ++NumberOfTrackedFrames
165 Если (bIsSaturated)
167   Операция — ++NumberOfSaturatedFrames
168   Операция — ++CurrentRunOfSaturatedFrames
169   Если (CurrentRunOfSaturatedFrames > LongestRunOfSaturatedFrames)
171     Записывает в LongestRunOfSaturatedFrames значение CurrentRunOfSaturatedFrames
174 Иначе
176   Записывает в CurrentRunOfSaturatedFrames значение 0
```

<a id="sym-1339704"></a>

## FNetConnectionSaturationAnalytics::TrackReplication

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 180 · function

```
void FNetConnectionSaturationAnalytics::TrackReplication(const bool bIsSaturated)
```

AST · строки 180–197

```
182 Операция — ++NumberOfReplications
184 Если (bIsSaturated)
186   Операция — ++NumberOfSaturatedReplications
187   Операция — ++CurrentRunOfSaturatedReplications
188   Если (CurrentRunOfSaturatedReplications > LongestRunOfSaturatedReplications)
190     Записывает в LongestRunOfSaturatedReplications значение CurrentRunOfSaturatedReplications
193 Иначе
195   Записывает в CurrentRunOfSaturatedReplications значение 0
```

<a id="sym-1339705"></a>

## FNetConnectionSaturationAnalytics::Reset

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 199 · function

```
void FNetConnectionSaturationAnalytics::Reset()
```

AST · строки 199–211

```
201 Записывает в NumberOfSaturatedFrames значение 0
202 Записывает в NumberOfTrackedFrames значение 0
203 Записывает в LongestRunOfSaturatedFrames значение 0
205 Записывает в NumberOfReplications значение 0
206 Записывает в NumberOfSaturatedReplications значение 0
207 Записывает в LongestRunOfSaturatedReplications значение 0
209 Записывает в CurrentRunOfSaturatedFrames значение 0
210 Записывает в CurrentRunOfSaturatedReplications значение 0
```

<a id="sym-1339706"></a>

## FNetConnectionPacketAnalytics::Reset

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 213 · function

```
void FNetConnectionPacketAnalytics::Reset()
```

AST · строки 213–226

```
215 Записывает в bSawPacketLossBurstThisFrame значение false
216 Записывает в NumberOfAcksThisFrame значение 0
217 Записывает в NumberOfNaksThisFrame значение 0
218 Записывает в NumberOfMissingPacketsThisFrame значение 0
219 Записывает в NumberOfPacketsThisFrame значение 0
220 Записывает в CurrentRunOfDroppedOutPackets значение 0
221 Записывает в LongestRunOfDroppedOutPackets значение 0
222 Записывает в LongestRunOfDroppedInPackets значение 0
223 Записывает в NumberOfFramesWithBurstsOfPacketLoss значение 0
224 Записывает в NumberOfFramesWithNoPackets значение 0
225 Записывает в NumberOfTrackedFrames значение 0
```

<a id="sym-1339707"></a>

## FNetConnectionPacketAnalytics::TrackAck

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 228 · function

```
void FNetConnectionPacketAnalytics::TrackAck(int32 PacketId)
```

AST · строки 228–243

```
230 Операция — ++NumberOfAcksThisFrame
233 Если (UNLIKELY(CurrentRunOfDroppedOutPackets > 0))
235   Если (NetAnalyticsCVars::NumberOfConsecutiveDroppedPacketsToConsiderBurst > 0)
237     Обновляет bSawPacketLossBurstThisFrame операцией |= с CurrentRunOfDroppedOutPackets >= static_cast<uint32>(NetAnalyticsCVars::NumberOfConsecutiveDroppedPacketsToConsiderBurst)
240   Записывает в LongestRunOfDroppedOutPackets значение FMath::Max<>(CurrentRunOfDroppedOutPackets, LongestRunOfDroppedOutPackets)
241   Записывает в CurrentRunOfDroppedOutPackets значение 0
```

<a id="sym-1339708"></a>

## FNetConnectionPacketAnalytics::TrackNak

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 245 · function

```
void FNetConnectionPacketAnalytics::TrackNak(int32 PacketId)
```

AST · строки 245–249

```
247 Операция — ++NumberOfNaksThisFrame
248 Операция — ++CurrentRunOfDroppedOutPackets
```

<a id="sym-1339709"></a>

## FNetConnectionPacketAnalytics::TrackInPacket

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 251 · function

```
void FNetConnectionPacketAnalytics::TrackInPacket(uint32 InPacketId,uint32 NumberOfMissingPackets)
```

AST · строки 251–266

```
253 Операция — ++NumberOfPacketsThisFrame
256 Если (UNLIKELY(NumberOfMissingPackets))
258   Если (NetAnalyticsCVars::NumberOfConsecutiveDroppedPacketsToConsiderBurst > 0)
260     Обновляет bSawPacketLossBurstThisFrame операцией |= с NumberOfMissingPackets >= static_cast<uint32>(NetAnalyticsCVars::NumberOfConsecutiveDroppedPacketsToConsiderBurst)
263   Обновляет NumberOfMissingPackets операцией += с NumberOfMissingPacketsThisFrame
264   Записывает в LongestRunOfDroppedInPackets значение FMath::Max<>(NumberOfMissingPackets, LongestRunOfDroppedInPackets)
```

<a id="sym-1339710"></a>

## FNetConnectionPacketAnalytics::Tick

Source/Runtime/Engine/Private/Net/NetAnalyticsTypes.cpp, строка 268 · function

```
void FNetConnectionPacketAnalytics::Tick()
```

AST · строки 268–302

```
270 Операция — ++NumberOfTrackedFrames
272 Объявляет — const int32 NumberOfInPackets = NumberOfPacketsThisFrame + NumberOfMissingPacketsThisFrame;
273 Объявляет — const int32 NumberOfOutPackets = NumberOfAcksThisFrame + NumberOfNaksThisFrame;
275 Если (NumberOfInPackets == 0 && NumberOfOutPackets == 0)
277   Операция — ++NumberOfFramesWithNoPackets
278   Завершает вызов без значения
281 Если (!bSawPacketLossBurstThisFrame && NetAnalyticsCVars::MinimumNumberOfPacketsForBurstTracking > 0 && NetAnalyticsCVars::PercentOfDroppedPacketsToConsiderBurst > 0.f)
285   Объявляет — const float PercentInPacketsLost = (NumberOfInPackets > 0) ? static_cast<float>(NumberOfMissingPacketsThisFrame) / static_cast<float>(NumberOfInPackets) : 0.f;
286   Объявляет — const float PercentOutPacketsLost = (NumberOfOutPackets > 0) ? static_cast<float>(NumberOfNaksThisFrame) / static_cast<float>(NumberOfOutPackets) : 0.f;
288   Записывает в bSawPacketLossBurstThisFrame значение (PercentInPacketsLost >= NetAnalyticsCVars::PercentOfDroppedPacketsToConsiderBurst) || (PercentOutPacketsLost >= NetAnalyticsCVars::PercentOfDroppedPacketsToConsiderBurst)
292 Если (bSawPacketLossBurstThisFrame)
294   Операция — ++NumberOfFramesWithBurstsOfPacketLoss
297 Записывает в bSawPacketLossBurstThisFrame значение false
298 Записывает в NumberOfAcksThisFrame значение 0
299 Записывает в NumberOfNaksThisFrame значение 0
300 Записывает в NumberOfMissingPacketsThisFrame значение 0
301 Записывает в NumberOfPacketsThisFrame значение 0
```

<a id="sym-1339711"></a>

## UNetFaultConfig::InitConfigDefaultsInternal

Source/Runtime/Engine/Private/Net/NetConnectionFaultRecovery.cpp, строка 14 · function

```
void UNetFaultConfig::InitConfigDefaultsInternal()
```

AST · строки 14–25

```
16 Записывает в bEnabled значение true
18 Вызывает EscalationSeverity.Empty()
20 Вызывает EscalationSeverity.Add(TEXT("Normal"))
21 Вызывает EscalationSeverity.Add(TEXT("Fault"))
22 Вызывает EscalationSeverity.Add(TEXT("PersistentFault"))
23 Вызывает EscalationSeverity.Add(TEXT("DisconnectCountdown"))
24 Вызывает EscalationSeverity.Add(TEXT("Disconnect"))
```

<a id="sym-1339712"></a>

## UE::Net::FNetConnectionFaultRecovery::InitDefaults

Source/Runtime/Engine/Private/Net/NetConnectionFaultRecovery.cpp, строка 36 · function

```
void UE::Net::FNetConnectionFaultRecovery::InitDefaults(FString InConfigContext,UNetConnection * InConnection)
```

AST · строки 36–47

```
38 Записывает в ConfigContext значение InConfigContext
39 Записывает в Connection значение InConnection
41 Если (Connection != nullptr)
43   Записывает в LastInTotalHandlerPackets значение Connection->GetInTotalHandlerPackets()
45   Вызывает DefaultFaultHandler.InitFaultRecovery(this)
```

<a id="sym-1339713"></a>

## UE::Net::FNetConnectionFaultRecovery::TickRealtime

Source/Runtime/Engine/Private/Net/NetConnectionFaultRecovery.cpp, строка 49 · function

```
void UE::Net::FNetConnectionFaultRecovery::TickRealtime(double TimeSeconds)
```

AST · строки 49–76

```
51 Если (NetFaultEscalationManager.IsValid())
53   Если (Connection != nullptr && !NetFaultEscalationManager->IsDormant())
55     Объявляет — FEscalationCounter& FrameCounter = NetFaultEscalationManager->GetFrameCounter((int32)ENetFaultCounters::PacketCount);
56     Объявляет — const int32 NewInTotalHandlerPacket = Connection->GetInTotalHandlerPackets();
58     Обновляет FrameCounter.Counter операцией += с (NewInTotalHandlerPacket - LastInTotalHandlerPackets)
59     Записывает в LastInTotalHandlerPackets значение NewInTotalHandlerPacket
62   Если (NetFaultEscalationManager->DoesRequireTick())
64     Вызывает NetFaultEscalationManager->TickRealtime(TimeSeconds)
68 Если (Connection != nullptr && (TimeSeconds - LastPerSecPacketCheck) > 1.0)
70   Объявляет — const int32 NewInTotalHandlerPacket = Connection->GetInTotalHandlerPackets();
72   Записывает в InTotalHandlerPacketsPerSec значение NewInTotalHandlerPacket - LastInTotalHandlerPacketsPerSec
73   Записывает в LastInTotalHandlerPacketsPerSec значение NewInTotalHandlerPacket
74   Записывает в LastPerSecPacketCheck значение TimeSeconds
```

<a id="sym-1339714"></a>

## UE::Net::FNetConnectionFaultRecovery::DoesRequireTick

Source/Runtime/Engine/Private/Net/NetConnectionFaultRecovery.cpp, строка 78 · function

```
bool UE::Net::FNetConnectionFaultRecovery::DoesRequireTick() const
```

Возвращает результат NetFaultEscalationManager.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–82

```
81 Возвращает NetFaultEscalationManager.IsValid()
```

<a id="sym-1339715"></a>

## UE::Net::FNetConnectionFaultRecovery::InitEscalationManager

Source/Runtime/Engine/Private/Net/NetConnectionFaultRecovery.cpp, строка 84 · function

```
void UE::Net::FNetConnectionFaultRecovery::InitEscalationManager()
```

AST · строки 84–119

```
86 Если (!NetFaultEscalationManager.IsValid())
88   Записывает в NetFaultEscalationManager значение MakeUnique<FNetFaultEscalationHandler>()
89   Вызывает NetFaultEscalationManager->SetNotifySeverityUpdate( [this](const FEscalationState& OldState, const FEscalationState& NewState, ESeverityUpdate UpdateType) { NotifySeverityUpdate(OldState, NewState, UpdateType); })
95   Вызывает NetFaultEscalationManager->Init(ConfigContext)
97   Если (Connection != nullptr)
99     Вызывает NetFaultEscalationManager->SetManagerContext(Connection->LowLevelGetRemoteAddress(true))
102   Объявляет — const int32 MaxStaticCounter = (int32)ENetFaultCounters::Max;
104   Если (LastCounterIndex != MaxStaticCounter)
106     Объявляет — const int32 FirstAddIdx = NetFaultEscalationManager->AddNewCounter(LastCounterIndex - MaxStaticCounter);
109     Вызывает check(FirstAddIdx == MaxStaticCounter)
112   Перебор — for (const FPendingCategoryRegister& CurEntry : PendingCategories)
114     Вызывает NetFaultEscalationManager->RegisterCounterCategory(CurEntry.CategoryIndex, CurEntry.CounterIndex)
117   Вызывает PendingCategories.Empty()
```

<a id="sym-1339716"></a>

## UE::Net::FNetConnectionFaultRecovery::InitEscalationManager::__anona89daaf00102

Source/Runtime/Engine/Private/Net/NetConnectionFaultRecovery.cpp, строка 91 · function

```
UE::Net::FNetConnectionFaultRecovery::InitEscalationManager::__anona89daaf00102(const FEscalationState& OldState, const FEscalationState& NewState, ESeverityUpdate UpdateType)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [this]
92 Вызывает NotifySeverityUpdate(OldState, NewState, UpdateType)
```

<a id="sym-1339717"></a>

## UE::Net::FNetConnectionFaultRecovery::NotifySeverityUpdate

Source/Runtime/Engine/Private/Net/NetConnectionFaultRecovery.cpp, строка 121 · function

```
void UE::Net::FNetConnectionFaultRecovery::NotifySeverityUpdate(const FEscalationState & OldState,const FEscalationState & NewState,ESeverityUpdate UpdateType)
```

AST · строки 121–172

```
124 Объявляет — const FNetFaultState& NetFaultState = static_cast<const FNetFaultState&>(NewState);
125 Объявляет — bool bEscalated = (UpdateType == ESeverityUpdate::Escalate || UpdateType == ESeverityUpdate::AutoEscalate);
127 Если (bEscalated)
130   Если (OldState.bDormant && InTotalHandlerPacketsPerSec > 0)
132     Объявляет — FEscalationCounter& FrameCounter = NetFaultEscalationManager->GetFrameCounter((int32)ENetFaultCounters::PacketCount);
134     Обновляет FrameCounter.Counter операцией += с InTotalHandlerPacketsPerSec
137   Если (NetFaultState.bCloseConnection && Connection != nullptr)
139     Объявляет — TPimplPtr<FNetResult, EPimplPtrMode::DeepCopy> FinalFaultList;
141     Вызывает AddToChainResultPtr(FinalFaultList, ENetCloseResult::FaultDisconnect)
142     Вызывает AddToChainResultPtr(FinalFaultList, ENetCloseResult::NotRecoverable)
143     Вызывает AddToChainResultPtr(FinalFaultList, MoveTemp(*TrackedFaults))
145     Вызывает Connection->Close(MoveTemp(*FinalFaultList))
147     Вызывает TrackedFaultEnumHashes.Empty()
149     Записывает в bDisconnected значение true
152 Иначе
154   Если (NetFaultState.bDormant && TrackedFaults.IsValid())
156     Если (Connection != nullptr)
158       Объявляет — FNetConnAnalyticsVars& AnalyticsVars = Connection->AnalyticsVars;
160       Цикл — for (FNetCloseResult::FConstIterator It(*TrackedFaults); It; ++It)
162         Объявляет — int32& CountValue = AnalyticsVars.RecoveredFaults.FindOrAdd(It->DynamicToString(ENetResultString::ResultEnumOnly));
164         Операция — CountValue++
168     Вызывает TrackedFaults.Reset()
169     Вызывает TrackedFaultEnumHashes.Empty()
```

<a id="sym-1339718"></a>

## FNetConnectionIdHandler::FNetConnectionIdHandler

Source/Runtime/Engine/Private/Net/NetConnectionIdHandler.cpp, строка 5 · function

```
FNetConnectionIdHandler::FNetConnectionIdHandler()
```

AST · строки 5–8

```
6 Инициализирует — : IdHint(0)
7 Пустое тело функции.
```

<a id="sym-1339719"></a>

## FNetConnectionIdHandler::~FNetConnectionIdHandler

Source/Runtime/Engine/Private/Net/NetConnectionIdHandler.cpp, строка 10 · function

```
FNetConnectionIdHandler::~FNetConnectionIdHandler()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1339720"></a>

## FNetConnectionIdHandler::Init

Source/Runtime/Engine/Private/Net/NetConnectionIdHandler.cpp, строка 14 · function

```
void FNetConnectionIdHandler::Init(uint32 IdCount)
```

AST · строки 14–20

```
16 Вызывает check(IdCount > 0)
17 Вызывает UsedIds.Init(false, IdCount + 1)
19 Записывает в UsedIds[0] значение true
```

<a id="sym-1339721"></a>

## FNetConnectionIdHandler::Allocate

Source/Runtime/Engine/Private/Net/NetConnectionIdHandler.cpp, строка 22 · function

```
uint32 FNetConnectionIdHandler::Allocate()
```

AST · строки 22–28

```
24 Объявляет — uint32 Id = UsedIds.FindAndSetFirstZeroBit(IdHint);
25 Вызывает ensureMsgf(Id != INDEX_NONE, TEXT("Out of connection IDs. All %d are in use."), UsedIds.Num())
26 Записывает в IdHint значение Id + 1
27 Возвращает Id != INDEX_NONE ? Id : 0U
```

<a id="sym-1339722"></a>

## FNetConnectionIdHandler::Free

Source/Runtime/Engine/Private/Net/NetConnectionIdHandler.cpp, строка 30 · function

```
void FNetConnectionIdHandler::Free(uint32 Id)
```

AST · строки 30–36

```
32 Вызывает check(Id != 0 && Id < uint32(UsedIds.Num()))
34 Записывает в UsedIds[Id] значение (Id == 0U)
35 Записывает в IdHint значение FMath::Min(IdHint, Id)
```

<a id="sym-1339723"></a>

## FNetConnectionIdHandler::GetMaxConnectionIdCount

Source/Runtime/Engine/Private/Net/NetConnectionIdHandler.cpp, строка 38 · function

```
uint32 FNetConnectionIdHandler::GetMaxConnectionIdCount() const
```

Возвращает результат UsedIds.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает UsedIds.Num()
```

<a id="sym-1339724"></a>

## UE::Net::Private::FDormantObjectReplicator::FDormantObjectReplicator

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 15 · function

```
UE::Net::Private::FDormantObjectReplicator::FDormantObjectReplicator(FObjectKey InObjectKey)
```

AST · строки 15–20

```
16 Инициализирует — : ObjectKey(InObjectKey) , Replicator(MakeShared<FObjectReplicator>())
18 Пустое тело функции.
```

<a id="sym-1339725"></a>

## UE::Net::Private::FDormantObjectReplicator::FDormantObjectReplicator

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 22 · function

```
UE::Net::Private::FDormantObjectReplicator::FDormantObjectReplicator(FObjectKey InObjectKey,const TSharedRef<FObjectReplicator> & ExistingReplicator)
```

AST · строки 22–27

```
23 Инициализирует — : ObjectKey(InObjectKey) , Replicator(ExistingReplicator)
25 Пустое тело функции.
```

<a id="sym-1339726"></a>

## UE::Net::Private::FDormantReplicatorHolder::DoesReplicatorExist

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 33 · function

```
bool UE::Net::Private::FDormantReplicatorHolder::DoesReplicatorExist(AActor * DormantActor,UObject * ReplicatedObject) const
```

AST · строки 33–43

```
35 Если (const FActorDormantReplicators* ActorReplicators = ActorReplicatorSet.Find(DormantActor))
37   Объявляет — const FObjectKey SubObjectKey = ReplicatedObject;
39   Возвращает (ActorReplicators->DormantReplicators.Find(SubObjectKey) != nullptr)
42 Возвращает false
```

<a id="sym-1339727"></a>

## UE::Net::Private::FDormantReplicatorHolder::FindReplicator

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 45 · function

```
TSharedPtr<FObjectReplicator> UE::Net::Private::FDormantReplicatorHolder::FindReplicator(AActor * DormantActor,UObject * ReplicatedObject)
```

AST · строки 45–60

```
47 Объявляет — TSharedPtr<FObjectReplicator> ReplicatorPtr;
49 Если (FActorDormantReplicators* ActorReplicators = ActorReplicatorSet.Find(DormantActor))
51   Объявляет — const FObjectKey SubObjectKey = ReplicatedObject;
53   Если (FDormantObjectReplicator* SubObjectReplicator = ActorReplicators->DormantReplicators.Find(SubObjectKey))
55     Записывает в ReplicatorPtr значение SubObjectReplicator->Replicator
59 Возвращает ReplicatorPtr
```

<a id="sym-1339728"></a>

## UE::Net::Private::FDormantReplicatorHolder::FindAndRemoveReplicator

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 62 · function

```
TSharedPtr<FObjectReplicator> UE::Net::Private::FDormantReplicatorHolder::FindAndRemoveReplicator(AActor * DormantActor,UObject * ReplicatedObject)
```

AST · строки 62–79

```
64 Объявляет — TSharedPtr<FObjectReplicator> ReplicatorPtr;
66 Если (FActorDormantReplicators* ActorReplicators = ActorReplicatorSet.Find(DormantActor))
68   Объявляет — const FObjectKey SubObjectKey = ReplicatedObject;
69   Объявляет — FSetElementId Index = ActorReplicators->DormantReplicators.FindId(ReplicatedObject);
71   Если (Index.IsValidId())
73     Записывает в ReplicatorPtr значение ActorReplicators->DormantReplicators[Index].Replicator
74     Вызывает ActorReplicators->DormantReplicators.Remove(Index)
78 Возвращает ReplicatorPtr
```

<a id="sym-1339729"></a>

## UE::Net::Private::FDormantReplicatorHolder::CreateAndStoreReplicator

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 81 · function

```
const TSharedRef<FObjectReplicator> & UE::Net::Private::FDormantReplicatorHolder::CreateAndStoreReplicator(AActor * DormantActor,UObject * ReplicatedObject,bool & bOverwroteExistingReplicator)
```

Границы Ctags · строки 81–92

```
83 Объявляет — FActorDormantReplicators& ActorReplicators = ActorReplicatorSet.FindOrAdd(FActorDormantReplicators(DormantActor));
85 Объявляет — const FObjectKey SubObjectKey = ReplicatedObject;
89 Объявляет — FSetElementId Index = ActorReplicators.DormantReplicators.Add(FDormantObjectReplicator(SubObjectKey), &bOverwroteExistingReplicator);
91 Возвращает ActorReplicators.DormantReplicators[Index].Replicator
```

<a id="sym-1339730"></a>

## UE::Net::Private::FDormantReplicatorHolder::StoreReplicator

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 94 · function

```
void UE::Net::Private::FDormantReplicatorHolder::StoreReplicator(AActor * DormantActor,UObject * ReplicatedObject,const TSharedRef<FObjectReplicator> & ObjectReplicator)
```

AST · строки 94–99

```
96 Объявляет — FActorDormantReplicators& ActorReplicators = ActorReplicatorSet.FindOrAdd(FActorDormantReplicators(DormantActor));
98 Вызывает ActorReplicators.DormantReplicators.Add(FDormantObjectReplicator(ReplicatedObject, ObjectReplicator))
```

<a id="sym-1339731"></a>

## UE::Net::Private::FDormantReplicatorHolder::RemoveStoredReplicator

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 101 · function

```
bool UE::Net::Private::FDormantReplicatorHolder::RemoveStoredReplicator(AActor * DormantActor,FObjectKey ReplicatedObjectKey)
```

AST · строки 101–117

```
103 Объявляет — FSetElementId Index = ActorReplicatorSet.FindId(DormantActor);
104 Объявляет — const bool bIsFound = Index.IsValidId();
105 Если (bIsFound)
107   Вызывает ActorReplicatorSet[Index].DormantReplicators.Remove(ReplicatedObjectKey)
110   Если (ActorReplicatorSet[Index].DormantReplicators.IsEmpty())
112     Вызывает ActorReplicatorSet.Remove(Index)
116 Возвращает bIsFound
```

<a id="sym-1339732"></a>

## UE::Net::Private::FDormantReplicatorHolder::CleanupAllReplicatorsOfActor

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 119 · function

```
void UE::Net::Private::FDormantReplicatorHolder::CleanupAllReplicatorsOfActor(AActor * DormantActor)
```

Передаёт управление ActorReplicatorSet.Remove с аргументами DormantActor. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает ActorReplicatorSet.Remove(DormantActor)
```

<a id="sym-1339733"></a>

## UE::Net::Private::FDormantReplicatorHolder::CleanupStaleObjects

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 124 · function

```
void UE::Net::Private::FDormantReplicatorHolder::CleanupStaleObjects(FNetworkObjectList & NetworkObjectList,UObject * ReferenceOwner)
```

AST · строки 124–164

```
126 Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
127   Объявляет — TArray<TWeakObjectPtr<UObject>, TInlineAllocator<16>> CleanedUpObjects;
130 Цикл — for (FActorReplicatorSet::TIterator ActorSetIt = ActorReplicatorSet.CreateIterator(); ActorSetIt; ++ActorSetIt)
132   Цикл — for (FActorDormantReplicators::FObjectReplicatorSet::TIterator ReplicatorSetIt = ActorSetIt->DormantReplicators.CreateIterator(); ReplicatorSetIt; ++ReplicatorSetIt)
134     Объявляет — FDormantObjectReplicator& DormantReplicator = *ReplicatorSetIt;
135     Объявляет — TWeakObjectPtr<UObject> DormantObjectPtr = DormantReplicator.Replicator->GetWeakObjectPtr();
137     Если (!DormantObjectPtr.IsValid())
139       Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
141         Если (ActorSetIt->OwnerActorKey != DormantReplicator.ObjectKey)
143           Вызывает CleanedUpObjects.Add(DormantObjectPtr)
147       Вызывает ReplicatorSetIt.RemoveCurrent()
151   Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
152     Если (CleanedUpObjects.Num() > 0)
154       Вызывает NetworkObjectList.RemoveMultipleSubObjectChannelReference(ActorSetIt->OwnerActorKey, CleanedUpObjects, ReferenceOwner)
155       Вызывает CleanedUpObjects.Reset()
159   Если (ActorSetIt->DormantReplicators.IsEmpty())
161     Вызывает ActorSetIt.RemoveCurrent()
```

<a id="sym-1339734"></a>

## UE::Net::Private::FDormantReplicatorHolder::ForEachDormantReplicator

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 166 · function

```
void UE::Net::Private::FDormantReplicatorHolder::ForEachDormantReplicator(UE::Net::FExecuteForEachDormantReplicator Function)
```

AST · строки 166–175

```
168 Перебор — for (const FActorDormantReplicators& ActorReplicators : ActorReplicatorSet)
170   Перебор — for (const FDormantObjectReplicator& DormantReplicator : ActorReplicators.DormantReplicators)
172     Вызывает Function(ActorReplicators.OwnerActorKey, DormantReplicator.ObjectKey, DormantReplicator.Replicator)
```

<a id="sym-1339735"></a>

## UE::Net::Private::FDormantReplicatorHolder::ForEachDormantReplicatorOfActor

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 177 · function

```
void UE::Net::Private::FDormantReplicatorHolder::ForEachDormantReplicatorOfActor(AActor * DormantActor,UE::Net::FExecuteForEachDormantReplicator Function)
```

AST · строки 177–186

```
179 Если (FActorDormantReplicators* ActorReplicators = ActorReplicatorSet.Find(DormantActor))
181   Перебор — for (const FDormantObjectReplicator& DormantReplicator : ActorReplicators->DormantReplicators)
183     Вызывает Function(ActorReplicators->OwnerActorKey, DormantReplicator.ObjectKey, DormantReplicator.Replicator)
```

<a id="sym-1339736"></a>

## UE::Net::Private::FDormantReplicatorHolder::EmptySet

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 188 · function

```
void UE::Net::Private::FDormantReplicatorHolder::EmptySet()
```

Передаёт управление ActorReplicatorSet.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает ActorReplicatorSet.Empty()
```

<a id="sym-1339737"></a>

## UE::Net::Private::FDormantReplicatorHolder::CountBytes

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 193 · function

```
void UE::Net::Private::FDormantReplicatorHolder::CountBytes(FArchive & Ar) const
```

AST · строки 193–207

```
195 Вызывает ActorReplicatorSet.CountBytes(Ar)
196 Перебор — for (const FActorDormantReplicators& ActorReplicators : ActorReplicatorSet)
198   Вызывает ActorReplicators.CountBytes(Ar)
201 Вызывает FlushedObjectMap.CountBytes(Ar)
203 Цикл — for (auto FlushedIt = FlushedObjectMap.CreateConstIterator(); FlushedIt; ++FlushedIt)
205   Вызывает FlushedIt.Value().CountBytes(Ar)
```

<a id="sym-1339738"></a>

## UE::Net::Private::FDormantReplicatorHolder::FindFlushedObjectsForActor

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 209 · function

```
UE::Net::FDormantObjectMap * UE::Net::Private::FDormantReplicatorHolder::FindFlushedObjectsForActor(AActor * Actor)
```

Возвращает результат FlushedObjectMap.Find с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает FlushedObjectMap.Find(Actor)
```

<a id="sym-1339739"></a>

## UE::Net::Private::FDormantReplicatorHolder::FindOrAddFlushedObjectsForActor

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 214 · function

```
UE::Net::FDormantObjectMap & UE::Net::Private::FDormantReplicatorHolder::FindOrAddFlushedObjectsForActor(AActor * Actor)
```

Возвращает результат FlushedObjectMap.FindOrAdd с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 214–217

```
216 Возвращает FlushedObjectMap.FindOrAdd(Actor)
```

<a id="sym-1339740"></a>

## UE::Net::Private::FDormantReplicatorHolder::ClearFlushedObjectsForActor

Source/Runtime/Engine/Private/Net/NetDormantHolder.cpp, строка 219 · function

```
void UE::Net::Private::FDormantReplicatorHolder::ClearFlushedObjectsForActor(AActor * Actor)
```

Передаёт управление FlushedObjectMap.Remove с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает FlushedObjectMap.Remove(Actor)
```

<a id="sym-1339741"></a>

## UE::Net::Private::NetEmulationHelper::CreatePersistentSimulationSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 18 · function

```
void UE::Net::Private::NetEmulationHelper::CreatePersistentSimulationSettings()
```

AST · строки 18–24

```
20 Если (!PersistentPacketSimulationSettings.IsSet())
22   Вызывает PersistentPacketSimulationSettings.Emplace(FPacketSimulationSettings())
```

<a id="sym-1339742"></a>

## UE::Net::Private::NetEmulationHelper::ApplySimulationSettingsOnNetDrivers

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 26 · function

```
void UE::Net::Private::NetEmulationHelper::ApplySimulationSettingsOnNetDrivers(UWorld * World,const FPacketSimulationSettings & Settings)
```

AST · строки 26–37

```
29 Объявляет — FWorldContext& Context = GEngine->GetWorldContextFromWorldChecked(World);
30 Перебор — for (const FNamedNetDriver& ActiveNetDriver : Context.ActiveNetDrivers)
32   Если (ActiveNetDriver.NetDriver)
34     Вызывает ActiveNetDriver.NetDriver->SetPacketSimulationSettings(Settings)
```

<a id="sym-1339743"></a>

## UE::Net::Private::NetEmulationHelper::HasPersistentPacketEmulationSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 39 · function

```
bool UE::Net::Private::NetEmulationHelper::HasPersistentPacketEmulationSettings()
```

Возвращает результат PersistentPacketSimulationSettings.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает PersistentPacketSimulationSettings.IsSet()
```

<a id="sym-1339744"></a>

## UE::Net::Private::NetEmulationHelper::ApplyPersistentPacketEmulationSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 44 · function

```
void UE::Net::Private::NetEmulationHelper::ApplyPersistentPacketEmulationSettings(UNetDriver * NetDriver)
```

AST · строки 44–47

```
46 Вызывает NetDriver->SetPacketSimulationSettings(PersistentPacketSimulationSettings.GetValue())
```

<a id="sym-1339745"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30102

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 51 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30102(const TArray<FString>& Args, UWorld* World, FOutputDevice& Output)
```

Лямбда AST · строки 51–86

```
50 Захват лямбды — []
52 Объявляет — bool bProfileApplied(false);
53 Если (Args.Num() > 0)
55   Объявляет — FString CmdParams = FString::Printf(TEXT("PktEmulationProfile=%s"), *(Args[0]));
57   Вызывает CreatePersistentSimulationSettings()
59   Записывает в bProfileApplied значение PersistentPacketSimulationSettings.GetValue().ParseSettings(*CmdParams, nullptr)
61   Если (bProfileApplied)
63     Вызывает ApplySimulationSettingsOnNetDrivers(World, PersistentPacketSimulationSettings.GetValue())
65   Иначе
67     Вызывает Output.Log(FString::Printf(TEXT("EmulationProfile: %s was not found in Engine.ini"), *(Args[0])))
70 Иначе
72   Вызывает Output.Log(FString::Printf(TEXT("Missing emulation profile name")))
75 Если (!bProfileApplied)
77   Если (const UNetworkSettings* NetworkSettings = GetDefault<UNetworkSettings>())
79     Вызывает Output.Log(TEXT("List of some supported emulation profiles:"))
80     Перебор — for (const FNetworkEmulationProfileDescription& ProfileDesc : NetworkSettings->NetworkEmulationProfiles)
82       Вызывает Output.Log(FString::Printf(TEXT("%s"), *ProfileDesc.ProfileName))
```

<a id="sym-1339746"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30202

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 90 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30202(UWorld* World)
```

Лямбда AST · строки 90–94

```
89 Захват лямбды — []
91 Вызывает CreatePersistentSimulationSettings()
92 Вызывает PersistentPacketSimulationSettings.GetValue().ResetSettings()
93 Вызывает ApplySimulationSettingsOnNetDrivers(World, PersistentPacketSimulationSettings.GetValue())
```

<a id="sym-1339747"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30302

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 99 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30302(const TArray<FString>& Args, UWorld* World, FOutputDevice& Output)
```

Лямбда AST · строки 99–107

```
98 Захват лямбды — []
100 Объявляет — UNetDriver* NetDriver = World->NetDriver;
101 Если (!NetDriver)
103   Завершает вызов без значения
106 Вызывает NetDriver->SendRPCDel.Unbind()
```

<a id="sym-1339748"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30402

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 111 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30402(const TArray<FString>& Args, UWorld* World, FOutputDevice& Output)
```

Лямбда AST · строки 111–148

```
110 Захват лямбды — []
112 Объявляет — UNetDriver* NetDriver = World->NetDriver;
113 Если (!NetDriver)
115   Завершает вызов без значения
118 Объявляет — float DropPercentage = 20.f;
119 Если (Args.Num() > 0)
121   Объявляет — float DropParam = DropPercentage;
122   Вызывает LexFromString(DropParam, *Args[0])
123   Если (DropParam > 0.0f)
125     Записывает в DropPercentage значение FMath::Min(DropParam, 100.f)
129 Вызывает NetDriver->SendRPCDel.BindLambda([DropPercentage](AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bOutBlockSendRPC) { if ((Function->FunctionFlags & FUNC_NetReliable) == 0) { const float RandValue = FMath::FRand(); bOutBlockSendRPC = RandValue > (DropPercentage * 0.01f); if (SubObject) { UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls::%ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(SubObject), *GetNameSafe(Function)); } else { UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(Function)); } } })
147 Вызывает UE_LOGF(LogNetTraffic, Warning, "Will start dropping %.2f%% of all unreliable RPCs", DropPercentage)
```

<a id="sym-1339749"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30402::__anon6caeb1e30502

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 130 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30402::__anon6caeb1e30502(AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bOutBlockSendRPC)
```

Лямбда AST · строки 130–145

```
129 Захват лямбды — [DropPercentage]
131 Если ((Function->FunctionFlags & FUNC_NetReliable) == 0)
133   Объявляет — const float RandValue = FMath::FRand();
134   Записывает в bOutBlockSendRPC значение RandValue > (DropPercentage * 0.01f)
136   Если (SubObject)
138     Вызывает UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls::%ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(SubObject), *GetNameSafe(Function))
140   Иначе
142     Вызывает UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(Function))
```

<a id="sym-1339750"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30602

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 155 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30602(const TArray<FString>& Args, UWorld* World, FOutputDevice& Output)
```

Лямбда AST · строки 155–217

```
154 Захват лямбды — []
156 Объявляет — UNetDriver* NetDriver = World->NetDriver;
157 Если (!NetDriver)
159   Завершает вызов без значения
162 Если (Args.Num() < 1)
164   Вызывает UE_LOGF(LogNet, Warning, "No class name parameter passed to NetEmulation.DropUnreliableOfActorClass")
165   Завершает вызов без значения
168 Объявляет — FString ClassNameParam = Args[0];
170 Объявляет — float DropPercentage = 20.f;
171 Если (Args.Num() > 1)
173   Объявляет — float DropParam = DropPercentage;
174   Вызывает LexFromString(DropParam, *Args[1])
175   Если (DropParam > 0.0f)
177     Записывает в DropPercentage значение FMath::Min(DropParam, 100.f)
181 Вызывает NetDriver->SendRPCDel.BindLambda([ClassNameParam, DropPercentage](AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bOutBlockSendRPC) { if ((Function->FunctionFlags & FUNC_NetReliable) == 0) { const float RandValue = FMath::FRand(); if (RandValue <= (DropPercentage * 0.01f)) { return; } bool bMatches = false; UClass* Class = Actor->GetClass(); while (Class && !bMatches) { bMatches = Class->GetName().Contains(*ClassNameParam); Class = Class->GetSuperClass(); } if (bMatches) { bOutBlockSendRPC = true; if (SubObject) { UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls::%ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(SubObject), *GetNameSafe(Function)); } else { UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(Function)); } } } })
216 Вызывает UE_LOGF(LogNetTraffic, Warning, "Will start dropping %.2f%% of all unreliable RPCs of actors of class: %ls", DropPercentage, *ClassNameParam)
```

<a id="sym-1339751"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30602::__anon6caeb1e30702

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 182 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30602::__anon6caeb1e30702(AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bOutBlockSendRPC)
```

Лямбда AST · строки 182–214

```
181 Захват лямбды — [ClassNameParam, DropPercentage]
183 Если ((Function->FunctionFlags & FUNC_NetReliable) == 0)
185   Объявляет — const float RandValue = FMath::FRand();
186   Если (RandValue <= (DropPercentage * 0.01f))
188     Завершает вызов без значения
191   Объявляет — bool bMatches = false;
193   Объявляет — UClass* Class = Actor->GetClass();
194   Цикл с условием — while (Class && !bMatches)
196     Записывает в bMatches значение Class->GetName().Contains(*ClassNameParam)
197     Записывает в Class значение Class->GetSuperClass()
200   Если (bMatches)
202     Записывает в bOutBlockSendRPC значение true
204     Если (SubObject)
206       Вызывает UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls::%ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(SubObject), *GetNameSafe(Function))
208     Иначе
210       Вызывает UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(Function))
```

<a id="sym-1339752"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30802

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 224 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30802(const TArray<FString>& Args, UWorld* World, FOutputDevice& Output)
```

Лямбда AST · строки 224–277

```
223 Захват лямбды — []
225 Объявляет — UNetDriver* NetDriver = World->NetDriver;
226 Если (!NetDriver)
228   Завершает вызов без значения
231 Если (Args.Num() < 1)
233   Вызывает UE_LOGF(LogNet, Warning, "No RPC name parameter passed to NetEmulation.DropUnreliableRPC")
234   Завершает вызов без значения
237 Объявляет — FString RPCNameParam = Args[0];
239 Объявляет — float DropPercentage = 20.f;
240 Если (Args.Num() > 1)
242   Объявляет — float DropParam = DropPercentage;
243   Вызывает LexFromString(DropParam, *Args[1])
244   Если (DropParam > 0.0f)
246     Записывает в DropPercentage значение FMath::Min(DropParam, 100.f)
250 Вызывает NetDriver->SendRPCDel.BindLambda([RPCNameParam, DropPercentage](AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bOutBlockSendRPC) { if ((Function->FunctionFlags & FUNC_NetReliable) == 0) { const float RandValue = FMath::FRand(); if (RandValue <= (DropPercentage * 0.01f)) { return; } if (Function->GetName().Contains(*RPCNameParam)) { bOutBlockSendRPC = true; if (SubObject) { UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls::%ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(SubObject), *GetNameSafe(Function)); } else { UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(Function)); } } } })
276 Вызывает UE_LOGF(LogNetTraffic, Warning, "Will start dropping %.2f%% of all unreliable RPCs named: %ls", DropPercentage, *RPCNameParam)
```

<a id="sym-1339753"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30802::__anon6caeb1e30902

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 251 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30802::__anon6caeb1e30902(AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bOutBlockSendRPC)
```

Лямбда AST · строки 251–274

```
250 Захват лямбды — [RPCNameParam, DropPercentage]
252 Если ((Function->FunctionFlags & FUNC_NetReliable) == 0)
254   Объявляет — const float RandValue = FMath::FRand();
255   Если (RandValue <= (DropPercentage * 0.01f))
257     Завершает вызов без значения
260   Если (Function->GetName().Contains(*RPCNameParam))
262     Записывает в bOutBlockSendRPC значение true
264     Если (SubObject)
266       Вызывает UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls::%ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(SubObject), *GetNameSafe(Function))
268     Иначе
270       Вызывает UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(Function))
```

<a id="sym-1339754"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30a02

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 284 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30a02(const TArray<FString>& Args, UWorld* World, FOutputDevice& Output)
```

Лямбда AST · строки 284–339

```
283 Захват лямбды — []
285 Объявляет — UNetDriver* NetDriver = World->NetDriver;
286 Если (!NetDriver)
288   Завершает вызов без значения
291 Если (Args.Num() < 1)
293   Вызывает UE_LOGF(LogNet, Warning, "No SubObject name parameter passed to NetEmulation.DropUnreliableOfSubObjectClass")
294   Завершает вызов без значения
297 Объявляет — FString SubObjectClassNameParam = Args[0];
299 Объявляет — float DropPercentage = 20.f;
300 Если (Args.Num() > 1)
302   Объявляет — float DropParam = DropPercentage;
303   Вызывает LexFromString(DropParam, *Args[1])
304   Если (DropParam > 0.0f)
306     Записывает в DropPercentage значение FMath::Min(DropParam, 100.f)
310 Вызывает NetDriver->SendRPCDel.BindLambda([SubObjectClassNameParam, DropPercentage](AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bOutBlockSendRPC) { if (SubObject && (Function->FunctionFlags & FUNC_NetReliable) == 0) { const float RandValue = FMath::FRand(); if (RandValue <= (DropPercentage * 0.01f)) { return; } bool bMatches = false; UClass* Class = SubObject->GetClass(); while (Class && !bMatches) { bMatches = Class->GetName().Contains(*SubObjectClassNameParam); Class = Class->GetSuperClass(); } if (bMatches) { bOutBlockSendRPC = true; UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls::%ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(SubObject), *GetNameSafe(Function)); } } })
338 Вызывает UE_LOGF(LogNetTraffic, Warning, "Will start dropping %.2f%% of all unreliable RPCs for subobjects: %ls", DropPercentage, *SubObjectClassNameParam)
```

<a id="sym-1339755"></a>

## UE::Net::Private::NetEmulationHelper::__anon6caeb1e30a02::__anon6caeb1e30b02

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 311 · function

```
UE::Net::Private::NetEmulationHelper::__anon6caeb1e30a02::__anon6caeb1e30b02(AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bOutBlockSendRPC)
```

Лямбда AST · строки 311–336

```
310 Захват лямбды — [SubObjectClassNameParam, DropPercentage]
312 Если (SubObject && (Function->FunctionFlags & FUNC_NetReliable) == 0)
314   Объявляет — const float RandValue = FMath::FRand();
315   Если (RandValue <= (DropPercentage * 0.01f))
317     Завершает вызов без значения
320   Объявляет — bool bMatches = false;
322   Объявляет — UClass* Class = SubObject->GetClass();
323   Цикл с условием — while (Class && !bMatches)
325     Записывает в bMatches значение Class->GetName().Contains(*SubObjectClassNameParam)
326     Записывает в Class значение Class->GetSuperClass()
329   Если (bMatches)
331     Записывает в bOutBlockSendRPC значение true
333     Вызывает UE_LOGF(LogNetTraffic, Log, "      Dropped unreliable RPC %ls::%ls : %ls", *GetFullNameSafe(Actor), *GetNameSafe(SubObject), *GetNameSafe(Function))
```

<a id="sym-1339756"></a>

## FPacketSimulationConsoleCommandVisitor::OnPacketSimulationConsoleCommand

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 375 · function

```
void FPacketSimulationConsoleCommandVisitor::OnPacketSimulationConsoleCommand(const TCHAR * Name,IConsoleObject * CVar,TArray<IConsoleObject * > & Sink)
```

Передаёт управление Sink.Add с аргументами CVar. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает Sink.Add(CVar)
```

<a id="sym-1339757"></a>

## FPacketSimulationSettings::LoadConfig

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 384 · function

```
void FPacketSimulationSettings::LoadConfig(const TCHAR * OptionalQualifier)
```

AST · строки 384–415

```
386 Ветка препроцессора — #if DO_ENABLE_NET_TEST
387   Вызывает ConfigHelperInt(TEXT("PktLoss"), PktLoss, OptionalQualifier)
389   Вызывает ConfigHelperInt(TEXT("PktLossMinSize"), PktLossMinSize, OptionalQualifier)
390   Вызывает ConfigHelperInt(TEXT("PktLossMaxSize"), PktLossMaxSize, OptionalQualifier)
392   Объявляет — bool InPktOrder = !!PktOrder;
393   Вызывает ConfigHelperBool(TEXT("PktOrder"), InPktOrder, OptionalQualifier)
394   Записывает в PktOrder значение int32(InPktOrder)
396   Вызывает ConfigHelperInt(TEXT("PktLag"), PktLag, OptionalQualifier)
397   Вызывает ConfigHelperInt(TEXT("PktLagVariance"), PktLagVariance, OptionalQualifier)
399   Вызывает ConfigHelperInt(TEXT("PktLagMin"), PktLagMin, OptionalQualifier)
400   Вызывает ConfigHelperInt(TEXT("PktLagMax"), PktLagMax, OptionalQualifier)
402   Вызывает ConfigHelperInt(TEXT("PktDup"), PktDup, OptionalQualifier)
404   Вызывает ConfigHelperInt(TEXT("PktIncomingLagMin"), PktIncomingLagMin, OptionalQualifier)
405   Вызывает ConfigHelperInt(TEXT("PktIncomingLagMax"), PktIncomingLagMax, OptionalQualifier)
406   Вызывает ConfigHelperInt(TEXT("PktIncomingLoss"), PktIncomingLoss, OptionalQualifier)
408   Вызывает ConfigHelperInt(TEXT("PktJitter"), PktJitter, OptionalQualifier)
410   Вызывает ConfigHelperInt(TEXT("PktBufferBloatInMS"), PktBufferBloatInMS, OptionalQualifier)
411   Вызывает ConfigHelperInt(TEXT("PktIncomingBufferBloatInMS"), PktIncomingBufferBloatInMS, OptionalQualifier)
413   Вызывает ValidateSettings()
```

<a id="sym-1339758"></a>

## FPacketSimulationSettings::LoadEmulationProfile

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 417 · function

```
bool FPacketSimulationSettings::LoadEmulationProfile(const TCHAR * ProfileName)
```

AST · строки 417–459

```
419 Ветка препроцессора — #if DO_ENABLE_NET_TEST
420   Объявляет — const FString SectionName = FString::Printf(TEXT("%s.%s"), TEXT("PacketSimulationProfile"), ProfileName);
422   Объявляет — TArray<FString> SectionConfigs;
423   Объявляет — bool bSectionExists = GConfig->GetSection(*SectionName, SectionConfigs, GEngineIni);
424   Если (!bSectionExists)
426     Вызывает UE_LOGF(LogNet, Log, "EmulationProfile [%ls] was not found in %ls. Packet settings were not changed", *SectionName, *GEngineIni)
427     Возвращает false
430   Вызывает ResetSettings()
432   Объявляет — UScriptStruct* ThisStruct = FPacketSimulationSettings::StaticStruct();
434   Перебор — for (const FString& ConfigVar : SectionConfigs)
436     Объявляет — FString VarName;
437     Объявляет — FString VarValue;
438     Если (ConfigVar.Split(TEXT("="), &VarName, &VarValue))
441       Если (VarName.Equals(TEXT("PacketSimulationSettings"), ESearchCase::IgnoreCase))
443         Вызывает ThisStruct->ImportText(*VarValue, this, nullptr, 0, (FOutputDevice*)GWarn, TEXT("FPacketSimulationSettings"))
445       Иначе
445         Если (FProperty* StructProperty = ThisStruct->FindPropertyByName(FName(*VarName, FNAME_Find)))
447           Вызывает StructProperty->ImportText_InContainer(*VarValue, this, nullptr, 0)
449         Иначе
451           Вызывает UE_LOGF(LogNet, Warning, "FPacketSimulationSettings::LoadEmulationProfile could not find property named %ls", *VarName)
456   Вызывает ValidateSettings()
458 Возвращает true
```

<a id="sym-1339759"></a>

## FPacketSimulationSettings::ResetSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 461 · function

```
void FPacketSimulationSettings::ResetSettings()
```

AST · строки 461–466

```
463 Ветка препроцессора — #if DO_ENABLE_NET_TEST
464   Записывает в * this значение FPacketSimulationSettings()
```

<a id="sym-1339760"></a>

## FPacketSimulationSettings::ValidateSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 468 · function

```
void FPacketSimulationSettings::ValidateSettings()
```

AST · строки 468–488

```
470 Ветка препроцессора — #if DO_ENABLE_NET_TEST
472   Записывает в PktLoss значение FMath::Clamp<int32>(PktLoss, 0, 100)
474   Записывает в PktOrder значение FMath::Clamp<int32>(PktOrder, 0, 1)
476   Записывает в PktLagMin значение FMath::Max(PktLagMin, 0)
477   Записывает в PktLagMax значение FMath::Max(PktLagMin, PktLagMax)
479   Записывает в PktDup значение FMath::Clamp<int32>(PktDup, 0, 100)
481   Записывает в PktIncomingLagMin значение FMath::Max(PktIncomingLagMin, 0)
482   Записывает в PktIncomingLagMax значение FMath::Max(PktIncomingLagMin, PktIncomingLagMax)
483   Записывает в PktIncomingLoss значение FMath::Clamp<int32>(PktIncomingLoss, 0, 100)
485   Записывает в PktBufferBloatInMS значение FMath::Max(PktBufferBloatInMS, 0)
486   Записывает в PktIncomingBufferBloatInMS значение FMath::Max(PktIncomingBufferBloatInMS, 0)
```

<a id="sym-1339761"></a>

## FPacketSimulationSettings::ConfigHelperInt

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 490 · function

```
bool FPacketSimulationSettings::ConfigHelperInt(const TCHAR * Name,int32 & Value,const TCHAR * OptionalQualifier)
```

AST · строки 490–508

```
492 Ветка препроцессора — #if DO_ENABLE_NET_TEST
494   Если (OptionalQualifier)
496     Если (GConfig->GetInt(TEXT("PacketSimulationSettings"), *FString::Printf(TEXT("%s%s"), OptionalQualifier, Name), Value, GEngineIni))
498       Возвращает true
502   Если (GConfig->GetInt(TEXT("PacketSimulationSettings"), Name, Value, GEngineIni))
504     Возвращает true
507 Возвращает false
```

<a id="sym-1339762"></a>

## FPacketSimulationSettings::ConfigHelperBool

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 510 · function

```
bool FPacketSimulationSettings::ConfigHelperBool(const TCHAR * Name,bool & Value,const TCHAR * OptionalQualifier)
```

AST · строки 510–527

```
512 Ветка препроцессора — #if DO_ENABLE_NET_TEST
513   Если (OptionalQualifier)
515     Если (GConfig->GetBool(TEXT("PacketSimulationSettings"), *FString::Printf(TEXT("%s%s"), OptionalQualifier, Name), Value, GEngineIni))
517       Возвращает true
521   Если (GConfig->GetBool(TEXT("PacketSimulationSettings"), Name, Value, GEngineIni))
523     Возвращает true
526 Возвращает false
```

<a id="sym-1339763"></a>

## FPacketSimulationSettings::ParseSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 534 · function

```
bool FPacketSimulationSettings::ParseSettings(const TCHAR * Cmd,const TCHAR * OptionalQualifier)
```

AST · строки 534–626

```
538 Объявляет — bool bParsed = false;
540 Ветка препроцессора — #if DO_ENABLE_NET_TEST
541   Объявляет — FString EmulationProfileName;
542   Если (FParse::Value(Cmd, TEXT("PktEmulationProfile="), EmulationProfileName))
544     Вызывает UE_LOGF(LogNet, Log, "Applying EmulationProfile %ls", *EmulationProfileName)
545     Записывает в bParsed значение LoadEmulationProfile(*EmulationProfileName)
547   Если (ParseHelper(Cmd, TEXT("PktLoss="), PktLoss, OptionalQualifier))
549     Записывает в bParsed значение true
550     Вызывает UE_LOGF(LogNet, Log, "PktLoss set to %d", PktLoss)
552   Если (ParseHelper(Cmd, TEXT("PktLossMinSize="), PktLossMinSize, OptionalQualifier))
554     Записывает в bParsed значение true
555     Вызывает UE_LOGF(LogNet, Log, "PktLossMinSize set to %d", PktLossMinSize)
557   Если (ParseHelper(Cmd, TEXT("PktLossMaxSize="), PktLossMaxSize, OptionalQualifier))
559     Записывает в bParsed значение true
560     Вызывает UE_LOGF(LogNet, Log, "PktLossMaxSize set to %d", PktLossMaxSize)
562   Если (ParseHelper(Cmd, TEXT("PktOrder="), PktOrder, OptionalQualifier))
564     Записывает в bParsed значение true
565     Вызывает UE_LOGF(LogNet, Log, "PktOrder set to %d", PktOrder)
567   Если (ParseHelper(Cmd, TEXT("PktLag="), PktLag, OptionalQualifier))
569     Записывает в bParsed значение true
570     Вызывает UE_LOGF(LogNet, Log, "PktLag set to %d", PktLag)
572   Если (ParseHelper(Cmd, TEXT("PktDup="), PktDup, OptionalQualifier))
574     Записывает в bParsed значение true
575     Вызывает UE_LOGF(LogNet, Log, "PktDup set to %d", PktDup)
577   Если (ParseHelper(Cmd, TEXT("PktLagVariance="), PktLagVariance, OptionalQualifier))
579     Записывает в bParsed значение true
580     Вызывает UE_LOGF(LogNet, Log, "PktLagVariance set to %d", PktLagVariance)
582   Если (ParseHelper(Cmd, TEXT("PktLagMin="), PktLagMin, OptionalQualifier))
584     Записывает в bParsed значение true
585     Вызывает UE_LOGF(LogNet, Log, "PktLagMin set to %d", PktLagMin)
587   Если (ParseHelper(Cmd, TEXT("PktLagMax="), PktLagMax, OptionalQualifier))
589     Записывает в bParsed значение true
590     Вызывает UE_LOGF(LogNet, Log, "PktLagMax set to %d", PktLagMax)
592   Если (ParseHelper(Cmd, TEXT("PktIncomingLagMin="), PktIncomingLagMin, OptionalQualifier))
594     Записывает в bParsed значение true
595     Вызывает UE_LOGF(LogNet, Log, "PktIncomingLagMin set to %d", PktIncomingLagMin)
597   Если (ParseHelper(Cmd, TEXT("PktIncomingLagMax="), PktIncomingLagMax, OptionalQualifier))
599     Записывает в bParsed значение true
600     Вызывает UE_LOGF(LogNet, Log, "PktIncomingLagMax set to %d", PktIncomingLagMax)
602   Если (ParseHelper(Cmd, TEXT("PktIncomingLoss="), PktIncomingLoss, OptionalQualifier))
604     Записывает в bParsed значение true
605     Вызывает UE_LOGF(LogNet, Log, "PktIncomingLoss set to %d", PktIncomingLoss)
607   Если (ParseHelper(Cmd, TEXT("PktJitter="), PktJitter, OptionalQualifier))
609     Записывает в bParsed значение true
610     Вызывает UE_LOGF(LogNet, Log, "PktJitter set to %d", PktJitter)
612   Если (ParseHelper(Cmd, TEXT("PktBufferBloatInMS="), PktBufferBloatInMS, OptionalQualifier))
614     Записывает в bParsed значение true
615     Вызывает UE_LOGF(LogNet, Log, "PktBufferBloatInMS set to %d", PktBufferBloatInMS)
617   Если (ParseHelper(Cmd, TEXT("PktIncomingBufferBloatInMS="), PktIncomingBufferBloatInMS, OptionalQualifier))
619     Записывает в bParsed значение true
620     Вызывает UE_LOGF(LogNet, Log, "PktIncomingBufferBloatInMS set to %d", PktIncomingBufferBloatInMS)
623   Вызывает ValidateSettings()
625 Возвращает bParsed
```

<a id="sym-1339764"></a>

## FPacketSimulationSettings::ParseHelper

Source/Runtime/Engine/Private/Net/NetEmulationHelper.cpp, строка 628 · function

```
bool FPacketSimulationSettings::ParseHelper(const TCHAR * Cmd,const TCHAR * Name,int32 & Value,const TCHAR * OptionalQualifier)
```

AST · строки 628–645

```
630 Ветка препроцессора — #if DO_ENABLE_NET_TEST
631   Если (OptionalQualifier)
633     Если (FParse::Value(Cmd, *FString::Printf(TEXT("%s%s"), OptionalQualifier, Name), Value))
635       Возвращает true
639   Если (FParse::Value(Cmd, Name, Value))
641     Возвращает true
644 Возвращает false
```

<a id="sym-1339765"></a>

## UE::Net::Private::NetEmulationHelper::CreatePersistentSimulationSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.h, строка 13 · prototype

```
void UE::Net::Private::NetEmulationHelper::CreatePersistentSimulationSettings()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339741)

<a id="sym-1339766"></a>

## UE::Net::Private::NetEmulationHelper::ApplySimulationSettingsOnNetDrivers

Source/Runtime/Engine/Private/Net/NetEmulationHelper.h, строка 14 · prototype

```
void UE::Net::Private::NetEmulationHelper::ApplySimulationSettingsOnNetDrivers(UWorld * World,const FPacketSimulationSettings & Settings)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339742)

<a id="sym-1339767"></a>

## UE::Net::Private::NetEmulationHelper::HasPersistentPacketEmulationSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.h, строка 15 · prototype

```
bool UE::Net::Private::NetEmulationHelper::HasPersistentPacketEmulationSettings()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339743)

<a id="sym-1339768"></a>

## UE::Net::Private::NetEmulationHelper::ApplyPersistentPacketEmulationSettings

Source/Runtime/Engine/Private/Net/NetEmulationHelper.h, строка 16 · prototype

```
void UE::Net::Private::NetEmulationHelper::ApplyPersistentPacketEmulationSettings(UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339744)

<a id="sym-1339769"></a>

## UE::Net::FNetIDVariant::FNetIDVariant

Source/Runtime/Engine/Private/Net/NetIDVariant.cpp, строка 9 · function

```
UE::Net::FNetIDVariant::FNetIDVariant(FNetworkGUID NetGUID)
```

AST · строки 9–12

```
10 Инициализирует — : Variant(TInPlaceType<FNetworkGUID>(), NetGUID)
11 Пустое тело функции.
```

<a id="sym-1339770"></a>

## UE::Net::FNetIDVariant::FNetIDVariant

Source/Runtime/Engine/Private/Net/NetIDVariant.cpp, строка 14 · function

```
UE::Net::FNetIDVariant::FNetIDVariant(FNetRefHandle NetRefHandle)
```

AST · строки 14–17

```
15 Инициализирует — : Variant(TInPlaceType<FNetRefHandle>(), NetRefHandle)
16 Пустое тело функции.
```

<a id="sym-1339771"></a>

## UE::Net::FNetIDVariant::operator ==

Source/Runtime/Engine/Private/Net/NetIDVariant.cpp, строка 19 · function

```
bool UE::Net::FNetIDVariant::operator ==(const FNetIDVariant & RHS) const
```

AST · строки 19–36

```
21 Если (Variant.GetIndex() != RHS.Variant.GetIndex())
23   Возвращает false
26 Если (Variant.IsType<FNetworkGUID>())
28   Возвращает Variant.Get<FNetworkGUID>() == RHS.Variant.Get<FNetworkGUID>()
30 Иначе
30   Если (Variant.IsType<FNetRefHandle>())
32     Возвращает Variant.Get<FNetRefHandle>() == RHS.Variant.Get<FNetRefHandle>()
35 Возвращает true
```

<a id="sym-1339772"></a>

## UE::Net::FNetIDVariant::IsValid

Source/Runtime/Engine/Private/Net/NetIDVariant.cpp, строка 38 · function

```
bool UE::Net::FNetIDVariant::IsValid() const
```

AST · строки 38–53

```
40 Если (Variant.IsType<FNetworkGUID>())
42   Возвращает Variant.Get<FNetworkGUID>().IsValid()
44 Иначе
45   Если (Variant.IsType<FNetRefHandle>())
47     Возвращает Variant.Get<FNetRefHandle>().IsValid()
49   Иначе
51     Возвращает false
```

<a id="sym-1339773"></a>

## UE::Net::operator <<

Source/Runtime/Engine/Private/Net/NetIDVariant.cpp, строка 55 · function

```
FArchive & UE::Net::operator <<(FArchive & Ar,FNetIDVariant & NetID)
```

Границы Ctags · строки 55–104

```
57 Объявляет — constexpr SIZE_T ExpectedSize = 3;
58 Операция — static_assert(TVariantSize_V<FNetIDVariant::FVariantType> == ExpectedSize, "FNetIDVariant variant size changed, potential serialization incompatibility.");
60 Объявляет — uint32 TypeIndex = static_cast<uint32>(NetID.Variant.GetIndex());
62 Вызывает Ar.SerializeInt(TypeIndex, TVariantSize_V<FNetIDVariant::FVariantType>)
64 Если (Ar.IsSaving())
66   Если (NetID.Variant.IsType<FNetworkGUID>())
68     Объявляет — FNetworkGUID WriteGUID = NetID.Variant.Get<FNetworkGUID>();
69     Операция — Ar << WriteGUID
71   Иначе
71     Если (NetID.Variant.IsType<FNetRefHandle>())
73       Объявляет — FNetRefHandle WriteHandle = NetID.Variant.Get<FNetRefHandle>();
74       Операция — Ar << WriteHandle
77 Иначе
79   Если (TypeIndex == FNetIDVariant::FVariantType::IndexOfType<FNetworkGUID>())
81     Объявляет — FNetworkGUID ReadGUID;
82     Операция — Ar << ReadGUID
83     Вызывает NetID.Variant.Set<FNetworkGUID>(ReadGUID)
85   Иначе
85     Если (TypeIndex == FNetIDVariant::FVariantType::IndexOfType<FNetRefHandle>())
87       Объявляет — FNetRefHandle ReadRefHandle;
88       Операция — Ar << ReadRefHandle
89       Вызывает NetID.Variant.Set<FNetRefHandle>(ReadRefHandle)
91     Иначе
91       Если (TypeIndex == FNetIDVariant::FVariantType::IndexOfType<FNetIDVariant::FEmptyID>())
93         Записывает в NetID.Variant значение FNetIDVariant::FVariantType()
95       Иначе
98         Вызывает UE_LOGF(LogNet, Warning, "Unknown TypeIndex %u reading an FNetIDVariant.", TypeIndex)
99         Вызывает Ar.SetError()
103 Возвращает Ar
```

<a id="sym-1339774"></a>

## UE::Net::FNetIDVariant::ToString

Source/Runtime/Engine/Private/Net/NetIDVariant.cpp, строка 106 · function

```
FString UE::Net::FNetIDVariant::ToString() const
```

AST · строки 106–117

```
108 Если (Variant.IsType<FNetworkGUID>())
110   Возвращает Variant.Get<FNetworkGUID>().ToString()
112 Иначе
112   Если (Variant.IsType<FNetRefHandle>())
114     Возвращает Variant.Get<FNetRefHandle>().ToString()
116 Возвращает FString("Invalid")
```

<a id="sym-1339775"></a>

## UE::Net::Private::HasMetAsyncDemoNameDebugChance

Source/Runtime/Engine/Private/Net/NetNameDebug.cpp, строка 62 · function

```
bool UE::Net::Private::HasMetAsyncDemoNameDebugChance()
```

AST · строки 62–77

```
64 Объявляет — bool bReturnVal = false;
66 Операция — GAsyncDemoNameDebugCounter--
68 Если (GAsyncDemoNameDebugCounter <= 0)
70   Объявляет — const int32 Variance = static_cast<int32>(GCVarNetAsyncDemoNameDebugChance * 0.5);
72   Записывает в bReturnVal значение GAsyncDemoNameDebugCounter == 0
73   Записывает в GAsyncDemoNameDebugCounter значение (GCVarNetAsyncDemoNameDebugChance - Variance) + FMath::RandRange(0, Variance) + 1
76 Возвращает bReturnVal
```

<a id="sym-1339776"></a>

## UE::Net::Private::StoreName_Internal

Source/Runtime/Engine/Private/Net/NetNameDebug.cpp, строка 80 · function

```
void UE::Net::Private::StoreName_Internal(FNameDebugBuffer & Buffer,FName InName)
```

AST · строки 80–95

```
82 Объявляет — const FNameEntry* NameEntry = InName.GetDisplayNameEntry();
84 Записывает в Buffer.bIsWide значение NameEntry->IsWide()
85 Записывает в Buffer.Length значение NameEntry->GetNameLength()
87 Если (Buffer.bIsWide)
89   Вызывает NameEntry->GetWideName(*reinterpret_cast<WIDECHAR(*)[NAME_SIZE]>(const_cast<WIDECHAR*>(Buffer.Wide)))
91 Иначе
93   Вызывает NameEntry->GetAnsiName(*reinterpret_cast<ANSICHAR(*)[NAME_SIZE]>(const_cast<ANSICHAR*>(Buffer.Ansi)))
```

<a id="sym-1339777"></a>

## UE::Net::Private::AppendName_Internal

Source/Runtime/Engine/Private/Net/NetNameDebug.cpp, строка 98 · function

```
void UE::Net::Private::AppendName_Internal(FNameDebugBuffer & Buffer,FName InName)
```

AST · строки 98–128

```
100 Объявляет — const FNameEntry* NameEntry = InName.GetDisplayNameEntry();
101 Объявляет — const bool bNewWide = NameEntry->IsWide();
102 Объявляет — const int32 AppendLength = NameEntry->GetNameLength();
104 Если (Buffer.Length == 0)
106   Записывает в Buffer.bIsWide значение bNewWide
109 Если (Buffer.bIsWide == bNewWide && (Buffer.Length + AppendLength + 1) < FNameDebugBuffer::MaxNameAppend)
111   Объявляет — const int32 StartOffset = Buffer.Length;
113   Обновляет Buffer.Length операцией += с AppendLength + 1
115   Если (Buffer.bIsWide)
117     Записывает в Buffer.Wide[StartOffset] значение '.'
119     Вызывает NameEntry->GetWideName(*reinterpret_cast<WIDECHAR(*)[NAME_SIZE]>(const_cast<WIDECHAR*>(Buffer.Wide) + StartOffset + 1))
121   Иначе
123     Записывает в Buffer.Ansi[StartOffset] значение '.'
125     Вызывает NameEntry->GetAnsiName(*reinterpret_cast<ANSICHAR(*)[NAME_SIZE]>(const_cast<ANSICHAR*>(Buffer.Ansi) + StartOffset + 1))
```

<a id="sym-1339778"></a>

## UE::Net::Private::AppendPathName_Internal

Source/Runtime/Engine/Private/Net/NetNameDebug.cpp, строка 131 · function

```
void UE::Net::Private::AppendPathName_Internal(FNameDebugBuffer & Buffer,const UObject * InObj)
```

AST · строки 131–141

```
133 Объявляет — const UObject* CurOuter = InObj->GetOuter();
135 Если (CurOuter != nullptr)
137   Вызывает AppendPathName_Internal(Buffer, CurOuter)
140 Вызывает AppendName_Internal(Buffer, InObj->GetFName())
```

<a id="sym-1339779"></a>

## UE::Net::Private::AppendFullName_Internal

Source/Runtime/Engine/Private/Net/NetNameDebug.cpp, строка 143 · function

```
void UE::Net::Private::AppendFullName_Internal(FNameDebugBuffer & Buffer,const UObject * InObj)
```

AST · строки 143–147

```
145 Вызывает AppendName_Internal(Buffer, InObj->GetClass()->GetFName())
146 Вызывает AppendPathName_Internal(Buffer, InObj)
```

<a id="sym-1339780"></a>

## UE::Net::Private::StoreFullName

Source/Runtime/Engine/Private/Net/NetNameDebug.cpp, строка 149 · function

```
void UE::Net::Private::StoreFullName(PTRINT BufferPtr,const UObject * InObj)
```

AST · строки 149–162

```
151 Если (BufferPtr != 0)
153   Объявляет — FNameDebugBuffer& Buffer = *reinterpret_cast<FNameDebugBuffer*>(BufferPtr);
155   Ветка препроцессора — #if UE_NET_REPACTOR_NAME_DEBUG_PROFILING
156     Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_NetAsyncDemoNameDebug, GCVarNetAsyncDemoNameDebugProfiling)
159   Вызывает StoreName_Internal(Buffer, InObj->GetClass()->GetFName())
160   Вызывает AppendPathName_Internal(Buffer, InObj)
```

<a id="sym-1339781"></a>

## UE::Net::Private::StoreSubObjectName

Source/Runtime/Engine/Private/Net/NetNameDebug.cpp, строка 164 · function

```
void UE::Net::Private::StoreSubObjectName(PTRINT BufferPtr,FName ClassName,FName ObjName,const UObject * InObj)
```

AST · строки 164–182

```
166 Если (BufferPtr != 0)
168   Объявляет — FNameDebugBuffer& Buffer = *reinterpret_cast<FNameDebugBuffer*>(BufferPtr);
170   Ветка препроцессора — #if UE_NET_REPACTOR_NAME_DEBUG_PROFILING
171     Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_NetAsyncDemoNameDebug, GCVarNetAsyncDemoNameDebugProfiling)
174   Вызывает StoreName_Internal(Buffer, ClassName)
175   Вызывает AppendName_Internal(Buffer, ObjName)
177   Если (GCVarNetSubObjectFullNameDebugUnsafe)
179     Вызывает AppendFullName_Internal(Buffer, InObj)
```

<a id="sym-1339782"></a>

## UE::Net::Private::HasMetAsyncDemoNameDebugChance

Source/Runtime/Engine/Private/Net/NetNameDebug.h, строка 44 · prototype

```
bool UE::Net::Private::HasMetAsyncDemoNameDebugChance()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339775)

Комментарий исходника

```
Returns true 'GCVarNetAsyncDemoNameDebugChance' percent of the time - but with some added determinism and variance
```

<a id="sym-1339783"></a>

## UE::Net::Private::StoreFullName

Source/Runtime/Engine/Private/Net/NetNameDebug.h, строка 47 · prototype

```
void UE::Net::Private::StoreFullName(PTRINT BufferPtr,const UObject * InObj)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339780)

Комментарий исходника

```
Equivalent to UObjectBaseUtility::GetFullName
```

<a id="sym-1339784"></a>

## UE::Net::Private::StoreSubObjectName

Source/Runtime/Engine/Private/Net/NetNameDebug.h, строка 50 · prototype

```
void UE::Net::Private::StoreSubObjectName(PTRINT BufferPtr,FName ClassName,FName ObjName,const UObject * InObj)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339781)

Комментарий исходника

```
Safely stores a subobject class and name in FNameDebugBuffer - optionally attempting an unsafe append of the full name after
```

<a id="sym-1339785"></a>

## UE::Net::Private::StoreSubObjectName

Source/Runtime/Engine/Private/Net/NetNameDebug.h, строка 52 · function

```
void UE::Net::Private::StoreSubObjectName(PTRINT BufferPtr,const FSubObjectRegistry::FEntry & SubObjectInfo)
```

AST · строки 52–55

```
54 Вызывает StoreSubObjectName(BufferPtr, SubObjectInfo.SubObjectClassName, SubObjectInfo.SubObjectName, SubObjectInfo.GetSubObject())
```

<a id="sym-1339786"></a>

## UE::Net::Private::StoreSubObjectName

Source/Runtime/Engine/Private/Net/NetNameDebug.h, строка 57 · function

```
void UE::Net::Private::StoreSubObjectName(PTRINT BufferPtr,const FReplicatedComponentInfo & ComponentInfo)
```

AST · строки 57–60

```
59 Вызывает StoreSubObjectName(BufferPtr, ComponentInfo.ComponentClassName, ComponentInfo.ComponentName, (UObject*)ComponentInfo.Component)
```

<a id="sym-1339787"></a>

## FNetPacketNotify::FNetPacketNotify

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 9 · function

```
FNetPacketNotify::FNetPacketNotify()
```

AST · строки 9–13

```
10 Инициализирует — : AckRecord(64) , WrittenHistoryWordCount(0)
12 Пустое тело функции.
```

<a id="sym-1339788"></a>

## FNetPacketNotify::GetCurrentSequenceHistoryLength

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 15 · function

```
FNetPacketNotify::SequenceNumberT::DifferenceT FNetPacketNotify::GetCurrentSequenceHistoryLength() const
```

AST · строки 15–26

```
17 Если (InAckSeq >= InAckSeqAck)
19   Возвращает FMath::Min(SequenceNumberT::Diff(InAckSeq, InAckSeqAck), (SequenceNumberT::DifferenceT)SequenceHistoryT::Size)
21 Иначе
24   Возвращает (SequenceNumberT::DifferenceT)SequenceHistoryT::Size
```

<a id="sym-1339789"></a>

## FNetPacketNotify::WillSequenceFitInSequenceHistory

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 28 · function

```
bool FNetPacketNotify::WillSequenceFitInSequenceHistory(SequenceNumberT Seq) const
```

AST · строки 28–36

```
30 Если (Seq >= InAckSeqAck)
32   Возвращает (SIZE_T)SequenceNumberT::Diff(Seq, InAckSeqAck) <= SequenceHistoryT::Size
35 Возвращает false
```

<a id="sym-1339790"></a>

## FNetPacketNotify::GetHasUnacknowledgedAcks

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 38 · function

```
bool FNetPacketNotify::GetHasUnacknowledgedAcks() const
```

AST · строки 38–48

```
40 Цикл — for (SequenceNumberT::DifferenceT It = 0, EndIt = GetCurrentSequenceHistoryLength(); It < EndIt; ++It)
42   Если (InSeqHistory.IsDelivered(It))
44     Возвращает true
47 Возвращает false
```

<a id="sym-1339791"></a>

## FNetPacketNotify::UpdateInAckSeqAck

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 50 · function

```
FNetPacketNotify::SequenceNumberT FNetPacketNotify::UpdateInAckSeqAck(SequenceNumberT::DifferenceT AckCount,SequenceNumberT AckedSeq)
```

AST · строки 50–73

```
52 Если ((SIZE_T)AckCount <= AckRecord.Count())
54   Если (AckCount > 1)
56     Вызывает AckRecord.PopNoCheck(AckCount - 1)
59   Объявляет — FSentAckData AckData = AckRecord.PeekNoCheck();
60   Вызывает AckRecord.PopNoCheck()
63   Если (AckData.OutSeq == AckedSeq)
65     Возвращает AckData.InAckSeq
70 Вызывает ensureMsgf(false, TEXT("FNetPacketNotify::UpdateInAckSeqAck - Failed to find matching AckRecord for %u"), AckedSeq.Get())
72 Возвращает SequenceNumberT(AckedSeq.Get() - MaxSequenceHistoryLength)
```

<a id="sym-1339792"></a>

## FNetPacketNotify::Init

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 75 · function

```
void FNetPacketNotify::Init(SequenceNumberT InitialInSeq,SequenceNumberT InitialOutSeq)
```

AST · строки 75–84

```
77 Вызывает InSeqHistory.Reset()
78 Записывает в InSeq значение InitialInSeq
79 Записывает в InAckSeq значение InitialInSeq
80 Записывает в InAckSeqAck значение InitialInSeq
81 Записывает в OutSeq значение InitialOutSeq
82 Записывает в OutAckSeq значение SequenceNumberT(InitialOutSeq.Get() - 1)
83 Записывает в WaitingForFlushSeqAck значение OutAckSeq
```

<a id="sym-1339793"></a>

## FNetPacketNotify::SetWaitForSequenceHistoryFlush

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 86 · function

```
void FNetPacketNotify::SetWaitForSequenceHistoryFlush()
```

AST · строки 86–97

```
88 Объявляет — SequenceNumberT FlushSeq = OutSeq;
91 Если (WrittenHistoryWordCount != 0)
93   Операция — ++FlushSeq
95 Вызывает UE_LOG_PACKET_NOTIFY_WARNING(TEXT("FNetPacketNotify::SetWaitForSequenceHistoryFlush - Wait for ack of next OutSeq: %u"), FlushSeq.Get())
96 Записывает в WaitingForFlushSeqAck значение FlushSeq
```

<a id="sym-1339794"></a>

## FNetPacketNotify::AckSeq

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 99 · function

```
void FNetPacketNotify::AckSeq(SequenceNumberT AckedSeq,bool IsAck)
```

AST · строки 99–112

```
101 Вызывает check( AckedSeq == InSeq)
102 Цикл с условием — while (AckedSeq > InAckSeq)
104   Операция — ++InAckSeq
106   Объявляет — const bool bReportAcked = InAckSeq == AckedSeq ? IsAck : false;
108   Вызывает UE_LOG_PACKET_NOTIFY(TEXT("FNetPacketNotify::AckSeq - AckedSeq: %u, IsAck %u, AckHistorySize: %d"), InAckSeq.Get(), bReportAcked ? 1u : 0u, GetCurrentSequenceHistoryLength())
110   Вызывает InSeqHistory.AddDeliveryStatus(bReportAcked)
```

<a id="sym-1339795"></a>

## FNetPacketNotify::InternalUpdate

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 114 · function

```
FNetPacketNotify::SequenceNumberT::DifferenceT FNetPacketNotify::InternalUpdate(const FNotificationHeader & NotificationData,SequenceNumberT::DifferenceT InSeqDelta)
```

AST · строки 114–157

```
116 Если (!WillSequenceFitInSequenceHistory(NotificationData.Seq) && !IsWaitingForSequenceHistoryFlush())
121   Если (GetHasUnacknowledgedAcks())
123     Вызывает SetWaitForSequenceHistoryFlush()
126     Объявляет — SequenceNumberT NewInSeqToAck(NotificationData.Seq);
127     Записывает в NewInSeqToAck значение SequenceNumberT(InAckSeqAck.Get() + MaxSequenceHistoryLength)
129     Если (NewInSeqToAck >= InAckSeq)
132       Записывает в InSeq значение NewInSeqToAck
133       Вызывает AckSeq(NewInSeqToAck, false)
135       Вызывает UE_LOG_PACKET_NOTIFY(TEXT("FNetPacketNotify::Update - Waiting for sequence history flush - Rejected: %u Last InAckSeq: %u"), NotificationData.Seq.Get(), InAckSeq.Get())
138   Иначе
141     Объявляет — const SequenceNumberT NewInAckSeqAck(NotificationData.Seq.Get() - 1);
142     Вызывает UE_LOG_PACKET_NOTIFY_WARNING(TEXT("FNetPacketNotify::Reset SequenceHistory - As it is empty. New InAckSeqAck: %u Old: %u"), NewInAckSeqAck.Get(), InAckSeqAck.Get())
143     Записывает в InAckSeqAck значение NewInAckSeqAck
144     Вызывает InSeqHistory.Reset()
149 Записывает в InSeq значение NotificationData.Seq
151 Если (IsWaitingForSequenceHistoryFlush())
153   Вызывает UE_LOG_PACKET_NOTIFY(TEXT("FNetPacketNotify::Update - Waiting for sequence history flush - Ignoring current InSeq: %u Last acked InSeq: %u"), NotificationData.Seq.Get(), InAckSeq.Get())
156 Возвращает InSeqDelta
```

<a id="sym-1339796"></a>

## __anon64e055860111::FPackedHeader::Pack

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 177 · function

```
uint32 __anon64e055860111::FPackedHeader::Pack(SequenceNumberT Seq,SequenceNumberT AckedSeq,SIZE_T HistoryWordCount,bool bResetHistory)
```

AST · строки 177–194

```
180 Вызывает check(HistoryWordCount != ResetHistoryValue)
181 Если (bResetHistory)
183   Вызывает check(HistoryWordCount + 1 == FNetPacketNotify::SequenceHistoryT::WordCount)
184   Записывает в HistoryWordCount значение ResetHistoryValue
187 Объявляет — uint32 Packed = 0u;
189 Обновляет Packed операцией |= с Seq.Get() << SeqShift
190 Обновляет Packed операцией |= с AckedSeq.Get() << AckSeqShift
191 Обновляет Packed операцией |= с HistoryWordCount & HistoryWordCountMask
193 Возвращает Packed
```

<a id="sym-1339797"></a>

## __anon64e055860111::FPackedHeader::GetSeq

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 196 · function

```
SequenceNumberT __anon64e055860111::FPackedHeader::GetSeq(uint32 Packed)
```

Возвращает результат SequenceNumberT с аргументами Packed >> SeqShift & SeqMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает SequenceNumberT(Packed >> SeqShift & SeqMask)
```

<a id="sym-1339798"></a>

## __anon64e055860111::FPackedHeader::GetAckedSeq

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 197 · function

```
SequenceNumberT __anon64e055860111::FPackedHeader::GetAckedSeq(uint32 Packed)
```

Возвращает результат SequenceNumberT с аргументами Packed >> AckSeqShift & SeqMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает SequenceNumberT(Packed >> AckSeqShift & SeqMask)
```

<a id="sym-1339799"></a>

## __anon64e055860111::FPackedHeader::GetHistoryWordCount

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 198 · function

```
SIZE_T __anon64e055860111::FPackedHeader::GetHistoryWordCount(uint32 Packed)
```

AST · строки 198–198

```
198 Возвращает (Packed & HistoryWordCountMask)
```

<a id="sym-1339800"></a>

## FNetPacketNotify::WriteHeader

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 203 · function

```
bool FNetPacketNotify::WriteHeader(FBitWriter & Writer,bool bRefresh)
```

AST с фрагментами · строки 203–248

```
206 Объявляет — SIZE_T CurrentHistoryWordCount = FMath::Clamp<SIZE_T>((GetCurrentSequenceHistoryLength() + SequenceHistoryT::BitsPerWord - 1u) / SequenceHistoryT::BitsPerWord, 1u, SequenceHistoryT::WordCount);
209 Объявляет — const bool bIsWaitingForSequenceHistoryFlush = IsWaitingForSequenceHistoryFlush();
210 Если (bIsWaitingForSequenceHistoryFlush && CurrentHistoryWordCount != SequenceHistoryT::WordCount)
212   Записывает в CurrentHistoryWordCount значение SequenceHistoryT::WordCount
216 Если (bRefresh && (CurrentHistoryWordCount > WrittenHistoryWordCount))
218   Возвращает false
222 Записывает в WrittenHistoryWordCount значение bRefresh ? WrittenHistoryWordCount : CurrentHistoryWordCount
225 Записывает в WrittenInAckSeq значение InAckSeq
227 Объявляет — SequenceNumberT::SequenceT Seq = OutSeq.Get();
230 Объявляет — SequenceNumberT::SequenceT AckedSeq = bIsWaitingForSequenceHistoryFlush ? InSeq.Get() : InAckSeq.Get();
233 Объявляет — uint32 PackedHeader = FPackedHeader::Pack(Seq, AckedSeq, WrittenHistoryWordCount - 1, bIsWaitingForSequenceHistoryFlush);
236 Операция — Writer << PackedHeader
239 Вызывает InSeqHistory.Write(Writer, WrittenHistoryWordCount)
242 Объявляет — uint16 AckedHistorySeq = InAckSeq.Get();
243 Операция — Writer << AckedHistorySeq
245 Вызывает UE_LOG_PACKET_NOTIFY(TEXT("FNetPacketNotify::WriteHeader - Seq %u, AckedSeq %u bReFresh %u bWaitingForSequenceHistoryFlush %u AckedHistorySeq %u HistorySizeInWords %" SIZE_T_FMT), Seq, AckedSeq, bRefresh ? 1u : 0u, bIsWaitingForSequenceHistoryFlush ? 1u : 0u, AckedHistorySeq, WrittenHistoryWordCount)
247 Возвращает true
```

<a id="sym-1339801"></a>

## FNetPacketNotify::ReadHeader

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 250 · function

```
bool FNetPacketNotify::ReadHeader(FNotificationHeader & Data,FBitReader & Reader) const
```

AST с фрагментами · строки 250–282

```
253 Объявляет — uint32 PackedHeader = 0;
254 Операция — Reader << PackedHeader
257 Записывает в Data.Seq значение FPackedHeader::GetSeq(PackedHeader)
258 Записывает в Data.AckedSeq значение FPackedHeader::GetAckedSeq(PackedHeader)
259 Объявляет — const SIZE_T HistoryWordCount = FPackedHeader::GetHistoryWordCount(PackedHeader);
260 Если (HistoryWordCount == FPackedHeader::ResetHistoryValue)
262   Записывает в Data.HistoryWordCount значение SequenceHistoryT::WordCount
263   Записывает в Data.bRemoteIsWaitingForHistoryReset значение true
265 Иначе
267   Записывает в Data.HistoryWordCount значение FPlatformMath::Min(HistoryWordCount + 1, SequenceHistoryT::WordCount)
268   Записывает в Data.bRemoteIsWaitingForHistoryReset значение false
272 Вызывает Data.History.Read(Reader, Data.HistoryWordCount)
275 Объявляет — uint16 AckedHistorySeq = Data.AckedSeq.Get();
276 Операция — Reader << AckedHistorySeq
277 Записывает в Data.AckedHistorySeq значение SequenceNumberT(AckedHistorySeq)
279 Вызывает UE_LOG_PACKET_NOTIFY(TEXT("FNetPacketNotify::ReadHeader - Seq %u, AckedSeq %u RemoteWaitingForFlush %u AckedHistorySeq %u HistorySizeInWords %" SIZE_T_FMT), Data.Seq.Get(), Data.AckedSeq.Get(), Data.bRemoteIsWaitingForHistoryReset ? 1U : 0U, Data.AckedHistorySeq.Get(), Data.HistoryWordCount)
281 Возвращает Reader.IsError() == false
```

<a id="sym-1339802"></a>

## FNetPacketNotify::CommitAndIncrementOutSeq

Source/Runtime/Engine/Private/Net/NetPacketNotify.cpp, строка 284 · function

```
FNetPacketNotify::SequenceNumberT FNetPacketNotify::CommitAndIncrementOutSeq()
```

AST · строки 284–294

```
287 Вызывает check(WrittenHistoryWordCount != 0)
290 Вызывает AckRecord.Enqueue( {OutSeq, WrittenInAckSeq } )
291 Записывает в WrittenHistoryWordCount значение 0u
293 Возвращает ++OutSeq
```

<a id="sym-1339803"></a>

## UE::Net::Private::FNetPingQoSBase::FNetPingQoSBase

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 92 · prototype

```
UE::Net::Private::FNetPingQoSBase::FNetPingQoSBase()
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1339804"></a>

## UE::Net::Private::FNetPingQoSBase::FNetPingQoSBase

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 100 · prototype

```
UE::Net::Private::FNetPingQoSBase::FNetPingQoSBase(EPingType InPingType,FNetPing * InOwner)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339845)

Комментарий исходника

```
Base constructor

@param InPingType	The QoS ping type this instance will handle
@param InOwner		The FNetPing instance which owns this ping type handler
```

<a id="sym-1339805"></a>

## UE::Net::Private::FNetPingQoSBase::Reset

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 105 · prototype

```
void UE::Net::Private::FNetPingQoSBase::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339847)

Комментарий исходника

```
Resets the ping type handler, discarding any active pings
```

<a id="sym-1339806"></a>

## UE::Net::Private::FNetPingQoSBase::PingResult

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 112 · prototype

```
void UE::Net::Private::FNetPingQoSBase::PingResult(FIcmpEchoResult Result)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339848)

Комментарий исходника

```
Handles receiving a QoS ping result.

@param Result	The QoS ping result to handle
```

<a id="sym-1339807"></a>

## UE::Net::Private::FNetPingQoSBase::Release

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 118 · prototype

```
void UE::Net::Private::FNetPingQoSBase::Release()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339846)

Комментарий исходника

```
Release an in-progress QoS ping handler from its Owner
```

<a id="sym-1339808"></a>

## UE::Net::Private::FNetPingICMP::FNetPingICMP

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 148 · prototype

```
UE::Net::Private::FNetPingICMP::FNetPingICMP()
```

Явное объявление · строки 148–148

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1339809"></a>

## UE::Net::Private::FNetPingICMP::FNetPingICMP

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 155 · prototype

```
UE::Net::Private::FNetPingICMP::FNetPingICMP(FNetPing * InOwner)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339849)

Комментарий исходника

```
Base constructor

@param InOwner	The FNetPing instance which owns this ping type handler
```

<a id="sym-1339810"></a>

## UE::Net::Private::FNetPingICMP::GetNetPingICMP

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 168 · prototype

```
TSharedPtr<FNetPingICMP> UE::Net::Private::FNetPingICMP::GetNetPingICMP(UNetConnection * InNetConn)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339850)

Комментарий исходника

```
Singleton for retrieving an instance to the sole ICMP ping handler.

NOTE: Only the GameNetDriver client can obtain the ICMP ping handler,
to prevent conflicting results from multiple active ICMP pings.
This is a precautionary restriction, it might be possible to support this without conflicting results.

@param InNetConn		The NetConnection whose FNetPing instance is trying to obtain the ICMP ping handler.
@return				Returns a shared pointer to the ICMP ping handler, or nullptr if not available.
```

<a id="sym-1339811"></a>

## UE::Net::Private::FNetPingICMP::Ping

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 176 · prototype

```
void UE::Net::Private::FNetPingICMP::Ping(double CurTimeSeconds,FString PingAddress)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339851)

Комментарий исходника

```
Perform an ICMP ping.

@param CurTimeSeconds	The current time, in seconds.
@param PingAddress		The address (without port) to ping.
```

<a id="sym-1339812"></a>

## UE::Net::Private::FNetPingUDPQoS::FNetPingUDPQoS

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 188 · prototype

```
UE::Net::Private::FNetPingUDPQoS::FNetPingUDPQoS()
```

Явное объявление · строки 188–188

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1339813"></a>

## UE::Net::Private::FNetPingUDPQoS::FNetPingUDPQoS

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 195 · prototype

```
UE::Net::Private::FNetPingUDPQoS::FNetPingUDPQoS(FNetPing * InOwner)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339853)

Комментарий исходника

```
Base constructor

@param InOwner		The FNetPing instance which owns this ping type handler
```

<a id="sym-1339814"></a>

## UE::Net::Private::FNetPingUDPQoS::CreateNetPingUDPQoS

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 204 · prototype

```
TSharedPtr<FNetPingUDPQoS> UE::Net::Private::FNetPingUDPQoS::CreateNetPingUDPQoS(FNetPing * InOwner)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339854)

Комментарий исходника

```
Creates a UDPQoS ping handler.

@param InOwner	The FNetPing instance that will own the UDPQoS ping handler.
@return			Returns a shared pointer to the UDPQoS ping handler.
```

<a id="sym-1339815"></a>

## UE::Net::Private::FNetPingUDPQoS::Ping

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 212 · prototype

```
void UE::Net::Private::FNetPingUDPQoS::Ping(double CurTimeSeconds,FString PingAddress)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339855)

Комментарий исходника

```
Perform a UDPQoS ping.

@param CurTimeSeconds	The current time, in seconds.
@param PingAddress		The address (with port) to ping.
```

<a id="sym-1339816"></a>

## UE::Net::FNetPing::FMovingAverageStorage::FMovingAverageStorage

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 221 · function

```
UE::Net::FNetPing::FMovingAverageStorage::FMovingAverageStorage()
```

Передаёт управление PingAccumulator.SetConsumer с аргументами &PingValues. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 221–224

```
223 Вызывает PingAccumulator.SetConsumer(&PingValues)
```

<a id="sym-1339817"></a>

## UE::Net::FNetPing::FPlayerStateAvgStorage::Reset

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 230 · function

```
void UE::Net::FNetPing::FPlayerStateAvgStorage::Reset()
```

Границы Ctags · строки 230–245

```
232 Записывает в PingCount значение 0
233 Записывает в PingTimeouts значение 0
235 Вызывает PingValues.Reset()
237 Записывает в CurPingBucket значение 0
239 Цикл — for (int32 BucketIdx=0; BucketIdx<UE_ARRAY_COUNT(PingBucket); BucketIdx++)
241   Записывает в PingBucket[BucketIdx] значение {}
244 Записывает в CurPingBucketTimestamp значение 0.0
```

<a id="sym-1339818"></a>

## UE::Net::FNetPing::FPlayerStateAvgStorage::UpdatePing

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 247 · function

```
void UE::Net::FNetPing::FPlayerStateAvgStorage::UpdatePing(double TimeVal,float InPing)
```

Границы Ctags · строки 247–277

```
252 Записывает в InPing значение FMath::Min(1.1f, InPing)
254 Вызывает PingValues.PeekMeasurement(TimeVal, static_cast<double>(InPing))
256 Объявляет — float InPingInMs = InPing * 1000.f;
258 Если ((TimeVal - CurPingBucketTimestamp) >= 1.0)
262   Вызывает RecalculateAvgPing()
264   Записывает в CurPingBucket значение (CurPingBucket + 1) % UE_ARRAY_COUNT(PingBucket)
265   Записывает в CurPingBucketTimestamp значение TimeVal
268   Записывает в PingBucket[CurPingBucket].PingSum значение FMath::FloorToInt(InPingInMs)
269   Записывает в PingBucket[CurPingBucket].PingCount значение 1
272 Иначе
272   Если (PingBucket[CurPingBucket].PingCount < 7)
274     Обновляет PingBucket[CurPingBucket].PingSum операцией += с FMath::FloorToInt(InPingInMs)
275     Операция — PingBucket[CurPingBucket].PingCount++
```

<a id="sym-1339819"></a>

## UE::Net::FNetPing::FPlayerStateAvgStorage::RecalculateAvgPing

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 279 · function

```
void UE::Net::FNetPing::FPlayerStateAvgStorage::RecalculateAvgPing()
```

Границы Ctags · строки 279–294

```
282 Объявляет — int32 Sum = 0;
283 Объявляет — int32 Count = 0;
285 Цикл — for (uint8 i=0; i<UE_ARRAY_COUNT(PingBucket); i++)
287   Обновляет Sum операцией += с PingBucket[i].PingSum
288   Обновляет Count операцией += с PingBucket[i].PingCount
291 Объявляет — const double FinalPingSeconds = (Count > 0 ? (static_cast<double>(Sum) / (static_cast<double>(Count) * 1000.0)) : 0.0);
293 Вызывает PingValues.AddSample(FinalPingSeconds)
```

<a id="sym-1339820"></a>

## UE::Net::FNetPing::FNetPing

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 300 · function

```
UE::Net::FNetPing::FNetPing(UNetConnection * InOwner)
```

AST · строки 300–303

```
301 Инициализирует — : Owner(InOwner)
302 Пустое тело функции.
```

<a id="sym-1339821"></a>

## UE::Net::FNetPing::~FNetPing

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 305 · function

```
UE::Net::FNetPing::~FNetPing()
```

AST · строки 305–316

```
307 Если (NetPingICMP.IsValid())
309   Вызывает NetPingICMP->Release()
312 Если (NetPingUDPQoS.IsValid())
314   Вызывает NetPingUDPQoS->Release()
```

<a id="sym-1339822"></a>

## UE::Net::FNetPing::CreateNetPing

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 318 · function

```
TPimplPtr<FNetPing> UE::Net::FNetPing::CreateNetPing(UNetConnection * InOwner)
```

AST · строки 318–339

```
320 Если (const UNetDriver* Driver = InOwner != nullptr ? InOwner->Driver.Get() : nullptr)
322   Объявляет — const int32 EnabledVal = CVarNetPingEnabled.GetValueOnAnyThread();
323   Объявляет — const bool bEnabledForClient = EnabledVal == 1 || EnabledVal == 2;
324   Объявляет — const bool bEnabledForServer = EnabledVal == 2 || EnabledVal == 3;
325   Объявляет — const bool bIsServer = Driver->IsServer();
326   Объявляет — const bool bIsGameDriver = (Driver->NetDriverName == NAME_GameNetDriver || Driver->NetDriverName == NAME_PendingNetDriver);
328   Если (bIsGameDriver && ((!bIsServer && bEnabledForClient) || (bIsServer && bEnabledForServer)))
330     Объявляет — TPimplPtr<FNetPing> ReturnVal = MakePimpl<FNetPing>(InOwner);
332     Вызывает ReturnVal->Init()
334     Возвращает ReturnVal
338 Возвращает nullptr
```

<a id="sym-1339823"></a>

## UE::Net::FNetPing::Init

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 341 · function

```
void UE::Net::FNetPing::Init()
```

AST с фрагментами · строки 341–470

```
343 Объявляет — using namespace UE::Net::Private;
345 Объявляет — static FString LastPingTypesCVar;
346 Объявляет — static EPingType LastPingTypes = EPingType::None;
347 Объявляет — static EPingAverageType LastPingAverageTypes[static_cast<uint32>(EPingType::Count)] = { EPingAverageType::None };
349 Объявляет — FString PingTypesCVar = CVarNetPingTypes.GetValueOnAnyThread();
351 Если (UNLIKELY(LastPingTypesCVar != PingTypesCVar))
353   Записывает в LastPingTypesCVar значение PingTypesCVar
355   Объявляет — TArray<FString> PingTypeList;
356   Объявляет — UEnum* PingTypeEnum = StaticEnum<EPingType>();
357   Объявляет — UEnum* PingAvgEnum = StaticEnum<EPingAverageType>();
359   Вызывает PingTypesCVar.ParseIntoArray(PingTypeList, TEXT(","))
361   Перебор — for (FString CurPingAndAvg : PingTypeList)
363     Объявляет — FString CurPingType;
364     Объявляет — FString CurPingAvg;
366     Если (CurPingAndAvg.Split(TEXT("="), &CurPingType, &CurPingAvg))
368       Объявляет — int64 PingTypeVal = PingTypeEnum->GetValueByNameString(CurPingType);
369       Объявляет — int64 PingAvgVal = PingAvgEnum->GetValueByNameString(CurPingAvg);
371       Если (PingTypeVal != INDEX_NONE && PingAvgVal != INDEX_NONE)
373         Объявляет — const EPingType FinalPingTypeVal = static_cast<EPingType>(PingTypeVal);
374         Объявляет — const EPingAverageType FinalPingAvgVal = static_cast<EPingAverageType>(PingAvgVal);
376         Обновляет PingTypes операцией |= с FinalPingTypeVal
378         Записывает в PingAverageTypes[PingTypeToIdx(FinalPingTypeVal)] значение FinalPingAvgVal
380       Иначе
382         Вызывает UE_LOGF(LogNet, Error, "FNetPing: Invalid 'net.NetPingTypes' entry: PingType: %ls (Valid: %i), " "PingAverageType: %ls (Valid: %i)", ToCStr(CurPingType), (int32)(PingTypeVal != INDEX_NONE), ToCStr(CurPingAvg), (int32)(PingAvgVal != INDEX_NONE))
387     Иначе
389       Вызывает UE_LOGF(LogNet, Error, "FNetPing: Invalid 'net.NetPingTypes' entry '%ls' (Full CVar: %ls)", ToCStr(CurPingAndAvg), ToCStr(PingTypesCVar))
394   Записывает в LastPingTypes значение PingTypes
396   Цикл — for (int32 AvgIdx=0; AvgIdx<UE_ARRAY_COUNT(PingAverageTypes); AvgIdx++)
398     Записывает в LastPingAverageTypes[AvgIdx] значение PingAverageTypes[AvgIdx]
401 Иначе
403   Записывает в PingTypes значение LastPingTypes
405   Цикл — for (int32 AvgIdx=0; AvgIdx<UE_ARRAY_COUNT(PingAverageTypes); AvgIdx++)
407     Записывает в PingAverageTypes[AvgIdx] значение LastPingAverageTypes[AvgIdx]
412 Объявляет — auto GetNewStorageIdx = [this](EPingAverageType AvgType) -> uint8 { if (AvgType == EPingAverageType::None) { return PingNoAverageStorage.AddDefaulted(); } else if (AvgType == EPingAverageType::MovingAverage) { return PingMovingAverageStorage.AddDefaulted(); } else //if (AvgType == EPingAverageType::PlayerStateAvg) { return PingPlayerStateAvgStorage.AddDefaulted(); } };
428 Если (EnumHasAnyFlags(PingTypes, EPingType::RoundTrip))
430   Объявляет — const int32 PingTypeIdx = PingTypeToIdx(EPingType::RoundTrip);
432   Записывает в PingAverageStorageIdx[PingTypeIdx] значение GetNewStorageIdx(PingAverageTypes[PingTypeIdx])
435 Если (EnumHasAnyFlags(PingTypes, EPingType::RoundTripExclFrame))
437   Объявляет — const int32 PingTypeIdx = PingTypeToIdx(EPingType::RoundTripExclFrame);
439   Записывает в PingAverageStorageIdx[PingTypeIdx] значение GetNewStorageIdx(PingAverageTypes[PingTypeIdx])
442 Если (UNetConnection* ServerConn = (Owner && Owner->Driver ? Owner->Driver->ServerConnection : nullptr))
444   Если (EnumHasAnyFlags(PingTypes, EPingType::ICMP))
446     Объявляет — const int32 PingTypeIdx = PingTypeToIdx(EPingType::ICMP);
448     Записывает в PingAverageStorageIdx[PingTypeIdx] значение GetNewStorageIdx(PingAverageTypes[PingTypeIdx])
450     Записывает в NetPingICMP значение FNetPingICMP::GetNetPingICMP(ServerConn)
453   Если (EnumHasAnyFlags(PingTypes, EPingType::UDPQoS))
455     Объявляет — const int32 PingTypeIdx = PingTypeToIdx(EPingType::UDPQoS);
457     Записывает в PingAverageStorageIdx[PingTypeIdx] значение GetNewStorageIdx(PingAverageTypes[PingTypeIdx])
459     Записывает в NetPingUDPQoS значение FNetPingUDPQoS::CreateNetPingUDPQoS(this)
464 Ветка препроцессора — #if STATS
465   Вызывает SET_DWORD_STAT(STAT_Ping_RoundTripInclFrame, (EnumHasAnyFlags(PingTypes, EPingType::RoundTrip) ? 0 : -1))
466   Вызывает SET_DWORD_STAT(STAT_Ping_RoundTripExclFrame, (EnumHasAnyFlags(PingTypes, EPingType::RoundTripExclFrame) ? 0 : -1))
467   Вызывает SET_DWORD_STAT(STAT_Ping_ICMP, (EnumHasAnyFlags(PingTypes, EPingType::ICMP) ? 0 : -1))
468   Вызывает SET_DWORD_STAT(STAT_Ping_UDPQoS, (EnumHasAnyFlags(PingTypes, EPingType::UDPQoS) ? 0 : -1))
```

<a id="sym-1339824"></a>

## UE::Net::FNetPing::Init::__anonbe724f030102

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 413 · function

```
uint8 UE::Net::FNetPing::Init::__anonbe724f030102(EPingAverageType AvgType)
```

Лямбда AST · строки 413–426

```
412 Захват лямбды — [this]
414 Если (AvgType == EPingAverageType::None)
416   Возвращает PingNoAverageStorage.AddDefaulted()
418 Иначе
418   Если (AvgType == EPingAverageType::MovingAverage)
420     Возвращает PingMovingAverageStorage.AddDefaulted()
422   Иначе
424     Возвращает PingPlayerStateAvgStorage.AddDefaulted()
```

<a id="sym-1339825"></a>

## UE::Net::FNetPing::UpdatePing

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 472 · function

```
void UE::Net::FNetPing::UpdatePing(EPingType PingType,double TimeVal,double PingValue)
```

AST · строки 472–524

```
474 Объявляет — using namespace UE::Net::Private;
476 Ветка препроцессора — #if STATS
477   Вызывает SCOPE_CYCLE_COUNTER(STAT_Ping_UpdatePingTime)
480 Если (EnumHasAnyFlags(PingTypes, PingType))
482   Объявляет — const int32 PingTypeIdx = PingTypeToIdxRuntime(PingType);
483   Объявляет — const uint8 StorageIdx = PingAverageStorageIdx[PingTypeIdx];
484   Объявляет — const EPingAverageType CurAvgType = PingAverageTypes[PingTypeIdx];
485   Объявляет — const int32 bUpdateCount = static_cast<int32>(!EnumHasAnyFlags(PingType, EPingType::ICMP | EPingType::UDPQoS));
487   Если (CurAvgType == EPingAverageType::None)
489     Объявляет — FNoAverageStorage& CurStorage = PingNoAverageStorage[StorageIdx];
491     Вызывает CurStorage.PingValues.AddSample(PingValue)
493     Обновляет CurStorage.PingCount операцией += с bUpdateCount
495     Ветка препроцессора — #if STATS
496       Вызывает UpdatePingStats(PingType, CurStorage.PingValues.GetCurrent())
499   Иначе
499     Если (CurAvgType == EPingAverageType::MovingAverage)
501       Объявляет — FMovingAverageStorage& CurStorage = PingMovingAverageStorage[StorageIdx];
503       Вызывает CurStorage.PingAccumulator.AddMeasurement(TimeVal, PingValue)
505       Обновляет CurStorage.PingCount операцией += с bUpdateCount
507       Ветка препроцессора — #if STATS
508         Вызывает UpdatePingStats(PingType, CurStorage.PingValues.GetCurrent())
511     Иначе
513       Объявляет — FPlayerStateAvgStorage& CurStorage = PingPlayerStateAvgStorage[StorageIdx];
515       Вызывает CurStorage.UpdatePing(TimeVal, static_cast<float>(PingValue))
517       Обновляет CurStorage.PingCount операцией += с bUpdateCount
519       Ветка препроцессора — #if STATS
520         Вызывает UpdatePingStats(PingType, CurStorage.PingValues.GetCurrent())
```

<a id="sym-1339826"></a>

## UE::Net::FNetPing::UpdatePingTimeout

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 526 · function

```
void UE::Net::FNetPing::UpdatePingTimeout(EPingType PingType)
```

AST · строки 526–592

```
528 Ветка препроцессора — #if STATS
529   Вызывает SCOPE_CYCLE_COUNTER(STAT_Ping_UpdatePingTime)
532 Если (EnumHasAnyFlags(PingTypes, PingType))
534   Объявляет — FAverageStorageBase& CurStorageBase = GetPingStorageBase(PingType);
536   Операция — CurStorageBase.PingTimeouts++
538   Ветка препроцессора — #if STATS
539     Объявляет — const double TimeoutPercent = (static_cast<double>(CurStorageBase.PingTimeouts) / static_cast<double>(CurStorageBase.PingCount)) * 100.0;
542     Вызывает UpdateTimeoutStats(PingType, CurStorageBase.PingTimeouts, TimeoutPercent)
545   Если (CurStorageBase.PingTimeouts == CurStorageBase.PingCount && CurStorageBase.PingTimeouts >= static_cast<uint32>(CVarNetPingTimeoutDisableThreshold.GetValueOnAnyThread()))
548     Объявляет — FString FailureAddress;
550     Если (PingType == EPingType::ICMP)
552       Записывает в FailureAddress значение GetICMPAddr()
554       Вызывает UE_LOGF(LogNet, Warning, "FNetPing: ICMP ping failed with 100%% timeout after '%i' tries. Disabling. " "Ping address: %ls", CurStorageBase.PingTimeouts, ToCStr(FailureAddress))
557       Ветка препроцессора — #if STATS
559         Вызывает SET_DWORD_STAT(STAT_Ping_ICMP, -2)
562       Вызывает NetPingICMP.Reset()
564     Иначе
564       Если (PingType == EPingType::UDPQoS)
566         Записывает в FailureAddress значение GetUDPQoSAddr()
568         Вызывает UE_LOGF(LogNet, Warning, "FNetPing: UDPQoS ping failed with 100%% timeout after '%i' tries. Disabling. " "Ping address: %ls", CurStorageBase.PingTimeouts, ToCStr(FailureAddress))
571         Ветка препроцессора — #if STATS
573           Вызывает SET_DWORD_STAT(STAT_Ping_UDPQoS, -2)
576         Вызывает NetPingUDPQoS.Reset()
579     Обновляет PingTypes операцией &= с ~PingType
582     Если (FailureAddress.Len() > 0 && Owner)
584       Объявляет — const uint32 PingTypeVal = static_cast<uint32>(PingType);
585       Объявляет — ENetPingControlMessage MessageType = ENetPingControlMessage::PingFailure;
586       Объявляет — FString MessageStr = FString::Printf(TEXT("%i=%s"), PingTypeVal, ToCStr(FailureAddress));
588       Вызывает FNetControlMessage<NMT_NetPing>::Send(Owner.Get(), MessageType, MessageStr)
```

<a id="sym-1339827"></a>

## UE::Net::FNetPing::UpdatePingStats

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 595 · function

```
void UE::Net::FNetPing::UpdatePingStats(EPingType PingType,double CurrentValue)
```

AST · строки 595–624

```
597 Объявляет — const int32 CurrentValueMS = FMath::TruncToInt(CurrentValue * 1000.0);
599 Если (PingType == EPingType::RoundTrip)
601   Вызывает SET_DWORD_STAT(STAT_Ping_RoundTripInclFrame, CurrentValueMS)
603 Иначе
603   Если (PingType == EPingType::RoundTripExclFrame)
605     Вызывает SET_DWORD_STAT(STAT_Ping_RoundTripExclFrame, CurrentValueMS)
607   Иначе
609     Объявляет — const FAverageStorageBase& CurStorageBase = GetPingStorageBase(PingType);
610     Объявляет — const double TimeoutPercent = (CurStorageBase.PingTimeouts == 0 ? 0.0 : (static_cast<double>(CurStorageBase.PingTimeouts) / static_cast<double>(CurStorageBase.PingCount)) * 100.0);
613     Если (PingType == EPingType::ICMP)
615       Вызывает SET_DWORD_STAT(STAT_Ping_ICMP, CurrentValueMS)
616       Вызывает SET_FLOAT_STAT(STAT_PingTimeoutPercent_ICMP, TimeoutPercent)
618     Иначе
618       Если (PingType == EPingType::UDPQoS)
620         Вызывает SET_DWORD_STAT(STAT_Ping_UDPQoS, CurrentValueMS)
621         Вызывает SET_FLOAT_STAT(STAT_PingTimeoutPercent_UDPQoS, TimeoutPercent)
```

<a id="sym-1339828"></a>

## UE::Net::FNetPing::UpdateTimeoutStats

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 626 · function

```
void UE::Net::FNetPing::UpdateTimeoutStats(EPingType PingType,uint32 NumTimeouts,double TimeoutPercent)
```

AST · строки 626–638

```
628 Если (PingType == EPingType::ICMP)
630   Вызывает SET_DWORD_STAT(STAT_PingTimeouts_ICMP, NumTimeouts)
631   Вызывает SET_FLOAT_STAT(STAT_PingTimeoutPercent_ICMP, TimeoutPercent)
633 Иначе
633   Если (PingType == EPingType::UDPQoS)
635     Вызывает SET_DWORD_STAT(STAT_PingTimeouts_UDPQoS, NumTimeouts)
636     Вызывает SET_FLOAT_STAT(STAT_PingTimeoutPercent_UDPQoS, TimeoutPercent)
```

<a id="sym-1339829"></a>

## UE::Net::FNetPing::GetPingStorageValues

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 641 · function

```
const FSampleMinMaxAvg & UE::Net::FNetPing::GetPingStorageValues(EPingType PingType) const
```

Границы Ctags · строки 641–663

```
643 Объявляет — using namespace UE::Net::Private;
645 Вызывает check(EnumHasAnyFlags(PingTypes, PingType))
647 Объявляет — const int32 PingTypeIdx = PingTypeToIdxRuntime(PingType);
648 Объявляет — const uint8 StorageIdx = PingAverageStorageIdx[PingTypeIdx];
649 Объявляет — const EPingAverageType CurAvgType = PingAverageTypes[PingTypeIdx];
651 Если (CurAvgType == EPingAverageType::None)
653   Возвращает PingNoAverageStorage[StorageIdx].PingValues
655 Иначе
655   Если (CurAvgType == EPingAverageType::MovingAverage)
657     Возвращает PingMovingAverageStorage[StorageIdx].PingValues
659   Иначе
661     Возвращает PingPlayerStateAvgStorage[StorageIdx].PingValues
```

<a id="sym-1339830"></a>

## UE::Net::FNetPing::GetPingStorageBase

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 665 · function

```
FNetPing::FAverageStorageBase & UE::Net::FNetPing::GetPingStorageBase(EPingType PingType)
```

Границы Ctags · строки 665–687

```
667 Объявляет — using namespace UE::Net::Private;
669 Вызывает check(EnumHasAnyFlags(PingTypes, PingType))
671 Объявляет — const int32 PingTypeIdx = PingTypeToIdxRuntime(PingType);
672 Объявляет — const uint8 StorageIdx = PingAverageStorageIdx[PingTypeIdx];
673 Объявляет — const EPingAverageType CurAvgType = PingAverageTypes[PingTypeIdx];
675 Если (CurAvgType == EPingAverageType::None)
677   Возвращает PingNoAverageStorage[StorageIdx]
679 Иначе
679   Если (CurAvgType == EPingAverageType::MovingAverage)
681     Возвращает PingMovingAverageStorage[StorageIdx]
683   Иначе
685     Возвращает PingPlayerStateAvgStorage[StorageIdx]
```

<a id="sym-1339831"></a>

## UE::Net::FNetPing::GetPingValues

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 689 · function

```
FPingValues UE::Net::FNetPing::GetPingValues(EPingType PingType) const
```

AST · строки 689–716

```
691 Объявляет — FPingValues ReturnVal;
693 Если (EnumHasAnyFlags(PingTypes, PingType))
695   Объявляет — const FSampleMinMaxAvg& CurStorageValues = GetPingStorageValues(PingType);
696   Объявляет — const double CurStorageMin = CurStorageValues.GetMin();
697   Объявляет — const double CurStorageMax = CurStorageValues.GetMax();
699   Если (CurStorageValues.GetSampleCount() > 0)
701     Записывает в ReturnVal.Current значение CurStorageValues.GetCurrent()
704   Если (CurStorageMin != std::numeric_limits<double>::max())
706     Записывает в ReturnVal.Min значение CurStorageMin
709   Если (CurStorageMax != std::numeric_limits<double>::min())
711     Записывает в ReturnVal.Max значение CurStorageMax
715 Возвращает ReturnVal
```

<a id="sym-1339832"></a>

## UE::Net::FNetPing::ResetPingValues

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 718 · function

```
void UE::Net::FNetPing::ResetPingValues(EPingType PingType)
```

AST · строки 718–750

```
720 Объявляет — using namespace UE::Net::Private;
722 Если (EnumHasAnyFlags(PingTypes, PingType))
724   Объявляет — const int32 PingTypeIdx = PingTypeToIdxRuntime(PingType);
725   Объявляет — const uint8 StorageIdx = PingAverageStorageIdx[PingTypeIdx];
726   Объявляет — const EPingAverageType CurAvgType = PingAverageTypes[PingTypeIdx];
728   Если (CurAvgType == EPingAverageType::None)
730     Объявляет — FNoAverageStorage& CurStorage = PingNoAverageStorage[StorageIdx];
732     Записывает в CurStorage.PingCount значение 0
733     Записывает в CurStorage.PingTimeouts значение 0
734     Вызывает CurStorage.PingValues.Reset()
736   Иначе
736     Если (CurAvgType == EPingAverageType::MovingAverage)
738       Объявляет — FMovingAverageStorage& CurStorage = PingMovingAverageStorage[StorageIdx];
740       Записывает в CurStorage.PingCount значение 0
741       Записывает в CurStorage.PingTimeouts значение 0
742       Вызывает CurStorage.PingValues.Reset()
743       Вызывает CurStorage.PingAccumulator.Reset()
745     Иначе
747       Вызывает PingPlayerStateAvgStorage[StorageIdx].Reset()
```

<a id="sym-1339833"></a>

## UE::Net::FNetPing::TickRealtime

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 752 · function

```
void UE::Net::FNetPing::TickRealtime(double CurTimeSeconds)
```

AST · строки 752–823

```
754 Если (CachedRemoteAddr.Len() > 0 && CurTimeSeconds > NextRemoteAddrCheckTimestamp)
756   Вызывает UpdateRemoteAddr(CurTimeSeconds)
759 Если (EnumHasAnyFlags(PingTypes, EPingType::ICMP) && CurTimeSeconds > NextPingTimerICMPTimestamp)
761   Записывает в NextPingTimerICMPTimestamp значение CurTimeSeconds + GNetPingICMPInterval
763   Вызывает PingTimerICMP(CurTimeSeconds)
766 Если (EnumHasAnyFlags(PingTypes, EPingType::UDPQoS) && CurTimeSeconds > NextPingTimerUDPTimestamp)
768   Записывает в NextPingTimerUDPTimestamp значение CurTimeSeconds + GNetPingUDPInterval
770   Вызывает PingTimerUDP(CurTimeSeconds)
773 Ветка препроцессора — #if !UE_BUILD_SHIPPING
774   Объявляет — static double LastDebugPingDump = 0.0;
776   Если (!!GNetPingDebugDump && (CurTimeSeconds - LastDebugPingDump) > 5.0)
778     Записывает в LastDebugPingDump значение CurTimeSeconds
780     Вызывает UE_LOGF(LogNet, Log, "FNetPing Debug Dump:")
782     Если (EnumHasAnyFlags(PingTypes, EPingType::RoundTrip))
784       Объявляет — FPingValues CurPingValues = GetPingValues(EPingType::RoundTrip);
786       Вызывает UE_LOGF(LogNet, Log, " - RoundTrip: Min: %f, Max: %f, Current: %f", CurPingValues.Min, CurPingValues.Max, CurPingValues.Current)
790     Если (EnumHasAnyFlags(PingTypes, EPingType::RoundTripExclFrame))
792       Объявляет — FPingValues CurPingValues = GetPingValues(EPingType::RoundTripExclFrame);
794       Вызывает UE_LOGF(LogNet, Log, " - RoundTripExclFrame: Min: %f, Max: %f, Current: %f", CurPingValues.Min, CurPingValues.Max, CurPingValues.Current)
798     Если (EnumHasAnyFlags(PingTypes, EPingType::ICMP))
800       Объявляет — FPingValues CurPingValues = GetPingValues(EPingType::ICMP);
801       Объявляет — const FAverageStorageBase& CurStorageBase = GetPingStorageBase(EPingType::ICMP);
802       Объявляет — const double TimeoutPercent = (static_cast<double>(CurStorageBase.PingTimeouts) / static_cast<double>(CurStorageBase.PingCount)) * 100.0;
805       Вызывает UE_LOGF(LogNet, Log, " - ICMP: Min: %f, Max: %f, Current: %f, Timeouts: %i, Timeout Percent: %f", CurPingValues.Min, CurPingValues.Max, CurPingValues.Current, CurStorageBase.PingTimeouts, TimeoutPercent)
810     Если (EnumHasAnyFlags(PingTypes, EPingType::UDPQoS))
812       Объявляет — FPingValues CurPingValues = GetPingValues(EPingType::UDPQoS);
813       Объявляет — const FAverageStorageBase& CurStorageBase = GetPingStorageBase(EPingType::UDPQoS);
814       Объявляет — const double TimeoutPercent = (static_cast<double>(CurStorageBase.PingTimeouts) / static_cast<double>(CurStorageBase.PingCount)) * 100.0;
817       Вызывает UE_LOGF(LogNet, Log, " - UDP: Min: %f, Max: %f, Current: %f, Timeouts: %i, Timeout Percent: %f", CurPingValues.Min, CurPingValues.Max, CurPingValues.Current, CurStorageBase.PingTimeouts, TimeoutPercent)
```

<a id="sym-1339834"></a>

## UE::Net::FNetPing::GetRemoteAddr

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 825 · function

```
const TCHAR * UE::Net::FNetPing::GetRemoteAddr()
```

AST · строки 825–835

```
827 Если (LIKELY(CachedRemoteAddr.Len() > 0))
829   Возвращает *CachedRemoteAddr
832 Вызывает UpdateRemoteAddr(FPlatformTime::Seconds())
834 Возвращает CachedRemoteAddr.Len() > 0 ? *CachedRemoteAddr : TEXT("")
```

<a id="sym-1339835"></a>

## UE::Net::FNetPing::GetICMPAddr

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 837 · function

```
FString UE::Net::FNetPing::GetICMPAddr()
```

AST · строки 837–840

```
839 Возвращает (OverridePingICMPAddress.Len() > 0 ? OverridePingICMPAddress : GetRemoteAddr())
```

<a id="sym-1339836"></a>

## UE::Net::FNetPing::GetUDPQoSAddr

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 842 · function

```
FString UE::Net::FNetPing::GetUDPQoSAddr()
```

AST · строки 842–860

```
844 Объявляет — TStringBuilder<256> PingIPStr;
846 Если (OverridePingUDPQoSAddress.Len() > 0)
848   Вызывает PingIPStr.Append(ToCStr(OverridePingUDPQoSAddress))
850 Иначе
852   Вызывает PingIPStr.Append(ToCStr(GetRemoteAddr()))
856 Вызывает PingIPStr.AppendChar(TEXT(':'))
857 Вызывает PingIPStr.Appendf(TEXT("%i"), (OverridePingUDPQosPort != INDEX_NONE ? OverridePingUDPQosPort : GNetPingUDPPort))
859 Возвращает PingIPStr.ToString()
```

<a id="sym-1339837"></a>

## UE::Net::FNetPing::UpdateRemoteAddr

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 862 · function

```
void UE::Net::FNetPing::UpdateRemoteAddr(double CurTimeSeconds)
```

AST · строки 862–876

```
864 Записывает в NextRemoteAddrCheckTimestamp значение CurTimeSeconds + 1.0
866 Если (UNetConnection* ServerConn = (Owner && Owner->Driver ? Owner->Driver->ServerConnection : nullptr))
868   Объявляет — TSharedPtr<const FInternetAddr> CurRemoteAddr = ServerConn->GetRemoteAddr();
870   Если (WeakRemoteAddr != CurRemoteAddr)
872     Записывает в WeakRemoteAddr значение CurRemoteAddr
873     Записывает в CachedRemoteAddr значение ServerConn->LowLevelGetRemoteAddress()
```

<a id="sym-1339838"></a>

## UE::Net::FNetPing::PingTimerICMP

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 878 · function

```
void UE::Net::FNetPing::PingTimerICMP(double CurTimeSeconds)
```

AST · строки 878–888

```
880 Если (EnumHasAnyFlags(PingTypes, EPingType::ICMP) && NetPingICMP.IsValid() && Owner && Owner->Driver && Owner->Driver->ServerConnection)
882   Объявляет — FAverageStorageBase& CurStorageBase = GetPingStorageBase(EPingType::ICMP);
884   Операция — CurStorageBase.PingCount++
886   Вызывает NetPingICMP->Ping(CurTimeSeconds, GetICMPAddr())
```

<a id="sym-1339839"></a>

## UE::Net::FNetPing::PingTimerUDP

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 890 · function

```
void UE::Net::FNetPing::PingTimerUDP(double CurTimeSeconds)
```

AST · строки 890–900

```
892 Если (EnumHasAnyFlags(PingTypes, EPingType::UDPQoS) && NetPingUDPQoS.IsValid() && Owner && Owner->Driver && Owner->Driver->ServerConnection)
894   Объявляет — FAverageStorageBase& CurStorageBase = GetPingStorageBase(EPingType::UDPQoS);
896   Операция — CurStorageBase.PingCount++
898   Вызывает NetPingUDPQoS->Ping(CurTimeSeconds, GetUDPQoSAddr())
```

<a id="sym-1339840"></a>

## UE::Net::FNetPing::HandleNetPingControlMessage

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 902 · function

```
void UE::Net::FNetPing::HandleNetPingControlMessage(UNetConnection * Connection,ENetPingControlMessage MessageType,FString MessageStr)
```

AST · строки 902–1000

```
904 Если (Connection)
906   Если (UNetDriver* Driver = Connection->Driver)
908     Объявляет — bool bIsClient = Driver->ServerConnection == Connection;
910     Объявляет — auto IsAddrValid = [](const FString& InAddr)->bool { if (InAddr.Len() < 32) { for (const TCHAR CurChar : InAddr) { // Valid characters if ((CurChar >= TEXT('0') && CurChar <= TEXT('9')) || CurChar == TEXT(':') || CurChar == TEXT('.')) { continue; } return false; } } return true; };
929     Если (bIsClient)
931       Если (MessageType == ENetPingControlMessage::SetPingAddress)
933         Если (FNetPing* NetPing = Driver->ServerConnection->GetNetPing())
935           Объявляет — TArray<FString> Args;
937           Если (MessageStr.ParseIntoArray(Args, TEXT("=")) == 2 && Args[0].IsNumeric())
939             Объявляет — const EPingType PingType = static_cast<EPingType>(FCString::Atoi(*Args[0]));
940             Объявляет — FString& PingAddress = Args[1];
942             Если (IsValidPingType(PingType) && IsAddrValid(PingAddress))
944               Вызывает NetPing->ServerSetPingAddress(PingType, PingAddress, ENetPingTargetEndpoint::DefaultEndpoint)
949       Иначе
949         Если (MessageType == ENetPingControlMessage::SetAlternatePingAddress)
951           Если (FNetPing* NetPing = Driver->ServerConnection->GetNetPing())
953             Объявляет — TArray<FString> Args;
955             Если (MessageStr.ParseIntoArray(Args, TEXT("=")) == 2 && Args[0].IsNumeric())
957               Объявляет — const EPingType PingType = static_cast<EPingType>(FCString::Atoi(*Args[0]));
958               Объявляет — FString& PingAddress = Args[1];
960               Если (IsValidPingType(PingType) && IsAddrValid(PingAddress))
962                 Вызывает NetPing->ServerSetPingAddress(PingType, PingAddress, ENetPingTargetEndpoint::AlternateEndpoint)
964                 Если (NetPing->HasAlternatePingAddress(PingType))
966                   Вызывает OnAlternatePingAddressReceivedDelegate.Broadcast(Connection, PingType, PingAddress)
973     Иначе
975       Если (MessageType == ENetPingControlMessage::PingFailure)
977         Объявляет — TArray<FString> Args;
979         Если (MessageStr.ParseIntoArray(Args, TEXT("=")) == 2 && Args[0].IsNumeric())
981           Объявляет — const EPingType PingType = static_cast<EPingType>(FCString::Atoi(*Args[0]));
982           Объявляет — FString& PingAddress = Args[1];
984           Если (IsValidPingType(PingType) && IsAddrValid(PingAddress))
986             Если (PingType == EPingType::ICMP)
988               Вызывает Connection->AnalyticsVars.AddFailedPingAddressICMP(PingAddress)
990             Иначе
990               Если (PingType == EPingType::UDPQoS)
992                 Вызывает Connection->AnalyticsVars.AddFailedPingAddressUDP(PingAddress)
```

<a id="sym-1339841"></a>

## UE::Net::FNetPing::HandleNetPingControlMessage::__anonbe724f030202

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 911 · function

```
bool UE::Net::FNetPing::HandleNetPingControlMessage::__anonbe724f030202(const FString& InAddr)
```

Лямбда AST · строки 911–927

```
910 Захват лямбды — []
912 Если (InAddr.Len() < 32)
914   Перебор — for (const TCHAR CurChar : InAddr)
917     Если ((CurChar >= TEXT('0') && CurChar <= TEXT('9')) || CurChar == TEXT(':') || CurChar == TEXT('.'))
919       Переходит к следующей итерации — continue;
922     Возвращает false
926 Возвращает true
```

<a id="sym-1339842"></a>

## UE::Net::FNetPing::ServerSetPingAddress

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1002 · function

```
void UE::Net::FNetPing::ServerSetPingAddress(EPingType PingType,FString PingAddress,ENetPingTargetEndpoint TargetEndpoint)
```

AST · строки 1002–1074

```
1004 Если (OverridePingAddressCount >= GNetPingMaxOverrideCount)
1006   Вызывает UE_LOGF(LogNet, Warning, "ServerSetPingAddress: OverridePingAddressCount %d exceeds GNetPingMaxOverrideCount: %d", OverridePingAddressCount, GNetPingMaxOverrideCount)
1007   Завершает вызов без значения
1010 Если (EnumHasAnyFlags(PingTypes, PingType))
1012   Операция — OverridePingAddressCount++
1014   Если (PingType == EPingType::ICMP)
1016     Если (PingAddress.Find(TEXT(":")) == INDEX_NONE)
1018       Если (TargetEndpoint != ENetPingTargetEndpoint::DefaultEndpoint)
1020         Вызывает UE_LOGF(LogNet, Log, "ServerSetPingAddress: EPingType::ICMP PingAddress: %ls", ToCStr(PingAddress))
1023         Записывает в OverridePingICMPAddress значение PingAddress
1025         Вызывает ResetPingValues(EPingType::ICMP)
1027       Иначе
1029         Вызывает UE_LOGF(LogNet, Warning, "ServerSetPingAddress: EPingType::ICMP does not currently support alternate ping endpoints")
1032     Иначе
1034       Вызывает UE_LOGF(LogNet, Warning, "ServerSetPingAddress: EPingType::ICMP should not specify a port number: %ls", ToCStr(PingAddress))
1039   Иначе
1039     Если (PingType == EPingType::UDPQoS)
1041       Если (PingAddress.Len() > 0)
1043         Объявляет — TArray<FString> IPPort;
1044         Объявляет — bool bUseAlternateAddress = (TargetEndpoint == ENetPingTargetEndpoint::AlternateEndpoint);
1046         Объявляет — FString & OverridePingAddress = bUseAlternateAddress ? AlternatePingUDPQoSAddress : OverridePingUDPQoSAddress;
1047         Объявляет — int32 & OverridePingPort = bUseAlternateAddress ? AlternatePingUDPQoSPort : OverridePingUDPQosPort;
1049         Если (PingAddress.ParseIntoArray(IPPort, TEXT(":")) <= 2)
1051           Если (IPPort[0].Len() > 0)
1053             Записывает в OverridePingAddress значение IPPort[0]
1056           Если (IPPort.Num() == 2 && IPPort[1].IsNumeric())
1058             Записывает в OverridePingPort значение FCString::Atoi(ToCStr(IPPort[1]))
1061           Вызывает UE_LOGF(LogNet, Log, "ServerSetPingAddress: EPingType::UDPQoS PingAddress: %ls, PingPort: %i", ToCStr(OverridePingAddress), OverridePingPort)
1064           Вызывает ResetPingValues(EPingType::UDPQoS)
1066         Иначе
1068           Вызывает UE_LOGF(LogNet, Warning, "ServerSetPingAddress: EPingType::UDPQoS PingAddress split into too many components: %ls", ToCStr(PingAddress))
```

<a id="sym-1339843"></a>

## UE::Net::FNetPing::UseAlternatePingAddress

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1076 · function

```
void UE::Net::FNetPing::UseAlternatePingAddress(EPingType PingType)
```

AST · строки 1076–1093

```
1078 Если (PingType == EPingType::UDPQoS && !AlternatePingUDPQoSAddress.IsEmpty() && EnumHasAnyFlags(PingTypes, PingType))
1081   Записывает в OverridePingUDPQoSAddress значение AlternatePingUDPQoSAddress
1083   Если (AlternatePingUDPQoSPort != INDEX_NONE)
1085     Записывает в OverridePingUDPQosPort значение AlternatePingUDPQoSPort
1088   Вызывает UE_LOGF(LogNet, Log, "UseAlternatePingAddress: EPingType::UDPQoS PingAddress: %ls, PingPort: %i", ToCStr(OverridePingUDPQoSAddress), OverridePingUDPQosPort)
1091   Вызывает ResetPingValues(EPingType::UDPQoS)
```

<a id="sym-1339844"></a>

## UE::Net::FNetPing::HasAlternatePingAddress

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1095 · function

```
bool UE::Net::FNetPing::HasAlternatePingAddress(EPingType PingType) const
```

AST · строки 1095–1103

```
1097 Если (PingType == EPingType::UDPQoS)
1099   Возвращает !AlternatePingUDPQoSAddress.IsEmpty()
1102 Возвращает false
```

<a id="sym-1339845"></a>

## UE::Net::Private::FNetPingQoSBase::FNetPingQoSBase

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1111 · function

```
UE::Net::Private::FNetPingQoSBase::FNetPingQoSBase(EPingType InPingType,FNetPing * InOwner)
```

AST · строки 1111–1115

```
1112 Инициализирует — : PingType(InPingType) , Owner(InOwner)
1114 Пустое тело функции.
```

<a id="sym-1339846"></a>

## UE::Net::Private::FNetPingQoSBase::Release

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1117 · function

```
void UE::Net::Private::FNetPingQoSBase::Release()
```

Выполняет присваивание Owner из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1117–1120

```
1119 Записывает в Owner значение nullptr
```

<a id="sym-1339847"></a>

## UE::Net::Private::FNetPingQoSBase::Reset

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1122 · function

```
void UE::Net::Private::FNetPingQoSBase::Reset()
```

AST · строки 1122–1130

```
1124 Если (bPingInProgress)
1126   Записывает в bDiscardNextPing значение true
1129 Записывает в PingTimestamp значение 0.0
```

<a id="sym-1339848"></a>

## UE::Net::Private::FNetPingQoSBase::PingResult

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1132 · function

```
void UE::Net::Private::FNetPingQoSBase::PingResult(FIcmpEchoResult Result)
```

AST · строки 1132–1153

```
1134 Записывает в bPingInProgress значение false
1136 Если (!bDiscardNextPing && Owner != nullptr)
1138   Если (Result.Status == EIcmpResponseStatus::Success)
1140     Объявляет — const double CurPing = static_cast<double>(Result.Time);
1141     Объявляет — const double ApproxTimeSeconds = PingTimestamp + CurPing;
1143     Вызывает Owner->UpdatePing(PingType, ApproxTimeSeconds, CurPing)
1145   Иначе
1148     Вызывает Owner->UpdatePingTimeout(PingType)
1152 Записывает в bDiscardNextPing значение false
```

<a id="sym-1339849"></a>

## UE::Net::Private::FNetPingICMP::FNetPingICMP

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1159 · function

```
UE::Net::Private::FNetPingICMP::FNetPingICMP(FNetPing * InOwner)
```

AST · строки 1159–1162

```
1160 Инициализирует — : FNetPingQoSBase(EPingType::ICMP, InOwner)
1161 Пустое тело функции.
```

<a id="sym-1339850"></a>

## UE::Net::Private::FNetPingICMP::GetNetPingICMP

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1164 · function

```
TSharedPtr<FNetPingICMP> UE::Net::Private::FNetPingICMP::GetNetPingICMP(UNetConnection * InNetConn)
```

AST · строки 1164–1193

```
1166 Объявляет — static TSharedPtr<FNetPingICMP> NetPingSingleton;
1168 Если (FNetPing* InOwner = InNetConn != nullptr ? InNetConn->GetNetPing() : nullptr)
1170   Объявляет — FName NetDriverName = (InNetConn->Driver != nullptr ? InNetConn->Driver->NetDriverName : NAME_None);
1173   Объявляет — const int32 IsUniqueRefCount = 1 + (int32)(NetPingSingleton.IsValid() && NetPingSingleton->bPingInProgress);
1176   Если ((NetDriverName == NAME_GameNetDriver || NetDriverName == NAME_PendingNetDriver) && (!NetPingSingleton.IsValid() || NetPingSingleton.GetSharedReferenceCount() == IsUniqueRefCount))
1179     Если (!NetPingSingleton.IsValid())
1181       Записывает в NetPingSingleton значение MakeShared<FNetPingICMP>(InOwner)
1183     Иначе
1185       Вызывает NetPingSingleton->Reset()
1188     Возвращает NetPingSingleton
1192 Возвращает TSharedPtr<FNetPingICMP>()
```

<a id="sym-1339851"></a>

## UE::Net::Private::FNetPingICMP::Ping

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1195 · function

```
void UE::Net::Private::FNetPingICMP::Ping(double CurTimeSeconds,FString PingAddress)
```

AST · строки 1195–1212

```
1197 Если (!bPingInProgress)
1199   Записывает в bPingInProgress значение true
1200   Записывает в PingTimestamp значение CurTimeSeconds
1201   Объявляет — TSharedPtr<FNetPingICMP> Self = AsShared();
1203   Вызывает FIcmp::IcmpEcho(PingAddress, static_cast<float>(GNetPingICMPInterval), [Self = MoveTemp(Self)](FIcmpEchoResult Result) { if (Self.IsValid()) { Self->PingResult(Result); } })
```

<a id="sym-1339852"></a>

## UE::Net::Private::FNetPingICMP::Ping::__anonbe724f030302

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1205 · function

```
UE::Net::Private::FNetPingICMP::Ping::__anonbe724f030302(FIcmpEchoResult Result)
```

Лямбда AST · строки 1205–1210

```
1204 Захват лямбды — [Self = MoveTemp(Self)]
1206 Если (Self.IsValid())
1208   Вызывает Self->PingResult(Result)
```

<a id="sym-1339853"></a>

## UE::Net::Private::FNetPingUDPQoS::FNetPingUDPQoS

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1218 · function

```
UE::Net::Private::FNetPingUDPQoS::FNetPingUDPQoS(FNetPing * InOwner)
```

AST · строки 1218–1221

```
1219 Инициализирует — : FNetPingQoSBase(EPingType::UDPQoS, InOwner)
1220 Пустое тело функции.
```

<a id="sym-1339854"></a>

## UE::Net::Private::FNetPingUDPQoS::CreateNetPingUDPQoS

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1223 · function

```
TSharedPtr<FNetPingUDPQoS> UE::Net::Private::FNetPingUDPQoS::CreateNetPingUDPQoS(FNetPing * InOwner)
```

AST · строки 1223–1226

```
1225 Возвращает MakeShared<FNetPingUDPQoS>(InOwner)
```

<a id="sym-1339855"></a>

## UE::Net::Private::FNetPingUDPQoS::Ping

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1228 · function

```
void UE::Net::Private::FNetPingUDPQoS::Ping(double CurTimeSeconds,FString PingAddress)
```

AST · строки 1228–1245

```
1230 Если (!bPingInProgress)
1232   Записывает в bPingInProgress значение true
1233   Записывает в PingTimestamp значение CurTimeSeconds
1234   Объявляет — TSharedPtr<FNetPingUDPQoS> Self = AsShared();
1236   Вызывает FUDPPing::UDPEcho(PingAddress, static_cast<float>(GNetPingUDPInterval), [Self = MoveTemp(Self)](FIcmpEchoResult Result) { if (Self.IsValid()) { Self->PingResult(Result); } })
```

<a id="sym-1339856"></a>

## UE::Net::Private::FNetPingUDPQoS::Ping::__anonbe724f030402

Source/Runtime/Engine/Private/Net/NetPing.cpp, строка 1238 · function

```
UE::Net::Private::FNetPingUDPQoS::Ping::__anonbe724f030402(FIcmpEchoResult Result)
```

Лямбда AST · строки 1238–1243

```
1237 Захват лямбды — [Self = MoveTemp(Self)]
1239 Если (Self.IsValid())
1241   Вызывает Self->PingResult(Result)
```

<a id="sym-1339857"></a>

## UNetPushModelHelpers::MarkPropertyDirty

Source/Runtime/Engine/Private/Net/NetPushModelHelpers.cpp, строка 12 · function

```
void UNetPushModelHelpers::MarkPropertyDirty(UObject * Object,FName PropertyName)
```

AST · строки 12–39

```
14 Ветка препроцессора — #if WITH_PUSH_MODEL
15   Если (Object && IS_PUSH_MODEL_ENABLED())
17     Объявляет — UClass* Class = Object->GetClass();
18     Если (Class->HasAnyClassFlags(CLASS_ReplicationDataIsSetUp))
23       Объявляет — FProperty* Property = FindFProperty<FProperty>(Class, PropertyName);
24       Если (Property == nullptr)
26         Вызывает UE_LOGF(LogNet, Warning, "UNetPushModelHelpers::MarkPropertyDirty: Unable to find Property %ls in Class %ls", *PropertyName.ToString(), *Class->GetPathName())
28       Иначе
28         Если ((Property->PropertyFlags & CPF_Net) == 0)
30           Вызывает UE_LOGF(LogNet, Warning, "UNetPushModelHelpers::MarkPropertyDirty: Property %ls in class %ls is not Replicated.", *PropertyName.ToString(), *Class->GetPathName())
32         Иначе
34           Вызывает MARK_PROPERTY_DIRTY_UNSAFE(Object, Property->RepIndex)
```

<a id="sym-1339858"></a>

## UNetPushModelHelpers::MarkPropertyDirtyFromRepIndex

Source/Runtime/Engine/Private/Net/NetPushModelHelpers.cpp, строка 57 · function

```
void UNetPushModelHelpers::MarkPropertyDirtyFromRepIndex(UObject * Object,int32 RepIndex,FName PropertyName)
```

AST · строки 57–82

```
59 Ветка препроцессора — #if WITH_PUSH_MODEL
60   Если (Object && IS_PUSH_MODEL_ENABLED())
62     Объявляет — UClass* Class = Object->GetClass();
63     Если (Class->HasAnyClassFlags(CLASS_ReplicationDataIsSetUp))
65       Если (RepIndex < INDEX_NONE || RepIndex >= Class->ClassReps.Num())
67         Вызывает UE_LOGF(LogNet, Warning, "UNetPushModelHelpers::MarkPropertyDirtyFromRepIndex: Invalid Rep Index. Class %ls RepIndex %d", *Class->GetPathName(), RepIndex)
69       Иначе
71         Ветка препроцессора — #if WITH_PUSH_VALIDATION_SUPPORT
72           Вызывает checkf(!UEPushModelPrivate::bCheckPushBPRepIndexAgainstName || Class->ClassReps[RepIndex].Property->GetFName() == PropertyName, TEXT("Property and RepIndex don't match! Object=%s, RepIndex=%d, InPropertyName=%s, FoundPropertyName=%s"), *Object->GetPathName(), RepIndex, *PropertyName.ToString(), *(Class->ClassReps[RepIndex].Property->GetName()))
77         Вызывает MARK_PROPERTY_DIRTY_UNSAFE(Object, RepIndex)
```

<a id="sym-1339859"></a>

## UE::Net::FSubObjectRegistryGetter::FSubObjectRegistryGetter

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 18 · prototype

```
UE::Net::FSubObjectRegistryGetter::FSubObjectRegistryGetter()
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1339860"></a>

## UE::Net::FSubObjectRegistryGetter::~FSubObjectRegistryGetter

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 19 · prototype

```
UE::Net::FSubObjectRegistryGetter::~FSubObjectRegistryGetter()
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1339861"></a>

## UE::Net::FSubObjectRegistryGetter::GetSubObjects

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 23 · function

```
const FSubObjectRegistry & UE::Net::FSubObjectRegistryGetter::GetSubObjects(const AActor * InActor)
```

Границы Ctags · строки 23–26

```
25 Возвращает InActor->ReplicatedSubObjects
```

<a id="sym-1339862"></a>

## UE::Net::FSubObjectRegistryGetter::GetSubObjectsOfActorComponent

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 28 · function

```
const FSubObjectRegistry * UE::Net::FSubObjectRegistryGetter::GetSubObjectsOfActorComponent(const AActor * InActor,UActorComponent * InActorComp)
```

AST · строки 28–32

```
30 Объявляет — const UE::Net::FReplicatedComponentInfo* ComponentInfo = InActor->ReplicatedComponentsInfo.FindByKey(InActorComp);
31 Возвращает ComponentInfo ? &(ComponentInfo->SubObjects) : nullptr
```

<a id="sym-1339863"></a>

## UE::Net::FSubObjectRegistryGetter::GetReplicatedComponents

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 34 · function

```
const TArray<UE::Net::FReplicatedComponentInfo> & UE::Net::FSubObjectRegistryGetter::GetReplicatedComponents(AActor * InActor)
```

Границы Ctags · строки 34–37

```
36 Возвращает InActor->ReplicatedComponentsInfo
```

<a id="sym-1339864"></a>

## UE::Net::FSubObjectRegistryGetter::GetReplicatedComponentInfoForComponent

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 39 · function

```
const UE::Net::FReplicatedComponentInfo * UE::Net::FSubObjectRegistryGetter::GetReplicatedComponentInfoForComponent(AActor * InActor,UActorComponent * InActorComp)
```

Возвращает результат InActor->ReplicatedComponentsInfo.FindByKey с аргументами InActorComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает InActor->ReplicatedComponentsInfo.FindByKey(InActorComp)
```

<a id="sym-1339865"></a>

## UE::Net::FSubObjectRegistryGetter::IsSubObjectInRegistry

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 44 · function

```
bool UE::Net::FSubObjectRegistryGetter::IsSubObjectInRegistry(AActor * InActor,UActorComponent * InActorComp,UObject * InSubObject)
```

AST · строки 44–48

```
46 Объявляет — UE::Net::FReplicatedComponentInfo* ComponentInfo = InActor->ReplicatedComponentsInfo.FindByKey(InActorComp);
47 Возвращает ComponentInfo ? ComponentInfo->SubObjects.IsSubObjectInRegistry(InSubObject) : false
```

<a id="sym-1339866"></a>

## UE::Net::FSubObjectRegistryGetter::IsSubObjectInAnyRegistry

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 51 · function

```
bool UE::Net::FSubObjectRegistryGetter::IsSubObjectInAnyRegistry(AActor * InActor,UObject * InSubObject)
```

AST · строки 51–67

```
53 Если (InActor->ReplicatedSubObjects.IsSubObjectInRegistry(InSubObject))
55   Возвращает true
58 Перебор — for (const UE::Net::FReplicatedComponentInfo& ComponentInfo : InActor->ReplicatedComponentsInfo)
60   Если (ComponentInfo.Component == InSubObject || ComponentInfo.SubObjects.IsSubObjectInRegistry(InSubObject))
62     Возвращает true
66 Возвращает false
```

<a id="sym-1339867"></a>

## UE::Net::FSubObjectRegistryGetter::InitReplicatedComponentsList

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 69 · function

```
void UE::Net::FSubObjectRegistryGetter::InitReplicatedComponentsList(AActor * InActor)
```

Передаёт управление InActor->BuildReplicatedComponentsInfo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает InActor->BuildReplicatedComponentsInfo()
```

<a id="sym-1339868"></a>

## UE::Net::FSubObjectRegistryGetter::CountReplicatedSubObjectsOfActor

Source/Runtime/Engine/Private/Net/NetSubObjectRegistryGetter.h, строка 74 · function

```
uint32 UE::Net::FSubObjectRegistryGetter::CountReplicatedSubObjectsOfActor(AActor * InActor)
```

AST · строки 74–88

```
77 Объявляет — uint32 NumReplicatedObjects = (uint32)InActor->ReplicatedSubObjects.Num();
79 Обновляет NumReplicatedObjects операцией += с (uint32)InActor->ReplicatedComponentsInfo.Num()
82 Перебор — for (const UE::Net::FReplicatedComponentInfo& ReplicatedComponentInfo : InActor->ReplicatedComponentsInfo)
84   Обновляет NumReplicatedObjects операцией += с (uint32)ReplicatedComponentInfo.SubObjects.Num()
87 Возвращает NumReplicatedObjects
```

<a id="sym-1339869"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::FNetworkMemoryTrackingScope

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 24 · function

```
UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::FNetworkMemoryTrackingScope(const FString & ScopeName)
```

AST · строки 24–27

```
25 Инициализирует — : ScopeName(ScopeName)
26 Пустое тело функции.
```

<a id="sym-1339870"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GenerateRows

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 29 · function

```
void UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GenerateRows(const FString & Prefix,TArray<FString> & OutRows)
```

AST · строки 29–70

```
31 Объявляет — const FString NewPrefix = (Prefix.IsEmpty()) ? ScopeName : (Prefix + TEXT("::") + ScopeName);
33 Вызывает SubScopes.KeySort(TLess<FString>())
34 Цикл — for (auto It = SubScopes.CreateIterator(); It; ++It)
36   Вызывает It.Value()->GenerateRows(NewPrefix, OutRows)
39 Операция — struct FField { const FString* Name; uint64 Bytes; }
45 Объявляет — auto FieldLessThan = [](const FField& LHS, const FField& RHS) { return *(LHS.Name) < *(RHS.Name); };
50 Объявляет — TArray<FField> FieldValues;
51 Вызывает FieldValues.Reserve(Fields.Num() + 2)
52 Вызывает FieldValues.Add({ &NewPrefix, TotalBytes })
54 Объявляет — static const FString CountName = "Count";
55 Вызывает FieldValues.Add({ &CountName, Count })
57 Цикл — for (auto ConstIt = Fields.CreateConstIterator(); ConstIt; ++ConstIt)
59   Вызывает FieldValues.Add({ &ConstIt.Key(), ConstIt.Value() })
63 Вызывает Algo::Sort(MakeArrayView(FieldValues.GetData() + 2, FieldValues.Num() - 2), FieldLessThan)
65 Объявляет — FString ReportRow = FString::Printf(TEXT("%s\r\n%s"), *FString::JoinBy(FieldValues, TEXT(","), [](const FField& Field) { return *Field.Name; }), *FString::JoinBy(FieldValues, TEXT(","), [](const FField& Field) { return FString::Printf(TEXT("%llu"), Field.Bytes); }));
69 Вызывает OutRows.Emplace(ReportRow)
```

<a id="sym-1339871"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GenerateRows::__anon041ccad40102

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 46 · function

```
UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GenerateRows::__anon041ccad40102(const FField& LHS, const FField& RHS)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает *(LHS.Name) < *(RHS.Name)
```

<a id="sym-1339872"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GenerateRows::__anon041ccad40202

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 66 · function

```
UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GenerateRows::__anon041ccad40202(const FField& Field)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — []
66 Возвращает *Field.Name
```

<a id="sym-1339873"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GenerateRows::__anon041ccad40302

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 67 · function

```
UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GenerateRows::__anon041ccad40302(const FField& Field)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает FString::Printf(TEXT("%llu"), Field.Bytes)
```

<a id="sym-1339874"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::FindOrAddScope

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 72 · function

```
FNetworkMemoryTrackingScope * UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::FindOrAddScope(const FString & NewScopeName)
```

AST · строки 72–81

```
74 Объявляет — TUniquePtr<FNetworkMemoryTrackingScope>& FoundScope = SubScopes.FindOrAdd(NewScopeName);
75 Если (!FoundScope.IsValid())
77   Записывает в FoundScope значение MakeUnique<FNetworkMemoryTrackingScope>(NewScopeName)
80 Возвращает FoundScope.Get()
```

<a id="sym-1339875"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::AddBytesToField

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 83 · function

```
void UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::AddBytesToField(const FString & FieldName,const uint64 Bytes)
```

AST · строки 83–87

```
85 Обновляет Fields.FindOrAdd(FieldName) операцией += с Bytes
86 Обновляет TotalBytes операцией += с Bytes
```

<a id="sym-1339876"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GetTotalBytes

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 89 · function

```
uint64 UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::GetTotalBytes() const
```

AST · строки 89–92

```
91 Возвращает TotalBytes
```

<a id="sym-1339877"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::IncrementCount

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 94 · function

```
void UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScope::IncrementCount()
```

AST · строки 94–97

```
96 Операция — ++Count
```

<a id="sym-1339878"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::Get

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 111 · function

```
TUniquePtr<FNetworkMemoryTrackingScopeStack> & UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::Get()
```

Границы Ctags · строки 111–121

```
113 Объявляет — static TUniquePtr<FNetworkMemoryTrackingScopeStack> Stack;
115 Если (!Stack.IsValid())
117   Вызывает Stack.Reset(new FNetworkMemoryTrackingScopeStack())
120 Возвращает Stack
```

<a id="sym-1339879"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::PushScope

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 123 · function

```
void UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::PushScope(const FString & ScopeName)
```

AST · строки 123–141

```
125 Если (CurrentScope)
127   Записывает в CurrentScope значение CurrentScope->FindOrAddScope(ScopeName)
129 Иначе
129   Если (TUniquePtr<FNetworkMemoryTrackingScope>* ExistingScope = TopLevelScopes.Find(ScopeName))
131     Записывает в CurrentScope значение ExistingScope->Get()
133   Иначе
135     Записывает в CurrentScope значение TopLevelScopes.Add(ScopeName, MakeUnique<FNetworkMemoryTrackingScope>(ScopeName)).Get()
138 Вызывает CurrentScope->IncrementCount()
140 Вызывает ScopeStack.Push(CurrentScope)
```

<a id="sym-1339880"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::PopScope

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 143 · function

```
void UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::PopScope()
```

AST · строки 143–147

```
145 Вызывает ScopeStack.Pop()
146 Записывает в CurrentScope значение (ScopeStack.Num() > 0) ? ScopeStack.Top() : nullptr
```

<a id="sym-1339881"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::TrackWork

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 149 · function

```
void UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::TrackWork(const FString & WorkName,const uint64 WorkBytes)
```

AST · строки 149–169

```
151 Объявляет — static const FString UnknownScopeName("UNKNOWN");
153 Объявляет — auto GetCorrectScope = [this]() -> FNetworkMemoryTrackingScope & { if (CurrentScope) { return *CurrentScope; } if (TUniquePtr<FNetworkMemoryTrackingScope> * UnknownScope = TopLevelScopes.Find(UnknownScopeName)) { return **UnknownScope; } return *TopLevelScopes.Emplace(UnknownScopeName, MakeUnique<FNetworkMemoryTrackingScope>(UnknownScopeName)); };
168 Вызывает GetCorrectScope().AddBytesToField(WorkName, WorkBytes)
```

<a id="sym-1339882"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::TrackWork::__anon041ccad40402

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 154 · function

```
FNetworkMemoryTrackingScope & UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::TrackWork::__anon041ccad40402()
```

Лямбда AST · строки 154–166

```
153 Захват лямбды — [this]
155 Если (CurrentScope)
157   Возвращает *CurrentScope
160 Если (TUniquePtr<FNetworkMemoryTrackingScope> * UnknownScope = TopLevelScopes.Find(UnknownScopeName))
162   Возвращает **UnknownScope
165 Возвращает *TopLevelScopes.Emplace(UnknownScopeName, MakeUnique<FNetworkMemoryTrackingScope>(UnknownScopeName))
```

<a id="sym-1339883"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::FNetworkMemoryTrackingScopeStack

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 173 · function

```
UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::FNetworkMemoryTrackingScopeStack()
```

AST · строки 173–176

```
173 Инициализирует — : TickHandle(FTSTicker::GetCoreTicker().AddTicker(TEXT("NetworkGranularMemoryLogging::FNetworkMemoryTrackingScopeStack"), 0, &FNetworkMemoryTrackingScopeStack::OnTick))
175 Пустое тело функции.
```

<a id="sym-1339884"></a>

## UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::OnTick

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 178 · function

```
bool UE::Net::Private::GranularMemoryTracking::FNetworkMemoryTrackingScopeStack::OnTick(float DeltaTime)
```

AST · строки 178–204

```
180 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FNetworkMemoryTrackingScopeStack_OnTick)
182 Объявляет — TUniquePtr<FNetworkMemoryTrackingScopeStack>& ScopeStack = Get();
183 Вызывает ScopeStack->TopLevelScopes.KeySort(TLess<FString>())
185 Объявляет — const FString EmptyPrefix;
186 Объявляет — TArray<FString> Rows;
187 Объявляет — TArray<FString> TopLevelKBRows;
190 Цикл — for (auto It = ScopeStack->TopLevelScopes.CreateIterator(); It; ++It)
192   Вызывает It.Value()->GenerateRows(EmptyPrefix, Rows)
193   Вызывает TopLevelKBRows.Add(FString::Printf(TEXT("%s KB\r\n%llu"), *It.Key(), FMath::DivideAndRoundUp(It.Value()->GetTotalBytes(), (uint64)1024)))
196 Вызывает Rows.Append(TopLevelKBRows)
199 Вызывает UE_LOGF(LogNet, Warning, "\r\n%ls", *FString::Join(Rows, TEXT("\r\n\r\n")))
201 Вызывает FTSTicker::RemoveTicker(ScopeStack->TickHandle)
202 Вызывает ScopeStack.Reset()
203 Возвращает true
```

<a id="sym-1339885"></a>

## UE::Net::Private::GranularMemoryTracking::ShouldTrackMemory

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 212 · function

```
const bool UE::Net::Private::GranularMemoryTracking::ShouldTrackMemory(const FArchive & Ar)
```

AST · строки 212–215

```
214 Возвращает CVarUseGranularNetworkTracking.GetValueOnAnyThread() && Ar.IsCountingMemory() && FString("FArchiveCountMem").Equals(Ar.GetArchiveName())
```

<a id="sym-1339886"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::FScopeMarker

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 217 · function

```
UE::Net::Private::GranularMemoryTracking::FScopeMarker::FScopeMarker(FArchive & InAr,FString && InScopeName)
```

AST · строки 217–226

```
217 Инициализирует — : Ar(InAr), ScopeName(InScopeName), ScopeStack(ShouldTrackMemory(Ar) ? FNetworkMemoryTrackingScopeStack::Get().Get() : nullptr)
222 Если (ScopeStack)
224   Вызывает ScopeStack->PushScope(ScopeName)
```

<a id="sym-1339887"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::~FScopeMarker

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 228 · function

```
UE::Net::Private::GranularMemoryTracking::FScopeMarker::~FScopeMarker()
```

AST · строки 228–234

```
230 Если (ScopeStack)
232   Вызывает ScopeStack->PopScope()
```

<a id="sym-1339888"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::BeginWork

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 236 · function

```
void UE::Net::Private::GranularMemoryTracking::FScopeMarker::BeginWork()
```

AST · строки 236–242

```
238 Если (ScopeStack)
240   Записывает в PreWorkPos значение ((FArchiveCountMem&)Ar).GetMax()
```

<a id="sym-1339889"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::EndWork

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 244 · function

```
void UE::Net::Private::GranularMemoryTracking::FScopeMarker::EndWork(const FString & WorkName)
```

AST · строки 244–250

```
246 Если (ScopeStack)
248   Вызывает LogCustomWork(WorkName, ((FArchiveCountMem&)Ar).GetMax() - PreWorkPos)
```

<a id="sym-1339890"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::LogCustomWork

Source/Runtime/Engine/Private/Net/NetworkGranularMemoryLogging.cpp, строка 252 · function

```
void UE::Net::Private::GranularMemoryTracking::FScopeMarker::LogCustomWork(const FString & WorkName,const uint64 Bytes) const
```

AST · строки 252–259

```
254 Если (ScopeStack)
257   Вызывает ScopeStack->TrackWork(WorkName, Bytes)
```

<a id="sym-1339891"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNetworkMetrics,Error,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1339892"></a>

## UNetworkMetricsDatabase::CreateFloat

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 19 · function

```
void UNetworkMetricsDatabase::CreateFloat(const FName MetricName,float DefaultValue)
```

AST с фрагментами · строки 19–30

```
21 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
21 Операция — ;
22 Если (ensureMsgf(!MetricTypes.Contains(MetricName), TEXT("Metric %s already exists in the database."), *MetricName.ToString()))
24   Объявляет — UE::Net::FNetworkMetric<float> Metric;
25   Записывает в Metric.Name значение MetricName
26   Записывает в Metric.Value значение DefaultValue
27   Вызывает MetricFloats.Add(MetricName, Metric)
28   Вызывает MetricTypes.Add(MetricName, EMetricType::Float)
```

<a id="sym-1339893"></a>

## UNetworkMetricsDatabase::CreateInt

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 32 · function

```
void UNetworkMetricsDatabase::CreateInt(const FName MetricName,int64 DefaultValue)
```

AST с фрагментами · строки 32–43

```
34 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
34 Операция — ;
35 Если (ensureMsgf(!MetricTypes.Contains(MetricName), TEXT("Metric %s already exists in the database."), *MetricName.ToString()))
37   Объявляет — UE::Net::FNetworkMetric<int64> Metric;
38   Записывает в Metric.Name значение MetricName
39   Записывает в Metric.Value значение DefaultValue
40   Вызывает MetricInts.Add(MetricName, Metric)
41   Вызывает MetricTypes.Add(MetricName, EMetricType::Integer)
```

<a id="sym-1339894"></a>

## UNetworkMetricsDatabase::SetFloat

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 45 · function

```
bool UNetworkMetricsDatabase::SetFloat(const FName MetricName,float Value)
```

AST с фрагментами · строки 45–59

```
47 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
47 Операция — ;
48 Объявляет — UE::Net::FNetworkMetric<float>* Metric = MetricFloats.Find(MetricName);
49 Если (Metric)
51   Записывает в Metric->Value значение Value
52   Возвращает true
54 Иначе
56   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::SetFloat Cannot find float metric %ls.", *MetricName.ToString())
57   Возвращает false
```

<a id="sym-1339895"></a>

## UNetworkMetricsDatabase::SetMinFloat

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 61 · function

```
bool UNetworkMetricsDatabase::SetMinFloat(const FName MetricName,float Value)
```

AST с фрагментами · строки 61–75

```
63 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
63 Операция — ;
64 Объявляет — UE::Net::FNetworkMetric<float>* Metric = MetricFloats.Find(MetricName);
65 Если (Metric)
67   Записывает в Metric->Value значение FMath::Min<float>(Value, Metric->Value)
68   Возвращает true
70 Иначе
72   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::SetMinFloat Cannot find float metric %ls.", *MetricName.ToString())
73   Возвращает false
```

<a id="sym-1339896"></a>

## UNetworkMetricsDatabase::SetMaxFloat

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 77 · function

```
bool UNetworkMetricsDatabase::SetMaxFloat(const FName MetricName,float Value)
```

AST с фрагментами · строки 77–91

```
79 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
79 Операция — ;
80 Объявляет — UE::Net::FNetworkMetric<float>* Metric = MetricFloats.Find(MetricName);
81 Если (Metric)
83   Записывает в Metric->Value значение FMath::Max<float>(Value, Metric->Value)
84   Возвращает true
86 Иначе
88   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::SetMaxFloat Cannot find float metric %ls.", *MetricName.ToString())
89   Возвращает false
```

<a id="sym-1339897"></a>

## UNetworkMetricsDatabase::GetFloat

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 93 · function

```
float UNetworkMetricsDatabase::GetFloat(const FName MetricName)
```

AST с фрагментами · строки 93–106

```
95 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TReadScopeLock LockGuard(NetworkMetricLock))
95 Операция — ;
96 Объявляет — UE::Net::FNetworkMetric<float>* Metric = MetricFloats.Find(MetricName);
97 Если (Metric)
99   Возвращает Metric->Value
101 Иначе
103   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::GetFloat Cannot find float metric %ls.", *MetricName.ToString())
104   Возвращает 0.0f
```

<a id="sym-1339898"></a>

## UNetworkMetricsDatabase::SetInt

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 108 · function

```
bool UNetworkMetricsDatabase::SetInt(const FName MetricName,int64 Value)
```

AST с фрагментами · строки 108–122

```
110 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
110 Операция — ;
111 Объявляет — UE::Net::FNetworkMetric<int64>* Metric = MetricInts.Find(MetricName);
112 Если (Metric)
114   Записывает в Metric->Value значение Value
115   Возвращает true
117 Иначе
119   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::SetInt Cannot find integer metric %ls.", *MetricName.ToString())
120   Возвращает false
```

<a id="sym-1339899"></a>

## UNetworkMetricsDatabase::SetMinInt

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 124 · function

```
bool UNetworkMetricsDatabase::SetMinInt(const FName MetricName,int64 Value)
```

AST с фрагментами · строки 124–138

```
126 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
126 Операция — ;
127 Объявляет — UE::Net::FNetworkMetric<int64>* Metric = MetricInts.Find(MetricName);
128 Если (Metric)
130   Записывает в Metric->Value значение FMath::Min<int64>(Value, Metric->Value)
131   Возвращает true
133 Иначе
135   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::SetMinInt Cannot find integer metric %ls.", *MetricName.ToString())
136   Возвращает false
```

<a id="sym-1339900"></a>

## UNetworkMetricsDatabase::SetMaxInt

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 140 · function

```
bool UNetworkMetricsDatabase::SetMaxInt(const FName MetricName,int64 Value)
```

AST с фрагментами · строки 140–154

```
142 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
142 Операция — ;
143 Объявляет — UE::Net::FNetworkMetric<int64>* Metric = MetricInts.Find(MetricName);
144 Если (Metric)
146   Записывает в Metric->Value значение FMath::Max<int64>(Value, Metric->Value)
147   Возвращает true
149 Иначе
151   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::SetMaxInt Cannot find integer metric %ls.", *MetricName.ToString())
152   Возвращает false
```

<a id="sym-1339901"></a>

## UNetworkMetricsDatabase::IncrementInt

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 156 · function

```
bool UNetworkMetricsDatabase::IncrementInt(const FName MetricName,int64 Value)
```

AST с фрагментами · строки 156–170

```
158 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
158 Операция — ;
159 Объявляет — UE::Net::FNetworkMetric<int64>* Metric = MetricInts.Find(MetricName);
160 Если (Metric)
162   Обновляет Metric->Value операцией += с Value
163   Возвращает true
165 Иначе
167   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::IncrementInt Cannot find integer metric %ls.", *MetricName.ToString())
168   Возвращает false
```

<a id="sym-1339902"></a>

## UNetworkMetricsDatabase::GetInt

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 172 · function

```
int64 UNetworkMetricsDatabase::GetInt(const FName MetricName)
```

AST с фрагментами · строки 172–185

```
174 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TReadScopeLock LockGuard(NetworkMetricLock))
174 Операция — ;
175 Объявляет — UE::Net::FNetworkMetric<int64>* Metric = MetricInts.Find(MetricName);
176 Если (Metric)
178   Возвращает Metric->Value
180 Иначе
182   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::GetInt Cannot find integer metric %ls.", *MetricName.ToString())
183   Возвращает 0
```

<a id="sym-1339903"></a>

## UNetworkMetricsDatabase::Contains

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 187 · function

```
bool UNetworkMetricsDatabase::Contains(const FName MetricName) const
```

AST с фрагментами · строки 187–191

```
189 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TReadScopeLock LockGuard(NetworkMetricLock))
189 Операция — ;
190 Возвращает MetricTypes.Contains(MetricName)
```

<a id="sym-1339904"></a>

## UNetworkMetricsDatabase::AddMetricToSnapshot

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 193 · function

```
void UNetworkMetricsDatabase::AddMetricToSnapshot(UE::Net::FNetworkMetricSnapshot & Snapshot,const FName MetricName,const EMetricType MetricType)
```

AST с фрагментами · строки 193–212

```
195 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
195 Операция — ;
196 Если (MetricType == EMetricType::Integer)
198   Объявляет — const UE::Net::FNetworkMetric<int64>* Metric = MetricInts.Find(MetricName);
199   Если (ensureMsgf(Metric, TEXT("Unable to find metric %s when reporting to listeners."), *MetricName.ToString()))
201     Вызывает Snapshot.MetricInts.Add(*Metric)
204 Иначе
204   Если (MetricType == EMetricType::Float)
206     Объявляет — const UE::Net::FNetworkMetric<float>* Metric = MetricFloats.Find(MetricName);
207     Если (ensureMsgf(Metric, TEXT("Unable to find metric %s when reporting to listeners."), *MetricName.ToString()))
209       Вызывает Snapshot.MetricFloats.Add(*Metric)
```

<a id="sym-1339905"></a>

## UNetworkMetricsDatabase::ProcessListeners

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 214 · function

```
void UNetworkMetricsDatabase::ProcessListeners()
```

AST · строки 214–295

```
216 Объявляет — double CurrentTimeSeconds = FPlatformTime::Seconds();
218 Объявляет — UE::Net::FNetworkMetricSnapshot Snapshot;
219 Вызывает Snapshot.MetricFloats.Reserve(MetricFloats.Num())
220 Вызывает Snapshot.MetricInts.Reserve(MetricInts.Num())
222 Перебор — for (const TPair<TWeakObjectPtr<UNetworkMetricsBaseListener>, TSet<FNameAndType>>& Elem: ListenersToMetrics)
224   Объявляет — UNetworkMetricsBaseListener* Listener = Elem.Key.Get();
225   Объявляет — const TSet<FNameAndType>& ListenerMetrics = Elem.Value;
227   Если (ensure(Listener))
231     Перебор — for (TInstancedStruct<FNetworkMetricsMutator>& Mutator : Listener->GetMutators())
233       Если (ensure(Mutator.IsValid()))
235         Вызывает Snapshot.Reset()
237         Перебор — for (const FName MetricName : Mutator.Get().GetAllMetricNames())
239           Объявляет — EMetricType* MetricType = MetricTypes.Find(MetricName);
240           Если (MetricType)
242             Вызывает AddMetricToSnapshot(Snapshot, MetricName, *MetricType)
246         Вызывает Mutator.GetMutable().ProcessFrame(Snapshot)
250     Если (!HasReportIntervalPassed(CurrentTimeSeconds, Listener))
252       Переходит к следующей итерации — continue;
255     Вызывает Snapshot.Reset()
257     Перебор — for (const FNameAndType& NameAndType : ListenerMetrics)
259       Объявляет — const FName& MetricName = NameAndType.Key;
260       Объявляет — const EMetricType& MetricType = NameAndType.Value;
262       Вызывает AddMetricToSnapshot(Snapshot, MetricName, MetricType)
266     Перебор — for (TInstancedStruct<FNetworkMetricsMutator>& Mutator : Listener->GetMutators())
268       Если (ensure(Mutator.IsValid()))
270         Объявляет — FNetworkMetricsMutator::FValueVariant MutatorVariant = Mutator.Get().GetValue();
271         Если (MutatorVariant.IsType<int64>())
273           Объявляет — UE::Net::FNetworkMetric<int64> MutatorInt;
274           Записывает в MutatorInt.Name значение Mutator.Get().GetName()
275           Записывает в MutatorInt.Value значение MutatorVariant.Get<int64>()
276           Вызывает Snapshot.MetricInts.Add(MutatorInt)
278         Иначе
278           Если (MutatorVariant.IsType<float>())
280             Объявляет — UE::Net::FNetworkMetric<float> MutatorFloat;
281             Записывает в MutatorFloat.Name значение Mutator.Get().GetName()
282             Записывает в MutatorFloat.Value значение MutatorVariant.Get<float>()
283             Вызывает Snapshot.MetricFloats.Add(MutatorFloat)
285           Иначе
287             Вызывает ensureMsgf(false, TEXT("Mutator %s returned value of unknown type."), *Mutator.Get().GetName().ToString())
292     Вызывает Listener->Report(Snapshot)
```

<a id="sym-1339906"></a>

## UNetworkMetricsDatabase::Reset

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 297 · function

```
void UNetworkMetricsDatabase::Reset()
```

AST с фрагментами · строки 297–307

```
300 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
300 Операция — ;
301 Вызывает MetricInts.Reset()
302 Вызывает MetricFloats.Reset()
303 Вызывает MetricTypes.Reset()
306 Вызывает ResetListeners()
```

<a id="sym-1339907"></a>

## UNetworkMetricsDatabase::ResetListeners

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 309 · function

```
void UNetworkMetricsDatabase::ResetListeners()
```

AST с фрагментами · строки 309–314

```
311 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
311 Операция — ;
312 Вызывает LastReportListener.Reset()
313 Вызывает ListenersToMetrics.Reset()
```

<a id="sym-1339908"></a>

## UNetworkMetricsDatabase::Register

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 316 · function

```
void UNetworkMetricsDatabase::Register(const FName MetricName,TWeakObjectPtr<UNetworkMetricsBaseListener> Reporter)
```

AST с фрагментами · строки 316–347

```
318 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
318 Операция — ;
319 Если (!ensure(Reporter.IsValid()))
321   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::Register: Cannot register metric %ls with invalid listener.", *MetricName.ToString())
322   Завершает вызов без значения
325 Объявляет — const EMetricType* MetricType = MetricTypes.Find(MetricName);
327 Если (ensureMsgf(MetricType, TEXT("Cannot find metric %s to register listener."), *MetricName.ToString()))
330   Перебор — for (TInstancedStruct<FNetworkMetricsMutator>& Mutator : Reporter->GetMutators())
332     Если (ensure(Mutator.IsValid()))
334       Если (Mutator.Get().GetName() == MetricName)
336         Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::Register: Cannot register metric %ls whose name collides with a registered mutator for listener %ls.", *MetricName.ToString(), *Reporter->GetClass()->GetName())
337         Вызывает ensureMsgf(false, TEXT("UNetworkMetricsDatabase::Register: Cannot register metric %s whose name collides with a registered mutator for listener %s."), *MetricName.ToString(), *Reporter->GetClass()->GetName())
338         Завершает вызов без значения
343   Объявляет — TSet<FNameAndType>& ListenerMetrics = ListenersToMetrics.FindOrAdd(Reporter);
344   Вызывает ListenerMetrics.Add(FNameAndType(MetricName, *MetricType))
345   Вызывает LastReportListener.Add(Reporter, 0.0)
```

<a id="sym-1339909"></a>

## UNetworkMetricsDatabase::RegisterMutator

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 349 · function

```
void UNetworkMetricsDatabase::RegisterMutator(TWeakObjectPtr<UNetworkMetricsBaseListener> Listener,const TInstancedStruct<FNetworkMetricsMutator> & Mutator)
```

AST с фрагментами · строки 349–403

```
351 Если (!ensure(Listener.IsValid()))
353   Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::RegisterMutator: Cannot register mutator %ls with invalid listener.", *Mutator.Get().GetName().ToString())
354   Завершает вызов без значения
357 Перебор — for (const FName MutatorMetricName : Mutator.Get().GetAllMetricNames())
359   Если (!Contains(MutatorMetricName))
361     Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::RegisterMutator: Cannot register mutator %ls with an unknown metric '%ls'.", *Mutator.Get().GetName().ToString(), *MutatorMetricName.ToString())
362     Завершает вызов без значения
367 Перебор — for (TInstancedStruct<FNetworkMetricsMutator>& ExistingMutator : Listener->GetMutators())
369   Если (ensure(ExistingMutator.IsValid()))
371     Если (ExistingMutator.Get().GetName() == Mutator.Get().GetName())
373       Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::RegisterMutator: Cannot register mutator %ls whose name collides with an existing mutator for listener %ls.", *Mutator.Get().GetName().ToString(), *Listener->GetClass()->GetName())
374       Вызывает ensureMsgf(false, TEXT("UNetworkMetricsDatabase::RegisterMutator: Cannot register mutator %s whose name collides with an existing mutator for listener %s."), *Mutator.Get().GetName().ToString(), *Listener->GetClass()->GetName())
375       Завершает вызов без значения
380 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TWriteScopeLock LockGuard(NetworkMetricLock))
380 Операция — ;
382 Объявляет — TSet<FNameAndType>* ListenerMetrics = ListenersToMetrics.Find(Listener);
383 Если (ListenerMetrics)
385   Перебор — for (const FNameAndType& NameAndType : *ListenerMetrics)
387     Если (Mutator.Get().GetName() == NameAndType.Key)
389       Вызывает UE_LOGF(LogNetworkMetrics, Warning, "UNetworkMetricsDatabase::RegisterMutator: Cannot register mutator %ls whose name collides with a registered metric for listener %ls.", *Mutator.Get().GetName().ToString(), *Listener->GetClass()->GetName())
390       Вызывает ensureMsgf(false, TEXT("UNetworkMetricsDatabase::RegisterMutator: Cannot register mutator %s whose name collides with a registered metric for listener %s."), *Mutator.Get().GetName().ToString(), *Listener->GetClass()->GetName())
391       Завершает вызов без значения
395 Иначе
398   Записывает в ListenerMetrics значение &ListenersToMetrics.Add(Listener)
399   Вызывает LastReportListener.Add(Listener, 0.0)
402 Вызывает Listener->GetMutators().Add(Mutator)
```

<a id="sym-1339910"></a>

## UNetworkMetricsDatabase::HasReportIntervalPassed

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 405 · function

```
bool UNetworkMetricsDatabase::HasReportIntervalPassed(double CurrentTimeSeconds,UNetworkMetricsBaseListener * Listener)
```

AST · строки 405–424

```
407 Если (ensureMsgf(Listener->GetInterval() >= 0, TEXT("Listener has a negative reporting time interval.")))
409   Объявляет — double* LastReportSeconds = LastReportListener.Find(Listener);
411   Если (ensure(LastReportSeconds))
413     Объявляет — double DurationSeconds = CurrentTimeSeconds - *LastReportSeconds;
415     Если (DurationSeconds >= Listener->GetInterval())
417       Записывает в *LastReportSeconds значение CurrentTimeSeconds
418       Возвращает true
423 Возвращает false
```

<a id="sym-1339911"></a>

## UNetworkMetricsBaseListener::UNetworkMetricsBaseListener

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 426 · function

```
UNetworkMetricsBaseListener::UNetworkMetricsBaseListener()
```

AST · строки 426–431

```
426 Инициализирует — : UObject(), IntervalSeconds(0)
429 Пустое тело функции.
```

<a id="sym-1339912"></a>

## UNetworkMetricsBaseListener::~UNetworkMetricsBaseListener

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 433 · prototype

```
UNetworkMetricsBaseListener::~UNetworkMetricsBaseListener()
```

Явное объявление · строки 433–433

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1339913"></a>

## UNetworkMetricsLog::Report

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 435 · function

```
void UNetworkMetricsLog::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

AST · строки 435–455

```
437 Объявляет — FString MetricsStr;
439 Перебор — for (const UE::Net::FNetworkMetric<int64>& Metric : Snapshot.MetricInts)
441   Обновляет MetricsStr операцией += с FString::Printf(TEXT("%s=%lld "), *Metric.Name.ToString(), Metric.Value)
444 Перебор — for (const UE::Net::FNetworkMetric<float>& Metric : Snapshot.MetricFloats)
446   Обновляет MetricsStr операцией += с FString::Printf(TEXT("%s=%2.2f "), *Metric.Name.ToString(), Metric.Value)
449 Вызывает UE_CLOGF(!MetricsStr.IsEmpty(), LogNetworkMetrics, Log, "Network Metrics: %ls", *MetricsStr)
451 Перебор — for (TInstancedStruct<FNetworkMetricsMutator>& Mutator : GetMutators())
453   Вызывает Mutator.GetMutable().Reset()
```

<a id="sym-1339914"></a>

## UNetworkMetricsCSV::UNetworkMetricsCSV

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 457 · function

```
UNetworkMetricsCSV::UNetworkMetricsCSV()
```

AST · строки 457–462

```
457 Инициализирует — : CategoryIndex(-1)
461 Вызывает SetCategory("Networking")
```

<a id="sym-1339915"></a>

## UNetworkMetricsCSV::SetCategory

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 464 · function

```
void UNetworkMetricsCSV::SetCategory(const FString & CategoryName)
```

AST · строки 464–473

```
466 Ветка препроцессора — #if CSV_PROFILER_STATS
467   Объявляет — int32 Index = FCsvProfiler::GetCategoryIndex(CategoryName);
468   Если (ensureMsgf(Index != 1, TEXT("Unable to find CSV category %s"), *CategoryName))
470     Записывает в CategoryIndex значение Index
```

<a id="sym-1339916"></a>

## UNetworkMetricsCSV::Report

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 475 · function

```
void UNetworkMetricsCSV::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

AST · строки 475–494

```
477 Ветка препроцессора — #if CSV_PROFILER_STATS
478   Если (ensureMsgf(CategoryIndex != -1, TEXT("SetCategory() must be called before being registered as a listener.")))
480     Перебор — for (const UE::Net::FNetworkMetric<int64>& Metric : Snapshot.MetricInts)
482       Если (ensureMsgf(IntFitsIn<int32>(Metric.Value), TEXT("Integer metric %s truncated when reporting to CSV."), *Metric.Name.ToString()))
484         Вызывает FCsvProfiler::RecordCustomStat(Metric.Name, CategoryIndex, static_cast<int32>(Metric.Value), ECsvCustomStatOp::Set)
488     Перебор — for (const UE::Net::FNetworkMetric<float>& Metric : Snapshot.MetricFloats)
490       Вызывает FCsvProfiler::RecordCustomStat(Metric.Name, CategoryIndex, Metric.Value, ECsvCustomStatOp::Set)
```

<a id="sym-1339917"></a>

## UNetworkMetricsPerfCounters::Report

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 496 · function

```
void UNetworkMetricsPerfCounters::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

AST · строки 496–517

```
498 Ветка препроцессора — #if USE_SERVER_PERF_COUNTERS
499   Объявляет — IPerfCounters* PerfCounters = IPerfCountersModule::Get().GetPerformanceCounters();
501   Если (PerfCounters)
503     Перебор — for (const UE::Net::FNetworkMetric<int64>& Metric : Snapshot.MetricInts)
505       Если (ensureMsgf(IntFitsIn<int32>(Metric.Value), TEXT("Integer metric %s truncated when reporting to PerfCounters."), *Metric.Name.ToString()))
507         Вызывает PerfCounters->Set(Metric.Name.ToString(), static_cast<uint32>(Metric.Value))
511     Перебор — for (const UE::Net::FNetworkMetric<float>& Metric : Snapshot.MetricFloats)
513       Вызывает PerfCounters->Set(Metric.Name.ToString(), Metric.Value)
```

<a id="sym-1339918"></a>

## UNetworkMetricsStats::UNetworkMetricsStats

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 519 · function

```
UNetworkMetricsStats::UNetworkMetricsStats()
```

AST · строки 519–522

```
520 Пустое тело функции.
```

<a id="sym-1339919"></a>

## UNetworkMetricsStats::Report

Source/Runtime/Engine/Private/Net/NetworkMetricsDatabase.cpp, строка 524 · function

```
void UNetworkMetricsStats::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

AST · строки 524–552

```
526 Ветка препроцессора — #if STATS
527   Если (!FThreadStats::IsCollectingData())
529     Завершает вызов без значения
532   Объявляет — const int32 TotalMetrics = Snapshot.MetricFloats.Num() + Snapshot.MetricInts.Num();
536   Если (ensureMsgf(TotalMetrics <= 1, TEXT("UNetworkMetricsStats should only be registered to listen to one metric.")))
538     Если (LIKELY(TotalMetrics == 1))
540       Перебор — for (const UE::Net::FNetworkMetric<int64>& Metric : Snapshot.MetricInts)
542         Вызывает SET_DWORD_STAT_FName(StatName, Metric.Value)
545       Перебор — for (const UE::Net::FNetworkMetric<float>& Metric : Snapshot.MetricFloats)
547         Вызывает SET_FLOAT_STAT_FName(StatName, Metric.Value)
```

<a id="sym-1339920"></a>

## FNetworkMetricsMutator::GetName

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 10 · function

```
FName FNetworkMetricsMutator::GetName() const
```

AST · строки 10–18

```
12 Если (!NameOverride.IsNone())
14   Возвращает NameOverride
17 Возвращает GetNameInternal()
```

<a id="sym-1339921"></a>

## FNetworkMetricsMutatorAvg::GetNameInternal

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 20 · function

```
FName FNetworkMetricsMutatorAvg::GetNameInternal() const
```

AST · строки 20–29

```
23 Если (MutatorName.IsNone())
25   Записывает в MutatorName значение FName(MetricName.GetPlainNameString() + TEXT("Avg"))
28 Возвращает MutatorName
```

<a id="sym-1339922"></a>

## FNetworkMetricsMutatorAvg::ProcessFrame

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 31 · function

```
void FNetworkMetricsMutatorAvg::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

AST · строки 31–42

```
33 Перебор — for (const UE::Net::FNetworkMetric<int64>& Metric : Snapshot.MetricInts)
35   Вызывает AddIntSample(Metric.Value)
38 Перебор — for (const UE::Net::FNetworkMetric<float>& Metric : Snapshot.MetricFloats)
40   Вызывает AddFloatSample(Metric.Value)
```

<a id="sym-1339923"></a>

## FNetworkMetricsMutatorAvg::Reset

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 44 · function

```
void FNetworkMetricsMutatorAvg::Reset()
```

AST · строки 44–49

```
46 Записывает в IntTotal значение 0
47 Записывает в FloatTotal значение 0.0f
48 Записывает в NumSamples значение 0
```

<a id="sym-1339924"></a>

## FNetworkMetricsMutatorAvg::GetValue

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 51 · function

```
FNetworkMetricsMutator::FValueVariant FNetworkMetricsMutatorAvg::GetValue() const
```

AST · строки 51–59

```
53 Если (NumSamples != 0)
55   Возвращает FValueVariant(TInPlaceType<float>(), (static_cast<float>(IntTotal) + FloatTotal) / NumSamples)
58 Возвращает FValueVariant(TInPlaceType<float>(), 0.0f)
```

<a id="sym-1339925"></a>

## FNetworkMetricsMutatorAvg::AddIntSample

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 61 · function

```
void FNetworkMetricsMutatorAvg::AddIntSample(int64 Sample)
```

AST · строки 61–65

```
63 Обновляет IntTotal операцией += с Sample
64 Операция — ++NumSamples
```

<a id="sym-1339926"></a>

## FNetworkMetricsMutatorAvg::AddFloatSample

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 67 · function

```
void FNetworkMetricsMutatorAvg::AddFloatSample(float Sample)
```

AST · строки 67–71

```
69 Обновляет FloatTotal операцией += с Sample
70 Операция — ++NumSamples
```

<a id="sym-1339927"></a>

## FNetworkMetricsMutatorMin::GetNameInternal

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 73 · function

```
FName FNetworkMetricsMutatorMin::GetNameInternal() const
```

AST · строки 73–82

```
76 Если (MutatorName.IsNone())
78   Записывает в MutatorName значение FName(MetricName.GetPlainNameString() + TEXT("Min"))
81 Возвращает MutatorName
```

<a id="sym-1339928"></a>

## FNetworkMetricsMutatorMin::ProcessFrame

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 84 · function

```
void FNetworkMetricsMutatorMin::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

AST · строки 84–112

```
87 Вызывает ensureMsgf(Snapshot.MetricInts.Num() + Snapshot.MetricFloats.Num() == 1, TEXT("FNetworkMetricsMutatorMin::ProcessFrame expects a single metric"))
89 Перебор — for (const UE::Net::FNetworkMetric<int64>& Metric : Snapshot.MetricInts)
91   Если (MinValue.IsType<int64>())
93     Вызывает MinValue.Set<int64>(FMath::Min(Metric.Value, MinValue.Get<int64>()))
95   Иначе
97     Вызывает MinValue.Set<int64>(FMath::Min(Metric.Value, std::numeric_limits<int64>::max()))
101 Перебор — for (const UE::Net::FNetworkMetric<float>& Metric : Snapshot.MetricFloats)
103   Если (MinValue.IsType<float>())
105     Вызывает MinValue.Set<float>(FMath::Min(Metric.Value, MinValue.Get<float>()))
107   Иначе
109     Вызывает MinValue.Set<float>(FMath::Min(Metric.Value, std::numeric_limits<float>::max()))
```

<a id="sym-1339929"></a>

## FNetworkMetricsMutatorMin::Reset

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 114 · function

```
void FNetworkMetricsMutatorMin::Reset()
```

AST · строки 114–117

```
116 Вызывает MinValue.Set<int64>(std::numeric_limits<int64>::max())
```

<a id="sym-1339930"></a>

## FNetworkMetricsMutatorMin::GetValue

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 119 · function

```
FNetworkMetricsMutator::FValueVariant FNetworkMetricsMutatorMin::GetValue() const
```

AST · строки 119–122

```
121 Возвращает MinValue
```

<a id="sym-1339931"></a>

## FNetworkMetricsMutatorMax::GetNameInternal

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 124 · function

```
FName FNetworkMetricsMutatorMax::GetNameInternal() const
```

AST · строки 124–133

```
127 Если (MutatorName.IsNone())
129   Записывает в MutatorName значение FName(MetricName.GetPlainNameString() + TEXT("Max"))
132 Возвращает MutatorName
```

<a id="sym-1339932"></a>

## FNetworkMetricsMutatorMax::ProcessFrame

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 135 · function

```
void FNetworkMetricsMutatorMax::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

AST · строки 135–163

```
138 Вызывает ensureMsgf(Snapshot.MetricInts.Num() + Snapshot.MetricFloats.Num() == 1, TEXT("FNetworkMetricsMutatorMax::ProcessFrame expects a single metric"))
140 Перебор — for (const UE::Net::FNetworkMetric<int64>& Metric : Snapshot.MetricInts)
142   Если (MaxValue.IsType<int64>())
144     Вызывает MaxValue.Set<int64>(FMath::Max(Metric.Value, MaxValue.Get<int64>()))
146   Иначе
148     Вызывает MaxValue.Set<int64>(FMath::Max(Metric.Value, std::numeric_limits<int64>::lowest()))
152 Перебор — for (const UE::Net::FNetworkMetric<float>& Metric : Snapshot.MetricFloats)
154   Если (MaxValue.IsType<float>())
156     Вызывает MaxValue.Set<float>(FMath::Max(Metric.Value, MaxValue.Get<float>()))
158   Иначе
160     Вызывает MaxValue.Set<float>(FMath::Max(Metric.Value, std::numeric_limits<float>::lowest()))
```

<a id="sym-1339933"></a>

## FNetworkMetricsMutatorMax::Reset

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 165 · function

```
void FNetworkMetricsMutatorMax::Reset()
```

AST · строки 165–168

```
167 Вызывает MaxValue.Set<int64>(std::numeric_limits<int64>::lowest())
```

<a id="sym-1339934"></a>

## FNetworkMetricsMutatorMax::GetValue

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 170 · function

```
FNetworkMetricsMutator::FValueVariant FNetworkMetricsMutatorMax::GetValue() const
```

AST · строки 170–173

```
172 Возвращает MaxValue
```

<a id="sym-1339935"></a>

## FNetworkMetricsMutatorPercent::GetAllMetricNames

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 175 · function

```
TArrayView<const FName> FNetworkMetricsMutatorPercent::GetAllMetricNames() const
```

AST · строки 175–184

```
177 Если (SourceMetricNames.IsEmpty())
179   Вызывает SourceMetricNames.Add(NumeratorName)
180   Вызывает SourceMetricNames.Add(DenominatorName)
183 Возвращает MakeArrayView(SourceMetricNames)
```

<a id="sym-1339936"></a>

## FNetworkMetricsMutatorPercent::GetNameInternal

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 186 · function

```
FName FNetworkMetricsMutatorPercent::GetNameInternal() const
```

AST · строки 186–195

```
189 Если (MutatorName.IsNone())
191   Записывает в MutatorName значение FName(NumeratorName.GetPlainNameString() + DenominatorName.GetPlainNameString() + TEXT("Pct"))
194 Возвращает MutatorName
```

<a id="sym-1339937"></a>

## FNetworkMetricsMutatorPercent::UpdateFromSnapshotValue

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 198 · function

```
void FNetworkMetricsMutatorPercent::UpdateFromSnapshotValue(FValueVariant & InOutValue,T MetricValue)
```

AST · строки 198–208

```
200 Если (InOutValue.IsType<T>())
202   Обновляет InOutValue.Get<T>() операцией += с MetricValue
204 Иначе
206   Вызывает InOutValue.Set<T>(MetricValue)
```

<a id="sym-1339938"></a>

## FNetworkMetricsMutatorPercent::ProcessFrame

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 210 · function

```
void FNetworkMetricsMutatorPercent::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

AST · строки 210–238

```
213 Перебор — for (const UE::Net::FNetworkMetric<int64>& Metric : Snapshot.MetricInts)
215   Если (Metric.Name == NumeratorName)
217     Вызывает UpdateFromSnapshotValue<int64>(Numerator, Metric.Value)
220   Если (Metric.Name == DenominatorName)
222     Вызывает UpdateFromSnapshotValue<int64>(Denominator, Metric.Value)
226 Перебор — for (const UE::Net::FNetworkMetric<float>& Metric : Snapshot.MetricFloats)
228   Если (Metric.Name == NumeratorName)
230     Вызывает UpdateFromSnapshotValue<float>(Numerator, Metric.Value)
233   Если (Metric.Name == DenominatorName)
235     Вызывает UpdateFromSnapshotValue<float>(Denominator, Metric.Value)
```

<a id="sym-1339939"></a>

## FNetworkMetricsMutatorPercent::Reset

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 240 · function

```
void FNetworkMetricsMutatorPercent::Reset()
```

AST · строки 240–244

```
242 Записывает в Numerator значение FValueVariant(TInPlaceType<int64>(), 0)
243 Записывает в Denominator значение FValueVariant(TInPlaceType<int64>(), 0)
```

<a id="sym-1339940"></a>

## FNetworkMetricsMutatorPercent::GetValue

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 246 · function

```
FNetworkMetricsMutator::FValueVariant FNetworkMetricsMutatorPercent::GetValue() const
```

AST · строки 246–258

```
248 Объявляет — const float FloatDenominator = Denominator.IsType<float>() ? Denominator.Get<float>() : static_cast<float>(Denominator.Get<int64>());
250 Если (FMath::IsNearlyZero(FloatDenominator))
252   Возвращает FValueVariant(TInPlaceType<float>(), 0.0f)
255 Объявляет — const float FloatNumerator = Numerator.IsType<float>() ? Numerator.Get<float>() : static_cast<float>(Numerator.Get<int64>());
257 Возвращает FValueVariant(TInPlaceType<float>(), (FloatNumerator / FloatDenominator) * 100.0f)
```

<a id="sym-1339941"></a>

## FNetworkMetricsMutatorOutPacketLoss::FNetworkMetricsMutatorOutPacketLoss

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 260 · function

```
FNetworkMetricsMutatorOutPacketLoss::FNetworkMetricsMutatorOutPacketLoss()
```

AST · строки 260–265

```
261 Инициализирует — : Super()
263 Вызывает SetNumeratorMetricName(UE::Net::Metric::OutLostPacketsFoundPerFrame)
264 Вызывает SetDenominatorMetricName(UE::Net::Metric::OutPacketsPerFrame)
```

<a id="sym-1339942"></a>

## FNetworkMetricsMutatorInPacketLoss::FNetworkMetricsMutatorInPacketLoss

Source/Runtime/Engine/Private/Net/NetworkMetricsMutators.cpp, строка 267 · function

```
FNetworkMetricsMutatorInPacketLoss::FNetworkMetricsMutatorInPacketLoss()
```

AST · строки 267–272

```
268 Инициализирует — : Super()
270 Вызывает SetNumeratorMetricName(UE::Net::Metric::InLostPacketsFoundPerFrame)
271 Вызывает SetDenominatorMetricName(UE::Net::Metric::InPacketsPerFrame)
```

<a id="sym-1339943"></a>

## UE::Net::GetQuantizedCPUUsage

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.cpp, строка 24 · function

```
uint8 UE::Net::GetQuantizedCPUUsage(uint8 InVal)
```

AST · строки 24–34

```
26 Если (InVal >= 10 && InVal <= 90)
28   Возвращает (InVal / 10) * 10
30 Иначе
32   Возвращает (InVal / 5) * 5
```

<a id="sym-1339944"></a>

## FRPCDoSAnalyticsSenderImpl::Init

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.cpp, строка 43 · function

```
void FRPCDoSAnalyticsSenderImpl::Init(FGetWorld && InWorldFunc)
```

AST · строки 43–46

```
45 Записывает в WorldFunc значение MoveTemp(InWorldFunc)
```

<a id="sym-1339945"></a>

## FRPCDoSAnalyticsSenderImpl::SendAnalytics

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.cpp, строка 48 · function

```
void FRPCDoSAnalyticsSenderImpl::SendAnalytics(FNetAnalyticsAggregator * Aggregator,FRPCDoSAnalyticsData * Data)
```

AST · строки 48–304

```
50 Объявляет — using namespace UE::Net;
52 Объявляет — FRPCDoSAnalyticsVars NullVars;
53 Объявляет — const TSharedPtr<IAnalyticsProvider>& AnalyticsProvider = Aggregator->GetAnalyticsProvider();
55 Если (!(*Data == NullVars) && AnalyticsProvider.IsValid())
57   Объявляет — URPCDoSDetectionConfig* CurConfigObj = URPCDoSDetectionConfig::Get(Aggregator->GetNetDriverName());
58   Объявляет — const bool bOverrideRPCThresholds = (CurConfigObj != nullptr && FMath::FRand() < CurConfigObj->RPCAnalyticsOverrideChance);
60   Объявляет — auto WithinAnalyticsConfigThresholds = [CurConfigObj](const FRPCAnalytics& RPC) -> bool { bool bReturnVal = true; if (CurConfigObj != nullptr) { const FRPCAnalyticsThreshold* RPCThresholdConfig = CurConfigObj->RPCAnalyticsThresholds.FindByPredicate( [RPC](const FRPCAnalyticsThreshold& CurEntry) { return CurEntry.RPC == RPC.RPCName; }); if (RPCThresholdConfig != nullptr && (RPCThresholdConfig->CountPerSec != -1 || RPCThresholdConfig->TimePerSec != 0.0)) { const bool bHitCountThreshold = RPCThresholdConfig->CountPerSec != -1 && RPC.MaxCountPerSec > RPCThresholdConfig->CountPerSec; const bool bHitTimeThreshold = RPCThresholdConfig->TimePerSec != 0.0 && RPC.MaxTimePerSec > RPCThresholdConfig->TimePerSec; bReturnVal = bHitCountThreshold || bHitTimeThreshold; } } return bReturnVal; };
86   Объявляет — FRPCDoSAnalyticsVars* DataVars = Data->GetVars();
89   Объявляет — TArray<TSharedPtr<FRPCAnalytics>> FilteredRPCs;
90   Объявляет — TArray<TSharedPtr<FRPCAnalytics>>& RPCTrackingAnalytics = DataVars->RPCTrackingAnalytics;
92   Цикл — for (int32 RPCIdx=RPCTrackingAnalytics.Num()-1; RPCIdx>=0; RPCIdx--)
94     Объявляет — const FRPCAnalytics& CurRPC = *RPCTrackingAnalytics[RPCIdx].Get();
96     Если (!CurRPC.WithinMinAnalyticsThreshold())
98       Вызывает RPCTrackingAnalytics.RemoveAt(RPCIdx, EAllowShrinking::No)
100     Иначе
100       Если (!WithinAnalyticsConfigThresholds(CurRPC))
102         Вызывает FilteredRPCs.Add(RPCTrackingAnalytics[RPCIdx])
103         Вызывает RPCTrackingAnalytics.RemoveAt(RPCIdx, EAllowShrinking::No)
107   Вызывает UE_LOGF(LogNet, Log, "RPCDosDetection Analytics:")
109   Вызывает UE_LOGF(LogNet, Log, " - MaxSeverityIndex: %i", DataVars->MaxSeverityIndex)
110   Вызывает UE_LOGF(LogNet, Log, " - MaxSeverityCategory: %ls", ToCStr(DataVars->MaxSeverityCategory))
111   Вызывает UE_LOGF(LogNet, Log, " - MaxAnalyticsSeverityIndex: %i", DataVars->MaxAnalyticsSeverityIndex)
112   Вызывает UE_LOGF(LogNet, Log, " - MaxAnalyticsSeverityCategory: %ls", ToCStr(DataVars->MaxAnalyticsSeverityCategory))
113   Вызывает UE_LOGF(LogNet, Log, " - RPCs: %i", RPCTrackingAnalytics.Num())
116   Цикл — for (int32 RPCIdx=0; RPCIdx<RPCTrackingAnalytics.Num(); RPCIdx++)
118     Объявляет — const FRPCAnalytics& CurRPC = *RPCTrackingAnalytics[RPCIdx].Get();
120     Вызывает UE_LOGF(LogNet, Log, "  - RPC[%i]:", RPCIdx)
121     Вызывает UE_LOGF(LogNet, Log, "   - Name: %ls", *CurRPC.RPCName.ToString())
122     Вызывает UE_LOGF(LogNet, Log, "   - MaxCountPerSec: %i", CurRPC.MaxCountPerSec)
123     Вызывает UE_LOGF(LogNet, Log, "   - MaxTimePerSec: %f", CurRPC.MaxTimePerSec)
124     Вызывает UE_LOGF(LogNet, Log, "   - MaxTimeGameThreadCPU: %i", CurRPC.MaxTimeGameThreadCPU)
125     Вызывает UE_LOGF(LogNet, Log, "   - MaxSinglePacketRPCTime: %f", CurRPC.MaxSinglePacketRPCTime)
126     Вызывает UE_LOGF(LogNet, Log, "   - SinglePacketRPCCount: %i", CurRPC.SinglePacketRPCCount)
127     Вызывает UE_LOGF(LogNet, Log, "   - SinglePacketGameThreadCPU: %i", CurRPC.SinglePacketGameThreadCPU)
128     Вызывает UE_LOGF(LogNet, Log, "   - BlockedCount: %i", CurRPC.BlockedCount)
129     Вызывает UE_LOGF(LogNet, Log, "   - PlayerIP: %ls", *CurRPC.PlayerIP)
130     Вызывает UE_LOGF(LogNet, Log, "   - PlayerUID: %ls", *CurRPC.PlayerUID)
133   Вызывает UE_LOGF(LogNet, Log, " - FilteredRPCs: %i (bOverrideRPCThresholds: %i)", FilteredRPCs.Num(), (int32)bOverrideRPCThresholds)
135   Цикл — for (int32 RPCIdx=0; RPCIdx<FilteredRPCs.Num(); RPCIdx++)
137     Объявляет — const FRPCAnalytics& CurRPC = *FilteredRPCs[RPCIdx].Get();
139     Вызывает UE_LOGF(LogNet, Log, "  - FilteredRPC[%i]:", RPCIdx)
140     Вызывает UE_LOGF(LogNet, Log, "   - Name: (*) %ls", *CurRPC.RPCName.ToString())
141     Вызывает UE_LOGF(LogNet, Log, "   - MaxCountPerSec: %i", CurRPC.MaxCountPerSec)
142     Вызывает UE_LOGF(LogNet, Log, "   - MaxTimePerSec: %f", CurRPC.MaxTimePerSec)
143     Вызывает UE_LOGF(LogNet, Log, "   - MaxTimeGameThreadCPU: %i", CurRPC.MaxTimeGameThreadCPU)
144     Вызывает UE_LOGF(LogNet, Log, "   - MaxSinglePacketRPCTime: %f", CurRPC.MaxSinglePacketRPCTime)
145     Вызывает UE_LOGF(LogNet, Log, "   - SinglePacketRPCCount: %i", CurRPC.SinglePacketRPCCount)
146     Вызывает UE_LOGF(LogNet, Log, "   - SinglePacketGameThreadCPU: %i", CurRPC.SinglePacketGameThreadCPU)
147     Вызывает UE_LOGF(LogNet, Log, "   - BlockedCount: %i", CurRPC.BlockedCount)
148     Вызывает UE_LOGF(LogNet, Log, "   - PlayerIP: %ls", *CurRPC.PlayerIP)
149     Вызывает UE_LOGF(LogNet, Log, "   - PlayerUID: %ls", *CurRPC.PlayerUID)
152   Объявляет — TArray<FMaxRPCDoSEscalation>& MaxPlayerSeverity = DataVars->MaxPlayerSeverity;
154   Вызывает UE_LOGF(LogNet, Log, " - MaxPlayerSeverity: %i", MaxPlayerSeverity.Num())
156   Цикл — for (int32 SevIdx=0; SevIdx<MaxPlayerSeverity.Num(); SevIdx++)
158     Объявляет — const FMaxRPCDoSEscalation& CurSev = MaxPlayerSeverity[SevIdx];
160     Вызывает UE_LOGF(LogNet, Log, "  - MaxPlayerSeverity[%i]:", SevIdx)
161     Вызывает UE_LOGF(LogNet, Log, "   - PlayerIP: %ls", *CurSev.PlayerIP)
162     Вызывает UE_LOGF(LogNet, Log, "   - PlayerUID: %ls", *CurSev.PlayerUID)
163     Вызывает UE_LOGF(LogNet, Log, "   - MaxSeverityIndex: %i", CurSev.MaxSeverityIndex)
164     Вызывает UE_LOGF(LogNet, Log, "   - MaxSeverityCategory: %ls", *CurSev.MaxSeverityCategory)
165     Вызывает UE_LOGF(LogNet, Log, "   - MaxAnalyticsSeverityIndex: %i", CurSev.MaxAnalyticsSeverityIndex)
166     Вызывает UE_LOGF(LogNet, Log, "   - MaxAnalyticsSeverityCategory: %ls", *CurSev.MaxAnalyticsSeverityCategory)
170   Объявляет — static const FString EZEventName = "Core.ServerRPCDoS";
171   Объявляет — static const FString EZAttrib_MaxSeverityIndex = "MaxSeverityIndex";
172   Объявляет — static const FString EZAttrib_MaxSeverityCategory = "MaxSeverityCategory";
173   Объявляет — static const FString EZAttrib_MaxAnalyticsSeverityIndex = "MaxAnalyticsSeverityIndex";
174   Объявляет — static const FString EZAttrib_MaxAnalyticsSeverityCategory = "MaxAnalyticsSeverityCategory";
175   Объявляет — static const FString EZAttrib_RPCs = "RPCs";
176   Объявляет — static const FString EZAttrib_FilteredRPCs = "FilteredRPCs";
177   Объявляет — static const FString EZAttrib_RPCName = "RPCName";
178   Объявляет — static const FString EZAttrib_MaxCountPerSec = "MaxCountPerSec";
179   Объявляет — static const FString EZAttrib_MaxTimePerSec = "MaxTimePerSec";
180   Объявляет — static const FString EZAttrib_MaxTimeGameThreadCPU = "MaxTimeGameThreadCPU";
181   Объявляет — static const FString EZAttrib_MaxSinglePacketRPCTime = "MaxSinglePacketRPCTime";
182   Объявляет — static const FString EZAttrib_SinglePacketRPCCount = "SinglePacketRPCCount";
183   Объявляет — static const FString EZAttrib_SinglePacketGameThreadCPU = "SinglePacketGameThreadCPU";
184   Объявляет — static const FString EZAttrib_BlockedCount = "BlockedCount";
185   Объявляет — static const FString EZAttrib_PlayerIP = "PlayerIP";
186   Объявляет — static const FString EZAttrib_PlayerUID = "PlayerUID";
187   Объявляет — static const FString EZAttrib_MaxPlayerSeverity = "MaxPlayerSeverity";
191   Операция — typedef TCondensedJsonPrintPolicy<TCHAR> FPrintPolicy;
192   Операция — class FAnalyticsJsonWriter : public TJsonStringWriter<FPrintPolicy> { public: explicit FAnalyticsJsonWriter(FString* Out) : TJsonStringWriter<FPrintPolicy>(Out, 0) { } }
200   Объявляет — FString RPCsJsonStr;
201   Объявляет — FAnalyticsJsonWriter RPCsJsonWriter(&RPCsJsonStr);
203   Вызывает RPCsJsonWriter.WriteArrayStart()
205   Цикл — for (int32 RPCIdx=0; RPCIdx<RPCTrackingAnalytics.Num(); RPCIdx++)
207     Объявляет — const FRPCAnalytics& CurRPC = *RPCTrackingAnalytics[RPCIdx].Get();
209     Вызывает RPCsJsonWriter.WriteObjectStart()
211     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_RPCName, CurRPC.RPCName.ToString())
212     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_MaxCountPerSec, CurRPC.MaxCountPerSec)
213     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_MaxTimePerSec, CurRPC.MaxTimePerSec)
214     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_MaxTimeGameThreadCPU, GetQuantizedCPUUsage(CurRPC.MaxTimeGameThreadCPU))
215     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_MaxSinglePacketRPCTime, CurRPC.MaxSinglePacketRPCTime)
216     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_SinglePacketRPCCount, CurRPC.SinglePacketRPCCount)
217     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_SinglePacketGameThreadCPU, GetQuantizedCPUUsage(CurRPC.SinglePacketGameThreadCPU))
218     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_BlockedCount, CurRPC.BlockedCount)
219     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_PlayerIP, CurRPC.PlayerIP)
220     Вызывает RPCsJsonWriter.WriteValue(EZAttrib_PlayerUID, CurRPC.PlayerUID)
222     Вызывает RPCsJsonWriter.WriteObjectEnd()
225   Вызывает RPCsJsonWriter.WriteArrayEnd()
226   Вызывает RPCsJsonWriter.Close()
228   Объявляет — FString FilteredRPCsJsonStr;
229   Объявляет — FAnalyticsJsonWriter FilteredRPCsJsonWriter(&FilteredRPCsJsonStr);
231   Вызывает FilteredRPCsJsonWriter.WriteArrayStart()
233   Если (bOverrideRPCThresholds)
235     Цикл — for (int32 RPCIdx=0; RPCIdx<FilteredRPCs.Num(); RPCIdx++)
237       Объявляет — const FRPCAnalytics& CurRPC = *FilteredRPCs[RPCIdx].Get();
239       Вызывает FilteredRPCsJsonWriter.WriteObjectStart()
241       Объявляет — TStringBuilder<512> RPCName;
243       Вызывает RPCName.Append(TEXT("(*) "))
244       Вызывает RPCName.Append(ToCStr(CurRPC.RPCName.ToString()))
246       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_RPCName, RPCName.ToString())
247       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_MaxCountPerSec, CurRPC.MaxCountPerSec)
248       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_MaxTimePerSec, CurRPC.MaxTimePerSec)
249       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_MaxTimeGameThreadCPU, GetQuantizedCPUUsage(CurRPC.MaxTimeGameThreadCPU))
250       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_MaxSinglePacketRPCTime, CurRPC.MaxSinglePacketRPCTime)
251       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_SinglePacketRPCCount, CurRPC.SinglePacketRPCCount)
252       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_SinglePacketGameThreadCPU, GetQuantizedCPUUsage(CurRPC.SinglePacketGameThreadCPU))
253       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_BlockedCount, CurRPC.BlockedCount)
254       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_PlayerIP, CurRPC.PlayerIP)
255       Вызывает FilteredRPCsJsonWriter.WriteValue(EZAttrib_PlayerUID, CurRPC.PlayerUID)
257       Вызывает FilteredRPCsJsonWriter.WriteObjectEnd()
261   Вызывает FilteredRPCsJsonWriter.WriteArrayEnd()
262   Вызывает FilteredRPCsJsonWriter.Close()
265   Объявляет — FString SevJsonStr;
266   Объявляет — FAnalyticsJsonWriter SevJsonWriter(&SevJsonStr);
268   Вызывает SevJsonWriter.WriteArrayStart()
270   Цикл — for (int32 SevIdx=0; SevIdx<MaxPlayerSeverity.Num(); SevIdx++)
272     Объявляет — const FMaxRPCDoSEscalation& CurSev = MaxPlayerSeverity[SevIdx];
274     Вызывает SevJsonWriter.WriteObjectStart()
276     Вызывает SevJsonWriter.WriteValue(EZAttrib_PlayerIP, CurSev.PlayerIP)
277     Вызывает SevJsonWriter.WriteValue(EZAttrib_PlayerUID, CurSev.PlayerUID)
278     Вызывает SevJsonWriter.WriteValue(EZAttrib_MaxSeverityIndex, CurSev.MaxSeverityIndex)
279     Вызывает SevJsonWriter.WriteValue(EZAttrib_MaxSeverityCategory, CurSev.MaxSeverityCategory)
280     Вызывает SevJsonWriter.WriteValue(EZAttrib_MaxAnalyticsSeverityIndex, CurSev.MaxAnalyticsSeverityIndex)
281     Вызывает SevJsonWriter.WriteValue(EZAttrib_MaxAnalyticsSeverityCategory, CurSev.MaxAnalyticsSeverityCategory)
283     Вызывает SevJsonWriter.WriteObjectEnd()
286   Вызывает SevJsonWriter.WriteArrayEnd()
287   Вызывает SevJsonWriter.Close()
290   Объявляет — UWorld* World = WorldFunc ? WorldFunc() : nullptr;
291   Объявляет — TArray<FAnalyticsEventAttribute> RPCDoSAttrs = MakeAnalyticsEventAttributeArray( EZAttrib_MaxSeverityIndex, DataVars->MaxSeverityIndex, EZAttrib_MaxSeverityCategory, DataVars->MaxSeverityCategory, EZAttrib_MaxAnalyticsSeverityIndex, DataVars->MaxAnalyticsSeverityIndex, EZAttrib_MaxAnalyticsSeverityCategory, DataVars->MaxAnalyticsSeverityCategory, EZAttrib_RPCs, FJsonFragment(MoveTemp(RPCsJsonStr)), EZAttrib_FilteredRPCs, FJsonFragment(MoveTemp(FilteredRPCsJsonStr)), EZAttrib_MaxPlayerSeverity, FJsonFragment(MoveTemp(SevJsonStr)));
300   Вызывает GModifyRPCDoSAnalytics.Broadcast(World, RPCDoSAttrs)
302   Вызывает AnalyticsProvider->RecordEvent(EZEventName, RPCDoSAttrs)
```

<a id="sym-1339946"></a>

## FRPCDoSAnalyticsSenderImpl::SendAnalytics::__anonc33bf5520102

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.cpp, строка 62 · function

```
bool FRPCDoSAnalyticsSenderImpl::SendAnalytics::__anonc33bf5520102(const FRPCAnalytics& RPC)
```

Лямбда AST · строки 62–83

```
61 Захват лямбды — [CurConfigObj]
63 Объявляет — bool bReturnVal = true;
65 Если (CurConfigObj != nullptr)
67   Объявляет — const FRPCAnalyticsThreshold* RPCThresholdConfig = CurConfigObj->RPCAnalyticsThresholds.FindByPredicate( [RPC](const FRPCAnalyticsThreshold& CurEntry) { return CurEntry.RPC == RPC.RPCName; });
73   Если (RPCThresholdConfig != nullptr && (RPCThresholdConfig->CountPerSec != -1 || RPCThresholdConfig->TimePerSec != 0.0))
75     Объявляет — const bool bHitCountThreshold = RPCThresholdConfig->CountPerSec != -1 && RPC.MaxCountPerSec > RPCThresholdConfig->CountPerSec;
76     Объявляет — const bool bHitTimeThreshold = RPCThresholdConfig->TimePerSec != 0.0 && RPC.MaxTimePerSec > RPCThresholdConfig->TimePerSec;
78     Записывает в bReturnVal значение bHitCountThreshold || bHitTimeThreshold
82 Возвращает bReturnVal
```

<a id="sym-1339947"></a>

## FRPCDoSAnalyticsSenderImpl::SendAnalytics::__anonc33bf5520102::__anonc33bf5520202

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.cpp, строка 69 · function

```
FRPCDoSAnalyticsSenderImpl::SendAnalytics::__anonc33bf5520102::__anonc33bf5520202(const FRPCAnalyticsThreshold& CurEntry)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [RPC]
70 Возвращает CurEntry.RPC == RPC.RPCName
```

<a id="sym-1339948"></a>

## FRPCDoSAnalyticsSenderImpl::SendAnalytics::FAnalyticsJsonWriter::FAnalyticsJsonWriter

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.cpp, строка 195 · function

```
FRPCDoSAnalyticsSenderImpl::SendAnalytics::FAnalyticsJsonWriter::FAnalyticsJsonWriter(FString * Out)
```

AST · строки 195–197

```
195 Инициализирует — : TJsonStringWriter<FPrintPolicy>(Out, 0)
196 Пустое тело функции.
```

<a id="sym-1339949"></a>

## FRPCDoSAnalyticsSenderImpl::FireEvent_ServerRPCDoSEscalation

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.cpp, строка 306 · function

```
void FRPCDoSAnalyticsSenderImpl::FireEvent_ServerRPCDoSEscalation(FNetAnalyticsAggregator * Aggregator,FRPCDoSAnalyticsData * Data,int32 SeverityIndex,const FString & SeverityCategory,int32 WorstCountPerSec,double WorstTimePerSec,const FString & InPlayerIP,const FString & InPlayerUID,const TArray<FName> & InRPCGroup,double InRPCGroupTime)
```

AST · строки 306–365

```
312 Объявляет — using namespace UE::Net;
314 Объявляет — const TSharedPtr<IAnalyticsProvider>& AnalyticsProvider = Aggregator->GetAnalyticsProvider();
316 Если (AnalyticsProvider.IsValid())
318   Объявляет — static const FString EZEventName = "Core.ServerRPCDoSEscalation";
319   Объявляет — static const FString EZAttrib_AnalyticsSeverityIndex = "AnalyticsSeverityIndex";
320   Объявляет — static const FString EZAttrib_AnalyticsSeverityCategory = "AnalyticsSeverityCategory";
321   Объявляет — static const FString EZAttrib_WorstCountPerSec = "WorstCountPerSec";
322   Объявляет — static const FString EZAttrib_WorstTimePerSec = "WorstTimePerSec";
323   Объявляет — static const FString EZAttrib_PlayerIP = "PlayerIP";
324   Объявляет — static const FString EZAttrib_PlayerUID = "PlayerUID";
325   Объявляет — static const FString EZAttrib_GameThreadCPU = "GameThreadCPU";
326   Объявляет — static const FString EZAttrib_RPCGroup = "RPCGroup";
327   Объявляет — static const FString EZAttrib_RPCGroupTime = "RPCGroupTime";
329   Объявляет — UWorld* World = WorldFunc ? WorldFunc() : nullptr;
330   Объявляет — TArray<FAnalyticsEventAttribute> RPCDoSEscalationAttrs = MakeAnalyticsEventAttributeArray( EZAttrib_AnalyticsSeverityIndex, SeverityIndex, EZAttrib_AnalyticsSeverityCategory, SeverityCategory, EZAttrib_WorstCountPerSec, WorstCountPerSec, EZAttrib_WorstTimePerSec, WorstTimePerSec, EZAttrib_PlayerIP, InPlayerIP, EZAttrib_PlayerUID, InPlayerUID, // NOTE: Game thread CPU must be in analytics, even if GTrackGameThreadCPUUsage == 0, as it's used for filtering. EZAttrib_GameThreadCPU, GetQuantizedCPUUsage(static_cast<uint8>(FPlatformTime::GetThreadCPUTime().CPUTimePctRelative)));
340   Если (InRPCGroup.Num() > 0)
342     Объявляет — TStringBuilder<2048> RPCGroupStr;
344     Перебор — for (const FName& CurRPC : InRPCGroup)
346       Если (RPCGroupStr.Len() > 0)
348         Вызывает RPCGroupStr.Append(TEXT(", "))
351       Вызывает RPCGroupStr.Append(*CurRPC.ToString())
354     Объявляет — TArray<FAnalyticsEventAttribute> RPCGroupAttrs = MakeAnalyticsEventAttributeArray( EZAttrib_RPCGroup, RPCGroupStr.ToString(), EZAttrib_RPCGroupTime, InRPCGroupTime);
358     Вызывает RPCDoSEscalationAttrs.Append(RPCGroupAttrs)
361   Вызывает GModifyRPCDoSEscalationAnalytics.Broadcast(World, RPCDoSEscalationAttrs)
363   Вызывает AnalyticsProvider->RecordEvent(EZEventName, RPCDoSEscalationAttrs)
```

<a id="sym-1339950"></a>

## FRPCDoSAnalyticsSenderImpl::Init

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.h, строка 25 · prototype

```
void FRPCDoSAnalyticsSenderImpl::Init(FGetWorld && InWorldFunc)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339944)

<a id="sym-1339951"></a>

## FRPCDoSAnalyticsSenderImpl::SendAnalytics

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.h, строка 27 · prototype

```
void FRPCDoSAnalyticsSenderImpl::SendAnalytics(FNetAnalyticsAggregator * Aggregator,FRPCDoSAnalyticsData * Data)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339945)

<a id="sym-1339952"></a>

## FRPCDoSAnalyticsSenderImpl::FireEvent_ServerRPCDoSEscalation

Source/Runtime/Engine/Private/Net/RPCDoSDetectionAnalyticsImpl.h, строка 29 · prototype

```
void FRPCDoSAnalyticsSenderImpl::FireEvent_ServerRPCDoSEscalation(FNetAnalyticsAggregator * Aggregator,FRPCDoSAnalyticsData * Data,int32 SeverityIndex,const FString & SeverityCategory,int32 WorstCountPerSec,double WorstTimePerSec,const FString & InPlayerIP,const FString & InPlayerUID,const TArray<FName> & InRPCGroup,double InRPCGroupTime=0.0)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339949)

<a id="sym-1339953"></a>

## FReplayPlaylistTracker::FReplayPlaylistTracker

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 9 · function

```
FReplayPlaylistTracker::FReplayPlaylistTracker(const FReplayPlaylistParams & Params,UGameInstance * InGameInstance)
```

AST с фрагментами · строки 9–46

```
9 Инициализирует — : bIsStartingReplay(false), CurrentReplay(0), Playlist(Params.Playlist), AdditionalOptions(Params.InitialOptions.NewAdditionalOptions.Get(TArray<FString>())), WorldOverride(const_cast<UWorld*>(Params.InitialOptions.NewWorldOverride.Get(nullptr))), GameInstance(InGameInstance), PreStartNextReplay(Params.PreStartNextPlaylistReplayDelegate)
18 Объявляет — const FString QuoteString("\"");
19 Цикл — for (int32 i = Playlist.Num() - 1; i >= 0; --i)
21   Объявляет — FString& Replay = Playlist[i];
22   Вызывает Replay.TrimStartAndEndInline()
25   Объявляет — const bool bMismatchedQuotes = Replay.StartsWith(QuoteString) != Replay.EndsWith(QuoteString);
26   Если (Replay.RemoveFromStart(QuoteString) || Replay.RemoveFromEnd(QuoteString))
29     Вызывает UE_LOGF(LogDemo, Log, "FReplayPlaylistTracker: Removed mismatched quotes from %ls", *Params.Playlist[i])
33   Вызывает Replay.TrimStartAndEndInline()
35   Если (Replay.Len() == 0)
37     Вызывает UE_LOGF(LogDemo, Log, "FReplayPlaylistTracker: Removed invalid replay %ls", *Params.Playlist[i])
38     Вызывает Playlist.RemoveAt(i, EAllowShrinking::No)
42 Если (Playlist.Num() == 0)
44   Вызывает UE_LOGF(LogDemo, Warning, "FReplayPlaylistTracker: No valid replays in playlist.")
```

<a id="sym-1339954"></a>

## FReplayPlaylistTracker::Reset

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 48 · function

```
void FReplayPlaylistTracker::Reset()
```

AST · строки 48–73

```
50 Если (UDemoNetDriver* LocalDemoNetDriver = DemoNetDriver.Get())
52   Вызывает DemoNetDriver.Reset()
54   Вызывает FNetworkReplayDelegates::OnReplayPlaybackFailure.Remove(OnDemoPlaybackFailedHandle)
55   Вызывает FNetworkReplayDelegates::OnReplayPlaybackComplete.Remove(OnDemoPlaybackFinishedHandle)
56   Вызывает FNetworkReplayDelegates::OnReplayRecordingComplete.Remove(OnDemoStoppedHandle)
58   Вызывает LocalDemoNetDriver->SetPlayingPlaylist(nullptr)
61 Вызывает OnDemoPlaybackFailedHandle.Reset()
62 Вызывает OnDemoPlaybackFinishedHandle.Reset()
63 Вызывает OnDemoStoppedHandle.Reset()
69 Если (!bIsStartingReplay)
71   Записывает в CurrentReplay значение 0
```

<a id="sym-1339955"></a>

## FReplayPlaylistTracker::Start

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 75 · function

```
bool FReplayPlaylistTracker::Start()
```

AST · строки 75–118

```
78 Если (Playlist.Num() > 0 && CurrentReplay < Playlist.Num())
80   Объявляет — UWorld* World = WorldOverride.Get();
81   Записывает в World значение World ? World : GameInstance->GetWorld()
83   Объявляет — bool bStartedPlayingSuccessfully = false;
85   Объявляет — TGuardValue<bool> GuardStarting(bIsStartingReplay, true);
86   Записывает в bStartedPlayingSuccessfully значение GameInstance->PlayReplay(Playlist[CurrentReplay], World, AdditionalOptions)
89   Если (bStartedPlayingSuccessfully)
91     Объявляет — TSharedRef<ThisClass> This = AsShared();
93     Если (UDemoNetDriver * LocalDemoNetDriver = World->GetDemoNetDriver())
95       Записывает в DemoNetDriver значение LocalDemoNetDriver
97       Записывает в OnDemoPlaybackFailedHandle значение FNetworkReplayDelegates::OnReplayPlaybackFailure.AddSP(AsShared(), &ThisClass::OnDemoPlaybackFailed)
98       Записывает в OnDemoPlaybackFinishedHandle значение FNetworkReplayDelegates::OnReplayPlaybackComplete.AddSP(AsShared() , &ThisClass::OnDemoPlaybackFinished)
99       Записывает в OnDemoStoppedHandle значение FNetworkReplayDelegates::OnReplayRecordingComplete.AddSP(AsShared(), &ThisClass::OnDemoStopped)
101       Вызывает LocalDemoNetDriver->SetPlayingPlaylist(This)
103       Вызывает UE_LOGF(LogDemo, Log, "FReplayPlaylistTracker::Start: Successfully started Replay=%ls, CurrentReplayIdx=%d", *Playlist[CurrentReplay], CurrentReplay)
104       Возвращает true
106     Иначе
108       Вызывает UE_LOGF(LogDemo, Error, "FReplayPlaylistTracker::Start: Unable to retrieve DemoNetDriver, replay may be started, but playlist won't continue")
111   Иначе
113     Вызывает UE_LOGF(LogDemo, Warning, "FReplayPlaylistTracker::Start: Failed to play replay.")
117 Возвращает false
```

<a id="sym-1339956"></a>

## FReplayPlaylistTracker::Restart

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 120 · function

```
bool FReplayPlaylistTracker::Restart()
```

AST · строки 120–124

```
122 Записывает в CurrentReplay значение 0
123 Возвращает Start()
```

<a id="sym-1339957"></a>

## FReplayPlaylistTracker::OnDemoPlaybackFailed

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 126 · function

```
void FReplayPlaylistTracker::OnDemoPlaybackFailed(UWorld * InWorld,const UE::Net::TNetResult<EReplayResult> & Result)
```

AST · строки 126–135

```
128 Объявляет — UWorld* World = WorldOverride.Get();
129 Записывает в World значение World ? World : GameInstance->GetWorld()
131 Если (World == InWorld)
133   Вызывает Quit()
```

<a id="sym-1339958"></a>

## FReplayPlaylistTracker::OnDemoStopped

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 137 · function

```
void FReplayPlaylistTracker::OnDemoStopped(UWorld * InWorld)
```

AST · строки 137–146

```
139 Объявляет — UWorld* World = WorldOverride.Get();
140 Записывает в World значение World ? World : GameInstance->GetWorld()
142 Если (World == InWorld)
144   Вызывает Quit()
```

<a id="sym-1339959"></a>

## FReplayPlaylistTracker::Quit

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 148 · function

```
void FReplayPlaylistTracker::Quit()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает Reset()
```

<a id="sym-1339960"></a>

## FReplayPlaylistTracker::OnDemoPlaybackFinished

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 153 · function

```
void FReplayPlaylistTracker::OnDemoPlaybackFinished(UWorld * InWorld)
```

AST · строки 153–162

```
155 Объявляет — UWorld* World = WorldOverride.Get();
156 Записывает в World значение World ? World : GameInstance->GetWorld()
158 Если (World == InWorld)
160   Вызывает PlayNextReplay()
```

<a id="sym-1339961"></a>

## FReplayPlaylistTracker::PlayNextReplay

Source/Runtime/Engine/Private/Net/ReplayPlaylistTracker.cpp, строка 164 · function

```
void FReplayPlaylistTracker::PlayNextReplay()
```

AST · строки 164–212

```
166 Объявляет — bool bWasSuccesful = false;
167 Если (UGameInstance * LocalGameInstance = GameInstance.Get())
169   Записывает в CurrentReplay значение FMath::Min(Playlist.Num(), CurrentReplay + 1)
171   Если (CurrentReplay < Playlist.Num())
173     Если (PreStartNextReplay.IsBound())
175       Объявляет — FReplayPlaylistUpdatedOptions NewOptions;
176       Вызывает PreStartNextReplay.Execute(*this, NewOptions)
178       Если (NewOptions.NewWorldOverride.IsSet())
180         Вызывает UE_LOGF(LogDemo, Log, "FReplayPlaylistTracker::PlayNextReplay: Updated World Override, NewWorldOverride=%ls, OldWorldOverride=%ls", *GetPathNameSafe(NewOptions.NewWorldOverride.GetValue()), *GetPathNameSafe(WorldOverride.Get()))
184         Записывает в WorldOverride значение NewOptions.NewWorldOverride.GetValue()
186       Если (NewOptions.NewAdditionalOptions.IsSet())
188         Вызывает UE_LOGF(LogDemo, Log, "FReplayPlaylistTracker::PlayNextReplay: Updated AdditionalOptions, NewOptions=[%ls], OldOptions=[%ls]", *FString::Join(NewOptions.NewAdditionalOptions.GetValue(), TEXT(",")), *FString::Join(AdditionalOptions, TEXT(",")))
192         Записывает в AdditionalOptions значение MoveTemp(NewOptions.NewAdditionalOptions.GetValue())
196     Записывает в bWasSuccesful значение Start()
198   Иначе
205     Записывает в bWasSuccesful значение true
208 Если (!bWasSuccesful)
210   Вызывает Quit()
```

<a id="sym-1339962"></a>

## LexToString

Source/Runtime/Engine/Private/Net/ReplayResult.cpp, строка 9 · function

```
const TCHAR * LexToString(EReplayResult Result)
```

AST с фрагментами · строки 9–26

```
11 Объявляет — const TCHAR* ReturnVal = TEXT("::Invalid");
13 Выбор ветви — switch (Result)
15   Вызывает FOREACH_ENUM_EREPLAYRESULT(CASE_EREPLAYRESULT_TO_TEXT_RET)
18 Цикл с условием — while (*ReturnVal != ':')
20   Операция — ReturnVal++
23 Обновляет ReturnVal операцией += с 2
25 Возвращает ReturnVal
```

<a id="sym-1339963"></a>

## UReplicatedObjectInterface::UReplicatedObjectInterface

Source/Runtime/Engine/Private/Net/ReplicatedObjectInterface.cpp, строка 9 · function

```
UReplicatedObjectInterface::UReplicatedObjectInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1339964"></a>

## UNetworkSubsystem::Serialize

Source/Runtime/Engine/Private/Net/Subsystems/NetworkSubsystem.cpp, строка 10 · function

```
void UNetworkSubsystem::Serialize(FArchive & Ar)
```

AST · строки 10–18

```
12 Если (Ar.IsCountingMemory())
14   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UNetworkSubsystem::Serialize")
16   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("GroupsManager", GroupsManager.CountBytes(Ar))
```

<a id="sym-1339965"></a>

## FNetSequenceNumberTest::RunTest

Source/Runtime/Engine/Private/Net/Tests/Util/SequenceNumberTests.cpp, строка 10 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FNetSequenceNumberTest,"Net.Misc.SequenceNumberTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FNetSequenceNumberTest::RunTest(const FString & Parameters)
```

AST · строки 10–176

```
12 Операция — typedef TSequenceNumber<3, uint16> FSequence3;
16 Объявляет — FSequence3 Seq;
17 Вызывает TestEqual(TEXT("SequenceNumbers - Seq() == 0"), 0u, Seq.Get())
22 Объявляет — FSequence3 Seq(8);
23 Вызывает TestEqual(TEXT("SequenceNumbers - Seq(8) == 0"), 0u, Seq.Get())
28 Объявляет — FSequence3 Seq;
29 Операция — Seq++
30 Вызывает TestEqual("SequenceNumbers - Seq()++ == 1", 1, Seq.Get())
35 Объявляет — FSequence3 Seq;
36 Операция — ++Seq
37 Вызывает TestEqual("SequenceNumbers - ++Seq == 1", 1, Seq.Get())
42 Объявляет — FSequence3 Seq(7);
43 Операция — Seq++
44 Вызывает TestEqual("SequenceNumbers - Seq(7) + 1 == 0", 0, Seq.Get())
49 Объявляет — FSequence3 A(2);
50 Объявляет — FSequence3 B(2);
51 Объявляет — FSequence3 C(1);
53 Вызывает TestTrue("SequenceNumbers - operator ==", A == B)
54 Вызывает TestTrue("SequenceNumbers - operator ==", B == A)
55 Вызывает TestTrue("SequenceNumbers - operator !=", A != C)
56 Вызывает TestTrue("SequenceNumbers - operator !=", C != A)
57 Вызывает TestFalse("SequenceNumbers - operator !=", A != B)
62 Объявляет — FSequence3 Zero(0);
63 Объявляет — FSequence3 HalfMinusOne(FSequence3::SeqNumberHalf-1);
64 Объявляет — FSequence3 Half(FSequence3::SeqNumberHalf);
65 Объявляет — FSequence3 MaxSeq(FSequence3::SeqNumberCount - 1);
67 Вызывает TestTrue("SequenceNumbers - operator> HalfMinusOne > Zero", HalfMinusOne > Zero)
68 Вызывает TestTrue("SequenceNumbers - operator> Half > HalfMinusOne", Half > HalfMinusOne)
69 Вызывает TestFalse("SequenceNumbers - operator> Half > Zero", Half > Zero)
71 Вызывает TestFalse("SequenceNumbers - operator> MaxSeq > Zero", MaxSeq > Zero)
72 Вызывает TestTrue("SequenceNumbers - operator> Zero > MaxSeq", Zero > MaxSeq)
77 Объявляет — FSequence3 Zero(0);
78 Объявляет — FSequence3 HalfMinusOne(FSequence3::SeqNumberHalf - 1);
79 Объявляет — FSequence3 Half(FSequence3::SeqNumberHalf);
80 Объявляет — FSequence3 MaxSeq(FSequence3::SeqNumberCount - 1);
82 Вызывает TestTrue("SequenceNumbers - operator> Zero >= Zero", Zero >= Zero)
83 Вызывает TestTrue("SequenceNumbers - operator> MaxSeq >= MaxSeq", MaxSeq >= MaxSeq)
85 Вызывает TestTrue("SequenceNumbers - operator> HalfMinusOne >= Zero", HalfMinusOne >= Zero)
86 Вызывает TestTrue("SequenceNumbers - operator> Half >= HalfMinusOne", Half >= HalfMinusOne)
87 Вызывает TestFalse("SequenceNumbers - operator> Half >= Zero", Half >= Zero)
89 Вызывает TestFalse("SequenceNumbers - operator> MaxSeq >= Zero", MaxSeq >= Zero)
90 Вызывает TestTrue("SequenceNumbers - operator> Zero >= MaxSeq", Zero >= MaxSeq)
95 Объявляет — FSequence3 Zero(0);
96 Объявляет — FSequence3 HalfMinusOne(FSequence3::SeqNumberHalf - 1);
97 Объявляет — FSequence3 Half(FSequence3::SeqNumberHalf);
98 Объявляет — FSequence3 MaxSeq(FSequence3::SeqNumberCount - 1);
100 Вызывает TestFalse("SequenceNumbers - operator> HalfMinusOne < Zero", HalfMinusOne < Zero)
101 Вызывает TestFalse("SequenceNumbers - operator> Half < HalfMinusOne", Half < HalfMinusOne)
102 Вызывает TestTrue("SequenceNumbers - operator> Half < Zero", Half < Zero)
104 Вызывает TestTrue("SequenceNumbers - operator> MaxSeq < Zero", MaxSeq < Zero)
105 Вызывает TestFalse("SequenceNumbers - operator> Zero < MaxSeq", Zero < MaxSeq)
110 Объявляет — FSequence3 Zero(0);
111 Объявляет — FSequence3 HalfMinusOne(FSequence3::SeqNumberHalf - 1);
112 Объявляет — FSequence3 Half(FSequence3::SeqNumberHalf);
113 Объявляет — FSequence3 MaxSeq(FSequence3::SeqNumberCount - 1);
115 Вызывает TestTrue("SequenceNumbers - operator> Zero <= Zero", Zero <= Zero)
116 Вызывает TestTrue("SequenceNumbers - operator> MaxSeq <= MaxSeq", MaxSeq <= MaxSeq)
118 Вызывает TestFalse("SequenceNumbers - operator> HalfMinusOne < Zero", HalfMinusOne < Zero)
119 Вызывает TestFalse("SequenceNumbers - operator> Half < HalfMinusOne", Half < HalfMinusOne)
120 Вызывает TestTrue("SequenceNumbers - operator> Half < Zero", Half < Zero)
122 Вызывает TestTrue("SequenceNumbers - operator> MaxSeq < Zero", MaxSeq < Zero)
123 Вызывает TestFalse("SequenceNumbers - operator> Zero < MaxSeq", Zero < MaxSeq)
128 Объявляет — FSequence3 Seq(5);
129 Объявляет — FSequence3 Result(Seq + FSequence3(3));
131 Вызывает TestEqual("SequenceNumbers - Seq(5) + 3 == 0", 0, Result.Get())
136 Объявляет — FSequence3 Seq(5);
137 Объявляет — FSequence3 Result(Seq - FSequence3(7));
139 Вызывает TestEqual("SequenceNumbers - Seq(5) - 7 == 6", 6, Result.Get())
145 Цикл — for (int32 I = 0; I < FSequence3::SeqNumberCount; ++I)
147   Объявляет — FSequence3 Seq(I);
148   Объявляет — FSequence3 Ref(I);
150   Цикл — for (int32 U = 0; U < FSequence3::SeqNumberCount; ++U)
152     Объявляет — FSequence3::DifferenceT Diff = FSequence3::Diff(Seq, Ref);
154     Если (U < FSequence3::SeqNumberHalf)
156       Если (!(Diff == U))
158         Вызывает TestTrue(TEXT("SequenceNumbers - Expected Diff "), Diff == U)
161     Иначе
163       Если (!(Diff == (U - FSequence3::SeqNumberCount)))
165         Вызывает TestTrue(TEXT("SequenceNumbers - Expected Diff"), Diff == (U - FSequence3::SeqNumberCount))
168     Операция — ++Seq
172 Вызывает check(!HasAnyErrors())
175 Возвращает true
```

<a id="sym-1339966"></a>

## FNetworkCongestionControl::FNetworkCongestionControl

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 8 · function

```
FNetworkCongestionControl::FNetworkCongestionControl(double ConfiguredNetSpeed,uint32 MaxPackets)
```

AST · строки 8–13

```
8 Инициализирует — : Analyzer(this), MinRTT(10), NetSpeed(ConfiguredNetSpeed), MaxPacketsAllowedInFlight(MaxPackets)
13 Пустое тело функции.
```

<a id="sym-1339967"></a>

## FNetworkCongestionControl::UpdateMinRTT

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 15 · function

```
void FNetworkCongestionControl::UpdateMinRTT(double Timestamp)
```

AST · строки 15–26

```
17 Объявляет — double LatestRTT = Analyzer.GetLatestRTT();
18 Если (LatestRTT <= MinRTT)
20   Записывает в MinRTT значение LatestRTT
22 Иначе
24   Записывает в MinRTT значение 0.9 * MinRTT + 0.1 * LatestRTT
```

<a id="sym-1339968"></a>

## FNetworkCongestionControl::GetMinRTT

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 28 · function

```
double FNetworkCongestionControl::GetMinRTT() const
```

AST · строки 28–31

```
30 Возвращает MinRTT
```

<a id="sym-1339969"></a>

## FNetworkCongestionControl::OnAck

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 33 · function

```
void FNetworkCongestionControl::OnAck(const FAckSample & AckSample)
```

AST · строки 33–37

```
35 Вызывает Analyzer.OnAck(AckSample)
36 Вызывает UpdateMinRTT(AckSample.Timestamp)
```

<a id="sym-1339970"></a>

## FNetworkCongestionControl::IsReadyToSend

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 39 · function

```
bool FNetworkCongestionControl::IsReadyToSend(double Timestamp) const
```

AST с фрагментами · строки 39–56

```
41 Объявляет — uint32 BytesInFlight = Analyzer.GetBytesInFlight();
42 Объявляет — uint32 PacketsInFlight = Analyzer.GetPacketsInFlight();
43 Объявляет — double CongestionWindow = GetCongestionWindow();
44 Если (BytesInFlight >= CongestionWindow || PacketsInFlight >= MaxPacketsAllowedInFlight)
46   Вызывает UE_LOG(LogNetTraffic, Verbose, TEXT("%" UINT64_FMT ": Not ready to send, BytesInFlight: %d, PacketsInFlight: %d, CongestionWindow: %f, MinRTT: %f"), GFrameCounter, BytesInFlight, PacketsInFlight, CongestionWindow, GetMinRTT())
49   Возвращает false
52 Вызывает UE_LOGF(LogNetTraffic, VeryVerbose, "BytesInFlight: %d, PacketsInFlight: %d, CongestionWindow: %f, MinRTT: %f", BytesInFlight, PacketsInFlight, CongestionWindow, GetMinRTT())
55 Возвращает true
```

<a id="sym-1339971"></a>

## FNetworkCongestionControl::OnSend

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 58 · function

```
void FNetworkCongestionControl::OnSend(const FSeqSample & SeqSample)
```

Передаёт управление Analyzer.OnSend с аргументами SeqSample. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Analyzer.OnSend(SeqSample)
```

<a id="sym-1339972"></a>

## FNetworkCongestionControl::GetCongestionWindow

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 63 · function

```
double FNetworkCongestionControl::GetCongestionWindow() const
```

AST · строки 63–66

```
65 Возвращает GetMinRTT() * NetSpeed
```

<a id="sym-1339973"></a>

## FNetworkTrafficAnalyzer::FNetworkTrafficAnalyzer

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 68 · function

```
FNetworkTrafficAnalyzer::FNetworkTrafficAnalyzer(FNetworkCongestionControl * InTrafficControlModule)
```

AST · строки 68–77

```
68 Инициализирует — : TrafficControlModule(InTrafficControlModule), OutPacketRecords(8), LatestUplinkBandwidth(0), LatestRTT(0), OutSeq(0), OutAckedSeq(0), BytesInFlight(0), bInitialized(false)
77 Пустое тело функции.
```

<a id="sym-1339974"></a>

## FNetworkTrafficAnalyzer::OnSend

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 79 · function

```
void FNetworkTrafficAnalyzer::OnSend(const FSeqSample & SeqSample)
```

AST · строки 79–108

```
81 Объявляет — SeqT Seq(SeqSample.Seq);
83 Если (!bInitialized || (Seq == OutSeq + SeqT(1)))
85   Записывает в OutSeq значение SeqT(Seq)
88   Если (!bInitialized)
90     Записывает в OutAckedSeq значение OutSeq - SeqT(1)
93   Записывает в bInitialized значение true
94   Вызывает check(OutSeq != OutAckedSeq)
96 Иначе
98   Вызывает UE_LOGF(LogNet, Error, "Sending out of order packet, expected: %d, actual: %d", (OutSeq + SeqT(1)).Get(), Seq.Get())
99   Завершает вызов без значения
102 Обновляет BytesInFlight операцией += с SeqSample.PacketSize
103 Вызывает OutPacketRecords.Enqueue(SeqSample)
105 Вызывает UE_LOGF(LogNet, VeryVerbose, "FNetworkTrafficAnalyzer::OnSend, BytesInFlight: %d, " "PacketsInFlight: %d, OutSeq: %d, OutAckedSeq: %d", BytesInFlight, GetPacketsInFlight(), OutSeq.Get(), OutAckedSeq.Get())
```

<a id="sym-1339975"></a>

## FNetworkTrafficAnalyzer::OnAck

Source/Runtime/Engine/Private/Net/TrafficControl.cpp, строка 110 · function

```
void FNetworkTrafficAnalyzer::OnAck(const FAckSample & AckSample)
```

AST · строки 110–149

```
112 Объявляет — SeqT Ack(AckSample.Ack);
114 Объявляет — int32 AckNum = SeqT::Diff(Ack, OutAckedSeq);
115 Если (AckNum <= 0)
117   Завершает вызов без значения
120 Вызывает UE_LOGF(LogNet, VeryVerbose, "FNetworkTrafficAnalyzer::OnAck, Ack: %d, AckNum: %d", Ack.Get(), AckNum)
123 Вызывает check((OutAckedSeq + SeqT(1)) == SeqT(OutPacketRecords.Peek().Seq))
126 Цикл — for (int i = 1; i < AckNum; ++i)
128   Объявляет — const FSeqSample& PacketRecord = OutPacketRecords.Peek();
129   Обновляет BytesInFlight операцией -= с PacketRecord.PacketSize
130   Вызывает OutPacketRecords.Pop()
134 Объявляет — const FSeqSample& PacketRecord = OutPacketRecords.Peek();
135 Вызывает check(Ack == SeqT(PacketRecord.Seq))
136 Обновляет BytesInFlight операцией -= с PacketRecord.PacketSize
137 Записывает в LatestRTT значение AckSample.Timestamp - PacketRecord.Timestamp
138 Если (LatestRTT > 0)
140   Записывает в LatestUplinkBandwidth значение PacketRecord.PacketSize / LatestRTT
142 Вызывает OutPacketRecords.Pop()
144 Записывает в OutAckedSeq значение Ack
146 Вызывает UE_LOGF(LogNet, VeryVerbose, "FNetworkTrafficAnalyzer::OnAck, BytesInFlight: %d, " "PacketsInFlight: %d, LatestRTT: %f, LatestUplinkBandwidth: %f, OutSeq: %d, OutAckedSeq: %d", BytesInFlight, GetPacketsInFlight(), LatestRTT, LatestUplinkBandwidth, OutSeq.Get(), OutAckedSeq.Get())
```

<a id="sym-1339976"></a>

## NetConnectionHelper::HasDisabledBandwidthThrottling

Source/Runtime/Engine/Private/NetConnection.cpp, строка 139 · function

```
bool NetConnectionHelper::HasDisabledBandwidthThrottling()
```

AST · строки 139–142

```
141 Возвращает CVarDisableBandwithThrottling.GetValueOnAnyThread() > 0
```

<a id="sym-1339977"></a>

## UE::Net::Connection::Private::ValidateLevelVisibility

Source/Runtime/Engine/Private/NetConnection.cpp, строка 156 · function

```
const FValidateLevelVisibilityResult UE::Net::Connection::Private::ValidateLevelVisibility(UWorld * World,const FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

AST · строки 156–205

```
158 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Net_ValidateLevelVisibility)
165 Объявляет — FValidateLevelVisibilityResult Result;
167 Объявляет — auto FindStreamingLevel = [World, &Result](FName InPackageName) { FString PackageNameStr = InPackageName.ToString(); Result.Package = FindPackage(nullptr, *PackageNameStr); #if WITH_EDITOR if (Result.Package && Result.Package->IsDynamicPIEPackagePending()) { // Package is a dynamic PIE package with pending external objects still loading, mimic same behavior as if it was AsyncLoad Result.Package = nullptr; } #endif Result.Linker = FLinkerLoad::FindExistingLinkerForPackage(Result.Package); Result.StreamingLevel = FLevelUtils::FindStreamingLevel(World, InPackageName); Result.bLevelExists = (Result.Linker != nullptr) || (Result.StreamingLevel != nullptr); if (!Result.bLevelExists) { Result.bLevelExists = FLevelUtils::IsValidStreamingLevel(World, *PackageNameStr); } };
189 Вызывает FindStreamingLevel(LevelVisibility.PackageName)
191 Если (!Result.bLevelExists)
193   Записывает в Result.bLevelExists значение (!FPackageName::IsMemoryPackage(LevelVisibility.PackageName.ToString()) && FPackageName::DoesPackageExist(LevelVisibility.FileName.ToString()))
199 Если (!Result.bLevelExists && (!LevelVisibility.CookPackageName.IsNone() && LevelVisibility.CookPackageName != LevelVisibility.PackageName))
201   Вызывает FindStreamingLevel(LevelVisibility.CookPackageName)
204 Возвращает Result
```

<a id="sym-1339978"></a>

## UE::Net::Connection::Private::ValidateLevelVisibility::__anonee9d9c4f0102

Source/Runtime/Engine/Private/NetConnection.cpp, строка 168 · function

```
UE::Net::Connection::Private::ValidateLevelVisibility::__anonee9d9c4f0102(FName InPackageName)
```

Лямбда AST · строки 168–187

```
167 Захват лямбды — [World, &Result]
169 Объявляет — FString PackageNameStr = InPackageName.ToString();
170 Записывает в Result.Package значение FindPackage(nullptr, *PackageNameStr)
171 Ветка препроцессора — #if WITH_EDITOR
172   Если (Result.Package && Result.Package->IsDynamicPIEPackagePending())
175     Записывает в Result.Package значение nullptr
178 Записывает в Result.Linker значение FLinkerLoad::FindExistingLinkerForPackage(Result.Package)
180 Записывает в Result.StreamingLevel значение FLevelUtils::FindStreamingLevel(World, InPackageName)
181 Записывает в Result.bLevelExists значение (Result.Linker != nullptr) || (Result.StreamingLevel != nullptr)
183 Если (!Result.bLevelExists)
185   Записывает в Result.bLevelExists значение FLevelUtils::IsValidStreamingLevel(World, *PackageNameStr)
```

<a id="sym-1339979"></a>

## UE::Net::Connection::Private::GetClockTimeMilliseconds

Source/Runtime/Engine/Private/NetConnection.cpp, строка 220 · function

```
int32 UE::Net::Connection::Private::GetClockTimeMilliseconds(double ClockTimeInSeconds)
```

AST · строки 220–223

```
222 Возвращает FMath::TruncToInt((ClockTimeInSeconds - FMath::FloorToDouble(ClockTimeInSeconds)) * 1000.0)
```

<a id="sym-1339980"></a>

## UE::Net::Connection::Private::Add_DetectOverflow_Clamp

Source/Runtime/Engine/Private/NetConnection.cpp, строка 227 · function

```
bool UE::Net::Connection::Private::Add_DetectOverflow_Clamp(int64 Original,int64 Change,int32 & Result)
```

AST · строки 227–245

```
229 Объявляет — const int64 Result64 = Original + Change;
231 Если (Result64 > std::numeric_limits<int32>::max())
233   Записывает в Result значение std::numeric_limits<int32>::max()
234   Возвращает true
237 Если (Result64 < std::numeric_limits<int32>::min())
239   Записывает в Result значение std::numeric_limits<int32>::min()
240   Возвращает true
243 Записывает в Result значение static_cast<int32>(Result64)
244 Возвращает false
```

<a id="sym-1339981"></a>

## UE::Net::Connection::Private::TrackFlushedSubObject

Source/Runtime/Engine/Private/NetConnection.cpp, строка 263 · function

```
void UE::Net::Connection::Private::TrackFlushedSubObject(FDormantObjectMap & InOutFlushedGuids,UObject * FlushedObject,const TSharedPtr<FNetGUIDCache> & GuidCache)
```

AST · строки 263–275

```
265 Если (Connection::Private::bTrackFlushedDormantObjects)
269   Объявляет — FNetworkGUID ObjectNetGUID = GuidCache->GetNetGUID(FlushedObject);
270   Если (ObjectNetGUID.IsValid())
272     Вызывает InOutFlushedGuids.Add(ObjectNetGUID, FlushedObject)
```

<a id="sym-1339982"></a>

## UE::Net::Connection::Private::FlushDormancyForSubObjects

Source/Runtime/Engine/Private/NetConnection.cpp, строка 278 · function

```
void UE::Net::Connection::Private::FlushDormancyForSubObjects(UNetConnection * Connection,AActor * Actor,const UE::Net::FSubObjectRegistry & SubObjects,FDormantObjectMap & InOutFlushedGuids,const TStaticBitArray<COND_Max> & ConditionMap,const FNetConditionGroupManager * NetConditionGroupManager)
```

AST · строки 278–296

```
280 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NetConnection_FlushDormancyForSubObjects)
282 Перебор — for (const FSubObjectRegistry::FEntry& SubObjectInfo : SubObjects.GetRegistryList())
284   Объявляет — UObject* SubObject = SubObjectInfo.GetSubObject();
285   Если (ensureMsgf(IsValid(SubObject), TEXT("Found invalid subobject (%s) registered in %s"), *GetNameSafe(SubObject), *Actor->GetName()))
287     Если (!bEnableFlushDormantSubObjectsCheckConditions || !NetConditionGroupManager || UActorChannel::CanSubObjectReplicateToClient(Connection->PlayerController, SubObjectInfo.NetCondition, SubObjectInfo.Key, ConditionMap, *NetConditionGroupManager))
291       Вызывает Connection->FlushDormancyForObject(Actor, SubObject)
292       Вызывает TrackFlushedSubObject(InOutFlushedGuids, SubObject, Connection->Driver->GetNetGuidCache())
```

<a id="sym-1339983"></a>

## FChannelRecordImpl::PushPacketId

Source/Runtime/Engine/Private/NetConnection.cpp, строка 304 · prototype

```
void FChannelRecordImpl::PushPacketId(FWrittenChannelsRecord & WrittenChannelsRecord,int32 PacketId)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340170)

Комментарий исходника

```
Push ChannelRecordEntry for packet if PacketID differs from last PacketId
```

<a id="sym-1339984"></a>

## FChannelRecordImpl::PushChannelRecord

Source/Runtime/Engine/Private/NetConnection.cpp, строка 307 · prototype

```
void FChannelRecordImpl::PushChannelRecord(FWrittenChannelsRecord & WrittenChannelsRecord,int32 PacketId,int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340171)

Комментарий исходника

```
Return the milliseconds of a ClockTime
Ex: 3.45 seconds => 450 milliseconds
/
int32 GetClockTimeMilliseconds(double ClockTimeInSeconds)
{
return FMath::TruncToInt((ClockTimeInSeconds - FMath::FloorToDouble(ClockTimeInSeconds)) * 1000.0);
}

// Attempts to add two values while detecting and preventing 32-bit signed integer overflow and underflow, used for QueuedBits.
// Returns true if an overflow would have occurred, false if not.
bool Add_DetectOverflow_Clamp(int64 Original, int64 Change, int32& Result)
{
const int64 Result64 = Original + Change;

if (Result64 > std::numeric_limits<int32>::max())
{
Result = std::numeric_limits<int32>::max();
return true;
}

if (Result64 < std::numeric_limits<int32>::min())
{
Result = std::numeric_limits<int32>::min();
return true;
}

Result = static_cast<int32>(Result64);
return false;
}

bool bGracefulCloseEnabled = true;
FAutoConsoleVariableRef CVarNetGracefulCloseEnabled(TEXT("net.GracefulCloseEnabled"), bGracefulCloseEnabled, TEXT("If enabled, connections will wait for reliable bunches to be acked before cleaning up."));

int32 bTrackFlushedDormantObjects = true;
FAutoConsoleVariableRef CVarNetTrackFlushedDormantObjects(TEXT("net.TrackFlushedDormantObjects"), bTrackFlushedDormantObjects, TEXT("If enabled, track dormant subobjects when dormancy is flushed, so they can be properly deleted if destroyed prior to the next ReplicateActor."));

int32 bEnableFlushDormantSubObjects = true;
FAutoConsoleVariableRef CVarNetFlushDormantSubObjects(TEXT("net.EnableFlushDormantSubObjects"), bEnableFlushDormantSubObjects, TEXT("If enabled, FlushNetDormancy will flush replicated subobjects in addition to replicated components. Only applies to objects using the replicated subobject list."));

int32 bEnableFlushDormantSubObjectsCheckConditions = true;
FAutoConsoleVariableRef CVarNetFlushDormantSubObjectsCheckConditions(TEXT("net.EnableFlushDormantSubObjectsCheckConditions"), bEnableFlushDormantSubObjectsCheckConditions, TEXT("If enabled, when net.EnableFlushDormantSubObjects is also true a dormancy flush will also check replicated subobject conditions"));

int32 bFlushDormancyUseDefaultStateForUnloadedLevels = true;
FAutoConsoleVariableRef CVarFlushDormancyUseDefaultStateForUnloadedLevels(TEXT("net.FlushDormancyUseDefaultStateForUnloadedLevels"), bFlushDormancyUseDefaultStateForUnloadedLevels, TEXT("If enabled, dormancy flushing will init replicators with default object state if the client doesn't have the actor's level loaded."));

// Tracking for dormancy-flushed subobjects for correct deletion, see UE-77163
void TrackFlushedSubObject(FDormantObjectMap& InOutFlushedGuids, UObject* FlushedObject, const TSharedPtr<FNetGUIDCache>& GuidCache)
{
if (Connection::Private::bTrackFlushedDormantObjects)
{
// Searching for the guid because the value on the replicator built in FlushDormancyForObject can be invalid until the next replication
// We can then safely ignore any object that still has no guid, since it won't have ever been replicated
FNetworkGUID ObjectNetGUID = GuidCache->GetNetGUID(FlushedObject);
if (ObjectNetGUID.IsValid())
{
InOutFlushedGuids.Add(ObjectNetGUID, FlushedObject);
}
}
}

// Flushes dormancy for registered subobjects of either an actor or component
void FlushDormancyForSubObjects(UNetConnection* Connection, AActor* Actor, const UE::Net::FSubObjectRegistry& SubObjects, FDormantObjectMap& InOutFlushedGuids, const TStaticBitArray<COND_Max>& ConditionMap, const FNetConditionGroupManager* NetConditionGroupManager)
{
QUICK_SCOPE_CYCLE_COUNTER(STAT_NetConnection_FlushDormancyForSubObjects);

for (const FSubObjectRegistry::FEntry& SubObjectInfo : SubObjects.GetRegistryList())
{
UObject* SubObject = SubObjectInfo.GetSubObject();
if (ensureMsgf(IsValid(SubObject), TEXT("Found invalid subobject (%s) registered in %s"), *GetNameSafe(SubObject), *Actor->GetName()))
{
if (!bEnableFlushDormantSubObjectsCheckConditions ||
!NetConditionGroupManager ||
UActorChannel::CanSubObjectReplicateToClient(Connection->PlayerController, SubObjectInfo.NetCondition, SubObjectInfo.Key, ConditionMap, *NetConditionGroupManager))
{
Connection->FlushDormancyForObject(Actor, SubObject);
TrackFlushedSubObject(InOutFlushedGuids, SubObject, Connection->Driver->GetNetGuidCache());
}
}
}
}
}

// ChannelRecord Implementation
namespace FChannelRecordImpl
{

// Push ChannelRecordEntry for packet if PacketID differs from last PacketId
static void PushPacketId(FWrittenChannelsRecord& WrittenChannelsRecord, int32 PacketId);

// Push written ChannelIndex to WrittenChanneRecord, Push new packetId if PackedIdDiffers from Last pushed entry
```

<a id="sym-1339985"></a>

## FChannelRecordImpl::HasChannelRecordsToConsumeForPacket

Source/Runtime/Engine/Private/NetConnection.cpp, строка 309 · prototype

```
bool FChannelRecordImpl::HasChannelRecordsToConsumeForPacket(const FWrittenChannelsRecord & WrittenChannelsRecord,int32 PacketId)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340173)

<a id="sym-1339986"></a>

## FChannelRecordImpl::ConsumeChannelRecordsForPacket

Source/Runtime/Engine/Private/NetConnection.cpp, строка 313 · prototype

```
void FChannelRecordImpl::ConsumeChannelRecordsForPacket(FWrittenChannelsRecord & WrittenChannelsRecord,int32 PacketId,Functor && Func)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340174)

Комментарий исходника

```
Consume all FChannelRecordEntries for the given PacketId and execute a function with the signature (void*)(int32 PacketId, uint32 Channelndex) for each entry
```

<a id="sym-1339987"></a>

## FChannelRecordImpl::ConsumeAllChannelRecords

Source/Runtime/Engine/Private/NetConnection.cpp, строка 317 · prototype

```
void FChannelRecordImpl::ConsumeAllChannelRecords(FWrittenChannelsRecord & WrittenChannelsRecord,Functor && Func)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340175)

Комментарий исходника

```
Consume all FChannelRecordEntries and execute a function with the signature (void*)(uint32 Channelndex) each entry
```

<a id="sym-1339988"></a>

## FChannelRecordImpl::CountBytes

Source/Runtime/Engine/Private/NetConnection.cpp, строка 320 · prototype

```
SIZE_T FChannelRecordImpl::CountBytes(FWrittenChannelsRecord & WrittenChannelsRecord)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340172)

Комментарий исходника

```
Returns allocated size of the record
```

<a id="sym-1339989"></a>

## UNetConnection::UNetConnection

Source/Runtime/Engine/Private/NetConnection.cpp, строка 339 · function

```
UNetConnection::UNetConnection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 339–427

```
340 Инициализирует — : UPlayer(ObjectInitializer) , Driver ( nullptr ) , PackageMapClass ( UPackageMapClient::StaticClass() ) , PackageMap ( nullptr ) , ViewTarget ( nullptr ) , OwningActor ( nullptr ) , MaxPacket ( 0 ) , bInternalAck ( false ) , bReplay ( false ) , bForceInitialDirty ( false ) , bUnlimitedBunchSizeAllowed ( false ) , RemoteAddr ( nullptr ) , MaxPacketHandlerBits ( 0 ) , State ( USOCK_Invalid ) , Handler() , StatelessConnectComponent() , PacketOverhead ( 0 ) PRAGMA_DISABLE_DEPRECATION_WARNINGS , ResponseId ( 0 ) // variable is unused and will be deleted PRAGMA_ENABLE_DEPRECATION_WARNINGS , QueuedBits ( 0 ) , TickCount ( 0 ) , LastProcessedFrame ( 0 ) , LastOSReceiveTime () , bIsOSReceiveTimeLocal(false) , PreviousJitterTimeDelta(0) , PreviousPacketSendTimeInS(0.0) , AllowMerge ( false ) , TimeSensitive ( false ) , LastOutBunch ( nullptr ) , SendBunchHeader ( MAX_BUNCH_HEADER_BITS ) , StatPeriod ( 1.f ) , AvgLag ( 0 ) , LagAcc ( 0 ) , LagCount ( 0 ) , LastTime ( 0 ) , FrameTime ( 0 ) , CumulativeTime ( 0 ) , AverageFrameTime ( 0 ) , CountedFrames ( 0 ) , InBytes ( 0 ) , OutBytes ( 0 ) , InTotalBytes ( 0 ) , OutTotalBytes ( 0 ) , InPackets ( 0 ) , OutPackets ( 0 ) , InTotalPackets ( 0 ) , OutTotalPackets ( 0 ) , InBytesPerSecond ( 0 ) , OutBytesPerSecond ( 0 ) , InPacketsPerSecond ( 0 ) , OutPacketsPerSecond ( 0 ) , InTotalPacketsLost ( 0 ) , OutTotalPacketsLost ( 0 ) , OutTotalAcks ( 0 ) , StatPeriodCount ( 0 ) , AverageJitterInMS (0.0f) , AnalyticsVars () , NetAnalyticsData () , SendBuffer ( 0 ) , InPacketId ( -1 ) , OutPacketId ( 0 ) // must be initialized as OutAckPacketId + 1 so loss of first packet can be detected , OutAckPacketId ( -1 ) , bLastHasServerFrameTime( false ) , DefaultMaxChannelSize(32767) , InitOutReliable ( 0 ) , InitInReliable ( 0 ) , PackageVersionUE( GPackageFileUEVersion ) , PackageVersionLicenseeUE( GPackageFileLicenseeUEVersion ) , ResendAllDataState( EResendAllDataState::None ) #if !UE_BUILD_SHIPPING , ReceivedRawPacketDel() #endif , PlayerOnlinePlatformName( NAME_None ) , ClientWorldPackageName( NAME_None ) , LastNotifiedPacketId( -1 ) , OutTotalNotifiedPackets(0) , HasDirtyAcks(0u) , bHasWarnedAboutChannelLimit(false) , bConnectionPendingCloseDueToSocketSendFailure(false) , PacketOrderCache() , PacketOrderCacheStartIdx(0) , PacketOrderCacheCount(0) , bFlushingPacketOrderCache(false)
426 Записывает в NetworkCustomVersions значение FNetworkVersion::GetNetworkCustomVersions()
```

<a id="sym-1339990"></a>

## UNetConnection::UNetConnection

Source/Runtime/Engine/Private/NetConnection.cpp, строка 429 · function

```
UNetConnection::UNetConnection(FVTableHelper & Helper)
```

AST · строки 429–432

```
430 Инициализирует — : Super(Helper)
431 Пустое тело функции.
```

<a id="sym-1339991"></a>

## UNetConnection::~UNetConnection

Source/Runtime/Engine/Private/NetConnection.cpp, строка 435 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UNetConnection::~UNetConnection()
```

Явное объявление · строки 435–435

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1339992"></a>

## UNetConnection::InitChannelData

Source/Runtime/Engine/Private/NetConnection.cpp, строка 438 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UNetConnection::InitChannelData()
```

AST · строки 438–476

```
440 Вызывает LLM_SCOPE_BYTAG(NetConnection)
442 Если (!ensureMsgf(Channels.Num() == 0, TEXT("InitChannelData: Already initialized!")))
444   Завершает вызов без значения
447 Вызывает check(Driver)
448 Вызывает check(!HasAnyFlags(EObjectFlags::RF_ClassDefaultObject | EObjectFlags::RF_ArchetypeObject))
450 Объявляет — int32 ChannelSize = CVarMaxChannelSize.GetValueOnAnyThread();
451 Если (ChannelSize <= 0)
454   Записывает в ChannelSize значение DefaultMaxChannelSize
457   Объявляет — const int32 MaxChannelsOverride = Driver->GetMaxChannelsOverride();
458   Если (MaxChannelsOverride > 0)
460     Записывает в ChannelSize значение MaxChannelsOverride
464 Вызывает UE_LOGF(LogNet, Log, "%ls setting maximum channels to: %d", *GetNameSafe(this), ChannelSize)
466 Вызывает Channels.AddDefaulted(ChannelSize)
467 Вызывает OutReliable.AddDefaulted(ChannelSize)
468 Вызывает InReliable.AddDefaulted(ChannelSize)
470 Если (!IsInternalAck())
472   Вызывает PendingOutRec.AddDefaulted(ChannelSize)
475 Вызывает PacketNotify.Init(InPacketId, OutPacketId)
```

<a id="sym-1339993"></a>

## UNetConnection::InitBase

Source/Runtime/Engine/Private/NetConnection.cpp, строка 488 · function

```
void UNetConnection::InitBase(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST с фрагментами · строки 488–661

```
490 Объявляет — using namespace UE::Net;
493 Вызывает check(InMaxPacket <= MAX_PACKET_SIZE)
496 Записывает в Driver значение InDriver
498 Вызывает InitChannelData()
501 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
502   Записывает в NetTraceId значение Driver->GetNetTraceId()
505 Вызывает SetConnectionHandle(UE::Net::FConnectionHandle(InDriver->AllocateConnectionId()))
507 Объявляет — const double DriverElapsedTime = Driver->GetElapsedTime();
510 Записывает в StatUpdateTime значение DriverElapsedTime
511 Записывает в LastReceiveTime значение DriverElapsedTime
512 Записывает в LastReceiveRealtime значение 0.0
513 Записывает в LastGoodPacketRealtime значение 0.0
514 Записывает в LastTime значение 0.0
515 Записывает в LastSendTime значение DriverElapsedTime
516 Записывает в LastTickTime значение DriverElapsedTime
517 Записывает в LastRecvAckTimestamp значение DriverElapsedTime
518 Записывает в ConnectTimestamp значение DriverElapsedTime
521 Объявляет — TSharedPtr<FNetAnalyticsAggregator>& AnalyticsAggregator = Driver->AnalyticsAggregator;
522 Объявляет — const bool bIsReplay = IsReplay();
523 Объявляет — const bool bIsServer = Driver->IsServer();
525 Если (AnalyticsAggregator.IsValid() && !bIsReplay)
527   Объявляет — const TCHAR* AnalyticsDataName = (bIsServer ? TEXT("Core.ServerNetConn") : TEXT("Core.ClientNetConn"));
529   Записывает в NetAnalyticsData значение REGISTER_NET_ANALYTICS(AnalyticsAggregator, FNetConnAnalyticsData, AnalyticsDataName)
532 Вызывает NetConnectionHistogram.InitHitchTracking()
535 Вызывает SetConnectionState(InState)
537 Записывает в URL значение InURL
540 Записывает в MaxPacket значение InMaxPacket
541 Записывает в PacketOverhead значение InPacketOverhead
543 Вызывает check(MaxPacket > 0 && PacketOverhead > 0)
545 Записывает в bLoggedFlushNetQueuedBitsOverflow значение false
548 Вызывает Handler.Reset()
550 Вызывает InitHandler()
552 Записывает в FaultRecovery значение MakeUnique<FNetConnectionFaultRecovery>()
554 Вызывает FaultRecovery->InitDefaults((Driver != nullptr ? Driver->GetNetDriverDefinition().ToString() : TEXT("")), this)
556 Если (CVarLogUnhandledFaults.GetValueOnAnyThread() != 0)
558   Вызывает FaultRecovery->FaultManager.SetUnhandledResultCallback([](FNetResult&& InResult) { static TArray<uint32> LoggedResults; const int32 LogVal = CVarLogUnhandledFaults.GetValueOnAnyThread(); const bool bUniqueLog = LogVal == 1; const bool bAlwaysLog = LogVal == 2; const uint32 ResultHash = GetTypeHash(InResult); if (bAlwaysLog || (bUniqueLog && !LoggedResults.Contains(ResultHash))) { if (bUniqueLog) { LoggedResults.AddUnique(ResultHash); } UE_LOGF(LogNet, Warning, "NetConnection FaultManager: Unhandled fault: %ls", ToCStr(InResult.DynamicToString(ENetResultString::WithChain))); } return EHandleNetResult::NotHandled; })
582 Ветка препроцессора — #if DO_ENABLE_NET_TEST
584   Вызывает UpdatePacketSimulationSettings()
588 Записывает в CurrentNetSpeed значение URL.HasOption(TEXT("LAN")) ? GetDefault<UPlayer>()->ConfiguredLanSpeed : GetDefault<UPlayer>()->ConfiguredInternetSpeed
590 Если ( CurrentNetSpeed == 0 )
592   Записывает в CurrentNetSpeed значение 2600
594 Иначе
596   Записывает в CurrentNetSpeed значение FMath::Max<int32>(CurrentNetSpeed, 1800)
600 Если (Driver->GetNetTokenStore())
602   Вызывает Driver->GetNetTokenStore()->InitRemoteNetTokenStoreState(GetConnectionHandle().GetParentConnectionId())
606 Объявляет — UPackageMapClient* PackageMapClient = NewObject<UPackageMapClient>(this, PackageMapClass);
608 Если (ensure(PackageMapClient != nullptr))
611   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PackageMapClient->Initialize(this, Driver->GuidCache);
613   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PackageMap = PackageMapClient;
617 Если (bIsServer && !bIsReplay)
619   Объявляет — TSharedPtr<FRPCDoSAnalyticsSenderImpl> RPCDoSAnalyticsSender = MakeShared<FRPCDoSAnalyticsSenderImpl>();
621   Вызывает RPCDoSAnalyticsSender->Init( [WorldPtr = TWeakObjectPtr<UWorld>(InDriver->GetWorld())]() -> UWorld* { return WorldPtr.IsValid() ? WorldPtr.Get() : nullptr; })
627   Записывает в RPCDoS значение MakeUnique<FRPCDoSDetection>()
629   Вызывает RPCDoS->Init(Driver->GetNetDriverDefinition(), AnalyticsAggregator, RPCDoSAnalyticsSender, [this]() -> FString { return LowLevelGetRemoteAddress(true); }, [this]() -> FString { APlayerState* PS = PlayerController != nullptr ? PlayerController->PlayerState : nullptr; return PS != nullptr ? PS->GetUniqueId().ToString() : TEXT(""); }, [this]() { Close(ENetCloseResult::RPCDoS); })
646 Записывает в NetPing значение FNetPing::CreateNetPing(this)
648 Вызывает UE_NET_TRACE_CONNECTION_CREATED(NetTraceId, GetConnectionHandle().GetParentConnectionId())
649 Вызывает UE_NET_TRACE_CONNECTION_STATE_UPDATED(NetTraceId, GetConnectionHandle().GetParentConnectionId(), static_cast<uint8>(GetConnectionState()))
651 Если (UReplicationSystem* ReplicationSystem = Driver->GetReplicationSystem())
653   Вызывает ReplicationSystem->AddConnection(GetConnectionHandle().GetParentConnectionId())
654   Вызывает ReplicationSystem->SetConnectionUserData(GetConnectionHandle().GetParentConnectionId(), this)
656   Если (RPCDoS.IsValid())
658     Вызывает ReplicationSystem->SetConnectionRPCDoS(GetConnectionHandle().GetParentConnectionId(), RPCDoS.Get())
```

<a id="sym-1339994"></a>

## UNetConnection::InitBase::__anonee9d9c4f0202

Source/Runtime/Engine/Private/NetConnection.cpp, строка 559 · function

```
UNetConnection::InitBase::__anonee9d9c4f0202(FNetResult&& InResult)
```

Лямбда AST · строки 559–579

```
558 Захват лямбды — []
560 Объявляет — static TArray<uint32> LoggedResults;
562 Объявляет — const int32 LogVal = CVarLogUnhandledFaults.GetValueOnAnyThread();
563 Объявляет — const bool bUniqueLog = LogVal == 1;
564 Объявляет — const bool bAlwaysLog = LogVal == 2;
565 Объявляет — const uint32 ResultHash = GetTypeHash(InResult);
567 Если (bAlwaysLog || (bUniqueLog && !LoggedResults.Contains(ResultHash)))
569   Если (bUniqueLog)
571     Вызывает LoggedResults.AddUnique(ResultHash)
574   Вызывает UE_LOGF(LogNet, Warning, "NetConnection FaultManager: Unhandled fault: %ls", ToCStr(InResult.DynamicToString(ENetResultString::WithChain)))
578 Возвращает EHandleNetResult::NotHandled
```

<a id="sym-1339995"></a>

## UNetConnection::InitBase::__anonee9d9c4f0302

Source/Runtime/Engine/Private/NetConnection.cpp, строка 623 · function

```
UWorld * UNetConnection::InitBase::__anonee9d9c4f0302()
```

Лямбда AST · строки 623–625

```
622 Захват лямбды — [WorldPtr = TWeakObjectPtr<UWorld>(InDriver->GetWorld())]
624 Возвращает WorldPtr.IsValid() ? WorldPtr.Get() : nullptr
```

<a id="sym-1339996"></a>

## UNetConnection::InitBase::__anonee9d9c4f0402

Source/Runtime/Engine/Private/NetConnection.cpp, строка 631 · function

```
FString UNetConnection::InitBase::__anonee9d9c4f0402()
```

Лямбда AST · строки 631–633

```
630 Захват лямбды — [this]
632 Возвращает LowLevelGetRemoteAddress(true)
```

<a id="sym-1339997"></a>

## UNetConnection::InitBase::__anonee9d9c4f0502

Source/Runtime/Engine/Private/NetConnection.cpp, строка 635 · function

```
FString UNetConnection::InitBase::__anonee9d9c4f0502()
```

Лямбда AST · строки 635–639

```
634 Захват лямбды — [this]
636 Объявляет — APlayerState* PS = PlayerController != nullptr ? PlayerController->PlayerState : nullptr;
638 Возвращает PS != nullptr ? PS->GetUniqueId().ToString() : TEXT("")
```

<a id="sym-1339998"></a>

## UNetConnection::InitBase::__anonee9d9c4f0602

Source/Runtime/Engine/Private/NetConnection.cpp, строка 641 · function

```
UNetConnection::InitBase::__anonee9d9c4f0602()
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [this]
642 Вызывает Close(ENetCloseResult::RPCDoS)
```

<a id="sym-1339999"></a>

## UNetConnection::InitConnection

Source/Runtime/Engine/Private/NetConnection.cpp, строка 671 · function

```
void UNetConnection::InitConnection(UNetDriver * InDriver,EConnectionState InState,const FURL & InURL,int32 InConnectionSpeed,int32 InMaxPacket)
```

AST · строки 671–725

```
673 Объявляет — using namespace UE::Net;
675 Записывает в Driver значение InDriver
677 Вызывает InitChannelData()
680 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
681   Записывает в NetTraceId значение Driver->GetNetTraceId()
684 Вызывает SetConnectionHandle(UE::Net::FConnectionHandle(InDriver->AllocateConnectionId()))
687 Записывает в MaxPacket значение (InMaxPacket == 0 || InMaxPacket > MAX_PACKET_SIZE) ? MAX_PACKET_SIZE : InMaxPacket
688 Записывает в PacketOverhead значение 0
689 Вызывает SetConnectionState(InState)
691 Ветка препроцессора — #if DO_ENABLE_NET_TEST
693   Вызывает UpdatePacketSimulationSettings()
697 Если (InConnectionSpeed)
699   Записывает в CurrentNetSpeed значение InConnectionSpeed
701 Иначе
704   Записывает в CurrentNetSpeed значение URL.HasOption(TEXT("LAN")) ? GetDefault<UPlayer>()->ConfiguredLanSpeed : GetDefault<UPlayer>()->ConfiguredInternetSpeed
705   Если ( CurrentNetSpeed == 0 )
707     Записывает в CurrentNetSpeed значение 2600
709   Иначе
711     Записывает в CurrentNetSpeed значение FMath::Max<int32>(CurrentNetSpeed, 1800)
715 Записывает в FaultRecovery значение MakeUnique<FNetConnectionFaultRecovery>()
716 Вызывает FaultRecovery->InitDefaults((Driver != nullptr ? Driver->GetNetDriverDefinition().ToString() : TEXT("")), this)
719 Объявляет — auto PackageMapClient = NewObject<UPackageMapClient>(this);
720 Вызывает PackageMapClient->Initialize(this, Driver->GetNetGuidCache())
721 Записывает в PackageMap значение PackageMapClient
723 Вызывает UE_NET_TRACE_CONNECTION_CREATED(NetTraceId, GetConnectionHandle().GetParentConnectionId())
724 Вызывает UE_NET_TRACE_CONNECTION_STATE_UPDATED(NetTraceId, GetConnectionHandle().GetParentConnectionId(), static_cast<uint8>(GetConnectionState()))
```

<a id="sym-1340000"></a>

## UNetConnection::InitHandler

Source/Runtime/Engine/Private/NetConnection.cpp, строка 727 · function

```
void UNetConnection::InitHandler()
```

AST с фрагментами · строки 727–794

```
729 Объявляет — using namespace UE::Net;
731 Вызывает LLM_SCOPE_BYTAG(NetConnection)
733 Вызывает check(!Handler.IsValid())
735 Ветка препроцессора — #if !UE_BUILD_SHIPPING
736   Если (!FParse::Param(FCommandLine::Get(), TEXT("NoPacketHandler")))
739     Записывает в Handler значение MakeUnique<PacketHandler>()
741     Если (Handler.IsValid())
743       Объявляет — UE::Handler::Mode Mode = Driver->ServerConnection != nullptr ? UE::Handler::Mode::Client : UE::Handler::Mode::Server;
745       Объявляет — FPacketHandlerNotifyAddHandler NotifyAddHandler;
747       Вызывает NotifyAddHandler.BindLambda([this](TSharedPtr<HandlerComponent>& NewHandler) { if (NewHandler.IsValid()) { NewHandler->InitFaultRecovery(GetFaultRecovery()); } })
755       Вызывает Handler->InitializeDelegates(FPacketHandlerLowLevelSendTraits::CreateUObject(this, &UNetConnection::LowLevelSend), MoveTemp(NotifyAddHandler))
758       Вызывает Handler->NotifyAnalyticsProvider(Driver->AnalyticsProvider, Driver->AnalyticsAggregator)
759       Вызывает Handler->Initialize(Mode, MaxPacket * 8, false, nullptr, nullptr, Driver->GetNetDriverDefinition())
763       Объявляет — TSharedPtr<HandlerComponent> NewComponent = Handler->AddHandler(TEXT("Engine.EngineHandlerComponentFactory(StatelessConnectHandlerComponent)"), true);
766       Записывает в StatelessConnectComponent значение StaticCastSharedPtr<StatelessConnectHandlerComponent>(NewComponent)
768       Если (StatelessConnectComponent.IsValid())
770         Объявляет — StatelessConnectHandlerComponent* CurComponent = StatelessConnectComponent.Pin().Get();
772         Вызывает CurComponent->SetDriver(Driver)
773         Вызывает CurComponent->SetHandshakeFailureCallback([this](FStatelessHandshakeFailureInfo FailureInfo){this->OnStatelessHandshakeFailure(FailureInfo);})
777       Вызывает Handler->InitializeComponents()
779       Записывает в MaxPacketHandlerBits значение Handler->GetTotalReservedPacketBits()
784   Ветка препроцессора — #if !UE_BUILD_SHIPPING
785     Объявляет — uint32 MaxPacketBits = MaxPacket * 8;
786     Объявляет — uint32 ReservedTotal = MaxPacketHandlerBits + MAX_PACKET_HEADER_BITS + MAX_PACKET_TRAILER_BITS;
788     Вызывает SET_DWORD_STAT(STAT_MaxPacket, MaxPacketBits)
789     Вызывает SET_DWORD_STAT(STAT_MaxPacketMinusReserved, MaxPacketBits - ReservedTotal)
790     Вызывает SET_DWORD_STAT(STAT_PacketReservedTotal, ReservedTotal)
791     Вызывает SET_DWORD_STAT(STAT_PacketReservedNetConnection, MAX_PACKET_HEADER_BITS + MAX_PACKET_TRAILER_BITS)
792     Вызывает SET_DWORD_STAT(STAT_PacketReservedPacketHandler, MaxPacketHandlerBits)
```

