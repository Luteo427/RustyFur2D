# Записи 1338001–1339000

[По модулям](README.md) · [Предыдущий том](symbols-1338.md) · [Следующий том](symbols-1340.md)

<a id="sym-1338001"></a>

## FMaterialResource::IsUsedWithAPEXCloth

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1947 · function

```
bool FMaterialResource::IsUsedWithAPEXCloth() const
```

AST · строки 1947–1950

```
1949 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_Clothing) : Material->GetUsageByFlag(MATUSAGE_Clothing)
```

<a id="sym-1338002"></a>

## FMaterialResource::IsUsedWithNanite

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1952 · function

```
bool FMaterialResource::IsUsedWithNanite() const
```

AST · строки 1952–1978

```
1954 Объявляет — const bool bUsedWithNanite = MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_Nanite) : Material->GetUsageByFlag(MATUSAGE_Nanite);
1955 Если (bUsedWithNanite)
1957   Возвращает true
1960 Объявляет — static const auto NaniteForceEnableMeshesCvar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.ForceEnableMeshes"));
1961 Объявляет — static const bool bNaniteForceEnableMeshes = NaniteForceEnableMeshesCvar && NaniteForceEnableMeshesCvar->GetValueOnAnyThread() != 0;
1963 Если (bNaniteForceEnableMeshes)
1965   Объявляет — const bool bIsInGameThread = (IsInGameThread() || IsInParallelGameThread());
1966   Объявляет — const FMaterialShaderMap* ShaderMap = bIsInGameThread ? GetGameThreadShaderMap() : GetRenderingThreadShaderMap();
1968   Объявляет — bool bIsCookedMaterial = (ShaderMap && ShaderMap->GetShaderMapId().IsCookedId());
1969   Если (bIsCookedMaterial)
1971     Возвращает Material->GetUsageByFlag(MATUSAGE_Nanite)
1974   Возвращает true
1977 Возвращает false
```

<a id="sym-1338003"></a>

## FMaterialResource::IsUsedWithVoxels

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1980 · function

```
bool FMaterialResource::IsUsedWithVoxels() const
```

AST · строки 1980–1983

```
1982 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_Voxels) : Material->GetUsageByFlag(MATUSAGE_Voxels)
```

<a id="sym-1338004"></a>

## FMaterialResource::IsUsedWithCurves

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1985 · function

```
bool FMaterialResource::IsUsedWithCurves() const
```

AST · строки 1985–1988

```
1987 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_Curves) : Material->GetUsageByFlag(MATUSAGE_Curves)
```

<a id="sym-1338005"></a>

## FMaterialResource::IsUsedWithVolumetricCloud

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1990 · function

```
bool FMaterialResource::IsUsedWithVolumetricCloud() const
```

AST · строки 1990–1993

```
1992 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_VolumetricCloud) : Material->GetUsageByFlag(MATUSAGE_VolumetricCloud)
```

<a id="sym-1338006"></a>

## FMaterialResource::IsUsedWithHeterogeneousVolumes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1995 · function

```
bool FMaterialResource::IsUsedWithHeterogeneousVolumes() const
```

AST · строки 1995–1998

```
1997 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_HeterogeneousVolumes) : Material->GetUsageByFlag(MATUSAGE_HeterogeneousVolumes)
```

<a id="sym-1338007"></a>

## FMaterialResource::IsUsedWithStaticMesh

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2000 · function

```
bool FMaterialResource::IsUsedWithStaticMesh() const
```

AST · строки 2000–2003

```
2002 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_StaticMesh) : Material->GetUsageByFlag(MATUSAGE_StaticMesh)
```

<a id="sym-1338008"></a>

## FMaterialResource::HasAnyUsage

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2005 · function

```
bool FMaterialResource::HasAnyUsage() const
```

AST · строки 2005–2008

```
2007 Возвращает MaterialInstance ? (MaterialInstance->GetUsageFlags() != 0) : (Material->GetUsageFlags() != 0)
```

<a id="sym-1338009"></a>

## FMaterialResource::SamplesMaterialCache

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2010 · function

```
bool FMaterialResource::SamplesMaterialCache() const
```

AST · строки 2010–2013

```
2012 Возвращает Material->GetCachedExpressionData().bSamplesMaterialCache
```

<a id="sym-1338010"></a>

## FMaterialResource::HasMaterialCacheOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2015 · function

```
bool FMaterialResource::HasMaterialCacheOutput() const
```

AST · строки 2015–2018

```
2017 Возвращает Material->GetCachedExpressionData().bHasMaterialCacheOutput
```

<a id="sym-1338011"></a>

## FMaterialResource::IsTranslucencyAfterDOFEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2020 · function

```
bool FMaterialResource::IsTranslucencyAfterDOFEnabled() const
```

AST · строки 2020–2025

```
2022 Возвращает Material->TranslucencyPass == MTP_AfterDOF && !IsUIMaterial() && !IsDeferredDecal()
```

<a id="sym-1338012"></a>

## FMaterialResource::IsTranslucencyAfterMotionBlurEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2027 · function

```
bool FMaterialResource::IsTranslucencyAfterMotionBlurEnabled() const
```

AST · строки 2027–2032

```
2029 Возвращает Material->TranslucencyPass == MTP_AfterMotionBlur && !IsUIMaterial() && !IsDeferredDecal()
```

<a id="sym-1338013"></a>

## FMaterialResource::IsDualBlendingEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2034 · function

```
bool FMaterialResource::IsDualBlendingEnabled() const
```

AST · строки 2034–2043

```
2036 Объявляет — bool bMaterialRequestsDualSourceBlending = Material->ShadingModel == MSM_ThinTranslucent;
2037 Если (IsSubstrateMaterial())
2039   Записывает в bMaterialRequestsDualSourceBlending значение GetBlendMode() == EBlendMode::BLEND_TranslucentColoredTransmittance
2041 Объявляет — const bool bIsPlatformSupported = RHISupportsDualSourceBlending(GetShaderPlatform()) || IsMobilePlatform(GetShaderPlatform());
2042 Возвращает bMaterialRequestsDualSourceBlending && bIsPlatformSupported
```

<a id="sym-1338014"></a>

## FMaterialResource::IsMobileSeparateTranslucencyEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2045 · function

```
bool FMaterialResource::IsMobileSeparateTranslucencyEnabled() const
```

Возвращает результат Material->IsMobileSeparateTranslucencyEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2045–2048

```
2047 Возвращает Material->IsMobileSeparateTranslucencyEnabled()
```

<a id="sym-1338015"></a>

## FMaterialResource::IsFullyRough

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2050 · function

```
bool FMaterialResource::IsFullyRough() const
```

AST · строки 2050–2053

```
2052 Возвращает Material->bFullyRough
```

<a id="sym-1338016"></a>

## FMaterialResource::GetForceCompatibleWithLightFunctionAtlas

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2055 · function

```
bool FMaterialResource::GetForceCompatibleWithLightFunctionAtlas() const
```

AST · строки 2055–2058

```
2057 Возвращает Material->bForceCompatibleWithLightFunctionAtlas
```

<a id="sym-1338017"></a>

## FMaterialResource::UseNormalCurvatureToRoughness

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2060 · function

```
bool FMaterialResource::UseNormalCurvatureToRoughness() const
```

AST · строки 2060–2063

```
2062 Возвращает Material->bNormalCurvatureToRoughness
```

<a id="sym-1338018"></a>

## FMaterialResource::GetMaterialFloatPrecisionMode

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2065 · function

```
EMaterialFloatPrecisionMode FMaterialResource::GetMaterialFloatPrecisionMode() const
```

AST · строки 2065–2068

```
2067 Возвращает Material->FloatPrecisionMode
```

<a id="sym-1338019"></a>

## FMaterialResource::IsUsingAlphaToCoverage

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2070 · function

```
bool FMaterialResource::IsUsingAlphaToCoverage() const
```

AST · строки 2070–2073

```
2072 Возвращает Material->bUseAlphaToCoverage && Material->MaterialDomain == EMaterialDomain::MD_Surface && IsMaskedBlendMode(*Material) && !WritesEveryPixel()
```

<a id="sym-1338020"></a>

## FMaterialResource::IsUsingPreintegratedGFForSimpleIBL

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2075 · function

```
bool FMaterialResource::IsUsingPreintegratedGFForSimpleIBL() const
```

AST · строки 2075–2078

```
2077 Возвращает Material->bForwardRenderUsePreintegratedGFForSimpleIBL
```

<a id="sym-1338021"></a>

## FMaterialResource::IsUsingHQForwardReflections

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2080 · function

```
bool FMaterialResource::IsUsingHQForwardReflections() const
```

AST · строки 2080–2083

```
2082 Возвращает Material->bUseHQForwardReflections
```

<a id="sym-1338022"></a>

## FMaterialResource::GetForwardBlendsSkyLightCubemaps

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2085 · function

```
bool FMaterialResource::GetForwardBlendsSkyLightCubemaps() const
```

AST · строки 2085–2088

```
2087 Возвращает Material->bForwardBlendsSkyLightCubemaps
```

<a id="sym-1338023"></a>

## FMaterialResource::IsUsingPlanarForwardReflections

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2090 · function

```
bool FMaterialResource::IsUsingPlanarForwardReflections() const
```

AST · строки 2090–2093

```
2092 Возвращает Material->bUsePlanarForwardReflections
```

<a id="sym-1338024"></a>

## FMaterialResource::IsNonmetal

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2095 · function

```
bool FMaterialResource::IsNonmetal() const
```

AST · строки 2095–2098

```
2097 Возвращает (!Material->IsPropertyConnected(MP_Metallic) && !Material->IsPropertyConnected(MP_Specular))
```

<a id="sym-1338025"></a>

## FMaterialResource::UseLmDirectionality

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2100 · function

```
bool FMaterialResource::UseLmDirectionality() const
```

AST · строки 2100–2103

```
2102 Возвращает Material->bUseLightmapDirectionality
```

<a id="sym-1338026"></a>

## FMaterialResource::IsPersistent

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2108 · function

```
bool FMaterialResource::IsPersistent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2108–2108

```
2108 Возвращает true
```

<a id="sym-1338027"></a>

## FMaterialResource::GetMaterialId

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2110 · function

```
FGuid FMaterialResource::GetMaterialId() const
```

AST · строки 2110–2114

```
2113 Возвращает Material ? Material->StateId : FGuid()
```

<a id="sym-1338028"></a>

## FMaterialResource::GetTranslucencyLightingMode

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2116 · function

```
ETranslucencyLightingMode FMaterialResource::GetTranslucencyLightingMode() const
```

AST · строки 2116–2116

```
2116 Возвращает (ETranslucencyLightingMode)Material->TranslucencyLightingMode
```

<a id="sym-1338029"></a>

## FMaterialResource::GetOpacityMaskClipValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2118 · function

```
float FMaterialResource::GetOpacityMaskClipValue() const
```

AST · строки 2118–2121

```
2120 Возвращает MaterialInstance ? MaterialInstance->GetOpacityMaskClipValue() : Material->GetOpacityMaskClipValue()
```

<a id="sym-1338030"></a>

## FMaterialResource::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2123 · function

```
bool FMaterialResource::GetCastDynamicShadowAsMasked() const
```

AST · строки 2123–2126

```
2125 Возвращает MaterialInstance ? MaterialInstance->GetCastDynamicShadowAsMasked() : Material->GetCastDynamicShadowAsMasked()
```

<a id="sym-1338031"></a>

## FMaterialResource::GetBlendMode

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2128 · function

```
EBlendMode FMaterialResource::GetBlendMode() const
```

AST · строки 2128–2131

```
2130 Возвращает MaterialInstance ? MaterialInstance->GetBlendMode() : Material->GetBlendMode()
```

<a id="sym-1338032"></a>

## FMaterialResource::GetRefractionMode

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2133 · function

```
ERefractionMode FMaterialResource::GetRefractionMode() const
```

AST · строки 2133–2136

```
2135 Возвращает Material->RefractionMethod
```

<a id="sym-1338033"></a>

## FMaterialResource::GetRootNodeOverridesDefaultRefraction

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2138 · function

```
bool FMaterialResource::GetRootNodeOverridesDefaultRefraction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2138–2141

```
2140 Возвращает false
```

<a id="sym-1338034"></a>

## FMaterialResource::GetShadingModels

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2143 · function

```
FMaterialShadingModelField FMaterialResource::GetShadingModels() const
```

AST · строки 2143–2146

```
2145 Возвращает MaterialInstance ? MaterialInstance->GetShadingModels() : Material->GetShadingModels()
```

<a id="sym-1338035"></a>

## FMaterialResource::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2148 · function

```
bool FMaterialResource::IsShadingModelFromMaterialExpression() const
```

AST · строки 2148–2151

```
2150 Возвращает MaterialInstance ? MaterialInstance->IsShadingModelFromMaterialExpression() : Material->IsShadingModelFromMaterialExpression()
```

<a id="sym-1338036"></a>

## FMaterialResource::IsTwoSided

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2153 · function

```
bool FMaterialResource::IsTwoSided() const
```

AST · строки 2153–2156

```
2155 Возвращает MaterialInstance ? MaterialInstance->IsTwoSided() : Material->IsTwoSided()
```

<a id="sym-1338037"></a>

## FMaterialResource::IsThinSurface

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2158 · function

```
bool FMaterialResource::IsThinSurface() const
```

AST · строки 2158–2161

```
2160 Возвращает MaterialInstance ? MaterialInstance->IsThinSurface() : Material->IsThinSurface()
```

<a id="sym-1338038"></a>

## FMaterialResource::IsDitheredLODTransition

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2163 · function

```
bool FMaterialResource::IsDitheredLODTransition() const
```

AST · строки 2163–2171

```
2165 Если (!AllowDitheredLODTransition(GetShaderPlatform()))
2167   Возвращает false
2170 Возвращает MaterialInstance ? MaterialInstance->IsDitheredLODTransition() : Material->IsDitheredLODTransition()
```

<a id="sym-1338039"></a>

## FMaterialResource::IsTranslucencyWritingCustomDepth

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2173 · function

```
bool FMaterialResource::IsTranslucencyWritingCustomDepth() const
```

AST · строки 2173–2177

```
2176 Возвращает Material->AllowTranslucentCustomDepthWrites != 0 && IsTranslucentBlendMode(GetBlendMode())
```

<a id="sym-1338040"></a>

## FMaterialResource::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2179 · function

```
bool FMaterialResource::IsTranslucencyWritingVelocity() const
```

AST · строки 2179–2182

```
2181 Возвращает MaterialInstance ? MaterialInstance->IsTranslucencyWritingVelocity() : Material->IsTranslucencyWritingVelocity()
```

<a id="sym-1338041"></a>

## FMaterialResource::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2184 · function

```
bool FMaterialResource::IsTranslucencyVelocityFromDepth() const
```

AST · строки 2184–2187

```
2186 Возвращает MaterialInstance ? MaterialInstance->IsTranslucencyVelocityFromDepth() : Material->IsTranslucencyVelocityFromDepth()
```

<a id="sym-1338042"></a>

## FMaterialResource::IsTranslucencyWritingFrontLayerTransparency

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2189 · function

```
bool FMaterialResource::IsTranslucencyWritingFrontLayerTransparency() const
```

AST · строки 2189–2195

```
2192 Возвращает IsTranslucentBlendMode(GetBlendMode()) && (Material->TranslucencyLightingMode == TLM_Surface || Material->TranslucencyLightingMode == TLM_SurfacePerPixelLighting) && Material->bAllowFrontLayerTranslucency
```

<a id="sym-1338043"></a>

## FMaterialResource::IsMasked

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2197 · function

```
bool FMaterialResource::IsMasked() const
```

AST · строки 2197–2200

```
2199 Возвращает MaterialInstance ? MaterialInstance->IsMasked() : Material->IsMasked()
```

<a id="sym-1338044"></a>

## FMaterialResource::IsDitherMasked

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2202 · function

```
bool FMaterialResource::IsDitherMasked() const
```

AST · строки 2202–2205

```
2204 Возвращает Material->DitherOpacityMask && IsMasked()
```

<a id="sym-1338045"></a>

## FMaterialResource::AllowNegativeEmissiveColor

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2207 · function

```
bool FMaterialResource::AllowNegativeEmissiveColor() const
```

AST · строки 2207–2210

```
2209 Возвращает Material->bAllowNegativeEmissiveColor
```

<a id="sym-1338046"></a>

## FMaterialResource::IsDistorted

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2212 · function

```
bool FMaterialResource::IsDistorted() const
```

AST · строки 2212–2212

```
2212 Возвращает Material->bUsesDistortion && IsTranslucentBlendMode(GetBlendMode())
```

<a id="sym-1338047"></a>

## FMaterialResource::GetRefractionCoverageMode

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2213 · function

```
ERefractionCoverageMode FMaterialResource::GetRefractionCoverageMode() const
```

AST · строки 2213–2213

```
2213 Возвращает Material->RefractionCoverageMode
```

<a id="sym-1338048"></a>

## FMaterialResource::GetPixelDepthOffsetMode

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2214 · function

```
EPixelDepthOffsetMode FMaterialResource::GetPixelDepthOffsetMode() const
```

AST · строки 2214–2214

```
2214 Возвращает Material->PixelDepthOffsetMode
```

<a id="sym-1338049"></a>

## FMaterialResource::GetTranslucencyDirectionalLightingIntensity

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2215 · function

```
float FMaterialResource::GetTranslucencyDirectionalLightingIntensity() const
```

AST · строки 2215–2215

```
2215 Возвращает Material->TranslucencyDirectionalLightingIntensity
```

<a id="sym-1338050"></a>

## FMaterialResource::GetTranslucentShadowDensityScale

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2216 · function

```
float FMaterialResource::GetTranslucentShadowDensityScale() const
```

AST · строки 2216–2216

```
2216 Возвращает Material->TranslucentShadowDensityScale
```

<a id="sym-1338051"></a>

## FMaterialResource::GetTranslucentSelfShadowDensityScale

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2217 · function

```
float FMaterialResource::GetTranslucentSelfShadowDensityScale() const
```

AST · строки 2217–2217

```
2217 Возвращает Material->TranslucentSelfShadowDensityScale
```

<a id="sym-1338052"></a>

## FMaterialResource::GetTranslucentSelfShadowSecondDensityScale

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2218 · function

```
float FMaterialResource::GetTranslucentSelfShadowSecondDensityScale() const
```

AST · строки 2218–2218

```
2218 Возвращает Material->TranslucentSelfShadowSecondDensityScale
```

<a id="sym-1338053"></a>

## FMaterialResource::GetTranslucentSelfShadowSecondOpacity

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2219 · function

```
float FMaterialResource::GetTranslucentSelfShadowSecondOpacity() const
```

AST · строки 2219–2219

```
2219 Возвращает Material->TranslucentSelfShadowSecondOpacity
```

<a id="sym-1338054"></a>

## FMaterialResource::GetTranslucentBackscatteringExponent

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2220 · function

```
float FMaterialResource::GetTranslucentBackscatteringExponent() const
```

AST · строки 2220–2220

```
2220 Возвращает Material->TranslucentBackscatteringExponent
```

<a id="sym-1338055"></a>

## FMaterialResource::GetTranslucentMultipleScatteringExtinction

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2221 · function

```
FLinearColor FMaterialResource::GetTranslucentMultipleScatteringExtinction() const
```

AST · строки 2221–2221

```
2221 Возвращает Material->TranslucentMultipleScatteringExtinction
```

<a id="sym-1338056"></a>

## FMaterialResource::GetTranslucentShadowStartOffset

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2222 · function

```
float FMaterialResource::GetTranslucentShadowStartOffset() const
```

AST · строки 2222–2222

```
2222 Возвращает Material->TranslucentShadowStartOffset
```

<a id="sym-1338057"></a>

## FMaterialResource::GetRefractionDepthBiasValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2223 · function

```
float FMaterialResource::GetRefractionDepthBiasValue() const
```

AST · строки 2223–2223

```
2223 Возвращает Material->RefractionDepthBias
```

<a id="sym-1338058"></a>

## FMaterialResource::ShouldApplyFogging

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2224 · function

```
bool FMaterialResource::ShouldApplyFogging() const
```

AST · строки 2224–2224

```
2224 Возвращает Material->bUseTranslucencyVertexFog
```

<a id="sym-1338059"></a>

## FMaterialResource::ShouldApplyCloudFogging

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2225 · function

```
bool FMaterialResource::ShouldApplyCloudFogging() const
```

AST · строки 2225–2225

```
2225 Возвращает Material->bApplyCloudFogging
```

<a id="sym-1338060"></a>

## FMaterialResource::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2226 · function

```
bool FMaterialResource::ShouldAlwaysEvaluateWorldPositionOffset() const
```

AST · строки 2226–2226

```
2226 Возвращает Material->bAlwaysEvaluateWorldPositionOffset
```

<a id="sym-1338061"></a>

## FMaterialResource::IsSky

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2227 · function

```
bool FMaterialResource::IsSky() const
```

AST · строки 2227–2227

```
2227 Возвращает Material->bIsSky
```

<a id="sym-1338062"></a>

## FMaterialResource::AllowTranslucentLocalLightShadow

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2228 · function

```
bool FMaterialResource::AllowTranslucentLocalLightShadow() const
```

AST · строки 2228–2228

```
2228 Возвращает Material->bAllowTranslucentLocalLightShadow
```

<a id="sym-1338063"></a>

## FMaterialResource::GetTranslucentLocalLightShadowQuality

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2229 · function

```
float FMaterialResource::GetTranslucentLocalLightShadowQuality() const
```

AST · строки 2229–2229

```
2229 Возвращает Material->TranslucentLocalLightShadowQuality
```

<a id="sym-1338064"></a>

## FMaterialResource::GetTranslucentDirectionalLightShadowQuality

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2230 · function

```
float FMaterialResource::GetTranslucentDirectionalLightShadowQuality() const
```

AST · строки 2230–2230

```
2230 Возвращает Material->TranslucentDirectionalLightShadowQuality
```

<a id="sym-1338065"></a>

## FMaterialResource::ComputeFogPerPixel

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2231 · function

```
bool FMaterialResource::ComputeFogPerPixel() const
```

AST · строки 2231–2231

```
2231 Возвращает Material->bComputeFogPerPixel
```

<a id="sym-1338066"></a>

## FMaterialResource::GetFriendlyName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2232 · function

```
FString FMaterialResource::GetFriendlyName() const
```

Возвращает результат GetNameSafe с аргументами Material. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2232–2232

```
2232 Возвращает GetNameSafe(Material)
```

<a id="sym-1338067"></a>

## FMaterialResource::GetAssetName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2233 · function

```
FString FMaterialResource::GetAssetName() const
```

AST · строки 2233–2233

```
2233 Возвращает MaterialInstance ? GetNameSafe(MaterialInstance) : GetNameSafe(Material)
```

<a id="sym-1338068"></a>

## FMaterialResource::GetDisplacementScaling

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2235 · function

```
FDisplacementScaling FMaterialResource::GetDisplacementScaling() const
```

AST · строки 2235–2238

```
2237 Возвращает GetMaterialInterface()->GetDisplacementScaling()
```

<a id="sym-1338069"></a>

## FMaterialResource::IsDisplacementFadeEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2240 · function

```
bool FMaterialResource::IsDisplacementFadeEnabled() const
```

AST · строки 2240–2243

```
2242 Возвращает GetMaterialInterface()->IsDisplacementFadeEnabled()
```

<a id="sym-1338070"></a>

## FMaterialResource::GetDisplacementFadeRange

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2245 · function

```
FDisplacementFadeRange FMaterialResource::GetDisplacementFadeRange() const
```

AST · строки 2245–2248

```
2247 Возвращает GetMaterialInterface()->GetDisplacementFadeRange()
```

<a id="sym-1338071"></a>

## FMaterialResource::GetMaterialDecalResponse

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2250 · function

```
uint32 FMaterialResource::GetMaterialDecalResponse() const
```

Возвращает результат Material->GetMaterialDecalResponse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2250–2253

```
2252 Возвращает Material->GetMaterialDecalResponse()
```

<a id="sym-1338072"></a>

## FMaterialResource::HasBaseColorConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2255 · function

```
bool FMaterialResource::HasBaseColorConnected() const
```

AST · строки 2255–2258

```
2257 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_BaseColor)
```

<a id="sym-1338073"></a>

## FMaterialResource::HasNormalConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2260 · function

```
bool FMaterialResource::HasNormalConnected() const
```

AST · строки 2260–2263

```
2262 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_Normal)
```

<a id="sym-1338074"></a>

## FMaterialResource::HasRoughnessConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2265 · function

```
bool FMaterialResource::HasRoughnessConnected() const
```

AST · строки 2265–2268

```
2267 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_Roughness)
```

<a id="sym-1338075"></a>

## FMaterialResource::HasSpecularConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2270 · function

```
bool FMaterialResource::HasSpecularConnected() const
```

AST · строки 2270–2273

```
2272 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_Specular)
```

<a id="sym-1338076"></a>

## FMaterialResource::HasMetallicConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2275 · function

```
bool FMaterialResource::HasMetallicConnected() const
```

AST · строки 2275–2278

```
2277 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_Metallic)
```

<a id="sym-1338077"></a>

## FMaterialResource::HasEmissiveColorConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2280 · function

```
bool FMaterialResource::HasEmissiveColorConnected() const
```

AST · строки 2280–2283

```
2282 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_EmissiveColor)
```

<a id="sym-1338078"></a>

## FMaterialResource::HasAnisotropyConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2285 · function

```
bool FMaterialResource::HasAnisotropyConnected() const
```

AST · строки 2285–2288

```
2287 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_Anisotropy)
```

<a id="sym-1338079"></a>

## FMaterialResource::HasAmbientOcclusionConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2290 · function

```
bool FMaterialResource::HasAmbientOcclusionConnected() const
```

AST · строки 2290–2293

```
2292 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_AmbientOcclusion)
```

<a id="sym-1338080"></a>

## FMaterialResource::HasDisplacementConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2295 · function

```
bool FMaterialResource::HasDisplacementConnected() const
```

AST · строки 2295–2298

```
2297 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_Displacement)
```

<a id="sym-1338081"></a>

## FMaterialResource::IsSubstrateMaterial

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2300 · function

```
bool FMaterialResource::IsSubstrateMaterial() const
```

AST · строки 2300–2310

```
2302 Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
2303 Объявляет — const bool bSubstrateHiddenMaterialAssetConversion = Substrate::IsHiddenMaterialAssetConversionEnabled();
2304 Объявляет — const bool bIsSubstrateBlendableGBufferEnabled = Substrate::IsSubstrateBlendableGBufferEnabled(GetShaderPlatform());
2307 Объявляет — const bool bIsSubstrateMaterialCompiledAsLegacy = bSubstrateEnabled && bSubstrateHiddenMaterialAssetConversion && bIsSubstrateBlendableGBufferEnabled && !HasMaterialPropertyConnected(MP_FrontMaterial);
2309 Возвращает bSubstrateEnabled && !bIsSubstrateMaterialCompiledAsLegacy
```

<a id="sym-1338082"></a>

## FMaterialResource::HasMaterialPropertyConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2312 · function

```
bool FMaterialResource::HasMaterialPropertyConnected(EMaterialProperty In) const
```

AST · строки 2312–2349

```
2315 Объявляет — const bool bIsSubstrateSupportedDomain = Material->MaterialDomain == MD_PostProcess || Material->MaterialDomain == MD_LightFunction || Material->MaterialDomain == MD_DeferredDecal || Material->MaterialDomain == MD_Surface || Material->MaterialDomain == MD_Volume || Material->MaterialDomain == MD_UI;
2323 Если (Substrate::IsSubstrateEnabled() && bIsSubstrateSupportedDomain)
2325   Если (In == MP_AmbientOcclusion)
2328     Возвращает Material->HasAmbientOcclusionConnected()
2331   Возвращает Material->IsPropertyConnected(In)
2333 Иначе
2335   Выбор ветви — switch (In)
2337     Ветка MP_EmissiveColor
2337       Возвращает Material->HasEmissiveColorConnected()
2338     Ветка MP_Opacity
2338       Возвращает Material->HasEmissiveColorConnected()
2339     Ветка MP_BaseColor
2339       Возвращает Material->HasBaseColorConnected()
2340     Ветка MP_Normal
2340       Возвращает Material->HasNormalConnected()
2341     Ветка MP_Roughness
2341       Возвращает Material->HasRoughnessConnected()
2342     Ветка MP_Specular
2342       Возвращает Material->HasSpecularConnected()
2343     Ветка MP_Metallic
2343       Возвращает Material->HasMetallicConnected()
2344     Ветка MP_Anisotropy
2344       Возвращает Material->HasAnisotropyConnected()
2345     Ветка MP_AmbientOcclusion
2345       Возвращает Material->HasAmbientOcclusionConnected()
2348 Возвращает false
```

<a id="sym-1338083"></a>

## FMaterialResource::RequiresSynchronousCompilation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2351 · function

```
bool FMaterialResource::RequiresSynchronousCompilation() const
```

Возвращает результат Material->IsDefaultMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2351–2354

```
2353 Возвращает Material->IsDefaultMaterial()
```

<a id="sym-1338084"></a>

## FMaterialResource::IsDefaultMaterial

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2356 · function

```
bool FMaterialResource::IsDefaultMaterial() const
```

Возвращает результат Material->IsDefaultMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2356–2359

```
2358 Возвращает Material->IsDefaultMaterial()
```

<a id="sym-1338085"></a>

## FMaterialResource::GetNumCustomizedUVs

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2361 · function

```
int32 FMaterialResource::GetNumCustomizedUVs() const
```

AST · строки 2361–2364

```
2363 Возвращает Material->NumCustomizedUVs
```

<a id="sym-1338086"></a>

## FMaterialResource::GetNumMaterialCacheTags

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2366 · function

```
int32 FMaterialResource::GetNumMaterialCacheTags() const
```

AST · строки 2366–2369

```
2368 Возвращает GetUniformExpressions().GetMaterialCacheTagStacks().Num()
```

<a id="sym-1338087"></a>

## FMaterialResource::GetBlendableLocation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2371 · function

```
int32 FMaterialResource::GetBlendableLocation() const
```

AST · строки 2371–2374

```
2373 Возвращает Material->BlendableLocation
```

<a id="sym-1338088"></a>

## FMaterialResource::GetBlendablePriority

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2376 · function

```
int32 FMaterialResource::GetBlendablePriority() const
```

AST · строки 2376–2379

```
2378 Возвращает Material->BlendablePriority
```

<a id="sym-1338089"></a>

## FMaterialResource::GetBlendableOutputAlpha

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2381 · function

```
bool FMaterialResource::GetBlendableOutputAlpha() const
```

Возвращает результат Material->IsPostProcessMaterialOutputingAlpha без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2381–2384

```
2383 Возвращает Material->IsPostProcessMaterialOutputingAlpha()
```

<a id="sym-1338090"></a>

## FMaterialResource::GetDisablePreExposureScale

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2386 · function

```
bool FMaterialResource::GetDisablePreExposureScale() const
```

AST · строки 2386–2389

```
2388 Возвращает GetMaterialDomain() == MD_PostProcess && Material->bDisablePreExposureScale
```

<a id="sym-1338091"></a>

## FMaterialResource::IsStencilTestEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2391 · function

```
bool FMaterialResource::IsStencilTestEnabled() const
```

AST · строки 2391–2394

```
2393 Возвращает GetMaterialDomain() == MD_PostProcess && Material->bEnableStencilTest
```

<a id="sym-1338092"></a>

## FMaterialResource::GetStencilRefValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2396 · function

```
uint32 FMaterialResource::GetStencilRefValue() const
```

AST · строки 2396–2399

```
2398 Возвращает GetMaterialDomain() == MD_PostProcess ? Material->StencilRefValue : 0
```

<a id="sym-1338093"></a>

## FMaterialResource::GetNeuralProfileId

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2401 · function

```
int32 FMaterialResource::GetNeuralProfileId() const
```

AST · строки 2401–2404

```
2403 Возвращает GetMaterialDomain() == MD_PostProcess ? Material->NeuralProfileId : INDEX_NONE
```

<a id="sym-1338094"></a>

## FMaterialResource::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2406 · function

```
bool FMaterialResource::HasSubstrateRoughnessTracking() const
```

Возвращает результат Material->HasSubstrateRoughnessTracking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2406–2409

```
2408 Возвращает Material->HasSubstrateRoughnessTracking()
```

<a id="sym-1338095"></a>

## FMaterialResource::GetStencilCompare

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2411 · function

```
uint32 FMaterialResource::GetStencilCompare() const
```

AST · строки 2411–2414

```
2413 Возвращает GetMaterialDomain() == MD_PostProcess ? uint32(Material->StencilCompare.GetValue()) : 0
```

<a id="sym-1338096"></a>

## FMaterialResource::HasPerInstanceCustomData

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2416 · function

```
bool FMaterialResource::HasPerInstanceCustomData() const
```

AST · строки 2416–2419

```
2418 Возвращает GetCachedExpressionData().bHasPerInstanceCustomData
```

<a id="sym-1338097"></a>

## FMaterialResource::HasPerInstanceRandom

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2421 · function

```
bool FMaterialResource::HasPerInstanceRandom() const
```

AST · строки 2421–2424

```
2423 Возвращает GetCachedExpressionData().bHasPerInstanceRandom
```

<a id="sym-1338098"></a>

## FMaterialResource::HasVertexInterpolator

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2426 · function

```
bool FMaterialResource::HasVertexInterpolator() const
```

AST · строки 2426–2429

```
2428 Возвращает GetCachedExpressionData().bHasVertexInterpolator
```

<a id="sym-1338099"></a>

## FMaterialResource::HasRuntimeVirtualTextureOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2431 · function

```
bool FMaterialResource::HasRuntimeVirtualTextureOutput() const
```

AST · строки 2431–2434

```
2433 Возвращает GetCachedExpressionData().bHasRuntimeVirtualTextureOutput
```

<a id="sym-1338100"></a>

## FMaterialResource::HasFirstPersonOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2436 · function

```
bool FMaterialResource::HasFirstPersonOutput() const
```

AST · строки 2436–2439

```
2438 Возвращает GetCachedExpressionData().bHasFirstPersonOutput
```

<a id="sym-1338101"></a>

## FMaterialResource::CastsRayTracedShadows

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2441 · function

```
bool FMaterialResource::CastsRayTracedShadows() const
```

AST · строки 2441–2444

```
2443 Возвращает Material->bCastRayTracedShadows
```

<a id="sym-1338102"></a>

## FMaterialResource::IsTessellationEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2446 · function

```
bool FMaterialResource::IsTessellationEnabled() const
```

AST · строки 2446–2449

```
2448 Возвращает GetMaterialInterface()->IsTessellationEnabled()
```

<a id="sym-1338103"></a>

## FMaterialResource::HasRenderTracePhysicalMaterialOutputs

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2451 · function

```
bool FMaterialResource::HasRenderTracePhysicalMaterialOutputs() const
```

AST · строки 2451–2454

```
2453 Возвращает Material->GetRenderTracePhysicalMaterialOutputs().Num() > 0
```

<a id="sym-1338104"></a>

## FMaterialResource::GetPreshaderGap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2456 · function

```
uint16 FMaterialResource::GetPreshaderGap() const
```

AST · строки 2456–2459

```
2458 Возвращает Material->PreshaderGap
```

<a id="sym-1338105"></a>

## FMaterialResource::GetMaterialInterface

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2461 · function

```
UMaterialInterface * FMaterialResource::GetMaterialInterface() const
```

AST · строки 2461–2464

```
2463 Возвращает MaterialInstance ? (UMaterialInterface*)MaterialInstance : (UMaterialInterface*)Material
```

<a id="sym-1338106"></a>

## FMaterialResource::GetShaderTags

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2467 · function

```
void FMaterialResource::GetShaderTags(TArray<FName> & OutShaderTags) const
```

AST · строки 2467–2471

```
2469 Объявляет — const FMaterialCachedExpressionData& CachedExpressionData = GetMaterialInterface()->GetCachedExpressionData();
2470 Вызывает OutShaderTags.Append(CachedExpressionData.EditorOnlyData->ShaderTags)
```

<a id="sym-1338107"></a>

## FMaterialResource::GetMaterialTranslateValidationFlags

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2473 · function

```
EMaterialTranslateValidationFlags FMaterialResource::GetMaterialTranslateValidationFlags() const
```

Возвращает результат Material->GetMaterialTranslateValidationFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2473–2476

```
2475 Возвращает Material->GetMaterialTranslateValidationFlags()
```

<a id="sym-1338108"></a>

## FMaterialResource::NotifyCompilationFinished

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2478 · function

```
void FMaterialResource::NotifyCompilationFinished()
```

AST · строки 2478–2481

```
2480 Вызывает UMaterial::NotifyCompilationFinished(MaterialInstance ? (UMaterialInterface*)MaterialInstance : (UMaterialInterface*)Material)
```

<a id="sym-1338109"></a>

## FMaterialResource::GetAssetPath

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2483 · function

```
FName FMaterialResource::GetAssetPath() const
```

AST · строки 2483–2501

```
2485 Объявляет — FName OutermostName;
2486 Если (MaterialInstance)
2488   Записывает в OutermostName значение MaterialInstance->GetOutermost()->GetFName()
2490 Иначе
2490   Если (Material)
2492     Записывает в OutermostName значение Material->GetOutermost()->GetFName()
2494   Иначе
2497     Возвращает NAME_None
2500 Возвращает OutermostName
```

<a id="sym-1338110"></a>

## FMaterialResource::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2503 · function

```
bool FMaterialResource::IsUsingNewHLSLGenerator() const
```

AST · строки 2503–2510

```
2505 Если (Material)
2507   Возвращает Material->IsUsingNewHLSLGenerator()
2509 Возвращает false
```

<a id="sym-1338111"></a>

## FMaterialResource::CheckInValidStateForCompilation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2512 · function

```
bool FMaterialResource::CheckInValidStateForCompilation(FMaterialCompiler * Compiler) const
```

AST · строки 2512–2515

```
2514 Возвращает Material && Material->CheckInValidStateForCompilation(Compiler)
```

<a id="sym-1338112"></a>

## FMaterial::AppendCompileStateDebugInfo

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2517 · function

```
void FMaterial::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

AST · строки 2517–2538

```
2519 Вызывает check(IsInGameThread())
2521 Если (CacheShadersPending && !CacheShadersPending->IsReady())
2523   Операция — OutDebugInfo << "Pending async DDC load\n"
2525 Иначе
2525   Если (GetGameThreadCompilingShaderMapId() != 0u)
2527     Объявляет — FMaterialShaderMap* CompilingShaderMap = FMaterialShaderMap::FindCompilingShaderMap(GetGameThreadCompilingShaderMapId());
2528     Если (CompilingShaderMap)
2530       Вызывает CompilingShaderMap->AppendCompileStateDebugInfo(OutDebugInfo)
2533   Иначе
2535     Объявляет — FMaterialShaderMap* ShaderMap = GetGameThreadShaderMap();
2536     Операция — OutDebugInfo << "Compilation not executing; shadermap is " << (!ShaderMap ? "null" : (ShaderMap->IsComplete(this, true) ? "complete" : "incomplete")) << "\n"
```

<a id="sym-1338113"></a>

## FMaterialResource::GetFullPath

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2542 · function

```
FString FMaterialResource::GetFullPath() const
```

AST · строки 2542–2554

```
2544 Если (MaterialInstance)
2546   Возвращает MaterialInstance->GetPathName()
2548 Если (Material)
2550   Возвращает Material->GetPathName()
2553 Возвращает FString()
```

<a id="sym-1338114"></a>

## FMaterialResource::GetResourceSizeEx

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2556 · function

```
void FMaterialResource::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 2556–2575

```
2558 Объявляет — TSet<const FMaterialShaderMap*> UniqueShaderMaps;
2559 Вызывает UniqueShaderMaps.Add(GetGameThreadShaderMap())
2561 Цикл — for (TSet<const FMaterialShaderMap*>::TConstIterator It(UniqueShaderMaps); It; ++It)
2563   Объявляет — const FMaterialShaderMap* MaterialShaderMap = *It;
2564   Если (MaterialShaderMap)
2566     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(MaterialShaderMap->GetFrozenContentSize())
2568     Объявляет — const FShaderMapResource* Resource = MaterialShaderMap->GetResource();
2569     Если (Resource)
2571       Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Resource->GetSizeBytes())
```

<a id="sym-1338115"></a>

## FMaterial::AddRef

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2578 · function

```
uint32 FMaterial::AddRef() const
```

AST · строки 2578–2584

```
2580 Объявляет — const int32 Refs = NumDebugRefs.Increment();
2581 Вызывает UE_CLOG(Refs <= 0, LogMaterial, Fatal, TEXT("FMaterial::AddRef, Invalid NumDebugRefs %d"), Refs)
2582 Вызывает UE_CLOGF(Refs > 5000, LogMaterial, Warning, "FMaterial::AddRef, Suspicious NumDebugRefs %d", Refs)
2583 Возвращает uint32(Refs)
```

<a id="sym-1338116"></a>

## FMaterial::Release

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2586 · function

```
uint32 FMaterial::Release() const
```

AST · строки 2586–2592

```
2588 Объявляет — const int32 Refs = NumDebugRefs.Decrement();
2589 Вызывает UE_CLOG(Refs < 0, LogMaterial, Fatal, TEXT("FMaterial::Release, Invalid NumDebugRefs %d"), Refs)
2590 Вызывает UE_CLOGF(Refs > 5000, LogMaterial, Warning, "FMaterial::Release, Suspicious NumDebugRefs %d", Refs)
2591 Возвращает uint32(Refs)
```

<a id="sym-1338117"></a>

## FMaterial::PrepareDestroy_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2595 · function

```
bool FMaterial::PrepareDestroy_GameThread()
```

AST · строки 2595–2625

```
2597 Вызывает check(IsInGameThread())
2600 Объявляет — TArray<FMaterialPSOPrecacheRequestID> TmpPrecachedPSORequestIDs;
2602 Объявляет — FScopeLock ScopeLock(&PrecachedPSORequestIDsCS);
2603 Записывает в TmpPrecachedPSORequestIDs значение MoveTemp(PrecachedPSORequestIDs)
2604 Вызывает PrecachedPSORequestIDs.Empty()
2606 Вызывает ReleasePSOPrecacheData(TmpPrecachedPSORequestIDs)
2608 Ветка препроцессора — #if WITH_EDITOR
2609   Объявляет — const bool bReleasedCompilingId = ReleaseGameThreadCompilingShaderMap();
2611   Если (GIsEditor)
2613     Объявляет — const FSetElementId FoundId = EditorLoadedMaterialResources.FindId(this);
2614     Если (FoundId.IsValidId())
2617       Вызывает EditorLoadedMaterialResources.Remove(FoundId)
2621   Возвращает bReleasedCompilingId
2622   Ветка препроцессора — #else
2623     Возвращает false
```

<a id="sym-1338118"></a>

## FMaterial::PrepareDestroy_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2627 · function

```
void FMaterial::PrepareDestroy_RenderThread()
```

AST · строки 2627–2635

```
2629 Вызывает check(IsInRenderingThread())
2631 Ветка препроцессора — #if WITH_EDITOR
2632   Записывает в RenderingThreadCompilingShaderMapId значение 0u
2633   Вызывает RenderingThreadPendingCompilerEnvironment.SafeRelease()
```

<a id="sym-1338119"></a>

## FMaterial::DeferredDelete

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2637 · function

```
void FMaterial::DeferredDelete(FMaterial * InMaterial)
```

AST · строки 2637–2657

```
2639 Если (InMaterial)
2641   Если (InMaterial->PrepareDestroy_GameThread())
2643     Объявляет — TRefCountPtr<FMaterial> Material(InMaterial);
2644     Вызывает ENQUEUE_RENDER_COMMAND(DeferredDestroyMaterial)([Material = MoveTemp(Material)](FRHICommandListImmediate& RHICmdList) mutable { FMaterial* MaterialToDelete = Material.GetReference(); MaterialToDelete->PrepareDestroy_RenderThread(); Material.SafeRelease(); delete MaterialToDelete; })
2652   Иначе
2654     Операция — delete InMaterial
```

<a id="sym-1338120"></a>

## FMaterial::DeferredDelete::__anon437ff8cf0b02

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2645 · function

```
FMaterial::DeferredDelete::__anon437ff8cf0b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2645–2650

```
2644 Захват лямбды — [Material = MoveTemp(Material)]
2646 Объявляет — FMaterial* MaterialToDelete = Material.GetReference();
2647 Вызывает MaterialToDelete->PrepareDestroy_RenderThread()
2648 Вызывает Material.SafeRelease()
2649 Операция — delete MaterialToDelete
```

<a id="sym-1338121"></a>

## FMaterial::DeleteMaterialsOnRenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2659 · function

```
void FMaterial::DeleteMaterialsOnRenderThread(TArray<TRefCountPtr<FMaterial>> & MaterialsRenderThread)
```

AST · строки 2659–2674

```
2661 Если (MaterialsRenderThread.Num() > 0)
2663   Вызывает ENQUEUE_RENDER_COMMAND(DeferredDestroyMaterialArray)([MaterialsRenderThread = MoveTemp(MaterialsRenderThread)](FRHICommandListImmediate& RHICmdList) mutable { for (TRefCountPtr<FMaterial>& Material : MaterialsRenderThread) { FMaterial* MaterialToDestroy = Material.GetReference(); MaterialToDestroy->PrepareDestroy_RenderThread(); Material.SafeRelease(); delete MaterialToDestroy; } })
```

<a id="sym-1338122"></a>

## FMaterial::DeleteMaterialsOnRenderThread::__anon437ff8cf0c02

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2664 · function

```
FMaterial::DeleteMaterialsOnRenderThread::__anon437ff8cf0c02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2664–2672

```
2663 Захват лямбды — [MaterialsRenderThread = MoveTemp(MaterialsRenderThread)]
2665 Перебор — for (TRefCountPtr<FMaterial>& Material : MaterialsRenderThread)
2667   Объявляет — FMaterial* MaterialToDestroy = Material.GetReference();
2668   Вызывает MaterialToDestroy->PrepareDestroy_RenderThread()
2669   Вызывает Material.SafeRelease()
2670   Операция — delete MaterialToDestroy
```

<a id="sym-1338123"></a>

## FMaterial::~FMaterial

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2679 · function

```
FMaterial::~FMaterial()
```

AST · строки 2679–2699

```
2681 Ветка препроцессора — #if WITH_ODSC
2682   Вызывает FODSCManager::UnregisterMaterialName(this)
2685 Ветка препроцессора — #if WITH_EDITOR
2686   Вызывает check(GameThreadCompilingShaderMapId == 0u)
2687   Вызывает check(RenderingThreadCompilingShaderMapId == 0u)
2688   Вызывает check(!RenderingThreadPendingCompilerEnvironment.IsValid())
2691 Ветка препроцессора — #if UE_CHECK_FMATERIAL_LIFETIME
2692   Объявляет — const uint32 NumRemainingRefs = GetRefCount();
2693   Вызывает UE_CLOGF(NumRemainingRefs > 0u, LogMaterial, Fatal, "%ls Leaked %d refs", *GetDebugName(), NumRemainingRefs)
2696 Ветка препроцессора — #if WITH_EDITOR
2697   Вызывает checkf(!EditorLoadedMaterialResources.Contains(this), TEXT("FMaterial is still in EditorLoadedMaterialResources when destroyed, should use FMaterial::DeferredDestroy to remove"))
```

<a id="sym-1338124"></a>

## FMaterial::SetupMaterialEnvironment

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2704 · function

```
void FMaterial::SetupMaterialEnvironment(TConstArrayView<FShaderParametersMetadata * > InUniformBufferStructs,const FUniformExpressionSet & InUniformExpressionSet,FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 2704–2957

```
2711 Перебор — for (const FShaderParametersMetadata* InUniformBufferStruct : InUniformBufferStructs)
2713   Вызывает FShaderUniformBufferParameter::ModifyCompilationEnvironment(InUniformBufferStruct->GetShaderVariableName(), *InUniformBufferStruct, GetShaderPlatform(), OutEnvironment)
2716 Если (GetMaterialDomain() == MD_Surface)
2718   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_SupportsMinimalBindless)
2722 Если (InUniformExpressionSet.UniformExternalTextureParameters.Num() > 0)
2724   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_UsesExternalTexture)
2727 Если (!Substrate::IsSubstrateEnabled())
2729   Выбор ветви — switch(GetBlendMode())
2731     Ветка BLEND_Opaque
2732     Ветка BLEND_Masked
2737       Если (!WritesEveryPixel())
2739         Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_MASKED, 1)
2741       Иначе
2743         Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_SOLID, 1)
2745       Выходит из ближайшего цикла или switch — break;
2747     Ветка BLEND_AlphaComposite
2750       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_ALPHACOMPOSITE, true)
2751       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_TRANSLUCENT, true)
2752       Выходит из ближайшего цикла или switch — break;
2754     Ветка BLEND_AlphaHoldout
2757       Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_ALPHAHOLDOUT, 1)
2758       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_TRANSLUCENT, true)
2759       Выходит из ближайшего цикла или switch — break;
2761     Ветка BLEND_TranslucentColoredTransmittance
2762     Ветка BLEND_Translucent
2763       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_TRANSLUCENT, true)
2764       Выходит из ближайшего цикла или switch — break;
2766     Ветка BLEND_Additive
2766       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_ADDITIVE, true)
2766       Выходит из ближайшего цикла или switch — break;
2767     Ветка BLEND_Modulate
2767       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_MODULATE, true)
2767       Выходит из ближайшего цикла или switch — break;
2769     Ветка default
2770       Вызывает UE_LOGF(LogMaterial, Warning, "Unknown material blend mode: %u  Setting to BLEND_Opaque",(int32)GetBlendMode())
2771       Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_SOLID, 1)
2774 Иначе
2776   Выбор ветви — switch (GetBlendMode())
2778     Ветка BLEND_Opaque
2779     Ветка BLEND_Masked
2784       Если (!WritesEveryPixel())
2786         Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_MASKED, 1)
2788       Иначе
2790         Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_SOLID, 1)
2792       Выходит из ближайшего цикла или switch — break;
2794     Ветка BLEND_Additive
2796       Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_ADDITIVE, 1)
2797       Вызывает SET_SHADER_DEFINE(OutEnvironment, SUBSTRATE_BLENDING_TRANSLUCENT_GREYTRANSMITTANCE, 1)
2798       Выходит из ближайшего цикла или switch — break;
2800     Ветка BLEND_AlphaComposite
2802       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_ALPHACOMPOSITE, true)
2803       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_TRANSLUCENT, true)
2804       Вызывает SET_SHADER_DEFINE(OutEnvironment, SUBSTRATE_BLENDING_TRANSLUCENT_GREYTRANSMITTANCE, 1)
2805       Выходит из ближайшего цикла или switch — break;
2807     Ветка BLEND_TranslucentGreyTransmittance
2809       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_TRANSLUCENT, true)
2810       Вызывает SET_SHADER_DEFINE(OutEnvironment, SUBSTRATE_BLENDING_TRANSLUCENT_GREYTRANSMITTANCE, 1)
2811       Выходит из ближайшего цикла или switch — break;
2813     Ветка BLEND_TranslucentColoredTransmittance
2815       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_TRANSLUCENT, true)
2816       Вызывает SET_SHADER_DEFINE(OutEnvironment, SUBSTRATE_BLENDING_TRANSLUCENT_COLOREDTRANSMITTANCE, 1)
2817       Выходит из ближайшего цикла или switch — break;
2819     Ветка BLEND_ColoredTransmittanceOnly
2821       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_MODULATE, true)
2822       Вызывает SET_SHADER_DEFINE(OutEnvironment, SUBSTRATE_BLENDING_COLOREDTRANSMITTANCEONLY, 1)
2823       Выходит из ближайшего цикла или switch — break;
2825     Ветка BLEND_AlphaHoldout
2827       Вызывает SET_SHADER_DEFINE_AND_COMPILE_ARGUMENT(OutEnvironment, MATERIALBLENDING_TRANSLUCENT, true)
2828       Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_ALPHAHOLDOUT, 1)
2829       Вызывает SET_SHADER_DEFINE(OutEnvironment, SUBSTRATE_BLENDING_ALPHAHOLDOUT, 1)
2830       Выходит из ближайшего цикла или switch — break;
2832     Ветка default
2833       Вызывает UE_LOGF(LogMaterial, Error, "%ls: Unkown Substrate material blend mode could not be converted to Starta. (Asset: %ls) Setting to BLEND_Opaque", *GetFriendlyName(), *GetAssetName())
2834       Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALBLENDING_SOLID, 1)
2839 Объявляет — EMaterialDecalResponse MaterialDecalResponse = (EMaterialDecalResponse)GetMaterialDecalResponse();
2842 Объявляет — int32 MaterialDecalResponseMask = 0;
2844 Выбор ветви — switch(MaterialDecalResponse)
2846   Ветка MDR_None
2846     Записывает в MaterialDecalResponseMask значение 0
2846     Выходит из ближайшего цикла или switch — break;
2847   Ветка MDR_ColorNormalRoughness
2847     Записывает в MaterialDecalResponseMask значение 1 + 2 + 4
2847     Выходит из ближайшего цикла или switch — break;
2848   Ветка MDR_Color
2848     Записывает в MaterialDecalResponseMask значение 1
2848     Выходит из ближайшего цикла или switch — break;
2849   Ветка MDR_ColorNormal
2849     Записывает в MaterialDecalResponseMask значение 1 + 2
2849     Выходит из ближайшего цикла или switch — break;
2850   Ветка MDR_ColorRoughness
2850     Записывает в MaterialDecalResponseMask значение 1 + 4
2850     Выходит из ближайшего цикла или switch — break;
2851   Ветка MDR_Normal
2851     Записывает в MaterialDecalResponseMask значение 2
2851     Выходит из ближайшего цикла или switch — break;
2852   Ветка MDR_NormalRoughness
2852     Записывает в MaterialDecalResponseMask значение 2 + 4
2852     Выходит из ближайшего цикла или switch — break;
2853   Ветка MDR_Roughness
2853     Записывает в MaterialDecalResponseMask значение 4
2853     Выходит из ближайшего цикла или switch — break;
2854   Ветка default
2855     Вызывает check(0)
2858 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALDECALRESPONSEMASK, MaterialDecalResponseMask)
2861 Выбор ветви — switch(GetRefractionMode())
2863   Ветка RM_IndexOfRefraction
2863     Вызывает SET_SHADER_DEFINE(OutEnvironment, REFRACTION_USE_INDEX_OF_REFRACTION, 1)
2863     Выходит из ближайшего цикла или switch — break;
2864   Ветка RM_PixelNormalOffset
2864     Вызывает SET_SHADER_DEFINE(OutEnvironment, REFRACTION_USE_PIXEL_NORMAL_OFFSET, 1)
2864     Выходит из ближайшего цикла или switch — break;
2865   Ветка RM_2DOffset
2865     Вызывает SET_SHADER_DEFINE(OutEnvironment, REFRACTION_USE_2D_OFFSET, 1)
2865     Выходит из ближайшего цикла или switch — break;
2866   Ветка RM_None
2866     Вызывает SET_SHADER_DEFINE(OutEnvironment, REFRACTION_USE_NONE, 1)
2866     Выходит из ближайшего цикла или switch — break;
2867   Ветка RM_IndexOfRefractionFromF0
2867     Вызывает SET_SHADER_DEFINE(OutEnvironment, REFRACTION_USE_INDEX_OF_REFRACTION_FROM_F0, 1)
2867     Выходит из ближайшего цикла или switch — break;
2868   Ветка default
2869     Вызывает UE_LOGF(LogMaterial, Warning, "Unknown material refraction mode: %u  Setting to RM_IndexOfRefraction",(int32)GetRefractionMode())
2870     Вызывает SET_SHADER_DEFINE(OutEnvironment, REFRACTION_USE_INDEX_OF_REFRACTION, 1)
2873 Вызывает SET_SHADER_DEFINE(OutEnvironment, USE_DITHERED_LOD_TRANSITION_FROM_MATERIAL, IsDitheredLODTransition())
2874 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_TWOSIDED, IsTwoSided())
2875 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_ISTHINSURFACE, IsThinSurface())
2876 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_TANGENTSPACENORMAL, IsTangentSpaceNormal())
2877 Вызывает SET_SHADER_DEFINE(OutEnvironment, GENERATE_SPHERICAL_PARTICLE_NORMALS,ShouldGenerateSphericalParticleNormals())
2878 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_USES_SCENE_COLOR_COPY, RequiresSceneColorCopy_GameThread())
2879 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_USE_PREINTEGRATED_GF, IsUsingPreintegratedGFForSimpleIBL())
2880 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_HQ_FORWARD_REFLECTION_CAPTURES, IsUsingHQForwardReflections())
2881 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_FORWARD_BLENDS_SKYLIGHT_CUBEMAPS, GetForwardBlendsSkyLightCubemaps())
2882 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_PLANAR_FORWARD_REFLECTIONS, IsUsingPlanarForwardReflections())
2883 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_NONMETAL, IsNonmetal())
2884 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_USE_LM_DIRECTIONALITY, UseLmDirectionality())
2885 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_SSR, ShouldDoSSR() && IsTranslucentBlendMode(GetBlendMode()))
2886 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_CONTACT_SHADOWS, ShouldDoContactShadows() && IsTranslucentBlendMode(GetBlendMode()))
2887 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_DITHER_OPACITY_MASK, IsDitherMasked())
2888 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_NORMAL_CURVATURE_TO_ROUGHNESS, UseNormalCurvatureToRoughness() ? 1 : 0)
2889 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_ALLOW_NEGATIVE_EMISSIVECOLOR, AllowNegativeEmissiveColor())
2890 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_OUTPUT_OPACITY_AS_ALPHA, GetBlendableOutputAlpha())
2891 Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENT_SHADOW_WITH_MASKED_OPACITY, GetCastDynamicShadowAsMasked())
2892 Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENT_WRITING_VELOCITY, IsTranslucencyWritingVelocity())
2893 Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENCY_VELOCITY_FROM_DEPTH, IsTranslucencyWritingVelocity() && IsTranslucencyVelocityFromDepth())
2894 Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENT_WRITING_FRONT_LAYER_TRANSPARENCY, IsTranslucencyWritingFrontLayerTransparency())
2895 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_USE_ALPHA_TO_COVERAGE, IsUsingAlphaToCoverage() ? 1 : 0)
2896 Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_TRANSLUCENT_PASS_AFTERMOTIONBLUR, IsTranslucencyAfterMotionBlurEnabled() ? 1 : 0)
2898 Объявляет — bool bFullPrecisionInMaterial = false;
2899 Объявляет — bool bFullPrecisionInPS = false;
2901 Вызывает GetOutputPrecision(GetMaterialFloatPrecisionMode(), bFullPrecisionInPS, bFullPrecisionInMaterial)
2903 Если (bFullPrecisionInMaterial)
2905   Вызывает SET_SHADER_DEFINE(OutEnvironment, FORCE_MATERIAL_FLOAT_FULL_PRECISION, 1)
2908 Обновляет OutEnvironment.FullPrecisionInPS операцией |= с bFullPrecisionInPS
2910 Выбор ветви — switch(GetMaterialDomain())
2912   Ветка MD_Surface
2912     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_DOMAIN_SURFACE, 1)
2912     Выходит из ближайшего цикла или switch — break;
2913   Ветка MD_DeferredDecal
2913     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_DOMAIN_DEFERREDDECAL, 1)
2913     Выходит из ближайшего цикла или switch — break;
2914   Ветка MD_LightFunction
2914     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_DOMAIN_LIGHTFUNCTION, 1)
2914     Выходит из ближайшего цикла или switch — break;
2915   Ветка MD_Volume
2915     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_DOMAIN_VOLUME, 1)
2915     Выходит из ближайшего цикла или switch — break;
2916   Ветка MD_PostProcess
2916     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_DOMAIN_POSTPROCESS, 1)
2916     Выходит из ближайшего цикла или switch — break;
2917   Ветка MD_UI
2917     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_DOMAIN_UI, 1)
2917     Выходит из ближайшего цикла или switch — break;
2918   Ветка default
2919     Вызывает UE_LOGF(LogMaterial, Warning, "Unknown material domain: %u  Setting to MD_Surface",(int32)GetMaterialDomain())
2920     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIAL_DOMAIN_SURFACE, 1)
2921 Операция — ;
2923 Если (IsTranslucentBlendMode(GetBlendMode()))
2925   Выбор ветви — switch(GetTranslucencyLightingMode())
2927     Ветка TLM_VolumetricNonDirectional
2927       Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL, 1)
2927       Выходит из ближайшего цикла или switch — break;
2928     Ветка TLM_VolumetricDirectional
2928       Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENCY_LIGHTING_VOLUMETRIC_DIRECTIONAL, 1)
2928       Выходит из ближайшего цикла или switch — break;
2929     Ветка TLM_VolumetricPerVertexNonDirectional
2929       Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL, 1)
2929       Выходит из ближайшего цикла или switch — break;
2930     Ветка TLM_VolumetricPerVertexDirectional
2930       Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_DIRECTIONAL, 1)
2930       Выходит из ближайшего цикла или switch — break;
2931     Ветка TLM_Surface
2931       Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENCY_LIGHTING_SURFACE_LIGHTINGVOLUME, 1)
2931       Выходит из ближайшего цикла или switch — break;
2932     Ветка TLM_SurfacePerPixelLighting
2932       Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING, 1)
2932       Выходит из ближайшего цикла или switch — break;
2934     Ветка default
2935       Вызывает UE_LOGF(LogMaterial, Warning, "Unknown lighting mode: %u",(int32)GetTranslucencyLightingMode())
2936       Вызывает SET_SHADER_DEFINE(OutEnvironment, TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL, 1)
2936       Выходит из ближайшего цикла или switch — break;
2937   Операция — ;
2940 Если ( IsUsedWithEditorCompositing() )
2942   Вызывает SET_SHADER_DEFINE(OutEnvironment, EDITOR_PRIMITIVE_MATERIAL, 1)
2945 Вызывает SET_SHADER_DEFINE(OutEnvironment, USE_STENCIL_LOD_DITHER_DEFAULT, IsStencilForLODDitherEnabled(GetShaderPlatform()) != 0 ? 1 : 0)
2948 Выбор ветви — switch (GetMaterialDomain())
2950   Ветка MD_Surface
2950     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALDOMAIN_SURFACE, 1)
2950     Выходит из ближайшего цикла или switch — break;
2951   Ветка MD_DeferredDecal
2951     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALDOMAIN_DEFERREDDECAL, 1)
2951     Выходит из ближайшего цикла или switch — break;
2952   Ветка MD_LightFunction
2952     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALDOMAIN_LIGHTFUNCTION, 1)
2952     Выходит из ближайшего цикла или switch — break;
2953   Ветка MD_PostProcess
2953     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALDOMAIN_POSTPROCESS, 1)
2953     Выходит из ближайшего цикла или switch — break;
2954   Ветка MD_UI
2954     Вызывает SET_SHADER_DEFINE(OutEnvironment, MATERIALDOMAIN_UI, 1)
2954     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338125"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2964 · function

```
bool FMaterial::CacheShaders(EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

Возвращает результат CacheShaders с аргументами PrecompileMode, TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2964–2967

```
2966 Возвращает CacheShaders(PrecompileMode, TargetPlatform)
```

<a id="sym-1338126"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2969 · function

```
bool FMaterial::CacheShaders(EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

AST · строки 2969–2975

```
2971 Объявляет — FAllowCachingStaticParameterValues AllowCachingStaticParameterValues(*this);
2972 Объявляет — FMaterialShaderMapId NoStaticParametersId;
2973 Вызывает BuildShaderMapId(NoStaticParametersId, TargetPlatform)
2974 Возвращает CacheShaders(NoStaticParametersId, PrecompileMode, TargetPlatform)
```

<a id="sym-1338127"></a>

## FMaterial::BeginCacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2982 · function

```
void FMaterial::BeginCacheShaders(const FMaterialShaderMapId & ShaderMapId,EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform,TUniqueFunction<void (bool bSuccess)> && CompletionCallback)
```

AST · строки 2982–2985

```
2984 Вызывает BeginCacheShaders(ShaderMapId, PrecompileMode, TargetPlatform, MoveTemp(CompletionCallback))
```

<a id="sym-1338128"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2987 · function

```
bool FMaterial::CacheShaders(const FMaterialShaderMapId & ShaderMapId,EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

Возвращает результат CacheShaders с аргументами ShaderMapId, PrecompileMode, TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2987–2990

```
2989 Возвращает CacheShaders(ShaderMapId, PrecompileMode, TargetPlatform)
```

<a id="sym-1338129"></a>

## FMaterial::BeginCacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 2994 · function

```
void FMaterial::BeginCacheShaders(const FMaterialShaderMapId & ShaderMapId,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform,TUniqueFunction<void (bool bSuccess)> && CompletionCallback)
```

Текст тела в диапазоне Ctags · строки 2994–3281

```
2996 Строка реализации — TRACE_CPUPROFILER_EVENT_SCOPE(FMaterial::BeginCacheShaders);
2997 Директива препроцессора — #else
2998 Строка реализации — bool FMaterial::CacheShaders(const FMaterialShaderMapId& ShaderMapId, EMaterialShaderPrecompileMode PrecompileMode, const ITargetPlatform* TargetPlatform)
3000 Строка реализации — TRACE_CPUPROFILER_EVENT_SCOPE(FMaterial::CacheShaders);
3001 Директива препроцессора — #endif
3002 Строка реализации — UE_CLOGF(!ShaderMapId.IsValid(), LogMaterial, Warning, "Invalid shader map ID caching shaders for '%ls', will use default material.", *GetFriendlyName());
3003 Директива препроцессора — #if WITH_EDITOR
3004 Строка реализации — DebugGroupName = GetUniqueAssetName(ShaderMapId) / LexToString(GetQualityLevel());
3006 Строка реализации — FString DDCKeyHash;
3009 Строка реализации — FinishCacheShaders();
3011 Строка реализации — bool bBeginFoundCompiling = false;
3012 Директива препроцессора — #endif // WITH_EDITOR
3015 Условие в исходнике — if (bContainsInlineShaders)
3017 Строка реализации — TRefCountPtr<FMaterialShaderMap> ExistingShaderMap = nullptr;
3019 Условие в исходнике — if (GameThreadShaderMap)
3023 Строка реализации — ExistingShaderMap = FMaterialShaderMap::FindId(GameThreadShaderMap->GetShaderMapId(), GetShaderPlatform());
3027 Условие в исходнике — if (ExistingShaderMap)
3029 Строка реализации — SetGameThreadShaderMap(ExistingShaderMap);
3031 Альтернативная ветвь — else if (GameThreadShaderMap)
3034 Строка реализации — UpdateInlineShaderMapIsComplete();
3035 Строка реализации — GameThreadShaderMap->Register(GetShaderPlatform());
3038 Альтернативная ветвь — else
3040 Директива препроцессора — #if WITH_EDITOR
3041 Условие в исходнике — if (AllowShaderCompiling())
3043 Строка реализации — TRefCountPtr<FMaterialShaderMap> ShaderMap = FMaterialShaderMap::FindId(ShaderMapId, GetShaderPlatform());
3044 Условие в исходнике — if (ShaderMap)
3048 Условие в исходнике — if (ShaderMap->GetCompilingId() != 0u)
3050 Строка реализации — SetCompilingShaderMap(ShaderMap);
3051 Строка реализации — ShaderMap = ShaderMap->GetFinalizedClone();
3052 Строка реализации — bBeginFoundCompiling = true;
3057 Строка реализации — const bool bSkipCompilationOnPostLoad = IsMaterialMapDDCEnabled() == false;
3061 Условие в исходнике — if (!ShaderMap && !FPlatformProperties::RequiresCookedData())
3063 Условие в исходнике — if (bSkipCompilationOnPostLoad == false || IsRequiredComplete())
3065 Строка реализации — TRefCountPtr<FMaterialShaderMap> LoadedShaderMap;
3066 Строка реализации — CacheShadersPending = FMaterialShaderMap::BeginLoadFromDerivedDataCache(this, ShaderMapId, GetShaderPlatform(), TargetPlatform, LoadedShaderMap, DDCKeyHash);
3070 Строка реализации — check(!ShaderMap || ShaderMap->GetFrozenContentSize() > 0u);
3071 Строка реализации — SetGameThreadShaderMap(ShaderMap);
3073 Директива препроцессора — #endif // WITH_EDITOR
3079 Директива препроцессора — #if WITH_EDITOR
3080 Строка реализации — CacheShadersCompletion = [this, ShaderMapId, DDCKeyHash, bBeginFoundCompiling, PrecompileMode, TargetPlatform, CompletionCallback = MoveTemp(CompletionCallback)]() {
3082 Строка реализации — ON_SCOPE_EXIT{ CacheShadersCompletion.Reset(); };
3084 Строка реализации — bool bFoundCompiling = bBeginFoundCompiling;
3085 Условие в исходнике — if (!GameThreadShaderMap)
3087 Строка реализации — TRefCountPtr<FMaterialShaderMap> ShaderMap;
3088 Условие в исходнике — if (CacheShadersPending.IsValid()) // we started a load above, check the result
3090 Строка реализации — ShaderMap = CacheShadersPending->Get();
3091 Строка реализации — CacheShadersPending.Reset();
3094 Условие в исходнике — if (!ShaderMap) // if we still don't have a shader map it wasn't initially in the inprocess cache and also was not in the DDC
3099 Строка реализации — ShaderMap = FMaterialShaderMap::FindId(ShaderMapId, GetShaderPlatform());
3100 Условие в исходнике — if (ShaderMap)
3105 Условие в исходнике — if (ShaderMap->GetCompilingId() != 0u)
3107 Строка реализации — SetCompilingShaderMap(ShaderMap);
3108 Строка реализации — ShaderMap = ShaderMap->GetFinalizedClone();
3109 Строка реализации — bFoundCompiling = true;
3113 Строка реализации — check(!ShaderMap || ShaderMap->GetFrozenContentSize() > 0u);
3114 Строка реализации — SetGameThreadShaderMap(ShaderMap);
3118 Условие в исходнике — if (GameThreadShaderMap)
3120 Строка реализации — GameThreadShaderMap->AssociateWithAsset(GetAssetPath());
3122 Директива препроцессора — #endif
3124 Строка реализации — UMaterialInterface* MaterialInterface = GetMaterialInterface();
3125 Строка реализации — const bool bMaterialInstance = MaterialInterface && MaterialInterface->IsA(UMaterialInstance::StaticClass());
3126 Строка реализации — const bool bRequiredComplete = !bMaterialInstance && IsRequiredComplete();
3129 Строка реализации — bool bShaderMapValid = (bool)GameThreadShaderMap;
3130 Директива препроцессора — #if WITH_EDITOR
3131 Условие в исходнике — if (bShaderMapValid && bRequiredComplete && !bFoundCompiling)
3132 Директива препроцессора — #else
3133 Условие в исходнике — if (bShaderMapValid && bRequiredComplete)
3134 Директива препроцессора — #endif
3140 Строка реализации — bool bAssumeShaderMapIsComplete = false;
3141 Директива препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
3142 Строка реализации — bAssumeShaderMapIsComplete = FPlatformProperties::RequiresCookedData();
3143 Директива препроцессора — #endif
3144 Строка реализации — bShaderMapValid = bAssumeShaderMapIsComplete || GameThreadShaderMap->IsComplete(this, false);
3147 Условие в исходнике — if (!bShaderMapValid)
3150 Условие в исходнике — if (bContainsInlineShaders || FPlatformProperties::RequiresCookedData() || !AllowShaderCompiling())
3152 Условие в исходнике — if (bRequiredComplete)
3154 Строка реализации — UMaterialInterface* Interface = GetMaterialInterface();
3155 Строка реализации — FString Instance;
3156 Условие в исходнике — if (Interface)
3158 Строка реализации — Instance = Interface->GetPathName();
3162 Строка реализации — UE_LOGF(LogMaterial, Fatal,"Failed to find shader map for default material %ls(%ls)! Please make sure cooking was successful (%ls inline shaders, %ls GTSM)",
3163 Строка реализации — *GetFriendlyName(),
3164 Строка реализации — *Instance,
3165 Строка реализации — bContainsInlineShaders ? TEXT("Contains") : TEXT("No"),
3166 Строка реализации — GameThreadShaderMap ? TEXT("has") : TEXT("null")
3167 Строка реализации — );
3169 Альтернативная ветвь — else
3171 Строка реализации — UE_LOGF(LogMaterial, Log, "Can't compile %ls with cooked content, will use default material instead", *GetFriendlyName());
3175 Строка реализации — SetGameThreadShaderMap(nullptr);
3177 Альтернативная ветвь — else
3179 Строка реализации — const bool bSkipCompilationForODSC = !RequiresSynchronousCompilation() && (GShaderCompilingManager->IsShaderCompilationSkipped() || (IsMaterialMapDDCEnabled() == false));
3181 Условие в исходнике — if (!bSkipCompilationForODSC)
3183 Строка реализации — const TCHAR* ShaderMapCondition;
3184 Условие в исходнике — if (GameThreadShaderMap)
3186 Строка реализации — ShaderMapCondition = TEXT("Incomplete");
3188 Альтернативная ветвь — else
3190 Строка реализации — ShaderMapCondition = TEXT("Missing");
3192 Директива препроцессора — #if WITH_EDITOR
3193 Строка реализации — FString ShaderPlatformName = FGenericDataDrivenShaderPlatformInfo::GetName(GetShaderPlatform()).ToString();
3194 Строка реализации — UE_LOGF(LogMaterial, Display, "%ls cached shadermap for %ls in %ls, %ls, %ls, %ls (DDC key hash: %ls), compiling. %ls",
3195 Строка реализации — ShaderMapCondition,
3196 Строка реализации — *GetFullPath(),
3197 Строка реализации — *ShaderPlatformName,
3198 Строка реализации — *LexToString(ShaderMapId.QualityLevel),
3199 Строка реализации — *LexToString(ShaderMapId.FeatureLevel),
3200 Строка реализации — ShaderMapId.LayoutParams.WithEditorOnly() ? TEXT("Editor") : TEXT("Game"),
3201 Строка реализации — *DDCKeyHash,
3202 Строка реализации — IsSpecialEngineMaterial() ? TEXT("Is special engine material.") : TEXT("")
3203 Строка реализации — );
3204 Директива препроцессора — #else
3205 Строка реализации — UE_LOGF(LogMaterial, Display, "%ls cached shader map for material %ls, compiling. %ls",
3206 Строка реализации — ShaderMapCondition,
3207 Строка реализации — *GetAssetName(),
3208 Строка реализации — IsSpecialEngineMaterial() ? TEXT("Is special engine material.") : TEXT("")
3209 Строка реализации — );
3210 Директива препроцессора — #endif
3213 Директива препроцессора — #if WITH_EDITORONLY_DATA
3214 Строка реализации — FStaticParameterSet StaticParameterSet;
3215 Строка реализации — GetStaticParameterSet(StaticParameterSet);
3219 Строка реализации — bShaderMapValid = BeginCompileShaderMap(ShaderMapId, StaticParameterSet, PrecompileMode, TargetPlatform);
3220 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
3222 Условие в исходнике — if (!bShaderMapValid)
3225 Строка реализации — SetGameThreadShaderMap(nullptr);
3227 Директива препроцессора — #if WITH_EDITOR
3228 Условие в исходнике — if (IsDefaultMaterial())
3230 Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
3233 Строка реализации — UE_LOGF(LogMaterial, Warning, "	%ls", *CompileErrors[ErrorIndex]);
3237 Условие в исходнике — if (AreShaderErrorsFatal())
3239 Строка реализации — UE_LOGF(LogMaterial, Fatal, "Failed to compile default material %ls!", *GetFriendlyName());
3241 Альтернативная ветвь — else
3243 Строка реализации — UE_LOGF(LogMaterial, Error, "Failed to compile default material %ls!", *GetFriendlyName());
3246 Директива препроцессора — #endif // WITH_EDITOR
3250 Альтернативная ветвь — else
3252 Директива препроцессора — #if WITH_EDITOR
3254 Условие в исходнике — if (AllowShaderCompiling() &&
3255 Строка реализации — !IsGameThreadShaderMapComplete() &&
3256 Строка реализации — (PrecompileMode != EMaterialShaderPrecompileMode::None))
3259 Строка реализации — SubmitCompileJobs_GameThread(EShaderCompileJobPriority::High);
3261 Альтернативная ветвь — else
3264 Строка реализации — CompileErrors.Empty();
3265 Строка реализации — ErrorExpressions.Empty();
3267 Директива препроцессора — #endif // WITH_EDITOR
3270 Директива препроцессора — #if WITH_EDITOR
3271 Условие в исходнике — if (CompletionCallback)
3273 Строка реализации — CompletionCallback(bShaderMapValid);
3275 Директива препроцессора — #endif
3276 Возвращает — return bShaderMapValid;
3278 Директива препроцессора — #if WITH_EDITOR
3279 Строка реализации — }; // Close the lambda
3280 Директива препроцессора — #endif
```

<a id="sym-1338130"></a>

## FMaterial::BeginCacheShaders::__anon437ff8cf0d02

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3080 · function

```
FMaterial::BeginCacheShaders::__anon437ff8cf0d02()
```

Текст тела в диапазоне Ctags · строки 3080–3279

```
3082 Строка реализации — ON_SCOPE_EXIT{ CacheShadersCompletion.Reset(); };
3084 Строка реализации — bool bFoundCompiling = bBeginFoundCompiling;
3085 Условие в исходнике — if (!GameThreadShaderMap)
3087 Строка реализации — TRefCountPtr<FMaterialShaderMap> ShaderMap;
3088 Условие в исходнике — if (CacheShadersPending.IsValid()) // we started a load above, check the result
3090 Строка реализации — ShaderMap = CacheShadersPending->Get();
3091 Строка реализации — CacheShadersPending.Reset();
3094 Условие в исходнике — if (!ShaderMap) // if we still don't have a shader map it wasn't initially in the inprocess cache and also was not in the DDC
3099 Строка реализации — ShaderMap = FMaterialShaderMap::FindId(ShaderMapId, GetShaderPlatform());
3100 Условие в исходнике — if (ShaderMap)
3105 Условие в исходнике — if (ShaderMap->GetCompilingId() != 0u)
3107 Строка реализации — SetCompilingShaderMap(ShaderMap);
3108 Строка реализации — ShaderMap = ShaderMap->GetFinalizedClone();
3109 Строка реализации — bFoundCompiling = true;
3113 Строка реализации — check(!ShaderMap || ShaderMap->GetFrozenContentSize() > 0u);
3114 Строка реализации — SetGameThreadShaderMap(ShaderMap);
3118 Условие в исходнике — if (GameThreadShaderMap)
3120 Строка реализации — GameThreadShaderMap->AssociateWithAsset(GetAssetPath());
3122 Директива препроцессора — #endif
3124 Строка реализации — UMaterialInterface* MaterialInterface = GetMaterialInterface();
3125 Строка реализации — const bool bMaterialInstance = MaterialInterface && MaterialInterface->IsA(UMaterialInstance::StaticClass());
3126 Строка реализации — const bool bRequiredComplete = !bMaterialInstance && IsRequiredComplete();
3129 Строка реализации — bool bShaderMapValid = (bool)GameThreadShaderMap;
3130 Директива препроцессора — #if WITH_EDITOR
3131 Условие в исходнике — if (bShaderMapValid && bRequiredComplete && !bFoundCompiling)
3132 Директива препроцессора — #else
3133 Условие в исходнике — if (bShaderMapValid && bRequiredComplete)
3134 Директива препроцессора — #endif
3140 Строка реализации — bool bAssumeShaderMapIsComplete = false;
3141 Директива препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
3142 Строка реализации — bAssumeShaderMapIsComplete = FPlatformProperties::RequiresCookedData();
3143 Директива препроцессора — #endif
3144 Строка реализации — bShaderMapValid = bAssumeShaderMapIsComplete || GameThreadShaderMap->IsComplete(this, false);
3147 Условие в исходнике — if (!bShaderMapValid)
3150 Условие в исходнике — if (bContainsInlineShaders || FPlatformProperties::RequiresCookedData() || !AllowShaderCompiling())
3152 Условие в исходнике — if (bRequiredComplete)
3154 Строка реализации — UMaterialInterface* Interface = GetMaterialInterface();
3155 Строка реализации — FString Instance;
3156 Условие в исходнике — if (Interface)
3158 Строка реализации — Instance = Interface->GetPathName();
3162 Строка реализации — UE_LOGF(LogMaterial, Fatal,"Failed to find shader map for default material %ls(%ls)! Please make sure cooking was successful (%ls inline shaders, %ls GTSM)",
3163 Строка реализации — *GetFriendlyName(),
3164 Строка реализации — *Instance,
3165 Строка реализации — bContainsInlineShaders ? TEXT("Contains") : TEXT("No"),
3166 Строка реализации — GameThreadShaderMap ? TEXT("has") : TEXT("null")
3167 Строка реализации — );
3169 Альтернативная ветвь — else
3171 Строка реализации — UE_LOGF(LogMaterial, Log, "Can't compile %ls with cooked content, will use default material instead", *GetFriendlyName());
3175 Строка реализации — SetGameThreadShaderMap(nullptr);
3177 Альтернативная ветвь — else
3179 Строка реализации — const bool bSkipCompilationForODSC = !RequiresSynchronousCompilation() && (GShaderCompilingManager->IsShaderCompilationSkipped() || (IsMaterialMapDDCEnabled() == false));
3181 Условие в исходнике — if (!bSkipCompilationForODSC)
3183 Строка реализации — const TCHAR* ShaderMapCondition;
3184 Условие в исходнике — if (GameThreadShaderMap)
3186 Строка реализации — ShaderMapCondition = TEXT("Incomplete");
3188 Альтернативная ветвь — else
3190 Строка реализации — ShaderMapCondition = TEXT("Missing");
3192 Директива препроцессора — #if WITH_EDITOR
3193 Строка реализации — FString ShaderPlatformName = FGenericDataDrivenShaderPlatformInfo::GetName(GetShaderPlatform()).ToString();
3194 Строка реализации — UE_LOGF(LogMaterial, Display, "%ls cached shadermap for %ls in %ls, %ls, %ls, %ls (DDC key hash: %ls), compiling. %ls",
3195 Строка реализации — ShaderMapCondition,
3196 Строка реализации — *GetFullPath(),
3197 Строка реализации — *ShaderPlatformName,
3198 Строка реализации — *LexToString(ShaderMapId.QualityLevel),
3199 Строка реализации — *LexToString(ShaderMapId.FeatureLevel),
3200 Строка реализации — ShaderMapId.LayoutParams.WithEditorOnly() ? TEXT("Editor") : TEXT("Game"),
3201 Строка реализации — *DDCKeyHash,
3202 Строка реализации — IsSpecialEngineMaterial() ? TEXT("Is special engine material.") : TEXT("")
3203 Строка реализации — );
3204 Директива препроцессора — #else
3205 Строка реализации — UE_LOGF(LogMaterial, Display, "%ls cached shader map for material %ls, compiling. %ls",
3206 Строка реализации — ShaderMapCondition,
3207 Строка реализации — *GetAssetName(),
3208 Строка реализации — IsSpecialEngineMaterial() ? TEXT("Is special engine material.") : TEXT("")
3209 Строка реализации — );
3210 Директива препроцессора — #endif
3213 Директива препроцессора — #if WITH_EDITORONLY_DATA
3214 Строка реализации — FStaticParameterSet StaticParameterSet;
3215 Строка реализации — GetStaticParameterSet(StaticParameterSet);
3219 Строка реализации — bShaderMapValid = BeginCompileShaderMap(ShaderMapId, StaticParameterSet, PrecompileMode, TargetPlatform);
3220 Директива препроцессора — #endif // WITH_EDITORONLY_DATA
3222 Условие в исходнике — if (!bShaderMapValid)
3225 Строка реализации — SetGameThreadShaderMap(nullptr);
3227 Директива препроцессора — #if WITH_EDITOR
3228 Условие в исходнике — if (IsDefaultMaterial())
3230 Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
3233 Строка реализации — UE_LOGF(LogMaterial, Warning, "	%ls", *CompileErrors[ErrorIndex]);
3237 Условие в исходнике — if (AreShaderErrorsFatal())
3239 Строка реализации — UE_LOGF(LogMaterial, Fatal, "Failed to compile default material %ls!", *GetFriendlyName());
3241 Альтернативная ветвь — else
3243 Строка реализации — UE_LOGF(LogMaterial, Error, "Failed to compile default material %ls!", *GetFriendlyName());
3246 Директива препроцессора — #endif // WITH_EDITOR
3250 Альтернативная ветвь — else
3252 Директива препроцессора — #if WITH_EDITOR
3254 Условие в исходнике — if (AllowShaderCompiling() &&
3255 Строка реализации — !IsGameThreadShaderMapComplete() &&
3256 Строка реализации — (PrecompileMode != EMaterialShaderPrecompileMode::None))
3259 Строка реализации — SubmitCompileJobs_GameThread(EShaderCompileJobPriority::High);
3261 Альтернативная ветвь — else
3264 Строка реализации — CompileErrors.Empty();
3265 Строка реализации — ErrorExpressions.Empty();
3267 Директива препроцессора — #endif // WITH_EDITOR
3270 Директива препроцессора — #if WITH_EDITOR
3271 Условие в исходнике — if (CompletionCallback)
3273 Строка реализации — CompletionCallback(bShaderMapValid);
3275 Директива препроцессора — #endif
3276 Возвращает — return bShaderMapValid;
3278 Директива препроцессора — #if WITH_EDITOR
```

<a id="sym-1338131"></a>

## FMaterial::GetUniqueAssetName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3285 · function

```
FString FMaterial::GetUniqueAssetName(EShaderPlatform Platform,const FMaterialShaderMapId & ShaderMapId) const
```

Возвращает результат GetUniqueAssetName с аргументами ShaderMapId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3285–3288

```
3287 Возвращает GetUniqueAssetName(ShaderMapId)
```

<a id="sym-1338132"></a>

## FMaterial::GetUniqueAssetName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3290 · function

```
FString FMaterial::GetUniqueAssetName(const FMaterialShaderMapId & ShaderMapId) const
```

AST · строки 3290–3304

```
3292 Объявляет — FXxHash64Builder Hasher;
3295 Объявляет — FMaterialKeyGeneratorContext KeyGenCtx([&Hasher](const void* Data, uint64 Size) { Hasher.Update(Data, Size); }, GetShaderPlatform());
3296 Вызывает KeyGenCtx.RemoveFlags(EMaterialKeyInclude::SourceAndMaterialState | EMaterialKeyInclude::Globals | EMaterialKeyInclude::ShaderDependencies)
3297 Вызывает const_cast<FMaterialShaderMapId&>(ShaderMapId).RecordAndEmit(KeyGenCtx)
3301 Объявляет — FString BaseMaterialPath = GetBaseMaterialPathName();
3302 Вызывает Hasher.Update(BaseMaterialPath.GetCharArray().GetData(), BaseMaterialPath.Len() * sizeof(TCHAR))
3303 Возвращает FString::Printf(TEXT("%s_%llx"), *GetFriendlyName(), Hasher.Finalize().Hash)
```

<a id="sym-1338133"></a>

## FMaterial::GetUniqueAssetName::__anon437ff8cf0e02

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3295 · function

```
FMaterial::GetUniqueAssetName::__anon437ff8cf0e02(const void* Data, uint64 Size)
```

Лямбда AST · строки 3295–3295

```
3295 Захват лямбды — [&Hasher]
3295 Вызывает Hasher.Update(Data, Size)
```

<a id="sym-1338134"></a>

## FMaterial::CollectPSOs

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3310 · function

```
FGraphEventArray FMaterial::CollectPSOs(ERHIFeatureLevel::Type InFeatureLevel,const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const FPSOPrecacheParams & PreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

Возвращает результат CollectPSOs с аргументами VertexFactoryDataList, PreCacheParams, Priority, OutMaterialPSORequestIDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3310–3313

```
3312 Возвращает CollectPSOs(VertexFactoryDataList, PreCacheParams, Priority, OutMaterialPSORequestIDs)
```

<a id="sym-1338135"></a>

## FMaterial::CollectPSOs

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3315 · function

```
FGraphEventArray FMaterial::CollectPSOs(const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const FPSOPrecacheParams & PreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

AST · строки 3315–3349

```
3317 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterial::CollectPSOs)
3319 Объявляет — FGraphEventArray GraphEvents;
3320 Если (GameThreadShaderMap == nullptr)
3322   Возвращает GraphEvents
3325 Перебор — for (const FPSOPrecacheVertexFactoryData& VFData : VertexFactoryDataList)
3327   Если (!VFData.VertexFactoryType->SupportsPSOPrecaching())
3329     Переходит к следующей итерации — continue;
3332   Объявляет — FMaterialPSOPrecacheParams Params;
3333   Записывает в Params.FeatureLevel значение FeatureLevel
3334   Записывает в Params.Material значение this
3335   Записывает в Params.VertexFactoryData значение VFData
3336   Записывает в Params.PrecachePSOParams значение PreCacheParams
3338   Объявляет — FMaterialPSOPrecacheRequestID RequestID = PrecacheMaterialPSOs(Params, Priority, GraphEvents);
3339   Если (RequestID != INDEX_NONE)
3341     Вызывает OutMaterialPSORequestIDs.AddUnique(RequestID)
3344     Объявляет — FScopeLock ScopeLock(&PrecachedPSORequestIDsCS);
3345     Вызывает PrecachedPSORequestIDs.AddUnique(RequestID)
3348 Возвращает GraphEvents
```

<a id="sym-1338136"></a>

## FMaterial::GetMaterialPSOPrecacheRequestIDs

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3351 · function

```
TArray<FMaterialPSOPrecacheRequestID> FMaterial::GetMaterialPSOPrecacheRequestIDs() const
```

AST · строки 3351–3359

```
3353 Объявляет — TArray<FMaterialPSOPrecacheRequestID> TmpPrecachedPSORequestIDs;
3355 Объявляет — FScopeLock ScopeLock(&PrecachedPSORequestIDsCS);
3356 Записывает в TmpPrecachedPSORequestIDs значение PrecachedPSORequestIDs
3358 Возвращает TmpPrecachedPSORequestIDs
```

<a id="sym-1338137"></a>

## FMaterial::ClearPrecachedPSORequestIDs

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3361 · function

```
void FMaterial::ClearPrecachedPSORequestIDs()
```

AST · строки 3361–3365

```
3363 Объявляет — FScopeLock ScopeLock(&PrecachedPSORequestIDsCS);
3364 Вызывает PrecachedPSORequestIDs.Empty()
```

<a id="sym-1338138"></a>

## FMaterial::BeginCacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3370 · function

```
void FMaterial::BeginCacheShaders(EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform,TUniqueFunction<void (bool bSuccess)> && CompletionCallback)
```

AST · строки 3370–3373

```
3372 Вызывает BeginCacheShaders(PrecompileMode, TargetPlatform, MoveTemp(CompletionCallback))
```

<a id="sym-1338139"></a>

## FMaterial::BeginCacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3375 · function

```
void FMaterial::BeginCacheShaders(EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform,TUniqueFunction<void (bool bSuccess)> && CompletionCallback)
```

AST · строки 3375–3381

```
3377 Объявляет — FAllowCachingStaticParameterValues AllowCachingStaticParameterValues(*this);
3378 Объявляет — FMaterialShaderMapId NoStaticParametersId;
3379 Вызывает BuildShaderMapId(NoStaticParametersId, TargetPlatform)
3380 Возвращает BeginCacheShaders(NoStaticParametersId, PrecompileMode, TargetPlatform, MoveTemp(CompletionCallback))
```

<a id="sym-1338140"></a>

## FMaterial::IsCachingShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3383 · function

```
bool FMaterial::IsCachingShaders() const
```

AST · строки 3383–3386

```
3385 Возвращает CacheShadersCompletion || CacheShadersPending.IsValid()
```

<a id="sym-1338141"></a>

## FMaterial::FinishCacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3388 · function

```
bool FMaterial::FinishCacheShaders() const
```

AST с фрагментами · строки 3388–3400

```
3390 Фрагмент с неоднозначным синтаксисом — COOK_STAT(FScopedDurationTimer BlockingTimer(MaterialSharedCookStats::FinishCacheShadersSec))
3390 Операция — ;
3392 Если (CacheShadersCompletion)
3394   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FinishCacheShaders)
3396   Возвращает CacheShadersCompletion()
3399 Возвращает false
```

<a id="sym-1338142"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3403 · function

```
bool FMaterial::CacheShaders(const FMaterialShaderMapId & ShaderMapId,EShaderPlatform Platform,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

Возвращает результат CacheShaders с аргументами ShaderMapId, PrecompileMode, TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3403–3406

```
3405 Возвращает CacheShaders(ShaderMapId, PrecompileMode, TargetPlatform)
```

<a id="sym-1338143"></a>

## FMaterial::CacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3408 · function

```
bool FMaterial::CacheShaders(const FMaterialShaderMapId & ShaderMapId,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

AST · строки 3408–3413

```
3410 Вызывает BeginCacheShaders(ShaderMapId, PrecompileMode, TargetPlatform)
3412 Возвращает FinishCacheShaders()
```

<a id="sym-1338144"></a>

## FMaterial::CacheGivenTypes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3416 · function

```
void FMaterial::CacheGivenTypes(EShaderPlatform Platform,const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > & PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

Передаёт управление CacheGivenTypes с аргументами VFTypes, PipelineTypes, ShaderTypes. Сам вызов записан как отдельная инструкция.

AST · строки 3416–3419

```
3418 Вызывает CacheGivenTypes(VFTypes, PipelineTypes, ShaderTypes)
```

<a id="sym-1338145"></a>

## FMaterial::CacheGivenTypes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3421 · function

```
void FMaterial::CacheGivenTypes(const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > & PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

AST · строки 3421–3539

```
3423 Если (CompileErrors.Num())
3425   Вызывает UE_LOGF(LogMaterial, Warning, "Material failed to compile.")
3426   Перебор — for (const FString& CompileError : CompileErrors)
3428     Вызывает UE_LOGF(LogMaterial, Warning, "%ls", *CompileError)
3431   Завершает вызов без значения
3434 Если (bGameThreadShaderMapIsComplete.load(std::memory_order_relaxed))
3436   Вызывает UE_LOGF(LogMaterial, Verbose, "Cache given types for a material resource %ls with a complete ShaderMap", *GetFriendlyName())
3437   Завершает вызов без значения
3440 Если (GameThreadShaderMap)
3442   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterial::CacheGivenTypes)
3443   Вызывает check(IsInGameThread())
3444   Вызывает checkf(ShaderTypes.Num() == VFTypes.Num(), TEXT("The size of the shader type array and vertex factory type array must match."))
3445   Вызывает checkf(PipelineTypes.Num() == ShaderTypes.Num(), TEXT("The size of the pipeline type array and shader type array must match.  Pass in null entries if pipelines are not used."))
3446   Вызывает checkf(GetGameThreadCompilingShaderMapId() != 0, TEXT("Material is not prepared to compile yet.  Please call CacheShaders first."))
3448   Объявляет — TArray<FShaderCommonCompileJobPtr> CompileJobs;
3449   Цикл — for (int i = 0; i < VFTypes.Num(); ++i)
3451     Объявляет — const FVertexFactoryType* VFType = VFTypes[i];
3452     Объявляет — const FShaderPipelineType* PipelineType = PipelineTypes[i];
3453     Объявляет — const FShaderType* ShaderType = ShaderTypes[i];
3455     Если (PipelineType)
3457       Вызывает FMeshMaterialShaderType::BeginCompileShaderPipeline( EShaderCompileJobPriority::ForceLocal, GetGameThreadCompilingShaderMapId(), 0, GetShaderPlatform(), GameThreadShaderMap->GetPermutationFlags(), this, GameThreadShaderMap->GetCompilationOutput(), GameThreadPendingCompilerEnvironment, VFType, PipelineType, CompileJobs, GetDebugGroupName(), nullptr, nullptr)
3473     Иначе
3473       Если (ShaderType->GetTypeForDynamicCast() == FShaderType::EShaderTypeForDynamicCast::Material)
3475         Объявляет — const EShaderPermutationFlags ShaderPermutation = GameThreadShaderMap->GetPermutationFlags();
3476         Объявляет — const FMaterialCompilationOutput& CompilationOutput = GameThreadShaderMap->GetCompilationOutput();
3478         Объявляет — const uint32 CompilingShaderMapId = GetGameThreadCompilingShaderMapId();
3479         Объявляет — const FMaterialShaderType* MaterialShaderType = ShaderType->GetMaterialShaderType();
3481         Цикл — for (int32 PermutationId = 0; PermutationId < ShaderType->GetPermutationCount(); ++PermutationId)
3483           Объявляет — const bool bShaderShouldCompile = MaterialShaderType->ShouldCompilePermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), PermutationId, ShaderPermutation);
3484           Если (!bShaderShouldCompile)
3486             Переходит к следующей итерации — continue;
3489           Вызывает MaterialShaderType->BeginCompileShader( EShaderCompileJobPriority::ForceLocal, CompilingShaderMapId, PermutationId, this, GameThreadShaderMap->GetCompilationOutput(), GameThreadPendingCompilerEnvironment, GetShaderPlatform(), ShaderPermutation, CompileJobs, DebugGroupName, nullptr, nullptr)
3504       Иначе
3504         Если (ShaderType->GetTypeForDynamicCast() == FShaderType::EShaderTypeForDynamicCast::MeshMaterial)
3506           Объявляет — const EShaderPermutationFlags ShaderPermutation = GameThreadShaderMap->GetPermutationFlags();
3507           Объявляет — const FMaterialCompilationOutput& CompilationOutput = GameThreadShaderMap->GetCompilationOutput();
3509           Объявляет — const FMeshMaterialShaderType* MeshMaterialShaderType = ShaderType->GetMeshMaterialShaderType();
3511           Цикл — for (int32 PermutationId = 0; PermutationId < ShaderType->GetPermutationCount(); ++PermutationId)
3513             Объявляет — const bool bShaderShouldCompile = MeshMaterialShaderType->ShouldCompilePermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VFType, PermutationId, ShaderPermutation);
3514             Если (!bShaderShouldCompile)
3516               Переходит к следующей итерации — continue;
3519             Вызывает ShaderType->AsMeshMaterialShaderType()->BeginCompileShader( EShaderCompileJobPriority::ForceLocal, GetGameThreadCompilingShaderMapId(), PermutationId, GetShaderPlatform(), ShaderPermutation, this, GameThreadShaderMap->GetCompilationOutput(), GameThreadPendingCompilerEnvironment, VFType, CompileJobs, DebugGroupName, nullptr, nullptr)
3537   Вызывает GShaderCompilingManager->SubmitJobs(CompileJobs, GetBaseMaterialPathName(), GameThreadShaderMap->GetDebugDescription())
```

<a id="sym-1338146"></a>

## FMaterial::Translate_Legacy

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3541 · function

```
bool FMaterial::Translate_Legacy(const FMaterialShaderMapId & ShaderMapId,const FStaticParameterSet & InStaticParameters,const ITargetPlatform * InTargetPlatform,FMaterialCompilationOutput & OutCompilationOutput,TRefCountPtr<FSharedShaderCompilerEnvironment> & OutMaterialEnvironment)
```

AST · строки 3541–3578

```
3547 Объявляет — FString MaterialTranslationDDCKeyString = GetMaterialShaderMapKeyString(ShaderMapId, FConservativeShaderParameters(this), GetShaderPlatform(), false);
3548 Объявляет — FHLSLMaterialTranslator MaterialTranslator(this, OutCompilationOutput, InStaticParameters, GetShaderPlatform(), GetQualityLevel(), ShaderMapId.FeatureLevel, InTargetPlatform, &ShaderMapId.SubstrateCompilationConfig, MaterialTranslationDDCKeyString);
3549 Объявляет — EHLSLMaterialTranslatorResult Result = MaterialTranslator.Translate(false);
3552 Если (Result == EHLSLMaterialTranslatorResult::RetryWithoutDDC)
3557   Записывает в OutCompilationOutput значение {}
3558   Вызывает MaterialTranslator.~FHLSLMaterialTranslator()
3559   Операция — new (&MaterialTranslator) FHLSLMaterialTranslator(this, OutCompilationOutput, InStaticParameters, GetShaderPlatform(), GetQualityLevel(), ShaderMapId.FeatureLevel, InTargetPlatform, &ShaderMapId.SubstrateCompilationConfig, MaterialTranslationDDCKeyString)
3560   Записывает в Result значение MaterialTranslator.Translate(true)
3563 Если (Result != EHLSLMaterialTranslatorResult::Success)
3565   Возвращает false
3569 Записывает в OutMaterialEnvironment значение new FSharedShaderCompilerEnvironment()
3570 Записывает в OutMaterialEnvironment->TargetPlatform значение InTargetPlatform
3571 Вызывает MaterialTranslator.GetMaterialEnvironment(GetShaderPlatform(), *OutMaterialEnvironment)
3574 Объявляет — FString MaterialShaderCode = MaterialTranslator.GetMaterialShaderCode();
3575 Вызывает OutMaterialEnvironment->IncludeVirtualPathToContentsMap.Add(TEXT("/Engine/Generated/Material.ush"), MoveTemp(MaterialShaderCode))
3577 Возвращает true
```

<a id="sym-1338147"></a>

## EmitDebugInfoComment

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3580 · function

```
void EmitDebugInfoComment(const FMaterialInsights & Insights,FString & ShaderCode)
```

AST · строки 3580–3608

```
3582 Вызывает ShaderCode.Append("\n/* INSIGHTS\n")
3583 Вызывает ShaderCode.Append("Uniform Buffer Content:\n")
3585 Если (Insights.UniformParameterAllocationInsights.IsEmpty())
3586   Вызывает ShaderCode.Append(TEXT("\tNo uniform parameters used by the material\n"))
3588 Иначе
3589   Перебор — for (auto& ParamInsight : Insights.UniformParameterAllocationInsights)
3591     Вызывает ShaderCode.Appendf(TEXT(" - UniformBuffer[%d]."), ParamInsight.BufferSlotIndex)
3592     Цикл — for (uint32 i = 0; i < ParamInsight.ComponentsCount; ++i)
3594       Вызывает check(ParamInsight.BufferSlotOffset + i < 4)
3595       Вызывает ShaderCode.AppendChar(TEXT("xyzw")[ParamInsight.BufferSlotOffset + i])
3597     Вызывает ShaderCode.Appendf(TEXT(" = %s."), *ParamInsight.ParameterName.ToString())
3598     Цикл — for (uint32 i = 0; i < ParamInsight.ComponentsCount; ++i)
3600       Вызывает check(i < 4)
3601       Вызывает ShaderCode.AppendChar(TEXT("xyzw")[i])
3603     Вызывает ShaderCode.AppendChar('\n')
3607 Вызывает ShaderCode.Append("*/\n")
```

<a id="sym-1338148"></a>

## FMaterial::Translate_New

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3610 · function

```
bool FMaterial::Translate_New(const FMaterialShaderMapId & InShaderMapId,const FStaticParameterSet & InStaticParameters,const ITargetPlatform * InTargetPlatform,FMaterialCompilationOutput & OutCompilationOutput,TRefCountPtr<FSharedShaderCompilerEnvironment> & OutMaterialEnvironment)
```

AST · строки 3610–3681

```
3616 Вызывает UE_LOGF(LogMaterial, Display, "Translating material '%ls' with the new experimental material translator.", *GetMaterialInterface()->GetFullName())
3619 Вызывает CompileErrors.Empty()
3620 Вызывает ErrorExpressions.Empty()
3622 Объявляет — FMaterialIRModule Module;
3625 Объявляет — FMaterialIRModuleBuilder Builder = { .MaterialInterface = GetMaterialInterface(), .ShaderPlatform = GetShaderPlatform(), .TargetPlatform = InTargetPlatform, .FeatureLevel = InShaderMapId.FeatureLevel, .QualityLevel = InShaderMapId.QualityLevel, .BlendMode = GetBlendMode(), .StaticParameters = &InStaticParameters, .TargetInsights = GetMaterialInterface()->MaterialInsight.Get(), .PreviewExpression = GetMaterialGraphNodePreviewExpression() };
3637 Если (!Builder.Build(&Module))
3639   Перебор — for (const FMaterialIRModule::FError& Error : Module.GetErrors())
3641     Вызывает ErrorExpressions.Push(Error.Expression)
3642     Вызывает CompileErrors.Push(Error.Message)
3645   Возвращает false
3649 Записывает в OutCompilationOutput значение Module.GetCompilationOutput()
3650 Записывает в OutMaterialEnvironment значение new FSharedShaderCompilerEnvironment()
3653 Объявляет — TMap<FString, FString> ShaderStringParameters;
3655 Объявляет — FMaterialIRToHLSLTranslation Translation{ .Module = &Module, .Material = this, .StaticParameters = &InStaticParameters, .TargetPlatform = InTargetPlatform, };
3662 Вызывает Translation.Run(ShaderStringParameters, *OutMaterialEnvironment)
3665 Объявляет — int32 LineNumber;
3666 Объявляет — FStringTemplateResolver Resolver = FMaterialSourceTemplate::Get().BeginResolve(GetShaderPlatform(), &LineNumber);
3667 Вызывает ShaderStringParameters.Add({TEXT("line_number"), FString::Printf(TEXT("%u"), LineNumber)})
3668 Вызывает Resolver.SetParameterMap(&ShaderStringParameters)
3671 Объявляет — FString MaterialShaderCode = Resolver.Finalize();
3674 Вызывает EmitDebugInfoComment(*GetMaterialInterface()->MaterialInsight, MaterialShaderCode)
3676 Записывает в GetMaterialInterface()->MaterialInsight->New_ShaderStringParameters значение ShaderStringParameters
3678 Вызывает OutMaterialEnvironment->IncludeVirtualPathToContentsMap.Add(TEXT("/Engine/Generated/Material.ush"), MoveTemp(MaterialShaderCode))
3680 Возвращает true
```

<a id="sym-1338149"></a>

## FMaterial::Translate

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3683 · function

```
bool FMaterial::Translate(const FMaterialShaderMapId & InShaderMapId,const FStaticParameterSet & InStaticParameters,const ITargetPlatform * InTargetPlatform,FMaterialCompilationOutput & OutCompilationOutput,TRefCountPtr<FSharedShaderCompilerEnvironment> & OutMaterialEnvironment)
```

AST · строки 3683–3704

```
3690 Если (UMaterialInterface* Interface = GetMaterialInterface())
3692   Вызывает Interface->MaterialInsight.Reset(new FMaterialInsights)
3696 Если (InShaderMapId.bUsingNewHLSLGenerator && !bEnableRestrictiveMaterialMode)
3698   Возвращает Translate_New(InShaderMapId, InStaticParameters, InTargetPlatform, OutCompilationOutput, OutMaterialEnvironment)
3700 Иначе
3702   Возвращает Translate_Legacy(InShaderMapId, InStaticParameters, InTargetPlatform, OutCompilationOutput, OutMaterialEnvironment)
```

<a id="sym-1338150"></a>

## FMaterial::BeginCompileShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3714 · function

```
bool FMaterial::BeginCompileShaderMap(const FMaterialShaderMapId & ShaderMapId,const FStaticParameterSet & StaticParameterSet,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

AST с фрагментами · строки 3714–3823

```
3720 Объявляет — bool bSuccess = false;
3722 Фрагмент с неоднозначным синтаксисом — STAT(double MaterialCompileTime = 0)
3722 Операция — ;
3724 Объявляет — TRefCountPtr<FMaterialShaderMap> NewShaderMap = new FMaterialShaderMap();
3726 Вызывает SCOPE_SECONDS_COUNTER(MaterialCompileTime)
3728 Вызывает NewShaderMap->AssociateWithAsset(GetAssetPath())
3731 Объявляет — FMaterialCompilationOutput NewCompilationOutput;
3732 Объявляет — TRefCountPtr<FSharedShaderCompilerEnvironment> MaterialEnvironment;
3733 Записывает в bSuccess значение Translate(ShaderMapId, StaticParameterSet, TargetPlatform, NewCompilationOutput, MaterialEnvironment)
3735 Если (bSuccess)
3737   Вызывает FShaderCompileUtilities::GenerateBrdfHeaders((EShaderPlatform)GetShaderPlatform())
3738   Вызывает FShaderCompileUtilities::ApplyDerivedDefines(*MaterialEnvironment, nullptr, (EShaderPlatform)GetShaderPlatform())
3742   Объявляет — EMaterialFloatPrecisionMode MaterialFloatPrecisionMode = EMaterialFloatPrecisionMode::MFPM_Default;
3743   Объявляет — const UMaterialInterface* MaterialInterface = GetMaterialInterface();
3744   Если (MaterialInterface)
3746     Записывает в MaterialFloatPrecisionMode значение MaterialInterface->GetMaterial()->FloatPrecisionMode
3750   Объявляет — EShaderPrecisionModifier::Type ParameterPrecision = (IsMobilePlatform((EShaderPlatform)GetShaderPlatform()) && MaterialFloatPrecisionMode == MFPM_Half_WithShaderParameters) ? EShaderPrecisionModifier::Half : EShaderPrecisionModifier::Float;
3751   Объявляет — TArray<FShaderParametersMetadata*> UniformBufferStructs = NewCompilationOutput.UniformExpressionSet.CreateBufferStructs(ParameterPrecision);
3753   Вызывает SetupMaterialEnvironment(UniformBufferStructs, NewCompilationOutput.UniformExpressionSet, *MaterialEnvironment)
3754   Перебор — for (FShaderParametersMetadata* UniformBufferStruct : UniformBufferStructs)
3756     Операция — delete UniformBufferStruct
3761   Объявляет — const bool bCanIgnoreSynchronousRequirement = (TargetPlatform && !TargetPlatform->IsRunningPlatform()) || (IsRunningCommandlet() && !IsAllowCommandletRendering());
3762   Объявляет — const bool bSkipCompilationForODSC = !RequiresSynchronousCompilation() && GShaderCompilingManager->IsShaderCompilationSkipped();
3763   Если (bSkipCompilationForODSC)
3766     Записывает в PrecompileMode значение EMaterialShaderPrecompileMode::None
3768   Иначе
3768     Если (!bCanIgnoreSynchronousRequirement && RequiresSynchronousCompilation())
3771       Записывает в PrecompileMode значение EMaterialShaderPrecompileMode::Synchronous
3773     Иначе
3773       Если (!GShaderCompilingManager->AllowAsynchronousShaderCompiling() && PrecompileMode != EMaterialShaderPrecompileMode::None)
3776         Записывает в PrecompileMode значение EMaterialShaderPrecompileMode::Synchronous
3779   Вызывает NewShaderMap->Compile(this, ShaderMapId, MaterialEnvironment, NewCompilationOutput, GetShaderPlatform(), PrecompileMode)
3782   Если (PrecompileMode == EMaterialShaderPrecompileMode::Synchronous && !PoolSpecialMaterialsCompileJobs())
3785     Вызывает check(NewShaderMap->GetCompilingId() == 0u)
3786     Если (NewShaderMap->CompiledSuccessfully())
3788       Вызывает NewShaderMap->FinalizeContent()
3789       Вызывает SetGameThreadShaderMap(NewShaderMap)
3791     Иначе
3793       Вызывает SetGameThreadShaderMap(nullptr)
3796   Иначе
3796     Если (PrecompileMode == EMaterialShaderPrecompileMode::None && bSkipCompilationForODSC)
3799       Вызывает ReleaseGameThreadCompilingShaderMap()
3800       Вызывает ReleaseRenderThreadCompilingShaderMap()
3802       Вызывает NewShaderMap->ReleaseCompilingId()
3803       Вызывает check(NewShaderMap->GetCompilingId() == 0u)
3807       Вызывает NewShaderMap->SetCompiledSuccessfully(true)
3810       Вызывает NewShaderMap->FinalizeContent()
3811       Вызывает SetGameThreadShaderMap(NewShaderMap)
3813     Иначе
3815       Вызывает SetGameThreadShaderMap(NewShaderMap->AcquireFinalizedClone())
3819 Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_MaterialCompiling,(float)MaterialCompileTime)
3820 Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_MaterialShaders,(float)MaterialCompileTime)
3822 Возвращает bSuccess
```

<a id="sym-1338151"></a>

## FMaterial::ShouldCache

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3837 · function

```
bool FMaterial::ShouldCache(EShaderPlatform Platform,const FShaderType * ShaderType,const FVertexFactoryType * VertexFactoryType) const
```

Возвращает результат ShouldCache с аргументами ShaderType, VertexFactoryType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3837–3840

```
3839 Возвращает ShouldCache(ShaderType, VertexFactoryType)
```

<a id="sym-1338152"></a>

## FMaterial::ShouldCache

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3842 · function

```
bool FMaterial::ShouldCache(const FShaderType * ShaderType,const FVertexFactoryType * VertexFactoryType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3842–3845

```
3844 Возвращает true
```

<a id="sym-1338153"></a>

## FMaterial::ShouldCachePipeline

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3848 · function

```
bool FMaterial::ShouldCachePipeline(EShaderPlatform Platform,const FShaderPipelineType * PipelineType,const FVertexFactoryType * VertexFactoryType) const
```

Возвращает результат ShouldCachePipeline с аргументами PipelineType, VertexFactoryType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3848–3851

```
3850 Возвращает ShouldCachePipeline(PipelineType, VertexFactoryType)
```

<a id="sym-1338154"></a>

## FMaterial::ShouldCachePipeline

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3853 · function

```
bool FMaterial::ShouldCachePipeline(const FShaderPipelineType * PipelineType,const FVertexFactoryType * VertexFactoryType) const
```

AST · строки 3853–3865

```
3855 Перебор — for (const FShaderType* ShaderType : PipelineType->GetStages())
3857   Если (!ShouldCache(ShaderType, VertexFactoryType))
3859     Возвращает false
3864 Возвращает true
```

<a id="sym-1338155"></a>

## FMaterial::GetShader

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3870 · function

```
TShaderRef<FShader> FMaterial::GetShader(FMeshMaterialShaderType * ShaderType,FVertexFactoryType * VertexFactoryType,int32 PermutationId,bool bFatalIfMissing) const
```

AST с фрагментами · строки 3870–3935

```
3872 Ветка препроцессора — #if WITH_EDITOR && DO_CHECK
3874   Объявляет — FMaterialShaderMap* GameThreadShaderMapPtr = GameThreadShaderMap;
3875   Вызывает checkf( RenderingThreadShaderMap, TEXT("RenderingThreadShaderMap was NULL (GameThreadShaderMap is %p). This may relate to bug UE-35937"), GameThreadShaderMapPtr )
3877 Объявляет — const FMeshMaterialShaderMap* MeshShaderMap = RenderingThreadShaderMap->GetMeshShaderMap(VertexFactoryType);
3878 Объявляет — FShader* Shader = MeshShaderMap ? MeshShaderMap->GetShader(ShaderType, PermutationId) : nullptr;
3879 Если (!Shader)
3881   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterial::GetShader)
3883   Если (bFatalIfMissing)
3885     Объявляет — auto noinline_lambda = [&](...) FORCENOINLINE { // we don't care about thread safety because we are about to crash 
				const auto CachedGameThreadShaderMap = GameThreadShaderMap;
				const auto CachedGameMeshShaderMap = CachedGameThreadShaderMap ? CachedGameThreadShaderMap->GetMeshShaderMap(VertexFactoryType) : nullptr;
				bool bShaderWasFoundInGameShaderMap = CachedGameMeshShaderMap && CachedGameMeshShaderMap->GetShader(ShaderType, PermutationId) != nullptr;
				const FMaterialCompilationOutput& CompilationOutput = RenderingThreadShaderMap->GetCompilationOutput();

				// Get the ShouldCache results that determine whether the shader should be compiled
				auto ShaderPermutation = RenderingThreadShaderMap->GetPermutationFlags();
				bool bMaterialShouldCache = ShouldCache(ShaderType, VertexFactoryType);
				bool bVFShouldCache = FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VertexFactoryType, ShaderType, ShaderPermutation);
				bool bShaderShouldCache = ShaderType->ShouldCompilePermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VertexFactoryType, PermutationId, ShaderPermutation);
				FString MaterialUsage = GetMaterialUsageDescription();

				int BreakPoint = 0;

				// Assert with detailed information if the shader wasn't found for rendering. // This is usually the result of an incorrect ShouldCache function. UE_LOGF(LogMaterial, Error, "Couldn't find Shader (%ls, %d) for Material Resource %ls!\n" "		RenderMeshShaderMap %d, RenderThreadShaderMap %d\n" "		GameMeshShaderMap %d, GameThreadShaderMap %d, bShaderWasFoundInGameShaderMap %d\n" "		With VF=%ls, Platform=%ls\n" "		ShouldCache: Mat=%u, VF=%u, Shader=%u \n" "		MaterialUsageDesc: %ls", ShaderType->GetName(), PermutationId, *GetFriendlyName(), MeshShaderMap != nullptr, RenderingThreadShaderMap != nullptr, CachedGameMeshShaderMap != nullptr, CachedGameThreadShaderMap != nullptr, bShaderWasFoundInGameShaderMap, VertexFactoryType->GetName(), *LegacyShaderPlatformToShaderFormat(GetShaderPlatform()).ToString(), bMaterialShouldCache, bVFShouldCache, bShaderShouldCache, *MaterialUsage ); if (MeshShaderMap) { TMap<FHashedName, TShaderRef<FShader>> List; MeshShaderMap->GetShaderList(*RenderingThreadShaderMap, List); for (const auto& ShaderPair : List) { FString TypeName = ShaderPair.Value.GetType()->GetName(); UE_LOGF(LogMaterial, Error, "ShaderType found in MaterialMap: %ls", *TypeName); } } UE_LOGF(LogMaterial, Fatal, "Fatal Error Material not found"); };
3928     Вызывает noinline_lambda()
3931   Возвращает TShaderRef<FShader>()
3934 Возвращает TShaderRef<FShader>(Shader, *RenderingThreadShaderMap)
```

<a id="sym-1338156"></a>

## FMaterial::GetShader::__anon437ff8cf0f02

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3886 · function

```
FMaterial::GetShader::__anon437ff8cf0f02(...)
```

Лямбда AST · строки 3886–3927

```
3885 Захват лямбды — [&]
3888 Объявляет — const auto CachedGameThreadShaderMap = GameThreadShaderMap;
3889 Объявляет — const auto CachedGameMeshShaderMap = CachedGameThreadShaderMap ? CachedGameThreadShaderMap->GetMeshShaderMap(VertexFactoryType) : nullptr;
3890 Объявляет — bool bShaderWasFoundInGameShaderMap = CachedGameMeshShaderMap && CachedGameMeshShaderMap->GetShader(ShaderType, PermutationId) != nullptr;
3891 Объявляет — const FMaterialCompilationOutput& CompilationOutput = RenderingThreadShaderMap->GetCompilationOutput();
3894 Объявляет — auto ShaderPermutation = RenderingThreadShaderMap->GetPermutationFlags();
3895 Объявляет — bool bMaterialShouldCache = ShouldCache(ShaderType, VertexFactoryType);
3896 Объявляет — bool bVFShouldCache = FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VertexFactoryType, ShaderType, ShaderPermutation);
3897 Объявляет — bool bShaderShouldCache = ShaderType->ShouldCompilePermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VertexFactoryType, PermutationId, ShaderPermutation);
3898 Объявляет — FString MaterialUsage = GetMaterialUsageDescription();
3900 Объявляет — int BreakPoint = 0;
3904 Вызывает UE_LOGF(LogMaterial, Error, "Couldn't find Shader (%ls, %d) for Material Resource %ls!\n" "		RenderMeshShaderMap %d, RenderThreadShaderMap %d\n" "		GameMeshShaderMap %d, GameThreadShaderMap %d, bShaderWasFoundInGameShaderMap %d\n" "		With VF=%ls, Platform=%ls\n" "		ShouldCache: Mat=%u, VF=%u, Shader=%u \n" "		MaterialUsageDesc: %ls", ShaderType->GetName(), PermutationId, *GetFriendlyName(), MeshShaderMap != nullptr, RenderingThreadShaderMap != nullptr, CachedGameMeshShaderMap != nullptr, CachedGameThreadShaderMap != nullptr, bShaderWasFoundInGameShaderMap, VertexFactoryType->GetName(), *LegacyShaderPlatformToShaderFormat(GetShaderPlatform()).ToString(), bMaterialShouldCache, bVFShouldCache, bShaderShouldCache, *MaterialUsage )
3914 Если (MeshShaderMap)
3916   Объявляет — TMap<FHashedName, TShaderRef<FShader>> List;
3917   Вызывает MeshShaderMap->GetShaderList(*RenderingThreadShaderMap, List)
3919   Перебор — for (const auto& ShaderPair : List)
3921     Объявляет — FString TypeName = ShaderPair.Value.GetType()->GetName();
3922     Вызывает UE_LOGF(LogMaterial, Error, "ShaderType found in MaterialMap: %ls", *TypeName)
3926 Вызывает UE_LOGF(LogMaterial, Fatal, "Fatal Error Material not found")
```

<a id="sym-1338157"></a>

## FMaterial::GetOutputPrecision

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3937 · function

```
void FMaterial::GetOutputPrecision(EMaterialFloatPrecisionMode FloatPrecisionMode,bool & FullPrecisionInPS,bool & FullPrecisionInMaterial)
```

AST · строки 3937–3953

```
3939 Объявляет — static const IConsoleVariable* CVarFloatPrecisionMode = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.FloatPrecisionMode"));
3941 Если (FloatPrecisionMode != EMaterialFloatPrecisionMode::MFPM_Default)
3943   Записывает в FullPrecisionInMaterial значение FloatPrecisionMode == EMaterialFloatPrecisionMode::MFPM_Full_MaterialExpressionOnly
3944   Записывает в FullPrecisionInPS значение FloatPrecisionMode == EMaterialFloatPrecisionMode::MFPM_Full
3946 Иначе
3946   Если (CVarFloatPrecisionMode)
3948     Объявляет — int MobilePrecisionMode = FMath::Clamp(CVarFloatPrecisionMode->GetInt(), (int32_t)EMobileFloatPrecisionMode::Half, (int32_t)EMobileFloatPrecisionMode::Full);
3950     Записывает в FullPrecisionInMaterial значение MobilePrecisionMode == EMobileFloatPrecisionMode::Full_MaterialExpressionOnly
3951     Записывает в FullPrecisionInPS значение MobilePrecisionMode == EMobileFloatPrecisionMode::Full
```

<a id="sym-1338158"></a>

## FMaterial::TryGetShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3956 · function

```
bool FMaterial::TryGetShaders(const FMaterialShaderTypes & InTypes,const FVertexFactoryType * InVertexFactoryType,FMaterialShaders & OutShaders) const
```

AST с фрагментами · строки 3956–4258

```
3961 Объявляет — const bool bIsInGameThread = (IsInGameThread() || IsInParallelGameThread());
3962 Объявляет — const FMaterialShaderMap* ShaderMap = bIsInGameThread ? GameThreadShaderMap : RenderingThreadShaderMap;
3963 Объявляет — const bool bShaderMapComplete = bIsInGameThread ? IsGameThreadShaderMapComplete() : IsRenderingThreadShaderMapComplete();
3965 Если (ShaderMap == nullptr)
3967   Возвращает false
3970 Ветка препроцессора — #if WITH_ODSC
3971   Объявляет — const bool bIsODSCActive = FODSCManager::IsODSCActive();
3972   Объявляет — bool bShouldForceRecompile = bIsODSCActive && FODSCManager::ShouldForceRecompile(ShaderMap, this);
3973   Объявляет — const bool bUseDefaultMaterialOnRecompile = FODSCManager::UseDefaultMaterialOnRecompile();
3974   Ветка препроцессора — #else
3975     Объявляет — constexpr bool bIsODSCActive = false;
3976     Объявляет — constexpr bool bShouldForceRecompile = false;
3977     Объявляет — constexpr bool bUseDefaultMaterialOnRecompile = false;
3980 Записывает в OutShaders.ShaderMap значение ShaderMap
3981 Объявляет — const EShaderPermutationFlags PermutationFlags = ShaderMap->GetPermutationFlags();
3982 Объявляет — const FShaderMapContent* ShaderMapContent = InVertexFactoryType ? static_cast<const FShaderMapContent*>(ShaderMap->GetMeshShaderMap(InVertexFactoryType)) : static_cast<const FShaderMapContent*>(ShaderMap->GetContent());
3986 Объявляет — const FMaterialCompilationOutput& CompilationOutput = ShaderMap->GetCompilationOutput();
3988 Объявляет — TArray<FShaderCommonCompileJobPtr> CompileJobs;
3989 Объявляет — bool bMissingShader = false;
3991 Объявляет — auto ShouldCacheShaderType = [this, &PermutationFlags, &CompilationOutput](const FShaderType* ShaderType, const FVertexFactoryType* VertexFactoryType, const int32 PermutationId) -> bool { // Check to see if the FMaterial should cache these types. if (!ShouldCache(ShaderType, VertexFactoryType)) { return false; } // if we are just a MaterialShaderType (not associated with a mesh) if (const FMaterialShaderType* MaterialShader = ShaderType->GetMaterialShaderType()) { return MaterialShader->ShouldCompilePermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), PermutationId, PermutationFlags); } // if we are a MeshMaterialShader if (const FMeshMaterialShaderType* MeshMaterialShader = ShaderType->GetMeshMaterialShaderType()) { const bool bVFShouldCache = FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VertexFactoryType, ShaderType, PermutationFlags); const bool bShaderShouldCache = MeshMaterialShader->ShouldCompilePermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VertexFactoryType, PermutationId, PermutationFlags); return bVFShouldCache && bShaderShouldCache; } return false; };
4014 Если (InTypes.PipelineType && RHISupportsShaderPipelines(GetShaderPlatform()) && UseShaderPipelines(GetShaderPlatform()))
4016   Объявляет — FShaderPipeline* Pipeline = ShaderMapContent ? ShaderMapContent->GetShaderPipeline(InTypes.PipelineType) : nullptr;
4017   Если (Pipeline)
4019     Записывает в OutShaders.Pipeline значение Pipeline
4020     Цикл — for (int32 FrequencyIndex = 0; FrequencyIndex < SF_NumGraphicsFrequencies; ++FrequencyIndex)
4022       Объявляет — const FShaderType* ShaderType = InTypes.ShaderType[FrequencyIndex];
4023       Объявляет — FShader* Shader = Pipeline->GetShader((EShaderFrequency)FrequencyIndex);
4024       Если (Shader)
4026         Вызывает check(Shader->GetType(ShaderMap->GetPointerTable()) == ShaderType)
4027         Записывает в OutShaders.Shaders[FrequencyIndex] значение Shader
4029       Иначе
4031         Вызывает check(!ShaderType)
4036   Объявляет — bool bRequestNewCompilation = (Pipeline == nullptr) || bShouldForceRecompile;
4037   Ветка препроцессора — #if WITH_ODSC
4038     Объявляет — TArray<FShaderId> RequestShaderIds;
4039     Объявляет — TArray<FString> ShaderStageNamesToCompile;
4040     Объявляет — bool bODSCRequestAlreadySent = false;
4041     Если (bIsODSCActive && (Pipeline == nullptr || bShouldForceRecompile))
4043       Перебор — for (auto* ShaderType : InTypes.PipelineType->GetStages())
4045         Вызывает ShaderStageNamesToCompile.Add(ShaderType->GetName())
4046         Вызывает RequestShaderIds.Add(FShaderId(ShaderType, ShaderMap->GetShaderMapId().CookedShaderMapIdHash, InTypes.PipelineType->GetHashedName(), InVertexFactoryType, kUniqueShaderPermutationId, GetShaderPlatform()))
4049       Записывает в bODSCRequestAlreadySent значение GODSCManager->CheckIfRequestAlreadySent(RequestShaderIds, this)
4052     Если (bODSCRequestAlreadySent)
4054       Записывает в bRequestNewCompilation значение false
4055       Обновляет bMissingShader операцией |= с ((Pipeline == nullptr) || bUseDefaultMaterialOnRecompile)
4062   Если (bRequestNewCompilation)
4064     Если (InTypes.PipelineType->ShouldOptimizeUnusedOutputs(GetShaderPlatform()))
4066       Обновляет bMissingShader операцией |= с ((Pipeline == nullptr) || bUseDefaultMaterialOnRecompile)
4068       Ветка препроцессора — #if WITH_EDITOR || WITH_ODSC
4069         Перебор — for (const FShaderType* ShaderType : InTypes.PipelineType->GetStages())
4071           Объявляет — const int32 PermutationId = InTypes.PermutationId[ShaderType->GetFrequency()];
4073           Если (!ShouldCacheShaderType(ShaderType, InVertexFactoryType, PermutationId))
4075             Возвращает false
4080       Ветка препроцессора — #if WITH_ODSC
4081         Если (FPlatformProperties::RequiresCookedData() && !bODSCRequestAlreadySent)
4083           Если (bIsODSCActive)
4085             Объявляет — const FString VFTypeName(InVertexFactoryType ? InVertexFactoryType->GetName() : TEXT(""));
4086             Объявляет — const FString PipelineName(InTypes.PipelineType->GetName());
4087             Вызывает GODSCManager->AddThreadedShaderPipelineRequest(GetShaderPlatform(), GetFeatureLevel(), GetQualityLevel(), this, VFTypeName, PipelineName, ShaderStageNamesToCompile, kUniqueShaderPermutationId, RequestShaderIds)
4091         Фрагмент с неоднозначным синтаксисом — else
4094       Ветка препроцессора — #if WITH_EDITOR
4095         Объявляет — const uint32 CompilingShaderMapId = bIsInGameThread ? GameThreadCompilingShaderMapId : RenderingThreadCompilingShaderMapId;
4096         Если (CompilingShaderMapId != 0u)
4098           Если (!bShaderMapComplete)
4100             Если (InVertexFactoryType)
4102               Вызывает FMeshMaterialShaderType::BeginCompileShaderPipeline( EShaderCompileJobPriority::ForceLocal, CompilingShaderMapId, kUniqueShaderPermutationId, ShaderPlatform, PermutationFlags, this, ShaderMap->GetCompilationOutput(), RenderingThreadPendingCompilerEnvironment, InVertexFactoryType, InTypes.PipelineType, CompileJobs, GetDebugGroupName(), nullptr, nullptr)
4118             Иначе
4120               Вызывает FMaterialShaderType::BeginCompileShaderPipeline( EShaderCompileJobPriority::ForceLocal, CompilingShaderMapId, ShaderPlatform, PermutationFlags, this, ShaderMap->GetCompilationOutput(), RenderingThreadPendingCompilerEnvironment, InTypes.PipelineType, CompileJobs, GetDebugGroupName(), nullptr, nullptr)
4141 Иначе
4143   Цикл — for (int32 FrequencyIndex = 0; FrequencyIndex < SF_NumFrequencies; ++FrequencyIndex)
4145     Объявляет — const FShaderType* ShaderType = InTypes.ShaderType[FrequencyIndex];
4146     Если (ShaderType)
4148       Объявляет — const int32 PermutationId = InTypes.PermutationId[FrequencyIndex];
4149       Объявляет — FShader* Shader = ShaderMapContent ? ShaderMapContent->GetShader(ShaderType, PermutationId) : nullptr;
4150       Если (Shader)
4152         Записывает в OutShaders.Shaders[FrequencyIndex] значение Shader
4158       Объявляет — bool bRequestNewCompilation = (Shader == nullptr) || bShouldForceRecompile;
4159       Ветка препроцессора — #if WITH_ODSC
4160         Объявляет — TArray<FShaderId> RequestShaderIds;
4161         Объявляет — bool bODSCRequestAlreadySent = false;
4162         Если (bIsODSCActive && (Shader == nullptr || bShouldForceRecompile))
4164           Вызывает RequestShaderIds.Add(FShaderId(ShaderType, ShaderMap->GetShaderMapId().CookedShaderMapIdHash, FHashedName(), InVertexFactoryType, PermutationId, GetShaderPlatform()))
4166           Записывает в bODSCRequestAlreadySent значение GODSCManager->CheckIfRequestAlreadySent(RequestShaderIds, this)
4169         Если (bODSCRequestAlreadySent)
4171           Обновляет bMissingShader операцией |= с ((Shader == nullptr) || bUseDefaultMaterialOnRecompile)
4172           Записывает в bRequestNewCompilation значение false
4176       Если (bRequestNewCompilation)
4178         Обновляет bMissingShader операцией |= с ((Shader == nullptr) || bUseDefaultMaterialOnRecompile)
4179         Ветка препроцессора — #if WITH_EDITOR || WITH_ODSC
4180           Если (!ShouldCacheShaderType(ShaderType, InVertexFactoryType, PermutationId))
4182             Переходит к следующей итерации — continue;
4186         Ветка препроцессора — #if WITH_ODSC
4187           Если (FPlatformProperties::RequiresCookedData() && !bODSCRequestAlreadySent)
4189             Если (bIsODSCActive)
4191               Объявляет — const FString VFTypeName(InVertexFactoryType ? InVertexFactoryType->GetName() : TEXT(""));
4192               Объявляет — const FString PipelineName;
4193               Объявляет — TArray<FString> ShaderStageNamesToCompile;
4194               Вызывает ShaderStageNamesToCompile.Add(ShaderType->GetName())
4196               Вызывает GODSCManager->AddThreadedShaderPipelineRequest(GetShaderPlatform(), GetFeatureLevel(), GetQualityLevel(), this, VFTypeName, PipelineName, ShaderStageNamesToCompile, PermutationId, RequestShaderIds)
4200           Фрагмент с неоднозначным синтаксисом — else
4203         Ветка препроцессора — #if WITH_EDITOR
4204           Объявляет — const uint32 CompilingShaderMapId = bIsInGameThread ? GameThreadCompilingShaderMapId : RenderingThreadCompilingShaderMapId;
4205           Если (CompilingShaderMapId != 0u)
4207             Если (!bShaderMapComplete)
4209               Если (InVertexFactoryType)
4211                 Вызывает ShaderType->AsMeshMaterialShaderType()->BeginCompileShader( EShaderCompileJobPriority::ForceLocal, CompilingShaderMapId, PermutationId, ShaderPlatform, PermutationFlags, this, ShaderMap->GetCompilationOutput(), RenderingThreadPendingCompilerEnvironment, InVertexFactoryType, CompileJobs, GetDebugGroupName(), nullptr, nullptr)
4226               Иначе
4228                 Вызывает ShaderType->AsMaterialShaderType()->BeginCompileShader( EShaderCompileJobPriority::ForceLocal, CompilingShaderMapId, PermutationId, this, ShaderMap->GetCompilationOutput(), RenderingThreadPendingCompilerEnvironment, ShaderPlatform, PermutationFlags, CompileJobs, GetDebugGroupName(), nullptr, nullptr)
4251 Если (CompileJobs.Num() > 0)
4253   Вызывает TRACE_COUNTER_ADD(Shaders_OnDemandShaderRequests, CompileJobs.Num())
4254   Вызывает GShaderCompilingManager->SubmitJobs(CompileJobs, GetBaseMaterialPathName(), ShaderMap->GetDebugDescription())
4257 Возвращает !bMissingShader
```

<a id="sym-1338159"></a>

## FMaterial::TryGetShaders::__anon437ff8cf1002

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 3991 · function

```
bool FMaterial::TryGetShaders::__anon437ff8cf1002(const FShaderType* ShaderType, const FVertexFactoryType* VertexFactoryType, const int32 PermutationId)
```

Лямбда AST · строки 3991–4012

```
3991 Захват лямбды — [this, &PermutationFlags, &CompilationOutput]
3993 Если (!ShouldCache(ShaderType, VertexFactoryType))
3995   Возвращает false
3998 Если (const FMaterialShaderType* MaterialShader = ShaderType->GetMaterialShaderType())
4000   Возвращает MaterialShader->ShouldCompilePermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), PermutationId, PermutationFlags)
4004 Если (const FMeshMaterialShaderType* MeshMaterialShader = ShaderType->GetMeshMaterialShaderType())
4006   Объявляет — const bool bVFShouldCache = FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VertexFactoryType, ShaderType, PermutationFlags);
4007   Объявляет — const bool bShaderShouldCache = MeshMaterialShader->ShouldCompilePermutation(GetShaderPlatform(), FCompilationShaderParameters(this, CompilationOutput), VertexFactoryType, PermutationId, PermutationFlags);
4008   Возвращает bVFShouldCache && bShaderShouldCache
4011 Возвращает false
```

<a id="sym-1338160"></a>

## FMaterial::HasShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4260 · function

```
bool FMaterial::HasShaders(const FMaterialShaderTypes & InTypes,const FVertexFactoryType * InVertexFactoryType) const
```

AST · строки 4260–4264

```
4262 Объявляет — FMaterialShaders UnusedShaders;
4263 Возвращает TryGetShaders(InTypes, InVertexFactoryType, UnusedShaders)
```

<a id="sym-1338161"></a>

## FMaterial::ShouldCacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4267 · function

```
bool FMaterial::ShouldCacheShaders(const EShaderPlatform InShaderPlatform,const FMaterialShaderTypes & InTypes,const FVertexFactoryType * InVertexFactoryType) const
```

Возвращает результат ShouldCacheShaders с аргументами InTypes, InVertexFactoryType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4267–4270

```
4269 Возвращает ShouldCacheShaders(InTypes, InVertexFactoryType)
```

<a id="sym-1338162"></a>

## FMaterial::ShouldCacheShaders

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4272 · function

```
bool FMaterial::ShouldCacheShaders(const FMaterialShaderTypes & InTypes,const FVertexFactoryType * InVertexFactoryType) const
```

AST · строки 4272–4283

```
4274 Цикл — for (int32 FrequencyIndex = 0; FrequencyIndex < SF_NumGraphicsFrequencies; ++FrequencyIndex)
4276   Объявляет — const FShaderType* ShaderType = InTypes.ShaderType[FrequencyIndex];
4277   Если (ShaderType && !ShouldCache(ShaderType, InVertexFactoryType))
4279     Возвращает false
4282 Возвращает true
```

<a id="sym-1338163"></a>

## FMaterial::GetShaderPipeline

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4285 · function

```
FShaderPipelineRef FMaterial::GetShaderPipeline(class FShaderPipelineType * ShaderPipelineType,FVertexFactoryType * VertexFactoryType,bool bFatalIfNotFound) const
```

AST с фрагментами · строки 4285–4349

```
4287 Объявляет — const FMeshMaterialShaderMap* MeshShaderMap = RenderingThreadShaderMap->GetMeshShaderMap(VertexFactoryType);
4288 Объявляет — FShaderPipeline* ShaderPipeline = MeshShaderMap ? MeshShaderMap->GetShaderPipeline(ShaderPipelineType) : nullptr;
4289 Если (!ShaderPipeline)
4291   Если (bFatalIfNotFound)
4293     Объявляет — auto noinline_lambda = [&](...) FORCENOINLINE { // Get the ShouldCache results that determine whether the shader should be compiled auto ShaderPermutation = RenderingThreadShaderMap->GetPermutationFlags(); FString MaterialUsage = GetMaterialUsageDescription(); const FMaterialCompilationOutput& CompilationOutput = RenderingThreadShaderMap->GetCompilationOutput(); UE_LOGF(LogMaterial, Error, "Couldn't find ShaderPipeline %ls for Material Resource %ls!", ShaderPipelineType->GetName(), *GetFriendlyName()); for (auto* ShaderType : ShaderPipelineType->GetStages()) { FShader* Shader = MeshShaderMap ? MeshShaderMap->GetShader((FShaderType*)ShaderType) : RenderingThreadShaderMap->GetShader((FShaderType*)ShaderType).GetShader(); const FCompilationShaderParameters ShaderParams(this, CompilationOutput); if (!Shader) { UE_LOGF(LogMaterial, Error, "Missing %ls shader %ls!", GetShaderFrequencyString(ShaderType->GetFrequency(), false), ShaderType->GetName()); } else if (ShaderType->GetMeshMaterialShaderType()) { bool bMaterialShouldCache = ShouldCache(ShaderType->GetMeshMaterialShaderType(), VertexFactoryType); bool bVFShouldCache = FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(GetShaderPlatform(), ShaderParams, VertexFactoryType, ShaderType, ShaderPermutation); bool bShaderShouldCache = ShaderType->GetMeshMaterialShaderType()->ShouldCompilePermutation(GetShaderPlatform(), ShaderParams, VertexFactoryType, kUniqueShaderPermutationId, ShaderPermutation); UE_LOGF(LogMaterial, Error, "%ls %ls ShouldCache: Mat=%u, VF=%u, Shader=%u", GetShaderFrequencyString(ShaderType->GetFrequency(), false), ShaderType->GetName(), bMaterialShouldCache, bVFShouldCache, bShaderShouldCache); } else if (ShaderType->GetMaterialShaderType()) { bool bMaterialShouldCache = ShouldCache(ShaderType->GetMaterialShaderType(), VertexFactoryType); bool bShaderShouldCache = ShaderType->GetMaterialShaderType()->ShouldCompilePermutation(GetShaderPlatform(), ShaderParams, kUniqueShaderPermutationId, ShaderPermutation); UE_LOGF(LogMaterial, Error, "%ls %ls ShouldCache: Mat=%u, NO VF, Shader=%u", GetShaderFrequencyString(ShaderType->GetFrequency(), false), ShaderType->GetName(), bMaterialShouldCache, bShaderShouldCache); } } int BreakPoint = 0; // Assert with detailed information if the shader wasn't found for rendering. // This is usually the result of an incorrect ShouldCache function. UE_LOGF(LogMaterial, Fatal, "		With VF=%ls, Platform=%ls\n" "		MaterialUsageDesc: %ls", VertexFactoryType->GetName(), *LegacyShaderPlatformToShaderFormat(GetShaderPlatform()).ToString(), *MaterialUsage ); };
4342     Вызывает noinline_lambda()
4345   Возвращает FShaderPipelineRef()
4348 Возвращает FShaderPipelineRef(ShaderPipeline, *RenderingThreadShaderMap)
```

<a id="sym-1338164"></a>

## FMaterial::GetShaderPipeline::__anon437ff8cf1102

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4294 · function

```
FMaterial::GetShaderPipeline::__anon437ff8cf1102(...)
```

Лямбда AST · строки 4294–4341

```
4293 Захват лямбды — [&]
4296 Объявляет — auto ShaderPermutation = RenderingThreadShaderMap->GetPermutationFlags();
4297 Объявляет — FString MaterialUsage = GetMaterialUsageDescription();
4299 Объявляет — const FMaterialCompilationOutput& CompilationOutput = RenderingThreadShaderMap->GetCompilationOutput();
4301 Вызывает UE_LOGF(LogMaterial, Error, "Couldn't find ShaderPipeline %ls for Material Resource %ls!", ShaderPipelineType->GetName(), *GetFriendlyName())
4304 Перебор — for (auto* ShaderType : ShaderPipelineType->GetStages())
4306   Объявляет — FShader* Shader = MeshShaderMap ? MeshShaderMap->GetShader((FShaderType*)ShaderType) : RenderingThreadShaderMap->GetShader((FShaderType*)ShaderType).GetShader();
4307   Объявляет — const FCompilationShaderParameters ShaderParams(this, CompilationOutput);
4309   Если (!Shader)
4311     Вызывает UE_LOGF(LogMaterial, Error, "Missing %ls shader %ls!", GetShaderFrequencyString(ShaderType->GetFrequency(), false), ShaderType->GetName())
4313   Иначе
4313     Если (ShaderType->GetMeshMaterialShaderType())
4315       Объявляет — bool bMaterialShouldCache = ShouldCache(ShaderType->GetMeshMaterialShaderType(), VertexFactoryType);
4316       Объявляет — bool bVFShouldCache = FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(GetShaderPlatform(), ShaderParams, VertexFactoryType, ShaderType, ShaderPermutation);
4317       Объявляет — bool bShaderShouldCache = ShaderType->GetMeshMaterialShaderType()->ShouldCompilePermutation(GetShaderPlatform(), ShaderParams, VertexFactoryType, kUniqueShaderPermutationId, ShaderPermutation);
4319       Вызывает UE_LOGF(LogMaterial, Error, "%ls %ls ShouldCache: Mat=%u, VF=%u, Shader=%u", GetShaderFrequencyString(ShaderType->GetFrequency(), false), ShaderType->GetName(), bMaterialShouldCache, bVFShouldCache, bShaderShouldCache)
4322     Иначе
4322       Если (ShaderType->GetMaterialShaderType())
4324         Объявляет — bool bMaterialShouldCache = ShouldCache(ShaderType->GetMaterialShaderType(), VertexFactoryType);
4325         Объявляет — bool bShaderShouldCache = ShaderType->GetMaterialShaderType()->ShouldCompilePermutation(GetShaderPlatform(), ShaderParams, kUniqueShaderPermutationId, ShaderPermutation);
4327         Вызывает UE_LOGF(LogMaterial, Error, "%ls %ls ShouldCache: Mat=%u, NO VF, Shader=%u", GetShaderFrequencyString(ShaderType->GetFrequency(), false), ShaderType->GetName(), bMaterialShouldCache, bShaderShouldCache)
4332 Объявляет — int BreakPoint = 0;
4336 Вызывает UE_LOGF(LogMaterial, Fatal, "		With VF=%ls, Platform=%ls\n" "		MaterialUsageDesc: %ls", VertexFactoryType->GetName(), *LegacyShaderPlatformToShaderFormat(GetShaderPlatform()).ToString(), *MaterialUsage )
```

<a id="sym-1338165"></a>

## FMaterialRenderContext::FMaterialRenderContext

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4362 · function

```
FMaterialRenderContext::FMaterialRenderContext(const FMaterialRenderProxy * InMaterialRenderProxy,const FMaterial & InMaterial,const FSceneView * InView)
```

AST · строки 4362–4370

```
4366 Инициализирует — : MaterialRenderProxy(InMaterialRenderProxy) , Material(InMaterial)
4369 Записывает в bShowSelection значение GIsEditor && InView && InView->Family->EngineShowFlags.Selection
```

<a id="sym-1338166"></a>

## FMaterialVirtualTextureStack::FMaterialVirtualTextureStack

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4376 · function

```
FMaterialVirtualTextureStack::FMaterialVirtualTextureStack()
```

AST · строки 4376–4387

```
4377 Инициализирует — : NumLayers(0u) , PreallocatedStackTextureIndex(INDEX_NONE) #if WITH_EDITORONLY_DATA , ShaderFrequencyMask(0)
4383 Цикл — for (uint32 i = 0u; i < VIRTUALTEXTURE_SPACE_MAXLAYERS; ++i)
4385   Записывает в LayerUniformExpressionIndices[i] значение INDEX_NONE
```

<a id="sym-1338167"></a>

## FMaterialVirtualTextureStack::FMaterialVirtualTextureStack

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4389 · function

```
FMaterialVirtualTextureStack::FMaterialVirtualTextureStack(int32 InPreallocatedStackTextureIndex)
```

AST · строки 4389–4400

```
4390 Инициализирует — : NumLayers(0u) , PreallocatedStackTextureIndex(InPreallocatedStackTextureIndex) #if WITH_EDITORONLY_DATA , ShaderFrequencyMask(0)
4396 Цикл — for (uint32 i = 0u; i < VIRTUALTEXTURE_SPACE_MAXLAYERS; ++i)
4398   Записывает в LayerUniformExpressionIndices[i] значение INDEX_NONE
```

<a id="sym-1338168"></a>

## FMaterialVirtualTextureStack::AddLayer

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4402 · function

```
uint32 FMaterialVirtualTextureStack::AddLayer()
```

AST · строки 4402–4406

```
4404 Объявляет — const uint32 LayerIndex = NumLayers++;
4405 Возвращает LayerIndex
```

<a id="sym-1338169"></a>

## FMaterialVirtualTextureStack::SetLayer

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4408 · function

```
uint32 FMaterialVirtualTextureStack::SetLayer(int32 LayerIndex,int32 UniformExpressionIndex)
```

AST · строки 4408–4415

```
4410 Вызывает check(UniformExpressionIndex >= 0)
4411 Вызывает check(LayerIndex >= 0 && LayerIndex < VIRTUALTEXTURE_SPACE_MAXLAYERS)
4412 Записывает в LayerUniformExpressionIndices[LayerIndex] значение UniformExpressionIndex
4413 Записывает в NumLayers значение FMath::Max<uint32>(LayerIndex + 1, NumLayers)
4414 Возвращает LayerIndex
```

<a id="sym-1338170"></a>

## FMaterialVirtualTextureStack::FindLayer

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4417 · function

```
int32 FMaterialVirtualTextureStack::FindLayer(int32 UniformExpressionIndex) const
```

AST · строки 4417–4427

```
4419 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLayers; ++LayerIndex)
4421   Если (LayerUniformExpressionIndices[LayerIndex] == UniformExpressionIndex)
4423     Возвращает LayerIndex
4426 Возвращает -1
```

<a id="sym-1338171"></a>

## FMaterialVirtualTextureStack::GetTextureValues

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4429 · function

```
void FMaterialVirtualTextureStack::GetTextureValues(const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,UTexture const ** OutValues) const
```

AST · строки 4429–4443

```
4431 Вызывает FMemory::Memzero(OutValues, sizeof(UTexture*) * VIRTUALTEXTURE_SPACE_MAXLAYERS)
4433 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLayers; ++LayerIndex)
4435   Объявляет — const int32 ParameterIndex = LayerUniformExpressionIndices[LayerIndex];
4436   Если (ParameterIndex != INDEX_NONE)
4438     Объявляет — const UTexture* Texture = nullptr;
4439     Вызывает UniformExpressionSet.GetTextureValue(EMaterialTextureParameterType::Virtual, ParameterIndex, Context, Context.Material, Texture)
4440     Записывает в OutValues[LayerIndex] значение Texture
```

<a id="sym-1338172"></a>

## FMaterialVirtualTextureStack::GetTextureValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4445 · function

```
void FMaterialVirtualTextureStack::GetTextureValue(const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,const URuntimeVirtualTexture * & OutValue) const
```

AST · строки 4445–4459

```
4447 Записывает в OutValue значение nullptr
4448 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLayers; ++LayerIndex)
4450   Объявляет — const int32 ParameterIndex = LayerUniformExpressionIndices[LayerIndex];
4451   Если (ParameterIndex != INDEX_NONE)
4453     Объявляет — const URuntimeVirtualTexture* Texture = nullptr;
4454     Вызывает UniformExpressionSet.GetTextureValue(ParameterIndex, Context, Context.Material, Texture)
4455     Записывает в OutValue значение Texture
4456     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338173"></a>

## FMaterialVirtualTextureStack::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4461 · function

```
void FMaterialVirtualTextureStack::Serialize(FArchive & Ar)
```

AST · строки 4461–4479

```
4463 Объявляет — uint32 SerializedNumLayers = NumLayers;
4464 Операция — Ar << SerializedNumLayers
4465 Записывает в NumLayers значение FMath::Min(SerializedNumLayers, uint32(VIRTUALTEXTURE_SPACE_MAXLAYERS))
4467 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLayers; ++LayerIndex)
4469   Операция — Ar << LayerUniformExpressionIndices[LayerIndex]
4472 Цикл — for (uint32 LayerIndex = NumLayers; LayerIndex < SerializedNumLayers; ++LayerIndex)
4474   Объявляет — int32 DummyIndex = INDEX_NONE;
4475   Операция — Ar << DummyIndex
4478 Операция — Ar << PreallocatedStackTextureIndex
```

<a id="sym-1338174"></a>

## FMaterial::SubmitCompileJobs_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4482 · function

```
void FMaterial::SubmitCompileJobs_GameThread(EShaderCompileJobPriority Priority)
```

AST · строки 4482–4499

```
4484 Вызывает check(IsInGameThread())
4486 Если (GameThreadCompilingShaderMapId != 0u && GameThreadShaderMap)
4488   Объявляет — const EShaderCompileJobPriority SubmittedPriority = GameThreadShaderMapSubmittedPriority;
4491   Если (GameThreadShaderMapSubmittedPriority == EShaderCompileJobPriority::None || Priority > SubmittedPriority)
4493     Вызывает check(GameThreadPendingCompilerEnvironment.IsValid())
4495     Записывает в GameThreadShaderMapSubmittedPriority значение Priority
4496     Вызывает GameThreadShaderMap->SubmitCompileJobs(GameThreadCompilingShaderMapId, this, GameThreadPendingCompilerEnvironment, Priority)
```

<a id="sym-1338175"></a>

## FMaterial::SubmitCompileJobs_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4501 · function

```
void FMaterial::SubmitCompileJobs_RenderThread(EShaderCompileJobPriority Priority) const
```

AST · строки 4501–4517

```
4503 Вызывает check(IsInParallelRenderingThread())
4504 Если (RenderingThreadCompilingShaderMapId != 0u && RenderingThreadShaderMap)
4507   Операция — static_assert((int8)EShaderCompileJobPriority::None == -1 && EShaderCompileJobPriority::Low < EShaderCompileJobPriority::ForceLocal, "Revise EShaderCompileJobPriority cast assumptions");
4508   Объявляет — EShaderCompileJobPriority SubmittedPriority = (EShaderCompileJobPriority)RenderingThreadShaderMapSubmittedPriority.load(std::memory_order_relaxed);
4511   Если (SubmittedPriority == EShaderCompileJobPriority::None || Priority > SubmittedPriority)
4513     Записывает в RenderingThreadShaderMapSubmittedPriority значение (int8)Priority
4514     Вызывает RenderingThreadShaderMap->SubmitCompileJobs(RenderingThreadCompilingShaderMapId, this, RenderingThreadPendingCompilerEnvironment, Priority)
```

<a id="sym-1338176"></a>

## FMaterialResource::GetSamplerUsage

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4522 · function

```
int32 FMaterialResource::GetSamplerUsage() const
```

AST · строки 4522–4530

```
4524 Если (GetGameThreadShaderMap())
4526   Возвращает GetGameThreadShaderMap()->GetMaxTextureSamplers()
4529 Возвращает -1
```

<a id="sym-1338177"></a>

## FMaterialResource::GetUserInterpolatorUsage

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4534 · function

```
void FMaterialResource::GetUserInterpolatorUsage(uint32 & NumUsedUVScalars,uint32 & NumUsedCustomInterpolatorScalars) const
```

AST · строки 4534–4543

```
4536 Записывает в NumUsedUVScalars значение NumUsedCustomInterpolatorScalars = 0
4538 Если (const FMaterialShaderMap* ShaderMap = GetGameThreadShaderMap())
4540   Записывает в NumUsedUVScalars значение ShaderMap->GetNumUsedUVScalars()
4541   Записывает в NumUsedCustomInterpolatorScalars значение ShaderMap->GetNumUsedCustomInterpolatorScalars()
```

<a id="sym-1338178"></a>

## FMaterialResource::GetEstimatedNumTextureSamples

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4545 · function

```
void FMaterialResource::GetEstimatedNumTextureSamples(uint32 & VSSamples,uint32 & PSSamples) const
```

AST · строки 4545–4552

```
4547 Записывает в VSSamples значение PSSamples = 0
4548 Если (const FMaterialShaderMap* ShaderMap = GetGameThreadShaderMap())
4550   Вызывает ShaderMap->GetEstimatedNumTextureSamples(VSSamples, PSSamples)
```

<a id="sym-1338179"></a>

## FMaterialResource::GetEstimatedNumVirtualTextureLookups

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4554 · function

```
uint32 FMaterialResource::GetEstimatedNumVirtualTextureLookups() const
```

AST · строки 4554–4561

```
4556 Если (const FMaterialShaderMap* ShaderMap = GetGameThreadShaderMap())
4558   Возвращает ShaderMap->GetEstimatedNumVirtualTextureLookups()
4560 Возвращает 0
```

<a id="sym-1338180"></a>

## FMaterialResource::GetEstimatedLWCFuncUsages

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4563 · function

```
void FMaterialResource::GetEstimatedLWCFuncUsages(FLWCUsagesArray & UsagesVS,FLWCUsagesArray & UsagesPS,FLWCUsagesArray & UsagesCS) const
```

AST · строки 4563–4569

```
4565 Если (const FMaterialShaderMap* ShaderMap = GetGameThreadShaderMap())
4567   Вызывает ShaderMap->GetEstimatedLWCFuncUsages(UsagesVS, UsagesPS, UsagesCS)
```

<a id="sym-1338181"></a>

## FMaterialResource::GetNumVirtualTextureStacks

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4573 · function

```
uint32 FMaterialResource::GetNumVirtualTextureStacks() const
```

AST · строки 4573–4580

```
4575 Если (const FMaterialShaderMap* ShaderMap = GetGameThreadShaderMap())
4577   Возвращает ShaderMap->GetNumVirtualTextureStacks()
4579 Возвращает 0
```

<a id="sym-1338182"></a>

## FMaterialResource::GetMaterialUsageDescription

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4583 · function

```
FString FMaterialResource::GetMaterialUsageDescription() const
```

AST с фрагментами · строки 4583–4613

```
4585 Вызывает check(Material)
4586 Объявляет — FString BaseDescription = FString::Printf( TEXT("LightingModel=%s, BlendMode=%s, "), *GetShadingModelFieldString(GetShadingModels()), *GetBlendModeString(GetBlendMode()));
4591 Обновляет BaseDescription операцией += с FString::Printf( TEXT("SpecialEngine=%d, TwoSided=%d, TSNormal=%d, Masked=%d, Distorted=%d, WritesEveryPixel=%d, ModifiesMeshPosition=%d") TEXT(", Usage={"), (int32)IsSpecialEngineMaterial(), (int32)IsTwoSided(), (int32)IsTangentSpaceNormal(), (int32)IsMasked(), (int32)IsDistorted(), (int32)WritesEveryPixel(), (int32)MaterialMayModifyMeshPosition() )
4597 Объявляет — bool bFirst = true;
4598 Цикл — for (int32 MaterialUsageIndex = 0; MaterialUsageIndex < MATUSAGE_MAX; MaterialUsageIndex++)
4600   Если (Material->GetUsageByFlag((EMaterialUsage)MaterialUsageIndex))
4602     Если (!bFirst)
4604       Обновляет BaseDescription операцией += с FString(",")
4606     Обновляет BaseDescription операцией += с UMaterialInterface::GetUsageName((EMaterialUsage)MaterialUsageIndex)
4607     Записывает в bFirst значение false
4610 Обновляет BaseDescription операцией += с FString("}")
4612 Возвращает BaseDescription
```

<a id="sym-1338183"></a>

## AddSortedShader

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4615 · function

```
void AddSortedShader(TArray<FShaderType * > & Shaders,FShaderType * Shader)
```

AST · строки 4615–4622

```
4617 Объявляет — const int32 SortedIndex = Algo::LowerBoundBy(Shaders, Shader->GetHashedName(), [](const FShaderType* InShaderType) { return InShaderType->GetHashedName(); });
4618 Если (SortedIndex >= Shaders.Num() || Shaders[SortedIndex] != Shader)
4620   Вызывает Shaders.Insert(Shader, SortedIndex)
```

<a id="sym-1338184"></a>

## AddSortedShader::__anon437ff8cf1202

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4617 · function

```
AddSortedShader::__anon437ff8cf1202(const FShaderType* InShaderType)
```

Лямбда AST · строки 4617–4617

```
4617 Захват лямбды — []
4617 Возвращает InShaderType->GetHashedName()
```

<a id="sym-1338185"></a>

## AddSortedShaderPipeline

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4624 · function

```
void AddSortedShaderPipeline(TArray<const FShaderPipelineType * > & Pipelines,const FShaderPipelineType * Pipeline)
```

AST · строки 4624–4631

```
4626 Объявляет — const int32 SortedIndex = Algo::LowerBoundBy(Pipelines, Pipeline->GetHashedName(), [](const FShaderPipelineType* InPiplelineType) { return InPiplelineType->GetHashedName(); });
4627 Если (SortedIndex >= Pipelines.Num() || Pipelines[SortedIndex] != Pipeline)
4629   Вызывает Pipelines.Insert(Pipeline, SortedIndex)
```

<a id="sym-1338186"></a>

## AddSortedShaderPipeline::__anon437ff8cf1302

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4626 · function

```
AddSortedShaderPipeline::__anon437ff8cf1302(const FShaderPipelineType* InPiplelineType)
```

Лямбда AST · строки 4626–4626

```
4626 Захват лямбды — []
4626 Возвращает InPiplelineType->GetHashedName()
```

<a id="sym-1338187"></a>

## FMaterial::GetDependentShaderAndVFTypes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4634 · function

```
void FMaterial::GetDependentShaderAndVFTypes(EShaderPlatform Platform,const FPlatformTypeLayoutParameters & LayoutParams,TArray<FShaderType * > & OutShaderTypes,TArray<const FShaderPipelineType * > & OutShaderPipelineTypes,TArray<FVertexFactoryType * > & OutVFTypes) const
```

Передаёт управление GetDependentShaderAndVFTypes с аргументами LayoutParams, OutShaderTypes, OutShaderPipelineTypes, OutVFTypes. Сам вызов записан как отдельная инструкция.

AST · строки 4634–4637

```
4636 Вызывает GetDependentShaderAndVFTypes(LayoutParams, OutShaderTypes, OutShaderPipelineTypes, OutVFTypes)
```

<a id="sym-1338188"></a>

## FMaterial::GetDependentShaderAndVFTypes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4639 · function

```
void FMaterial::GetDependentShaderAndVFTypes(const FPlatformTypeLayoutParameters & LayoutParams,TArray<FShaderType * > & OutShaderTypes,TArray<const FShaderPipelineType * > & OutShaderPipelineTypes,TArray<FVertexFactoryType * > & OutVFTypes) const
```

AST · строки 4639–4695

```
4641 Объявляет — const FConservativeShaderParameters MaterialParameters(this);
4642 Объявляет — const FMaterialShaderMapLayout& Layout = AcquireMaterialShaderMapLayout(GetShaderPlatform(), GetShaderPermutationFlags(LayoutParams), MaterialParameters);
4644 Перебор — for (const FShaderLayoutEntry& Shader : Layout.Shaders)
4646   Если (ShouldCache(Shader.ShaderType, nullptr))
4648     Вызывает AddSortedShader(OutShaderTypes, Shader.ShaderType)
4652 Перебор — for (const FShaderPipelineType* Pipeline : Layout.ShaderPipelines)
4654   Если (ShouldCachePipeline(Pipeline, nullptr))
4656     Вызывает AddSortedShaderPipeline(OutShaderPipelineTypes, Pipeline)
4657     Перебор — for (const FShaderType* Type : Pipeline->GetStages())
4659       Вызывает AddSortedShader(OutShaderTypes, (FShaderType*)Type)
4664 Перебор — for (const FMeshMaterialShaderMapLayout& MeshLayout : Layout.MeshShaderMaps)
4666   Объявляет — bool bIncludeVertexFactory = false;
4667   Перебор — for (const FShaderLayoutEntry& Shader : MeshLayout.Shaders)
4669     Если (ShouldCache(Shader.ShaderType, MeshLayout.VertexFactoryType))
4671       Записывает в bIncludeVertexFactory значение true
4672       Вызывает AddSortedShader(OutShaderTypes, Shader.ShaderType)
4676   Перебор — for (const FShaderPipelineType* Pipeline : MeshLayout.ShaderPipelines)
4678     Если (ShouldCachePipeline(Pipeline, MeshLayout.VertexFactoryType))
4680       Записывает в bIncludeVertexFactory значение true
4681       Вызывает AddSortedShaderPipeline(OutShaderPipelineTypes, Pipeline)
4682       Перебор — for (const FShaderType* Type : Pipeline->GetStages())
4684         Вызывает AddSortedShader(OutShaderTypes, (FShaderType*)Type)
4689   Если (bIncludeVertexFactory)
4692     Вызывает OutVFTypes.Add(MeshLayout.VertexFactoryType)
```

<a id="sym-1338189"></a>

## FMaterial::GetReferencedTexturesHash

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4698 · function

```
uint64 FMaterial::GetReferencedTexturesHash() const
```

AST · строки 4698–4723

```
4700 Объявляет — FXxHash64Builder HashState;
4702 Объявляет — const TArray<TObjectPtr<UObject>>& ReferencedTextures = GetMatDefaultTextures();
4704 Цикл — for (int32 TextureIndex = 0; TextureIndex < ReferencedTextures.Num(); TextureIndex++)
4706   Объявляет — FString TextureName;
4708   Если (ReferencedTextures[TextureIndex])
4710     Записывает в TextureName значение ReferencedTextures[TextureIndex]->GetName()
4713   Вызывает HashState.Update(*TextureName, TextureName.NumBytesWithoutNull())
4716 Объявляет — UMaterialShaderQualitySettings* MaterialShaderQualitySettings = UMaterialShaderQualitySettings::Get();
4717 Если (MaterialShaderQualitySettings->HasPlatformQualitySettings(GetShaderPlatform(), QualityLevel))
4719   Вызывает MaterialShaderQualitySettings->GetShaderPlatformQualitySettings(GetShaderPlatform())->AppendToHashState(QualityLevel, HashState)
4722 Возвращает HashState.Finalize().Hash
```

<a id="sym-1338190"></a>

## FMaterial::GetExpressionIncludesHash

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4725 · function

```
uint64 FMaterial::GetExpressionIncludesHash() const
```

AST · строки 4725–4738

```
4727 Объявляет — FXxHash64Builder HashState;
4729 Перебор — for (const FString& ExpressionIncludeFilePath : GetCachedExpressionData().EditorOnlyData->ExpressionIncludeFilePaths)
4731   Вызывает checkf(!ExpressionIncludeFilePath.IsEmpty(), TEXT("Expression include path is empty but it should have been previously validated."))
4733   Объявляет — const FSHAHash& FileHash = GetShaderFileHash(*ExpressionIncludeFilePath, GetShaderPlatform());
4734   Вызывает HashState.Update(FileHash.Hash, UE_ARRAY_COUNT(FileHash.Hash))
4737 Возвращает HashState.Finalize().Hash
```

<a id="sym-1338191"></a>

## FMaterial::GetExternalCodeReferencesHash

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4740 · function

```
uint64 FMaterial::GetExternalCodeReferencesHash() const
```

AST · строки 4740–4743

```
4742 Возвращает GetCachedExpressionData().GetExternalCodeReferencesHash()
```

<a id="sym-1338192"></a>

## FMaterial::GetMaterialExpressionSource

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4746 · function

```
bool FMaterial::GetMaterialExpressionSource(FString & OutSource)
```

AST · строки 4746–4850

```
4748 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4749   Объявляет — const ITargetPlatform* TargetPlatform = nullptr;
4751   Объявляет — FMaterialShaderMapId ShaderMapId;
4752   Вызывает BuildShaderMapId(ShaderMapId, TargetPlatform)
4753   Объявляет — FStaticParameterSet StaticParameterSet;
4754   Вызывает GetStaticParameterSet(StaticParameterSet)
4756   Объявляет — FMaterialCompilationOutput NewCompilationOutput;
4757   Объявляет — TRefCountPtr<FSharedShaderCompilerEnvironment> MaterialEnvironment;
4758   Объявляет — const bool bSuccess = Translate(ShaderMapId, StaticParameterSet, TargetPlatform, NewCompilationOutput, MaterialEnvironment);
4760   Если (bSuccess)
4762     Объявляет — FString* Source = MaterialEnvironment->IncludeVirtualPathToContentsMap.Find(TEXT("/Engine/Generated/Material.ush"));
4763     Если (Source)
4765       Записывает в OutSource значение MoveTemp(*Source)
4768       Если (ShaderMapId.bUsingNewHLSLGenerator)
4770         Записывает в ShaderMapId.bUsingNewHLSLGenerator значение false
4773         Объявляет — FMaterialCompilationOutput LegacyNewCompilationOutput;
4774         Объявляет — TRefCountPtr<FSharedShaderCompilerEnvironment> LegacyMaterialEnvironment;
4775         Вызывает Translate_Legacy(ShaderMapId, StaticParameterSet, TargetPlatform, LegacyNewCompilationOutput, LegacyMaterialEnvironment)
4778       Если (CVarMaterialEdPreshaderDumpToHLSL.GetValueOnGameThread())
4780         Вызывает OutSource.AppendChar('\n')
4782         Объявляет — TMap<FString, uint32> ParameterReferences;
4783         Объявляет — FMaterialRenderContext MaterialContext(nullptr, *this, nullptr);
4784         Объявляет — UE::Shader::FPreshaderDataContext PreshaderContextBase(NewCompilationOutput.UniformExpressionSet.UniformPreshaderData);
4785         Цикл — for (int32 PreshaderIndex = 0; PreshaderIndex < NewCompilationOutput.UniformExpressionSet.UniformPreshaders.Num(); PreshaderIndex++)
4787           Объявляет — const FMaterialUniformPreshaderHeader& PreshaderHeader = NewCompilationOutput.UniformExpressionSet.UniformPreshaders[PreshaderIndex];
4789           Объявляет — UE::Shader::FPreshaderDataContext PreshaderContext(PreshaderContextBase, PreshaderHeader.OpcodeOffset, PreshaderHeader.OpcodeSize);
4790           Объявляет — FString PreshaderDebug = PreshaderGenerateDebugString(NewCompilationOutput.UniformExpressionSet, MaterialContext, PreshaderContext, &ParameterReferences);
4793           Объявляет — const TCHAR* SwizzleSuffix = TEXT("");
4794           Если (((uint8)PreshaderHeader.Type >= (uint8)UE::Shader::EValueType::Float1 && (uint8)PreshaderHeader.Type <= (uint8)UE::Shader::EValueType::Float4) || ((uint8)PreshaderHeader.Type >= (uint8)UE::Shader::EValueType::Int1 && (uint8)PreshaderHeader.Type <= (uint8)UE::Shader::EValueType::Int4) || ((uint8)PreshaderHeader.Type >= (uint8)UE::Shader::EValueType::Bool1 && (uint8)PreshaderHeader.Type <= (uint8)UE::Shader::EValueType::Bool4))
4798             Объявляет — UE::Shader::FType ShaderType(PreshaderHeader.Type);
4801             Объявляет — static const TCHAR* SwizzleTable[4][4] = { { TEXT(".x"), TEXT(".xy"), TEXT(".xyz"), TEXT(".xyzw") }, { TEXT(".y"), TEXT(".yz"), TEXT(".yzw"), TEXT(".yzw?") }, { TEXT(".z"), TEXT(".zw"), TEXT(".zw?"), TEXT(".zw??") }, { TEXT(".w"), TEXT(".w?"), TEXT(".w??"), TEXT(".w???") }, };
4808             Записывает в SwizzleSuffix значение SwizzleTable[PreshaderHeader.BufferOffset % 4][ShaderType.GetNumComponents() - 1]
4811           Вызывает OutSource.Appendf(TEXT("// PreshaderBuffer[%d]%s = %s\n"), PreshaderHeader.BufferOffset / 4, SwizzleSuffix, *PreshaderDebug)
4815         Объявляет — TArray<FSetElementId> ParameterReferencesSort;
4816         Вызывает ParameterReferencesSort.Reserve(ParameterReferences.Num())
4817         Цикл — for (auto ParameterReferenceIt = ParameterReferences.CreateConstIterator(); ParameterReferenceIt; ++ParameterReferenceIt)
4819           Вызывает ParameterReferencesSort.Add(ParameterReferenceIt.GetId())
4821         Вызывает Algo::Sort(ParameterReferencesSort, [&ParameterReferences](const FSetElementId& A, const FSetElementId& B) { const auto& ParameterReferenceA = ParameterReferences.Get(A); const auto& ParameterReferenceB = ParameterReferences.Get(B); if (ParameterReferenceA.Value != ParameterReferenceB.Value) { // Descending count return ParameterReferenceA.Value > ParameterReferenceB.Value; } return ParameterReferenceA.Key < ParameterReferenceB.Key; })
4834         Вызывает OutSource.Append("\n// Preshader parameter reference counts:\n")
4836         Цикл — for (int32 ParameterReferenceIndex = 0; ParameterReferenceIndex < ParameterReferencesSort.Num(); ++ParameterReferenceIndex)
4838           Объявляет — const auto& ParameterReference = ParameterReferences.Get(ParameterReferencesSort[ParameterReferenceIndex]);
4839           Вызывает OutSource.Appendf(TEXT("// Param[\"%s\"] = %d\n"), *ParameterReference.Key, ParameterReference.Value)
4842       Возвращает true
4845   Возвращает false
4846   Ветка препроцессора — #else
4847     Вызывает UE_LOGF(LogMaterial, Fatal,"Not supported.")
4848     Возвращает false
```

<a id="sym-1338193"></a>

## FMaterial::GetMaterialExpressionSource::__anon437ff8cf1402

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4822 · function

```
FMaterial::GetMaterialExpressionSource::__anon437ff8cf1402(const FSetElementId& A, const FSetElementId& B)
```

Лямбда AST · строки 4822–4831

```
4821 Захват лямбды — [&ParameterReferences]
4823 Объявляет — const auto& ParameterReferenceA = ParameterReferences.Get(A);
4824 Объявляет — const auto& ParameterReferenceB = ParameterReferences.Get(B);
4825 Если (ParameterReferenceA.Value != ParameterReferenceB.Value)
4828   Возвращает ParameterReferenceA.Value > ParameterReferenceB.Value
4830 Возвращает ParameterReferenceA.Key < ParameterReferenceB.Key
```

<a id="sym-1338194"></a>

## FMaterial::GetPreshaderStats

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4852 · function

```
void FMaterial::GetPreshaderStats(uint32 & TotalParameters,uint32 & TotalOps) const
```

AST · строки 4852–4873

```
4854 Записывает в TotalParameters значение 0
4855 Записывает в TotalOps значение 0
4857 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4858   Объявляет — const FMaterialShaderMap* ShaderMap = GetGameThreadShaderMap();
4859   Если (ShaderMap)
4861     Объявляет — const FUniformExpressionSet& UniformExpressionSet = ShaderMap->GetUniformExpressionSet();
4862     Объявляет — FMaterialRenderContext MaterialContext(nullptr, *this, nullptr);
4863     Объявляет — UE::Shader::FPreshaderDataContext PreshaderContextBase(UniformExpressionSet.UniformPreshaderData);
4864     Перебор — for (const FMaterialUniformPreshaderHeader& PreshaderHeader : UniformExpressionSet.UniformPreshaders)
4866       Объявляет — UE::Shader::FPreshaderDataContext PreshaderContext(PreshaderContextBase, PreshaderHeader.OpcodeOffset, PreshaderHeader.OpcodeSize);
4867       Вызывает PreshaderComputeDebugStats(UniformExpressionSet, MaterialContext, PreshaderContext, TotalParameters, TotalOps)
4870   Ветка препроцессора — #else
4871     Вызывает UE_LOGF(LogMaterial, Fatal,"GetPreshaderStats is only supported for WITH_EDITOR builds.")
```

<a id="sym-1338195"></a>

## FMaterial::WritesEveryPixel

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4875 · function

```
bool FMaterial::WritesEveryPixel(bool bShadowPass) const
```

AST · строки 4875–4879

```
4877 Объявляет — const bool bVFTypeSupportsNullPixelShader = !IsUsedWithInstancedStaticMeshes();
4878 Возвращает WritesEveryPixel(bShadowPass, bVFTypeSupportsNullPixelShader, false)
```

<a id="sym-1338196"></a>

## FMaterial::WritesEveryPixel

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4881 · function

```
bool FMaterial::WritesEveryPixel(bool bShadowPass,bool bVFTypeSupportsNullPixelShader) const
```

Возвращает результат WritesEveryPixel с аргументами bShadowPass, bVFTypeSupportsNullPixelShader, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4881–4884

```
4883 Возвращает WritesEveryPixel(bShadowPass, bVFTypeSupportsNullPixelShader, false)
```

<a id="sym-1338197"></a>

## FMaterial::WritesEveryPixel

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4886 · function

```
bool FMaterial::WritesEveryPixel(bool bShadowPass,bool bVFTypeSupportsNullPixelShader,bool bOpacityMaskIsOpaque) const
```

AST · строки 4886–4896

```
4888 Объявляет — bool bLocalStencilDitheredLOD = IsStencilForLODDitherEnabled(GetShaderPlatform());
4889 Возвращает (!IsMasked() || bOpacityMaskIsOpaque) // Render dithered material as masked if a stencil prepass is not used (UE-50064, UE-49537) && !((bShadowPass || !bLocalStencilDitheredLOD) && IsDitheredLODTransition()) && !IsWireframe() // If the VF type requires a PS, return false so a PS will be picked && !(bLocalStencilDitheredLOD && IsDitheredLODTransition() && !bVFTypeSupportsNullPixelShader) && !IsStencilTestEnabled()
```

<a id="sym-1338198"></a>

## FMaterial::UpdateEditorLoadedMaterialResources

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4900 · function

```
void FMaterial::UpdateEditorLoadedMaterialResources(EShaderPlatform InShaderPlatform)
```

AST · строки 4900–4910

```
4902 Цикл — for (TSet<FMaterial*>::TIterator It(EditorLoadedMaterialResources); It; ++It)
4904   Объявляет — FMaterial* CurrentMaterial = *It;
4905   Если (!CurrentMaterial->GetGameThreadShaderMap() || !CurrentMaterial->GetGameThreadShaderMap()->IsComplete(CurrentMaterial, true))
4907     Вызывает CurrentMaterial->CacheShaders()
```

<a id="sym-1338199"></a>

## FMaterial::DumpDebugInfo

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4913 · function

```
void FMaterial::DumpDebugInfo(FOutputDevice & OutputDevice)
```

AST · строки 4913–4919

```
4915 Если (GameThreadShaderMap)
4917   Вызывает GameThreadShaderMap->DumpDebugInfo(OutputDevice)
```

<a id="sym-1338200"></a>

## FMaterial::SaveShaderStableKeys

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4921 · function

```
void FMaterial::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform,FStableShaderKeyAndValue & SaveKeyVal)
```

Передаёт управление SaveShaderStableKeys с аргументами SaveKeyVal. Сам вызов записан как отдельная инструкция.

AST · строки 4921–4924

```
4923 Вызывает SaveShaderStableKeys(SaveKeyVal)
```

<a id="sym-1338201"></a>

## FMaterial::SaveShaderStableKeys

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4926 · function

```
void FMaterial::SaveShaderStableKeys(FStableShaderKeyAndValue & SaveKeyVal)
```

AST · строки 4926–4942

```
4928 Ветка препроцессора — #if WITH_EDITOR
4929   Если (GameThreadShaderMap)
4931     Объявляет — FString FeatureLevelName;
4932     Вызывает GetFeatureLevelName(FeatureLevel, FeatureLevelName)
4933     Записывает в SaveKeyVal.FeatureLevel значение FName(*FeatureLevelName)
4935     Объявляет — FString QualityLevelString;
4936     Вызывает GetMaterialQualityLevelName(QualityLevel, QualityLevelString)
4937     Записывает в SaveKeyVal.QualityLevel значение FName(*QualityLevelString)
4939     Вызывает GameThreadShaderMap->SaveShaderStableKeys(GetShaderPlatform(), SaveKeyVal)
```

<a id="sym-1338202"></a>

## FMaterial::GetShaderTypesForLayout

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4945 · function

```
void FMaterial::GetShaderTypesForLayout(EShaderPlatform Platform,const FShaderMapLayout & Layout,FVertexFactoryType * VertexFactory,TArray<FDebugShaderTypeInfo> & OutShaderInfo) const
```

Передаёт управление GetShaderTypesForLayout с аргументами Layout, VertexFactory, OutShaderInfo. Сам вызов записан как отдельная инструкция.

AST · строки 4945–4948

```
4947 Вызывает GetShaderTypesForLayout(Layout, VertexFactory, OutShaderInfo)
```

<a id="sym-1338203"></a>

## FMaterial::GetShaderTypesForLayout

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4950 · function

```
void FMaterial::GetShaderTypesForLayout(const FShaderMapLayout & Layout,FVertexFactoryType * VertexFactory,TArray<FDebugShaderTypeInfo> & OutShaderInfo) const
```

AST · строки 4950–4980

```
4952 Объявляет — FDebugShaderTypeInfo DebugInfo;
4953 Записывает в DebugInfo.VFType значение VertexFactory
4955 Перебор — for (const FShaderLayoutEntry& Shader : Layout.Shaders)
4957   Если (ShouldCache(Shader.ShaderType, VertexFactory))
4959     Вызывает DebugInfo.ShaderTypes.Add(Shader.ShaderType)
4963 Перебор — for (const FShaderPipelineType* Pipeline : Layout.ShaderPipelines)
4965   Если (ShouldCachePipeline(Pipeline, VertexFactory))
4967     Объявляет — FDebugShaderPipelineInfo PipelineInfo;
4968     Записывает в PipelineInfo.Pipeline значение Pipeline
4970     Перебор — for (const FShaderType* Type : Pipeline->GetStages())
4972       Вызывает PipelineInfo.ShaderTypes.Add((FShaderType*)Type)
4975     Вызывает DebugInfo.Pipelines.Add(PipelineInfo)
4979 Вызывает OutShaderInfo.Add(DebugInfo)
```

<a id="sym-1338204"></a>

## FMaterial::GetShaderTypes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4983 · function

```
void FMaterial::GetShaderTypes(EShaderPlatform Platform,const FPlatformTypeLayoutParameters & LayoutParams,TArray<FDebugShaderTypeInfo> & OutShaderInfo) const
```

AST · строки 4983–4986

```
4985 Вызывает GetShaderTypes(LayoutParams, OutShaderInfo, FConservativeShaderParameters(this))
```

<a id="sym-1338205"></a>

## FMaterial::GetShaderTypes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4988 · function

```
void FMaterial::GetShaderTypes(const FPlatformTypeLayoutParameters & LayoutParams,TArray<FDebugShaderTypeInfo> & OutShaderInfo) const
```

AST · строки 4988–4992

```
4990 Объявляет — const FConservativeShaderParameters MaterialParameters(this);
4991 Вызывает GetShaderTypes(LayoutParams, OutShaderInfo, MaterialParameters)
```

<a id="sym-1338206"></a>

## FMaterial::GetShaderTypes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 4994 · function

```
void FMaterial::GetShaderTypes(const FPlatformTypeLayoutParameters & LayoutParams,TArray<FDebugShaderTypeInfo> & OutShaderInfo,const FMaterialShaderParameters & InParameters) const
```

AST · строки 4994–5003

```
4996 Объявляет — const FMaterialShaderMapLayout& Layout = AcquireMaterialShaderMapLayout(GetShaderPlatform(), GetShaderPermutationFlags(LayoutParams), InParameters);
4997 Вызывает GetShaderTypesForLayout(Layout, nullptr, OutShaderInfo)
4999 Перебор — for (const FMeshMaterialShaderMapLayout& MeshLayout : Layout.MeshShaderMaps)
5001   Вызывает GetShaderTypesForLayout(MeshLayout, MeshLayout.VertexFactoryType, OutShaderInfo)
```

<a id="sym-1338207"></a>

## FMaterialUpdateContext::FMaterialUpdateContext

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5007 · function

```
FMaterialUpdateContext::FMaterialUpdateContext(uint32 Options,EShaderPlatform InShaderPlatform)
```

AST · строки 5007–5029

```
5009 Объявляет — bool bReregisterComponents = (Options & EOptions::ReregisterComponents) != 0;
5010 Объявляет — bool bRecreateRenderStates = ((Options & EOptions::RecreateRenderStates) != 0) && FApp::CanEverRender();
5012 Записывает в bSyncWithRenderingThread значение (Options & EOptions::SyncWithRenderingThread) != 0
5013 Записывает в bSkipRecacheStaticPermutations значение (Options & EOptions::SkipRecacheStaticPermutations) != 0
5014 Записывает в bSkipUpdateStaticDrawLists значение (Options & EOptions::SkipUpdateStaticDrawLists) != 0
5016 Если (bReregisterComponents)
5018   Записывает в ComponentReregisterContext значение MakeUnique<FGlobalComponentReregisterContext>()
5020 Иначе
5020   Если (bRecreateRenderStates)
5022     Записывает в ComponentRecreateRenderStateContext значение MakeUnique<FGlobalComponentRecreateRenderStateContext>()
5024 Если (bSyncWithRenderingThread)
5026   Вызывает FlushRenderingCommands()
5028 Записывает в ShaderPlatform значение InShaderPlatform
```

<a id="sym-1338208"></a>

## FMaterialUpdateContext::AddMaterial

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5031 · function

```
void FMaterialUpdateContext::AddMaterial(UMaterial * Material)
```

AST · строки 5031–5035

```
5033 Вызывает UpdatedMaterials.Add(Material)
5034 Вызывает UpdatedMaterialInterfaces.Add(Material)
```

<a id="sym-1338209"></a>

## FMaterialUpdateContext::AddMaterialInstance

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5037 · function

```
void FMaterialUpdateContext::AddMaterialInstance(UMaterialInstance * Instance)
```

AST · строки 5037–5041

```
5039 Вызывает UpdatedMaterials.Add(Instance->GetMaterial())
5040 Вызывает UpdatedMaterialInterfaces.Add(Instance)
```

<a id="sym-1338210"></a>

## FMaterialUpdateContext::AddMaterialInterface

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5043 · function

```
void FMaterialUpdateContext::AddMaterialInterface(UMaterialInterface * Interface)
```

AST · строки 5043–5047

```
5045 Вызывает UpdatedMaterials.Add(Interface->GetMaterial())
5046 Вызывает UpdatedMaterialInterfaces.Add(Interface)
```

<a id="sym-1338211"></a>

## FMaterialUpdateContext::~FMaterialUpdateContext

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5049 · function

```
FMaterialUpdateContext::~FMaterialUpdateContext()
```

AST · строки 5049–5196

```
5051 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialUpdateContext::~FMaterialUpdateContext)
5053 Объявляет — double StartTime = FPlatformTime::Seconds();
5054 Объявляет — bool bProcess = false;
5058 Вызывает UMaterialInterface::IterateOverActiveFeatureLevels([&](ERHIFeatureLevel::Type InFeatureLevel) { if (ShaderPlatform == GShaderPlatformForFeatureLevel[InFeatureLevel]) { bProcess = true; } })
5066 Если (!bProcess)
5068   Завершает вызов без значения
5071 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
5076 Если (bSyncWithRenderingThread)
5078   Вызывает FlushRenderingCommands()
5081 Объявляет — TArray<const FMaterial*> MaterialResourcesToUpdate;
5082 Объявляет — TArray<UMaterialInstance*> InstancesToUpdate;
5084 Объявляет — const bool bUpdateStaticDrawLists = !bSkipUpdateStaticDrawLists && !ComponentReregisterContext && !ComponentRecreateRenderStateContext && FApp::CanEverRender();
5087 Если (bUpdateStaticDrawLists)
5089   Цикл — for (TSet<UMaterial*>::TConstIterator It(UpdatedMaterials); It; ++It)
5091     Объявляет — UMaterial* Material = *It;
5092     Вызывает MaterialResourcesToUpdate.Append(Material->MaterialResources)
5099 Цикл — for (TObjectIterator<UMaterialInstance> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
5101   Объявляет — UMaterialInstance* CurrentMaterialInstance = *It;
5102   Объявляет — UMaterial* BaseMaterial = CurrentMaterialInstance->GetMaterial();
5104   Если (UpdatedMaterials.Contains(BaseMaterial))
5107     Цикл — for (auto InterfaceIt = UpdatedMaterialInterfaces.CreateConstIterator(); InterfaceIt; ++InterfaceIt)
5109       Если (CurrentMaterialInstance->IsDependent(*InterfaceIt))
5111         Вызывает InstancesToUpdate.Add(CurrentMaterialInstance)
5112         Выходит из ближайшего цикла или switch — break;
5121 Объявляет — int32 NumInstancesWithStaticPermutations = 0;
5123 Объявляет — TFunction<void(UMaterialInstance* MI)> UpdateInstance = [&](UMaterialInstance* MI) { if (MI->Parent && InstancesToUpdate.Contains(MI->Parent)) { if (UMaterialInstance* ParentInst = Cast<UMaterialInstance>(MI->Parent)) { UpdateInstance(ParentInst); } } #if WITH_EDITOR MI->UpdateCachedData(); #endif MI->RecacheUniformExpressions(true); if (!bSkipRecacheStaticPermutations) { MI->InitStaticPermutation(EMaterialShaderPrecompileMode::None);//bHasStaticPermutation can change. } if (MI->bHasStaticPermutationResource) { NumInstancesWithStaticPermutations++; // Collect FMaterial's that have been recompiled if (bUpdateStaticDrawLists) { MaterialResourcesToUpdate.Append(MI->StaticPermutationMaterialResources); } } InstancesToUpdate.Remove(MI); };
5153 Цикл с условием — while (InstancesToUpdate.Num() > 0)
5155   Вызывает UpdateInstance(InstancesToUpdate.Last())
5158 Перебор — for (FSceneInterface* Scene : GetRendererModule().GetAllocatedScenes())
5160   Вызывает ENQUEUE_RENDER_COMMAND(ReloadNaniteFixedFunctionBins)( [Scene](FRHICommandListImmediate& RHICmdList) mutable { Scene->ReloadNaniteFixedFunctionBins(); })
5167 Если (bUpdateStaticDrawLists)
5172   Вызывает GetRendererModule().UpdateStaticDrawListsForMaterials(MaterialResourcesToUpdate)
5174 Иначе
5174   Если (ComponentReregisterContext)
5176     Вызывает ComponentReregisterContext.Reset()
5178   Иначе
5178     Если (ComponentRecreateRenderStateContext)
5180       Вызывает ComponentRecreateRenderStateContext.Reset()
5183 Объявляет — double EndTime = FPlatformTime::Seconds();
5185 Если (UpdatedMaterials.Num() > 0)
5187   Вызывает UE_LOGF(LogMaterial, Verbose, "%.2f seconds spent updating %d materials, %d interfaces, %d instances, %d with static permutations.", (float)(EndTime - StartTime), UpdatedMaterials.Num(), UpdatedMaterialInterfaces.Num(), InstancesToUpdate.Num(), NumInstancesWithStaticPermutations )
```

<a id="sym-1338212"></a>

## FMaterialUpdateContext::~FMaterialUpdateContext::__anon437ff8cf1502

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5059 · function

```
FMaterialUpdateContext::~FMaterialUpdateContext::__anon437ff8cf1502(ERHIFeatureLevel::Type InFeatureLevel)
```

Лямбда AST · строки 5059–5064

```
5058 Захват лямбды — [&]
5060 Если (ShaderPlatform == GShaderPlatformForFeatureLevel[InFeatureLevel])
5062   Записывает в bProcess значение true
```

<a id="sym-1338213"></a>

## FMaterialUpdateContext::~FMaterialUpdateContext::__anon437ff8cf1602

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5124 · function

```
FMaterialUpdateContext::~FMaterialUpdateContext::__anon437ff8cf1602(UMaterialInstance* MI)
```

Лямбда AST · строки 5124–5151

```
5123 Захват лямбды — [&]
5125 Если (MI->Parent && InstancesToUpdate.Contains(MI->Parent))
5127   Если (UMaterialInstance* ParentInst = Cast<UMaterialInstance>(MI->Parent))
5129     Вызывает UpdateInstance(ParentInst)
5133 Ветка препроцессора — #if WITH_EDITOR
5134   Вызывает MI->UpdateCachedData()
5136 Вызывает MI->RecacheUniformExpressions(true)
5137 Если (!bSkipRecacheStaticPermutations)
5139   Вызывает MI->InitStaticPermutation(EMaterialShaderPrecompileMode::None)
5141 Если (MI->bHasStaticPermutationResource)
5143   Операция — NumInstancesWithStaticPermutations++
5145   Если (bUpdateStaticDrawLists)
5147     Вызывает MaterialResourcesToUpdate.Append(MI->StaticPermutationMaterialResources)
5150 Вызывает InstancesToUpdate.Remove(MI)
```

<a id="sym-1338214"></a>

## FMaterialUpdateContext::~FMaterialUpdateContext::__anon437ff8cf1702

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5162 · function

```
FMaterialUpdateContext::~FMaterialUpdateContext::__anon437ff8cf1702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5162–5164

```
5161 Захват лямбды — [Scene]
5163 Вызывает Scene->ReloadNaniteFixedFunctionBins()
```

<a id="sym-1338215"></a>

## UMaterialInterface::IsPropertyActive

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5198 · function

```
bool UMaterialInterface::IsPropertyActive(EMaterialProperty InProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5198–5204

```
5203 Возвращает false
```

<a id="sym-1338216"></a>

## UMaterialInterface::CompilePropertyEx

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5208 · function

```
int32 UMaterialInterface::CompilePropertyEx(FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

AST · строки 5208–5211

```
5210 Возвращает INDEX_NONE
```

<a id="sym-1338217"></a>

## UMaterialInterface::CompileProperty

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5213 · function

```
int32 UMaterialInterface::CompileProperty(FMaterialCompiler * Compiler,EMaterialProperty Property,uint32 ForceCastFlags)
```

AST · строки 5213–5243

```
5215 Объявляет — int32 Result = INDEX_NONE;
5217 Если (IsPropertyActive(Property))
5219   Записывает в Result значение CompilePropertyEx(Compiler, FMaterialAttributeDefinitionMap::GetID(Property))
5221 Иначе
5223   Записывает в Result значение FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Property)
5226 Если (Result == INDEX_NONE && Property == MP_FrontMaterial && Substrate::IsSubstrateEnabled())
5228   Записывает в Result значение Compiler->SubstrateCreateAndRegisterNullMaterial()
5231 Если (Result != INDEX_NONE)
5234   Объявляет — const EMaterialValueType ResultType = Compiler->GetParameterType(Result);
5235   Объявляет — const EMaterialValueType PropertyType = FMaterialAttributeDefinitionMap::GetValueType(Property);
5236   Если ((ForceCastFlags & MFCF_ForceCast) || IsLWCType(ResultType) != IsLWCType(PropertyType))
5238     Записывает в Result значение Compiler->ForceCast(Result, PropertyType, ForceCastFlags)
5242 Возвращает Result
```

<a id="sym-1338218"></a>

## UMaterialInterface::AnalyzeMaterialProperty

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5246 · function

```
void UMaterialInterface::AnalyzeMaterialProperty(EMaterialProperty InProperty,int32 & OutNumTextureCoordinates,bool & bOutRequiresVertexData)
```

AST · строки 5246–5255

```
5248 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5249   Объявляет — FMaterialAnalysisResult Result;
5250   Вызывает AnalyzeMaterialPropertyEx(InProperty, Result)
5252   Записывает в OutNumTextureCoordinates значение Result.TextureCoordinates.FindLast(true) + 1
5253   Записывает в bOutRequiresVertexData значение Result.bRequiresVertexData
```

<a id="sym-1338219"></a>

## UMaterialInterface::AnalyzeMaterialPropertyEx

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5257 · function

```
void UMaterialInterface::AnalyzeMaterialPropertyEx(EMaterialProperty InProperty,FMaterialAnalysisResult & OutResult)
```

AST · строки 5257–5266

```
5259 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5260   Вызывает AnalyzeMaterialCompilationInCallback([InProperty, this](FMaterialCompiler* Compiler) { Compiler->SetMaterialProperty(InProperty); this->CompileProperty(Compiler, InProperty); }, OutResult)
```

<a id="sym-1338220"></a>

## UMaterialInterface::AnalyzeMaterialPropertyEx::__anon437ff8cf1802

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5261 · function

```
UMaterialInterface::AnalyzeMaterialPropertyEx::__anon437ff8cf1802(FMaterialCompiler* Compiler)
```

Лямбда AST · строки 5261–5264

```
5260 Захват лямбды — [InProperty, this]
5262 Вызывает Compiler->SetMaterialProperty(InProperty)
5263 Вызывает this->CompileProperty(Compiler, InProperty)
```

<a id="sym-1338221"></a>

## UMaterialInterface::AnalyzeMaterialCustomOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5268 · function

```
void UMaterialInterface::AnalyzeMaterialCustomOutput(UMaterialExpressionCustomOutput * InCustomOutput,int32 InOutputIndex,FMaterialAnalysisResult & OutResult)
```

AST · строки 5268–5277

```
5270 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5271   Вызывает AnalyzeMaterialCompilationInCallback([InCustomOutput, InOutputIndex](FMaterialCompiler* Compiler) { Compiler->SetMaterialProperty(MP_MAX, InCustomOutput->GetShaderFrequency(InOutputIndex)); InCustomOutput->Compile(Compiler, InOutputIndex); }, OutResult)
```

<a id="sym-1338222"></a>

## UMaterialInterface::AnalyzeMaterialCustomOutput::__anon437ff8cf1902

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5272 · function

```
UMaterialInterface::AnalyzeMaterialCustomOutput::__anon437ff8cf1902(FMaterialCompiler* Compiler)
```

Лямбда AST · строки 5272–5275

```
5271 Захват лямбды — [InCustomOutput, InOutputIndex]
5273 Вызывает Compiler->SetMaterialProperty(MP_MAX, InCustomOutput->GetShaderFrequency(InOutputIndex))
5274 Вызывает InCustomOutput->Compile(Compiler, InOutputIndex)
```

<a id="sym-1338223"></a>

## UMaterialInterface::AnalyzeMaterialCompilationInCallback

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5279 · function

```
void UMaterialInterface::AnalyzeMaterialCompilationInCallback(TFunctionRef<void (FMaterialCompiler *)> InCompilationCallback,FMaterialAnalysisResult & OutResult)
```

AST · строки 5279–5331

```
5281 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5284   Операция — class FMaterialAnalyzer : public FHLSLMaterialTranslator { public: FMaterialAnalyzer(FMaterial* InMaterial, FMaterialCompilationOutput& InMaterialCompilationOutput, const FStaticParameterSet& StaticParameters, EShaderPlatform InPlatform, EMaterialQualityLevel::Type InQualityLevel, ERHIFeatureLevel::Type InFeatureLevel) : FHLSLMaterialTranslator(InMaterial, InMaterialCompilationOutput, StaticParameters, InPlatform, InQualityLevel, InFeatureLevel) {} using FHLSLMaterialTranslator::AllocatedUserTexCoords; using FHLSLMaterialTranslator::ShadingModelsFromCompilation; using FHLSLMaterialTranslator::bUsesVertexColor; using FHLSLMaterialTranslator::bUsesTransformVector; using FHLSLMaterialTranslator::bNeedsWorldPositionExcludingShaderOffsets; using FHLSLMaterialTranslator::bUsesAOMaterialMask; using FHLSLMaterialTranslator::bUsesLightmapUVs; using FHLSLMaterialTranslator::bUsesVertexPosition; }
5301   Объявляет — FMaterialCompilationOutput TempOutput;
5302   Объявляет — FMaterialResource* MaterialResource = GetMaterialResource(GMaxRHIShaderPlatform);
5303   Если (MaterialResource == nullptr)
5305     Вызывает ForceRecompileForRendering()
5306     Записывает в MaterialResource значение GetMaterialResource(GMaxRHIShaderPlatform)
5309   Объявляет — FMaterialShaderMapId ShaderMapID;
5310   Вызывает MaterialResource->BuildShaderMapId(ShaderMapID, nullptr)
5311   Объявляет — FStaticParameterSet StaticParamSet;
5312   Вызывает MaterialResource->GetStaticParameterSet(StaticParamSet)
5313   Объявляет — FMaterialAnalyzer MaterialTranslator(MaterialResource, TempOutput, StaticParamSet, GMaxRHIShaderPlatform, MaterialResource->GetQualityLevel(), GMaxRHIFeatureLevel);
5315   Вызывает InCompilationCallback(&MaterialTranslator)
5318   Записывает в OutResult.TextureCoordinates значение MaterialTranslator.AllocatedUserTexCoords
5319   Записывает в OutResult.ShadingModels значение MaterialTranslator.ShadingModelsFromCompilation
5320   Записывает в OutResult.bRequiresVertexData значение MaterialTranslator.bUsesVertexColor || MaterialTranslator.bUsesTransformVector || MaterialTranslator.bNeedsWorldPositionExcludingShaderOffsets || MaterialTranslator.bUsesAOMaterialMask || MaterialTranslator.bUsesLightmapUVs || MaterialTranslator.bUsesVertexPosition
5327   Записывает в OutResult.bRequiresWorldPosition значение MaterialTranslator.bNeedsWorldPositionExcludingShaderOffsets
5328   Записывает в OutResult.EstimatedNumTextureSamplesVS значение TempOutput.EstimatedNumTextureSamplesVS
5329   Записывает в OutResult.EstimatedNumTextureSamplesPS значение TempOutput.EstimatedNumTextureSamplesPS
```

<a id="sym-1338224"></a>

## UMaterialInterface::AnalyzeMaterialCompilationInCallback::FMaterialAnalyzer::FMaterialAnalyzer

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5287 · function

```
UMaterialInterface::AnalyzeMaterialCompilationInCallback::FMaterialAnalyzer::FMaterialAnalyzer(FMaterial * InMaterial,FMaterialCompilationOutput & InMaterialCompilationOutput,const FStaticParameterSet & StaticParameters,EShaderPlatform InPlatform,EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 5287–5289

```
5288 Инициализирует — : FHLSLMaterialTranslator(InMaterial, InMaterialCompilationOutput, StaticParameters, InPlatform, InQualityLevel, InFeatureLevel)
5289 Пустое тело функции.
```

<a id="sym-1338225"></a>

## UMaterialInterface::AnalyzeMaterialTranslationOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5333 · function

```
void UMaterialInterface::AnalyzeMaterialTranslationOutput(FMaterialResource * MaterialResource,EShaderPlatform ShaderPlatform,FMaterialAnalysisResult & OutResult)
```

Передаёт управление UMaterialInterface::AnalyzeMaterialTranslationOutput с аргументами MaterialResource, ShaderPlatform, false, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 5333–5336

```
5335 Вызывает UMaterialInterface::AnalyzeMaterialTranslationOutput(MaterialResource, ShaderPlatform, false, OutResult)
```

<a id="sym-1338226"></a>

## UMaterialInterface::AnalyzeMaterialTranslationOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5338 · function

```
void UMaterialInterface::AnalyzeMaterialTranslationOutput(FMaterialResource * MaterialResource,EShaderPlatform ShaderPlatform,bool ValidationMode,FMaterialAnalysisResult & OutResult)
```

AST · строки 5338–5356

```
5340 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5341   Объявляет — FStaticParameterSet StaticParamSet;
5342   Вызывает MaterialResource->GetStaticParameterSet(StaticParamSet)
5344   Объявляет — FMaterialCompilationOutput TempOutput;
5345   Объявляет — FHLSLMaterialTranslator MaterialTranslator(MaterialResource, TempOutput, StaticParamSet, ShaderPlatform, MaterialResource->GetQualityLevel(), MaterialResource->GetFeatureLevel());
5346   Вызывает MaterialTranslator.EnableValidationMode(ValidationMode)
5348   Объявляет — const EHLSLMaterialTranslatorResult TranslationResult = MaterialTranslator.Translate(true);
5350   Записывает в OutResult.bTranslationSuccess значение TranslationResult == EHLSLMaterialTranslatorResult::Success
5351   Записывает в OutResult.EstimatedNumTextureSamplesVS значение TempOutput.EstimatedNumTextureSamplesVS
5352   Записывает в OutResult.EstimatedNumTextureSamplesPS значение TempOutput.EstimatedNumTextureSamplesPS
5353   Ветка препроцессора — #else
5354     Записывает в OutResult значение {}
```

<a id="sym-1338227"></a>

## UMaterialInterface::IsTextureReferencedByProperty

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5359 · function

```
bool UMaterialInterface::IsTextureReferencedByProperty(EMaterialProperty InProperty,const UTexture * InTexture)
```

AST · строки 5359–5397

```
5361 Операция — class FFindTextureVisitor : public IMaterialExpressionVisitor { public: explicit FFindTextureVisitor(const UTexture* InTexture) : Texture(InTexture), FoundTexture(false) {} virtual EMaterialExpressionVisitResult Visit(UMaterialExpression* InExpression) override { const UMaterialExpression::ReferencedTextureArray ReferencedTextures = InExpression->GetReferencedTextures(); if (ReferencedTextures.Contains( Texture )) { FoundTexture = true; return MVR_STOP; } return MVR_CONTINUE; } const UTexture* Texture; bool FoundTexture; }
5381 Объявляет — FMaterialResource* MaterialResource = GetMaterialResource(GMaxRHIShaderPlatform);
5382 Если (!MaterialResource)
5384   Возвращает false
5387 Объявляет — FMaterialCompilationOutput TempOutput;
5388 Объявляет — FMaterialShaderMapId ShaderMapID;
5389 Вызывает MaterialResource->BuildShaderMapId(ShaderMapID, nullptr)
5390 Объявляет — FStaticParameterSet StaticParamSet;
5391 Вызывает MaterialResource->GetStaticParameterSet(StaticParamSet)
5392 Объявляет — FHLSLMaterialTranslator MaterialTranslator(MaterialResource, TempOutput, StaticParamSet, GMaxRHIShaderPlatform, MaterialResource->GetQualityLevel(), GMaxRHIFeatureLevel);
5394 Объявляет — FFindTextureVisitor Visitor(InTexture);
5395 Вызывает MaterialTranslator.VisitExpressionsForProperty(InProperty, Visitor)
5396 Возвращает Visitor.FoundTexture
```

<a id="sym-1338228"></a>

## UMaterialInterface::IsTextureReferencedByProperty::FFindTextureVisitor::FFindTextureVisitor

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5364 · function

```
UMaterialInterface::IsTextureReferencedByProperty::FFindTextureVisitor::FFindTextureVisitor(const UTexture * InTexture)
```

AST · строки 5364–5364

```
5364 Инициализирует — : Texture(InTexture), FoundTexture(false)
5364 Пустое тело функции.
```

<a id="sym-1338229"></a>

## UMaterialInterface::IsTextureReferencedByProperty::FFindTextureVisitor::Visit

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5366 · function

```
EMaterialExpressionVisitResult UMaterialInterface::IsTextureReferencedByProperty::FFindTextureVisitor::Visit(UMaterialExpression * InExpression)
```

AST · строки 5366–5375

```
5368 Объявляет — const UMaterialExpression::ReferencedTextureArray ReferencedTextures = InExpression->GetReferencedTextures();
5369 Если (ReferencedTextures.Contains( Texture ))
5371   Записывает в FoundTexture значение true
5372   Возвращает MVR_STOP
5374 Возвращает MVR_CONTINUE
```

<a id="sym-1338230"></a>

## DoMaterialAttributeReorder

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5404 · function

```
void DoMaterialAttributeReorder(FExpressionInput * Input,const FPackageFileVersion & UEVer,int32 RenderObjVer,int32 UE5MainVer)
```

AST · строки 5404–5462

```
5406 Если ( Input && Input->Expression && Input->Expression->IsA(UMaterialExpressionBreakMaterialAttributes::StaticClass()) )
5408   Если (UEVer < VER_UE4_MATERIAL_ATTRIBUTES_REORDERING )
5410     Выбор ветви — switch(Input->OutputIndex)
5412       Ветка 4
5412         Записывает в Input->OutputIndex значение 7
5412         Выходит из ближайшего цикла или switch — break;
5413       Ветка 5
5413         Записывает в Input->OutputIndex значение 4
5413         Выходит из ближайшего цикла или switch — break;
5414       Ветка 6
5414         Записывает в Input->OutputIndex значение 5
5414         Выходит из ближайшего цикла или switch — break;
5415       Ветка 7
5415         Записывает в Input->OutputIndex значение 6
5415         Выходит из ближайшего цикла или switch — break;
5419   Если (UEVer < VER_UE4_FIX_REFRACTION_INPUT_MASKING && Input->OutputIndex == 13 )
5421     Записывает в Input->Mask значение 1
5422     Записывает в Input->MaskR значение 1
5423     Записывает в Input->MaskG значение 1
5424     Записывает в Input->MaskB значение 1
5425     Записывает в Input->MaskA значение 0
5429   Если (UEVer < VER_UE4_ADD_ROOTCOMPONENT_TO_FOLIAGEACTOR && Input->OutputIndex >= 12 )
5431     Обновляет Input->OutputIndex операцией += с 2
5434   Если (RenderObjVer < FRenderingObjectVersion::AnisotropicMaterial)
5436     Объявляет — int32 OutputIdx = Input->OutputIndex;
5438     Если (OutputIdx >= 4)
5440       Операция — ++Input->OutputIndex
5443     Если (OutputIdx >= 8)
5445       Операция — ++Input->OutputIndex
5449   Если (UE5MainVer < FUE5MainStreamObjectVersion::RemovingTessellationParameters)
5452     Если (Input->OutputIndex == 11 || Input->OutputIndex == 12)
5454       Записывает в Input->Expression значение nullptr
5456     Иначе
5456       Если (Input->OutputIndex >= 13)
5458         Обновляет Input->OutputIndex операцией -= с 2
```

<a id="sym-1338231"></a>

## FMaterialInstanceBasePropertyOverrides::FMaterialInstanceBasePropertyOverrides

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5466 · function

```
FMaterialInstanceBasePropertyOverrides::FMaterialInstanceBasePropertyOverrides()
```

AST · строки 5466–5500

```
5467 Инициализирует — :bOverride_OpacityMaskClipValue(false) ,bOverride_BlendMode(false) ,bOverride_ShadingModel(false) ,bOverride_DitheredLODTransition(false) ,bOverride_CastDynamicShadowAsMasked(false) ,bOverride_TwoSided(false) ,bOverride_bIsThinSurface(false) ,bOverride_OutputTranslucentVelocity(false) ,bOverride_bHasPixelAnimation(false) ,bOverride_bEnableTessellation(false) ,bOverride_DisplacementScaling(false) ,bOverride_bEnableDisplacementFade(false) ,bOverride_DisplacementFadeRange(false) ,bOverride_MaxWorldPositionOffsetDisplacement(false) ,bOverride_CompatibleWithLumenCardSharing(false) ,bOverride_UsageFlags(0) ,TwoSided(0) ,bIsThinSurface(false) ,DitheredLODTransition(0) ,bCastDynamicShadowAsMasked(false) ,bOutputTranslucentVelocity(false) ,bHasPixelAnimation(false) ,bEnableTessellation(false) ,bEnableDisplacementFade(false) ,bCompatibleWithLumenCardSharing(false) ,BlendMode(BLEND_Opaque) ,ShadingModel(MSM_DefaultLit) ,OpacityMaskClipValue(.333333f) ,DisplacementScaling() ,DisplacementFadeRange() ,MaxWorldPositionOffsetDisplacement(0.0f) ,UsageFlags(0)
5499 Пустое тело функции.
```

<a id="sym-1338232"></a>

## FMaterialInstanceBasePropertyOverrides::operator ==

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5502 · function

```
bool FMaterialInstanceBasePropertyOverrides::operator ==(const FMaterialInstanceBasePropertyOverrides & Other) const
```

AST · строки 5502–5536

```
5504 Возвращает bOverride_OpacityMaskClipValue == Other.bOverride_OpacityMaskClipValue && bOverride_BlendMode == Other.bOverride_BlendMode && bOverride_ShadingModel == Other.bOverride_ShadingModel && bOverride_DitheredLODTransition == Other.bOverride_DitheredLODTransition && bOverride_CastDynamicShadowAsMasked == Other.bOverride_CastDynamicShadowAsMasked && bOverride_TwoSided == Other.bOverride_TwoSided && bOverride_bIsThinSurface == Other.bOverride_bIsThinSurface && bOverride_OutputTranslucentVelocity == Other.bOverride_OutputTranslucentVelocity && bOverride_bHasPixelAnimation == Other.bOverride_bHasPixelAnimation && bOverride_bEnableTessellation == Other.bOverride_bEnableTessellation && bOverride_DisplacementScaling == Other.bOverride_DisplacementScaling && bOverride_bEnableDisplacementFade == Other.bOverride_bEnableDisplacementFade && bOverride_DisplacementFadeRange == Other.bOverride_DisplacementFadeRange && bOverride_MaxWorldPositionOffsetDisplacement == Other.bOverride_MaxWorldPositionOffsetDisplacement && bOverride_CompatibleWithLumenCardSharing == Other.bOverride_CompatibleWithLumenCardSharing && bOverride_UsageFlags == Other.bOverride_UsageFlags && OpacityMaskClipValue == Other.OpacityMaskClipValue && BlendMode == Other.BlendMode && TwoSided == Other.TwoSided && ShadingModel == Other.ShadingModel && bIsThinSurface == Other.bIsThinSurface && DitheredLODTransition == Other.DitheredLODTransition && bCastDynamicShadowAsMasked == Other.bCastDynamicShadowAsMasked && bOutputTranslucentVelocity == Other.bOutputTranslucentVelocity && bHasPixelAnimation == Other.bHasPixelAnimation && bEnableTessellation == Other.bEnableTessellation && DisplacementScaling == Other.DisplacementScaling && bEnableDisplacementFade == Other.bEnableDisplacementFade && DisplacementFadeRange == Other.DisplacementFadeRange && bCompatibleWithLumenCardSharing == Other.bCompatibleWithLumenCardSharing && MaxWorldPositionOffsetDisplacement == Other.MaxWorldPositionOffsetDisplacement && UsageFlags == Other.UsageFlags
```

<a id="sym-1338233"></a>

## FMaterialInstanceBasePropertyOverrides::operator !=

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5538 · function

```
bool FMaterialInstanceBasePropertyOverrides::operator !=(const FMaterialInstanceBasePropertyOverrides & Other) const
```

AST · строки 5538–5541

```
5540 Возвращает !(*this == Other)
```

<a id="sym-1338234"></a>

## FMaterialShaderMapId::ContainsShaderType

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5545 · function

```
bool FMaterialShaderMapId::ContainsShaderType(const FShaderType * ShaderType,int32 PermutationId) const
```

AST · строки 5545–5557

```
5547 Цикл — for (int32 TypeIndex = 0; TypeIndex < ShaderTypeDependencies.Num(); TypeIndex++)
5549   Если (ShaderTypeDependencies[TypeIndex].ShaderTypeName == ShaderType->GetHashedName() && ShaderTypeDependencies[TypeIndex].PermutationId == PermutationId)
5552     Возвращает true
5556 Возвращает false
```

<a id="sym-1338235"></a>

## FMaterialShaderMapId::ContainsShaderPipelineType

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5559 · function

```
bool FMaterialShaderMapId::ContainsShaderPipelineType(const FShaderPipelineType * ShaderPipelineType) const
```

AST · строки 5559–5570

```
5561 Цикл — for (int32 TypeIndex = 0; TypeIndex < ShaderPipelineTypeDependencies.Num(); TypeIndex++)
5563   Если (ShaderPipelineTypeDependencies[TypeIndex].ShaderPipelineTypeName == ShaderPipelineType->GetHashedName())
5565     Возвращает true
5569 Возвращает false
```

<a id="sym-1338236"></a>

## FMaterialShaderMapId::ContainsVertexFactoryType

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5572 · function

```
bool FMaterialShaderMapId::ContainsVertexFactoryType(const FVertexFactoryType * VFType) const
```

AST · строки 5572–5583

```
5574 Цикл — for (int32 TypeIndex = 0; TypeIndex < VertexFactoryTypeDependencies.Num(); TypeIndex++)
5576   Если (VertexFactoryTypeDependencies[TypeIndex].VertexFactoryTypeName == VFType->GetHashedName())
5578     Возвращает true
5582 Возвращает false
```

<a id="sym-1338237"></a>

## FMaterialResourceMemoryWriter::FMaterialResourceMemoryWriter

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5587 · function

```
FMaterialResourceMemoryWriter::FMaterialResourceMemoryWriter(FArchive & Ar)
```

AST · строки 5587–5594

```
5587 Инициализирует — : FMemoryWriter(Bytes, Ar.IsPersistent(), false, TEXT("FShaderMapMemoryWriter")), ParentAr(&Ar)
5591 Вызывает check(Ar.IsSaving())
5592 Вызывает this->SetByteSwapping(Ar.IsByteSwapping())
5593 Вызывает this->SetSavePackageData(Ar.GetSavePackageData())
```

<a id="sym-1338238"></a>

## FMaterialResourceMemoryWriter::~FMaterialResourceMemoryWriter

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5596 · function

```
FMaterialResourceMemoryWriter::~FMaterialResourceMemoryWriter()
```

Передаёт управление SerializeToParentArchive без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5596–5599

```
5598 Вызывает SerializeToParentArchive()
```

<a id="sym-1338239"></a>

## FMaterialResourceMemoryWriter::operator <<

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5601 · function

```
FArchive & FMaterialResourceMemoryWriter::operator <<(class FName & Name)
```

Границы Ctags · строки 5601–5618

```
5603 Объявляет — const int32* Idx = Name2Indices.Find(Name.GetDisplayIndex());
5604 Объявляет — int32 NewIdx;
5605 Если (Idx)
5607   Записывает в NewIdx значение *Idx
5609 Иначе
5611   Записывает в NewIdx значение Name2Indices.Num()
5612   Вызывает Name2Indices.Add(Name.GetDisplayIndex(), NewIdx)
5614 Объявляет — int32 InstNum = Name.GetNumber();
5615 Операция — static_assert(sizeof(decltype(DeclVal<FName>().GetNumber())) == sizeof(int32), "FName serialization in FMaterialResourceMemoryWriter requires changing, InstNum is no longer 32-bit");
5616 Операция — *this << NewIdx << InstNum
5617 Возвращает *this
```

<a id="sym-1338240"></a>

## FMaterialResourceMemoryWriter::SerializeToParentArchive

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5620 · function

```
void FMaterialResourceMemoryWriter::SerializeToParentArchive()
```

AST · строки 5620–5645

```
5622 Объявляет — FArchive& Ar = *ParentAr;
5623 Вызывает check(Ar.IsSaving() && this->IsByteSwapping() == Ar.IsByteSwapping())
5626 Объявляет — TArray<FNameEntryId> DisplayIndices;
5627 Объявляет — auto NumNames = Name2Indices.Num();
5628 Вызывает DisplayIndices.Empty(NumNames)
5629 Вызывает DisplayIndices.AddDefaulted(NumNames)
5630 Перебор — for (const auto& Pair : Name2Indices)
5632   Записывает в DisplayIndices[Pair.Value] значение Pair.Key
5635 Операция — Ar << NumNames
5636 Перебор — for (FNameEntryId DisplayIdx : DisplayIndices)
5638   Вызывает FName::GetEntry(DisplayIdx)->Write(Ar)
5641 Операция — Ar << Locs
5642 Объявляет — auto NumBytes = Bytes.Num();
5643 Операция — Ar << NumBytes
5644 Вызывает Ar.Serialize(&Bytes[0], NumBytes)
```

<a id="sym-1338241"></a>

## FMaterialResourceProxyReader::FMaterialResourceProxyReader

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5647 · function

```
FMaterialResourceProxyReader::FMaterialResourceProxyReader(FArchive & Ar,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 5647–5656

```
5650 Инициализирует — : FArchiveProxy(Ar), OffsetToEnd(-1)
5654 Вызывает check(InnerArchive.IsLoading())
5655 Вызывает Initialize(FeatureLevel, QualityLevel, FeatureLevel != ERHIFeatureLevel::Num)
```

<a id="sym-1338242"></a>

## FMaterialResourceProxyReader::FMaterialResourceProxyReader

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5658 · function

```
FMaterialResourceProxyReader::FMaterialResourceProxyReader(const TCHAR * Filename,uint32 NameMapOffset,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 5658–5669

```
5662 Инициализирует — : TUniquePtr(IFileManager::Get().CreateFileReader(Filename, FILEREAD_NoFail)), // Create and store the FileArchive FArchiveProxy(*Get()), // Now link it to the archive proxy OffsetToEnd(-1)
5667 Вызывает InnerArchive.Seek(NameMapOffset)
5668 Вызывает Initialize(FeatureLevel, QualityLevel)
```

<a id="sym-1338243"></a>

## FMaterialResourceProxyReader::~FMaterialResourceProxyReader

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5671 · function

```
FMaterialResourceProxyReader::~FMaterialResourceProxyReader()
```

AST · строки 5671–5677

```
5673 Если (OffsetToEnd != -1)
5675   Вызывает InnerArchive.Seek(OffsetToEnd)
```

<a id="sym-1338244"></a>

## FMaterialResourceProxyReader::operator <<

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5679 · function

```
FArchive & FMaterialResourceProxyReader::operator <<(class FName & Name)
```

Границы Ctags · строки 5679–5695

```
5681 Объявляет — int32 NameIdx;
5682 Объявляет — int32 InstNum;
5683 Операция — static_assert(sizeof(decltype(DeclVal<FName>().GetNumber())) == sizeof(int32), "FName serialization in FMaterialResourceProxyReader requires changing, InstNum is no longer 32-bit");
5684 Операция — InnerArchive << NameIdx << InstNum
5685 Если (NameIdx >= 0 && NameIdx < Names.Num())
5687   Записывает в Name значение FName(Names[NameIdx], InstNum)
5689 Иначе
5691   Вызывает UE_LOGF(LogMaterial, Fatal, "FMaterialResourceProxyReader: deserialized an invalid FName, NameIdx=%d, Names.Num()=%d (Offset=%lld, InnerArchive.Tell()=%lld, OffsetToFirstResource=%lld)", NameIdx, Names.Num(), Tell(), InnerArchive.Tell(), OffsetToFirstResource)
5694 Возвращает *this
```

<a id="sym-1338245"></a>

## FMaterialResourceProxyReader::Initialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5697 · function

```
void FMaterialResourceProxyReader::Initialize(ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,bool bSeekToEnd)
```

AST · строки 5697–5726

```
5702 Вызывает SCOPED_LOADTIMER(FMaterialResourceProxyReader_Initialize)
5704 Объявляет — decltype(Names.Num()) NumNames;
5705 Операция — InnerArchive << NumNames
5706 Вызывает Names.Empty(NumNames)
5707 Цикл — for (int32 Idx = 0; Idx < NumNames; ++Idx)
5709   Объявляет — FNameEntrySerialized Entry(ENAME_LinkerConstructor);
5710   Операция — InnerArchive << Entry
5711   Вызывает Names.Add(Entry)
5714 Объявляет — TArray<FMaterialResourceLocOnDisk> Locs;
5715 Операция — InnerArchive << Locs
5716 Вызывает check(Locs[0].Offset == 0)
5717 Объявляет — decltype(DeclVal<TArray<uint8>>().Num()) NumBytes;
5718 Операция — InnerArchive << NumBytes
5720 Записывает в OffsetToFirstResource значение InnerArchive.Tell()
5722 Если (bSeekToEnd)
5724   Записывает в OffsetToEnd значение OffsetToFirstResource + NumBytes
```

<a id="sym-1338246"></a>

## SetShaderMapsOnMaterialResources_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5730 · function

```
void SetShaderMapsOnMaterialResources_RenderThread(FRHICommandListImmediate & RHICmdList,FMaterialsToUpdateMap & MaterialsToUpdate)
```

AST · строки 5730–5770

```
5732 Вызывает SCOPE_CYCLE_COUNTER(STAT_Scene_SetShaderMapsOnMaterialResources_RT)
5734 Ветка препроцессора — #if WITH_EDITOR
5735   Объявляет — bool bUpdateFeatureLevel[ERHIFeatureLevel::Num] = { false };
5738   Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
5740   Перебор — for (auto& It : MaterialsToUpdate)
5742     Объявляет — FMaterial* Material = It.Key;
5743     Вызывает Material->SetRenderingThreadShaderMap(It.Value)
5745     Записывает в bUpdateFeatureLevel[Material->GetFeatureLevel()] значение true
5750   Цикл — for (int32 FeatureLevelIndex = 0; FeatureLevelIndex < UE_ARRAY_COUNT(bUpdateFeatureLevel); ++FeatureLevelIndex)
5752     Если (bUpdateFeatureLevel[FeatureLevelIndex])
5754       Объявляет — const ERHIFeatureLevel::Type MaterialFeatureLevel = (ERHIFeatureLevel::Type) FeatureLevelIndex;
5756       Объявляет — FScopeLock Locker(&FMaterialRenderProxy::GetMaterialRenderProxyMapLock());
5757       Перебор — for (FMaterialRenderProxy* MaterialProxy : FMaterialRenderProxy::GetMaterialRenderProxyMap())
5759         Объявляет — const FMaterial* Material = MaterialProxy->GetMaterialNoFallback(MaterialFeatureLevel);
5762         Если (Material && Material->GetRenderingThreadShaderMap() && MaterialsToUpdate.ContainsByHash(GetTypeHash(Material), Material))
5764           Вызывает MaterialProxy->CacheUniformExpressions(RHICmdList, true)
```

<a id="sym-1338247"></a>

## FMaterial::SetShaderMapsOnMaterialResources

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5774 · function

```
void FMaterial::SetShaderMapsOnMaterialResources(const TMap<TRefCountPtr<FMaterial>,TRefCountPtr<FMaterialShaderMap>> & MaterialsToUpdate)
```

AST · строки 5774–5815

```
5776 Перебор — for (const auto& It : MaterialsToUpdate)
5778   Объявляет — FMaterial* Material = It.Key;
5779   Объявляет — const TRefCountPtr<FMaterialShaderMap>& ShaderMap = It.Value;
5780   Записывает в Material->GameThreadShaderMap значение ShaderMap
5781   Если (LIKELY(Material->GameThreadShaderMap))
5783     Вызывает Material->GameThreadShaderMap->GetResource()->SetOwnerName(Material->GetOwnerFName())
5784     Вызывает Material->bGameThreadShaderMapIsComplete.store(ShaderMap->IsComplete(Material, true), std::memory_order_relaxed)
5786   Иначе
5788     Вызывает Material->bGameThreadShaderMapIsComplete.store(false, std::memory_order_relaxed)
5792 Вызывает ENQUEUE_RENDER_COMMAND(FSetShaderMapOnMaterialResources)( [InMaterialsToUpdate = MaterialsToUpdate](FRHICommandListImmediate& RHICmdList) mutable { SetShaderMapsOnMaterialResources_RenderThread(RHICmdList, InMaterialsToUpdate); })
5802 Объявляет — FScopeLock Locker(&FMaterialRenderProxy::GetMaterialRenderProxyMapLock());
5803 Перебор — for (FMaterialRenderProxy* Proxy : FMaterialRenderProxy::GetMaterialRenderProxyMap())
5805   Объявляет — UMaterialInstance* MI = Cast<UMaterialInstance>(Proxy->GetMaterialInterface());
5806   Цикл с условием — while (MI)
5808     Если (MI->Parent)
5810       Вызывает MI->Parent->ParentRefFence.BeginFence()
5812     Записывает в MI значение Cast<UMaterialInstance>(MI->Parent)
```

<a id="sym-1338248"></a>

## FMaterial::SetShaderMapsOnMaterialResources::__anon437ff8cf1a02

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5794 · function

```
FMaterial::SetShaderMapsOnMaterialResources::__anon437ff8cf1a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5794–5796

```
5793 Захват лямбды — [InMaterialsToUpdate = MaterialsToUpdate]
5795 Вызывает SetShaderMapsOnMaterialResources_RenderThread(RHICmdList, InMaterialsToUpdate)
```

<a id="sym-1338249"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5819 · function

```
FMaterialParameterValue::FMaterialParameterValue(EMaterialParameterType InType,const UE::Shader::FValue & InValue)
```

AST · строки 5819–5835

```
5821 Выбор ветви — switch (InType)
5823   Ветка EMaterialParameterType::Scalar
5823     Записывает в *this значение InValue.AsFloatScalar()
5823     Выходит из ближайшего цикла или switch — break;
5824   Ветка EMaterialParameterType::Vector
5824     Записывает в *this значение InValue.AsLinearColor()
5824     Выходит из ближайшего цикла или switch — break;
5825   Ветка EMaterialParameterType::DoubleVector
5825     Записывает в *this значение InValue.AsVector4d()
5825     Выходит из ближайшего цикла или switch — break;
5826   Ветка EMaterialParameterType::StaticSwitch
5826     Записывает в *this значение InValue.AsBoolScalar()
5826     Выходит из ближайшего цикла или switch — break;
5827   Ветка EMaterialParameterType::StaticComponentMask
5829     Объявляет — const UE::Shader::FBoolValue BoolValue = InValue.AsBool();
5830     Записывает в *this значение FMaterialParameterValue(BoolValue[0], BoolValue[1], BoolValue[2], BoolValue[3])
5831     Выходит из ближайшего цикла или switch — break;
5833   Ветка default
5833     Вызывает ensure(false)
5833     Записывает в Type значение EMaterialParameterType::None
5833     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338250"></a>

## FMaterialParameterValue::AsShaderValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5837 · function

```
UE::Shader::FValue FMaterialParameterValue::AsShaderValue() const
```

AST · строки 5837–5858

```
5839 Выбор ветви — switch (Type)
5841   Ветка EMaterialParameterType::Scalar
5841     Возвращает Float[0]
5842   Ветка EMaterialParameterType::Vector
5842     Возвращает UE::Shader::FValue(Float[0], Float[1], Float[2], Float[3])
5843   Ветка EMaterialParameterType::DoubleVector
5843     Возвращает UE::Shader::FValue(Double[0], Double[1], Double[2], Double[3])
5844   Ветка EMaterialParameterType::StaticSwitch
5844     Возвращает Bool[0]
5845   Ветка EMaterialParameterType::StaticComponentMask
5845     Возвращает UE::Shader::FValue(Bool[0], Bool[1], Bool[2], Bool[3])
5846   Ветка EMaterialParameterType::Texture
5847   Ветка EMaterialParameterType::TextureCollection
5848   Ветка EMaterialParameterType::ParameterCollection
5849   Ветка EMaterialParameterType::Font
5850   Ветка EMaterialParameterType::RuntimeVirtualTexture
5851   Ветка EMaterialParameterType::SparseVolumeTexture
5853     Возвращает UE::Shader::FValue()
5854   Ветка default
5855     Вызывает checkNoEntry()
5856     Возвращает UE::Shader::FValue()
```

<a id="sym-1338251"></a>

## FMaterialParameterValue::AsTextureObject

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5860 · function

```
UObject * FMaterialParameterValue::AsTextureObject() const
```

AST · строки 5860–5878

```
5862 Объявляет — UObject* Result = nullptr;
5863 Выбор ветви — switch (Type)
5865   Ветка EMaterialParameterType::Texture
5865     Записывает в Result значение Texture
5865     Выходит из ближайшего цикла или switch — break;
5866   Ветка EMaterialParameterType::RuntimeVirtualTexture
5866     Записывает в Result значение RuntimeVirtualTexture
5866     Выходит из ближайшего цикла или switch — break;
5867   Ветка EMaterialParameterType::SparseVolumeTexture
5867     Записывает в Result значение SparseVolumeTexture
5867     Выходит из ближайшего цикла или switch — break;
5868   Ветка EMaterialParameterType::Font
5869     Если (Font.Value && Font.Value->Textures.IsValidIndex(Font.Page))
5871       Записывает в Result значение Font.Value->Textures[Font.Page]
5873     Выходит из ближайшего цикла или switch — break;
5874   Ветка default
5875     Выходит из ближайшего цикла или switch — break;
5877 Возвращает Result
```

<a id="sym-1338252"></a>

## GetShaderValueType

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5880 · function

```
UE::Shader::FType GetShaderValueType(EMaterialParameterType Type)
```

AST · строки 5880–5901

```
5882 Выбор ветви — switch (Type)
5884   Ветка EMaterialParameterType::Scalar
5884     Возвращает UE::Shader::EValueType::Float1
5885   Ветка EMaterialParameterType::Vector
5885     Возвращает UE::Shader::EValueType::Float4
5886   Ветка EMaterialParameterType::DoubleVector
5886     Возвращает UE::Shader::EValueType::Double4
5887   Ветка EMaterialParameterType::StaticSwitch
5887     Возвращает UE::Shader::EValueType::Bool1
5888   Ветка EMaterialParameterType::StaticComponentMask
5888     Возвращает UE::Shader::EValueType::Bool4
5889   Ветка EMaterialParameterType::Texture
5890   Ветка EMaterialParameterType::TextureCollection
5891   Ветка EMaterialParameterType::ParameterCollection
5892   Ветка EMaterialParameterType::RuntimeVirtualTexture
5893   Ветка EMaterialParameterType::Font
5894     Возвращает FMaterialTextureValue::GetTypeName()
5895   Ветка EMaterialParameterType::SparseVolumeTexture
5896     Возвращает UE::Shader::EValueType::Void
5897   Ветка default
5898     Вызывает checkNoEntry()
5899     Возвращает UE::Shader::EValueType::Void
```

<a id="sym-1338253"></a>

## RemapParameterLayerIndex

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5904 · function

```
bool RemapParameterLayerIndex(TArrayView<const int32> IndexRemap,const TParameter & ParameterInfo,TParameter & OutResult)
```

AST · строки 5904–5944

```
5906 Объявляет — int32 NewIndex = INDEX_NONE;
5907 Выбор ветви — switch (ParameterInfo.Association)
5909   Ветка GlobalParameter
5911     Записывает в OutResult значение ParameterInfo
5912     Возвращает true
5913   Ветка LayerParameter
5914     Если (IndexRemap.IsValidIndex(ParameterInfo.Index))
5916       Записывает в NewIndex значение IndexRemap[ParameterInfo.Index]
5917       Если (NewIndex != INDEX_NONE)
5919         Записывает в OutResult значение ParameterInfo
5920         Записывает в OutResult.Index значение NewIndex
5921         Возвращает true
5924     Выходит из ближайшего цикла или switch — break;
5925   Ветка BlendParameter
5926     Если (IndexRemap.IsValidIndex(ParameterInfo.Index + 1))
5929       Записывает в NewIndex значение IndexRemap[ParameterInfo.Index + 1]
5930       Если (NewIndex != INDEX_NONE)
5932         Вызывает check(NewIndex > 0)
5933         Записывает в OutResult значение ParameterInfo
5934         Записывает в OutResult.Index значение NewIndex - 1
5935         Возвращает true
5938     Выходит из ближайшего цикла или switch — break;
5939   Ветка default
5940     Вызывает checkNoEntry()
5941     Выходит из ближайшего цикла или switch — break;
5943 Возвращает false
```

<a id="sym-1338254"></a>

## FMaterialParameterInfo::AppendString

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5946 · function

```
void FMaterialParameterInfo::AppendString(FString & Out) const
```

AST · строки 5946–5950

```
5948 Объявляет — FShaderKeyGenerator KeyGen(Out);
5949 Вызывает Append(KeyGen)
```

<a id="sym-1338255"></a>

## FMaterialParameterInfo::Append

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5952 · function

```
void FMaterialParameterInfo::Append(FShaderKeyGenerator & KeyGen) const
```

AST · строки 5952–5957

```
5954 Вызывает KeyGen.Append(Name)
5955 Вызывает KeyGen.Append(Association)
5956 Вызывает KeyGen.Append(Index)
```

<a id="sym-1338256"></a>

## FMaterialParameterInfo::RemapLayerIndex

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5959 · function

```
bool FMaterialParameterInfo::RemapLayerIndex(TArrayView<const int32> IndexRemap,FMaterialParameterInfo & OutResult) const
```

Возвращает результат RemapParameterLayerIndex с аргументами IndexRemap, *this, OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5959–5962

```
5961 Возвращает RemapParameterLayerIndex(IndexRemap, *this, OutResult)
```

<a id="sym-1338257"></a>

## FMemoryImageMaterialParameterInfo::RemapLayerIndex

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5964 · function

```
bool FMemoryImageMaterialParameterInfo::RemapLayerIndex(TArrayView<const int32> IndexRemap,FMemoryImageMaterialParameterInfo & OutResult) const
```

Возвращает результат RemapParameterLayerIndex с аргументами IndexRemap, *this, OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5964–5967

```
5966 Возвращает RemapParameterLayerIndex(IndexRemap, *this, OutResult)
```

<a id="sym-1338258"></a>

## FMaterialShaderParametersBase::FMaterialShaderParametersBase

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 5971 · function

```
FMaterialShaderParametersBase::FMaterialShaderParametersBase(const FMaterial * InMaterial)
```

AST · строки 5971–6070

```
5975 Вызывает FMemory::Memzero(*this)
5976 Если (!InMaterial)
5978   Завершает вызов без значения
5981 Записывает в MaterialDomain значение InMaterial->GetMaterialDomain()
5982 Записывает в ShadingModels значение InMaterial->GetShadingModels()
5983 Записывает в BlendMode значение InMaterial->GetBlendMode()
5984 Записывает в FeatureLevel значение InMaterial->GetFeatureLevel()
5985 Записывает в QualityLevel значение InMaterial->GetQualityLevel()
5986 Записывает в PreshaderGap значение InMaterial->GetPreshaderGap()
5987 Записывает в BlendableLocation значение InMaterial->GetBlendableLocation()
5988 Записывает в NumCustomizedUVs значение InMaterial->GetNumCustomizedUVs()
5989 Записывает в NumMaterialCacheTags значение InMaterial->GetNumMaterialCacheTags()
5990 Записывает в StencilCompare значение InMaterial->GetStencilCompare()
5991 Записывает в bIsDefaultMaterial значение InMaterial->IsDefaultMaterial()
5992 Записывает в bIsSpecialEngineMaterial значение InMaterial->IsSpecialEngineMaterial()
5993 Записывает в bIsMasked значение InMaterial->IsMasked()
5994 Записывает в bIsDitherMasked значение InMaterial->IsDitherMasked()
5995 Записывает в bIsTwoSided значение InMaterial->IsTwoSided()
5996 Записывает в bIsThinSurface значение InMaterial->IsThinSurface()
5997 Записывает в bIsDistorted значение InMaterial->IsDistorted()
5998 Записывает в bShouldCastDynamicShadows значение InMaterial->ShouldCastDynamicShadows()
6000 Если (Substrate::IsSubstrateEnabled())
6002   Записывает в bIsSubstrateMaterial значение InMaterial->IsSubstrateMaterial()
6003   Записывает в bHasDiffuseAlbedoConnected значение InMaterial->HasMaterialPropertyConnected(MP_DiffuseColor)
6004   Записывает в bHasF0Connected значение InMaterial->HasMaterialPropertyConnected(MP_SpecularColor)
6005   Записывает в bHasBaseColorConnected значение InMaterial->HasMaterialPropertyConnected(MP_BaseColor)
6006   Записывает в bHasNormalConnected значение InMaterial->HasMaterialPropertyConnected(MP_Normal)
6007   Записывает в bHasRoughnessConnected значение InMaterial->HasMaterialPropertyConnected(MP_Roughness)
6008   Записывает в bHasSpecularConnected значение InMaterial->HasMaterialPropertyConnected(MP_Specular)
6009   Записывает в bHasMetallicConnected значение InMaterial->HasMaterialPropertyConnected(MP_Metallic)
6010   Записывает в bHasEmissiveColorConnected значение InMaterial->HasMaterialPropertyConnected(MP_EmissiveColor)
6011   Записывает в bHasAmbientOcclusionConnected значение InMaterial->HasMaterialPropertyConnected(MP_AmbientOcclusion)
6013 Иначе
6015   Записывает в bHasBaseColorConnected значение InMaterial->HasBaseColorConnected()
6016   Записывает в bHasNormalConnected значение InMaterial->HasNormalConnected()
6017   Записывает в bHasRoughnessConnected значение InMaterial->HasRoughnessConnected()
6018   Записывает в bHasSpecularConnected значение InMaterial->HasSpecularConnected()
6019   Записывает в bHasMetallicConnected значение InMaterial->HasMetallicConnected()
6020   Записывает в bHasEmissiveColorConnected значение InMaterial->HasEmissiveColorConnected()
6021   Записывает в bHasAmbientOcclusionConnected значение InMaterial->HasAmbientOcclusionConnected()
6024 Записывает в bIsTessellationEnabled значение InMaterial->IsTessellationEnabled()
6025 Записывает в bIsUsedWithStaticLighting значение InMaterial->IsUsedWithStaticLighting()
6026 Записывает в bIsUsedWithParticleSprites значение InMaterial->IsUsedWithParticleSprites()
6027 Записывает в bIsUsedWithMeshParticles значение InMaterial->IsUsedWithMeshParticles()
6028 Записывает в bIsUsedWithNiagaraSprites значение InMaterial->IsUsedWithNiagaraSprites()
6029 Записывает в bIsUsedWithNiagaraMeshParticles значение InMaterial->IsUsedWithNiagaraMeshParticles()
6030 Записывает в bIsUsedWithNiagaraRibbons значение InMaterial->IsUsedWithNiagaraRibbons()
6031 Записывает в bIsUsedWithLandscape значение InMaterial->IsUsedWithLandscape()
6032 Записывает в bIsUsedWithBeamTrails значение InMaterial->IsUsedWithBeamTrails()
6033 Записывает в bIsUsedWithSplineMeshes значение InMaterial->IsUsedWithSplineMeshes()
6034 Записывает в bIsUsedWithSkeletalMesh значение InMaterial->IsUsedWithSkeletalMesh()
6035 Записывает в bIsUsedWithMorphTargets значение InMaterial->IsUsedWithMorphTargets()
6036 Записывает в bIsUsedWithAPEXCloth значение InMaterial->IsUsedWithAPEXCloth()
6037 Записывает в bIsUsedWithGeometryCache значение InMaterial->IsUsedWithGeometryCache()
6038 Записывает в bIsUsedWithGeometryCollections значение InMaterial->IsUsedWithGeometryCollections()
6039 Записывает в bIsUsedWithHairStrands значение InMaterial->IsUsedWithHairStrands()
6040 Записывает в bIsUsedWithWater значение InMaterial->IsUsedWithWater()
6041 Записывает в bIsTranslucencyWritingVelocity значение InMaterial->IsTranslucencyWritingVelocity()
6042 Записывает в bIsTranslucencyWritingCustomDepth значение InMaterial->IsTranslucencyWritingCustomDepth()
6043 Записывает в bIsDitheredLODTransition значение InMaterial->IsDitheredLODTransition()
6044 Записывает в bIsUsedWithInstancedStaticMeshes значение InMaterial->IsUsedWithInstancedStaticMeshes()
6045 Записывает в bHasPerInstanceRandom значение InMaterial->HasPerInstanceRandom()
6046 Записывает в bHasRuntimeVirtualTextureOutput значение InMaterial->HasRuntimeVirtualTextureOutput()
6047 Записывает в bIsUsedWithLidarPointCloud значение InMaterial->IsUsedWithLidarPointCloud()
6048 Записывает в bIsUsedWithVirtualHeightfieldMesh значение InMaterial->IsUsedWithVirtualHeightfieldMesh()
6049 Записывает в bIsUsedWithNeuralNetworks значение InMaterial->IsUsedWithNeuralNetworks()
6050 Записывает в bIsUsedWithNanite значение InMaterial->IsUsedWithNanite()
6051 Записывает в bIsUsedWithVoxels значение InMaterial->IsUsedWithVoxels()
6052 Записывает в bIsUsedWithCurves значение InMaterial->IsUsedWithCurves()
6053 Записывает в bIsStencilTestEnabled значение InMaterial->IsStencilTestEnabled()
6054 Записывает в bIsTranslucencySurface значение InMaterial->GetTranslucencyLightingMode() == ETranslucencyLightingMode::TLM_Surface || InMaterial->GetTranslucencyLightingMode() == ETranslucencyLightingMode::TLM_SurfacePerPixelLighting
6055 Записывает в bShouldDisableDepthTest значение InMaterial->ShouldDisableDepthTest()
6056 Записывает в bHasRenderTracePhysicalMaterialOutput значение InMaterial->HasRenderTracePhysicalMaterialOutputs()
6057 Записывает в bIsUsedWithVolumetricCloud значение InMaterial->IsUsedWithVolumetricCloud()
6058 Записывает в bIsUsedWithHeterogeneousVolumes значение InMaterial->IsUsedWithHeterogeneousVolumes()
6059 Записывает в bIsMobileSeparateTranslucencyEnabled значение InMaterial->IsMobileSeparateTranslucencyEnabled()
6060 Записывает в bAlwaysEvaluateWorldPositionOffset значение InMaterial->ShouldAlwaysEvaluateWorldPositionOffset()
6061 Записывает в bDisablePreExposureScale значение InMaterial->GetDisablePreExposureScale()
6062 Записывает в bAllowVariableRateShading значение InMaterial->IsVariableRateShadingAllowed()
6063 Записывает в bIsUsedWithStaticMesh значение InMaterial->IsUsedWithStaticMesh()
6064 Записывает в bIsTranslucentSurfaceLighting значение InMaterial->GetTranslucencyLightingMode() == ETranslucencyLightingMode::TLM_SurfacePerPixelLighting
6065 Записывает в bHasFirstPersonInterpolation значение InMaterial->HasFirstPersonOutput()
6066 Записывает в bSamplesMaterialCache значение InMaterial->SamplesMaterialCache()
6067 Записывает в bHasMaterialCacheOutput значение InMaterial->HasMaterialCacheOutput()
6068 Записывает в bIsUsedWithMeshDeformer значение InMaterial->IsUsedWithMeshDeformer()
6069 Записывает в bIsUsedWithInstancedSkinnedMesh значение InMaterial->IsUsedWithInstancedSkinnedMesh()
```

<a id="sym-1338259"></a>

## FMaterialShaderParameters::FMaterialShaderParameters

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6072 · function

```
FMaterialShaderParameters::FMaterialShaderParameters(const FMaterial * InMaterial)
```

AST · строки 6072–6082

```
6073 Инициализирует — : FMaterialShaderParametersBase(InMaterial)
6075 Ветка препроцессора — #if WITH_EDITOR
6076   Если (InMaterial)
6078     Вызывает InMaterial->GetShaderTags(MaterialShaderTags)
```

<a id="sym-1338260"></a>

## FMaterialShaderParameters::InitializeShaderLayoutParamsFromMaterial

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6084 · function

```
void FMaterialShaderParameters::InitializeShaderLayoutParamsFromMaterial(const FMaterial * InMaterial)
```

AST · строки 6084–6105

```
6086 Если (Substrate::IsSubstrateEnabled())
6088   Записывает в bHasAnisotropyConnected значение InMaterial->HasMaterialPropertyConnected(MP_Anisotropy)
6090 Иначе
6092   Записывает в bHasAnisotropyConnected значение InMaterial->HasAnisotropyConnected()
6095 Записывает в bHasVertexPositionOffsetConnected значение InMaterial->HasVertexPositionOffsetConnected()
6096 Записывает в bHasPixelDepthOffsetConnected значение InMaterial->HasPixelDepthOffsetConnected()
6097 Записывает в bHasDisplacementConnected значение InMaterial->HasDisplacementConnected()
6098 Записывает в bMaterialMayModifyMeshPosition значение InMaterial->MaterialMayModifyMeshPosition()
6099 Записывает в bHasPerInstanceCustomData значение InMaterial->HasPerInstanceCustomData()
6100 Записывает в bHasVertexInterpolator значение InMaterial->HasVertexInterpolator()
6101 Записывает в bUsesTemporalResponsiveness значение InMaterial->UsesTemporalResponsiveness()
6102 Записывает в bUsesMotionVectorWorldOffset значение InMaterial->UsesMotionVectorWorldOffset()
6103 Записывает в bWritesEveryPixel значение InMaterial->WritesEveryPixel(/*bShadowPass*/false)
6104 Записывает в bWritesEveryPixelShadowPass значение InMaterial->WritesEveryPixel(/*bShadowPass*/true)
```

<a id="sym-1338261"></a>

## FMaterialShaderParameters::InitializeShaderLayoutParamsFromCompOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6107 · function

```
void FMaterialShaderParameters::InitializeShaderLayoutParamsFromCompOutput(const FMaterial * InMaterial,const FMaterialCompilationOutput & InCompilationOutput)
```

AST · строки 6107–6125

```
6109 Записывает в bHasAnisotropyConnected значение InCompilationOutput.bUsesAnisotropy
6110 Записывает в bHasVertexPositionOffsetConnected значение InCompilationOutput.bUsesWorldPositionOffset
6111 Записывает в bHasPixelDepthOffsetConnected значение InCompilationOutput.bUsesPixelDepthOffset
6112 Записывает в bHasDisplacementConnected значение InCompilationOutput.bUsesDisplacement
6113 Записывает в bMaterialMayModifyMeshPosition значение InCompilationOutput.bModifiesMeshPosition
6114 Записывает в bHasPerInstanceCustomData значение InCompilationOutput.bUsesPerInstanceCustomData
6115 Записывает в bHasVertexInterpolator значение InCompilationOutput.bUsesVertexInterpolator
6116 Записывает в bUsesTemporalResponsiveness значение InCompilationOutput.bUsesTemporalResponsiveness
6117 Записывает в bUsesMotionVectorWorldOffset значение InCompilationOutput.bUsesMotionVectorWorldOffset
6121 Объявляет — const bool bVFTypeSupportsNullPixelShader = !InMaterial->IsUsedWithInstancedStaticMeshes();
6122 Объявляет — const bool bUsesOpacityMaskOrDiscard = InCompilationOutput.bUsesOpacityMask || InCompilationOutput.bUsesCustomHLSLPixelDiscard || (bShouldCastDynamicShadows && InCompilationOutput.bUsesOpacity);
6123 Записывает в bWritesEveryPixel значение InMaterial->WritesEveryPixel(/*bShadowPass*/false, bVFTypeSupportsNullPixelShader, !bUsesOpacityMaskOrDiscard)
6124 Записывает в bWritesEveryPixelShadowPass значение InMaterial->WritesEveryPixel(/*bShadowPass*/true, bVFTypeSupportsNullPixelShader, !bUsesOpacityMaskOrDiscard)
```

<a id="sym-1338262"></a>

## FCompilationShaderParameters::FCompilationShaderParameters

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6127 · function

```
FCompilationShaderParameters::FCompilationShaderParameters(const FMaterial * InMaterial,const FMaterialCompilationOutput & InCompilationOutput)
```

AST · строки 6127–6141

```
6129 Инициализирует — : FMaterialShaderParameters(InMaterial)
6132 Объявляет — static const int32 bUseShaderCompilationParameters = CVarMaterialUseShaderCompilationParameters.GetValueOnAnyThread();
6133 Если (bUseShaderCompilationParameters)
6135   Вызывает InitializeShaderLayoutParamsFromCompOutput(InMaterial, InCompilationOutput)
6137 Иначе
6139   Вызывает InitializeShaderLayoutParamsFromMaterial(InMaterial)
```

<a id="sym-1338263"></a>

## FConservativeShaderParameters::FConservativeShaderParameters

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6143 · function

```
FConservativeShaderParameters::FConservativeShaderParameters()
```

Границы Ctags · строки 6143–6145

```
6145 Пустое тело функции.
```

<a id="sym-1338264"></a>

## FConservativeShaderParameters::FConservativeShaderParameters

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6148 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FConservativeShaderParameters::FConservativeShaderParameters(const FMaterial * InMaterial)
```

AST · строки 6148–6154

```
6150 Инициализирует — : FMaterialShaderParameters(InMaterial)
6153 Вызывает InitializeShaderLayoutParamsFromMaterial(InMaterial)
```

<a id="sym-1338265"></a>

## FMaterialShaderParametersBase::Save

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6158 · function

```
void FMaterialShaderParametersBase::Save(FCbWriter & Writer) const
```

AST · строки 6158–6161

```
6160 Вызывает Writer.AddBinary(FMemoryView(this, sizeof(*this)))
```

<a id="sym-1338266"></a>

## FMaterialShaderParametersBase::TryLoad

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6163 · function

```
bool FMaterialShaderParametersBase::TryLoad(FCbFieldView Field)
```

AST · строки 6163–6174

```
6165 Записывает в *this значение FMaterialShaderParametersBase()
6167 Объявляет — FMemoryView MemoryView = Field.AsBinaryView();
6168 Если (Field.HasError() || MemoryView.GetSize() != sizeof(*this))
6170   Возвращает false
6172 Вызывает FMemory::Memcpy(this, MemoryView.GetData(), sizeof(*this))
6173 Возвращает true
```

<a id="sym-1338267"></a>

## LoadFromCompactBinary

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6176 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FMaterialShaderParametersBase & OutValue)
```

Возвращает результат OutValue.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6176–6179

```
6178 Возвращает OutValue.TryLoad(Field)
```

<a id="sym-1338268"></a>

## FConservativeShaderParameters::Record

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6181 · function

```
void FConservativeShaderParameters::Record(FMaterialKeyGeneratorContext & Context)
```

AST · строки 6181–6185

```
6183 Вызывает Context.Record("MaterialShaderParametersBase", static_cast<FMaterialShaderParametersBase&>(*this))
6184 Вызывает Context.Record("MaterialShaderTags", MaterialShaderTags)
```

<a id="sym-1338269"></a>

## FMaterialCompilationOutput::FindOrAddUserSceneTexture

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6187 · function

```
int32 FMaterialCompilationOutput::FindOrAddUserSceneTexture(FName UserSceneTexture)
```

AST · строки 6187–6203

```
6189 Объявляет — FScriptName UserSceneTextureScript(UserSceneTexture);
6190 Объявляет — int32 FoundIndex = UserSceneTextureInputs.Find(UserSceneTextureScript);
6191 Если (FoundIndex != INDEX_NONE)
6193   Возвращает FoundIndex + PPI_UserSceneTexture0
6196 Если (UserSceneTextureInputs.Num() < kPostProcessMaterialInputCountMax)
6198   Записывает в FoundIndex значение UserSceneTextureInputs.Num()
6199   Вызывает UserSceneTextureInputs.Add(UserSceneTextureScript)
6200   Возвращает FoundIndex + PPI_UserSceneTexture0
6202 Возвращает INDEX_NONE
```

<a id="sym-1338270"></a>

## FMaterialCompilationOutput::FindUserSceneTexture

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6205 · function

```
int32 FMaterialCompilationOutput::FindUserSceneTexture(FName UserSceneTexture) const
```

AST · строки 6205–6214

```
6207 Объявляет — FScriptName UserSceneTextureScript(UserSceneTexture);
6208 Объявляет — int32 FoundIndex = UserSceneTextureInputs.Find(UserSceneTextureScript);
6209 Если (FoundIndex != INDEX_NONE)
6211   Возвращает FoundIndex + PPI_UserSceneTexture0
6213 Возвращает INDEX_NONE
```

<a id="sym-1338271"></a>

## FMaterialCompilationOutput::GetNumPostProcessInputsUsed

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6216 · function

```
int32 FMaterialCompilationOutput::GetNumPostProcessInputsUsed() const
```

AST · строки 6216–6230

```
6219 Объявляет — int32 NumPostProcessInputs = 0;
6220 Цикл — for (int32 InputIndex = 0; InputIndex < kPostProcessMaterialInputCountMax; InputIndex++)
6222   Если (IsSceneTextureUsed((ESceneTextureId)(PPI_PostProcessInput0 + InputIndex)))
6224     Операция — NumPostProcessInputs++
6229 Возвращает NumPostProcessInputs + UserSceneTextureInputs.Num()
```

<a id="sym-1338272"></a>

## UE::MaterialTranslatorUtils::GenerateUserSceneTextureRemapHLSLDefines

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6235 · function

```
FString UE::MaterialTranslatorUtils::GenerateUserSceneTextureRemapHLSLDefines(const FMaterialCompilationOutput & CompilationOutput)
```

AST · строки 6235–6279

```
6237 Если (CompilationOutput.UserSceneTextureInputs.IsEmpty())
6239   Возвращает TEXT("")
6242 Объявляет — FString UserSceneTextureEnumRemap;
6243 Объявляет — FString UserSceneTextureNameRemap;
6244 Объявляет — int32 PostProcessIndex = 0;
6245 Цикл — for (int32 UserIndex = 0; UserIndex < CompilationOutput.UserSceneTextureInputs.Num();)
6247   Если (PostProcessIndex >= kPostProcessMaterialInputCountMax)
6250     Вызывает UserSceneTextureEnumRemap.Appendf(TEXT("#define PPI_UserSceneTexture%d -1\n"), UserIndex)
6251     Операция — UserIndex++
6253   Иначе
6253     Если (CompilationOutput.IsSceneTextureUsed((ESceneTextureId)(PPI_PostProcessInput0 + PostProcessIndex)))
6256       Операция — PostProcessIndex++
6258     Иначе
6260       Вызывает UserSceneTextureEnumRemap.Appendf(TEXT("#define PPI_UserSceneTexture%d PPI_PostProcessInput%d\n"), UserIndex, PostProcessIndex)
6264       Объявляет — constexpr FAsciiSet TokenStartChars = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_";
6265       Объявляет — constexpr FAsciiSet TokenContinueChars = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_";
6267       Объявляет — FString UserInputName = CompilationOutput.UserSceneTextureInputs[UserIndex].ToString();
6268       Если (TokenStartChars.Test(UserInputName[0]) && FAsciiSet::HasOnly(UserInputName, TokenContinueChars))
6270         Вызывает UserSceneTextureNameRemap.Appendf(TEXT("#define PPIUser_%s PPI_PostProcessInput%d\n"), *UserInputName, PostProcessIndex)
6273       Операция — UserIndex++
6274       Операция — PostProcessIndex++
6278 Возвращает UserSceneTextureEnumRemap + TEXT("\n") + UserSceneTextureNameRemap
```

<a id="sym-1338273"></a>

## UE::MaterialTranslatorUtils::SceneTextureIdToHLSLString

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6281 · function

```
FString UE::MaterialTranslatorUtils::SceneTextureIdToHLSLString(ESceneTextureId TexId)
```

AST · строки 6281–6292

```
6284 Если (TexId >= PPI_UserSceneTexture0 && TexId <= PPI_UserSceneTexture6)
6286   Возвращает FString::Printf(TEXT("PPI_UserSceneTexture%d"), TexId - PPI_UserSceneTexture0)
6288 Иначе
6290   Возвращает FString::Printf(TEXT("%d"), TexId)
```

<a id="sym-1338274"></a>

## UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6294 · function

```
EWorldPositionIncludedOffsets UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(EPositionOrigin PositionOrigin,bool IncludeOffsets)
```

AST · строки 6294–6303

```
6296 Выбор ветви — switch (PositionOrigin)
6298   Ветка EPositionOrigin::Absolute
6298     Возвращает IncludeOffsets ? WPT_Default : WPT_ExcludeAllShaderOffsets
6299   Ветка EPositionOrigin::CameraRelative
6299     Возвращает IncludeOffsets ? WPT_CameraRelative : WPT_CameraRelativeNoOffsets
6300   Ветка default
6300     Вызывает checkNoEntry()
6302 Возвращает WPT_Default
```

<a id="sym-1338275"></a>

## UE::MaterialTranslatorUtils::GetWorldPositionInputName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6305 · function

```
FName UE::MaterialTranslatorUtils::GetWorldPositionInputName(EPositionOrigin PositionOrigin)
```

AST · строки 6305–6314

```
6307 Выбор ветви — switch (PositionOrigin)
6309   Ветка EPositionOrigin::CameraRelative
6309     Возвращает TEXT("Translated World Position")
6310   Ветка EPositionOrigin::Absolute
6310     Возвращает TEXT("World Position")
6311   Ветка default
6311     Вызывает checkNoEntry()
6313 Возвращает FName()
```

<a id="sym-1338276"></a>

## UE::MaterialTranslatorUtils::IsTranslucencyAfterDOFEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6317 · function

```
bool UE::MaterialTranslatorUtils::IsTranslucencyAfterDOFEnabled(UMaterial * Material)
```

AST · строки 6317–6322

```
6319 Возвращает Material->TranslucencyPass == MTP_AfterDOF && !Material->IsUIMaterial() && !Material->IsDeferredDecal()
```

<a id="sym-1338277"></a>

## UE::MaterialTranslatorUtils::IsTranslucencyAfterMotionBlurEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6325 · function

```
bool UE::MaterialTranslatorUtils::IsTranslucencyAfterMotionBlurEnabled(UMaterial * Material)
```

AST · строки 6325–6330

```
6327 Возвращает Material->TranslucencyPass == MTP_AfterMotionBlur && !Material->IsUIMaterial() && !Material->IsDeferredDecal()
```

<a id="sym-1338278"></a>

## UE::MaterialTranslatorUtils::GetTexturePropertyValueType

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6332 · function

```
EMaterialValueType UE::MaterialTranslatorUtils::GetTexturePropertyValueType(EMaterialValueType TextureType)
```

AST · строки 6332–6335

```
6334 Возвращает (TextureType == MCT_VolumeTexture || TextureType == MCT_Texture2DArray || TextureType == MCT_SparseVolumeTexture) ? MCT_Float3 : MCT_Float2
```

<a id="sym-1338279"></a>

## UE::MaterialTranslatorUtils::FinalCompileValidation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6337 · function

```
void UE::MaterialTranslatorUtils::FinalCompileValidation(UMaterial * Material,const FMaterialCompilationOutput & MaterialCompilationOutput,FMaterialShadingModelField MaterialShadingModels,EBlendMode BlendMode,bool bHasFrontMaterialExpr,EShaderPlatform Platform,TArray<FString> & OutErrors)
```

AST · строки 6337–6515

```
6346 Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
6347 Объявляет — const bool bSubstrateHiddenConversionEnabled = Substrate::IsHiddenMaterialAssetConversionEnabled();
6348 Объявляет — const bool bSubstrateFrontMaterialPluggedIn = bHasFrontMaterialExpr;
6349 Объявляет — const EMaterialDomain Domain = Material->MaterialDomain;
6353 Если (!bSubstrateEnabled && !bHasFrontMaterialExpr && IsModulateBlendMode(BlendMode) && MaterialShadingModels.IsLit() && !Material->IsDeferredDecal())
6355   Вызывает OutErrors.Add(TEXT("Dynamically lit translucency is not supported for BLEND_Modulate materials."))
6358 Если (Domain == MD_Surface)
6360   Если (IsModulateBlendMode(BlendMode) && IsTranslucencyAfterDOFEnabled(Material) && !(RHISupportsDualSourceBlending(Platform) || IsMobilePlatform(Platform)))
6362     Вызывает OutErrors.Add(TEXT("Translucency after DOF with BLEND_Modulate is only allowed on mobile platforms or desktop platforms that support dual-blending. Consider using BLEND_Translucent with black emissive"))
6366 Если (MaterialCompilationOutput.RequiresSceneColorCopy())
6368   Если (Domain != MD_Surface)
6370     Вызывает OutErrors.Add(TEXT("Only 'surface' material domain can use the scene color node."))
6372   Иначе
6372     Если (!IsTranslucentBlendMode(BlendMode))
6374       Вызывает OutErrors.Add(TEXT("Only translucent materials can use the scene color node."))
6378 Если (IsAlphaHoldoutBlendMode(BlendMode) && !Material->IsPostProcessMaterial())
6380   Если (!MaterialShadingModels.IsUnlit())
6382     Вызывает OutErrors.Add(TEXT("Alpha Holdout blend mode must use unlit shading model."))
6385   Объявляет — const int32 FnMainVersion = Material->GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
6388   Если (FnMainVersion > FFortniteMainBranchObjectVersion::LandscapeTargetLayersInLandscapeActor)
6390     Если (IsTranslucencyAfterDOFEnabled(Material) || IsTranslucencyAfterMotionBlurEnabled(Material))
6393       Вызывает OutErrors.Add(TEXT("Alpha Holdout blend mode must use BeforeDOF under Translucency / Advanced / Translucency Pass."))
6398 Если (Domain == MD_Volume && BlendMode != BLEND_Additive)
6400   Вызывает OutErrors.Add(TEXT("Volume materials must use an Additive blend mode."))
6402 Если (Domain == MD_Volume && Material->GetUsageByFlag(MATUSAGE_SkeletalMesh))
6404   Вызывает OutErrors.Add(TEXT("Volume materials are not compatible with skinned meshes: they are voxelised as boxes anyway. Please disable UsedWithSkeletalMesh on the material."))
6407 Если (Domain == MD_LightFunction && !IsOpaqueBlendMode(BlendMode))
6409   Вызывает OutErrors.Add(TEXT("Light function materials must be opaque."))
6412 Если (Domain == MD_LightFunction && MaterialShadingModels.IsLit())
6414   Вызывает OutErrors.Add(TEXT("Light function materials must use unlit."))
6417 Если (Domain == MD_PostProcess && MaterialShadingModels.IsLit())
6419   Вызывает OutErrors.Add(TEXT("Post process materials must use unlit."))
6422 Если (Material->bAllowNegativeEmissiveColor && MaterialShadingModels.IsLit())
6424   Вызывает OutErrors.Add(TEXT("Only unlit materials can output negative emissive color."))
6427 Если (Material->bIsSky && (!MaterialShadingModels.IsUnlit() || !(IsOpaqueOrMaskedBlendMode(BlendMode))))
6429   Вызывает OutErrors.Add(TEXT("Sky materials must be opaque or masked, and unlit. They are expected to completely replace the background."))
6432 Если (MaterialShadingModels.HasShadingModel(MSM_SingleLayerWater))
6434   Если (!IsOpaqueOrMaskedBlendMode(BlendMode))
6436     Вызывает OutErrors.Add(TEXT("SingleLayerWater materials must be opaque or masked."))
6438   Если (!MaterialShadingModels.HasOnlyShadingModel(MSM_SingleLayerWater))
6440     Вызывает OutErrors.Add(TEXT("SingleLayerWater materials cannot be combined with other shading models."))
6443   Если (!Material->HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionSingleLayerWaterMaterialOutput>() && (!bSubstrateEnabled || (bSubstrateHiddenConversionEnabled && !bSubstrateFrontMaterialPluggedIn)) )
6447     Вызывает OutErrors.Add(TEXT("SingleLayerWater materials requires the use of SingleLayerWaterMaterial output node."))
6451 Если (MaterialShadingModels.HasShadingModel(MSM_ThinTranslucent))
6453   Если (!IsTranslucentOnlyBlendMode(BlendMode))
6455     Вызывает OutErrors.Add(TEXT("ThinTranslucent materials must be translucent."))
6458   Объявляет — const ETranslucencyLightingMode TranslucencyLightingMode = Material->TranslucencyLightingMode;
6460   Если (TranslucencyLightingMode != ETranslucencyLightingMode::TLM_SurfacePerPixelLighting)
6462     Вызывает OutErrors.Add(TEXT("ThinTranslucent materials must use Surface Per Pixel Lighting (Translucency->LightingMode=Surface ForwardShading).\n"))
6464   Если (!MaterialShadingModels.HasOnlyShadingModel(MSM_ThinTranslucent))
6466     Вызывает OutErrors.Add(TEXT("ThinTranslucent materials cannot be combined with other shading models."))
6468   Если (!Material->HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionThinTranslucentMaterialOutput>())
6470     Вызывает OutErrors.Add(TEXT("ThinTranslucent materials requires the use of ThinTranslucentMaterial output node."))
6472   Если (IsTranslucencyAfterMotionBlurEnabled(Material))
6475     Вызывает OutErrors.Add(TEXT("ThinTranslucent materials are not currently supported in the \"After Motion Blur\" translucency pass."))
6479 Если (Material->HasAnyExpressionsInMaterialAndFunctionsOfType<UMaterialExpressionAbsorptionMediumMaterialOutput>())
6482   Если (!MaterialShadingModels.HasShadingModel(MSM_DefaultLit))
6484     Вызывает OutErrors.Add(TEXT("AbsorptionMedium custom output requires Default Lit shading model."))
6486   Если (Material->RefractionMethod != RM_IndexOfRefraction && Material->RefractionMethod != RM_IndexOfRefractionFromF0)
6488     Вызывает OutErrors.Add(TEXT("AbsorptionMedium custom output requires \"Index of Refraction\" as the \"Refraction Mode\"."))
6492 Если (Domain == MD_DeferredDecal && !(IsTranslucentOnlyBlendMode(BlendMode) || BlendMode == BLEND_AlphaComposite || IsModulateBlendMode(BlendMode)))
6497   Объявляет — const TCHAR* AllowedBlendModes = bSubstrateEnabled ? TEXT("TranslucentGreyTransmittance, TranslucentColorTransmittance, AlphaComposite (Premultiplied Alpha), or ColoredTransmittanceOnly.") : TEXT("Translucent, AlphaComposite(Premultiplied Alpha), or Modulate.");
6501   Вызывает OutErrors.Add(FString::Printf(TEXT("Material using the DeferredDecal domain can only use the Blend Modes %s"), AllowedBlendModes))
6504 Объявляет — int32 NumPostProcessInputs = MaterialCompilationOutput.GetNumPostProcessInputsUsed();
6505 Если (NumPostProcessInputs > kPostProcessMaterialInputCountMax)
6507   Вызывает OutErrors.Add(FString::Printf(TEXT("Maximum Scene Texture post process inputs exceeded (%d > %d), between SceneTexture nodes with PostProcessInputs or UserSceneTexture nodes."), NumPostProcessInputs, kPostProcessMaterialInputCountMax))
6510 Если (IsModulateBlendMode(BlendMode) && IsTranslucencyAfterMotionBlurEnabled(Material))
6513   Вызывает OutErrors.Add(TEXT("Blend Mode \"Modulate\" materials are not currently supported in the \"After Motion Blur\" translucency pass."))
```

<a id="sym-1338280"></a>

## UE::MaterialTranslatorUtils::FindHlslIdentifierInCode

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6547 · function

```
const TCHAR * UE::MaterialTranslatorUtils::FindHlslIdentifierInCode(const TCHAR * & Code,const TCHAR * Identifier,TArray<FStringView> & OutCompoundTokens)
```

AST · строки 6547–6703

```
6549 Объявляет — FStringView RootIdentifier;
6550 Вызывает OutCompoundTokens.Empty()
6552 Операция — #define FETCH_ASCII_FLAG_TABLE(CHARACTER) AsciiFlagTable[(uint8)FMath::Min(CHARACTER, (TCHAR)UINT8_MAX)]
6554 Объявляет — const TCHAR* SearchChar = Code;
6555 Объявляет — uint8 SearchCharFlag = FETCH_ASCII_FLAG_TABLE(*SearchChar);
6556 Объявляет — bool bInCompoundIdentifier = false;
6559 Цикл с условием — while (1)
6561   Объявляет — static constexpr uint8 AsciiFlagsSymbol = (uint8)AsciiFlags::SymbolStart | (uint8)AsciiFlags::Digit;
6562   Объявляет — static constexpr uint8 AsciiFlagsStartNumberOrDirective = (uint8)AsciiFlags::Digit | (uint8)AsciiFlags::Dot | (uint8)AsciiFlags::Hash;
6563   Объявляет — static constexpr uint8 AsciiFlagsEndNumberOrDirective = (uint8)AsciiFlags::Whitespace | (uint8)AsciiFlags::Other | (uint8)AsciiFlags::Quote | (uint8)AsciiFlags::TerminatorOrSlash;
6565   Если (SearchCharFlag & (uint8)AsciiFlags::Whitespace)
6568     Операция — SearchChar++
6569     Записывает в SearchCharFlag значение FETCH_ASCII_FLAG_TABLE(*SearchChar)
6571   Иначе
6571     Если (SearchChar[0] == '/' && (SearchChar[1] == '/' || SearchChar[1] == '*'))
6574       Если (SearchChar[1] == '/')
6576         Обновляет SearchChar операцией += с 2
6577         Цикл с условием — while (*SearchChar && *SearchChar != '\r' && *SearchChar != '\n')
6579           Операция — SearchChar++
6583         Если (*SearchChar)
6585           Операция — SearchChar++
6588       Иначе
6590         Обновляет SearchChar операцией += с 2
6591         Цикл с условием — while (*SearchChar && (SearchChar[0] != '*' || SearchChar[1] != '/'))
6593           Операция — SearchChar++
6597         Если (*SearchChar)
6599           Обновляет SearchChar операцией += с 2
6602       Записывает в SearchCharFlag значение FETCH_ASCII_FLAG_TABLE(*SearchChar)
6604     Иначе
6604       Если (!RootIdentifier.IsEmpty() && (SearchCharFlag & ((uint8)AsciiFlags::Dot)))
6607         Записывает в bInCompoundIdentifier значение true
6608         Операция — SearchChar++
6609         Записывает в SearchCharFlag значение FETCH_ASCII_FLAG_TABLE(*SearchChar)
6611       Иначе
6611         Если (!RootIdentifier.IsEmpty() && !bInCompoundIdentifier)
6614           Если (RootIdentifier == Identifier)
6616             Записывает в Code значение SearchChar
6617             Возвращает RootIdentifier.GetData()
6621           Записывает в RootIdentifier значение FStringView()
6622           Вызывает OutCompoundTokens.Empty()
6626         Иначе
6626           Если (SearchCharFlag & (uint8)AsciiFlags::SymbolStart)
6629             Объявляет — const TCHAR* IdentifierStart = SearchChar;
6631             Операция — SearchChar++
6632             Цикл с условием — while ((SearchCharFlag = FETCH_ASCII_FLAG_TABLE(*SearchChar)) & AsciiFlagsSymbol)
6634               Операция — SearchChar++
6637             Объявляет — FStringView IdentifierView(IdentifierStart, SearchChar - IdentifierStart);
6640             Если (bInCompoundIdentifier)
6642               Вызывает OutCompoundTokens.Add(IdentifierView)
6643               Записывает в bInCompoundIdentifier значение false
6645             Иначе
6647               Вызывает check(RootIdentifier.IsEmpty())
6648               Записывает в RootIdentifier значение IdentifierView
6651           Иначе
6651             Если (!RootIdentifier.IsEmpty())
6655               Записывает в bInCompoundIdentifier значение false
6656               Записывает в RootIdentifier значение FStringView()
6657               Вызывает OutCompoundTokens.Empty()
6661             Иначе
6661               Если ((SearchCharFlag & (uint8)AsciiFlags::Other) || (*SearchChar == '/'))
6664                 Операция — SearchChar++
6665                 Записывает в SearchCharFlag значение FETCH_ASCII_FLAG_TABLE(*SearchChar)
6667               Иначе
6667                 Если (SearchCharFlag & AsciiFlagsStartNumberOrDirective)
6670                   Операция — SearchChar++
6671                   Цикл с условием — while (!((SearchCharFlag = FETCH_ASCII_FLAG_TABLE(*SearchChar)) & AsciiFlagsEndNumberOrDirective))
6673                     Операция — SearchChar++
6676                 Иначе
6676                   Если (SearchCharFlag & (uint8)AsciiFlags::Quote)
6679                     Операция — SearchChar++
6680                     Цикл с условием — while (*SearchChar && (*SearchChar != '\"' || *(SearchChar - 1) == '\\'))
6682                       Операция — SearchChar++
6686                     Если (*SearchChar)
6688                       Операция — SearchChar++
6690                     Записывает в SearchCharFlag значение FETCH_ASCII_FLAG_TABLE(*SearchChar)
6693                   Иначе
6696                     Записывает в Code значение SearchChar
6697                     Вызывает OutCompoundTokens.Empty()
6698                     Возвращает nullptr
6702 Операция — #undef FETCH_ASCII_FLAG_TABLE
```

<a id="sym-1338281"></a>

## UE::MaterialTranslatorUtils::CustomExpressionSceneTextureInputFixup

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6747 · function

```
FString UE::MaterialTranslatorUtils::CustomExpressionSceneTextureInputFixup(const UMaterialExpressionCustom * Custom,const TCHAR * Code,TArray<int8> & OutSceneTextureInfo)
```

AST · строки 6747–6856

```
6750 Объявляет — FString ModifiedCode;
6752 Цикл — for (int32 InputIndex = 0; InputIndex < Custom->Inputs.Num(); InputIndex++)
6754   Объявляет — const FCustomInput& Input = Custom->Inputs[InputIndex];
6756   Если (Input.InputName.IsNone())
6758     Переходит к следующей итерации — continue;
6761   Объявляет — FExpressionInput ExpressionInput = Input.Input.GetTracedInput();
6762   Объявляет — const UMaterialExpression* Expression = ExpressionInput.Expression;
6763   Если (!Expression || ExpressionInput.OutputIndex != 0 || !(Expression->IsA<UMaterialExpressionSceneTexture>() || Expression->IsA<UMaterialExpressionUserSceneTexture>()))
6765     Переходит к следующей итерации — continue;
6768   Объявляет — FString InputNameString = Input.InputName.ToString();
6769   Объявляет — FString InputIDString;
6771   Если (const UMaterialExpressionSceneTexture* SceneTextureExpression = Cast<UMaterialExpressionSceneTexture>(Expression))
6773     Записывает в InputIDString значение StaticEnum<ESceneTextureId>()->GetNameStringByValue(static_cast<int>(SceneTextureExpression->SceneTextureId))
6775   Иначе
6777     Объявляет — const UMaterialExpressionUserSceneTexture* UserSceneTextureExpression = Cast<UMaterialExpressionUserSceneTexture>(Expression);
6778     Записывает в InputIDString значение TEXT("PPIUser_") + UserSceneTextureExpression->UserSceneTexture.ToString()
6782   Если (!OutSceneTextureInfo.Num())
6784     Вызывает OutSceneTextureInfo.SetNumZeroed(Custom->Inputs.Num())
6788   Записывает в OutSceneTextureInfo[InputIndex] значение -1
6790   Объявляет — int32 CodeOffset = 0;
6791   Цикл с условием — while (1)
6793     Объявляет — TArray<FStringView> CompoundTokens;
6794     Объявляет — const TCHAR* CodeStart = ModifiedCode.IsEmpty() ? Code : *ModifiedCode;
6795     Объявляет — const TCHAR* CodeString = &CodeStart[CodeOffset];
6796     Объявляет — const TCHAR* FoundInputName = FindHlslIdentifierInCode(CodeString, *InputNameString, CompoundTokens);
6798     Если (!FoundInputName)
6800       Выходит из ближайшего цикла или switch — break;
6803     Записывает в CodeOffset значение FoundInputName - CodeStart
6805     Объявляет — int32 OriginalCodeOffset = CodeOffset;
6806     Если (CompoundTokens.Num() == 1)
6809       Если (CompoundTokens[0] == TEXT("Fetch") && *CodeString == '(')
6811         Объявляет — FString ReplacementText = FString::Printf(TEXT("SceneTextureFetchFunc(Parameters, /*%s=*/ %s, "), *InputNameString, *InputIDString);
6813         Если (ModifiedCode.IsEmpty())
6815           Вызывает ModifiedCode.Reserve(FCString::Strlen(Code) + ReplacementText.Len())
6816           Записывает в ModifiedCode значение Code
6820         Вызывает ModifiedCode.RemoveAt(CodeOffset, CodeString - FoundInputName + 1, EAllowShrinking::No)
6821         Вызывает ModifiedCode.InsertAt(CodeOffset, ReplacementText)
6823         Обновляет CodeOffset операцией += с ReplacementText.Len()
6825       Иначе
6825         Если (CompoundTokens[0] == TEXT("ID"))
6828           Объявляет — FString ReplacementText = FString::Printf(TEXT("/*%s.ID=*/ %s"), *InputNameString, *InputIDString);
6830           Если (ModifiedCode.IsEmpty())
6832             Вызывает ModifiedCode.Reserve(FCString::Strlen(Code) + ReplacementText.Len())
6833             Записывает в ModifiedCode значение Code
6836           Вызывает ModifiedCode.RemoveAt(CodeOffset, CompoundTokens[0].GetData() + CompoundTokens[0].Len() - FoundInputName, EAllowShrinking::No)
6837           Вызывает ModifiedCode.InsertAt(CodeOffset, ReplacementText)
6839           Обновляет CodeOffset операцией += с ReplacementText.Len()
6845     Если (CodeOffset == OriginalCodeOffset)
6847       Записывает в CodeOffset значение CodeString - CodeStart
6850       Записывает в OutSceneTextureInfo[InputIndex] значение 1
6855 Возвращает ModifiedCode
```

<a id="sym-1338282"></a>

## UE::MaterialTranslatorUtils::IsDevelopmentFeatureEnabled

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6858 · function

```
bool UE::MaterialTranslatorUtils::IsDevelopmentFeatureEnabled(const FName & FeatureName,EShaderPlatform Platform,UMaterial * Material)
```

AST · строки 6858–6880

```
6860 Если (FeatureName == NAME_SelectionColor)
6866   Объявляет — const bool bEditorMayUseTargetShaderPlatform = IsPCPlatform(Platform);
6867   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.CompileShadersForDevelopment"));
6868   Объявляет — const bool bCompileShadersForDevelopment = (CVar && CVar->GetValueOnAnyThread() != 0);
6870   Возвращает // Does the material explicitly forbid development features? Material->bAllowDevelopmentShaderCompile // Can the editor run using the current shader platform? && bEditorMayUseTargetShaderPlatform // Are shader development features globally disabled? && bCompileShadersForDevelopment
6879 Возвращает true
```

<a id="sym-1338283"></a>

## DescribeCompilationShaderParametersDifferences

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6884 · function

```
FString DescribeCompilationShaderParametersDifferences(const FMaterial * InMaterial,const FCompilationShaderParameters & InCompilationParams)
```

AST · строки 6884–6888

```
6886 Объявляет — const FConservativeShaderParameters ConservativeParams(InMaterial);
6887 Возвращает DescribeShaderParameterDifferences(ConservativeParams, InCompilationParams, TEXT("Conservative Parameters"), TEXT("Compilation Parameters"))
```

<a id="sym-1338284"></a>

## DescribeShaderParameterDifferences

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 6890 · function

```
FString DescribeShaderParameterDifferences(const FMaterialShaderParametersBase & A,const FMaterialShaderParametersBase & B,const TCHAR * LabelA,const TCHAR * LabelB)
```

AST · строки 6890–7040

```
6896 Объявляет — TStringBuilder<2048> Result;
6897 Объявляет — int32 DiffCount = 0;
6899 Операция — #define COMPARE_BOOL(Field) \ if (A.Field != B.Field) \ { \ Result.Appendf(TEXT("  DIFF [%s]: %s=%s vs %s=%s\n"), TEXT(#Field), LabelA, A.Field ? TEXT("true") : TEXT("false"), LabelB, B.Field ? TEXT("true") : TEXT("false")); \ ++DiffCount; \ }
6906 Операция — #define COMPARE_INT(Field) \ if (A.Field != B.Field) \ { \ Result.Appendf(TEXT("  DIFF [%s]: %s=%d vs %s=%d\n"), TEXT(#Field), LabelA, (int32)A.Field, LabelB, (int32)B.Field); \ ++DiffCount; \ }
6914 Вызывает COMPARE_INT(MaterialDomain)
6915 Вызывает COMPARE_INT(BlendMode)
6916 Вызывает COMPARE_INT(FeatureLevel)
6917 Вызывает COMPARE_INT(QualityLevel)
6918 Вызывает COMPARE_INT(PreshaderGap)
6919 Вызывает COMPARE_INT(BlendableLocation)
6920 Вызывает COMPARE_INT(NumCustomizedUVs)
6921 Вызывает COMPARE_INT(StencilCompare)
6922 Вызывает COMPARE_INT(NumMaterialCacheTags)
6924 Если (A.ShadingModels != B.ShadingModels)
6926   Вызывает Result.Appendf(TEXT("  DIFF [ShadingModels]: %s=0x%X vs %s=0x%X\n"), LabelA, A.ShadingModels.GetShadingModelField(), LabelB, B.ShadingModels.GetShadingModelField())
6929   Операция — ++DiffCount
6933 Вызывает COMPARE_BOOL(bIsUsedWithStaticMesh)
6934 Вызывает COMPARE_BOOL(bIsTranslucentSurfaceLighting)
6935 Вызывает COMPARE_BOOL(bHasFirstPersonInterpolation)
6936 Вызывает COMPARE_BOOL(bIsSubstrateMaterial)
6937 Вызывает COMPARE_BOOL(bUsesTemporalResponsiveness)
6938 Вызывает COMPARE_BOOL(bUsesMotionVectorWorldOffset)
6939 Вызывает COMPARE_BOOL(bSamplesMaterialCache)
6940 Вызывает COMPARE_BOOL(bHasMaterialCacheOutput)
6941 Вызывает COMPARE_BOOL(bIsUsedWithMeshDeformer)
6942 Вызывает COMPARE_BOOL(bIsUsedWithInstancedSkinnedMesh)
6945 Вызывает COMPARE_BOOL(bIsDefaultMaterial)
6946 Вызывает COMPARE_BOOL(bIsSpecialEngineMaterial)
6947 Вызывает COMPARE_BOOL(bIsMasked)
6948 Вызывает COMPARE_BOOL(bIsDitherMasked)
6949 Вызывает COMPARE_BOOL(bIsTwoSided)
6950 Вызывает COMPARE_BOOL(bIsThinSurface)
6951 Вызывает COMPARE_BOOL(bIsDistorted)
6952 Вызывает COMPARE_BOOL(bShouldCastDynamicShadows)
6953 Вызывает COMPARE_BOOL(bWritesEveryPixel)
6954 Вызывает COMPARE_BOOL(bWritesEveryPixelShadowPass)
6957 Вызывает COMPARE_BOOL(bHasDiffuseAlbedoConnected)
6958 Вызывает COMPARE_BOOL(bHasF0Connected)
6959 Вызывает COMPARE_BOOL(bHasBaseColorConnected)
6960 Вызывает COMPARE_BOOL(bHasNormalConnected)
6961 Вызывает COMPARE_BOOL(bHasRoughnessConnected)
6962 Вызывает COMPARE_BOOL(bHasSpecularConnected)
6963 Вызывает COMPARE_BOOL(bHasMetallicConnected)
6964 Вызывает COMPARE_BOOL(bHasEmissiveColorConnected)
6965 Вызывает COMPARE_BOOL(bHasAmbientOcclusionConnected)
6966 Вызывает COMPARE_BOOL(bHasAnisotropyConnected)
6969 Вызывает COMPARE_BOOL(bIsTessellationEnabled)
6970 Вызывает COMPARE_BOOL(bHasDisplacementConnected)
6971 Вызывает COMPARE_BOOL(bHasVertexPositionOffsetConnected)
6972 Вызывает COMPARE_BOOL(bHasPixelDepthOffsetConnected)
6973 Вызывает COMPARE_BOOL(bMaterialMayModifyMeshPosition)
6976 Вызывает COMPARE_BOOL(bIsUsedWithStaticLighting)
6977 Вызывает COMPARE_BOOL(bIsUsedWithParticleSprites)
6978 Вызывает COMPARE_BOOL(bIsUsedWithMeshParticles)
6979 Вызывает COMPARE_BOOL(bIsUsedWithNiagaraSprites)
6980 Вызывает COMPARE_BOOL(bIsUsedWithNiagaraMeshParticles)
6981 Вызывает COMPARE_BOOL(bIsUsedWithNiagaraRibbons)
6982 Вызывает COMPARE_BOOL(bIsUsedWithLandscape)
6983 Вызывает COMPARE_BOOL(bIsUsedWithBeamTrails)
6984 Вызывает COMPARE_BOOL(bIsUsedWithSplineMeshes)
6985 Вызывает COMPARE_BOOL(bIsUsedWithSkeletalMesh)
6986 Вызывает COMPARE_BOOL(bIsUsedWithMorphTargets)
6987 Вызывает COMPARE_BOOL(bIsUsedWithAPEXCloth)
6988 Вызывает COMPARE_BOOL(bIsUsedWithGeometryCache)
6989 Вызывает COMPARE_BOOL(bIsUsedWithGeometryCollections)
6990 Вызывает COMPARE_BOOL(bIsUsedWithHairStrands)
6991 Вызывает COMPARE_BOOL(bIsUsedWithWater)
6992 Вызывает COMPARE_BOOL(bIsUsedWithInstancedStaticMeshes)
6993 Вызывает COMPARE_BOOL(bIsUsedWithLidarPointCloud)
6994 Вызывает COMPARE_BOOL(bIsUsedWithVirtualHeightfieldMesh)
6995 Вызывает COMPARE_BOOL(bIsUsedWithNeuralNetworks)
6996 Вызывает COMPARE_BOOL(bIsUsedWithNanite)
6997 Вызывает COMPARE_BOOL(bIsUsedWithVoxels)
6998 Вызывает COMPARE_BOOL(bIsUsedWithCurves)
6999 Вызывает COMPARE_BOOL(bIsUsedWithVolumetricCloud)
7000 Вызывает COMPARE_BOOL(bIsUsedWithHeterogeneousVolumes)
7003 Вызывает COMPARE_BOOL(bIsTranslucencyWritingVelocity)
7004 Вызывает COMPARE_BOOL(bIsTranslucencyWritingCustomDepth)
7005 Вызывает COMPARE_BOOL(bIsDitheredLODTransition)
7006 Вызывает COMPARE_BOOL(bHasPerInstanceCustomData)
7007 Вызывает COMPARE_BOOL(bHasPerInstanceRandom)
7008 Вызывает COMPARE_BOOL(bHasVertexInterpolator)
7009 Вызывает COMPARE_BOOL(bHasRuntimeVirtualTextureOutput)
7010 Вызывает COMPARE_BOOL(bIsStencilTestEnabled)
7011 Вызывает COMPARE_BOOL(bIsTranslucencySurface)
7012 Вызывает COMPARE_BOOL(bShouldDisableDepthTest)
7013 Вызывает COMPARE_BOOL(bHasRenderTracePhysicalMaterialOutput)
7014 Вызывает COMPARE_BOOL(bIsMobileSeparateTranslucencyEnabled)
7015 Вызывает COMPARE_BOOL(bAlwaysEvaluateWorldPositionOffset)
7016 Вызывает COMPARE_BOOL(bDisablePreExposureScale)
7017 Вызывает COMPARE_BOOL(bAllowVariableRateShading)
7019 Операция — #undef COMPARE_BOOL
7020 Операция — #undef COMPARE_INT
7022 Если (DiffCount == 0)
7025   Если (FMemory::Memcmp(&A, &B, sizeof(FMaterialShaderParametersBase)) == 0)
7027     Вызывает Result.Appendf(TEXT("FMaterialShaderParametersBase: %s and %s are identical."), LabelA, LabelB)
7029   Иначе
7031     Вызывает Result.Appendf(TEXT("FMaterialShaderParametersBase: %s and %s are different but properties are missing from DescribeShaderParameterDifferences ."), LabelA, LabelB)
7034 Иначе
7036   Вызывает Result.Appendf(TEXT("FMaterialShaderParametersBase: %d difference(s) between %s and %s."), DiffCount, LabelA, LabelB)
7039 Возвращает FString(Result.ToView())
```

<a id="sym-1338285"></a>

## FEditorMaterialResourceBase::GetMatDefaultTextures

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7042 · function

```
const TArray<TObjectPtr<UObject>> & FEditorMaterialResourceBase::GetMatDefaultTextures() const
```

Границы Ctags · строки 7042–7045

```
7044 Возвращает ReferencedTextures
```

<a id="sym-1338286"></a>

## FEditorMaterialResourceBase::GetMatDefaultTextureIdx

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7047 · function

```
int32 FEditorMaterialResourceBase::GetMatDefaultTextureIdx(TObjectPtr<UObject> InTexture) const
```

Возвращает результат ReferencedTextures.Find с аргументами InTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7047–7050

```
7049 Возвращает ReferencedTextures.Find(InTexture)
```

<a id="sym-1338287"></a>

## FEditorMaterialResourceBase::GetMatDefaultTextureAtIdx

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7052 · function

```
TObjectPtr<UObject> FEditorMaterialResourceBase::GetMatDefaultTextureAtIdx(const int32 InIdx) const
```

AST · строки 7052–7060

```
7054 Если (!ensureAlwaysMsgf(ReferencedTextures.IsValidIndex(InIdx), TEXT("Invalid texture Idx %d requested from Array with %d Elements."), InIdx, ReferencedTextures.Num()))
7056   Возвращает nullptr
7059 Возвращает ReferencedTextures[InIdx]
```

<a id="sym-1338288"></a>

## FEditorMaterialResourceBase::GetReferencedTextures

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7062 · function

```
TArrayView<const TObjectPtr<UObject>> FEditorMaterialResourceBase::GetReferencedTextures() const
```

AST · строки 7062–7065

```
7064 Возвращает ReferencedTextures
```

<a id="sym-1338289"></a>

## FEditorMaterialResourceBase::GetReferencedTextureCollections

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7067 · function

```
TConstArrayView<TObjectPtr<UTextureCollection>> FEditorMaterialResourceBase::GetReferencedTextureCollections() const
```

Возвращает результат MakeArrayView с аргументами ReferencedTextureCollections. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7067–7070

```
7069 Возвращает MakeArrayView(ReferencedTextureCollections)
```

<a id="sym-1338290"></a>

## FDebugShaderInfoMaterialResource::FDebugShaderInfoMaterialResource

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7076 · function

```
FDebugShaderInfoMaterialResource::FDebugShaderInfoMaterialResource(UMaterial * InMat,UMaterialInstance * InMatInstance,const ERHIFeatureLevel::Type FeatureLevel,const EShaderPlatform ShaderPlatform,const EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 7076–7084

```
7078 Инициализирует — : FMaterialResource()
7080 Вызывает SetMaterial(InMat)
7081 Вызывает SetMaterialInstance(InMatInstance)
7083 Вызывает SetQualityLevelProperties(ShaderPlatform, QualityLevel)
```

<a id="sym-1338291"></a>

## FDebugShaderInfoMaterialResource::~FDebugShaderInfoMaterialResource

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7086 · prototype

```
FDebugShaderInfoMaterialResource::~FDebugShaderInfoMaterialResource()
```

Явное объявление · строки 7086–7086

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1338292"></a>

## FDebugShaderInfoMaterialResource::TryBuildCompilationOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7088 · function

```
bool FDebugShaderInfoMaterialResource::TryBuildCompilationOutput(FMaterialCompilationOutput & OutCompilationOutput)
```

AST · строки 7088–7141

```
7090 Объявляет — FStaticParameterSet UsedStaticParams;
7092 Если (MaterialInstance)
7094   Вызывает MaterialInstance->GetStaticParameterValues(UsedStaticParams)
7096 Иначе
7096   Если (Material)
7098     Вызывает Material->GetStaticParameterValues(UsedStaticParams)
7100   Иначе
7102     Вызывает UE_LOGF(LogMaterial, Error, "FDebugShaderInfoMaterialResource created without Material or MaterialInstance")
7103     Возвращает false
7106 Объявляет — FMaterialShaderMapId ShaderMapId;
7107 Вызывает BuildShaderMapId(ShaderMapId, nullptr)
7110 Если (ShaderMapId.bUsingNewHLSLGenerator && !bEnableRestrictiveMaterialMode)
7112   Объявляет — FMaterialIRModule Module;
7114   Объявляет — FMaterialIRModuleBuilder Builder = { .MaterialInterface = GetMaterialInterface(), .ShaderPlatform = GetShaderPlatform(), .TargetPlatform = nullptr, .FeatureLevel = ShaderMapId.FeatureLevel, .QualityLevel = GetQualityLevel(), .BlendMode = GetBlendMode(), .StaticParameters = &UsedStaticParams, };
7124   Если (!Builder.Build(&Module))
7126     Возвращает false
7129   Записывает в OutCompilationOutput значение Module.GetCompilationOutput()
7131   Возвращает true
7133 Иначе
7135   Объявляет — FString MaterialTranslationDDCKeyString = GetMaterialShaderMapKeyString(ShaderMapId, FConservativeShaderParameters(this), GetShaderPlatform(), false);
7136   Объявляет — FHLSLMaterialTranslator MaterialTranslator(this, OutCompilationOutput, UsedStaticParams, GetShaderPlatform(), GetQualityLevel(), ShaderMapId.FeatureLevel, nullptr, &ShaderMapId.SubstrateCompilationConfig, MaterialTranslationDDCKeyString);
7137   Объявляет — EHLSLMaterialTranslatorResult Result = MaterialTranslator.Translate(false);
7139   Возвращает Result == EHLSLMaterialTranslatorResult::Success
```

<a id="sym-1338293"></a>

## GetShadersUsingCompilationParameters_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 7145 · function

```
TArray<FDebugShaderTypeInfo> GetShadersUsingCompilationParameters_GameThread(UMaterialInterface * InMaterial,const EShaderPlatform InShaderPlatform)
```

AST · строки 7145–7187

```
7147 Объявляет — UMaterialInstance* Inst = Cast<UMaterialInstance>(InMaterial);
7148 Объявляет — FPlatformTypeLayoutParameters LayoutParams;
7149 Вызывает LayoutParams.InitializeForPlatform(nullptr)
7151 Объявляет — FMaterialResource* Resource = InMaterial->GetMaterialResource(InShaderPlatform);
7153 Если (Resource)
7155   Если (Resource->IsGameThreadShaderMapComplete())
7157     Объявляет — const FMaterialShaderMap* ShaderMap = Resource->GetGameThreadShaderMap();
7158     Объявляет — const FMaterialCompilationOutput& CompOutput = ShaderMap->GetCompilationOutput();
7160     Объявляет — TArray<FDebugShaderTypeInfo> ShaderTypeInfos;
7161     Вызывает Resource->GetShaderTypes(LayoutParams, ShaderTypeInfos, FCompilationShaderParameters(Resource, CompOutput))
7163     Возвращает ShaderTypeInfos
7167 Объявляет — UMaterial* BaseMaterial = InMaterial->GetMaterial();
7168 Объявляет — FDebugShaderInfoMaterialResource ShaderInfoResource(BaseMaterial, Inst, GMaxRHIFeatureLevel, InShaderPlatform, EMaterialQualityLevel::Num);
7170 Объявляет — FMaterialCompilationOutput CompOutput;
7171 Объявляет — const bool bValidOutput = ShaderInfoResource.TryBuildCompilationOutput(CompOutput);
7173 Объявляет — TArray<FDebugShaderTypeInfo> ShaderTypeInfos;
7174 Если (bValidOutput)
7176   Вызывает ShaderInfoResource.GetShaderTypes(LayoutParams, ShaderTypeInfos, FCompilationShaderParameters(&ShaderInfoResource, CompOutput))
7178 Иначе
7180   Вызывает UE_LOGF(LogMaterial, Display, ("Failed to translate material resource (in %ls hierarchy) for Compilation Output. Returning Conservative Shader Layout"), *ShaderInfoResource.GetFriendlyName())
7183   Вызывает ShaderInfoResource.GetShaderTypes(LayoutParams, ShaderTypeInfos, FConservativeShaderParameters(&ShaderInfoResource))
7186 Возвращает ShaderTypeInfos
```

<a id="sym-1338294"></a>

## UE::MaterialInterface::Private::RecordMaterialDependenciesForCook

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 31 · prototype

```
void UE::MaterialInterface::Private::RecordMaterialDependenciesForCook(UE::Cook::FCookEventContext CookContext,TConstArrayView<FMaterialResourceForCooking> Resources)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337661)

Комментарий исходника

```
Record the instance-specific cook dependencies (config, hlsl) from the resources for a UMaterialInterface.
```

<a id="sym-1338295"></a>

## UE::MaterialInterface::Private::HashMaterialStaticClassDependenciesForCook

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 35 · prototype

```
void UE::MaterialInterface::Private::HashMaterialStaticClassDependenciesForCook(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337656)

Комментарий исходника

```
Record the cook dependencies that apply to every UMaterialInterface.
```

<a id="sym-1338296"></a>

## UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking::Save

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 53 · prototype

```
void UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337651)

<a id="sym-1338297"></a>

## UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking::TryLoad

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 54 · prototype

```
bool UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking::TryLoad(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337652)

<a id="sym-1338298"></a>

## UE::MaterialTranslatorUtils::GetVTAddressMode

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 63 · prototype

```
const TCHAR * UE::MaterialTranslatorUtils::GetVTAddressMode(TextureAddress Address)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337663)

Комментарий исходника

```
Converts a TextureAddress enum to its corresponding string representation.
```

<a id="sym-1338299"></a>

## UE::MaterialTranslatorUtils::GetTextureAddressForSamplerSource

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 66 · prototype

```
void UE::MaterialTranslatorUtils::GetTextureAddressForSamplerSource(const UTexture * InTexture,ESamplerSourceMode InSamplerSource,TextureAddress & OutStaticAddressX,TextureAddress & OutStaticAddressY,TextureAddress & OutStaticAddressZ)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337664)

Комментарий исходника

```
Determines the texture addressing mode for a texture based on its sampler source.
```

<a id="sym-1338300"></a>

## UE::MaterialTranslatorUtils::IsLWCEnabled

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 69 · prototype

```
bool UE::MaterialTranslatorUtils::IsLWCEnabled()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337665)

Комментарий исходника

```
Returns true if the LWCs are enabled in the engine.
```

<a id="sym-1338301"></a>

## UE::MaterialTranslatorUtils::GetLWCTruncateMode

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 72 · prototype

```
int32 UE::MaterialTranslatorUtils::GetLWCTruncateMode()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337666)

Комментарий исходника

```
Returns the current LWC truncation mode.
```

<a id="sym-1338302"></a>

## UE::MaterialTranslatorUtils::GetMaterialCommonBasis

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 75 · prototype

```
EMaterialCommonBasis UE::MaterialTranslatorUtils::GetMaterialCommonBasis(EMaterialVectorCoordTransformSource X)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337667)

Комментарий исходника

```
Maps a vector transform source to a common basis (e.g., world, local, tangent).
```

<a id="sym-1338303"></a>

## UE::MaterialTranslatorUtils::GetMaterialCommonBasis

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 78 · prototype

```
EMaterialCommonBasis UE::MaterialTranslatorUtils::GetMaterialCommonBasis(EMaterialVectorCoordTransform X)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337668)

Комментарий исходника

```
Maps a vector transform operation to a common basis.
```

<a id="sym-1338304"></a>

## UE::MaterialTranslatorUtils::GetMaterialCommonBasis

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 81 · prototype

```
EMaterialCommonBasis UE::MaterialTranslatorUtils::GetMaterialCommonBasis(EMaterialPositionTransformSource X)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337669)

Комментарий исходника

```
Maps a position transform source to a common basis.
```

<a id="sym-1338305"></a>

## UE::MaterialTranslatorUtils::IsFloatPowerOfTwo

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 84 · prototype

```
bool UE::MaterialTranslatorUtils::IsFloatPowerOfTwo(float InValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337670)

Комментарий исходника

```
Returns true if the given float is a power of two.
```

<a id="sym-1338306"></a>

## UE::MaterialTranslatorUtils::GenerateUserSceneTextureRemapHLSLDefines

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 88 · prototype

```
FString UE::MaterialTranslatorUtils::GenerateUserSceneTextureRemapHLSLDefines(const FMaterialCompilationOutput & CompilationOutput)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338272)

Комментарий исходника

```
Generates HLSL defines to remap PPI_UserSceneTexture0-6 tokens generated by the HLSL emitter/translator to PPI_PostProcessInput0-6,
using unoccupied slots (UsedSceneTextures bits not set) in the order they are encountered.
```

<a id="sym-1338307"></a>

## UE::MaterialTranslatorUtils::SceneTextureIdToHLSLString

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 91 · prototype

```
FString UE::MaterialTranslatorUtils::SceneTextureIdToHLSLString(ESceneTextureId TexId)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338273)

Комментарий исходника

```
Converts a scene texture identifier to its corresponding HLSL string representation.
```

<a id="sym-1338308"></a>

## UE::MaterialTranslatorUtils::GetTexturePropertyValueType

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 94 · prototype

```
EMaterialValueType UE::MaterialTranslatorUtils::GetTexturePropertyValueType(EMaterialValueType TextureType)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338278)

Комментарий исходника

```
Returns the value type of a texture property with the specified texture value type, e.g. MCT_Float3 for Volume textures.
```

<a id="sym-1338309"></a>

## UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 97 · prototype

```
EWorldPositionIncludedOffsets UE::MaterialTranslatorUtils::GetWorldPositionTypeWithOrigin(EPositionOrigin PositionOrigin,bool IncludeOffsets=true)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338274)

Комментарий исходника

```
Maps the specified position origin to its corresponding EWorldPositionIncludedOffsets value with an include offsets option.
```

<a id="sym-1338310"></a>

## UE::MaterialTranslatorUtils::GetWorldPositionInputName

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 100 · prototype

```
FName UE::MaterialTranslatorUtils::GetWorldPositionInputName(EPositionOrigin PositionOrigin)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338275)

Комментарий исходника

```
Returns a human readable name (en-US) for the specified position origin enumeration value.
```

<a id="sym-1338311"></a>

## UE::MaterialTranslatorUtils::FinalCompileValidation

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 103 · prototype

```
void UE::MaterialTranslatorUtils::FinalCompileValidation(UMaterial * Material,const FMaterialCompilationOutput & MaterialCompilationOutput,FMaterialShadingModelField MaterialShadingModels,EBlendMode BlendMode,bool bHasFrontMaterialExpr,EShaderPlatform Platform,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338279)

Комментарий исходника

```
Final compile validation logic, run at the end of translation to HLSL.
```

<a id="sym-1338312"></a>

## UE::MaterialTranslatorUtils::FindHlslIdentifierInCode

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 117 · prototype

```
const TCHAR * UE::MaterialTranslatorUtils::FindHlslIdentifierInCode(const TCHAR * & Code,const TCHAR * Identifier,TArray<FStringView> & OutCompoundTokens)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338280)

Комментарий исходника

```
Utility function to search for the given HLSL Identifier in a block of Code.  Takes into account comments and quoted text
that should be ignored when searching for identifiers.  Returns the start of the identifier, and the input pointer "Code"
will be advanced to the first non-whitespace, non-comment character after the end of the identifier.  Or null will be
returned if the identifier isn't found.  OutCompoundTokens contain additional tokens if it's part of a compound identifier
separated by periods (for "Identifier.x", OutCompoundTokens would include "x").
```

<a id="sym-1338313"></a>

## UE::MaterialTranslatorUtils::CustomExpressionSceneTextureInputFixup

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 120 · prototype

```
FString UE::MaterialTranslatorUtils::CustomExpressionSceneTextureInputFixup(const UMaterialExpressionCustom * Custom,const TCHAR * Code,TArray<int8> & OutSceneTextureInfo)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338281)

Комментарий исходника

```
Fixup for SceneTexture and UserSceneTexture inputs to custom HLSL. See implementation for more info.
```

<a id="sym-1338314"></a>

## UE::MaterialTranslatorUtils::IsDevelopmentFeatureEnabled

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 123 · prototype

```
bool UE::MaterialTranslatorUtils::IsDevelopmentFeatureEnabled(const FName & FeatureName,EShaderPlatform Platform,UMaterial * Material)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338282)

Комментарий исходника

```
Check for whether development feature with the given name should be enabled (currently just used for editor Selection Color).
```

<a id="sym-1338315"></a>

## DescribeCompilationShaderParametersDifferences

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 129 · prototype

```
FString DescribeCompilationShaderParametersDifferences(const FMaterial * InMaterial,const FCompilationShaderParameters & InCompilationParams)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338283)

Комментарий исходника

```
Builds a conservative-vs-compilation shader parameter diff string for the given material.
```

<a id="sym-1338316"></a>

## DescribeShaderParameterDifferences

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 132 · prototype

```
FString DescribeShaderParameterDifferences(const FMaterialShaderParametersBase & A,const FMaterialShaderParametersBase & B,const TCHAR * LabelA=TEXT ("A"),const TCHAR * LabelB=TEXT ("B"))
```

[Разбор связанной реализации](symbols-1339.md#sym-1338284)

Комментарий исходника

```
Returns a field-by-field diff of two FMaterialShaderParametersBase structs.
```

<a id="sym-1338317"></a>

## operator <<

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 139 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking & Value)
```

Границы Ctags · строки 139–144

```
142 Вызывает Value.Save(Writer)
143 Возвращает Writer
```

<a id="sym-1338318"></a>

## LoadFromCompactBinary

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 145 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking & OutValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337653)

<a id="sym-1338319"></a>

## GetViewFieldAsInteger

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 153 · function

```
IntType GetViewFieldAsInteger(FCbFieldView FieldView,IntType DefaultValue)
```

AST · строки 153–156

```
155 Операция — static_assert(sizeof(IntType) != 1, "Not implemented");
```

<a id="sym-1338320"></a>

## GetViewFieldAsInteger

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 158 · function

```
uint8 GetViewFieldAsInteger(FCbFieldView FieldView,uint8 DefaultValue)
```

Возвращает результат FieldView.AsUInt8 с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает FieldView.AsUInt8(DefaultValue)
```

<a id="sym-1338321"></a>

## GetViewFieldAsInteger

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 163 · function

```
uint16 GetViewFieldAsInteger(FCbFieldView FieldView,uint16 DefaultValue)
```

Возвращает результат FieldView.AsUInt16 с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает FieldView.AsUInt16(DefaultValue)
```

<a id="sym-1338322"></a>

## UE_DEFINEINLINE_COMPACTBINARY_ENUM_INT

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 194 · prototype

```
UE_DEFINEINLINE_COMPACTBINARY_ENUM_INT(EShaderPlatform,uint16,SP_NumPlatforms,SP_NumPlatforms)
```

[Одноимённые определения макроса](macros.md#macro-1927)

<a id="sym-1338323"></a>

## UE_DEFINEINLINE_COMPACTBINARY_ENUM_INT

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 195 · prototype

```
UE_DEFINEINLINE_COMPACTBINARY_ENUM_INT(EMaterialQualityLevel::Type,uint8,EMaterialQualityLevel::Num,EMaterialQualityLevel::Low)
```

[Одноимённые определения макроса](macros.md#macro-1927)

<a id="sym-1338324"></a>

## UE_DEFINEINLINE_COMPACTBINARY_ENUM_INT

Source/Runtime/Engine/Private/Materials/MaterialSharedPrivate.h, строка 197 · prototype

```
UE_DEFINEINLINE_COMPACTBINARY_ENUM_INT(ERHIFeatureLevel::Type,uint8,ERHIFeatureLevel::Num,ERHIFeatureLevel::ES3_1)
```

[Одноимённые определения макроса](macros.md#macro-1927)

<a id="sym-1338325"></a>

## FMaterialSourceTemplate::Get

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.cpp, строка 14 · function

```
FMaterialSourceTemplate & FMaterialSourceTemplate::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FMaterialSourceTemplate Instance;
17 Возвращает Instance
```

<a id="sym-1338326"></a>

## FMaterialSourceTemplate::FMaterialSourceTemplate

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.cpp, строка 20 · function

```
FMaterialSourceTemplate::FMaterialSourceTemplate()
```

AST · строки 20–49

```
22 Цикл — for (int32 ShaderPlatformIndex = 0; ShaderPlatformIndex < SP_NumPlatforms; ++ShaderPlatformIndex)
24   Записывает в MaterialTemplateLineNumbers[ShaderPlatformIndex] значение INDEX_NONE
25   Записывает в bFileWatchInvalidation[ShaderPlatformIndex] значение false
28 Объявляет — FString FileWatchDirectory(FPaths::EngineDir() + TEXT("Shaders/Private"));
30 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
31 Вызывает DirectoryWatcherModule.Get()->RegisterDirectoryChangedCallback_Handle( FileWatchDirectory, IDirectoryWatcher::FDirectoryChanged::CreateLambda([this](const TArray<struct FFileChangeData>& Changes) { for (FFileChangeData const& Change : Changes) { if ((Change.Action == FFileChangeData::FCA_Modified || Change.Action == FFileChangeData::FCA_Added) && Change.Filename.EndsWith(TEXT("MaterialTemplate.ush"))) { for (int32 ShaderPlatformIndex = 0; ShaderPlatformIndex < SP_NumPlatforms; ++ShaderPlatformIndex) { FWriteScopeLock Lock{ RWLocks[ShaderPlatformIndex] }; // Only set invalidation flag for this shader platform if we have the template loaded. bFileWatchInvalidation[ShaderPlatformIndex] = !Templates[ShaderPlatformIndex].GetTemplateString().IsEmpty(); } } } }), FileWatchHandle)
```

<a id="sym-1338327"></a>

## FMaterialSourceTemplate::FMaterialSourceTemplate::__anon10b77a850102

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.cpp, строка 34 · function

```
FMaterialSourceTemplate::FMaterialSourceTemplate::__anon10b77a850102(const TArray<struct FFileChangeData>& Changes)
```

Лямбда AST · строки 34–47

```
33 Захват лямбды — [this]
35 Перебор — for (FFileChangeData const& Change : Changes)
37   Если ((Change.Action == FFileChangeData::FCA_Modified || Change.Action == FFileChangeData::FCA_Added) && Change.Filename.EndsWith(TEXT("MaterialTemplate.ush")))
39     Цикл — for (int32 ShaderPlatformIndex = 0; ShaderPlatformIndex < SP_NumPlatforms; ++ShaderPlatformIndex)
41       Объявляет — FWriteScopeLock Lock{ RWLocks[ShaderPlatformIndex] };
43       Записывает в bFileWatchInvalidation[ShaderPlatformIndex] значение !Templates[ShaderPlatformIndex].GetTemplateString().IsEmpty()
```

<a id="sym-1338328"></a>

## FMaterialSourceTemplate::BeginResolve

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.cpp, строка 51 · function

```
FStringTemplateResolver FMaterialSourceTemplate::BeginResolve(EShaderPlatform ShaderPlatform,int32 * MaterialTemplateLineNumber)
```

AST · строки 51–61

```
53 Вызывает Preload(ShaderPlatform)
55 Если (MaterialTemplateLineNumber)
57   Записывает в *MaterialTemplateLineNumber значение MaterialTemplateLineNumbers[ShaderPlatform]
60 Возвращает { Templates[ShaderPlatform], 50 * 1024 }
```

<a id="sym-1338329"></a>

## FMaterialSourceTemplate::GetTemplate

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.cpp, строка 63 · function

```
const FStringTemplate & FMaterialSourceTemplate::GetTemplate(EShaderPlatform ShaderPlatform)
```

Границы Ctags · строки 63–67

```
65 Вызывает Preload(ShaderPlatform)
66 Возвращает Templates[ShaderPlatform]
```

<a id="sym-1338330"></a>

## FMaterialSourceTemplate::GetTemplateHashString

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.cpp, строка 69 · function

```
const FString & FMaterialSourceTemplate::GetTemplateHashString(EShaderPlatform ShaderPlatform)
```

Границы Ctags · строки 69–73

```
71 Вызывает Preload(ShaderPlatform)
72 Возвращает TemplateHashString[ShaderPlatform]
```

<a id="sym-1338331"></a>

## FMaterialSourceTemplate::Preload

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.cpp, строка 75 · function

```
bool FMaterialSourceTemplate::Preload(EShaderPlatform ShaderPlatform)
```

AST · строки 75–149

```
79 Объявляет — FReadScopeLock Lock{ RWLocks[ShaderPlatform] };
80 Если (!Templates[ShaderPlatform].GetTemplateString().IsEmpty() && !bFileWatchInvalidation[ShaderPlatform])
82   Возвращает true
87 Объявляет — FWriteScopeLock Lock{ RWLocks[ShaderPlatform] };
88 Если (!Templates[ShaderPlatform].GetTemplateString().IsEmpty() && !bFileWatchInvalidation[ShaderPlatform])
90   Возвращает true
93 Объявляет — static const TCHAR* VirtualFilePath = TEXT("/Engine/Private/MaterialTemplate.ush");
95 Если (bFileWatchInvalidation[ShaderPlatform])
97   Вызывает InvalidateShaderFileCacheEntry(VirtualFilePath, ShaderPlatform)
98   Записывает в bFileWatchInvalidation[ShaderPlatform] значение false
101 Объявляет — FString MaterialTemplateString;
102 Вызывает LoadShaderSourceFileChecked(VirtualFilePath, ShaderPlatform, MaterialTemplateString)
106 Вызывает MaterialTemplateString.ReplaceInline(TEXT("\r\n"), TEXT("\n"), ESearchCase::CaseSensitive)
109 Объявляет — const int32 LineIndex = MaterialTemplateString.Find(TEXT("#line"), ESearchCase::CaseSensitive);
110 Вызывает check(LineIndex != INDEX_NONE)
113 Объявляет — int32 TemplateLineNumber = 1;
114 Объявляет — int32 StartPosition = LineIndex + 1;
115 Объявляет — const TCHAR* Cur = *MaterialTemplateString;
116 Объявляет — const TCHAR* End = Cur + LineIndex;
117 Цикл с условием — while (Cur != End)
119   Если (*Cur++ == TEXT('\n'))
121     Операция — TemplateLineNumber++
126 Записывает в MaterialTemplateLineNumbers[ShaderPlatform] значение TemplateLineNumber
129 Объявляет — FStringTemplate::FErrorInfo ErrorInfo;
130 Если (!Templates[ShaderPlatform].Load(MoveTemp(MaterialTemplateString), ErrorInfo))
132   Вызывает UE_LOGF(LogMaterial, Error, "Error in MaterialTemplate.ush source template at line %d offset %d: %ls", ErrorInfo.Line, ErrorInfo.Offset, ErrorInfo.Message.GetData())
133   Возвращает false
137 Объявляет — FSHA1 TemplateHash = {};
138 Объявляет — TArray<FStringView> Parameters;
139 Вызывает Templates[ShaderPlatform].GetParameters(Parameters)
140 Вызывает Parameters.Sort()
141 Перебор — for (const FStringView& Param : Parameters)
143   Вызывает TemplateHash.UpdateWithString(Param.GetData(), Param.Len())
146 Записывает в TemplateHashString[ShaderPlatform] значение LexToString(TemplateHash.Finalize())
148 Возвращает true
```

<a id="sym-1338332"></a>

## FMaterialSourceTemplate::Get

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.h, строка 15 · prototype

```
FMaterialSourceTemplate & FMaterialSourceTemplate::Get()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338325)

Комментарий исходника

```
Returns the singleton instance
```

<a id="sym-1338333"></a>

## FMaterialSourceTemplate::FMaterialSourceTemplate

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.h, строка 17 · prototype

```
FMaterialSourceTemplate::FMaterialSourceTemplate()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338326)

<a id="sym-1338334"></a>

## FMaterialSourceTemplate::BeginResolve

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.h, строка 21 · prototype

```
FStringTemplateResolver FMaterialSourceTemplate::BeginResolve(EShaderPlatform ShaderPlatform,int32 * MaterialTemplateLineNumber=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338328)

Комментарий исходника

```
Creates and returns a string template resolver for the specified shader platform.
The appropriate template is loaded for the first time if it wasn't loaded before.
```

<a id="sym-1338335"></a>

## FMaterialSourceTemplate::GetTemplate

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.h, строка 24 · prototype

```
const FStringTemplate & FMaterialSourceTemplate::GetTemplate(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338329)

Комментарий исходника

```
Returns the string template for specified shader platform.
```

<a id="sym-1338336"></a>

## FMaterialSourceTemplate::GetTemplateHashString

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.h, строка 30 · prototype

```
const FString & FMaterialSourceTemplate::GetTemplateHashString(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338330)

Комментарий исходника

```
Return the hash of the material template for specified shader platform 
The information hashed is the string contained within "$TemplateVersion{...}" and the name of the parameters
contained in the template string (insensitive to ordering).
```

<a id="sym-1338337"></a>

## FMaterialSourceTemplate::Preload

Source/Runtime/Engine/Private/Materials/MaterialSourceTemplate.h, строка 33 · prototype

```
bool FMaterialSourceTemplate::Preload(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338331)

Комментарий исходника

```
Loads a material source template if still unloaded.
```

<a id="sym-1338338"></a>

## WriteMaterialUniformAccess

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 31 · function

```
void WriteMaterialUniformAccess(UE::Shader::EValueComponentType ComponentType,uint32 NumComponents,uint32 UniformOffset,const TCHAR * MaterialNamePrefix,FStringBuilderBase & OutResult)
```

AST · строки 31–73

```
33 Объявляет — static const TCHAR IndexToMask[] = TEXT("xyzw");
34 Объявляет — uint32 RegisterIndex = UniformOffset / 4;
35 Объявляет — uint32 RegisterOffset = UniformOffset % 4;
36 Объявляет — uint32 NumComponentsToWrite = NumComponents;
37 Объявляет — bool bConstructor = false;
39 Вызывает check(ComponentType == UE::Shader::EValueComponentType::Float)
41 Цикл с условием — while (NumComponentsToWrite > 0u)
43   Объявляет — const uint32 NumComponentsInRegister = FMath::Min(NumComponentsToWrite, 4u - RegisterOffset);
44   Если (NumComponentsInRegister < NumComponents && !bConstructor)
47     Вызывает OutResult.Appendf(TEXT("float%d("), NumComponents)
48     Записывает в bConstructor значение true
51   Вызывает OutResult.Appendf(TEXT("%s.PreshaderBuffer[%u]"), MaterialNamePrefix, RegisterIndex)
53   Если (NumComponentsInRegister < 4u)
55     Вызывает OutResult.AppendChar(TCHAR('.'))
56     Цикл — for (uint32 i = 0u; i < NumComponentsInRegister; ++i)
58       Вызывает OutResult.AppendChar(IndexToMask[RegisterOffset + i])
61   Обновляет NumComponentsToWrite операцией -= с NumComponentsInRegister
62   Операция — RegisterIndex++
63   Записывает в RegisterOffset значение 0u
64   Если (NumComponentsToWrite > 0u)
66     Вызывает OutResult.Append(TEXT(", "))
69 Если (bConstructor)
71   Вызывает OutResult.Append(TEXT(")"))
```

<a id="sym-1338339"></a>

## FMaterialUniformExpressionType::GetTypeList

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 75 · function

```
TLinkedList<FMaterialUniformExpressionType * > * & FMaterialUniformExpressionType::GetTypeList()
```

Границы Ctags · строки 75–79

```
77 Объявляет — static TLinkedList<FMaterialUniformExpressionType*>* TypeList = NULL;
78 Возвращает TypeList
```

<a id="sym-1338340"></a>

## FMaterialUniformExpressionType::GetTypeMap

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 81 · function

```
TMap<FName,FMaterialUniformExpressionType * > & FMaterialUniformExpressionType::GetTypeMap()
```

Границы Ctags · строки 81–100

```
83 Объявляет — static TMap<FName,FMaterialUniformExpressionType*> TypeMap;
86 Объявляет — TLinkedList<FMaterialUniformExpressionType*>* TypeListLink = GetTypeList();
87 Цикл с условием — while(TypeListLink)
89   Объявляет — TLinkedList<FMaterialUniformExpressionType*>* NextLink = TypeListLink->Next();
90   Объявляет — FMaterialUniformExpressionType* Type = **TypeListLink;
92   Вызывает TypeMap.Add(FName(Type->Name),Type)
93   Вызывает TypeListLink->Unlink()
94   Операция — delete TypeListLink
96   Записывает в TypeListLink значение NextLink
99 Возвращает TypeMap
```

<a id="sym-1338341"></a>

## FMaterialRenderContext::GetExternalTextureGuid

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 102 · function

```
FGuid FMaterialRenderContext::GetExternalTextureGuid(const FGuid & ExternalTextureGuid,const FName & ParameterName,int32 SourceTextureIndex) const
```

AST · строки 102–128

```
104 Объявляет — FGuid GuidToLookup;
105 Если (ExternalTextureGuid.IsValid())
108   Записывает в GuidToLookup значение ExternalTextureGuid
110 Иначе
112   Объявляет — const UTexture* TextureParameterObject = nullptr;
113   Если (!ParameterName.IsNone() && MaterialRenderProxy && MaterialRenderProxy->GetTextureValue(ParameterName, &TextureParameterObject, *this) && TextureParameterObject)
115     Записывает в GuidToLookup значение TextureParameterObject->GetExternalTextureGuid()
117   Иначе
120     Объявляет — const UTexture* TextureObject = SourceTextureIndex != INDEX_NONE ? GetIndexedTexture<UTexture>(Material, SourceTextureIndex) : nullptr;
121     Если (TextureObject)
123       Записывает в GuidToLookup значение TextureObject->GetExternalTextureGuid()
127 Возвращает GuidToLookup
```

<a id="sym-1338342"></a>

## FMaterialRenderContext::GetTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 130 · function

```
void FMaterialRenderContext::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,int32 TextureIndex,const UTexture * & OutValue) const
```

AST · строки 130–136

```
132 Если (ParameterInfo.Name.IsNone() || !MaterialRenderProxy || !MaterialRenderProxy->GetTextureValue(ParameterInfo, &OutValue, *this))
134   Записывает в OutValue значение GetIndexedTexture<UTexture>(Material, TextureIndex)
```

<a id="sym-1338343"></a>

## FMaterialRenderContext::GetTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 138 · function

```
void FMaterialRenderContext::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,int32 TextureIndex,const URuntimeVirtualTexture * & OutValue) const
```

AST · строки 138–144

```
140 Если (ParameterInfo.Name.IsNone() || !MaterialRenderProxy || !MaterialRenderProxy->GetTextureValue(ParameterInfo, &OutValue, *this))
142   Записывает в OutValue значение GetIndexedTexture<URuntimeVirtualTexture>(Material, TextureIndex)
```

<a id="sym-1338344"></a>

## FMaterialRenderContext::GetTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 146 · function

```
void FMaterialRenderContext::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,int32 TextureIndex,const USparseVolumeTexture * & OutValue) const
```

AST · строки 146–152

```
148 Если (ParameterInfo.Name.IsNone() || !MaterialRenderProxy || !MaterialRenderProxy->GetTextureValue(ParameterInfo, &OutValue, *this))
150   Записывает в OutValue значение GetIndexedTexture<USparseVolumeTexture>(Material, TextureIndex)
```

<a id="sym-1338345"></a>

## FMaterialRenderContext::GetTextureCollectionParameterValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 154 · function

```
void FMaterialRenderContext::GetTextureCollectionParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,int32 TextureCollectionIndex,const UTextureCollection * & OutValue) const
```

AST · строки 154–160

```
156 Если (ParameterInfo.Name.IsNone() || !MaterialRenderProxy || !MaterialRenderProxy->GetTextureCollectionValue(ParameterInfo, &OutValue, *this))
158   Записывает в OutValue значение GetIndexedTextureCollection(Material, TextureCollectionIndex)
```

<a id="sym-1338346"></a>

## FMaterialUniformExpressionType::FMaterialUniformExpressionType

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 162 · function

```
FMaterialUniformExpressionType::FMaterialUniformExpressionType(const TCHAR * InName)
```

AST · строки 162–167

```
163 Инициализирует — : Name(InName)
166 Вызывает (new TLinkedList<FMaterialUniformExpressionType*>(this))->LinkHead(GetTypeList())
```

<a id="sym-1338347"></a>

## FMaterialUniformExpression::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 169 · function

```
void FMaterialUniformExpression::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 169–173

```
171 Вызывает UE_LOGF(LogMaterial, Warning, "Missing WriteNumberOpcodes impl for %ls", GetType()->GetName())
172 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::ConstantZero).Write(UE::Shader::EValueType::Float1)
```

<a id="sym-1338348"></a>

## FUniformParameterOverrides::SetNumericOverride

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 175 · function

```
void FUniformParameterOverrides::SetNumericOverride(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,const UE::Shader::FValue & Value)
```

AST · строки 175–181

```
177 Объявляет — const FNumericParameterKey Key{ ParameterInfo, Type };
178 Объявляет — const UE::Shader::EValueType ShaderType = GetShaderValueType(Type);
179 Вызывает check(ShaderType == Value.GetType())
180 Записывает в NumericOverrides.FindOrAdd(Key) значение Value
```

<a id="sym-1338349"></a>

## FUniformParameterOverrides::ClearNumericOverride

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 183 · function

```
void FUniformParameterOverrides::ClearNumericOverride(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo)
```

AST · строки 183–187

```
185 Объявляет — const FNumericParameterKey Key{ ParameterInfo, Type };
186 Вызывает NumericOverrides.Remove(Key)
```

<a id="sym-1338350"></a>

## FUniformParameterOverrides::GetNumericOverride

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 189 · function

```
bool FUniformParameterOverrides::GetNumericOverride(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,UE::Shader::FValue & OutValue) const
```

AST · строки 189–199

```
191 Объявляет — const FNumericParameterKey Key{ ParameterInfo, Type };
192 Объявляет — const UE::Shader::FValue* Result = NumericOverrides.Find(Key);
193 Если (Result)
195   Записывает в OutValue значение *Result
196   Возвращает true
198 Возвращает false
```

<a id="sym-1338351"></a>

## FUniformParameterOverrides::SetTextureOverride

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 201 · function

```
void FUniformParameterOverrides::SetTextureOverride(EMaterialTextureParameterType Type,const FMaterialTextureParameterInfo & ParameterInfo,UTexture * Texture)
```

AST · строки 201–229

```
203 Вызывает check(IsInGameThread())
204 Объявляет — const uint32 TypeIndex = (uint32)Type;
205 Объявляет — const FTextureParameterKey Key{ ParameterInfo.ParameterInfo, ParameterInfo.TextureIndex };
207 Если (Texture)
209   Записывает в GameThreadTextureOverides[TypeIndex].FindOrAdd(Key) значение Texture
211 Иначе
213   Вызывает GameThreadTextureOverides[TypeIndex].Remove(Key)
216 Объявляет — FUniformParameterOverrides* Self = this;
217 Вызывает ENQUEUE_RENDER_COMMAND(SetTextureOverrideCommand)( [Self, TypeIndex, Key, Texture](FRHICommandListImmediate& RHICmdList) { if (Texture) { Self->RenderThreadTextureOverrides[TypeIndex].FindOrAdd(Key) = Texture; } else { Self->RenderThreadTextureOverrides[TypeIndex].Remove(Key); } })
```

<a id="sym-1338352"></a>

## FUniformParameterOverrides::SetTextureOverride::__anon881bd15b0102

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 219 · function

```
FUniformParameterOverrides::SetTextureOverride::__anon881bd15b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 219–228

```
218 Захват лямбды — [Self, TypeIndex, Key, Texture]
220 Если (Texture)
222   Записывает в Self->RenderThreadTextureOverrides[TypeIndex].FindOrAdd(Key) значение Texture
224 Иначе
226   Вызывает Self->RenderThreadTextureOverrides[TypeIndex].Remove(Key)
```

<a id="sym-1338353"></a>

## FUniformParameterOverrides::GetTextureOverride_GameThread

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 231 · function

```
UTexture * FUniformParameterOverrides::GetTextureOverride_GameThread(EMaterialTextureParameterType Type,const FMaterialTextureParameterInfo & ParameterInfo) const
```

AST · строки 231–238

```
233 Вызывает check(IsInGameThread() || IsInParallelGameThread())
234 Объявляет — const uint32 TypeIndex = (uint32)Type;
235 Объявляет — const FTextureParameterKey Key{ ParameterInfo.ParameterInfo, ParameterInfo.TextureIndex };
236 Объявляет — UTexture* const* Result = GameThreadTextureOverides[TypeIndex].Find(Key);
237 Возвращает Result ? *Result : nullptr
```

<a id="sym-1338354"></a>

## FUniformParameterOverrides::GetTextureOverride_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 240 · function

```
UTexture * FUniformParameterOverrides::GetTextureOverride_RenderThread(EMaterialTextureParameterType Type,const FMaterialTextureParameterInfo & ParameterInfo) const
```

AST · строки 240–247

```
242 Вызывает check(IsInParallelRenderingThread())
243 Объявляет — const uint32 TypeIndex = (uint32)Type;
244 Объявляет — const FTextureParameterKey Key{ ParameterInfo.ParameterInfo, ParameterInfo.TextureIndex };
245 Объявляет — UTexture* const* Result = RenderThreadTextureOverrides[TypeIndex].Find(Key);
246 Возвращает Result ? *Result : nullptr
```

<a id="sym-1338355"></a>

## FUniformExpressionSet::IsEmpty

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 249 · function

```
bool FUniformExpressionSet::IsEmpty() const
```

AST · строки 249–266

```
251 Цикл — for (uint32 TypeIndex = 0u; TypeIndex < NumMaterialTextureParameterTypes; ++TypeIndex)
253   Если (UniformTextureParameters[TypeIndex].Num() != 0)
255     Возвращает false
259 Возвращает UniformNumericParameters.Num() == 0 && UniformPreshaders.Num() == 0 && UniformExternalTextureParameters.Num() == 0 && UniformTextureCollectionParameters.Num() == 0 && VTStacks.Num() == 0 && MaterialCacheTagStacks.Num() == 0 && ParameterCollections.Num() == 0
```

<a id="sym-1338356"></a>

## FUniformExpressionSet::operator ==

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 268 · function

```
bool FUniformExpressionSet::operator ==(const FUniformExpressionSet & ReferenceSet) const
```

AST · строки 268–363

```
270 Цикл — for (uint32 TypeIndex = 0u; TypeIndex < NumMaterialTextureParameterTypes; ++TypeIndex)
272   Если (UniformTextureParameters[TypeIndex].Num() != ReferenceSet.UniformTextureParameters[TypeIndex].Num())
274     Возвращает false
278 Если (UniformNumericParameters.Num() != ReferenceSet.UniformNumericParameters.Num() || UniformPreshaders.Num() != ReferenceSet.UniformPreshaders.Num() || UniformExternalTextureParameters.Num() != ReferenceSet.UniformExternalTextureParameters.Num() || UniformTextureCollectionParameters.Num() != ReferenceSet.UniformTextureCollectionParameters.Num() || VTStacks.Num() != ReferenceSet.VTStacks.Num() || MaterialCacheTagStacks.Num() != ReferenceSet.MaterialCacheTagStacks.Num() || ParameterCollections.Num() != ReferenceSet.ParameterCollections.Num())
286   Возвращает false
289 Цикл — for (int32 i = 0; i < UniformNumericParameters.Num(); i++)
291   Если (UniformNumericParameters[i] != ReferenceSet.UniformNumericParameters[i])
293     Возвращает false
297 Цикл — for (int32 i = 0; i < UniformPreshaders.Num(); i++)
299   Если (UniformPreshaders[i] != ReferenceSet.UniformPreshaders[i])
301     Возвращает false
305 Цикл — for (uint32 TypeIndex = 0u; TypeIndex < NumMaterialTextureParameterTypes; ++TypeIndex)
307   Цикл — for (int32 i = 0; i < UniformTextureParameters[TypeIndex].Num(); i++)
309     Если (UniformTextureParameters[TypeIndex][i] != ReferenceSet.UniformTextureParameters[TypeIndex][i])
311       Возвращает false
316 Цикл — for (int32 i = 0; i < UniformExternalTextureParameters.Num(); i++)
318   Если (UniformExternalTextureParameters[i] != ReferenceSet.UniformExternalTextureParameters[i])
320     Возвращает false
325 Цикл — for (int32 i = 0; i < UniformTextureCollectionParameters.Num(); i++)
327   Если (UniformTextureCollectionParameters[i] != ReferenceSet.UniformTextureCollectionParameters[i])
329     Возвращает false
333 Цикл — for (int32 i = 0; i < VTStacks.Num(); i++)
335   Если (VTStacks[i] != ReferenceSet.VTStacks[i])
337     Возвращает false
341 Цикл — for (int32 i = 0; i < MaterialCacheTagStacks.Num(); i++)
343   Если (MaterialCacheTagStacks[i] != ReferenceSet.MaterialCacheTagStacks[i])
345     Возвращает false
349 Цикл — for (int32 i = 0; i < ParameterCollections.Num(); i++)
351   Если (ParameterCollections[i] != ReferenceSet.ParameterCollections[i])
353     Возвращает false
357 Если (UniformPreshaderData != ReferenceSet.UniformPreshaderData)
359   Возвращает false
362 Возвращает true
```

<a id="sym-1338357"></a>

## FUniformExpressionSet::GetSummaryString

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 365 · function

```
FString FUniformExpressionSet::GetSummaryString() const
```

AST · строки 365–382

```
367 Возвращает FString::Printf(TEXT("(%u preshaders, %u 2d tex, %u cube tex, %u 2darray tex, %u cubearray tex, %u 3d tex, %u virtual tex, %u sparse volume tex, %u external tex, %u tex collections, %u VT stacks, %u material cache tag stacks, %u collections)"), UniformPreshaders.Num(), UniformTextureParameters[(uint32)EMaterialTextureParameterType::Standard2D].Num(), UniformTextureParameters[(uint32)EMaterialTextureParameterType::Cube].Num(), UniformTextureParameters[(uint32)EMaterialTextureParameterType::Array2D].Num(), UniformTextureParameters[(uint32)EMaterialTextureParameterType::ArrayCube].Num(), UniformTextureParameters[(uint32)EMaterialTextureParameterType::Volume].Num(), UniformTextureParameters[(uint32)EMaterialTextureParameterType::Virtual].Num(), UniformTextureParameters[(uint32)EMaterialTextureParameterType::SparseVolume].Num(), UniformExternalTextureParameters.Num(), UniformTextureCollectionParameters.Num(), VTStacks.Num(), MaterialCacheTagStacks.Num(), ParameterCollections.Num() )
```

<a id="sym-1338358"></a>

## FUniformExpressionSet::SetParameterCollections

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 384 · function

```
void FUniformExpressionSet::SetParameterCollections(TConstArrayView<const UMaterialParameterCollection * > InCollections)
```

AST · строки 384–392

```
386 Вызывает ParameterCollections.Empty(InCollections.Num())
388 Цикл — for (int32 CollectionIndex = 0; CollectionIndex < InCollections.Num(); CollectionIndex++)
390   Вызывает ParameterCollections.Add(InCollections[CollectionIndex]->StateId)
```

<a id="sym-1338359"></a>

## CountTextureCollectionParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 395 · function

```
uint32 CountTextureCollectionParameterInfo(const TMemoryImageArray<FMaterialTextureCollectionParameterInfo> & ParameterCollection,EShaderFrequencyMask ShaderFrequencyMask)
```

AST · строки 395–412

```
397 Объявляет — uint32 NumElements = 0;
398 Перебор — for (const FMaterialTextureCollectionParameterInfo& ParameterCollectionMember : ParameterCollection)
400   Если (!ParameterCollectionMember.bIsVirtualCollection)
402     Переходит к следующей итерации — continue;
405   Если (!!(ParameterCollectionMember.ShaderFrequencyMask & ShaderFrequencyMask))
407     Операция — ++NumElements
411 Возвращает NumElements
```

<a id="sym-1338360"></a>

## CountIndividualMembersSimple

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 415 · function

```
uint32 CountIndividualMembersSimple(const TMemoryImageArray<TMemberType> & ParameterCollection,EShaderFrequencyMask ShaderFrequencyMask)
```

AST · строки 415–427

```
417 Объявляет — uint32 NumElements = 0;
418 Перебор — for (const TMemberType& ParameterCollectionMember : ParameterCollection)
420   Если (!!(ParameterCollectionMember.ShaderFrequencyMask & ShaderFrequencyMask))
422     Операция — ++NumElements
426 Возвращает NumElements
```

<a id="sym-1338361"></a>

## AddCopySegment

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 429 · function

```
void AddCopySegment(TArray<FCompactionMetaDataSegment> & CopySegments,const FShaderParametersMetadata::FMember & SrcMember,const FShaderParametersMetadata::FMember & DestMember,uint32 DestMemberSize)
```

AST · строки 429–439

```
434 Объявляет — FCompactionMetaDataSegment PerFrequencyUniformMetadata;
435 Записывает в PerFrequencyUniformMetadata.SrcOffset значение SrcMember.GetOffset()
436 Записывает в PerFrequencyUniformMetadata.DestOffset значение DestMember.GetOffset()
437 Записывает в PerFrequencyUniformMetadata.SizeToCopy значение DestMemberSize
438 Вызывает CopySegments.Add(PerFrequencyUniformMetadata)
```

<a id="sym-1338362"></a>

## CreateCompactShaderParametersMetadata

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 441 · function

```
FShaderParametersMetadata * CreateCompactShaderParametersMetadata(FCompactUniformExpressionSet * CompactUniformExpressions,const TCHAR * UniformBufferLayoutInitializerName,const TCHAR * LayoutName,const TCHAR * StructTypeName,const TCHAR * ShaderVariableName,const TArray<FShaderParametersMetadata::FMember> & MembersVS,uint32 StructSize,const TArray<FCompactionMetaDataSegment> & CopySegments)
```

AST · строки 441–508

```
446 Если (CompactUniformExpressions == nullptr)
448   Возвращает nullptr
451 Записывает в CompactUniformExpressions->UniformBufferLayoutInitializer значение FRHIUniformBufferLayoutInitializer(UniformBufferLayoutInitializerName)
453 Объявляет — FShaderParametersMetadata::EUsageFlags UsageFlags = FShaderParametersMetadata::EUsageFlags::None;
454 Вызывает EnumAddFlags(UsageFlags, FShaderParametersMetadata::EUsageFlags::BindlessAccessible)
456 Объявляет — FShaderParametersMetadata* NewUniformBufferStruct = new FShaderParametersMetadata( FShaderParametersMetadata::EUseCase::DataDrivenUniformBuffer, EUniformBufferBindingFlags::Shader, LayoutName, StructTypeName, ShaderVariableName, nullptr, UE_LOG_SOURCE_FILE(__FILE__), __LINE__, StructSize, MembersVS, false, &CompactUniformExpressions->UniformBufferLayoutInitializer, UsageFlags);
472 Вызывает Algo::SortBy(CopySegments, &FCompactionMetaDataSegment::SrcOffset)
476 Объявляет — FCompactionMetaDataSegment* FinalCompactionMetaData = &CompactUniformExpressions->CompactionSegments.AddZeroed_GetRef();
477 Перебор — for (const FCompactionMetaDataSegment& CopySegment : CopySegments)
479   Если (FinalCompactionMetaData->SizeToCopy != 0)
481     Объявляет — uint64 ExpectedSrcOffset = FinalCompactionMetaData->SrcOffset + FinalCompactionMetaData->SizeToCopy;
483     Если (ExpectedSrcOffset == CopySegment.SrcOffset)
487       Вызывает check(CopySegment.DestOffset == FinalCompactionMetaData->DestOffset + FinalCompactionMetaData->SizeToCopy)
488       Обновляет FinalCompactionMetaData->SizeToCopy операцией += с CopySegment.SizeToCopy
490     Иначе
493       Записывает в FinalCompactionMetaData значение &CompactUniformExpressions->CompactionSegments.AddZeroed_GetRef()
498   Если (FinalCompactionMetaData->SizeToCopy == 0)
500     Записывает в FinalCompactionMetaData->SizeToCopy значение CopySegment.SizeToCopy
501     Записывает в FinalCompactionMetaData->SrcOffset значение CopySegment.SrcOffset
502     Записывает в FinalCompactionMetaData->DestOffset значение CopySegment.DestOffset
506 Возвращает NewUniformBufferStruct
```

<a id="sym-1338363"></a>

## IsNumericMember

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 510 · function

```
bool IsNumericMember(const FShaderParametersMetadata::FMember & Member)
```

AST · строки 510–522

```
512 Выбор ветви — switch (Member.GetBaseType())
514   Ветка UBMT_INT32
515   Ветка UBMT_UINT32
516   Ветка UBMT_FLOAT32
517     Возвращает true
518   Ветка default
519     Возвращает false
```

<a id="sym-1338364"></a>

## FUniformExpressionSet::CreateBufferStructs

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 524 · function

```
TArray<FShaderParametersMetadata * > FUniformExpressionSet::CreateBufferStructs(EShaderPrecisionModifier::Type ParameterPrecision)
```

AST с фрагментами · строки 524–1017

```
527 Объявляет — TArray<FShaderParametersMetadata::FMember> Members;
528 Объявляет — uint32 NextMemberOffset = 0;
530 Объявляет — TArray<FShaderParametersMetadata::FMember> MembersVS;
531 Объявляет — uint32 NextMemberOffsetVS = 0;
533 Объявляет — TArray<FCompactionMetaDataSegment> CopySegments;
535 Объявляет — EShaderFrequencyMask ShaderFrequencyMaskVS = 1;
537 Объявляет — bool bAllowNumericsInCompactVS = true;
539 Объявляет — FCompactUniformExpressionSet* CompactUniformsVS = GetCompactUniformsVS();
540 Объявляет — bool bAddVSMembers = (CompactUniformsVS != nullptr);
542 Объявляет — auto ExecuteAddToMembersVS = [&Members, &MembersVS, &bAllowNumericsInCompactVS, &NextMemberOffsetVS, &NextMemberOffset, &CopySegments, bAddVSMembers] (uint32 DestNumMembers, uint32 DestCPUSize) { if (!bAddVSMembers) { return; } const FShaderParametersMetadata::FMember& SrcMember = Members.Last(); if (!bAllowNumericsInCompactVS) { check(!IsNumericMember(SrcMember)); } new(MembersVS) FShaderParametersMetadata::FMember(SrcMember.GetName(), SrcMember.GetShaderType(), SrcMember.GetFileLine(), NextMemberOffsetVS, SrcMember.GetBaseType(), SrcMember.GetPrecision(), SrcMember.GetNumRows(), SrcMember.GetNumColumns(), DestNumMembers, SrcMember.GetStructMetadata()); NextMemberOffsetVS += DestCPUSize; uint32 SrcSize = NextMemberOffset - SrcMember.GetOffset(); check(DestCPUSize <= SrcSize); AddCopySegment(CopySegments, SrcMember, MembersVS.Last(), DestCPUSize); };
568 Объявляет — auto TryAddToMembersVS = [&Members, &MembersVS, &NextMemberOffsetVS, &NextMemberOffset, ShaderFrequencyMaskVS, &ExecuteAddToMembersVS] <class TMemberType> (const TMemoryImageArray<TMemberType>& Container) { uint32 NumMembers = CountIndividualMembersSimple(Container, ShaderFrequencyMaskVS); if (NumMembers > 0) { uint32 SrcSize = NextMemberOffset - Members.Last().GetOffset(); ExecuteAddToMembersVS(Members.Last().GetNumElements(), SrcSize); } };
581 Если (!UniformTextureCollectionParameters.IsEmpty())
583   Объявляет — uint32 BindlessCollectionCount = 0;
584   Объявляет — uint32 VirtualCollectionCount = 0;
585   Вызывает CountTextureCollections(BindlessCollectionCount, VirtualCollectionCount)
588   Если (VirtualCollectionCount)
590     Операция — static_assert(sizeof(FUintVector4) * UE::HLSL::IndirectVirtualTextureUniformDWord4Count == sizeof(UE::HLSL::FIndirectVirtualTextureUniform), "Unexpected size");
591     Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("TextureCollectionPackedUniforms"), TEXT("FIndirectVirtualTextureUniform"), __LINE__, NextMemberOffset, UBMT_UINT32, EShaderPrecisionModifier::Float, 1, 4, UE::HLSL::IndirectVirtualTextureUniformDWord4Count * VirtualCollectionCount, NULL)
592     Обновляет NextMemberOffset операцией += с sizeof(UE::HLSL::FIndirectVirtualTextureUniform) * VirtualCollectionCount
594     Объявляет — uint32 NumMembers = CountTextureCollectionParameterInfo(UniformTextureCollectionParameters, ShaderFrequencyMaskVS);
595     Если (NumMembers > 0)
597       Объявляет — uint32 SrcSize = NextMemberOffset - Members.Last().GetOffset();
598       Вызывает ExecuteAddToMembersVS(Members.Last().GetNumElements(), SrcSize)
603 Если (VTStacks.Num())
606   Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("VTPackedPageTableUniform"),TEXT(""),__LINE__,NextMemberOffset, UBMT_UINT32, EShaderPrecisionModifier::Float, 1, 4, VTStacks.Num() * 2, NULL)
607   Обновляет NextMemberOffset операцией += с VTStacks.Num() * sizeof(FUintVector4) * 2
608   Вызывает TryAddToMembersVS(VTStacks)
611 Если (MaterialCacheTagStacks.Num())
613   Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("MaterialCacheTagPageTableUniform"),TEXT(""), __LINE__, NextMemberOffset, UBMT_UINT32, EShaderPrecisionModifier::Float, 1, 4, MaterialCacheTagStacks.Num(), NULL)
614   Обновляет NextMemberOffset операцией += с MaterialCacheTagStacks.Num() * sizeof(FUintVector4)
615   Вызывает TryAddToMembersVS(MaterialCacheTagStacks)
618 Объявляет — const int32 NumVirtualTextures = UniformTextureParameters[(uint32)EMaterialTextureParameterType::Virtual].Num();
619 Если (NumVirtualTextures > 0)
622   Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("VTPackedUniform"), TEXT(""),__LINE__,NextMemberOffset, UBMT_UINT32, EShaderPrecisionModifier::Float, 1, 4, NumVirtualTextures, NULL)
623   Обновляет NextMemberOffset операцией += с NumVirtualTextures * sizeof(FUintVector4)
624   Вызывает TryAddToMembersVS(UniformTextureParameters[(uint32)EMaterialTextureParameterType::Virtual])
627 Объявляет — const int32 NumSparseVolumeTextures = UniformTextureParameters[(uint32)EMaterialTextureParameterType::SparseVolume].Num();
628 Если (NumSparseVolumeTextures > 0)
631   Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("SVTPackedUniform"), TEXT(""), __LINE__, NextMemberOffset, UBMT_UINT32, EShaderPrecisionModifier::Float, 1, 4, NumSparseVolumeTextures * 2, NULL)
632   Обновляет NextMemberOffset операцией += с NumSparseVolumeTextures * sizeof(FUintVector4) * 2
633   Вызывает TryAddToMembersVS(UniformTextureParameters[(uint32)EMaterialTextureParameterType::SparseVolume])
636 Если (UniformPreshaderBufferSize > 0u)
642   Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("PreshaderBuffer"), TEXT(""), __LINE__, NextMemberOffset, UBMT_FLOAT32, ParameterPrecision, 1, 4, UniformPreshaderBufferSize, NULL)
644   Обновляет NextMemberOffset операцией += с UniformPreshaderBufferSize * sizeof(FVector4f)
645   Если (CompactUniformsVS && CompactUniformsVS->UniformPreshaderBufferSize > 0)
647     Вызывает ExecuteAddToMembersVS(CompactUniformsVS->UniformPreshaderBufferSize, CompactUniformsVS->UniformPreshaderBufferSize * sizeof(FVector4f))
651 Записывает в bAllowNumericsInCompactVS значение false
653 Вызывает check((NextMemberOffset % (2 * SHADER_PARAMETER_POINTER_ALIGNMENT)) == 0)
654 Вызывает check((NextMemberOffsetVS % (2 * SHADER_PARAMETER_POINTER_ALIGNMENT)) == 0)
656 Объявляет — const uint32 MaxUniformExpressions = 128;
658 Объявляет — static FString Texture2DNames[MaxUniformExpressions];
659 Объявляет — static FString Texture2DSamplerNames[MaxUniformExpressions];
660 Объявляет — static FString TextureCubeNames[MaxUniformExpressions];
661 Объявляет — static FString TextureCubeSamplerNames[MaxUniformExpressions];
662 Объявляет — static FString Texture2DArrayNames[MaxUniformExpressions];
663 Объявляет — static FString Texture2DArraySamplerNames[MaxUniformExpressions];
664 Объявляет — static FString TextureCubeArrayNames[MaxUniformExpressions];
665 Объявляет — static FString TextureCubeArraySamplerNames[MaxUniformExpressions];
666 Объявляет — static FString VolumeTextureNames[MaxUniformExpressions];
667 Объявляет — static FString VolumeTextureSamplerNames[MaxUniformExpressions];
668 Объявляет — static FString ExternalTextureNames[MaxUniformExpressions];
669 Объявляет — static FString TextureCollectionNames[MaxUniformExpressions];
670 Объявляет — static FString TextureCollectionPhysicalNames[MaxUniformExpressions];
671 Объявляет — static FString TextureCollectionSamplerNames[MaxUniformExpressions];
672 Объявляет — static FString TextureCollectionPageTableNames[MaxUniformExpressions];
673 Объявляет — static FString MediaTextureSamplerNames[MaxUniformExpressions];
674 Объявляет — static FString VirtualTexturePageTableNames0[MaxUniformExpressions];
675 Объявляет — static FString VirtualTexturePageTableNames1[MaxUniformExpressions];
676 Объявляет — static FString VirtualTexturePageTableIndirectionNames[MaxUniformExpressions];
677 Объявляет — static FString VirtualTexturePhysicalNames[MaxUniformExpressions];
678 Объявляет — static FString VirtualTexturePhysicalSamplerNames[MaxUniformExpressions];
679 Объявляет — static FString SparseVolumeTexturePageTableNames[MaxUniformExpressions];
680 Объявляет — static FString SparseVolumeTexturePhysicalANames[MaxUniformExpressions];
681 Объявляет — static FString SparseVolumeTexturePhysicalBNames[MaxUniformExpressions];
682 Объявляет — static FString SparseVolumeTexturePhysicalSamplerNames[MaxUniformExpressions];
684 Объявляет — static FString MaterialCacheTagBuffer[MaxUniformExpressions];
685 Объявляет — static FString MaterialCacheTagPageTableNames0[MaxUniformExpressions];
686 Объявляет — static FString MaterialCacheTagPhysicalNames[MaxUniformExpressions];
687 Объявляет — static FString MaterialCacheTagPhysicalSamplerNames[MaxUniformExpressions];
689 Объявляет — static bool bInitializedTextureNames = false;
690 Если (!bInitializedTextureNames)
692   Записывает в bInitializedTextureNames значение true
693   Цикл — for (int32 i = 0; i < MaxUniformExpressions; ++i)
695     Записывает в Texture2DNames[i] значение FString::Printf(TEXT("Texture2D_%d"), i)
696     Записывает в Texture2DSamplerNames[i] значение FString::Printf(TEXT("Texture2D_%dSampler"), i)
697     Записывает в TextureCubeNames[i] значение FString::Printf(TEXT("TextureCube_%d"), i)
698     Записывает в TextureCubeSamplerNames[i] значение FString::Printf(TEXT("TextureCube_%dSampler"), i)
699     Записывает в Texture2DArrayNames[i] значение FString::Printf(TEXT("Texture2DArray_%d"), i)
700     Записывает в Texture2DArraySamplerNames[i] значение FString::Printf(TEXT("Texture2DArray_%dSampler"), i)
701     Записывает в TextureCubeArrayNames[i] значение FString::Printf(TEXT("TextureCubeArray_%d"), i)
702     Записывает в TextureCubeArraySamplerNames[i] значение FString::Printf(TEXT("TextureCubeArray_%dSampler"), i)
703     Записывает в VolumeTextureNames[i] значение FString::Printf(TEXT("VolumeTexture_%d"), i)
704     Записывает в VolumeTextureSamplerNames[i] значение FString::Printf(TEXT("VolumeTexture_%dSampler"), i)
705     Записывает в ExternalTextureNames[i] значение FString::Printf(TEXT("ExternalTexture_%d"), i)
706     Записывает в TextureCollectionNames[i] значение FString::Printf(TEXT("TextureCollection_%d"), i)
707     Записывает в TextureCollectionPhysicalNames[i] значение FString::Printf(TEXT("TextureCollectionPhysical_%d"), i)
708     Записывает в TextureCollectionSamplerNames[i] значение FString::Printf(TEXT("TextureCollectionSampler_%d"), i)
709     Записывает в TextureCollectionPageTableNames[i] значение FString::Printf(TEXT("TextureCollectionPageTable_%d"), i)
710     Записывает в MediaTextureSamplerNames[i] значение FString::Printf(TEXT("ExternalTexture_%dSampler"), i)
711     Записывает в VirtualTexturePageTableNames0[i] значение FString::Printf(TEXT("VirtualTexturePageTable0_%d"), i)
712     Записывает в VirtualTexturePageTableNames1[i] значение FString::Printf(TEXT("VirtualTexturePageTable1_%d"), i)
713     Записывает в VirtualTexturePageTableIndirectionNames[i] значение FString::Printf(TEXT("VirtualTexturePageTableIndirection_%d"), i)
714     Записывает в VirtualTexturePhysicalNames[i] значение FString::Printf(TEXT("VirtualTexturePhysical_%d"), i)
715     Записывает в VirtualTexturePhysicalSamplerNames[i] значение FString::Printf(TEXT("VirtualTexturePhysical_%dSampler"), i)
716     Записывает в SparseVolumeTexturePageTableNames[i] значение FString::Printf(TEXT("SparseVolumeTexturePageTable_%d"), i)
717     Записывает в SparseVolumeTexturePhysicalANames[i] значение FString::Printf(TEXT("SparseVolumeTexturePhysicalA_%d"), i)
718     Записывает в SparseVolumeTexturePhysicalBNames[i] значение FString::Printf(TEXT("SparseVolumeTexturePhysicalB_%d"), i)
719     Записывает в SparseVolumeTexturePhysicalSamplerNames[i] значение FString::Printf(TEXT("SparseVolumeTexturePhysical_%dSampler"), i)
721     Записывает в MaterialCacheTagBuffer[i] значение FString::Printf(TEXT("MaterialCacheTagBuffer_%d"), i)
722     Записывает в MaterialCacheTagPageTableNames0[i] значение FString::Printf(TEXT("MaterialCacheTagPageTable0_%d"), i)
723     Записывает в MaterialCacheTagPhysicalNames[i] значение FString::Printf(TEXT("MaterialCacheTagPhysical_%d"), i)
724     Записывает в MaterialCacheTagPhysicalSamplerNames[i] значение FString::Printf(TEXT("MaterialCacheTagPhysical_%dSampler"), i)
728 Цикл — for (uint32 TypeIndex = 0u; TypeIndex < NumMaterialTextureParameterTypes; ++TypeIndex)
730   Вызывает check(UniformTextureParameters[TypeIndex].Num() <= MaxUniformExpressions)
732 Вызывает check(VTStacks.Num() <= MaxUniformExpressions)
733 Вызывает check(MaterialCacheTagStacks.Num() <= MaxUniformExpressions)
735 Объявляет — auto AddMemberIfNeeded = [&Members, &MembersVS, &NextMemberOffsetVS, &NextMemberOffset, ShaderFrequencyMaskVS, &ExecuteAddToMembersVS] (EShaderFrequencyMask ShaderFrequencyMask) { if (!!(ShaderFrequencyMask & ShaderFrequencyMaskVS)) { check(Members.Last().GetNumElements() == 0); ExecuteAddToMembersVS(Members.Last().GetNumElements(), NextMemberOffset - Members.Last().GetOffset()); } };
746 Объявляет — auto AddTextureMember = [this, &Members, &MembersVS, &NextMemberOffsetVS, ShaderFrequencyMaskVS, &AddMemberIfNeeded] (int32 i, EMaterialTextureParameterType MaterialTextureParameterType) { const FMaterialTextureParameterInfo& MaterialTextureParameterInfo = UniformTextureParameters[(uint32)MaterialTextureParameterType][i]; AddMemberIfNeeded(MaterialTextureParameterInfo.ShaderFrequencyMask); };
753 Цикл — for (int32 i = 0; i < UniformTextureParameters[(uint32)EMaterialTextureParameterType::Standard2D].Num(); ++i)
755   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
756   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
757   Операция — new(Members) FShaderParametersMetadata::FMember(*Texture2DNames[i],TEXT("Texture2D"),__LINE__,NextMemberOffset,UBMT_TEXTURE,EShaderPrecisionModifier::Float,1,1,0,NULL)
758   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
759   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Standard2D)
760   Операция — new(Members) FShaderParametersMetadata::FMember(*Texture2DSamplerNames[i],TEXT("SamplerState"),__LINE__,NextMemberOffset,UBMT_SAMPLER,EShaderPrecisionModifier::Float,1,1,0,NULL)
761   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
762   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Standard2D)
765 Цикл — for (int32 i = 0; i < UniformTextureParameters[(uint32)EMaterialTextureParameterType::Cube].Num(); ++i)
767   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
768   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
769   Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCubeNames[i],TEXT("TextureCube"),__LINE__,NextMemberOffset,UBMT_TEXTURE,EShaderPrecisionModifier::Float,1,1,0,NULL)
770   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
771   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Cube)
772   Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCubeSamplerNames[i],TEXT("SamplerState"),__LINE__,NextMemberOffset,UBMT_SAMPLER,EShaderPrecisionModifier::Float,1,1,0,NULL)
773   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
774   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Cube)
777 Цикл — for (int32 i = 0; i < UniformTextureParameters[(uint32)EMaterialTextureParameterType::Array2D].Num(); ++i)
779   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
780   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
781   Операция — new(Members) FShaderParametersMetadata::FMember(*Texture2DArrayNames[i], TEXT("Texture2DArray"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
782   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
783   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Array2D)
784   Операция — new(Members) FShaderParametersMetadata::FMember(*Texture2DArraySamplerNames[i], TEXT("SamplerState"), __LINE__, NextMemberOffset, UBMT_SAMPLER, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
785   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
786   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Array2D)
789 Цикл — for (int32 i = 0; i < UniformTextureParameters[(uint32)EMaterialTextureParameterType::ArrayCube].Num(); ++i)
791   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
792   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
793   Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCubeArrayNames[i], TEXT("TextureCubeArray"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
794   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
795   Вызывает AddTextureMember(i, EMaterialTextureParameterType::ArrayCube)
796   Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCubeArraySamplerNames[i], TEXT("SamplerState"), __LINE__, NextMemberOffset, UBMT_SAMPLER, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
797   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
798   Вызывает AddTextureMember(i, EMaterialTextureParameterType::ArrayCube)
801 Цикл — for (int32 i = 0; i < UniformTextureParameters[(uint32)EMaterialTextureParameterType::Volume].Num(); ++i)
803   Объявляет — const FMaterialTextureParameterInfo& Parameter = UniformTextureParameters[(uint32)EMaterialTextureParameterType::Volume][i];
805   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
806   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
807   Операция — new(Members) FShaderParametersMetadata::FMember(*VolumeTextureNames[i], TEXT("Texture3D"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
808   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
809   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Volume)
810   Операция — new(Members) FShaderParametersMetadata::FMember(*VolumeTextureSamplerNames[i], TEXT("SamplerState"), __LINE__, NextMemberOffset, UBMT_SAMPLER, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
811   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
812   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Volume)
815 Цикл — for (int32 i = 0; i < UniformTextureParameters[(uint32)EMaterialTextureParameterType::SparseVolume].Num(); ++i)
817   Объявляет — const FMaterialTextureParameterInfo& Parameter = UniformTextureParameters[(uint32)EMaterialTextureParameterType::SparseVolume][i];
820   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
821   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
822   Операция — new(Members) FShaderParametersMetadata::FMember(*SparseVolumeTexturePageTableNames[i], TEXT("Texture3D<uint>"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
823   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
824   Вызывает AddTextureMember(i, EMaterialTextureParameterType::SparseVolume)
827   Вызывает check((NextMemberOffset% SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
828   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
829   Операция — new(Members) FShaderParametersMetadata::FMember(*SparseVolumeTexturePhysicalANames[i], TEXT("Texture3D"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
830   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
831   Вызывает AddTextureMember(i, EMaterialTextureParameterType::SparseVolume)
834   Вызывает check((NextMemberOffset% SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
835   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
836   Операция — new(Members) FShaderParametersMetadata::FMember(*SparseVolumeTexturePhysicalBNames[i], TEXT("Texture3D"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
837   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
838   Вызывает AddTextureMember(i, EMaterialTextureParameterType::SparseVolume)
841   Вызывает check((NextMemberOffset% SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
842   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
843   Операция — new(Members) FShaderParametersMetadata::FMember(*SparseVolumeTexturePhysicalSamplerNames[i], TEXT("SamplerState"), __LINE__, NextMemberOffset, UBMT_SAMPLER, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
844   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
845   Вызывает AddTextureMember(i, EMaterialTextureParameterType::SparseVolume)
848 Цикл — for (int32 i = 0; i < UniformExternalTextureParameters.Num(); ++i)
850   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
851   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
852   Операция — new(Members) FShaderParametersMetadata::FMember(*ExternalTextureNames[i], TEXT("TextureExternal"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
853   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
854   Вызывает AddMemberIfNeeded(UniformExternalTextureParameters[i].ShaderFrequencyMask)
856   Операция — new(Members) FShaderParametersMetadata::FMember(*MediaTextureSamplerNames[i], TEXT("SamplerState"), __LINE__, NextMemberOffset, UBMT_SAMPLER, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
857   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
858   Вызывает AddMemberIfNeeded(UniformExternalTextureParameters[i].ShaderFrequencyMask)
861 Цикл — for (int32 i = 0; i < UniformTextureCollectionParameters.Num(); ++i)
863   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
864   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
867   Если (!UniformTextureCollectionParameters[i].bIsVirtualCollection)
869     Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCollectionNames[i], TEXT("FResourceCollection"), __LINE__, NextMemberOffset, UBMT_RESOURCE_COLLECTION, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
870     Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
871     Вызывает AddMemberIfNeeded(UniformTextureCollectionParameters[i].ShaderFrequencyMask)
873   Иначе
875     Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCollectionNames[i], TEXT("FIndirectVirtualTexture"), __LINE__, NextMemberOffset, UBMT_SRV, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
876     Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
877     Вызывает AddMemberIfNeeded(UniformTextureCollectionParameters[i].ShaderFrequencyMask)
879     Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCollectionPageTableNames[i], TEXT("Texture2D<uint4>"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
880     Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
881     Вызывает AddMemberIfNeeded(UniformTextureCollectionParameters[i].ShaderFrequencyMask)
883     Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCollectionPhysicalNames[i], TEXT("Texture2D"), __LINE__, NextMemberOffset, UBMT_SRV, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
884     Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
885     Вызывает AddMemberIfNeeded(UniformTextureCollectionParameters[i].ShaderFrequencyMask)
887     Операция — new(Members) FShaderParametersMetadata::FMember(*TextureCollectionSamplerNames[i], TEXT("SamplerState"), __LINE__, NextMemberOffset, UBMT_SAMPLER, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
888     Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
889     Вызывает AddMemberIfNeeded(UniformTextureCollectionParameters[i].ShaderFrequencyMask)
893 Цикл — for (int32 i = 0; i < VTStacks.Num(); ++i)
895   Объявляет — const FMaterialVirtualTextureStack& Stack = VTStacks[i];
896   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
897   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
898   Операция — new(Members) FShaderParametersMetadata::FMember(*VirtualTexturePageTableNames0[i], TEXT("Texture2D<uint4>"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
899   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
900   Вызывает AddMemberIfNeeded(Stack.ShaderFrequencyMask)
901   Если (Stack.GetNumLayers() > 4u)
903     Операция — new(Members) FShaderParametersMetadata::FMember(*VirtualTexturePageTableNames1[i], TEXT("Texture2D<uint4>"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
904     Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
905     Вызывает AddMemberIfNeeded(Stack.ShaderFrequencyMask)
907   Операция — new(Members) FShaderParametersMetadata::FMember(*VirtualTexturePageTableIndirectionNames[i], TEXT("Texture2D<uint>"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
908   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
909   Вызывает AddMemberIfNeeded(Stack.ShaderFrequencyMask)
912 Цикл — for (int32 TagIndex = 0; TagIndex < MaterialCacheTagStacks.Num(); ++TagIndex)
914   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
915   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
917   Операция — new(Members) FShaderParametersMetadata::FMember(*MaterialCacheTagBuffer[TagIndex], TEXT("StructuredBuffer<FMaterialCacheTagEntry>"), __LINE__, NextMemberOffset, UBMT_SRV, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
918   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
919   Вызывает AddMemberIfNeeded(MaterialCacheTagStacks[TagIndex].ShaderFrequencyMask)
921   Операция — new(Members) FShaderParametersMetadata::FMember(*MaterialCacheTagPageTableNames0[TagIndex], TEXT("Texture2D<uint4>"), __LINE__, NextMemberOffset, UBMT_TEXTURE, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
922   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
923   Вызывает AddMemberIfNeeded(MaterialCacheTagStacks[TagIndex].ShaderFrequencyMask)
925   Цикл — for (int32 LayerIndex = 0; LayerIndex < MaterialCacheMaxRuntimeLayers; LayerIndex++)
927     Операция — new(Members) FShaderParametersMetadata::FMember(*MaterialCacheTagPhysicalNames[TagIndex * MaterialCacheMaxRuntimeLayers + LayerIndex], TEXT("Texture2D"), __LINE__, NextMemberOffset, UBMT_SRV, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
928     Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
929     Вызывает AddMemberIfNeeded(MaterialCacheTagStacks[TagIndex].ShaderFrequencyMask)
933 Цикл — for (int32 i = 0; i < UniformTextureParameters[(uint32)EMaterialTextureParameterType::Virtual].Num(); ++i)
935   Вызывает check((NextMemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
936   Вызывает check((NextMemberOffsetVS % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
939   Операция — new(Members) FShaderParametersMetadata::FMember(*VirtualTexturePhysicalNames[i], TEXT("Texture2D"), __LINE__, NextMemberOffset, UBMT_SRV, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
940   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
941   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Virtual)
942   Операция — new(Members) FShaderParametersMetadata::FMember(*VirtualTexturePhysicalSamplerNames[i], TEXT("SamplerState"), __LINE__, NextMemberOffset, UBMT_SAMPLER, EShaderPrecisionModifier::Float, 1, 1, 0, NULL)
943   Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
944   Вызывает AddTextureMember(i, EMaterialTextureParameterType::Virtual)
948 Объявляет — bool bRequiresWorldGroupSettingsSamplers = false;
949 Перебор — for (const FShaderParametersMetadata::FMember& MemberVS : MembersVS)
951   Если (!IsNumericMember(MemberVS))
953     Записывает в bRequiresWorldGroupSettingsSamplers значение true
954     Выходит из ближайшего цикла или switch — break;
958 Объявляет — EShaderFrequencyMask ShaderFrequencyMaskWorldGroupSettings = bRequiresWorldGroupSettingsSamplers ? ShaderFrequencyMaskVS : 0;
960 Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("Wrap_WorldGroupSettings"),TEXT("SamplerState"), __LINE__, NextMemberOffset,UBMT_SAMPLER,EShaderPrecisionModifier::Float,1,1,0,NULL)
961 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
962 Вызывает AddMemberIfNeeded(ShaderFrequencyMaskWorldGroupSettings)
964 Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("Clamp_WorldGroupSettings"),TEXT("SamplerState"), __LINE__, NextMemberOffset,UBMT_SAMPLER,EShaderPrecisionModifier::Float,1,1,0,NULL)
965 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
966 Вызывает AddMemberIfNeeded(ShaderFrequencyMaskWorldGroupSettings)
968 Объявляет — const uint32 StructSize = Align(NextMemberOffset, SHADER_PARAMETER_STRUCT_ALIGNMENT);
969 Объявляет — const uint32 StructSizeVS = Align(NextMemberOffsetVS, SHADER_PARAMETER_STRUCT_ALIGNMENT);
971 Записывает в UniformBufferLayoutInitializer значение FRHIUniformBufferLayoutInitializer(TEXT("Material"))
973 Объявляет — FShaderParametersMetadata::EUsageFlags UsageFlags = FShaderParametersMetadata::EUsageFlags::None;
974 Вызывает EnumAddFlags(UsageFlags, FShaderParametersMetadata::EUsageFlags::BindlessAccessible)
976 Объявляет — FShaderParametersMetadata* UniformBufferStruct = new FShaderParametersMetadata( FShaderParametersMetadata::EUseCase::DataDrivenUniformBuffer, EUniformBufferBindingFlags::Shader, TEXT("Material"), TEXT("MaterialUniforms"), TEXT("Material"), nullptr, UE_LOG_SOURCE_FILE(__FILE__), __LINE__, StructSize, Members, false, &UniformBufferLayoutInitializer, UsageFlags );
992 Объявляет — TArray<FShaderParametersMetadata*> AllUniformBufferStructs;
993 Вызывает AllUniformBufferStructs.Add(UniformBufferStruct)
995 Если (StructSizeVS > 0)
997   Вызывает check(CompactUniformsVS != nullptr)
998   Вызывает check(!MembersVS.IsEmpty())
999   Вызывает check(!CopySegments.IsEmpty())
1001   Объявляет — FShaderParametersMetadata* ShaderParametersMetadataVS = CreateCompactShaderParametersMetadata(CompactUniformsVS, TEXT("MaterialVS"), TEXT("MaterialVS"), TEXT("MaterialUniformsVS"), TEXT("MaterialVS"), MembersVS, StructSizeVS, CopySegments);
1003   Если (ShaderParametersMetadataVS)
1005     Вызывает check(CompactUniformsVS->UniformBufferLayoutInitializer.ConstantBufferSize <= UniformBufferLayoutInitializer.ConstantBufferSize)
1006     Вызывает AllUniformBufferStructs.Add(ShaderParametersMetadataVS)
1009 Иначе
1011   Вызывает check(MembersVS.IsEmpty())
1012   Вызывает check(CopySegments.IsEmpty())
1013   Вызывает CompactUniformsVSOptional.Empty()
1016 Возвращает AllUniformBufferStructs
```

<a id="sym-1338365"></a>

## FUniformExpressionSet::CreateBufferStructs::__anon881bd15b0202

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 545 · function

```
FUniformExpressionSet::CreateBufferStructs::__anon881bd15b0202(uint32 DestNumMembers, uint32 DestCPUSize)
```

Лямбда AST · строки 545–564

```
543 Захват лямбды — [&Members, &MembersVS, &bAllowNumericsInCompactVS, &NextMemberOffsetVS, &NextMemberOffset, &CopySegments, bAddVSMembers]
546 Если (!bAddVSMembers)
548   Завершает вызов без значения
551 Объявляет — const FShaderParametersMetadata::FMember& SrcMember = Members.Last();
553 Если (!bAllowNumericsInCompactVS)
555   Вызывает check(!IsNumericMember(SrcMember))
558 Операция — new(MembersVS) FShaderParametersMetadata::FMember(SrcMember.GetName(), SrcMember.GetShaderType(), SrcMember.GetFileLine(), NextMemberOffsetVS, SrcMember.GetBaseType(), SrcMember.GetPrecision(), SrcMember.GetNumRows(), SrcMember.GetNumColumns(), DestNumMembers, SrcMember.GetStructMetadata())
559 Обновляет NextMemberOffsetVS операцией += с DestCPUSize
561 Объявляет — uint32 SrcSize = NextMemberOffset - SrcMember.GetOffset();
562 Вызывает check(DestCPUSize <= SrcSize)
563 Вызывает AddCopySegment(CopySegments, SrcMember, MembersVS.Last(), DestCPUSize)
```

<a id="sym-1338366"></a>

## FUniformExpressionSet::CreateBufferStructs::__anon881bd15b0302

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 737 · function

```
FUniformExpressionSet::CreateBufferStructs::__anon881bd15b0302(EShaderFrequencyMask ShaderFrequencyMask)
```

Лямбда AST · строки 737–744

```
735 Захват лямбды — [&Members, &MembersVS, &NextMemberOffsetVS, &NextMemberOffset, ShaderFrequencyMaskVS, &ExecuteAddToMembersVS]
738 Если (!!(ShaderFrequencyMask & ShaderFrequencyMaskVS))
740   Вызывает check(Members.Last().GetNumElements() == 0)
741   Вызывает ExecuteAddToMembersVS(Members.Last().GetNumElements(), NextMemberOffset - Members.Last().GetOffset())
```

<a id="sym-1338367"></a>

## FUniformExpressionSet::CreateBufferStructs::__anon881bd15b0402

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 748 · function

```
FUniformExpressionSet::CreateBufferStructs::__anon881bd15b0402(int32 i, EMaterialTextureParameterType MaterialTextureParameterType)
```

Лямбда AST · строки 748–751

```
746 Захват лямбды — [this, &Members, &MembersVS, &NextMemberOffsetVS, ShaderFrequencyMaskVS, &AddMemberIfNeeded]
749 Объявляет — const FMaterialTextureParameterInfo& MaterialTextureParameterInfo = UniformTextureParameters[(uint32)MaterialTextureParameterType][i];
750 Вызывает AddMemberIfNeeded(MaterialTextureParameterInfo.ShaderFrequencyMask)
```

<a id="sym-1338368"></a>

## FUniformExpressionSet::GetVTStackAndLayerIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1020 · function

```
FUniformExpressionSet::FVTPackedStackAndLayerIndex FUniformExpressionSet::GetVTStackAndLayerIndex(int32 UniformExpressionIndex) const
```

AST · строки 1020–1034

```
1022 Цикл — for (int32 VTStackIndex = 0; VTStackIndex < VTStacks.Num(); ++VTStackIndex)
1024   Объявляет — const FMaterialVirtualTextureStack& VTStack = VTStacks[VTStackIndex];
1025   Объявляет — const int32 LayerIndex = VTStack.FindLayer(UniformExpressionIndex);
1026   Если (LayerIndex >= 0)
1028     Возвращает FVTPackedStackAndLayerIndex(VTStackIndex, LayerIndex)
1032 Вызывает checkNoEntry()
1033 Возвращает FVTPackedStackAndLayerIndex(0xffff, 0xffff)
```

<a id="sym-1338369"></a>

## FMaterialUniformExpression::GetNumberValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1036 · function

```
void FMaterialUniformExpression::GetNumberValue(const struct FMaterialRenderContext & Context,FLinearColor & OutValue) const
```

AST · строки 1036–1045

```
1038 Объявляет — using namespace UE::Shader;
1040 Объявляет — FPreshaderData PreshaderData;
1041 Вызывает WriteNumberOpcodes(PreshaderData)
1042 Объявляет — FPreshaderStack Stack;
1043 Объявляет — const FPreshaderValue Value = PreshaderData.Evaluate(nullptr, Context, Stack);
1044 Записывает в OutValue значение Value.AsShaderValue().AsLinearColor()
```

<a id="sym-1338370"></a>

## FUniformExpressionSet::FindOrAddTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1047 · function

```
int32 FUniformExpressionSet::FindOrAddTextureParameter(EMaterialTextureParameterType Type,const FMaterialTextureParameterInfo & Info)
```

AST · строки 1047–1058

```
1049 Цикл — for (int32 i = 0; i < UniformTextureParameters[(int32)Type].Num(); ++i)
1051   Если (UniformTextureParameters[(int32)Type][i] == Info)
1053     Возвращает i
1057 Возвращает UniformTextureParameters[(int32)Type].Add(Info)
```

<a id="sym-1338371"></a>

## FUniformExpressionSet::FindOrAddTextureCollectionParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1060 · function

```
int32 FUniformExpressionSet::FindOrAddTextureCollectionParameter(const FMaterialTextureCollectionParameterInfo & Info)
```

AST · строки 1060–1071

```
1062 Цикл — for (int32 Index = 0; Index < UniformTextureCollectionParameters.Num(); Index++)
1064   Если (UniformTextureCollectionParameters[Index] == Info)
1066     Возвращает Index
1070 Возвращает UniformTextureCollectionParameters.Add(Info)
```

<a id="sym-1338372"></a>

## FUniformExpressionSet::FindOrAddExternalTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1073 · function

```
int32 FUniformExpressionSet::FindOrAddExternalTextureParameter(const FMaterialExternalTextureParameterInfo & Info)
```

AST · строки 1073–1084

```
1075 Цикл — for (int32 i = 0; i < UniformExternalTextureParameters.Num(); ++i)
1077   Если (UniformExternalTextureParameters[i] == Info)
1079     Возвращает i
1083 Возвращает UniformExternalTextureParameters.Add(Info)
```

<a id="sym-1338373"></a>

## FUniformExpressionSet::FindOrAddNumericParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1086 · function

```
int32 FUniformExpressionSet::FindOrAddNumericParameter(EMaterialParameterType Type,const FMaterialParameterInfo & ParameterInfo,uint32 DefaultValueOffset)
```

AST · строки 1086–1103

```
1088 Цикл — for (int32 i = 0; i < UniformNumericParameters.Num(); ++i)
1090   Объявляет — const FMaterialNumericParameterInfo& Parameter = UniformNumericParameters[i];
1091   Если (Parameter.ParameterType == Type && Parameter.DefaultValueOffset == DefaultValueOffset && Parameter.ParameterInfo == ParameterInfo)
1093     Возвращает i
1097 Объявляет — const int32 Index = UniformNumericParameters.Num();
1098 Объявляет — FMaterialNumericParameterInfo& Parameter = UniformNumericParameters.AddDefaulted_GetRef();
1099 Записывает в Parameter.ParameterType значение Type
1100 Записывает в Parameter.ParameterInfo значение ParameterInfo
1101 Записывает в Parameter.DefaultValueOffset значение DefaultValueOffset
1102 Возвращает Index
```

<a id="sym-1338374"></a>

## FUniformExpressionSet::AddDefaultParameterValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1105 · function

```
uint32 FUniformExpressionSet::AddDefaultParameterValue(const UE::Shader::FValue & Value)
```

AST · строки 1105–1111

```
1107 Объявляет — const uint32 Offset = DefaultValues.Num();
1108 Объявляет — UE::Shader::FMemoryImageValue DefaultValueMemory = Value.AsMemoryImage();
1109 Вызывает DefaultValues.Append(DefaultValueMemory.Bytes, DefaultValueMemory.Size)
1110 Возвращает Offset
```

<a id="sym-1338375"></a>

## FUniformExpressionSet::AddNumericParameterEvaluation

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1113 · function

```
void FUniformExpressionSet::AddNumericParameterEvaluation(uint32 ParameterIndex,uint32 BufferOffset,uint32 ComponentCount)
```

AST · строки 1113–1123

```
1115 Вызывает check(ParameterIndex <= UINT16_MAX)
1116 Вызывает check(BufferOffset <= UINT16_MAX)
1117 Вызывает check(ComponentCount <= 4)
1118 Вызывает UniformParameterEvaluations.Add({ .ParameterIndex = (uint16)ParameterIndex, .BufferOffset = (uint16)BufferOffset, .ComponentCount = (uint16)ComponentCount })
```

<a id="sym-1338376"></a>

## FUniformExpressionSet::FixupNumericParameterEvaluations

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1125 · function

```
void FUniformExpressionSet::FixupNumericParameterEvaluations(TConstArrayView<uint16> Remap,TConstArrayView<uint8> UniformComponentCounts)
```

AST · строки 1125–1139

```
1127 Перебор — for (FMaterialUniformParameterEvaluation& Evaluation : UniformParameterEvaluations)
1130   Объявляет — uint16 ComponentCount = UniformComponentCounts.Num() ? UniformComponentCounts[Evaluation.BufferOffset] : 0;
1131   Если (ComponentCount)
1133     Записывает в Evaluation.ComponentCount значение ComponentCount
1137   Записывает в Evaluation.BufferOffset значение Remap[Evaluation.BufferOffset]
```

<a id="sym-1338377"></a>

## FUniformExpressionSet::AllocateFromUniformBuffer

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1141 · function

```
uint32 FUniformExpressionSet::AllocateFromUniformBuffer(uint32 NumOfFloat4s)
```

AST · строки 1141–1146

```
1143 Объявляет — uint32 Temp = UniformPreshaderBufferSize;
1144 Обновляет UniformPreshaderBufferSize операцией += с NumOfFloat4s
1145 Возвращает Temp
```

<a id="sym-1338378"></a>

## FUniformExpressionSet::AddVTStack

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1148 · function

```
int32 FUniformExpressionSet::AddVTStack(int32 InPreallocatedStackTextureIndex)
```

AST · строки 1148–1151

```
1150 Возвращает VTStacks.Add(FMaterialVirtualTextureStack(InPreallocatedStackTextureIndex))
```

<a id="sym-1338379"></a>

## FUniformExpressionSet::AddVTLayer

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1153 · function

```
int32 FUniformExpressionSet::AddVTLayer(int32 StackIndex,int32 TextureIndex)
```

AST · строки 1153–1158

```
1155 Объявляет — const int32 VTLayerIndex = VTStacks[StackIndex].AddLayer();
1156 Вызывает VTStacks[StackIndex].SetLayer(VTLayerIndex, TextureIndex)
1157 Возвращает VTLayerIndex
```

<a id="sym-1338380"></a>

## FUniformExpressionSet::SetVTLayer

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1160 · function

```
void FUniformExpressionSet::SetVTLayer(int32 StackIndex,int32 VTLayerIndex,int32 TextureIndex)
```

AST · строки 1160–1163

```
1162 Вызывает VTStacks[StackIndex].SetLayer(VTLayerIndex, TextureIndex)
```

<a id="sym-1338381"></a>

## FUniformExpressionSet::WriteUniformPreshaderEntry

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1165 · function

```
void FUniformExpressionSet::WriteUniformPreshaderEntry(uint32 BufferOffset,UE::Shader::EValueType EntryType,const TFunction<void (UE::Shader::FPreshaderData &)> & EntryGenerator)
```

AST · строки 1165–1177

```
1167 Объявляет — FMaterialUniformPreshaderHeader& PreshaderHeader = UniformPreshaders.AddDefaulted_GetRef();
1169 Записывает в PreshaderHeader.OpcodeOffset значение UniformPreshaderData.Num()
1171 Вызывает EntryGenerator(UniformPreshaderData)
1173 Записывает в PreshaderHeader.OpcodeSize значение UniformPreshaderData.Num() - PreshaderHeader.OpcodeOffset
1175 Записывает в PreshaderHeader.BufferOffset значение BufferOffset
1176 Записывает в PreshaderHeader.Type значение EntryType
```

<a id="sym-1338382"></a>

## FUniformExpressionSet::GetGameThreadTextureValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1179 · function

```
void FUniformExpressionSet::GetGameThreadTextureValue(EMaterialTextureParameterType Type,int32 Index,const UMaterialInterface * MaterialInterface,const FMaterial & Material,UTexture * & OutValue,bool bAllowOverride) const
```

AST · строки 1179–1196

```
1181 Вызывает check(IsInGameThread() || IsInParallelGameThread())
1182 Записывает в OutValue значение NULL
1183 Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(Type, Index);
1184 Ветка препроцессора — #if WITH_EDITOR
1185   Если (bAllowOverride)
1187     Объявляет — UTexture* OverrideTexture = Material.TransientOverrides.GetTextureOverride_GameThread(Type, Parameter);
1188     Если (OverrideTexture)
1190       Записывает в OutValue значение OverrideTexture
1191       Завершает вызов без значения
1195 Вызывает Parameter.GetGameThreadTextureValue(MaterialInterface, Material, OutValue)
```

<a id="sym-1338383"></a>

## FUniformExpressionSet::GetTextureValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1198 · function

```
void FUniformExpressionSet::GetTextureValue(EMaterialTextureParameterType Type,int32 Index,const FMaterialRenderContext & Context,const FMaterial & Material,const UTexture * & OutValue) const
```

AST · строки 1198–1213

```
1200 Вызывает check(IsInParallelRenderingThread())
1201 Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(Type, Index);
1202 Ветка препроцессора — #if WITH_EDITOR
1204   Объявляет — UTexture* OverrideTexture = Material.TransientOverrides.GetTextureOverride_RenderThread(Type, Parameter);
1205   Если (OverrideTexture)
1207     Записывает в OutValue значение OverrideTexture
1208     Завершает вызов без значения
1212 Вызывает Context.GetTextureParameterValue(Parameter.ParameterInfo, Parameter.TextureIndex , OutValue)
```

<a id="sym-1338384"></a>

## FUniformExpressionSet::GetTextureValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1215 · function

```
void FUniformExpressionSet::GetTextureValue(int32 Index,const FMaterialRenderContext & Context,const FMaterial & Material,const URuntimeVirtualTexture * & OutValue) const
```

AST · строки 1215–1228

```
1217 Вызывает check(IsInParallelRenderingThread())
1218 Объявляет — const int32 VirtualTexturesNum = GetNumTextures(EMaterialTextureParameterType::Virtual);
1219 Если (ensure(Index < VirtualTexturesNum))
1221   Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::Virtual, Index);
1222   Вызывает Context.GetTextureParameterValue(Parameter.ParameterInfo, Parameter.TextureIndex, OutValue)
1224 Иначе
1226   Записывает в OutValue значение nullptr
```

<a id="sym-1338385"></a>

## FUniformExpressionSet::GetTextureValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1230 · function

```
void FUniformExpressionSet::GetTextureValue(int32 Index,const FMaterialRenderContext & Context,const FMaterial & Material,const USparseVolumeTexture * & OutValue) const
```

AST · строки 1230–1243

```
1232 Вызывает check(IsInParallelRenderingThread())
1233 Объявляет — const int32 VolumeTexturesNum = GetNumTextures(EMaterialTextureParameterType::SparseVolume);
1234 Если (ensure(Index < VolumeTexturesNum))
1236   Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::SparseVolume, Index);
1237   Вызывает Context.GetTextureParameterValue(Parameter.ParameterInfo, Parameter.TextureIndex, OutValue)
1239 Иначе
1241   Записывает в OutValue значение nullptr
```

<a id="sym-1338386"></a>

## FUniformExpressionSet::GetTextureCollectionValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1245 · function

```
void FUniformExpressionSet::GetTextureCollectionValue(int32 Index,const FMaterialRenderContext & Context,const FMaterial & Material,const UTextureCollection * & OutValue) const
```

AST · строки 1245–1257

```
1247 Вызывает check(IsInParallelRenderingThread())
1248 Если (ensure(Index < GetNumTextureCollections()))
1250   Объявляет — const FMaterialTextureCollectionParameterInfo& Parameter = GetTextureCollectionParameter(Index);
1251   Вызывает Context.GetTextureCollectionParameterValue(Parameter.ParameterInfo, Parameter.TextureCollectionIndex, OutValue)
1253 Иначе
1255   Записывает в OutValue значение nullptr
```

<a id="sym-1338387"></a>

## FUniformExpressionSet::GetGameThreadTextureCollectionValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1259 · function

```
void FUniformExpressionSet::GetGameThreadTextureCollectionValue(int32 Index,const UMaterialInterface * MaterialInterface,const FMaterial & Material,UTextureCollection * & OutValue) const
```

AST · строки 1259–1265

```
1261 Вызывает check(IsInGameThread() || IsInParallelGameThread())
1262 Записывает в OutValue значение nullptr
1263 Объявляет — const FMaterialTextureCollectionParameterInfo& Parameter = GetTextureCollectionParameter(Index);
1264 Вызывает Parameter.GetGameThreadTextureCollectionValue(MaterialInterface, Material, OutValue)
```

<a id="sym-1338388"></a>

## FUniformExpressionSet::FillUniformBuffer

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1267 · function

```
void FUniformExpressionSet::FillUniformBuffer(const FMaterialRenderContext & MaterialRenderContext,const FUniformExpressionCache & UniformExpressionCache,const FRHIUniformBufferLayout * UniformBufferLayout,uint8 * TempBuffer,int TempBufferSize) const
```

Передаёт управление FillUniformBuffer с аргументами MaterialRenderContext, UniformExpressionCache.AllocatedVTs, UniformBufferLayout, TempBuffer, TempBufferSize. Сам вызов записан как отдельная инструкция.

AST · строки 1267–1270

```
1269 Вызывает FillUniformBuffer(MaterialRenderContext, UniformExpressionCache.AllocatedVTs, UniformBufferLayout, TempBuffer, TempBufferSize)
```

<a id="sym-1338389"></a>

## FUniformExpressionSet::CompactUniformBuffer

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1272 · function

```
void FUniformExpressionSet::CompactUniformBuffer(uint8 * DestBuffer,int32 DestBufferSize,const uint8 * SrcBuffer,int32 SrcBufferSize,const FCompactUniformExpressionSet & CompactUniforms)
```

AST · строки 1272–1291

```
1274 Объявляет — FMemoryView SrcView = MakeMemoryView(SrcBuffer, SrcBufferSize);
1275 Объявляет — FMutableMemoryView DestView = MakeMemoryView(DestBuffer, DestBufferSize);
1277 Перебор — for (const FCompactionMetaDataSegment& CompactionSegment : CompactUniforms.CompactionSegments)
1279   Объявляет — FMemoryView SrcSegment = SrcView.Mid(CompactionSegment.SrcOffset, CompactionSegment.SizeToCopy);
1280   Объявляет — FMutableMemoryView DestSegment = DestView.Mid(CompactionSegment.DestOffset, CompactionSegment.SizeToCopy);
1283   Если ( !ensureAlways(SrcSegment.GetSize() == CompactionSegment.SizeToCopy) || !ensureAlways(DestSegment.GetSize() == CompactionSegment.SizeToCopy))
1286     Переходит к следующей итерации — continue;
1289   Вызывает DestSegment.CopyFrom(SrcSegment)
```

<a id="sym-1338390"></a>

## CopyValueToUniformBuffer

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1293 · function

```
void CopyValueToUniformBuffer(const UE::Shader::FValue & Value,float * PreshaderBuffer,uint32 BufferOffset)
```

AST · строки 1293–1371

```
1295 Объявляет — using namespace UE::Shader;
1296 Объявляет — FValueTypeDescription UniformTypeDesc = GetValueTypeDescription(Value.GetType());
1298 Если ( UniformTypeDesc.ComponentType == EValueComponentType::Float)
1300   Объявляет — FFloatValue FloatValue = Value.AsFloat();
1301   Объявляет — float* DestAddress = PreshaderBuffer + BufferOffset;
1302   Цикл — for (int32 i = 0; i < Value.GetNumComponents(); ++i)
1304     Записывает в *DestAddress++ значение FloatValue[i]
1307 Иначе
1307   Если (UniformTypeDesc.ComponentType == EValueComponentType::Int)
1309     Объявляет — FIntValue IntValue = Value.AsInt();
1310     Объявляет — int32* DestAddress = (int32*)PreshaderBuffer + BufferOffset;
1311     Цикл — for (int32 i = 0; i < Value.GetNumComponents(); ++i)
1313       Записывает в *DestAddress++ значение IntValue[i]
1316   Иначе
1316     Если (UniformTypeDesc.ComponentType == EValueComponentType::Bool)
1318       Объявляет — FBoolValue BoolValue = Value.AsBool();
1319       Объявляет — uint32 Mask = 0u;
1320       Цикл — for (int32 i = 0; i < Value.GetNumComponents(); ++i)
1322         Если (BoolValue[i])
1324           Обновляет Mask операцией |= с (1u << i)
1328       Объявляет — uint32 BufferOffsetAdjusted = BufferOffset / 32u;
1329       Объявляет — uint32 BufferBitOffset = BufferOffset % 32u;
1330       Вызывает check(BufferBitOffset + Value.GetNumComponents ()<= 32u)
1332       Объявляет — uint32* DestAddress = (uint32*)PreshaderBuffer + BufferOffsetAdjusted;
1333       Если (BufferBitOffset == 0u)
1336         Записывает в *DestAddress значение Mask
1338       Иначе
1341         Обновляет *DestAddress операцией |= с (Mask << BufferBitOffset)
1344     Иначе
1344       Если (UniformTypeDesc.ComponentType == EValueComponentType::Double)
1346         Объявляет — FDoubleValue DoubleValue = Value.AsDouble();
1348         Объявляет — float ValueHigh[4] = {};
1349         Объявляет — float ValueLow[4] = {};
1350         Цикл — for (int32 i = 0; i < Value.GetNumComponents(); ++i)
1352           Объявляет — const FDFScalar ScalarValue(DoubleValue[i]);
1353           Записывает в ValueHigh[i] значение ScalarValue.High
1354           Записывает в ValueLow[i] значение ScalarValue.Low
1357         Объявляет — float* DestAddress = PreshaderBuffer + BufferOffset;
1358         Цикл — for (int32 i = 0; i < Value.GetNumComponents(); ++i)
1360           Записывает в *DestAddress++ значение ValueHigh[i]
1362         Цикл — for (int32 i = 0; i < Value.GetNumComponents(); ++i)
1364           Записывает в *DestAddress++ значение ValueLow[i]
1367       Иначе
1369         Вызывает ensure(false)
```

<a id="sym-1338391"></a>

## FUniformExpressionSet::FillUniformBuffer

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 1373 · function

```
void FUniformExpressionSet::FillUniformBuffer(const FMaterialRenderContext & MaterialRenderContext,TConstArrayView<IAllocatedVirtualTexture * > AllocatedVTs,const FRHIUniformBufferLayout * UniformBufferLayout,uint8 * TempBuffer,int TempBufferSize) const
```

AST · строки 1373–2203

```
1375 Объявляет — using namespace UE::Shader;
1376 Вызывает check(IsInParallelRenderingThread())
1378 Если (UniformBufferLayout->ConstantBufferSize > 0)
1383   Объявляет — void* BufferCursor = TempBuffer;
1384   Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
1386   Если (!UniformTextureCollectionParameters.IsEmpty())
1389     Перебор — for (const FMaterialTextureCollectionParameterInfo& ParameterInfo : UniformTextureCollectionParameters)
1391       Если (!ParameterInfo.bIsVirtualCollection)
1393         Переходит к следующей итерации — continue;
1396       Объявляет — const UTextureCollection* TextureCollection = nullptr;
1397       Вызывает ParameterInfo.GetTextureCollection(MaterialRenderContext, TextureCollection)
1399       Объявляет — auto* VTPackedPageTableUniform = static_cast<UE::HLSL::FIndirectVirtualTextureUniform*>(BufferCursor);
1400       Записывает в BufferCursor значение VTPackedPageTableUniform + 1
1402       Если (FVirtualTextureCollectionResource* Resource = static_cast<FVirtualTextureCollectionResource*>(TextureCollection->GetResource()))
1404         Записывает в *VTPackedPageTableUniform значение Resource->GetVirtualPackedUniform()
1406       Иначе
1408         Записывает в *VTPackedPageTableUniform значение UE::HLSL::FIndirectVirtualTextureUniform{}
1414   Вызывает check(AllocatedVTs.Num() == VTStacks.Num())
1415   Цикл — for ( int32 VTStackIndex = 0; VTStackIndex < VTStacks.Num(); ++VTStackIndex)
1417     Объявляет — const IAllocatedVirtualTexture* AllocatedVT = AllocatedVTs[VTStackIndex];
1418     Объявляет — FUintVector4* VTPackedPageTableUniform = (FUintVector4*)BufferCursor;
1419     Если (AllocatedVT)
1421       Вызывает AllocatedVT->GetPackedPageTableUniform(VTPackedPageTableUniform)
1423     Иначе
1425       Записывает в VTPackedPageTableUniform[0] значение FUintVector4(ForceInitToZero)
1426       Записывает в VTPackedPageTableUniform[1] значение FUintVector4(ForceInitToZero)
1428     Записывает в BufferCursor значение VTPackedPageTableUniform + 2
1431   Цикл — for (int32 TagIndex = 0; TagIndex < MaterialCacheTagStacks.Num(); ++TagIndex)
1433     Объявляет — const FMaterialCacheTagStack& Tag = MaterialCacheTagStacks[TagIndex];
1436     Объявляет — IMaterialCacheTagProvider* TagProvider = GetRendererModule().GetMaterialCacheTagProvider();
1437     Объявляет — FMaterialCacheTagUniformData Data = TagProvider->GetUniformData(Tag.TagGuid);
1439     Объявляет — FUintVector4* VTPackedPageTableUniform = (FUintVector4*)BufferCursor;
1440     Записывает в *VTPackedPageTableUniform значение Data.PackedTableUniform
1441     Записывает в BufferCursor значение VTPackedPageTableUniform + 1
1445   Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::Virtual); ++ExpressionIndex)
1447     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::Virtual, ExpressionIndex);
1449     Объявляет — FUintVector4* VTPackedUniform = (FUintVector4*)BufferCursor;
1450     Записывает в BufferCursor значение VTPackedUniform + 1
1452     Объявляет — bool bFoundTexture = false;
1455     Если (!bFoundTexture)
1457       Объявляет — const UTexture* Texture = nullptr;
1458       Вызывает GetTextureValue(EMaterialTextureParameterType::Virtual, ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, Texture)
1459       Если (Texture != nullptr)
1461         Объявляет — const FVTPackedStackAndLayerIndex StackAndLayerIndex = GetVTStackAndLayerIndex(ExpressionIndex);
1462         Объявляет — const IAllocatedVirtualTexture* AllocatedVT = AllocatedVTs[StackAndLayerIndex.StackIndex];
1463         Если (AllocatedVT)
1465           Вызывает AllocatedVT->GetPackedUniform(VTPackedUniform, StackAndLayerIndex.LayerIndex)
1467         Записывает в bFoundTexture значение true
1472     Если (!bFoundTexture)
1474       Объявляет — const URuntimeVirtualTexture* Texture = nullptr;
1475       Вызывает GetTextureValue(ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, Texture)
1476       Если (Texture != nullptr)
1478         Объявляет — IAllocatedVirtualTexture const* AllocatedVT = Texture->GetAllocatedVirtualTexture();
1479         Если (AllocatedVT)
1481           Вызывает AllocatedVT->GetPackedUniform(VTPackedUniform, Parameter.VirtualTextureLayerIndex)
1483         Иначе
1485           Записывает в *VTPackedUniform значение FUintVector4(0, 0, 0, 0)
1492   Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::SparseVolume); ++ExpressionIndex)
1494     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::SparseVolume, ExpressionIndex);
1496     Объявляет — FUintVector4* SVTPackedUniform = (FUintVector4*)BufferCursor;
1497     Записывает в BufferCursor значение SVTPackedUniform + 2
1499     Объявляет — const USparseVolumeTexture* SVTexture = nullptr;
1500     Вызывает GetTextureValue(ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, SVTexture)
1501     Объявляет — const UE::SVT::FTextureRenderResources* RenderResources = SVTexture != nullptr ? SVTexture->GetTextureRenderResources() : nullptr;
1502     Если (RenderResources)
1504       Вызывает RenderResources->GetPackedUniforms(SVTPackedUniform[0], SVTPackedUniform[1])
1506     Иначе
1508       Записывает в SVTPackedUniform[0] значение FUintVector4()
1509       Записывает в SVTPackedUniform[1] значение FUintVector4()
1514   Перебор — for (const FMaterialUniformParameterEvaluation& Evaluation : UniformParameterEvaluations)
1516     Объявляет — const FMaterialNumericParameterInfo& Parameter = GetNumericParameter(Evaluation.ParameterIndex);
1522     Объявляет — bool bFoundParameter = false;
1523     Объявляет — UE::Shader::FValue ParameterShaderValue;
1526     Если (MaterialRenderContext.MaterialRenderProxy && MaterialRenderContext.MaterialRenderProxy->GetParameterShaderValue(Parameter.ParameterType, Parameter.ParameterInfo, ParameterShaderValue, MaterialRenderContext))
1529       Записывает в bFoundParameter значение true
1533     Ветка препроцессора — #if WITH_EDITOR
1534       Если (!bFoundParameter && MaterialRenderContext.Material.TransientOverrides.GetNumericOverride(Parameter.ParameterType, Parameter.ParameterInfo, ParameterShaderValue))
1537         Записывает в bFoundParameter значение true
1541     Если (!bFoundParameter)
1542       Записывает в ParameterShaderValue значение GetDefaultParameterValue(Parameter.ParameterType, Parameter.DefaultValueOffset)
1546     Записывает в ParameterShaderValue.Type.ValueType значение MakeValueType(ParameterShaderValue.Type.ValueType, Evaluation.ComponentCount)
1547     Вызывает ParameterShaderValue.Component.SetNum(Evaluation.ComponentCount)
1549     Вызывает CopyValueToUniformBuffer(ParameterShaderValue, (float*)BufferCursor, Evaluation.BufferOffset)
1553   Объявляет — float* const PreshaderBuffer = (float*)BufferCursor;
1554   Если (UniformPreshaderData.bPreshader2)
1557     Объявляет — FPreshaderDataContext Preshader2Context(UniformPreshaderData, TArrayView<float>(PreshaderBuffer, (UniformPreshaderBufferSize + UniformPreshaderData.Preshader2TemporarySize)*4));
1558     Вызывает UE::Preshader2::Evaluate(Preshader2Context, &MaterialRenderContext)
1560   Иначе
1562     Объявляет — FPreshaderStack PreshaderStack;
1563     Объявляет — FPreshaderDataContext PreshaderBaseContext(UniformPreshaderData);
1564     Перебор — for (const FMaterialUniformPreshaderHeader& Preshader : UniformPreshaders)
1566       Объявляет — FPreshaderDataContext PreshaderContext(PreshaderBaseContext, Preshader.OpcodeOffset, Preshader.OpcodeSize);
1567       Объявляет — const FPreshaderValue Result = EvaluatePreshader(this, MaterialRenderContext, PreshaderStack, PreshaderContext);
1570       Объявляет — EValueType FieldType = Preshader.Type;
1571       Объявляет — EValueType ResultType = Result.Type.ValueType;
1575       Операция — static_assert((int32)EValueType::Float2 == (int32)EValueType::Float1 + 1);
1576       Операция — static_assert((int32)EValueType::Float3 == (int32)EValueType::Float2 + 1);
1577       Операция — static_assert((int32)EValueType::Float4 == (int32)EValueType::Float3 + 1);
1579       Объявляет — int32 MinValueType = FMath::Min((int32)FieldType, (int32)ResultType);
1580       Объявляет — int32 MaxValueType = FMath::Max((int32)FieldType, (int32)ResultType);
1582       Если (MinValueType >= (int32)EValueType::Float1 && MaxValueType <= (int32)EValueType::Float4)
1584         Объявляет — float* DestAddress = PreshaderBuffer + Preshader.BufferOffset;
1587         Объявляет — int32 NumCopyComponents = MinValueType - ((int32)EValueType::Float1 - 1);
1588         Цикл — for (int32 i = 0; i < NumCopyComponents; ++i)
1590           Записывает в *DestAddress++ значение Result.Component[i].Float
1594         Объявляет — int32 NumDestComponents = (int32)FieldType - ((int32)EValueType::Float1 - 1);
1595         Цикл — for (int32 i = NumCopyComponents; i < NumDestComponents; ++i)
1597           Записывает в *DestAddress++ значение 0.0f
1600       Иначе
1602         Объявляет — const FValueTypeDescription UniformTypeDesc = GetValueTypeDescription(Preshader.Type);
1603         Объявляет — const int32 NumFieldComponents = UniformTypeDesc.NumComponents;
1605         Объявляет — const int32 NumResultComponents = FMath::Min<int32>(NumFieldComponents, Result.Component.Num());
1606         Вызывает check(NumResultComponents > 0)
1609         Объявляет — FValue FieldValue(Result.Type.GetComponentType(0), NumResultComponents);
1610         Цикл — for (int32 i = 0; i < NumResultComponents; ++i)
1612           Записывает в FieldValue.Component[i] значение Result.Component[i]
1615         Вызывает CopyValueToUniformBuffer(FieldValue, PreshaderBuffer, Preshader.BufferOffset)
1621   Записывает в BufferCursor значение PreshaderBuffer + UniformPreshaderBufferSize * 4
1622   Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
1624   Ветка препроцессора — #if DO_CHECK
1626     Объявляет — uint32 NumPageTableTextures = 0u;
1627     Объявляет — uint32 NumPageTableIndirectionTextures = 0u;
1628     Цикл — for (int i = 0; i < VTStacks.Num(); ++i)
1630       Обновляет NumPageTableTextures операцией += с VTStacks[i].GetNumLayers() > 4u ? 2: 1
1631       Операция — NumPageTableIndirectionTextures++
1634     Объявляет — uint32 BindlessCollectionCount = 0;
1635     Объявляет — uint32 VirtualCollectionCount = 0;
1636     Вызывает CountTextureCollections(BindlessCollectionCount, VirtualCollectionCount)
1638     Вызывает check(UniformBufferLayout->Resources.Num() == UniformTextureParameters[(uint32)EMaterialTextureParameterType::Standard2D].Num() * 2 + UniformTextureParameters[(uint32)EMaterialTextureParameterType::Cube].Num() * 2 + UniformTextureParameters[(uint32)EMaterialTextureParameterType::Array2D].Num() * 2 + UniformTextureParameters[(uint32)EMaterialTextureParameterType::ArrayCube].Num() * 2 + UniformTextureParameters[(uint32)EMaterialTextureParameterType::Volume].Num() * 2 + UniformTextureParameters[(uint32)EMaterialTextureParameterType::SparseVolume].Num() * 4 + UniformExternalTextureParameters.Num() * 2 + BindlessCollectionCount * 1 + VirtualCollectionCount * 4 + UniformTextureParameters[(uint32)EMaterialTextureParameterType::Virtual].Num() * 2 + MaterialCacheTagStacks.Num() * (MaterialCacheMaxRuntimeLayers + 2) + NumPageTableTextures + NumPageTableIndirectionTextures + 2)
1657   Цикл — for(int32 ExpressionIndex = 0;ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::Standard2D);ExpressionIndex++)
1659     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::Standard2D, ExpressionIndex);
1661     Объявляет — const UTexture* Value = nullptr;
1662     Вызывает GetTextureValue(EMaterialTextureParameterType::Standard2D, ExpressionIndex, MaterialRenderContext,MaterialRenderContext.Material,Value)
1663     Если (Value)
1670       Если (!Value->IsValidLowLevel())
1672         Вызывает ensureMsgf(false, TEXT("Texture not valid! UE-23902! Parameter (%s)"), *Parameter.ParameterInfo.Name.ToString())
1676       Вызывает checkf( Value->IsA<UTexture>(), TEXT("Expecting a UTexture! Name(%s), Type(%s), TextureParameter(%s), Expression(%d), Material(%s)"), *Value->GetName(), *Value->GetClass()->GetName(), *Parameter.ParameterInfo.Name.ToString(), ExpressionIndex, *MaterialRenderContext.Material.GetFriendlyName())
1685       Если (Value->GetMaterialType() == MCT_TextureExternal)
1687         Объявляет — FText MessageText = FText::Format( NSLOCTEXT("MaterialExpressions", "IncompatibleExternalTexture", " applied to a non-external Texture2D sampler. This may work by chance on some platforms but is not portable. Please change sampler type to 'External'. Parameter '{0}' (slot {1}) in material '{2}'"), FText::FromName(Parameter.ParameterInfo.GetName()), ExpressionIndex, FText::FromString(*MaterialRenderContext.Material.GetFriendlyName()));
1693         Вызывает GLog->Logf(ELogVerbosity::Warning, TEXT("%s"), *MessageText.ToString())
1697     Объявляет — void** ResourceTableTexturePtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1698     Объявляет — void** ResourceTableSamplerPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1699     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 2)
1700     Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
1704     Объявляет — const uint32 ValidTextureTypes = MCT_Texture2D | MCT_TextureVirtual | MCT_TextureExternal;
1706     Объявляет — bool bValueValid = false;
1712     Если (Value && Value->GetResource() && Value->TextureReference.TextureReferenceRHI && (Value->GetMaterialType() & ValidTextureTypes) != 0u)
1714       Объявляет — const FSamplerStateRHIRef* SamplerSource = &Value->GetResource()->SamplerStateRHI;
1716       Объявляет — const ESamplerSourceMode SourceMode = Parameter.SamplerSource;
1717       Если (SourceMode == SSM_Wrap_WorldGroupSettings)
1719         Записывает в SamplerSource значение &Wrap_WorldGroupSettings->SamplerStateRHI
1721       Иначе
1721         Если (SourceMode == SSM_Clamp_WorldGroupSettings)
1723           Записывает в SamplerSource значение &Clamp_WorldGroupSettings->SamplerStateRHI
1727       Если (*SamplerSource)
1729         Записывает в *ResourceTableTexturePtr значение Value->TextureReference.TextureReferenceRHI
1730         Записывает в *ResourceTableSamplerPtr значение *SamplerSource
1731         Записывает в bValueValid значение true
1733       Иначе
1735         Вызывает ensureMsgf(false, TEXT("Texture %s of class %s had invalid sampler source. Material %s with texture expression in slot %i. Sampler source mode %d. Resource initialized: %d"), *Value->GetName(), *Value->GetClass()->GetName(), *MaterialRenderContext.Material.GetFriendlyName(), ExpressionIndex, SourceMode, Value->GetResource()->IsInitialized())
1743     Если (!bValueValid)
1745       Вызывает check(GWhiteTexture->TextureRHI)
1746       Записывает в *ResourceTableTexturePtr значение GWhiteTexture->TextureRHI
1747       Вызывает check(GWhiteTexture->SamplerStateRHI)
1748       Записывает в *ResourceTableSamplerPtr значение GWhiteTexture->SamplerStateRHI
1753   Цикл — for(int32 ExpressionIndex = 0;ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::Cube); ExpressionIndex++)
1755     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::Cube, ExpressionIndex);
1757     Объявляет — const UTexture* Value = nullptr;
1758     Вызывает GetTextureValue(EMaterialTextureParameterType::Cube, ExpressionIndex, MaterialRenderContext,MaterialRenderContext.Material,Value)
1760     Объявляет — void** ResourceTableTexturePtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1761     Объявляет — void** ResourceTableSamplerPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1762     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 2)
1763     Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
1765     Если (Value && Value->GetResource() && Value->TextureReference.TextureReferenceRHI && (Value->GetMaterialType() & MCT_TextureCube) != 0u)
1767       Записывает в *ResourceTableTexturePtr значение Value->TextureReference.TextureReferenceRHI
1768       Объявляет — const FSamplerStateRHIRef* SamplerSource = &Value->GetResource()->SamplerStateRHI;
1770       Объявляет — const ESamplerSourceMode SourceMode = Parameter.SamplerSource;
1771       Если (SourceMode == SSM_Wrap_WorldGroupSettings)
1773         Записывает в SamplerSource значение &Wrap_WorldGroupSettings->SamplerStateRHI
1775       Иначе
1775         Если (SourceMode == SSM_Clamp_WorldGroupSettings)
1777           Записывает в SamplerSource значение &Clamp_WorldGroupSettings->SamplerStateRHI
1779       Вызывает check(SourceMode != SSM_TerrainWeightmapGroupSettings)
1781       Вызывает check(*SamplerSource)
1782       Записывает в *ResourceTableSamplerPtr значение *SamplerSource
1784     Иначе
1786       Вызывает check(GWhiteTextureCube->TextureRHI)
1787       Записывает в *ResourceTableTexturePtr значение GWhiteTextureCube->TextureRHI
1788       Вызывает check(GWhiteTextureCube->SamplerStateRHI)
1789       Записывает в *ResourceTableSamplerPtr значение GWhiteTextureCube->SamplerStateRHI
1794   Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::Array2D); ExpressionIndex++)
1796     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::Array2D, ExpressionIndex);
1798     Объявляет — const UTexture* Value;
1799     Вызывает GetTextureValue(EMaterialTextureParameterType::Array2D, ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, Value)
1801     Объявляет — void** ResourceTableTexturePtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1802     Объявляет — void** ResourceTableSamplerPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1803     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 2)
1805     Если (Value && Value->GetResource() && Value->TextureReference.TextureReferenceRHI && (Value->GetMaterialType() & MCT_Texture2DArray) != 0u)
1807       Записывает в *ResourceTableTexturePtr значение Value->TextureReference.TextureReferenceRHI
1808       Объявляет — const FSamplerStateRHIRef* SamplerSource = &Value->GetResource()->SamplerStateRHI;
1809       Объявляет — ESamplerSourceMode SourceMode = Parameter.SamplerSource;
1810       Если (SourceMode == SSM_Wrap_WorldGroupSettings)
1812         Записывает в SamplerSource значение &Wrap_WorldGroupSettings->SamplerStateRHI
1814       Иначе
1814         Если (SourceMode == SSM_Clamp_WorldGroupSettings)
1816           Записывает в SamplerSource значение &Clamp_WorldGroupSettings->SamplerStateRHI
1818       Вызывает check(SourceMode != SSM_TerrainWeightmapGroupSettings)
1820       Вызывает check(*SamplerSource)
1821       Записывает в *ResourceTableSamplerPtr значение *SamplerSource
1823     Иначе
1825       Вызывает check(GBlackArrayTexture->TextureRHI)
1826       Записывает в *ResourceTableTexturePtr значение GBlackArrayTexture->TextureRHI
1827       Вызывает check(GBlackArrayTexture->SamplerStateRHI)
1828       Записывает в *ResourceTableSamplerPtr значение GBlackArrayTexture->SamplerStateRHI
1833   Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::ArrayCube); ExpressionIndex++)
1835     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::ArrayCube, ExpressionIndex);
1837     Объявляет — const UTexture* Value;
1838     Вызывает GetTextureValue(EMaterialTextureParameterType::ArrayCube, ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, Value)
1840     Объявляет — void** ResourceTableTexturePtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1841     Объявляет — void** ResourceTableSamplerPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1842     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 2)
1844     Если (Value && Value->GetResource() && Value->TextureReference.TextureReferenceRHI && (Value->GetMaterialType() & MCT_TextureCubeArray) != 0u)
1846       Записывает в *ResourceTableTexturePtr значение Value->TextureReference.TextureReferenceRHI
1847       Объявляет — const FSamplerStateRHIRef* SamplerSource = &Value->GetResource()->SamplerStateRHI;
1848       Объявляет — ESamplerSourceMode SourceMode = Parameter.SamplerSource;
1849       Если (SourceMode == SSM_Wrap_WorldGroupSettings)
1851         Записывает в SamplerSource значение &Wrap_WorldGroupSettings->SamplerStateRHI
1853       Иначе
1853         Если (SourceMode == SSM_Clamp_WorldGroupSettings)
1855           Записывает в SamplerSource значение &Clamp_WorldGroupSettings->SamplerStateRHI
1857       Вызывает check(SourceMode != SSM_TerrainWeightmapGroupSettings)
1859       Вызывает check(*SamplerSource)
1860       Записывает в *ResourceTableSamplerPtr значение *SamplerSource
1862     Иначе
1864       Вызывает check(GBlackArrayTexture->TextureRHI)
1865       Записывает в *ResourceTableTexturePtr значение GBlackCubeArrayTexture->TextureRHI
1866       Вызывает check(GBlackArrayTexture->SamplerStateRHI)
1867       Записывает в *ResourceTableSamplerPtr значение GBlackCubeArrayTexture->SamplerStateRHI
1872   Цикл — for (int32 ExpressionIndex = 0;ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::Volume);ExpressionIndex++)
1874     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::Volume, ExpressionIndex);
1876     Объявляет — void** ResourceTableTexturePtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1877     Объявляет — void** ResourceTableSamplerPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1878     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 2)
1879     Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
1881     Объявляет — const UTexture* Value = nullptr;
1882     Вызывает GetTextureValue(EMaterialTextureParameterType::Volume, ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, Value)
1884     Если (Value && Value->GetResource() && Value->TextureReference.TextureReferenceRHI && (Value->GetMaterialType() & MCT_VolumeTexture) != 0u)
1886       Записывает в *ResourceTableTexturePtr значение Value->TextureReference.TextureReferenceRHI
1887       Объявляет — const FSamplerStateRHIRef* SamplerSource = &Value->GetResource()->SamplerStateRHI;
1889       Объявляет — const ESamplerSourceMode SourceMode = Parameter.SamplerSource;
1890       Если (SourceMode == SSM_Wrap_WorldGroupSettings)
1892         Записывает в SamplerSource значение &Wrap_WorldGroupSettings->SamplerStateRHI
1894       Иначе
1894         Если (SourceMode == SSM_Clamp_WorldGroupSettings)
1896           Записывает в SamplerSource значение &Clamp_WorldGroupSettings->SamplerStateRHI
1899       Вызывает check(*SamplerSource)
1900       Записывает в *ResourceTableSamplerPtr значение *SamplerSource
1902     Иначе
1904       Вызывает check(GBlackVolumeTexture->TextureRHI)
1905       Записывает в *ResourceTableTexturePtr значение GBlackVolumeTexture->TextureRHI
1906       Вызывает check(GBlackVolumeTexture->SamplerStateRHI)
1907       Записывает в *ResourceTableSamplerPtr значение GBlackVolumeTexture->SamplerStateRHI
1913   Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::SparseVolume); ExpressionIndex++)
1915     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::SparseVolume, ExpressionIndex);
1917     Объявляет — void** ResourceTableTexturePageTablePtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1918     Объявляет — void** ResourceTableTexturePhysicalAPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1919     Объявляет — void** ResourceTableTexturePhysicalBPtr = (void**)((uint8*)BufferCursor + 2 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1920     Объявляет — void** ResourceTablePhysicalSamplerPtr = (void**)((uint8*)BufferCursor + 3 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1921     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 4)
1922     Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
1924     Вызывает check(GBlackVolumeTexture->TextureRHI)
1925     Записывает в *ResourceTableTexturePageTablePtr значение GBlackUintVolumeTexture->TextureRHI
1926     Записывает в *ResourceTableTexturePhysicalAPtr значение GBlackVolumeTexture->TextureRHI
1927     Записывает в *ResourceTableTexturePhysicalBPtr значение GBlackVolumeTexture->TextureRHI
1928     Вызывает check(GBlackVolumeTexture->SamplerStateRHI)
1929     Записывает в *ResourceTablePhysicalSamplerPtr значение GBlackVolumeTexture->SamplerStateRHI
1931     Объявляет — const USparseVolumeTexture* SVTexture = nullptr;
1932     Вызывает GetTextureValue(ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, SVTexture)
1933     Если (SVTexture != nullptr)
1935       Объявляет — const UE::SVT::FTextureRenderResources* RenderResources = SVTexture->GetTextureRenderResources();
1936       Если (RenderResources)
1938         Объявляет — FRHITexture* PageTableTexture = RenderResources->GetPageTableTexture();
1939         Объявляет — FRHITexture* TileDataATexture = RenderResources->GetPhysicalTileDataATexture();
1940         Объявляет — FRHITexture* TileDataBTexture = RenderResources->GetPhysicalTileDataBTexture();
1943         Записывает в *ResourceTableTexturePageTablePtr значение PageTableTexture ? PageTableTexture : *ResourceTableTexturePageTablePtr
1944         Записывает в *ResourceTableTexturePhysicalAPtr значение TileDataATexture ? TileDataATexture : *ResourceTableTexturePhysicalAPtr
1945         Записывает в *ResourceTableTexturePhysicalBPtr значение TileDataBTexture ? TileDataBTexture : *ResourceTableTexturePhysicalBPtr
1946         Записывает в *ResourceTablePhysicalSamplerPtr значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1952   Объявляет — uint32 ImmutableSamplerIndex = 0;
1953   Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < UniformExternalTextureParameters.Num(); ExpressionIndex++)
1955     Объявляет — FTextureRHIRef TextureRHI;
1956     Объявляет — FSamplerStateRHIRef SamplerStateRHI;
1958     Объявляет — void** ResourceTableTexturePtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1959     Объявляет — void** ResourceTableSamplerPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1960     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 2)
1961     Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
1963     Если (UniformExternalTextureParameters[ExpressionIndex].GetExternalTexture(MaterialRenderContext, TextureRHI, SamplerStateRHI))
1965       Записывает в *ResourceTableTexturePtr значение TextureRHI
1966       Записывает в *ResourceTableSamplerPtr значение SamplerStateRHI
1968     Иначе
1970       Вызывает check(GWhiteTexture->TextureRHI)
1971       Записывает в *ResourceTableTexturePtr значение GWhiteTexture->TextureRHI
1972       Вызывает check(GWhiteTexture->SamplerStateRHI)
1973       Записывает в *ResourceTableSamplerPtr значение GWhiteTexture->SamplerStateRHI
1977   Если (!UniformTextureCollectionParameters.IsEmpty())
1979     Перебор — for (const FMaterialTextureCollectionParameterInfo& ParameterInfo : UniformTextureCollectionParameters)
1981       Объявляет — const UTextureCollection* TextureCollection = nullptr;
1982       Вызывает ParameterInfo.GetTextureCollection(MaterialRenderContext, TextureCollection)
1984       Объявляет — FTextureCollectionResource* Resource = TextureCollection ? TextureCollection->GetResource() : nullptr;
1986       Если (!ParameterInfo.bIsVirtualCollection)
1988         Объявляет — void** ResourceTableBufferPtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
1990         Если (FBindlessTextureCollectionResource* BindlessResource = static_cast<FBindlessTextureCollectionResource*>(Resource))
1992           Записывает в *ResourceTableBufferPtr значение BindlessResource->GetResourceCollectionRHI()
1994         Иначе
1996           Записывает в *ResourceTableBufferPtr значение GEmptyResourceCollection.ResourceCollection
1999         Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT)
2000         Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
2002       Иначе
2004         Объявляет — void** ResourceTableBufferPtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2005         Объявляет — void** ResourceTablePageTablePtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2006         Объявляет — void** ResourceTablePhysicalTexturePtr = (void**)((uint8*)BufferCursor + 2 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2007         Объявляет — void** ResourceTablePhysicalSamplerPtr = (void**)((uint8*)BufferCursor + 3 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2009         Записывает в *ResourceTableBufferPtr значение nullptr
2010         Записывает в *ResourceTablePageTablePtr значение nullptr
2011         Записывает в *ResourceTablePhysicalTexturePtr значение nullptr
2013         Если (FVirtualTextureCollectionResource* VirtualResource = static_cast<FVirtualTextureCollectionResource*>(Resource))
2015           Записывает в *ResourceTableBufferPtr значение VirtualResource->GetVirtualCollectionRHI()
2016           Записывает в *ResourceTablePageTablePtr значение VirtualResource->GetVirtualPageTable()
2017           Записывает в *ResourceTablePhysicalTexturePtr значение VirtualResource->GetVirtualPhysicalTextureSRV()
2020         Если (!*ResourceTableBufferPtr || !*ResourceTablePageTablePtr || !*ResourceTablePhysicalTexturePtr)
2022           Записывает в *ResourceTableBufferPtr значение GEmptyVertexBufferUInt4WithUAV->ShaderResourceViewRHI
2023           Записывает в *ResourceTablePageTablePtr значение GBlackUintTexture->TextureRHI.GetReference()
2024           Записывает в *ResourceTablePhysicalTexturePtr значение GBlackTexture->TextureRHI.GetReference()
2027         Записывает в *ResourceTablePhysicalSamplerPtr значение TStaticSamplerState<SF_AnisotropicPoint, AM_Clamp, AM_Clamp, AM_Clamp, 0, 8>::GetRHI()
2029         Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 4)
2030         Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
2036   Цикл — for (int32 VTStackIndex = 0; VTStackIndex < VTStacks.Num(); ++VTStackIndex)
2038     Объявляет — void** ResourceTablePageTexture0Ptr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2039     Записывает в BufferCursor значение ((uint8*)BufferCursor) + SHADER_PARAMETER_POINTER_ALIGNMENT
2041     Объявляет — void** ResourceTablePageTexture1Ptr = nullptr;
2042     Если (VTStacks[VTStackIndex].GetNumLayers() > 4u)
2044       Записывает в ResourceTablePageTexture1Ptr значение (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT)
2045       Записывает в BufferCursor значение ((uint8*)BufferCursor) + SHADER_PARAMETER_POINTER_ALIGNMENT
2048     Объявляет — void** ResourceTablePageIndirectionBuffer = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2049     Записывает в BufferCursor значение ((uint8*)BufferCursor) + SHADER_PARAMETER_POINTER_ALIGNMENT
2051     Объявляет — const IAllocatedVirtualTexture* AllocatedVT = AllocatedVTs[VTStackIndex];
2052     Если (AllocatedVT != nullptr)
2054       Объявляет — FRHITexture* PageTable0RHI = AllocatedVT->GetPageTableTexture(0u);
2055       Вызывает ensure(PageTable0RHI)
2056       Записывает в *ResourceTablePageTexture0Ptr значение PageTable0RHI
2058       Если (ResourceTablePageTexture1Ptr != nullptr)
2060         Объявляет — FRHITexture* PageTable1RHI = AllocatedVT->GetPageTableTexture(1u);
2061         Вызывает ensure(PageTable1RHI)
2062         Записывает в *ResourceTablePageTexture1Ptr значение PageTable1RHI
2065       Объявляет — FRHITexture* PageTableIndirectionRHI = AllocatedVT->GetPageTableIndirectionTexture();
2066       Вызывает ensure(PageTableIndirectionRHI)
2067       Записывает в *ResourceTablePageIndirectionBuffer значение PageTableIndirectionRHI
2069     Иначе
2072       Записывает в *ResourceTablePageTexture0Ptr значение GBlackUintTexture->TextureRHI
2073       Если (ResourceTablePageTexture1Ptr != nullptr)
2075         Записывает в *ResourceTablePageTexture1Ptr значение GBlackUintTexture->TextureRHI
2077       Записывает в *ResourceTablePageIndirectionBuffer значение GBlackUintTexture->TextureRHI
2081   Цикл — for (int32 TagIndex = 0; TagIndex < MaterialCacheTagStacks.Num(); ++TagIndex)
2083     Объявляет — const FMaterialCacheTagStack& Stack = MaterialCacheTagStacks[TagIndex];
2086     Объявляет — IMaterialCacheTagProvider* TagProvider = GetRendererModule().GetMaterialCacheTagProvider();
2087     Объявляет — FMaterialCacheTagBindingData Data = TagProvider->GetBindingData(Stack.TagGuid);
2089     Записывает в *(void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT) значение Data.TagBufferSRV
2090     Вызывает check(Data.TagBufferSRV)
2092     Записывает в *(void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT) значение Data.PageTableSRV
2093     Вызывает check(Data.PageTableSRV)
2095     Цикл — for (uint32 LayerIndex = 0; LayerIndex < MaterialCacheMaxRuntimeLayers; LayerIndex++)
2097       Объявляет — FRHIShaderResourceView* SRV = Data.PhysicalTextureSRVs.IsValidIndex(LayerIndex) ? Data.PhysicalTextureSRVs[LayerIndex] : static_cast<FRHIShaderResourceView*>(GBlackTextureWithSRV->ShaderResourceViewRHI);
2098       Записывает в *(void**)((uint8*)BufferCursor + (2 + LayerIndex) * SHADER_PARAMETER_POINTER_ALIGNMENT) значение SRV
2099       Вызывает check(SRV)
2102     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * (MaterialCacheMaxRuntimeLayers + 2))
2106   Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::Virtual); ExpressionIndex++)
2108     Объявляет — const FMaterialTextureParameterInfo& Parameter = GetTextureParameter(EMaterialTextureParameterType::Virtual, ExpressionIndex);
2110     Объявляет — FTextureRHIRef TexturePhysicalRHI;
2111     Объявляет — FSamplerStateRHIRef PhysicalSamplerStateRHI;
2113     Объявляет — bool bValidResources = false;
2114     Объявляет — void** ResourceTablePhysicalTexturePtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2115     Объявляет — void** ResourceTablePhysicalSamplerPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2116     Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 2)
2119     Если (!bValidResources)
2121       Объявляет — const UTexture* Texture = nullptr;
2122       Вызывает GetTextureValue(EMaterialTextureParameterType::Virtual, ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, Texture)
2123       Если (Texture && Texture->GetResource())
2125         Объявляет — const FVTPackedStackAndLayerIndex StackAndLayerIndex = GetVTStackAndLayerIndex(ExpressionIndex);
2126         Объявляет — FVirtualTexture2DResource* VTResource = (FVirtualTexture2DResource*)Texture->GetResource();
2127         Вызывает check(VTResource)
2129         Объявляет — const IAllocatedVirtualTexture* AllocatedVT = AllocatedVTs[StackAndLayerIndex.StackIndex];
2130         Если (AllocatedVT != nullptr)
2132           Объявляет — FRHIShaderResourceView* PhysicalViewRHI = AllocatedVT->GetPhysicalTextureSRV(StackAndLayerIndex.LayerIndex, VTResource->bSRGB);
2133           Если (PhysicalViewRHI)
2135             Записывает в *ResourceTablePhysicalTexturePtr значение PhysicalViewRHI
2136             Записывает в *ResourceTablePhysicalSamplerPtr значение VTResource->SamplerStateRHI
2137             Записывает в bValidResources значение true
2142     Объявляет — static const auto CVarVTAnisotropic = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.AnisotropicFiltering"));
2143     Объявляет — const bool VTAnisotropic = CVarVTAnisotropic && CVarVTAnisotropic->GetValueOnAnyThread() != 0;
2144     Объявляет — static const auto CVarVTMaxAnisotropic = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.MaxAnisotropy"));
2145     Объявляет — const int32 VTMaxAnisotropic = (VTAnisotropic && CVarVTMaxAnisotropic) ? CVarVTMaxAnisotropic->GetValueOnAnyThread(): 1;
2147     Если (!bValidResources)
2149       Объявляет — const URuntimeVirtualTexture* Texture = nullptr;
2150       Вызывает GetTextureValue(ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, Texture)
2151       Если (Texture != nullptr)
2153         Объявляет — IAllocatedVirtualTexture const* AllocatedVT = Texture->GetAllocatedVirtualTexture();
2154         Если (AllocatedVT != nullptr)
2156           Объявляет — const int32 LayerIndex = Parameter.VirtualTextureLayerIndex;
2157           Объявляет — FRHIShaderResourceView* PhysicalViewRHI = AllocatedVT->GetPhysicalTextureSRV(LayerIndex, Texture->IsLayerSRGB(LayerIndex));
2158           Если (PhysicalViewRHI != nullptr)
2160             Записывает в *ResourceTablePhysicalTexturePtr значение PhysicalViewRHI
2161             Если (VTMaxAnisotropic >= 8)
2163               Записывает в *ResourceTablePhysicalSamplerPtr значение TStaticSamplerState<SF_AnisotropicPoint, AM_Clamp, AM_Clamp, AM_Clamp, 0, 8>::GetRHI()
2165             Иначе
2165               Если (VTMaxAnisotropic >= 4)
2167                 Записывает в *ResourceTablePhysicalSamplerPtr значение TStaticSamplerState<SF_AnisotropicPoint, AM_Clamp, AM_Clamp, AM_Clamp, 0, 4>::GetRHI()
2169               Иначе
2169                 Если (VTMaxAnisotropic >= 2)
2171                   Записывает в *ResourceTablePhysicalSamplerPtr значение TStaticSamplerState<SF_AnisotropicPoint, AM_Clamp, AM_Clamp, AM_Clamp, 0, 2>::GetRHI()
2173                 Иначе
2175                   Записывает в *ResourceTablePhysicalSamplerPtr значение TStaticSamplerState<SF_AnisotropicPoint, AM_Clamp, AM_Clamp, AM_Clamp, 0, 1>::GetRHI()
2177             Записывает в bValidResources значение true
2183     Если (!bValidResources)
2185       Записывает в *ResourceTablePhysicalTexturePtr значение GBlackTextureWithSRV->ShaderResourceViewRHI
2186       Записывает в *ResourceTablePhysicalSamplerPtr значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp, 0, 8>::GetRHI()
2191   Объявляет — void** Wrap_WorldGroupSettingsSamplerPtr = (void**)((uint8*)BufferCursor + 0 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2192   Вызывает check(Wrap_WorldGroupSettings->SamplerStateRHI)
2193   Записывает в *Wrap_WorldGroupSettingsSamplerPtr значение Wrap_WorldGroupSettings->SamplerStateRHI
2195   Объявляет — void** Clamp_WorldGroupSettingsSamplerPtr = (void**)((uint8*)BufferCursor + 1 * SHADER_PARAMETER_POINTER_ALIGNMENT);
2196   Вызывает check(Clamp_WorldGroupSettings->SamplerStateRHI)
2197   Записывает в *Clamp_WorldGroupSettingsSamplerPtr значение Clamp_WorldGroupSettings->SamplerStateRHI
2199   Записывает в BufferCursor значение ((uint8*)BufferCursor) + (SHADER_PARAMETER_POINTER_ALIGNMENT * 2)
2200   Вызывает check(BufferCursor <= TempBuffer + TempBufferSize)
```

<a id="sym-1338392"></a>

## FUniformExpressionSet::GetReferencedTexture2DRHIHash

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2205 · function

```
uint32 FUniformExpressionSet::GetReferencedTexture2DRHIHash(const FMaterialRenderContext & MaterialRenderContext) const
```

AST · строки 2205–2225

```
2207 Объявляет — uint32 BaseHash = 0;
2209 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < GetNumTextures(EMaterialTextureParameterType::Standard2D); ExpressionIndex++)
2211   Объявляет — const UTexture* Value;
2212   Вызывает GetTextureValue(EMaterialTextureParameterType::Standard2D, ExpressionIndex, MaterialRenderContext, MaterialRenderContext.Material, Value)
2214   Объявляет — const uint32 ValidTextureTypes = MCT_Texture2D | MCT_TextureVirtual | MCT_TextureExternal;
2216   Объявляет — FRHITexture* TexturePtr = nullptr;
2217   Если (Value && Value->GetResource() && Value->TextureReference.TextureReferenceRHI && (Value->GetMaterialType() & ValidTextureTypes) != 0u)
2219     Записывает в TexturePtr значение Value->TextureReference.TextureReferenceRHI->GetReferencedTexture()
2221   Записывает в BaseHash значение PointerHash(TexturePtr, BaseHash)
2224 Возвращает BaseHash
```

<a id="sym-1338393"></a>

## FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2227 · function

```
FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture()
```

AST · строки 2227–2237

```
2227 Инициализирует — : TextureIndex(INDEX_NONE), TextureLayerIndex(INDEX_NONE), MaterialCacheTagIndex(INDEX_NONE), PageTableLayerIndex(INDEX_NONE), #if WITH_EDITORONLY_DATA SamplerType(SAMPLERTYPE_Color), #endif SamplerSource(SSM_FromTextureAsset), bVirtualTexture(false)
2237 Пустое тело функции.
```

<a id="sym-1338394"></a>

## FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2239 · function

```
FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture(int32 InTextureIndex,EMaterialSamplerType InSamplerType,ESamplerSourceMode InSamplerSource,bool InVirtualTexture)
```

AST · строки 2239–2250

```
2239 Инициализирует — : TextureIndex(InTextureIndex), TextureLayerIndex(INDEX_NONE), MaterialCacheTagIndex(INDEX_NONE), PageTableLayerIndex(INDEX_NONE), #if WITH_EDITORONLY_DATA SamplerType(InSamplerType), #endif SamplerSource(InSamplerSource), bVirtualTexture(InVirtualTexture)
2249 Пустое тело функции.
```

<a id="sym-1338395"></a>

## FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2253 · function

```
FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture(int32 InTextureIndex,int16 InTextureLayerIndex,int16 InPageTableLayerIndex,EMaterialSamplerType InSamplerType)
```

AST · строки 2253–2264

```
2254 Инициализирует — : TextureIndex(InTextureIndex) , TextureLayerIndex(InTextureLayerIndex) , MaterialCacheTagIndex(INDEX_NONE) , PageTableLayerIndex(InPageTableLayerIndex) #if WITH_EDITORONLY_DATA , SamplerType(InSamplerType) #endif , SamplerSource(SSM_Wrap_WorldGroupSettings) , bVirtualTexture(true)
2263 Пустое тело функции.
```

<a id="sym-1338396"></a>

## FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2267 · function

```
FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture(int32 InTextureIndex,EMaterialSamplerType InSamplerType)
```

AST · строки 2267–2278

```
2268 Инициализирует — : TextureIndex(InTextureIndex) , TextureLayerIndex(INDEX_NONE) , MaterialCacheTagIndex(INDEX_NONE) , PageTableLayerIndex(INDEX_NONE) #if WITH_EDITORONLY_DATA , SamplerType(InSamplerType) #endif , SamplerSource(SSM_Wrap_WorldGroupSettings) , bVirtualTexture(false)
2277 Пустое тело функции.
```

<a id="sym-1338397"></a>

## FMaterialUniformExpressionTexture::GetTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2280 · function

```
void FMaterialUniformExpressionTexture::GetTextureParameterInfo(FMaterialTextureParameterInfo & OutParameter) const
```

AST · строки 2280–2288

```
2282 Записывает в OutParameter.TextureIndex значение TextureIndex
2283 Записывает в OutParameter.SamplerSource значение SamplerSource
2284 Записывает в OutParameter.VirtualTextureLayerIndex значение TextureLayerIndex
2285 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2286   Записывает в OutParameter.ShaderFrequencyMask значение 0
```

<a id="sym-1338398"></a>

## FMaterialUniformExpressionTexture::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2290 · function

```
bool FMaterialUniformExpressionTexture::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2290–2303

```
2292 Если (GetType() != OtherExpression->GetType())
2294   Возвращает false
2296 Объявляет — FMaterialUniformExpressionTexture* OtherTextureExpression = (FMaterialUniformExpressionTexture*)OtherExpression;
2298 Возвращает TextureIndex == OtherTextureExpression->TextureIndex && TextureLayerIndex == OtherTextureExpression->TextureLayerIndex && PageTableLayerIndex == OtherTextureExpression->PageTableLayerIndex && MaterialCacheTagIndex == OtherTextureExpression->MaterialCacheTagIndex && bVirtualTexture == OtherTextureExpression->bVirtualTexture
```

<a id="sym-1338399"></a>

## FMaterialUniformExpressionTextureCollection::FMaterialUniformExpressionTextureCollection

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2307 · function

```
FMaterialUniformExpressionTextureCollection::FMaterialUniformExpressionTextureCollection(int32 InTextureCollectionIndex,int32 InTextureCollectionTypePrefixIndex,bool bIsVirtualCollection)
```

AST · строки 2307–2312

```
2308 Инициализирует — : TextureCollectionIndex(InTextureCollectionIndex) , TextureCollectionTypePrefixIndex(InTextureCollectionTypePrefixIndex) , bIsVirtualCollection(bIsVirtualCollection)
2311 Пустое тело функции.
```

<a id="sym-1338400"></a>

## FMaterialUniformExpressionTextureCollection::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2314 · function

```
bool FMaterialUniformExpressionTextureCollection::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2314–2323

```
2316 Если (GetType() != OtherExpression->GetType())
2318   Возвращает false
2321 Объявляет — const FMaterialUniformExpressionTextureCollection* OtherTextureCollectionExpression = static_cast<const FMaterialUniformExpressionTextureCollection*>(OtherExpression);
2322 Возвращает TextureCollectionIndex == OtherTextureCollectionExpression->TextureCollectionIndex
```

<a id="sym-1338401"></a>

## FMaterialUniformExpressionTextureCollection::GetTextureCollectionParameterUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2325 · function

```
FMaterialUniformExpressionTextureCollectionParameter * FMaterialUniformExpressionTextureCollection::GetTextureCollectionParameterUniformExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2325–2328

```
2327 Возвращает nullptr
```

<a id="sym-1338402"></a>

## FMaterialUniformExpressionTextureCollection::GetTextureCollectionParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2330 · function

```
void FMaterialUniformExpressionTextureCollection::GetTextureCollectionParameterInfo(FMaterialTextureCollectionParameterInfo & OutParameter) const
```

AST · строки 2330–2337

```
2332 Записывает в OutParameter.TextureCollectionIndex значение this->TextureCollectionIndex
2333 Записывает в OutParameter.bIsVirtualCollection значение this->bIsVirtualCollection
2334 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2335   Записывает в OutParameter.ShaderFrequencyMask значение 0
```

<a id="sym-1338403"></a>

## FMaterialUniformExpressionTextureCollectionParameter::FMaterialUniformExpressionTextureCollectionParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2341 · function

```
FMaterialUniformExpressionTextureCollectionParameter::FMaterialUniformExpressionTextureCollectionParameter(const FMaterialParameterInfo & InParameterInfo,int32 InTextureCollectionIndex,int32 InTextureCollectionTypePrefixIndex,bool bIsVirtualCollection)
```

AST · строки 2341–2345

```
2342 Инициализирует — : Super(InTextureCollectionIndex, InTextureCollectionTypePrefixIndex, bIsVirtualCollection) , ParameterInfo(InParameterInfo)
2344 Пустое тело функции.
```

<a id="sym-1338404"></a>

## FMaterialUniformExpressionTextureCollectionParameter::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2347 · function

```
bool FMaterialUniformExpressionTextureCollectionParameter::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2347–2356

```
2349 Если (GetType() != OtherExpression->GetType())
2351   Возвращает false
2354 Объявляет — const FMaterialUniformExpressionTextureCollectionParameter* OtherParameter = static_cast<const FMaterialUniformExpressionTextureCollectionParameter*>(OtherExpression);
2355 Возвращает ParameterInfo == OtherParameter->ParameterInfo && Super::IsIdentical(OtherParameter)
```

<a id="sym-1338405"></a>

## FMaterialUniformExpressionTextureCollectionParameter::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2358 · function

```
bool FMaterialUniformExpressionTextureCollectionParameter::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2358–2361

```
2360 Возвращает false
```

<a id="sym-1338406"></a>

## FMaterialUniformExpressionTextureCollectionParameter::GetTextureCollectionParameterUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2363 · function

```
FMaterialUniformExpressionTextureCollectionParameter * FMaterialUniformExpressionTextureCollectionParameter::GetTextureCollectionParameterUniformExpression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2363–2366

```
2365 Возвращает this
```

<a id="sym-1338407"></a>

## FMaterialUniformExpressionTextureCollectionParameter::GetTextureCollectionParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2368 · function

```
void FMaterialUniformExpressionTextureCollectionParameter::GetTextureCollectionParameterInfo(FMaterialTextureCollectionParameterInfo & OutParameter) const
```

AST · строки 2368–2372

```
2370 Вызывает Super::GetTextureCollectionParameterInfo(OutParameter)
2371 Записывает в OutParameter.ParameterInfo значение ParameterInfo
```

<a id="sym-1338408"></a>

## FMaterialUniformExpressionExternalTextureBase::FMaterialUniformExpressionExternalTextureBase

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2376 · function

```
FMaterialUniformExpressionExternalTextureBase::FMaterialUniformExpressionExternalTextureBase(int32 InSourceTextureIndex)
```

AST · строки 2376–2378

```
2377 Инициализирует — : SourceTextureIndex(InSourceTextureIndex)
2378 Пустое тело функции.
```

<a id="sym-1338409"></a>

## FMaterialUniformExpressionExternalTextureBase::FMaterialUniformExpressionExternalTextureBase

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2380 · function

```
FMaterialUniformExpressionExternalTextureBase::FMaterialUniformExpressionExternalTextureBase(const FGuid & InGuid)
```

AST · строки 2380–2384

```
2381 Инициализирует — : SourceTextureIndex(INDEX_NONE) , ExternalTextureGuid(InGuid)
2383 Пустое тело функции.
```

<a id="sym-1338410"></a>

## FMaterialUniformExpressionExternalTextureBase::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2386 · function

```
bool FMaterialUniformExpressionExternalTextureBase::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2386–2395

```
2388 Если (GetType() != OtherExpression->GetType())
2390   Возвращает false
2393 Объявляет — const auto* Other = static_cast<const FMaterialUniformExpressionExternalTextureBase*>(OtherExpression);
2394 Возвращает SourceTextureIndex == Other->SourceTextureIndex && ExternalTextureGuid == Other->ExternalTextureGuid
```

<a id="sym-1338411"></a>

## FMaterialUniformExpressionExternalTextureBase::ResolveExternalTextureGUID

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2397 · function

```
FGuid FMaterialUniformExpressionExternalTextureBase::ResolveExternalTextureGUID(const FMaterialRenderContext & Context,TOptional<FName> ParameterName) const
```

AST · строки 2397–2400

```
2399 Возвращает Context.GetExternalTextureGuid(ExternalTextureGuid, ParameterName.IsSet() ? ParameterName.GetValue() : FName(), SourceTextureIndex)
```

<a id="sym-1338412"></a>

## FMaterialUniformExpressionExternalTexture::GetExternalTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2402 · function

```
void FMaterialUniformExpressionExternalTexture::GetExternalTextureParameterInfo(FMaterialExternalTextureParameterInfo & OutParameter) const
```

AST · строки 2402–2409

```
2404 Записывает в OutParameter.ExternalTextureGuid значение ExternalTextureGuid
2405 Записывает в OutParameter.SourceTextureIndex значение SourceTextureIndex
2406 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2407   Записывает в OutParameter.ShaderFrequencyMask значение 0
```

<a id="sym-1338413"></a>

## FMaterialUniformExpressionExternalTextureParameter::FMaterialUniformExpressionExternalTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2411 · function

```
FMaterialUniformExpressionExternalTextureParameter::FMaterialUniformExpressionExternalTextureParameter()
```

AST · строки 2411–2412

```
2412 Пустое тело функции.
```

<a id="sym-1338414"></a>

## FMaterialUniformExpressionExternalTextureParameter::FMaterialUniformExpressionExternalTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2414 · function

```
FMaterialUniformExpressionExternalTextureParameter::FMaterialUniformExpressionExternalTextureParameter(FName InParameterName,int32 InTextureIndex)
```

AST · строки 2414–2417

```
2415 Инициализирует — : Super(InTextureIndex) , ParameterName(InParameterName)
2417 Пустое тело функции.
```

<a id="sym-1338415"></a>

## FMaterialUniformExpressionExternalTextureParameter::GetExternalTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2419 · function

```
void FMaterialUniformExpressionExternalTextureParameter::GetExternalTextureParameterInfo(FMaterialExternalTextureParameterInfo & OutParameter) const
```

AST · строки 2419–2426

```
2421 Вызывает Super::GetExternalTextureParameterInfo(OutParameter)
2422 Записывает в OutParameter.ParameterName значение NameToScriptName(ParameterName)
2423 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2424   Записывает в OutParameter.ShaderFrequencyMask значение 0
```

<a id="sym-1338416"></a>

## FMaterialUniformExpressionExternalTextureParameter::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2428 · function

```
bool FMaterialUniformExpressionExternalTextureParameter::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2428–2437

```
2430 Если (GetType() != OtherExpression->GetType())
2432   Возвращает false
2435 Объявляет — auto* Other = static_cast<const FMaterialUniformExpressionExternalTextureParameter*>(OtherExpression);
2436 Возвращает ParameterName == Other->ParameterName && Super::IsIdentical(OtherExpression)
```

<a id="sym-1338417"></a>

## FMaterialTextureParameterInfo::GetGameThreadTextureValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2439 · function

```
void FMaterialTextureParameterInfo::GetGameThreadTextureValue(const UMaterialInterface * MaterialInterface,const FMaterial & Material,UTexture * & OutValue) const
```

AST · строки 2439–2445

```
2441 Если (ParameterInfo.Name.IsNone() || !MaterialInterface->GetTextureParameterValue(ParameterInfo, OutValue))
2443   Записывает в OutValue значение GetIndexedTexture<UTexture>(Material, TextureIndex)
```

<a id="sym-1338418"></a>

## FMaterialTextureParameterInfo::GetGameThreadTextureValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2447 · function

```
void FMaterialTextureParameterInfo::GetGameThreadTextureValue(const UMaterialInterface * MaterialInterface,const FMaterial & Material,USparseVolumeTexture * & OutValue) const
```

AST · строки 2447–2453

```
2449 Если (ParameterInfo.Name.IsNone() || !MaterialInterface->GetSparseVolumeTextureParameterValue(ParameterInfo, OutValue))
2451   Записывает в OutValue значение GetIndexedTexture<USparseVolumeTexture>(Material, TextureIndex)
```

<a id="sym-1338419"></a>

## FMaterialTextureCollectionParameterInfo::GetTextureCollection

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2455 · function

```
void FMaterialTextureCollectionParameterInfo::GetTextureCollection(const FMaterialRenderContext & Context,const UTextureCollection * & OutTextureCollection) const
```

Передаёт управление Context.GetTextureCollectionParameterValue с аргументами ParameterInfo, TextureCollectionIndex, OutTextureCollection. Сам вызов записан как отдельная инструкция.

AST · строки 2455–2458

```
2457 Вызывает Context.GetTextureCollectionParameterValue(ParameterInfo, TextureCollectionIndex, OutTextureCollection)
```

<a id="sym-1338420"></a>

## FMaterialTextureCollectionParameterInfo::GetGameThreadTextureCollectionValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2460 · function

```
void FMaterialTextureCollectionParameterInfo::GetGameThreadTextureCollectionValue(const UMaterialInterface * MaterialInterface,const FMaterial & Material,UTextureCollection * & OutValue) const
```

AST · строки 2460–2466

```
2462 Если (ParameterInfo.Name.IsNone() || !MaterialInterface->GetTextureCollectionParameterValue(ParameterInfo, OutValue))
2464   Записывает в OutValue значение GetIndexedTextureCollection(Material, TextureCollectionIndex)
```

<a id="sym-1338421"></a>

## FMaterialExternalTextureParameterInfo::GetExternalTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2468 · function

```
bool FMaterialExternalTextureParameterInfo::GetExternalTexture(const FMaterialRenderContext & Context,FTextureRHIRef & OutTextureRHI,FSamplerStateRHIRef & OutSamplerStateRHI) const
```

AST · строки 2468–2473

```
2470 Вызывает check(IsInParallelRenderingThread())
2471 Объявляет — const FGuid GuidToLookup = Context.GetExternalTextureGuid(ExternalTextureGuid, ScriptNameToName(ParameterName), SourceTextureIndex);
2472 Возвращает FExternalTextureRegistry::Get().GetExternalTexture(Context.MaterialRenderProxy, GuidToLookup, OutTextureRHI, OutSamplerStateRHI)
```

<a id="sym-1338422"></a>

## FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2475 · function

```
bool FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2475–2484

```
2477 Если (GetType() != OtherExpression->GetType() || !Super::IsIdentical(OtherExpression))
2479   Возвращает false
2482 Объявляет — const auto* Other = static_cast<const FMaterialUniformExpressionExternalTextureCoordinateScaleRotation*>(OtherExpression);
2483 Возвращает ParameterName == Other->ParameterName
```

<a id="sym-1338423"></a>

## FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2486 · function

```
void FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 2486–2490

```
2488 Объявляет — const FScriptName Name = ParameterName.IsSet() ? NameToScriptName(ParameterName.GetValue()) : FScriptName();
2489 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::ExternalTextureCoordinateScaleRotation).Write(Name).Write(ExternalTextureGuid).Write<int32>(SourceTextureIndex)
```

<a id="sym-1338424"></a>

## FMaterialUniformExpressionExternalTextureCoordinateOffset::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2492 · function

```
bool FMaterialUniformExpressionExternalTextureCoordinateOffset::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2492–2501

```
2494 Если (GetType() != OtherExpression->GetType() || !Super::IsIdentical(OtherExpression))
2496   Возвращает false
2499 Объявляет — const auto* Other = static_cast<const FMaterialUniformExpressionExternalTextureCoordinateOffset*>(OtherExpression);
2500 Возвращает ParameterName == Other->ParameterName
```

<a id="sym-1338425"></a>

## FMaterialUniformExpressionExternalTextureCoordinateOffset::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2503 · function

```
void FMaterialUniformExpressionExternalTextureCoordinateOffset::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 2503–2507

```
2505 Объявляет — const FScriptName Name = ParameterName.IsSet() ? NameToScriptName(ParameterName.GetValue()) : FScriptName();
2506 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::ExternalTextureCoordinateOffset).Write(Name).Write(ExternalTextureGuid).Write<int32>(SourceTextureIndex)
```

<a id="sym-1338426"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2509 · function

```
FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform()
```

AST · строки 2509–2514

```
2510 Инициализирует — : bParameter(false) , TextureIndex(INDEX_NONE) , VectorIndex(INDEX_NONE)
2513 Пустое тело функции.
```

<a id="sym-1338427"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2516 · function

```
FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform(int32 InTextureIndex,int32 InVectorIndex)
```

AST · строки 2516–2521

```
2517 Инициализирует — : bParameter(false) , TextureIndex(InTextureIndex) , VectorIndex(InVectorIndex)
2520 Пустое тело функции.
```

<a id="sym-1338428"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2523 · function

```
FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform(const FMaterialParameterInfo & InParameterInfo,int32 InTextureIndex,int32 InVectorIndex)
```

AST · строки 2523–2529

```
2524 Инициализирует — : bParameter(true) , ParameterInfo(InParameterInfo) , TextureIndex(InTextureIndex) , VectorIndex(InVectorIndex)
2528 Пустое тело функции.
```

<a id="sym-1338429"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2531 · function

```
bool FMaterialUniformExpressionRuntimeVirtualTextureUniform::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2531–2540

```
2533 Если (GetType() != OtherExpression->GetType())
2535   Возвращает false
2538 Объявляет — const auto* Other = static_cast<const FMaterialUniformExpressionRuntimeVirtualTextureUniform*>(OtherExpression);
2539 Возвращает ParameterInfo == Other->ParameterInfo && TextureIndex == Other->TextureIndex && VectorIndex == Other->VectorIndex
```

<a id="sym-1338430"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2542 · function

```
void FMaterialUniformExpressionRuntimeVirtualTextureUniform::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 2542–2546

```
2544 Объявляет — const FHashedMaterialParameterInfo WriteParameterInfo = bParameter ? ParameterInfo : FHashedMaterialParameterInfo();
2545 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::RuntimeVirtualTextureUniform).Write(WriteParameterInfo).Write((int32)TextureIndex).Write((int32)VectorIndex)
```

<a id="sym-1338431"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2548 · function

```
FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform()
```

AST · строки 2548–2553

```
2549 Инициализирует — : bParameter(false) , TextureIndex(INDEX_NONE) , VectorIndex(INDEX_NONE)
2552 Пустое тело функции.
```

<a id="sym-1338432"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2555 · function

```
FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform(int32 InTextureIndex,int32 InVectorIndex)
```

AST · строки 2555–2560

```
2556 Инициализирует — : bParameter(false) , TextureIndex(InTextureIndex) , VectorIndex(InVectorIndex)
2559 Пустое тело функции.
```

<a id="sym-1338433"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2562 · function

```
FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform(const FMaterialParameterInfo & InParameterInfo,int32 InTextureIndex,int32 InVectorIndex)
```

AST · строки 2562–2568

```
2563 Инициализирует — : bParameter(true) , ParameterInfo(InParameterInfo) , TextureIndex(InTextureIndex) , VectorIndex(InVectorIndex)
2567 Пустое тело функции.
```

<a id="sym-1338434"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2570 · function

```
bool FMaterialUniformExpressionSparseVolumeTextureUniform::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 2570–2579

```
2572 Если (GetType() != OtherExpression->GetType())
2574   Возвращает false
2577 Объявляет — const auto* Other = static_cast<const FMaterialUniformExpressionSparseVolumeTextureUniform*>(OtherExpression);
2578 Возвращает ParameterInfo == Other->ParameterInfo && TextureIndex == Other->TextureIndex && VectorIndex == Other->VectorIndex
```

<a id="sym-1338435"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2581 · function

```
void FMaterialUniformExpressionSparseVolumeTextureUniform::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 2581–2585

```
2583 Объявляет — const FHashedMaterialParameterInfo WriteParameterInfo = bParameter ? ParameterInfo : FHashedMaterialParameterInfo();
2584 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::SparseVolumeTextureUniform).Write(WriteParameterInfo).Write((int32)TextureIndex).Write((int32)VectorIndex)
```

<a id="sym-1338436"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureParameter_DEPRECATED::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2593 · prototype

```
FMaterialUniformExpressionRuntimeVirtualTextureParameter_DEPRECATED::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionRuntimeVirtualTextureParameter_DEPRECATED)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338437"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2596 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTexture)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338438"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2597 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTextureCollection)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338439"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2598 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTextureCollectionParameter)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338440"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2599 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionConstant)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338441"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2600 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionGenericConstant)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338442"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2601 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionNumericParameter)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338443"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2602 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionStaticBoolParameter)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338444"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2603 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTextureParameter)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338445"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2604 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTextureBase)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338446"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2605 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTexture)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338447"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2606 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTextureParameter)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338448"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2607 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTextureCoordinateScaleRotation)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338449"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2608 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTextureCoordinateOffset)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338450"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2609 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionRuntimeVirtualTextureUniform)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338451"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2610 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSparseVolumeTextureUniform)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338452"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2611 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFlipBookTextureParameter)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338453"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2612 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSine)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338454"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2613 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSquareRoot)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338455"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2614 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionRcp)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338456"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2615 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionLength)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338457"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2616 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionNormalize)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338458"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2617 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExponential)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338459"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2618 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExponential2)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338460"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2619 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionLogarithm)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338461"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2620 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionLogarithm2)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338462"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2621 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionLogarithm10)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338463"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2622 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFoldedMath)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338464"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2623 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionPeriodic)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338465"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2624 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionAppendVector)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338466"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2625 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionMin)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338467"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2626 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionMax)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338468"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2627 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionClamp)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338469"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2628 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSaturate)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338470"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2629 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionComponentSwizzle)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338471"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2630 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFloor)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338472"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2631 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionCeil)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338473"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2632 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFrac)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338474"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2633 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFmod)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338475"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2634 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionModulo)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338476"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2635 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionAbs)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338477"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2636 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTextureProperty)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338478"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2637 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTrigMath)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338479"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2638 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionRound)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338480"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2639 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTruncate)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338481"></a>

## IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.cpp, строка 2640 · prototype

```
IMPLEMENT_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSign)
```

[Одноимённые определения макроса](macros.md#macro-653)

<a id="sym-1338482"></a>

## FMaterialUniformExpressionType::GetTypeList

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 26 · prototype

```
TLinkedList<FMaterialUniformExpressionType * > * & FMaterialUniformExpressionType::GetTypeList()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338339)

Комментарий исходника

```
@return The global uniform expression type list.  The list is used to temporarily store the types until
		the name subsystem has been initialized.
```

<a id="sym-1338483"></a>

## FMaterialUniformExpressionType::GetTypeMap

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 32 · prototype

```
TMap<FName,FMaterialUniformExpressionType * > & FMaterialUniformExpressionType::GetTypeMap()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338340)

Комментарий исходника

```
Should not be called until the name subsystem has been initialized.
@return The global uniform expression type map.
```

<a id="sym-1338484"></a>

## FMaterialUniformExpressionType::FMaterialUniformExpressionType

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 37 · prototype

```
FMaterialUniformExpressionType::FMaterialUniformExpressionType(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338346)

Комментарий исходника

```
Minimal initialization constructor.
```

<a id="sym-1338485"></a>

## FMaterialUniformExpressionType::GetName

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 39 · function

```
const TCHAR * FMaterialUniformExpressionType::GetName() const
```

AST · строки 39–39

```
39 Возвращает Name
```

<a id="sym-1338486"></a>

## FMaterialUniformExpression::~FMaterialUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 59 · prototype

```
FMaterialUniformExpression::~FMaterialUniformExpression()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1338487"></a>

## FMaterialUniformExpression::GetType

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 61 · prototype

```
FMaterialUniformExpressionType * FMaterialUniformExpression::GetType() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1338488"></a>

## FMaterialUniformExpression::GetTextureUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 62 · function

```
class:FMaterialUniformExpressionTexture * FMaterialUniformExpression::GetTextureUniformExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 62–62

```
62 Возвращает nullptr
```

<a id="sym-1338489"></a>

## FMaterialUniformExpression::GetExternalTextureUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 63 · function

```
class:FMaterialUniformExpressionExternalTexture * FMaterialUniformExpression::GetExternalTextureUniformExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–63

```
63 Возвращает nullptr
```

<a id="sym-1338490"></a>

## FMaterialUniformExpression::GetTextureCollectionUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 64 · function

```
class:FMaterialUniformExpressionTextureCollection * FMaterialUniformExpression::GetTextureCollectionUniformExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–64

```
64 Возвращает nullptr
```

<a id="sym-1338491"></a>

## FMaterialUniformExpression::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 65 · function

```
bool FMaterialUniformExpression::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1338492"></a>

## FMaterialUniformExpression::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 66 · function

```
bool FMaterialUniformExpression::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1338493"></a>

## FMaterialUniformExpression::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 68 · prototype

```
void FMaterialUniformExpression::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338347)

<a id="sym-1338494"></a>

## FMaterialUniformExpression::GetNumberValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 70 · prototype

```
void FMaterialUniformExpression::GetNumberValue(const struct FMaterialRenderContext & Context,FLinearColor & OutValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338369)

<a id="sym-1338495"></a>

## FMaterialUniformExpression::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 72 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpression::GetChildren() const
```

AST · строки 72–72

```
72 Возвращает TArrayView<const FMaterialUniformExpression*>()
```

<a id="sym-1338496"></a>

## FMaterialUniformExpressionTexture::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 88 · prototype

```
FMaterialUniformExpressionTexture::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTexture)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338497"></a>

## FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 91 · prototype

```
FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338393)

<a id="sym-1338498"></a>

## FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 92 · prototype

```
FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture(int32 InTextureIndex,EMaterialSamplerType InSamplerType,ESamplerSourceMode InSamplerSource,bool InVirtualTexture)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338394)

<a id="sym-1338499"></a>

## FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 93 · prototype

```
FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture(int32 InTextureIndex,int16 InTextureLayerIndex,int16 InPageTableLayerIndex,EMaterialSamplerType InSamplerType)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338395)

<a id="sym-1338500"></a>

## FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 94 · prototype

```
FMaterialUniformExpressionTexture::FMaterialUniformExpressionTexture(int32 InTextureIndex,EMaterialSamplerType InSamplerType)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338396)

<a id="sym-1338501"></a>

## FMaterialUniformExpressionTexture::GetTextureUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 97 · function

```
class:FMaterialUniformExpressionTexture * FMaterialUniformExpressionTexture::GetTextureUniformExpression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 97–97

```
97 Возвращает this
```

<a id="sym-1338502"></a>

## FMaterialUniformExpressionTexture::GetTextureParameterUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 98 · function

```
class:FMaterialUniformExpressionTextureParameter * FMaterialUniformExpressionTexture::GetTextureParameterUniformExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 98–98

```
98 Возвращает nullptr
```

<a id="sym-1338503"></a>

## FMaterialUniformExpressionTexture::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 99 · prototype

```
bool FMaterialUniformExpressionTexture::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338398)

<a id="sym-1338504"></a>

## FMaterialUniformExpressionTexture::GetTextureIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 103 · function

```
int32 FMaterialUniformExpressionTexture::GetTextureIndex() const
```

AST · строки 103–103

```
103 Возвращает TextureIndex
```

<a id="sym-1338505"></a>

## FMaterialUniformExpressionTexture::GetTextureLayerIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 105 · function

```
int32 FMaterialUniformExpressionTexture::GetTextureLayerIndex() const
```

AST · строки 105–105

```
105 Возвращает TextureLayerIndex
```

<a id="sym-1338506"></a>

## FMaterialUniformExpressionTexture::GetMaterialCacheTagIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 106 · function

```
int32 FMaterialUniformExpressionTexture::GetMaterialCacheTagIndex() const
```

AST · строки 106–106

```
106 Возвращает MaterialCacheTagIndex
```

<a id="sym-1338507"></a>

## FMaterialUniformExpressionTexture::GetPageTableLayerIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 108 · function

```
int32 FMaterialUniformExpressionTexture::GetPageTableLayerIndex() const
```

AST · строки 108–108

```
108 Возвращает PageTableLayerIndex
```

<a id="sym-1338508"></a>

## FMaterialUniformExpressionTexture::SetMaterialCacheTagIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 109 · function

```
void FMaterialUniformExpressionTexture::SetMaterialCacheTagIndex(uint32 InMaterialCacheTagIndex)
```

Выполняет присваивание MaterialCacheTagIndex из InMaterialCacheTagIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в MaterialCacheTagIndex значение InMaterialCacheTagIndex
```

<a id="sym-1338509"></a>

## FMaterialUniformExpressionTexture::GetSamplerType

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 113 · function

```
EMaterialSamplerType FMaterialUniformExpressionTexture::GetSamplerType() const
```

AST · строки 113–113

```
113 Возвращает SamplerType
```

<a id="sym-1338510"></a>

## FMaterialUniformExpressionTexture::GetSamplerSource

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 117 · function

```
ESamplerSourceMode FMaterialUniformExpressionTexture::GetSamplerSource() const
```

AST · строки 117–117

```
117 Возвращает SamplerSource
```

<a id="sym-1338511"></a>

## FMaterialUniformExpressionTexture::GetTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 119 · prototype

```
void FMaterialUniformExpressionTexture::GetTextureParameterInfo(FMaterialTextureParameterInfo & OutParameter) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338397)

<a id="sym-1338512"></a>

## FMaterialUniformExpressionTextureCollection::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 142 · prototype

```
FMaterialUniformExpressionTextureCollection::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTextureCollection)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338513"></a>

## FMaterialUniformExpressionTextureCollection::FMaterialUniformExpressionTextureCollection

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 145 · prototype

```
FMaterialUniformExpressionTextureCollection::FMaterialUniformExpressionTextureCollection(int32 InTextureCollectionIndex,int32 InTextureCollectionTypePrefixIndex,bool bIsVirtualCollection)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338399)

<a id="sym-1338514"></a>

## FMaterialUniformExpressionTextureCollection::GetTextureCollectionUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 148 · function

```
class:FMaterialUniformExpressionTextureCollection * FMaterialUniformExpressionTextureCollection::GetTextureCollectionUniformExpression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 148–148

```
148 Возвращает this
```

<a id="sym-1338515"></a>

## FMaterialUniformExpressionTextureCollection::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 149 · prototype

```
bool FMaterialUniformExpressionTextureCollection::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338400)

<a id="sym-1338516"></a>

## FMaterialUniformExpressionTextureCollection::GetTextureCollectionParameterUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 152 · prototype

```
class:FMaterialUniformExpressionTextureCollectionParameter * FMaterialUniformExpressionTextureCollection::GetTextureCollectionParameterUniformExpression()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338401)

<a id="sym-1338517"></a>

## FMaterialUniformExpressionTextureCollection::GetTextureCollectionParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 153 · prototype

```
void FMaterialUniformExpressionTextureCollection::GetTextureCollectionParameterInfo(FMaterialTextureCollectionParameterInfo & OutParameter) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338402)

<a id="sym-1338518"></a>

## FMaterialUniformExpressionTextureCollection::GetTextureCollectionIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 155 · function

```
int32 FMaterialUniformExpressionTextureCollection::GetTextureCollectionIndex() const
```

AST · строки 155–158

```
157 Возвращает TextureCollectionIndex
```

<a id="sym-1338519"></a>

## FMaterialUniformExpressionTextureCollection::SetTextureCollectionTypePrefixIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 160 · function

```
void FMaterialUniformExpressionTextureCollection::SetTextureCollectionTypePrefixIndex(uint32 InPrefix)
```

Выполняет присваивание TextureCollectionTypePrefixIndex из InPrefix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в TextureCollectionTypePrefixIndex значение InPrefix
```

<a id="sym-1338520"></a>

## FMaterialUniformExpressionTextureCollection::GetTextureCollectionTypePrefixIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 165 · function

```
int32 FMaterialUniformExpressionTextureCollection::GetTextureCollectionTypePrefixIndex() const
```

AST · строки 165–168

```
167 Возвращает TextureCollectionTypePrefixIndex
```

<a id="sym-1338521"></a>

## FMaterialUniformExpressionTextureCollection::IsVirtualCollection

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 170 · function

```
bool FMaterialUniformExpressionTextureCollection::IsVirtualCollection() const
```

AST · строки 170–173

```
172 Возвращает bIsVirtualCollection
```

<a id="sym-1338522"></a>

## FMaterialUniformExpressionTextureCollectionParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 184 · prototype

```
FMaterialUniformExpressionTextureCollectionParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTextureCollectionParameter)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338523"></a>

## FMaterialUniformExpressionTextureCollectionParameter::FMaterialUniformExpressionTextureCollectionParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 187 · prototype

```
FMaterialUniformExpressionTextureCollectionParameter::FMaterialUniformExpressionTextureCollectionParameter(const FMaterialParameterInfo & InParameterInfo,int32 InTextureCollectionIndex,int32 InTextureCollectionTypePrefixIndex,bool bIsVirtualCollection)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338403)

<a id="sym-1338524"></a>

## FMaterialUniformExpressionTextureCollectionParameter::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 190 · prototype

```
bool FMaterialUniformExpressionTextureCollectionParameter::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338404)

Комментарий исходника

```
~ Begin FMaterialUniformExpression Interface.
```

<a id="sym-1338525"></a>

## FMaterialUniformExpressionTextureCollectionParameter::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 191 · prototype

```
bool FMaterialUniformExpressionTextureCollectionParameter::IsConstant() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338405)

<a id="sym-1338526"></a>

## FMaterialUniformExpressionTextureCollectionParameter::GetTextureCollectionParameterUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 195 · prototype

```
FMaterialUniformExpressionTextureCollectionParameter * FMaterialUniformExpressionTextureCollectionParameter::GetTextureCollectionParameterUniformExpression()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338406)

Комментарий исходника

```
~ Begin FMaterialUniformExpressionTextureCollection Interface.
```

<a id="sym-1338527"></a>

## FMaterialUniformExpressionTextureCollectionParameter::GetTextureCollectionParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 196 · prototype

```
void FMaterialUniformExpressionTextureCollectionParameter::GetTextureCollectionParameterInfo(FMaterialTextureCollectionParameterInfo & OutParameter) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338407)

<a id="sym-1338528"></a>

## FMaterialUniformExpressionTextureCollectionParameter::GetParameterName

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 199 · function

```
FName FMaterialUniformExpressionTextureCollectionParameter::GetParameterName() const
```

Возвращает результат ParameterInfo.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает ParameterInfo.GetName()
```

<a id="sym-1338529"></a>

## FMaterialUniformExpressionTextureCollectionParameter::GetParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 204 · function

```
const FHashedMaterialParameterInfo & FMaterialUniformExpressionTextureCollectionParameter::GetParameterInfo() const
```

Границы Ctags · строки 204–207

```
206 Возвращает ParameterInfo
```

<a id="sym-1338530"></a>

## FMaterialUniformExpressionExternalTextureBase::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 215 · prototype

```
FMaterialUniformExpressionExternalTextureBase::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTextureBase)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338531"></a>

## FMaterialUniformExpressionExternalTextureBase::FMaterialUniformExpressionExternalTextureBase

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 218 · prototype

```
FMaterialUniformExpressionExternalTextureBase::FMaterialUniformExpressionExternalTextureBase(int32 InSourceTextureIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338408)

<a id="sym-1338532"></a>

## FMaterialUniformExpressionExternalTextureBase::FMaterialUniformExpressionExternalTextureBase

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 219 · prototype

```
FMaterialUniformExpressionExternalTextureBase::FMaterialUniformExpressionExternalTextureBase(const FGuid & InExternalTextureGuid)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338409)

<a id="sym-1338533"></a>

## FMaterialUniformExpressionExternalTextureBase::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 221 · function

```
bool FMaterialUniformExpressionExternalTextureBase::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 221–221

```
221 Возвращает false
```

<a id="sym-1338534"></a>

## FMaterialUniformExpressionExternalTextureBase::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 222 · prototype

```
bool FMaterialUniformExpressionExternalTextureBase::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338410)

<a id="sym-1338535"></a>

## FMaterialUniformExpressionExternalTextureBase::GetSourceTextureIndex

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 224 · function

```
int32 FMaterialUniformExpressionExternalTextureBase::GetSourceTextureIndex() const
```

AST · строки 224–224

```
224 Возвращает SourceTextureIndex
```

<a id="sym-1338536"></a>

## FMaterialUniformExpressionExternalTextureBase::ResolveExternalTextureGUID

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 229 · prototype

```
FGuid FMaterialUniformExpressionExternalTextureBase::ResolveExternalTextureGUID(const FMaterialRenderContext & Context,TOptional<FName> ParameterName=TOptional<FName> ()) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338411)

Комментарий исходника

```
Resolve the guid that relates to texture information inside FExternalTexture
```

<a id="sym-1338537"></a>

## FMaterialUniformExpressionExternalTexture::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 242 · prototype

```
FMaterialUniformExpressionExternalTexture::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTexture)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338538"></a>

## FMaterialUniformExpressionExternalTexture::FMaterialUniformExpressionExternalTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 245 · function

```
FMaterialUniformExpressionExternalTexture::FMaterialUniformExpressionExternalTexture(int32 InSourceTextureIndex=INDEX_NONE)
```

AST · строки 245–245

```
245 Инициализирует — : FMaterialUniformExpressionExternalTextureBase(InSourceTextureIndex)
245 Пустое тело функции.
```

<a id="sym-1338539"></a>

## FMaterialUniformExpressionExternalTexture::FMaterialUniformExpressionExternalTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 246 · function

```
FMaterialUniformExpressionExternalTexture::FMaterialUniformExpressionExternalTexture(const FGuid & InGuid)
```

AST · строки 246–246

```
246 Инициализирует — : FMaterialUniformExpressionExternalTextureBase(InGuid)
246 Пустое тело функции.
```

<a id="sym-1338540"></a>

## FMaterialUniformExpressionExternalTexture::GetExternalTextureUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 249 · function

```
FMaterialUniformExpressionExternalTexture * FMaterialUniformExpressionExternalTexture::GetExternalTextureUniformExpression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 249–249

```
249 Возвращает this
```

<a id="sym-1338541"></a>

## FMaterialUniformExpressionExternalTexture::GetExternalTextureParameterUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 250 · function

```
class:FMaterialUniformExpressionExternalTextureParameter * FMaterialUniformExpressionExternalTexture::GetExternalTextureParameterUniformExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 250–250

```
250 Возвращает nullptr
```

<a id="sym-1338542"></a>

## FMaterialUniformExpressionExternalTexture::GetExternalTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 252 · prototype

```
void FMaterialUniformExpressionExternalTexture::GetExternalTextureParameterInfo(FMaterialExternalTextureParameterInfo & OutParameter) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338412)

<a id="sym-1338543"></a>

## FMaterialUniformExpressionConstant::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 259 · prototype

```
FMaterialUniformExpressionConstant::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionConstant)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338544"></a>

## FMaterialUniformExpressionConstant::FMaterialUniformExpressionConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 261 · function

```
FMaterialUniformExpressionConstant::FMaterialUniformExpressionConstant()
```

AST · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-1338545"></a>

## FMaterialUniformExpressionConstant::FMaterialUniformExpressionConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 262 · function

```
FMaterialUniformExpressionConstant::FMaterialUniformExpressionConstant(const FLinearColor & InValue,uint8 InValueType)
```

AST · строки 262–265

```
262 Инициализирует — : Value(InValue), ValueType(InValueType)
265 Пустое тело функции.
```

<a id="sym-1338546"></a>

## FMaterialUniformExpressionConstant::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 268 · function

```
bool FMaterialUniformExpressionConstant::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 268–271

```
270 Возвращает true
```

<a id="sym-1338547"></a>

## FMaterialUniformExpressionConstant::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 272 · function

```
bool FMaterialUniformExpressionConstant::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 272–280

```
274 Если (GetType() != OtherExpression->GetType())
276   Возвращает false
278 Объявляет — FMaterialUniformExpressionConstant* OtherConstant = (FMaterialUniformExpressionConstant*)OtherExpression;
279 Возвращает OtherConstant->ValueType == ValueType && OtherConstant->Value == Value
```

<a id="sym-1338548"></a>

## FMaterialUniformExpressionConstant::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 282 · function

```
void FMaterialUniformExpressionConstant::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 282–296

```
284 Объявляет — UE::Shader::FValue ConstantValue(Value);
285 Выбор ветви — switch (ValueType)
287   Ветка MCT_Float
288   Ветка MCT_Float1
288     Записывает в ConstantValue.Type значение UE::Shader::EValueType::Float1
288     Выходит из ближайшего цикла или switch — break;
289   Ветка MCT_Float2
289     Записывает в ConstantValue.Type значение UE::Shader::EValueType::Float2
289     Выходит из ближайшего цикла или switch — break;
290   Ветка MCT_Float3
290     Записывает в ConstantValue.Type значение UE::Shader::EValueType::Float3
290     Выходит из ближайшего цикла или switch — break;
291   Ветка MCT_Float4
291     Записывает в ConstantValue.Type значение UE::Shader::EValueType::Float4
291     Выходит из ближайшего цикла или switch — break;
292   Ветка default
292     Вызывает checkNoEntry()
292     Выходит из ближайшего цикла или switch — break;
294 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Constant)
295 Вызывает OutData.Write(ConstantValue)
```

<a id="sym-1338549"></a>

## FMaterialUniformExpressionConstant::GetNumberValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 298 · function

```
void FMaterialUniformExpressionConstant::GetNumberValue(const FMaterialRenderContext & Context,FLinearColor & OutValue) const
```

Выполняет присваивание OutValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–301

```
300 Записывает в OutValue значение Value
```

<a id="sym-1338550"></a>

## FMaterialUniformExpressionGenericConstant::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 312 · prototype

```
FMaterialUniformExpressionGenericConstant::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionGenericConstant)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338551"></a>

## FMaterialUniformExpressionGenericConstant::FMaterialUniformExpressionGenericConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 314 · function

```
FMaterialUniformExpressionGenericConstant::FMaterialUniformExpressionGenericConstant()
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1338552"></a>

## FMaterialUniformExpressionGenericConstant::FMaterialUniformExpressionGenericConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 315 · function

```
FMaterialUniformExpressionGenericConstant::FMaterialUniformExpressionGenericConstant(const UE::Shader::FValue & InValue)
```

AST · строки 315–317

```
315 Инициализирует — : Value(InValue)
317 Пустое тело функции.
```

<a id="sym-1338553"></a>

## FMaterialUniformExpressionGenericConstant::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 320 · function

```
bool FMaterialUniformExpressionGenericConstant::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 320–323

```
322 Возвращает true
```

<a id="sym-1338554"></a>

## FMaterialUniformExpressionGenericConstant::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 324 · function

```
bool FMaterialUniformExpressionGenericConstant::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 324–332

```
326 Если (GetType() != OtherExpression->GetType())
328   Возвращает false
330 Объявляет — FMaterialUniformExpressionGenericConstant* OtherConstant = (FMaterialUniformExpressionGenericConstant*)OtherExpression;
331 Возвращает OtherConstant->Value == Value
```

<a id="sym-1338555"></a>

## FMaterialUniformExpressionGenericConstant::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 334 · function

```
void FMaterialUniformExpressionGenericConstant::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 334–338

```
336 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Constant)
337 Вызывает OutData.Write(Value)
```

<a id="sym-1338556"></a>

## FMaterialUniformExpressionGenericConstant::GetNumberValue

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 340 · function

```
void FMaterialUniformExpressionGenericConstant::GetNumberValue(const FMaterialRenderContext & Context,FLinearColor & OutValue) const
```

AST · строки 340–343

```
342 Записывает в OutValue значение Value.AsLinearColor()
```

<a id="sym-1338557"></a>

## FMaterialUniformExpressionNumericParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 353 · prototype

```
FMaterialUniformExpressionNumericParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionNumericParameter)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338558"></a>

## FMaterialUniformExpressionNumericParameter::FMaterialUniformExpressionNumericParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 356 · function

```
FMaterialUniformExpressionNumericParameter::FMaterialUniformExpressionNumericParameter()
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-1338559"></a>

## FMaterialUniformExpressionNumericParameter::FMaterialUniformExpressionNumericParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 357 · function

```
FMaterialUniformExpressionNumericParameter::FMaterialUniformExpressionNumericParameter(const FMaterialParameterInfo & InParameterInfo,int32 InParameterIndex)
```

AST · строки 357–362

```
358 Инициализирует — : ParameterInfo(InParameterInfo) , ParameterIndex(InParameterIndex)
361 Вызывает check(InParameterIndex >= 0 && InParameterIndex <= 0xffff)
```

<a id="sym-1338560"></a>

## FMaterialUniformExpressionNumericParameter::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 365 · function

```
void FMaterialUniformExpressionNumericParameter::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 365–369

```
367 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Parameter)
368 Вызывает OutData.Write((uint16)ParameterIndex)
```

<a id="sym-1338561"></a>

## FMaterialUniformExpressionNumericParameter::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 371 · function

```
bool FMaterialUniformExpressionNumericParameter::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 371–374

```
373 Возвращает false
```

<a id="sym-1338562"></a>

## FMaterialUniformExpressionNumericParameter::GetParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 376 · function

```
const FHashedMaterialParameterInfo & FMaterialUniformExpressionNumericParameter::GetParameterInfo() const
```

Границы Ctags · строки 376–379

```
378 Возвращает ParameterInfo
```

<a id="sym-1338563"></a>

## FMaterialUniformExpressionNumericParameter::GetParameterName

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 381 · function

```
FName FMaterialUniformExpressionNumericParameter::GetParameterName() const
```

Возвращает результат ParameterInfo.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает ParameterInfo.GetName()
```

<a id="sym-1338564"></a>

## FMaterialUniformExpressionNumericParameter::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 386 · function

```
bool FMaterialUniformExpressionNumericParameter::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 386–394

```
388 Если (GetType() != OtherExpression->GetType())
390   Возвращает false
392 Объявляет — FMaterialUniformExpressionNumericParameter* OtherParameter = (FMaterialUniformExpressionNumericParameter*)OtherExpression;
393 Возвращает ParameterInfo == OtherParameter->ParameterInfo && ParameterIndex == OtherParameter->ParameterIndex
```

<a id="sym-1338565"></a>

## FMaterialUniformExpressionStaticBoolParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 404 · prototype

```
FMaterialUniformExpressionStaticBoolParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionStaticBoolParameter)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338566"></a>

## FMaterialUniformExpressionStaticBoolParameter::FMaterialUniformExpressionStaticBoolParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 407 · function

```
FMaterialUniformExpressionStaticBoolParameter::FMaterialUniformExpressionStaticBoolParameter()
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-1338567"></a>

## FMaterialUniformExpressionStaticBoolParameter::FMaterialUniformExpressionStaticBoolParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 408 · function

```
FMaterialUniformExpressionStaticBoolParameter::FMaterialUniformExpressionStaticBoolParameter(const FMaterialParameterInfo & InParameterInfo,uint32 InParameterIndex)
```

AST · строки 408–413

```
409 Инициализирует — : ParameterIndex(InParameterIndex) , ParameterInfo(InParameterInfo)
412 Вызывает check(InParameterIndex >= 0 && InParameterIndex <= 0xffff)
```

<a id="sym-1338568"></a>

## FMaterialUniformExpressionStaticBoolParameter::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 416 · function

```
void FMaterialUniformExpressionStaticBoolParameter::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 416–420

```
418 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Parameter)
419 Вызывает OutData.Write((uint16)ParameterIndex)
```

<a id="sym-1338569"></a>

## FMaterialUniformExpressionStaticBoolParameter::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 422 · function

```
bool FMaterialUniformExpressionStaticBoolParameter::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 422–425

```
424 Возвращает false
```

<a id="sym-1338570"></a>

## FMaterialUniformExpressionStaticBoolParameter::GetParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 427 · function

```
const FHashedMaterialParameterInfo & FMaterialUniformExpressionStaticBoolParameter::GetParameterInfo() const
```

Границы Ctags · строки 427–430

```
429 Возвращает ParameterInfo
```

<a id="sym-1338571"></a>

## FMaterialUniformExpressionStaticBoolParameter::GetParameterName

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 432 · function

```
FName FMaterialUniformExpressionStaticBoolParameter::GetParameterName() const
```

Возвращает результат ParameterInfo.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает ParameterInfo.GetName()
```

<a id="sym-1338572"></a>

## FMaterialUniformExpressionStaticBoolParameter::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 437 · function

```
bool FMaterialUniformExpressionStaticBoolParameter::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 437–445

```
439 Если (GetType() != OtherExpression->GetType())
441   Возвращает false
443 Объявляет — FMaterialUniformExpressionStaticBoolParameter* OtherParameter = (FMaterialUniformExpressionStaticBoolParameter*)OtherExpression;
444 Возвращает ParameterInfo == OtherParameter->ParameterInfo && ParameterIndex == OtherParameter->ParameterIndex
```

<a id="sym-1338573"></a>

## GetIndexedTexture

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 453 · function

```
TextureType * GetIndexedTexture(const FMaterial & Material,int32 TextureIndex)
```

AST · строки 453–459

```
455 Объявляет — UObject* IndexedTexture = Material.GetMatDefaultTextureAtIdx(TextureIndex);
458 Возвращает Cast<TextureType>(IndexedTexture)
```

<a id="sym-1338574"></a>

## GetIndexedTextureCollection

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 461 · function

```
UTextureCollection * GetIndexedTextureCollection(const FMaterial & Material,int32 TextureCollectionIndex)
```

AST · строки 461–481

```
463 Объявляет — UTextureCollection* IndexedTextureCollection = nullptr;
464 Объявляет — const TArrayView<const TObjectPtr<UTextureCollection>> ReferencedTextureCollections = Material.GetReferencedTextureCollections();
465 Если (ReferencedTextureCollections.IsValidIndex(TextureCollectionIndex))
467   Записывает в IndexedTextureCollection значение ReferencedTextureCollections[TextureCollectionIndex]
470 Если (IndexedTextureCollection == nullptr)
472   Объявляет — static bool bWarnedOnce = false;
473   Если (!bWarnedOnce)
475     Вызывает UE_LOGF(LogMaterial, Warning, "%ls: Requesting an invalid TextureIndex! (%u / %u)", *Material.GetFriendlyName(), TextureCollectionIndex, ReferencedTextureCollections.Num())
476     Записывает в bWarnedOnce значение true
480 Возвращает IndexedTextureCollection
```

<a id="sym-1338575"></a>

## FMaterialUniformExpressionTextureParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 489 · prototype

```
FMaterialUniformExpressionTextureParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTextureParameter)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338576"></a>

## FMaterialUniformExpressionTextureParameter::FMaterialUniformExpressionTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 492 · function

```
FMaterialUniformExpressionTextureParameter::FMaterialUniformExpressionTextureParameter()
```

AST · строки 492–492

```
492 Пустое тело функции.
```

<a id="sym-1338577"></a>

## FMaterialUniformExpressionTextureParameter::FMaterialUniformExpressionTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 494 · function

```
FMaterialUniformExpressionTextureParameter::FMaterialUniformExpressionTextureParameter(const FMaterialParameterInfo & InParameterInfo,int32 InTextureIndex,EMaterialSamplerType InSamplerType,ESamplerSourceMode InSourceMode,bool InVirtualTexture)
```

AST · строки 494–497

```
495 Инициализирует — : Super(InTextureIndex, InSamplerType, InSourceMode, InVirtualTexture) , ParameterInfo(InParameterInfo)
497 Пустое тело функции.
```

<a id="sym-1338578"></a>

## FMaterialUniformExpressionTextureParameter::FMaterialUniformExpressionTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 499 · function

```
FMaterialUniformExpressionTextureParameter::FMaterialUniformExpressionTextureParameter(const FMaterialParameterInfo & InParameterInfo,int32 InTextureIndex,int32 InTextureLayerIndex,int32 InPageTableLayerIndex,EMaterialSamplerType InSamplerType)
```

AST · строки 499–502

```
500 Инициализирует — : Super(InTextureIndex, InTextureLayerIndex, InPageTableLayerIndex, InSamplerType) , ParameterInfo(InParameterInfo)
502 Пустое тело функции.
```

<a id="sym-1338579"></a>

## FMaterialUniformExpressionTextureParameter::FMaterialUniformExpressionTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 504 · function

```
FMaterialUniformExpressionTextureParameter::FMaterialUniformExpressionTextureParameter(const FMaterialParameterInfo & InParameterInfo,int32 InTextureIndex,EMaterialSamplerType InSamplerType)
```

AST · строки 504–507

```
505 Инициализирует — : Super(InTextureIndex, InSamplerType) , ParameterInfo(InParameterInfo)
507 Пустое тело функции.
```

<a id="sym-1338580"></a>

## FMaterialUniformExpressionTextureParameter::GetTextureParameterUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 510 · function

```
class:FMaterialUniformExpressionTextureParameter * FMaterialUniformExpressionTextureParameter::GetTextureParameterUniformExpression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 510–510

```
510 Возвращает this
```

<a id="sym-1338581"></a>

## FMaterialUniformExpressionTextureParameter::GetTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 512 · function

```
void FMaterialUniformExpressionTextureParameter::GetTextureParameterInfo(FMaterialTextureParameterInfo & OutParameter) const
```

AST · строки 512–516

```
514 Вызывает Super::GetTextureParameterInfo(OutParameter)
515 Записывает в OutParameter.ParameterInfo значение ParameterInfo
```

<a id="sym-1338582"></a>

## FMaterialUniformExpressionTextureParameter::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 518 · function

```
bool FMaterialUniformExpressionTextureParameter::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 518–521

```
520 Возвращает false
```

<a id="sym-1338583"></a>

## FMaterialUniformExpressionTextureParameter::GetParameterName

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 523 · function

```
FName FMaterialUniformExpressionTextureParameter::GetParameterName() const
```

Возвращает результат ParameterInfo.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает ParameterInfo.GetName()
```

<a id="sym-1338584"></a>

## FMaterialUniformExpressionTextureParameter::GetParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 528 · function

```
const FHashedMaterialParameterInfo & FMaterialUniformExpressionTextureParameter::GetParameterInfo() const
```

Границы Ctags · строки 528–531

```
530 Возвращает ParameterInfo
```

<a id="sym-1338585"></a>

## FMaterialUniformExpressionTextureParameter::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 533 · function

```
bool FMaterialUniformExpressionTextureParameter::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 533–541

```
535 Если (GetType() != OtherExpression->GetType())
537   Возвращает false
539 Объявляет — FMaterialUniformExpressionTextureParameter* OtherParameter = (FMaterialUniformExpressionTextureParameter*)OtherExpression;
540 Возвращает ParameterInfo == OtherParameter->ParameterInfo && Super::IsIdentical(OtherParameter)
```

<a id="sym-1338586"></a>

## FMaterialUniformExpressionFlipBookTextureParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 554 · prototype

```
FMaterialUniformExpressionFlipBookTextureParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFlipBookTextureParameter)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338587"></a>

## FMaterialUniformExpressionFlipBookTextureParameter::FMaterialUniformExpressionFlipBookTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 557 · function

```
FMaterialUniformExpressionFlipBookTextureParameter::FMaterialUniformExpressionFlipBookTextureParameter()
```

AST · строки 557–557

```
557 Пустое тело функции.
```

<a id="sym-1338588"></a>

## FMaterialUniformExpressionFlipBookTextureParameter::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 559 · function

```
bool FMaterialUniformExpressionFlipBookTextureParameter::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 559–562

```
561 Возвращает false
```

<a id="sym-1338589"></a>

## FMaterialUniformExpressionExternalTextureParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 572 · prototype

```
FMaterialUniformExpressionExternalTextureParameter::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTextureParameter)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338590"></a>

## FMaterialUniformExpressionExternalTextureParameter::FMaterialUniformExpressionExternalTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 575 · prototype

```
FMaterialUniformExpressionExternalTextureParameter::FMaterialUniformExpressionExternalTextureParameter()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338413)

<a id="sym-1338591"></a>

## FMaterialUniformExpressionExternalTextureParameter::FMaterialUniformExpressionExternalTextureParameter

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 576 · prototype

```
FMaterialUniformExpressionExternalTextureParameter::FMaterialUniformExpressionExternalTextureParameter(FName InParameterName,int32 InTextureIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338414)

<a id="sym-1338592"></a>

## FMaterialUniformExpressionExternalTextureParameter::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 578 · prototype

```
bool FMaterialUniformExpressionExternalTextureParameter::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338416)

<a id="sym-1338593"></a>

## FMaterialUniformExpressionExternalTextureParameter::GetExternalTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 579 · prototype

```
void FMaterialUniformExpressionExternalTextureParameter::GetExternalTextureParameterInfo(FMaterialExternalTextureParameterInfo & OutParameter) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338415)

<a id="sym-1338594"></a>

## FMaterialUniformExpressionExternalTextureParameter::GetExternalTextureParameterUniformExpression

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 580 · function

```
FMaterialUniformExpressionExternalTextureParameter * FMaterialUniformExpressionExternalTextureParameter::GetExternalTextureParameterUniformExpression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 580–580

```
580 Возвращает this
```

<a id="sym-1338595"></a>

## FMaterialUniformExpressionExternalTextureParameter::GetParameterName

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 582 · function

```
FName FMaterialUniformExpressionExternalTextureParameter::GetParameterName() const
```

AST · строки 582–585

```
584 Возвращает ParameterName
```

<a id="sym-1338596"></a>

## FMaterialUniformExpressionSine::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 595 · prototype

```
FMaterialUniformExpressionSine::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSine)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338597"></a>

## FMaterialUniformExpressionSine::FMaterialUniformExpressionSine

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 598 · function

```
FMaterialUniformExpressionSine::FMaterialUniformExpressionSine()
```

AST · строки 598–598

```
598 Пустое тело функции.
```

<a id="sym-1338598"></a>

## FMaterialUniformExpressionSine::FMaterialUniformExpressionSine

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 599 · function

```
FMaterialUniformExpressionSine::FMaterialUniformExpressionSine(FMaterialUniformExpression * InX,bool bInIsCosine)
```

AST · строки 599–602

```
599 Инициализирует — : X(InX), bIsCosine(bInIsCosine)
602 Пустое тело функции.
```

<a id="sym-1338599"></a>

## FMaterialUniformExpressionSine::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 605 · function

```
void FMaterialUniformExpressionSine::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 605–609

```
607 Вызывает X->WriteNumberOpcodes(OutData)
608 Вызывает OutData.WriteOpcode(bIsCosine ? UE::Shader::EPreshaderOpcode::Cos : UE::Shader::EPreshaderOpcode::Sin)
```

<a id="sym-1338600"></a>

## FMaterialUniformExpressionSine::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 610 · function

```
bool FMaterialUniformExpressionSine::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает X->IsConstant()
```

<a id="sym-1338601"></a>

## FMaterialUniformExpressionSine::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 614 · function

```
bool FMaterialUniformExpressionSine::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 614–622

```
616 Если (GetType() != OtherExpression->GetType())
618   Возвращает false
620 Объявляет — FMaterialUniformExpressionSine* OtherSine = (FMaterialUniformExpressionSine*)OtherExpression;
621 Возвращает X->IsIdentical(OtherSine->X) && bIsCosine == OtherSine->bIsCosine
```

<a id="sym-1338602"></a>

## FMaterialUniformExpressionSine::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 624 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionSine::GetChildren() const
```

AST · строки 624–627

```
626 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338603"></a>

## FMaterialUniformExpressionTrigMath::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 651 · prototype

```
FMaterialUniformExpressionTrigMath::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTrigMath)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338604"></a>

## FMaterialUniformExpressionTrigMath::FMaterialUniformExpressionTrigMath

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 654 · function

```
FMaterialUniformExpressionTrigMath::FMaterialUniformExpressionTrigMath()
```

AST · строки 654–654

```
654 Пустое тело функции.
```

<a id="sym-1338605"></a>

## FMaterialUniformExpressionTrigMath::FMaterialUniformExpressionTrigMath

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 655 · function

```
FMaterialUniformExpressionTrigMath::FMaterialUniformExpressionTrigMath(FMaterialUniformExpression * InX,ETrigMathOperation InOp)
```

AST · строки 655–659

```
655 Инициализирует — : X(InX), Y(InX), Op(InOp)
659 Пустое тело функции.
```

<a id="sym-1338606"></a>

## FMaterialUniformExpressionTrigMath::FMaterialUniformExpressionTrigMath

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 661 · function

```
FMaterialUniformExpressionTrigMath::FMaterialUniformExpressionTrigMath(FMaterialUniformExpression * InX,FMaterialUniformExpression * InY,ETrigMathOperation InOp)
```

AST · строки 661–665

```
661 Инициализирует — : X(InX), Y(InY), Op(InOp)
665 Пустое тело функции.
```

<a id="sym-1338607"></a>

## FMaterialUniformExpressionTrigMath::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 668 · function

```
void FMaterialUniformExpressionTrigMath::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 668–686

```
670 Вызывает X->WriteNumberOpcodes(OutData)
671 Если (Op == TMO_Atan2)
673   Вызывает Y->WriteNumberOpcodes(OutData)
675 Выбор ветви — switch (Op)
677   Ветка TMO_Sin
677     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Sin)
677     Выходит из ближайшего цикла или switch — break;
678   Ветка TMO_Cos
678     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Cos)
678     Выходит из ближайшего цикла или switch — break;
679   Ветка TMO_Tan
679     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Tan)
679     Выходит из ближайшего цикла или switch — break;
680   Ветка TMO_Asin
680     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Asin)
680     Выходит из ближайшего цикла или switch — break;
681   Ветка TMO_Acos
681     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Acos)
681     Выходит из ближайшего цикла или switch — break;
682   Ветка TMO_Atan
682     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Atan)
682     Выходит из ближайшего цикла или switch — break;
683   Ветка TMO_Atan2
683     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Atan2)
683     Выходит из ближайшего цикла или switch — break;
684   Ветка default
684     Вызывает checkNoEntry()
684     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338608"></a>

## FMaterialUniformExpressionTrigMath::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 688 · function

```
bool FMaterialUniformExpressionTrigMath::IsConstant() const
```

AST · строки 688–691

```
690 Возвращает X->IsConstant() && Y->IsConstant()
```

<a id="sym-1338609"></a>

## FMaterialUniformExpressionTrigMath::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 692 · function

```
bool FMaterialUniformExpressionTrigMath::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 692–700

```
694 Если (GetType() != OtherExpression->GetType())
696   Возвращает false
698 Объявляет — FMaterialUniformExpressionTrigMath* OtherTrig = (FMaterialUniformExpressionTrigMath*)OtherExpression;
699 Возвращает X->IsIdentical(OtherTrig->X) && Y->IsIdentical(OtherTrig->Y) && Op == OtherTrig->Op
```

<a id="sym-1338610"></a>

## FMaterialUniformExpressionTrigMath::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 702 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionTrigMath::GetChildren() const
```

AST · строки 702–705

```
704 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 2)
```

<a id="sym-1338611"></a>

## FMaterialUniformExpressionSquareRoot::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 717 · prototype

```
FMaterialUniformExpressionSquareRoot::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSquareRoot)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338612"></a>

## FMaterialUniformExpressionSquareRoot::FMaterialUniformExpressionSquareRoot

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 720 · function

```
FMaterialUniformExpressionSquareRoot::FMaterialUniformExpressionSquareRoot()
```

AST · строки 720–720

```
720 Пустое тело функции.
```

<a id="sym-1338613"></a>

## FMaterialUniformExpressionSquareRoot::FMaterialUniformExpressionSquareRoot

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 721 · function

```
FMaterialUniformExpressionSquareRoot::FMaterialUniformExpressionSquareRoot(FMaterialUniformExpression * InX)
```

AST · строки 721–723

```
721 Инициализирует — : X(InX)
723 Пустое тело функции.
```

<a id="sym-1338614"></a>

## FMaterialUniformExpressionSquareRoot::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 726 · function

```
void FMaterialUniformExpressionSquareRoot::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 726–730

```
728 Вызывает X->WriteNumberOpcodes(OutData)
729 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Sqrt)
```

<a id="sym-1338615"></a>

## FMaterialUniformExpressionSquareRoot::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 731 · function

```
bool FMaterialUniformExpressionSquareRoot::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает X->IsConstant()
```

<a id="sym-1338616"></a>

## FMaterialUniformExpressionSquareRoot::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 735 · function

```
bool FMaterialUniformExpressionSquareRoot::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 735–743

```
737 Если (GetType() != OtherExpression->GetType())
739   Возвращает false
741 Объявляет — FMaterialUniformExpressionSquareRoot* OtherSqrt = (FMaterialUniformExpressionSquareRoot*)OtherExpression;
742 Возвращает X->IsIdentical(OtherSqrt->X)
```

<a id="sym-1338617"></a>

## FMaterialUniformExpressionSquareRoot::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 745 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionSquareRoot::GetChildren() const
```

AST · строки 745–748

```
747 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338618"></a>

## FMaterialUniformExpressionRcp::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 758 · prototype

```
FMaterialUniformExpressionRcp::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionRcp)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338619"></a>

## FMaterialUniformExpressionRcp::FMaterialUniformExpressionRcp

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 761 · function

```
FMaterialUniformExpressionRcp::FMaterialUniformExpressionRcp()
```

AST · строки 761–761

```
761 Пустое тело функции.
```

<a id="sym-1338620"></a>

## FMaterialUniformExpressionRcp::FMaterialUniformExpressionRcp

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 762 · function

```
FMaterialUniformExpressionRcp::FMaterialUniformExpressionRcp(FMaterialUniformExpression * InX)
```

AST · строки 762–764

```
762 Инициализирует — : X(InX)
764 Пустое тело функции.
```

<a id="sym-1338621"></a>

## FMaterialUniformExpressionRcp::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 767 · function

```
void FMaterialUniformExpressionRcp::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 767–771

```
769 Вызывает X->WriteNumberOpcodes(OutData)
770 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Rcp)
```

<a id="sym-1338622"></a>

## FMaterialUniformExpressionRcp::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 772 · function

```
bool FMaterialUniformExpressionRcp::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–775

```
774 Возвращает X->IsConstant()
```

<a id="sym-1338623"></a>

## FMaterialUniformExpressionRcp::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 776 · function

```
bool FMaterialUniformExpressionRcp::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 776–784

```
778 Если (GetType() != OtherExpression->GetType())
780   Возвращает false
782 Объявляет — FMaterialUniformExpressionRcp* OtherRcp = (FMaterialUniformExpressionRcp*)OtherExpression;
783 Возвращает X->IsIdentical(OtherRcp->X)
```

<a id="sym-1338624"></a>

## FMaterialUniformExpressionRcp::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 786 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionRcp::GetChildren() const
```

AST · строки 786–789

```
788 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338625"></a>

## FMaterialUniformExpressionLength::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 799 · prototype

```
FMaterialUniformExpressionLength::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionLength)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338626"></a>

## FMaterialUniformExpressionLength::FMaterialUniformExpressionLength

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 802 · function

```
FMaterialUniformExpressionLength::FMaterialUniformExpressionLength()
```

AST · строки 802–802

```
802 Инициализирует — : ValueType(MCT_Float)
802 Пустое тело функции.
```

<a id="sym-1338627"></a>

## FMaterialUniformExpressionLength::FMaterialUniformExpressionLength

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 803 · function

```
FMaterialUniformExpressionLength::FMaterialUniformExpressionLength(FMaterialUniformExpression * InX,uint32 InValueType=MCT_Float)
```

AST · строки 803–806

```
803 Инициализирует — : X(InX), ValueType(InValueType)
806 Пустое тело функции.
```

<a id="sym-1338628"></a>

## FMaterialUniformExpressionLength::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 809 · function

```
void FMaterialUniformExpressionLength::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 809–813

```
811 Вызывает X->WriteNumberOpcodes(OutData)
812 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Length)
```

<a id="sym-1338629"></a>

## FMaterialUniformExpressionLength::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 814 · function

```
bool FMaterialUniformExpressionLength::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–817

```
816 Возвращает X->IsConstant()
```

<a id="sym-1338630"></a>

## FMaterialUniformExpressionLength::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 818 · function

```
bool FMaterialUniformExpressionLength::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 818–826

```
820 Если (GetType() != OtherExpression->GetType())
822   Возвращает false
824 Объявляет — FMaterialUniformExpressionLength* OtherSqrt = (FMaterialUniformExpressionLength*)OtherExpression;
825 Возвращает X->IsIdentical(OtherSqrt->X) && ValueType == OtherSqrt->ValueType
```

<a id="sym-1338631"></a>

## FMaterialUniformExpressionLength::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 828 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionLength::GetChildren() const
```

AST · строки 828–831

```
830 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338632"></a>

## FMaterialUniformExpressionNormalize::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 842 · prototype

```
FMaterialUniformExpressionNormalize::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionNormalize)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338633"></a>

## FMaterialUniformExpressionNormalize::FMaterialUniformExpressionNormalize

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 845 · function

```
FMaterialUniformExpressionNormalize::FMaterialUniformExpressionNormalize()
```

AST · строки 845–845

```
845 Пустое тело функции.
```

<a id="sym-1338634"></a>

## FMaterialUniformExpressionNormalize::FMaterialUniformExpressionNormalize

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 846 · function

```
FMaterialUniformExpressionNormalize::FMaterialUniformExpressionNormalize(FMaterialUniformExpression * InX)
```

AST · строки 846–847

```
846 Инициализирует — : X(InX)
847 Пустое тело функции.
```

<a id="sym-1338635"></a>

## FMaterialUniformExpressionNormalize::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 850 · function

```
void FMaterialUniformExpressionNormalize::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 850–854

```
852 Вызывает X->WriteNumberOpcodes(OutData)
853 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Normalize)
```

<a id="sym-1338636"></a>

## FMaterialUniformExpressionNormalize::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 855 · function

```
bool FMaterialUniformExpressionNormalize::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает X->IsConstant()
```

<a id="sym-1338637"></a>

## FMaterialUniformExpressionNormalize::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 859 · function

```
bool FMaterialUniformExpressionNormalize::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 859–867

```
861 Если (GetType() != OtherExpression->GetType())
863   Возвращает false
865 Объявляет — FMaterialUniformExpressionNormalize* OtherSqrt = (FMaterialUniformExpressionNormalize*)OtherExpression;
866 Возвращает X->IsIdentical(OtherSqrt->X)
```

<a id="sym-1338638"></a>

## FMaterialUniformExpressionNormalize::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 869 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionNormalize::GetChildren() const
```

AST · строки 869–872

```
871 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338639"></a>

## FMaterialUniformExpressionExponential::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 882 · prototype

```
FMaterialUniformExpressionExponential::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExponential)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338640"></a>

## FMaterialUniformExpressionExponential::FMaterialUniformExpressionExponential

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 885 · function

```
FMaterialUniformExpressionExponential::FMaterialUniformExpressionExponential()
```

AST · строки 885–886

```
886 Пустое тело функции.
```

<a id="sym-1338641"></a>

## FMaterialUniformExpressionExponential::FMaterialUniformExpressionExponential

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 887 · function

```
FMaterialUniformExpressionExponential::FMaterialUniformExpressionExponential(FMaterialUniformExpression * InX)
```

AST · строки 887–889

```
887 Инициализирует — : X(InX)
889 Пустое тело функции.
```

<a id="sym-1338642"></a>

## FMaterialUniformExpressionExponential::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 892 · function

```
void FMaterialUniformExpressionExponential::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 892–896

```
894 Вызывает X->WriteNumberOpcodes(OutData)
895 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Exp)
```

<a id="sym-1338643"></a>

## FMaterialUniformExpressionExponential::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 897 · function

```
bool FMaterialUniformExpressionExponential::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–900

```
899 Возвращает X->IsConstant()
```

<a id="sym-1338644"></a>

## FMaterialUniformExpressionExponential::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 901 · function

```
bool FMaterialUniformExpressionExponential::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 901–910

```
903 Если (GetType() != OtherExpression->GetType())
905   Возвращает false
908 Объявляет — const FMaterialUniformExpressionExponential* OtherExp = static_cast<const FMaterialUniformExpressionExponential*>(OtherExpression);
909 Возвращает X->IsIdentical(OtherExp->X)
```

<a id="sym-1338645"></a>

## FMaterialUniformExpressionExponential::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 912 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionExponential::GetChildren() const
```

AST · строки 912–915

```
914 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338646"></a>

## FMaterialUniformExpressionExponential2::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 925 · prototype

```
FMaterialUniformExpressionExponential2::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExponential2)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338647"></a>

## FMaterialUniformExpressionExponential2::FMaterialUniformExpressionExponential2

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 928 · function

```
FMaterialUniformExpressionExponential2::FMaterialUniformExpressionExponential2()
```

AST · строки 928–929

```
929 Пустое тело функции.
```

<a id="sym-1338648"></a>

## FMaterialUniformExpressionExponential2::FMaterialUniformExpressionExponential2

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 930 · function

```
FMaterialUniformExpressionExponential2::FMaterialUniformExpressionExponential2(FMaterialUniformExpression * InX)
```

AST · строки 930–932

```
930 Инициализирует — : X(InX)
932 Пустое тело функции.
```

<a id="sym-1338649"></a>

## FMaterialUniformExpressionExponential2::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 935 · function

```
void FMaterialUniformExpressionExponential2::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 935–939

```
937 Вызывает X->WriteNumberOpcodes(OutData)
938 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Exp2)
```

<a id="sym-1338650"></a>

## FMaterialUniformExpressionExponential2::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 940 · function

```
bool FMaterialUniformExpressionExponential2::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–943

```
942 Возвращает X->IsConstant()
```

<a id="sym-1338651"></a>

## FMaterialUniformExpressionExponential2::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 944 · function

```
bool FMaterialUniformExpressionExponential2::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 944–953

```
946 Если (GetType() != OtherExpression->GetType())
948   Возвращает false
951 Объявляет — const FMaterialUniformExpressionExponential2* OtherExp2= static_cast<const FMaterialUniformExpressionExponential2*>(OtherExpression);
952 Возвращает X->IsIdentical(OtherExp2->X)
```

<a id="sym-1338652"></a>

## FMaterialUniformExpressionExponential2::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 955 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionExponential2::GetChildren() const
```

AST · строки 955–958

```
957 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338653"></a>

## FMaterialUniformExpressionLogarithm::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 968 · prototype

```
FMaterialUniformExpressionLogarithm::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionLogarithm)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338654"></a>

## FMaterialUniformExpressionLogarithm::FMaterialUniformExpressionLogarithm

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 971 · function

```
FMaterialUniformExpressionLogarithm::FMaterialUniformExpressionLogarithm()
```

AST · строки 971–972

```
972 Пустое тело функции.
```

<a id="sym-1338655"></a>

## FMaterialUniformExpressionLogarithm::FMaterialUniformExpressionLogarithm

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 973 · function

```
FMaterialUniformExpressionLogarithm::FMaterialUniformExpressionLogarithm(FMaterialUniformExpression * InX)
```

AST · строки 973–975

```
973 Инициализирует — : X(InX)
975 Пустое тело функции.
```

<a id="sym-1338656"></a>

## FMaterialUniformExpressionLogarithm::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 978 · function

```
void FMaterialUniformExpressionLogarithm::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 978–982

```
980 Вызывает X->WriteNumberOpcodes(OutData)
981 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Log)
```

<a id="sym-1338657"></a>

## FMaterialUniformExpressionLogarithm::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 983 · function

```
bool FMaterialUniformExpressionLogarithm::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает X->IsConstant()
```

<a id="sym-1338658"></a>

## FMaterialUniformExpressionLogarithm::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 987 · function

```
bool FMaterialUniformExpressionLogarithm::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 987–996

```
989 Если (GetType() != OtherExpression->GetType())
991   Возвращает false
994 Объявляет — const FMaterialUniformExpressionLogarithm* OtherLog = static_cast<const FMaterialUniformExpressionLogarithm*>(OtherExpression);
995 Возвращает X->IsIdentical(OtherLog->X)
```

<a id="sym-1338659"></a>

## FMaterialUniformExpressionLogarithm::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 998 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionLogarithm::GetChildren() const
```

AST · строки 998–1001

```
1000 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338660"></a>

## FMaterialUniformExpressionLogarithm2::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1011 · prototype

```
FMaterialUniformExpressionLogarithm2::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionLogarithm2)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338661"></a>

## FMaterialUniformExpressionLogarithm2::FMaterialUniformExpressionLogarithm2

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1014 · function

```
FMaterialUniformExpressionLogarithm2::FMaterialUniformExpressionLogarithm2()
```

AST · строки 1014–1014

```
1014 Пустое тело функции.
```

<a id="sym-1338662"></a>

## FMaterialUniformExpressionLogarithm2::FMaterialUniformExpressionLogarithm2

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1015 · function

```
FMaterialUniformExpressionLogarithm2::FMaterialUniformExpressionLogarithm2(FMaterialUniformExpression * InX)
```

AST · строки 1015–1017

```
1015 Инициализирует — : X(InX)
1017 Пустое тело функции.
```

<a id="sym-1338663"></a>

## FMaterialUniformExpressionLogarithm2::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1020 · function

```
void FMaterialUniformExpressionLogarithm2::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1020–1024

```
1022 Вызывает X->WriteNumberOpcodes(OutData)
1023 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Log2)
```

<a id="sym-1338664"></a>

## FMaterialUniformExpressionLogarithm2::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1025 · function

```
bool FMaterialUniformExpressionLogarithm2::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1025–1028

```
1027 Возвращает X->IsConstant()
```

<a id="sym-1338665"></a>

## FMaterialUniformExpressionLogarithm2::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1029 · function

```
bool FMaterialUniformExpressionLogarithm2::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1029–1038

```
1031 Если (GetType() != OtherExpression->GetType())
1033   Возвращает false
1036 Объявляет — auto OtherLog = static_cast<const FMaterialUniformExpressionLogarithm2 *>(OtherExpression);
1037 Возвращает X->IsIdentical(OtherLog->X)
```

<a id="sym-1338666"></a>

## FMaterialUniformExpressionLogarithm2::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1040 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionLogarithm2::GetChildren() const
```

AST · строки 1040–1043

```
1042 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338667"></a>

## FMaterialUniformExpressionLogarithm10::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1053 · prototype

```
FMaterialUniformExpressionLogarithm10::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionLogarithm10)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338668"></a>

## FMaterialUniformExpressionLogarithm10::FMaterialUniformExpressionLogarithm10

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1056 · function

```
FMaterialUniformExpressionLogarithm10::FMaterialUniformExpressionLogarithm10()
```

AST · строки 1056–1056

```
1056 Пустое тело функции.
```

<a id="sym-1338669"></a>

## FMaterialUniformExpressionLogarithm10::FMaterialUniformExpressionLogarithm10

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1057 · function

```
FMaterialUniformExpressionLogarithm10::FMaterialUniformExpressionLogarithm10(FMaterialUniformExpression * InX)
```

AST · строки 1057–1059

```
1057 Инициализирует — : X(InX)
1059 Пустое тело функции.
```

<a id="sym-1338670"></a>

## FMaterialUniformExpressionLogarithm10::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1062 · function

```
void FMaterialUniformExpressionLogarithm10::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1062–1066

```
1064 Вызывает X->WriteNumberOpcodes(OutData)
1065 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Log10)
```

<a id="sym-1338671"></a>

## FMaterialUniformExpressionLogarithm10::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1067 · function

```
bool FMaterialUniformExpressionLogarithm10::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1067–1070

```
1069 Возвращает X->IsConstant()
```

<a id="sym-1338672"></a>

## FMaterialUniformExpressionLogarithm10::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1071 · function

```
bool FMaterialUniformExpressionLogarithm10::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1071–1080

```
1073 Если (GetType() != OtherExpression->GetType())
1075   Возвращает false
1078 Объявляет — auto OtherLog = static_cast<const FMaterialUniformExpressionLogarithm10*>(OtherExpression);
1079 Возвращает X->IsIdentical(OtherLog->X)
```

<a id="sym-1338673"></a>

## FMaterialUniformExpressionLogarithm10::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1082 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionLogarithm10::GetChildren() const
```

AST · строки 1082–1085

```
1084 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338674"></a>

## FMaterialUniformExpressionFoldedMath::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1105 · prototype

```
FMaterialUniformExpressionFoldedMath::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFoldedMath)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338675"></a>

## FMaterialUniformExpressionFoldedMath::FMaterialUniformExpressionFoldedMath

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1108 · function

```
FMaterialUniformExpressionFoldedMath::FMaterialUniformExpressionFoldedMath()
```

AST · строки 1108–1108

```
1108 Инициализирует — : ValueType(MCT_Float)
1108 Пустое тело функции.
```

<a id="sym-1338676"></a>

## FMaterialUniformExpressionFoldedMath::FMaterialUniformExpressionFoldedMath

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1109 · function

```
FMaterialUniformExpressionFoldedMath::FMaterialUniformExpressionFoldedMath(FMaterialUniformExpression * InA,FMaterialUniformExpression * InB,uint8 InOp,uint32 InValueType=MCT_Float)
```

AST · строки 1109–1114

```
1109 Инициализирует — : A(InA), B(InB), ValueType(InValueType), Op(InOp)
1114 Пустое тело функции.
```

<a id="sym-1338677"></a>

## FMaterialUniformExpressionFoldedMath::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1117 · function

```
void FMaterialUniformExpressionFoldedMath::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1117–1132

```
1119 Вызывает A->WriteNumberOpcodes(OutData)
1120 Вызывает B->WriteNumberOpcodes(OutData)
1122 Выбор ветви — switch (Op)
1124   Ветка FMO_Add
1124     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Add)
1124     Выходит из ближайшего цикла или switch — break;
1125   Ветка FMO_Sub
1125     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Sub)
1125     Выходит из ближайшего цикла или switch — break;
1126   Ветка FMO_Mul
1126     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Mul)
1126     Выходит из ближайшего цикла или switch — break;
1127   Ветка FMO_Div
1127     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Div)
1127     Выходит из ближайшего цикла или switch — break;
1128   Ветка FMO_Dot
1128     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Dot)
1128     Выходит из ближайшего цикла или switch — break;
1129   Ветка FMO_Cross
1129     Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Cross)
1129     Выходит из ближайшего цикла или switch — break;
1130   Ветка default
1130     Вызывает checkNoEntry()
1130     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338678"></a>

## FMaterialUniformExpressionFoldedMath::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1134 · function

```
bool FMaterialUniformExpressionFoldedMath::IsConstant() const
```

AST · строки 1134–1137

```
1136 Возвращает A->IsConstant() && B->IsConstant()
```

<a id="sym-1338679"></a>

## FMaterialUniformExpressionFoldedMath::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1138 · function

```
bool FMaterialUniformExpressionFoldedMath::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1138–1146

```
1140 Если (GetType() != OtherExpression->GetType())
1142   Возвращает false
1144 Объявляет — FMaterialUniformExpressionFoldedMath* OtherMath = (FMaterialUniformExpressionFoldedMath*)OtherExpression;
1145 Возвращает A->IsIdentical(OtherMath->A) && B->IsIdentical(OtherMath->B) && Op == OtherMath->Op && ValueType == OtherMath->ValueType
```

<a id="sym-1338680"></a>

## FMaterialUniformExpressionFoldedMath::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1148 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionFoldedMath::GetChildren() const
```

AST · строки 1148–1151

```
1150 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&A, 2)
```

<a id="sym-1338681"></a>

## FMaterialUniformExpressionPeriodic::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1165 · prototype

```
FMaterialUniformExpressionPeriodic::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionPeriodic)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338682"></a>

## FMaterialUniformExpressionPeriodic::FMaterialUniformExpressionPeriodic

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1168 · function

```
FMaterialUniformExpressionPeriodic::FMaterialUniformExpressionPeriodic()
```

AST · строки 1168–1168

```
1168 Пустое тело функции.
```

<a id="sym-1338683"></a>

## FMaterialUniformExpressionPeriodic::FMaterialUniformExpressionPeriodic

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1169 · function

```
FMaterialUniformExpressionPeriodic::FMaterialUniformExpressionPeriodic(FMaterialUniformExpression * InX)
```

AST · строки 1169–1171

```
1169 Инициализирует — : X(InX)
1171 Пустое тело функции.
```

<a id="sym-1338684"></a>

## FMaterialUniformExpressionPeriodic::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1174 · function

```
void FMaterialUniformExpressionPeriodic::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1174–1178

```
1176 Вызывает X->WriteNumberOpcodes(OutData)
1177 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Fractional)
```

<a id="sym-1338685"></a>

## FMaterialUniformExpressionPeriodic::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1179 · function

```
bool FMaterialUniformExpressionPeriodic::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1179–1182

```
1181 Возвращает X->IsConstant()
```

<a id="sym-1338686"></a>

## FMaterialUniformExpressionPeriodic::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1183 · function

```
bool FMaterialUniformExpressionPeriodic::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1183–1191

```
1185 Если (GetType() != OtherExpression->GetType())
1187   Возвращает false
1189 Объявляет — FMaterialUniformExpressionPeriodic* OtherPeriodic = (FMaterialUniformExpressionPeriodic*)OtherExpression;
1190 Возвращает X->IsIdentical(OtherPeriodic->X)
```

<a id="sym-1338687"></a>

## FMaterialUniformExpressionPeriodic::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1193 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionPeriodic::GetChildren() const
```

AST · строки 1193–1196

```
1195 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338688"></a>

## FMaterialUniformExpressionAppendVector::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1206 · prototype

```
FMaterialUniformExpressionAppendVector::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionAppendVector)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338689"></a>

## FMaterialUniformExpressionAppendVector::FMaterialUniformExpressionAppendVector

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1209 · function

```
FMaterialUniformExpressionAppendVector::FMaterialUniformExpressionAppendVector()
```

AST · строки 1209–1209

```
1209 Пустое тело функции.
```

<a id="sym-1338690"></a>

## FMaterialUniformExpressionAppendVector::FMaterialUniformExpressionAppendVector

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1210 · function

```
FMaterialUniformExpressionAppendVector::FMaterialUniformExpressionAppendVector(FMaterialUniformExpression * InA,FMaterialUniformExpression * InB,uint32 InNumComponentsA)
```

AST · строки 1210–1214

```
1210 Инициализирует — : A(InA), B(InB), NumComponentsA(InNumComponentsA)
1214 Пустое тело функции.
```

<a id="sym-1338691"></a>

## FMaterialUniformExpressionAppendVector::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1217 · function

```
void FMaterialUniformExpressionAppendVector::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1217–1222

```
1219 Вызывает A->WriteNumberOpcodes(OutData)
1220 Вызывает B->WriteNumberOpcodes(OutData)
1221 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::AppendVector)
```

<a id="sym-1338692"></a>

## FMaterialUniformExpressionAppendVector::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1223 · function

```
bool FMaterialUniformExpressionAppendVector::IsConstant() const
```

AST · строки 1223–1226

```
1225 Возвращает A->IsConstant() && B->IsConstant()
```

<a id="sym-1338693"></a>

## FMaterialUniformExpressionAppendVector::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1227 · function

```
bool FMaterialUniformExpressionAppendVector::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1227–1235

```
1229 Если (GetType() != OtherExpression->GetType())
1231   Возвращает false
1233 Объявляет — FMaterialUniformExpressionAppendVector* OtherAppend = (FMaterialUniformExpressionAppendVector*)OtherExpression;
1234 Возвращает A->IsIdentical(OtherAppend->A) && B->IsIdentical(OtherAppend->B) && NumComponentsA == OtherAppend->NumComponentsA
```

<a id="sym-1338694"></a>

## FMaterialUniformExpressionAppendVector::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1237 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionAppendVector::GetChildren() const
```

AST · строки 1237–1240

```
1239 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&A, 2)
```

<a id="sym-1338695"></a>

## FMaterialUniformExpressionMin::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1252 · prototype

```
FMaterialUniformExpressionMin::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionMin)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338696"></a>

## FMaterialUniformExpressionMin::FMaterialUniformExpressionMin

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1255 · function

```
FMaterialUniformExpressionMin::FMaterialUniformExpressionMin()
```

AST · строки 1255–1255

```
1255 Пустое тело функции.
```

<a id="sym-1338697"></a>

## FMaterialUniformExpressionMin::FMaterialUniformExpressionMin

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1256 · function

```
FMaterialUniformExpressionMin::FMaterialUniformExpressionMin(FMaterialUniformExpression * InA,FMaterialUniformExpression * InB)
```

AST · строки 1256–1259

```
1256 Инициализирует — : A(InA), B(InB)
1259 Пустое тело функции.
```

<a id="sym-1338698"></a>

## FMaterialUniformExpressionMin::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1262 · function

```
void FMaterialUniformExpressionMin::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1262–1267

```
1264 Вызывает A->WriteNumberOpcodes(OutData)
1265 Вызывает B->WriteNumberOpcodes(OutData)
1266 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Min)
```

<a id="sym-1338699"></a>

## FMaterialUniformExpressionMin::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1268 · function

```
bool FMaterialUniformExpressionMin::IsConstant() const
```

AST · строки 1268–1271

```
1270 Возвращает A->IsConstant() && B->IsConstant()
```

<a id="sym-1338700"></a>

## FMaterialUniformExpressionMin::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1272 · function

```
bool FMaterialUniformExpressionMin::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1272–1280

```
1274 Если (GetType() != OtherExpression->GetType())
1276   Возвращает false
1278 Объявляет — FMaterialUniformExpressionMin* OtherMin = (FMaterialUniformExpressionMin*)OtherExpression;
1279 Возвращает A->IsIdentical(OtherMin->A) && B->IsIdentical(OtherMin->B)
```

<a id="sym-1338701"></a>

## FMaterialUniformExpressionMin::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1282 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionMin::GetChildren() const
```

AST · строки 1282–1285

```
1284 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&A, 2)
```

<a id="sym-1338702"></a>

## FMaterialUniformExpressionMax::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1296 · prototype

```
FMaterialUniformExpressionMax::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionMax)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338703"></a>

## FMaterialUniformExpressionMax::FMaterialUniformExpressionMax

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1299 · function

```
FMaterialUniformExpressionMax::FMaterialUniformExpressionMax()
```

AST · строки 1299–1299

```
1299 Пустое тело функции.
```

<a id="sym-1338704"></a>

## FMaterialUniformExpressionMax::FMaterialUniformExpressionMax

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1300 · function

```
FMaterialUniformExpressionMax::FMaterialUniformExpressionMax(FMaterialUniformExpression * InA,FMaterialUniformExpression * InB)
```

AST · строки 1300–1303

```
1300 Инициализирует — : A(InA), B(InB)
1303 Пустое тело функции.
```

<a id="sym-1338705"></a>

## FMaterialUniformExpressionMax::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1306 · function

```
void FMaterialUniformExpressionMax::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1306–1311

```
1308 Вызывает A->WriteNumberOpcodes(OutData)
1309 Вызывает B->WriteNumberOpcodes(OutData)
1310 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Max)
```

<a id="sym-1338706"></a>

## FMaterialUniformExpressionMax::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1312 · function

```
bool FMaterialUniformExpressionMax::IsConstant() const
```

AST · строки 1312–1315

```
1314 Возвращает A->IsConstant() && B->IsConstant()
```

<a id="sym-1338707"></a>

## FMaterialUniformExpressionMax::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1316 · function

```
bool FMaterialUniformExpressionMax::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1316–1324

```
1318 Если (GetType() != OtherExpression->GetType())
1320   Возвращает false
1322 Объявляет — FMaterialUniformExpressionMax* OtherMax = (FMaterialUniformExpressionMax*)OtherExpression;
1323 Возвращает A->IsIdentical(OtherMax->A) && B->IsIdentical(OtherMax->B)
```

<a id="sym-1338708"></a>

## FMaterialUniformExpressionMax::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1326 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionMax::GetChildren() const
```

AST · строки 1326–1329

```
1328 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&A, 2)
```

<a id="sym-1338709"></a>

## FMaterialUniformExpressionClamp::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1340 · prototype

```
FMaterialUniformExpressionClamp::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionClamp)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338710"></a>

## FMaterialUniformExpressionClamp::FMaterialUniformExpressionClamp

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1343 · function

```
FMaterialUniformExpressionClamp::FMaterialUniformExpressionClamp()
```

AST · строки 1343–1343

```
1343 Пустое тело функции.
```

<a id="sym-1338711"></a>

## FMaterialUniformExpressionClamp::FMaterialUniformExpressionClamp

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1344 · function

```
FMaterialUniformExpressionClamp::FMaterialUniformExpressionClamp(FMaterialUniformExpression * InInput,FMaterialUniformExpression * InMin,FMaterialUniformExpression * InMax)
```

AST · строки 1344–1348

```
1344 Инициализирует — : Input(InInput), Min(InMin), Max(InMax)
1348 Пустое тело функции.
```

<a id="sym-1338712"></a>

## FMaterialUniformExpressionClamp::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1351 · function

```
void FMaterialUniformExpressionClamp::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1351–1357

```
1353 Вызывает Input->WriteNumberOpcodes(OutData)
1354 Вызывает Min->WriteNumberOpcodes(OutData)
1355 Вызывает Max->WriteNumberOpcodes(OutData)
1356 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Clamp)
```

<a id="sym-1338713"></a>

## FMaterialUniformExpressionClamp::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1358 · function

```
bool FMaterialUniformExpressionClamp::IsConstant() const
```

AST · строки 1358–1361

```
1360 Возвращает Input->IsConstant() && Min->IsConstant() && Max->IsConstant()
```

<a id="sym-1338714"></a>

## FMaterialUniformExpressionClamp::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1362 · function

```
bool FMaterialUniformExpressionClamp::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1362–1370

```
1364 Если (GetType() != OtherExpression->GetType())
1366   Возвращает false
1368 Объявляет — FMaterialUniformExpressionClamp* OtherClamp = (FMaterialUniformExpressionClamp*)OtherExpression;
1369 Возвращает Input->IsIdentical(OtherClamp->Input) && Min->IsIdentical(OtherClamp->Min) && Max->IsIdentical(OtherClamp->Max)
```

<a id="sym-1338715"></a>

## FMaterialUniformExpressionClamp::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1372 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionClamp::GetChildren() const
```

AST · строки 1372–1375

```
1374 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&Input, 3)
```

<a id="sym-1338716"></a>

## FMaterialUniformExpressionSaturate::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1387 · prototype

```
FMaterialUniformExpressionSaturate::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSaturate)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338717"></a>

## FMaterialUniformExpressionSaturate::FMaterialUniformExpressionSaturate

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1390 · function

```
FMaterialUniformExpressionSaturate::FMaterialUniformExpressionSaturate()
```

AST · строки 1390–1390

```
1390 Пустое тело функции.
```

<a id="sym-1338718"></a>

## FMaterialUniformExpressionSaturate::FMaterialUniformExpressionSaturate

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1391 · function

```
FMaterialUniformExpressionSaturate::FMaterialUniformExpressionSaturate(FMaterialUniformExpression * InInput)
```

AST · строки 1391–1393

```
1391 Инициализирует — : Input(InInput)
1393 Пустое тело функции.
```

<a id="sym-1338719"></a>

## FMaterialUniformExpressionSaturate::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1396 · function

```
void FMaterialUniformExpressionSaturate::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1396–1400

```
1398 Вызывает Input->WriteNumberOpcodes(OutData)
1399 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Saturate)
```

<a id="sym-1338720"></a>

## FMaterialUniformExpressionSaturate::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1401 · function

```
bool FMaterialUniformExpressionSaturate::IsConstant() const
```

Возвращает результат Input->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1401–1404

```
1403 Возвращает Input->IsConstant()
```

<a id="sym-1338721"></a>

## FMaterialUniformExpressionSaturate::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1405 · function

```
bool FMaterialUniformExpressionSaturate::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1405–1413

```
1407 Если (GetType() != OtherExpression->GetType())
1409   Возвращает false
1411 Объявляет — FMaterialUniformExpressionSaturate* OtherClamp = (FMaterialUniformExpressionSaturate*)OtherExpression;
1412 Возвращает Input->IsIdentical(OtherClamp->Input)
```

<a id="sym-1338722"></a>

## FMaterialUniformExpressionSaturate::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1415 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionSaturate::GetChildren() const
```

AST · строки 1415–1418

```
1417 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&Input, 1)
```

<a id="sym-1338723"></a>

## FMaterialUniformExpressionComponentSwizzle::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1426 · prototype

```
FMaterialUniformExpressionComponentSwizzle::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionComponentSwizzle)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338724"></a>

## FMaterialUniformExpressionComponentSwizzle::FMaterialUniformExpressionComponentSwizzle

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1429 · function

```
FMaterialUniformExpressionComponentSwizzle::FMaterialUniformExpressionComponentSwizzle()
```

AST · строки 1429–1429

```
1429 Пустое тело функции.
```

<a id="sym-1338725"></a>

## FMaterialUniformExpressionComponentSwizzle::FMaterialUniformExpressionComponentSwizzle

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1430 · function

```
FMaterialUniformExpressionComponentSwizzle::FMaterialUniformExpressionComponentSwizzle(FMaterialUniformExpression * InX,int8 InR,int8 InG,int8 InB,int8 InA)
```

AST · строки 1430–1461

```
1430 Инициализирует — : X(InX), IndexR(InR), IndexG(InG), IndexB(InB), IndexA(InA)
1437 Записывает в NumElements значение 0
1438 Если (InA >= 0)
1440   Вызывает check(InA <= 3)
1441   Операция — ++NumElements
1442   Вызывает check(InB >= 0)
1445 Если (InB >= 0)
1447   Вызывает check(InB <= 3)
1448   Операция — ++NumElements
1449   Вызывает check(InG >= 0)
1452 Если (InG >= 0)
1454   Вызывает check(InG <= 3)
1455   Операция — ++NumElements
1459 Вызывает check(InR >= 0 && InR <= 3)
1460 Операция — ++NumElements
```

<a id="sym-1338726"></a>

## FMaterialUniformExpressionComponentSwizzle::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1464 · function

```
void FMaterialUniformExpressionComponentSwizzle::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1464–1468

```
1466 Вызывает X->WriteNumberOpcodes(OutData)
1467 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::ComponentSwizzle).Write((uint8)NumElements).Write((uint8)IndexR).Write((uint8)IndexG).Write((uint8)IndexB).Write((uint8)IndexA)
```

<a id="sym-1338727"></a>

## FMaterialUniformExpressionComponentSwizzle::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1469 · function

```
bool FMaterialUniformExpressionComponentSwizzle::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1469–1472

```
1471 Возвращает X->IsConstant()
```

<a id="sym-1338728"></a>

## FMaterialUniformExpressionComponentSwizzle::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1473 · function

```
bool FMaterialUniformExpressionComponentSwizzle::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1473–1486

```
1475 Если (GetType() != OtherExpression->GetType())
1477   Возвращает false
1479 Объявляет — auto* OtherSwizzle = (FMaterialUniformExpressionComponentSwizzle*)OtherExpression;
1480 Возвращает X->IsIdentical(OtherSwizzle->X) && NumElements == OtherSwizzle->NumElements && IndexR == OtherSwizzle->IndexR && IndexG == OtherSwizzle->IndexG && IndexB == OtherSwizzle->IndexB && IndexA == OtherSwizzle->IndexA
```

<a id="sym-1338729"></a>

## FMaterialUniformExpressionComponentSwizzle::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1488 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionComponentSwizzle::GetChildren() const
```

AST · строки 1488–1491

```
1490 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338730"></a>

## FMaterialUniformExpressionFloor::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1506 · prototype

```
FMaterialUniformExpressionFloor::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFloor)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338731"></a>

## FMaterialUniformExpressionFloor::FMaterialUniformExpressionFloor

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1509 · function

```
FMaterialUniformExpressionFloor::FMaterialUniformExpressionFloor()
```

AST · строки 1509–1509

```
1509 Пустое тело функции.
```

<a id="sym-1338732"></a>

## FMaterialUniformExpressionFloor::FMaterialUniformExpressionFloor

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1510 · function

```
FMaterialUniformExpressionFloor::FMaterialUniformExpressionFloor(FMaterialUniformExpression * InX)
```

AST · строки 1510–1512

```
1510 Инициализирует — : X(InX)
1512 Пустое тело функции.
```

<a id="sym-1338733"></a>

## FMaterialUniformExpressionFloor::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1515 · function

```
void FMaterialUniformExpressionFloor::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1515–1519

```
1517 Вызывает X->WriteNumberOpcodes(OutData)
1518 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Floor)
```

<a id="sym-1338734"></a>

## FMaterialUniformExpressionFloor::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1520 · function

```
bool FMaterialUniformExpressionFloor::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1520–1523

```
1522 Возвращает X->IsConstant()
```

<a id="sym-1338735"></a>

## FMaterialUniformExpressionFloor::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1524 · function

```
bool FMaterialUniformExpressionFloor::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1524–1532

```
1526 Если (GetType() != OtherExpression->GetType())
1528   Возвращает false
1530 Объявляет — FMaterialUniformExpressionFloor* OtherFloor = (FMaterialUniformExpressionFloor*)OtherExpression;
1531 Возвращает X->IsIdentical(OtherFloor->X)
```

<a id="sym-1338736"></a>

## FMaterialUniformExpressionFloor::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1534 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionFloor::GetChildren() const
```

AST · строки 1534–1537

```
1536 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338737"></a>

## FMaterialUniformExpressionCeil::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1547 · prototype

```
FMaterialUniformExpressionCeil::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionCeil)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338738"></a>

## FMaterialUniformExpressionCeil::FMaterialUniformExpressionCeil

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1550 · function

```
FMaterialUniformExpressionCeil::FMaterialUniformExpressionCeil()
```

AST · строки 1550–1550

```
1550 Пустое тело функции.
```

<a id="sym-1338739"></a>

## FMaterialUniformExpressionCeil::FMaterialUniformExpressionCeil

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1551 · function

```
FMaterialUniformExpressionCeil::FMaterialUniformExpressionCeil(FMaterialUniformExpression * InX)
```

AST · строки 1551–1553

```
1551 Инициализирует — : X(InX)
1553 Пустое тело функции.
```

<a id="sym-1338740"></a>

## FMaterialUniformExpressionCeil::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1556 · function

```
void FMaterialUniformExpressionCeil::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1556–1560

```
1558 Вызывает X->WriteNumberOpcodes(OutData)
1559 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Ceil)
```

<a id="sym-1338741"></a>

## FMaterialUniformExpressionCeil::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1561 · function

```
bool FMaterialUniformExpressionCeil::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1561–1564

```
1563 Возвращает X->IsConstant()
```

<a id="sym-1338742"></a>

## FMaterialUniformExpressionCeil::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1565 · function

```
bool FMaterialUniformExpressionCeil::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1565–1573

```
1567 Если (GetType() != OtherExpression->GetType())
1569   Возвращает false
1571 Объявляет — FMaterialUniformExpressionCeil* OtherCeil = (FMaterialUniformExpressionCeil*)OtherExpression;
1572 Возвращает X->IsIdentical(OtherCeil->X)
```

<a id="sym-1338743"></a>

## FMaterialUniformExpressionCeil::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1575 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionCeil::GetChildren() const
```

AST · строки 1575–1578

```
1577 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338744"></a>

## FMaterialUniformExpressionRound::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1588 · prototype

```
FMaterialUniformExpressionRound::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionRound)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338745"></a>

## FMaterialUniformExpressionRound::FMaterialUniformExpressionRound

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1591 · function

```
FMaterialUniformExpressionRound::FMaterialUniformExpressionRound()
```

AST · строки 1591–1591

```
1591 Пустое тело функции.
```

<a id="sym-1338746"></a>

## FMaterialUniformExpressionRound::FMaterialUniformExpressionRound

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1592 · function

```
FMaterialUniformExpressionRound::FMaterialUniformExpressionRound(FMaterialUniformExpression * InX)
```

AST · строки 1592–1594

```
1592 Инициализирует — : X(InX)
1594 Пустое тело функции.
```

<a id="sym-1338747"></a>

## FMaterialUniformExpressionRound::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1597 · function

```
void FMaterialUniformExpressionRound::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1597–1601

```
1599 Вызывает X->WriteNumberOpcodes(OutData)
1600 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Round)
```

<a id="sym-1338748"></a>

## FMaterialUniformExpressionRound::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1602 · function

```
bool FMaterialUniformExpressionRound::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1602–1605

```
1604 Возвращает X->IsConstant()
```

<a id="sym-1338749"></a>

## FMaterialUniformExpressionRound::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1606 · function

```
bool FMaterialUniformExpressionRound::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1606–1614

```
1608 Если (GetType() != OtherExpression->GetType())
1610   Возвращает false
1612 Объявляет — FMaterialUniformExpressionRound* OtherRound = (FMaterialUniformExpressionRound*)OtherExpression;
1613 Возвращает X->IsIdentical(OtherRound->X)
```

<a id="sym-1338750"></a>

## FMaterialUniformExpressionRound::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1616 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionRound::GetChildren() const
```

AST · строки 1616–1619

```
1618 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338751"></a>

## FMaterialUniformExpressionTruncate::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1629 · prototype

```
FMaterialUniformExpressionTruncate::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTruncate)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338752"></a>

## FMaterialUniformExpressionTruncate::FMaterialUniformExpressionTruncate

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1632 · function

```
FMaterialUniformExpressionTruncate::FMaterialUniformExpressionTruncate()
```

AST · строки 1632–1632

```
1632 Пустое тело функции.
```

<a id="sym-1338753"></a>

## FMaterialUniformExpressionTruncate::FMaterialUniformExpressionTruncate

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1633 · function

```
FMaterialUniformExpressionTruncate::FMaterialUniformExpressionTruncate(FMaterialUniformExpression * InX)
```

AST · строки 1633–1635

```
1633 Инициализирует — : X(InX)
1635 Пустое тело функции.
```

<a id="sym-1338754"></a>

## FMaterialUniformExpressionTruncate::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1638 · function

```
void FMaterialUniformExpressionTruncate::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1638–1642

```
1640 Вызывает X->WriteNumberOpcodes(OutData)
1641 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Trunc)
```

<a id="sym-1338755"></a>

## FMaterialUniformExpressionTruncate::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1643 · function

```
bool FMaterialUniformExpressionTruncate::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1643–1646

```
1645 Возвращает X->IsConstant()
```

<a id="sym-1338756"></a>

## FMaterialUniformExpressionTruncate::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1647 · function

```
bool FMaterialUniformExpressionTruncate::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1647–1655

```
1649 Если (GetType() != OtherExpression->GetType())
1651   Возвращает false
1653 Объявляет — FMaterialUniformExpressionTruncate* OtherTrunc = (FMaterialUniformExpressionTruncate*)OtherExpression;
1654 Возвращает X->IsIdentical(OtherTrunc->X)
```

<a id="sym-1338757"></a>

## FMaterialUniformExpressionTruncate::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1657 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionTruncate::GetChildren() const
```

AST · строки 1657–1660

```
1659 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338758"></a>

## FMaterialUniformExpressionSign::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1670 · prototype

```
FMaterialUniformExpressionSign::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSign)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338759"></a>

## FMaterialUniformExpressionSign::FMaterialUniformExpressionSign

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1673 · function

```
FMaterialUniformExpressionSign::FMaterialUniformExpressionSign()
```

AST · строки 1673–1673

```
1673 Пустое тело функции.
```

<a id="sym-1338760"></a>

## FMaterialUniformExpressionSign::FMaterialUniformExpressionSign

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1674 · function

```
FMaterialUniformExpressionSign::FMaterialUniformExpressionSign(FMaterialUniformExpression * InX)
```

AST · строки 1674–1676

```
1674 Инициализирует — : X(InX)
1676 Пустое тело функции.
```

<a id="sym-1338761"></a>

## FMaterialUniformExpressionSign::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1679 · function

```
void FMaterialUniformExpressionSign::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1679–1683

```
1681 Вызывает X->WriteNumberOpcodes(OutData)
1682 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Sign)
```

<a id="sym-1338762"></a>

## FMaterialUniformExpressionSign::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1684 · function

```
bool FMaterialUniformExpressionSign::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1684–1687

```
1686 Возвращает X->IsConstant()
```

<a id="sym-1338763"></a>

## FMaterialUniformExpressionSign::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1688 · function

```
bool FMaterialUniformExpressionSign::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1688–1696

```
1690 Если (GetType() != OtherExpression->GetType())
1692   Возвращает false
1694 Объявляет — FMaterialUniformExpressionSign* OtherSign = (FMaterialUniformExpressionSign*)OtherExpression;
1695 Возвращает X->IsIdentical(OtherSign->X)
```

<a id="sym-1338764"></a>

## FMaterialUniformExpressionSign::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1698 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionSign::GetChildren() const
```

AST · строки 1698–1701

```
1700 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338765"></a>

## FMaterialUniformExpressionFrac::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1711 · prototype

```
FMaterialUniformExpressionFrac::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFrac)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338766"></a>

## FMaterialUniformExpressionFrac::FMaterialUniformExpressionFrac

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1714 · function

```
FMaterialUniformExpressionFrac::FMaterialUniformExpressionFrac()
```

AST · строки 1714–1714

```
1714 Пустое тело функции.
```

<a id="sym-1338767"></a>

## FMaterialUniformExpressionFrac::FMaterialUniformExpressionFrac

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1715 · function

```
FMaterialUniformExpressionFrac::FMaterialUniformExpressionFrac(FMaterialUniformExpression * InX)
```

AST · строки 1715–1717

```
1715 Инициализирует — : X(InX)
1717 Пустое тело функции.
```

<a id="sym-1338768"></a>

## FMaterialUniformExpressionFrac::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1720 · function

```
void FMaterialUniformExpressionFrac::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1720–1724

```
1722 Вызывает X->WriteNumberOpcodes(OutData)
1723 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Frac)
```

<a id="sym-1338769"></a>

## FMaterialUniformExpressionFrac::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1725 · function

```
bool FMaterialUniformExpressionFrac::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1725–1728

```
1727 Возвращает X->IsConstant()
```

<a id="sym-1338770"></a>

## FMaterialUniformExpressionFrac::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1729 · function

```
bool FMaterialUniformExpressionFrac::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1729–1737

```
1731 Если (GetType() != OtherExpression->GetType())
1733   Возвращает false
1735 Объявляет — FMaterialUniformExpressionFrac* OtherFrac = (FMaterialUniformExpressionFrac*)OtherExpression;
1736 Возвращает X->IsIdentical(OtherFrac->X)
```

<a id="sym-1338771"></a>

## FMaterialUniformExpressionFrac::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1739 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionFrac::GetChildren() const
```

AST · строки 1739–1742

```
1741 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338772"></a>

## FMaterialUniformExpressionFmod::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1752 · prototype

```
FMaterialUniformExpressionFmod::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionFmod)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338773"></a>

## FMaterialUniformExpressionFmod::FMaterialUniformExpressionFmod

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1755 · function

```
FMaterialUniformExpressionFmod::FMaterialUniformExpressionFmod()
```

AST · строки 1755–1755

```
1755 Пустое тело функции.
```

<a id="sym-1338774"></a>

## FMaterialUniformExpressionFmod::FMaterialUniformExpressionFmod

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1756 · function

```
FMaterialUniformExpressionFmod::FMaterialUniformExpressionFmod(FMaterialUniformExpression * InA,FMaterialUniformExpression * InB)
```

AST · строки 1756–1759

```
1756 Инициализирует — : A(InA), B(InB)
1759 Пустое тело функции.
```

<a id="sym-1338775"></a>

## FMaterialUniformExpressionFmod::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1762 · function

```
void FMaterialUniformExpressionFmod::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1762–1767

```
1764 Вызывает A->WriteNumberOpcodes(OutData)
1765 Вызывает B->WriteNumberOpcodes(OutData)
1766 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Fmod)
```

<a id="sym-1338776"></a>

## FMaterialUniformExpressionFmod::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1768 · function

```
bool FMaterialUniformExpressionFmod::IsConstant() const
```

AST · строки 1768–1771

```
1770 Возвращает A->IsConstant() && B->IsConstant()
```

<a id="sym-1338777"></a>

## FMaterialUniformExpressionFmod::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1772 · function

```
bool FMaterialUniformExpressionFmod::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1772–1780

```
1774 Если (GetType() != OtherExpression->GetType())
1776   Возвращает false
1778 Объявляет — FMaterialUniformExpressionFmod* OtherMax = (FMaterialUniformExpressionFmod*)OtherExpression;
1779 Возвращает A->IsIdentical(OtherMax->A) && B->IsIdentical(OtherMax->B)
```

<a id="sym-1338778"></a>

## FMaterialUniformExpressionFmod::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1782 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionFmod::GetChildren() const
```

AST · строки 1782–1785

```
1784 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&A, 2)
```

<a id="sym-1338779"></a>

## FMaterialUniformExpressionModulo::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1796 · prototype

```
FMaterialUniformExpressionModulo::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionModulo)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338780"></a>

## FMaterialUniformExpressionModulo::FMaterialUniformExpressionModulo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1799 · function

```
FMaterialUniformExpressionModulo::FMaterialUniformExpressionModulo()
```

AST · строки 1799–1799

```
1799 Пустое тело функции.
```

<a id="sym-1338781"></a>

## FMaterialUniformExpressionModulo::FMaterialUniformExpressionModulo

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1800 · function

```
FMaterialUniformExpressionModulo::FMaterialUniformExpressionModulo(FMaterialUniformExpression * InA,FMaterialUniformExpression * InB)
```

AST · строки 1800–1803

```
1800 Инициализирует — : A(InA), B(InB)
1803 Пустое тело функции.
```

<a id="sym-1338782"></a>

## FMaterialUniformExpressionModulo::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1806 · function

```
void FMaterialUniformExpressionModulo::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1806–1811

```
1808 Вызывает A->WriteNumberOpcodes(OutData)
1809 Вызывает B->WriteNumberOpcodes(OutData)
1810 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Modulo)
```

<a id="sym-1338783"></a>

## FMaterialUniformExpressionModulo::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1812 · function

```
bool FMaterialUniformExpressionModulo::IsConstant() const
```

AST · строки 1812–1815

```
1814 Возвращает A->IsConstant() && B->IsConstant()
```

<a id="sym-1338784"></a>

## FMaterialUniformExpressionModulo::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1816 · function

```
bool FMaterialUniformExpressionModulo::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1816–1824

```
1818 Если (GetType() != OtherExpression->GetType())
1820   Возвращает false
1822 Объявляет — const FMaterialUniformExpressionModulo* OtherMax = (const FMaterialUniformExpressionModulo*)OtherExpression;
1823 Возвращает A->IsIdentical(OtherMax->A) && B->IsIdentical(OtherMax->B)
```

<a id="sym-1338785"></a>

## FMaterialUniformExpressionModulo::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1826 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionModulo::GetChildren() const
```

AST · строки 1826–1829

```
1828 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&A, 2)
```

<a id="sym-1338786"></a>

## FMaterialUniformExpressionAbs::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1841 · prototype

```
FMaterialUniformExpressionAbs::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionAbs)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338787"></a>

## FMaterialUniformExpressionAbs::FMaterialUniformExpressionAbs

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1844 · function

```
FMaterialUniformExpressionAbs::FMaterialUniformExpressionAbs()
```

AST · строки 1844–1844

```
1844 Пустое тело функции.
```

<a id="sym-1338788"></a>

## FMaterialUniformExpressionAbs::FMaterialUniformExpressionAbs

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1845 · function

```
FMaterialUniformExpressionAbs::FMaterialUniformExpressionAbs(FMaterialUniformExpression * InX)
```

AST · строки 1845–1847

```
1845 Инициализирует — : X(InX)
1847 Пустое тело функции.
```

<a id="sym-1338789"></a>

## FMaterialUniformExpressionAbs::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1850 · function

```
void FMaterialUniformExpressionAbs::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1850–1854

```
1852 Вызывает X->WriteNumberOpcodes(OutData)
1853 Вызывает OutData.WriteOpcode(UE::Shader::EPreshaderOpcode::Abs)
```

<a id="sym-1338790"></a>

## FMaterialUniformExpressionAbs::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1855 · function

```
bool FMaterialUniformExpressionAbs::IsConstant() const
```

Возвращает результат X->IsConstant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1855–1858

```
1857 Возвращает X->IsConstant()
```

<a id="sym-1338791"></a>

## FMaterialUniformExpressionAbs::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1859 · function

```
bool FMaterialUniformExpressionAbs::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1859–1867

```
1861 Если (GetType() != OtherExpression->GetType())
1863   Возвращает false
1865 Объявляет — FMaterialUniformExpressionAbs* OtherAbs = (FMaterialUniformExpressionAbs*)OtherExpression;
1866 Возвращает X->IsIdentical(OtherAbs->X)
```

<a id="sym-1338792"></a>

## FMaterialUniformExpressionAbs::GetChildren

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1869 · function

```
TArrayView<const FMaterialUniformExpression * > FMaterialUniformExpressionAbs::GetChildren() const
```

AST · строки 1869–1872

```
1871 Возвращает TArrayView<const FMaterialUniformExpression*>((const FMaterialUniformExpression**)&X, 1)
```

<a id="sym-1338793"></a>

## FMaterialUniformExpressionTextureProperty::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1882 · prototype

```
FMaterialUniformExpressionTextureProperty::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionTextureProperty)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338794"></a>

## FMaterialUniformExpressionTextureProperty::FMaterialUniformExpressionTextureProperty

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1885 · function

```
FMaterialUniformExpressionTextureProperty::FMaterialUniformExpressionTextureProperty()
```

AST · строки 1885–1885

```
1885 Пустое тело функции.
```

<a id="sym-1338795"></a>

## FMaterialUniformExpressionTextureProperty::FMaterialUniformExpressionTextureProperty

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1886 · function

```
FMaterialUniformExpressionTextureProperty::FMaterialUniformExpressionTextureProperty(FMaterialUniformExpressionTexture * InTextureExpression,EMaterialExposedTextureProperty InTextureProperty)
```

AST · строки 1886–1889

```
1887 Инициализирует — : TextureExpression(InTextureExpression) , TextureProperty(InTextureProperty)
1889 Пустое тело функции.
```

<a id="sym-1338796"></a>

## FMaterialUniformExpressionTextureProperty::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1892 · function

```
void FMaterialUniformExpressionTextureProperty::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

AST · строки 1892–1905

```
1894 Объявляет — FMaterialTextureParameterInfo TextureParameter;
1895 Вызывает TextureExpression->GetTextureParameterInfo(TextureParameter)
1897 Объявляет — UE::Shader::EPreshaderOpcode Op = UE::Shader::EPreshaderOpcode::Nop;
1898 Выбор ветви — switch (TextureProperty)
1900   Ветка TMTM_TextureSize
1900     Записывает в Op значение UE::Shader::EPreshaderOpcode::TextureSize
1900     Выходит из ближайшего цикла или switch — break;
1901   Ветка TMTM_TexelSize
1901     Записывает в Op значение UE::Shader::EPreshaderOpcode::TexelSize
1901     Выходит из ближайшего цикла или switch — break;
1902   Ветка default
1902     Вызывает checkNoEntry()
1902     Выходит из ближайшего цикла или switch — break;
1904 Вызывает OutData.WriteOpcode(Op).Write(TextureParameter.ParameterInfo).Write((int32)TextureParameter.TextureIndex)
```

<a id="sym-1338797"></a>

## FMaterialUniformExpressionTextureProperty::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1906 · function

```
bool FMaterialUniformExpressionTextureProperty::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

AST · строки 1906–1921

```
1908 Если (GetType() != OtherExpression->GetType())
1910   Возвращает false
1913 Объявляет — auto OtherTexturePropertyExpression = (const FMaterialUniformExpressionTextureProperty*)OtherExpression;
1915 Если (TextureProperty != OtherTexturePropertyExpression->TextureProperty)
1917   Возвращает false
1920 Возвращает TextureExpression->IsIdentical(OtherTexturePropertyExpression->TextureExpression)
```

<a id="sym-1338798"></a>

## FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1934 · prototype

```
FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTextureCoordinateScaleRotation)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338799"></a>

## FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::FMaterialUniformExpressionExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1937 · function

```
FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::FMaterialUniformExpressionExternalTextureCoordinateScaleRotation()
```

AST · строки 1937–1937

```
1937 Пустое тело функции.
```

<a id="sym-1338800"></a>

## FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::FMaterialUniformExpressionExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1938 · function

```
FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::FMaterialUniformExpressionExternalTextureCoordinateScaleRotation(const FGuid & InGuid)
```

AST · строки 1938–1938

```
1938 Инициализирует — : FMaterialUniformExpressionExternalTextureBase(InGuid)
1938 Пустое тело функции.
```

<a id="sym-1338801"></a>

## FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::FMaterialUniformExpressionExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1939 · function

```
FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::FMaterialUniformExpressionExternalTextureCoordinateScaleRotation(int32 InSourceTextureIndex,TOptional<FName> InParameterName)
```

AST · строки 1939–1939

```
1939 Инициализирует — : FMaterialUniformExpressionExternalTextureBase(InSourceTextureIndex), ParameterName(InParameterName)
1939 Пустое тело функции.
```

<a id="sym-1338802"></a>

## FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1941 · prototype

```
bool FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338422)

<a id="sym-1338803"></a>

## FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1942 · prototype

```
void FMaterialUniformExpressionExternalTextureCoordinateScaleRotation::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338423)

<a id="sym-1338804"></a>

## FMaterialUniformExpressionExternalTextureCoordinateOffset::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1956 · prototype

```
FMaterialUniformExpressionExternalTextureCoordinateOffset::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionExternalTextureCoordinateOffset)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338805"></a>

## FMaterialUniformExpressionExternalTextureCoordinateOffset::FMaterialUniformExpressionExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1959 · function

```
FMaterialUniformExpressionExternalTextureCoordinateOffset::FMaterialUniformExpressionExternalTextureCoordinateOffset()
```

AST · строки 1959–1959

```
1959 Пустое тело функции.
```

<a id="sym-1338806"></a>

## FMaterialUniformExpressionExternalTextureCoordinateOffset::FMaterialUniformExpressionExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1960 · function

```
FMaterialUniformExpressionExternalTextureCoordinateOffset::FMaterialUniformExpressionExternalTextureCoordinateOffset(const FGuid & InGuid)
```

AST · строки 1960–1960

```
1960 Инициализирует — : FMaterialUniformExpressionExternalTextureBase(InGuid)
1960 Пустое тело функции.
```

<a id="sym-1338807"></a>

## FMaterialUniformExpressionExternalTextureCoordinateOffset::FMaterialUniformExpressionExternalTextureCoordinateOffset

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1961 · function

```
FMaterialUniformExpressionExternalTextureCoordinateOffset::FMaterialUniformExpressionExternalTextureCoordinateOffset(int32 InSourceTextureIndex,TOptional<FName> InParameterName)
```

AST · строки 1961–1961

```
1961 Инициализирует — : FMaterialUniformExpressionExternalTextureBase(InSourceTextureIndex), ParameterName(InParameterName)
1961 Пустое тело функции.
```

<a id="sym-1338808"></a>

## FMaterialUniformExpressionExternalTextureCoordinateOffset::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1963 · prototype

```
bool FMaterialUniformExpressionExternalTextureCoordinateOffset::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338424)

<a id="sym-1338809"></a>

## FMaterialUniformExpressionExternalTextureCoordinateOffset::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1964 · prototype

```
void FMaterialUniformExpressionExternalTextureCoordinateOffset::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338425)

<a id="sym-1338810"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1978 · prototype

```
FMaterialUniformExpressionRuntimeVirtualTextureUniform::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionRuntimeVirtualTextureUniform)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338811"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1981 · prototype

```
FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338426)

<a id="sym-1338812"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1983 · prototype

```
FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform(int32 InTextureIndex,int32 InVectorIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338427)

Комментарий исходника

```
Construct with the index of the texture reference and the vector index that we want to retrieve.
```

<a id="sym-1338813"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1985 · prototype

```
FMaterialUniformExpressionRuntimeVirtualTextureUniform::FMaterialUniformExpressionRuntimeVirtualTextureUniform(const FMaterialParameterInfo & InParameterInfo,int32 InTextureIndex,int32 InVectorIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338428)

Комментарий исходника

```
Construct with a URuntimeVirtualTexture parameter and the vector index that we want to retrieve.
```

<a id="sym-1338814"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1988 · function

```
bool FMaterialUniformExpressionRuntimeVirtualTextureUniform::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1988–1988

```
1988 Возвращает false
```

<a id="sym-1338815"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1989 · prototype

```
bool FMaterialUniformExpressionRuntimeVirtualTextureUniform::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338429)

<a id="sym-1338816"></a>

## FMaterialUniformExpressionRuntimeVirtualTextureUniform::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 1990 · prototype

```
void FMaterialUniformExpressionRuntimeVirtualTextureUniform::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338430)

<a id="sym-1338817"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 2009 · prototype

```
FMaterialUniformExpressionSparseVolumeTextureUniform::DECLARE_MATERIALUNIFORMEXPRESSION_TYPE(FMaterialUniformExpressionSparseVolumeTextureUniform)
```

[Одноимённые определения макроса](macros.md#macro-330)

<a id="sym-1338818"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 2012 · prototype

```
FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338431)

<a id="sym-1338819"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 2014 · prototype

```
FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform(int32 InTextureIndex,int32 InVectorIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338432)

Комментарий исходника

```
Construct with the index of the texture reference and the vector index that we want to retrieve.
```

<a id="sym-1338820"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 2016 · prototype

```
FMaterialUniformExpressionSparseVolumeTextureUniform::FMaterialUniformExpressionSparseVolumeTextureUniform(const FMaterialParameterInfo & InParameterInfo,int32 InTextureIndex,int32 InVectorIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338433)

Комментарий исходника

```
Construct with a URuntimeVirtualTexture parameter and the vector index that we want to retrieve.
```

<a id="sym-1338821"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::IsConstant

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 2019 · function

```
bool FMaterialUniformExpressionSparseVolumeTextureUniform::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2019–2019

```
2019 Возвращает false
```

<a id="sym-1338822"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::IsIdentical

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 2020 · prototype

```
bool FMaterialUniformExpressionSparseVolumeTextureUniform::IsIdentical(const FMaterialUniformExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338434)

<a id="sym-1338823"></a>

## FMaterialUniformExpressionSparseVolumeTextureUniform::WriteNumberOpcodes

Source/Runtime/Engine/Private/Materials/MaterialUniformExpressions.h, строка 2021 · prototype

```
void FMaterialUniformExpressionSparseVolumeTextureUniform::WriteNumberOpcodes(UE::Shader::FPreshaderData & OutData) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338435)

<a id="sym-1338824"></a>

## PrepareMeshMaterialShaderCompileJob

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 13 · function

```
void PrepareMeshMaterialShaderCompileJob(EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,const FShaderPipelineType * ShaderPipeline,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension,FShaderCompileJob * NewJob)
```

AST · строки 13–73

```
24 Объявляет — const FShaderCompileJobKey& Key = NewJob->Key;
25 Объявляет — const FMeshMaterialShaderType* ShaderType = Key.ShaderType->AsMeshMaterialShaderType();
26 Объявляет — const FVertexFactoryType* VertexFactoryType = Key.VFType;
28 Записывает в NewJob->Input.SharedEnvironment значение MaterialEnvironment
29 Объявляет — FShaderCompilerEnvironment& ShaderEnvironment = NewJob->Input.Environment;
30 Записывает в ShaderEnvironment.TargetPlatform значение MaterialEnvironment->TargetPlatform
31 Записывает в NewJob->bIsDefaultMaterial значение Material->IsDefaultMaterial()
32 Записывает в NewJob->bIsGlobalShader значение false
33 Записывает в NewJob->bBypassCache значение Material->IsPreview() || !Material->IsPersistent()
35 Если (IsShaderDevelopmentModeEnabled())
37   Записывает в NewJob->bErrorsAreLikelyToBeCode значение true
40 Объявляет — const FCompilationShaderParameters MaterialParameters(Material, CompilationOutput);
43 Вызывает check(VertexFactoryType)
44 Вызывает VertexFactoryType->ModifyCompilationEnvironment(FVertexFactoryShaderPermutationParameters(Platform, MaterialParameters, VertexFactoryType, ShaderType, PermutationFlags), ShaderEnvironment)
46 Вызывает Material->SetupExtraCompilationSettings(NewJob->Input.ExtraSettings)
49 Вызывает UpdateMaterialShaderCompilingStats(Material)
51 Вызывает UE_LOGF(LogShaders, Verbose, "			%ls", ShaderType->GetName())
54 Вызывает ShaderType->SetupCompileEnvironment(Platform, MaterialParameters, VertexFactoryType, Key.PermutationId, PermutationFlags, ShaderEnvironment)
56 Объявляет — bool bAllowDevelopmentShaderCompile = Material->GetAllowDevelopmentShaderCompile();
59 Вызывает ::GlobalBeginCompileShader( DebugGroupName, VertexFactoryType, ShaderType, ShaderPipeline, Key.PermutationId, ShaderType->GetShaderFilename(), ShaderType->GetFunctionName(), FShaderTarget(ShaderType->GetFrequency(), Platform), NewJob->Input, bAllowDevelopmentShaderCompile, DebugDescription, DebugExtension )
```

<a id="sym-1338825"></a>

## FMeshMaterialShaderType::BeginCompileShader

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 82 · function

```
void FMeshMaterialShaderType::BeginCompileShader(EShaderCompileJobPriority Priority,uint32 ShaderMapJobId,int32 PermutationId,EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,const FVertexFactoryType * VertexFactoryType,TArray<FShaderCommonCompileJobPtr> & NewJobs,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension) const
```

AST · строки 82–103

```
97 Объявляет — FShaderCompileJob* NewJob = GShaderCompilingManager->PrepareShaderCompileJob(ShaderMapJobId, FShaderCompileJobKey(this, Platform, VertexFactoryType, PermutationId), Priority);
98 Если (NewJob)
100   Вызывает PrepareMeshMaterialShaderCompileJob(Platform, PermutationFlags, Material, CompilationOutput, MaterialEnvironment, nullptr, DebugGroupName, DebugDescription, DebugExtension, NewJob)
101   Вызывает NewJobs.Add(FShaderCommonCompileJobPtr(NewJob))
```

<a id="sym-1338826"></a>

## FMeshMaterialShaderType::BeginCompileShaderPipeline

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 105 · function

```
void FMeshMaterialShaderType::BeginCompileShaderPipeline(EShaderCompileJobPriority Priority,uint32 ShaderMapJobId,int32 PermutationId,EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,const FVertexFactoryType * VertexFactoryType,const FShaderPipelineType * ShaderPipeline,TArray<FShaderCommonCompileJobPtr> & NewJobs,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension)
```

AST · строки 105–134

```
121 Вызывает check(ShaderPipeline)
122 Вызывает UE_LOGF(LogShaders, Verbose, "	Pipeline: %ls", ShaderPipeline->GetName())
125 Объявляет — auto* NewPipelineJob = GShaderCompilingManager->PreparePipelineCompileJob(ShaderMapJobId, FShaderPipelineCompileJobKey(ShaderPipeline, Platform, VertexFactoryType, PermutationId), Priority);
126 Если (NewPipelineJob)
128   Перебор — for (FShaderCompileJob* StageJob : NewPipelineJob->StageJobs)
130     Вызывает PrepareMeshMaterialShaderCompileJob(Platform, PermutationFlags, Material, CompilationOutput, MaterialEnvironment, ShaderPipeline, DebugGroupName, DebugDescription, DebugExtension, StageJob)
132   Вызывает NewJobs.Add(FShaderCommonCompileJobPtr(NewPipelineJob))
```

<a id="sym-1338827"></a>

## GetJobName

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 137 · function

```
FString GetJobName(const FShaderCompileJob * SingleJob,const FShaderPipelineType * ShaderPipelineType,const FString & InDebugDescription)
```

AST · строки 137–151

```
139 Объявляет — FString String = SingleJob->Input.GenerateShaderName();
140 Если (ShaderPipelineType)
142   Обновляет String операцией += с FString::Printf(TEXT(" Pipeline '%s'"), ShaderPipelineType->GetName())
144 Если (SingleJob->Key.VFType)
146   Обновляет String операцией += с FString::Printf(TEXT(" VF '%s'"), SingleJob->Key.VFType->GetName())
148 Обновляет String операцией += с FString::Printf(TEXT(" Type '%s'"), SingleJob->Key.ShaderType->GetName())
149 Обновляет String операцией += с FString::Printf(TEXT(" '%s' Entry '%s' Permutation %i %s"), *SingleJob->Input.VirtualSourceFilePath, *SingleJob->Input.EntryPointName, SingleJob->Key.PermutationId, *InDebugDescription)
150 Возвращает String
```

<a id="sym-1338828"></a>

## FMeshMaterialShaderType::FinishCompileShader

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 153 · function

```
FShader * FMeshMaterialShaderType::FinishCompileShader(const FUniformExpressionSet & UniformExpressionSet,uint64 MaterialShaderMapHash,const FShaderCompileJob & CurrentJob,const FShaderPipelineType * ShaderPipelineType,const FString & InDebugDescription) const
```

AST · строки 153–173

```
160 Вызывает checkf(CurrentJob.bSucceeded, TEXT("Failed MeshMaterialType compilation job: %s"), *GetJobName(&CurrentJob, ShaderPipelineType, InDebugDescription))
161 Вызывает checkf(CurrentJob.Key.VFType, TEXT("No VF on MeshMaterialType compilation job: %s"), *GetJobName(&CurrentJob, ShaderPipelineType, InDebugDescription))
163 Если (ShaderPipelineType && !ShaderPipelineType->ShouldOptimizeUnusedOutputs(CurrentJob.Input.Target.GetPlatform()))
166   Записывает в ShaderPipelineType значение nullptr
169 Объявляет — FShader* Shader = ConstructCompiled(CompiledShaderInitializerType(this, CurrentJob.Key.PermutationId, CurrentJob.Output, UniformExpressionSet, MaterialShaderMapHash, InDebugDescription, ShaderPipelineType, CurrentJob.Key.VFType));
170 Вызывает CurrentJob.Output.ParameterMap.VerifyBindingsAreComplete(GetName(), CurrentJob.Output.Target, CurrentJob.Key.VFType)
172 Возвращает Shader
```

<a id="sym-1338829"></a>

## FMeshMaterialShaderType::ShouldCompilePermutation

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 177 · function

```
bool FMeshMaterialShaderType::ShouldCompilePermutation(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,int32 PermutationId,EShaderPermutationFlags Flags) const
```

AST · строки 177–180

```
179 Возвращает FShaderType::ShouldCompilePermutation(FMeshMaterialShaderPermutationParameters(Platform, MaterialParameters, VertexFactoryType, PermutationId, Flags))
```

<a id="sym-1338830"></a>

## FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 182 · function

```
bool FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,const FShaderType * ShaderType,EShaderPermutationFlags Flags)
```

AST · строки 182–185

```
184 Возвращает VertexFactoryType->ShouldCache(FVertexFactoryShaderPermutationParameters(Platform, MaterialParameters, VertexFactoryType, ShaderType, Flags))
```

<a id="sym-1338831"></a>

## FMeshMaterialShaderType::ShouldCompilePipeline

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 187 · function

```
bool FMeshMaterialShaderType::ShouldCompilePipeline(const FShaderPipelineType * ShaderPipelineType,EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,EShaderPermutationFlags Flags)
```

AST · строки 187–199

```
189 Объявляет — const FMeshMaterialShaderPermutationParameters Parameters(Platform, MaterialParameters, VertexFactoryType, kUniqueShaderPermutationId, Flags);
190 Перебор — for (const FShaderType* ShaderType : ShaderPipelineType->GetStages())
192   Вызывает checkSlow(ShaderType->GetMeshMaterialShaderType())
193   Если (!ShaderType->ShouldCompilePermutation(Parameters))
195     Возвращает false
198 Возвращает true
```

<a id="sym-1338832"></a>

## FMeshMaterialShaderType::ShouldCompileVertexFactoryPipeline

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 201 · function

```
bool FMeshMaterialShaderType::ShouldCompileVertexFactoryPipeline(const FShaderPipelineType * ShaderPipelineType,EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,EShaderPermutationFlags Flags)
```

AST · строки 201–214

```
203 Перебор — for (const FShaderType* ShaderType : ShaderPipelineType->GetStages())
205   Вызывает checkSlow(ShaderType->GetMeshMaterialShaderType())
207   Если (!VertexFactoryType->ShouldCache(FVertexFactoryShaderPermutationParameters(Platform, MaterialParameters, VertexFactoryType, ShaderType, Flags)))
209     Возвращает false
213 Возвращает true
```

<a id="sym-1338833"></a>

## FMeshMaterialShaderType::SetupCompileEnvironment

Source/Runtime/Engine/Private/Materials/MeshMaterialShader.cpp, строка 217 · function

```
void FMeshMaterialShaderType::SetupCompileEnvironment(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,int32 PermutationId,EShaderPermutationFlags Flags,FShaderCompilerEnvironment & Environment) const
```

AST · строки 217–221

```
220 Вызывает FShaderType::ModifyCompilationEnvironment(FMeshMaterialShaderPermutationParameters(Platform, MaterialParameters, VertexFactoryType, PermutationId, Flags), Environment)
```

<a id="sym-1338834"></a>

## UMaterialParameterCollection::UMaterialParameterCollection

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 35 · function

```
UMaterialParameterCollection::UMaterialParameterCollection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–40

```
36 Инициализирует — : Super(ObjectInitializer) , ReleasedByRT(true)
39 Записывает в DefaultResource значение nullptr
```

<a id="sym-1338835"></a>

## UMaterialParameterCollection::PostInitProperties

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 42 · function

```
void UMaterialParameterCollection::PostInitProperties()
```

AST · строки 42–50

```
44 Вызывает Super::PostInitProperties()
46 Если (LIKELY(!HasAnyFlags(RF_ClassDefaultObject) && FApp::CanEverRender()))
48   Записывает в DefaultResource значение new FMaterialParameterCollectionInstanceResource()
```

<a id="sym-1338836"></a>

## UMaterialParameterCollection::PostLoad

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 52 · function

```
void UMaterialParameterCollection::PostLoad()
```

AST · строки 52–84

```
54 Вызывает Super::PostLoad()
56 Если (Base)
59   Если (BaseStateId != Base->StateId)
61     Вызывает UpdateOverrides(Base)
64 Иначе
67   Если (BaseStateId != FGuid())
69     Записывает в BaseStateId значение FGuid()
70     Записывает в StateId значение FGuid::NewGuid()
71     Вызывает ScalarParameterBaseOverrides.Empty()
72     Вызывает VectorParameterBaseOverrides.Empty()
76 Если (!StateId.IsValid())
78   Записывает в StateId значение FGuid::NewGuid()
81 Вызывает CreateBufferStruct()
82 Вызывает SetupWorldParameterCollectionInstances()
83 Вызывает UpdateDefaultResource(true)
```

<a id="sym-1338837"></a>

## UMaterialParameterCollection::SetupWorldParameterCollectionInstances

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 86 · function

```
void UMaterialParameterCollection::SetupWorldParameterCollectionInstances()
```

AST · строки 86–98

```
88 Цикл — for (TObjectIterator<UWorld> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
90   Объявляет — UWorld* CurrentWorld = *It;
91   Объявляет — ULevel* Level = CurrentWorld->PersistentLevel;
92   Объявляет — const bool bIsWorldPartitionRuntimeCell = Level && Level->IsWorldPartitionRuntimeCell();
93   Если (!bIsWorldPartitionRuntimeCell)
95     Вызывает CurrentWorld->AddParameterCollectionInstance(this, true)
```

<a id="sym-1338838"></a>

## UMaterialParameterCollection::BeginDestroy

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 100 · function

```
void UMaterialParameterCollection::BeginDestroy()
```

AST · строки 100–121

```
102 Если (DefaultResource)
104   Записывает в ReleasedByRT значение false
106   Объявляет — FMaterialParameterCollectionInstanceResource* Resource = DefaultResource;
107   Объявляет — FGuid Id = StateId;
108   Объявляет — FThreadSafeBool* Released = &ReleasedByRT;
109   Вызывает ENQUEUE_RENDER_COMMAND(RemoveDefaultResourceCommand)( [Resource, Id, Released](FRHICommandListImmediate& RHICmdList) { // Async RDG tasks can call FMaterialShader::SetParameters which touch material parameter collections. FRDGBuilder::WaitForAsyncExecuteTask(); GDefaultMaterialParameterCollectionInstances.RemoveSingle(Id, Resource); *Released = true; } )
120 Вызывает Super::BeginDestroy()
```

<a id="sym-1338839"></a>

## UMaterialParameterCollection::BeginDestroy::__anon606330f60102

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 111 · function

```
UMaterialParameterCollection::BeginDestroy::__anon606330f60102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [Resource, Id, Released]
113 Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
114 Вызывает GDefaultMaterialParameterCollectionInstances.RemoveSingle(Id, Resource)
115 Записывает в *Released значение true
```

<a id="sym-1338840"></a>

## UMaterialParameterCollection::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 123 · function

```
bool UMaterialParameterCollection::IsReadyForFinishDestroy()
```

AST · строки 123–127

```
125 Объявляет — bool bIsReady = Super::IsReadyForFinishDestroy();
126 Возвращает bIsReady && ReleasedByRT
```

<a id="sym-1338841"></a>

## UMaterialParameterCollection::FinishDestroy

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 129 · function

```
void UMaterialParameterCollection::FinishDestroy()
```

AST · строки 129–138

```
131 Если (DefaultResource)
133   Вызывает DefaultResource->GameThread_Destroy()
134   Записывает в DefaultResource значение nullptr
137 Вызывает Super::FinishDestroy()
```

<a id="sym-1338842"></a>

## UMaterialParameterCollection::SetScalarParameterDefaultValueByInfo

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 142 · function

```
bool UMaterialParameterCollection::SetScalarParameterDefaultValueByInfo(FCollectionScalarParameter ScalarParameter)
```

Возвращает результат SetScalarParameterDefaultValue с аргументами ScalarParameter.ParameterName, ScalarParameter.DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–147

```
146 Возвращает SetScalarParameterDefaultValue(ScalarParameter.ParameterName, ScalarParameter.DefaultValue)
```

<a id="sym-1338843"></a>

## UMaterialParameterCollection::SetScalarParameterDefaultValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 149 · function

```
bool UMaterialParameterCollection::SetScalarParameterDefaultValue(FName ParameterName,const float Value)
```

AST · строки 149–180

```
151 Цикл — for (UMaterialParameterCollection* BaseCollection = this; BaseCollection; BaseCollection = BaseCollection->Base)
154   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < BaseCollection->ScalarParameters.Num(); ++ParameterIndex)
156     Объявляет — FCollectionScalarParameter& CollectionParameter = BaseCollection->ScalarParameters[ParameterIndex];
157     Если (CollectionParameter.ParameterName != ParameterName)
159       Переходит к следующей итерации — continue;
162     Если (BaseCollection == this)
166       Записывает в CollectionParameter.DefaultValue значение Value
168     Иначе
171       Объявляет — float& OverrideValue = ScalarParameterBaseOverrides.FindOrAdd(CollectionParameter.Id);
172       Записывает в OverrideValue значение Value
175     Возвращает true
179 Возвращает false
```

<a id="sym-1338844"></a>

## UMaterialParameterCollection::SetVectorParameterDefaultValueByInfo

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 182 · function

```
bool UMaterialParameterCollection::SetVectorParameterDefaultValueByInfo(FCollectionVectorParameter VectorParameter)
```

Возвращает результат SetVectorParameterDefaultValue с аргументами VectorParameter.ParameterName, VectorParameter.DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–187

```
186 Возвращает SetVectorParameterDefaultValue(VectorParameter.ParameterName, VectorParameter.DefaultValue)
```

<a id="sym-1338845"></a>

## UMaterialParameterCollection::SetVectorParameterDefaultValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 189 · function

```
bool UMaterialParameterCollection::SetVectorParameterDefaultValue(FName ParameterName,const FLinearColor & Value)
```

AST · строки 189–220

```
191 Цикл — for (UMaterialParameterCollection* BaseCollection = this; BaseCollection; BaseCollection = BaseCollection->Base)
194   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < BaseCollection->VectorParameters.Num(); ++ParameterIndex)
196     Объявляет — FCollectionVectorParameter& CollectionParameter = BaseCollection->VectorParameters[ParameterIndex];
197     Если (CollectionParameter.ParameterName != ParameterName)
199       Переходит к следующей итерации — continue;
202     Если (BaseCollection == this)
206       Записывает в CollectionParameter.DefaultValue значение Value
208     Иначе
211       Объявляет — FLinearColor& OverrideValue = VectorParameterBaseOverrides.FindOrAdd(CollectionParameter.Id);
212       Записывает в OverrideValue значение Value
215     Возвращает true
219 Возвращает false
```

<a id="sym-1338846"></a>

## UMaterialParameterCollection::PreEditChange

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 224 · function

```
void UMaterialParameterCollection::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 224–229

```
226 Вызывает Super::PreEditChange(PropertyThatWillChange)
228 Записывает в PreviousTotalVectorStorage значение GetTotalVectorStorage()
```

<a id="sym-1338847"></a>

## UMaterialParameterCollection::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 231 · function

```
void UMaterialParameterCollection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 231–373

```
233 Если (Base && (!BaseStateId.IsValid() || BaseStateId != Base->StateId))
235   Записывает в BaseStateId значение Base->StateId
238   Цикл — for (UMaterialParameterCollection* BaseCollection = Base; BaseCollection; BaseCollection = BaseCollection->Base)
240     Если (BaseCollection == this)
242       Записывает в Base значение nullptr
243       Выходит из ближайшего цикла или switch — break;
248 Если (!Base)
251   Записывает в BaseStateId значение FGuid()
252   Вызывает ScalarParameterBaseOverrides.Empty()
253   Вызывает VectorParameterBaseOverrides.Empty()
256 Вызывает SanitizeParameters(&UMaterialParameterCollection::ScalarParameters)
257 Вызывает SanitizeParameters(&UMaterialParameterCollection::VectorParameters)
261 Объявляет — int32 TotalVectorStorage = GetTotalVectorStorage();
262 Если (TotalVectorStorage != PreviousTotalVectorStorage)
266   Записывает в StateId значение FGuid::NewGuid()
269   Вызывает CreateBufferStruct()
272   Объявляет — TArray<UMaterialParameterCollection*> DerivedCollections;
273   Цикл — for (TObjectIterator<UMaterialParameterCollection> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
275     Объявляет — UMaterialParameterCollection* Collection = *It;
276     Если (Collection != this && Collection->UpdateOverrides(this))
278       Вызывает Collection->CreateBufferStruct()
279       Вызывает DerivedCollections.Add(Collection)
285   Объявляет — FMaterialUpdateContext UpdateContext;
288   Цикл — for (TObjectIterator<UMaterial> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
290     Объявляет — UMaterial* CurrentMaterial = *It;
292     Объявляет — bool bRecompile = false;
296     Если (CurrentMaterial->bIsPreviewMaterial || CurrentMaterial->bIsFunctionPreviewMaterial)
298       Записывает в bRecompile значение true
300     Иначе
302       Цикл — for (int32 CollectionInfoIndex = 0; CollectionInfoIndex < CurrentMaterial->GetCachedExpressionData().ParameterCollectionInfos.Num(); ++CollectionInfoIndex)
305         Объявляет — UMaterialParameterCollection* Collection = CurrentMaterial->GetCachedExpressionData().ParameterCollectionInfos[CollectionInfoIndex].ParameterCollection;
306         Цикл с условием — while (Collection != this && Collection)
308           Записывает в Collection значение Collection->Base
311         Если (Collection)
313           Записывает в bRecompile значение true
314           Выходит из ближайшего цикла или switch — break;
319     Если (bRecompile)
321       Вызывает UpdateContext.AddMaterial(CurrentMaterial)
324       Вызывает CurrentMaterial->PreEditChange(nullptr)
325       Вызывает CurrentMaterial->PostEditChange()
326       Вызывает CurrentMaterial->MarkPackageDirty()
331   Цикл — for (TObjectIterator<UWorld> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
333     Объявляет — UWorld* CurrentWorld = *It;
334     Вызывает CurrentWorld->UpdateParameterCollectionInstances(true, true)
337   Вызывает UpdateDefaultResource(true)
340   Перебор — for (UMaterialParameterCollection* DerivedCollection : DerivedCollections)
342     Вызывает DerivedCollection->UpdateDefaultResource(true)
346 Иначе
349   Цикл — for (TObjectIterator<UMaterialParameterCollection> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
351     Объявляет — UMaterialParameterCollection* Collection = *It;
352     Если (Collection != this)
354       Вызывает Collection->UpdateOverrides(this)
359   Цикл — for (TObjectIterator<UWorld> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
361     Объявляет — UWorld* CurrentWorld = *It;
362     Вызывает CurrentWorld->UpdateParameterCollectionInstances(true, false)
365   Вызывает UpdateDefaultResource(false)
368 Ветка препроцессора — #if WITH_EDITOR
369   Вызывает CollectionChangedDelegate.Broadcast()
372 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1338848"></a>

## UMaterialParameterCollection::GetBaseParameterCollectionMemberName

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 375 · function

```
FName UMaterialParameterCollection::GetBaseParameterCollectionMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMaterialParameterCollection, Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает GET_MEMBER_NAME_CHECKED(UMaterialParameterCollection, Base)
```

<a id="sym-1338849"></a>

## SplitParameterName

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 382 · function

```
TTuple<FString,int32> SplitParameterName(FName ParameterName)
```

AST · строки 382–402

```
384 Объявляет — FString NameString;
385 Вызывает ParameterName.ToString(NameString)
387 Объявляет — int32 Number = 0;
388 Объявляет — int32 NumberStartIndex = NameString.FindLastCharByPredicate([](TCHAR Letter){ return !FChar::IsDigit(Letter); }) + 1;
389 Если (NumberStartIndex < NameString.Len())
391   Вызывает ensure(TCString<TCHAR>::IsNumeric(&NameString[NumberStartIndex]))
392   Вызывает TTypeFromString<int32>::FromString(Number, &NameString[NumberStartIndex])
393   Вызывает NameString.LeftInline(NumberStartIndex)
396 Если (NameString.IsEmpty())
398   Записывает в NameString значение TEXT("Param")
401 Возвращает { MoveTemp(NameString), Number }
```

<a id="sym-1338850"></a>

## SplitParameterName::__anon606330f60202

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 388 · function

```
SplitParameterName::__anon606330f60202(TCHAR Letter)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — []
388 Возвращает !FChar::IsDigit(Letter)
```

<a id="sym-1338851"></a>

## UMaterialParameterCollection::SanitizeParameters

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 405 · function

```
void UMaterialParameterCollection::SanitizeParameters(TArray<FCollectionParameterType> UMaterialParameterCollection::* CollectionParameters)
```

AST с фрагментами · строки 405–460

```
407 Объявляет — TSet<FGuid> ActiveParameterIds;
408 Объявляет — TMap<FString, TSet<int32>> ActiveParameterNames;
412 Цикл — for (const UMaterialParameterCollection* BaseCollection = Base; BaseCollection; BaseCollection = BaseCollection->Base)
415   Цикл — for (int32 BaseParameterIndex = 0; BaseParameterIndex < (BaseCollection->*CollectionParameters).Num(); ++BaseParameterIndex)
417     Объявляет — const FCollectionParameterType& BaseCollectionParameter = (BaseCollection->*CollectionParameters)[BaseParameterIndex];
420     Вызывает ActiveParameterIds.Add(BaseCollectionParameter.Id)
423     Объявляет — TTuple<FString, int32> ParameterNameAndNumber = SplitParameterName(BaseCollectionParameter.ParameterName);
426     Вызывает ActiveParameterNames.FindOrAdd(get<0>(ParameterNameAndNumber)).Add(get<1>(ParameterNameAndNumber))
431 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < (this->*CollectionParameters).Num(); ++ParameterIndex)
433   Объявляет — FCollectionParameterType& CollectionParameter = (this->*CollectionParameters)[ParameterIndex];
436   Цикл с условием — while (ActiveParameterIds.Contains(CollectionParameter.Id))
438     Вызывает FPlatformMisc::CreateGuid(CollectionParameter.Id)
440   Вызывает ActiveParameterIds.Add(CollectionParameter.Id)
443   Объявляет — TTuple<FString, int32> ParameterNameAndNumber = SplitParameterName(CollectionParameter.ParameterName);
446   Объявляет — int32 ParameterNumber = get<1>(ParameterNameAndNumber);
447   Объявляет — TSet<int32>& ActiveParameterNumbers = ActiveParameterNames.FindOrAdd(get<0>(ParameterNameAndNumber));
448   Цикл с условием — while (ActiveParameterNumbers.Contains(ParameterNumber))
450     Операция — ++ParameterNumber
452   Вызывает ActiveParameterNumbers.Add(ParameterNumber)
455   Если (ParameterNumber != get<1>(ParameterNameAndNumber))
457     Записывает в CollectionParameter.ParameterName значение FName(*FString::Printf(TEXT("%s%u"), *get<0>(ParameterNameAndNumber), ParameterNumber))
```

<a id="sym-1338852"></a>

## UMaterialParameterCollection::UpdateOverrides

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 462 · function

```
bool UMaterialParameterCollection::UpdateOverrides(UMaterialParameterCollection * BaseCollection)
```

AST · строки 462–512

```
464 Если (!Base || (Base != BaseCollection && !Base->UpdateOverrides(BaseCollection)))
467   Возвращает false
471 Вызывает SanitizeParameters(&UMaterialParameterCollection::ScalarParameters)
472 Вызывает SanitizeParameters(&UMaterialParameterCollection::VectorParameters)
475 Если (BaseStateId == Base->StateId)
477   Возвращает true
480 Записывает в BaseStateId значение Base->StateId
484 Записывает в StateId значение FGuid::NewGuid()
487 Объявляет — TMap<FGuid, float> ScalarParameterBaseOverridesCache;
488 Вызывает Swap(ScalarParameterBaseOverridesCache, ScalarParameterBaseOverrides)
489 Вызывает ScalarParameterBaseOverrides.Empty(ScalarParameterBaseOverridesCache.Num())
490 Перебор — for (auto& Entry : ScalarParameterBaseOverridesCache)
492   Если (Base->GetParameterName(Entry.Key) != NAME_None)
494     Вызывает ScalarParameterBaseOverrides.Add(Entry)
499 Объявляет — TMap<FGuid, FLinearColor> VectorParameterBaseOverridesCache;
500 Вызывает Swap(VectorParameterBaseOverridesCache, VectorParameterBaseOverrides)
501 Вызывает VectorParameterBaseOverrides.Empty(VectorParameterBaseOverridesCache.Num())
502 Перебор — for (auto& Entry : VectorParameterBaseOverridesCache)
504   Если (Base->GetParameterName(Entry.Key) != NAME_None)
506     Вызывает VectorParameterBaseOverrides.Add(Entry)
511 Возвращает true
```

<a id="sym-1338853"></a>

## UMaterialParameterCollection::GetScalarParameterIndexByName

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 514 · function

```
int32 UMaterialParameterCollection::GetScalarParameterIndexByName(FName ParameterName) const
```

AST · строки 514–526

```
517 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < ScalarParameters.Num(); ParameterIndex++)
519   Если (ScalarParameters[ParameterIndex].ParameterName == ParameterName)
521     Возвращает ParameterIndex
525 Возвращает -1
```

<a id="sym-1338854"></a>

## UMaterialParameterCollection::GetVectorParameterIndexByName

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 528 · function

```
int32 UMaterialParameterCollection::GetVectorParameterIndexByName(FName ParameterName) const
```

AST · строки 528–540

```
531 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < VectorParameters.Num(); ParameterIndex++)
533   Если (VectorParameters[ParameterIndex].ParameterName == ParameterName)
535     Возвращает ParameterIndex
539 Возвращает -1
```

<a id="sym-1338855"></a>

## UMaterialParameterCollection::GetScalarParameterNames

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 542 · function

```
TArray<FName> UMaterialParameterCollection::GetScalarParameterNames() const
```

AST · строки 542–547

```
544 Объявляет — TArray<FName> Names;
545 Вызывает GetParameterNames(Names, false)
546 Возвращает Names
```

<a id="sym-1338856"></a>

## UMaterialParameterCollection::GetVectorParameterNames

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 549 · function

```
TArray<FName> UMaterialParameterCollection::GetVectorParameterNames() const
```

AST · строки 549–554

```
551 Объявляет — TArray<FName> Names;
552 Вызывает GetParameterNames(Names, true)
553 Возвращает Names
```

<a id="sym-1338857"></a>

## UMaterialParameterCollection::GetScalarParameterDefaultValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 556 · function

```
float UMaterialParameterCollection::GetScalarParameterDefaultValue(FName ParameterName,bool & bParameterFound) const
```

AST · строки 556–586

```
558 Цикл — for (const UMaterialParameterCollection* BaseCollection = this; BaseCollection; BaseCollection = BaseCollection->Base)
561   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < BaseCollection->ScalarParameters.Num(); ++ParameterIndex)
563     Объявляет — const FCollectionScalarParameter& CollectionParameter = BaseCollection->ScalarParameters[ParameterIndex];
564     Если (CollectionParameter.ParameterName == ParameterName)
566       Записывает в bParameterFound значение true
569       Цикл — for (const UMaterialParameterCollection* OverrideCollection = this; OverrideCollection != BaseCollection; OverrideCollection = OverrideCollection->Base)
571         Если (const float* OverrideValue = OverrideCollection->ScalarParameterBaseOverrides.Find(CollectionParameter.Id))
574           Возвращает *OverrideValue
579       Возвращает CollectionParameter.DefaultValue
584 Записывает в bParameterFound значение false
585 Возвращает 0.f
```

<a id="sym-1338858"></a>

## UMaterialParameterCollection::GetVectorParameterDefaultValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 588 · function

```
FLinearColor UMaterialParameterCollection::GetVectorParameterDefaultValue(FName ParameterName,bool & bParameterFound) const
```

AST · строки 588–618

```
590 Цикл — for (const UMaterialParameterCollection* BaseCollection = this; BaseCollection; BaseCollection = BaseCollection->Base)
593   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < BaseCollection->VectorParameters.Num(); ++ParameterIndex)
595     Объявляет — const FCollectionVectorParameter& CollectionParameter = BaseCollection->VectorParameters[ParameterIndex];
596     Если (CollectionParameter.ParameterName == ParameterName)
598       Записывает в bParameterFound значение true
601       Цикл — for (const UMaterialParameterCollection* OverrideCollection = this; OverrideCollection != BaseCollection; OverrideCollection = OverrideCollection->Base)
603         Если (const FLinearColor* OverrideValue = OverrideCollection->VectorParameterBaseOverrides.Find(CollectionParameter.Id))
606           Возвращает *OverrideValue
611       Возвращает CollectionParameter.DefaultValue
616 Записывает в bParameterFound значение false
617 Возвращает FLinearColor::Black
```

<a id="sym-1338859"></a>

## UMaterialParameterCollection::GetBaseParameterCollection

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 620 · function

```
UMaterialParameterCollection * UMaterialParameterCollection::GetBaseParameterCollection() const
```

AST · строки 620–623

```
622 Возвращает Base
```

<a id="sym-1338860"></a>

## UMaterialParameterCollection::GetParameterName

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 625 · function

```
FName UMaterialParameterCollection::GetParameterName(const FGuid & Id) const
```

AST · строки 625–651

```
627 Цикл — for (const UMaterialParameterCollection* Collection = this; Collection; Collection = Collection->Base)
630   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Collection->ScalarParameters.Num(); ++ParameterIndex)
632     Объявляет — const FCollectionScalarParameter& CollectionParameter = Collection->ScalarParameters[ParameterIndex];
633     Если (CollectionParameter.Id == Id)
635       Возвращает CollectionParameter.ParameterName
640   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Collection->VectorParameters.Num(); ++ParameterIndex)
642     Объявляет — const FCollectionVectorParameter& CollectionParameter = Collection->VectorParameters[ParameterIndex];
643     Если (CollectionParameter.Id == Id)
645       Возвращает CollectionParameter.ParameterName
650 Возвращает NAME_None
```

<a id="sym-1338861"></a>

## UMaterialParameterCollection::GetParameterId

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 653 · function

```
FGuid UMaterialParameterCollection::GetParameterId(FName ParameterName) const
```

AST · строки 653–679

```
655 Цикл — for (const UMaterialParameterCollection* Collection = this; Collection; Collection = Collection->Base)
658   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Collection->ScalarParameters.Num(); ++ParameterIndex)
660     Объявляет — const FCollectionScalarParameter& CollectionParameter = Collection->ScalarParameters[ParameterIndex];
661     Если (CollectionParameter.ParameterName == ParameterName)
663       Возвращает CollectionParameter.Id
668   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Collection->VectorParameters.Num(); ++ParameterIndex)
670     Объявляет — const FCollectionVectorParameter& CollectionParameter = Collection->VectorParameters[ParameterIndex];
671     Если (CollectionParameter.ParameterName == ParameterName)
673       Возвращает CollectionParameter.Id
678 Возвращает FGuid()
```

<a id="sym-1338862"></a>

## UMaterialParameterCollection::GetParameterIndex

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 681 · function

```
void UMaterialParameterCollection::GetParameterIndex(const FGuid & Id,int32 & OutIndex,int32 & OutComponentIndex) const
```

AST · строки 681–718

```
683 Записывает в OutIndex значение -1
684 Записывает в OutComponentIndex значение -1
686 Объявляет — int32 ScalarParameterBase = GetTotalVectorStorage();
687 Цикл — for (const UMaterialParameterCollection* Collection = this; Collection; Collection = Collection->Base)
690   Объявляет — int32 VectorParameterBase = ScalarParameterBase - Collection->VectorParameters.Num();
691   Записывает в ScalarParameterBase значение VectorParameterBase - FMath::DivideAndRoundUp(Collection->ScalarParameters.Num(), 4)
694   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Collection->ScalarParameters.Num(); ++ParameterIndex)
696     Объявляет — const FCollectionScalarParameter& CollectionParameter = Collection->ScalarParameters[ParameterIndex];
697     Если (CollectionParameter.Id == Id)
700       Записывает в OutIndex значение ScalarParameterBase + ParameterIndex / 4
701       Записывает в OutComponentIndex значение ParameterIndex % 4
702       Завершает вызов без значения
707   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Collection->VectorParameters.Num(); ++ParameterIndex)
709     Объявляет — const FCollectionVectorParameter& CollectionParameter = Collection->VectorParameters[ParameterIndex];
710     Если (CollectionParameter.Id == Id)
713       Записывает в OutIndex значение VectorParameterBase + ParameterIndex
714       Завершает вызов без значения
```

<a id="sym-1338863"></a>

## UMaterialParameterCollection::GetTotalVectorStorage

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 720 · function

```
int32 UMaterialParameterCollection::GetTotalVectorStorage() const
```

AST · строки 720–732

```
723 Объявляет — int32 NumVectors = FMath::DivideAndRoundUp(ScalarParameters.Num(), 4) + VectorParameters.Num();
724 Цикл — for (const UMaterialParameterCollection* Collection = Base; Collection; Collection = Collection->Base)
726   Обновляет NumVectors операцией += с FMath::DivideAndRoundUp(Collection->ScalarParameters.Num(), 4) + Collection->VectorParameters.Num()
728 Вызывает UE_CLOGF(NumVectors > GMaterialParameterCollectionMaxVectorStorage, LogMaterial, Warning, "'%ls' requires more than the maximum configured number of vectors of storage (%u) specified by the 'r.MPC.MaxVectorStorage' cvar.", *GetPathName(), GMaterialParameterCollectionMaxVectorStorage)
731 Возвращает NumVectors
```

<a id="sym-1338864"></a>

## UMaterialParameterCollection::GetParameterNames

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 734 · function

```
void UMaterialParameterCollection::GetParameterNames(TArray<FName> & OutParameterNames,bool bVectorParameters) const
```

AST · строки 734–760

```
736 Если (Base)
739   Вызывает Base->GetParameterNames(OutParameterNames, bVectorParameters)
742 Если (bVectorParameters)
745   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < VectorParameters.Num(); ++ParameterIndex)
747     Объявляет — const FCollectionVectorParameter& Parameter = VectorParameters[ParameterIndex];
748     Вызывает OutParameterNames.Add(Parameter.ParameterName)
751 Иначе
754   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < ScalarParameters.Num(); ++ParameterIndex)
756     Объявляет — const FCollectionScalarParameter& Parameter = ScalarParameters[ParameterIndex];
757     Вызывает OutParameterNames.Add(Parameter.ParameterName)
```

<a id="sym-1338865"></a>

## UMaterialParameterCollection::GetScalarParameterByName

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 762 · function

```
const FCollectionScalarParameter * UMaterialParameterCollection::GetScalarParameterByName(FName ParameterName) const
```

AST · строки 762–778

```
765 Цикл — for (const UMaterialParameterCollection* Collection = this; Collection; Collection = Collection->Base)
767   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Collection->ScalarParameters.Num(); ++ParameterIndex)
769     Объявляет — const FCollectionScalarParameter& CollectionParameter = Collection->ScalarParameters[ParameterIndex];
770     Если (CollectionParameter.ParameterName == ParameterName)
772       Возвращает &CollectionParameter
777 Возвращает nullptr
```

<a id="sym-1338866"></a>

## UMaterialParameterCollection::GetVectorParameterByName

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 780 · function

```
const FCollectionVectorParameter * UMaterialParameterCollection::GetVectorParameterByName(FName ParameterName) const
```

AST · строки 780–796

```
783 Цикл — for (const UMaterialParameterCollection* Collection = this; Collection; Collection = Collection->Base)
785   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Collection->VectorParameters.Num(); ++ParameterIndex)
787     Объявляет — const FCollectionVectorParameter& CollectionParameter = Collection->VectorParameters[ParameterIndex];
788     Если (CollectionParameter.ParameterName == ParameterName)
790       Возвращает &CollectionParameter
795 Возвращает nullptr
```

<a id="sym-1338867"></a>

## UMaterialParameterCollection::CreateBufferStruct

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 798 · function

```
void UMaterialParameterCollection::CreateBufferStruct()
```

AST · строки 798–829

```
800 Если (UNLIKELY(!FApp::CanEverRenderOrProduceRenderData()))
802   Завершает вызов без значения
805 Объявляет — TArray<FShaderParametersMetadata::FMember> Members;
806 Объявляет — uint32 NextMemberOffset = 0;
808 Объявляет — const uint32 NumVectors = GetTotalVectorStorage();
809 Операция — new(Members) FShaderParametersMetadata::FMember(TEXT("Vectors"),TEXT(""),__LINE__,NextMemberOffset,UBMT_FLOAT32,EShaderPrecisionModifier::Half,1,4,NumVectors, nullptr)
810 Объявляет — const uint32 VectorArraySize = NumVectors * sizeof(FVector4f);
811 Обновляет NextMemberOffset операцией += с VectorArraySize
812 Объявляет — const uint32 StructSize = Align(NextMemberOffset, SHADER_PARAMETER_STRUCT_ALIGNMENT);
817 Записывает в UniformBufferStruct значение MakeUnique<FShaderParametersMetadata>( FShaderParametersMetadata::EUseCase::DataDrivenUniformBuffer, EUniformBufferBindingFlags::Shader, TEXT("MaterialCollection"), TEXT("MaterialCollection"), TEXT("MaterialCollection"), nullptr, __FILE__, __LINE__, StructSize, Members )
```

<a id="sym-1338868"></a>

## UMaterialParameterCollection::GetDefaultParameterData

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 831 · function

```
void UMaterialParameterCollection::GetDefaultParameterData(TArray<FVector4f> & ParameterData) const
```

Передаёт управление GetParameterData с аргументами ParameterData, nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 831–834

```
833 Вызывает GetParameterData(ParameterData, nullptr, nullptr)
```

<a id="sym-1338869"></a>

## UMaterialParameterCollection::GetParameterData

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 836 · function

```
void UMaterialParameterCollection::GetParameterData(TArray<FVector4f> & ParameterData,const TMap<FName,float> * ScalarParameterInstanceOverrides,const TMap<FName,FLinearColor> * VectorParameterInstanceOverrides) const
```

AST · строки 836–920

```
841 Вызывает ParameterData.SetNum(GetTotalVectorStorage())
843 Объявляет — int32 ScalarParameterBase = ParameterData.Num();
844 Цикл — for (const UMaterialParameterCollection* BaseCollection = this; BaseCollection; BaseCollection = BaseCollection->Base)
847   Объявляет — int32 VectorParameterBase = ScalarParameterBase - BaseCollection->VectorParameters.Num();
848   Записывает в ScalarParameterBase значение VectorParameterBase - FMath::DivideAndRoundUp(BaseCollection->ScalarParameters.Num(), 4)
851   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < BaseCollection->ScalarParameters.Num(); ++ParameterIndex)
853     Объявляет — const FCollectionScalarParameter& CollectionParameter = BaseCollection->ScalarParameters[ParameterIndex];
854     Объявляет — FVector4f& CurrentVector = ParameterData[ScalarParameterBase + ParameterIndex / 4];
857     Объявляет — float& CurrentValue = CurrentVector[ParameterIndex % 4];
860     Если (ScalarParameterInstanceOverrides)
863       Если (const float* OverrideValue = ScalarParameterInstanceOverrides->Find(CollectionParameter.ParameterName))
866         Записывает в CurrentValue значение *OverrideValue
867         Переходит к следующей итерации — continue;
872     Записывает в CurrentValue значение CollectionParameter.DefaultValue
875     Цикл — for (const UMaterialParameterCollection* OverrideCollection = this; OverrideCollection != BaseCollection; OverrideCollection = OverrideCollection->Base)
877       Если (const float* OverrideValue = OverrideCollection->ScalarParameterBaseOverrides.Find(CollectionParameter.Id))
880         Записывает в CurrentValue значение *OverrideValue
881         Выходит из ближайшего цикла или switch — break;
887   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < BaseCollection->VectorParameters.Num(); ++ParameterIndex)
889     Объявляет — const FCollectionVectorParameter& CollectionParameter = BaseCollection->VectorParameters[ParameterIndex];
891     Объявляет — FVector4f& CurrentValue = ParameterData[VectorParameterBase + ParameterIndex];
894     Если (VectorParameterInstanceOverrides)
897       Если (const FLinearColor* OverrideValue = VectorParameterInstanceOverrides->Find(CollectionParameter.ParameterName))
900         Записывает в CurrentValue значение *OverrideValue
901         Переходит к следующей итерации — continue;
906     Записывает в CurrentValue значение CollectionParameter.DefaultValue
909     Цикл — for (const UMaterialParameterCollection* OverrideCollection = this; OverrideCollection != BaseCollection; OverrideCollection = OverrideCollection->Base)
911       Если (const FLinearColor* OverrideValue = OverrideCollection->VectorParameterBaseOverrides.Find(CollectionParameter.Id))
914         Записывает в CurrentValue значение *OverrideValue
915         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338870"></a>

## UMaterialParameterCollection::UpdateDefaultResource

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 922 · function

```
void UMaterialParameterCollection::UpdateDefaultResource(bool bRecreateUniformBuffer)
```

AST · строки 922–944

```
924 Если (UNLIKELY(!FApp::CanEverRender()))
926   Завершает вызов без значения
930 Объявляет — TArray<FVector4f> ParameterData;
931 Вызывает GetDefaultParameterData(ParameterData)
932 Вызывает DefaultResource->GameThread_UpdateContents(StateId, ParameterData, GetFName(), bRecreateUniformBuffer)
934 Объявляет — FGuid Id = StateId;
935 Объявляет — FMaterialParameterCollectionInstanceResource* Resource = DefaultResource;
936 Вызывает ENQUEUE_RENDER_COMMAND(UpdateDefaultResourceCommand)( [Id, Resource](FRHICommandListImmediate& RHICmdList) { // Async RDG tasks can call FMaterialShader::SetParameters which touch material parameter collections. FRDGBuilder::WaitForAsyncExecuteTask(); GDefaultMaterialParameterCollectionInstances.Add(Id, Resource); } )
```

<a id="sym-1338871"></a>

## UMaterialParameterCollection::UpdateDefaultResource::__anon606330f60302

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 938 · function

```
UMaterialParameterCollection::UpdateDefaultResource::__anon606330f60302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 938–942

```
937 Захват лямбды — [Id, Resource]
940 Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
941 Вызывает GDefaultMaterialParameterCollectionInstances.Add(Id, Resource)
```

<a id="sym-1338872"></a>

## UMaterialParameterCollectionInstance::UMaterialParameterCollectionInstance

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 946 · function

```
UMaterialParameterCollectionInstance::UMaterialParameterCollectionInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 946–951

```
947 Инициализирует — : Super(ObjectInitializer)
949 Записывает в Resource значение nullptr
950 Записывает в bNeedsRenderStateUpdate значение false
```

<a id="sym-1338873"></a>

## UMaterialParameterCollectionInstance::PostInitProperties

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 953 · function

```
void UMaterialParameterCollectionInstance::PostInitProperties()
```

AST · строки 953–961

```
955 Вызывает Super::PostInitProperties()
957 Если (!HasAnyFlags(RF_ClassDefaultObject) && FApp::CanEverRender())
959   Записывает в Resource значение new FMaterialParameterCollectionInstanceResource()
```

<a id="sym-1338874"></a>

## UMaterialParameterCollectionInstance::SetCollection

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 963 · function

```
void UMaterialParameterCollectionInstance::SetCollection(UMaterialParameterCollection * InCollection,UWorld * InWorld)
```

AST · строки 963–967

```
965 Записывает в Collection значение InCollection
966 Записывает в World значение InWorld
```

<a id="sym-1338875"></a>

## UMaterialParameterCollectionInstance::SetScalarParameterValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 969 · function

```
bool UMaterialParameterCollectionInstance::SetScalarParameterValue(FName ParameterName,float ParameterValue)
```

AST · строки 969–1006

```
971 Если (!World.IsValid())
973   Возвращает false
976 Вызывает check(Collection.IsValid())
978 Если (Collection->GetScalarParameterByName(ParameterName))
980   Объявляет — float* ExistingValue = ScalarParameterValues.Find(ParameterName);
981   Объявляет — bool bUpdateUniformBuffer = false;
983   Если (ExistingValue && *ExistingValue != ParameterValue)
986     Записывает в bUpdateUniformBuffer значение true
987     Записывает в *ExistingValue значение ParameterValue
989   Иначе
989     Если (!ExistingValue)
992       Записывает в bUpdateUniformBuffer значение true
993       Вызывает ScalarParameterValues.Add(ParameterName, ParameterValue)
996   Если (bUpdateUniformBuffer)
998     Вызывает UpdateRenderState(false)
999     Вызывает ScalarParameterUpdatedDelegate.Broadcast(ScalarParameterUpdate(ParameterName, ParameterValue))
1002   Возвращает true
1005 Возвращает false
```

<a id="sym-1338876"></a>

## UMaterialParameterCollectionInstance::SetVectorParameterValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1008 · function

```
bool UMaterialParameterCollectionInstance::SetVectorParameterValue(FName ParameterName,const FLinearColor & ParameterValue)
```

AST · строки 1008–1045

```
1010 Если (!World.IsValid())
1012   Возвращает false
1015 Вызывает check(Collection.IsValid())
1017 Если (Collection->GetVectorParameterByName(ParameterName))
1019   Объявляет — FLinearColor* ExistingValue = VectorParameterValues.Find(ParameterName);
1020   Объявляет — bool bUpdateUniformBuffer = false;
1022   Если (ExistingValue && *ExistingValue != ParameterValue)
1025     Записывает в bUpdateUniformBuffer значение true
1026     Записывает в *ExistingValue значение ParameterValue
1028   Иначе
1028     Если (!ExistingValue)
1031       Записывает в bUpdateUniformBuffer значение true
1032       Вызывает VectorParameterValues.Add(ParameterName, ParameterValue)
1035   Если (bUpdateUniformBuffer)
1037     Вызывает UpdateRenderState(false)
1038     Вызывает VectorParameterUpdatedDelegate.Broadcast(VectorParameterUpdate(ParameterName, ParameterValue))
1041   Возвращает true
1044 Возвращает false
```

<a id="sym-1338877"></a>

## UMaterialParameterCollectionInstance::GetScalarParameterValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1047 · function

```
bool UMaterialParameterCollectionInstance::GetScalarParameterValue(FName ParameterName,float & OutParameterValue) const
```

AST · строки 1047–1055

```
1049 Если (const FCollectionScalarParameter* Parameter = Collection->GetScalarParameterByName(ParameterName))
1051   Возвращает GetScalarParameterValue(*Parameter, OutParameterValue)
1054 Возвращает false
```

<a id="sym-1338878"></a>

## UMaterialParameterCollectionInstance::GetVectorParameterValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1057 · function

```
bool UMaterialParameterCollectionInstance::GetVectorParameterValue(FName ParameterName,FLinearColor & OutParameterValue) const
```

AST · строки 1057–1065

```
1059 Если (const FCollectionVectorParameter* Parameter = Collection->GetVectorParameterByName(ParameterName))
1061   Возвращает GetVectorParameterValue(*Parameter, OutParameterValue)
1064 Возвращает false
```

<a id="sym-1338879"></a>

## UMaterialParameterCollectionInstance::GetScalarParameterValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1067 · function

```
bool UMaterialParameterCollectionInstance::GetScalarParameterValue(const FCollectionScalarParameter & Parameter,float & OutParameterValue) const
```

AST · строки 1067–1072

```
1069 Объявляет — const float* InstanceValue = ScalarParameterValues.Find(Parameter.ParameterName);
1070 Записывает в OutParameterValue значение InstanceValue != nullptr ? *InstanceValue : Parameter.DefaultValue
1071 Возвращает true
```

<a id="sym-1338880"></a>

## UMaterialParameterCollectionInstance::GetVectorParameterValue

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1074 · function

```
bool UMaterialParameterCollectionInstance::GetVectorParameterValue(const FCollectionVectorParameter & Parameter,FLinearColor & OutParameterValue) const
```

AST · строки 1074–1079

```
1076 Объявляет — const FLinearColor* InstanceValue = VectorParameterValues.Find(Parameter.ParameterName);
1077 Записывает в OutParameterValue значение InstanceValue != nullptr ? *InstanceValue : Parameter.DefaultValue
1078 Возвращает true
```

<a id="sym-1338881"></a>

## UMaterialParameterCollectionInstance::UpdateRenderState

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1081 · function

```
void UMaterialParameterCollectionInstance::UpdateRenderState(bool bRecreateUniformBuffer)
```

AST · строки 1081–1096

```
1084 Если (!World.IsValid() || World->GetNetMode() == NM_DedicatedServer)
1086   Завершает вызов без значения
1089 Записывает в bNeedsRenderStateUpdate значение true
1090 Вызывает World->SetMaterialParameterCollectionInstanceNeedsUpdate()
1092 Если (!GDeferUpdateRenderStates || bRecreateUniformBuffer)
1094   Вызывает DeferredUpdateRenderState(bRecreateUniformBuffer)
```

<a id="sym-1338882"></a>

## UMaterialParameterCollectionInstance::DeferredUpdateRenderState

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1098 · function

```
void UMaterialParameterCollectionInstance::DeferredUpdateRenderState(bool bRecreateUniformBuffer)
```

AST · строки 1098–1111

```
1100 Вызывает checkf(bNeedsRenderStateUpdate || !bRecreateUniformBuffer, TEXT("DeferredUpdateRenderState was told to recreate the uniform buffer, but there's nothing to update"))
1102 Если (bNeedsRenderStateUpdate && World.IsValid())
1105   Объявляет — TArray<FVector4f> ParameterData;
1106   Вызывает GetParameterData(ParameterData)
1107   Вызывает Resource->GameThread_UpdateContents(Collection.IsValid() ? Collection->StateId : FGuid(), ParameterData, GetFName(), bRecreateUniformBuffer)
1110 Записывает в bNeedsRenderStateUpdate значение false
```

<a id="sym-1338883"></a>

## UMaterialParameterCollectionInstance::ForceReturnToDefaultValues

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1113 · function

```
void UMaterialParameterCollectionInstance::ForceReturnToDefaultValues()
```

AST · строки 1113–1119

```
1115 Вызывает ScalarParameterValues.Empty()
1116 Вызывает VectorParameterValues.Empty()
1117 Объявляет — bool bNeedsUniformBuffer = !(Resource && Resource->GetUniformBuffer() && Resource->GetUniformBuffer()->IsValid());
1118 Вызывает UpdateRenderState(bNeedsUniformBuffer)
```

<a id="sym-1338884"></a>

## UMaterialParameterCollectionInstance::GetParameterData

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1121 · function

```
void UMaterialParameterCollectionInstance::GetParameterData(TArray<FVector4f> & ParameterData) const
```

AST · строки 1121–1127

```
1123 Если (const UMaterialParameterCollection* BaseCollection = Collection.Get())
1125   Вызывает BaseCollection->GetParameterData(ParameterData, &ScalarParameterValues, &VectorParameterValues)
```

<a id="sym-1338885"></a>

## UMaterialParameterCollectionInstance::FinishDestroy

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1129 · function

```
void UMaterialParameterCollectionInstance::FinishDestroy()
```

AST · строки 1129–1138

```
1131 Если (Resource)
1133   Вызывает Resource->GameThread_Destroy()
1134   Записывает в Resource значение nullptr
1137 Вызывает Super::FinishDestroy()
```

<a id="sym-1338886"></a>

## FMaterialParameterCollectionInstanceResource::GameThread_UpdateContents

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1140 · function

```
void FMaterialParameterCollectionInstanceResource::GameThread_UpdateContents(const FGuid & InGuid,const TArray<FVector4f> & Data,const FName & InOwnerName,bool bRecreateUniformBuffer)
```

AST · строки 1140–1159

```
1142 Если (UNLIKELY(!FApp::CanEverRender()))
1144   Завершает вызов без значения
1147 Объявляет — FMaterialParameterCollectionInstanceResource* Resource = this;
1148 Вызывает ENQUEUE_RENDER_COMMAND(UpdateCollectionCommand)( [InGuid, Data, InOwnerName, Resource, bRecreateUniformBuffer](FRHICommandListImmediate& RHICmdList) { if (bRecreateUniformBuffer) { // Async RDG tasks can call FMaterialShader::SetParameters which touch material parameter collections. FRDGBuilder::WaitForAsyncExecuteTask(); } Resource->UpdateContents(InGuid, Data, InOwnerName, bRecreateUniformBuffer); } )
```

<a id="sym-1338887"></a>

## FMaterialParameterCollectionInstanceResource::GameThread_UpdateContents::__anon606330f60402

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1150 · function

```
FMaterialParameterCollectionInstanceResource::GameThread_UpdateContents::__anon606330f60402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1150–1157

```
1149 Захват лямбды — [InGuid, Data, InOwnerName, Resource, bRecreateUniformBuffer]
1151 Если (bRecreateUniformBuffer)
1154   Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
1156 Вызывает Resource->UpdateContents(InGuid, Data, InOwnerName, bRecreateUniformBuffer)
```

<a id="sym-1338888"></a>

## FMaterialParameterCollectionInstanceResource::GameThread_Destroy

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1161 · function

```
void FMaterialParameterCollectionInstanceResource::GameThread_Destroy()
```

AST · строки 1161–1180

```
1163 Объявляет — FMaterialParameterCollectionInstanceResource* Resource = this;
1164 Вызывает ENQUEUE_RENDER_COMMAND(DestroyCollectionCommand)( [Resource](FRHICommandListImmediate& RHICmdList) { // Async RDG tasks can call FMaterialShader::SetParameters which touch material parameter collections. FRDGBuilder::WaitForAsyncExecuteTask(); Resource->UniformBuffer.SafeRelease(); // FRHIUniformBuffer instances take raw pointers to the layout struct. // Delete the resource instance (and its layout) on the RHI thread to avoid deleting the layout // whilst the RHI is using it, and also avoid having to completely flush the RHI thread. RHICmdList.EnqueueLambda([Resource](FRHICommandListImmediate&) { delete Resource; }); } )
```

<a id="sym-1338889"></a>

## FMaterialParameterCollectionInstanceResource::GameThread_Destroy::__anon606330f60502

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1166 · function

```
FMaterialParameterCollectionInstanceResource::GameThread_Destroy::__anon606330f60502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1166–1178

```
1165 Захват лямбды — [Resource]
1168 Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
1169 Вызывает Resource->UniformBuffer.SafeRelease()
1174 Вызывает RHICmdList.EnqueueLambda([Resource](FRHICommandListImmediate&) { delete Resource; })
```

<a id="sym-1338890"></a>

## FMaterialParameterCollectionInstanceResource::GameThread_Destroy::__anon606330f60502::__anon606330f60602

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1175 · function

```
FMaterialParameterCollectionInstanceResource::GameThread_Destroy::__anon606330f60502::__anon606330f60602(FRHICommandListImmediate&)
```

Лямбда AST · строки 1175–1177

```
1174 Захват лямбды — [Resource]
1176 Операция — delete Resource
```

<a id="sym-1338891"></a>

## FMaterialParameterCollectionInstanceResource::FMaterialParameterCollectionInstanceResource

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1182 · prototype

```
FMaterialParameterCollectionInstanceResource::FMaterialParameterCollectionInstanceResource()
```

Явное объявление · строки 1182–1182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1338892"></a>

## FMaterialParameterCollectionInstanceResource::~FMaterialParameterCollectionInstanceResource

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1184 · function

```
FMaterialParameterCollectionInstanceResource::~FMaterialParameterCollectionInstanceResource()
```

AST · строки 1184–1187

```
1186 Вызывает check(!UniformBuffer.IsValid())
```

<a id="sym-1338893"></a>

## FMaterialParameterCollectionInstanceResource::UpdateContents

Source/Runtime/Engine/Private/Materials/ParameterCollection.cpp, строка 1189 · function

```
void FMaterialParameterCollectionInstanceResource::UpdateContents(const FGuid & InId,const TArray<FVector4f> & Data,const FName & InOwnerName,bool bRecreateUniformBuffer)
```

AST · строки 1189–1216

```
1191 Записывает в Id значение InId
1192 Записывает в OwnerName значение InOwnerName
1194 Если (InId != FGuid() && Data.Num() > 0)
1196   Объявляет — const uint32 NewSize = Data.GetTypeSize() * Data.Num();
1197   Вызывает check(UniformBufferLayout == nullptr || UniformBufferLayout->Resources.Num() == 0)
1199   Если (!bRecreateUniformBuffer && IsValidRef(UniformBuffer))
1201     Вызывает check(NewSize == UniformBufferLayout->ConstantBufferSize)
1202     Вызывает check(UniformBuffer->GetLayoutPtr() == UniformBufferLayout)
1203     Вызывает FRHICommandListImmediate::Get().UpdateUniformBuffer(UniformBuffer, Data.GetData())
1205   Иначе
1207     Объявляет — FRHIUniformBufferLayoutInitializer UniformBufferLayoutInitializer(TEXT("MaterialParameterCollectionInstanceResource"));
1208     Записывает в UniformBufferLayoutInitializer.ConstantBufferSize значение NewSize
1209     Вызывает UniformBufferLayoutInitializer.ComputeHash()
1211     Записывает в UniformBufferLayout значение RHICreateUniformBufferLayout(UniformBufferLayoutInitializer)
1213     Записывает в UniformBuffer значение RHICreateUniformBuffer(Data.GetData(), UniformBufferLayout, UniformBuffer_MultiFrame)
```

<a id="sym-1338894"></a>

## Substring

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 5 · function

```
FStringView Substring(const FString & String,int Begin,int Length)
```

AST · строки 5–8

```
7 Возвращает { GetData(String) + Begin, Length}
```

<a id="sym-1338895"></a>

## FStringTemplate::FStringTemplate

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 10 · function

```
FStringTemplate::FStringTemplate()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1338896"></a>

## FStringTemplate::Load

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 14 · function

```
bool FStringTemplate::Load(FString TemplateStringArg,FErrorInfo & OutErrorinfo)
```

AST · строки 14–141

```
16 Объявляет — TArray<FChunk> NewChunks;
17 Объявляет — int32 ChunkBegin = 0;
18 Объявляет — int32 ChunkLength = 0;
19 Объявляет — int32 Offset = 0;
20 Объявляет — int32 Line = 1;
21 Объявляет — TCHAR Char = 0;
22 Записывает в NumNamedParameters значение 0
24 Записывает в OutErrorinfo значение {}
28 Объявляет — auto Next = [&]() -> TCHAR { ++Offset; ++ChunkLength; if (Offset < TemplateStringArg.Len()) { Char = TemplateStringArg[Offset]; } else { Char = 0; } return Char; };
45 Объявляет — auto Accept = [&](TCHAR C) -> bool { if (Char == C) { Next(); return true; } return false; };
57 Объявляет — auto PushChunk = [&](bool bIsParameter) { NewChunks.Add({ Substring(TemplateStringArg, ChunkBegin, ChunkLength), bIsParameter }); ChunkBegin = Offset; ChunkLength = 0; };
65 Записывает в Char значение TemplateStringArg.IsEmpty() ? 0 : TemplateStringArg[0]
68 Цикл с условием — while (Char != 0)
71   Записывает в OutErrorinfo.Line значение Line
72   Записывает в OutErrorinfo.Offset значение Offset
75   Если (Accept('%'))
77     Если (Accept('s'))
79       Обновляет ChunkLength операцией -= с 2
82       Если (ChunkLength > 0)
84         Вызывает PushChunk(false)
88       Вызывает NewChunks.Add({ TEXT(""), true})
90     Иначе
90       Если (Accept('{'))
92         Обновляет ChunkLength операцией -= с 2
95         Если (ChunkLength > 0)
97           Вызывает PushChunk(false)
101         Цикл с условием — while (Char != 0 && Char != '}')
103           Вызывает Next()
107         Если (!Accept('}'))
109           Записывает в OutErrorinfo.Message значение TEXT("missing '}' in named parameter")
110           Возвращает false
113         Обновляет ChunkLength операцией -= с 1
116         Вызывает PushChunk(true)
117         Обновляет NumNamedParameters операцией += с 1
120   Иначе
122     Обновляет Line операцией += с (Char == '\n')
125     Вызывает Next()
130 Если (ChunkLength > 0)
132   Вызывает PushChunk(false)
136 Записывает в TemplateString значение MoveTemp(TemplateStringArg)
137 Записывает в Chunks значение MoveTemp(NewChunks)
139 Возвращает true
```

<a id="sym-1338897"></a>

## FStringTemplate::Load::__anonbf7c26dc0102

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 29 · function

```
TCHAR FStringTemplate::Load::__anonbf7c26dc0102()
```

Лямбда AST · строки 29–41

```
28 Захват лямбды — [&]
30 Операция — ++Offset
31 Операция — ++ChunkLength
32 Если (Offset < TemplateStringArg.Len())
34   Записывает в Char значение TemplateStringArg[Offset]
36 Иначе
38   Записывает в Char значение 0
40 Возвращает Char
```

<a id="sym-1338898"></a>

## FStringTemplate::Load::__anonbf7c26dc0202

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 46 · function

```
bool FStringTemplate::Load::__anonbf7c26dc0202(TCHAR C)
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — [&]
47 Если (Char == C)
49   Вызывает Next()
50   Возвращает true
52 Возвращает false
```

<a id="sym-1338899"></a>

## FStringTemplate::Load::__anonbf7c26dc0302

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 58 · function

```
FStringTemplate::Load::__anonbf7c26dc0302(bool bIsParameter)
```

Лямбда AST · строки 58–62

```
57 Захват лямбды — [&]
59 Вызывает NewChunks.Add({ Substring(TemplateStringArg, ChunkBegin, ChunkLength), bIsParameter })
60 Записывает в ChunkBegin значение Offset
61 Записывает в ChunkLength значение 0
```

<a id="sym-1338900"></a>

## FStringTemplate::GetParameters

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 143 · function

```
void FStringTemplate::GetParameters(TArray<FStringView> & OutParams) const
```

AST · строки 143–153

```
145 Вызывает OutParams.Reserve(NumNamedParameters)
146 Перебор — for (const FChunk& Chunk : Chunks)
148   Если (Chunk.bIsParameter && Chunk.Text.Len() > 0)
150     Вызывает OutParams.Push(Chunk.Text)
```

<a id="sym-1338901"></a>

## FStringTemplateResolver::FStringTemplateResolver

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 155 · function

```
FStringTemplateResolver::FStringTemplateResolver(const FStringTemplate & Template,uint32 ResolvedStringSizeHint)
```

AST · строки 155–159

```
156 Инициализирует — : Template{ Template }
158 Вызывает ResolvedString.Reserve(ResolvedStringSizeHint)
```

<a id="sym-1338902"></a>

## FStringTemplateResolver::Advance

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 161 · function

```
void FStringTemplateResolver::Advance(FStringView NextNamelessParameterValue)
```

AST · строки 161–194

```
164 Цикл — for (; ChunkIndex < Template.Chunks.Num(); ++ChunkIndex)
166   Объявляет — const FStringTemplate::FChunk& Chunk = Template.Chunks[ChunkIndex];
167   Если (Chunk.bIsParameter)
169     Если (Chunk.Text.Len() > 0)
172       Объявляет — const FString* ParameterValue = NamedParameters ? NamedParameters->FindByHash(GetTypeHash(Chunk.Text), Chunk.Text) : nullptr;
173       Если (ParameterValue)
175         Обновляет ResolvedString операцией += с *ParameterValue
178     Иначе
181       Обновляет ResolvedString операцией += с NextNamelessParameterValue
182       Операция — ++ChunkIndex
185       Завершает вызов без значения
188   Иначе
191     Обновляет ResolvedString операцией += с Chunk.Text
```

<a id="sym-1338903"></a>

## FStringTemplateResolver::Finalize

Source/Runtime/Engine/Private/Materials/StringTemplate.cpp, строка 196 · function

```
FString FStringTemplateResolver::Finalize(uint32 NewResolvedStringSizeHint)
```

AST · строки 196–206

```
199 Цикл с условием — while (ChunkIndex < Template.Chunks.Num())
201   Вызывает Advance(TEXT(""))
204 Записывает в ChunkIndex значение 0
205 Возвращает MoveTemp(ResolvedString)
```

<a id="sym-1338904"></a>

## FStringTemplate::FStringTemplate

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 56 · prototype

```
FStringTemplate::FStringTemplate()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338895)

Комментарий исходника

```
Constructs an empty string template.
```

<a id="sym-1338905"></a>

## FStringTemplate::Load

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 65 · prototype

```
bool FStringTemplate::Load(FString TemplateString,FErrorInfo & Errorinfo)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338896)

Комментарий исходника

```
Loads the specified template string for future string resolutions with Resolve().
Returns: whether parsing the string was completed successfully.
Note: `TemplateString` is passed by value as it will be stored within this instance.
       Consider using MoveTemp() to pass ownership of the template string if you
       no longer need it.
```

<a id="sym-1338906"></a>

## FStringTemplate::GetTemplateString

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 70 · function

```
const FString & FStringTemplate::GetTemplateString() const
```

Границы Ctags · строки 70–70

```
70 Возвращает TemplateString
```

<a id="sym-1338907"></a>

## FStringTemplate::GetNumNamedParameters

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 76 · function

```
int32 FStringTemplate::GetNumNamedParameters() const
```

AST · строки 76–76

```
76 Возвращает NumNamedParameters
```

<a id="sym-1338908"></a>

## FStringTemplate::GetParameters

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 81 · prototype

```
void FStringTemplate::GetParameters(TArray<FStringView> & OutParams) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338900)

Комментарий исходника

```
Returns the array of named parameters contained in this template.
```

<a id="sym-1338909"></a>

## FStringTemplateResolver::FStringTemplateResolver

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 127 · prototype

```
FStringTemplateResolver::FStringTemplateResolver(const FStringTemplate & Template,uint32 ResolvedStringSizeHint=0)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338901)

Комментарий исходника

```
Constructs the resolver using specified `Template`.
You can optionally provide a value for `ResolvedStringSizeHint` to be used to reserve
space in the resolved string.
```

<a id="sym-1338910"></a>

## FStringTemplateResolver::GetTemplate

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 132 · function

```
const FStringTemplate & FStringTemplateResolver::GetTemplate() const
```

Границы Ctags · строки 132–132

```
132 Возвращает Template
```

<a id="sym-1338911"></a>

## FStringTemplateResolver::SetParameterMap

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 139 · function

```
void FStringTemplateResolver::SetParameterMap(const TMap<FString,FString> * Parameters)
```

Выполняет присваивание NamedParameters из Parameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в NamedParameters значение Parameters
```

<a id="sym-1338912"></a>

## FStringTemplateResolver::Advance

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 149 · prototype

```
void FStringTemplateResolver::Advance(FStringView NextNamelessParameterValue)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338902)

Комментарий исходника

```
Generates the next section of the string until a nameless parameter is encountered for which
`NextNamelessParameterValue` is used as the replaced value. Call Advance() for each nameless
parameter you need to push.
```

<a id="sym-1338913"></a>

## FStringTemplateResolver::Finalize

Source/Runtime/Engine/Private/Materials/StringTemplate.h, строка 155 · prototype

```
FString FStringTemplateResolver::Finalize(uint32 ResolvedStringSizeHint=0)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338903)

Комментарий исходника

```
Completes generating the string and returns it.
Note: Any subsequent and unresolved nameless parameter will be replaced to the empty string.
```

<a id="sym-1338914"></a>

## GetSubstrateBSDFName

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.cpp, строка 9 · function

```
FString GetSubstrateBSDFName(uint8 BSDFType)
```

AST · строки 9–30

```
11 Выбор ветви — switch (BSDFType)
13   Ветка SUBSTRATE_BSDF_TYPE_SLAB
14     Возвращает TEXT("SLAB")
15   Ветка SUBSTRATE_BSDF_TYPE_VOLUMETRICFOGCLOUD
16     Возвращает TEXT("VOLUMETRICFOGCLOUD")
17   Ветка SUBSTRATE_BSDF_TYPE_UNLIT
18     Возвращает TEXT("UNLIT")
19   Ветка SUBSTRATE_BSDF_TYPE_HAIR
20     Возвращает TEXT("HAIR")
21   Ветка SUBSTRATE_BSDF_TYPE_EYE
22     Возвращает TEXT("EYE")
23   Ветка SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
24     Возвращает TEXT("SINGLELAYERWATER")
25   Ветка SUBSTRATE_BSDF_TYPE_TOON
26     Возвращает TEXT("TOON")
28 Вызывает check(false)
29 Возвращает ""
```

<a id="sym-1338915"></a>

## SubstrateCompilationInfoCreateNullSharedLocalBasis

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.cpp, строка 32 · function

```
FSubstrateRegisteredSharedLocalBasis SubstrateCompilationInfoCreateNullSharedLocalBasis()
```

Возвращает результат FSubstrateRegisteredSharedLocalBasis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FSubstrateRegisteredSharedLocalBasis()
```

<a id="sym-1338916"></a>

## SubstrateCompilationInfoCreateSharedLocalBasis

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.cpp, строка 37 · function

```
FSubstrateRegisteredSharedLocalBasis SubstrateCompilationInfoCreateSharedLocalBasis(FMaterialCompiler * Compiler,int32 NormalCodeChunk,int32 TangentCodeChunk)
```

AST · строки 37–44

```
39 Если (TangentCodeChunk == INDEX_NONE)
41   Возвращает Compiler->SubstrateCompilationInfoRegisterSharedLocalBasis(NormalCodeChunk)
43 Возвращает Compiler->SubstrateCompilationInfoRegisterSharedLocalBasis(NormalCodeChunk, TangentCodeChunk)
```

<a id="sym-1338917"></a>

## SubstrateMaterialPrivate::IsSubstrateEnabled

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.cpp, строка 48 · function

```
bool SubstrateMaterialPrivate::IsSubstrateEnabled()
```

AST · строки 48–52

```
50 Объявляет — static bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
51 Возвращает bSubstrateEnabled
```

<a id="sym-1338918"></a>

## GetSubstrateBSDFName

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 12 · prototype

```
FString GetSubstrateBSDFName(uint8 BSDFType)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338914)

<a id="sym-1338919"></a>

## SubstrateCompilationInfoCreateNullSharedLocalBasis

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 14 · prototype

```
FSubstrateRegisteredSharedLocalBasis SubstrateCompilationInfoCreateNullSharedLocalBasis()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338915)

<a id="sym-1338920"></a>

## SubstrateCompilationInfoCreateSharedLocalBasis

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 15 · prototype

```
FSubstrateRegisteredSharedLocalBasis SubstrateCompilationInfoCreateSharedLocalBasis(FMaterialCompiler * Compiler,int32 NormalCodeChunk,int32 TangentCodeChunk=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338916)

<a id="sym-1338921"></a>

## FSubstrateMaterialComplexity::Reset

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 24 · function

```
void FSubstrateMaterialComplexity::Reset()
```

AST · строки 24–29

```
26 Записывает в bIsComplexSpecial значение false
27 Записывает в bIsSingle значение false
28 Записывает в bIsSimple значение false
```

<a id="sym-1338922"></a>

## FSubstrateMaterialComplexity::SubstrateMaterialType

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 31 · function

```
uint8 FSubstrateMaterialComplexity::SubstrateMaterialType() const
```

AST · строки 31–34

```
33 Возвращает bIsSimple ? SUBSTRATE_MATERIAL_TYPE_SIMPLE : (bIsSingle ? SUBSTRATE_MATERIAL_TYPE_SINGLE : (bIsComplexSpecial ? SUBSTRATE_MATERIAL_TYPE_COMPLEX_SPECIAL : SUBSTRATE_MATERIAL_TYPE_COMPLEX))
```

<a id="sym-1338923"></a>

## FSubstrateMaterialComplexity::IsSimple

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 36 · function

```
bool FSubstrateMaterialComplexity::IsSimple() const
```

AST · строки 36–36

```
36 Возвращает SubstrateMaterialType() == SUBSTRATE_MATERIAL_TYPE_SIMPLE
```

<a id="sym-1338924"></a>

## FSubstrateMaterialComplexity::IsSingle

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 37 · function

```
bool FSubstrateMaterialComplexity::IsSingle() const
```

AST · строки 37–37

```
37 Возвращает SubstrateMaterialType() == SUBSTRATE_MATERIAL_TYPE_SINGLE
```

<a id="sym-1338925"></a>

## FSubstrateMaterialComplexity::IsComplex

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 38 · function

```
bool FSubstrateMaterialComplexity::IsComplex() const
```

AST · строки 38–38

```
38 Возвращает SubstrateMaterialType() == SUBSTRATE_MATERIAL_TYPE_COMPLEX
```

<a id="sym-1338926"></a>

## FSubstrateMaterialComplexity::IsComplexSpecial

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 39 · function

```
bool FSubstrateMaterialComplexity::IsComplexSpecial() const
```

AST · строки 39–39

```
39 Возвращает SubstrateMaterialType() == SUBSTRATE_MATERIAL_TYPE_COMPLEX_SPECIAL
```

<a id="sym-1338927"></a>

## FSubstrateMaterialComplexity::ToString

Source/Runtime/Engine/Private/Materials/SubstrateMaterial.h, строка 41 · function

```
FString FSubstrateMaterialComplexity::ToString(uint8 InMaterialType,bool bUpperCase=false)
```

AST · строки 41–51

```
43 Выбор ветви — switch (InMaterialType)
45   Ветка SUBSTRATE_MATERIAL_TYPE_SIMPLE
45     Возвращает bUpperCase ? TEXT("SIMPLE") : TEXT("Simple")
46   Ветка SUBSTRATE_MATERIAL_TYPE_SINGLE
46     Возвращает bUpperCase ? TEXT("SINGLE") : TEXT("Single")
47   Ветка SUBSTRATE_MATERIAL_TYPE_COMPLEX
47     Возвращает bUpperCase ? TEXT("COMPLEX") : TEXT("Complex")
48   Ветка SUBSTRATE_MATERIAL_TYPE_COMPLEX_SPECIAL
48     Возвращает bUpperCase ? TEXT("COMPLEX SPECIAL") : TEXT("Complex Special")
49   Ветка default
49     Возвращает bUpperCase ? TEXT("UNKOWN") : TEXT("Unknown")
```

<a id="sym-1338928"></a>

## Substrate::GetParametersSharedLocalBasesName

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 23 · function

```
FString Substrate::GetParametersSharedLocalBasesName(ESubstrateCompilationContext CompilationContextIndex)
```

AST · строки 23–34

```
25 Выбор ветви — switch (CompilationContextIndex)
27   Ветка ESubstrateCompilationContext::SCC_Default
28     Возвращает TEXT("SharedLocalBases")
29   Ветка ESubstrateCompilationContext::SCC_FullySimplified
30     Возвращает TEXT("SharedLocalBasesFullySimplified")
32 Вызывает check(false)
33 Возвращает TEXT("ERROR")
```

<a id="sym-1338929"></a>

## Substrate::GetParametersSubstrateTreeName

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 36 · function

```
FString Substrate::GetParametersSubstrateTreeName(ESubstrateCompilationContext CompilationContextIndex)
```

AST · строки 36–47

```
38 Выбор ветви — switch (CompilationContextIndex)
40   Ветка ESubstrateCompilationContext::SCC_Default
41     Возвращает TEXT("SubstrateTree")
42   Ветка ESubstrateCompilationContext::SCC_FullySimplified
43     Возвращает TEXT("SubstrateTreeFullySimplified")
45 Вызывает check(false)
46 Возвращает TEXT("ERROR")
```

<a id="sym-1338930"></a>

## Substrate::GetSubstrateSharedLocalBasisIndexMacroInner

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 50 · function

```
FString Substrate::GetSubstrateSharedLocalBasisIndexMacroInner(const FSubstrateRegisteredSharedLocalBasis & SharedLocalBasis,uint32 Mode)
```

AST · строки 50–57

```
52 Ветка препроцессора — #if WITH_EDITOR
53   Возвращает FString::Printf(TEXT("SHAREDLOCALBASIS_INDEX_%u_%u"), SharedLocalBasis.GraphSharedLocalBasisIndex, Mode)
54   Ветка препроцессора — #else
55     Возвращает TEXT("")
```

<a id="sym-1338931"></a>

## Substrate::GetSubstrateOperatorStr

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 59 · function

```
const TCHAR * Substrate::GetSubstrateOperatorStr(int32 OperatorType)
```

AST · строки 59–93

```
61 Выбор ветви — switch (OperatorType)
63   Ветка SUBSTRATE_OPERATOR_WEIGHT
65     Возвращает TEXT("WEIGHT    ")
67   Ветка SUBSTRATE_OPERATOR_VERTICAL
69     Возвращает TEXT("VERTICAL  ")
71   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
73     Возвращает TEXT("HORIZONTAL")
75   Ветка SUBSTRATE_OPERATOR_ADD
77     Возвращает TEXT("ADD       ")
79   Ветка SUBSTRATE_OPERATOR_SELECT
81     Возвращает TEXT("SELECT    ")
83   Ветка SUBSTRATE_OPERATOR_BSDF
85     Возвращает TEXT("BSDF      ")
87   Ветка SUBSTRATE_OPERATOR_BSDF_LEGACY
89     Возвращает TEXT("BSDFLEGACY")
92 Возвращает TEXT("UNKNOWN   ")
```

<a id="sym-1338932"></a>

## Substrate::FSubstrateCompilationContext::SubstrateEvaluateSharedLocalBases

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 100 · function

```
void Substrate::FSubstrateCompilationContext::SubstrateEvaluateSharedLocalBases(uint8 & OutRequestedSharedLocalBasesCount,FSubstrateDefines * OutSubstrateDefines,MIR::FEmitter * Em)
```

AST · строки 100–246

```
124 Объявляет — FSubstrateRegisteredSharedLocalBasis UsedSharedLocalBasesInfo[SUBSTRATE_MAX_SHAREDLOCALBASES_REGISTERS];
125 Записывает в FinalUsedSharedLocalBasesCount значение 0
126 Записывает в OutRequestedSharedLocalBasesCount значение 0
127 Объявляет — const FString ParameterSharedLocalBasesName = GetParametersSharedLocalBasesName(CompilationContextIndex);
129 Если (CompilationContextIndex == SCC_FullySimplified)
131   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\t#if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1\n"))
134 Цикл — for (int32 OpIt = 0; OpIt < SubstrateMaterialExpressionRegisteredOperators.Num(); ++OpIt)
136   Объявляет — const FSubstrateOperator& BSDFOperator = SubstrateMaterialExpressionRegisteredOperators[OpIt];
137   Если (BSDFOperator.BSDFIndex == INDEX_NONE || BSDFOperator.IsDiscarded())
139     Переходит к следующей итерации — continue;
142   Если (BSDFOperator.BSDFRegisteredSharedLocalBasis.NormalCodeChunk == INDEX_NONE && BSDFOperator.BSDFRegisteredSharedLocalBasis.TangentCodeChunk == INDEX_NONE)
144     Переходит к следующей итерации — continue;
146   Объявляет — const FSubstrateSharedLocalBasesInfo& SubstrateSharedLocalBasesInfo = SubstrateCompilationInfoGetMatchingSharedLocalBasisInfo(BSDFOperator.BSDFRegisteredSharedLocalBasis);
149   Объявляет — bool bAlreadyProcessed = false;
150   Цикл — for (uint8 i = 0; i < FinalUsedSharedLocalBasesCount; ++i)
152     Если (UsedSharedLocalBasesInfo[i].NormalCodeChunkHash == SubstrateSharedLocalBasesInfo.SharedData.NormalCodeChunkHash && (UsedSharedLocalBasesInfo[i].TangentCodeChunkHash == SubstrateSharedLocalBasesInfo.SharedData.TangentCodeChunkHash || BSDFOperator.BSDFRegisteredSharedLocalBasis.TangentCodeChunk == INDEX_NONE))
155       Записывает в bAlreadyProcessed значение true
156       Выходит из ближайшего цикла или switch — break;
159   Если (bAlreadyProcessed)
161     Переходит к следующей итерации — continue;
164   Операция — ++OutRequestedSharedLocalBasesCount
165   Если (FinalUsedSharedLocalBasesCount >= SUBSTRATE_MAX_SHAREDLOCALBASES_REGISTERS)
167     Переходит к следующей итерации — continue;
170   Объявляет — const uint8 FinalSharedLocalBasisIndex = FinalUsedSharedLocalBasesCount++;
171   Записывает в UsedSharedLocalBasesInfo[FinalSharedLocalBasisIndex] значение SubstrateSharedLocalBasesInfo.SharedData
173   Объявляет — FString SubstrateSharedNormalParamName;
174   Объявляет — FString SubstrateSharedTangentParamName;
175   Объявляет — FString SubstrateSharedNormalParamCode;
176   Объявляет — FString SubstrateSharedTangentParamCode;
177   Если (Em)
179     Записывает в SubstrateSharedNormalParamName значение FString(TEXT("SubstrateNormal"))
181     Обновляет SubstrateSharedNormalParamName операцией += с ParameterSharedLocalBasesName
182     Вызывает SubstrateSharedNormalParamName.AppendInt(FinalSharedLocalBasisIndex)
183     Вызывает Em->SetCustomOutputs(SubstrateSharedNormalParamName, { &SubstrateSharedLocalBasesInfo.NormalArg, 1 }, MIR::EMaterialOutputFrequency::PerPixel)
184     Записывает в SubstrateSharedNormalParamCode значение FString::Printf(TEXT("Parameters.%s0"), *SubstrateSharedNormalParamName)
186     Если (SubstrateSharedLocalBasesInfo.TangentArg.IsValid())
188       Записывает в SubstrateSharedTangentParamName значение FString(TEXT("SubstrateTangent"))
190       Обновляет SubstrateSharedTangentParamName операцией += с ParameterSharedLocalBasesName
191       Вызывает SubstrateSharedTangentParamName.AppendInt(FinalSharedLocalBasisIndex)
192       Вызывает Em->SetCustomOutputs(SubstrateSharedTangentParamName, { &SubstrateSharedLocalBasesInfo.TangentArg, 1 }, MIR::EMaterialOutputFrequency::PerPixel)
193       Записывает в SubstrateSharedTangentParamCode значение FString::Printf(TEXT("Parameters.%s0"), *SubstrateSharedTangentParamName)
199   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\tParameters.%s.Normals[%u] = %s;\n"), *ParameterSharedLocalBasesName, FinalSharedLocalBasisIndex, Em ? *SubstrateSharedNormalParamCode : *SubstrateSharedLocalBasesInfo.NormalCode)
200   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\t#if MATERIAL_TANGENTSPACENORMAL\n"))
201   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\tParameters.%s.Normals[%u] *= Parameters.TwoSidedSign;\n"), *ParameterSharedLocalBasesName, FinalSharedLocalBasisIndex)
202   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\t#endif\n"))
205   Если ((!Em && SubstrateSharedLocalBasesInfo.SharedData.TangentCodeChunk != INDEX_NONE) || (Em && SubstrateSharedLocalBasesInfo.TangentArg.IsValid()))
207     Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\tParameters.%s.Tangents[%u] = %s;\n"), *ParameterSharedLocalBasesName, FinalSharedLocalBasisIndex, Em ? *SubstrateSharedTangentParamCode : *SubstrateSharedLocalBasesInfo.TangentCode)
209   Иначе
211     Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\tParameters.%s.Tangents[%u] = Parameters.TangentToWorld[0];\n"), *ParameterSharedLocalBasesName, FinalSharedLocalBasisIndex)
213   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\t#if MATERIAL_TANGENTSPACENORMAL\n"))
214   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\tParameters.%s.Tangents[%u] *= Parameters.TwoSidedSign;\n"), *ParameterSharedLocalBasesName, FinalSharedLocalBasisIndex)
215   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\t#endif\n"))
218 Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\tParameters.%s.Count = %u;\n"), *ParameterSharedLocalBasesName, FinalUsedSharedLocalBasesCount)
220 Если (CompilationContextIndex == SCC_FullySimplified)
222   Обновляет SubstratePixelNormalInitializerValues операцией += с FString::Printf(TEXT("\t#endif // SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL\n"))
225 Если (OutSubstrateDefines)
228   Вызывает OutSubstrateDefines->Reserve(CodeChunkToSubstrateSharedLocalBasis.Num())
229   Цикл — for (TMultiMap<uint64, FSubstrateSharedLocalBasesInfo>::TConstIterator It(CodeChunkToSubstrateSharedLocalBasis); It; ++It)
232     Объявляет — uint8 LinearIndex = 0;
233     Цикл — for (uint8 i = 0; i < FinalUsedSharedLocalBasesCount; ++i)
235       Если (UsedSharedLocalBasesInfo[i].NormalCodeChunkHash == It->Value.SharedData.NormalCodeChunkHash && (UsedSharedLocalBasesInfo[i].TangentCodeChunkHash == It->Value.SharedData.TangentCodeChunkHash || It->Value.SharedData.TangentCodeChunk == INDEX_NONE))
238         Записывает в LinearIndex значение i
239         Выходит из ближайшего цикла или switch — break;
243     Вызывает OutSubstrateDefines->Emplace(*GetSubstrateSharedLocalBasisIndexMacroInner(It->Value.SharedData, CompilationContextIndex), LinearIndex)
```

<a id="sym-1338933"></a>

## Substrate::FSubstrateCompilationContext::FSubstrateCompilationContext

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 249 · function

```
Substrate::FSubstrateCompilationContext::FSubstrateCompilationContext()
```

Передаёт управление Initialise без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает Initialise()
```

<a id="sym-1338934"></a>

## Substrate::FSubstrateCompilationContext::FSubstrateCompilationContext

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 255 · function

```
Substrate::FSubstrateCompilationContext::FSubstrateCompilationContext(ESubstrateCompilationContext InCompilationContext)
```

AST · строки 255–259

```
257 Вызывает Initialise()
258 Записывает в CompilationContextIndex значение InCompilationContext
```

<a id="sym-1338935"></a>

## Substrate::FSubstrateCompilationContext::Initialise

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 261 · function

```
void Substrate::FSubstrateCompilationContext::Initialise()
```

AST · строки 261–283

```
263 Записывает в CompilationContextIndex значение ESubstrateCompilationContext::SCC_MAX
265 Записывает в NextFreeSubstrateShaderNormalIndex значение 0
266 Записывает в FinalUsedSharedLocalBasesCount значение 0
267 Записывает в SubstrateMaterialRootOperator значение nullptr
268 Вызывает SubstrateMaterialExpressionRegisteredOperators.Reserve(SUBSTRATE_MAX_COMPILER_REGISTERED_OPERATOR_COUNT)
269 Вызывает SubstrateMaterialExpressionToOperatorIndex.Reserve(SUBSTRATE_MAX_COMPILER_REGISTERED_OPERATOR_COUNT)
270 Записывает в SubstrateMaterialEffectiveClosureCount значение 0
271 Записывает в SubstrateMaterialRequestedSizeByte значение 0
272 Вызывает SubstrateMaterialComplexity.Reset()
273 Записывает в bSubstrateMaterialIsUnlitNode значение false
274 Записывает в bSubstrateWritesEmissive значение false
275 Записывает в bSubstrateWritesAmbientOcclusion значение false
276 Записывает в bSubstrateTreeOutOfStackDepthOccurred значение false
279 Вызывает SubstrateNodeIdentifierStack.Push(FGuid(0x7AEE, 0xBAD, 0xDEAD, 0xBEEF))
281 Вызывает SubstrateThicknessIndexToExpressionInput.SetNum(0)
282 Вызывает SubstrateThicknessStack.SetNum(0)
```

<a id="sym-1338936"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 286 · function

```
bool Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData(FSubstrateTranslatorData & SubstrateTranslatorData)
```

AST · строки 286–1436

```
288 Если (SubstrateMaterialExpressionRegisteredOperators.IsEmpty())
290   Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Could not find any Substrate operators or BSDFs in Material %s (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath()))
291   Возвращает false
298 Объявляет — int32 RootIndex = INDEX_NONE;
299 Перебор — for (auto& It : SubstrateMaterialExpressionRegisteredOperators)
301   Если (It.ParentIndex == INDEX_NONE)
303     Вызывает check(RootIndex == INDEX_NONE)
304     Записывает в RootIndex значение It.Index
307   Если (It.OperatorType == SUBSTRATE_OPERATOR_BSDF)
310     Обновляет bSubstrateWritesEmissive операцией |= с It.bBSDFWritesEmissive > 0
311     Обновляет bSubstrateWritesAmbientOcclusion операцией |= с It.bBSDFWritesAmbientOcclusion > 0
314   Если (It.IsDiscarded())
316     Переходит к следующей итерации — continue;
319   Объявляет — bool bMustHaveLeftChild = false;
320   Объявляет — bool bMustHaveRightChild = false;
321   Выбор ветви — switch (It.OperatorType)
324     Ветка SUBSTRATE_OPERATOR_BSDF
327       Выходит из ближайшего цикла или switch — break;
330     Ветка SUBSTRATE_OPERATOR_HORIZONTAL
331     Ветка SUBSTRATE_OPERATOR_VERTICAL
332     Ветка SUBSTRATE_OPERATOR_ADD
333     Ветка SUBSTRATE_OPERATOR_SELECT
335       Записывает в bMustHaveLeftChild значение true
336       Записывает в bMustHaveRightChild значение true
338       Выходит из ближайшего цикла или switch — break;
341     Ветка SUBSTRATE_OPERATOR_WEIGHT
343       Записывает в bMustHaveLeftChild значение true
345       Выходит из ближайшего цикла или switch — break;
348   Если (bMustHaveLeftChild && It.LeftIndex == INDEX_NONE)
350     Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("A Substrate Operator %s node is missing its first input from material %s (asset: %s).\r\n"), GetSubstrateOperatorStr(It.OperatorType), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath()))
351     Возвращает false
353   Если (bMustHaveRightChild && It.RightIndex == INDEX_NONE)
355     Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("A Substrate Operator %s node is missing its second input from material %s (asset: %s).\r\n"), GetSubstrateOperatorStr(It.OperatorType), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath()))
356     Возвращает false
359 Если (RootIndex != INDEX_NONE)
361   Записывает в SubstrateMaterialRootOperator значение &SubstrateMaterialExpressionRegisteredOperators[RootIndex]
363 Если (!SubstrateMaterialRootOperator)
365   Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Cannot find the root of the Substrate Tree for Material %s (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath()))
366   Возвращает false
373 Операция — enum EMaterialTypeValidation : uint32 { MTV_BSDF_None = 0x000, MTV_BSDF_Unlit = 0x001, MTV_BSDF_Slab = 0x002, MTV_BSDF_Hair = 0x004, MTV_BSDF_Eye = 0x008, MTV_BSDF_SLW = 0x010, MTV_BSDF_Toon = 0x020, MTV_BSDF_VFogCloud = 0x040, MTV_UI = 0x080, MTV_Decal = 0x100, MTV_PostProcess = 0x200, MTV_LightFunction = 0x400, MTV_SelectOp_ValidMultipleBSDFs = (MTV_BSDF_Slab | MTV_BSDF_Hair | MTV_BSDF_Eye | MTV_BSDF_Toon), // Unlit cannot be in there yet due to the specific define for it (SUBSTRATE_OPTIMIZED_UNLIT). MTV_WeightOp_AllowedList = (MTV_BSDF_Unlit | MTV_BSDF_Slab | MTV_BSDF_Toon), MTV_SelectOp_AllowedList = (MTV_SelectOp_ValidMultipleBSDFs), // This only works because parameter blending is enforced so there will always be a single BSDF of a single type only. And hair or toon BSDFs will never pass through other operator allowed list. MTV_HorizoOp_AllowedList = MTV_BSDF_Slab, MTV_VerticOp_AllowedList = MTV_BSDF_Slab, MTV_DecalOp_AllowedList = MTV_BSDF_Slab, MTV_AddOp_AllowedList = MTV_BSDF_Slab }
396 Операция — struct FSubstrateTreeValidation { uint32 MaterialType = MTV_BSDF_None; bool bValid = true; }
401 Объявляет — FSubstrateTreeValidation SubstrateTreeValidation;
404 Объявляет — auto MergeSubstrateTreeValidationParameterBlended = [](const FSubstrateTreeValidation& A, const FSubstrateTreeValidation& B) { FSubstrateTreeValidation Result; Result.MaterialType = A.MaterialType | B.MaterialType; Result.bValid = A.bValid && B.bValid; return Result; };
411 Объявляет — auto MergeSubstrateTreeValidation = [](const FSubstrateTreeValidation& A, const FSubstrateTreeValidation& B) { FSubstrateTreeValidation Result; Result.MaterialType = A.MaterialType | B.MaterialType; Result.bValid = A.bValid && B.bValid; return Result; };
419 Объявляет — auto ValidateAllowedList = [&](FSubstrateOperator& CurrentOperator, FSubstrateTreeValidation SubstrateTreeValidation) { if (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_BSDF) { return true; } FString OperatorName; uint32 AllowedListMask = 0; if (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_WEIGHT && CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_DECAL) { OperatorName = TEXT("ConvertToDecal"); AllowedListMask = MTV_DecalOp_AllowedList; } else if (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_WEIGHT) { OperatorName = TEXT("Weight"); AllowedListMask = MTV_WeightOp_AllowedList; } else if (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_HORIZONTAL) { OperatorName = TEXT("Horizontal"); AllowedListMask = MTV_HorizoOp_AllowedList; } else if (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_VERTICAL) { OperatorName = TEXT("Vertical"); AllowedListMask = MTV_VerticOp_AllowedList; } else if (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_ADD) { OperatorName = TEXT("Add"); AllowedListMask = MTV_AddOp_AllowedList; } else if (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_SELECT) { OperatorName = TEXT("Select"); AllowedListMask = MTV_SelectOp_AllowedList; } else { SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: unhandled operator type from ValidateAllowedList. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName())); return false; } uint32 FoundNotAllowedTypeMask = SubstrateTreeValidation.MaterialType & (~AllowedListMask); if (FoundNotAllowedTypeMask != 0) { FString NotAllowedTypeNames; NotAllowedTypeNames += "{"; if (!!(FoundNotAllowedTypeMask & MTV_BSDF_Unlit)) { NotAllowedTypeNames += TEXT("Unlit "); } if (!!(FoundNotAllowedTypeMask & MTV_BSDF_Slab)) { NotAllowedTypeNames += TEXT("Slab "); } if (!!(FoundNotAllowedTypeMask & MTV_BSDF_Hair)) { NotAllowedTypeNames += TEXT("Hair "); } if (!!(FoundNotAllowedTypeMask & MTV_BSDF_Eye)) { NotAllowedTypeNames += TEXT("Eye "); } if (!!(FoundNotAllowedTypeMask & MTV_BSDF_SLW)) { NotAllowedTypeNames += TEXT("SLW "); } if (!!(FoundNotAllowedTypeMask & MTV_BSDF_Toon)) { NotAllowedTypeNames += TEXT("Toon "); } if (!!(FoundNotAllowedTypeMask & MTV_BSDF_VFogCloud)) { NotAllowedTypeNames += TEXT("VFogCloud "); } if (!!(FoundNotAllowedTypeMask & MTV_UI)) { NotAllowedTypeNames += TEXT("UI "); } if (!!(FoundNotAllowedTypeMask & MTV_Decal)) { NotAllowedTypeNames += TEXT("Decal "); } if (!!(FoundNotAllowedTypeMask & MTV_PostProcess)) { NotAllowedTypeNames += TEXT("PostProcess "); } if (!!(FoundNotAllowedTypeMask & MTV_LightFunction)) { NotAllowedTypeNames += TEXT("LightFunction "); } NotAllowedTypeNames += "}"; SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: Operator %s cannot be used with the following data flowing through %s. (asset: %s).\r\n"), *OperatorName, *NotAllowedTypeNames, *SubstrateTranslatorData.GetAssetName())); return false; } return true; };
522 Объявляет — std::function<FSubstrateTreeValidation(FSubstrateOperator&)> WalkOperators = [&](FSubstrateOperator& CurrentOperator) -> FSubstrateTreeValidation { FSubstrateTreeValidation Out; switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_VERTICAL: case SUBSTRATE_OPERATOR_HORIZONTAL: case SUBSTRATE_OPERATOR_ADD: { FSubstrateTreeValidation A = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); FSubstrateTreeValidation B = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex]); Out = MergeSubstrateTreeValidation(A, B); break; } case SUBSTRATE_OPERATOR_SELECT: { if (CurrentOperator.bNodeRequestParameterBlending) { FSubstrateTreeValidation A = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); FSubstrateTreeValidation B = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex]); Out = MergeSubstrateTreeValidation(A, B); } else { SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: Select node can only be parameter blended as of today. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName())); } break; } case SUBSTRATE_OPERATOR_WEIGHT: { Out = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); break; } case SUBSTRATE_OPERATOR_BSDF: { if (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_UNLIT) { if (CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_NONE) { Out.MaterialType = MTV_BSDF_Unlit; } else if (CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_UI) { Out.MaterialType = MTV_UI; } else if (CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_LIGHTFUNCTION) { Out.MaterialType = MTV_LightFunction; } else if (CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_POSTPROCESS) { Out.MaterialType = MTV_PostProcess; } else { SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: unhandled Unlit BSDF sub type from WalkParameterBlendedSubTree. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName())); } } else if (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SLAB) { Out.MaterialType = MTV_BSDF_Slab; } else if (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_VOLUMETRICFOGCLOUD) { Out.MaterialType = MTV_BSDF_VFogCloud; } else if (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_HAIR) { Out.MaterialType = MTV_BSDF_Hair; } else if (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER) { Out.MaterialType = MTV_BSDF_SLW; } else if (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_TOON) { Out.MaterialType = MTV_BSDF_Toon; } else if (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_EYE) { Out.MaterialType = MTV_BSDF_Eye; } else { SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: unhandled BSDF type from WalkParameterBlendedSubTree. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName())); } break; } } Out.bValid = ValidateAllowedList(CurrentOperator, Out); return Out; };
615 Записывает в SubstrateTreeValidation значение WalkOperators(*SubstrateMaterialRootOperator)
616 Если (!SubstrateTreeValidation.bValid)
618   Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: invalid Substrate node graph. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName()))
619   Возвращает false
624 Записывает в SubstrateSimplificationStatus.bRunFullSimplification значение SubstrateTranslatorData.SubstrateCompilationConfig.bFullSimplify || CompilationContextIndex == ESubstrateCompilationContext::SCC_FullySimplified
625 Если (!SubstrateSimplificationStatus.bRunFullSimplification)
630   Объявляет — int VOpTopBranchCountTaken = 0;
631   Объявляет — int VOpBottomBranchCountTaken = 0;
632   Объявляет — std::function<void(FSubstrateOperator&)> WalkOperatorsForSimplification = [&](FSubstrateOperator& CurrentOperator) -> void { CurrentOperator.LayerDepth = VOpBottomBranchCountTaken; switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_VERTICAL: { VOpTopBranchCountTaken++; WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); VOpTopBranchCountTaken--; VOpBottomBranchCountTaken++; WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex]); VOpBottomBranchCountTaken--; break; } case SUBSTRATE_OPERATOR_HORIZONTAL: case SUBSTRATE_OPERATOR_ADD: case SUBSTRATE_OPERATOR_SELECT: { WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex]); break; } case SUBSTRATE_OPERATOR_WEIGHT: { WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); break; } case SUBSTRATE_OPERATOR_BSDF: { break; } } // Add operators to simplify with a priority. switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_VERTICAL: case SUBSTRATE_OPERATOR_HORIZONTAL: case SUBSTRATE_OPERATOR_ADD: { FSubstrateSimplificationStatus::FOperatorToSimplify OperatorToSimplify; OperatorToSimplify.Data.Index = CurrentOperator.Index; OperatorToSimplify.Data.Depth = CurrentOperator.LayerDepth; SubstrateSimplificationStatus.OperatorSimplificationOrder.Push(OperatorToSimplify); break; } } };
681   Вызывает WalkOperatorsForSimplification(*SubstrateMaterialRootOperator)
683   Вызывает SubstrateSimplificationStatus.OperatorSimplificationOrder.Sort()
686 Объявляет — EShaderPlatform ShaderPlatform = SubstrateTranslatorData.GetShaderPlatform();
687 Объявляет — const uint32 SubstrateBytePerPixel = SubstrateTranslatorData.SubstrateCompilationConfig.BytesPerPixelOverride > 0 ? SubstrateTranslatorData.SubstrateCompilationConfig.BytesPerPixelOverride : Substrate::GetBytePerPixel(ShaderPlatform);
689 Объявляет — const uint32 SubstrateClosurePerPixel = SubstrateTranslatorData.SubstrateCompilationConfig.ClosuresPerPixelOverride > 0 ? SubstrateTranslatorData.SubstrateCompilationConfig.ClosuresPerPixelOverride : Substrate::GetClosurePerPixel(ShaderPlatform, SubstrateTranslatorData.GetCookTargetedMaterialQualityLevel());
691 Объявляет — bool bFirstLoop = true;
692 Объявляет — bool bRequestMaterialDetailsSet = false;
693 Тело цикла — do
695   Если (!bFirstLoop && !SubstrateSimplificationStatus.bFullSimplificationStepHasBeenRun && !SubstrateSimplificationStatus.bMaterialFitsInMemoryBudget && SubstrateSimplificationStatus.OperatorSimplificationOrder.Num() > 0)
698     Объявляет — FSubstrateSimplificationStatus::FOperatorToSimplify& OperatorToSimplify = SubstrateSimplificationStatus.OperatorSimplificationOrder.Top();
699     Записывает в SubstrateMaterialExpressionRegisteredOperators[OperatorToSimplify.Data.Index].bNodeRequestParameterBlending значение true
700     Вызывает SubstrateSimplificationStatus.OperatorSimplificationOrder.Pop(EAllowShrinking::No)
703     Обновляет SubstrateSimplificationStatus.bFullSimplificationStepHasBeenRun операцией |= с SubstrateSimplificationStatus.OperatorSimplificationOrder.Num() == 0
705   Иначе
705     Если (!bFirstLoop && SubstrateSimplificationStatus.bFullSimplificationStepHasBeenRun && !SubstrateSimplificationStatus.bMaterialFitsInMemoryBudget && SubstrateSimplificationStatus.OperatorSimplificationOrder.Num() == 0 && !SubstrateSimplificationStatus.bSlabSimplificationStepHasBeenRun)
707       Перебор — for (auto& It : SubstrateMaterialExpressionRegisteredOperators)
711         Записывает в It.BSDFFeatures значение ESubstrateBsdfFeature::None
713       Записывает в SubstrateSimplificationStatus.bSlabSimplificationStepHasBeenRun значение true
715     Иначе
715       Если (bFirstLoop)
718         Записывает в bFirstLoop значение false
720       Иначе
722         Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Unkown Substrate material simplification status error for %s (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath()))
723         Возвращает false
727   Записывает в SubstrateMaterialEffectiveClosureCount значение 0
734   Объявляет — bool bHasUnlit = !!(SubstrateTreeValidation.MaterialType & MTV_BSDF_Unlit);
735   Объявляет — bool bHasVFogCloud = !!(SubstrateTreeValidation.MaterialType & MTV_BSDF_VFogCloud);
736   Объявляет — bool bHasHair = !!(SubstrateTreeValidation.MaterialType & MTV_BSDF_Hair);
737   Объявляет — bool bHasEye = !!(SubstrateTreeValidation.MaterialType & MTV_BSDF_Eye);
738   Объявляет — bool bHasSLW = !!(SubstrateTreeValidation.MaterialType & MTV_BSDF_SLW);
739   Объявляет — bool bHasToon = !!(SubstrateTreeValidation.MaterialType & MTV_BSDF_Toon);
740   Объявляет — bool bHasSlab = !!(SubstrateTreeValidation.MaterialType & MTV_BSDF_Slab);
741   Объявляет — bool bHasUI = !!(SubstrateTreeValidation.MaterialType & MTV_UI);
742   Объявляет — bool bHasDecal = !!(SubstrateTreeValidation.MaterialType & MTV_Decal);
743   Объявляет — bool bHasPostProcess = !!(SubstrateTreeValidation.MaterialType & MTV_PostProcess);
744   Объявляет — bool bHasLightFunction = !!(SubstrateTreeValidation.MaterialType & MTV_LightFunction);
746   Объявляет — int VOpTopBranchCountTaken = 0;
747   Объявляет — int VOpBottomBranchCountTaken = 0;
748   Объявляет — bool bSubstrateUsesVerticalLayering = false;
750   Объявляет — std::function<void(FSubstrateOperator&, bool)> WalkOperators = [&](FSubstrateOperator& CurrentOperator, bool bInsideParameterBlendingSubTree) -> void { const bool bCurrentOpRequestParameterBlending = CurrentOperator.bNodeRequestParameterBlending || SubstrateSimplificationStatus.bRunFullSimplification; const bool bRootOfParameterBlendingSubTree = bCurrentOpRequestParameterBlending && !bInsideParameterBlendingSubTree; const bool bUseParameterBlending = bCurrentOpRequestParameterBlending || bInsideParameterBlendingSubTree; if (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SLAB // Any operators || CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_UNLIT // Weight operator || CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_HAIR || CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_EYE || CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_TOON) // Select operator { // Update the parameter blending data for BSDFs supporting operators. // We also need to do this for UNLIT since it supports Coverage operator. CurrentOperator.bUseParameterBlending = bUseParameterBlending; CurrentOperator.bRootOfParameterBlendingSubTree = bRootOfParameterBlendingSubTree; } switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_VERTICAL: { WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], bUseParameterBlending); WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex], bUseParameterBlending); break; } case SUBSTRATE_OPERATOR_HORIZONTAL: case SUBSTRATE_OPERATOR_ADD: case SUBSTRATE_OPERATOR_SELECT: { WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], bUseParameterBlending); WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex], bUseParameterBlending); break; } case SUBSTRATE_OPERATOR_WEIGHT: { WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], bUseParameterBlending); break; } case SUBSTRATE_OPERATOR_BSDF: { if (!bInsideParameterBlendingSubTree) { CurrentOperator.BSDFIndex = SubstrateMaterialEffectiveClosureCount++; } bHasUnlit |= CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_UNLIT; bHasVFogCloud |= CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_VOLUMETRICFOGCLOUD; bHasHair |= CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_HAIR; bHasEye |= CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_EYE; bHasSLW |= CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER; bHasToon |= CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_TOON; bHasSlab |= CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SLAB; break; } } // We mark the top of a parameter blending tree as a BSDF now to allocate a slot for it that can then be used next for non-parameter blending operations. // Intermediate parameter blending BSDF and operation will be done inline and stored in FSubstrateData. if (CurrentOperator.OperatorType != SUBSTRATE_OPERATOR_BSDF && bRootOfParameterBlendingSubTree) { CurrentOperator.OperatorType = SUBSTRATE_OPERATOR_BSDF; CurrentOperator.BSDFIndex = SubstrateMaterialEffectiveClosureCount++; // We do not reset LeftIndex and RightIndex because those are needed to recover local tangent basis information needed with parameter blending. } // When at least one vertical operator exists that is not parameter blending, we can enabled writing to opaque rough refraction buffer. bSubstrateUsesVerticalLayering = bSubstrateUsesVerticalLayering || (!CurrentOperator.bUseParameterBlending && CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_VERTICAL); };
818   Вызывает WalkOperators(*SubstrateMaterialRootOperator, false)
820   Если (CompilationContextIndex == ESubstrateCompilationContext::SCC_Default)
823     Объявляет — const bool bIsOpaqueOrMasked = IsOpaqueOrMaskedBlendMode(*SubstrateTranslatorData.GetMaterialInterface());
824     Записывает в SubstrateTranslatorData.bSubstrateMaterialOutputOpaqueRoughRefractions значение bSubstrateUsesVerticalLayering && bIsOpaqueOrMasked
826   Записывает в bSubstrateMaterialIsUnlitNode значение bHasUnlit
832   Перебор — for (const auto& It : SubstrateMaterialExpressionRegisteredOperators)
834     Если (It.IsDiscarded())
836       Переходит к следующей итерации — continue;
839     Вызывает check(It.Index != INDEX_NONE)
841     Выбор ветви — switch (It.OperatorType)
844       Ветка SUBSTRATE_OPERATOR_BSDF
846         Если (!It.bUseParameterBlending)
849           Вызывает check(It.LeftIndex == INDEX_NONE && It.RightIndex == INDEX_NONE && It.BSDFIndex != INDEX_NONE)
851         Выходит из ближайшего цикла или switch — break;
855       Ветка SUBSTRATE_OPERATOR_HORIZONTAL
856       Ветка SUBSTRATE_OPERATOR_VERTICAL
857       Ветка SUBSTRATE_OPERATOR_ADD
858       Ветка SUBSTRATE_OPERATOR_SELECT
860         Вызывает check(It.RightIndex != INDEX_NONE)
865       Ветка SUBSTRATE_OPERATOR_WEIGHT
867         Вызывает check(It.LeftIndex != INDEX_NONE)
877   Объявляет — std::function<void(FSubstrateOperator&)> WalkOperatorsToRoot = [&](FSubstrateOperator& CurrentOperator) -> void { switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_WEIGHT: { CurrentOperator.MaxDistanceFromLeaves = SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex].MaxDistanceFromLeaves + 1; break; } case SUBSTRATE_OPERATOR_VERTICAL: case SUBSTRATE_OPERATOR_HORIZONTAL: case SUBSTRATE_OPERATOR_ADD: case SUBSTRATE_OPERATOR_SELECT: { CurrentOperator.MaxDistanceFromLeaves = FMath::Max( SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex].MaxDistanceFromLeaves, SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex].MaxDistanceFromLeaves) + 1; break; } case SUBSTRATE_OPERATOR_BSDF: { CurrentOperator.MaxDistanceFromLeaves = 0; break; } } if (CurrentOperator.ParentIndex != INDEX_NONE) { WalkOperatorsToRoot(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.ParentIndex]); } };
909   Перебор — for (auto& It : SubstrateMaterialExpressionRegisteredOperators)
911     Если (It.IsDiscarded())
913       Переходит к следующей итерации — continue;
916     Если (It.OperatorType == SUBSTRATE_OPERATOR_BSDF)
919       Вызывает WalkOperatorsToRoot(It)
929   Объявляет — int VOpTopBranchCountTaken = 0;
930   Объявляет — int VOpBottomBranchCountTaken = 0;
932   Объявляет — std::function<void(FSubstrateOperator&, const FSubstrateOperator&)> PopulateParameterBlendedSubtree = [&](FSubstrateOperator& CurrentOperator, const FSubstrateOperator& RootOperator) -> void { switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_VERTICAL: case SUBSTRATE_OPERATOR_HORIZONTAL: case SUBSTRATE_OPERATOR_ADD: case SUBSTRATE_OPERATOR_SELECT: { PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], RootOperator); PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex], RootOperator); break; } case SUBSTRATE_OPERATOR_WEIGHT: { PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], RootOperator); break; } case SUBSTRATE_OPERATOR_BSDF: { CurrentOperator.LayerDepth = RootOperator.LayerDepth; CurrentOperator.bIsTop = RootOperator.bIsTop; CurrentOperator.bIsBottom = RootOperator.bIsBottom; break; } } };
960   Объявляет — std::function<void(FSubstrateOperator&)> WalkOperators = [&](FSubstrateOperator& CurrentOperator) -> void { switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_VERTICAL: { VOpTopBranchCountTaken++; WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); VOpTopBranchCountTaken--; VOpBottomBranchCountTaken++; WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex]); VOpBottomBranchCountTaken--; break; } case SUBSTRATE_OPERATOR_HORIZONTAL: case SUBSTRATE_OPERATOR_ADD: case SUBSTRATE_OPERATOR_SELECT: { WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex]); break; } case SUBSTRATE_OPERATOR_WEIGHT: { WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]); break; } case SUBSTRATE_OPERATOR_BSDF: { const int32 VopCount = VOpTopBranchCountTaken + VOpBottomBranchCountTaken; CurrentOperator.LayerDepth = VOpBottomBranchCountTaken; CurrentOperator.bIsTop = VopCount == 0 || VOpTopBranchCountTaken == VopCount; CurrentOperator.bIsBottom = VopCount == 0 || VOpBottomBranchCountTaken == VopCount; if (CurrentOperator.bRootOfParameterBlendingSubTree) { // Make sure to also set up those values onto the BSDF within parameter blend sub trees. if (CurrentOperator.LeftIndex != INDEX_NONE) { PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], CurrentOperator); } if (CurrentOperator.RightIndex != INDEX_NONE) { PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex], CurrentOperator); } } break; } } };
1010   Вызывает WalkOperators(*SubstrateMaterialRootOperator)
1023   Объявляет — uint8 UsedSharedLocalBasesCount = SubstrateMaterialEffectiveClosureCount;
1025   Объявляет — const uint32 UintByteSize = sizeof(uint32);
1026   Записывает в SubstrateMaterialRequestedSizeByte значение 0
1029   Записывает в SubstrateMaterialComplexity.bIsSimple значение SubstrateMaterialEffectiveClosureCount == 1
1030   Записывает в SubstrateMaterialComplexity.bIsSingle значение SubstrateMaterialEffectiveClosureCount == 1
1031   Записывает в SubstrateMaterialComplexity.bIsComplexSpecial значение false
1032   Объявляет — ESubstrateBsdfFeature SubstrateMaterialBsdfFeatures = ESubstrateBsdfFeature::None;
1033   Объявляет — bool bIsFastWaterPath = false;
1034   Объявляет — bool bCustomEncoding = false;
1035   Объявляет — bool bMayHaveCoverageLessThan1 = false;
1036   Перебор — for (const auto& It : SubstrateMaterialExpressionRegisteredOperators)
1038     Если (It.IsDiscarded() && It.OperatorType == SUBSTRATE_OPERATOR_WEIGHT)
1043       Обновляет bMayHaveCoverageLessThan1 операцией |= с true
1046     Если (It.IsDiscarded())
1048       Переходит к следующей итерации — continue;
1051     Выбор ветви — switch (It.OperatorType)
1053       Ветка SUBSTRATE_OPERATOR_BSDF
1056         Объявляет — const bool bMayHaveColoredWeight = !It.bIsTop;
1059         Обновляет SubstrateMaterialBsdfFeatures операцией |= с ESubstrateBsdfFeature(It.BSDFFeatures)
1061         Выбор ветви — switch (It.BSDFType)
1063           Ветка SUBSTRATE_BSDF_TYPE_SLAB
1065             Объявляет — bool bIsComplexSpecial = false;
1066             Если (It.Has(ESubstrateBsdfFeature::ComplexSpecialMask))
1069               Записывает в bIsComplexSpecial значение It.Has(ESubstrateBsdfFeature::Glint) && Substrate::IsGlintEnabled(ShaderPlatform)
1072             Записывает в SubstrateMaterialComplexity.bIsSimple значение SubstrateMaterialComplexity.bIsSimple && !bMayHaveColoredWeight && !It.Has(ESubstrateBsdfFeature::ComplexMask) && !bIsComplexSpecial && !It.Has(ESubstrateBsdfFeature::SingleMask)
1073             Записывает в SubstrateMaterialComplexity.bIsSingle значение SubstrateMaterialComplexity.bIsSingle && !bMayHaveColoredWeight && !It.Has(ESubstrateBsdfFeature::ComplexMask) && !bIsComplexSpecial
1074             Обновляет SubstrateMaterialComplexity.bIsComplexSpecial операцией |= с bIsComplexSpecial
1075             Выходит из ближайшего цикла или switch — break;
1077           Ветка SUBSTRATE_BSDF_TYPE_HAIR
1079             Записывает в SubstrateMaterialComplexity.bIsSimple значение false
1080             Записывает в SubstrateMaterialComplexity.bIsSingle значение false
1081             Записывает в bCustomEncoding значение true
1082             Выходит из ближайшего цикла или switch — break;
1084           Ветка SUBSTRATE_BSDF_TYPE_EYE
1086             Записывает в SubstrateMaterialComplexity.bIsSimple значение false
1087             Записывает в SubstrateMaterialComplexity.bIsSingle значение false
1088             Записывает в bCustomEncoding значение true
1089             Выходит из ближайшего цикла или switch — break;
1091           Ветка SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
1093             Записывает в SubstrateMaterialComplexity.bIsSimple значение false
1094             Записывает в SubstrateMaterialComplexity.bIsSingle значение false
1095             Записывает в bIsFastWaterPath значение true
1096             Выходит из ближайшего цикла или switch — break;
1098           Ветка SUBSTRATE_BSDF_TYPE_TOON
1101             Записывает в SubstrateMaterialComplexity.bIsSimple значение false
1102             Записывает в SubstrateMaterialComplexity.bIsSingle значение false
1103             Выходит из ближайшего цикла или switch — break;
1106         Выходит из ближайшего цикла или switch — break;
1108       Ветка SUBSTRATE_OPERATOR_WEIGHT
1111         Записывает в SubstrateMaterialComplexity.bIsSimple значение false
1112         Записывает в SubstrateMaterialComplexity.bIsSingle значение false
1113         Выходит из ближайшего цикла или switch — break;
1117   Записывает в SubstrateMaterialComplexity.bIsSingle значение SubstrateMaterialComplexity.bIsSingle && !SubstrateMaterialComplexity.bIsSimple
1119   Если (bMayHaveCoverageLessThan1)
1122     Записывает в SubstrateMaterialComplexity.bIsSimple значение false
1123     Записывает в SubstrateMaterialComplexity.bIsSingle значение false
1128   Если (!SubstrateMaterialComplexity.bIsSimple && !SubstrateMaterialComplexity.bIsSingle && !bCustomEncoding && !bIsFastWaterPath)
1131     Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1134     Обновляет SubstrateMaterialRequestedSizeByte операцией += с UsedSharedLocalBasesCount * SUBSTRATE_PACKED_SHAREDLOCALBASIS_STRIDE_BYTES
1141   Операция — static_assert(SUBSTRATE_MAX_CLOSURE_COUNT_FOR_CLOSUREOFFSET == (32u / SUBSTRATE_CLOSURE_OFFSET_BIT_COUNT));
1142   Операция — static_assert(SUBSTRATE_MAX_CLOSURE_COUNT <= (1u << SUBSTRATE_CLOSURE_OFFSET_BIT_COUNT));
1143   Объявляет — const uint32 ClosureMaxByteCountForOffset = uint32(1u << SUBSTRATE_CLOSURE_OFFSET_BIT_COUNT) * sizeof(uint32);
1144   Объявляет — uint32 OperatorCount = 0;
1145   Записывает в SubstrateMaterialClosureCount значение 0
1146   Перебор — for (auto& It : SubstrateMaterialExpressionRegisteredOperators)
1148     Если (It.IsDiscarded())
1150       Переходит к следующей итерации — continue;
1155     Операция — OperatorCount++
1157     Объявляет — const uint32 PreSubstrateMaterialRequestedSizeByte = SubstrateMaterialRequestedSizeByte;
1158     Выбор ветви — switch (It.OperatorType)
1160       Ветка SUBSTRATE_OPERATOR_BSDF
1163         Операция — SubstrateMaterialClosureCount++
1166         Объявляет — const bool bMayHaveColoredWeight = !It.bIsTop;
1168         Если (SubstrateMaterialComplexity.bIsSimple)
1171           Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1173           Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1174           Выходит из ближайшего цикла или switch — break;
1176         Иначе
1176           Если (SubstrateMaterialComplexity.bIsSingle)
1179             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1181           Иначе
1181             Если (bCustomEncoding)
1184               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1186             Иначе
1186               Если (bIsFastWaterPath)
1189                 Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1191                 Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1192                 Выходит из ближайшего цикла или switch — break;
1194               Иначе
1194                 Если (bMayHaveColoredWeight)
1197                   Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1199                   Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1201                   Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1203                 Иначе
1206                   Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1209         Выбор ветви — switch (It.BSDFType)
1211           Ветка SUBSTRATE_BSDF_TYPE_SLAB
1214             Объявляет — const bool bIsSimpleVolume = !It.bIsBottom && It.Has(ESubstrateBsdfFeature::MFPPluggedIn);
1215             Объявляет — const bool bHasSSS = It.bIsBottom && It.Has(ESubstrateBsdfFeature::SSS);
1217             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1218             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1222             Если (Substrate::IsSubstrateBlendableGBufferEnabled(ShaderPlatform))
1224               Выходит из ближайшего цикла или switch — break;
1227             Если (It.Has(ESubstrateBsdfFeature::EdgeColor | ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat))
1229               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1231             Если (bHasSSS || bIsSimpleVolume)
1233               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1235             Если (It.Has(ESubstrateBsdfFeature::Fuzz))
1237               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1239             Если (It.Has(ESubstrateBsdfFeature::Glint) && Substrate::IsGlintEnabled(ShaderPlatform))
1241               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1242               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1243               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1244               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1246             Если (It.Has(ESubstrateBsdfFeature::SpecularProfile))
1248               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1250             Если (It.Has(ESubstrateBsdfFeature::Eye))
1252               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1253               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1255             Если (It.Has(ESubstrateBsdfFeature::Hair))
1257               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1258               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1260             Выходит из ближайшего цикла или switch — break;
1262           Ветка SUBSTRATE_BSDF_TYPE_HAIR
1265             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1266             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1267             Выходит из ближайшего цикла или switch — break;
1269           Ветка SUBSTRATE_BSDF_TYPE_EYE
1272             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1273             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1274             Выходит из ближайшего цикла или switch — break;
1276           Ветка SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
1278             Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: single layer water should go through through a dedicated fast path in %s (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath()))
1279             Возвращает false
1281           Ветка SUBSTRATE_BSDF_TYPE_TOON
1283             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1284             Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1288             Если (!Substrate::IsSubstrateBlendableGBufferEnabled(ShaderPlatform) && It.Has(ESubstrateBsdfFeature::Anisotropy))
1291               Обновляет SubstrateMaterialRequestedSizeByte операцией += с UintByteSize
1294             Выходит из ближайшего цикла или switch — break;
1296           Ветка SUBSTRATE_BSDF_TYPE_UNLIT
1299             Выходит из ближайшего цикла или switch — break;
1301           Ветка default
1303             Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Unkownd BSDF type encountered in %s (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath()))
1304             Возвращает false
1307         Выходит из ближайшего цикла или switch — break;
1312   Если (OperatorCount > SUBSTRATE_MAX_OPERATOR_COUNT)
1315     Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Material %s have too many Substrate Operators (asset: %s): %d / %d. Please note that BSDFs also count as an operator. Use parameter blending to workaround that limitation.\r\n"), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath(), OperatorCount, SUBSTRATE_MAX_OPERATOR_COUNT))
1316     Возвращает false
1319   Записывает в SubstrateSimplificationStatus.bMaterialFitsInMemoryBudget значение (SubstrateMaterialRequestedSizeByte <= SubstrateBytePerPixel) && (SubstrateMaterialClosureCount <= SubstrateClosurePerPixel)
1320   Если (!SubstrateSimplificationStatus.bMaterialFitsInMemoryBudget && SubstrateSimplificationStatus.bFullSimplificationStepHasBeenRun && SubstrateSimplificationStatus.bSlabSimplificationStepHasBeenRun)
1323     Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Material %s could not be simplified to fit in Substrate per pixel (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName(), *SubstrateTranslatorData.GetAssetPath()))
1324     Возвращает false
1326   Если (!bRequestMaterialDetailsSet)
1329     Записывает в SubstrateSimplificationStatus.OriginalRequestedByteSize значение SubstrateMaterialRequestedSizeByte
1330     Записывает в SubstrateSimplificationStatus.OriginalRequestedClosureCount значение SubstrateMaterialClosureCount
1331     Записывает в bRequestMaterialDetailsSet значение true
1333   Обновляет SubstrateSimplificationStatus.bFullSimplificationStepHasBeenRun операцией |= с SubstrateSimplificationStatus.bRunFullSimplification
1335   Объявляет — const uint32 RequestedSizeInUint = FMath::DivideAndRoundUp(SubstrateMaterialRequestedSizeByte, 4u);
1336   Вызывает check(RequestedSizeInUint < 256u)
1338   Если (CompilationContextIndex == ESubstrateCompilationContext::SCC_Default)
1341     Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.SubstrateMaterialType значение SubstrateMaterialComplexity.SubstrateMaterialType()
1342     Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.SubstrateClosureCount значение SubstrateMaterialEffectiveClosureCount
1343     Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.SubstrateUintPerPixel значение uint8(FMath::Clamp(RequestedSizeInUint, 0u, 0xFF))
1344     Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures значение SubstrateMaterialBsdfFeatures
1346     Ветка препроцессора — #if WITH_EDITOR
1347       Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.SharedLocalBasesCount значение 0
1348       Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.RequestedBytePerPixel значение SubstrateSimplificationStatus.OriginalRequestedByteSize
1349       Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.PlatformBytePerPixel значение SubstrateBytePerPixel
1351       Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.RequestedClosurePerPixel значение SubstrateSimplificationStatus.OriginalRequestedClosureCount
1352       Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.PlatformClosurePixel значение SubstrateClosurePerPixel
1354       Объявляет — UMaterialInterface* MaterialInterface = SubstrateTranslatorData.GetMaterialInterface();
1355       Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.bIsThin значение MaterialInterface && MaterialInterface->IsThinSurface() ? 1 : 0
1357       Объявляет — uint32 BSDFTypeCount = FMath::CountBits(SubstrateTreeValidation.MaterialType & MTV_SelectOp_ValidMultipleBSDFs);
1360       Если (MaterialInterface && MaterialInterface->IsLightFunctionMaterial())
1362         Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_LIGHTFUNCTION
1364       Иначе
1364         Если (MaterialInterface && MaterialInterface->IsPostProcessMaterial())
1366           Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_POSTPROCESS
1368         Иначе
1368           Если (MaterialInterface && MaterialInterface->IsUIMaterial())
1370             Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_UI
1372           Иначе
1372             Если (MaterialInterface && MaterialInterface->IsDeferredDecal())
1374               Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_DECAL
1376             Иначе
1376               Если (SubstrateMaterialEffectiveClosureCount > 1 && (SubstrateTreeValidation.MaterialType == (SubstrateTreeValidation.MaterialType & MTV_BSDF_Slab)))
1379                 Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_MULTIPLESLABS
1381               Иначе
1381                 Если (SubstrateMaterialEffectiveClosureCount > 1)
1383                   Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_MULTIPLESLABS
1385                 Иначе
1385                   Если (BSDFTypeCount > 1)
1387                     Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_MULTIPLEBSDFS
1389                   Иначе
1389                     Если (bHasUnlit)
1391                       Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_UNLIT
1393                     Иначе
1393                       Если (bHasVFogCloud)
1395                         Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_VOLUMETRICFOGCLOUD
1397                       Иначе
1397                         Если (bHasHair)
1399                           Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_HAIR
1401                         Иначе
1401                           Если (bHasEye)
1403                             Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_EYE
1405                           Иначе
1405                             Если (bHasSLW)
1407                               Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_SINGLELAYERWATER
1409                             Иначе
1409                               Если (bHasToon)
1411                                 Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_TOON
1413                               Иначе
1415                                 Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.MaterialType значение SUBSTRATE_MATERIAL_TYPE_SINGLESLAB
1418       Обновляет SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.bMaterialOutOfBudgetHasBeenSimplified операцией |= с !SubstrateSimplificationStatus.bMaterialFitsInMemoryBudget
1420       Если (OperatorCount <= SUBSTRATE_COMPILATION_OUTPUT_MAX_OPERATOR)
1422         Объявляет — int32 OperatorIndex = 0;
1423         Перебор — for (auto& It : SubstrateMaterialExpressionRegisteredOperators)
1425           Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.Operators[OperatorIndex] значение SubstrateMaterialExpressionRegisteredOperators[OperatorIndex]
1426           Операция — OperatorIndex++
1429       Записывает в SubstrateTranslatorData.GetMaterialCompilationOutput().SubstrateMaterialCompilationOutput.RootOperatorIndex значение RootIndex
693 Условие продолжения — (!SubstrateSimplificationStatus.bMaterialFitsInMemoryBudget)
1435 Возвращает true
```

<a id="sym-1338937"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90102

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 405 · function

```
Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90102(const FSubstrateTreeValidation& A, const FSubstrateTreeValidation& B)
```

Лямбда AST · строки 405–410

```
404 Захват лямбды — []
406 Объявляет — FSubstrateTreeValidation Result;
407 Записывает в Result.MaterialType значение A.MaterialType | B.MaterialType
408 Записывает в Result.bValid значение A.bValid && B.bValid
409 Возвращает Result
```

<a id="sym-1338938"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90202

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 412 · function

```
Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90202(const FSubstrateTreeValidation& A, const FSubstrateTreeValidation& B)
```

Лямбда AST · строки 412–417

```
411 Захват лямбды — []
413 Объявляет — FSubstrateTreeValidation Result;
414 Записывает в Result.MaterialType значение A.MaterialType | B.MaterialType
415 Записывает в Result.bValid значение A.bValid && B.bValid
416 Возвращает Result
```

<a id="sym-1338939"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90302

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 420 · function

```
Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90302(FSubstrateOperator& CurrentOperator, FSubstrateTreeValidation SubstrateTreeValidation)
```

Лямбда AST · строки 420–520

```
419 Захват лямбды — [&]
421 Если (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_BSDF)
423   Возвращает true
426 Объявляет — FString OperatorName;
427 Объявляет — uint32 AllowedListMask = 0;
428 Если (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_WEIGHT && CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_DECAL)
430   Записывает в OperatorName значение TEXT("ConvertToDecal")
431   Записывает в AllowedListMask значение MTV_DecalOp_AllowedList
433 Иначе
433   Если (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_WEIGHT)
435     Записывает в OperatorName значение TEXT("Weight")
436     Записывает в AllowedListMask значение MTV_WeightOp_AllowedList
438   Иначе
438     Если (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_HORIZONTAL)
440       Записывает в OperatorName значение TEXT("Horizontal")
441       Записывает в AllowedListMask значение MTV_HorizoOp_AllowedList
443     Иначе
443       Если (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_VERTICAL)
445         Записывает в OperatorName значение TEXT("Vertical")
446         Записывает в AllowedListMask значение MTV_VerticOp_AllowedList
448       Иначе
448         Если (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_ADD)
450           Записывает в OperatorName значение TEXT("Add")
451           Записывает в AllowedListMask значение MTV_AddOp_AllowedList
453         Иначе
453           Если (CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_SELECT)
455             Записывает в OperatorName значение TEXT("Select")
456             Записывает в AllowedListMask значение MTV_SelectOp_AllowedList
458           Иначе
460             Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: unhandled operator type from ValidateAllowedList. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName()))
461             Возвращает false
464 Объявляет — uint32 FoundNotAllowedTypeMask = SubstrateTreeValidation.MaterialType & (~AllowedListMask);
466 Если (FoundNotAllowedTypeMask != 0)
468   Объявляет — FString NotAllowedTypeNames;
469   Обновляет NotAllowedTypeNames операцией += с "{"
470   Если (!!(FoundNotAllowedTypeMask & MTV_BSDF_Unlit))
472     Обновляет NotAllowedTypeNames операцией += с TEXT("Unlit ")
474   Если (!!(FoundNotAllowedTypeMask & MTV_BSDF_Slab))
476     Обновляет NotAllowedTypeNames операцией += с TEXT("Slab ")
478   Если (!!(FoundNotAllowedTypeMask & MTV_BSDF_Hair))
480     Обновляет NotAllowedTypeNames операцией += с TEXT("Hair ")
482   Если (!!(FoundNotAllowedTypeMask & MTV_BSDF_Eye))
484     Обновляет NotAllowedTypeNames операцией += с TEXT("Eye ")
486   Если (!!(FoundNotAllowedTypeMask & MTV_BSDF_SLW))
488     Обновляет NotAllowedTypeNames операцией += с TEXT("SLW ")
490   Если (!!(FoundNotAllowedTypeMask & MTV_BSDF_Toon))
492     Обновляет NotAllowedTypeNames операцией += с TEXT("Toon ")
494   Если (!!(FoundNotAllowedTypeMask & MTV_BSDF_VFogCloud))
496     Обновляет NotAllowedTypeNames операцией += с TEXT("VFogCloud ")
498   Если (!!(FoundNotAllowedTypeMask & MTV_UI))
500     Обновляет NotAllowedTypeNames операцией += с TEXT("UI ")
502   Если (!!(FoundNotAllowedTypeMask & MTV_Decal))
504     Обновляет NotAllowedTypeNames операцией += с TEXT("Decal ")
506   Если (!!(FoundNotAllowedTypeMask & MTV_PostProcess))
508     Обновляет NotAllowedTypeNames операцией += с TEXT("PostProcess ")
510   Если (!!(FoundNotAllowedTypeMask & MTV_LightFunction))
512     Обновляет NotAllowedTypeNames операцией += с TEXT("LightFunction ")
514   Обновляет NotAllowedTypeNames операцией += с "}"
516   Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: Operator %s cannot be used with the following data flowing through %s. (asset: %s).\r\n"), *OperatorName, *NotAllowedTypeNames, *SubstrateTranslatorData.GetAssetName()))
517   Возвращает false
519 Возвращает true
```

<a id="sym-1338940"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90402

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 523 · function

```
FSubstrateTreeValidation Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90402(FSubstrateOperator& CurrentOperator)
```

Лямбда AST · строки 523–613

```
522 Захват лямбды — [&]
524 Объявляет — FSubstrateTreeValidation Out;
525 Выбор ветви — switch (CurrentOperator.OperatorType)
527   Ветка SUBSTRATE_OPERATOR_VERTICAL
528   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
529   Ветка SUBSTRATE_OPERATOR_ADD
531     Объявляет — FSubstrateTreeValidation A = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]);
532     Объявляет — FSubstrateTreeValidation B = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex]);
533     Записывает в Out значение MergeSubstrateTreeValidation(A, B)
534     Выходит из ближайшего цикла или switch — break;
536   Ветка SUBSTRATE_OPERATOR_SELECT
538     Если (CurrentOperator.bNodeRequestParameterBlending)
540       Объявляет — FSubstrateTreeValidation A = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex]);
541       Объявляет — FSubstrateTreeValidation B = WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex]);
542       Записывает в Out значение MergeSubstrateTreeValidation(A, B)
544     Иначе
546       Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: Select node can only be parameter blended as of today. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName()))
548     Выходит из ближайшего цикла или switch — break;
550   Ветка SUBSTRATE_OPERATOR_WEIGHT
552     Записывает в Out значение WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex])
553     Выходит из ближайшего цикла или switch — break;
555   Ветка SUBSTRATE_OPERATOR_BSDF
557     Если (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_UNLIT)
559       Если (CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_NONE)
561         Записывает в Out.MaterialType значение MTV_BSDF_Unlit
563       Иначе
563         Если (CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_UI)
565           Записывает в Out.MaterialType значение MTV_UI
567         Иначе
567           Если (CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_LIGHTFUNCTION)
569             Записывает в Out.MaterialType значение MTV_LightFunction
571           Иначе
571             Если (CurrentOperator.SubUsage == SUBSTRATE_OPERATOR_SUBUSAGE_POSTPROCESS)
573               Записывает в Out.MaterialType значение MTV_PostProcess
575             Иначе
577               Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: unhandled Unlit BSDF sub type from WalkParameterBlendedSubTree. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName()))
580     Иначе
580       Если (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SLAB)
582         Записывает в Out.MaterialType значение MTV_BSDF_Slab
584       Иначе
584         Если (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_VOLUMETRICFOGCLOUD)
586           Записывает в Out.MaterialType значение MTV_BSDF_VFogCloud
588         Иначе
588           Если (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_HAIR)
590             Записывает в Out.MaterialType значение MTV_BSDF_Hair
592           Иначе
592             Если (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER)
594               Записывает в Out.MaterialType значение MTV_BSDF_SLW
596             Иначе
596               Если (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_TOON)
598                 Записывает в Out.MaterialType значение MTV_BSDF_Toon
600               Иначе
600                 Если (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_EYE)
602                   Записывает в Out.MaterialType значение MTV_BSDF_Eye
604                 Иначе
606                   Вызывает SubstrateTranslatorData.Errorf(FString::Printf(TEXT("Substrate error: unhandled BSDF type from WalkParameterBlendedSubTree. (asset: %s).\r\n"), *SubstrateTranslatorData.GetAssetName()))
608     Выходит из ближайшего цикла или switch — break;
611 Записывает в Out.bValid значение ValidateAllowedList(CurrentOperator, Out)
612 Возвращает Out
```

<a id="sym-1338941"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90502

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 633 · function

```
void Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90502(FSubstrateOperator& CurrentOperator)
```

Лямбда AST · строки 633–680

```
632 Захват лямбды — [&]
634 Записывает в CurrentOperator.LayerDepth значение VOpBottomBranchCountTaken
635 Выбор ветви — switch (CurrentOperator.OperatorType)
637   Ветка SUBSTRATE_OPERATOR_VERTICAL
639     Операция — VOpTopBranchCountTaken++
640     Вызывает WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex])
641     Операция — VOpTopBranchCountTaken--
642     Операция — VOpBottomBranchCountTaken++
643     Вызывает WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex])
644     Операция — VOpBottomBranchCountTaken--
645     Выходит из ближайшего цикла или switch — break;
647   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
648   Ветка SUBSTRATE_OPERATOR_ADD
649   Ветка SUBSTRATE_OPERATOR_SELECT
651     Вызывает WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex])
652     Вызывает WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex])
653     Выходит из ближайшего цикла или switch — break;
655   Ветка SUBSTRATE_OPERATOR_WEIGHT
657     Вызывает WalkOperatorsForSimplification(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex])
658     Выходит из ближайшего цикла или switch — break;
660   Ветка SUBSTRATE_OPERATOR_BSDF
662     Выходит из ближайшего цикла или switch — break;
667 Выбор ветви — switch (CurrentOperator.OperatorType)
669   Ветка SUBSTRATE_OPERATOR_VERTICAL
670   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
671   Ветка SUBSTRATE_OPERATOR_ADD
673     Объявляет — FSubstrateSimplificationStatus::FOperatorToSimplify OperatorToSimplify;
674     Записывает в OperatorToSimplify.Data.Index значение CurrentOperator.Index
675     Записывает в OperatorToSimplify.Data.Depth значение CurrentOperator.LayerDepth
676     Вызывает SubstrateSimplificationStatus.OperatorSimplificationOrder.Push(OperatorToSimplify)
677     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338942"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90602

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 751 · function

```
void Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90602(FSubstrateOperator& CurrentOperator, bool bInsideParameterBlendingSubTree)
```

Лямбда AST · строки 751–816

```
750 Захват лямбды — [&]
752 Объявляет — const bool bCurrentOpRequestParameterBlending = CurrentOperator.bNodeRequestParameterBlending || SubstrateSimplificationStatus.bRunFullSimplification;
753 Объявляет — const bool bRootOfParameterBlendingSubTree = bCurrentOpRequestParameterBlending && !bInsideParameterBlendingSubTree;
754 Объявляет — const bool bUseParameterBlending = bCurrentOpRequestParameterBlending || bInsideParameterBlendingSubTree;
756 Если (CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SLAB // Any operators || CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_UNLIT // Weight operator || CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_HAIR || CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_EYE || CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_TOON)
762   Записывает в CurrentOperator.bUseParameterBlending значение bUseParameterBlending
763   Записывает в CurrentOperator.bRootOfParameterBlendingSubTree значение bRootOfParameterBlendingSubTree
766 Выбор ветви — switch (CurrentOperator.OperatorType)
768   Ветка SUBSTRATE_OPERATOR_VERTICAL
770     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], bUseParameterBlending)
771     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex], bUseParameterBlending)
772     Выходит из ближайшего цикла или switch — break;
774   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
775   Ветка SUBSTRATE_OPERATOR_ADD
776   Ветка SUBSTRATE_OPERATOR_SELECT
778     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], bUseParameterBlending)
779     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex], bUseParameterBlending)
780     Выходит из ближайшего цикла или switch — break;
782   Ветка SUBSTRATE_OPERATOR_WEIGHT
784     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], bUseParameterBlending)
785     Выходит из ближайшего цикла или switch — break;
787   Ветка SUBSTRATE_OPERATOR_BSDF
789     Если (!bInsideParameterBlendingSubTree)
791       Записывает в CurrentOperator.BSDFIndex значение SubstrateMaterialEffectiveClosureCount++
794     Обновляет bHasUnlit операцией |= с CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_UNLIT
795     Обновляет bHasVFogCloud операцией |= с CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_VOLUMETRICFOGCLOUD
796     Обновляет bHasHair операцией |= с CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_HAIR
797     Обновляет bHasEye операцией |= с CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_EYE
798     Обновляет bHasSLW операцией |= с CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
799     Обновляет bHasToon операцией |= с CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_TOON
800     Обновляет bHasSlab операцией |= с CurrentOperator.BSDFType == SUBSTRATE_BSDF_TYPE_SLAB
801     Выходит из ближайшего цикла или switch — break;
807 Если (CurrentOperator.OperatorType != SUBSTRATE_OPERATOR_BSDF && bRootOfParameterBlendingSubTree)
809   Записывает в CurrentOperator.OperatorType значение SUBSTRATE_OPERATOR_BSDF
810   Записывает в CurrentOperator.BSDFIndex значение SubstrateMaterialEffectiveClosureCount++
815 Записывает в bSubstrateUsesVerticalLayering значение bSubstrateUsesVerticalLayering || (!CurrentOperator.bUseParameterBlending && CurrentOperator.OperatorType == SUBSTRATE_OPERATOR_VERTICAL)
```

<a id="sym-1338943"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90702

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 878 · function

```
void Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90702(FSubstrateOperator& CurrentOperator)
```

Лямбда AST · строки 878–907

```
877 Захват лямбды — [&]
879 Выбор ветви — switch (CurrentOperator.OperatorType)
881   Ветка SUBSTRATE_OPERATOR_WEIGHT
883     Записывает в CurrentOperator.MaxDistanceFromLeaves значение SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex].MaxDistanceFromLeaves + 1
884     Выходит из ближайшего цикла или switch — break;
886   Ветка SUBSTRATE_OPERATOR_VERTICAL
887   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
888   Ветка SUBSTRATE_OPERATOR_ADD
889   Ветка SUBSTRATE_OPERATOR_SELECT
891     Записывает в CurrentOperator.MaxDistanceFromLeaves значение FMath::Max( SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex].MaxDistanceFromLeaves, SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex].MaxDistanceFromLeaves) + 1
894     Выходит из ближайшего цикла или switch — break;
896   Ветка SUBSTRATE_OPERATOR_BSDF
898     Записывает в CurrentOperator.MaxDistanceFromLeaves значение 0
899     Выходит из ближайшего цикла или switch — break;
903 Если (CurrentOperator.ParentIndex != INDEX_NONE)
905   Вызывает WalkOperatorsToRoot(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.ParentIndex])
```

<a id="sym-1338944"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90802

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 933 · function

```
void Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90802(FSubstrateOperator& CurrentOperator, const FSubstrateOperator& RootOperator)
```

Лямбда AST · строки 933–958

```
932 Захват лямбды — [&]
934 Выбор ветви — switch (CurrentOperator.OperatorType)
936   Ветка SUBSTRATE_OPERATOR_VERTICAL
937   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
938   Ветка SUBSTRATE_OPERATOR_ADD
939   Ветка SUBSTRATE_OPERATOR_SELECT
941     Вызывает PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], RootOperator)
942     Вызывает PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex], RootOperator)
943     Выходит из ближайшего цикла или switch — break;
945   Ветка SUBSTRATE_OPERATOR_WEIGHT
947     Вызывает PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], RootOperator)
948     Выходит из ближайшего цикла или switch — break;
950   Ветка SUBSTRATE_OPERATOR_BSDF
952     Записывает в CurrentOperator.LayerDepth значение RootOperator.LayerDepth
953     Записывает в CurrentOperator.bIsTop значение RootOperator.bIsTop
954     Записывает в CurrentOperator.bIsBottom значение RootOperator.bIsBottom
955     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338945"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90902

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 961 · function

```
void Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData::__anonbdc022d90902(FSubstrateOperator& CurrentOperator)
```

Лямбда AST · строки 961–1008

```
960 Захват лямбды — [&]
962 Выбор ветви — switch (CurrentOperator.OperatorType)
964   Ветка SUBSTRATE_OPERATOR_VERTICAL
966     Операция — VOpTopBranchCountTaken++
967     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex])
968     Операция — VOpTopBranchCountTaken--
969     Операция — VOpBottomBranchCountTaken++
970     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex])
971     Операция — VOpBottomBranchCountTaken--
972     Выходит из ближайшего цикла или switch — break;
974   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
975   Ветка SUBSTRATE_OPERATOR_ADD
976   Ветка SUBSTRATE_OPERATOR_SELECT
978     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex])
979     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex])
980     Выходит из ближайшего цикла или switch — break;
982   Ветка SUBSTRATE_OPERATOR_WEIGHT
984     Вызывает WalkOperators(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex])
985     Выходит из ближайшего цикла или switch — break;
987   Ветка SUBSTRATE_OPERATOR_BSDF
989     Объявляет — const int32 VopCount = VOpTopBranchCountTaken + VOpBottomBranchCountTaken;
990     Записывает в CurrentOperator.LayerDepth значение VOpBottomBranchCountTaken
991     Записывает в CurrentOperator.bIsTop значение VopCount == 0 || VOpTopBranchCountTaken == VopCount
992     Записывает в CurrentOperator.bIsBottom значение VopCount == 0 || VOpBottomBranchCountTaken == VopCount
993     Если (CurrentOperator.bRootOfParameterBlendingSubTree)
996       Если (CurrentOperator.LeftIndex != INDEX_NONE)
998         Вызывает PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.LeftIndex], CurrentOperator)
1000       Если (CurrentOperator.RightIndex != INDEX_NONE)
1002         Вызывает PopulateParameterBlendedSubtree(SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.RightIndex], CurrentOperator)
1005     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1338946"></a>

## Substrate::FSubstrateCompilationContext::SubstrateCompilationInfoGetMatchingSharedLocalBasisInfo

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1438 · function

```
FSubstrateSharedLocalBasesInfo Substrate::FSubstrateCompilationContext::SubstrateCompilationInfoGetMatchingSharedLocalBasisInfo(const FSubstrateRegisteredSharedLocalBasis & SearchedSharedLocalBasis)
```

AST · строки 1438–1458

```
1440 Вызывает check(NextFreeSubstrateShaderNormalIndex < 255)
1443 Объявляет — TArray<const FSubstrateSharedLocalBasesInfo*> NormalInfos;
1444 Вызывает CodeChunkToSubstrateSharedLocalBasis.MultiFindPointer(SearchedSharedLocalBasis.NormalCodeChunkHash, NormalInfos)
1447 Перебор — for (const FSubstrateSharedLocalBasesInfo* NormalInfo : NormalInfos)
1449   Если (SearchedSharedLocalBasis.TangentCodeChunk == INDEX_NONE || // We selected the first available normal if there is no tangent specified on the material. SearchedSharedLocalBasis.TangentCodeChunkHash == NormalInfo->SharedData.TangentCodeChunkHash)
1452     Возвращает *NormalInfo
1456 Вызывает check(0)
1457 Возвращает FSubstrateSharedLocalBasesInfo()
```

<a id="sym-1338947"></a>

## Substrate::FSubstrateTranslatorData::FSubstrateTranslatorData

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1461 · function

```
Substrate::FSubstrateTranslatorData::FSubstrateTranslatorData()
```

AST · строки 1461–1476

```
1462 Инициализирует — : bSubstrateEnabled(false) , bMaterialIsSubstrate(false) , bMaterialUsesRootNodeToSubstrateHiddenConversion(false) , bProjectSubstrateHiddenMaterialAssetConversionEnabled(false) , bSubstrateMaterialUsesLegacyMaterialCompilation(false) , bSubstrateWritesEmissive(false) , bSubstrateWritesAmbientOcclusion(false) , bSubstrateUsesConversionFromLegacy(false) , bSubstrateMaterialOutputOpaqueRoughRefractions(false) , SubstrateCompilationConfig() , MaterialCompilationOutput(nullptr) , CompilerLegacy(nullptr) , CompilerNew(nullptr)
1475 Пустое тело функции.
```

<a id="sym-1338948"></a>

## Substrate::FSubstrateTranslatorData::~FSubstrateTranslatorData

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1478 · function

```
Substrate::FSubstrateTranslatorData::~FSubstrateTranslatorData()
```

AST · строки 1478–1481

```
1479 Пустое тело функции.
```

<a id="sym-1338949"></a>

## Substrate::FSubstrateTranslatorData::Initialize

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1484 · function

```
void Substrate::FSubstrateTranslatorData::Initialize(UMaterialInterface * InMaterialInterface,FMaterialCompilationOutput & InMaterialCompilationOutput,FMaterialCompiler * InCompilerLegacy,MIR::FEmitter * InCompilerNew)
```

AST · строки 1484–1514

```
1486 Вызывает check(!!InCompilerLegacy != !!InCompilerNew)
1488 Записывает в FrontMaterialExpr значение nullptr
1490 Записывает в MaterialCompilationOutput значение &InMaterialCompilationOutput
1491 Записывает в CompilerLegacy значение InCompilerLegacy
1492 Записывает в CompilerNew значение InCompilerNew
1494 Если (CompilerLegacy)
1496   Записывает в CookTargetedMaterialQualityLevel значение CompilerLegacy->GetQualityLevel()
1498 Иначе
1498   Если (CompilerNew)
1500     Записывает в CookTargetedMaterialQualityLevel значение CompilerNew->GetQualityLevel()
1502   Иначе
1504     Вызывает check(false)
1507 Записывает в MaterialInterface значение InMaterialInterface
1509 Если (MaterialInterface)
1511   Записывает в AssetName значение MaterialInterface->GetName()
1512   Записывает в AssetPath значение MaterialInterface->GetPathName()
```

<a id="sym-1338950"></a>

## Substrate::FSubstrateTranslatorData::Errorf

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1516 · function

```
void Substrate::FSubstrateTranslatorData::Errorf(const FString & Format)
```

AST · строки 1516–1526

```
1518 Если (CompilerLegacy)
1520   Вызывает CompilerLegacy->Errorf(*Format)
1522 Иначе
1524   Вызывает CompilerNew->Error(Format)
```

<a id="sym-1338951"></a>

## Substrate::FSubstrateTranslatorData::GetShaderPlatform

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1528 · function

```
EShaderPlatform Substrate::FSubstrateTranslatorData::GetShaderPlatform()
```

AST · строки 1528–1535

```
1530 Если (CompilerLegacy)
1532   Возвращает CompilerLegacy->GetShaderPlatform()
1534 Возвращает CompilerNew->GetShaderPlatform()
```

<a id="sym-1338952"></a>

## Substrate::FSubstrateTranslatorData::GetMaterialShadingModels

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1537 · function

```
FMaterialShadingModelField Substrate::FSubstrateTranslatorData::GetMaterialShadingModels()
```

AST · строки 1537–1540

```
1539 Возвращает MaterialShadingModels
```

<a id="sym-1338953"></a>

## Substrate::FSubstrateTranslatorData::ProcessSubstrateTreeAndTopology

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1542 · function

```
void Substrate::FSubstrateTranslatorData::ProcessSubstrateTreeAndTopology(struct FMaterialShadingModelField & InMaterialShadingModels,UMaterialExpression * ExpressionToPreview,bool & bDoClearFunctionStack)
```

AST · строки 1542–1816

```
1547 Объявляет — EShaderPlatform Platform = GetShaderPlatform();
1548 Записывает в bSubstrateEnabled значение Substrate::IsSubstrateEnabled()
1549 Записывает в bProjectSubstrateHiddenMaterialAssetConversionEnabled значение Substrate::IsHiddenMaterialAssetConversionEnabled()
1550 Записывает в MaterialShadingModels значение InMaterialShadingModels
1551 Записывает в FrontMaterialExpr значение nullptr
1552 Объявляет — int32 FrontMaterialOutputIndex = INDEX_NONE;
1554 Записывает в bSubstrateWritesEmissive значение false
1555 Записывает в bSubstrateWritesAmbientOcclusion значение false
1557 Если (ExpressionToPreview)
1561   Объявляет — const uint32 ExpressionPreviewOutputIndex = 0;
1562   Если (ExpressionToPreview && ExpressionToPreview->IsResultSubstrateMaterial(ExpressionPreviewOutputIndex))
1564     Записывает в FrontMaterialExpr значение ExpressionToPreview
1565     Записывает в FrontMaterialOutputIndex значение ExpressionPreviewOutputIndex
1567   Иначе
1569     Записывает в FrontMaterialExpr значение nullptr
1572 Иначе
1574   Объявляет — FSubstrateMaterialInput* FrontMaterialInput = MaterialInterface ? &MaterialInterface->GetMaterial()->GetEditorOnlyData()->FrontMaterial : nullptr;
1575   Записывает в FrontMaterialExpr значение FrontMaterialInput ? FrontMaterialInput->GetTracedInput().Expression : nullptr
1576   Записывает в FrontMaterialOutputIndex значение FrontMaterialInput ? FrontMaterialInput->OutputIndex : INDEX_NONE
1579 Записывает в bMaterialUsesRootNodeToSubstrateHiddenConversion значение bSubstrateEnabled && bProjectSubstrateHiddenMaterialAssetConversionEnabled && !FrontMaterialExpr
1582 Записывает в bSubstrateMaterialUsesLegacyMaterialCompilation значение bMaterialUsesRootNodeToSubstrateHiddenConversion && Substrate::IsSubstrateBlendableGBufferEnabled(Platform)
1583 Если (bSubstrateMaterialUsesLegacyMaterialCompilation)
1586   Записывает в bSubstrateEnabled значение false
1587   Записывает в bProjectSubstrateHiddenMaterialAssetConversionEnabled значение false
1588   Записывает в bMaterialUsesRootNodeToSubstrateHiddenConversion значение false
1591   Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateClosureCount значение 1
1592   Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateUintPerPixel значение 0
1593   Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.bMaterialUsesLegacyGBufferDataPassThrough значение 1
1594   Если (MaterialShadingModels.HasOnlyShadingModel(MSM_DefaultLit))
1596     Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialType значение SUBSTRATE_MATERIAL_TYPE_SIMPLE
1598   Иначе
1600     Если (MaterialShadingModels.HasShadingModel(MSM_Cloth))
1602       Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialType значение SUBSTRATE_MATERIAL_TYPE_SINGLE
1603       Обновляет MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures операцией |= с ESubstrateBsdfFeature::Fuzz
1605     Если (MaterialShadingModels.HasShadingModel(MSM_ClearCoat))
1607       Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialType значение SUBSTRATE_MATERIAL_TYPE_SINGLE
1608       Обновляет MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures операцией |= с ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat
1610     Если (MaterialShadingModels.HasAnyShadingModel({ MSM_Subsurface,MSM_SubsurfaceProfile,MSM_TwoSidedFoliage,MSM_Eye,MSM_PreintegratedSkin }))
1612       Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialType значение SUBSTRATE_MATERIAL_TYPE_SINGLE
1613       Обновляет MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures операцией |= с ESubstrateBsdfFeature::SSS
1615     Если (MaterialShadingModels.HasShadingModel(MSM_Eye))
1617       Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialType значение SUBSTRATE_MATERIAL_TYPE_COMPLEX
1618       Обновляет MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures операцией |= с ESubstrateBsdfFeature::Eye
1620     Если (MaterialShadingModels.HasShadingModel(MSM_Hair))
1622       Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialType значение SUBSTRATE_MATERIAL_TYPE_COMPLEX
1623       Обновляет MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures операцией |= с ESubstrateBsdfFeature::Hair
1628 Если (bMaterialUsesRootNodeToSubstrateHiddenConversion)
1630   Объявляет — UMaterial* BaseMaterial = MaterialInterface ? MaterialInterface->GetMaterial() : nullptr;
1631   Объявляет — UMaterialEditorOnlyData* EditorOnlyData = BaseMaterial ? BaseMaterial->GetEditorOnlyData() : nullptr;
1635   Объявляет — UMaterialExpressionThinTranslucentMaterialOutput* ThinTranslucentOutput = nullptr;
1636   Объявляет — UMaterialExpressionSingleLayerWaterMaterialOutput* SingleLayerWaterOutput = nullptr;
1637   Объявляет — UMaterialExpressionClearCoatNormalCustomOutput* ClearCoatBottomNormalOutput = nullptr;
1638   Объявляет — UMaterialExpressionTangentOutput* TangentOutput = nullptr;
1639   Объявляет — TArray<class UMaterialExpressionCustomOutput*> CustomOutputExpressions;
1640   Если (BaseMaterial)
1642     Вызывает BaseMaterial->GetAllCustomOutputExpressions(CustomOutputExpressions)
1645   Перебор — for (UMaterialExpressionCustomOutput* Expression : CustomOutputExpressions)
1648     Если (ThinTranslucentOutput == nullptr && Cast<UMaterialExpressionThinTranslucentMaterialOutput>(Expression))
1650       Записывает в ThinTranslucentOutput значение Cast<UMaterialExpressionThinTranslucentMaterialOutput>(Expression)
1651       Вызывает check(ThinTranslucentOutput)
1653       Записывает в ThinTranslucentTransmittanceColor значение &ThinTranslucentOutput->TransmittanceColor
1654       Записывает в ThinTranslucentSurfaceCoverage значение &ThinTranslucentOutput->SurfaceCoverage
1658     Если (SingleLayerWaterOutput == nullptr && Cast<UMaterialExpressionSingleLayerWaterMaterialOutput>(Expression))
1660       Записывает в SingleLayerWaterOutput значение Cast<UMaterialExpressionSingleLayerWaterMaterialOutput>(Expression)
1661       Вызывает check(SingleLayerWaterOutput)
1663       Записывает в WaterScatteringCoefficients значение &SingleLayerWaterOutput->ScatteringCoefficients
1664       Записывает в WaterAbsorptionCoefficients значение &SingleLayerWaterOutput->AbsorptionCoefficients
1665       Записывает в WaterPhaseG значение &SingleLayerWaterOutput->PhaseG
1666       Записывает в ColorScaleBehindWater значение &SingleLayerWaterOutput->ColorScaleBehindWater
1670     Если (ClearCoatBottomNormalOutput == nullptr && Cast<UMaterialExpressionClearCoatNormalCustomOutput>(Expression))
1672       Записывает в ClearCoatBottomNormalOutput значение Cast<UMaterialExpressionClearCoatNormalCustomOutput>(Expression)
1673       Вызывает check(ClearCoatBottomNormalOutput)
1674       Записывает в ClearCoatNormal значение &ClearCoatBottomNormalOutput->Input
1678     Если (TangentOutput == nullptr && Cast<UMaterialExpressionTangentOutput>(Expression))
1680       Записывает в TangentOutput значение Cast<UMaterialExpressionTangentOutput>(Expression)
1681       Вызывает check(TangentOutput)
1682       Записывает в CustomTangent значение &TangentOutput->Input
1685     Если (ThinTranslucentOutput && SingleLayerWaterOutput && ClearCoatBottomNormalOutput && TangentOutput)
1687       Выходит из ближайшего цикла или switch — break;
1692   Цикл — for (uint32 SubstrateCompilationContextIndex = 0; SubstrateCompilationContextIndex < ESubstrateCompilationContext::SCC_MAX; ++SubstrateCompilationContextIndex)
1695     Записывает в CurrentSubstrateCompilationContext значение ESubstrateCompilationContext(SubstrateCompilationContextIndex)
1697     Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[SubstrateCompilationContextIndex];
1698     Записывает в SubstrateCtx значение FSubstrateCompilationContext(ESubstrateCompilationContext(SubstrateCompilationContextIndex))
1700     Если (EditorOnlyData)
1702       Объявляет — FGuid RootNodeConversionGUID = FGuid(0, 1, 2, 3);
1703       Обновляет bSubstrateWritesEmissive операцией |= с EditorOnlyData->EmissiveColor.IsConnected()
1704       Обновляет bSubstrateWritesAmbientOcclusion операцией |= с EditorOnlyData->AmbientOcclusion.IsConnected()
1706       Объявляет — FExpressionInput* SurfaceThickness = nullptr;
1708       Вызывает SubstrateThicknessStackPush(nullptr, SurfaceThickness)
1710       Если (BaseMaterial && BaseMaterial->bUseMaterialAttributes)
1712         Вызывает UMaterialExpressionSubstrateConvertMaterialAttributes::SubstrateGenerateMaterialTopologyTreeCommon( *this, RootNodeConversionGUID, nullptr /*Parent*/, 0, BaseMaterial ? FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask(BaseMaterial->GetExpressions()) : 0, EditorOnlyData->ShadingModelFromMaterialExpression.IsConnected(), EditorOnlyData->MaterialAttributes.IsConnected(MP_EmissiveColor))
1718       Иначе
1718         Если (BaseMaterial && (BaseMaterial->MaterialDomain == MD_Surface || BaseMaterial->MaterialDomain == MD_RuntimeVirtualTexture || BaseMaterial->MaterialDomain == MD_DeferredDecal) && EditorOnlyData)
1720           Объявляет — FSubstrateOperator* Op = UMaterialExpressionSubstrateShadingModels::SubstrateGenerateMaterialTopologyTreeCommon( *this, RootNodeConversionGUID, nullptr /*Parent*/, 0, EditorOnlyData->EmissiveColor, EditorOnlyData->Anisotropy, *ClearCoatNormal, *CustomTangent, EditorOnlyData->ShadingModelFromMaterialExpression);
1728           Если (BaseMaterial && BaseMaterial->MaterialDomain == MD_DeferredDecal)
1733             Обновляет Op->SubUsage операцией |= с SUBSTRATE_OPERATOR_SUBUSAGE_DECAL
1736         Иначе
1736           Если (BaseMaterial && BaseMaterial->MaterialDomain == MD_Volume && EditorOnlyData)
1738             Вызывает UMaterialExpressionSubstrateVolumetricFogCloudBSDF::SubstrateGenerateMaterialTopologyTreeCommon( *this, RootNodeConversionGUID, nullptr /*Parent*/, 0, EditorOnlyData->EmissiveColor, EditorOnlyData->AmbientOcclusion)
1743           Иначе
1743             Если (BaseMaterial && BaseMaterial->MaterialDomain == MD_LightFunction && EditorOnlyData)
1745               Вызывает UMaterialExpressionSubstrateLightFunction::SubstrateGenerateMaterialTopologyTreeCommon( *this, RootNodeConversionGUID, nullptr /*Parent*/, 0)
1748             Иначе
1748               Если (BaseMaterial && BaseMaterial->MaterialDomain == MD_PostProcess && EditorOnlyData)
1750                 Вызывает UMaterialExpressionSubstratePostProcess::SubstrateGenerateMaterialTopologyTreeCommon( *this, RootNodeConversionGUID, nullptr /*Parent*/, 0)
1753               Иначе
1753                 Если (BaseMaterial && BaseMaterial->MaterialDomain == MD_UI && EditorOnlyData)
1755                   Вызывает UMaterialExpressionSubstrateUI::SubstrateGenerateMaterialTopologyTreeCommon( *this, RootNodeConversionGUID, nullptr /*Parent*/, 0)
1759       Вызывает SubstrateThicknessStackPop()
1761       Вызывает check(SubstrateCtx.SubstrateThicknessStack.Num() == 0)
1763       Если (SubstrateCtx.bSubstrateTreeOutOfStackDepthOccurred)
1765         Вызывает Errorf(FString::Printf(TEXT(" %s [%s]: Substrate - Cyclic graph detected when we only support acyclic graph."), *GetAssetName(), *GetAssetPath()))
1766         Завершает вызов без значения
1768       Если (!SubstrateCtx.SubstrateGenerateDerivedMaterialOperatorData(*this))
1770         Вызывает Errorf(FString::Printf(TEXT("Substrate material errors encountered.")))
1771         Завершает вызов без значения
1776   Записывает в CurrentSubstrateCompilationContext значение ESubstrateCompilationContext::SCC_Default
1778 Иначе
1778   Если (bSubstrateEnabled && FrontMaterialExpr)
1780     Цикл — for (uint32 SubstrateCompilationContextIndex = 0; SubstrateCompilationContextIndex < ESubstrateCompilationContext::SCC_MAX; ++SubstrateCompilationContextIndex)
1783       Записывает в CurrentSubstrateCompilationContext значение ESubstrateCompilationContext(SubstrateCompilationContextIndex)
1785       Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[SubstrateCompilationContextIndex];
1786       Записывает в SubstrateCtx значение FSubstrateCompilationContext(ESubstrateCompilationContext(SubstrateCompilationContextIndex))
1788       Объявляет — UMaterial* Material = MaterialInterface ? MaterialInterface->GetMaterial() : nullptr;
1789       Объявляет — FScalarMaterialInput* SurfaceThickness = Material && Material->IsThinSurface() ? &Material->GetEditorOnlyData()->SurfaceThickness : nullptr;
1791       Вызывает SubstrateThicknessStackPush(nullptr, SurfaceThickness)
1793       Вызывает FrontMaterialExpr->SubstrateGenerateMaterialTopologyTree(*this, nullptr, FrontMaterialOutputIndex)
1794       Вызывает SubstrateThicknessStackPop()
1796       Вызывает check(SubstrateCtx.SubstrateThicknessStack.Num() == 0)
1798       Если (SubstrateCtx.bSubstrateTreeOutOfStackDepthOccurred)
1800         Вызывает Errorf(FString::Printf(TEXT(" %s [%s]: Substrate - Cyclic graph detected when we only support acyclic graph."), *GetAssetName(), *GetAssetPath()))
1801         Завершает вызов без значения
1803       Если (!SubstrateCtx.SubstrateGenerateDerivedMaterialOperatorData(*this))
1805         Вызывает Errorf(FString::Printf(TEXT("Substrate material errors encountered.")))
1806         Завершает вызов без значения
1809       Обновляет bSubstrateWritesEmissive операцией |= с SubstrateCtx.bSubstrateWritesEmissive
1810       Обновляет bSubstrateWritesAmbientOcclusion операцией |= с SubstrateCtx.bSubstrateWritesAmbientOcclusion
1812     Записывает в CurrentSubstrateCompilationContext значение ESubstrateCompilationContext::SCC_Default
1814     Записывает в bDoClearFunctionStack значение true
```

<a id="sym-1338954"></a>

## Substrate::FSubstrateTranslatorData::GenerateSubstrateTreeHLSLCode

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1818 · function

```
bool Substrate::FSubstrateTranslatorData::GenerateSubstrateTreeHLSLCode(bool bSubstrateFrontMaterialProvided)
```

AST · строки 1818–2115

```
1820 Если (bSubstrateEnabled)
1822   Цикл — for (uint32 SubstrateCompilationContextIndex = 0; SubstrateCompilationContextIndex < ESubstrateCompilationContext::SCC_MAX; ++SubstrateCompilationContextIndex)
1824     Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[SubstrateCompilationContextIndex];
1826     Объявляет — FString TreeFunctionPostFix = "ERROR";
1827     Выбор ветви — switch (SubstrateCompilationContextIndex)
1829       Ветка ESubstrateCompilationContext::SCC_Default
1830         Записывает в TreeFunctionPostFix значение TEXT("")
1831         Выходит из ближайшего цикла или switch — break;
1832       Ветка ESubstrateCompilationContext::SCC_FullySimplified
1833         Записывает в TreeFunctionPostFix значение TEXT("_FullySimplified")
1834         Выходит из ближайшего цикла или switch — break;
1835       Ветка default
1836         Вызывает check(false)
1839     Объявляет — bool bSubstrateFrontMaterialIsValid = bSubstrateFrontMaterialProvided;
1840     Если (bSubstrateFrontMaterialIsValid)
1843       Обновляет bSubstrateFrontMaterialIsValid операцией &= с SubstrateCtx.SubstrateMaterialEffectiveClosureCount > 0
1845       Объявляет — UMaterial* Material = MaterialInterface ? MaterialInterface->GetMaterial() : nullptr;
1846       Если (!bSubstrateFrontMaterialIsValid && Material && Material->bUseMaterialAttributes)
1848         Вызывает Errorf(FString::Printf(TEXT(" %s [%s]: Substrate - Material has no BSDF: this can happen when the SubstrateConvertMaterialAttributes node is not used and when material attributes are enabled."), *GetAssetName(), *GetAssetPath()))
1849         Возвращает false
1853     Если (bMaterialUsesRootNodeToSubstrateHiddenConversion)
1856       Записывает в bMaterialIsSubstrate значение true
1858       Если (SubstrateCompilationContextIndex == ESubstrateCompilationContext::SCC_Default)
1860         Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialDescription значение ""
1861         Обновляет SubstrateTreeHLSL операцией += с "// Substrate: HiddenMaterialAssetConversion\n"
1864         Обновляет SubstrateTreeHLSL операцией += с "#if TEMPLATE_USES_SUBSTRATE\n"
1865         Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit(float3 V) {}\n"
1866         Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance(FSubstrateIntegrationSettings Settings, float3 V)\n" "{\n" "	#if SUBSTRATE_COMPILER_SUPPORTS_STRUCT_FORWARD_DECLARATION\n" "						SubstrateTree.UpdateSingleBSDFOperatorCoverageTransmittance(this, 0, Settings, V);\n" "	#else\n" "						UpdateSingleBSDFOperatorCoverageTransmittance(SubstrateTree, this, 0, Settings, V);\n" "	#endif\n" "}\n"
1874         Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance() {}\n"
1875         Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit() {}\n"
1876         Обновляет SubstrateTreeHLSL операцией += с "#endif // TEMPLATE_USES_SUBSTRATE\n"
1878       Иначе
1880         Обновляет SubstrateTreeHLSL операцией += с "#if TEMPLATE_USES_SUBSTRATE\n"
1881         Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit_FullySimplified(float3 V) {}\n"
1882         Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance_FullySimplified(FSubstrateIntegrationSettings Settings, float3 V)\n" "{\n" "	#if SUBSTRATE_COMPILER_SUPPORTS_STRUCT_FORWARD_DECLARATION\n" "						SubstrateTree.UpdateSingleBSDFOperatorCoverageTransmittance(this, 0, Settings, V);\n" "	#else\n" "						UpdateSingleBSDFOperatorCoverageTransmittance(SubstrateTree, this, 0, Settings, V);\n" "	#endif\n" "}\n"
1890         Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance_FullySimplified() {}\n"
1891         Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit_FullySimplified() {}\n"
1892         Обновляет SubstrateTreeHLSL операцией += с "#endif // TEMPLATE_USES_SUBSTRATE\n"
1895     Иначе
1895       Если (bSubstrateFrontMaterialIsValid)
1897         Записывает в bMaterialIsSubstrate значение true
1899         Если (SubstrateCtx.SubstrateMaterialRootOperator)
1906           Вызывает check(SubstrateCtx.SubstrateMaterialRootOperator)
1907           Объявляет — int32 RootMaximumDistanceToLeaves = SubstrateCtx.SubstrateMaterialRootOperator->MaxDistanceFromLeaves;
1909           Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("void  FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit%s(float3 V)\n"), *TreeFunctionPostFix)
1910           Обновляет SubstrateTreeHLSL операцией += с "{\n"
1911           Цикл — for (uint32 ClosureIndex = 0; ClosureIndex < SubstrateCtx.SubstrateMaterialEffectiveClosureCount; ++ClosureIndex)
1913             Обновляет SubstrateTreeHLSL операцией += с "\t{\n"
1914             Перебор — for (auto& It : SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators)
1916               Если (!It.IsDiscarded() && It.BSDFIndex == ClosureIndex)
1919                 Объявляет — std::function<void(const FSubstrateOperator&, int32)> WalkOperatorsUp = [&](const FSubstrateOperator& CurrentOperator, int32 PreviousOperatorIndex) -> void { switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_WEIGHT: { break; // NOP } case SUBSTRATE_OPERATOR_HORIZONTAL: { break; // NOP } case SUBSTRATE_OPERATOR_VERTICAL: { // example SubstrateTreeHLSL += FString::Printf(TEXT("\t PreUpdateAllBSDFWithBottomUpOperatorVisit_Vertical(this, SubstrateTree, SubstrateTree.BSDFs[%d], V, %d /*Op index*/, %d /*PreviousIsInputA*/);\n"), BSDFIndex, CurrentOperator.Index, CurrentOperator.LeftIndex == PreviousOperatorIndex ? 1 : 0); break; // NOP } case SUBSTRATE_OPERATOR_ADD: { break; // NOP } case SUBSTRATE_OPERATOR_SELECT: { break; // NOP } default: case SUBSTRATE_OPERATOR_BSDF: { check(false); } } if (CurrentOperator.ParentIndex != INDEX_NONE) { WalkOperatorsUp(SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.ParentIndex], CurrentOperator.Index); } };
1957                 Объявляет — const int32 BSDFOperatorIndex = It.Index;
1958                 Объявляет — const FSubstrateOperator& BSDFOperator = SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[BSDFOperatorIndex];
1961                 Если (BSDFOperator.ParentIndex != INDEX_NONE)
1963                   Вызывает WalkOperatorsUp(SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[BSDFOperator.ParentIndex], BSDFOperator.Index)
1967             Обновляет SubstrateTreeHLSL операцией += с "\t}\n"
1969           Обновляет SubstrateTreeHLSL операцией += с "}\n"
1974           Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("void FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance%s(FSubstrateIntegrationSettings Settings, float3 V)\n"), *TreeFunctionPostFix)
1975           Обновляет SubstrateTreeHLSL операцией += с "{\n"
1976           Цикл — for (uint32 ClosureIndex = 0; ClosureIndex < SubstrateCtx.SubstrateMaterialEffectiveClosureCount; ++ClosureIndex)
1978             Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t #if SUBSTRATE_COMPILER_SUPPORTS_STRUCT_FORWARD_DECLARATION\n"))
1979             Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t SubstrateTree.UpdateSingleBSDFOperatorCoverageTransmittance(this, %d, Settings, V);\n"), ClosureIndex)
1980             Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t #else\n"))
1981             Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t UpdateSingleBSDFOperatorCoverageTransmittance(SubstrateTree, this, %d, Settings, V);\n"), ClosureIndex)
1982             Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t #endif\n"))
1984           Обновляет SubstrateTreeHLSL операцией += с "}\n"
1990           Вызывает check(SubstrateCtx.SubstrateMaterialRootOperator)
1991           Объявляет — int32 RootMaximumDistanceToLeaves = SubstrateCtx.SubstrateMaterialRootOperator->MaxDistanceFromLeaves;
1993           Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("void FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance%s()\n"), *TreeFunctionPostFix)
1994           Обновляет SubstrateTreeHLSL операцией += с "{\n"
1995           Цикл — for (int32 DistanceToLeaves = 1; DistanceToLeaves <= RootMaximumDistanceToLeaves; ++DistanceToLeaves)
1997             Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t// MaxDistanceFromLeaves = %d \n"), DistanceToLeaves)
1998             Перебор — for (auto& It : SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators)
2000               Если (!It.IsDiscarded() && It.MaxDistanceFromLeaves == DistanceToLeaves)
2002                 Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t SubstrateTree.UpdateSingleOperatorCoverageTransmittance(%d /*operator index*/);\n"), It.Index)
2006           Обновляет SubstrateTreeHLSL операцией += с "}\n"
2012           Вызывает check(SubstrateCtx.SubstrateMaterialRootOperator)
2013           Объявляет — int32 RootMaximumDistanceToLeaves = SubstrateCtx.SubstrateMaterialRootOperator->MaxDistanceFromLeaves;
2015           Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("void FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit%s()\n"), *TreeFunctionPostFix)
2016           Обновляет SubstrateTreeHLSL операцией += с "{\n"
2017           Цикл — for (uint32 ClosureIndex = 0; ClosureIndex < SubstrateCtx.SubstrateMaterialEffectiveClosureCount; ++ClosureIndex)
2019             Перебор — for (auto& It : SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators)
2021               Если (!It.IsDiscarded() && It.BSDFIndex == ClosureIndex)
2024                 Объявляет — std::function<void(const FSubstrateOperator&, int32)> WalkOperatorsUp = [&](const FSubstrateOperator& CurrentOperator, int32 PreviousOperatorIndex) -> void { switch (CurrentOperator.OperatorType) { case SUBSTRATE_OPERATOR_WEIGHT: { SubstrateTreeHLSL += FString::Printf(TEXT("\t SubstrateTree.UpdateAllBSDFWithBottomUpOperatorVisit_Weight(%d /*BSDFIndex*/, %d /*Op index*/, %d /*PreviousIsInputA*/);\n"), ClosureIndex, CurrentOperator.Index, 1); break; } case SUBSTRATE_OPERATOR_HORIZONTAL: { SubstrateTreeHLSL += FString::Printf(TEXT("\t SubstrateTree.UpdateAllBSDFWithBottomUpOperatorVisit_Horizontal(%d /*BSDFIndex*/, %d /*Op index*/, %d /*PreviousIsInputA*/);\n"), ClosureIndex, CurrentOperator.Index, CurrentOperator.LeftIndex == PreviousOperatorIndex ? 1 : 0); break; } case SUBSTRATE_OPERATOR_VERTICAL: { SubstrateTreeHLSL += FString::Printf(TEXT("\t SubstrateTree.UpdateAllBSDFWithBottomUpOperatorVisit_Vertical(%d /*BSDFIndex*/, %d /*Op index*/, %d /*PreviousIsInputA*/);\n"), ClosureIndex, CurrentOperator.Index, CurrentOperator.LeftIndex == PreviousOperatorIndex ? 1 : 0); break; } case SUBSTRATE_OPERATOR_ADD: case SUBSTRATE_OPERATOR_SELECT: { break; // NOP } default: case SUBSTRATE_OPERATOR_BSDF: { check(false); } } if (CurrentOperator.ParentIndex != INDEX_NONE) { WalkOperatorsUp(SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.ParentIndex], CurrentOperator.Index); } };
2061                 Объявляет — const int32 BSDFOperatorIndex = It.Index;
2062                 Объявляет — const FSubstrateOperator& BSDFOperator = SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[BSDFOperatorIndex];
2065                 Если (BSDFOperator.ParentIndex != INDEX_NONE)
2067                   Вызывает WalkOperatorsUp(SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[BSDFOperator.ParentIndex], BSDFOperator.Index)
2072           Обновляет SubstrateTreeHLSL операцией += с "}\n"
2078         Записывает в SubstrateCtx.FinalUsedSharedLocalBasesCount значение 0
2079         Объявляет — uint8 RequestedSharedLocalBasesCount = 0;
2080         Вызывает SubstrateCtx.SubstrateEvaluateSharedLocalBases(RequestedSharedLocalBasesCount, nullptr, nullptr)
2081         Если (RequestedSharedLocalBasesCount > SUBSTRATE_MAX_SHAREDLOCALBASES_REGISTERS)
2083           Вызывает Errorf(FString::Printf(TEXT(" %s [%s]: Substrate - Material has more unique normal/tangent basis than the allowed limit %d/%d."), *GetAssetName(), *GetAssetPath(), RequestedSharedLocalBasesCount, SUBSTRATE_MAX_SHAREDLOCALBASES_REGISTERS))
2087       Иначе
2089         Если (SubstrateCompilationContextIndex == ESubstrateCompilationContext::SCC_Default)
2091           Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialDescription значение ""
2092           Обновляет SubstrateTreeHLSL операцией += с "// No Substrate material provided\n"
2095           Обновляет SubstrateTreeHLSL операцией += с "#if TEMPLATE_USES_SUBSTRATE\n"
2096           Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit(float3 V) {}\n"
2097           Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance(FSubstrateIntegrationSettings Settings, float3 V) {}\n"
2098           Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance() {}\n"
2099           Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit() {}\n"
2100           Обновляет SubstrateTreeHLSL операцией += с "#endif\n"
2102         Иначе
2104           Обновляет SubstrateTreeHLSL операцией += с "#if TEMPLATE_USES_SUBSTRATE\n"
2105           Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit_FullySimplified(float3 V) {}\n"
2106           Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance_FullySimplified(FSubstrateIntegrationSettings Settings, float3 V) {}\n"
2107           Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance_FullySimplified() {}\n"
2108           Обновляет SubstrateTreeHLSL операцией += с "void FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit_FullySimplified() {}\n"
2109           Обновляет SubstrateTreeHLSL операцией += с "#endif\n"
2114 Возвращает true
```

<a id="sym-1338955"></a>

## Substrate::FSubstrateTranslatorData::GenerateSubstrateTreeHLSLCode::__anonbdc022d90a02

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 1920 · function

```
void Substrate::FSubstrateTranslatorData::GenerateSubstrateTreeHLSLCode::__anonbdc022d90a02(const FSubstrateOperator& CurrentOperator, int32 PreviousOperatorIndex)
```

Лямбда AST · строки 1920–1955

```
1919 Захват лямбды — [&]
1921 Выбор ветви — switch (CurrentOperator.OperatorType)
1923   Ветка SUBSTRATE_OPERATOR_WEIGHT
1925     Выходит из ближайшего цикла или switch — break;
1927   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
1929     Выходит из ближайшего цикла или switch — break;
1931   Ветка SUBSTRATE_OPERATOR_VERTICAL
1934     Выходит из ближайшего цикла или switch — break;
1936   Ветка SUBSTRATE_OPERATOR_ADD
1938     Выходит из ближайшего цикла или switch — break;
1940   Ветка SUBSTRATE_OPERATOR_SELECT
1942     Выходит из ближайшего цикла или switch — break;
1944   Ветка default
1945   Ветка SUBSTRATE_OPERATOR_BSDF
1947     Вызывает check(false)
1951 Если (CurrentOperator.ParentIndex != INDEX_NONE)
1953   Вызывает WalkOperatorsUp(SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.ParentIndex], CurrentOperator.Index)
```

<a id="sym-1338956"></a>

## Substrate::FSubstrateTranslatorData::GenerateSubstrateTreeHLSLCode::__anonbdc022d90b02

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2025 · function

```
void Substrate::FSubstrateTranslatorData::GenerateSubstrateTreeHLSLCode::__anonbdc022d90b02(const FSubstrateOperator& CurrentOperator, int32 PreviousOperatorIndex)
```

Лямбда AST · строки 2025–2059

```
2024 Захват лямбды — [&]
2026 Выбор ветви — switch (CurrentOperator.OperatorType)
2028   Ветка SUBSTRATE_OPERATOR_WEIGHT
2030     Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t SubstrateTree.UpdateAllBSDFWithBottomUpOperatorVisit_Weight(%d /*BSDFIndex*/, %d /*Op index*/, %d /*PreviousIsInputA*/);\n"), ClosureIndex, CurrentOperator.Index, 1)
2031     Выходит из ближайшего цикла или switch — break;
2033   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
2035     Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t SubstrateTree.UpdateAllBSDFWithBottomUpOperatorVisit_Horizontal(%d /*BSDFIndex*/, %d /*Op index*/, %d /*PreviousIsInputA*/);\n"), ClosureIndex, CurrentOperator.Index, CurrentOperator.LeftIndex == PreviousOperatorIndex ? 1 : 0)
2036     Выходит из ближайшего цикла или switch — break;
2038   Ветка SUBSTRATE_OPERATOR_VERTICAL
2040     Обновляет SubstrateTreeHLSL операцией += с FString::Printf(TEXT("\t SubstrateTree.UpdateAllBSDFWithBottomUpOperatorVisit_Vertical(%d /*BSDFIndex*/, %d /*Op index*/, %d /*PreviousIsInputA*/);\n"), ClosureIndex, CurrentOperator.Index, CurrentOperator.LeftIndex == PreviousOperatorIndex ? 1 : 0)
2041     Выходит из ближайшего цикла или switch — break;
2043   Ветка SUBSTRATE_OPERATOR_ADD
2044   Ветка SUBSTRATE_OPERATOR_SELECT
2046     Выходит из ближайшего цикла или switch — break;
2048   Ветка default
2049   Ветка SUBSTRATE_OPERATOR_BSDF
2051     Вызывает check(false)
2055 Если (CurrentOperator.ParentIndex != INDEX_NONE)
2057   Вызывает WalkOperatorsUp(SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[CurrentOperator.ParentIndex], CurrentOperator.Index)
```

<a id="sym-1338957"></a>

## Substrate::FSubstrateTranslatorData::GeneratePixelMemberDeclarationHLSLCode

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2118 · function

```
void Substrate::FSubstrateTranslatorData::GeneratePixelMemberDeclarationHLSLCode(FString & OutHLSLCode,const FString & FrontMaterialSubstrateDataHLSLType)
```

AST · строки 2118–2123

```
2120 Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t#if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1\n"))
2121 Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t%s FullySimplifiedFrontMaterial;\n"), *FrontMaterialSubstrateDataHLSLType)
2122 Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t#endif\n"))
```

<a id="sym-1338958"></a>

## Substrate::FSubstrateTranslatorData::GeneratePixelInputInitializerHLSLCode

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2125 · function

```
void Substrate::FSubstrateTranslatorData::GeneratePixelInputInitializerHLSLCode(FString & OutHLSLCode)
```

AST · строки 2125–2147

```
2127 Если (CompilerNew)
2129   Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\tPixelMaterialInputs.FrontMaterial = Parameters.SubstrateFrontMaterial0;\n"))
2130   Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t#if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1\n"))
2131   Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\tPixelMaterialInputs.FullySimplifiedFrontMaterial = Parameters.SubstrateFrontMaterialFullySimplified0;\n"))
2132   Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t#endif\n"))
2134 Иначе
2134   Если (CompilerLegacy)
2136     Если (!FullySimplifiedSubstrateFrontMaterialTranslatedCodeChunks.IsEmpty())
2138       Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t#if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1\n"))
2139       Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\tPixelMaterialInputs.FullySimplifiedFrontMaterial = %s;\n"), *FullySimplifiedSubstrateFrontMaterialTranslatedCodeChunks)
2140       Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t#endif\n"))
2143   Иначе
2145     Вызывает check(false)
```

<a id="sym-1338959"></a>

## Substrate::FSubstrateTranslatorData::GeneratePixelNormalInitializerHLSLCode

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2149 · function

```
void Substrate::FSubstrateTranslatorData::GeneratePixelNormalInitializerHLSLCode(FString & OutHLSLCode)
```

AST · строки 2149–2170

```
2151 Цикл — for (uint32 SubstrateCompilationContextIndex = 0; SubstrateCompilationContextIndex < ESubstrateCompilationContext::SCC_MAX; ++SubstrateCompilationContextIndex)
2153   Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[SubstrateCompilationContextIndex];
2154   Если (SubstrateCtx.CodeChunkToSubstrateSharedLocalBasis.Num() > 0)
2156     Обновляет OutHLSLCode операцией += с SubstrateCtx.SubstratePixelNormalInitializerValues
2159 Если (CompilerNew)
2161   Если (bMaterialUsesRootNodeToSubstrateHiddenConversion)
2164     Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t#if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1\n"))
2165     Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\tParameters.SharedLocalBasesFullySimplified = Parameters.SharedLocalBases;\n"))
2166     Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\tParameters.SubstrateTreeFullySimplified = Parameters.SubstrateTree;\n"))
2167     Обновляет OutHLSLCode операцией += с FString::Printf(TEXT("\t#endif\n"))
```

<a id="sym-1338960"></a>

## Substrate::FSubstrateTranslatorData::GenerateMaterialCompilationOutputAndDefines

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2172 · function

```
void Substrate::FSubstrateTranslatorData::GenerateMaterialCompilationOutputAndDefines(bool bOpacityPropertyIsUsed,int32 MaterialExportType,int32 MaterialExportContext,int32 MaterialExportLegacyBlendMode,FString & DescriptionStringCommentForDebug,FSubstrateDefines * OutSubstrateDefines)
```

AST · строки 2172–2368

```
2179 Записывает в bSubstratePremultipliedAlphaOpacityOverridden значение bMaterialIsSubstrate && bOpacityPropertyIsUsed
2181 Объявляет — UMaterial* Material = MaterialInterface ? MaterialInterface->GetMaterial() : nullptr;
2182 Записывает в bDistortionAccountForCoverage значение bSubstrateEnabled && !bMaterialUsesRootNodeToSubstrateHiddenConversion && Material && Material->RefractionCoverageMode == RCM_CoverageAccountedFor
2184 Если (bMaterialIsSubstrate)
2186   Записывает в SubstrateMaterialExportType значение MaterialExportType
2187   Записывает в SubstrateMaterialExportContext значение MaterialExportContext
2188   Записывает в SubstrateMaterialExportLegacyBlendMode значение MaterialExportLegacyBlendMode
2191   Записывает в bSubstrateOptimizedUnlit значение SubstrateCompilationContext[ESubstrateCompilationContext::SCC_Default].bSubstrateMaterialIsUnlitNode
2193   Записывает в bSubstrateRoughnessTracking значение Material && Material->HasSubstrateRoughnessTracking()
2198   Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[ESubstrateCompilationContext::SCC_Default];
2199   Записывает в bSubstrateSinglePath значение SubstrateCtx.SubstrateMaterialComplexity.IsSingle()
2200   Записывает в bSubstrateFastPath значение SubstrateCtx.SubstrateMaterialComplexity.IsSimple()
2201   Записывает в SubstrateClampedClosureCount значение SubstrateCtx.SubstrateMaterialEffectiveClosureCount
2202   Записывает в bSubstrateComplexSpecialPath значение SubstrateCtx.SubstrateMaterialComplexity.IsComplexSpecial()
2205   Объявляет — bool EyeIrisNormalPluggedIn = false;
2206   Объявляет — bool EyeIrisTangentPluggedIn = false;
2208   Объявляет — FString SubstrateMaterialDescription;
2209   Цикл — for (uint32 SubstrateCompilationContextIndex = 0; SubstrateCompilationContextIndex < ESubstrateCompilationContext::SCC_MAX; ++SubstrateCompilationContextIndex)
2211     Объявляет — ESubstrateBsdfFeature MaterialBsdfFeatures = ESubstrateBsdfFeature::None;
2213     Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[SubstrateCompilationContextIndex];
2214     Объявляет — const FSubstrateSimplificationStatus& SubstrateSimplificationStatus = SubstrateCtx.SubstrateSimplificationStatus;
2216     Вызывает check(SubstrateCtx.SubstrateMaterialRootOperator)
2217     Объявляет — uint32 RootMaximumDistanceToLeaves = SubstrateCtx.SubstrateMaterialRootOperator->MaxDistanceFromLeaves;
2220     Записывает в SubstrateCtx.SubstratePixelNormalInitializerValues значение FString::Printf(TEXT("\n\n\n\t// Substrate normal and tangent\n"))
2221     Записывает в SubstrateCtx.FinalUsedSharedLocalBasesCount значение 0
2222     Объявляет — uint8 RequestedSharedLocalBasesCount = 0;
2223     Вызывает SubstrateCtx.SubstrateEvaluateSharedLocalBases(RequestedSharedLocalBasesCount, OutSubstrateDefines, nullptr)
2225     Ветка препроцессора — #if WITH_EDITOR
2229       Объявляет — const uint32 SubstrateBytePerPixel_Platform = Substrate::GetBytePerPixel(GetShaderPlatform());
2230       Объявляет — const uint32 SubstrateClosurePerPixel_Platform = Substrate::GetClosurePerPixel(GetShaderPlatform(), GetCookTargetedMaterialQualityLevel());
2231       Объявляет — FString SubstrateMaterialContextDescription;
2233       Объявляет — auto GetSubstrateCompilationContextName = [](uint32 Index) { switch (Index) { case ESubstrateCompilationContext::SCC_Default: return TEXT("Default"); case ESubstrateCompilationContext::SCC_FullySimplified: return TEXT("FullySimplified"); default: check(false); } return TEXT("ERROR"); };
2246       Объявляет — FString SubstrateCompilationContextName = GetSubstrateCompilationContextName(SubstrateCompilationContextIndex);
2247       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT("\n\n----- SUBSTRATE - %s -----\n"), *SubstrateCompilationContextName)
2248       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT("SubstrateCompilationInfo -\n"))
2249       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT(" - Byte Per Pixel Budget                           %u\n"), SubstrateBytePerPixel_Platform)
2250       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT(" - Closure Per Pixel Budget                        %u\n"), SubstrateClosurePerPixel_Platform)
2251       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT(" - Requested Byte Size before simplification       %u (%d UINT32)\n"), SubstrateSimplificationStatus.OriginalRequestedByteSize, SubstrateSimplificationStatus.OriginalRequestedByteSize / 4)
2252       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT(" - Requested Byte Size after simplification        %u (%d UINT32)\n"), SubstrateCtx.SubstrateMaterialRequestedSizeByte, SubstrateCtx.SubstrateMaterialRequestedSizeByte / 4)
2253       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT(" - Requested Closure Count before simplification   %u\n"), SubstrateSimplificationStatus.OriginalRequestedClosureCount)
2254       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT(" - Requested Closure Count after simplification    %u\n"), SubstrateCtx.SubstrateMaterialClosureCount)
2255       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT(" - Material complexity                             %s\n"), *FSubstrateMaterialComplexity::ToString(SubstrateCtx.SubstrateMaterialComplexity.SubstrateMaterialType(), true /* Upper case */))
2256       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT(" - BSDF Count                                      %i\n"), SubstrateCtx.SubstrateMaterialEffectiveClosureCount)
2257       Если (RequestedSharedLocalBasesCount > SUBSTRATE_MAX_SHAREDLOCALBASES_REGISTERS)
2259         Обновляет SubstrateMaterialDescription операцией += с FString::Printf(TEXT(" - SharedLocalBasesCount                      %i (Requested:%i)\n"), SubstrateCtx.FinalUsedSharedLocalBasesCount, RequestedSharedLocalBasesCount)
2261       Иначе
2263         Обновляет SubstrateMaterialDescription операцией += с FString::Printf(TEXT(" - SharedLocalBasesCount                      %i\n"), SubstrateCtx.FinalUsedSharedLocalBasesCount)
2267       Цикл — for (int32 OpIt = 0; OpIt < SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators.Num(); ++OpIt)
2269         Объявляет — FSubstrateOperator& BSDFOperator = SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[OpIt];
2271         Записывает в EyeIrisNormalPluggedIn значение EyeIrisNormalPluggedIn || BSDFOperator.Has(ESubstrateBsdfFeature::EyeIrisNormalPluggedIn)
2272         Записывает в EyeIrisTangentPluggedIn значение EyeIrisTangentPluggedIn || BSDFOperator.Has(ESubstrateBsdfFeature::EyeIrisTangentPluggedIn)
2274         Если (BSDFOperator.BSDFIndex == INDEX_NONE || BSDFOperator.IsDiscarded())
2276           Переходит к следующей итерации — continue;
2278         Если (BSDFOperator.BSDFRegisteredSharedLocalBasis.NormalCodeChunk == INDEX_NONE && BSDFOperator.BSDFRegisteredSharedLocalBasis.TangentCodeChunk == INDEX_NONE)
2280           Переходит к следующей итерации — continue;
2282         Объявляет — const FSubstrateSharedLocalBasesInfo& SubstrateSharedLocalBasesInfo = SubstrateCtx.SubstrateCompilationInfoGetMatchingSharedLocalBasisInfo(BSDFOperator.BSDFRegisteredSharedLocalBasis);
2284         Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT("     - %s - SharedLocalBasisIndexMacro = %s \n"), *GetSubstrateBSDFName(BSDFOperator.BSDFType), *Substrate::GetSubstrateSharedLocalBasisIndexMacroInner(BSDFOperator.BSDFRegisteredSharedLocalBasis, SubstrateCompilationContextIndex))
2287       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT("----------- SUBSTRATE TREE - %s -----------\n"), *SubstrateCompilationContextName)
2288       Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT("Graph maximum distance to leaves %u\n"), RootMaximumDistanceToLeaves)
2292       Цикл — for (int32 DistanceToLeaves = RootMaximumDistanceToLeaves; DistanceToLeaves >= 0; --DistanceToLeaves)
2294         Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT("----- DistanceFromLeaves = %d -----\n"), DistanceToLeaves)
2295         Перебор — for (auto& It : SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators)
2297           Если (!It.IsDiscarded() && It.MaxDistanceFromLeaves == DistanceToLeaves)
2299             Обновляет SubstrateMaterialContextDescription операцией += с FString::Printf(TEXT("\tIdx=%d Op=%s ParentIdx=%d LeftIndex=%d RightIndex=%d BSDFIdx=%d LayerDepth=%d IsTop=%d IsBot=%d BSDFType=%s SSS=%d MFP=%d F90=%d Rough2=%d Fuzz=%d Aniso=%d Glint=%d SpecularProfile=%d Eye=%d Hair=%d Toon=%d\n GUID=%s\n"), It.Index, GetSubstrateOperatorStr(It.OperatorType), It.ParentIndex, It.LeftIndex, It.RightIndex, It.BSDFIndex, It.LayerDepth, It.bIsTop, It.bIsBottom, *GetSubstrateBSDFName(It.BSDFType), It.Has(ESubstrateBsdfFeature::SSS), It.Has(ESubstrateBsdfFeature::MFPPluggedIn), It.Has(ESubstrateBsdfFeature::EdgeColor), It.Has(ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat), It.Has(ESubstrateBsdfFeature::Fuzz), It.Has(ESubstrateBsdfFeature::Anisotropy), It.Has(ESubstrateBsdfFeature::Glint), It.Has(ESubstrateBsdfFeature::SpecularProfile), It.Has(ESubstrateBsdfFeature::Eye), It.Has(ESubstrateBsdfFeature::Hair), It.Has(ESubstrateBsdfFeature::Toon), *It.MaterialExpressionGuid.ToString())
2316             Обновляет MaterialBsdfFeatures операцией |= с ESubstrateBsdfFeature(It.BSDFFeatures)
2323       Обновляет DescriptionStringCommentForDebug операцией += с TEXT("/*")
2324       Обновляет DescriptionStringCommentForDebug операцией += с SubstrateMaterialContextDescription
2325       Обновляет DescriptionStringCommentForDebug операцией += с TEXT("*/")
2327       Обновляет SubstrateMaterialDescription операцией += с SubstrateMaterialContextDescription
2329       Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialBsdfFeatures значение MaterialBsdfFeatures
2331       Если (SubstrateCompilationContextIndex == ESubstrateCompilationContext::SCC_Default)
2333         Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SharedLocalBasesCount значение SubstrateCtx.FinalUsedSharedLocalBasesCount
2338   Записывает в MaterialCompilationOutput->SubstrateMaterialCompilationOutput.SubstrateMaterialDescription значение SubstrateMaterialDescription
2340   Записывает в bSubstrateLegacyIrisNormal значение EyeIrisNormalPluggedIn
2341   Записывает в bSubstrateLegacyIrisTangent значение EyeIrisTangentPluggedIn
2345 Если (OutSubstrateDefines)
2347   Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("MATERIAL_IS_SUBSTRATE"), bMaterialIsSubstrate ? 1 : 0))
2348   Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("MATERIAL_IS_SUBSTRATEHIDDENCONVERSION"), bMaterialUsesRootNodeToSubstrateHiddenConversion ? 1 : 0))
2349   Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_PREMULTIPLIED_ALPHA_OPACITY_OVERRIDEN"), bSubstratePremultipliedAlphaOpacityOverridden ? 1 : 0))
2350   Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("DISTORTION_ACCOUNT_FOR_COVERAGE"), bDistortionAccountForCoverage ? 1 : 0))
2351   Если (bMaterialIsSubstrate)
2353     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_USES_CONVERSION_FROM_LEGACY"), bSubstrateUsesConversionFromLegacy ? 1 : 0))
2354     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_OPTIMIZED_UNLIT"), bSubstrateOptimizedUnlit ? 1 : 0))
2355     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_MATERIAL_OUTPUT_OPAQUE_ROUGH_REFRACTIONS"), bSubstrateMaterialOutputOpaqueRoughRefractions ? 1 : 0))
2356     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_MATERIAL_EXPORT_TYPE"), SubstrateMaterialExportType))
2357     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_MATERIAL_EXPORT_CONTEXT"), SubstrateMaterialExportContext))
2358     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_MATERIAL_EXPORT_LEGACY_BLEND_MODE"), SubstrateMaterialExportLegacyBlendMode))
2359     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_MATERIAL_ROUGHNESS_TRACKING"), bSubstrateRoughnessTracking ? 1 : 0))
2360     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_LEGACY_IRIS_NORMAL"), bSubstrateLegacyIrisNormal ? 1 : 0))
2361     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_LEGACY_IRIS_TANGENT"), bSubstrateLegacyIrisTangent ? 1 : 0))
2362     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_SINGLEPATH"), bSubstrateSinglePath ? 1 : 0))
2363     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_FASTPATH"), bSubstrateFastPath ? 1 : 0))
2364     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_CLAMPED_CLOSURE_COUNT"), (int32)SubstrateClampedClosureCount))
2365     Вызывает OutSubstrateDefines->Add(TPair<FString, int32>(TEXT("SUBSTRATE_COMPLEXSPECIALPATH"), bSubstrateComplexSpecialPath ? 1 : 0))
```

<a id="sym-1338961"></a>

## Substrate::FSubstrateTranslatorData::GenerateMaterialCompilationOutputAndDefines::__anonbdc022d90c02

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2234 · function

```
Substrate::FSubstrateTranslatorData::GenerateMaterialCompilationOutputAndDefines::__anonbdc022d90c02(uint32 Index)
```

Лямбда AST · строки 2234–2245

```
2233 Захват лямбды — []
2235 Выбор ветви — switch (Index)
2237   Ветка ESubstrateCompilationContext::SCC_Default
2238     Возвращает TEXT("Default")
2239   Ветка ESubstrateCompilationContext::SCC_FullySimplified
2240     Возвращает TEXT("FullySimplified")
2241   Ветка default
2242     Вызывает check(false)
2244 Возвращает TEXT("ERROR")
```

<a id="sym-1338962"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackGetThicknessIndex

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2370 · function

```
int32 Substrate::FSubstrateTranslatorData::SubstrateThicknessStackGetThicknessIndex()
```

AST · строки 2370–2374

```
2372 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2373 Возвращает SubstrateCtx.SubstrateThicknessStack.Top()
```

<a id="sym-1338963"></a>

## Substrate::FSubstrateTranslatorData::SubstrateTreeStackGetPathUniqueId

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2377 · function

```
FGuid Substrate::FSubstrateTranslatorData::SubstrateTreeStackGetPathUniqueId()
```

AST · строки 2377–2381

```
2379 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2380 Возвращает SubstrateCtx.SubstrateNodeIdentifierStack.Top()
```

<a id="sym-1338964"></a>

## Substrate::FSubstrateTranslatorData::SubstrateTreeStackGetParentPathUniqueId

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2383 · function

```
FGuid Substrate::FSubstrateTranslatorData::SubstrateTreeStackGetParentPathUniqueId()
```

AST · строки 2383–2393

```
2385 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2386 Если (SubstrateCtx.SubstrateNodeIdentifierStack.Num() < 2)
2389   Объявляет — FGuid NullParent;
2390   Возвращает NullParent
2392 Возвращает SubstrateCtx.SubstrateNodeIdentifierStack.Last(1)
```

<a id="sym-1338965"></a>

## Substrate::FSubstrateTranslatorData::GetSubstrateTreeOutOfStackDepthOccurred

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2395 · function

```
bool Substrate::FSubstrateTranslatorData::GetSubstrateTreeOutOfStackDepthOccurred()
```

AST · строки 2395–2399

```
2397 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2398 Возвращает SubstrateCtx.bSubstrateTreeOutOfStackDepthOccurred
```

<a id="sym-1338966"></a>

## Substrate::FSubstrateTranslatorData::SubstrateCompilationRegisterOperator

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2401 · function

```
FSubstrateOperator & Substrate::FSubstrateTranslatorData::SubstrateCompilationRegisterOperator(int32 OperatorType,FGuid SubstrateExpressionGuid,FGuid ChildMaterialExpressionGuid,UMaterialExpression * Parent,FGuid SubstrateParentExpressionGuid,bool bUseParameterBlending)
```

Границы Ctags · строки 2401–2455

```
2403 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2405 Если (OperatorType == SUBSTRATE_OPERATOR_BSDF_LEGACY)
2408   Записывает в bSubstrateUsesConversionFromLegacy значение true
2409   Записывает в OperatorType значение SUBSTRATE_OPERATOR_BSDF
2412 Объявляет — static FSubstrateOperator DefaultOperatorOnError = FSubstrateOperator();
2414 Если (SubstrateCtx.SubstrateMaterialExpressionToOperatorIndex.Find(SubstrateExpressionGuid))
2417   Вызывает Errorf(FString::Printf(TEXT("Material %s: It is not possible to uses a Substrate BSDF (or any ouput of type SubstrateData) multiple times within a Substrate material topology with the same graph path GUID (asset: %s).\r\n"), *GetAssetName(), *GetAssetPath()))
2418   Возвращает DefaultOperatorOnError
2421 Объявляет — const uint32 NewOperatorIndex = SubstrateCtx.SubstrateMaterialExpressionToOperatorIndex.Num();
2422 Если (NewOperatorIndex >= SUBSTRATE_MAX_COMPILER_REGISTERED_OPERATOR_COUNT)
2424   Вызывает Errorf(FString::Printf(TEXT("Material %s have too many Substrate Operators: the compiler is failing (asset: %s).\r\n"), *GetAssetName(), *GetAssetPath()))
2425   Возвращает DefaultOperatorOnError
2428 Объявляет — int32* ParentOperatorIndex = SubstrateCtx.SubstrateMaterialExpressionToOperatorIndex.Find(SubstrateParentExpressionGuid);
2429 Если (Parent != nullptr && ParentOperatorIndex == nullptr)
2431   Вызывает Errorf(FString::Printf(TEXT("Material %s tries to register unknown operator parents (asset: %s).\r\n"), *GetAssetName(), *GetAssetPath()))
2432   Возвращает DefaultOperatorOnError
2435 Вызывает SubstrateCtx.SubstrateMaterialExpressionToOperatorIndex.Add(SubstrateExpressionGuid, NewOperatorIndex)
2437 Объявляет — FSubstrateOperator& NewOperator = SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators.AddDefaulted_GetRef();
2439 Записывает в NewOperator.OperatorType значение OperatorType
2440 Записывает в NewOperator.bNodeRequestParameterBlending значение bUseParameterBlending
2441 Записывает в NewOperator.Index значение NewOperatorIndex
2442 Записывает в NewOperator.ParentIndex значение ParentOperatorIndex != nullptr ? *ParentOperatorIndex : INDEX_NONE
2443 Записывает в NewOperator.LeftIndex значение INDEX_NONE
2444 Записывает в NewOperator.RightIndex значение INDEX_NONE
2446 Записывает в NewOperator.BSDFIndex значение INDEX_NONE
2447 Записывает в NewOperator.SubUsage значение SUBSTRATE_OPERATOR_SUBUSAGE_NONE
2449 Записывает в NewOperator.MaxDistanceFromLeaves значение 0
2450 Записывает в NewOperator.bIsBottom значение false
2451 Записывает в NewOperator.bIsTop значение false
2452 Записывает в NewOperator.MaterialExpressionGuid значение ChildMaterialExpressionGuid
2454 Возвращает NewOperator
```

<a id="sym-1338967"></a>

## Substrate::FSubstrateTranslatorData::SubstrateGetDefaultBSDFOperator

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2457 · function

```
FSubstrateOperator & Substrate::FSubstrateTranslatorData::SubstrateGetDefaultBSDFOperator(FGuid MaterialExpressionGuid,UMaterialExpression * Parent)
```

Границы Ctags · строки 2457–2477

```
2459 Объявляет — FSubstrateRegisteredSharedLocalBasis NewRegisteredSharedLocalBasis;
2460 Если (CompilerLegacy)
2462   Объявляет — int32 NormalCodeChunk = CompilerLegacy->VertexNormal();
2463   Объявляет — const int32 NullTangentCodeChunk = INDEX_NONE;
2464   Записывает в NewRegisteredSharedLocalBasis значение SubstrateCompilationInfoCreateSharedLocalBasis(CompilerLegacy, NormalCodeChunk, NullTangentCodeChunk)
2466 Иначе
2468   Вызывает check(false)
2471 Объявляет — FSubstrateOperator& SlabOperator = SubstrateCompilationRegisterOperator(SUBSTRATE_OPERATOR_BSDF, SubstrateTreeStackGetPathUniqueId(), MaterialExpressionGuid, Parent, SubstrateTreeStackGetParentPathUniqueId());
2472 Записывает в SlabOperator.BSDFRegisteredSharedLocalBasis значение NewRegisteredSharedLocalBasis
2473 Записывает в SlabOperator.BSDFType значение SUBSTRATE_BSDF_TYPE_SLAB
2474 Записывает в SlabOperator.ThicknessIndex значение SubstrateThicknessStackGetThicknessIndex()
2476 Возвращает SlabOperator
```

<a id="sym-1338968"></a>

## Substrate::FSubstrateTranslatorData::SubstrateCompilationGetOperator

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2479 · function

```
FSubstrateOperator & Substrate::FSubstrateTranslatorData::SubstrateCompilationGetOperator(FGuid SubstrateExpressionGuid)
```

Границы Ctags · строки 2479–2489

```
2481 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2482 Объявляет — auto* OperatorIndex = SubstrateCtx.SubstrateMaterialExpressionToOperatorIndex.Find(SubstrateExpressionGuid);
2483 Если (!(OperatorIndex && *OperatorIndex >= 0 && *OperatorIndex < SUBSTRATE_MAX_COMPILER_REGISTERED_OPERATOR_COUNT))
2485   Объявляет — static FSubstrateOperator DefaultOperatorOnError = FSubstrateOperator();
2486   Возвращает DefaultOperatorOnError
2487 Операция — ;
2488 Возвращает SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[*OperatorIndex]
```

<a id="sym-1338969"></a>

## Substrate::FSubstrateTranslatorData::SubstrateCompilationGetOperatorFromIndex

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2491 · function

```
FSubstrateOperator * Substrate::FSubstrateTranslatorData::SubstrateCompilationGetOperatorFromIndex(int32 OperatorIndex)
```

AST · строки 2491–2501

```
2493 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2494 Объявляет — int32 OperatorCount = SubstrateCtx.SubstrateMaterialExpressionToOperatorIndex.Num();
2495 Если (OperatorIndex < 0 || OperatorIndex >= OperatorCount)
2497   Вызывает Errorf(FString::Printf(TEXT("SubstrateCompilationGetOperatorFromIndex - OperatorIndex out of range %s (asset: %s).\r\n"), *GetAssetName(), *GetAssetPath()))
2498   Возвращает nullptr
2499 Операция — ;
2500 Возвращает &SubstrateCtx.SubstrateMaterialExpressionRegisteredOperators[OperatorIndex]
```

<a id="sym-1338970"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPush

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2503 · function

```
int32 Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPush(UMaterialExpression * Expression,FScalarMaterialInput * Input)
```

AST · строки 2503–2517

```
2506 Если (Input && !Input->UseConstant)
2508   Возвращает SubstrateThicknessStackPush(Expression, (FExpressionInput*)Input)
2511 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2512 Объявляет — int32 Index = SubstrateCtx.SubstrateThicknessIndexToExpressionInput.Num();
2513 Объявляет — FSubstrateTranslatorDataInterface::FSubstrateThicknessExpression& Entry = SubstrateCtx.SubstrateThicknessIndexToExpressionInput.AddDefaulted_GetRef();
2514 Записывает в Entry.MaterialInput значение Input
2515 Вызывает SubstrateCtx.SubstrateThicknessStack.Push(Index)
2516 Возвращает Index
```

<a id="sym-1338971"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPush

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2519 · function

```
int32 Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPush(UMaterialExpression * Expression,FExpressionInput * Input)
```

AST · строки 2519–2527

```
2521 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2522 Объявляет — int32 Index = SubstrateCtx.SubstrateThicknessIndexToExpressionInput.Num();
2523 Объявляет — FSubstrateTranslatorDataInterface::FSubstrateThicknessExpression& Entry = SubstrateCtx.SubstrateThicknessIndexToExpressionInput.AddDefaulted_GetRef();
2524 Записывает в Entry.ExpressionInput значение Input
2525 Вызывает SubstrateCtx.SubstrateThicknessStack.Push(Index)
2526 Возвращает Index
```

<a id="sym-1338972"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPop

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2529 · function

```
void Substrate::FSubstrateTranslatorData::SubstrateThicknessStackPop()
```

AST · строки 2529–2534

```
2531 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2532 Вызывает check(SubstrateCtx.SubstrateThicknessStack.Num() >= 1)
2533 Вызывает SubstrateCtx.SubstrateThicknessStack.Pop()
```

<a id="sym-1338973"></a>

## Substrate::FSubstrateTranslatorData::SubstrateThicknessStackGetExpression

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2536 · function

```
FSubstrateTranslatorDataInterface::FSubstrateThicknessExpression * Substrate::FSubstrateTranslatorData::SubstrateThicknessStackGetExpression(int32 Index)
```

AST · строки 2536–2549

```
2538 Объявляет — FSubstrateTranslatorDataInterface::FSubstrateThicknessExpression* ThicknessExpression = nullptr;
2539 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2540 Если (Index == INDEX_NONE || Index >= SubstrateCtx.SubstrateThicknessIndexToExpressionInput.Num())
2542   Вызывает Errorf(*FString::Printf(TEXT(" SubstrateThichkness: %i could not be found)"), Index))
2544 Иначе
2546   Записывает в ThicknessExpression значение &SubstrateCtx.SubstrateThicknessIndexToExpressionInput[Index]
2548 Возвращает ThicknessExpression
```

<a id="sym-1338974"></a>

## Substrate::FSubstrateTranslatorData::SubstrateTreeStackPush

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2551 · function

```
FGuid Substrate::FSubstrateTranslatorData::SubstrateTreeStackPush(UMaterialExpression * Expression,uint32 InputIndex)
```

AST · строки 2551–2580

```
2553 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2556 Объявляет — uint32 IntputHashBuffer[9];
2557 Объявляет — FGuid PreviousNodeGuid = SubstrateTreeStackGetPathUniqueId();
2558 Объявляет — FGuid NodeGuid = Expression->MaterialExpressionGuid;
2559 Записывает в IntputHashBuffer[0] значение PreviousNodeGuid.A
2560 Записывает в IntputHashBuffer[1] значение PreviousNodeGuid.B
2561 Записывает в IntputHashBuffer[2] значение PreviousNodeGuid.C
2562 Записывает в IntputHashBuffer[3] значение PreviousNodeGuid.D
2563 Записывает в IntputHashBuffer[4] значение InputIndex
2564 Записывает в IntputHashBuffer[5] значение NodeGuid.A
2565 Записывает в IntputHashBuffer[6] значение NodeGuid.B
2566 Записывает в IntputHashBuffer[7] значение NodeGuid.C
2567 Записывает в IntputHashBuffer[8] значение NodeGuid.D
2569 Объявляет — uint32 OutputHashBuffer[]{ 0, 0, 0, 0 };
2570 Объявляет — FMD5 IdentifierStringHash;
2571 Вызывает IdentifierStringHash.Update((uint8*)IntputHashBuffer, sizeof(IntputHashBuffer))
2572 Вызывает IdentifierStringHash.Final((uint8*)&OutputHashBuffer)
2574 Вызывает SubstrateCtx.SubstrateNodeIdentifierStack.Push(FGuid(OutputHashBuffer[0], OutputHashBuffer[1], OutputHashBuffer[2], OutputHashBuffer[3]))
2576 Записывает в SubstrateCtx.bSubstrateTreeOutOfStackDepthOccurred значение SubstrateCtx.bSubstrateTreeOutOfStackDepthOccurred || (SubstrateCtx.SubstrateNodeIdentifierStack.Num() > SUBSTRATE_TREE_MAX_DEPTH)
2579 Возвращает SubstrateCtx.SubstrateNodeIdentifierStack.Top()
```

<a id="sym-1338975"></a>

## Substrate::FSubstrateTranslatorData::SubstrateTreeStackPop

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2582 · function

```
void Substrate::FSubstrateTranslatorData::SubstrateTreeStackPop()
```

AST · строки 2582–2587

```
2584 Объявляет — FSubstrateCompilationContext& SubstrateCtx = SubstrateCompilationContext[CurrentSubstrateCompilationContext];
2585 Вызывает check(SubstrateCtx.SubstrateNodeIdentifierStack.Num() >= 2)
2586 Вызывает SubstrateCtx.SubstrateNodeIdentifierStack.Pop()
```

<a id="sym-1338976"></a>

## Substrate::FSubstrateTranslatorData::GetCompilerLegacy

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2589 · function

```
class:FMaterialCompiler * Substrate::FSubstrateTranslatorData::GetCompilerLegacy()
```

AST · строки 2589–2592

```
2591 Возвращает CompilerLegacy
```

<a id="sym-1338977"></a>

## Substrate::FSubstrateTranslatorData::GetCompilerNew

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2594 · function

```
class:MIR::FEmitter * Substrate::FSubstrateTranslatorData::GetCompilerNew()
```

AST · строки 2594–2597

```
2596 Возвращает CompilerNew
```

<a id="sym-1338978"></a>

## Substrate::FSubstrateTranslatorData::PushFunction

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2599 · function

```
void Substrate::FSubstrateTranslatorData::PushFunction(class FMaterialFunctionCompileState * FunctionState)
```

AST · строки 2599–2605

```
2601 Если (CompilerLegacy)
2603   Вызывает CompilerLegacy->PushFunction(FunctionState)
```

<a id="sym-1338979"></a>

## Substrate::FSubstrateTranslatorData::PopFunction

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.cpp, строка 2607 · function

```
void Substrate::FSubstrateTranslatorData::PopFunction()
```

AST · строки 2607–2613

```
2609 Если (CompilerLegacy)
2611   Вызывает CompilerLegacy->PopFunction()
```

<a id="sym-1338980"></a>

## Substrate::GetParametersSharedLocalBasesName

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 41 · prototype

```
FString Substrate::GetParametersSharedLocalBasesName(ESubstrateCompilationContext CompilationContextIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338928)

<a id="sym-1338981"></a>

## Substrate::GetParametersSubstrateTreeName

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 42 · prototype

```
FString Substrate::GetParametersSubstrateTreeName(ESubstrateCompilationContext CompilationContextIndex)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338929)

<a id="sym-1338982"></a>

## Substrate::GetSubstrateSharedLocalBasisIndexMacroInner

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 43 · prototype

```
FString Substrate::GetSubstrateSharedLocalBasisIndexMacroInner(const FSubstrateRegisteredSharedLocalBasis & SharedLocalBasis,uint32 Mode)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338930)

<a id="sym-1338983"></a>

## Substrate::GetSubstrateOperatorStr

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 44 · prototype

```
const TCHAR * Substrate::GetSubstrateOperatorStr(int32 OperatorType)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338931)

<a id="sym-1338984"></a>

## Substrate::FSubstrateSimplificationStatus::FOperatorToSimplify::operator !=

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 71 · function

```
bool Substrate::FSubstrateSimplificationStatus::FOperatorToSimplify::operator !=(FOperatorToSimplify B) const
```

Результат определяет оператор != для левого операнда PackedData и правого операнда B.PackedData.

AST · строки 71–74

```
73 Возвращает PackedData != B.PackedData
```

<a id="sym-1338985"></a>

## Substrate::FSubstrateSimplificationStatus::FOperatorToSimplify::operator <

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 76 · function

```
bool Substrate::FSubstrateSimplificationStatus::FOperatorToSimplify::operator <(FOperatorToSimplify B) const
```

Результат определяет оператор < для левого операнда PackedData и правого операнда B.PackedData.

AST · строки 76–79

```
78 Возвращает PackedData < B.PackedData
```

<a id="sym-1338986"></a>

## Substrate::FSubstrateCompilationContext::FSubstrateCompilationContext

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 102 · prototype

```
Substrate::FSubstrateCompilationContext::FSubstrateCompilationContext()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338933)

<a id="sym-1338987"></a>

## Substrate::FSubstrateCompilationContext::FSubstrateCompilationContext

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 104 · prototype

```
Substrate::FSubstrateCompilationContext::FSubstrateCompilationContext(ESubstrateCompilationContext InCompilationContext)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338934)

<a id="sym-1338988"></a>

## Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 152 · prototype

```
bool Substrate::FSubstrateCompilationContext::SubstrateGenerateDerivedMaterialOperatorData(FSubstrateTranslatorData & TranslatorData)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338936)

<a id="sym-1338989"></a>

## Substrate::FSubstrateCompilationContext::SubstrateEvaluateSharedLocalBases

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 154 · prototype

```
void Substrate::FSubstrateCompilationContext::SubstrateEvaluateSharedLocalBases(uint8 & RequestedSharedLocalBasesCount,FSubstrateDefines * OutSubstrateDefines,MIR::FEmitter * Em=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338932)

<a id="sym-1338990"></a>

## Substrate::FSubstrateCompilationContext::SubstrateCompilationInfoGetMatchingSharedLocalBasisInfo

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 156 · prototype

```
FSubstrateSharedLocalBasesInfo Substrate::FSubstrateCompilationContext::SubstrateCompilationInfoGetMatchingSharedLocalBasisInfo(const FSubstrateRegisteredSharedLocalBasis & SearchedSharedLocalBasis)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338946)

<a id="sym-1338991"></a>

## Substrate::FSubstrateCompilationContext::Initialise

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 159 · prototype

```
void Substrate::FSubstrateCompilationContext::Initialise()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338935)

<a id="sym-1338992"></a>

## Substrate::FSubstrateTranslatorData::FSubstrateTranslatorData

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 242 · prototype

```
Substrate::FSubstrateTranslatorData::FSubstrateTranslatorData()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338947)

<a id="sym-1338993"></a>

## Substrate::FSubstrateTranslatorData::~FSubstrateTranslatorData

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 243 · prototype

```
Substrate::FSubstrateTranslatorData::~FSubstrateTranslatorData()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338948)

<a id="sym-1338994"></a>

## Substrate::FSubstrateTranslatorData::Initialize

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 245 · prototype

```
void Substrate::FSubstrateTranslatorData::Initialize(UMaterialInterface * MaterialInterface,FMaterialCompilationOutput & MaterialCompilationOutput,FMaterialCompiler * CompilerLegacy=nullptr,MIR::FEmitter * CompilerNew=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338949)

<a id="sym-1338995"></a>

## Substrate::FSubstrateTranslatorData::GetShaderPlatform

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 247 · prototype

```
EShaderPlatform Substrate::FSubstrateTranslatorData::GetShaderPlatform()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338951)

<a id="sym-1338996"></a>

## Substrate::FSubstrateTranslatorData::GetMaterialInterface

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 249 · function

```
UMaterialInterface * Substrate::FSubstrateTranslatorData::GetMaterialInterface()
```

AST · строки 249–249

```
249 Возвращает MaterialInterface
```

<a id="sym-1338997"></a>

## Substrate::FSubstrateTranslatorData::GetMaterialCompilationOutput

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 250 · function

```
FMaterialCompilationOutput & Substrate::FSubstrateTranslatorData::GetMaterialCompilationOutput()
```

Границы Ctags · строки 250–250

```
250 Возвращает *MaterialCompilationOutput
```

<a id="sym-1338998"></a>

## Substrate::FSubstrateTranslatorData::ProcessSubstrateTreeAndTopology

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 252 · prototype

```
void Substrate::FSubstrateTranslatorData::ProcessSubstrateTreeAndTopology(struct FMaterialShadingModelField & MaterialShadingModels,UMaterialExpression * ExpressionToPreview,bool & bDoClearFunctionStack)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338953)

<a id="sym-1338999"></a>

## Substrate::FSubstrateTranslatorData::GenerateSubstrateTreeHLSLCode

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 257 · prototype

```
bool Substrate::FSubstrateTranslatorData::GenerateSubstrateTreeHLSLCode(bool bSubstrateFrontMaterialProvided)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338954)

<a id="sym-1339000"></a>

## Substrate::FSubstrateTranslatorData::GeneratePixelMemberDeclarationHLSLCode

Source/Runtime/Engine/Private/Materials/SubstrateTranslatorCommon.h, строка 259 · prototype

```
void Substrate::FSubstrateTranslatorData::GeneratePixelMemberDeclarationHLSLCode(FString & OutHLSLCode,const FString & FrontMaterialSubstrateDataHLSLType)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338957)

