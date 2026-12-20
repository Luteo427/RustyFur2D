# Записи 1337001–1338000

[По модулям](README.md) · [Предыдущий том](symbols-1337.md) · [Следующий том](symbols-1339.md)

<a id="sym-1337001"></a>

## UMaterialInstance::GetDependencies

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1843 · function

```
void UMaterialInstance::GetDependencies(TSet<UMaterialInterface * > & Dependencies)
```

AST · строки 1843–1857

```
1845 Если (GetReentrantFlag())
1847   Завершает вызов без значения
1850 Вызывает Dependencies.Add(this)
1852 Если (Parent)
1854   Объявляет — FMICReentranceGuard Guard(this);
1855   Вызывает Parent->GetDependencies(Dependencies)
```

<a id="sym-1337002"></a>

## UMaterialInstance::IsDependent

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1859 · function

```
bool UMaterialInstance::IsDependent(UMaterialInterface * TestDependency)
```

AST · строки 1859–1879

```
1861 Если (TestDependency == this)
1863   Возвращает true
1865 Иначе
1865   Если (Parent)
1867     Если (GetReentrantFlag())
1869       Возвращает true
1872     Объявляет — FMICReentranceGuard Guard(this);
1873     Возвращает Parent->IsDependent(TestDependency)
1875   Иначе
1877     Возвращает false
```

<a id="sym-1337003"></a>

## UMaterialInstance::IsDependent_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1881 · function

```
bool UMaterialInstance::IsDependent_Concurrent(UMaterialInterface * TestDependency,TMicRecursionGuard RecursionGuard)
```

AST · строки 1881–1901

```
1883 Если (TestDependency == this)
1885   Возвращает true
1887 Иначе
1887   Если (Parent)
1889     Если (RecursionGuard.Contains(this))
1891       Возвращает true
1894     Вызывает RecursionGuard.Set(this)
1895     Возвращает Parent->IsDependent_Concurrent(TestDependency, RecursionGuard)
1897   Иначе
1899     Возвращает false
```

<a id="sym-1337004"></a>

## UMaterialInstanceDynamic::CopyScalarAndVectorParameters

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1904 · function

```
void UMaterialInstanceDynamic::CopyScalarAndVectorParameters(const UMaterialInterface & SourceMaterialToCopyFrom,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 1904–1907

```
1906 Возвращает CopyScalarAndVectorParameters(SourceMaterialToCopyFrom, GetFeatureLevelShaderPlatform_Checked(FeatureLevel))
```

<a id="sym-1337005"></a>

## UMaterialInstanceDynamic::CopyScalarAndVectorParameters

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1909 · function

```
void UMaterialInstanceDynamic::CopyScalarAndVectorParameters(const UMaterialInterface & SourceMaterialToCopyFrom,EShaderPlatform ShaderPlatform)
```

AST · строки 1909–1960

```
1911 Вызывает check(IsInGameThread())
1915 Объявляет — FMaterialResource* MaterialResource = GetMaterialResource(ShaderPlatform);
1917 Если (MaterialResource)
1920   Вызывает ClearParameterValuesInternal(EMaterialInstanceClearParameterFlag::Numeric)
1922   Объявляет — TArrayView<const FMaterialNumericParameterInfo> Array = MaterialResource->GetUniformNumericParameterExpressions();
1923   Цикл — for (int32 i = 0, Count = Array.Num(); i < Count; ++i)
1925     Объявляет — const FMaterialNumericParameterInfo& Parameter = Array[i];
1927     Объявляет — const UMaterialInterface* CheckMaterial = &SourceMaterialToCopyFrom;
1928     Объявляет — FMaterialParameterMetadata ParameterValue;
1929     Объявляет — bool bFoundValue = false;
1930     Цикл с условием — while (CheckMaterial)
1932       Объявляет — const UMaterialInstance* CheckMaterialInstance = Cast<UMaterialInstance>(CheckMaterial);
1933       Если (CheckMaterialInstance)
1935         Если (CheckMaterialInstance->GetParameterOverrideValue(Parameter.ParameterType, Parameter.ParameterInfo, ParameterValue))
1937           Записывает в bFoundValue значение true
1938           Выходит из ближайшего цикла или switch — break;
1940         Записывает в CheckMaterial значение CheckMaterialInstance->Parent
1942       Иначе
1944         Выходит из ближайшего цикла или switch — break;
1948     Если (!bFoundValue)
1950       Объявляет — const UE::Shader::FValue DefaultValue = MaterialResource->GetUniformExpressions().GetDefaultParameterValue(Parameter.ParameterType, Parameter.DefaultValueOffset);
1951       Записывает в ParameterValue.Value значение FMaterialParameterValue(Parameter.ParameterType, DefaultValue)
1954     Вызывает AddParameterValueInternal(FMaterialParameterInfo(Parameter.ParameterInfo), ParameterValue)
1958   Вызывает InitResources()
```

<a id="sym-1337006"></a>

## UMaterialInstanceDynamic::SetNaniteOverride

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1962 · function

```
void UMaterialInstanceDynamic::SetNaniteOverride(UMaterialInterface * InMaterial)
```

Передаёт управление NaniteOverrideMaterial.SetOverrideMaterial с аргументами InMaterial, true. Сам вызов записан как отдельная инструкция.

AST · строки 1962–1965

```
1964 Вызывает NaniteOverrideMaterial.SetOverrideMaterial(InMaterial, true)
```

<a id="sym-1337007"></a>

## UMaterialInstanceDynamic::GetOpacityMaskClipValue

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1967 · function

```
float UMaterialInstanceDynamic::GetOpacityMaskClipValue() const
```

AST · строки 1967–1970

```
1969 Возвращает Parent ? Parent->GetOpacityMaskClipValue() : 0.0f
```

<a id="sym-1337008"></a>

## UMaterialInstanceDynamic::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1972 · function

```
bool UMaterialInstanceDynamic::GetCastDynamicShadowAsMasked() const
```

AST · строки 1972–1975

```
1974 Возвращает Parent ? Parent->GetCastDynamicShadowAsMasked() : false
```

<a id="sym-1337009"></a>

## UMaterialInstanceDynamic::GetBlendMode

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1977 · function

```
EBlendMode UMaterialInstanceDynamic::GetBlendMode() const
```

AST · строки 1977–1980

```
1979 Возвращает Parent ? Parent->GetBlendMode() : BLEND_Opaque
```

<a id="sym-1337010"></a>

## UMaterialInstanceDynamic::IsTwoSided

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1982 · function

```
bool UMaterialInstanceDynamic::IsTwoSided() const
```

AST · строки 1982–1985

```
1984 Возвращает Parent ? Parent->IsTwoSided() : false
```

<a id="sym-1337011"></a>

## UMaterialInstanceDynamic::IsThinSurface

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1987 · function

```
bool UMaterialInstanceDynamic::IsThinSurface() const
```

AST · строки 1987–1990

```
1989 Возвращает Parent ? Parent->IsThinSurface() : false
```

<a id="sym-1337012"></a>

## UMaterialInstanceDynamic::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1992 · function

```
bool UMaterialInstanceDynamic::IsTranslucencyWritingVelocity() const
```

AST · строки 1992–1995

```
1994 Возвращает Parent ? Parent->IsTranslucencyWritingVelocity() : false
```

<a id="sym-1337013"></a>

## UMaterialInstanceDynamic::IsDitheredLODTransition

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 1997 · function

```
bool UMaterialInstanceDynamic::IsDitheredLODTransition() const
```

AST · строки 1997–2000

```
1999 Возвращает Parent ? Parent->IsDitheredLODTransition() : false
```

<a id="sym-1337014"></a>

## UMaterialInstanceDynamic::IsMasked

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2002 · function

```
bool UMaterialInstanceDynamic::IsMasked() const
```

AST · строки 2002–2005

```
2004 Возвращает Parent ? Parent->IsMasked() : false
```

<a id="sym-1337015"></a>

## UMaterialInstanceDynamic::GetUsageFlags

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2007 · function

```
uint32 UMaterialInstanceDynamic::GetUsageFlags() const
```

AST · строки 2007–2010

```
2009 Возвращает Parent ? Parent->GetUsageFlags() : 0
```

<a id="sym-1337016"></a>

## UMaterialInstanceDynamic::GetUsageByFlag

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2012 · function

```
bool UMaterialInstanceDynamic::GetUsageByFlag(EMaterialUsage Usage) const
```

AST · строки 2012–2015

```
2014 Возвращает Parent ? Parent->GetUsageByFlag(Usage) : false
```

<a id="sym-1337017"></a>

## UMaterialInstanceDynamic::SetMaterialUsage

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2017 · function

```
bool UMaterialInstanceDynamic::SetMaterialUsage(EMaterialUsage Usage)
```

AST · строки 2017–2020

```
2019 Возвращает Parent ? Parent->SetMaterialUsage(Usage) : false
```

<a id="sym-1337018"></a>

## UMaterialInstanceDynamic::GetDisplacementScaling

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2022 · function

```
FDisplacementScaling UMaterialInstanceDynamic::GetDisplacementScaling() const
```

AST · строки 2022–2025

```
2024 Возвращает Parent ? Parent->GetDisplacementScaling() : FDisplacementScaling()
```

<a id="sym-1337019"></a>

## UMaterialInstanceDynamic::IsDisplacementFadeEnabled

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2027 · function

```
bool UMaterialInstanceDynamic::IsDisplacementFadeEnabled() const
```

AST · строки 2027–2030

```
2029 Возвращает Parent ? Parent->IsDisplacementFadeEnabled() : false
```

<a id="sym-1337020"></a>

## UMaterialInstanceDynamic::GetDisplacementFadeRange

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2032 · function

```
FDisplacementFadeRange UMaterialInstanceDynamic::GetDisplacementFadeRange() const
```

AST · строки 2032–2035

```
2034 Возвращает Parent ? Parent->GetDisplacementFadeRange() : FDisplacementFadeRange()
```

<a id="sym-1337021"></a>

## UMaterialInstanceDynamic::GetMaxWorldPositionOffsetDisplacement

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2037 · function

```
float UMaterialInstanceDynamic::GetMaxWorldPositionOffsetDisplacement() const
```

AST · строки 2037–2040

```
2039 Возвращает Parent ? Parent->GetMaxWorldPositionOffsetDisplacement() : 0.0f
```

<a id="sym-1337022"></a>

## UMaterialInstanceDynamic::HasPixelAnimation

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2042 · function

```
bool UMaterialInstanceDynamic::HasPixelAnimation() const
```

AST · строки 2042–2045

```
2044 Возвращает Parent ? Parent->HasPixelAnimation() : false
```

<a id="sym-1337023"></a>

## UMaterialInstanceDynamic::GetShadingModels

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2047 · function

```
FMaterialShadingModelField UMaterialInstanceDynamic::GetShadingModels() const
```

AST · строки 2047–2050

```
2049 Возвращает Parent ? Parent->GetShadingModels() : MSM_DefaultLit
```

<a id="sym-1337024"></a>

## UMaterialInstanceDynamic::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2052 · function

```
bool UMaterialInstanceDynamic::IsShadingModelFromMaterialExpression() const
```

AST · строки 2052–2055

```
2054 Возвращает Parent ? Parent->IsShadingModelFromMaterialExpression() : false
```

<a id="sym-1337025"></a>

## UMaterialInstance::CopyMaterialInstanceParameters

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2057 · function

```
void UMaterialInstance::CopyMaterialInstanceParameters(UMaterialInterface * Source)
```

AST · строки 2057–2096

```
2059 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
2060 Вызывает SCOPE_CYCLE_COUNTER(STAT_MaterialInstance_CopyMatInstParams)
2062 Если ((Source != nullptr) && (Source != this))
2065   Вызывает ClearParameterValuesInternal()
2068   Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
2069   Объявляет — TArray<FGuid> Guids;
2071   Цикл — for (int32 ParameterTypeIndex = 0; ParameterTypeIndex < NumMaterialParameterTypes; ++ParameterTypeIndex)
2073     Объявляет — const EMaterialParameterType ParameterType = (EMaterialParameterType)ParameterTypeIndex;
2074     Если (!IsStaticMaterialParameter(ParameterType))
2076       Вызывает GetAllParameterInfoOfType(ParameterType, OutParameterInfo, Guids)
2077       Вызывает ReserveParameterValuesInternal(ParameterType, OutParameterInfo.Num())
2078       Перебор — for (const FMaterialParameterInfo& ParameterInfo : OutParameterInfo)
2080         Объявляет — FMaterialParameterMetadata SourceValue;
2081         Если (Source->GetParameterValue(ParameterType, ParameterInfo, SourceValue))
2083           Вызывает AddParameterValueInternal(ParameterInfo, SourceValue, EMaterialSetParameterValueFlags::SetCurveAtlas)
2090   Вызывает InitResources()
2092   Ветка препроцессора — #if WITH_EDITOR
2093     Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
```

<a id="sym-1337026"></a>

## UMaterialInstance::GetMaterialResource

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2098 · function

```
FMaterialResource * UMaterialInstance::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 2098–2111

```
2100 Если (bHasStaticPermutationResource)
2102   Если (QualityLevel == EMaterialQualityLevel::Num)
2104     Записывает в QualityLevel значение GetCachedScalabilityCVars().MaterialQualityLevel
2106   Возвращает FindMaterialResource(StaticPermutationMaterialResources, InShaderPlatform, QualityLevel, true)
2110 Возвращает Parent ? Parent->GetMaterialResource(InShaderPlatform, QualityLevel) : nullptr
```

<a id="sym-1337027"></a>

## UMaterialInstance::HasVertexInterpolator

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2113 · function

```
bool UMaterialInstance::HasVertexInterpolator() const
```

AST · строки 2113–2116

```
2115 Возвращает Parent ? Parent->HasVertexInterpolator() : false
```

<a id="sym-1337028"></a>

## UMaterialInstance::HasCustomizedUVs

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2118 · function

```
bool UMaterialInstance::HasCustomizedUVs() const
```

AST · строки 2118–2121

```
2120 Возвращает Parent ? Parent->HasCustomizedUVs() : false
```

<a id="sym-1337029"></a>

## UMaterialInstance::WritesToRuntimeVirtualTexture

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2123 · function

```
bool UMaterialInstance::WritesToRuntimeVirtualTexture() const
```

AST · строки 2123–2126

```
2125 Возвращает Parent ? Parent->WritesToRuntimeVirtualTexture() : false
```

<a id="sym-1337030"></a>

## UMaterialInstance::HasMeshPaintTexture

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2128 · function

```
bool UMaterialInstance::HasMeshPaintTexture() const
```

AST · строки 2128–2131

```
2130 Возвращает Parent ? Parent->HasMeshPaintTexture() : false
```

<a id="sym-1337031"></a>

## UMaterialInstance::HasCustomPrimitiveData

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2133 · function

```
bool UMaterialInstance::HasCustomPrimitiveData() const
```

AST · строки 2133–2136

```
2135 Возвращает Parent ? Parent->HasCustomPrimitiveData() : false
```

<a id="sym-1337032"></a>

## UMaterialInstance::GetMaterialResource

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2138 · function

```
const FMaterialResource * UMaterialInstance::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel) const
```

AST · строки 2138–2141

```
2140 Возвращает const_cast<UMaterialInstance*>(this)->GetMaterialResource(InShaderPlatform, QualityLevel)
```

<a id="sym-1337033"></a>

## UMaterialInstance::GetRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2143 · function

```
FMaterialRenderProxy * UMaterialInstance::GetRenderProxy() const
```

Возвращает результат GetInstanceRenderProxy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2143–2146

```
2145 Возвращает GetInstanceRenderProxy()
```

<a id="sym-1337034"></a>

## UMaterialInstance::GetPhysicalMaterial

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2148 · function

```
UPhysicalMaterial * UMaterialInstance::GetPhysicalMaterial() const
```

AST · строки 2148–2180

```
2150 Если (GetReentrantFlag())
2152   Возвращает UMaterial::GetDefaultMaterial(MD_Surface)->GetPhysicalMaterial()
2155 Объявляет — FMICReentranceGuard Guard(const_cast<UMaterialInstance*>(this));
2157 Если (bOverridePhysMaterial)
2159   Если (PhysMaterial)
2161     Возвращает PhysMaterial
2163   Иначе
2165     Вызывает check(GEngine->DefaultPhysMaterial != NULL)
2166     Возвращает GEngine->DefaultPhysMaterial
2169 Иначе
2169   Если (Parent)
2172     Возвращает Parent->GetPhysicalMaterial()
2174   Иначе
2177     Вызывает check( GEngine->DefaultPhysMaterial != NULL )
2178     Возвращает GEngine->DefaultPhysMaterial
```

<a id="sym-1337035"></a>

## UMaterialInstance::GetPhysicalMaterialMask

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2182 · function

```
UPhysicalMaterialMask * UMaterialInstance::GetPhysicalMaterialMask() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2182–2185

```
2184 Возвращает nullptr
```

<a id="sym-1337036"></a>

## UMaterialInstance::GetPhysicalMaterialFromMap

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2187 · function

```
UPhysicalMaterial * UMaterialInstance::GetPhysicalMaterialFromMap(int32 Index) const
```

AST · строки 2187–2194

```
2189 Если (Index < 0 || Index >= EPhysicalMaterialMaskColor::MAX)
2191   Возвращает nullptr
2193 Возвращает PhysicalMaterialMap[Index]
```

<a id="sym-1337037"></a>

## UMaterialInstance::GetNaniteOverride

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2196 · function

```
UMaterialInterface * UMaterialInstance::GetNaniteOverride(TMicRecursionGuard RecursionGuard) const
```

AST · строки 2196–2211

```
2198 Если (NaniteOverrideMaterial.bEnableOverride)
2200   Возвращает NaniteOverrideMaterial.GetOverrideMaterial()
2202 Иначе
2202   Если (Parent && !RecursionGuard.Contains(this))
2204     Вызывает RecursionGuard.Set(this)
2205     Возвращает Parent->GetNaniteOverride(RecursionGuard)
2207   Иначе
2209     Возвращает nullptr
```

<a id="sym-1337038"></a>

## UMaterialInstance::SetStaticSwitchParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2215 · function

```
void UMaterialInstance::SetStaticSwitchParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,bool Value)
```

AST · строки 2215–2233

```
2217 Вызывает check(GIsEditor || IsRunningCommandlet())
2219 Объявляет — UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
2220 Вызывает check(EditorOnly)
2222 Перебор — for (FStaticSwitchParameter& StaticSwitches : StaticParametersRuntime.StaticSwitchParameters)
2224   Если (StaticSwitches.ParameterInfo == ParameterInfo)
2226     Записывает в StaticSwitches.bOverride значение true
2227     Записывает в StaticSwitches.Value значение Value
2228     Завершает вызов без значения
2232 Операция — new(StaticParametersRuntime.StaticSwitchParameters) FStaticSwitchParameter(ParameterInfo, Value, true, FGuid())
```

<a id="sym-1337039"></a>

## UMaterialInstance::SetStaticComponentMaskParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2235 · function

```
void UMaterialInstance::SetStaticComponentMaskParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,FStaticComponentMaskValue Value)
```

AST · строки 2235–2256

```
2237 Вызывает check(GIsEditor || IsRunningCommandlet())
2239 Объявляет — UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
2240 Вызывает check(EditorOnly)
2242 Перебор — for (FStaticComponentMaskParameter& Parameter : EditorOnly->StaticParameters.StaticComponentMaskParameters)
2244   Если (Parameter.ParameterInfo == ParameterInfo)
2246     Записывает в Parameter.bOverride значение true
2247     Записывает в Parameter.R значение Value.R
2248     Записывает в Parameter.G значение Value.G
2249     Записывает в Parameter.B значение Value.B
2250     Записывает в Parameter.A значение Value.A
2251     Завершает вызов без значения
2255 Операция — new(EditorOnly->StaticParameters.StaticComponentMaskParameters) FStaticComponentMaskParameter(ParameterInfo, Value.R, Value.G, Value.B, Value.A, true, FGuid())
```

<a id="sym-1337040"></a>

## UMaterialInterface::GetStaticParameterValues

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2258 · function

```
void UMaterialInterface::GetStaticParameterValues(FStaticParameterSet & OutStaticParameters)
```

AST · строки 2258–2302

```
2260 Вызывает check(IsInGameThread())
2262 Если ((AllowCachingStaticParameterValuesCounter > 0) && CachedStaticParameterValues.IsSet())
2264   Записывает в OutStaticParameters значение CachedStaticParameterValues.GetValue()
2265   Завершает вызов без значения
2268 Объявляет — TMap<FMaterialParameterInfo, FMaterialParameterMetadata> ParameterValues;
2269 Цикл — for (int32 ParameterTypeIndex = 0; ParameterTypeIndex < NumMaterialParameterTypes; ++ParameterTypeIndex)
2271   Объявляет — const EMaterialParameterType ParameterType = (EMaterialParameterType)ParameterTypeIndex;
2272   Если (IsStaticMaterialParameter(ParameterType))
2274     Вызывает ParameterValues.Reset()
2275     Вызывает GetAllParametersOfType(ParameterType, ParameterValues)
2276     Вызывает OutStaticParameters.AddParametersOfType(ParameterType, ParameterValues)
2280 Если (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(this))
2282   Если (UMaterialInstanceEditorOnlyData* EditorOnly = MaterialInstance->GetEditorOnlyData())
2284     Записывает в OutStaticParameters.EditorOnly.TerrainLayerWeightParameters значение EditorOnly->StaticParameters.TerrainLayerWeightParameters
2288 Объявляет — FMaterialLayersFunctions MaterialLayers;
2289 Записывает в OutStaticParameters.bHasMaterialLayers значение GetMaterialLayers(MaterialLayers)
2290 Если (OutStaticParameters.bHasMaterialLayers)
2292   Записывает в OutStaticParameters.MaterialLayers значение MoveTemp(MaterialLayers.GetRuntime())
2293   Записывает в OutStaticParameters.EditorOnly.MaterialLayers значение MoveTemp(MaterialLayers.EditorOnly)
2296 Вызывает OutStaticParameters.Validate()
2298 Если (AllowCachingStaticParameterValuesCounter > 0)
2300   Записывает в CachedStaticParameterValues значение OutStaticParameters
```

<a id="sym-1337041"></a>

## UMaterialInstance::GetAllParametersOfType

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2305 · function

```
void UMaterialInstance::GetAllParametersOfType(EMaterialParameterType Type,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters) const
```

AST · строки 2305–2354

```
2307 Объявляет — FMaterialInheritanceChain InstanceChain;
2308 Вызывает GetMaterialInheritanceChain(InstanceChain)
2310 Вызывает OutParameters.Reset()
2311 Вызывает InstanceChain.GetCachedExpressionData().GetAllParametersOfType(Type, OutParameters)
2313 Объявляет — TArray<int32, TInlineAllocator<16>> LayerIndexRemap;
2314 Вызывает LayerIndexRemap.Empty(GetCachedInstanceData().ParentLayerIndexRemap.Num())
2315 Цикл — for (int32 LayerIndex = 0; LayerIndex < GetCachedInstanceData().ParentLayerIndexRemap.Num(); ++LayerIndex)
2317   Вызывает LayerIndexRemap.Add(LayerIndex)
2322 Объявляет — TSet<FMaterialParameterInfo, DefaultKeyFuncs<FMaterialParameterInfo>, TInlineSetAllocator<32>> OverridenParameters;
2324 Цикл — for (int32 Index = 0; Index < InstanceChain.MaterialInstances.Num(); ++Index)
2326   Объявляет — const UMaterialInstance* Instance = InstanceChain.MaterialInstances[Index];
2327   Объявляет — const bool bSetOverride = (Index == 0);
2328   Выбор ветви — switch (Type)
2330     Ветка EMaterialParameterType::Scalar
2330       Вызывает GameThread_ApplyParameterOverrides(Instance->ScalarParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2330       Выходит из ближайшего цикла или switch — break;
2331     Ветка EMaterialParameterType::Vector
2331       Вызывает GameThread_ApplyParameterOverrides(Instance->VectorParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2331       Выходит из ближайшего цикла или switch — break;
2332     Ветка EMaterialParameterType::DoubleVector
2332       Вызывает GameThread_ApplyParameterOverrides(Instance->DoubleVectorParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2332       Выходит из ближайшего цикла или switch — break;
2333     Ветка EMaterialParameterType::Texture
2333       Вызывает GameThread_ApplyParameterOverrides(Instance->TextureParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2333       Выходит из ближайшего цикла или switch — break;
2334     Ветка EMaterialParameterType::TextureCollection
2334       Вызывает GameThread_ApplyParameterOverrides(Instance->TextureCollectionParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2334       Выходит из ближайшего цикла или switch — break;
2335     Ветка EMaterialParameterType::RuntimeVirtualTexture
2335       Вызывает GameThread_ApplyParameterOverrides(Instance->RuntimeVirtualTextureParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2335       Выходит из ближайшего цикла или switch — break;
2336     Ветка EMaterialParameterType::SparseVolumeTexture
2336       Вызывает GameThread_ApplyParameterOverrides(Instance->SparseVolumeTextureParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2336       Выходит из ближайшего цикла или switch — break;
2337     Ветка EMaterialParameterType::Font
2337       Вызывает GameThread_ApplyParameterOverrides(Instance->FontParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2337       Выходит из ближайшего цикла или switch — break;
2338     Ветка EMaterialParameterType::StaticSwitch
2338       Вызывает GameThread_ApplyParameterOverrides(Instance->StaticParametersRuntime.StaticSwitchParameters, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2338       Выходит из ближайшего цикла или switch — break;
2339     Ветка EMaterialParameterType::ParameterCollection
2339       Вызывает GameThread_ApplyParameterOverrides(Instance->ParameterCollectionParameterValues, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2339       Выходит из ближайшего цикла или switch — break;
2340     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2341       Ветка EMaterialParameterType::StaticComponentMask
2342         Вызывает GameThread_ApplyParameterOverrides(Instance->GetEditorOnlyData()->StaticParameters.StaticComponentMaskParameters, LayerIndexRemap, bSetOverride, OverridenParameters, OutParameters)
2343         Выходит из ближайшего цикла или switch — break;
2345     Ветка default
2345       Вызывает checkNoEntry()
2348   Если (Index + 1 < InstanceChain.MaterialInstances.Num())
2350     Объявляет — const UMaterialInstance* ParentInstance = InstanceChain.MaterialInstances[Index + 1];
2351     Вызывает RemapLayersForParent(LayerIndexRemap, ParentInstance->GetCachedInstanceData().ParentLayerIndexRemap.Num(), Instance->GetCachedInstanceData().ParentLayerIndexRemap)
```

<a id="sym-1337042"></a>

## UMaterialInstance::IterateDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2357 · function

```
bool UMaterialInstance::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

AST · строки 2357–2395

```
2361 Если (StaticParametersRuntime.bHasMaterialLayers)
2363   Перебор — for (UMaterialFunctionInterface* Layer : StaticParametersRuntime.MaterialLayers.Layers)
2365     Если (Layer)
2367       Если (!Layer->IterateDependentFunctions(Predicate))
2369         Возвращает false
2371       Если (!Predicate(Layer))
2373         Возвращает false
2378   Перебор — for (UMaterialFunctionInterface* Blend : StaticParametersRuntime.MaterialLayers.Blends)
2380     Если (Blend)
2382       Если (!Blend->IterateDependentFunctions(Predicate))
2384         Возвращает false
2386       Если (!Predicate(Blend))
2388         Возвращает false
2394 Возвращает Parent ? Parent->IterateDependentFunctions(Predicate) : true
```

<a id="sym-1337043"></a>

## UMaterialInstance::GetDependentFunctions

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2397 · function

```
void UMaterialInstance::GetDependentFunctions(TArray<UMaterialFunctionInterface * > & DependentFunctions) const
```

AST · строки 2397–2404

```
2399 Вызывает IterateDependentFunctions([&DependentFunctions](UMaterialFunctionInterface* MaterialFunction) -> bool { DependentFunctions.AddUnique(MaterialFunction); return true; })
```

<a id="sym-1337044"></a>

## UMaterialInstance::GetDependentFunctions::__anon5823658d0602

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2400 · function

```
bool UMaterialInstance::GetDependentFunctions::__anon5823658d0602(UMaterialFunctionInterface* MaterialFunction)
```

Лямбда AST · строки 2400–2403

```
2399 Захват лямбды — [&DependentFunctions]
2401 Вызывает DependentFunctions.AddUnique(MaterialFunction)
2402 Возвращает true
```

<a id="sym-1337045"></a>

## UMaterialInstance::ForceRecompileForRendering

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2408 · function

```
void UMaterialInstance::ForceRecompileForRendering(EMaterialShaderPrecompileMode CompileMode)
```

AST · строки 2408–2412

```
2410 Вызывает UpdateCachedData()
2411 Вызывает CacheResourceShadersForRendering(CompileMode)
```

<a id="sym-1337046"></a>

## UMaterialInstance::InitStaticPermutation

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2415 · function

```
void UMaterialInstance::InitStaticPermutation(EMaterialShaderPrecompileMode PrecompileMode)
```

AST · строки 2415–2447

```
2417 Вызывает UpdateOverridableBaseProperties()
2419 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2420   Если (!GetPackage()->HasAnyPackageFlags(PKG_FilterEditorOnly))
2422     Записывает в bHasStaticPermutationResource значение Parent && (HasStaticParameters() || HasOverridenBaseProperties())
2423     Вызывает ValidateStaticPermutationAllowed()
2425   Ветка препроцессора — #else
2431     Если (!Parent && bHasStaticPermutationResource)
2433       Вызывает UE_LOGF(LogMaterial, Error, "MaterialInstance [%ls] clearing bHasStaticPermutationResource to avoid shadermap/blendmode mismatch with default material.", *GetName())
2434       Записывает в bHasStaticPermutationResource значение false
2438 Объявляет — FMaterialResourceDeferredDeletionArray ResourcesToFree;
2440 Если ( FApp::CanEverRender() )
2443   Вызывает CacheResourceShadersForRendering(PrecompileMode, ResourcesToFree)
2446 Вызывает FMaterial::DeferredDeleteArray(ResourcesToFree)
```

<a id="sym-1337047"></a>

## ConvertLegacyBlendMode

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2449 · prototype

```
EBlendMode ConvertLegacyBlendMode(EBlendMode InBlendMode,FMaterialShadingModelField InShadingModels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1337048"></a>

## SanitizeBlendMode

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2451 · function

```
void SanitizeBlendMode(TEnumAsByte<EBlendMode> & InBlendMode)
```

AST · строки 2451–2457

```
2453 Если (InBlendMode == BLEND_TranslucentColoredTransmittance)
2455   Записывает в InBlendMode значение BLEND_Translucent
```

<a id="sym-1337049"></a>

## UMaterialInstance::UpdateOverridableBaseProperties

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2459 · function

```
void UMaterialInstance::UpdateOverridableBaseProperties()
```

AST · строки 2459–2683

```
2465 Если (!Parent)
2467   Записывает в OpacityMaskClipValue значение 0.0f
2468   Записывает в BlendMode значение BLEND_Opaque
2469   Записывает в ShadingModels значение MSM_DefaultLit
2470   Записывает в TwoSided значение 0
2471   Записывает в bIsThinSurface значение false
2472   Записывает в DitheredLODTransition значение 0
2473   Записывает в bIsShadingModelFromMaterialExpression значение 0
2474   Записывает в bOutputTranslucentVelocity значение false
2475   Записывает в bHasPixelAnimation значение false
2476   Записывает в bEnableTessellation значение false
2477   Записывает в DisplacementScaling значение FDisplacementScaling()
2478   Записывает в bEnableDisplacementFade значение false
2479   Записывает в DisplacementFadeRange значение FDisplacementFadeRange()
2480   Записывает в MaxWorldPositionOffsetDisplacement значение 0.0f
2481   Записывает в bCompatibleWithLumenCardSharing значение false
2482   Записывает в UsageFlags значение 0
2483   Завершает вызов без значения
2486 Если (BasePropertyOverrides.bOverride_OpacityMaskClipValue)
2488   Записывает в OpacityMaskClipValue значение BasePropertyOverrides.OpacityMaskClipValue
2490 Иначе
2492   Записывает в OpacityMaskClipValue значение Parent->GetOpacityMaskClipValue()
2493   Записывает в BasePropertyOverrides.OpacityMaskClipValue значение OpacityMaskClipValue
2496 Если ( BasePropertyOverrides.bOverride_CastDynamicShadowAsMasked )
2498   Записывает в bCastDynamicShadowAsMasked значение BasePropertyOverrides.bCastDynamicShadowAsMasked
2500 Иначе
2502   Записывает в bCastDynamicShadowAsMasked значение Parent->GetCastDynamicShadowAsMasked()
2503   Записывает в BasePropertyOverrides.bCastDynamicShadowAsMasked значение bCastDynamicShadowAsMasked
2506 Если (BasePropertyOverrides.bOverride_OutputTranslucentVelocity)
2508   Записывает в bOutputTranslucentVelocity значение BasePropertyOverrides.bOutputTranslucentVelocity
2510 Иначе
2512   Записывает в bOutputTranslucentVelocity значение Parent->IsTranslucencyWritingVelocity()
2513   Записывает в BasePropertyOverrides.bOutputTranslucentVelocity значение bOutputTranslucentVelocity
2516 Если (BasePropertyOverrides.bOverride_bHasPixelAnimation)
2518   Записывает в bHasPixelAnimation значение BasePropertyOverrides.bHasPixelAnimation
2520 Иначе
2522   Записывает в bHasPixelAnimation значение Parent->HasPixelAnimation()
2523   Записывает в BasePropertyOverrides.bHasPixelAnimation значение bHasPixelAnimation
2526 Если (BasePropertyOverrides.bOverride_bEnableTessellation)
2528   Записывает в bEnableTessellation значение BasePropertyOverrides.bEnableTessellation
2530 Иначе
2532   Записывает в bEnableTessellation значение Parent->IsTessellationEnabled()
2533   Записывает в BasePropertyOverrides.bEnableTessellation значение bEnableTessellation
2536 Если (BasePropertyOverrides.bOverride_ShadingModel)
2538   Если (BasePropertyOverrides.ShadingModel == MSM_FromMaterialExpression)
2541     Записывает в ShadingModels значение Parent->GetShadingModels()
2542     Записывает в bIsShadingModelFromMaterialExpression значение Parent->IsShadingModelFromMaterialExpression()
2544   Иначе
2547     Записывает в ShadingModels значение FMaterialShadingModelField(BasePropertyOverrides.ShadingModel)
2548     Записывает в bIsShadingModelFromMaterialExpression значение 0
2551 Иначе
2553   Записывает в ShadingModels значение Parent->GetShadingModels()
2554   Записывает в bIsShadingModelFromMaterialExpression значение Parent->IsShadingModelFromMaterialExpression()
2556   Если (bIsShadingModelFromMaterialExpression)
2558     Записывает в BasePropertyOverrides.ShadingModel значение MSM_FromMaterialExpression
2560   Иначе
2562     Вызывает ensure(ShadingModels.CountShadingModels() == 1)
2563     Записывает в BasePropertyOverrides.ShadingModel значение ShadingModels.GetFirstShadingModel()
2567 Если (Substrate::IsSubstrateEnabled())
2569   Записывает в BasePropertyOverrides.BlendMode значение ConvertLegacyBlendMode(BasePropertyOverrides.BlendMode, ShadingModels)
2570   Записывает в BlendMode значение ConvertLegacyBlendMode(Parent->GetBlendMode(), ShadingModels)
2572 Иначе
2574   Вызывает SanitizeBlendMode(BlendMode)
2575   Вызывает SanitizeBlendMode(BasePropertyOverrides.BlendMode)
2578 Если (BasePropertyOverrides.bOverride_BlendMode)
2580   Записывает в BlendMode значение BasePropertyOverrides.BlendMode
2582 Иначе
2584   Записывает в BlendMode значение Parent->GetBlendMode()
2585   Записывает в BasePropertyOverrides.BlendMode значение BlendMode
2588 Ветка препроцессора — #if !WITH_EDITOR
2590   Вызывает FilterOutPlatformShadingModels(GMaxRHIShaderPlatform, ShadingModels)
2593 Если (BasePropertyOverrides.bOverride_TwoSided)
2595   Записывает в TwoSided значение BasePropertyOverrides.TwoSided != 0
2597 Иначе
2599   Записывает в TwoSided значение Parent->IsTwoSided()
2600   Записывает в BasePropertyOverrides.TwoSided значение TwoSided
2603 Если (BasePropertyOverrides.bOverride_bIsThinSurface)
2605   Записывает в bIsThinSurface значение BasePropertyOverrides.bIsThinSurface != 0
2607 Иначе
2609   Записывает в bIsThinSurface значение Parent->IsThinSurface()
2610   Записывает в BasePropertyOverrides.bIsThinSurface значение bIsThinSurface
2613 Если (BasePropertyOverrides.bOverride_DitheredLODTransition)
2615   Записывает в DitheredLODTransition значение BasePropertyOverrides.DitheredLODTransition != 0
2617 Иначе
2619   Записывает в DitheredLODTransition значение Parent->IsDitheredLODTransition()
2620   Записывает в BasePropertyOverrides.DitheredLODTransition значение DitheredLODTransition
2623 Если (BasePropertyOverrides.bOverride_DisplacementScaling)
2625   Записывает в DisplacementScaling значение BasePropertyOverrides.DisplacementScaling
2627 Иначе
2629   Записывает в DisplacementScaling значение Parent->GetDisplacementScaling()
2630   Записывает в BasePropertyOverrides.DisplacementScaling значение DisplacementScaling
2633 Если (BasePropertyOverrides.bOverride_bEnableDisplacementFade)
2635   Записывает в bEnableDisplacementFade значение BasePropertyOverrides.bEnableDisplacementFade
2637 Иначе
2639   Записывает в bEnableDisplacementFade значение Parent->IsDisplacementFadeEnabled()
2640   Записывает в BasePropertyOverrides.bEnableDisplacementFade значение bEnableDisplacementFade
2643 Если (BasePropertyOverrides.bOverride_DisplacementFadeRange)
2645   Записывает в DisplacementFadeRange значение BasePropertyOverrides.DisplacementFadeRange
2647 Иначе
2649   Записывает в DisplacementFadeRange значение Parent->GetDisplacementFadeRange()
2650   Записывает в BasePropertyOverrides.DisplacementFadeRange значение DisplacementFadeRange
2653 Если (BasePropertyOverrides.bOverride_MaxWorldPositionOffsetDisplacement)
2655   Записывает в MaxWorldPositionOffsetDisplacement значение BasePropertyOverrides.MaxWorldPositionOffsetDisplacement
2657 Иначе
2659   Записывает в MaxWorldPositionOffsetDisplacement значение Parent->GetMaxWorldPositionOffsetDisplacement()
2660   Записывает в BasePropertyOverrides.MaxWorldPositionOffsetDisplacement значение MaxWorldPositionOffsetDisplacement
2663 Если (BasePropertyOverrides.bOverride_CompatibleWithLumenCardSharing)
2665   Записывает в bCompatibleWithLumenCardSharing значение BasePropertyOverrides.bCompatibleWithLumenCardSharing
2667 Иначе
2669   Записывает в bCompatibleWithLumenCardSharing значение Parent->IsCompatibleWithLumenCardSharing()
2670   Записывает в BasePropertyOverrides.bCompatibleWithLumenCardSharing значение bCompatibleWithLumenCardSharing
2673 Объявляет — const uint32 ParentUsageFlags = Parent->GetUsageFlags();
2674 Записывает в UsageFlags значение ParentUsageFlags
2676 Обновляет UsageFlags операцией |= с BasePropertyOverrides.bOverride_UsageFlags & BasePropertyOverrides.UsageFlags
2678 Обновляет UsageFlags операцией &= с ~(BasePropertyOverrides.bOverride_UsageFlags & ~BasePropertyOverrides.UsageFlags)
2680 Обновляет BasePropertyOverrides.UsageFlags операцией |= с ~BasePropertyOverrides.bOverride_UsageFlags & ParentUsageFlags
2682 Записывает в UsageFlagWarnings значение 0
```

<a id="sym-1337050"></a>

## UMaterialInstance::GetAllShaderMaps

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2685 · function

```
void UMaterialInstance::GetAllShaderMaps(TArray<FMaterialShaderMap * > & OutShaderMaps)
```

AST · строки 2685–2692

```
2687 Перебор — for (FMaterialResource* CurrentResource : StaticPermutationMaterialResources)
2689   Объявляет — FMaterialShaderMap* ShaderMap = CurrentResource->GetGameThreadShaderMap();
2690   Вызывает OutShaderMaps.Add(ShaderMap)
```

<a id="sym-1337051"></a>

## UMaterialInstance::AllocatePermutationResource

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2694 · function

```
FMaterialResource * UMaterialInstance::AllocatePermutationResource()
```

AST · строки 2694–2697

```
2696 Возвращает new FMaterialResource()
```

<a id="sym-1337052"></a>

## UMaterialInstance::CacheResourceShadersForRendering

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2699 · function

```
void UMaterialInstance::CacheResourceShadersForRendering(EMaterialShaderPrecompileMode PrecompileMode,FMaterialResourceDeferredDeletionArray & OutResourcesToFree)
```

AST · строки 2699–2756

```
2701 Вызывает check(IsInGameThread() || IsAsyncLoading())
2703 Вызывает UpdateOverridableBaseProperties()
2705 Если (bHasStaticPermutationResource && FApp::CanEverRender())
2707   Вызывает check(IsA(UMaterialInstanceConstant::StaticClass()))
2708   Объявляет — UMaterial* BaseMaterial = GetMaterial();
2710   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
2711   Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
2713   Объявляет — TArray<FMaterialResource*> ResourcesToCache;
2714   Цикл с условием — while (FeatureLevelsToCompile != 0)
2716     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
2717     Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
2722     Объявляет — FMaterialResource* CurrentResource = FindOrCreateMaterialResource(StaticPermutationMaterialResources, BaseMaterial, this, ShaderPlatform, ActiveQualityLevel);
2723     Вызывает check(CurrentResource)
2725     Если (IsUsingNewHLSLGenerator())
2730       Объявляет — TArray<bool, TInlineAllocator<EMaterialQualityLevel::Num>> QualityLevelsUsed;
2731       Вызывает GetQualityLevelUsage(QualityLevelsUsed, ShaderPlatform)
2733       Цикл — for (int32 Index = 0; Index < StaticPermutationMaterialResources.Num(); ++Index)
2735         Объявляет — FMaterialResource* MaterialResource = StaticPermutationMaterialResources[Index];
2736         Если (MaterialResource != CurrentResource && MaterialResource->GetFeatureLevel() == FeatureLevel && MaterialResource->GetQualityLevel() != EMaterialQualityLevel::Num && !QualityLevelsUsed[MaterialResource->GetQualityLevel()])
2741           Вызывает OutResourcesToFree.Add(MaterialResource)
2742           Вызывает StaticPermutationMaterialResources.RemoveAtSwap(Index)
2743           Операция — --Index
2748     Вызывает ResourcesToCache.Reset()
2749     Вызывает ResourcesToCache.Add(CurrentResource)
2750     Вызывает CacheShadersForResources(ShaderPlatform, ResourcesToCache, PrecompileMode)
2754 Вызывает RecacheUniformExpressions(true)
2755 Вызывает InitResources()
```

<a id="sym-1337053"></a>

## UMaterialInstance::CacheResourceShadersForRendering

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2758 · function

```
void UMaterialInstance::CacheResourceShadersForRendering(EMaterialShaderPrecompileMode PrecompileMode)
```

AST · строки 2758–2763

```
2760 Объявляет — FMaterialResourceDeferredDeletionArray ResourcesToFree;
2761 Вызывает CacheResourceShadersForRendering(PrecompileMode, ResourcesToFree)
2762 Вызывает FMaterial::DeferredDeleteArray(ResourcesToFree)
```

<a id="sym-1337054"></a>

## UMaterialInstance::CacheResourceShadersForCooking

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2766 · function

```
void UMaterialInstance::CacheResourceShadersForCooking(EShaderPlatform ShaderPlatform,TArray<FMaterialResourceForCooking> & OutCachedMaterialResources,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform,bool bBlocking)
```

AST · строки 2766–2834

```
2774 Если (bHasStaticPermutationResource)
2776   Объявляет — UMaterial* BaseMaterial = GetMaterial();
2778   Объявляет — TArray<bool, TInlineAllocator<EMaterialQualityLevel::Num> > QualityLevelsUsed;
2779   Вызывает GetQualityLevelUsageForCooking(QualityLevelsUsed, ShaderPlatform)
2781   Объявляет — const UShaderPlatformQualitySettings* MaterialQualitySettings = UMaterialShaderQualitySettings::Get()->GetShaderPlatformQualitySettings(ShaderPlatform);
2782   Объявляет — bool bNeedDefaultQuality = false;
2784   Объявляет — ERHIFeatureLevel::Type TargetFeatureLevel = GetMaxSupportedFeatureLevel(ShaderPlatform);
2788   Объявляет — TArray<FMaterialResource*> NewResourcesToCache;
2789   Цикл — for (int32 QualityLevelIndex = 0; QualityLevelIndex < EMaterialQualityLevel::Num; QualityLevelIndex++)
2792     Если (QualityLevelsUsed[QualityLevelIndex])
2794       Объявляет — FMaterialResource* NewResource = AllocatePermutationResource();
2795       Вызывает NewResource->SetMaterial(BaseMaterial, this, ShaderPlatform, (EMaterialQualityLevel::Type)QualityLevelIndex)
2796       Вызывает NewResourcesToCache.Add(NewResource)
2798     Иначе
2800       Объявляет — const FMaterialQualityOverrides& QualityOverrides = MaterialQualitySettings->GetQualityOverrides((EMaterialQualityLevel::Type)QualityLevelIndex);
2801       Если (!QualityOverrides.bDiscardQualityDuringCook)
2804         Записывает в bNeedDefaultQuality значение true
2809   Если (bNeedDefaultQuality)
2811     Объявляет — FMaterialResource* NewResource = AllocatePermutationResource();
2812     Вызывает NewResource->SetMaterial(BaseMaterial, this, ShaderPlatform)
2813     Вызывает NewResourcesToCache.Add(NewResource)
2818   Если (bBlocking)
2820     Вызывает CacheShadersForResources(ShaderPlatform, NewResourcesToCache, PrecompileMode, TargetPlatform)
2822   Иначе
2825     Вызывает BeginCacheShadersForResources(ShaderPlatform, NewResourcesToCache, PrecompileMode, TargetPlatform)
2828   Вызывает OutCachedMaterialResources.Reserve(NewResourcesToCache.Num() + OutCachedMaterialResources.Num())
2829   Перебор — for (FMaterialResource* NewResource : NewResourcesToCache)
2831     Вызывает OutCachedMaterialResources.Add({ NewResource , ShaderPlatform })
```

<a id="sym-1337055"></a>

## MaterialInstanceImpl::HandleCacheShadersForResourcesErrors

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2839 · function

```
void MaterialInstanceImpl::HandleCacheShadersForResourcesErrors(bool bSuccess,EShaderPlatform ShaderPlatform,UMaterialInstance * This,FMaterialResource * CurrentResource)
```

AST · строки 2839–2863

```
2841 Если (!bSuccess)
2843   Объявляет — UMaterial* BaseMaterial = This->GetMaterial();
2845   Объявляет — FString ErrorString;
2847   Обновляет ErrorString операцией += с FString::Printf( TEXT("Failed to compile Material Instance with Base %s for platform %s, Default Material will be used in game.\n"), BaseMaterial ? *BaseMaterial->GetName() : TEXT("Null"), *LegacyShaderPlatformToShaderFormat(ShaderPlatform).ToString() )
2853   Ветка препроцессора — #if WITH_EDITOR
2854     Объявляет — const TArray<FString>& CompileErrors = CurrentResource->GetCompileErrors();
2855     Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
2857       Обновляет ErrorString операцией += с FString::Printf(TEXT("	%s\n"), *CompileErrors[ErrorIndex])
2861   Вызывает UE_ASSET_LOG(LogMaterial, Warning, This, TEXT("%s"), *ErrorString)
```

<a id="sym-1337056"></a>

## UMaterialInstance::CacheShadersForResources

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2866 · function

```
void UMaterialInstance::CacheShadersForResources(EShaderPlatform ShaderPlatform,const TArray<FMaterialResource * > & ResourcesToCache,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

AST · строки 2866–2883

```
2868 Объявляет — UMaterial* BaseMaterial = GetMaterial();
2869 Ветка препроцессора — #if WITH_EDITOR
2870   Вызывает check(!HasAnyFlags(RF_NeedPostLoad))
2871   Вызывает check(BaseMaterial!=nullptr && !BaseMaterial->HasAnyFlags(RF_NeedPostLoad))
2872   Вызывает UpdateCachedData()
2875 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < ResourcesToCache.Num(); ResourceIndex++)
2877   Объявляет — FMaterialResource* CurrentResource = ResourcesToCache[ResourceIndex];
2879   Объявляет — const bool bSuccess = CurrentResource->CacheShaders(PrecompileMode, TargetPlatform);
2881   Вызывает MaterialInstanceImpl::HandleCacheShadersForResourcesErrors(bSuccess, ShaderPlatform, this, CurrentResource)
```

<a id="sym-1337057"></a>

## UMaterialInstance::BeginCacheShadersForResources

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2887 · function

```
void UMaterialInstance::BeginCacheShadersForResources(EShaderPlatform ShaderPlatform,const TArray<FMaterialResource * > & ResourcesToCache,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform)
```

AST · строки 2887–2909

```
2889 Объявляет — UMaterial* BaseMaterial = GetMaterial();
2890 Вызывает check(!HasAnyFlags(RF_NeedPostLoad))
2891 Вызывает check(BaseMaterial != nullptr && !BaseMaterial->HasAnyFlags(RF_NeedPostLoad))
2892 Вызывает UpdateCachedData()
2894 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < ResourcesToCache.Num(); ResourceIndex++)
2896   Объявляет — FMaterialResource* CurrentResource = ResourcesToCache[ResourceIndex];
2899   Вызывает CurrentResource->BeginCacheShaders(PrecompileMode, TargetPlatform, [WeakThis = MakeWeakObjectPtr(this), CurrentResource, ShaderPlatform](bool bSuccess) { if (UMaterialInstance* This = WeakThis.Get()) { MaterialInstanceImpl::HandleCacheShadersForResourcesErrors(bSuccess, ShaderPlatform, This, CurrentResource); } } )
```

<a id="sym-1337058"></a>

## UMaterialInstance::BeginCacheShadersForResources::__anon5823658d0702

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2901 · function

```
UMaterialInstance::BeginCacheShadersForResources::__anon5823658d0702(bool bSuccess)
```

Лямбда AST · строки 2901–2906

```
2900 Захват лямбды — [WeakThis = MakeWeakObjectPtr(this), CurrentResource, ShaderPlatform]
2902 Если (UMaterialInstance* This = WeakThis.Get())
2904   Вызывает MaterialInstanceImpl::HandleCacheShadersForResourcesErrors(bSuccess, ShaderPlatform, This, CurrentResource)
```

<a id="sym-1337059"></a>

## UMaterialInstance::CacheShaders

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2913 · function

```
void UMaterialInstance::CacheShaders(EMaterialShaderPrecompileMode CompileMode)
```

Передаёт управление InitStaticPermutation с аргументами CompileMode. Сам вызов записан как отдельная инструкция.

AST · строки 2913–2916

```
2915 Вызывает InitStaticPermutation(CompileMode)
```

<a id="sym-1337060"></a>

## UMaterialInstance::PrecachePSOs

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2918 · function

```
FGraphEventArray UMaterialInstance::PrecachePSOs(const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const FPSOPrecacheParams & InPreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

AST · строки 2918–2946

```
2920 Объявляет — FGraphEventArray GraphEvents;
2921 Если (FApp::CanEverRender() && (PipelineStateCache::IsPSOPrecachingEnabled() || IsPSOShaderPreloadingEnabled()))
2924   Вызывает ConditionalPostLoad()
2926   Если (bHasStaticPermutationResource)
2928     Объявляет — EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
2929     Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
2930     Цикл с условием — while (FeatureLevelsToCompile != 0)
2932       Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
2933       Объявляет — FMaterialResource* StaticPermutationResource = FindMaterialResource(StaticPermutationMaterialResources, GetFeatureLevelShaderPlatform_Checked(FeatureLevel), ActiveQualityLevel, true/*bAllowDefaultMaterial*/);
2934       Если (StaticPermutationResource)
2936         Вызывает GraphEvents.Append(StaticPermutationResource->CollectPSOs(VertexFactoryDataList, InPreCacheParams, Priority, OutMaterialPSORequestIDs))
2940   Иначе
2940     Если (Parent)
2942       Записывает в GraphEvents значение Parent->PrecachePSOs(VertexFactoryDataList, InPreCacheParams, Priority, OutMaterialPSORequestIDs)
2945 Возвращает GraphEvents
```

<a id="sym-1337061"></a>

## UMaterialInstance::CacheGivenTypesForCooking

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2949 · function

```
void UMaterialInstance::CacheGivenTypesForCooking(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

AST · строки 2949–2972

```
2951 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialInstance::CacheGivenTypes)
2953 Если (bHasStaticPermutationResource)
2955   Объявляет — UMaterial* BaseMaterial = GetMaterial();
2957   Если (QualityLevel == EMaterialQualityLevel::Num)
2959     Записывает в QualityLevel значение GetCachedScalabilityCVars().MaterialQualityLevel
2962   Объявляет — FMaterialResource* CurrentResource = FindOrCreateMaterialResource(StaticPermutationMaterialResources, BaseMaterial, this, ShaderPlatform, QualityLevel);
2963   Вызывает check(CurrentResource)
2966   Объявляет — const bool bSuccess = CurrentResource->CacheShaders(EMaterialShaderPrecompileMode::None);
2967   Если (bSuccess)
2969     Вызывает CurrentResource->CacheGivenTypes(VFTypes, PipelineTypes, ShaderTypes)
```

<a id="sym-1337062"></a>

## UMaterialInstance::GetMaterialLayers

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 2975 · function

```
bool UMaterialInstance::GetMaterialLayers(FMaterialLayersFunctions & OutLayers,TMicRecursionGuard RecursionGuard) const
```

AST · строки 2975–3013

```
2977 Если (StaticParametersRuntime.bHasMaterialLayers)
2979   Записывает в OutLayers.GetRuntime() значение StaticParametersRuntime.MaterialLayers
2980   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2981     Объявляет — const UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
2984     Если (EditorOnly && EditorOnly->StaticParameters.MaterialLayers.LayerStates.Num() != 0)
2986       Записывает в OutLayers.EditorOnly значение EditorOnly->StaticParameters.MaterialLayers
2987       Вызывает OutLayers.Validate()
2989     Иначе
2991       Возвращает false
2994   Возвращает true
2997 Если (Parent)
2999   Если (!RecursionGuard.Contains(this))
3001     Вызывает RecursionGuard.Set(this)
3002     Если (Parent->GetMaterialLayers(OutLayers, RecursionGuard))
3004       Ветка препроцессора — #if WITH_EDITOR
3006         Вызывает OutLayers.LinkAllLayersToParent()
3008       Возвращает true
3012 Возвращает false
```

<a id="sym-1337063"></a>

## UMaterialInstance::IsComplete

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3015 · function

```
bool UMaterialInstance::IsComplete() const
```

AST · строки 3015–3039

```
3017 Объявляет — bool bComplete = true;
3018 Если (bHasStaticPermutationResource && FApp::CanEverRender())
3020   Вызывает check(IsA(UMaterialInstanceConstant::StaticClass()))
3022   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
3023   Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
3025   Цикл с условием — while (FeatureLevelsToCompile != 0)
3027     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
3028     Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
3030     Объявляет — FMaterialResource* CurrentResource = FindMaterialResource(StaticPermutationMaterialResources, ShaderPlatform, ActiveQualityLevel, true);
3031     Если (CurrentResource && !CurrentResource->IsGameThreadShaderMapComplete())
3033       Записывает в bComplete значение false
3034       Выходит из ближайшего цикла или switch — break;
3038 Возвращает bComplete
```

<a id="sym-1337064"></a>

## UMaterialInstance::IsCompiling

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3042 · function

```
bool UMaterialInstance::IsCompiling() const
```

AST · строки 3042–3064

```
3044 Объявляет — bool bIsCompiling = false;
3045 Если (bHasStaticPermutationResource && FApp::CanEverRender())
3047   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
3048   Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
3050   Цикл с условием — while (FeatureLevelsToCompile != 0)
3052     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
3053     Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
3055     Объявляет — FMaterialResource* CurrentResource = FindMaterialResource(StaticPermutationMaterialResources, ShaderPlatform, ActiveQualityLevel, true);
3056     Если (CurrentResource && !CurrentResource->IsCompilationFinished())
3058       Записывает в bIsCompiling значение true
3059       Выходит из ближайшего цикла или switch — break;
3063 Возвращает bIsCompiling
```

<a id="sym-1337065"></a>

## UMaterialInstance::SetMaterialLayers

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3068 · function

```
bool UMaterialInstance::SetMaterialLayers(const FMaterialLayersFunctions & LayersValue)
```

AST · строки 3068–3105

```
3070 Объявляет — UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
3071 Вызывает check(EditorOnly)
3073 Объявляет — bool bUpdatedLayers = false;
3074 Если (!StaticParametersRuntime.bHasMaterialLayers || StaticParametersRuntime.MaterialLayers != LayersValue.GetRuntime() || EditorOnly->StaticParameters.MaterialLayers != LayersValue.EditorOnly)
3078   Объявляет — bool bMatchesParentLayers = false;
3079   Если (Parent)
3081     Объявляет — FMaterialLayersFunctions ParentLayers;
3082     Если (Parent->GetMaterialLayers(ParentLayers))
3084       Записывает в bMatchesParentLayers значение LayersValue.MatchesParent(ParentLayers)
3088   Если (bMatchesParentLayers)
3090     Записывает в bUpdatedLayers значение StaticParametersRuntime.bHasMaterialLayers
3091     Записывает в StaticParametersRuntime.bHasMaterialLayers значение false
3092     Вызывает StaticParametersRuntime.MaterialLayers.Empty()
3093     Вызывает EditorOnly->StaticParameters.MaterialLayers.Empty()
3095   Иначе
3097     Записывает в bUpdatedLayers значение true
3098     Записывает в StaticParametersRuntime.bHasMaterialLayers значение true
3099     Записывает в StaticParametersRuntime.MaterialLayers значение LayersValue.GetRuntime()
3100     Записывает в EditorOnly->StaticParameters.MaterialLayers значение LayersValue.EditorOnly
3102   Вызывает FStaticParameterSet::Validate(StaticParametersRuntime, EditorOnly->StaticParameters)
3104 Возвращает bUpdatedLayers
```

<a id="sym-1337066"></a>

## TrimToOverriddenOnly

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3109 · function

```
void TrimToOverriddenOnly(TArray<ParameterType> & Parameters)
```

AST · строки 3109–3118

```
3111 Цикл — for (int32 ParameterIndex = Parameters.Num() - 1; ParameterIndex >= 0; ParameterIndex--)
3113   Если (!Parameters[ParameterIndex].bOverride)
3115     Вызывает Parameters.RemoveAt(ParameterIndex)
```

<a id="sym-1337067"></a>

## UMaterialInstance::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3122 · function

```
void UMaterialInstance::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 3122–3145

```
3124 Вызывает LLM_SCOPE(ELLMTag::Materials)
3125 Объявляет — TArray<FMaterialResourceForCooking> *CachedMaterialResourcesForPlatform = CachedMaterialResourcesForCooking.Find( TargetPlatform );
3127 Если ( CachedMaterialResourcesForPlatform == NULL )
3129   Записывает в CachedMaterialResourcesForPlatform значение &CachedMaterialResourcesForCooking.FindOrAdd( TargetPlatform )
3131   Объявляет — TArray<FName> DesiredShaderFormats;
3132   Вызывает TargetPlatform->GetAllTargetedShaderFormats(DesiredShaderFormats)
3134   Вызывает GetCmdLineFilterShaderFormats(DesiredShaderFormats)
3137   Цикл — for (int32 FormatIndex = 0; FormatIndex < DesiredShaderFormats.Num(); FormatIndex++)
3139     Объявляет — const EShaderPlatform TargetShaderPlatform = ShaderFormatToLegacyShaderPlatform(DesiredShaderFormats[FormatIndex]);
3141     Вызывает CacheResourceShadersForCooking(TargetShaderPlatform, *CachedMaterialResourcesForPlatform, EMaterialShaderPrecompileMode::Background, TargetPlatform)
```

<a id="sym-1337068"></a>

## UMaterialInstance::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3147 · function

```
bool UMaterialInstance::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 3147–3178

```
3149 Вызывает LLM_SCOPE(ELLMTag::Materials)
3151 Если (UE_LOG_ACTIVE(LogMaterial, VeryVerbose))
3153   Объявляет — TStringBuilder<2048> CookStateInfo;
3154   Вызывает AppendCompileStateDebugInfo(CookStateInfo)
3155   Вызывает UE_LOGF(LogMaterial, VeryVerbose, "MaterialInstance [%ls] Cook State:", *GetName())
3157   Вызывает UE::String::ParseTokens(CookStateInfo.ToView(), TEXT('\n'), [](FStringView Line) { UE_LOGF(LogMaterial, VeryVerbose, "%.*ls", Line.Len(), Line.GetData()); }, UE::String::EParseTokensOptions::SkipEmpty)
3164 Объявляет — const TArray<FMaterialResourceForCooking>* CachedMaterialResourcesForPlatform = CachedMaterialResourcesForCooking.Find( TargetPlatform );
3165 Если ( CachedMaterialResourcesForPlatform != NULL )
3167   Перебор — for (const FMaterialResourceForCooking& MaterialResource : *CachedMaterialResourcesForPlatform)
3169     Если (MaterialResource.Resource->IsCompilationFinished() == false)
3171       Возвращает false
3175   Возвращает true
3177 Возвращает false
```

<a id="sym-1337069"></a>

## UMaterialInstance::IsCachedCookedPlatformDataLoaded::__anon5823658d0802

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3159 · function

```
UMaterialInstance::IsCachedCookedPlatformDataLoaded::__anon5823658d0802(FStringView Line)
```

Лямбда AST · строки 3159–3161

```
3158 Захват лямбды — []
3160 Вызывает UE_LOGF(LogMaterial, VeryVerbose, "%.*ls", Line.Len(), Line.GetData())
```

<a id="sym-1337070"></a>

## UMaterialInstance::ClearCachedCookedPlatformData

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3181 · function

```
void UMaterialInstance::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 3181–3194

```
3183 Объявляет — TArray<TRefCountPtr<FMaterialResource>> MaterialsToDelete;
3185 Объявляет — TArray<FMaterialResourceForCooking> CachedMaterialResourcesForPlatform;
3186 Вызывает CachedMaterialResourcesForCooking.RemoveAndCopyValue(TargetPlatform, CachedMaterialResourcesForPlatform)
3187 Вызывает MaterialsToDelete.Reserve(CachedMaterialResourcesForPlatform.Num())
3188 Перебор — for (FMaterialResourceForCooking& MaterialToDelete : CachedMaterialResourcesForPlatform)
3190   Вызывает MaterialsToDelete.Add(MoveTemp(MaterialToDelete.Resource))
3193 Вызывает FMaterial::DeferredDeleteArray(MaterialsToDelete)
```

<a id="sym-1337071"></a>

## UMaterialInstance::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3197 · function

```
void UMaterialInstance::ClearAllCachedCookedPlatformData()
```

AST · строки 3197–3210

```
3199 Объявляет — TArray<TRefCountPtr<FMaterialResource>> MaterialsToDelete;
3200 Перебор — for (TPair<const ITargetPlatform*, TArray<FMaterialResourceForCooking>>& It : CachedMaterialResourcesForCooking)
3202   Вызывает MaterialsToDelete.Reserve(MaterialsToDelete.Num() + It.Value.Num())
3203   Перебор — for (FMaterialResourceForCooking& MaterialToDelete : It.Value)
3205     Вызывает MaterialsToDelete.Add(MoveTemp(MaterialToDelete.Resource))
3208 Вызывает CachedMaterialResourcesForCooking.Empty()
3209 Вызывает FMaterial::DeferredDeleteArray(MaterialsToDelete)
```

<a id="sym-1337072"></a>

## UMaterialInstance::AppendCompileStateDebugInfo

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3212 · function

```
void UMaterialInstance::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

AST · строки 3212–3240

```
3214 Если (bHasStaticPermutationResource)
3216   Объявляет — bool bAnyResources = false;
3217   Если (!CachedMaterialResourcesForCooking.IsEmpty())
3219     Цикл — for (auto Iter = CachedMaterialResourcesForCooking.CreateConstIterator(); Iter; ++Iter)
3221       Перебор — for (const FMaterialResourceForCooking& CookResource : Iter.Value())
3223         Операция — OutDebugInfo << "Resource for platform " << LexToString(CookResource.Platform) << ", IsCachingShaders=" << (CookResource.Resource->IsCachingShaders() ? "true" : "false") << "\n"
3224         Записывает в bAnyResources значение true
3225         Вызывает CookResource.Resource->AppendCompileStateDebugInfo(OutDebugInfo)
3230   Если (!bAnyResources)
3232     Операция — OutDebugInfo << "No resources created\n"
3235 Иначе
3237   Вызывает check(Parent)
3238   Вызывает Parent->AppendCompileStateDebugInfo(OutDebugInfo)
```

<a id="sym-1337073"></a>

## UMaterialInstance::Serialize

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3244 · function

```
void UMaterialInstance::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 3244–3503

```
3246 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
3247 Вызывает SCOPED_LOADTIMER(MaterialInstanceSerializeTime)
3248 Вызывает SCOPE_CYCLE_COUNTER(STAT_MaterialInstance_Serialize)
3250 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
3251 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
3252 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
3253 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
3254 Ветка препроцессора — #if WITH_EDITOR
3255   Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
3256   Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
3259 Ветка препроцессора — #if WITH_EDITOR
3260   Если (Ar.IsSaving() && Ar.IsCooking())
3262     Если (ShouldStripUnusedDefaultTextures())
3264       Вызывает UpdateReferencedDefaultTextures()
3265       Объявляет — constexpr bool bKeepProjectPrivateTextures = false;
3266       Вызывает StripUnusedDefaultTextures(bKeepProjectPrivateTextures)
3268     Иначе
3271       Вызывает ReferencedDefaultTextures.Empty()
3275   Вызывает ResetAllTextureParameterOverrides()
3278 Вызывает Super::Serialize(Ar)
3280 Ветка препроцессора — #if WITH_EDITOR
3281   Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MaterialAttributeLayerParameters)
3284     Перебор — for (FScalarParameterValue& Parameter : ScalarParameterValues)
3286       Записывает в Parameter.ParameterInfo.Name значение Parameter.ParameterName_DEPRECATED
3288     Перебор — for (FVectorParameterValue& Parameter : VectorParameterValues)
3290       Записывает в Parameter.ParameterInfo.Name значение Parameter.ParameterName_DEPRECATED
3292     Перебор — for (FTextureParameterValue& Parameter : TextureParameterValues)
3294       Записывает в Parameter.ParameterInfo.Name значение Parameter.ParameterName_DEPRECATED
3296     Перебор — for (FFontParameterValue& Parameter : FontParameterValues)
3298       Записывает в Parameter.ParameterInfo.Name значение Parameter.ParameterName_DEPRECATED
3302   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::MaterialLayerStacksAreNotParameters)
3304     Вызывает StaticParameters_DEPRECATED.UpdateLegacyMaterialLayersData()
3307   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::TerrainLayerWeightsAreNotParameters)
3309     Вызывает StaticParameters_DEPRECATED.UpdateLegacyTerrainLayerWeightData()
3312   Если (Ar.IsLoading() && !StaticParameters_DEPRECATED.IsEmpty())
3314     Записывает в StaticParametersRuntime значение MoveTemp(StaticParameters_DEPRECATED.GetRuntime())
3315     Записывает в GetEditorOnlyData()->StaticParameters значение MoveTemp(StaticParameters_DEPRECATED.EditorOnly)
3316     Вызывает StaticParameters_DEPRECATED.Empty()
3321 Объявляет — bool bAllowMissingCachedData = false;
3322 Объявляет — bool bSavedCachedData = false;
3323 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::MaterialSavedCachedData)
3326   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3328     Объявляет — const bool bWantToSaveCachedData = Ar.IsCooking();
3329     Ветка препроцессора — #else
3331       Объявляет — const bool bDuplicatingObjectInACookedGame = FPlatformProperties::RequiresCookedData() && (Ar.HasAnyPortFlags(PPF_Duplicate | PPF_AvoidRemoteObjectMigration));
3332       Объявляет — const bool bWantToSaveCachedData = Ar.IsSaving() && bDuplicatingObjectInACookedGame;
3335       Если (bDuplicatingObjectInACookedGame)
3337         Записывает в bAllowMissingCachedData значение true
3340   Если (bWantToSaveCachedData)
3342     Если (CachedData)
3344       Записывает в bSavedCachedData значение true
3346     Иначе
3346       Если (!bAllowMissingCachedData)
3348         Если (!Ar.IsObjectReferenceCollector())
3351           Вызывает checkf(HasAllFlags(RF_ClassDefaultObject), TEXT("Trying to save cooked material instance %s, missing CachedExpressionData"), *GetName())
3356   Операция — Ar << bSavedCachedData
3358 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3359   Если (Ar.IsLoading() && bSavedCachedData_DEPRECATED)
3361     Записывает в bSavedCachedData_DEPRECATED значение false
3362     Записывает в bSavedCachedData значение true
3366 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
3367   Вызывает ensureMsgf(!Ar.IsLoading() || bSavedCachedData || bAllowMissingCachedData, TEXT("MaterialInstance %s must have saved cached data, if editor-only data is not present"), *GetName())
3370 Если (bSavedCachedData)
3372   Если (Ar.IsLoading())
3374     Вызывает CachedData.Reset(new FMaterialInstanceCachedData())
3375     Записывает в bLoadedCachedData значение true
3377   Вызывает check(CachedData)
3378   Объявляет — UScriptStruct* Struct = FMaterialInstanceCachedData::StaticStruct();
3379   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)CachedData.Get(), Struct, nullptr)
3383 Если (bHasStaticPermutationResource)
3385   Если (Ar.UEVer() >= VER_UE4_PURGED_FMATERIAL_COMPILE_OUTPUTS)
3387     Ветка препроцессора — #if WITH_EDITOR
3388       Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MaterialAttributeLayerParameters)
3390         Вызывает StaticParameters_DEPRECATED.SerializeLegacy(Ar)
3391         Записывает в StaticParametersRuntime значение MoveTemp(StaticParameters_DEPRECATED.GetRuntime())
3392         Записывает в GetEditorOnlyData()->StaticParameters значение MoveTemp(StaticParameters_DEPRECATED.EditorOnly)
3396     Вызывает UE::MaterialInterface::Private::SerializeInlineShaderMaps( Ar, LoadedMaterialResources #if WITH_EDITOR , NAME_None , &CachedMaterialResourcesForCooking #else , GetFName() #endif )
3406   Ветка препроцессора — #if WITH_EDITOR
3407     Операция — else { const bool bLoadedByCookedMaterial = FPlatformProperties::RequiresCookedData() || GetPackage()->bIsCookedForEditor
3411     Объявляет — FMaterialResource LegacyResource;
3412     Вызывает LegacyResource.LegacySerialize(Ar)
3414     Объявляет — FMaterialShaderMapId LegacyId;
3415     Вызывает LegacyId.Serialize(Ar, bLoadedByCookedMaterial)
3417     Записывает в StaticParametersRuntime.StaticSwitchParameters значение LegacyId.GetStaticSwitchParameters()
3418     Вызывает TrimToOverriddenOnly(StaticParametersRuntime.StaticSwitchParameters)
3420     Если (IsEditorOnlyDataValid())
3422       Записывает в GetEditorOnlyData()->StaticParameters.StaticComponentMaskParameters значение LegacyId.GetStaticComponentMaskParameters()
3423       Записывает в GetEditorOnlyData()->StaticParameters.TerrainLayerWeightParameters значение LegacyId.GetTerrainLayerWeightParameters()
3424       Вызывает TrimToOverriddenOnly(GetEditorOnlyData()->StaticParameters.StaticComponentMaskParameters)
3426     Фрагмент с неоднозначным синтаксисом — }
3430 Если (Ar.UEVer() >= VER_UE4_MATERIAL_INSTANCE_BASE_PROPERTY_OVERRIDES )
3432   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3433     Если ( Ar.UEVer() < VER_UE4_FIX_MATERIAL_PROPERTY_OVERRIDE_SERIALIZE )
3436       Операция — Ar << bOverrideBaseProperties_DEPRECATED
3437       Объявляет — bool bHasPropertyOverrides = false;
3438       Операция — Ar << bHasPropertyOverrides
3439       Если ( bHasPropertyOverrides )
3441         Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.bOverride_OpacityMaskClipValue)
3442         Операция — Ar << BasePropertyOverrides.OpacityMaskClipValue
3444         Если ( Ar.UEVer() >= VER_UE4_MATERIAL_INSTANCE_BASE_PROPERTY_OVERRIDES_PHASE_2 )
3446           Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.bOverride_BlendMode)
3447           Операция — Ar << BasePropertyOverrides.BlendMode
3448           Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.bOverride_ShadingModel)
3449           Операция — Ar << BasePropertyOverrides.ShadingModel
3450           Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.bOverride_TwoSided)
3451           Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.TwoSided)
3453           Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::MaterialInstanceBasePropertyOverridesThinSurface)
3455             Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.bOverride_bIsThinSurface)
3456             Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.bIsThinSurface)
3458           Если ( Ar.UEVer() >= VER_UE4_MATERIAL_INSTANCE_BASE_PROPERTY_OVERRIDES_DITHERED_LOD_TRANSITION )
3460             Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.bOverride_DitheredLODTransition)
3461             Вызывает FArchive_Serialize_BitfieldBool(Ar, BasePropertyOverrides.DitheredLODTransition)
3464           Если ( Ar.UEVer() < VER_UE4_STATIC_SHADOW_DEPTH_MAPS )
3467             Выбор ветви — switch( BasePropertyOverrides.ShadingModel )
3469               Ветка MSM_Unlit
3469                 Записывает в BasePropertyOverrides.ShadingModel значение MSM_DefaultLit
3469                 Выходит из ближайшего цикла или switch — break;
3470               Ветка MSM_DefaultLit
3470                 Записывает в BasePropertyOverrides.ShadingModel значение MSM_Unlit
3470                 Выходит из ближайшего цикла или switch — break;
3478 Ветка препроцессора — #if WITH_EDITOR
3479   Если (Ar.IsSaving() && Ar.IsCooking() && Ar.IsPersistent() && !Ar.IsObjectReferenceCollector() && FShaderLibraryCooker::NeedsShaderStableKeys(EShaderPlatform::SP_NumPlatforms))
3481     Вызывает SaveShaderStableKeys(Ar.CookingTarget())
3485 Если (Ar.IsSaving() && Ar.IsCooking())
3487   Вызывает ValidateTextureOverrides(GMaxRHIShaderPlatform)
3490 Ветка препроцессора — #if WITH_EDITOR
3492   Если (Ar.IsSaving() && Ar.IsCooking() && ShouldStripUnusedDefaultTextures())
3494     Вызывает ReferencedDefaultTextures.Empty()
3497   Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AddPhysMatOverrideFlag)
3500     Записывает в bOverridePhysMaterial значение bool(PhysMaterial)
```

<a id="sym-1337074"></a>

## UMaterialInstance::PostDuplicate

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3505 · function

```
void UMaterialInstance::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 3505–3512

```
3507 Вызывает Super::PostDuplicate(bDuplicateForPIE)
3509 Ветка препроцессора — #if WITH_EDITOR
3510   Вызывает ValidateStaticPermutationAllowed()
```

<a id="sym-1337075"></a>

## UMaterialInstance::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3514 · function

```
void UMaterialInstance::PostLoad()
```

AST с фрагментами · строки 3514–3764

```
3516 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
3517 Вызывает SCOPED_LOADTIMER(MaterialInstancePostLoad)
3519 Ветка препроцессора — #if WITH_EDITORONLY_DATA // fixup serialization before everything else
3520   Если (IsEditorOnlyDataValid() && !GetEditorOnlyData()->StaticParameters.StaticSwitchParameters_DEPRECATED.IsEmpty())
3522     Вызывает ensure(StaticParametersRuntime.StaticSwitchParameters.IsEmpty())
3523     Записывает в StaticParametersRuntime.StaticSwitchParameters значение MoveTemp(GetEditorOnlyData()->StaticParameters.StaticSwitchParameters_DEPRECATED)
3527 Вызывает Super::PostLoad()
3529 Ветка препроцессора — #if WITH_EDITOR
3531   Перебор — for (FScalarParameterValue& ScalarParam : ScalarParameterValues)
3533     Если (ScalarParam.AtlasData.bIsUsedAsAtlasPosition)
3535       Объявляет — UCurveLinearColorAtlas* Atlas = Cast<UCurveLinearColorAtlas>(ScalarParam.AtlasData.Atlas.Get());
3536       Объявляет — UCurveLinearColor* Curve = Cast<UCurveLinearColor>(ScalarParam.AtlasData.Curve.Get());
3537       Если (Curve && Atlas)
3539         Вызывает Curve->ConditionalPostLoad()
3540         Вызывает Atlas->ConditionalPostLoad()
3541         Объявляет — int32 Index = Atlas->GradientCurves.Find(Curve);
3542         Если (Index != INDEX_NONE)
3544           Записывает в ScalarParam.ParameterValue значение (float)Index
3551 Если (FApp::CanEverRender())
3554   Вызывает ProcessSerializedInlineShaderMaps(this, LoadedMaterialResources, StaticPermutationMaterialResources)
3556 Иначе
3559   Перебор — for (FMaterialResource& LoadedResource : LoadedMaterialResources)
3561     Вызывает LoadedResource.DiscardShaderMap()
3565 Вызывает LoadedMaterialResources.Empty()
3567 Вызывает NaniteOverrideMaterial.FixupLegacySoftReference(this)
3569 Вызывает AssertDefaultMaterialsPostLoaded()
3572 Если (Parent)
3574   Вызывает Parent->ConditionalPostLoad()
3577 Ветка препроцессора — #if WITH_EDITOR
3578   Вызывает ValidateStaticPermutationAllowed()
3582 Вызывает UpdateParameters()
3585 Цикл — for( int32 ValueIndex=0; ValueIndex<TextureParameterValues.Num(); ValueIndex++ )
3588   Объявляет — UTexture* Texture = TextureParameterValues[ValueIndex].ParameterValue;
3589   Если ( Texture )
3591     Вызывает Texture->ConditionalPostLoad()
3596 Цикл — for( int32 ValueIndex=0; ValueIndex<TextureCollectionParameterValues.Num(); ValueIndex++ )
3599   Объявляет — UTextureCollection* TextureCollection = TextureCollectionParameterValues[ValueIndex].ParameterValue;
3600   Если ( TextureCollection)
3602     Вызывает TextureCollection->ConditionalPostLoad()
3607 Цикл — for (int32 ValueIndex = 0; ValueIndex < ParameterCollectionParameterValues.Num(); ValueIndex++)
3610   Объявляет — UMaterialParameterCollection* Collection = ParameterCollectionParameterValues[ValueIndex].ParameterValue;
3611   Если (Collection)
3613     Вызывает Collection->ConditionalPostLoad()
3618 Цикл — for (int32 ValueIndex = 0; ValueIndex < RuntimeVirtualTextureParameterValues.Num(); ValueIndex++)
3621   Объявляет — URuntimeVirtualTexture* Value = RuntimeVirtualTextureParameterValues[ValueIndex].ParameterValue;
3622   Если (Value)
3624     Вызывает Value->ConditionalPostLoad()
3629 Цикл — for (int32 ValueIndex = 0; ValueIndex < SparseVolumeTextureParameterValues.Num(); ValueIndex++)
3632   Объявляет — USparseVolumeTexture* Value = SparseVolumeTextureParameterValues[ValueIndex].ParameterValue;
3633   Если (Value)
3635     Вызывает Value->ConditionalPostLoad()
3640 Цикл — for( int32 ValueIndex=0; ValueIndex < FontParameterValues.Num(); ValueIndex++ )
3643   Объявляет — UFont* Font = FontParameterValues[ValueIndex].FontValue;
3644   Если ( Font )
3646     Вызывает Font->ConditionalPostLoad()
3651 Если (StaticParametersRuntime.bHasMaterialLayers)
3653   Перебор — for (UMaterialFunctionInterface* Dependency : StaticParametersRuntime.MaterialLayers.Layers)
3655     Если (Dependency)
3657       Вызывает Dependency->ConditionalPostLoad()
3661   Перебор — for (UMaterialFunctionInterface* Dependency : StaticParametersRuntime.MaterialLayers.Blends)
3663     Если (Dependency)
3665       Вызывает Dependency->ConditionalPostLoad()
3670 Перебор — for (UObject* Texture : ReferencedDefaultTextures)
3672   Если (Texture)
3674     Вызывает Texture->ConditionalPostLoad()
3678 Ветка препроцессора — #if !WITH_EDITOR
3680   Вызывает FilterOutPlatformShadingModels(GMaxRHIShaderPlatform, ShadingModels)
3683 Ветка препроцессора — #if WITH_EDITOR
3684   Вызывает UpdateCachedData()
3688 Вызывает PropagateDataToMaterialProxy()
3690 Вложенное определение — STAT(double MaterialLoadTime = 0);
3721 Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_MaterialLoading,(float)MaterialLoadTime)
3723 Если (GIsEditor && GEngine != NULL && !IsTemplate() && Parent)
3726   Вызывает UpdateLightmassTextureTracking()
3730 Если (GetLinker() && GetLinker()->UEVer() < VER_UE4_BUMPED_MATERIAL_EXPORT_GUIDS)
3732   Объявляет — extern TMap<FGuid, UMaterialInterface*> LightingGuidFixupMap;
3733   Объявляет — UMaterialInterface** ExistingMaterial = LightingGuidFixupMap.Find(GetLightingGuid());
3735   Если (ExistingMaterial)
3737     Вызывает SetLightingGuid()
3740   Вызывает LightingGuidFixupMap.Add(GetLightingGuid(), this)
3743 Если (IsPSOShaderPreloadingEnabled())
3747   Если (IsUIMaterial() || IsDeferredDecal() || IsPostProcessMaterial() || IsLightFunctionMaterial())
3749     Объявляет — FGraphEventArray Unused;
3750     Вызывает PreloadMaterialShaderMap(GetMaterialResource(GMaxRHIShaderPlatform), Unused)
3753 Иначе
3753   Если (IsDeferredDecal() || IsUIMaterial() || IsPostProcessMaterial() || IsLightFunctionMaterial())
3755     Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
3756     Объявляет — FPSOPrecacheVertexFactoryDataList VertexFactoryDataList;
3757     Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType))
3758     Объявляет — FPSOPrecacheParams PSOPrecacheParams;
3759     Вызывает PrecachePSOs(VertexFactoryDataList, PSOPrecacheParams, EPSOPrecachePriority::High, MaterialPSOPrecacheRequestIDs)
3763 Вызывает CacheTexturesSamplingInfo()
```

<a id="sym-1337076"></a>

## UMaterialInstance::IsStaticPermutationAllowedForCandidateParent

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3768 · function

```
bool UMaterialInstance::IsStaticPermutationAllowedForCandidateParent(UMaterialInterface * CandidateParent) const
```

AST · строки 3768–3813

```
3771 Если (!CandidateParent || !bEnableRestrictiveMaterialMode)
3773   Возвращает true
3779 Объявляет — UMaterialInstance* ParentAsInstance = Cast<UMaterialInstance>(CandidateParent);
3780 Если (ParentAsInstance && !IsStaticPermutationAllowedForCandidateParent(ParentAsInstance->Parent))
3782   Вызывает UE_LOGF(LogMaterial, Warning, "MaterialInstance '%ls' cannot allow static parameter permutations because its parent '%ls' ultimately derives from a restricted material.", *this->GetName(), *CandidateParent->GetName())
3789 Если (CandidateParent->bIncludedInBaseGame)
3791   Возвращает true
3795 Объявляет — UMaterial* ParentAsMaterial = Cast<UMaterial>(CandidateParent);
3796 Если (ParentAsMaterial && ParentAsMaterial->bUsedAsSpecialEngineMaterial)
3798   Возвращает true
3802 Объявляет — UPackage* Package = GetPackage();
3804 Если (Package->HasAnyPackageFlags(PKG_Cooked) // If this material instance package is cooked || Package == GetTransientPackage() // Or if this material instance is transient || !CandidateParent->GetPackage()->HasAnyPackageFlags(PKG_Cooked))
3808   Возвращает true
3812 Возвращает false
```

<a id="sym-1337077"></a>

## UMaterialInstance::ValidateStaticPermutationAllowed

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3815 · function

```
void UMaterialInstance::ValidateStaticPermutationAllowed()
```

AST · строки 3815–3838

```
3817 Объявляет — const UMaterialInterface* PrevParent = Parent;
3820 Записывает в bDisallowStaticParameterPermutations значение !IsStaticPermutationAllowedForCandidateParent(Parent)
3823 Если (bHasStaticPermutationResource && bDisallowStaticParameterPermutations)
3826   Вызывает UE_LOGF(LogMaterial, Warning, "Material instance '%ls' with cooked non-user non-base parent material '%ls' is not allowed to create new shader permutations. Setting parent to null.", *GetName(), *PrevParent->GetName())
3828   Вызывает SetParentInternal(nullptr, true)
3829   Записывает в bDisallowStaticParameterPermutations значение false
3833 Если (bDisallowStaticParameterPermutations)
3835   Вызывает StaticParametersRuntime.Empty()
3836   Записывает в bHasStaticPermutationResource значение false
```

<a id="sym-1337078"></a>

## UMaterialInstance::DeclareConstructClasses

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3843 · function

```
void UMaterialInstance::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 3843–3847

```
3845 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
3846 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UMaterialInstanceEditorOnlyData::StaticClass()))
```

<a id="sym-1337079"></a>

## UMaterialInstance::BeginDestroy

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3850 · function

```
void UMaterialInstance::BeginDestroy()
```

AST · строки 3850–3898

```
3852 Ветка препроцессора — #if WITH_ODSC
3853   Вызывает FODSCManager::UnregisterMaterialInstance(this)
3856 Объявляет — TArray<TRefCountPtr<FMaterialResource>> ResourcesToDestroy;
3857 Перебор — for (FMaterialResource* CurrentResource : StaticPermutationMaterialResources)
3859   Вызывает CurrentResource->SetOwnerBeginDestroyed()
3860   Если (CurrentResource->PrepareDestroy_GameThread())
3862     Вызывает ResourcesToDestroy.Add(CurrentResource)
3866 Вызывает Super::BeginDestroy()
3868 Если (RenderProxy || ResourcesToDestroy.Num() > 0)
3870   Вызывает ENQUEUE_RENDER_COMMAND(BeginDestroyCommand)( [ResourcesToDestroy = MoveTemp(ResourcesToDestroy), this](FRHICommandListImmediate& RHICmdList) mutable { if (RenderProxy) { RenderProxy->MarkForGarbageCollection(); RenderProxy->ReleaseResource(); } for (FMaterialResource* CurrentResource : ResourcesToDestroy) { CurrentResource->PrepareDestroy_RenderThread(); } // Clear all references before assigning the atomic state below. ResourcesToDestroy.Empty(); // And remove from deferred uniform expression cache queue if it's in that if (bCachingUniformExpressions) { RenderProxy->CancelCacheUniformExpressions(); bCachingUniformExpressions = false; } // Clear flag set when Resource was created bResourceCreated = false; })
```

<a id="sym-1337080"></a>

## UMaterialInstance::BeginDestroy::__anon5823658d0902

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3872 · function

```
UMaterialInstance::BeginDestroy::__anon5823658d0902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3872–3896

```
3871 Захват лямбды — [ResourcesToDestroy = MoveTemp(ResourcesToDestroy), this]
3873 Если (RenderProxy)
3875   Вызывает RenderProxy->MarkForGarbageCollection()
3876   Вызывает RenderProxy->ReleaseResource()
3879 Перебор — for (FMaterialResource* CurrentResource : ResourcesToDestroy)
3881   Вызывает CurrentResource->PrepareDestroy_RenderThread()
3885 Вызывает ResourcesToDestroy.Empty()
3888 Если (bCachingUniformExpressions)
3890   Вызывает RenderProxy->CancelCacheUniformExpressions()
3891   Записывает в bCachingUniformExpressions значение false
3895 Записывает в bResourceCreated значение false
```

<a id="sym-1337081"></a>

## UMaterialInstance::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3900 · function

```
bool UMaterialInstance::IsReadyForFinishDestroy()
```

AST · строки 3900–3905

```
3902 Объявляет — bool bIsReady = Super::IsReadyForFinishDestroy();
3904 Возвращает bIsReady && !bResourceCreated
```

<a id="sym-1337082"></a>

## UMaterialInstance::FinishDestroy

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3907 · function

```
void UMaterialInstance::FinishDestroy()
```

AST · строки 3907–3932

```
3909 Если (!HasAnyFlags(RF_ClassDefaultObject))
3911   Если (RenderProxy)
3913     Вызывает RenderProxy->GameThread_Destroy()
3914     Записывает в RenderProxy значение nullptr
3918 Перебор — for (FMaterialResource* CurrentResource : StaticPermutationMaterialResources)
3920   Операция — delete CurrentResource
3922 Вызывает StaticPermutationMaterialResources.Empty()
3923 Ветка препроцессора — #if WITH_EDITOR
3924   Если (!GExitPurge)
3926     Вызывает ClearAllCachedCookedPlatformData()
3929 Вызывает CachedData.Reset()
3931 Вызывает Super::FinishDestroy()
```

<a id="sym-1337083"></a>

## UMaterialInstance::AddReferencedObjects

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3934 · function

```
void UMaterialInstance::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 3934–3947

```
3936 Объявляет — UMaterialInstance* This = CastChecked<UMaterialInstance>(InThis);
3938 Если (This->bHasStaticPermutationResource)
3940   Перебор — for (FMaterialResource* CurrentResource : This->StaticPermutationMaterialResources)
3942     Вызывает CurrentResource->AddReferencedObjects(Collector)
3946 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1337084"></a>

## UMaterialInstance::SetParentInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 3949 · function

```
bool UMaterialInstance::SetParentInternal(UMaterialInterface * NewParent,bool RecacheShaders)
```

AST · строки 3949–4015

```
3951 Объявляет — bool bSetParent = false;
3952 Если (!Parent || Parent != NewParent)
3955   Объявляет — UMaterialInstance* ParentAsMaterialInstance = Cast<UMaterialInstance>(NewParent);
3957   Если (ParentAsMaterialInstance != nullptr && ParentAsMaterialInstance->IsChildOf(this))
3959     Вызывает UE_LOGF(LogMaterial, Warning, "%ls is not a valid parent for %ls as it is already a child of this material instance.", *ParentAsMaterialInstance->GetFullName(), *GetFullName())
3963   Иначе
3963     Если (NewParent && !NewParent->IsA(UMaterial::StaticClass()) && !NewParent->IsA(UMaterialInstanceConstant::StaticClass()))
3967       Вызывает UE_LOGF(LogMaterial, Warning, "%ls is not a valid parent for %ls. Only Materials and MaterialInstanceConstants are valid parents for a material instance. Outer is %ls", *NewParent->GetFullName(), *GetFullName(), *GetNameSafe(GetOuter()))
3972     Иначе
3974       Записывает в Parent значение NewParent
3975       Записывает в bSetParent значение true
3977       Ветка препроцессора — #if WITH_EDITOR
3979         Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
3982       Если ( Parent )
3987         Вызывает Parent->ConditionalPostLoad()
3991   Если (bSetParent && RecacheShaders)
3994     Если (StaticPermutationMaterialResources.Num() > 0)
3996       Объявляет — FMaterialResourceDeferredDeletionArray ResourcesToFree;
3997       Записывает в ResourcesToFree значение MoveTemp(StaticPermutationMaterialResources)
3998       Вызывает FMaterial::DeferredDeleteArray(ResourcesToFree)
3999       Вызывает StaticPermutationMaterialResources.Reset()
4001     Вызывает InitStaticPermutation()
4003   Иначе
4005     Вызывает InitResources()
4009 Если (bSetParent)
4011   Вызывает OnBaseMaterialSetEvent.Broadcast(this)
4014 Возвращает bSetParent
```

<a id="sym-1337085"></a>

## UMaterialInstance::SetVectorParameterByIndexInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4017 · function

```
bool UMaterialInstance::SetVectorParameterByIndexInternal(int32 ParameterIndex,FLinearColor Value)
```

AST · строки 4017–4033

```
4019 Объявляет — FVectorParameterValue* ParameterValue = GameThread_FindParameterByIndex(VectorParameterValues, ParameterIndex);
4020 Если (ParameterValue == nullptr)
4022   Возвращает false
4025 Если (ParameterValue->ParameterValue != Value)
4027   Записывает в ParameterValue->ParameterValue значение Value
4029   Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
4032 Возвращает true
```

<a id="sym-1337086"></a>

## FMaterialInstanceParameterUpdateContext::FMaterialInstanceParameterUpdateContext

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4036 · function

```
FMaterialInstanceParameterUpdateContext::FMaterialInstanceParameterUpdateContext(UMaterialInstance * InInstance,EMaterialInstanceClearParameterFlag InFlags)
```

AST · строки 4036–4055

```
4037 Инициализирует — : Instance(InInstance) , bForceStaticPermutationUpdate(false)
4040 Вызывает check(InInstance)
4041 Объявляет — EMaterialInstanceClearParameterFlag Flags = InFlags;
4042 Если (EnumHasAnyFlags(Flags, EMaterialInstanceClearParameterFlag::Static))
4045   Обновляет Flags операцией &= с ~EMaterialInstanceClearParameterFlag::Static
4047 Иначе
4049   Вызывает InInstance->GetStaticParameterValues(StaticParameters)
4052 Записывает в BasePropertyOverrides значение InInstance->BasePropertyOverrides
4054 Вызывает InInstance->ClearParameterValuesInternal(Flags)
```

<a id="sym-1337087"></a>

## FMaterialInstanceParameterUpdateContext::~FMaterialInstanceParameterUpdateContext

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4057 · function

```
FMaterialInstanceParameterUpdateContext::~FMaterialInstanceParameterUpdateContext()
```

Передаёт управление Instance->UpdateStaticPermutation с аргументами StaticParameters, BasePropertyOverrides, bForceStaticPermutationUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 4057–4060

```
4059 Вызывает Instance->UpdateStaticPermutation(StaticParameters, BasePropertyOverrides, bForceStaticPermutationUpdate)
```

<a id="sym-1337088"></a>

## FMaterialInstanceParameterUpdateContext::SetParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4062 · function

```
void FMaterialInstanceParameterUpdateContext::SetParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta,EMaterialSetParameterValueFlags Flags)
```

AST · строки 4062–4073

```
4064 Если (IsStaticMaterialParameter(Meta.Value.Type))
4067   Вызывает StaticParameters.SetParameterValue(ParameterInfo, Meta, Flags)
4069 Иначе
4071   Вызывает Instance->SetParameterValueInternal(ParameterInfo, Meta, Flags)
```

<a id="sym-1337089"></a>

## FMaterialInstanceParameterUpdateContext::SetForceStaticPermutationUpdate

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4075 · function

```
void FMaterialInstanceParameterUpdateContext::SetForceStaticPermutationUpdate(bool bValue)
```

Выполняет присваивание bForceStaticPermutationUpdate из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4075–4078

```
4077 Записывает в bForceStaticPermutationUpdate значение bValue
```

<a id="sym-1337090"></a>

## FMaterialInstanceParameterUpdateContext::SetBasePropertyOverrides

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4080 · function

```
void FMaterialInstanceParameterUpdateContext::SetBasePropertyOverrides(const FMaterialInstanceBasePropertyOverrides & InValue)
```

Выполняет присваивание BasePropertyOverrides из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4080–4083

```
4082 Записывает в BasePropertyOverrides значение InValue
```

<a id="sym-1337091"></a>

## FMaterialInstanceParameterUpdateContext::SetMaterialLayers

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4085 · function

```
void FMaterialInstanceParameterUpdateContext::SetMaterialLayers(const FMaterialLayersFunctions & InValue)
```

AST · строки 4085–4091

```
4087 Записывает в StaticParameters.bHasMaterialLayers значение true
4088 Записывает в StaticParameters.MaterialLayers значение InValue.GetRuntime()
4089 Записывает в StaticParameters.EditorOnly.MaterialLayers значение InValue.EditorOnly
4090 Вызывает StaticParameters.Validate()
```

<a id="sym-1337092"></a>

## UMaterialInstance::ReserveParameterValuesInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4094 · function

```
void UMaterialInstance::ReserveParameterValuesInternal(EMaterialParameterType Type,int32 Capacity)
```

AST · строки 4094–4109

```
4096 Выбор ветви — switch (Type)
4098   Ветка EMaterialParameterType::Scalar
4098     Вызывает ScalarParameterValues.Reserve(Capacity)
4098     Выходит из ближайшего цикла или switch — break;
4099   Ветка EMaterialParameterType::Vector
4099     Вызывает VectorParameterValues.Reserve(Capacity)
4099     Выходит из ближайшего цикла или switch — break;
4100   Ветка EMaterialParameterType::DoubleVector
4100     Вызывает DoubleVectorParameterValues.Reserve(Capacity)
4100     Выходит из ближайшего цикла или switch — break;
4101   Ветка EMaterialParameterType::Texture
4101     Вызывает TextureParameterValues.Reserve(Capacity)
4101     Выходит из ближайшего цикла или switch — break;
4102   Ветка EMaterialParameterType::TextureCollection
4102     Вызывает TextureCollectionParameterValues.Reserve(Capacity)
4102     Выходит из ближайшего цикла или switch — break;
4103   Ветка EMaterialParameterType::ParameterCollection
4103     Вызывает ParameterCollectionParameterValues.Reserve(Capacity)
4103     Выходит из ближайшего цикла или switch — break;
4104   Ветка EMaterialParameterType::Font
4104     Вызывает FontParameterValues.Reserve(Capacity)
4104     Выходит из ближайшего цикла или switch — break;
4105   Ветка EMaterialParameterType::RuntimeVirtualTexture
4105     Вызывает RuntimeVirtualTextureParameterValues.Reserve(Capacity)
4105     Выходит из ближайшего цикла или switch — break;
4106   Ветка EMaterialParameterType::SparseVolumeTexture
4106     Вызывает SparseVolumeTextureParameterValues.Reserve(Capacity)
4106     Выходит из ближайшего цикла или switch — break;
4107   Ветка default
4107     Вызывает checkNoEntry()
```

<a id="sym-1337093"></a>

## UMaterialInstance::AddParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4111 · function

```
void UMaterialInstance::AddParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta,EMaterialSetParameterValueFlags Flags)
```

AST · строки 4111–4140

```
4113 Объявляет — const bool bUseAtlas = EnumHasAnyFlags(Flags, EMaterialSetParameterValueFlags::SetCurveAtlas);
4114 Объявляет — const FMaterialParameterValue& Value = Meta.Value;
4115 Объявляет — FScalarParameterAtlasInstanceData AtlasData;
4116 Выбор ветви — switch (Value.Type)
4118   Ветка EMaterialParameterType::Scalar
4119   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4120     Если (bUseAtlas)
4122       Записывает в AtlasData.bIsUsedAsAtlasPosition значение Meta.bUsedAsAtlasPosition
4123       Записывает в AtlasData.Atlas значение Meta.ScalarAtlas
4124       Записывает в AtlasData.Curve значение Meta.ScalarCurve
4127   Вызывает ScalarParameterValues.Emplace(ParameterInfo, Value.AsScalar(), AtlasData)
4128   Выходит из ближайшего цикла или switch — break;
4129   Ветка EMaterialParameterType::Vector
4129     Вызывает VectorParameterValues.Emplace(ParameterInfo, Value.AsLinearColor())
4129     Выходит из ближайшего цикла или switch — break;
4130   Ветка EMaterialParameterType::DoubleVector
4130     Вызывает DoubleVectorParameterValues.Emplace(ParameterInfo, Value.AsVector4d())
4130     Выходит из ближайшего цикла или switch — break;
4131   Ветка EMaterialParameterType::Texture
4131     Вызывает TextureParameterValues.Emplace(ParameterInfo, Value.Texture)
4131     Выходит из ближайшего цикла или switch — break;
4132   Ветка EMaterialParameterType::TextureCollection
4132     Вызывает TextureCollectionParameterValues.Emplace(ParameterInfo, Value.TextureCollection)
4132     Выходит из ближайшего цикла или switch — break;
4133   Ветка EMaterialParameterType::ParameterCollection
4133     Вызывает ParameterCollectionParameterValues.Emplace(ParameterInfo, Value.ParameterCollection)
4133     Выходит из ближайшего цикла или switch — break;
4134   Ветка EMaterialParameterType::Font
4134     Вызывает FontParameterValues.Emplace(ParameterInfo, Value.Font.Value, Value.Font.Page)
4134     Выходит из ближайшего цикла или switch — break;
4135   Ветка EMaterialParameterType::RuntimeVirtualTexture
4135     Вызывает RuntimeVirtualTextureParameterValues.Emplace(ParameterInfo, Value.RuntimeVirtualTexture)
4135     Выходит из ближайшего цикла или switch — break;
4136   Ветка EMaterialParameterType::SparseVolumeTexture
4136     Вызывает SparseVolumeTextureParameterValues.Emplace(ParameterInfo, Value.SparseVolumeTexture)
4136     Выходит из ближайшего цикла или switch — break;
4137   Ветка EMaterialParameterType::StaticSwitch
4137     Выходит из ближайшего цикла или switch — break;
4138   Ветка default
4138     Вызывает checkNoEntry()
```

<a id="sym-1337094"></a>

## UMaterialInstance::SetParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4142 · function

```
void UMaterialInstance::SetParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta,EMaterialSetParameterValueFlags Flags)
```

AST · строки 4142–4170

```
4144 Объявляет — const bool bUseAtlas = EnumHasAnyFlags(Flags, EMaterialSetParameterValueFlags::SetCurveAtlas);
4145 Объявляет — const FMaterialParameterValue& Value = Meta.Value;
4146 Объявляет — FScalarParameterAtlasInstanceData AtlasData;
4147 Выбор ветви — switch (Value.Type)
4149   Ветка EMaterialParameterType::Scalar
4150   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4151     Если (bUseAtlas)
4153       Записывает в AtlasData.bIsUsedAsAtlasPosition значение Meta.bUsedAsAtlasPosition
4154       Записывает в AtlasData.Atlas значение Meta.ScalarAtlas
4155       Записывает в AtlasData.Curve значение Meta.ScalarCurve
4158   Вызывает SetScalarParameterValueInternal(ParameterInfo, Value.AsScalar(), bUseAtlas, AtlasData)
4159   Выходит из ближайшего цикла или switch — break;
4160   Ветка EMaterialParameterType::Vector
4160     Вызывает SetVectorParameterValueInternal(ParameterInfo, Value.AsLinearColor())
4160     Выходит из ближайшего цикла или switch — break;
4161   Ветка EMaterialParameterType::DoubleVector
4161     Вызывает SetDoubleVectorParameterValueInternal(ParameterInfo, Value.AsVector4d())
4161     Выходит из ближайшего цикла или switch — break;
4162   Ветка EMaterialParameterType::Texture
4162     Вызывает SetTextureParameterValueInternal(ParameterInfo, Value.Texture)
4162     Выходит из ближайшего цикла или switch — break;
4163   Ветка EMaterialParameterType::TextureCollection
4163     Вызывает SetTextureCollectionParameterValueInternal(ParameterInfo, Value.TextureCollection)
4163     Выходит из ближайшего цикла или switch — break;
4164   Ветка EMaterialParameterType::Font
4164     Вызывает SetFontParameterValueInternal(ParameterInfo, Value.Font.Value, Value.Font.Page)
4164     Выходит из ближайшего цикла или switch — break;
4165   Ветка EMaterialParameterType::RuntimeVirtualTexture
4165     Вызывает SetRuntimeVirtualTextureParameterValueInternal(ParameterInfo, Value.RuntimeVirtualTexture)
4165     Выходит из ближайшего цикла или switch — break;
4166   Ветка EMaterialParameterType::SparseVolumeTexture
4166     Вызывает SetSparseVolumeTextureParameterValueInternal(ParameterInfo, Value.SparseVolumeTexture)
4166     Выходит из ближайшего цикла или switch — break;
4167   Ветка EMaterialParameterType::ParameterCollection
4167     Вызывает SetParameterCollectionParameterValueInternal(ParameterInfo, Value.ParameterCollection)
4167     Выходит из ближайшего цикла или switch — break;
4168   Ветка default
4168     Вызывает checkNoEntry()
```

<a id="sym-1337095"></a>

## UMaterialInstance::SetVectorParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4172 · function

```
void UMaterialInstance::SetVectorParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,FLinearColor Value)
```

AST · строки 4172–4195

```
4174 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4176 Объявляет — FVectorParameterValue* ParameterValue = GameThread_FindParameterByName(VectorParameterValues, ParameterInfo);
4178 Объявляет — bool bForceUpdate = false;
4179 Если (!ParameterValue)
4182   Записывает в ParameterValue значение new(VectorParameterValues) FVectorParameterValue
4183   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4184   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4185   Записывает в bForceUpdate значение true
4189 Если (bForceUpdate || ParameterValue->ParameterValue != Value)
4191   Записывает в ParameterValue->ParameterValue значение Value
4193   Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
```

<a id="sym-1337096"></a>

## UMaterialInstance::SetDoubleVectorParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4197 · function

```
void UMaterialInstance::SetDoubleVectorParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,FVector4d Value)
```

AST · строки 4197–4220

```
4199 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4201 Объявляет — FDoubleVectorParameterValue* ParameterValue = GameThread_FindParameterByName(DoubleVectorParameterValues, ParameterInfo);
4203 Объявляет — bool bForceUpdate = false;
4204 Если (!ParameterValue)
4207   Записывает в ParameterValue значение new(DoubleVectorParameterValues) FDoubleVectorParameterValue
4208   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4209   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4210   Записывает в bForceUpdate значение true
4214 Если (bForceUpdate || ParameterValue->ParameterValue != Value)
4216   Записывает в ParameterValue->ParameterValue значение Value
4218   Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
```

<a id="sym-1337097"></a>

## UMaterialInstance::SetScalarParameterByIndexInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4222 · function

```
bool UMaterialInstance::SetScalarParameterByIndexInternal(int32 ParameterIndex,float Value)
```

AST · строки 4222–4238

```
4224 Объявляет — FScalarParameterValue* ParameterValue = GameThread_FindParameterByIndex(ScalarParameterValues, ParameterIndex);
4225 Если (ParameterValue == nullptr)
4227   Возвращает false
4230 Если (ParameterValue->ParameterValue != Value)
4232   Записывает в ParameterValue->ParameterValue значение Value
4234   Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
4237 Возвращает true
```

<a id="sym-1337098"></a>

## UMaterialInstance::SetScalarParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4240 · function

```
void UMaterialInstance::SetScalarParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,float Value,bool bUseAtlas,FScalarParameterAtlasInstanceData AtlasData)
```

AST · строки 4240–4281

```
4242 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4244 Объявляет — FScalarParameterValue* ParameterValue = GameThread_FindParameterByName(ScalarParameterValues, ParameterInfo);
4246 Объявляет — bool bForceUpdate = false;
4247 Если (!ParameterValue)
4250   Записывает в ParameterValue значение new(ScalarParameterValues) FScalarParameterValue
4251   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4252   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4253   Записывает в bForceUpdate значение true
4256 Объявляет — float ValueToSet = Value;
4257 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4258   Если (bUseAtlas)
4260     Объявляет — UCurveLinearColorAtlas* Atlas = Cast<UCurveLinearColorAtlas>(AtlasData.Atlas.Get());
4261     Объявляет — UCurveLinearColor* Curve = Cast<UCurveLinearColor>(AtlasData.Curve.Get());
4262     Если (Atlas && Curve)
4264       Объявляет — int32 Index = Atlas->GradientCurves.Find(Curve);
4265       Если (Index != INDEX_NONE)
4267         Записывает в ValueToSet значение (float)Index
4270     Записывает в ParameterValue->AtlasData значение AtlasData
4275 Если (bForceUpdate || ParameterValue->ParameterValue != ValueToSet)
4277   Записывает в ParameterValue->ParameterValue значение ValueToSet
4279   Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
```

<a id="sym-1337099"></a>

## UMaterialInstance::SetScalarParameterAtlasInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4284 · function

```
void UMaterialInstance::SetScalarParameterAtlasInternal(const FMaterialParameterInfo & ParameterInfo,FScalarParameterAtlasInstanceData AtlasData)
```

AST · строки 4284–4313

```
4286 Объявляет — FScalarParameterValue* ParameterValue = GameThread_FindParameterByName(ScalarParameterValues, ParameterInfo);
4288 Если (ParameterValue)
4290   Записывает в ParameterValue->AtlasData значение AtlasData
4291   Объявляет — UCurveLinearColorAtlas* Atlas = Cast<UCurveLinearColorAtlas>(AtlasData.Atlas.Get());
4292   Объявляет — UCurveLinearColor* Curve = Cast<UCurveLinearColor>(AtlasData.Curve.Get());
4293   Если (!Atlas || !Curve)
4295     Завершает вызов без значения
4297   Объявляет — int32 Index = Atlas->GradientCurves.Find(Curve);
4298   Если (Index == INDEX_NONE)
4300     Завершает вызов без значения
4303   Объявляет — float NewValue = (float)Index;
4306   Если (ParameterValue->ParameterValue != NewValue)
4308     Записывает в ParameterValue->ParameterValue значение NewValue
4310     Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
```

<a id="sym-1337100"></a>

## UMaterialInstance::SetTextureParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4316 · function

```
void UMaterialInstance::SetTextureParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,UTexture * Value)
```

AST · строки 4316–4357

```
4318 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4320 Если (Value)
4322   Вызывает Value->ConditionalPostLoad()
4325 Объявляет — FTextureParameterValue* ParameterValue = GameThread_FindParameterByName(TextureParameterValues, ParameterInfo);
4327 Объявляет — bool bForceUpdate = false;
4328 Если (!ParameterValue)
4331   Записывает в ParameterValue значение new(TextureParameterValues) FTextureParameterValue
4332   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4333   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4334   Записывает в bForceUpdate значение true
4338 Если (bForceUpdate || ParameterValue->ParameterValue != Value)
4341   Если (Value && ensureMsgf(Value->IsA(UTexture::StaticClass()), TEXT("Expecting a UTexture! Value='%s' class='%s'"), *Value->GetName(), *Value->GetClass()->GetName()))
4343     Записывает в ParameterValue->ParameterValue значение Value
4344     Вызывает Value->AddToCluster(this, true)
4346     Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
4350     Вызывает CacheTexturesSamplingInfo()
4352     Ветка препроцессора — #if WITH_EDITOR
4353       Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
```

<a id="sym-1337101"></a>

## UMaterialInstance::SetTextureCollectionParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4359 · function

```
void UMaterialInstance::SetTextureCollectionParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,UTextureCollection * Value)
```

AST · строки 4359–4396

```
4361 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4363 Если (Value)
4365   Вызывает Value->ConditionalPostLoad()
4368 Объявляет — FTextureCollectionParameterValue* ParameterValue = GameThread_FindParameterByName(TextureCollectionParameterValues, ParameterInfo);
4370 Объявляет — bool bForceUpdate = false;
4371 Если (!ParameterValue)
4374   Записывает в ParameterValue значение new(TextureCollectionParameterValues) FTextureCollectionParameterValue
4375   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4376   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4377   Записывает в bForceUpdate значение true
4381 Если (bForceUpdate || ParameterValue->ParameterValue != Value)
4384   Если (Value && ensureMsgf(Value->IsA(UTextureCollection::StaticClass()), TEXT("Expecting a UTextureCollection! Value='%s' class='%s'"), *Value->GetName(), *Value->GetClass()->GetName()))
4386     Записывает в ParameterValue->ParameterValue значение Value
4387     Вызывает Value->AddToCluster(this, true)
4389     Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
4391     Ветка препроцессора — #if WITH_EDITOR
4392       Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
```

<a id="sym-1337102"></a>

## UMaterialInstance::SetParameterCollectionParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4398 · function

```
void UMaterialInstance::SetParameterCollectionParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,UMaterialParameterCollection * Value)
```

AST · строки 4398–4435

```
4400 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4402 Если (Value)
4404   Вызывает Value->ConditionalPostLoad()
4407 Объявляет — FParameterCollectionParameterValue* ParameterValue = GameThread_FindParameterByName(ParameterCollectionParameterValues, ParameterInfo);
4409 Объявляет — bool bForceUpdate = false;
4410 Если (!ParameterValue)
4413   Записывает в ParameterValue значение new(ParameterCollectionParameterValues) FParameterCollectionParameterValue
4414   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4415   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4416   Записывает в bForceUpdate значение true
4420 Если (bForceUpdate || ParameterValue->ParameterValue != Value)
4423   Если (Value && ensureMsgf(Value->IsA(UMaterialParameterCollection::StaticClass()), TEXT("Expecting a UMaterialParameterCollection! Value='%s' class='%s'"), *Value->GetName(), *Value->GetClass()->GetName()))
4425     Записывает в ParameterValue->ParameterValue значение Value
4426     Вызывает Value->AddToCluster(this, true)
4428     Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
4430     Ветка препроцессора — #if WITH_EDITOR
4431       Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
```

<a id="sym-1337103"></a>

## UMaterialInstance::SetRuntimeVirtualTextureParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4437 · function

```
void UMaterialInstance::SetRuntimeVirtualTextureParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,URuntimeVirtualTexture * Value)
```

AST · строки 4437–4474

```
4439 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4441 Если (Value)
4443   Вызывает Value->ConditionalPostLoad()
4446 Объявляет — FRuntimeVirtualTextureParameterValue* ParameterValue = GameThread_FindParameterByName(RuntimeVirtualTextureParameterValues, ParameterInfo);
4448 Объявляет — bool bForceUpdate = false;
4449 Если (!ParameterValue)
4452   Записывает в ParameterValue значение new(RuntimeVirtualTextureParameterValues) FRuntimeVirtualTextureParameterValue
4453   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4454   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4455   Записывает в bForceUpdate значение true
4459 Если (bForceUpdate || ParameterValue->ParameterValue != Value)
4462   Если (Value && ensureMsgf(Value->IsA(URuntimeVirtualTexture::StaticClass()), TEXT("Expecting a URuntimeVirtualTexture! Value='%s' class='%s'"), *Value->GetName(), *Value->GetClass()->GetName()))
4464     Записывает в ParameterValue->ParameterValue значение Value
4465     Вызывает Value->AddToCluster(this, true)
4467     Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
4469     Ветка препроцессора — #if WITH_EDITOR
4470       Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
```

<a id="sym-1337104"></a>

## UMaterialInstance::SetSparseVolumeTextureParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4476 · function

```
void UMaterialInstance::SetSparseVolumeTextureParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,USparseVolumeTexture * Value)
```

AST · строки 4476–4512

```
4478 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4480 Если (Value)
4482   Вызывает Value->ConditionalPostLoad()
4485 Объявляет — FSparseVolumeTextureParameterValue* ParameterValue = GameThread_FindParameterByName(SparseVolumeTextureParameterValues, ParameterInfo);
4487 Объявляет — bool bForceUpdate = false;
4488 Если (!ParameterValue)
4491   Записывает в ParameterValue значение new(SparseVolumeTextureParameterValues) FSparseVolumeTextureParameterValue
4492   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4493   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4494   Записывает в bForceUpdate значение true
4498 Если (bForceUpdate || ParameterValue->ParameterValue != Value)
4501   Если (Value && ensureMsgf(Value->IsA(USparseVolumeTexture::StaticClass()), TEXT("Expecting a USparseVolumeTexture! Value='%s' class='%s'"), *Value->GetName(), *Value->GetClass()->GetName()))
4503     Записывает в ParameterValue->ParameterValue значение Value
4505     Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
4507     Ветка препроцессора — #if WITH_EDITOR
4508       Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
```

<a id="sym-1337105"></a>

## UMaterialInstance::SetFontParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4514 · function

```
void UMaterialInstance::SetFontParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,class UFont * FontValue,int32 FontPage)
```

AST · строки 4514–4549

```
4516 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
4518 Если (FontValue)
4520   Вызывает FontValue->ConditionalPostLoad()
4523 Объявляет — FFontParameterValue* ParameterValue = GameThread_FindParameterByName(FontParameterValues, ParameterInfo);
4525 Объявляет — bool bForceUpdate = false;
4526 Если (!ParameterValue)
4529   Записывает в ParameterValue значение new(FontParameterValues) FFontParameterValue
4530   Записывает в ParameterValue->ParameterInfo значение ParameterInfo
4531   Вызывает ParameterValue->ExpressionGUID.Invalidate()
4532   Записывает в bForceUpdate значение true
4536 Если (bForceUpdate || ParameterValue->FontValue != FontValue || ParameterValue->FontPage != FontPage)
4540   Записывает в ParameterValue->FontValue значение FontValue
4541   Записывает в ParameterValue->FontPage значение FontPage
4542   Если (FontValue)
4544     Вызывает FontValue->AddToCluster(this, true)
4547   Вызывает GameThread_UpdateMIParameter(this, *ParameterValue)
```

<a id="sym-1337106"></a>

## UMaterialInstance::ClearParameterValuesInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4551 · function

```
void UMaterialInstance::ClearParameterValuesInternal(EMaterialInstanceClearParameterFlag Flags)
```

AST · строки 4551–4604

```
4553 Объявляет — bool bUpdateResource = false;
4554 Если (EnumHasAnyFlags(Flags, EMaterialInstanceClearParameterFlag::Numeric))
4556   Вызывает ScalarParameterValues.Empty()
4557   Вызывает VectorParameterValues.Empty()
4558   Вызывает DoubleVectorParameterValues.Empty()
4559   Вызывает ParameterCollectionParameterValues.Empty()
4560   Записывает в bUpdateResource значение true
4563 Если (EnumHasAnyFlags(Flags, EMaterialInstanceClearParameterFlag::Texture))
4565   Ветка препроцессора — #if WITH_EDITOR
4566     Вызывает ResetAllTextureParameterOverrides()
4568   Вызывает TextureParameterValues.Empty()
4569   Вызывает TextureCollectionParameterValues.Empty()
4570   Вызывает RuntimeVirtualTextureParameterValues.Empty()
4571   Вызывает SparseVolumeTextureParameterValues.Empty()
4572   Вызывает FontParameterValues.Empty()
4573   Записывает в bUpdateResource значение true
4576 Если (EnumHasAnyFlags(Flags, EMaterialInstanceClearParameterFlag::Static))
4578   Вызывает StaticParametersRuntime.Empty()
4579   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4580     Объявляет — UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
4581     Если (EditorOnly)
4583       Вызывает EditorOnly->StaticParameters.Empty()
4589 Если (RenderProxy && bUpdateResource)
4591   Объявляет — FMaterialInstanceRenderProxy* InRenderProxy = RenderProxy;
4592   Вызывает ENQUEUE_RENDER_COMMAND(FClearMIParametersCommand)( [InRenderProxy](FRHICommandList& RHICmdList) { InRenderProxy->RenderThread_ClearParameters(); })
4599 Ветка препроцессора — #if WITH_EDITOR
4600   Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
4603 Вызывает InitResources()
```

<a id="sym-1337107"></a>

## UMaterialInstance::ClearParameterValuesInternal::__anon5823658d0a02

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4594 · function

```
UMaterialInstance::ClearParameterValuesInternal::__anon5823658d0a02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 4594–4596

```
4593 Захват лямбды — [InRenderProxy]
4595 Вызывает InRenderProxy->RenderThread_ClearParameters()
```

<a id="sym-1337108"></a>

## UMaterialInstance::UpdateStaticPermutation

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4607 · function

```
void UMaterialInstance::UpdateStaticPermutation(const FStaticParameterSet & NewParameters,FMaterialInstanceBasePropertyOverrides & NewBasePropertyOverrides,const bool bForceStaticPermutationUpdate,FMaterialUpdateContext * MaterialUpdateContext)
```

AST · строки 4607–4679

```
4609 Объявляет — UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
4610 Объявляет — FStaticParameterSet CompareParameters = NewParameters;
4612 Вызывает TrimToOverriddenOnly(CompareParameters.StaticSwitchParameters)
4613 Вызывает TrimToOverriddenOnly(CompareParameters.EditorOnly.StaticComponentMaskParameters)
4616 Если (CompareParameters.bHasMaterialLayers && Parent)
4618   Объявляет — FMaterialLayersFunctions ParentLayers;
4619   Если (Parent->GetMaterialLayers(ParentLayers))
4621     Если (FMaterialLayersFunctions::MatchesParent( CompareParameters.MaterialLayers, CompareParameters.EditorOnly.MaterialLayers, ParentLayers, ParentLayers.EditorOnly))
4627       Записывает в CompareParameters.bHasMaterialLayers значение false
4628       Вызывает CompareParameters.MaterialLayers.Empty()
4633 Объявляет — const FStaticParameterSet CurrentParameters = GetStaticParameters();
4634 Объявляет — const bool bParamsHaveChanged = CurrentParameters != CompareParameters;
4635 Объявляет — const bool bBasePropertyOverridesHaveChanged = BasePropertyOverrides != NewBasePropertyOverrides;
4637 Записывает в BasePropertyOverrides значение NewBasePropertyOverrides
4640 Вызывает UpdateOverridableBaseProperties()
4642 Объявляет — const bool bHasBasePropertyOverrides = HasOverridenBaseProperties();
4644 Объявляет — const bool bWantsStaticPermutationResource = Parent && (!CompareParameters.IsEmpty() || bHasBasePropertyOverrides);
4645 Объявляет — const bool bRecacheShaders = (bHasStaticPermutationResource != bWantsStaticPermutationResource) || bParamsHaveChanged || (bBasePropertyOverridesHaveChanged && bWantsStaticPermutationResource) || bForceStaticPermutationUpdate;
4647 Если (bRecacheShaders)
4650   Вызывает FlushRenderingCommands()
4652   Записывает в bHasStaticPermutationResource значение bWantsStaticPermutationResource || bForceStaticPermutationUpdate
4653   Записывает в StaticParametersRuntime значение CompareParameters.GetRuntime()
4654   Записывает в EditorOnly->StaticParameters значение CompareParameters.EditorOnly
4656   Вызывает UpdateCachedData()
4657   Вызывает CacheResourceShadersForRendering(EMaterialShaderPrecompileMode::None)
4658   Вызывает RecacheUniformExpressions(true)
4660   Вызывает ValidateStaticPermutationAllowed()
4664 Объявляет — const bool bAddToUpdateContext = bRecacheShaders || bBasePropertyOverridesHaveChanged;
4666 Если (bAddToUpdateContext)
4668   Если (MaterialUpdateContext != nullptr)
4670     Вызывает MaterialUpdateContext->AddMaterialInstance(this)
4672   Иначе
4675     Объявляет — FMaterialUpdateContext LocalMaterialUpdateContext(FMaterialUpdateContext::EOptions::RecreateRenderStates);
4676     Вызывает LocalMaterialUpdateContext.AddMaterialInstance(this)
```

<a id="sym-1337109"></a>

## UMaterialInstance::SetPermutationParameters

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4681 · function

```
void UMaterialInstance::SetPermutationParameters(const FStaticParameterSet & InParameters,FMaterialInstanceBasePropertyOverrides & InBasePropertyOverrides)
```

AST · строки 4681–4695

```
4683 Объявляет — UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
4684 Объявляет — FStaticParameterSet NewParameters = InParameters;
4686 Вызывает TrimToOverriddenOnly(NewParameters.StaticSwitchParameters)
4687 Вызывает TrimToOverriddenOnly(NewParameters.EditorOnly.StaticComponentMaskParameters)
4689 Записывает в BasePropertyOverrides значение InBasePropertyOverrides
4691 Вызывает UpdateOverridableBaseProperties()
4693 Записывает в StaticParametersRuntime значение NewParameters.GetRuntime()
4694 Записывает в EditorOnly->StaticParameters значение NewParameters.EditorOnly
```

<a id="sym-1337110"></a>

## UMaterialInstance::GetEnumerationObject

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4697 · function

```
TSoftObjectPtr<UObject> UMaterialInstance::GetEnumerationObject(int32 Index) const
```

AST · строки 4697–4708

```
4699 Если (EnumerationObjects.IsValidIndex(Index) && !EnumerationObjects[Index].IsNull())
4701   Возвращает EnumerationObjects[Index]
4703 Если (UMaterialInstance* ParentInstance = Cast<UMaterialInstance>(Parent))
4705   Возвращает ParentInstance->GetEnumerationObject(Index)
4707 Возвращает TSoftObjectPtr<UObject>()
```

<a id="sym-1337111"></a>

## UMaterialInstance::GetReferencedTexturesAndOverrides

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4710 · function

```
void UMaterialInstance::GetReferencedTexturesAndOverrides(TSet<const UTexture * > & InOutTextures) const
```

AST · строки 4710–4733

```
4712 Перебор — for (UObject* UsedObject : GetDefaultTextures())
4714   Если (const UTexture* UsedTexture = Cast<UTexture>(UsedObject))
4716     Вызывает InOutTextures.Add(UsedTexture)
4721 Объявляет — const UMaterialInstance* MaterialInstance = this;
4722 Цикл с условием — while (MaterialInstance)
4724   Перебор — for (const FTextureParameterValue& TextureParam : TextureParameterValues)
4726     Если (TextureParam.ParameterValue)
4728       Вызывает InOutTextures.Add(TextureParam.ParameterValue)
4731   Записывает в MaterialInstance значение Cast<UMaterialInstance>(MaterialInstance->Parent)
```

<a id="sym-1337112"></a>

## UMaterialInstance::UpdateCachedData

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4735 · function

```
void UMaterialInstance::UpdateCachedData()
```

AST · строки 4735–4741

```
4738 Ветка препроцессора — #if WITH_EDITOR
4739   Вызывает CacheTexturesSamplingInfo()
```

<a id="sym-1337113"></a>

## UMaterialInstance::UpdateReferencedDefaultTextures

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4743 · function

```
void UMaterialInstance::UpdateReferencedDefaultTextures()
```

AST · строки 4743–4755

```
4745 Объявляет — const FStaticParameterSet& LocalStaticParameters = GetStaticParameters();
4746 Если (bHasStaticPermutationResource || LocalStaticParameters.bHasMaterialLayers)
4748   Объявляет — const FMaterialCachedExpressionData& UsedCachedData = GetCachedExpressionData();
4749   Записывает в ReferencedDefaultTextures значение UsedCachedData.EditorOnlyData->EditorReferencedDefaultTextures
4751 Иначе
4753   Вызывает ReferencedDefaultTextures.Empty()
```

<a id="sym-1337114"></a>

## UMaterialInstance::UpdateStaticPermutation

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4757 · function

```
void UMaterialInstance::UpdateStaticPermutation(const FStaticParameterSet & NewParameters,FMaterialUpdateContext * MaterialUpdateContext)
```

Передаёт управление UpdateStaticPermutation с аргументами NewParameters, BasePropertyOverrides, false, MaterialUpdateContext. Сам вызов записан как отдельная инструкция.

AST · строки 4757–4760

```
4759 Вызывает UpdateStaticPermutation(NewParameters, BasePropertyOverrides, false, MaterialUpdateContext)
```

<a id="sym-1337115"></a>

## UMaterialInstance::UpdateStaticPermutation

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4762 · function

```
void UMaterialInstance::UpdateStaticPermutation(FMaterialUpdateContext * MaterialUpdateContext)
```

AST · строки 4762–4766

```
4765 Вызывает UpdateStaticPermutation(GetStaticParameters(), BasePropertyOverrides, true, MaterialUpdateContext)
```

<a id="sym-1337116"></a>

## UMaterialInstance::UpdateParameterNames

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4768 · function

```
void UMaterialInstance::UpdateParameterNames()
```

AST · строки 4768–4777

```
4770 Объявляет — bool bDirty = UpdateParameters();
4773 Если (bDirty)
4775   Вызывает InitResources()
```

<a id="sym-1337117"></a>

## UMaterialInstance::RecacheUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4781 · function

```
void UMaterialInstance::RecacheUniformExpressions(bool bRecreateUniformBuffer) const
```

Передаёт управление CacheMaterialInstanceUniformExpressions с аргументами this, bRecreateUniformBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 4781–4784

```
4783 Вызывает CacheMaterialInstanceUniformExpressions(this, bRecreateUniformBuffer)
```

<a id="sym-1337118"></a>

## UMaterialInstance::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4787 · function

```
void UMaterialInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4787–4851

```
4789 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
4792 Если (GIsEditor)
4794   Вызывает UpdateLightmassTextureTracking()
4797 Если (PropertyChangedEvent.MemberProperty != nullptr && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterial, NaniteOverrideMaterial))
4800   Объявляет — FGlobalComponentRecreateRenderStateContext RecreateComponentsRenderState;
4803 Если (PropertyChangedEvent.MemberProperty != nullptr && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialInstance, Parent))
4805   Вызывает ValidateStaticPermutationAllowed()
4809 Если (!Substrate::IsSubstrateEnabled())
4811   Вызывает SanitizeBlendMode(BlendMode)
4812   Вызывает SanitizeBlendMode(BasePropertyOverrides.BlendMode)
4815 Вызывает PropagateDataToMaterialProxy()
4817 Вызывает InitResources()
4820 Объявляет — const bool bForceStaticPermutationUpdate = IsA(UMaterialInstanceConstant::StaticClass()) && PropertyChangedEvent.ChangeType == EPropertyChangeType::Redirected;
4821 Если (bForceStaticPermutationUpdate)
4824   Объявляет — UMaterial* BaseMaterial = GetMaterial();
4825   Если (BaseMaterial && !BaseMaterial->GetPackage()->HasAnyPackageFlags(PKG_Cooked))
4827     Вызывает BaseMaterial->UpdateCachedExpressionData()
4830 Вызывает UpdateStaticPermutation(GetStaticParameters(), BasePropertyOverrides, bForceStaticPermutationUpdate)
4833 Если ((PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive) == 0)
4835   Вызывает RecacheMaterialInstanceUniformExpressions(this, false)
4837   Если (GIsEditor)
4840     Если (WritesToRuntimeVirtualTexture() || GetCachedExpressionData().bHasMaterialCacheOutput)
4842       Вызывает ENQUEUE_RENDER_COMMAND(FlushVTCommand)([](FRHICommandListImmediate& RHICmdList) { GetRendererModule().FlushVirtualTextureCache(); })
4850 Вызывает UpdateCachedData()
```

<a id="sym-1337119"></a>

## UMaterialInstance::PostEditChangeProperty::__anon5823658d0b02

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4843 · function

```
UMaterialInstance::PostEditChangeProperty::__anon5823658d0b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4843–4845

```
4842 Захват лямбды — []
4844 Вызывает GetRendererModule().FlushVirtualTextureCache()
```

<a id="sym-1337120"></a>

## UMaterialInstance::PostEditUndo

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4853 · function

```
void UMaterialInstance::PostEditUndo()
```

Передаёт управление Super::PostEditUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4853–4856

```
4855 Вызывает Super::PostEditUndo()
```

<a id="sym-1337121"></a>

## UMaterialInstance::UpdateLightmassTextureTracking

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4861 · function

```
bool UMaterialInstance::UpdateLightmassTextureTracking()
```

AST · строки 4861–4900

```
4863 Объявляет — bool bTexturesHaveChanged = false;
4864 Ветка препроцессора — #if WITH_EDITOR
4865   Объявляет — TArray<UTexture*> UsedTextures;
4867   Вызывает GetUsedTextures(UsedTextures)
4868   Если (UsedTextures.Num() != ReferencedTextureGuids.Num())
4870     Записывает в bTexturesHaveChanged значение true
4873     Вызывает ReferencedTextureGuids.Empty(UsedTextures.Num())
4874     Вызывает ReferencedTextureGuids.AddZeroed(UsedTextures.Num())
4877   Цикл — for (int32 CheckIdx = 0; CheckIdx < UsedTextures.Num(); CheckIdx++)
4879     Объявляет — UTexture* Texture = UsedTextures[CheckIdx];
4880     Если (Texture)
4882       Если (ReferencedTextureGuids[CheckIdx] != Texture->GetLightingGuid())
4884         Записывает в ReferencedTextureGuids[CheckIdx] значение Texture->GetLightingGuid()
4885         Записывает в bTexturesHaveChanged значение true
4888     Иначе
4890       Если (ReferencedTextureGuids[CheckIdx] != FGuid(0,0,0,0))
4892         Записывает в ReferencedTextureGuids[CheckIdx] значение FGuid(0,0,0,0)
4893         Записывает в bTexturesHaveChanged значение true
4899 Возвращает bTexturesHaveChanged
```

<a id="sym-1337122"></a>

## UMaterialInstance::GetCastShadowAsMasked

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4903 · function

```
bool UMaterialInstance::GetCastShadowAsMasked() const
```

AST · строки 4903–4916

```
4905 Если (LightmassSettings.bOverrideCastShadowAsMasked)
4907   Возвращает LightmassSettings.bCastShadowAsMasked
4910 Если (Parent)
4912   Возвращает Parent->GetCastShadowAsMasked()
4915 Возвращает false
```

<a id="sym-1337123"></a>

## UMaterialInstance::GetEmissiveBoost

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4918 · function

```
float UMaterialInstance::GetEmissiveBoost() const
```

AST · строки 4918–4931

```
4920 Если (LightmassSettings.bOverrideEmissiveBoost)
4922   Возвращает LightmassSettings.EmissiveBoost
4925 Если (Parent)
4927   Возвращает Parent->GetEmissiveBoost()
4930 Возвращает 1.0f
```

<a id="sym-1337124"></a>

## UMaterialInstance::GetDiffuseBoost

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4933 · function

```
float UMaterialInstance::GetDiffuseBoost() const
```

AST · строки 4933–4946

```
4935 Если (LightmassSettings.bOverrideDiffuseBoost)
4937   Возвращает LightmassSettings.DiffuseBoost
4940 Если (Parent)
4942   Возвращает Parent->GetDiffuseBoost()
4945 Возвращает 1.0f
```

<a id="sym-1337125"></a>

## UMaterialInstance::GetExportResolutionScale

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4948 · function

```
float UMaterialInstance::GetExportResolutionScale() const
```

AST · строки 4948–4961

```
4950 Если (LightmassSettings.bOverrideExportResolutionScale)
4952   Возвращает FMath::Clamp(LightmassSettings.ExportResolutionScale, .1f, 10.0f)
4955 Если (Parent)
4957   Возвращает FMath::Clamp(Parent->GetExportResolutionScale(), .1f, 10.0f)
4960 Возвращает 1.0f
```

<a id="sym-1337126"></a>

## UMaterialInstance::GetGroupSortPriority

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4964 · function

```
bool UMaterialInstance::GetGroupSortPriority(const FString & InGroupName,int32 & OutSortPriority) const
```

AST · строки 4964–4974

```
4967 Объявляет — const UMaterial* BaseMaterial = GetMaterial();
4968 Если (BaseMaterial && BaseMaterial->GetGroupSortPriority(InGroupName, OutSortPriority))
4970   Возвращает true
4973 Возвращает false
```

<a id="sym-1337127"></a>

## UMaterialInstance::GetTexturesInPropertyChain

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 4975 · function

```
bool UMaterialInstance::GetTexturesInPropertyChain(EMaterialProperty InProperty,TArray<UTexture * > & OutTextures,TArray<FName> * OutTextureParamNames,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQuality)
```

AST · строки 4975–5006

```
4979 Если (Parent != NULL)
4981   Объявляет — TArray<FName> LocalTextureParamNames;
4982   Объявляет — bool bResult = Parent->GetTexturesInPropertyChain(InProperty, OutTextures, &LocalTextureParamNames, InStaticParameterSet, InFeatureLevel, InQuality);
4983   Если (LocalTextureParamNames.Num() > 0)
4986     Цикл — for (int32 TPIdx = 0; TPIdx < LocalTextureParamNames.Num(); TPIdx++)
4988       Объявляет — UTexture* ParamTexture = NULL;
4989       Если (GetTextureParameterValue(LocalTextureParamNames[TPIdx], ParamTexture) == true)
4991         Если (ParamTexture != NULL)
4993           Вызывает OutTextures.AddUnique(ParamTexture)
4997       Если (OutTextureParamNames != NULL)
4999         Вызывает OutTextureParamNames->AddUnique(LocalTextureParamNames[TPIdx])
5003   Возвращает bResult
5005 Возвращает false
```

<a id="sym-1337128"></a>

## UMaterialInstance::GetResourceSizeEx

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5009 · function

```
void UMaterialInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 5009–5043

```
5011 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
5013 Если (bHasStaticPermutationResource)
5015   Перебор — for (FMaterialResource* CurrentResource : StaticPermutationMaterialResources)
5017     Вызывает CurrentResource->GetResourceSizeEx(CumulativeResourceSize)
5021 Если (RenderProxy)
5023   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(FMaterialInstanceRenderProxy))
5024   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ScalarParameterValues.Num() * sizeof(THashedMaterialParameterMap<float>::TNamedParameter))
5025   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(VectorParameterValues.Num() * sizeof(THashedMaterialParameterMap<FLinearColor>::TNamedParameter))
5026   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(DoubleVectorParameterValues.Num() * sizeof(THashedMaterialParameterMap<FVector4d>::TNamedParameter))
5027   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(TextureParameterValues.Num() * sizeof(THashedMaterialParameterMap<const UTexture*>::TNamedParameter))
5028   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(RuntimeVirtualTextureParameterValues.Num() * sizeof(THashedMaterialParameterMap<const URuntimeVirtualTexture*>::TNamedParameter))
5029   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SparseVolumeTextureParameterValues.Num() * sizeof(THashedMaterialParameterMap<const USparseVolumeTexture*>::TNamedParameter))
5030   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FontParameterValues.Num() * sizeof(THashedMaterialParameterMap<const UTexture*>::TNamedParameter))
5031   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ParameterCollectionParameterValues.Num() * sizeof(THashedMaterialParameterMap<const UMaterialParameterCollection*>::TNamedParameter))
5034   Если (ScalarParameterValues.Num())
5034     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FDefaultSparseSetAllocator::GetNumberOfHashBuckets(ScalarParameterValues.Num()) * sizeof(uint16))
5035   Если (VectorParameterValues.Num())
5035     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FDefaultSparseSetAllocator::GetNumberOfHashBuckets(VectorParameterValues.Num()) * sizeof(uint16))
5036   Если (DoubleVectorParameterValues.Num())
5036     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FDefaultSparseSetAllocator::GetNumberOfHashBuckets(DoubleVectorParameterValues.Num()) * sizeof(uint16))
5037   Если (TextureParameterValues.Num())
5037     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FDefaultSparseSetAllocator::GetNumberOfHashBuckets(TextureParameterValues.Num()) * sizeof(uint16))
5038   Если (RuntimeVirtualTextureParameterValues.Num())
5038     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FDefaultSparseSetAllocator::GetNumberOfHashBuckets(RuntimeVirtualTextureParameterValues.Num()) * sizeof(uint16))
5039   Если (SparseVolumeTextureParameterValues.Num())
5039     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FDefaultSparseSetAllocator::GetNumberOfHashBuckets(SparseVolumeTextureParameterValues.Num()) * sizeof(uint16))
5040   Если (FontParameterValues.Num())
5040     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FDefaultSparseSetAllocator::GetNumberOfHashBuckets(FontParameterValues.Num()) * sizeof(uint16))
5041   Если (ParameterCollectionParameterValues.Num())
5041     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FDefaultSparseSetAllocator::GetNumberOfHashBuckets(ParameterCollectionParameterValues.Num()) * sizeof(uint16))
```

<a id="sym-1337129"></a>

## FindExistingBlendablePostProcessNode

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5045 · function

```
FPostProcessMaterialNode * FindExistingBlendablePostProcessNode(const FFinalPostProcessSettings & Dest,const UMaterialInterface * Material,const UMaterial * Base)
```

AST · строки 5045–5062

```
5047 Объявляет — EBlendableLocation Location = Material->GetBlendableLocation(Base);
5048 Объявляет — int32 Priority = Material->GetBlendablePriority(Base);
5050 Объявляет — FBlendableEntry* Iterator = nullptr;
5052 Цикл — for (FPostProcessMaterialNode* DataPtr = Dest.BlendableManager.IterateBlendables<FPostProcessMaterialNode>(Iterator); DataPtr; DataPtr = Dest.BlendableManager.IterateBlendables<FPostProcessMaterialNode>(Iterator))
5055   Если (DataPtr->GetIsBlendable() && DataPtr->GetLocation() == Location && DataPtr->GetPriority() == Priority && DataPtr->GetMaterialInterface()->GetMaterial() == Base)
5057     Возвращает DataPtr
5061 Возвращает nullptr
```

<a id="sym-1337130"></a>

## UMaterialInstance::AllMaterialsCacheResourceShadersForRendering

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5064 · function

```
void UMaterialInstance::AllMaterialsCacheResourceShadersForRendering(bool bUpdateProgressDialog,bool bCacheAllRemainingShaders)
```

AST · строки 5064–5092

```
5066 Ветка препроцессора — #if WITH_EDITOR
5067   Объявляет — FScopedSlowTask SlowTask(100.f, NSLOCTEXT("Engine", "CacheMaterialInstanceShadersMessage", "Caching material instance shaders"), true);
5068   Если (bUpdateProgressDialog)
5070     Записывает в SlowTask.Visibility значение ESlowTaskVisibility::ForceVisible
5071     Вызывает SlowTask.MakeDialog()
5075 Объявляет — TArray<UObject*> MaterialInstanceArray;
5076 Вызывает GetObjectsOfClass(UMaterialInstance::StaticClass(), MaterialInstanceArray, true, RF_ClassDefaultObject, EInternalObjectFlags::None)
5077 Объявляет — float TaskIncrement = (float)100.0f / MaterialInstanceArray.Num();
5079 Перебор — for (UObject* MaterialInstanceObj : MaterialInstanceArray)
5081   Объявляет — UMaterialInstance* MaterialInstance = (UMaterialInstance*)MaterialInstanceObj;
5083   Вызывает MaterialInstance->CacheResourceShadersForRendering(bCacheAllRemainingShaders ? EMaterialShaderPrecompileMode::Default : EMaterialShaderPrecompileMode::None)
5085   Ветка препроцессора — #if WITH_EDITOR
5086     Если (bUpdateProgressDialog)
5088       Вызывает SlowTask.EnterProgressFrame(TaskIncrement)
```

<a id="sym-1337131"></a>

## UMaterialInstance::IsChildOf

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5095 · function

```
bool UMaterialInstance::IsChildOf(const UMaterialInterface * ParentMaterialInterface) const
```

AST · строки 5095–5106

```
5097 Объявляет — const UMaterialInterface* Material = this;
5099 Цикл с условием — while (Material != ParentMaterialInterface && Material != nullptr)
5101   Объявляет — const UMaterialInstance* MaterialInstance = Cast<const UMaterialInstance>(Material);
5102   Записывает в Material значение (MaterialInstance != nullptr) ? ToRawPtr(MaterialInstance->Parent) : nullptr
5105 Возвращает (Material != nullptr)
```

<a id="sym-1337132"></a>

## UMaterialInstance::GetBasePropertyOverridesHash

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5113 · function

```
uint64 UMaterialInstance::GetBasePropertyOverridesHash() const
```

AST · строки 5113–5168

```
5115 Вызывает check(IsInGameThread())
5117 Объявляет — const UMaterial* Mat = GetMaterial();
5118 Вызывает check(Mat)
5120 Объявляет — FXxHash64Builder Hash;
5121 Объявляет — bool bHasOverrides = false;
5123 Объявляет — auto GetPropertyOverrideHash = [&](auto InstanceValue, auto MatValue, const FString &HashString) { bool bOverridden = false; if constexpr(std::is_floating_point_v<decltype(InstanceValue)>) { bOverridden = !FMath::IsNearlyEqual(InstanceValue, MatValue); } else { bOverridden = InstanceValue != MatValue; } if (bOverridden) { Hash.Update(*HashString, HashString.NumBytesWithoutNull()); Hash.Update(reinterpret_cast<const uint8*>(&InstanceValue), sizeof(InstanceValue)); bHasOverrides = true; } };
5143 Вызывает GetPropertyOverrideHash(GetOpacityMaskClipValue(), Mat->GetOpacityMaskClipValue(), TEXT("bOverride_OpacityMaskClipValue"))
5144 Вызывает GetPropertyOverrideHash(GetBlendMode(), Mat->GetBlendMode(), TEXT("bOverride_BlendMode"))
5145 Вызывает GetPropertyOverrideHash(GetShadingModels(), Mat->GetShadingModels(), TEXT("bOverride_ShadingModel"))
5146 Вызывает GetPropertyOverrideHash(IsTwoSided(), Mat->IsTwoSided(), TEXT("bOverride_TwoSided"))
5147 Вызывает GetPropertyOverrideHash(IsThinSurface(), Mat->IsThinSurface(), TEXT("bOverride_bIsThinSurface"))
5148 Вызывает GetPropertyOverrideHash(IsDitheredLODTransition(), Mat->IsDitheredLODTransition(), TEXT("bOverride_DitheredLODTransition"))
5149 Вызывает GetPropertyOverrideHash(GetCastDynamicShadowAsMasked(), Mat->GetCastDynamicShadowAsMasked(), TEXT("bOverride_CastDynamicShadowAsMasked"))
5150 Вызывает GetPropertyOverrideHash(IsTranslucencyWritingVelocity(), Mat->IsTranslucencyWritingVelocity(), TEXT("bOverride_OutputTranslucentVelocity"))
5151 Вызывает GetPropertyOverrideHash(HasPixelAnimation(), Mat->HasPixelAnimation(), TEXT("bOverride_bHasPixelAnimation"))
5152 Вызывает GetPropertyOverrideHash(IsTessellationEnabled(), Mat->IsTessellationEnabled(), TEXT("bOverride_bEnableTessellation"))
5153 Вызывает GetPropertyOverrideHash(GetDisplacementScaling(), Mat->GetDisplacementScaling(), TEXT("bOverride_DisplacementScaling"))
5154 Вызывает GetPropertyOverrideHash(IsDisplacementFadeEnabled(), Mat->IsDisplacementFadeEnabled(), TEXT("bOverride_bEnableDisplacementFade"))
5155 Вызывает GetPropertyOverrideHash(GetDisplacementFadeRange(), Mat->GetDisplacementFadeRange(), TEXT("bOverride_DisplacementFadeRange"))
5156 Вызывает GetPropertyOverrideHash(GetMaxWorldPositionOffsetDisplacement(), Mat->GetMaxWorldPositionOffsetDisplacement(), TEXT("bOverride_MaxWorldPositionOffsetDisplacement"))
5157 Вызывает GetPropertyOverrideHash(IsCompatibleWithLumenCardSharing(), Mat->IsCompatibleWithLumenCardSharing(), TEXT("bOverride_CompatibleWithLumenCardSharing"))
5158 Вызывает GetPropertyOverrideHash(GetUsageFlags(), Mat->GetUsageFlags(), TEXT("bOverride_UsageFlags"))
5160 Если (bHasOverrides)
5162   Возвращает Hash.Finalize().Hash
5164 Иначе
5166   Возвращает 0u
```

<a id="sym-1337133"></a>

## UMaterialInstance::GetBasePropertyOverridesHash::__anon5823658d0c02

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5124 · function

```
UMaterialInstance::GetBasePropertyOverridesHash::__anon5823658d0c02(auto InstanceValue, auto MatValue, const FString &HashString)
```

Лямбда AST · строки 5124–5141

```
5123 Захват лямбды — [&]
5125 Объявляет — bool bOverridden = false;
5126 Если (std::is_floating_point_v<decltype(InstanceValue)>)
5128   Записывает в bOverridden значение !FMath::IsNearlyEqual(InstanceValue, MatValue)
5130 Иначе
5132   Записывает в bOverridden значение InstanceValue != MatValue
5135 Если (bOverridden)
5137   Вызывает Hash.Update(*HashString, HashString.NumBytesWithoutNull())
5138   Вызывает Hash.Update(reinterpret_cast<const uint8*>(&InstanceValue), sizeof(InstanceValue))
5139   Записывает в bHasOverrides значение true
```

<a id="sym-1337134"></a>

## UMaterialInstance::HasOverridenBaseProperties

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5170 · function

```
bool UMaterialInstance::HasOverridenBaseProperties() const
```

AST · строки 5170–5191

```
5172 Объявляет — const UMaterial* Material = GetMaterial_Concurrent();
5173 Если (!Parent || !Material || Material->bUsedAsSpecialEngineMaterial)
5175   Возвращает false
5179 Возвращает GetBlendMode() != Parent->GetBlendMode() || GetShadingModels() != Parent->GetShadingModels() || IsTwoSided() != Parent->IsTwoSided() || IsThinSurface() != Parent->IsThinSurface() || IsDitheredLODTransition() != Parent->IsDitheredLODTransition() || GetCastDynamicShadowAsMasked() != Parent->GetCastDynamicShadowAsMasked() || IsTranslucencyWritingVelocity() != Parent->IsTranslucencyWritingVelocity() || HasPixelAnimation() != Parent->HasPixelAnimation() || IsTessellationEnabled() != Parent->IsTessellationEnabled() || !FMath::IsNearlyEqual(GetOpacityMaskClipValue(), Parent->GetOpacityMaskClipValue()) || GetUsageFlags() != Parent->GetUsageFlags()
```

<a id="sym-1337135"></a>

## UMaterialInstance::GetBasePropertyOverrideString

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5194 · function

```
FString UMaterialInstance::GetBasePropertyOverrideString() const
```

AST · строки 5194–5213

```
5196 Объявляет — FString BasePropString;
5197 Если (HasOverridenBaseProperties())
5200   Вызывает BasePropString.Appendf(TEXT("bOverride_OpacityMaskClipValue_%d, "), !FMath::IsNearlyEqual(GetOpacityMaskClipValue(), Parent->GetOpacityMaskClipValue()))
5201   Вызывает BasePropString.Appendf(TEXT("bOverride_BlendMode_%d, "), (GetBlendMode() != Parent->GetBlendMode()))
5202   Вызывает BasePropString.Appendf(TEXT("bOverride_ShadingModel_%d, "), (GetShadingModels() != Parent->GetShadingModels()))
5203   Вызывает BasePropString.Appendf(TEXT("bOverride_TwoSided_%d, "), (IsTwoSided() != Parent->IsTwoSided()))
5204   Вызывает BasePropString.Appendf(TEXT("bOverride_bIsThinSurface_%d, "), (IsThinSurface() != Parent->IsThinSurface()))
5205   Вызывает BasePropString.Appendf(TEXT("bOverride_DitheredLODTransition_%d, "), (IsDitheredLODTransition() != Parent->IsDitheredLODTransition()))
5206   Вызывает BasePropString.Appendf(TEXT("bOverride_CastDynamicShadowAsMasked_%d, "), (GetCastDynamicShadowAsMasked() != Parent->GetCastDynamicShadowAsMasked()))
5207   Вызывает BasePropString.Appendf(TEXT("bOverride_OutputTranslucentVelocity_%d "), (IsTranslucencyWritingVelocity() != Parent->IsTranslucencyWritingVelocity()))
5208   Вызывает BasePropString.Appendf(TEXT("bOverride_bHasPixelAnimation_%d "), (HasPixelAnimation() != Parent->HasPixelAnimation()))
5209   Вызывает BasePropString.Appendf(TEXT("bOverride_bEnableTessellation_%d "), (IsTessellationEnabled() != Parent->IsTessellationEnabled()))
5210   Вызывает BasePropString.Appendf(TEXT("bOverride_UsageFlags_%d "), (GetUsageFlags() != Parent->GetUsageFlags()))
5212 Возвращает BasePropString
```

<a id="sym-1337136"></a>

## UMaterialInstance::GetOpacityMaskClipValue

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5216 · function

```
float UMaterialInstance::GetOpacityMaskClipValue() const
```

AST · строки 5216–5219

```
5218 Возвращает OpacityMaskClipValue
```

<a id="sym-1337137"></a>

## UMaterialInstance::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5221 · function

```
bool UMaterialInstance::GetCastDynamicShadowAsMasked() const
```

AST · строки 5221–5224

```
5223 Возвращает bCastDynamicShadowAsMasked
```

<a id="sym-1337138"></a>

## UMaterialInstance::GetBlendMode

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5226 · function

```
EBlendMode UMaterialInstance::GetBlendMode() const
```

AST · строки 5226–5229

```
5228 Возвращает BlendMode
```

<a id="sym-1337139"></a>

## UMaterialInstance::GetShadingModels

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5231 · function

```
FMaterialShadingModelField UMaterialInstance::GetShadingModels() const
```

AST · строки 5231–5234

```
5233 Возвращает ShadingModels
```

<a id="sym-1337140"></a>

## UMaterialInstance::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5236 · function

```
bool UMaterialInstance::IsShadingModelFromMaterialExpression() const
```

AST · строки 5236–5239

```
5238 Возвращает bIsShadingModelFromMaterialExpression
```

<a id="sym-1337141"></a>

## UMaterialInstance::IsTwoSided

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5241 · function

```
bool UMaterialInstance::IsTwoSided() const
```

AST · строки 5241–5244

```
5243 Возвращает TwoSided
```

<a id="sym-1337142"></a>

## UMaterialInstance::IsThinSurface

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5246 · function

```
bool UMaterialInstance::IsThinSurface() const
```

AST · строки 5246–5249

```
5248 Возвращает bIsThinSurface
```

<a id="sym-1337143"></a>

## UMaterialInstance::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5251 · function

```
bool UMaterialInstance::IsTranslucencyWritingVelocity() const
```

AST · строки 5251–5254

```
5253 Возвращает bOutputTranslucentVelocity && IsTranslucentBlendMode(GetBlendMode())
```

<a id="sym-1337144"></a>

## UMaterialInstance::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5256 · function

```
bool UMaterialInstance::IsTranslucencyVelocityFromDepth() const
```

AST · строки 5256–5259

```
5258 Возвращает Parent ? Parent->IsTranslucencyVelocityFromDepth() : false
```

<a id="sym-1337145"></a>

## UMaterialInstance::IsDitheredLODTransition

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5261 · function

```
bool UMaterialInstance::IsDitheredLODTransition() const
```

AST · строки 5261–5264

```
5263 Возвращает DitheredLODTransition
```

<a id="sym-1337146"></a>

## UMaterialInstance::GetDisplacementScaling

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5266 · function

```
FDisplacementScaling UMaterialInstance::GetDisplacementScaling() const
```

AST · строки 5266–5269

```
5268 Возвращает DisplacementScaling
```

<a id="sym-1337147"></a>

## UMaterialInstance::IsDisplacementFadeEnabled

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5271 · function

```
bool UMaterialInstance::IsDisplacementFadeEnabled() const
```

AST · строки 5271–5274

```
5273 Возвращает bEnableDisplacementFade
```

<a id="sym-1337148"></a>

## UMaterialInstance::GetDisplacementFadeRange

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5276 · function

```
FDisplacementFadeRange UMaterialInstance::GetDisplacementFadeRange() const
```

AST · строки 5276–5279

```
5278 Возвращает DisplacementFadeRange
```

<a id="sym-1337149"></a>

## UMaterialInstance::GetMaxWorldPositionOffsetDisplacement

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5281 · function

```
float UMaterialInstance::GetMaxWorldPositionOffsetDisplacement() const
```

AST · строки 5281–5284

```
5283 Возвращает MaxWorldPositionOffsetDisplacement
```

<a id="sym-1337150"></a>

## UMaterialInstance::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5286 · function

```
bool UMaterialInstance::ShouldAlwaysEvaluateWorldPositionOffset() const
```

AST · строки 5286–5289

```
5288 Возвращает Parent ? Parent->ShouldAlwaysEvaluateWorldPositionOffset() : false
```

<a id="sym-1337151"></a>

## UMaterialInstance::IsDeferredDecal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5291 · function

```
bool UMaterialInstance::IsDeferredDecal() const
```

AST · строки 5291–5294

```
5293 Возвращает Parent ? Parent->IsDeferredDecal() : false
```

<a id="sym-1337152"></a>

## UMaterialInstance::IsUIMaterial

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5296 · function

```
bool UMaterialInstance::IsUIMaterial() const
```

AST · строки 5296–5299

```
5298 Возвращает Parent ? Parent->IsUIMaterial() : false
```

<a id="sym-1337153"></a>

## UMaterialInstance::IsPostProcessMaterial

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5301 · function

```
bool UMaterialInstance::IsPostProcessMaterial() const
```

AST · строки 5301–5304

```
5303 Возвращает Parent ? Parent->IsPostProcessMaterial() : false
```

<a id="sym-1337154"></a>

## UMaterialInstance::IsLightFunctionMaterial

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5306 · function

```
bool UMaterialInstance::IsLightFunctionMaterial() const
```

AST · строки 5306–5309

```
5308 Возвращает Parent ? Parent->IsLightFunctionMaterial() : false
```

<a id="sym-1337155"></a>

## UMaterialInstance::HasPixelAnimation

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5311 · function

```
bool UMaterialInstance::HasPixelAnimation() const
```

AST · строки 5311–5314

```
5313 Возвращает bHasPixelAnimation
```

<a id="sym-1337156"></a>

## UMaterialInstance::IsMasked

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5316 · function

```
bool UMaterialInstance::IsMasked() const
```

AST · строки 5316–5319

```
5318 Возвращает IsMaskedBlendMode(GetBlendMode()) || (IsTranslucentOnlyBlendMode(GetBlendMode()) && GetCastDynamicShadowAsMasked())
```

<a id="sym-1337157"></a>

## UMaterialInstance::IsCompatibleWithLumenCardSharing

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5321 · function

```
bool UMaterialInstance::IsCompatibleWithLumenCardSharing() const
```

AST · строки 5321–5324

```
5323 Возвращает bCompatibleWithLumenCardSharing
```

<a id="sym-1337158"></a>

## UMaterialInstance::GetSubsurfaceProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5326 · function

```
USubsurfaceProfile * UMaterialInstance::GetSubsurfaceProfile_Internal() const
```

AST · строки 5326–5336

```
5328 Вызывает checkSlow(IsInGameThread())
5329 Если (bOverrideSubsurfaceProfile)
5331   Возвращает SubsurfaceProfile
5335 Возвращает Parent ? Parent->GetSubsurfaceProfile_Internal() : 0
```

<a id="sym-1337159"></a>

## UMaterialInstance::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5338 · function

```
USubsurfaceProfile * UMaterialInstance::GetSubsurfaceProfileRoot_Internal() const
```

AST · строки 5338–5343

```
5341 Вызывает checkSlow(IsInGameThread())
5342 Возвращает Parent ? Parent->GetSubsurfaceProfileRoot_Internal() : 0
```

<a id="sym-1337160"></a>

## UMaterialInstance::NumSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5345 · function

```
uint32 UMaterialInstance::NumSubsurfaceProfileRoot_Internal() const
```

AST · строки 5345–5350

```
5348 Вызывает checkSlow(IsInGameThread())
5349 Возвращает Parent ? Parent->NumSubsurfaceProfileRoot_Internal() : 0
```

<a id="sym-1337161"></a>

## UMaterialInstance::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5352 · function

```
USubsurfaceProfile * UMaterialInstance::GetSubsurfaceProfileRoot_Internal(uint32 Index) const
```

AST · строки 5352–5357

```
5355 Вызывает checkSlow(IsInGameThread())
5356 Возвращает Parent ? Parent->GetSubsurfaceProfileRoot_Internal(Index) : 0
```

<a id="sym-1337162"></a>

## UMaterialInstance::GetSubsurfaceProfileOverride_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5359 · function

```
USubsurfaceProfile * UMaterialInstance::GetSubsurfaceProfileOverride_Internal() const
```

AST · строки 5359–5369

```
5363 Вызывает checkSlow(IsInGameThread())
5364 Если (bOverrideSubsurfaceProfile)
5366   Возвращает SubsurfaceProfile
5368 Возвращает Parent ? Parent->GetSubsurfaceProfileOverride_Internal() : 0
```

<a id="sym-1337163"></a>

## UMaterialInstance::NumSpecularProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5371 · function

```
uint32 UMaterialInstance::NumSpecularProfile_Internal() const
```

AST · строки 5371–5376

```
5374 Вызывает checkSlow(IsInGameThread())
5375 Возвращает Parent ? Parent->NumSpecularProfile_Internal() : 0
```

<a id="sym-1337164"></a>

## UMaterialInstance::GetSpecularProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5378 · function

```
USpecularProfile * UMaterialInstance::GetSpecularProfile_Internal(uint32 Index) const
```

AST · строки 5378–5384

```
5381 Вызывает checkSlow(IsInGameThread())
5383 Возвращает Parent ? Parent->GetSpecularProfile_Internal(Index) : 0
```

<a id="sym-1337165"></a>

## UMaterialInstance::GetSpecularProfileOverride_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5386 · function

```
USpecularProfile * UMaterialInstance::GetSpecularProfileOverride_Internal() const
```

AST · строки 5386–5399

```
5389 Объявляет — USpecularProfile* Out = nullptr;
5390 Если (bOverrideSpecularProfile && SpecularProfileOverride)
5392   Записывает в Out значение SpecularProfileOverride
5394 Иначе
5394   Если (Parent)
5396     Записывает в Out значение Parent->GetSpecularProfileOverride_Internal()
5398 Возвращает Out
```

<a id="sym-1337166"></a>

## UMaterialInstance::NumToonProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5401 · function

```
uint32 UMaterialInstance::NumToonProfile_Internal() const
```

AST · строки 5401–5406

```
5404 Вызывает checkSlow(IsInGameThread())
5405 Возвращает Parent ? Parent->NumToonProfile_Internal() : 0
```

<a id="sym-1337167"></a>

## UMaterialInstance::GetToonProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5408 · function

```
UToonProfile * UMaterialInstance::GetToonProfile_Internal(uint32 Index) const
```

AST · строки 5408–5414

```
5411 Вызывает checkSlow(IsInGameThread())
5413 Возвращает Parent ? Parent->GetToonProfile_Internal(Index) : 0
```

<a id="sym-1337168"></a>

## UMaterialInstance::GetToonProfileOverride_Internal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5416 · function

```
UToonProfile * UMaterialInstance::GetToonProfileOverride_Internal() const
```

AST · строки 5416–5429

```
5419 Объявляет — UToonProfile* Out = nullptr;
5420 Если (bOverrideToonProfile && ToonProfileOverride)
5422   Записывает в Out значение ToonProfileOverride
5424 Иначе
5424   Если (Parent)
5426     Записывает в Out значение Parent->GetToonProfileOverride_Internal()
5428 Возвращает Out
```

<a id="sym-1337169"></a>

## UMaterialInstance::CastsRayTracedShadows

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5431 · function

```
bool UMaterialInstance::CastsRayTracedShadows() const
```

AST · строки 5431–5435

```
5434 Возвращает Parent ? Parent->CastsRayTracedShadows() : true
```

<a id="sym-1337170"></a>

## UMaterialInstance::IsTessellationEnabled

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5437 · function

```
bool UMaterialInstance::IsTessellationEnabled() const
```

AST · строки 5437–5440

```
5439 Возвращает bEnableTessellation
```

<a id="sym-1337171"></a>

## UMaterialInstance::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5442 · function

```
bool UMaterialInstance::HasSubstrateRoughnessTracking() const
```

AST · строки 5442–5445

```
5444 Возвращает Parent ? Parent->HasSubstrateRoughnessTracking() : true
```

<a id="sym-1337172"></a>

## UMaterialInstance::IsPropertyActive

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5448 · function

```
bool UMaterialInstance::IsPropertyActive(EMaterialProperty InProperty) const
```

AST · строки 5448–5452

```
5450 Объявляет — const UMaterial* Material = GetMaterial();
5451 Возвращает Material ? Material->IsPropertyActiveInDerived(InProperty, this) : false
```

<a id="sym-1337173"></a>

## UMaterialInstance::HasStaticParameters

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5454 · function

```
bool UMaterialInstance::HasStaticParameters() const
```

AST · строки 5454–5468

```
5456 Если (!StaticParametersRuntime.IsEmpty())
5458   Возвращает true
5460 Ветка препроцессора — #if WITH_EDITOR
5461   Объявляет — const UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
5462   Если (EditorOnly && !EditorOnly->StaticParameters.IsEmpty())
5464     Возвращает true
5467 Возвращает false
```

<a id="sym-1337174"></a>

## UMaterialInstance::GetStaticParameters

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5470 · function

```
FStaticParameterSet UMaterialInstance::GetStaticParameters() const
```

AST · строки 5470–5482

```
5472 Объявляет — FStaticParameterSet Result;
5473 Записывает в Result.GetRuntime() значение StaticParametersRuntime
5474 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5475   Объявляет — const UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
5476   Если (EditorOnly)
5478     Записывает в Result.EditorOnly значение EditorOnly->StaticParameters
5481 Возвращает Result
```

<a id="sym-1337175"></a>

## UMaterialInstance::CompilePropertyEx

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5485 · function

```
int32 UMaterialInstance::CompilePropertyEx(class FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

AST · строки 5485–5488

```
5487 Возвращает Parent ? Parent->CompilePropertyEx(Compiler, AttributeID) : INDEX_NONE
```

<a id="sym-1337176"></a>

## UMaterialInstance::TryGetUsedTexturesInCookCache

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5490 · function

```
bool UMaterialInstance::TryGetUsedTexturesInCookCache(TArray<TObjectPtr<UObject>> & OutTextures)
```

AST · строки 5490–5530

```
5492 Вызывает OutTextures.Empty()
5493 Объявляет — const UMaterial* BaseMaterial = GetMaterial_Concurrent();
5495 Если (!BaseMaterial || BaseMaterial->IsDefaultMaterial())
5497   Возвращает false
5500 Объявляет — const FMaterialCachedExpressionData& UsedCachedData = GetCachedExpressionData();
5501 Объявляет — TArray<const FMaterialResource*, TInlineAllocator<4>> MatchedResources = GetCookedCacheMaterialResources();
5503 Перебор — for (const FMaterialResource* CurrentResource : MatchedResources)
5505   Объявляет — const FUniformExpressionSet& CurrentSet = CurrentResource->GetUniformExpressions();
5506   Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialTextureParameterTypes; ++TypeIndex)
5508     Цикл — for (int32 TextureIndex = 0; TextureIndex < CurrentSet.GetNumTextures((EMaterialTextureParameterType)TypeIndex); ++TextureIndex)
5510       Объявляет — const FMaterialTextureParameterInfo& Parameter = CurrentSet.GetTextureParameter((EMaterialTextureParameterType)TypeIndex, TextureIndex);
5511       Объявляет — FMaterialParameterMetadata SourceValue;
5512       Объявляет — bool bIsOverriden = false;
5515       Цикл — for (int32 ParamTypeIdx = (int32)EMaterialParameterType::Texture; (ParamTypeIdx <= (int32)EMaterialParameterType::SparseVolumeTexture) && !bIsOverriden; ++ParamTypeIdx)
5517         Обновляет bIsOverriden операцией |= с GetParameterValue((EMaterialParameterType)ParamTypeIdx, Parameter.ParameterInfo, SourceValue, EMaterialGetParameterValueFlags::CheckInstanceOverrides)
5520       Если (!bIsOverriden)
5522         Вызывает OutTextures.AddUnique(UsedCachedData.EditorOnlyData->EditorReferencedDefaultTextures[Parameter.TextureIndex])
5528 Объявляет — const bool bValidCompilationOutput = MatchedResources.Num() > 0;
5529 Возвращает bValidCompilationOutput
```

<a id="sym-1337177"></a>

## UMaterialInstance::GetEditorOnlyStaticParameters

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5532 · function

```
const FStaticParameterSetEditorOnlyData & UMaterialInstance::GetEditorOnlyStaticParameters() const
```

Границы Ctags · строки 5532–5536

```
5534 Объявляет — const UMaterialInstanceEditorOnlyData* EditorOnly = GetEditorOnlyData();
5535 Возвращает EditorOnly->StaticParameters
```

<a id="sym-1337178"></a>

## UMaterialInstance::GetLightingGuidChain

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5539 · function

```
void UMaterialInstance::GetLightingGuidChain(bool bIncludeTextures,TArray<FGuid> & OutGuids) const
```

AST · строки 5539–5552

```
5541 Ветка препроцессора — #if WITH_EDITOR
5542   Если (bIncludeTextures)
5544     Вызывает OutGuids.Append(ReferencedTextureGuids)
5546   Если (Parent)
5548     Вызывает Parent->GetLightingGuidChain(bIncludeTextures, OutGuids)
5550   Вызывает Super::GetLightingGuidChain(bIncludeTextures, OutGuids)
```

<a id="sym-1337179"></a>

## UMaterialInstance::OnCookEvent

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5555 · function

```
void UMaterialInstance::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 5555–5574

```
5557 Вызывает Super::OnCookEvent(CookEvent, CookContext)
5558 Если (CookEvent == UE::Cook::ECookEvent::PlatformCookDependencies && CookContext.IsCooking())
5561   Объявляет — const ITargetPlatform* TargetPlatform = CookContext.GetTargetPlatform();
5562   Вызывает check(TargetPlatform)
5563   Объявляет — TArray<FMaterialResourceForCooking>* Resources = CachedMaterialResourcesForCooking.Find(TargetPlatform);
5564   Вызывает UE::MaterialInterface::Private::RecordMaterialDependenciesForCook(CookContext, Resources ? *Resources : TArray<FMaterialResourceForCooking>())
5567   Объявляет — UMaterialInterface* EffectiveParent = Parent ? Parent.Get() : UMaterial::GetDefaultMaterial(MD_Surface);
5568   Если (EffectiveParent && EffectiveParent->GetPackage() != GetPackage())
5570     Вызывает CookContext.AddLoadBuildDependency(UE::Cook::FCookDependency::TransitiveBuild( EffectiveParent->GetPackage()->GetFName()))
```

<a id="sym-1337180"></a>

## UMaterialInstance::CalculateTexturesSamplingInfo

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5578 · function

```
bool UMaterialInstance::CalculateTexturesSamplingInfo(UTexture * Texture,FTextureSamplingInfo & OutTextureSamplingInfo) const
```

AST · строки 5578–5586

```
5580 Объявляет — const bool bResultIsValid = Super::CalculateTexturesSamplingInfo(Texture, OutTextureSamplingInfo);
5581 Если (!bResultIsValid && Parent)
5583   Возвращает Parent->CalculateTexturesSamplingInfo(Texture, OutTextureSamplingInfo)
5585 Возвращает bResultIsValid
```

<a id="sym-1337181"></a>

## UMaterialInstance::GetTextureDensity

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5588 · function

```
float UMaterialInstance::GetTextureDensity(FName TextureName,const struct FMeshUVChannelInfo & UVChannelData) const
```

AST · строки 5588–5600

```
5590 Вызывает ensure(UVChannelData.bInitialized)
5592 Объявляет — const float Density = Super::GetTextureDensity(TextureName, UVChannelData);
5595 Если (!Density && Parent)
5597   Возвращает Parent->GetTextureDensity(TextureName, UVChannelData)
5599 Возвращает Density
```

<a id="sym-1337182"></a>

## UMaterialInstance::Equivalent

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5602 · function

```
bool UMaterialInstance::Equivalent(const UMaterialInstance * CompareTo) const
```

AST · строки 5602–5654

```
5604 Если (Parent != CompareTo->Parent || PhysMaterial != CompareTo->PhysMaterial || bOverrideSubsurfaceProfile != CompareTo->bOverrideSubsurfaceProfile || BasePropertyOverrides != CompareTo->BasePropertyOverrides || NaniteOverrideMaterial.bEnableOverride != CompareTo->NaniteOverrideMaterial.bEnableOverride || NaniteOverrideMaterial.GetOverrideMaterial() != CompareTo->NaniteOverrideMaterial.GetOverrideMaterial() )
5612   Возвращает false
5615 Если (!CompareValueArraysByExpressionGUID(TextureParameterValues, CompareTo->TextureParameterValues))
5617   Возвращает false
5619 Если (!CompareValueArraysByExpressionGUID(ScalarParameterValues, CompareTo->ScalarParameterValues))
5621   Возвращает false
5623 Если (!CompareValueArraysByExpressionGUID(VectorParameterValues, CompareTo->VectorParameterValues))
5625   Возвращает false
5627 Если (!CompareValueArraysByExpressionGUID(DoubleVectorParameterValues, CompareTo->DoubleVectorParameterValues))
5629   Возвращает false
5631 Если (!CompareValueArraysByExpressionGUID(RuntimeVirtualTextureParameterValues, CompareTo->RuntimeVirtualTextureParameterValues))
5633   Возвращает false
5635 Если (!CompareValueArraysByExpressionGUID(SparseVolumeTextureParameterValues, CompareTo->SparseVolumeTextureParameterValues))
5637   Возвращает false
5639 Если (!CompareValueArraysByExpressionGUID(FontParameterValues, CompareTo->FontParameterValues))
5641   Возвращает false
5643 Если (!CompareValueArraysByExpressionGUID(ParameterCollectionParameterValues, CompareTo->ParameterCollectionParameterValues))
5645   Возвращает false
5647 Объявляет — const FStaticParameterSet LocalStaticParameters = GetStaticParameters();
5648 Если (!LocalStaticParameters.Equivalent(CompareTo->GetStaticParameters()))
5650   Возвращает false
5653 Возвращает true
```

<a id="sym-1337183"></a>

## UMaterialInstance::IsRedundant

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5656 · function

```
bool UMaterialInstance::IsRedundant() const
```

AST · строки 5656–5730

```
5658 Если (!Parent)
5660   Возвращает false
5663 Если (NaniteOverrideMaterial.bEnableOverride)
5666   Объявляет — TObjectPtr<UMaterialInterface> MyOverride = GetNaniteOverride();
5667   Объявляет — TObjectPtr<UMaterialInterface> ParentOverride = Parent->GetNaniteOverride();
5669   Если (MyOverride != ParentOverride)
5671     Возвращает false
5675 Если (HasStaticParameters())
5677   Возвращает false
5679 Если (GetPhysicalMaterial() != Parent->GetPhysicalMaterial())
5681   Возвращает false
5683 Цикл — for (int32 i = 0; i < EPhysicalMaterialMaskColor::MAX; ++i)
5685   Если (GetPhysicalMaterialFromMap(i) != Parent->GetPhysicalMaterialFromMap(i))
5687     Возвращает false
5690 Если (GetSubsurfaceProfile_Internal() != Parent->GetSubsurfaceProfile_Internal())
5692   Возвращает false
5694 Если (Substrate::IsSubstrateEnabled() && NumSpecularProfile_Internal() > 0 && GetSpecularProfile_Internal(0) != Parent->GetSpecularProfile_Internal(0))
5696   Возвращает false
5698 Если (Substrate::IsSubstrateEnabled() && NumToonProfile_Internal() > 0 && GetToonProfile_Internal(0) != Parent->GetToonProfile_Internal(0))
5700   Возвращает false
5703 Если ( BasePropertyOverrides.bOverride_OpacityMaskClipValue || BasePropertyOverrides.bOverride_BlendMode || BasePropertyOverrides.bOverride_ShadingModel || BasePropertyOverrides.bOverride_DitheredLODTransition || BasePropertyOverrides.bOverride_CastDynamicShadowAsMasked || BasePropertyOverrides.bOverride_TwoSided || BasePropertyOverrides.bOverride_CompatibleWithLumenCardSharing || BasePropertyOverrides.bOutputTranslucentVelocity || BasePropertyOverrides.bHasPixelAnimation || BasePropertyOverrides.bOverride_UsageFlags)
5715   Возвращает false
5717 Если ( !TextureParameterValues.IsEmpty() || !ScalarParameterValues.IsEmpty() || !VectorParameterValues.IsEmpty() || !DoubleVectorParameterValues.IsEmpty() || !RuntimeVirtualTextureParameterValues.IsEmpty() || !FontParameterValues.IsEmpty() || !ParameterCollectionParameterValues.IsEmpty())
5726   Возвращает false
5729 Возвращает true
```

<a id="sym-1337184"></a>

## FindRedundantMICS

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5734 · function

```
void FindRedundantMICS(const TArray<FString> & Args)
```

AST · строки 5734–5752

```
5736 Объявляет — TArray<UObject*> MICs;
5737 Вызывает GetObjectsOfClass(UMaterialInstance::StaticClass(), MICs)
5739 Объявляет — int32 NumRedundant = 0;
5740 Цикл — for (int32 OuterIndex = 0; OuterIndex < MICs.Num(); OuterIndex++)
5742   Цикл — for (int32 InnerIndex = OuterIndex + 1; InnerIndex < MICs.Num(); InnerIndex++)
5744     Если (((UMaterialInstance*)MICs[OuterIndex])->Equivalent((UMaterialInstance*)MICs[InnerIndex]))
5746       Операция — NumRedundant++
5747       Выходит из ближайшего цикла или switch — break;
5751 Вызывает UE_LOGF(LogConsoleResponse, Display, "----------------------------- %d UMaterialInstance's %d redundant ", MICs.Num(), NumRedundant)
```

<a id="sym-1337185"></a>

## UMaterialInstance::DumpDebugInfo

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5762 · function

```
void UMaterialInstance::DumpDebugInfo(FOutputDevice & OutputDevice) const
```

AST · строки 5762–5788

```
5764 Если (Parent)
5766   Если (bHasStaticPermutationResource)
5768     Перебор — for (FMaterialResource* CurrentResource : StaticPermutationMaterialResources)
5770       Вызывает CurrentResource->DumpDebugInfo(OutputDevice)
5773     Ветка препроцессора — #if WITH_EDITOR
5774       Перебор — for (const TPair<const ITargetPlatform*, TArray<FMaterialResourceForCooking>>& It : CachedMaterialResourcesForCooking)
5776         Перебор — for (const FMaterialResourceForCooking& CurrentResource : It.Value)
5778           Вызывает CurrentResource.Resource->DumpDebugInfo(OutputDevice)
5783   Иначе
5785     Вызывает UE_LOGF(LogConsoleResponse, Display, "    This MIC does not have static permulations, and is therefore is just a version of the parent.")
```

<a id="sym-1337186"></a>

## UMaterialInstance::GetDefaultTextureAtIdx

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5790 · function

```
TObjectPtr<UObject> UMaterialInstance::GetDefaultTextureAtIdx(const int32 InIdx,TMicRecursionGuard RecursionGuard)
```

AST · строки 5790–5813

```
5792 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5793   Объявляет — const TArray<TObjectPtr<UObject>>& UsedTextures = GetDefaultTextures();
5794   Ветка препроцессора — #else
5795     Объявляет — const TArray<TObjectPtr<UObject>>& UsedTextures = ReferencedDefaultTextures;
5801 Если (UsedTextures.IsValidIndex(InIdx) && UsedTextures[InIdx] != nullptr)
5803   Возвращает UsedTextures[InIdx]
5806 Если (Parent && !RecursionGuard.Contains(this))
5808   Вызывает RecursionGuard.Set(this)
5809   Возвращает Parent->GetDefaultTextureAtIdx(InIdx, RecursionGuard)
5812 Возвращает nullptr
```

<a id="sym-1337187"></a>

## UMaterialInstance::SaveShaderStableKeys

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5815 · function

```
void UMaterialInstance::SaveShaderStableKeys(const class ITargetPlatform * TP)
```

AST · строки 5815–5827

```
5817 Ветка препроцессора — #if WITH_EDITOR
5818   Объявляет — FStableShaderKeyAndValue SaveKeyVal;
5819   Вызывает SaveKeyVal.ClassNameAndObjectPath.SetCompactFullNameFromObject(this)
5820   Объявляет — UMaterial* Base = GetMaterial();
5821   Если (Base)
5823     Записывает в SaveKeyVal.MaterialDomain значение FName(*MaterialDomainString(Base->MaterialDomain))
5825   Вызывает SaveShaderStableKeysInner(TP, SaveKeyVal)
```

<a id="sym-1337188"></a>

## UMaterialInstance::SaveShaderStableKeysInner

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5829 · function

```
void UMaterialInstance::SaveShaderStableKeysInner(const class ITargetPlatform * TP,const FStableShaderKeyAndValue & InSaveKeyVal)
```

AST · строки 5829–5852

```
5831 Ветка препроцессора — #if WITH_EDITOR
5832   Если (bHasStaticPermutationResource)
5834     Объявляет — FStableShaderKeyAndValue SaveKeyVal(InSaveKeyVal);
5835     Объявляет — TArray<FMaterialResourceForCooking>* MatRes = CachedMaterialResourcesForCooking.Find(TP);
5836     Если (MatRes)
5838       Перебор — for (FMaterialResourceForCooking& Mat : *MatRes)
5840         Если (Mat.Resource)
5842           Вызывает Mat.Resource->SaveShaderStableKeys(SaveKeyVal)
5847   Иначе
5847     Если (Parent)
5849       Вызывает Parent->SaveShaderStableKeysInner(TP, InSaveKeyVal)
```

<a id="sym-1337189"></a>

## UMaterialInstance::GetShaderTypes

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5855 · function

```
void UMaterialInstance::GetShaderTypes(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,TArray<FDebugShaderTypeInfo> & OutShaderInfo)
```

AST · строки 5855–5886

```
5857 Если (bHasStaticPermutationResource)
5859   Вызывает check(IsA(UMaterialInstanceConstant::StaticClass()))
5860   Объявляет — UMaterial* BaseMaterial = GetMaterial();
5862   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
5863   Объявляет — const EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
5865   Объявляет — TArray<FMaterialResource*> ResourcesToCache;
5866   Цикл с условием — while (FeatureLevelsToCompile != 0)
5868     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
5869     Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
5874     Объявляет — FMaterialResource* CurrentResource = FindOrCreateMaterialResource(StaticPermutationMaterialResources, BaseMaterial, this, Platform, ActiveQualityLevel);
5875     Вызывает check(CurrentResource)
5878   Объявляет — FPlatformTypeLayoutParameters LayoutParams;
5879   Вызывает LayoutParams.InitializeForPlatform(TargetPlatform)
5881   Перебор — for (FMaterialResource* CurrentResource : StaticPermutationMaterialResources)
5883     Вызывает CurrentResource->GetShaderTypes(LayoutParams, OutShaderInfo, FConservativeShaderParameters(CurrentResource))
```

<a id="sym-1337190"></a>

## UMaterialInstance::BeginAllowCachingStaticParameterValues

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5890 · function

```
void UMaterialInstance::BeginAllowCachingStaticParameterValues()
```

AST · строки 5890–5893

```
5892 Операция — ++AllowCachingStaticParameterValuesCounter
```

<a id="sym-1337191"></a>

## UMaterialInstance::EndAllowCachingStaticParameterValues

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5895 · function

```
void UMaterialInstance::EndAllowCachingStaticParameterValues()
```

AST · строки 5895–5903

```
5897 Вызывает check(AllowCachingStaticParameterValuesCounter > 0)
5898 Операция — --AllowCachingStaticParameterValuesCounter
5899 Если (AllowCachingStaticParameterValuesCounter == 0)
5901   Вызывает CachedStaticParameterValues.Reset()
```

<a id="sym-1337192"></a>

## MergeParameterOverrides

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5907 · function

```
void MergeParameterOverrides(TArray<ParameterType> & ParameterValues,const TArray<ParameterType> & SourceParameterValues)
```

AST · строки 5907–5929

```
5909 Перебор — for (const ParameterType& SourceParameter : SourceParameterValues)
5912   Объявляет — bool bExisting = false;
5913   Перебор — for (ParameterType& ExistingParameter : ParameterValues)
5915     Если (ExistingParameter.ParameterInfo.Name == SourceParameter.ParameterInfo.Name)
5917       Записывает в ExistingParameter.ParameterValue значение SourceParameter.ParameterValue
5918       Записывает в bExisting значение true
5919       Выходит из ближайшего цикла или switch — break;
5924   Если (!bExisting)
5926     Вызывает ParameterValues.Add(SourceParameter)
```

<a id="sym-1337193"></a>

## UMaterialInstance::CopyMaterialUniformParametersInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 5931 · function

```
void UMaterialInstance::CopyMaterialUniformParametersInternal(UMaterialInterface * Source)
```

AST с фрагментами · строки 5931–6034

```
5933 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
5934 Вызывает SCOPE_CYCLE_COUNTER(STAT_MaterialInstance_CopyUniformParamsInternal)
5936 Если ((Source == nullptr) || (Source == this))
5938   Завершает вызов без значения
5941 Вызывает ClearParameterValuesInternal()
5943 Если (!FPlatformProperties::IsServerOnly())
5946   Объявляет — TArray<UMaterialInterface*> Hierarchy;
5947   Объявляет — UMaterialInterface* NextSource = Source;
5948   Цикл с условием — while (NextSource)
5950     Вызывает Hierarchy.Add(NextSource)
5951     Если (UMaterialInstance* AsInstance = Cast<UMaterialInstance>(NextSource))
5953       Записывает в NextSource значение AsInstance->Parent
5955     Иначе
5957       Записывает в NextSource значение nullptr
5963   Цикл — for (int Index = Hierarchy.Num() - 1; Index >= 0; --Index)
5965     Объявляет — UMaterialInterface* Interface = Hierarchy[Index];
5968     Если (UMaterialInstance* AsInstance = Cast<UMaterialInstance>(Interface))
5970       Вызывает MergeParameterOverrides(ScalarParameterValues, AsInstance->ScalarParameterValues)
5971       Вызывает MergeParameterOverrides(VectorParameterValues, AsInstance->VectorParameterValues)
5972       Вызывает MergeParameterOverrides(DoubleVectorParameterValues, AsInstance->DoubleVectorParameterValues)
5973       Вызывает MergeParameterOverrides(TextureParameterValues, AsInstance->TextureParameterValues)
5974       Вызывает MergeParameterOverrides(RuntimeVirtualTextureParameterValues, AsInstance->RuntimeVirtualTextureParameterValues)
5975       Вызывает MergeParameterOverrides(SparseVolumeTextureParameterValues, AsInstance->SparseVolumeTextureParameterValues)
5976       Вызывает MergeParameterOverrides(ParameterCollectionParameterValues, AsInstance->ParameterCollectionParameterValues)
5979     Иначе
5979       Если (UMaterial* AsMaterial = Cast<UMaterial>(Interface))
5982         Вызывает checkSlow(ScalarParameterValues.Num() == 0)
5983         Вызывает checkSlow(VectorParameterValues.Num() == 0)
5984         Вызывает checkSlow(DoubleVectorParameterValues.Num() == 0)
5985         Вызывает checkSlow(TextureParameterValues.Num() == 0)
5986         Вызывает checkSlow(RuntimeVirtualTextureParameterValues.Num() == 0)
5987         Вызывает checkSlow(SparseVolumeTextureParameterValues.Num() == 0)
5988         Вызывает checkSlow(ParameterCollectionParameterValues.Num() == 0)
5990         Объявляет — const FMaterialResource* MaterialResource = nullptr;
5991         Если (UWorld* World = AsMaterial->GetWorld())
5993           Записывает в MaterialResource значение AsMaterial->GetMaterialResource(GetFeatureLevelShaderPlatform_Checked(World->GetFeatureLevel()))
5996         Если (!MaterialResource)
5998           Записывает в MaterialResource значение AsMaterial->GetMaterialResource(GMaxRHIShaderPlatform)
6001         Если (MaterialResource)
6004           Перебор — for (const FMaterialNumericParameterInfo& Parameter : MaterialResource->GetUniformNumericParameterExpressions())
6006             Объявляет — const UE::Shader::FValue DefaultValue = MaterialResource->GetUniformExpressions().GetDefaultParameterValue(Parameter.ParameterType, Parameter.DefaultValueOffset);
6007             Объявляет — const FMaterialParameterMetadata Meta(Parameter.ParameterType, DefaultValue);
6008             Вызывает AddParameterValueInternal(Parameter.ParameterInfo.GetName(), Meta)
6012           Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialTextureParameterTypes; TypeIndex++)
6014             Перебор — for (const FMaterialTextureParameterInfo& Parameter : MaterialResource->GetUniformTextureExpressions((EMaterialTextureParameterType)TypeIndex))
6016               Если (!Parameter.ParameterInfo.Name.IsNone())
6018                 Объявляет — FTextureParameterValue* ParameterValue = new(TextureParameterValues) FTextureParameterValue;
6019                 Записывает в ParameterValue->ParameterInfo.Name значение Parameter.ParameterInfo.GetName()
6020                 Вызывает Parameter.GetGameThreadTextureValue(AsMaterial, *MaterialResource, static_cast<UTexture *&>(ParameterValue->ParameterValue))
6028   Вызывает InitResources()
6031 Ветка препроцессора — #if WITH_EDITOR
6032   Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
```

<a id="sym-1337194"></a>

## UMaterialInstance::OverrideTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 6037 · function

```
void UMaterialInstance::OverrideTextureParameterValue(const UTexture * InTextureToOverride,UTexture * OverrideTexture)
```

AST · строки 6037–6100

```
6039 Объявляет — int32 OverrideIndex = -1;
6043 Цикл — for (int32 i = TransientTextureParameterOverrides.Num() - 1; i >= 0; --i)
6045   Объявляет — FTextureParameterOverride* CurrentOverride = &TransientTextureParameterOverrides[i];
6046   Если (CurrentOverride->PreviousTexture == InTextureToOverride)
6048     Записывает в OverrideIndex значение i
6049     Выходит из ближайшего цикла или switch — break;
6053 Если (OverrideTexture == nullptr)
6056   Если (OverrideIndex != -1)
6059     Вызывает OverrideTextureParameterValueInternal(TransientTextureParameterOverrides[OverrideIndex].OverrideTexture, TransientTextureParameterOverrides[OverrideIndex].PreviousTexture)
6060     Вызывает TransientTextureParameterOverrides.RemoveAt(OverrideIndex)
6063 Иначе
6066   Объявляет — TObjectPtr<UTexture> OldTexture = OverrideTextureParameterValueInternal(InTextureToOverride, OverrideTexture);
6067   Если (OverrideIndex == -1 && OldTexture != nullptr)
6069     Объявляет — int32 NewArraySize = TransientTextureParameterOverrides.Add(FTextureParameterOverride(OldTexture, OverrideTexture));
6070     Записывает в OverrideIndex значение NewArraySize - 1
6074 Объявляет — UMaterialInstance* ParentInstance = Parent.Get() ? Cast<UMaterialInstance>(Parent) : nullptr;
6075 Если (ParentInstance)
6077   Объявляет — uint32 OldParentParameterOverrideCount = ParentInstance->TransientTextureParameterOverrides.Num();
6078   Вызывает ParentInstance->OverrideTextureParameterValue(InTextureToOverride, OverrideTexture)
6081   Если (OldParentParameterOverrideCount != ParentInstance->TransientTextureParameterOverrides.Num())
6083     Объявляет — FMaterialInstanceRenderProxy* LocalRenderProxy = RenderProxy;
6084     Если (LocalRenderProxy)
6086       Вызывает ENQUEUE_RENDER_COMMAND(RefreshMIParameterValue) ( [LocalRenderProxy](FRHICommandListImmediate& RHICmdList) { LocalRenderProxy->CacheUniformExpressions(RHICmdList, false); } )
6094     Ветка препроцессора — #if WITH_EDITOR
6095       Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
```

<a id="sym-1337195"></a>

## UMaterialInstance::OverrideTextureParameterValue::__anon5823658d0d02

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 6089 · function

```
UMaterialInstance::OverrideTextureParameterValue::__anon5823658d0d02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 6089–6091

```
6088 Захват лямбды — [LocalRenderProxy]
6090 Вызывает LocalRenderProxy->CacheUniformExpressions(RHICmdList, false)
```

<a id="sym-1337196"></a>

## UMaterialInstance::OverrideTextureParameterValueInternal

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 6102 · function

```
TObjectPtr<UTexture> UMaterialInstance::OverrideTextureParameterValueInternal(const UTexture * InTextureToOverride,UTexture * OverrideTexture)
```

AST · строки 6102–6117

```
6104 Объявляет — TObjectPtr<UTexture> OldTexture = nullptr;
6105 Цикл — for (int32 i = 0; i < TextureParameterValues.Num(); ++i)
6107   Если (TextureParameterValues[i].ParameterValue == InTextureToOverride)
6110     Объявляет — TObjectPtr<class UTexture> OldParameterValue = TextureParameterValues[i].ParameterValue;
6111     Вызывает SetTextureParameterValueInternal(TextureParameterValues[i].ParameterInfo, OverrideTexture)
6112     Записывает в OldTexture значение OldParameterValue
6116 Возвращает OldTexture
```

<a id="sym-1337197"></a>

## UMaterialInstance::ResetAllTextureParameterOverrides

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 6119 · function

```
void UMaterialInstance::ResetAllTextureParameterOverrides()
```

AST · строки 6119–6132

```
6122 Цикл — for (int32 i = TransientTextureParameterOverrides.Num() - 1; i >= 0; --i)
6124   Вызывает OverrideTextureParameterValue(TransientTextureParameterOverrides[i].PreviousTexture, nullptr)
6127 Объявляет — UMaterialInstance* ParentInstance = Parent.Get() ? Cast<UMaterialInstance>(Parent) : nullptr;
6128 Если (ParentInstance)
6130   Вызывает ParentInstance->ResetAllTextureParameterOverrides()
```

<a id="sym-1337198"></a>

## UMaterialInstance::GetTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 6135 · function

```
bool UMaterialInstance::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTexture * & OutValue,bool bOveriddenOnly) const
```

AST · строки 6135–6153

```
6137 Объявляет — bool bResult = Super::GetTextureParameterValue(ParameterInfo, OutValue, bOveriddenOnly);
6138 Ветка препроцессора — #if WITH_EDITOR
6140   Если (bResult)
6142     Цикл — for (int32 i = 0; i < TransientTextureParameterOverrides.Num(); ++i)
6144       Если (TransientTextureParameterOverrides[i].OverrideTexture == OutValue)
6146         Записывает в OutValue значение TransientTextureParameterOverrides[i].PreviousTexture.Get()
6152 Возвращает bResult
```

<a id="sym-1337199"></a>

## UMaterialInstance::GetTextureCollectionParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstance.cpp, строка 6155 · function

```
bool UMaterialInstance::GetTextureCollectionParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTextureCollection * & OutValue,bool bOveriddenOnly) const
```

AST · строки 6155–6159

```
6157 Объявляет — bool bResult = Super::GetTextureCollectionParameterValue(ParameterInfo, OutValue, bOveriddenOnly);
6158 Возвращает bResult
```

<a id="sym-1337200"></a>

## UMaterialInstanceConstant::UMaterialInstanceConstant

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 19 · function

```
UMaterialInstanceConstant::UMaterialInstanceConstant(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–23

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в PhysMaterialMask значение nullptr
```

<a id="sym-1337201"></a>

## UMaterialInstanceConstant::FinishDestroy

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 25 · function

```
void UMaterialInstanceConstant::FinishDestroy()
```

Передаёт управление Super::FinishDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Super::FinishDestroy()
```

<a id="sym-1337202"></a>

## UMaterialInstanceConstant::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 30 · function

```
void UMaterialInstanceConstant::PostLoad()
```

AST · строки 30–34

```
32 Вызывает LLM_SCOPE(ELLMTag::Materials)
33 Вызывает Super::PostLoad()
```

<a id="sym-1337203"></a>

## UMaterialInstanceConstant::K2_GetVectorParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 36 · function

```
FLinearColor UMaterialInstanceConstant::K2_GetVectorParameterValue(FName ParameterName)
```

AST · строки 36–41

```
38 Объявляет — FLinearColor Result(0,0,0);
39 Вызывает Super::GetVectorParameterValue(ParameterName, Result)
40 Возвращает Result
```

<a id="sym-1337204"></a>

## UMaterialInstanceConstant::K2_GetScalarParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 43 · function

```
float UMaterialInstanceConstant::K2_GetScalarParameterValue(FName ParameterName)
```

AST · строки 43–48

```
45 Объявляет — float Result = 0.f;
46 Вызывает Super::GetScalarParameterValue(ParameterName, Result)
47 Возвращает Result
```

<a id="sym-1337205"></a>

## UMaterialInstanceConstant::K2_GetTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 50 · function

```
UTexture * UMaterialInstanceConstant::K2_GetTextureParameterValue(FName ParameterName)
```

AST · строки 50–55

```
52 Объявляет — UTexture* Result = NULL;
53 Вызывает Super::GetTextureParameterValue(ParameterName, Result)
54 Возвращает Result
```

<a id="sym-1337206"></a>

## UMaterialInstanceConstant::K2_GetTextureCollectionParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 57 · function

```
UTextureCollection * UMaterialInstanceConstant::K2_GetTextureCollectionParameterValue(FName ParameterName)
```

AST · строки 57–62

```
59 Объявляет — UTextureCollection* Result = NULL;
60 Вызывает Super::GetTextureCollectionParameterValue(ParameterName, Result)
61 Возвращает Result
```

<a id="sym-1337207"></a>

## UMaterialInstanceConstant::GetPhysicalMaterialMask

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 64 · function

```
UPhysicalMaterialMask * UMaterialInstanceConstant::GetPhysicalMaterialMask() const
```

AST · строки 64–67

```
66 Возвращает PhysMaterialMask
```

<a id="sym-1337208"></a>

## UMaterialInstanceConstant::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 70 · function

```
void UMaterialInstanceConstant::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 70–75

```
72 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
74 Записывает в ParameterStateId значение FGuid::NewGuid()
```

<a id="sym-1337209"></a>

## UMaterialInstanceConstant::SetParentEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 77 · function

```
void UMaterialInstanceConstant::SetParentEditorOnly(UMaterialInterface * NewParent,bool RecacheShader)
```

AST · строки 77–88

```
79 Вызывает checkf(!Parent || GIsEditor || IsRunningCommandlet(), TEXT("SetParentEditorOnly() may only be used to initialize (not change) the parent outside of the editor, GIsEditor=%d, IsRunningCommandlet()=%d"), GIsEditor ? 1 : 0, IsRunningCommandlet() ? 1 : 0)
83 Если (SetParentInternal(NewParent, RecacheShader))
85   Вызывает ValidateStaticPermutationAllowed()
86   Вызывает UpdateCachedData()
```

<a id="sym-1337210"></a>

## UMaterialInstanceConstant::CopyMaterialUniformParametersEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 90 · function

```
void UMaterialInstanceConstant::CopyMaterialUniformParametersEditorOnly(UMaterialInterface * Source,bool bIncludeStaticParams)
```

AST · строки 90–111

```
92 Вызывает CopyMaterialUniformParametersInternal(Source)
94 Если (bIncludeStaticParams && (Source != nullptr) && (Source != this))
96   Если (UMaterialInstance* SourceMatInst = Cast<UMaterialInstance>(Source))
98     Объявляет — FStaticParameterSet SourceParamSet;
99     Вызывает SourceMatInst->GetStaticParameterValues(SourceParamSet)
101     Объявляет — FStaticParameterSet MyParamSet;
102     Вызывает GetStaticParameterValues(MyParamSet)
104     Записывает в MyParamSet.StaticSwitchParameters значение SourceParamSet.StaticSwitchParameters
106     Вызывает UpdateStaticPermutation(MyParamSet)
108     Вызывает InitResources()
```

<a id="sym-1337211"></a>

## UMaterialInstanceConstant::SetVectorParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 113 · function

```
void UMaterialInstanceConstant::SetVectorParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,FLinearColor Value)
```

AST · строки 113–117

```
115 Вызывает check(GIsEditor || IsRunningCommandlet())
116 Вызывает SetVectorParameterValueInternal(ParameterInfo,Value)
```

<a id="sym-1337212"></a>

## UMaterialInstanceConstant::SetDoubleVectorParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 119 · function

```
void UMaterialInstanceConstant::SetDoubleVectorParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,FVector4d Value)
```

AST · строки 119–123

```
121 Вызывает check(GIsEditor || IsRunningCommandlet())
122 Вызывает SetDoubleVectorParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337213"></a>

## UMaterialInstanceConstant::SetScalarParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 125 · function

```
void UMaterialInstanceConstant::SetScalarParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,float Value)
```

AST · строки 125–129

```
127 Вызывает check(GIsEditor || IsRunningCommandlet())
128 Вызывает SetScalarParameterValueInternal(ParameterInfo,Value)
```

<a id="sym-1337214"></a>

## UMaterialInstanceConstant::SetScalarParameterAtlasEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 131 · function

```
void UMaterialInstanceConstant::SetScalarParameterAtlasEditorOnly(const FMaterialParameterInfo & ParameterInfo,FScalarParameterAtlasInstanceData AtlasData)
```

AST · строки 131–135

```
133 Вызывает check(GIsEditor || IsRunningCommandlet())
134 Вызывает SetScalarParameterAtlasInternal(ParameterInfo, AtlasData)
```

<a id="sym-1337215"></a>

## UMaterialInstanceConstant::SetTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 137 · function

```
void UMaterialInstanceConstant::SetTextureParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,UTexture * Value)
```

AST · строки 137–141

```
139 Вызывает check(GIsEditor || IsRunningCommandlet())
140 Вызывает SetTextureParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337216"></a>

## UMaterialInstanceConstant::SetTextureCollectionParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 143 · function

```
void UMaterialInstanceConstant::SetTextureCollectionParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,UTextureCollection * Value)
```

AST · строки 143–147

```
145 Вызывает check(GIsEditor || IsRunningCommandlet())
146 Вызывает SetTextureCollectionParameterValueInternal(ParameterInfo,Value)
```

<a id="sym-1337217"></a>

## UMaterialInstanceConstant::SetParameterCollectionParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 149 · function

```
void UMaterialInstanceConstant::SetParameterCollectionParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,UMaterialParameterCollection * Value)
```

AST · строки 149–153

```
151 Вызывает check(GIsEditor || IsRunningCommandlet())
152 Вызывает SetParameterCollectionParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337218"></a>

## UMaterialInstanceConstant::SetRuntimeVirtualTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 155 · function

```
void UMaterialInstanceConstant::SetRuntimeVirtualTextureParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,URuntimeVirtualTexture * Value)
```

AST · строки 155–159

```
157 Вызывает check(GIsEditor || IsRunningCommandlet())
158 Вызывает SetRuntimeVirtualTextureParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337219"></a>

## UMaterialInstanceConstant::SetSparseVolumeTextureParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 161 · function

```
void UMaterialInstanceConstant::SetSparseVolumeTextureParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,USparseVolumeTexture * Value)
```

AST · строки 161–165

```
163 Вызывает check(GIsEditor || IsRunningCommandlet())
164 Вызывает SetSparseVolumeTextureParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337220"></a>

## UMaterialInstanceConstant::SetFontParameterValueEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 167 · function

```
void UMaterialInstanceConstant::SetFontParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,class UFont * FontValue,int32 FontPage)
```

AST · строки 167–171

```
169 Вызывает check(GIsEditor || IsRunningCommandlet())
170 Вызывает SetFontParameterValueInternal(ParameterInfo, FontValue, FontPage)
```

<a id="sym-1337221"></a>

## UMaterialInstanceConstant::ClearParameterValuesEditorOnly

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 173 · function

```
void UMaterialInstanceConstant::ClearParameterValuesEditorOnly()
```

AST · строки 173–177

```
175 Вызывает check(GIsEditor || IsRunningCommandlet())
176 Вызывает ClearParameterValuesInternal()
```

<a id="sym-1337222"></a>

## UMaterialInstanceConstant::GetAssetRegistryTags

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 179 · function

```
void UMaterialInstanceConstant::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 179–184

```
181 Вызывает Super::GetAssetRegistryTags(Context)
183 Вызывает Context.AddTag(FAssetRegistryTag("HasStaticPermutationResource", bHasStaticPermutationResource ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-1337223"></a>

## FMaterialInstanceCachedData::InitializeForConstant

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 187 · function

```
void FMaterialInstanceCachedData::InitializeForConstant(const FMaterialLayersFunctions * Layers,const FMaterialLayersFunctions * ParentLayers)
```

AST · строки 187–201

```
189 Объявляет — const int32 NumLayers = Layers ? Layers->Layers.Num() : 0;
190 Вызывает ParentLayerIndexRemap.Empty(NumLayers)
191 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; ++LayerIndex)
193   Объявляет — int32 ParentLayerIndex = INDEX_NONE;
194   Если (ParentLayers && Layers->EditorOnly.LayerLinkStates[LayerIndex] == EMaterialLayerLinkState::LinkedToParent)
196     Объявляет — const FGuid& LayerGuid = Layers->EditorOnly.LayerGuids[LayerIndex];
197     Записывает в ParentLayerIndex значение ParentLayers->EditorOnly.LayerGuids.Find(LayerGuid)
199   Вызывает ParentLayerIndexRemap.Add(ParentLayerIndex)
```

<a id="sym-1337224"></a>

## UMaterialInstanceConstant::UpdateCachedData

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 204 · function

```
void UMaterialInstanceConstant::UpdateCachedData()
```

AST · строки 204–262

```
207 Вызывает ReferencedDefaultTextures.Empty()
210 Если (!bLoadedCachedData)
212   Если (!CachedData)
214     Вызывает CachedData.Reset(new FMaterialInstanceCachedData())
217   Объявляет — FMaterialLayersFunctions Layers;
218   Объявляет — const bool bHasLayers = GetMaterialLayers(Layers);
220   Объявляет — FMaterialLayersFunctions ParentLayers;
221   Объявляет — const bool bParentHasLayers = Parent && Parent->GetMaterialLayers(ParentLayers);
222   Вызывает CachedData->InitializeForConstant(bHasLayers ? &Layers : nullptr, bParentHasLayers ? &ParentLayers : nullptr)
223   Если (RenderProxy)
225     Вызывает RenderProxy->GameThread_UpdateCachedData(*CachedData)
229 Если (!bLoadedCachedExpressionData)
231   Объявляет — const bool bUsingNewHLSLGenerator = IsUsingNewHLSLGenerator();
232   Объявляет — TUniquePtr<FMaterialCachedExpressionData> LocalCachedExpressionData;
236   Объявляет — const FStaticParameterSet& LocalStaticParameters = GetStaticParameters();
237   Если (LocalStaticParameters.bHasMaterialLayers)
239     Объявляет — UMaterial* BaseMaterial = GetMaterial();
241     Объявляет — FMaterialLayersFunctions MaterialLayers;
242     Вызывает LocalStaticParameters.GetMaterialLayers(MaterialLayers)
244     Вызывает LocalCachedExpressionData.Reset(new FMaterialCachedExpressionData())
245     Вызывает LocalCachedExpressionData->AnalyzeMaterial(*BaseMaterial, &MaterialLayers)
247     Записывает в ReferencedDefaultTextures значение LocalCachedExpressionData->EditorOnlyData->EditorReferencedDefaultTextures
250   Записывает в CachedExpressionData значение MoveTemp(LocalCachedExpressionData)
251   Если (CachedExpressionData)
253     Записывает в EditorOnlyData->CachedExpressionData значение CachedExpressionData->EditorOnlyData
256   Ветка препроцессора — #if WITH_EDITOR
257     Вызывает FObjectCacheEventSink::NotifyReferencedTextureChanged_Concurrent(this)
261 Вызывает CacheTexturesSamplingInfo()
```

<a id="sym-1337225"></a>

## UMaterialInstanceConstant::SetNaniteOverrideMaterial

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 264 · function

```
void UMaterialInstanceConstant::SetNaniteOverrideMaterial(bool bInEnableOverride,UMaterialInterface * InOverrideMaterial)
```

AST · строки 264–268

```
266 Записывает в NaniteOverrideMaterial.bEnableOverride значение bInEnableOverride
267 Записывает в NaniteOverrideMaterial.OverrideMaterialEditor значение InOverrideMaterial
```

<a id="sym-1337226"></a>

## GetMICParameterStateIdCRCRecursive

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 271 · function

```
uint32 GetMICParameterStateIdCRCRecursive(const UMaterialInstanceConstant * MIC)
```

AST · строки 271–284

```
273 Объявляет — uint32 CRC = 0;
274 Если (MIC && !MIC->GetReentrantFlag())
276   Объявляет — FMICReentranceGuard Guard(MIC);
277   Объявляет — UMaterialInstanceConstant* Next = Cast<UMaterialInstanceConstant>(MIC->Parent);
278   Записывает в CRC значение GetMICParameterStateIdCRCRecursive(Next)
280   Записывает в CRC значение FCrc::TypeCrc32(MIC->ParameterStateId, CRC)
283 Возвращает CRC
```

<a id="sym-1337227"></a>

## UMaterialInstanceConstant::ComputeAllStateCRC

Source/Runtime/Engine/Private/Materials/MaterialInstanceConstant.cpp, строка 286 · function

```
uint32 UMaterialInstanceConstant::ComputeAllStateCRC() const
```

AST · строки 286–299

```
288 Объявляет — uint32 CRC = Super::ComputeAllStateCRC();
290 Объявляет — const UMaterial* BaseMaterial = GetMaterial();
291 Если (BaseMaterial)
293   Записывает в CRC значение FCrc::TypeCrc32(BaseMaterial->StateId, CRC)
296 Записывает в CRC значение FCrc::TypeCrc32(GetMICParameterStateIdCRCRecursive(this), CRC)
298 Возвращает CRC
```

<a id="sym-1337228"></a>

## UMaterialInstanceDynamic::UMaterialInstanceDynamic

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 20 · function

```
UMaterialInstanceDynamic::UMaterialInstanceDynamic(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-1337229"></a>

## FMaterialInstanceCachedData::InitializeForDynamic

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 25 · function

```
void FMaterialInstanceCachedData::InitializeForDynamic(const FMaterialLayersFunctions * ParentLayers)
```

AST · строки 25–33

```
27 Объявляет — const int32 NumLayers = ParentLayers ? ParentLayers->Layers.Num() : 0;
28 Вызывает ParentLayerIndexRemap.Empty(NumLayers)
29 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; ++LayerIndex)
31   Вызывает ParentLayerIndexRemap.Add(LayerIndex)
```

<a id="sym-1337230"></a>

## UMaterialInstanceDynamic::UpdateCachedLayerData

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 35 · function

```
void UMaterialInstanceDynamic::UpdateCachedLayerData()
```

AST · строки 35–54

```
37 Объявляет — FMaterialLayersFunctions ParentLayers;
38 Объявляет — bool bParentHasLayers = false;
39 Если (Parent)
41   Записывает в bParentHasLayers значение Parent->GetMaterialLayers(ParentLayers)
44 Если (!CachedData)
46   Вызывает CachedData.Reset(new FMaterialInstanceCachedData())
48 Вызывает CachedData->InitializeForDynamic(bParentHasLayers ? &ParentLayers : nullptr)
50 Если (RenderProxy)
52   Вызывает RenderProxy->GameThread_UpdateCachedData(*CachedData)
```

<a id="sym-1337231"></a>

## UMaterialInstanceDynamic::UpdateCachedDataDynamic

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 56 · function

```
void UMaterialInstanceDynamic::UpdateCachedDataDynamic()
```

AST · строки 56–64

```
58 Вызывает UpdateCachedLayerData()
59 Вызывает CacheTexturesSamplingInfo()
61 Ветка препроцессора — #if WITH_EDITOR
62   Вызывает FObjectCacheEventSink::NotifyReferencedTextureChanged_Concurrent(this)
```

<a id="sym-1337232"></a>

## UMaterialInstanceDynamic::UpdateCachedData

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 67 · function

```
void UMaterialInstanceDynamic::UpdateCachedData()
```

Передаёт управление UpdateCachedDataDynamic без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает UpdateCachedDataDynamic()
```

<a id="sym-1337233"></a>

## UMaterialInstanceDynamic::InitializeMID

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 73 · function

```
void UMaterialInstanceDynamic::InitializeMID(class UMaterialInterface * ParentMaterial)
```

AST · строки 73–109

```
75 Вызывает SetParentInternal(ParentMaterial, false)
76 Вызывает UpdateCachedLayerData()
78 Если (CanCacheTexturesSamplingInfo())
95   Если (const TSharedPtr<const FMaterialCachedTexturesSamplingInfo> ParentCachedTexturesSamplingInfo = ParentMaterial ? ParentMaterial->GetCachedTexturesSamplingInfo() : TSharedPtr<const FMaterialCachedTexturesSamplingInfo>{})
97     Объявляет — UE::TWriteScopeLock<UMaterialInterface::FCacheRWLock> WriteLock(CachedTexturesSamplingInfoLock);
98     Записывает в CachedTexturesSamplingInfo значение MakeShared<FMaterialCachedTexturesSamplingInfo>(*ParentCachedTexturesSamplingInfo)
100   Иначе
102     Вызывает CacheTexturesSamplingInfo()
106 Ветка препроцессора — #if WITH_EDITOR
107   Вызывает FObjectCacheEventSink::NotifyReferencedTextureChanged_Concurrent(this)
```

<a id="sym-1337234"></a>

## UMaterialInstanceDynamic::Create

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 111 · function

```
UMaterialInstanceDynamic * UMaterialInstanceDynamic::Create(UMaterialInterface * ParentMaterial,UObject * InOuter,FName Name)
```

AST · строки 111–162

```
113 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
115 Объявляет — UPackage* TransientPackage = GetTransientPackage();
117 Объявляет — UObject* Outer = InOuter ? InOuter : TransientPackage;
119 Если (Name == NAME_None && ParentMaterial)
121   Записывает в Name значение MakeUniqueObjectName(InOuter, UMaterialInstanceDynamic::StaticClass(), FName(FString("MID_") + ParentMaterial->GetName()))
124 Если (Name != NAME_None)
126   Объявляет — UMaterialInstanceDynamic* ExistingMID = FindObjectFast<UMaterialInstanceDynamic>(Outer, *Name.ToString(), EFindObjectFlags::ExactClass);
127   Если (ExistingMID)
129     Объявляет — bool bRenamed = false;
131     Ветка препроцессора — #if WITH_EDITOR
133       Объявляет — AActor* OwningActor = Cast<AActor>(Outer);
134       Если (!OwningActor)
136         Записывает в OwningActor значение Outer->GetTypedOuter<AActor>()
139       Если (OwningActor && OwningActor->IsRunningUserConstructionScript())
141         Записывает в bRenamed значение true
144         Вызывает ExistingMID->Rename( nullptr, TransientPackage, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional )
152     Если (!bRenamed)
155       Записывает в Name значение MakeUniqueObjectName(Outer, UMaterialInstanceDynamic::StaticClass(), Name)
159 Объявляет — UMaterialInstanceDynamic* MID = NewObject<UMaterialInstanceDynamic>(Outer, Name);
160 Вызывает MID->InitializeMID(ParentMaterial)
161 Возвращает MID
```

<a id="sym-1337235"></a>

## UMaterialInstanceDynamic::SetVectorParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 164 · function

```
void UMaterialInstanceDynamic::SetVectorParameterValue(FName ParameterName,FLinearColor Value)
```

AST · строки 164–168

```
166 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
167 Вызывает SetVectorParameterValueInternal(ParameterInfo,Value)
```

<a id="sym-1337236"></a>

## UMaterialInstanceDynamic::SetDoubleVectorParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 170 · function

```
void UMaterialInstanceDynamic::SetDoubleVectorParameterValue(FName ParameterName,FVector4 Value)
```

AST · строки 170–174

```
172 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
173 Вызывает SetDoubleVectorParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337237"></a>

## UMaterialInstanceDynamic::SetVectorParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 176 · function

```
void UMaterialInstanceDynamic::SetVectorParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,FLinearColor Value)
```

Передаёт управление SetVectorParameterValueInternal с аргументами ParameterInfo, Value. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает SetVectorParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337238"></a>

## UMaterialInstanceDynamic::K2_GetVectorParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 181 · function

```
FLinearColor UMaterialInstanceDynamic::K2_GetVectorParameterValue(FName ParameterName)
```

AST · строки 181–187

```
183 Объявляет — FLinearColor Result(0,0,0);
184 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
185 Вызывает Super::GetVectorParameterValue(ParameterInfo, Result)
186 Возвращает Result
```

<a id="sym-1337239"></a>

## UMaterialInstanceDynamic::K2_GetVectorParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 189 · function

```
FLinearColor UMaterialInstanceDynamic::K2_GetVectorParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo)
```

AST · строки 189–194

```
191 Объявляет — FLinearColor Result(0, 0, 0);
192 Вызывает Super::GetVectorParameterValue(ParameterInfo, Result)
193 Возвращает Result
```

<a id="sym-1337240"></a>

## UMaterialInstanceDynamic::SetScalarParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 196 · function

```
void UMaterialInstanceDynamic::SetScalarParameterValue(FName ParameterName,float Value)
```

AST · строки 196–200

```
198 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
199 Вызывает SetScalarParameterValueInternal(ParameterInfo,Value)
```

<a id="sym-1337241"></a>

## UMaterialInstanceDynamic::SetScalarParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 202 · function

```
void UMaterialInstanceDynamic::SetScalarParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,float Value)
```

Передаёт управление SetScalarParameterValueInternal с аргументами ParameterInfo, Value. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает SetScalarParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337242"></a>

## UMaterialInstanceDynamic::InitializeScalarParameterAndGetIndex

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 207 · function

```
bool UMaterialInstanceDynamic::InitializeScalarParameterAndGetIndex(const FName & ParameterName,float Value,int32 & OutParameterIndex)
```

AST · строки 207–217

```
209 Записывает в OutParameterIndex значение INDEX_NONE
211 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
212 Вызывает SetScalarParameterValueInternal(ParameterInfo, Value)
214 Записывает в OutParameterIndex значение GameThread_FindParameterIndexByName(ScalarParameterValues, ParameterInfo)
216 Возвращает (OutParameterIndex != INDEX_NONE)
```

<a id="sym-1337243"></a>

## UMaterialInstanceDynamic::SetScalarParameterByIndex

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 219 · function

```
bool UMaterialInstanceDynamic::SetScalarParameterByIndex(int32 ParameterIndex,float Value)
```

Возвращает результат SetScalarParameterByIndexInternal с аргументами ParameterIndex, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает SetScalarParameterByIndexInternal(ParameterIndex, Value)
```

<a id="sym-1337244"></a>

## UMaterialInstanceDynamic::InitializeVectorParameterAndGetIndex

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 224 · function

```
bool UMaterialInstanceDynamic::InitializeVectorParameterAndGetIndex(const FName & ParameterName,const FLinearColor & Value,int32 & OutParameterIndex)
```

AST · строки 224–234

```
226 Записывает в OutParameterIndex значение INDEX_NONE
228 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
229 Вызывает SetVectorParameterValueInternal(ParameterInfo, Value)
231 Записывает в OutParameterIndex значение GameThread_FindParameterIndexByName(VectorParameterValues, ParameterInfo)
233 Возвращает (OutParameterIndex != INDEX_NONE)
```

<a id="sym-1337245"></a>

## UMaterialInstanceDynamic::SetVectorParameterByIndex

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 236 · function

```
bool UMaterialInstanceDynamic::SetVectorParameterByIndex(int32 ParameterIndex,const FLinearColor & Value)
```

Возвращает результат SetVectorParameterByIndexInternal с аргументами ParameterIndex, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает SetVectorParameterByIndexInternal(ParameterIndex, Value)
```

<a id="sym-1337246"></a>

## UMaterialInstanceDynamic::K2_GetScalarParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 241 · function

```
float UMaterialInstanceDynamic::K2_GetScalarParameterValue(FName ParameterName)
```

AST · строки 241–247

```
243 Объявляет — float Result = 0.f;
244 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
245 Вызывает Super::GetScalarParameterValue(ParameterInfo, Result)
246 Возвращает Result
```

<a id="sym-1337247"></a>

## UMaterialInstanceDynamic::K2_GetScalarParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 249 · function

```
float UMaterialInstanceDynamic::K2_GetScalarParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo)
```

AST · строки 249–254

```
251 Объявляет — float Result = 0.f;
252 Вызывает Super::GetScalarParameterValue(ParameterInfo, Result)
253 Возвращает Result
```

<a id="sym-1337248"></a>

## UMaterialInstanceDynamic::SetTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 256 · function

```
void UMaterialInstanceDynamic::SetTextureParameterValue(FName ParameterName,UTexture * Value)
```

AST · строки 256–260

```
258 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
259 Вызывает SetTextureParameterValueByInfo(ParameterInfo, Value)
```

<a id="sym-1337249"></a>

## UMaterialInstanceDynamic::SetTextureParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 262 · function

```
void UMaterialInstanceDynamic::SetTextureParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,UTexture * Value)
```

AST · строки 262–274

```
265 Объявляет — UTexture* RenamedTexture = NULL;
266 Вызывает Super::GetTextureParameterValue(ParameterInfo, RenamedTexture)
268 Если (Value && RenamedTexture && Value->GetFName() != RenamedTexture->GetFName())
270   Вызывает RenamedTextures.FindOrAdd(Value->GetFName()).AddUnique(RenamedTexture->GetFName())
273 Вызывает SetTextureParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337250"></a>

## UMaterialInstanceDynamic::SetRuntimeVirtualTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 276 · function

```
void UMaterialInstanceDynamic::SetRuntimeVirtualTextureParameterValue(FName ParameterName,class URuntimeVirtualTexture * Value)
```

AST · строки 276–280

```
278 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
279 Вызывает SetRuntimeVirtualTextureParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337251"></a>

## UMaterialInstanceDynamic::SetRuntimeVirtualTextureParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 282 · function

```
void UMaterialInstanceDynamic::SetRuntimeVirtualTextureParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,class URuntimeVirtualTexture * Value)
```

Передаёт управление SetRuntimeVirtualTextureParameterValueInternal с аргументами ParameterInfo, Value. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает SetRuntimeVirtualTextureParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337252"></a>

## UMaterialInstanceDynamic::SetSparseVolumeTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 287 · function

```
void UMaterialInstanceDynamic::SetSparseVolumeTextureParameterValue(FName ParameterName,class USparseVolumeTexture * Value)
```

AST · строки 287–291

```
289 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
290 Вызывает SetSparseVolumeTextureParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337253"></a>

## UMaterialInstanceDynamic::K2_GetTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 293 · function

```
UTexture * UMaterialInstanceDynamic::K2_GetTextureParameterValue(FName ParameterName)
```

AST · строки 293–299

```
295 Объявляет — UTexture* Result = NULL;
296 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
297 Вызывает Super::GetTextureParameterValue(ParameterInfo, Result)
298 Возвращает Result
```

<a id="sym-1337254"></a>

## UMaterialInstanceDynamic::K2_GetTextureParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 301 · function

```
UTexture * UMaterialInstanceDynamic::K2_GetTextureParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo)
```

AST · строки 301–306

```
303 Объявляет — UTexture* Result = NULL;
304 Вызывает Super::GetTextureParameterValue(ParameterInfo, Result)
305 Возвращает Result
```

<a id="sym-1337255"></a>

## UMaterialInstanceDynamic::SetTextureCollectionParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 308 · function

```
void UMaterialInstanceDynamic::SetTextureCollectionParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,UTextureCollection * Value)
```

Передаёт управление SetTextureCollectionParameterValueInternal с аргументами ParameterInfo, Value. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает SetTextureCollectionParameterValueInternal(ParameterInfo, Value)
```

<a id="sym-1337256"></a>

## UMaterialInstanceDynamic::SetTextureCollectionParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 313 · function

```
void UMaterialInstanceDynamic::SetTextureCollectionParameterValue(FName ParameterName,UTextureCollection * Value)
```

AST · строки 313–317

```
315 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
316 Вызывает SetTextureCollectionParameterValueByInfo(ParameterInfo, Value)
```

<a id="sym-1337257"></a>

## UMaterialInstanceDynamic::K2_GetTextureCollectionParameterValueByInfo

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 319 · function

```
UTextureCollection * UMaterialInstanceDynamic::K2_GetTextureCollectionParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo)
```

AST · строки 319–324

```
321 Объявляет — UTextureCollection* Result = NULL;
322 Вызывает Super::GetTextureCollectionParameterValue(ParameterInfo, Result)
323 Возвращает Result
```

<a id="sym-1337258"></a>

## UMaterialInstanceDynamic::K2_GetTextureCollectionParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 326 · function

```
UTextureCollection * UMaterialInstanceDynamic::K2_GetTextureCollectionParameterValue(FName ParameterName)
```

AST · строки 326–330

```
328 Объявляет — FMaterialParameterInfo ParameterInfo(ParameterName);
329 Возвращает K2_GetTextureCollectionParameterValueByInfo(ParameterInfo)
```

<a id="sym-1337259"></a>

## UMaterialInstanceDynamic::SetFontParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 332 · function

```
void UMaterialInstanceDynamic::SetFontParameterValue(const FMaterialParameterInfo & ParameterInfo,class UFont * FontValue,int32 FontPage)
```

Передаёт управление SetFontParameterValueInternal с аргументами ParameterInfo,FontValue,FontPage. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает SetFontParameterValueInternal(ParameterInfo,FontValue,FontPage)
```

<a id="sym-1337260"></a>

## UMaterialInstanceDynamic::ClearParameterValues

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 337 · function

```
void UMaterialInstanceDynamic::ClearParameterValues()
```

Передаёт управление ClearParameterValuesInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает ClearParameterValuesInternal()
```

<a id="sym-1337261"></a>

## GameThread_FindAllScalarParameterNames

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 344 · function

```
void GameThread_FindAllScalarParameterNames(UMaterialInstance * MaterialInstance,TArray<FName> & InOutNames)
```

AST · строки 344–355

```
346 Цикл с условием — while(MaterialInstance)
348   Цикл — for(int32 i = 0, Num = MaterialInstance->ScalarParameterValues.Num(); i < Num; ++i)
350     Вызывает InOutNames.AddUnique(MaterialInstance->ScalarParameterValues[i].ParameterInfo.Name)
353   Записывает в MaterialInstance значение Cast<UMaterialInstance>(MaterialInstance->Parent)
```

<a id="sym-1337262"></a>

## GameThread_FindAllVectorParameterNames

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 358 · function

```
void GameThread_FindAllVectorParameterNames(UMaterialInstance * MaterialInstance,TArray<FName> & InOutNames)
```

AST · строки 358–369

```
360 Цикл с условием — while(MaterialInstance)
362   Цикл — for(int32 i = 0, Num = MaterialInstance->VectorParameterValues.Num(); i < Num; ++i)
364     Вызывает InOutNames.AddUnique(MaterialInstance->VectorParameterValues[i].ParameterInfo.Name)
367   Записывает в MaterialInstance значение Cast<UMaterialInstance>(MaterialInstance->Parent)
```

<a id="sym-1337263"></a>

## GameThread_GetScalarParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 372 · function

```
FScalarParameterValue * GameThread_GetScalarParameterValue(UMaterialInstance * MaterialInstance,FName Name)
```

AST · строки 372–389

```
374 Объявляет — UMaterialInterface* It = 0;
375 Объявляет — FMaterialParameterInfo ParameterInfo(Name);
377 Цикл с условием — while(MaterialInstance)
379   Если (FScalarParameterValue* Ret = GameThread_FindParameterByName(MaterialInstance->ScalarParameterValues, ParameterInfo))
381     Возвращает Ret
384   Записывает в It значение MaterialInstance->Parent
385   Записывает в MaterialInstance значение Cast<UMaterialInstance>(It)
388 Возвращает 0
```

<a id="sym-1337264"></a>

## GameThread_GetVectorParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 392 · function

```
FVectorParameterValue * GameThread_GetVectorParameterValue(UMaterialInstance * MaterialInstance,FName Name)
```

AST · строки 392–409

```
394 Объявляет — UMaterialInterface* It = 0;
395 Объявляет — FMaterialParameterInfo ParameterInfo(Name);
397 Цикл с условием — while(MaterialInstance)
399   Если (FVectorParameterValue* Ret = GameThread_FindParameterByName(MaterialInstance->VectorParameterValues, ParameterInfo))
401     Возвращает Ret
404   Записывает в It значение MaterialInstance->Parent
405   Записывает в MaterialInstance значение Cast<UMaterialInstance>(It)
408 Возвращает 0
```

<a id="sym-1337265"></a>

## UMaterialInstanceDynamic::K2_InterpolateMaterialInstanceParams

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 411 · function

```
void UMaterialInstanceDynamic::K2_InterpolateMaterialInstanceParams(UMaterialInstance * SourceA,UMaterialInstance * SourceB,float Alpha)
```

AST · строки 411–486

```
413 Если (SourceA && SourceB)
415   Объявляет — UMaterial* BaseA = SourceA->GetBaseMaterial();
416   Объявляет — UMaterial* BaseB = SourceB->GetBaseMaterial();
418   Если (BaseA == BaseB)
421     Объявляет — TArray<FName> Names;
423     Вызывает GameThread_FindAllScalarParameterNames(SourceA, Names)
424     Вызывает GameThread_FindAllScalarParameterNames(SourceB, Names)
427     Цикл — for(int32 Idx = 0, Count = Names.Num(); Idx < Count; ++Idx)
429       Объявляет — FName Name = Names[Idx];
431       Объявляет — auto ParamValueA = GameThread_GetScalarParameterValue(SourceA, Name);
432       Объявляет — auto ParamValueB = GameThread_GetScalarParameterValue(SourceB, Name);
434       Если (ParamValueA || ParamValueB)
436         Объявляет — auto Default = 0.0f;
438         Если (!ParamValueA || !ParamValueB)
440           Вызывает BaseA->GetScalarParameterValue(Name, Default)
443         Объявляет — auto ValueA = ParamValueA ? ParamValueA->ParameterValue : Default;
444         Объявляет — auto ValueB = ParamValueB ? ParamValueB->ParameterValue : Default;
446         Вызывает SetScalarParameterValue(Name, FMath::Lerp(ValueA, ValueB, Alpha))
451     Вызывает Names.Empty()
452     Вызывает GameThread_FindAllVectorParameterNames(SourceA, Names)
453     Вызывает GameThread_FindAllVectorParameterNames(SourceB, Names)
456     Цикл — for(int32 Idx = 0, Count = Names.Num(); Idx < Count; ++Idx)
458       Объявляет — FName Name = Names[Idx];
460       Объявляет — auto ParamValueA = GameThread_GetVectorParameterValue(SourceA, Name);
461       Объявляет — auto ParamValueB = GameThread_GetVectorParameterValue(SourceB, Name);
463       Если (ParamValueA || ParamValueB)
465         Объявляет — auto Default = FLinearColor(EForceInit::ForceInit);
467         Если (!ParamValueA || !ParamValueB)
469           Вызывает BaseA->GetVectorParameterValue(Name, Default)
472         Объявляет — auto ValueA = ParamValueA ? ParamValueA->ParameterValue : Default;
473         Объявляет — auto ValueB = ParamValueB ? ParamValueB->ParameterValue : Default;
475         Вызывает SetVectorParameterValue(Name, FMath::Lerp(ValueA, ValueB, Alpha))
479   Иначе
```

<a id="sym-1337266"></a>

## UMaterialInstanceDynamic::K2_CopyMaterialInstanceParameters

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 488 · function

```
void UMaterialInstanceDynamic::K2_CopyMaterialInstanceParameters(UMaterialInterface * Source,bool bQuickParametersOnly)
```

AST · строки 488–498

```
490 Если (bQuickParametersOnly)
492   Вызывает CopyMaterialUniformParameters(Source)
494 Иначе
496   Вызывает CopyMaterialInstanceParameters(Source)
```

<a id="sym-1337267"></a>

## UMaterialInstanceDynamic::CopyMaterialUniformParameters

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 500 · function

```
void UMaterialInstanceDynamic::CopyMaterialUniformParameters(UMaterialInterface * Source)
```

Передаёт управление CopyMaterialUniformParametersInternal с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает CopyMaterialUniformParametersInternal(Source)
```

<a id="sym-1337268"></a>

## UMaterialInstanceDynamic::CopyInterpParameters

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 505 · function

```
void UMaterialInstanceDynamic::CopyInterpParameters(UMaterialInstance * Source)
```

AST · строки 505–537

```
508 Если (Source)
512   Перебор — for (auto& it : Source->ScalarParameterValues)
514     Вызывает SetScalarParameterValue(it.ParameterInfo.Name, it.ParameterValue)
517   Перебор — for (auto& it : Source->VectorParameterValues)
519     Вызывает SetVectorParameterValue(it.ParameterInfo.Name, it.ParameterValue)
522   Перебор — for (auto& it : Source->DoubleVectorParameterValues)
524     Вызывает SetDoubleVectorParameterValue(it.ParameterInfo.Name, it.ParameterValue)
527   Перебор — for (auto& it : Source->TextureParameterValues)
529     Вызывает SetTextureParameterValue(it.ParameterInfo.Name, it.ParameterValue)
532   Перебор — for (auto& it : Source->FontParameterValues)
534     Вызывает SetFontParameterValue(it.ParameterInfo.Name, it.FontValue, it.FontPage)
```

<a id="sym-1337269"></a>

## UMaterialInstanceDynamic::CopyParameterOverrides

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 539 · function

```
void UMaterialInstanceDynamic::CopyParameterOverrides(UMaterialInstance * MaterialInstance)
```

AST · строки 539–558

```
541 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
543 Вызывает ClearParameterValues()
544 Если (ensureAsRuntimeWarning(MaterialInstance != nullptr))
546   Записывает в VectorParameterValues значение MaterialInstance->VectorParameterValues
547   Записывает в DoubleVectorParameterValues значение MaterialInstance->DoubleVectorParameterValues
548   Записывает в ScalarParameterValues значение MaterialInstance->ScalarParameterValues
549   Записывает в TextureParameterValues значение MaterialInstance->TextureParameterValues
550   Записывает в FontParameterValues значение MaterialInstance->FontParameterValues
553 Ветка препроцессора — #if WITH_EDITOR
554   Вызывает FObjectCacheEventSink::NotifyReferencedTextureChanged_Concurrent(this)
557 Вызывает InitResources()
```

<a id="sym-1337270"></a>

## UMaterialInstanceDynamic::GetTextureDensity

Source/Runtime/Engine/Private/Materials/MaterialInstanceDynamic.cpp, строка 560 · function

```
float UMaterialInstanceDynamic::GetTextureDensity(FName TextureName,const struct FMeshUVChannelInfo & UVChannelData) const
```

AST · строки 560–574

```
562 Объявляет — float Density = Super::GetTextureDensity(TextureName, UVChannelData);
565 Объявляет — const TArray<FName>* Renames = RenamedTextures.Find(TextureName);
566 Если (Renames)
568   Перебор — for (FName Rename : *Renames)
570     Записывает в Density значение FMath::Max<float>(Density, Super::GetTextureDensity(Rename, UVChannelData))
573 Возвращает Density
```

<a id="sym-1337271"></a>

## CacheMaterialInstanceUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 24 · prototype

```
void CacheMaterialInstanceUniformExpressions(const UMaterialInstance * MaterialInstance,bool bRecreateUniformBuffer=false)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336938)

Комментарий исходника

```
Cache uniform expressions for the given material instance.
@param MaterialInstance - The material instance for which to cache uniform expressions.
```

<a id="sym-1337272"></a>

## RecacheMaterialInstanceUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 31 · prototype

```
void RecacheMaterialInstanceUniformExpressions(const UMaterialInterface * ParentMaterial,bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336939)

Комментарий исходника

```
Recaches uniform expressions for all material instances with a given parent.
WARNING: This function is a noop outside of the Editor!
@param ParentMaterial - The parent material to look for.
```

<a id="sym-1337273"></a>

## FMICReentranceGuard::FMICReentranceGuard

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 38 · function

```
FMICReentranceGuard::FMICReentranceGuard(const UMaterialInstance * InMaterial)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1337274"></a>

## FHashedMaterialParameterInfoPacked::FHashedMaterialParameterInfoPacked

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 80 · function

```
FHashedMaterialParameterInfoPacked::FHashedMaterialParameterInfoPacked()
```

AST · строки 80–84

```
82 Записывает в HashNext значение 0
83 Записывает в Association значение 0
```

<a id="sym-1337275"></a>

## FHashedMaterialParameterInfoPacked::FHashedMaterialParameterInfoPacked

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 86 · function

```
FHashedMaterialParameterInfoPacked::FHashedMaterialParameterInfoPacked(const struct FHashedMaterialParameterInfoPacked & Rhs)
```

Границы Ctags · строки 86–89

```
88 Пустое тело функции.
```

<a id="sym-1337276"></a>

## FHashedMaterialParameterInfoPacked::operator =

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 91 · function

```
FHashedMaterialParameterInfoPacked & FHashedMaterialParameterInfoPacked::operator =(const FHashedMaterialParameterInfo & InInfo)
```

Границы Ctags · строки 91–100

```
93 Вызывает check((InInfo.Index >= std::numeric_limits<int16>::min()) && (InInfo.Index <= std::numeric_limits<int16>::max()))
94 Вызывает check(InInfo.Association <= 3)
96 Записывает в Name значение InInfo.Name
97 Записывает в Index значение (int16)InInfo.Index
98 Записывает в Association значение InInfo.Association
99 Возвращает *this
```

<a id="sym-1337277"></a>

## FHashedMaterialParameterInfoPacked::operator ==

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 103 · function

```
bool FHashedMaterialParameterInfoPacked::operator ==(const FHashedMaterialParameterInfoPacked & Other) const
```

AST · строки 103–106

```
105 Возвращает Name == Other.Name && Index == Other.Index && Association == Other.Association
```

<a id="sym-1337278"></a>

## FHashedMaterialParameterInfoPacked::operator ==

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 108 · function

```
bool FHashedMaterialParameterInfoPacked::operator ==(const FHashedMaterialParameterInfo & Other) const
```

AST · строки 108–111

```
110 Возвращает Name == Other.Name && Index == Other.Index && Association == Other.Association
```

<a id="sym-1337279"></a>

## THashedMaterialParameterMap::TypeHash

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 130 · function

```
uint32 THashedMaterialParameterMap::TypeHash(const ParameterInfo & Info)
```

AST · строки 130–143

```
135 Объявляет — int32 Key = GetTypeHash(Info.Name);
136 Обновляет Key операцией += с ~(Key << 15)
137 Обновляет Key операцией ^= с (Key >> 10)
138 Обновляет Key операцией += с (Key << 3)
139 Обновляет Key операцией ^= с (Key >> 6)
140 Обновляет Key операцией += с ~(Key << 11)
141 Обновляет Key операцией ^= с (Key >> 16)
142 Возвращает (uint32)Key
```

<a id="sym-1337280"></a>

## THashedMaterialParameterMap::HashAddOneItem

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 146 · function

```
void THashedMaterialParameterMap::HashAddOneItem(int32 AddedIndex)
```

AST · строки 146–172

```
149 Записывает в Array[AddedIndex].Info.HashNext значение 0
151 Вызывает check(!HashTable.IsEmpty())
152 Объявляет — uint32 HashIndex = THashedMaterialParameterMap::TypeHash(Array[AddedIndex].Info) & (HashTable.Num() - 1);
153 Объявляет — int32 ItemIndex = HashTable[HashIndex];
155 Если (!ItemIndex)
158   Записывает в HashTable[HashIndex] значение AddedIndex + 1
160 Иначе
163   Операция — ItemIndex--
166   Цикл — for (int32 NextItem = Array[ItemIndex].Info.HashNext; NextItem; NextItem = Array[NextItem].Info.HashNext)
168     Записывает в ItemIndex значение NextItem
170   Записывает в Array[ItemIndex].Info.HashNext значение (uint16)AddedIndex
```

<a id="sym-1337281"></a>

## THashedMaterialParameterMap::HashAddAllItems

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 175 · function

```
void THashedMaterialParameterMap::HashAddAllItems(int32 NumHashBuckets=0)
```

AST · строки 175–195

```
178 Если (NumHashBuckets <= 0)
180   Записывает в NumHashBuckets значение FDefaultSparseSetAllocator::GetNumberOfHashBuckets(Array.Num())
182 Если (Array.IsEmpty())
184   Вызывает HashTable.Empty()
186 Иначе
188   Вызывает HashTable.SetNumUninitialized(NumHashBuckets)
189   Вызывает FMemory::Memset(HashTable.GetData(), 0, HashTable.Num() * HashTable.GetTypeSize())
190   Цикл — for (int32 Index = 0; Index < Array.Num(); Index++)
192     Вызывает HashAddOneItem(Index)
```

<a id="sym-1337282"></a>

## THashedMaterialParameterMap::Empty

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 197 · function

```
void THashedMaterialParameterMap::Empty()
```

AST · строки 197–201

```
199 Вызывает Array.Empty()
200 Вызывает HashTable.Empty()
```

<a id="sym-1337283"></a>

## FMaterialInstanceRenderProxy::FMaterialInstanceRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 211 · prototype

```
FMaterialInstanceRenderProxy::FMaterialInstanceRenderProxy(UMaterialInstance * InOwner)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336941)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1337284"></a>

## FMaterialInstanceRenderProxy::GameThread_Destroy

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 216 · prototype

```
void FMaterialInstanceRenderProxy::GameThread_Destroy()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336942)

Комментарий исходника

```
Called from the game thread to destroy the material instance on the rendering thread.
```

<a id="sym-1337285"></a>

## FMaterialInstanceRenderProxy::GetFriendlyName

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 219 · function

```
FString FMaterialInstanceRenderProxy::GetFriendlyName() const
```

Возвращает результат Owner->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает Owner->GetName()
```

<a id="sym-1337286"></a>

## FMaterialInstanceRenderProxy::GetMaterialNoFallback

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 223 · prototype

```
const FMaterial * FMaterialInstanceRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336945)

Комментарий исходника

```
Get the FMaterial that should be used for rendering, but might not be in a valid state to actually use.  Can return NULL.
```

<a id="sym-1337287"></a>

## FMaterialInstanceRenderProxy::GetFallback

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 224 · prototype

```
const FMaterialRenderProxy * FMaterialInstanceRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336944)

<a id="sym-1337288"></a>

## FMaterialInstanceRenderProxy::GetMaterialInterface

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 225 · prototype

```
UMaterialInterface * FMaterialInstanceRenderProxy::GetMaterialInterface() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336946)

<a id="sym-1337289"></a>

## FMaterialInstanceRenderProxy::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 227 · prototype

```
bool FMaterialInstanceRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336947)

<a id="sym-1337290"></a>

## FMaterialInstanceRenderProxy::GetUserSceneTextureOverride

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 228 · prototype

```
bool FMaterialInstanceRenderProxy::GetUserSceneTextureOverride(FName & InOutValue) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336948)

<a id="sym-1337291"></a>

## FMaterialInstanceRenderProxy::GetBlendableLocation

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 229 · prototype

```
EBlendableLocation FMaterialInstanceRenderProxy::GetBlendableLocation(const FMaterial * Base) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336949)

<a id="sym-1337292"></a>

## FMaterialInstanceRenderProxy::GetBlendablePriority

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 230 · prototype

```
int32 FMaterialInstanceRenderProxy::GetBlendablePriority(const FMaterial * Base) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336950)

<a id="sym-1337293"></a>

## FMaterialInstanceRenderProxy::GameThread_SetParent

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 232 · prototype

```
void FMaterialInstanceRenderProxy::GameThread_SetParent(UMaterialInterface * ParentMaterialInterface)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336952)

<a id="sym-1337294"></a>

## FMaterialInstanceRenderProxy::GameThread_UpdateCachedData

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 234 · prototype

```
void FMaterialInstanceRenderProxy::GameThread_UpdateCachedData(const FMaterialInstanceCachedData & CachedData)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336954)

<a id="sym-1337295"></a>

## FMaterialInstanceRenderProxy::InitMIParameters

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 236 · prototype

```
void FMaterialInstanceRenderProxy::InitMIParameters(struct FMaterialInstanceParameterSet & ParameterSet)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336958)

<a id="sym-1337296"></a>

## FMaterialInstanceRenderProxy::RenderThread_ClearParameters

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 241 · function

```
void FMaterialInstanceRenderProxy::RenderThread_ClearParameters()
```

AST · строки 241–253

```
243 Вызывает InvalidateUniformExpressionCache(false)
244 Вызывает VectorParameterArray.Empty()
245 Вызывает DoubleVectorParameterArray.Empty()
246 Вызывает ScalarParameterArray.Empty()
247 Вызывает TextureParameterArray.Empty()
248 Вызывает TextureCollectionParameterArray.Empty()
249 Вызывает RuntimeVirtualTextureParameterArray.Empty()
250 Вызывает SparseVolumeTextureParameterArray.Empty()
251 Вызывает ParameterCollectionParameterArray.Empty()
252 Вызывает UserSceneTextureOverrides.Empty()
```

<a id="sym-1337297"></a>

## FMaterialInstanceRenderProxy::RenderThread_UpdateParameter

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 259 · function

```
void FMaterialInstanceRenderProxy::RenderThread_UpdateParameter(const FHashedMaterialParameterInfo & ParameterInfo,const ValueType & Value)
```

AST · строки 259–291

```
261 Вызывает LLM_SCOPE(ELLMTag::MaterialInstance)
263 Вызывает InvalidateUniformExpressionCache(false)
264 Объявляет — THashedMaterialParameterMap<ValueType>& ValueArray = GetValueArray<ValueType>();
265 Объявляет — int32 Index = RenderThread_FindParameterByNameInternal<ValueType>(ParameterInfo);
267 Если (Index != INDEX_NONE)
269   Записывает в ValueArray.Array[Index].Value значение Value
271 Иначе
273   Объявляет — typename THashedMaterialParameterMap<ValueType>::TNamedParameter NewParameter;
274   Записывает в NewParameter.Info значение ParameterInfo
275   Записывает в NewParameter.Value значение Value
276   Вызывает ValueArray.Array.Add(NewParameter)
279   Вызывает check(ValueArray.Array.Num() <= (1<<14))
281   Объявляет — const int32 NumHashBuckets = FDefaultSparseSetAllocator::GetNumberOfHashBuckets(ValueArray.Array.Num());
282   Если (NumHashBuckets == ValueArray.HashTable.Num())
284     Вызывает ValueArray.HashAddOneItem(ValueArray.Array.Num() - 1)
286   Иначе
288     Вызывает ValueArray.HashAddAllItems(NumHashBuckets)
```

<a id="sym-1337298"></a>

## FMaterialInstanceRenderProxy::RenderThread_GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 297 · function

```
bool FMaterialInstanceRenderProxy::RenderThread_GetParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue) const
```

AST · строки 297–308

```
299 Объявляет — const THashedMaterialParameterMap<ValueType>& ValueArray = GetValueArray<ValueType>();
300 Объявляет — int Index = RenderThread_FindParameterByNameInternal<ValueType>(ParameterInfo);
302 Если (Index != INDEX_NONE && IsValidParameterValue(ValueArray.Array[Index].Value))
304   Записывает в OutValue значение ValueArray.Array[Index].Value
305   Возвращает true
307 Возвращает false
```

<a id="sym-1337299"></a>

## FMaterialInstanceRenderProxy::EvaluateParameterCollections

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 311 · prototype

```
void FMaterialInstanceRenderProxy::EvaluateParameterCollections(FRHICommandListBase & RHICmdList,FUniformExpressionCache & OutUniformExpressionCache,const FMaterialRenderContext & Context,FUniformExpressionCacheAsyncUpdater * Updater) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336959)

<a id="sym-1337300"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 316 · function

```
THashedMaterialParameterMap<ValueType> & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 316–316

```
316 Возвращает ScalarParameterArray
```

<a id="sym-1337301"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 317 · function

```
const THashedMaterialParameterMap<ValueType> & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 317–317

```
317 Возвращает ScalarParameterArray
```

<a id="sym-1337302"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 319 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(float)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 319–319

```
319 Возвращает true
```

<a id="sym-1337303"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 320 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(const FLinearColor &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 320–320

```
320 Возвращает true
```

<a id="sym-1337304"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 321 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(const FVector4d &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 321–321

```
321 Возвращает true
```

<a id="sym-1337305"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 322 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(const UTexture * Value)
```

Результат определяет оператор != для левого операнда Value и правого операнда nullptr.

AST · строки 322–322

```
322 Возвращает Value != nullptr
```

<a id="sym-1337306"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 323 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(const UTextureCollection * Value)
```

Результат определяет оператор != для левого операнда Value и правого операнда nullptr.

AST · строки 323–323

```
323 Возвращает Value != nullptr
```

<a id="sym-1337307"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 324 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(const UMaterialParameterCollection * Value)
```

Результат определяет оператор != для левого операнда Value и правого операнда nullptr.

AST · строки 324–324

```
324 Возвращает Value != nullptr
```

<a id="sym-1337308"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 325 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(const URuntimeVirtualTexture * Value)
```

Результат определяет оператор != для левого операнда Value и правого операнда nullptr.

AST · строки 325–325

```
325 Возвращает Value != nullptr
```

<a id="sym-1337309"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 326 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(const USparseVolumeTexture * Value)
```

Результат определяет оператор != для левого операнда Value и правого операнда nullptr.

AST · строки 326–326

```
326 Возвращает Value != nullptr
```

<a id="sym-1337310"></a>

## FMaterialInstanceRenderProxy::IsValidParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 327 · function

```
bool FMaterialInstanceRenderProxy::IsValidParameterValue(FName Value)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 327–327

```
327 Возвращает true
```

<a id="sym-1337311"></a>

## FMaterialInstanceRenderProxy::StartCacheUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 329 · prototype

```
void FMaterialInstanceRenderProxy::StartCacheUniformExpressions() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336936)

<a id="sym-1337312"></a>

## FMaterialInstanceRenderProxy::FinishCacheUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 330 · prototype

```
void FMaterialInstanceRenderProxy::FinishCacheUniformExpressions() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336937)

<a id="sym-1337313"></a>

## FMaterialInstanceRenderProxy::RenderThread_FindParameterByNameInternal

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 336 · function

```
int32 FMaterialInstanceRenderProxy::RenderThread_FindParameterByNameInternal(const FHashedMaterialParameterInfo & ParameterInfo) const
```

AST · строки 336–390

```
338 Объявляет — const THashedMaterialParameterMap<ValueType>& ValueArray = GetValueArray<ValueType>();
340 Ветка препроцессора — #if HASHED_MATERIAL_PARAMETER_MAP_VALIDATE
341   Объявляет — int32 ValidateItemIndex = INDEX_NONE;
342   Цикл — for (int32 Index = 0; Index < ValueArray.Array.Num(); Index++)
344     Если (ValueArray.Array[Index].Info == ParameterInfo)
346       Записывает в ValidateItemIndex значение Index
347       Выходит из ближайшего цикла или switch — break;
352 Объявляет — uint32 HashTableSize = ValueArray.HashTable.Num();
353 Если (HashTableSize)
355   Объявляет — uint32 HashValue = THashedMaterialParameterMap<ValueType>::TypeHash(ParameterInfo);
356   Объявляет — uint32 HashIndex = HashValue & (HashTableSize - 1);
357   Объявляет — int32 ItemIndex = (int32)ValueArray.HashTable[HashIndex];
359   Если (ItemIndex)
362     Операция — ItemIndex--
363     Тело цикла — do
365       Если (ValueArray.Array[ItemIndex].Info == ParameterInfo)
367         Ветка препроцессора — #if HASHED_MATERIAL_PARAMETER_MAP_VALIDATE
368           Вызывает check(ValidateItemIndex == ItemIndex)
370         Возвращает ItemIndex
375       Записывает в ItemIndex значение (int32)ValueArray.Array[ItemIndex].Info.HashNext
363     Условие продолжения — (ItemIndex)
380 Иначе
383   Вызывает check(ValueArray.Array.IsEmpty())
386 Ветка препроцессора — #if HASHED_MATERIAL_PARAMETER_MAP_VALIDATE
387   Вызывает check(ValidateItemIndex == INDEX_NONE)
389 Возвращает INDEX_NONE
```

<a id="sym-1337314"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 429 · function

```
THashedMaterialParameterMap<bool> & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 429–429

```
429 Возвращает StaticSwitchParameterArray
```

<a id="sym-1337315"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 430 · function

```
THashedMaterialParameterMap<float> & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 430–430

```
430 Возвращает ScalarParameterArray
```

<a id="sym-1337316"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 431 · function

```
THashedMaterialParameterMap<FLinearColor> & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 431–431

```
431 Возвращает VectorParameterArray
```

<a id="sym-1337317"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 432 · function

```
THashedMaterialParameterMap<FVector4d> & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 432–432

```
432 Возвращает DoubleVectorParameterArray
```

<a id="sym-1337318"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 433 · function

```
THashedMaterialParameterMap<const UTexture * > & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 433–433

```
433 Возвращает TextureParameterArray
```

<a id="sym-1337319"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 434 · function

```
THashedMaterialParameterMap<const UTextureCollection * > & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 434–434

```
434 Возвращает TextureCollectionParameterArray
```

<a id="sym-1337320"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 435 · function

```
THashedMaterialParameterMap<const URuntimeVirtualTexture * > & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 435–435

```
435 Возвращает RuntimeVirtualTextureParameterArray
```

<a id="sym-1337321"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 436 · function

```
THashedMaterialParameterMap<const USparseVolumeTexture * > & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 436–436

```
436 Возвращает SparseVolumeTextureParameterArray
```

<a id="sym-1337322"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 437 · function

```
THashedMaterialParameterMap<const UMaterialParameterCollection * > & FMaterialInstanceRenderProxy::GetValueArray()
```

Границы Ctags · строки 437–437

```
437 Возвращает ParameterCollectionParameterArray
```

<a id="sym-1337323"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 438 · function

```
const THashedMaterialParameterMap<bool> & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 438–438

```
438 Возвращает StaticSwitchParameterArray
```

<a id="sym-1337324"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 439 · function

```
const THashedMaterialParameterMap<float> & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 439–439

```
439 Возвращает ScalarParameterArray
```

<a id="sym-1337325"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 440 · function

```
const THashedMaterialParameterMap<FLinearColor> & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 440–440

```
440 Возвращает VectorParameterArray
```

<a id="sym-1337326"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 441 · function

```
const THashedMaterialParameterMap<FVector4d> & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 441–441

```
441 Возвращает DoubleVectorParameterArray
```

<a id="sym-1337327"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 442 · function

```
const THashedMaterialParameterMap<const UTexture * > & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 442–442

```
442 Возвращает TextureParameterArray
```

<a id="sym-1337328"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 443 · function

```
const THashedMaterialParameterMap<const UTextureCollection * > & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 443–443

```
443 Возвращает TextureCollectionParameterArray
```

<a id="sym-1337329"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 444 · function

```
const THashedMaterialParameterMap<const URuntimeVirtualTexture * > & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 444–444

```
444 Возвращает RuntimeVirtualTextureParameterArray
```

<a id="sym-1337330"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 445 · function

```
const THashedMaterialParameterMap<const USparseVolumeTexture * > & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 445–445

```
445 Возвращает SparseVolumeTextureParameterArray
```

<a id="sym-1337331"></a>

## FMaterialInstanceRenderProxy::GetValueArray

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 446 · function

```
const THashedMaterialParameterMap<const UMaterialParameterCollection * > & FMaterialInstanceRenderProxy::GetValueArray() const
```

Границы Ctags · строки 446–446

```
446 Возвращает ParameterCollectionParameterArray
```

<a id="sym-1337332"></a>

## GameThread_FindParameterByName

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 465 · function

```
ParameterType * GameThread_FindParameterByName(TArray<ParameterType> & Parameters,const FHashedMaterialParameterInfo & ParameterInfo)
```

AST · строки 465–476

```
467 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Parameters.Num(); ParameterIndex++)
469   Объявляет — ParameterType* Parameter = &Parameters[ParameterIndex];
470   Если (Parameter->ParameterInfo == ParameterInfo)
472     Возвращает Parameter
475 Возвращает NULL
```

<a id="sym-1337333"></a>

## GameThread_FindParameterByName

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 479 · function

```
const ParameterType * GameThread_FindParameterByName(const TArray<ParameterType> & Parameters,const FHashedMaterialParameterInfo & ParameterInfo)
```

AST · строки 479–490

```
481 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Parameters.Num(); ParameterIndex++)
483   Объявляет — const ParameterType* Parameter = &Parameters[ParameterIndex];
484   Если (Parameter->ParameterInfo == ParameterInfo)
486     Возвращает Parameter
489 Возвращает NULL
```

<a id="sym-1337334"></a>

## GameThread_FindParameterIndexByName

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 493 · function

```
int32 GameThread_FindParameterIndexByName(const TArray<ParameterType> & Parameters,const FHashedMaterialParameterInfo & ParameterInfo)
```

AST · строки 493–505

```
495 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Parameters.Num(); ++ParameterIndex)
497   Объявляет — const ParameterType* Parameter = &Parameters[ParameterIndex];
498   Если (Parameter->ParameterInfo == ParameterInfo)
500     Возвращает ParameterIndex
504 Возвращает INDEX_NONE
```

<a id="sym-1337335"></a>

## GameThread_FindParameterByIndex

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 509 · function

```
ParameterType * GameThread_FindParameterByIndex(TArray<ParameterType> & Parameters,int32 Index)
```

AST · строки 509–517

```
511 Если (!Parameters.IsValidIndex(Index))
513   Возвращает nullptr
516 Возвращает &Parameters[Index]
```

<a id="sym-1337336"></a>

## GameThread_FindParameterByIndex

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 520 · function

```
const ParameterType * GameThread_FindParameterByIndex(const TArray<ParameterType> & Parameters,int32 Index)
```

AST · строки 520–528

```
522 Если (!Parameters.IsValidIndex(Index))
524   Возвращает nullptr
527 Возвращает &Parameters[Index]
```

<a id="sym-1337337"></a>

## GameThread_GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 531 · function

```
bool GameThread_GetParameterValue(const TArray<ParameterType> & Parameters,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutResult)
```

AST · строки 531–543

```
533 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Parameters.Num(); ParameterIndex++)
535   Объявляет — const ParameterType* Parameter = &Parameters[ParameterIndex];
536   Если (Parameter->IsOverride() && Parameter->IsValid() && Parameter->ParameterInfo == ParameterInfo)
538     Вызывает Parameter->GetValue(OutResult)
539     Возвращает true
542 Возвращает false
```

<a id="sym-1337338"></a>

## GameThread_ApplyParameterOverrides

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 546 · function

```
void GameThread_ApplyParameterOverrides(const TArray<ParameterType> & Parameters,TArrayView<const int32> LayerIndexRemap,bool bSetOverride,OverridenParametersType & OverridenParameters,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters,bool bAddIfNotFound=false)
```

AST · строки 546–581

```
554 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < Parameters.Num(); ParameterIndex++)
556   Объявляет — const ParameterType* Parameter = &Parameters[ParameterIndex];
557   Если (Parameter->IsOverride())
559     Объявляет — FMaterialParameterInfo ParameterInfo;
560     Если (Parameter->ParameterInfo.RemapLayerIndex(LayerIndexRemap, ParameterInfo))
562       Объявляет — bool bPreviouslyOverriden = false;
563       Вызывает OverridenParameters.Add(ParameterInfo, &bPreviouslyOverriden)
564       Если (!bPreviouslyOverriden)
566         Объявляет — FMaterialParameterMetadata* Result = bAddIfNotFound ? &OutParameters.FindOrAdd(ParameterInfo) : OutParameters.Find(ParameterInfo);
567         Если (Result)
569           Вызывает Parameter->GetValue(*Result)
570           Ветка препроцессора — #if WITH_EDITORONLY_DATA
571             Если (bSetOverride)
573               Записывает в Result->bOverride значение true
```

<a id="sym-1337339"></a>

## RemapLayersForParent

Source/Runtime/Engine/Private/Materials/MaterialInstanceSupport.h, строка 584 · function

```
void RemapLayersForParent(TArrayType & LayerIndexRemap,int32 NumParentLayers,TArrayView<const int32> ParentLayerIndexRemap)
```

AST · строки 584–599

```
586 Объявляет — TArrayType NewLayerIndexRemap;
587 Вызывает NewLayerIndexRemap.Init(INDEX_NONE, NumParentLayers)
589 Вызывает check(LayerIndexRemap.Num() == ParentLayerIndexRemap.Num())
590 Цикл — for (int32 i = 0; i < ParentLayerIndexRemap.Num(); ++i)
592   Объявляет — const int32 ParentLayerIndex = ParentLayerIndexRemap[i];
593   Если (ParentLayerIndex != INDEX_NONE)
595     Записывает в NewLayerIndexRemap[ParentLayerIndex] значение LayerIndexRemap[i]
598 Записывает в LayerIndexRemap значение MoveTemp(NewLayerIndexRemap)
```

<a id="sym-1337340"></a>

## IsHairStrandsGeometrySupported

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 92 · function

```
bool IsHairStrandsGeometrySupported(const EShaderPlatform Platform)
```

AST · строки 92–98

```
94 Вызывает check(Platform != SP_NumPlatforms)
96 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsHairStrandGeometry(Platform) && IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1337341"></a>

## IsCompatibleWithHairStrands

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 100 · function

```
bool IsCompatibleWithHairStrands(const FMaterial * Material,const ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 100–106

```
102 Возвращает ERHIFeatureLevel::SM5 <= FeatureLevel && Material && Material->IsUsedWithHairStrands() && IsOpaqueOrMaskedBlendMode(*Material)
```

<a id="sym-1337342"></a>

## IsCompatibleWithHairStrands

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 108 · function

```
bool IsCompatibleWithHairStrands(EShaderPlatform Platform,const FMaterialShaderParameters & Parameters)
```

AST · строки 108–114

```
110 Возвращает IsHairStrandsGeometrySupported(Platform) && Parameters.bIsUsedWithHairStrands && IsOpaqueOrMaskedBlendMode(Parameters)
```

<a id="sym-1337343"></a>

## GetCurrentMaterialQualityLevelChecked

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 116 · function

```
EMaterialQualityLevel::Type GetCurrentMaterialQualityLevelChecked()
```

AST · строки 116–121

```
118 Вызывает checkf(!IsRunningCookCommandlet(), TEXT("Calling GetCurrentMaterialQualityLevelChecked while inside a cook commandlet is not correct, as it will return the cookers MaterialQualityLevel and not the MaterialQualityLevel you are cooking for"))
119 Вызывает check(GetCachedScalabilityCVars().bInitialized)
120 Возвращает GetCachedScalabilityCVars().MaterialQualityLevel
```

<a id="sym-1337344"></a>

## MakeParameterValueFlags

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 123 · function

```
EMaterialGetParameterValueFlags MakeParameterValueFlags(bool bOveriddenOnly)
```

AST · строки 123–131

```
125 Объявляет — EMaterialGetParameterValueFlags Result = EMaterialGetParameterValueFlags::CheckInstanceOverrides;
126 Если (!bOveriddenOnly)
128   Обновляет Result операцией |= с EMaterialGetParameterValueFlags::CheckNonOverrides
130 Возвращает Result
```

<a id="sym-1337345"></a>

## SafeRenameEditorOnlyData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 137 · function

```
bool SafeRenameEditorOnlyData(UMaterialInterface * MaterialInterface,const FString & EditorOnlyDataName,bool bLogMessageIfRenamed)
```

AST · строки 137–164

```
139 Объявляет — UObject* EditorOnlyCurrent = MaterialInterface->GetEditorOnlyData();
140 Объявляет — UObject* EditorOnlyWithIncorrectName = StaticFindObject(/*Class=*/ nullptr, MaterialInterface, *EditorOnlyDataName, EFindObjectFlags::ExactClass);
141 Если (EditorOnlyWithIncorrectName && EditorOnlyWithIncorrectName != EditorOnlyCurrent)
143   Если (EditorOnlyWithIncorrectName->IsRooted())
145     Вызывает UE_LOGF(LogMaterial, Warning, "MaterialInterface '%ls' editor only data ('%ls') could not be marked for garbage bacause it was rooted. Please resave this material.", *MaterialInterface->GetName(), *EditorOnlyWithIncorrectName->GetName())
146     Возвращает false
148   Объявляет — FName UniqueDummyName = MakeUniqueObjectName(GetTransientPackage(), UMaterialInterfaceEditorOnlyData::StaticClass());
149   Вызывает EditorOnlyWithIncorrectName->Rename(*UniqueDummyName.ToString(), GetTransientPackage(), REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
150   Вызывает EditorOnlyWithIncorrectName->MarkAsGarbage()
153 Если (EditorOnlyCurrent && EditorOnlyCurrent->GetName() != EditorOnlyDataName)
155   Если (bLogMessageIfRenamed)
157     Вызывает UE_LOGF(LogMaterial, Display, "MaterialInterface %ls has a incorrectly name EditorOnlyData '%ls'. This may cause issues when running the editor on cooked data. Trying to rename it to the correct name '%ls'.", *MaterialInterface->GetName(), *EditorOnlyCurrent->GetName(), *EditorOnlyDataName)
160   Возвращает EditorOnlyCurrent->Rename(*EditorOnlyDataName, nullptr, REN_NonTransactional | REN_DontCreateRedirectors)
163 Возвращает true
```

<a id="sym-1337346"></a>

## FMaterialRelevance::SetPrimitiveViewRelevance

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 171 · function

```
void FMaterialRelevance::SetPrimitiveViewRelevance(FPrimitiveViewRelevance & OutViewRelevance) const
```

Выполняет присваивание OutViewRelevance.Raw из Raw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в OutViewRelevance.Raw значение Raw
```

<a id="sym-1337347"></a>

## UE::MaterialInterface::GetEditorOnlyDataName

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 182 · function

```
FString UE::MaterialInterface::GetEditorOnlyDataName(const TCHAR * InMaterialName)
```

AST · строки 182–185

```
184 Возвращает FString::Printf(TEXT("%sEditorOnlyData"), InMaterialName)
```

<a id="sym-1337348"></a>

## UMaterialInterface::UMaterialInterface

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 190 · prototype

```
UMaterialInterface::UMaterialInterface()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1337349"></a>

## UMaterialInterface::UMaterialInterface

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 192 · function

```
UMaterialInterface::UMaterialInterface(FVTableHelper & Helper)
```

AST · строки 192–195

```
193 Инициализирует — : Super(Helper)
194 Пустое тело функции.
```

<a id="sym-1337350"></a>

## UMaterialInterface::~UMaterialInterface

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 197 · function

```
UMaterialInterface::~UMaterialInterface()
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-1337351"></a>

## UMaterialInterface::UMaterialInterface

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 201 · function

```
UMaterialInterface::UMaterialInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 201–218

```
202 Инициализирует — : Super(ObjectInitializer)
204 Если (!HasAnyFlags(RF_ClassDefaultObject))
206   Вызывает MaterialDomainString(MD_Surface)
208   Вызывает InitDefaultMaterials()
210   Если (SamplerTypeEnum == nullptr)
212     Записывает в SamplerTypeEnum значение StaticEnum<EMaterialSamplerType>()
213     Вызывает check(SamplerTypeEnum)
216   Вызывает SetLightingGuid()
```

<a id="sym-1337352"></a>

## UMaterialInterface::Serialize

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 220 · function

```
void UMaterialInterface::Serialize(FArchive & Ar)
```

AST · строки 220–285

```
222 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
224 Ветка препроцессора — #if WITH_EDITOR
225   Если (FArchiveCookContext* CookContext = Ar.GetCookContext())
229     Записывает в bIncludedInBaseGame значение Ar.GetCookContext()->GetCookingDLC() == UE::Cook::ECookingDLC::No
232     Объявляет — const UMaterial* Material = GetMaterial_Concurrent();
233     Если (Material && Material->IsUsingNewHLSLGenerator())
235       Вызывает UE_LOGF(LogMaterial, Display, "Material '%ls' is marked to use the new material translator. Please refrain from submitting materials using the new translator as it is still experimental.", *GetName())
240 Вызывает Super::Serialize(Ar)
242 Объявляет — bool bSavedCachedExpressionData = false;
243 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::MaterialInterfaceSavedCachedData)
245   Если ((Ar.IsCooking() || (FPlatformProperties::RequiresCookedData() && Ar.IsSaving() && (Ar.GetPortFlags() & PPF_Duplicate))) && (bool)CachedExpressionData)
247     Записывает в bSavedCachedExpressionData значение true
250   Операция — Ar << bSavedCachedExpressionData
253 Если (bSavedCachedExpressionData)
255   Если (Ar.IsLoading())
257     Вызывает CachedExpressionData.Reset(new FMaterialCachedExpressionData())
258     Записывает в bLoadedCachedExpressionData значение true
259     Ветка препроцессора — #if WITH_EDITORONLY_DATA
260       Записывает в EditorOnlyData->CachedExpressionData значение CachedExpressionData->EditorOnlyData
263   Иначе
265     Ветка препроцессора — #if WITH_EDITOR
266       Вызывает CachedExpressionData->Validate(*this)
270   Вызывает check(CachedExpressionData)
271   Объявляет — UScriptStruct* Struct = FMaterialCachedExpressionData::StaticStruct();
272   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)CachedExpressionData.Get(), Struct, nullptr)
274   Ветка препроцессора — #if WITH_EDITOR
275     Вызывает FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(this)
280 Иначе
280   Если (Ar.IsObjectReferenceCollector() && CachedExpressionData)
282     Объявляет — UScriptStruct* Struct = FMaterialCachedExpressionData::StaticStruct();
283     Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)CachedExpressionData.Get(), Struct, nullptr)
```

<a id="sym-1337353"></a>

## UMaterialInterface::PostLoad

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 287 · function

```
void UMaterialInterface::PostLoad()
```

AST · строки 287–299

```
289 Вызывает Super::PostLoad()
291 Вызывает PostLoadDefaultMaterials()
293 Ветка препроцессора — #if WITH_EDITORONLY_DATA
294   Если (TextureStreamingDataVersion != MATERIAL_TEXTURE_STREAMING_DATA_VERSION)
296     Вызывает TextureStreamingData.Empty()
```

<a id="sym-1337354"></a>

## UMaterialInterface::DeclareConstructClasses

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 302 · function

```
void UMaterialInterface::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 302–306

```
304 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
305 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UMaterialInterfaceEditorOnlyData::StaticClass()))
```

<a id="sym-1337355"></a>

## UMaterialInterface::GetCachedExpressionData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 309 · function

```
const FMaterialCachedExpressionData & UMaterialInterface::GetCachedExpressionData(TMicRecursionGuard) const
```

Границы Ctags · строки 309–313

```
311 Объявляет — const FMaterialCachedExpressionData* LocalData = CachedExpressionData.Get();
312 Возвращает LocalData ? *LocalData : FMaterialCachedExpressionData::EmptyData
```

<a id="sym-1337356"></a>

## UMaterialInterface::GetDefaultTextureIdx

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 316 · function

```
int32 UMaterialInterface::GetDefaultTextureIdx(UObject * InTexture) const
```

AST · строки 316–320

```
318 Объявляет — const FMaterialCachedExpressionData& UsedCachedData = GetCachedExpressionData();
319 Возвращает UsedCachedData.GetDefaultTextureIdx(InTexture)
```

<a id="sym-1337357"></a>

## UMaterialInterface::ContainsDefaultTexture

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 322 · function

```
bool UMaterialInterface::ContainsDefaultTexture(UObject * InTexture) const
```

AST · строки 322–325

```
324 Возвращает GetDefaultTextureIdx(InTexture) != INDEX_NONE
```

<a id="sym-1337358"></a>

## UMaterialInterface::GetDefaultTextures

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 327 · function

```
const TArray<TObjectPtr<UObject>> & UMaterialInterface::GetDefaultTextures() const
```

Границы Ctags · строки 327–338

```
329 Объявляет — const FMaterialCachedExpressionData& UsedCachedData = GetCachedExpressionData();
332 Если (UsedCachedData.EditorOnlyData->EditorReferencedDefaultTextures.Num() == 0)
334   Возвращает ReferencedDefaultTextures
337 Возвращает UsedCachedData.EditorOnlyData->EditorReferencedDefaultTextures
```

<a id="sym-1337359"></a>

## UMaterialInterface::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 342 · function

```
bool UMaterialInterface::IsUsingNewHLSLGenerator() const
```

AST · строки 342–351

```
344 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.Material.Translator.EnableNew"));
345 Если (bEnableRestrictiveMaterialMode || !CVar->GetValueOnAnyThread())
347   Возвращает false
349 Объявляет — const UMaterial* BaseMaterial = GetMaterial_Concurrent();
350 Возвращает BaseMaterial ? BaseMaterial->bEnableNewHLSLGenerator : false
```

<a id="sym-1337360"></a>

## UMaterialInterface::IsUsingNewTranslatorPrototype

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 353 · function

```
bool UMaterialInterface::IsUsingNewTranslatorPrototype() const
```

Возвращает результат IsUsingNewHLSLGenerator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает IsUsingNewHLSLGenerator()
```

<a id="sym-1337361"></a>

## UMaterialInterface::GetSubstrateCompilationConfig

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 358 · function

```
const FSubstrateCompilationConfig & UMaterialInterface::GetSubstrateCompilationConfig() const
```

Границы Ctags · строки 358–363

```
360 Объявляет — const UMaterial* BaseMaterial = GetMaterial_Concurrent();
361 Объявляет — static FSubstrateCompilationConfig DefaultFSubstrateCompilationConfig = FSubstrateCompilationConfig();
362 Возвращает BaseMaterial ? BaseMaterial->SubstrateCompilationConfig : DefaultFSubstrateCompilationConfig
```

<a id="sym-1337362"></a>

## UMaterialInterface::SetSubstrateCompilationConfig

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 365 · function

```
void UMaterialInterface::SetSubstrateCompilationConfig(FSubstrateCompilationConfig & SubstrateCompilationConfig)
```

AST · строки 365–372

```
367 Объявляет — UMaterial* BaseMaterial = GetMaterial();
368 Если (BaseMaterial)
370   Записывает в BaseMaterial->SubstrateCompilationConfig значение SubstrateCompilationConfig
```

<a id="sym-1337363"></a>

## UMaterialInterface::GetQualityLevelUsage

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 374 · function

```
void UMaterialInterface::GetQualityLevelUsage(TArray<bool,TInlineAllocator<EMaterialQualityLevel::Num>> & OutQualityLevelsUsed,EShaderPlatform ShaderPlatform,bool bCooking)
```

AST · строки 374–414

```
376 Записывает в OutQualityLevelsUsed значение GetCachedExpressionData().QualityLevelsUsed
377 Если (OutQualityLevelsUsed.Num() == 0)
379   Вызывает OutQualityLevelsUsed.AddDefaulted(EMaterialQualityLevel::Num)
381 Если (ShaderPlatform != SP_NumPlatforms)
383   Объявляет — const UShaderPlatformQualitySettings* MaterialQualitySettings = UMaterialShaderQualitySettings::Get()->GetShaderPlatformQualitySettings(ShaderPlatform);
384   Цикл — for (int32 Quality = 0; Quality < EMaterialQualityLevel::Num; ++Quality)
386     Объявляет — const FMaterialQualityOverrides& QualityOverrides = MaterialQualitySettings->GetQualityOverrides((EMaterialQualityLevel::Type)Quality);
387     Если (bCooking && QualityOverrides.bDiscardQualityDuringCook)
389       Записывает в OutQualityLevelsUsed[Quality] значение false
391     Иначе
391       Если (QualityOverrides.bEnableOverride && QualityOverrides.HasAnyOverridesSet() && QualityOverrides.CanOverride(ShaderPlatform))
395         Записывает в OutQualityLevelsUsed[Quality] значение true
400 Ветка препроцессора — #if WITH_EDITOR
402   Объявляет — static const int32 MaterialQualityLevel = GetCmdLineMaterialQualityToCache();
403   Если (MaterialQualityLevel != INDEX_NONE)
406     Если (OutQualityLevelsUsed.IsValidIndex(MaterialQualityLevel))
409       Вызывает OutQualityLevelsUsed.SetNumZeroed(OutQualityLevelsUsed.Num())
410       Записывает в OutQualityLevelsUsed[MaterialQualityLevel] значение true
```

<a id="sym-1337364"></a>

## UMaterialInterface::GetReferencedTextures

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 416 · function

```
TArrayView<const TObjectPtr<UObject>> UMaterialInterface::GetReferencedTextures() const
```

AST · строки 416–423

```
418 Ветка препроцессора — #if WITH_EDITORONLY_DATA
419   Возвращает GetDefaultTextures()
420   Ветка препроцессора — #else
421     Возвращает ReferencedDefaultTextures
```

<a id="sym-1337365"></a>

## UMaterialInterface::GetReferencedTextureCollections

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 425 · function

```
TConstArrayView<TObjectPtr<UTextureCollection>> UMaterialInterface::GetReferencedTextureCollections() const
```

AST · строки 425–428

```
427 Возвращает GetCachedExpressionData().ReferencedTextureCollections
```

<a id="sym-1337366"></a>

## UMaterialInterface::GetReferencedTexturesAndOverrides

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 431 · function

```
void UMaterialInterface::GetReferencedTexturesAndOverrides(TSet<const UTexture * > & InOutTextures) const
```

AST · строки 431–441

```
433 Объявляет — const TArray<TObjectPtr<UObject>> Textures = GetDefaultTextures();
434 Перебор — for (UObject* UsedObject : Textures)
436   Если (const UTexture* UsedTexture = Cast<UTexture>(UsedObject))
438     Вызывает InOutTextures.Add(UsedTexture)
```

<a id="sym-1337367"></a>

## UMaterialInterface::GetUsedTexturesAndIndices

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 445 · function

```
void UMaterialInterface::GetUsedTexturesAndIndices(TArray<UTexture * > & OutTextures,TArray<TArray<int32>> & OutIndices,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 445–448

```
447 Вызывает GetUsedTexturesAndIndices(OutTextures, OutIndices, QualityLevel, GetFeatureLevelShaderPlatform_Checked(FeatureLevel))
```

<a id="sym-1337368"></a>

## UMaterialInterface::GetUsedTexturesAndIndices

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 450 · function

```
void UMaterialInterface::GetUsedTexturesAndIndices(TArray<UTexture * > & OutTextures,TArray<TArray<int32>> & OutIndices,EMaterialQualityLevel::Type QualityLevel,EShaderPlatform InShaderPlatform) const
```

AST · строки 450–454

```
452 Вызывает GetUsedTextures(OutTextures, QualityLevel, InShaderPlatform)
453 Вызывает OutIndices.AddDefaulted(OutTextures.Num())
```

<a id="sym-1337369"></a>

## UMaterialInterface::GetTextureExpressionValues

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 456 · function

```
void UMaterialInterface::GetTextureExpressionValues(const FMaterialResource * MaterialResource,TArray<UTexture * > & OutTextures,TArray<TArray<int32>> * OutIndices,bool bIncludeTextureCollections,bool bAllowOverrides) const
```

AST · строки 456–520

```
458 Вызывает check(MaterialResource)
459 Объявляет — const FUniformExpressionSet& UniformExpressions = MaterialResource->GetUniformExpressions();
462 Если (OutIndices)
464   Объявляет — uint32 NumTextures = 0u;
465   Цикл — for (uint32 TypeIndex = 0u; TypeIndex < NumMaterialTextureParameterTypes; ++TypeIndex)
467     Обновляет NumTextures операцией += с UniformExpressions.GetNumTextures((EMaterialTextureParameterType)TypeIndex)
469   Вызывает OutIndices->Empty(NumTextures)
472 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialTextureParameterTypes; ++TypeIndex)
475   Цикл — for (int32 TextureIndex = 0; TextureIndex < UniformExpressions.GetNumTextures((EMaterialTextureParameterType)TypeIndex); TextureIndex++)
478     Объявляет — UTexture* Texture = nullptr;
479     Вызывает UniformExpressions.GetGameThreadTextureValue((EMaterialTextureParameterType)TypeIndex, TextureIndex, this, *MaterialResource, Texture, bAllowOverrides)
481     Если (Texture)
483       Объявляет — const int32 InsertIndex = OutTextures.AddUnique(Texture);
485       Если (OutIndices)
487         Если (InsertIndex >= OutIndices->Num())
489           Вызывает OutIndices->AddDefaulted(InsertIndex - OutIndices->Num() + 1)
492         Объявляет — const FMaterialTextureParameterInfo& Parameter = UniformExpressions.GetTextureParameter((EMaterialTextureParameterType)TypeIndex, TextureIndex);
493         Вызывает (*OutIndices)[InsertIndex].Add(Parameter.TextureIndex)
499 Если (bIncludeTextureCollections)
501   Вызывает checkf(OutIndices == nullptr, TEXT("Texture Collections don't work with Texture Indices."))
503   Цикл — for (int32 TextureCollectionIndex = 0; TextureCollectionIndex < UniformExpressions.GetNumTextureCollections(); TextureCollectionIndex++)
505     Объявляет — UTextureCollection* TextureCollection = nullptr;
506     Вызывает UniformExpressions.GetGameThreadTextureCollectionValue(TextureCollectionIndex, this, *MaterialResource, TextureCollection)
508     Если (TextureCollection)
510       Перебор — for (UTexture* Texture : TextureCollection->Textures)
512         Если (Texture)
514           Вызывает OutTextures.AddUnique(Texture)
```

<a id="sym-1337370"></a>

## UMaterialInterface::GetMaterialResources

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 522 · function

```
TArray<const FMaterialResource *,TInlineAllocator<4>> UMaterialInterface::GetMaterialResources(const UMaterialInterface * InMaterial,const FInt32Range InQualityLevelRange,const FInt32Range InShaderPlatformRange)
```

AST · строки 522–544

```
524 Объявляет — TArray<const FMaterialResource*, TInlineAllocator<4>> MatchedResources;
526 Цикл — for (int32 QualityLevelIndex = InQualityLevelRange.GetLowerBoundValue(); QualityLevelIndex <= InQualityLevelRange.GetUpperBoundValue(); ++QualityLevelIndex)
528   Цикл — for (int32 ShaderPlatformIndex = InShaderPlatformRange.GetLowerBoundValue(); ShaderPlatformIndex <= InShaderPlatformRange.GetUpperBoundValue(); ++ShaderPlatformIndex)
530     Если (!FDataDrivenShaderPlatformInfo::IsValid((EShaderPlatform)ShaderPlatformIndex))
532       Переходит к следующей итерации — continue;
535     Объявляет — const FMaterialResource* CurrentResource = InMaterial->GetMaterialResource((EShaderPlatform)ShaderPlatformIndex, (EMaterialQualityLevel::Type)QualityLevelIndex);
536     Если (CurrentResource)
538       Вызывает MatchedResources.AddUnique(CurrentResource)
543 Возвращает MatchedResources
```

<a id="sym-1337371"></a>

## UMaterialInterface::GetStaticSwitchParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 547 · function

```
bool UMaterialInterface::GetStaticSwitchParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue,FGuid & OutExpressionGuid,bool bOveriddenOnly) const
```

AST · строки 547–557

```
549 Объявляет — FMaterialParameterMetadata Result;
550 Если (GetParameterValue(EMaterialParameterType::StaticSwitch, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
552   Записывает в OutExpressionGuid значение Result.ExpressionGuid
553   Записывает в OutValue значение Result.Value.AsStaticSwitch()
554   Возвращает true
556 Возвращает false
```

<a id="sym-1337372"></a>

## UMaterialInterface::GetStaticComponentMaskParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 559 · function

```
bool UMaterialInterface::GetStaticComponentMaskParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,bool & R,bool & G,bool & B,bool & A,FGuid & OutExpressionGuid,bool bOveriddenOnly) const
```

AST · строки 559–572

```
561 Объявляет — FMaterialParameterMetadata Result;
562 Если (GetParameterValue(EMaterialParameterType::StaticSwitch, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
564   Записывает в OutExpressionGuid значение Result.ExpressionGuid
565   Записывает в R значение Result.Value.Bool[0]
566   Записывает в G значение Result.Value.Bool[1]
567   Записывает в B значение Result.Value.Bool[2]
568   Записывает в A значение Result.Value.Bool[3]
569   Возвращает true
571 Возвращает false
```

<a id="sym-1337373"></a>

## UMaterialInterface::IsUsingWorldPositionOffset_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 576 · function

```
bool UMaterialInterface::IsUsingWorldPositionOffset_Concurrent(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 576–579

```
578 Возвращает IsUsingWorldPositionOffset_Concurrent(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1337374"></a>

## UMaterialInterface::IsUsingWorldPositionOffset_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 581 · function

```
bool UMaterialInterface::IsUsingWorldPositionOffset_Concurrent(EShaderPlatform InShaderPlatform) const
```

AST · строки 581–602

```
583 Ветка препроцессора — #if !WITH_EDITOR
584   Если (const FCachedMaterialRelevance* Cached = CachedMaterialRelevance.TryGet())
586     Возвращает Cached->Relevance.bUsesWorldPositionOffset
589 Если (const UMaterial* Material = GetMaterial_Concurrent())
591   Объявляет — const FMaterialResource* MaterialResource = GetMaterialResource(InShaderPlatform);
592   Если (!MaterialResource || !MaterialResource->GetMaterial())
594     Записывает в MaterialResource значение Material->GetMaterialResource(InShaderPlatform)
596   Если (MaterialResource)
598     Возвращает MaterialResource->MaterialUsesWorldPositionOffset_GameThread()
601 Возвращает false
```

<a id="sym-1337375"></a>

## UMaterialInterface::IsUsingMotionVectorWorldOffset_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 604 · function

```
bool UMaterialInterface::IsUsingMotionVectorWorldOffset_Concurrent(EShaderPlatform InShaderPlatform) const
```

AST · строки 604–625

```
606 Ветка препроцессора — #if !WITH_EDITOR
607   Если (const FCachedMaterialRelevance* Cached = CachedMaterialRelevance.TryGet())
609     Возвращает Cached->bUsesMotionVectorWorldOffset
612 Если (const UMaterial* Material = GetMaterial_Concurrent())
614   Объявляет — const FMaterialResource* MaterialResource = GetMaterialResource(InShaderPlatform);
615   Если (!MaterialResource || !MaterialResource->GetMaterial())
617     Записывает в MaterialResource значение Material->GetMaterialResource(InShaderPlatform)
619   Если (MaterialResource)
621     Возвращает MaterialResource->MaterialUsesMotionVectorWorldOffset_GameThread()
624 Возвращает false
```

<a id="sym-1337376"></a>

## UMaterialInterface::IsUsingTemporalResponsiveness_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 627 · function

```
bool UMaterialInterface::IsUsingTemporalResponsiveness_Concurrent(EShaderPlatform InShaderPlatform) const
```

AST · строки 627–648

```
629 Ветка препроцессора — #if !WITH_EDITOR
630   Если (const FCachedMaterialRelevance* Cached = CachedMaterialRelevance.TryGet())
632     Возвращает Cached->bUsesTemporalResponsiveness
635 Если (const UMaterial* Material = GetMaterial_Concurrent())
637   Объявляет — const FMaterialResource* MaterialResource = GetMaterialResource(InShaderPlatform);
638   Если (!MaterialResource || !MaterialResource->GetMaterial())
640     Записывает в MaterialResource значение Material->GetMaterialResource(InShaderPlatform)
642   Если (MaterialResource)
644     Возвращает MaterialResource->MaterialUsesTemporalResponsiveness_GameThread()
647 Возвращает false
```

<a id="sym-1337377"></a>

## UMaterialInterface::GetRelevance_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 652 · function

```
FMaterialRelevance UMaterialInterface::GetRelevance_Internal(const UMaterial * Material,ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 652–655

```
654 Возвращает GetRelevance_Internal(Material, GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1337378"></a>

## UMaterialInterface::GetRelevance_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 657 · function

```
FMaterialRelevance UMaterialInterface::GetRelevance_Internal(const UMaterial * Material,EShaderPlatform InShaderPlatform) const
```

AST · строки 657–771

```
659 Если (!Material)
661   Возвращает FMaterialRelevance()
664 Объявляет — const FMaterialResource* MaterialResource = GetMaterialResource(InShaderPlatform);
667 Объявляет — bool bIsValidMaterialResource = (MaterialResource != nullptr) && (MaterialResource->GetMaterial() != nullptr);
668 Если (!bIsValidMaterialResource && (Material != nullptr))
670   Записывает в MaterialResource значение Material->GetMaterialResource(InShaderPlatform)
673 Если (MaterialResource == nullptr)
675   Возвращает FMaterialRelevance()
678 Объявляет — const bool bIsMobile = IsMobilePlatform(InShaderPlatform);
679 Объявляет — const bool bUsesSingleLayerWaterMaterial = MaterialResource->GetShadingModels().HasShadingModel(MSM_SingleLayerWater);
680 Объявляет — const bool bIsSinglePassWaterTranslucent = bIsMobile && bUsesSingleLayerWaterMaterial && IsUsingSingleLayerWaterFallback(InShaderPlatform);
684 Объявляет — static const TArray<EMaterialShadingModel> AnisoShadingModels = { MSM_DefaultLit, MSM_ClearCoat };
685 Объявляет — bool bUsesAnisotropy = MaterialResource->GetShadingModels().HasAnyShadingModel(AnisoShadingModels) && MaterialResource->MaterialUsesAnisotropy_GameThread();
688 Объявляет — const EBlendMode BlendMode = (EBlendMode)GetBlendMode();
689 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(BlendMode) || bIsSinglePassWaterTranslucent;
691 Объявляет — EMaterialDomain Domain = (EMaterialDomain)MaterialResource->GetMaterialDomain();
692 Объявляет — bool bDecal = (Domain == MD_DeferredDecal);
695 Объявляет — FMaterialRelevance MaterialRelevance;
697 Записывает в MaterialRelevance.ShadingModelMask значение GetShadingModels().GetShadingModelField()
699 Если ((uint16(MaterialResource->MaterialGetSubstrateMaterialBsdfFeatures_GameThread()) & uint16(ESubstrateBsdfFeature::Toon)) > 0)
703   Обновляет MaterialRelevance.ShadingModelMask операцией |= с FMaterialShadingModelField(EMaterialShadingModel::MSM_Strata).GetShadingModelField()
706 Записывает в MaterialRelevance.CustomDepthStencilUsageMask значение MaterialResource->GetCustomDepthStencilUsageMask_GameThread()
707 Записывает в MaterialRelevance.bDecal значение bDecal
710 Объявляет — EMaterialTranslucencyPass TranslucencyPass = MTP_BeforeDOF;
711 Объявляет — const bool bSupportsSeparateTranslucency = Material->MaterialDomain != MD_UI && Material->MaterialDomain != MD_DeferredDecal;
712 Если (bIsTranslucent && bSupportsSeparateTranslucency)
714   Если (bIsMobile)
716     Если (Material->bEnableMobileSeparateTranslucency)
718       Записывает в TranslucencyPass значение MTP_AfterDOF
721   Иначе
723     Записывает в TranslucencyPass значение Material->TranslucencyPass
729 Объявляет — const bool bMaterialSeparateModulation = MaterialResource->IsDualBlendingEnabled() || IsModulateBlendMode(BlendMode);
732 Объявляет — const uint8 SubstrateBSDFCount = FMath::Max(MaterialResource->MaterialGetSubstrateClosureCount_GameThread(), uint8(1u));
733 Объявляет — const uint8 SubstrateBSDFCountMask = 1u << uint8(FMath::Min(SubstrateBSDFCount - 1, 8));
734 Объявляет — const uint8 SubstrateUintPerPixel = FMath::Max(MaterialResource->MaterialGetSubstrateUintPerPixel_GameThread(), uint8(1u));
736 Записывает в MaterialRelevance.bOpaque значение !bIsTranslucent
737 Записывает в MaterialRelevance.bMasked значение IsMasked()
738 Записывает в MaterialRelevance.bDistortion значение MaterialResource->IsDistorted()
739 Записывает в MaterialRelevance.bHairStrands значение IsCompatibleWithHairStrands(MaterialResource, FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(InShaderPlatform))
740 Записывает в MaterialRelevance.bTwoSided значение MaterialResource->IsTwoSided()
741 Записывает в MaterialRelevance.bSeparateTranslucency значение bIsTranslucent && (TranslucencyPass == MTP_AfterDOF)
742 Записывает в MaterialRelevance.bTranslucencyModulate значение bMaterialSeparateModulation
743 Записывает в MaterialRelevance.bPostMotionBlurTranslucency значение (TranslucencyPass == MTP_AfterMotionBlur)
744 Записывает в MaterialRelevance.bNormalTranslucency значение bIsTranslucent && (TranslucencyPass == MTP_BeforeDOF)
745 Записывает в MaterialRelevance.bDisableDepthTest значение bIsTranslucent && Material->bDisableDepthTest
746 Записывает в MaterialRelevance.bUsesSceneColorCopy значение bIsTranslucent && MaterialResource->RequiresSceneColorCopy_GameThread()
747 Записывает в MaterialRelevance.bOutputsTranslucentVelocity значение MaterialResource->IsTranslucencyWritingVelocity()
748 Записывает в MaterialRelevance.bUsesGlobalDistanceField значение MaterialResource->UsesGlobalDistanceField_GameThread()
749 Записывает в MaterialRelevance.bUsesWorldPositionOffset значение MaterialResource->MaterialUsesWorldPositionOffset_GameThread()
750 Записывает в MaterialRelevance.bUsesDisplacement значение MaterialResource->MaterialUsesDisplacement_GameThread()
751 Записывает в MaterialRelevance.bUsesPixelDepthOffset значение MaterialResource->MaterialUsesPixelDepthOffset_GameThread()
752 Объявляет — ETranslucencyLightingMode TranslucencyLightingMode = MaterialResource->GetTranslucencyLightingMode();
753 Записывает в MaterialRelevance.bTranslucentSurfaceLighting значение bIsTranslucent && (TranslucencyLightingMode == TLM_SurfacePerPixelLighting || TranslucencyLightingMode == TLM_Surface)
754 Записывает в MaterialRelevance.bUsesSceneDepth значение MaterialResource->MaterialUsesSceneDepthLookup_GameThread()
755 Записывает в MaterialRelevance.bHasVolumeMaterialDomain значение MaterialResource->IsVolumetricPrimitive()
756 Записывает в MaterialRelevance.bUsesDistanceCullFade значение MaterialResource->MaterialUsesDistanceCullFade_GameThread()
757 Записывает в MaterialRelevance.bUsesSkyMaterial значение Material->bIsSky
758 Записывает в MaterialRelevance.bUsesSingleLayerWaterMaterial значение (bUsesSingleLayerWaterMaterial && !bIsSinglePassWaterTranslucent)
759 Записывает в MaterialRelevance.bUsesAnisotropy значение bUsesAnisotropy
760 Записывает в MaterialRelevance.bUsesCustomizedUVs значение MaterialResource->GetNumCustomizedUVs() > 0
761 Записывает в MaterialRelevance.bUsesVertexInterpolator значение MaterialResource->MaterialUsesVertexInterpolator_GameThread()
762 Записывает в MaterialRelevance.SubstrateClosureCountMask значение SubstrateBSDFCountMask
763 Записывает в MaterialRelevance.SubstrateUintPerPixel значение SubstrateUintPerPixel
764 Записывает в MaterialRelevance.SubstrateTileTypeMask значение GetSubstrateTileTypeAsUint8(MaterialResource->MaterialGetSubstrateTileType_GameThread())
765 Записывает в MaterialRelevance.bIsLightFunctionAtlasCompatible значение MaterialResource->MaterialIsLightFunctionAtlasCompatible_GameThread()
766 Записывает в MaterialRelevance.bSamplesMaterialCache значение MaterialResource->SamplesMaterialCache()
767 Записывает в MaterialRelevance.bHasMaterialCacheOutput значение MaterialResource->HasMaterialCacheOutput()
768 Записывает в MaterialRelevance.bUsesFirstPersonInterpolation значение MaterialResource->HasFirstPersonOutput()
770 Возвращает MaterialRelevance
```

<a id="sym-1337379"></a>

## UMaterialInterface::GetParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 773 · function

```
FMaterialParameterInfo UMaterialInterface::GetParameterInfo(EMaterialParameterAssociation Association,FName ParameterName,UMaterialFunctionInterface * LayerFunction) const
```

AST · строки 773–794

```
775 Объявляет — int32 Index = INDEX_NONE;
776 Если (Association != GlobalParameter)
778   Если (LayerFunction)
780     Объявляет — FMaterialLayersFunctions MaterialLayers;
781     Если (GetMaterialLayers(MaterialLayers))
783       Если (Association == BlendParameter)
783         Записывает в Index значение MaterialLayers.Blends.Find(LayerFunction)
784       Иначе
784         Если (Association == LayerParameter)
784           Записывает в Index значение MaterialLayers.Layers.Find(LayerFunction)
787   Если (Index == INDEX_NONE)
789     Возвращает FMaterialParameterInfo()
793 Возвращает FMaterialParameterInfo(ParameterName, Association, Index)
```

<a id="sym-1337380"></a>

## UMaterialInterface::GetRelevance

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 797 · function

```
FMaterialRelevance UMaterialInterface::GetRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 797–800

```
799 Возвращает GetRelevance(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1337381"></a>

## UMaterialInterface::GetRelevance

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 802 · function

```
FMaterialRelevance UMaterialInterface::GetRelevance(EShaderPlatform InShaderPlatform) const
```

AST · строки 802–813

```
804 Ветка препроцессора — #if !WITH_EDITOR
805   Если (const FCachedMaterialRelevance* Cached = CachedMaterialRelevance.TryGet())
807     Возвращает Cached->Relevance
811 Объявляет — const UMaterial* Material = GetMaterial();
812 Возвращает GetRelevance_Internal(Material, InShaderPlatform)
```

<a id="sym-1337382"></a>

## UMaterialInterface::GetRelevance_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 816 · function

```
FMaterialRelevance UMaterialInterface::GetRelevance_Concurrent(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 816–819

```
818 Возвращает GetRelevance_Concurrent(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1337383"></a>

## UMaterialInterface::GetRelevance_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 821 · function

```
FMaterialRelevance UMaterialInterface::GetRelevance_Concurrent(EShaderPlatform InShaderPlatform) const
```

AST · строки 821–832

```
823 Ветка препроцессора — #if !WITH_EDITOR
824   Если (const FCachedMaterialRelevance* Cached = CachedMaterialRelevance.TryGet())
826     Возвращает Cached->Relevance
830 Объявляет — const UMaterial* Material = GetMaterial_Concurrent();
831 Возвращает GetRelevance_Internal(Material, InShaderPlatform)
```

<a id="sym-1337384"></a>

## UMaterialInterface::WarmRelevanceCache

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 835 · function

```
void UMaterialInterface::WarmRelevanceCache(EShaderPlatform InShaderPlatform)
```

AST · строки 835–846

```
837 Если (!CachedMaterialRelevance.TryGet())
839   Вызывает check(IsInGameThread())
840   Объявляет — FCachedMaterialRelevance Cache;
841   Записывает в Cache.Relevance значение GetRelevance_Concurrent(InShaderPlatform)
842   Записывает в Cache.bUsesMotionVectorWorldOffset значение IsUsingMotionVectorWorldOffset_Concurrent(InShaderPlatform)
843   Записывает в Cache.bUsesTemporalResponsiveness значение IsUsingTemporalResponsiveness_Concurrent(InShaderPlatform)
844   Вызывает CachedMaterialRelevance.Set(Cache)
```

<a id="sym-1337385"></a>

## UMaterialInterface::GetWidth

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 849 · function

```
int32 UMaterialInterface::GetWidth() const
```

AST · строки 849–852

```
851 Возвращает ME_PREV_THUMBNAIL_SZ+(ME_STD_BORDER*2)
```

<a id="sym-1337386"></a>

## UMaterialInterface::GetHeight

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 854 · function

```
int32 UMaterialInterface::GetHeight() const
```

AST · строки 854–857

```
856 Возвращает ME_PREV_THUMBNAIL_SZ+ME_CAPTION_HEIGHT+(ME_STD_BORDER*2)
```

<a id="sym-1337387"></a>

## UMaterialInterface::SetForceMipLevelsToBeResident

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 860 · function

```
void UMaterialInterface::SetForceMipLevelsToBeResident(bool OverrideForceMiplevelsToBeResident,bool bForceMiplevelsToBeResidentValue,float ForceDuration,int32 CinematicTextureGroups,bool bFastResponse)
```

AST · строки 860–893

```
862 Объявляет — TArray<UTexture*> Textures;
864 Вызывает GetUsedTextures(Textures, GetCurrentMaterialQualityLevelChecked())
866 Ветка препроцессора — #if WITH_EDITOR
867   Вызывает FTextureCompilingManager::Get().FinishCompilation(Textures)
870 Цикл — for ( int32 TextureIndex=0; TextureIndex < Textures.Num(); ++TextureIndex )
872   Объявляет — UTexture2D* Texture = Cast<UTexture2D>(Textures[TextureIndex]);
873   Если ( Texture )
875     Вызывает Texture->SetForceMipLevelsToBeResident( ForceDuration, CinematicTextureGroups )
876     Если (OverrideForceMiplevelsToBeResident)
878       Записывает в Texture->bForceMiplevelsToBeResident значение bForceMiplevelsToBeResidentValue
881     Если (bFastResponse && (ForceDuration > 0.f || Texture->bForceMiplevelsToBeResident))
883       Объявляет — static IConsoleVariable* CVarAllowFastForceResident = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Streaming.AllowFastForceResident"));
885       Записывает в Texture->bIgnoreStreamingMipBias значение CVarAllowFastForceResident && CVarAllowFastForceResident->GetInt()
886       Если (Texture->IsStreamable())
888         Вызывает IStreamingManager::Get().GetRenderAssetStreamingManager().FastForceFullyResident(Texture)
```

<a id="sym-1337388"></a>

## UMaterialInterface::RecacheAllMaterialUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 895 · function

```
void UMaterialInterface::RecacheAllMaterialUniformExpressions(bool bRecreateUniformBuffer)
```

AST · строки 895–902

```
898 Цикл — for (TObjectIterator<UMaterialInterface> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
900   Вызывает It->RecacheUniformExpressions(bRecreateUniformBuffer)
```

<a id="sym-1337389"></a>

## UMaterialInterface::SubmitRemainingJobsForWorld

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 904 · function

```
void UMaterialInterface::SubmitRemainingJobsForWorld(UWorld * World,EMaterialShaderPrecompileMode CompileMode)
```

AST · строки 904–972

```
906 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialInterface::SubmitRemainingJobsForWorld)
908 Объявляет — TSet<UMaterialInterface*> MaterialsToCache;
909 Объявляет — FObjectCacheContextScope ObjectCacheScope;
911 Перебор — for (IPrimitiveComponent* PrimitiveComponentInterface : ObjectCacheScope.GetContext().GetPrimitiveComponents())
913   Если (World && PrimitiveComponentInterface->GetWorld() != World)
915     Переходит к следующей итерации — continue;
918   Если (PrimitiveComponentInterface->IsRenderStateCreated())
920     Объявляет — TObjectCacheIterator<UMaterialInterface> UsedMaterials = ObjectCacheScope.GetContext().GetUsedMaterials(PrimitiveComponentInterface);
921     Перебор — for (UMaterialInterface* MaterialInterface : UsedMaterials)
923       Если (MaterialInterface && !MaterialInterface->IsComplete())
925         Вызывает MaterialsToCache.Add(MaterialInterface)
932 Цикл — for (TObjectIterator<UMaterialInterface> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
934   Объявляет — UMaterial* Material = It->GetMaterial();
935   Если (Material && (Material->IsUIMaterial() || Material->IsPostProcessMaterial()) && !Material->IsComplete())
939     Вызывает MaterialsToCache.Add(*It)
944 Цикл — for (TObjectIterator<UDecalComponent> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
946   Если (It)
948     Объявляет — TArray<UMaterialInterface*> OutMaterials;
949     Вызывает It->GetUsedMaterials(OutMaterials)
951     Перебор — for (UMaterialInterface* MaterialInterface : OutMaterials)
953       Если (MaterialInterface && !MaterialInterface->IsComplete())
955         Вызывает MaterialsToCache.Add(MaterialInterface)
961 Если (MaterialsToCache.Num())
963   Объявляет — FMaterialUpdateContext UpdateContext(FMaterialUpdateContext::EOptions::SyncWithRenderingThread);
964   Перебор — for (UMaterialInterface* Material : MaterialsToCache)
968     Вызывает UpdateContext.AddMaterialInterface(Material)
969     Вызывает Material->CacheShaders(CompileMode)
```

<a id="sym-1337390"></a>

## UMaterialInterface::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 974 · function

```
bool UMaterialInterface::IsReadyForFinishDestroy()
```

AST · строки 974–979

```
976 Объявляет — bool bIsReady = Super::IsReadyForFinishDestroy();
977 Записывает в bIsReady значение bIsReady && ParentRefFence.IsFenceComplete()
978 Возвращает bIsReady
```

<a id="sym-1337391"></a>

## UMaterialInterface::BeginDestroy

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 981 · function

```
void UMaterialInterface::BeginDestroy()
```

AST · строки 981–990

```
983 Вызывает ParentRefFence.BeginFence()
984 Вызывает Super::BeginDestroy()
986 Ветка препроцессора — #if WITH_EDITOR
988   Вызывает FObjectCacheEventSink::NotifyMaterialDestroyed_Concurrent(this)
```

<a id="sym-1337392"></a>

## UMaterialInterface::FinishDestroy

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 992 · function

```
void UMaterialInterface::FinishDestroy()
```

AST · строки 992–996

```
994 Вызывает CachedExpressionData.Reset()
995 Вызывает Super::FinishDestroy()
```

<a id="sym-1337393"></a>

## UMaterialInterface::AddReferencedObjects

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 998 · function

```
void UMaterialInterface::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 998–1022

```
1000 Объявляет — UMaterialInterface* This = CastChecked<UMaterialInterface>(InThis);
1001 Если (This->CachedExpressionData)
1003   Вызывает This->CachedExpressionData->AddReferencedObjects(Collector)
1010 Объявляет — TSharedPtr<FMaterialCachedTexturesSamplingInfo> CachedSnapshot;
1012 Объявляет — UE::TReadScopeLock<FCacheRWLock> ReadLock(This->CachedTexturesSamplingInfoLock);
1013 Записывает в CachedSnapshot значение This->CachedTexturesSamplingInfo
1015 Если (CachedSnapshot)
1017   Вызывает CachedSnapshot->AddReferencedObjects(Collector)
1021 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1337394"></a>

## FMaterialCachedTexturesSamplingInfo::AddReferencedObjects

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1024 · function

```
void FMaterialCachedTexturesSamplingInfo::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1024–1030

```
1026 Перебор — for (FTextureSamplingInfo& Info : TextureSamplingInfos)
1028   Вызывает Collector.AddReferencedObject(Info.Texture)
```

<a id="sym-1337395"></a>

## FMaterialCachedTexturesSamplingInfo::GetStreamingRenderAssetPrimitiveInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1032 · function

```
void FMaterialCachedTexturesSamplingInfo::GetStreamingRenderAssetPrimitiveInfo(const FBoxSphereBounds & ComponentBounds,const float ComponentScaling,const FMeshUVChannelInfo & InUVChannelData,const EMaterialQualityLevel::Type & MaterialQualityLevel,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingTextures) const
```

AST · строки 1032–1067

```
1036 Объявляет — const TArray<uint16>& Mapping = ShaderPlatformMapping.QualityMapping[MaterialQualityLevel];
1038 Перебор — for (const uint16& SamplingInfoIndex : Mapping)
1040   Вызывает check(TextureSamplingInfos.IsValidIndex(SamplingInfoIndex))
1041   Объявляет — const FTextureSamplingInfo& TextureSamplingInfo = TextureSamplingInfos[SamplingInfoIndex];
1042   Вызывает check(TextureSamplingInfo.Texture)
1044   Объявляет — const float TextureDensity = [&] { const float MaterialDensity = TextureSamplingInfo.GetTextureDensity(InUVChannelData); // fallback based on FStreamingTextureLevelContext::ProcessMaterial if (!MaterialDensity) { return InUVChannelData.LocalUVDensities[0]; } return MaterialDensity; }();
1055   Объявляет — FStreamingRenderAssetPrimitiveInfo& Info = OutStreamingTextures.AddDefaulted_GetRef();
1056   Записывает в Info.RenderAsset значение TextureSamplingInfo.Texture
1057   Записывает в Info.TexelFactor значение TextureDensity * ComponentScaling
1058   Записывает в Info.PackedRelativeBox значение PackedRelativeBox_Identity
1059   Вызывает UnpackRelativeBox(ComponentBounds, Info.PackedRelativeBox, Info.Bounds)
1065   Вызывает checkSlow(FMath::IsFinite(Info.TexelFactor))
```

<a id="sym-1337396"></a>

## FMaterialCachedTexturesSamplingInfo::GetStreamingRenderAssetPrimitiveInfo::__anon64aa57890102

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1045 · function

```
FMaterialCachedTexturesSamplingInfo::GetStreamingRenderAssetPrimitiveInfo::__anon64aa57890102
```

Лямбда AST · строки 1045–1053

```
1044 Захват лямбды — [&]
1046 Объявляет — const float MaterialDensity = TextureSamplingInfo.GetTextureDensity(InUVChannelData);
1048 Если (!MaterialDensity)
1050   Возвращает InUVChannelData.LocalUVDensities[0]
1052 Возвращает MaterialDensity
```

<a id="sym-1337397"></a>

## UMaterialInterface::PostInitProperties

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1069 · function

```
void UMaterialInterface::PostInitProperties()
```

AST · строки 1069–1078

```
1071 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1074   Объявляет — UObject* EOData = UE::EditorOptional::CreateEditorOptionalObject(this, GetEditorOnlyDataClass(), *UE::MaterialInterface::GetEditorOnlyDataName(*GetName()));
1075   Записывает в EditorOnlyData значение CastChecked<UMaterialInterfaceEditorOnlyData>(EOData)
1077 Вызывает Super::PostInitProperties()
```

<a id="sym-1337398"></a>

## UMaterialInterface::PostDuplicate

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1080 · function

```
void UMaterialInterface::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1080–1092

```
1082 Вызывает Super::PostDuplicate(bDuplicateForPIE)
1084 Вызывает SetLightingGuid()
1086 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1089   Объявляет — FString EditorOnlyDataName = UE::MaterialInterface::GetEditorOnlyDataName(*GetName());
1090   Вызывает SafeRenameEditorOnlyData(this, EditorOnlyDataName, false)
```

<a id="sym-1337399"></a>

## UMaterialInterface::PostEditChangeProperty

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1095 · function

```
void UMaterialInterface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1095–1113

```
1098 Вызывает SetLightingGuid()
1100 Записывает в LightmassSettings.EmissiveBoost значение FMath::Max(LightmassSettings.EmissiveBoost, 0.0f)
1101 Записывает в LightmassSettings.DiffuseBoost значение FMath::Max(LightmassSettings.DiffuseBoost, 0.0f)
1102 Записывает в LightmassSettings.ExportResolutionScale значение FMath::Clamp(LightmassSettings.ExportResolutionScale, 0.0f, 16.0f)
1104 Перебор — for (UAssetUserData* Datum : AssetUserData)
1106   Если (Datum != nullptr)
1108     Вызывает Datum->PostEditChangeOwner(PropertyChangedEvent)
1112 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1337400"></a>

## UMaterialInterface::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1123 · function

```
void UMaterialInterface::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 1123–1150

```
1125 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
1127 Вызывает OutMetadata.Add( MaterialPrivate::NAME_HasSceneColor, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("HasSceneColor", "Has Scene Color")) )
1133 Вызывает OutMetadata.Add( MaterialPrivate::NAME_HasPerInstanceRandom, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("HasPerInstanceRandom", "Has Per Instance Random")) )
1139 Вызывает OutMetadata.Add( MaterialPrivate::NAME_HasPerInstanceCustomData, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("HasPerInstanceCustomData", "Has Per Instance Custom Data")) )
1145 Вызывает OutMetadata.Add( MaterialPrivate::NAME_HasVertexInterpolator, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("HasVertexInterpolator", "Has Vertex Interpolator")) )
```

<a id="sym-1337401"></a>

## UMaterialInterface::GetAssetRegistryTags

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1152 · function

```
void UMaterialInterface::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 1152–1168

```
1154 Если (AssetImportData)
1156   Вызывает Context.AddTag( FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden) )
1160 Объявляет — const FMaterialCachedExpressionData& CachedData = GetCachedExpressionData();
1161 Вызывает Context.AddTag(FAssetRegistryTag(MaterialPrivate::NAME_HasSceneColor, CachedData.bHasSceneColor ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1162 Вызывает Context.AddTag(FAssetRegistryTag(MaterialPrivate::NAME_HasPerInstanceRandom, CachedData.bHasPerInstanceRandom ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1163 Вызывает Context.AddTag(FAssetRegistryTag(MaterialPrivate::NAME_HasPerInstanceCustomData, CachedData.bHasPerInstanceCustomData ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1164 Вызывает Context.AddTag(FAssetRegistryTag(MaterialPrivate::NAME_HasVertexInterpolator, CachedData.bHasVertexInterpolator ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
1167 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1337402"></a>

## UMaterialInterface::AppendToClassSchema

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1172 · function

```
void UMaterialInterface::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 1172–1181

```
1174 Вызывает Super::AppendToClassSchema(Context)
1176 Вызывает UE::MaterialInterface::Private::HashMaterialStaticClassDependenciesForCook(Context)
1178 Объявляет — const bool bStripUnusedDefaultTextures = ShouldStripUnusedDefaultTextures();
1179 Объявляет — const uint8 Byte = bStripUnusedDefaultTextures ? 1 : 0;
1180 Вызывает Context.Update(&Byte, sizeof(Byte))
```

<a id="sym-1337403"></a>

## UMaterialInterface::GetLightingGuidChain

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1184 · function

```
void UMaterialInterface::GetLightingGuidChain(bool bIncludeTextures,TArray<FGuid> & OutGuids) const
```

AST · строки 1184–1193

```
1186 Объявляет — const FMaterialCachedExpressionData& CachedData = GetCachedExpressionData();
1187 Вызывает CachedData.AppendReferencedFunctionIdsTo(OutGuids)
1188 Вызывает CachedData.AppendReferencedParameterCollectionIdsTo(OutGuids)
1190 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1191   Вызывает OutGuids.Add(LightingGuid)
```

<a id="sym-1337404"></a>

## UMaterialInterface::ComputeAllStateCRC

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1196 · function

```
uint32 UMaterialInterface::ComputeAllStateCRC() const
```

AST · строки 1196–1212

```
1198 Объявляет — uint32 CRC = 0xffffffff;
1200 Объявляет — const FMaterialCachedExpressionData& CachedData = GetCachedExpressionData();
1203 Записывает в CRC значение FCrc::TypeCrc32(CachedData.FunctionInfosStateCRC, CRC)
1206 Перебор — for (const FMaterialParameterCollectionInfo& CollectionInfo : CachedData.ParameterCollectionInfos)
1208   Записывает в CRC значение FCrc::TypeCrc32(CollectionInfo.StateId, CRC)
1211 Возвращает CRC
```

<a id="sym-1337405"></a>

## UMaterialInterface::GetVectorParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1215 · function

```
bool UMaterialInterface::GetVectorParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor & OutValue,bool bOveriddenOnly) const
```

AST · строки 1215–1224

```
1217 Объявляет — FMaterialParameterMetadata Result;
1218 Если (GetParameterValue(EMaterialParameterType::Vector, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1220   Записывает в OutValue значение Result.Value.AsLinearColor()
1221   Возвращает true
1223 Возвращает false
```

<a id="sym-1337406"></a>

## UMaterialInterface::GetDoubleVectorParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1226 · function

```
bool UMaterialInterface::GetDoubleVectorParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,FVector4d & OutValue,bool bOveriddenOnly) const
```

AST · строки 1226–1235

```
1228 Объявляет — FMaterialParameterMetadata Result;
1229 Если (GetParameterValue(EMaterialParameterType::DoubleVector, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1231   Записывает в OutValue значение Result.Value.AsVector4d()
1232   Возвращает true
1234 Возвращает false
```

<a id="sym-1337407"></a>

## UMaterialInterface::IsVectorParameterUsedAsChannelMask

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1238 · function

```
bool UMaterialInterface::IsVectorParameterUsedAsChannelMask(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue) const
```

AST · строки 1238–1247

```
1240 Объявляет — FMaterialParameterMetadata Result;
1241 Если (GetParameterValue(EMaterialParameterType::Vector, ParameterInfo, Result, EMaterialGetParameterValueFlags::CheckNonOverrides))
1243   Записывает в OutValue значение Result.bUsedAsChannelMask
1244   Возвращает true
1246 Возвращает false
```

<a id="sym-1337408"></a>

## UMaterialInterface::GetVectorParameterChannelNames

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1249 · function

```
bool UMaterialInterface::GetVectorParameterChannelNames(const FHashedMaterialParameterInfo & ParameterInfo,FParameterChannelNames & OutValue) const
```

AST · строки 1249–1258

```
1251 Объявляет — FMaterialParameterMetadata Result;
1252 Если (GetParameterValue(EMaterialParameterType::Vector, ParameterInfo, Result, EMaterialGetParameterValueFlags::CheckNonOverrides))
1254   Записывает в OutValue значение Result.ChannelNames
1255   Возвращает true
1257 Возвращает false
```

<a id="sym-1337409"></a>

## UMaterialInterface::IsDoubleVectorParameterUsedAsChannelMask

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1260 · function

```
bool UMaterialInterface::IsDoubleVectorParameterUsedAsChannelMask(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue) const
```

AST · строки 1260–1269

```
1262 Объявляет — FMaterialParameterMetadata Result;
1263 Если (GetParameterValue(EMaterialParameterType::DoubleVector, ParameterInfo, Result, EMaterialGetParameterValueFlags::CheckNonOverrides))
1265   Записывает в OutValue значение Result.bUsedAsChannelMask
1266   Возвращает true
1268 Возвращает false
```

<a id="sym-1337410"></a>

## UMaterialInterface::GetDoubleVectorParameterChannelNames

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1271 · function

```
bool UMaterialInterface::GetDoubleVectorParameterChannelNames(const FHashedMaterialParameterInfo & ParameterInfo,FParameterChannelNames & OutValue) const
```

AST · строки 1271–1280

```
1273 Объявляет — FMaterialParameterMetadata Result;
1274 Если (GetParameterValue(EMaterialParameterType::DoubleVector, ParameterInfo, Result, EMaterialGetParameterValueFlags::CheckNonOverrides))
1276   Записывает в OutValue значение Result.ChannelNames
1277   Возвращает true
1279 Возвращает false
```

<a id="sym-1337411"></a>

## UMaterialInterface::GetScalarParameterSliderMinMax

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1282 · function

```
bool UMaterialInterface::GetScalarParameterSliderMinMax(const FHashedMaterialParameterInfo & ParameterInfo,float & OutSliderMin,float & OutSliderMax) const
```

AST · строки 1282–1292

```
1284 Объявляет — FMaterialParameterMetadata Result;
1285 Если (GetParameterValue(EMaterialParameterType::Scalar, ParameterInfo, Result, EMaterialGetParameterValueFlags::CheckNonOverrides))
1287   Записывает в OutSliderMin значение Result.ScalarMin
1288   Записывает в OutSliderMax значение Result.ScalarMax
1289   Возвращает true
1291 Возвращает false
```

<a id="sym-1337412"></a>

## UMaterialInterface::GetScalarParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1295 · function

```
bool UMaterialInterface::GetScalarParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,float & OutValue,bool bOveriddenOnly) const
```

AST · строки 1295–1304

```
1297 Объявляет — FMaterialParameterMetadata Result;
1298 Если (GetParameterValue(EMaterialParameterType::Scalar, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1300   Записывает в OutValue значение Result.Value.AsScalar()
1301   Возвращает true
1303 Возвращает false
```

<a id="sym-1337413"></a>

## UMaterialInterface::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1306 · function

```
bool UMaterialInterface::GetParameterValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutValue,EMaterialGetParameterValueFlags Flags) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1306–1309

```
1308 Возвращает false
```

<a id="sym-1337414"></a>

## UMaterialInterface::IsScalarParameterUsedAsAtlasPosition

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1312 · function

```
bool UMaterialInterface::IsScalarParameterUsedAsAtlasPosition(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue,TSoftObjectPtr<class UCurveLinearColor> & Curve,TSoftObjectPtr<class UCurveLinearColorAtlas> & Atlas) const
```

AST · строки 1312–1323

```
1314 Объявляет — FMaterialParameterMetadata Result;
1315 Если (GetParameterValue(EMaterialParameterType::Scalar, ParameterInfo, Result, EMaterialGetParameterValueFlags::CheckNonOverrides))
1317   Записывает в OutValue значение Result.bUsedAsAtlasPosition
1318   Записывает в Curve значение Result.ScalarCurve
1319   Записывает в Atlas значение Result.ScalarAtlas
1320   Возвращает true
1322 Возвращает false
```

<a id="sym-1337415"></a>

## UMaterialInterface::GetTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1326 · function

```
bool UMaterialInterface::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,UTexture * & OutValue,bool bOveriddenOnly) const
```

AST · строки 1326–1335

```
1328 Объявляет — FMaterialParameterMetadata Result;
1329 Если (GetParameterValue(EMaterialParameterType::Texture, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1331   Записывает в OutValue значение Result.Value.Texture
1332   Возвращает true
1334 Возвращает false
```

<a id="sym-1337416"></a>

## UMaterialInterface::GetTextureCollectionParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1337 · function

```
bool UMaterialInterface::GetTextureCollectionParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,UTextureCollection * & OutValue,bool bOveriddenOnly) const
```

AST · строки 1337–1346

```
1339 Объявляет — FMaterialParameterMetadata Result;
1340 Если (GetParameterValue(EMaterialParameterType::TextureCollection, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1342   Записывает в OutValue значение Result.Value.TextureCollection
1343   Возвращает true
1345 Возвращает false
```

<a id="sym-1337417"></a>

## UMaterialInterface::GetParameterCollectionParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1348 · function

```
bool UMaterialInterface::GetParameterCollectionParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,UMaterialParameterCollection * & OutValue,bool bOveriddenOnly) const
```

AST · строки 1348–1357

```
1350 Объявляет — FMaterialParameterMetadata Result;
1351 Если (GetParameterValue(EMaterialParameterType::ParameterCollection, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1353   Записывает в OutValue значение Result.Value.ParameterCollection
1354   Возвращает true
1356 Возвращает false
```

<a id="sym-1337418"></a>

## UMaterialInterface::GetRuntimeVirtualTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1359 · function

```
bool UMaterialInterface::GetRuntimeVirtualTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,URuntimeVirtualTexture * & OutValue,bool bOveriddenOnly) const
```

AST · строки 1359–1368

```
1361 Объявляет — FMaterialParameterMetadata Result;
1362 Если (GetParameterValue(EMaterialParameterType::RuntimeVirtualTexture, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1364   Записывает в OutValue значение Result.Value.RuntimeVirtualTexture
1365   Возвращает true
1367 Возвращает false
```

<a id="sym-1337419"></a>

## UMaterialInterface::GetSparseVolumeTextureParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1370 · function

```
bool UMaterialInterface::GetSparseVolumeTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,USparseVolumeTexture * & OutValue,bool bOveriddenOnly) const
```

AST · строки 1370–1379

```
1372 Объявляет — FMaterialParameterMetadata Result;
1373 Если (GetParameterValue(EMaterialParameterType::SparseVolumeTexture, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1375   Записывает в OutValue значение Result.Value.SparseVolumeTexture
1376   Возвращает true
1378 Возвращает false
```

<a id="sym-1337420"></a>

## UMaterialInterface::GetTextureParameterChannelNames

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1382 · function

```
bool UMaterialInterface::GetTextureParameterChannelNames(const FHashedMaterialParameterInfo & ParameterInfo,FParameterChannelNames & OutValue) const
```

AST · строки 1382–1391

```
1384 Объявляет — FMaterialParameterMetadata Result;
1385 Если (GetParameterValue(EMaterialParameterType::Texture, ParameterInfo, Result, EMaterialGetParameterValueFlags::CheckNonOverrides))
1387   Записывает в OutValue значение Result.ChannelNames
1388   Возвращает true
1390 Возвращает false
```

<a id="sym-1337421"></a>

## UMaterialInterface::GetFontParameterValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1394 · function

```
bool UMaterialInterface::GetFontParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UFont * & OutFontValue,int32 & OutFontPage,bool bOveriddenOnly) const
```

AST · строки 1394–1404

```
1396 Объявляет — FMaterialParameterMetadata Result;
1397 Если (GetParameterValue(EMaterialParameterType::Font, ParameterInfo, Result, MakeParameterValueFlags(bOveriddenOnly)))
1399   Записывает в OutFontValue значение Result.Value.Font.Value
1400   Записывает в OutFontPage значение Result.Value.Font.Page
1401   Возвращает true
1403 Возвращает false
```

<a id="sym-1337422"></a>

## UMaterialInterface::GetParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1406 · function

```
bool UMaterialInterface::GetParameterDefaultValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutValue) const
```

Возвращает результат GetParameterValue с аргументами Type, ParameterInfo, OutValue, EMaterialGetParameterValueFlags::CheckNonOverrides. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1406–1409

```
1408 Возвращает GetParameterValue(Type, ParameterInfo, OutValue, EMaterialGetParameterValueFlags::CheckNonOverrides)
```

<a id="sym-1337423"></a>

## UMaterialInterface::GetScalarParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1412 · function

```
bool UMaterialInterface::GetScalarParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,float & OutValue) const
```

AST · строки 1412–1421

```
1414 Объявляет — FMaterialParameterMetadata Result;
1415 Если (GetParameterDefaultValue(EMaterialParameterType::Scalar, ParameterInfo, Result))
1417   Записывает в OutValue значение Result.Value.AsScalar()
1418   Возвращает true
1420 Возвращает false
```

<a id="sym-1337424"></a>

## UMaterialInterface::GetVectorParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1423 · function

```
bool UMaterialInterface::GetVectorParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor & OutValue) const
```

AST · строки 1423–1432

```
1425 Объявляет — FMaterialParameterMetadata Result;
1426 Если (GetParameterDefaultValue(EMaterialParameterType::Vector, ParameterInfo, Result))
1428   Записывает в OutValue значение Result.Value.AsLinearColor()
1429   Возвращает true
1431 Возвращает false
```

<a id="sym-1337425"></a>

## UMaterialInterface::GetDoubleVectorParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1434 · function

```
bool UMaterialInterface::GetDoubleVectorParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,FVector4 & OutValue) const
```

AST · строки 1434–1443

```
1436 Объявляет — FMaterialParameterMetadata Result;
1437 Если (GetParameterDefaultValue(EMaterialParameterType::DoubleVector, ParameterInfo, Result))
1439   Записывает в OutValue значение Result.Value.AsVector4d()
1440   Возвращает true
1442 Возвращает false
```

<a id="sym-1337426"></a>

## UMaterialInterface::GetTextureParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1445 · function

```
bool UMaterialInterface::GetTextureParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTexture * & OutValue) const
```

AST · строки 1445–1454

```
1447 Объявляет — FMaterialParameterMetadata Result;
1448 Если (GetParameterDefaultValue(EMaterialParameterType::Texture, ParameterInfo, Result))
1450   Записывает в OutValue значение Result.Value.Texture
1451   Возвращает true
1453 Возвращает false
```

<a id="sym-1337427"></a>

## UMaterialInterface::GetTextureCollectionParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1456 · function

```
bool UMaterialInterface::GetTextureCollectionParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTextureCollection * & OutValue) const
```

AST · строки 1456–1465

```
1458 Объявляет — FMaterialParameterMetadata Result;
1459 Если (GetParameterDefaultValue(EMaterialParameterType::TextureCollection, ParameterInfo, Result))
1461   Записывает в OutValue значение Result.Value.TextureCollection
1462   Возвращает true
1464 Возвращает false
```

<a id="sym-1337428"></a>

## UMaterialInterface::GetParameterCollectionParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1467 · function

```
bool UMaterialInterface::GetParameterCollectionParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class UMaterialParameterCollection * & OutValue) const
```

AST · строки 1467–1476

```
1469 Объявляет — FMaterialParameterMetadata Result;
1470 Если (GetParameterDefaultValue(EMaterialParameterType::ParameterCollection, ParameterInfo, Result))
1472   Записывает в OutValue значение Result.Value.ParameterCollection
1473   Возвращает true
1475 Возвращает false
```

<a id="sym-1337429"></a>

## UMaterialInterface::GetRuntimeVirtualTextureParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1478 · function

```
bool UMaterialInterface::GetRuntimeVirtualTextureParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class URuntimeVirtualTexture * & OutValue) const
```

AST · строки 1478–1487

```
1480 Объявляет — FMaterialParameterMetadata Result;
1481 Если (GetParameterDefaultValue(EMaterialParameterType::RuntimeVirtualTexture, ParameterInfo, Result))
1483   Записывает в OutValue значение Result.Value.RuntimeVirtualTexture
1484   Возвращает true
1486 Возвращает false
```

<a id="sym-1337430"></a>

## UMaterialInterface::GetSparseVolumeTextureParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1489 · function

```
bool UMaterialInterface::GetSparseVolumeTextureParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class USparseVolumeTexture * & OutValue) const
```

AST · строки 1489–1498

```
1491 Объявляет — FMaterialParameterMetadata Result;
1492 Если (GetParameterDefaultValue(EMaterialParameterType::SparseVolumeTexture, ParameterInfo, Result))
1494   Записывает в OutValue значение Result.Value.SparseVolumeTexture
1495   Возвращает true
1497 Возвращает false
```

<a id="sym-1337431"></a>

## UMaterialInterface::GetFontParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1500 · function

```
bool UMaterialInterface::GetFontParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class UFont * & OutFontValue,int32 & OutFontPage) const
```

AST · строки 1500–1510

```
1502 Объявляет — FMaterialParameterMetadata Result;
1503 Если (GetParameterDefaultValue(EMaterialParameterType::Font, ParameterInfo, Result))
1505   Записывает в OutFontValue значение Result.Value.Font.Value
1506   Записывает в OutFontPage значение Result.Value.Font.Page
1507   Возвращает true
1509 Возвращает false
```

<a id="sym-1337432"></a>

## UMaterialInterface::GetStaticSwitchParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1513 · function

```
bool UMaterialInterface::GetStaticSwitchParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue,FGuid & OutExpressionGuid) const
```

AST · строки 1513–1523

```
1515 Объявляет — FMaterialParameterMetadata Result;
1516 Если (GetParameterDefaultValue(EMaterialParameterType::StaticSwitch, ParameterInfo, Result))
1518   Записывает в OutExpressionGuid значение Result.ExpressionGuid
1519   Записывает в OutValue значение Result.Value.AsStaticSwitch()
1520   Возвращает true
1522 Возвращает false
```

<a id="sym-1337433"></a>

## UMaterialInterface::GetStaticComponentMaskParameterDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1525 · function

```
bool UMaterialInterface::GetStaticComponentMaskParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutR,bool & OutG,bool & OutB,bool & OutA,FGuid & OutExpressionGuid) const
```

AST · строки 1525–1538

```
1527 Объявляет — FMaterialParameterMetadata Result;
1528 Если (GetParameterDefaultValue(EMaterialParameterType::StaticComponentMask, ParameterInfo, Result))
1530   Записывает в OutExpressionGuid значение Result.ExpressionGuid
1531   Записывает в OutR значение Result.Value.Bool[0]
1532   Записывает в OutG значение Result.Value.Bool[1]
1533   Записывает в OutB значение Result.Value.Bool[2]
1534   Записывает в OutA значение Result.Value.Bool[3]
1535   Возвращает true
1537 Возвращает false
```

<a id="sym-1337434"></a>

## UMaterialInterface::GetAllParametersOfType

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1542 · function

```
void UMaterialInterface::GetAllParametersOfType(EMaterialParameterType Type,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters) const
```

AST · строки 1542–1546

```
1544 Вызывает OutParameters.Reset()
1545 Вызывает GetCachedExpressionData().GetAllParametersOfType(Type, OutParameters)
```

<a id="sym-1337435"></a>

## UMaterialInterface::GetAllParameterInfoOfType

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1548 · function

```
void UMaterialInterface::GetAllParameterInfoOfType(EMaterialParameterType Type,TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

AST · строки 1548–1553

```
1550 Вызывает OutParameterInfo.Reset()
1551 Вызывает OutParameterIds.Reset()
1552 Вызывает GetCachedExpressionData().GetAllParameterInfoOfType(Type, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337436"></a>

## UMaterialInterface::GetAllScalarParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1555 · function

```
void UMaterialInterface::GetAllScalarParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::Scalar, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1555–1558

```
1557 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::Scalar, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337437"></a>

## UMaterialInterface::GetAllVectorParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1560 · function

```
void UMaterialInterface::GetAllVectorParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::Vector, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1560–1563

```
1562 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::Vector, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337438"></a>

## UMaterialInterface::GetAllDoubleVectorParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1565 · function

```
void UMaterialInterface::GetAllDoubleVectorParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::DoubleVector, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1565–1568

```
1567 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::DoubleVector, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337439"></a>

## UMaterialInterface::GetAllTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1570 · function

```
void UMaterialInterface::GetAllTextureParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::Texture, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1570–1573

```
1572 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::Texture, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337440"></a>

## UMaterialInterface::GetAllTextureCollectionParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1575 · function

```
void UMaterialInterface::GetAllTextureCollectionParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::TextureCollection, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1575–1578

```
1577 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::TextureCollection, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337441"></a>

## UMaterialInterface::GetAllParameterCollectionParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1580 · function

```
void UMaterialInterface::GetAllParameterCollectionParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::ParameterCollection, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1580–1583

```
1582 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::ParameterCollection, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337442"></a>

## UMaterialInterface::GetAllRuntimeVirtualTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1585 · function

```
void UMaterialInterface::GetAllRuntimeVirtualTextureParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::RuntimeVirtualTexture, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1585–1588

```
1587 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::RuntimeVirtualTexture, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337443"></a>

## UMaterialInterface::GetAllSparseVolumeTextureParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1590 · function

```
void UMaterialInterface::GetAllSparseVolumeTextureParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::SparseVolumeTexture, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1590–1593

```
1592 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::SparseVolumeTexture, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337444"></a>

## UMaterialInterface::GetAllFontParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1595 · function

```
void UMaterialInterface::GetAllFontParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::Font, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1595–1598

```
1597 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::Font, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337445"></a>

## UMaterialInterface::GetAllStaticSwitchParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1601 · function

```
void UMaterialInterface::GetAllStaticSwitchParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::StaticSwitch, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1601–1604

```
1603 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::StaticSwitch, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337446"></a>

## UMaterialInterface::GetAllStaticComponentMaskParameterInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1606 · function

```
void UMaterialInterface::GetAllStaticComponentMaskParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

Передаёт управление GetAllParameterInfoOfType с аргументами EMaterialParameterType::StaticComponentMask, OutParameterInfo, OutParameterIds. Сам вызов записан как отдельная инструкция.

AST · строки 1606–1609

```
1608 Вызывает GetAllParameterInfoOfType(EMaterialParameterType::StaticComponentMask, OutParameterInfo, OutParameterIds)
```

<a id="sym-1337447"></a>

## UMaterialInterface::GetRefractionSettings

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1612 · function

```
bool UMaterialInterface::GetRefractionSettings(float & OutBiasValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1612–1615

```
1614 Возвращает false
```

<a id="sym-1337448"></a>

## UMaterialInterface::GetUserSceneTextureOverride

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1617 · function

```
bool UMaterialInterface::GetUserSceneTextureOverride(FName & InOutName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1617–1620

```
1619 Возвращает false
```

<a id="sym-1337449"></a>

## UMaterialInterface::GetUserSceneTextureOutput

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1622 · function

```
FName UMaterialInterface::GetUserSceneTextureOutput(const UMaterial * Base) const
```

AST · строки 1622–1639

```
1624 Объявляет — FName Result = NAME_None;
1627 Если (Base->BlendableLocation != BL_ReplacingTonemapper)
1631   Если (!GetUserSceneTextureOverride(Result) && Base)
1634     Записывает в Result значение FName(Base->UserSceneTexture)
1637 Возвращает Result
```

<a id="sym-1337450"></a>

## UMaterialInterface::GetBlendableLocation

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1642 · function

```
EBlendableLocation UMaterialInterface::GetBlendableLocation(const UMaterial * Base) const
```

AST · строки 1642–1646

```
1644 Вызывает check(Base)
1645 Возвращает Base->BlendableLocation
```

<a id="sym-1337451"></a>

## UMaterialInterface::GetBlendablePriority

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1647 · function

```
int32 UMaterialInterface::GetBlendablePriority(const UMaterial * Base) const
```

AST · строки 1647–1651

```
1649 Вызывает check(Base)
1650 Возвращает Base->BlendablePriority
```

<a id="sym-1337452"></a>

## UMaterialInterface::GetParameterDesc

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1655 · function

```
bool UMaterialInterface::GetParameterDesc(const FHashedMaterialParameterInfo & ParameterInfo,FString & OutDesc) const
```

AST · строки 1655–1667

```
1657 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialParameterTypes; ++TypeIndex)
1659   Объявляет — FMaterialParameterMetadata Meta;
1660   Если (GetParameterValue((EMaterialParameterType)TypeIndex, ParameterInfo, Meta, EMaterialGetParameterValueFlags::CheckNonOverrides))
1662     Записывает в OutDesc значение Meta.Description
1663     Возвращает true
1666 Возвращает false
```

<a id="sym-1337453"></a>

## UMaterialInterface::GetGroupName

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1669 · function

```
bool UMaterialInterface::GetGroupName(const FHashedMaterialParameterInfo & ParameterInfo,FName & OutDesc) const
```

AST · строки 1669–1681

```
1671 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialParameterTypes; ++TypeIndex)
1673   Объявляет — FMaterialParameterMetadata Meta;
1674   Если (GetParameterValue((EMaterialParameterType)TypeIndex, ParameterInfo, Meta, EMaterialGetParameterValueFlags::CheckNonOverrides))
1676     Записывает в OutDesc значение Meta.Group
1677     Возвращает true
1680 Возвращает false
```

<a id="sym-1337454"></a>

## UMaterialInterface::GetParameterSortPriority

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1683 · function

```
bool UMaterialInterface::GetParameterSortPriority(const FHashedMaterialParameterInfo & ParameterInfo,int32 & OutSortPriority) const
```

AST · строки 1683–1695

```
1685 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialParameterTypes; ++TypeIndex)
1687   Объявляет — FMaterialParameterMetadata Meta;
1688   Если (GetParameterValue((EMaterialParameterType)TypeIndex, ParameterInfo, Meta, EMaterialGetParameterValueFlags::CheckNonOverrides))
1690     Записывает в OutSortPriority значение Meta.SortPriority
1691     Возвращает true
1694 Возвращает false
```

<a id="sym-1337455"></a>

## UMaterialInterface::GetBaseMaterial

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1698 · function

```
UMaterial * UMaterialInterface::GetBaseMaterial()
```

Возвращает результат GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1698–1701

```
1700 Возвращает GetMaterial()
```

<a id="sym-1337456"></a>

## UMaterialInterface::OnAssignedAsOverride

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1703 · function

```
void UMaterialInterface::OnAssignedAsOverride(const UObject * Owner)
```

AST · строки 1703–1706

```
1704 Пустое тело функции.
```

<a id="sym-1337457"></a>

## UMaterialInterface::OnRemovedAsOverride

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1708 · function

```
void UMaterialInterface::OnRemovedAsOverride(const UObject * Owner)
```

AST · строки 1708–1711

```
1709 Пустое тело функции.
```

<a id="sym-1337458"></a>

## DoesMaterialUseTexture

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1713 · function

```
bool DoesMaterialUseTexture(const UMaterialInterface * Material,const UTexture * CheckTexture)
```

AST · строки 1713–1731

```
1716 Если (FPlatformProperties::IsServerOnly())
1718   Возвращает false
1721 Объявляет — TArray<UTexture*> Textures;
1722 Вызывает Material->GetUsedTextures(Textures)
1723 Цикл — for (int32 i = 0; i < Textures.Num(); i++)
1725   Если (Textures[i] == CheckTexture)
1727     Возвращает true
1730 Возвращает false
```

<a id="sym-1337459"></a>

## UMaterialInterface::GetOpacityMaskClipValue

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1733 · function

```
float UMaterialInterface::GetOpacityMaskClipValue() const
```

AST · строки 1733–1736

```
1735 Возвращает 0.0f
```

<a id="sym-1337460"></a>

## UMaterialInterface::GetBlendMode

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1738 · function

```
EBlendMode UMaterialInterface::GetBlendMode() const
```

AST · строки 1738–1741

```
1740 Возвращает BLEND_Opaque
```

<a id="sym-1337461"></a>

## UMaterialInterface::IsTwoSided

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1743 · function

```
bool UMaterialInterface::IsTwoSided() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1743–1746

```
1745 Возвращает false
```

<a id="sym-1337462"></a>

## UMaterialInterface::IsThinSurface

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1748 · function

```
bool UMaterialInterface::IsThinSurface() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1748–1751

```
1750 Возвращает false
```

<a id="sym-1337463"></a>

## UMaterialInterface::IsDitheredLODTransition

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1753 · function

```
bool UMaterialInterface::IsDitheredLODTransition() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1753–1756

```
1755 Возвращает false
```

<a id="sym-1337464"></a>

## UMaterialInterface::IsTranslucencyWritingCustomDepth

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1758 · function

```
bool UMaterialInterface::IsTranslucencyWritingCustomDepth() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1758–1761

```
1760 Возвращает false
```

<a id="sym-1337465"></a>

## UMaterialInterface::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1763 · function

```
bool UMaterialInterface::IsTranslucencyWritingVelocity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1763–1766

```
1765 Возвращает false
```

<a id="sym-1337466"></a>

## UMaterialInterface::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1768 · function

```
bool UMaterialInterface::IsTranslucencyVelocityFromDepth() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1768–1771

```
1770 Возвращает false
```

<a id="sym-1337467"></a>

## UMaterialInterface::IsTranslucencyWritingFrontLayerTransparency

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1773 · function

```
bool UMaterialInterface::IsTranslucencyWritingFrontLayerTransparency() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1773–1776

```
1775 Возвращает false
```

<a id="sym-1337468"></a>

## UMaterialInterface::IsMasked

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1778 · function

```
bool UMaterialInterface::IsMasked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1778–1781

```
1780 Возвращает false
```

<a id="sym-1337469"></a>

## UMaterialInterface::GetDisplacementScaling

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1783 · function

```
FDisplacementScaling UMaterialInterface::GetDisplacementScaling() const
```

Возвращает результат FDisplacementScaling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1783–1786

```
1785 Возвращает FDisplacementScaling()
```

<a id="sym-1337470"></a>

## UMaterialInterface::IsDisplacementFadeEnabled

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1788 · function

```
bool UMaterialInterface::IsDisplacementFadeEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1788–1791

```
1790 Возвращает false
```

<a id="sym-1337471"></a>

## UMaterialInterface::GetDisplacementFadeRange

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1793 · function

```
FDisplacementFadeRange UMaterialInterface::GetDisplacementFadeRange() const
```

Возвращает результат FDisplacementFadeRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1793–1796

```
1795 Возвращает FDisplacementFadeRange()
```

<a id="sym-1337472"></a>

## UMaterialInterface::GetMaxWorldPositionOffsetDisplacement

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1798 · function

```
float UMaterialInterface::GetMaxWorldPositionOffsetDisplacement() const
```

AST · строки 1798–1801

```
1800 Возвращает 0.0f
```

<a id="sym-1337473"></a>

## UMaterialInterface::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1803 · function

```
bool UMaterialInterface::ShouldAlwaysEvaluateWorldPositionOffset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1803–1806

```
1805 Возвращает false
```

<a id="sym-1337474"></a>

## UMaterialInterface::HasPixelAnimation

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1808 · function

```
bool UMaterialInterface::HasPixelAnimation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1808–1811

```
1810 Возвращает false
```

<a id="sym-1337475"></a>

## UMaterialInterface::IsDeferredDecal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1813 · function

```
bool UMaterialInterface::IsDeferredDecal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1813–1816

```
1815 Возвращает false
```

<a id="sym-1337476"></a>

## UMaterialInterface::IsUIMaterial

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1818 · function

```
bool UMaterialInterface::IsUIMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1818–1821

```
1820 Возвращает false
```

<a id="sym-1337477"></a>

## UMaterialInterface::IsPostProcessMaterial

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1823 · function

```
bool UMaterialInterface::IsPostProcessMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1823–1826

```
1825 Возвращает false
```

<a id="sym-1337478"></a>

## UMaterialInterface::IsLightFunctionMaterial

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1828 · function

```
bool UMaterialInterface::IsLightFunctionMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1828–1831

```
1830 Возвращает false
```

<a id="sym-1337479"></a>

## UMaterialInterface::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1833 · function

```
bool UMaterialInterface::GetCastDynamicShadowAsMasked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1833–1836

```
1835 Возвращает false
```

<a id="sym-1337480"></a>

## UMaterialInterface::HasVertexInterpolator

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1838 · function

```
bool UMaterialInterface::HasVertexInterpolator() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1838–1841

```
1840 Возвращает false
```

<a id="sym-1337481"></a>

## UMaterialInterface::HasCustomizedUVs

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1843 · function

```
bool UMaterialInterface::HasCustomizedUVs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1843–1846

```
1845 Возвращает false
```

<a id="sym-1337482"></a>

## UMaterialInterface::WritesToRuntimeVirtualTexture

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1848 · function

```
bool UMaterialInterface::WritesToRuntimeVirtualTexture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1848–1851

```
1850 Возвращает false
```

<a id="sym-1337483"></a>

## UMaterialInterface::HasMeshPaintTexture

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1853 · function

```
bool UMaterialInterface::HasMeshPaintTexture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1853–1856

```
1855 Возвращает false
```

<a id="sym-1337484"></a>

## UMaterialInterface::HasCustomPrimitiveData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1858 · function

```
bool UMaterialInterface::HasCustomPrimitiveData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1858–1861

```
1860 Возвращает false
```

<a id="sym-1337485"></a>

## UMaterialInterface::GetShadingModels

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1863 · function

```
FMaterialShadingModelField UMaterialInterface::GetShadingModels() const
```

AST · строки 1863–1866

```
1865 Возвращает MSM_DefaultLit
```

<a id="sym-1337486"></a>

## UMaterialInterface::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1868 · function

```
bool UMaterialInterface::IsShadingModelFromMaterialExpression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1868–1871

```
1870 Возвращает false
```

<a id="sym-1337487"></a>

## UMaterialInterface::GetSubsurfaceProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1873 · function

```
USubsurfaceProfile * UMaterialInterface::GetSubsurfaceProfile_Internal() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1873–1876

```
1875 Возвращает nullptr
```

<a id="sym-1337488"></a>

## UMaterialInterface::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1878 · function

```
USubsurfaceProfile * UMaterialInterface::GetSubsurfaceProfileRoot_Internal() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1878–1881

```
1880 Возвращает nullptr
```

<a id="sym-1337489"></a>

## UMaterialInterface::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1883 · function

```
USubsurfaceProfile * UMaterialInterface::GetSubsurfaceProfileRoot_Internal(uint32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1883–1886

```
1885 Возвращает nullptr
```

<a id="sym-1337490"></a>

## UMaterialInterface::GetSubsurfaceProfileOverride_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1888 · function

```
USubsurfaceProfile * UMaterialInterface::GetSubsurfaceProfileOverride_Internal() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1888–1891

```
1890 Возвращает nullptr
```

<a id="sym-1337491"></a>

## UMaterialInterface::GetSpecularProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1893 · function

```
USpecularProfile * UMaterialInterface::GetSpecularProfile_Internal(uint32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1893–1896

```
1895 Возвращает nullptr
```

<a id="sym-1337492"></a>

## UMaterialInterface::GetSpecularProfileOverride_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1898 · function

```
USpecularProfile * UMaterialInterface::GetSpecularProfileOverride_Internal() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1898–1901

```
1900 Возвращает nullptr
```

<a id="sym-1337493"></a>

## UMaterialInterface::GetToonProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1903 · function

```
UToonProfile * UMaterialInterface::GetToonProfile_Internal(uint32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1903–1906

```
1905 Возвращает nullptr
```

<a id="sym-1337494"></a>

## UMaterialInterface::GetToonProfileOverride_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1908 · function

```
UToonProfile * UMaterialInterface::GetToonProfileOverride_Internal() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1908–1911

```
1910 Возвращает nullptr
```

<a id="sym-1337495"></a>

## UMaterialInterface::GetNeuralProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1913 · function

```
UNeuralProfile * UMaterialInterface::GetNeuralProfile_Internal() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1913–1916

```
1915 Возвращает nullptr
```

<a id="sym-1337496"></a>

## UMaterialInterface::NumSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1918 · function

```
uint32 UMaterialInterface::NumSubsurfaceProfileRoot_Internal() const
```

AST · строки 1918–1921

```
1920 Возвращает 0u
```

<a id="sym-1337497"></a>

## UMaterialInterface::NumSpecularProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1923 · function

```
uint32 UMaterialInterface::NumSpecularProfile_Internal() const
```

AST · строки 1923–1926

```
1925 Возвращает 0u
```

<a id="sym-1337498"></a>

## UMaterialInterface::NumToonProfile_Internal

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1928 · function

```
uint32 UMaterialInterface::NumToonProfile_Internal() const
```

AST · строки 1928–1931

```
1930 Возвращает 0u
```

<a id="sym-1337499"></a>

## UMaterialInterface::CastsRayTracedShadows

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1933 · function

```
bool UMaterialInterface::CastsRayTracedShadows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1933–1936

```
1935 Возвращает true
```

<a id="sym-1337500"></a>

## UMaterialInterface::IsTessellationEnabled

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1938 · function

```
bool UMaterialInterface::IsTessellationEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1938–1941

```
1940 Возвращает false
```

<a id="sym-1337501"></a>

## UMaterialInterface::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1943 · function

```
bool UMaterialInterface::HasSubstrateRoughnessTracking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1943–1946

```
1945 Возвращает true
```

<a id="sym-1337502"></a>

## UMaterialInterface::IsCompatibleWithLumenCardSharing

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1948 · function

```
bool UMaterialInterface::IsCompatibleWithLumenCardSharing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1948–1951

```
1950 Возвращает false
```

<a id="sym-1337503"></a>

## UMaterialInterface::SetFeatureLevelToCompile

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1953 · function

```
void UMaterialInterface::SetFeatureLevelToCompile(ERHIFeatureLevel::Type FeatureLevel,bool bShouldCompile)
```

AST · строки 1953–1964

```
1955 Объявляет — uint32 FeatureLevelBit = (1 << FeatureLevel);
1956 Если (bShouldCompile)
1958   Обновляет FeatureLevelsToForceCompile операцией |= с FeatureLevelBit
1960 Иначе
1962   Обновляет FeatureLevelsToForceCompile операцией &= с (~FeatureLevelBit)
```

<a id="sym-1337504"></a>

## UMaterialInterface::SetGlobalRequiredFeatureLevel

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1968 · function

```
void UMaterialInterface::SetGlobalRequiredFeatureLevel(ERHIFeatureLevel::Type FeatureLevel,bool bShouldCompile)
```

AST · строки 1968–1979

```
1970 Объявляет — uint32 FeatureLevelBit = (1 << FeatureLevel);
1971 Если (bShouldCompile)
1973   Обновляет FeatureLevelsForAllMaterials операцией |= с FeatureLevelBit
1975 Иначе
1977   Обновляет FeatureLevelsForAllMaterials операцией &= с (~FeatureLevelBit)
```

<a id="sym-1337505"></a>

## UMaterialInterface::GetFeatureLevelsToCompileForRendering

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1982 · function

```
uint32 UMaterialInterface::GetFeatureLevelsToCompileForRendering() const
```

AST · строки 1982–1985

```
1984 Возвращает FeatureLevelsToForceCompile | GetFeatureLevelsToCompileForAllMaterials()
```

<a id="sym-1337506"></a>

## UMaterialInterface::UpdateMaterialRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 1988 · function

```
void UMaterialInterface::UpdateMaterialRenderProxy(FMaterialRenderProxy & Proxy)
```

AST · строки 1988–2223

```
1991 Вызывает check(&Proxy)
1993 Объявляет — FMaterialShadingModelField MaterialShadingModels = GetShadingModels();
1997 Если (UseSubsurfaceProfile(MaterialShadingModels) && !Substrate::IsSubstrateEnabled())
1999   Объявляет — USubsurfaceProfile* LocalSubsurfaceProfile = GetSubsurfaceProfile_Internal();
2001   Объявляет — FSubsurfaceProfileStruct Settings;
2002   Если (LocalSubsurfaceProfile)
2004     Записывает в Settings значение LocalSubsurfaceProfile->Settings
2007   Объявляет — FMaterialRenderProxy* InProxy = &Proxy;
2008   Вызывает ENQUEUE_RENDER_COMMAND(UpdateMaterialRenderProxySubsurface)( [Settings, LocalSubsurfaceProfile, InProxy](FRHICommandListImmediate& RHICmdList) { if (LocalSubsurfaceProfile) { const uint32 AllocationId = GSubsurfaceProfileTextureObject.AddOrUpdateProfile(Settings, LocalSubsurfaceProfile); check(AllocationId >= 0 && AllocationId < MAX_SUBSURFACE_PROFILE_COUNT); } InProxy->SetSubsurfaceProfileRT(LocalSubsurfaceProfile/*, ParameterName */); // how to have a unique identifier? })
2020 Объявляет — UMaterial* Material = GetMaterial();
2021 Если (Material && Material->IsPostProcessMaterial())
2023   Операция — struct FEntry { UNeuralProfile* Profile = nullptr; FNeuralProfileStruct Setting; FGuid Guid; }
2030   Объявляет — UNeuralProfile* LocalNeuralProfile = GetNeuralProfile_Internal();
2032   Если (LocalNeuralProfile)
2034     Объявляет — FEntry Entry;
2035     Записывает в Entry.Profile значение LocalNeuralProfile
2036     Записывает в Entry.Setting значение LocalNeuralProfile->Settings
2037     Записывает в Entry.Guid значение LocalNeuralProfile->Guid
2039     Объявляет — FMaterialRenderProxy* InProxy = &Proxy;
2040     Вызывает ENQUEUE_RENDER_COMMAND(UpdateMaterialRenderProxyNNEModelData)( [LocalNeuralProfile, InProxy, Entry, Material](FRHICommandListImmediate& RHICmdList) { const uint32 AllocationId = NeuralProfile::AddOrUpdateProfile(Entry.Profile, Entry.Guid, Entry.Setting); check(AllocationId >= 0 && AllocationId < MAX_NEURAL_PROFILE_COUNT); Material->NeuralProfileId = AllocationId; InProxy->SetNeuralProfileRT(LocalNeuralProfile); })
2054 Если (Substrate::IsSubstrateEnabled())
2056   Объявляет — FMaterialRenderProxy* InProxy = &Proxy;
2060   Операция — struct FEntry { USpecularProfile* Profile = nullptr; FSpecularProfileStruct Settings; const FTextureReference* Texture = nullptr; FGuid Guid; }
2067   Объявляет — TArray<FEntry> Entries;
2068   Цикл — for (int32 It = 0, Count = NumSpecularProfile_Internal(); It<Count; ++It)
2070     Объявляет — FEntry& Entry = Entries.AddDefaulted_GetRef();
2071     Записывает в Entry.Profile значение GetSpecularProfile_Internal(It)
2072     Если (Entry.Profile)
2074       Записывает в Entry.Settings значение Entry.Profile->Settings
2075       Записывает в Entry.Guid значение Entry.Profile->Guid
2076       Если (!Entry.Settings.IsProcedural())
2078         Записывает в Entry.Texture значение &Entry.Profile->Settings.Texture->TextureReference
2083   Объявляет — USpecularProfile* SpecularProfileOverride = GetSpecularProfileOverride_Internal();
2084   Если (Entries.Num() > 0 || SpecularProfileOverride)
2086     Вызывает ENQUEUE_RENDER_COMMAND(UpdateMaterialRenderProxySpecular)( [InProxy, Entries, SpecularProfileOverride](FRHICommandListImmediate& RHICmdList) { for (const FEntry& Entry : Entries) { if (Entry.Profile) { const uint32 AllocationId = SpecularProfile::AddOrUpdateProfile(Entry.Profile, Entry.Guid, Entry.Settings, Entry.Texture); check(AllocationId >= 0 && AllocationId < MAX_SPECULAR_PROFILE_COUNT); } InProxy->AddSpecularProfileRT(Entry.Profile); } if (SpecularProfileOverride) { const FTextureReference* SPOverrideTexture = nullptr; if (!SpecularProfileOverride->Settings.IsProcedural() && SpecularProfileOverride->Settings.Texture) { SPOverrideTexture = &SpecularProfileOverride->Settings.Texture->TextureReference; } SpecularProfile::AddOrUpdateProfile(SpecularProfileOverride, SpecularProfileOverride->Guid, SpecularProfileOverride->Settings, SPOverrideTexture); } // Set the specular profile override using the default SpecularProfile pointer. InProxy->SetSpecularProfileOverrideRT(SpecularProfileOverride); })
2118   Операция — struct FEntry { USubsurfaceProfile* Profile = nullptr; FSubsurfaceProfileStruct Settings; }
2123   Объявляет — TArray<FEntry> Entries;
2124   Цикл — for (int32 It = 0, Count = NumSubsurfaceProfileRoot_Internal(); It < Count; ++It)
2126     Объявляет — FEntry& Entry = Entries.AddDefaulted_GetRef();
2127     Записывает в Entry.Profile значение GetSubsurfaceProfileRoot_Internal(It)
2128     Если (Entry.Profile)
2130       Записывает в Entry.Settings значение Entry.Profile->Settings
2135   Если (Entries.IsEmpty() && GetSubsurfaceProfile_Internal() != nullptr)
2137     Объявляет — FEntry& Entry = Entries.AddDefaulted_GetRef();
2138     Записывает в Entry.Profile значение GetSubsurfaceProfile_Internal()
2139     Если (Entry.Profile)
2141       Записывает в Entry.Settings значение Entry.Profile->Settings
2145   Объявляет — USubsurfaceProfile* SubsurfaceProfileOverride = GetSubsurfaceProfileOverride_Internal();
2146   Объявляет — FSubsurfaceProfileStruct SubsurfaceProfileOverrideSettings;
2147   Если (SubsurfaceProfileOverride)
2149     Записывает в SubsurfaceProfileOverrideSettings значение SubsurfaceProfileOverride->Settings
2152   Вызывает ENQUEUE_RENDER_COMMAND(UpdateMaterialRenderProxySubsurfaceProfiles)( [InProxy, Entries, SubsurfaceProfileOverride, SubsurfaceProfileOverrideSettings](FRHICommandListImmediate& RHICmdList) { InProxy->ClearSubsurfaceProfileRT(); // Clear to not add duplicates when updating from the editor. for (const FEntry& Entry : Entries) { if (Entry.Profile) { const uint32 AllocationId = GSubsurfaceProfileTextureObject.AddOrUpdateProfile(Entry.Settings, Entry.Profile); check(AllocationId >= 0 && AllocationId < MAX_SUBSURFACE_PROFILE_COUNT); } InProxy->AddSubsurfaceProfileRT(Entry.Profile); } if (SubsurfaceProfileOverride) { GSubsurfaceProfileTextureObject.AddOrUpdateProfile(SubsurfaceProfileOverrideSettings, SubsurfaceProfileOverride); } // Set the subsurface profile override using the default SubsurfaceProfile pointer. InProxy->SetSubsurfaceProfileRT(SubsurfaceProfileOverride); })
2178   Операция — struct FEntry { UToonProfile* Profile = nullptr; FToonProfileStruct Settings; FGuid Guid; }
2184   Объявляет — TArray<FEntry> Entries;
2185   Цикл — for (int32 It = 0, Count = NumToonProfile_Internal(); It < Count; ++It)
2187     Объявляет — FEntry& Entry = Entries.AddDefaulted_GetRef();
2188     Записывает в Entry.Profile значение GetToonProfile_Internal(It)
2189     Если (Entry.Profile)
2191       Записывает в Entry.Settings значение Entry.Profile->Settings
2192       Записывает в Entry.Guid значение Entry.Profile->Guid
2196   Объявляет — UToonProfile* ToonProfileOverride = GetToonProfileOverride_Internal();
2197   Если (Entries.Num() > 0 || ToonProfileOverride)
2199     Вызывает ENQUEUE_RENDER_COMMAND(UpdateMaterialRenderProxyToon)( [InProxy, Entries, ToonProfileOverride](FRHICommandListImmediate& RHICmdList) { for (const FEntry& Entry : Entries) { if (Entry.Profile) { const uint32 AllocationId = ToonProfile::AddOrUpdateProfile(Entry.Profile, Entry.Guid, Entry.Settings); check(AllocationId >= 0 && AllocationId < MAX_TOON_PROFILE_COUNT); } InProxy->AddToonProfileRT(Entry.Profile); } if (ToonProfileOverride) { ToonProfile::AddOrUpdateProfile(ToonProfileOverride, ToonProfileOverride->Guid, ToonProfileOverride->Settings); } // Set the Toon profile override using the default ToonProfile pointer. InProxy->SetToonProfileOverrideRT(ToonProfileOverride); })
```

<a id="sym-1337507"></a>

## UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890202

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2010 · function

```
UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2010–2017

```
2009 Захват лямбды — [Settings, LocalSubsurfaceProfile, InProxy]
2011 Если (LocalSubsurfaceProfile)
2013   Объявляет — const uint32 AllocationId = GSubsurfaceProfileTextureObject.AddOrUpdateProfile(Settings, LocalSubsurfaceProfile);
2014   Вызывает check(AllocationId >= 0 && AllocationId < MAX_SUBSURFACE_PROFILE_COUNT)
2016 Вызывает InProxy->SetSubsurfaceProfileRT(LocalSubsurfaceProfile/*, ParameterName */)
```

<a id="sym-1337508"></a>

## UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890302

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2042 · function

```
UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2042–2050

```
2041 Захват лямбды — [LocalNeuralProfile, InProxy, Entry, Material]
2044 Объявляет — const uint32 AllocationId = NeuralProfile::AddOrUpdateProfile(Entry.Profile, Entry.Guid, Entry.Setting);
2045 Вызывает check(AllocationId >= 0 && AllocationId < MAX_NEURAL_PROFILE_COUNT)
2047 Записывает в Material->NeuralProfileId значение AllocationId
2049 Вызывает InProxy->SetNeuralProfileRT(LocalNeuralProfile)
```

<a id="sym-1337509"></a>

## UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890402

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2088 · function

```
UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2088–2112

```
2087 Захват лямбды — [InProxy, Entries, SpecularProfileOverride]
2089 Перебор — for (const FEntry& Entry : Entries)
2091   Если (Entry.Profile)
2093     Объявляет — const uint32 AllocationId = SpecularProfile::AddOrUpdateProfile(Entry.Profile, Entry.Guid, Entry.Settings, Entry.Texture);
2094     Вызывает check(AllocationId >= 0 && AllocationId < MAX_SPECULAR_PROFILE_COUNT)
2096   Вызывает InProxy->AddSpecularProfileRT(Entry.Profile)
2099 Если (SpecularProfileOverride)
2101   Объявляет — const FTextureReference* SPOverrideTexture = nullptr;
2102   Если (!SpecularProfileOverride->Settings.IsProcedural() && SpecularProfileOverride->Settings.Texture)
2104     Записывает в SPOverrideTexture значение &SpecularProfileOverride->Settings.Texture->TextureReference
2107   Вызывает SpecularProfile::AddOrUpdateProfile(SpecularProfileOverride, SpecularProfileOverride->Guid, SpecularProfileOverride->Settings, SPOverrideTexture)
2111 Вызывает InProxy->SetSpecularProfileOverrideRT(SpecularProfileOverride)
```

<a id="sym-1337510"></a>

## UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890502

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2154 · function

```
UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2154–2173

```
2153 Захват лямбды — [InProxy, Entries, SubsurfaceProfileOverride, SubsurfaceProfileOverrideSettings]
2155 Вызывает InProxy->ClearSubsurfaceProfileRT()
2156 Перебор — for (const FEntry& Entry : Entries)
2158   Если (Entry.Profile)
2160     Объявляет — const uint32 AllocationId = GSubsurfaceProfileTextureObject.AddOrUpdateProfile(Entry.Settings, Entry.Profile);
2161     Вызывает check(AllocationId >= 0 && AllocationId < MAX_SUBSURFACE_PROFILE_COUNT)
2163   Вызывает InProxy->AddSubsurfaceProfileRT(Entry.Profile)
2166 Если (SubsurfaceProfileOverride)
2168   Вызывает GSubsurfaceProfileTextureObject.AddOrUpdateProfile(SubsurfaceProfileOverrideSettings, SubsurfaceProfileOverride)
2172 Вызывает InProxy->SetSubsurfaceProfileRT(SubsurfaceProfileOverride)
```

<a id="sym-1337511"></a>

## UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890602

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2201 · function

```
UMaterialInterface::UpdateMaterialRenderProxy::__anon64aa57890602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2201–2219

```
2200 Захват лямбды — [InProxy, Entries, ToonProfileOverride]
2202 Перебор — for (const FEntry& Entry : Entries)
2204   Если (Entry.Profile)
2206     Объявляет — const uint32 AllocationId = ToonProfile::AddOrUpdateProfile(Entry.Profile, Entry.Guid, Entry.Settings);
2207     Вызывает check(AllocationId >= 0 && AllocationId < MAX_TOON_PROFILE_COUNT)
2209   Вызывает InProxy->AddToonProfileRT(Entry.Profile)
2212 Если (ToonProfileOverride)
2214   Вызывает ToonProfile::AddOrUpdateProfile(ToonProfileOverride, ToonProfileOverride->Guid, ToonProfileOverride->Settings)
2218 Вызывает InProxy->SetToonProfileOverrideRT(ToonProfileOverride)
```

<a id="sym-1337512"></a>

## UMaterialInterface::ShouldStripUnusedDefaultTextures

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2226 · function

```
bool UMaterialInterface::ShouldStripUnusedDefaultTextures()
```

AST · строки 2226–2229

```
2228 Возвращает GShouldStripUnusedDefaultTextures
```

<a id="sym-1337513"></a>

## UMaterialInterface::GetCookedCacheMaterialResources

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2231 · function

```
TArray<const FMaterialResource *,TInlineAllocator<4>> UMaterialInterface::GetCookedCacheMaterialResources() const
```

AST · строки 2231–2248

```
2233 Объявляет — TArray<const FMaterialResource*, TInlineAllocator<4>> CookedResources;
2234 Перебор — for (const auto& KVP : CachedMaterialResourcesForCooking)
2236   Объявляет — const TArray<FMaterialResourceForCooking>& PlatformResources = KVP.Value;
2238   Перебор — for (const FMaterialResourceForCooking& ResForCooking : PlatformResources)
2240     Если (ResForCooking.Resource)
2242       Вызывает CookedResources.Add(ResForCooking.Resource)
2247 Возвращает CookedResources
```

<a id="sym-1337514"></a>

## UMaterialInterface::StripUnusedDefaultTextures

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2250 · function

```
void UMaterialInterface::StripUnusedDefaultTextures(const bool bInKeepProjectPrivateTextures)
```

AST · строки 2250–2336

```
2252 Вызывает SCOPE_CYCLE_COUNTER(STAT_MaterialInterface_StripUnusedDefaultTextures)
2254 Если (!ShouldStripUnusedDefaultTextures())
2256   Объявляет — static bool bWarnedOnce = false;
2257   Если (!bWarnedOnce)
2259     Вызывает UE_LOGF(LogMaterial, Warning, "Calling StripUnusedDefaultTextures even though ShouldStripUnusedDefaultTextures returns false.")
2260     Записывает в bWarnedOnce значение true
2263   Завершает вызов без значения
2266 Объявляет — TArray<TObjectPtr<UObject>> UsedTextures;
2267 Объявляет — const bool bValidUsedTextures = TryGetUsedTexturesInCookCache(UsedTextures);
2269 Если (!bValidUsedTextures)
2271   Если (!bInKeepProjectPrivateTextures)
2274     Вызывает ReferencedDefaultTextures.Empty()
2277   Завершает вызов без значения
2280 Цикл — for (int32 Idx = 0; Idx < ReferencedDefaultTextures.Num(); ++Idx)
2282   Объявляет — const TObjectPtr<UObject> CurrentTexture = ReferencedDefaultTextures[Idx];
2284   Если (!CurrentTexture)
2286     Переходит к следующей итерации — continue;
2290   Объявляет — const UPackage* TexturePackage = CurrentTexture->GetPackage();
2291   Объявляет — const UPackage* OwnPackage = GetPackage();
2293   Если (!TexturePackage || !OwnPackage)
2295     Переходит к следующей итерации — continue;
2298   Объявляет — const bool bUsedTexture = UsedTextures.Contains(CurrentTexture);
2299   Объявляет — bool bRemoveTexture = !bUsedTexture;
2300   Объявляет — const bool bIsPackagePrivate = TexturePackage->GetAssetAccessSpecifier() == EAssetAccessSpecifier::Private;
2302   Если (!bInKeepProjectPrivateTextures)
2305     Если (bIsPackagePrivate)
2307       Объявляет — const FName OwnMountPointName = FPackageName::GetPackageMountPoint(FNameBuilder(OwnPackage->GetFName()).ToView());
2308       Объявляет — const FName TextureMountPointName = FPackageName::GetPackageMountPoint(FNameBuilder(TexturePackage->GetFName()).ToView());
2310       Если (!OwnMountPointName.IsNone() && !TextureMountPointName.IsNone())
2312         Если (OwnMountPointName != TextureMountPointName)
2315           Записывает в bRemoveTexture значение true
2318       Иначе
2321         Записывает в bRemoveTexture значение true
2325   Иначе
2328     Обновляет bRemoveTexture операцией &= с !bIsPackagePrivate
2331   Если (bRemoveTexture)
2333     Записывает в ReferencedDefaultTextures[Idx] значение nullptr
```

<a id="sym-1337515"></a>

## FMaterialTextureInfo::IsValid

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2339 · function

```
bool FMaterialTextureInfo::IsValid(bool bCheckTextureIndex) const
```

AST · строки 2339–2348

```
2341 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2342   Если (bCheckTextureIndex && (TextureIndex < 0 || TextureIndex >= TEXSTREAM_MAX_NUM_TEXTURES_PER_MATERIAL))
2344     Возвращает false
2347 Возвращает TextureName != NAME_None && SamplingScale > UE_SMALL_NUMBER && UVChannelIndex >= 0 && UVChannelIndex < TEXSTREAM_MAX_NUM_UVCHANNELS
```

<a id="sym-1337516"></a>

## UMaterialInterface::SortTextureStreamingData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2350 · function

```
void UMaterialInterface::SortTextureStreamingData(bool bForceSort,bool bFinalSort)
```

AST · строки 2350–2412

```
2352 Ветка препроцессора — #if WITH_EDITOR
2353   Объявляет — UE::TUniqueLock Lock(TextureStreamingDataMutex);
2356   Если (!bTextureStreamingDataSorted || bForceSort)
2358     Объявляет — TSet<const UTexture*> UsedTextures;
2359     Если (bFinalSort)
2361       Объявляет — TSet<const UTexture*> UnfilteredUsedTextures;
2362       Вызывает GetReferencedTexturesAndOverrides(UnfilteredUsedTextures)
2366       Перебор — for (const UTexture* UnfilteredTexture : UnfilteredUsedTextures)
2368         Если (UnfilteredTexture && UnfilteredTexture->IsPossibleToStream() )
2370           Вызывает UsedTextures.Add(UnfilteredTexture)
2375     Цикл — for (int32 Index = 0; Index < TextureStreamingData.Num(); ++Index)
2377       Объявляет — FMaterialTextureInfo& TextureData = TextureStreamingData[Index];
2378       Объявляет — UTexture* Texture = Cast<UTexture>(TextureData.TextureReference.ResolveObject());
2382       Если (Texture && (!bFinalSort || UsedTextures.Contains(Texture)))
2384         Записывает в TextureData.TextureName значение Texture->GetFName()
2386       Иначе
2386         Если (bFinalSort)
2388           Вызывает TextureStreamingData.RemoveAtSwap(Index)
2389           Операция — --Index
2391         Иначе
2393           Записывает в TextureData.TextureName значение NAME_None
2399     Вызывает TextureStreamingData.StableSort([](const FMaterialTextureInfo& Lhs, const FMaterialTextureInfo& Rhs) { // Sort by register indices when the name are the same, as when initially added in the streaming data. if (Lhs.TextureName == Rhs.TextureName) { return Lhs.TextureIndex < Rhs.TextureIndex; } return Lhs.TextureName.LexicalLess(Rhs.TextureName); })
2409     Записывает в bTextureStreamingDataSorted значение true
```

<a id="sym-1337517"></a>

## UMaterialInterface::SortTextureStreamingData::__anon64aa57890702

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2400 · function

```
UMaterialInterface::SortTextureStreamingData::__anon64aa57890702(const FMaterialTextureInfo& Lhs, const FMaterialTextureInfo& Rhs)
```

Лямбда AST · строки 2400–2408

```
2399 Захват лямбды — []
2402 Если (Lhs.TextureName == Rhs.TextureName)
2404   Возвращает Lhs.TextureIndex < Rhs.TextureIndex
2407 Возвращает Lhs.TextureName.LexicalLess(Rhs.TextureName)
```

<a id="sym-1337518"></a>

## UMaterialInterface::FindTextureStreamingDataIndexRange

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2416 · function

```
bool UMaterialInterface::FindTextureStreamingDataIndexRange(FName TextureName,int32 & LowerIndex,int32 & HigherIndex) const
```

AST · строки 2416–2451

```
2418 Ветка препроцессора — #if WITH_EDITOR
2419   Объявляет — UE::TUniqueLock Lock(TextureStreamingDataMutex);
2422 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2426   Вызывает const_cast<UMaterialInterface*>(this)->SortTextureStreamingData(false, false)
2429 Если (CVarStreamingUseMaterialData.GetValueOnGameThread() == 0 || CVarStreamingUseNewMetrics.GetValueOnGameThread() == 0)
2431   Возвращает false
2434 Объявляет — const int32 NumTextureSteamingData = TextureStreamingData.Num();
2435 Цикл — for (int32 Index = 0; Index < NumTextureSteamingData; ++Index)
2437   Если (TextureStreamingData[Index].TextureName == TextureName)
2441     Записывает в LowerIndex значение Index
2442     Цикл с условием — while (Index + 1 < NumTextureSteamingData && TextureStreamingData[Index + 1].TextureName == TextureName)
2444       Операция — ++Index
2446     Записывает в HigherIndex значение Index
2447     Возвращает true
2450 Возвращает false
```

<a id="sym-1337519"></a>

## UMaterialInterface::SetTextureStreamingData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2453 · function

```
void UMaterialInterface::SetTextureStreamingData(const TArray<FMaterialTextureInfo> & InTextureStreamingData)
```

AST · строки 2453–2466

```
2455 Ветка препроцессора — #if WITH_EDITOR
2456   Объявляет — UE::TUniqueLock Lock(TextureStreamingDataMutex);
2459 Записывает в TextureStreamingData значение InTextureStreamingData
2460 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2461   Записывает в bTextureStreamingDataSorted значение false
2462   Записывает в TextureStreamingDataVersion значение InTextureStreamingData.Num() ? MATERIAL_TEXTURE_STREAMING_DATA_VERSION : 0
2463   Вызывает TextureStreamingDataMissingEntries.Empty()
2465 Вызывает SortTextureStreamingData(true, false)
```

<a id="sym-1337520"></a>

## FTextureSamplingInfo::GetTextureDensity

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2468 · function

```
float FTextureSamplingInfo::GetTextureDensity(const FMeshUVChannelInfo & UVChannelData) const
```

AST · строки 2468–2477

```
2470 Объявляет — float TextureDensity = 0.0f;
2471 Цикл — for (int32 Index = 0; Index < MAX_TEXCOORDS; ++Index)
2473   Объявляет — const float SamplingScale = ChannelMinSamplingScale[Index];
2474   Записывает в TextureDensity значение FMath::Max<float>(UVChannelData.LocalUVDensities[Index] / SamplingScale, TextureDensity)
2476 Возвращает FMath::IsNearlyZero(TextureDensity) ? 0.0f : TextureDensity
```

<a id="sym-1337521"></a>

## UMaterialInterface::GetTextureDensity

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2479 · function

```
float UMaterialInterface::GetTextureDensity(FName TextureName,const FMeshUVChannelInfo & UVChannelData) const
```

AST · строки 2479–2504

```
2481 Ветка препроцессора — #if WITH_EDITOR
2482   Объявляет — UE::TUniqueLock Lock(TextureStreamingDataMutex);
2485 Вызывает ensure(UVChannelData.bInitialized)
2487 Объявляет — int32 LowerIndex = INDEX_NONE;
2488 Объявляет — int32 HigherIndex = INDEX_NONE;
2489 Если (FindTextureStreamingDataIndexRange(TextureName, LowerIndex, HigherIndex))
2492   Объявляет — float MaxDensity = 0;
2493   Цикл — for (int32 Index = LowerIndex; Index <= HigherIndex; ++Index)
2495     Объявляет — const FMaterialTextureInfo& MatchingData = TextureStreamingData[Index];
2496     Вызывает ensure(MatchingData.IsValid() && MatchingData.TextureName == TextureName)
2497     Записывает в MaxDensity значение FMath::Max<float>(UVChannelData.LocalUVDensities[MatchingData.UVChannelIndex] / MatchingData.SamplingScale, MaxDensity)
2499   Возвращает MaxDensity
2503 Возвращает 0
```

<a id="sym-1337522"></a>

## UMaterialInterface::GetFeatureLevelsToCompileForAllMaterials

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2506 · function

```
uint32 UMaterialInterface::GetFeatureLevelsToCompileForAllMaterials()
```

AST · строки 2506–2509

```
2508 Возвращает FeatureLevelsForAllMaterials | (1 << GMaxRHIFeatureLevel)
```

<a id="sym-1337523"></a>

## UMaterialInterface::UseAnyStreamingTexture

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2511 · function

```
bool UMaterialInterface::UseAnyStreamingTexture() const
```

AST · строки 2511–2524

```
2513 Объявляет — TArray<UTexture*> Textures;
2514 Вызывает GetUsedTextures(Textures)
2516 Перебор — for (UTexture* Texture : Textures)
2518   Если (Texture && Texture->IsStreamable())
2520     Возвращает true
2523 Возвращает false
```

<a id="sym-1337524"></a>

## UMaterialInterface::PreSave

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2526 · function

```
void UMaterialInterface::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 2526–2550

```
2528 Вызывает Super::PreSave(ObjectSaveContext)
2529 Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
2530 Если (TargetPlatform && TargetPlatform->RequiresCookedData())
2532   Вызывает SortTextureStreamingData(true, true)
2535 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2537   Объявляет — FString EditorOnlyDataName = UE::MaterialInterface::GetEditorOnlyDataName(*GetName());
2538   Если (!ObjectSaveContext.IsProceduralSave())
2540     Вызывает SafeRenameEditorOnlyData(this, EditorOnlyDataName, true)
2544 Ветка препроцессора — #if WITH_EDITOR
2545   Если (ObjectSaveContext.IsCooking())
2547     Вызывает GShaderCompilerStats->IncrementMaterialCook()
```

<a id="sym-1337525"></a>

## UMaterialInterface::AddAssetUserData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2552 · function

```
void UMaterialInterface::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 2552–2563

```
2554 Если (InUserData != nullptr)
2556   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
2557   Если (ExistingData != nullptr)
2559     Вызывает AssetUserData.Remove(ExistingData)
2561   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1337526"></a>

## UMaterialInterface::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2565 · function

```
UAssetUserData * UMaterialInterface::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 2565–2576

```
2567 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
2569   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
2570   Если (Datum != nullptr && Datum->IsA(InUserDataClass))
2572     Возвращает Datum
2575 Возвращает nullptr
```

<a id="sym-1337527"></a>

## UMaterialInterface::RemoveUserDataOfClass

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2578 · function

```
void UMaterialInterface::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 2578–2589

```
2580 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
2582   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
2583   Если (Datum != nullptr && Datum->IsA(InUserDataClass))
2585     Вызывает AssetUserData.RemoveAt(DataIdx)
2586     Завершает вызов без значения
```

<a id="sym-1337528"></a>

## UMaterialInterface::EnsureIsComplete

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2591 · function

```
void UMaterialInterface::EnsureIsComplete()
```

AST · строки 2591–2619

```
2606 Ветка препроцессора — #if WITH_EDITOR
2607   Объявляет — uint32 FeatureLevelsToCompile = GetFeatureLevelsToCompileForRendering();
2608   Цикл с условием — while (FeatureLevelsToCompile != 0)
2610     Объявляет — const ERHIFeatureLevel::Type FeatureLevel = (ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevelsToCompile);
2611     Объявляет — FMaterialResource* MaterialResource = GetMaterialResource(GetFeatureLevelShaderPlatform_Checked(FeatureLevel));
2612     Если (MaterialResource && !MaterialResource->IsGameThreadShaderMapComplete())
2614       Вызывает MaterialResource->SubmitCompileJobs_GameThread(EShaderCompileJobPriority::ForceLocal)
2615       Вызывает MaterialResource->FinishCompilation()
```

<a id="sym-1337529"></a>

## UMaterialInterface::FilterOutPlatformShadingModels

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2621 · function

```
void UMaterialInterface::FilterOutPlatformShadingModels(const EShaderPlatform InPlatform,FMaterialShadingModelField & ShadingModels)
```

AST · строки 2621–2639

```
2623 Объявляет — const FStaticShaderPlatform Platform(InPlatform);
2624 Если (ShadingModels.CountShadingModels() > 1 && !AllowPerPixelShadingModels(Platform))
2626   Записывает в ShadingModels значение FMaterialShadingModelField(MSM_DefaultLit)
2629 Объявляет — uint32 ShadingModelsMask = GetPlatformShadingModelsMask(Platform);
2630 Если (ShadingModelsMask != 0xFFFFFFFF)
2632   Объявляет — uint16 FilteredShadingModels = (ShadingModels.GetShadingModelField() & ShadingModelsMask);
2633   Вызывает ShadingModels.SetShadingModelField(FilteredShadingModels)
2634   Если (!ShadingModels.IsValid())
2636     Записывает в ShadingModels значение FMaterialShadingModelField(MSM_DefaultLit)
```

<a id="sym-1337530"></a>

## UMaterialInterface::BuildQualityLevelRange

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2641 · function

```
FInt32Range UMaterialInterface::BuildQualityLevelRange(TOptional<EMaterialQualityLevel::Type> InQualityLevel)
```

AST · строки 2641–2658

```
2643 Объявляет — FInt32Range QualityLevelRange(0, EMaterialQualityLevel::Num - 1);
2645 Если (InQualityLevel.IsSet())
2647   Объявляет — EMaterialQualityLevel::Type QualityLevel = InQualityLevel.GetValue();
2648   Вызывает ensure(QualityLevel != EMaterialQualityLevel::Num)
2650   Если (QualityLevel == EMaterialQualityLevel::Num)
2652     Записывает в QualityLevel значение GetCurrentMaterialQualityLevelChecked()
2654   Записывает в QualityLevelRange значение FInt32Range(QualityLevel, QualityLevel)
2657 Возвращает QualityLevelRange
```

<a id="sym-1337531"></a>

## UMaterialInterface::BuildShaderPlatformRange

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2660 · function

```
FInt32Range UMaterialInterface::BuildShaderPlatformRange(TOptional<EShaderPlatform> InShaderPlatform)
```

AST · строки 2660–2681

```
2662 Ветка препроцессора — #if WITH_EDITOR
2663   Объявляет — FInt32Range ShaderPlatformRange(0, EShaderPlatform::SP_NumPlatforms - 1);
2665   Если (InShaderPlatform.IsSet())
2667     Объявляет — EShaderPlatform ShaderPlatform = InShaderPlatform.GetValue();
2668     Вызывает ensure(ShaderPlatform != EShaderPlatform::SP_NumPlatforms)
2670     Если (ShaderPlatform == EShaderPlatform::SP_NumPlatforms)
2672       Записывает в ShaderPlatform значение GetMaxShaderPlatformChecked()
2674     Записывает в ShaderPlatformRange значение FInt32Range(ShaderPlatform, ShaderPlatform)
2676   Ветка препроцессора — #else
2677     Объявляет — FInt32Range ShaderPlatformRange(GMaxRHIShaderPlatform, GMaxRHIShaderPlatform);
2680 Возвращает ShaderPlatformRange
```

<a id="sym-1337532"></a>

## UMaterialInterface::GetEditorOnlyDataClass

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2686 · function

```
const UClass * UMaterialInterface::GetEditorOnlyDataClass() const
```

Возвращает результат UMaterialInterfaceEditorOnlyData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2686–2689

```
2688 Возвращает UMaterialInterfaceEditorOnlyData::StaticClass()
```

<a id="sym-1337533"></a>

## UMaterialInterface::Rename

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2693 · function

```
bool UMaterialInterface::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 2693–2705

```
2695 Объявляет — bool bRenamed = Super::Rename(NewName, NewOuter, Flags);
2696 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2698   Если (bRenamed && NewName && EditorOnlyData)
2700     Объявляет — FString EditorOnlyDataName = UE::MaterialInterface::GetEditorOnlyDataName(NewName);
2701     Записывает в bRenamed значение SafeRenameEditorOnlyData(this, EditorOnlyDataName, false)
2704 Возвращает bRenamed
```

<a id="sym-1337534"></a>

## UMaterialInterface::IsTexturesSamplingCacheGloballyEnabled

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2718 · function

```
bool UMaterialInterface::IsTexturesSamplingCacheGloballyEnabled()
```

AST · строки 2718–2727

```
2722 Если (IsRunningCookCommandlet())
2724   Возвращает false
2726 Возвращает UE::Private::GEnableTexturesSamplingStreamingCache || FSimpleStreamableAssetManager::IsEnabled()
```

<a id="sym-1337535"></a>

## UMaterialInterface::CanCacheTexturesSamplingInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2729 · function

```
bool UMaterialInterface::CanCacheTexturesSamplingInfo() const
```

Возвращает результат IsTexturesSamplingCacheGloballyEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2729–2732

```
2731 Возвращает IsTexturesSamplingCacheGloballyEnabled()
```

<a id="sym-1337536"></a>

## UMaterialInterface::ComputeCachedTexturesSamplingInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2734 · function

```
TSharedPtr<FMaterialCachedTexturesSamplingInfo> UMaterialInterface::ComputeCachedTexturesSamplingInfo() const
```

AST · строки 2734–2789

```
2736 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialInterface::ComputeCachedTexturesSamplingInfo)
2738 Вызывает check(IsInGameThread() || IsInParallelGameThread())
2740 Объявляет — TSharedPtr<FMaterialCachedTexturesSamplingInfo> Cache = MakeShared<FMaterialCachedTexturesSamplingInfo>();
2742 Объявляет — const EShaderPlatform ShaderPlatform = GetMaxShaderPlatformChecked();
2743 Объявляет — FMaterialCachedTexturesSamplingInfo::FShaderPlatformMapping& ShaderPlatformMapping = Cache->ShaderPlatformMapping;
2748 Объявляет — TMap<const UTexture*, int32> TextureToInfoIndex;
2750 Цикл — for (EMaterialQualityLevel::Type QualityLevel = EMaterialQualityLevel::Low; QualityLevel < EMaterialQualityLevel::Num; QualityLevel = static_cast<EMaterialQualityLevel::Type>(QualityLevel + 1))
2752   Объявляет — TArray<uint16>& Mapping = ShaderPlatformMapping.QualityMapping[QualityLevel];
2753   Объявляет — TArray<UTexture*> Textures;
2754   Вызывает GetUsedTextures(Textures, QualityLevel, ShaderPlatform)
2756   Перебор — for (UTexture* Texture : Textures)
2762     Если (!Texture->RenderResourceSupportsStreaming())
2764       Переходит к следующей итерации — continue;
2767     Объявляет — int32 Index = INDEX_NONE;
2768     Если (const int32* ExistingIndex = TextureToInfoIndex.Find(Texture))
2770       Записывает в Index значение *ExistingIndex
2772     Иначе
2775       Объявляет — FTextureSamplingInfo Info{Texture};
2776       Если (!CalculateTexturesSamplingInfo(Texture, Info))
2778         Переходит к следующей итерации — continue;
2780       Записывает в Index значение Cache->TextureSamplingInfos.Add(MoveTemp(Info))
2781       Вызывает check(Index < TNumericLimits<uint16>::Max())
2782       Вызывает TextureToInfoIndex.Add(Texture, Index)
2785     Вызывает Mapping.AddUnique(Index)
2788 Возвращает Cache
```

<a id="sym-1337537"></a>

## UMaterialInterface::CacheTexturesSamplingInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2791 · function

```
void UMaterialInterface::CacheTexturesSamplingInfo()
```

AST · строки 2791–2814

```
2793 Если (!CanCacheTexturesSamplingInfo())
2795   Завершает вызов без значения
2802 Если (!(IsInGameThread() || IsInParallelGameThread()))
2804   Объявляет — UE::TWriteScopeLock<FCacheRWLock> WriteLock(CachedTexturesSamplingInfoLock);
2805   Вызывает CachedTexturesSamplingInfo.Reset()
2806   Завершает вызов без значения
2810 Объявляет — TSharedPtr<FMaterialCachedTexturesSamplingInfo> NewCache = ComputeCachedTexturesSamplingInfo();
2812 Объявляет — UE::TWriteScopeLock<FCacheRWLock> WriteLock(CachedTexturesSamplingInfoLock);
2813 Записывает в CachedTexturesSamplingInfo значение MoveTemp(NewCache)
```

<a id="sym-1337538"></a>

## UMaterialInterface::GetCachedTexturesSamplingInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2816 · function

```
TSharedPtr<const FMaterialCachedTexturesSamplingInfo> UMaterialInterface::GetCachedTexturesSamplingInfo() const
```

AST · строки 2816–2853

```
2820 Если (!CanCacheTexturesSamplingInfo())
2822   Возвращает nullptr
2827 Объявляет — UE::TReadScopeLock<FCacheRWLock> ReadLock(CachedTexturesSamplingInfoLock);
2828 Если (CachedTexturesSamplingInfo)
2830   Возвращает CachedTexturesSamplingInfo
2838 Если (!(IsInGameThread() || IsInParallelGameThread()))
2840   Возвращает nullptr
2843 Объявляет — TSharedPtr<FMaterialCachedTexturesSamplingInfo> NewCache = ComputeCachedTexturesSamplingInfo();
2847 Объявляет — UE::TWriteScopeLock<FCacheRWLock> WriteLock(CachedTexturesSamplingInfoLock);
2848 Если (!CachedTexturesSamplingInfo)
2850   Записывает в CachedTexturesSamplingInfo значение MoveTemp(NewCache)
2852 Возвращает CachedTexturesSamplingInfo
```

<a id="sym-1337539"></a>

## UMaterialInterface::CalculateTexturesSamplingInfo

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2855 · function

```
bool UMaterialInterface::CalculateTexturesSamplingInfo(UTexture * Texture,FTextureSamplingInfo & OutTextureSamplingInfo) const
```

AST · строки 2855–2886

```
2857 Записывает в OutTextureSamplingInfo значение FTextureSamplingInfo(Texture)
2858 Объявляет — int32 LowerIndex = INDEX_NONE;
2859 Объявляет — int32 UpperIndex = INDEX_NONE;
2861 Объявляет — bool bIsSampled = false;
2863 Если (FindTextureStreamingDataIndexRange(Texture->GetFName(), LowerIndex, UpperIndex))
2865   Цикл — for (int32 Index = LowerIndex; Index <= UpperIndex; ++Index)
2867     Объявляет — const FMaterialTextureInfo& Info = TextureStreamingData[Index];
2876     Если (!FMath::IsFinite(Info.SamplingScale) || Info.SamplingScale <= UE_SMALL_NUMBER)
2878       Переходит к следующей итерации — continue;
2881     Записывает в OutTextureSamplingInfo.ChannelMinSamplingScale[Info.UVChannelIndex] значение FMath::Min<float>(Info.SamplingScale, OutTextureSamplingInfo.ChannelMinSamplingScale[Info.UVChannelIndex])
2882     Записывает в bIsSampled значение true
2885 Возвращает bIsSampled
```

<a id="sym-1337540"></a>

## UMaterialInterfaceEditorOnlyData::UMaterialInterfaceEditorOnlyData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2888 · function

```
UMaterialInterfaceEditorOnlyData::UMaterialInterfaceEditorOnlyData()
```

AST · строки 2888–2890

```
2889 Пустое тело функции.
```

<a id="sym-1337541"></a>

## UMaterialInterfaceEditorOnlyData::UMaterialInterfaceEditorOnlyData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2892 · function

```
UMaterialInterfaceEditorOnlyData::UMaterialInterfaceEditorOnlyData(FVTableHelper & Helper)
```

AST · строки 2892–2895

```
2893 Инициализирует — : Super(Helper)
2894 Пустое тело функции.
```

<a id="sym-1337542"></a>

## UMaterialInterfaceEditorOnlyData::~UMaterialInterfaceEditorOnlyData

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2897 · function

```
UMaterialInterfaceEditorOnlyData::~UMaterialInterfaceEditorOnlyData()
```

AST · строки 2897–2899

```
2898 Пустое тело функции.
```

<a id="sym-1337543"></a>

## UMaterialInterfaceEditorOnlyData::Serialize

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2901 · function

```
void UMaterialInterfaceEditorOnlyData::Serialize(FArchive & Ar)
```

AST · строки 2901–2931

```
2903 Вызывает Super::Serialize(Ar)
2905 Объявляет — bool bSavedCachedExpressionData = false;
2906 Если ((Ar.IsCooking() || (FPlatformProperties::RequiresCookedData() && Ar.IsSaving() && (Ar.GetPortFlags() & PPF_Duplicate))) && (bool)CachedExpressionData)
2908   Записывает в bSavedCachedExpressionData значение true
2911 Операция — Ar << bSavedCachedExpressionData
2913 Если (bSavedCachedExpressionData)
2917   Если (CachedExpressionData == nullptr)
2919     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2920       Объявляет — UMaterialInterface* Owner = Cast<UMaterialInterface>(GetOuter());
2921       Записывает в Owner->EditorOnlyData значение this
2922       Записывает в CachedExpressionData значение Owner->CachedExpressionData->EditorOnlyData
2926   Вызывает check(CachedExpressionData)
2927   Объявляет — UScriptStruct* Struct = FMaterialCachedExpressionEditorOnlyData::StaticStruct();
2928   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)CachedExpressionData.Get(), Struct, nullptr)
2929   Записывает в bLoadedCachedExpressionData значение true
```

<a id="sym-1337544"></a>

## UMaterialInterface::SetMarkTextureAsEditorStreamingPool

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2934 · function

```
void UMaterialInterface::SetMarkTextureAsEditorStreamingPool(bool bInMarkAsEditorStreamingPool)
```

AST · строки 2934–2943

```
2936 Объявляет — TArray<UTexture*> Textures;
2937 Вызывает GetUsedTextures(Textures)
2939 Перебор — for (UTexture* Texture : Textures)
2941   Записывает в Texture->bMarkAsEditorStreamingPool значение bInMarkAsEditorStreamingPool
```

<a id="sym-1337545"></a>

## UMaterialInterface::GetUsageName

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2946 · function

```
FString UMaterialInterface::GetUsageName(EMaterialUsage Usage)
```

AST · строки 2946–2982

```
2948 Объявляет — FString UsageName;
2949 Выбор ветви — switch (Usage)
2951   Ветка MATUSAGE_SkeletalMesh
2951     Записывает в UsageName значение TEXT("SkeletalMesh")
2951     Выходит из ближайшего цикла или switch — break;
2952   Ветка MATUSAGE_ParticleSprites
2952     Записывает в UsageName значение TEXT("ParticleSprites")
2952     Выходит из ближайшего цикла или switch — break;
2953   Ветка MATUSAGE_BeamTrails
2953     Записывает в UsageName значение TEXT("BeamTrails")
2953     Выходит из ближайшего цикла или switch — break;
2954   Ветка MATUSAGE_MeshParticles
2954     Записывает в UsageName значение TEXT("MeshParticles")
2954     Выходит из ближайшего цикла или switch — break;
2955   Ветка MATUSAGE_NiagaraSprites
2955     Записывает в UsageName значение TEXT("NiagaraSprites")
2955     Выходит из ближайшего цикла или switch — break;
2956   Ветка MATUSAGE_NiagaraRibbons
2956     Записывает в UsageName значение TEXT("NiagaraRibbons")
2956     Выходит из ближайшего цикла или switch — break;
2957   Ветка MATUSAGE_NiagaraMeshParticles
2957     Записывает в UsageName значение TEXT("NiagaraMeshParticles")
2957     Выходит из ближайшего цикла или switch — break;
2958   Ветка MATUSAGE_StaticLighting
2958     Записывает в UsageName значение TEXT("StaticLighting")
2958     Выходит из ближайшего цикла или switch — break;
2959   Ветка MATUSAGE_MorphTargets
2959     Записывает в UsageName значение TEXT("MorphTargets")
2959     Выходит из ближайшего цикла или switch — break;
2960   Ветка MATUSAGE_SplineMesh
2960     Записывает в UsageName значение TEXT("SplineMeshes")
2960     Выходит из ближайшего цикла или switch — break;
2961   Ветка MATUSAGE_InstancedStaticMeshes
2961     Записывает в UsageName значение TEXT("InstancedStaticMeshes")
2961     Выходит из ближайшего цикла или switch — break;
2962   Ветка MATUSAGE_GeometryCollections
2962     Записывает в UsageName значение TEXT("GeometryCollections")
2962     Выходит из ближайшего цикла или switch — break;
2963   Ветка MATUSAGE_Clothing
2963     Записывает в UsageName значение TEXT("Clothing")
2963     Выходит из ближайшего цикла или switch — break;
2964   Ветка MATUSAGE_GeometryCache
2964     Записывает в UsageName значение TEXT("GeometryCache")
2964     Выходит из ближайшего цикла или switch — break;
2965   Ветка MATUSAGE_Water
2965     Записывает в UsageName значение TEXT("Water")
2965     Выходит из ближайшего цикла или switch — break;
2966   Ветка MATUSAGE_HairStrands
2966     Записывает в UsageName значение TEXT("HairStrands")
2966     Выходит из ближайшего цикла или switch — break;
2967   Ветка MATUSAGE_LidarPointCloud
2967     Записывает в UsageName значение TEXT("LidarPointCloud")
2967     Выходит из ближайшего цикла или switch — break;
2968   Ветка MATUSAGE_VirtualHeightfieldMesh
2968     Записывает в UsageName значение TEXT("VirtualHeightfieldMesh")
2968     Выходит из ближайшего цикла или switch — break;
2969   Ветка MATUSAGE_Nanite
2969     Записывает в UsageName значение TEXT("Nanite")
2969     Выходит из ближайшего цикла или switch — break;
2970   Ветка MATUSAGE_Voxels
2970     Записывает в UsageName значение TEXT("Voxels")
2970     Выходит из ближайшего цикла или switch — break;
2971   Ветка MATUSAGE_Curves
2971     Записывает в UsageName значение TEXT("Curves")
2971     Выходит из ближайшего цикла или switch — break;
2972   Ветка MATUSAGE_VolumetricCloud
2972     Записывает в UsageName значение TEXT("VolumetricCloud")
2972     Выходит из ближайшего цикла или switch — break;
2973   Ветка MATUSAGE_HeterogeneousVolumes
2973     Записывает в UsageName значение TEXT("HeterogeneousVolumes")
2973     Выходит из ближайшего цикла или switch — break;
2974   Ветка MATUSAGE_StaticMesh
2974     Записывает в UsageName значение TEXT("StaticMesh")
2974     Выходит из ближайшего цикла или switch — break;
2975   Ветка MATUSAGE_EditorCompositing
2975     Записывает в UsageName значение TEXT("EditorCompositing")
2975     Выходит из ближайшего цикла или switch — break;
2976   Ветка MATUSAGE_NeuralNetworks
2976     Записывает в UsageName значение TEXT("NeuralNetworks")
2976     Выходит из ближайшего цикла или switch — break;
2977   Ветка MATUSAGE_MeshDeformer
2977     Записывает в UsageName значение TEXT("MeshDeformer")
2977     Выходит из ближайшего цикла или switch — break;
2978   Ветка MATUSAGE_InstancedSkinnedMesh
2978     Записывает в UsageName значение TEXT("InstancedSkinnedMesh")
2978     Выходит из ближайшего цикла или switch — break;
2979   Ветка default
2979     Вызывает UE_LOGF(LogMaterial, Fatal, "Unknown material usage: %u", (int32)Usage)
2980 Операция — ;
2981 Возвращает UsageName
```

<a id="sym-1337546"></a>

## UMaterialInterface::CheckMaterialUsage

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2984 · function

```
bool UMaterialInterface::CheckMaterialUsage(EMaterialUsage Usage)
```

AST · строки 2984–2988

```
2986 Вызывает check(IsInGameThread())
2987 Возвращает SetMaterialUsage(Usage)
```

<a id="sym-1337547"></a>

## UMaterialInterface::CheckMaterialUsage_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 2990 · function

```
bool UMaterialInterface::CheckMaterialUsage_Concurrent(EMaterialUsage Usage) const
```

AST · строки 2990–3043

```
2992 Объявляет — const uint32 UsageFlagBit = (1u << Usage);
2994 Объявляет — bool bUsageSetSuccessfully = false;
2995 Если (NeedsSetMaterialUsage_Concurrent(bUsageSetSuccessfully, Usage))
2997   Если (IsInGameThread())
2999     Записывает в bUsageSetSuccessfully значение const_cast<UMaterialInterface*>(this)->CheckMaterialUsage(Usage)
3001   Иначе
3003     Объявляет — const uint32 PrevCacheMissMask = std::atomic_fetch_or(&UsageFlagCacheMiss, UsageFlagBit);
3004     Если ((PrevCacheMissMask & UsageFlagBit) == 0u)
3006       Операция — struct FCallSMU { UMaterialInterface* Material; EMaterialUsage Usage; FCallSMU(UMaterialInterface* InMaterial, EMaterialUsage InUsage) : Material(InMaterial) , Usage(InUsage) { } void Task() { Material->CheckMaterialUsage(Usage); } }
3022       Вызывает UE_LOGF(LogMaterial, Log, "Had to pass SMU back to game thread. Please fix material usage flag %ls on %ls", *GetUsageName(Usage), *GetPathNameSafe(this))
3024       Объявляет — TSharedRef<FCallSMU, ESPMode::ThreadSafe> CallSMU = MakeShareable(new FCallSMU(const_cast<UMaterialInterface*>(this), Usage));
3026       Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.CheckMaterialUsage"), STAT_FSimpleDelegateGraphTask_CheckMaterialUsage, STATGROUP_TaskGraphTasks)
3030       Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(CallSMU, &FCallSMU::Task), GET_STATID(STAT_FSimpleDelegateGraphTask_CheckMaterialUsage), NULL, ENamedThreads::GameThread_Local )
3037 Иначе
3037   Если ((UsageFlagCacheMiss.load(std::memory_order_relaxed) & UsageFlagBit) != 0u)
3039     Вызывает std::atomic_fetch_and(&UsageFlagCacheMiss, ~UsageFlagBit)
3042 Возвращает bUsageSetSuccessfully
```

<a id="sym-1337548"></a>

## UMaterialInterface::CheckMaterialUsage_Concurrent::FCallSMU::FCallSMU

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 3011 · function

```
UMaterialInterface::CheckMaterialUsage_Concurrent::FCallSMU::FCallSMU(UMaterialInterface * InMaterial,EMaterialUsage InUsage)
```

AST · строки 3011–3015

```
3012 Инициализирует — : Material(InMaterial) , Usage(InUsage)
3014 Пустое тело функции.
```

<a id="sym-1337549"></a>

## UMaterialInterface::CheckMaterialUsage_Concurrent::FCallSMU::Task

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 3017 · function

```
void UMaterialInterface::CheckMaterialUsage_Concurrent::FCallSMU::Task()
```

Передаёт управление Material->CheckMaterialUsage с аргументами Usage. Сам вызов записан как отдельная инструкция.

AST · строки 3017–3020

```
3019 Вызывает Material->CheckMaterialUsage(Usage)
```

<a id="sym-1337550"></a>

## UMaterialInterface::NeedsSetMaterialUsage_Concurrent

Source/Runtime/Engine/Private/Materials/MaterialInterface.cpp, строка 3045 · function

```
bool UMaterialInterface::NeedsSetMaterialUsage_Concurrent(bool & bOutHasUsage,EMaterialUsage Usage) const
```

AST · строки 3045–3080

```
3047 Записывает в bOutHasUsage значение false
3050 Объявляет — UMaterial const* BaseMaterial = GetMaterial_Concurrent();
3051 Если (BaseMaterial == nullptr)
3053   Возвращает false
3056 Объявляет — const EMaterialDomain MaterialDomain = BaseMaterial->MaterialDomain;
3057 Если (MaterialDomain != MD_Surface && MaterialDomain != MD_DeferredDecal && MaterialDomain != MD_Volume && MaterialDomain != MD_UI)
3059   Возвращает false
3063 Если (!GetUsageByFlag(Usage) && !BaseMaterial->bUsedAsSpecialEngineMaterial)
3065   Объявляет — const uint32 UsageFlagBit = (1u << Usage);
3066   Если ((UsageFlagWarnings & UsageFlagBit) == 0)
3069     Возвращает true
3071   Иначе
3074     Возвращает false
3078 Записывает в bOutHasUsage значение true
3079 Возвращает false
```

<a id="sym-1337551"></a>

## FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext

Source/Runtime/Engine/Private/Materials/MaterialKeyGeneratorContext.cpp, строка 11 · function

```
FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext(TUniqueFunction<void (const void * Data,uint64 Size)> && InResultFunc,EShaderPlatform InShaderPlatform)
```

AST · строки 11–19

```
13 Инициализирует — : KeyGen(MoveTemp(InResultFunc)) , ShaderFormat(InShaderPlatform < EShaderPlatform::SP_NumPlatforms ? LegacyShaderPlatformToShaderFormat(InShaderPlatform) : NAME_None) , ShaderPlatform(InShaderPlatform) , Mode(EMode::Emitting)
18 Пустое тело функции.
```

<a id="sym-1337552"></a>

## FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext

Source/Runtime/Engine/Private/Materials/MaterialKeyGeneratorContext.cpp, строка 21 · function

```
FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext(FString & InResultString,EShaderPlatform InShaderPlatform)
```

AST · строки 21–29

```
22 Инициализирует — : KeyGen(InResultString) , ShaderFormat(InShaderPlatform < EShaderPlatform::SP_NumPlatforms ? LegacyShaderPlatformToShaderFormat(InShaderPlatform) : NAME_None) , ShaderPlatform(InShaderPlatform) , Mode(EMode::Emitting)
28 Вызывает InResultString.Reserve(16384)
```

<a id="sym-1337553"></a>

## FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext

Source/Runtime/Engine/Private/Materials/MaterialKeyGeneratorContext.cpp, строка 31 · function

```
FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext(FCbWriter & InWriter,EShaderPlatform InShaderPlatform)
```

AST · строки 31–38

```
32 Инициализирует — : Writer(&InWriter) , ShaderFormat(InShaderPlatform < EShaderPlatform::SP_NumPlatforms ? LegacyShaderPlatformToShaderFormat(InShaderPlatform) : NAME_None) , ShaderPlatform(InShaderPlatform) , Mode(EMode::Saving)
37 Пустое тело функции.
```

<a id="sym-1337554"></a>

## FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext

Source/Runtime/Engine/Private/Materials/MaterialKeyGeneratorContext.cpp, строка 40 · function

```
FMaterialKeyGeneratorContext::FMaterialKeyGeneratorContext(FCbObjectView LoadRoot,EShaderPlatform InShaderPlatform)
```

AST · строки 40–48

```
41 Инициализирует — : ObjectStack() , ShaderFormat(InShaderPlatform < EShaderPlatform::SP_NumPlatforms ? LegacyShaderPlatformToShaderFormat(InShaderPlatform) : NAME_None) , ShaderPlatform(InShaderPlatform) , Mode(EMode::Loading)
47 Вызывает ObjectStack.Add(LoadRoot)
```

<a id="sym-1337555"></a>

## FMaterialKeyGeneratorContext::~FMaterialKeyGeneratorContext

Source/Runtime/Engine/Private/Materials/MaterialKeyGeneratorContext.cpp, строка 50 · function

```
FMaterialKeyGeneratorContext::~FMaterialKeyGeneratorContext()
```

AST · строки 50–66

```
52 Выбор ветви — switch (Mode)
54   Ветка EMode::Emitting
55     Вызывает KeyGen.~FShaderKeyGenerator()
56     Выходит из ближайшего цикла или switch — break;
57   Ветка EMode::Saving
58     Выходит из ближайшего цикла или switch — break;
59   Ветка EMode::Loading
60     Вызывает ObjectStack.~TArray()
61     Выходит из ближайшего цикла или switch — break;
62   Ветка default
63     Вызывает checkNoEntry()
64     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1337556"></a>

## FMaterialKeyGeneratorContext::GetCurrentObject

Source/Runtime/Engine/Private/Materials/MaterialKeyGeneratorContext.cpp, строка 68 · function

```
FCbObjectView FMaterialKeyGeneratorContext::GetCurrentObject()
```

Возвращает результат ObjectStack.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–72

```
71 Возвращает ObjectStack.Last()
```

<a id="sym-1337557"></a>

## FMaterialKeyGeneratorContext::RecordObjectStart

Source/Runtime/Engine/Private/Materials/MaterialKeyGeneratorContext.cpp, строка 74 · function

```
void FMaterialKeyGeneratorContext::RecordObjectStart(FUtf8StringView Name)
```

AST · строки 74–99

```
76 Выбор ветви — switch (Mode)
78   Ветка EMode::Emitting
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EMode::Saving
81     Операция — *Writer << Name
82     Вызывает Writer->BeginObject()
83     Выходит из ближайшего цикла или switch — break;
84   Ветка EMode::Loading
86     Объявляет — FCbFieldView SubObjectField = GetCurrentObject()[Name];
87     Объявляет — FCbObjectView SubObject = SubObjectField.AsObjectView();
88     Если (SubObjectField.HasError())
90       Записывает в bHasLoadError значение true
92     Вызывает ObjectStack.Add(SubObject)
93     Выходит из ближайшего цикла или switch — break;
95   Ветка default
96     Вызывает checkNoEntry()
97     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1337558"></a>

## FMaterialKeyGeneratorContext::RecordObjectEnd

Source/Runtime/Engine/Private/Materials/MaterialKeyGeneratorContext.cpp, строка 101 · function

```
void FMaterialKeyGeneratorContext::RecordObjectEnd()
```

AST · строки 101–118

```
103 Выбор ветви — switch (Mode)
105   Ветка EMode::Emitting
106     Выходит из ближайшего цикла или switch — break;
107   Ветка EMode::Saving
108     Вызывает Writer->EndObject()
109     Выходит из ближайшего цикла или switch — break;
110   Ветка EMode::Loading
111     Вызывает check(ObjectStack.Num() >= 2)
112     Вызывает ObjectStack.Pop(EAllowShrinking::No)
113     Выходит из ближайшего цикла или switch — break;
114   Ветка default
115     Вызывает checkNoEntry()
116     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1337559"></a>

## FMaterialOverrideNanite::FixupLegacySoftReference

Source/Runtime/Engine/Private/Materials/MaterialOverrideNanite.cpp, строка 14 · function

```
bool FMaterialOverrideNanite::FixupLegacySoftReference(UObject * OptionalOwner)
```

AST · строки 14–63

```
16 Ветка препроцессора — #if WITH_EDITOR
18   Если (OverrideMaterialRef.IsNull())
20     Возвращает false
24   Записывает в OverrideMaterialEditor значение OverrideMaterialRef.LoadSynchronous()
25   Если (!OverrideMaterialEditor)
27     Вызывает UE_LOGF(LogMaterial, Warning, "MaterialOverrideNanite with owner '%ls' has a legacy override material reference (%ls) but it could not be loaded.", OptionalOwner ? *OptionalOwner->GetPathName() : TEXT("UNKNOWN"), *OverrideMaterialRef.ToString())
28     Возвращает false
33   Если (OverrideMaterialEditor->HasAnyFlags(RF_NeedLoad))
35     Объявляет — const FString LongPackageName = OverrideMaterialRef.GetLongPackageName();
36     Вызывает UE_LOGF(LogMaterial, Display, "Async loading NaniteOverrideMaterial '%ls' for owner '%ls'.", *LongPackageName, OptionalOwner ? *OptionalOwner->GetPathName() : TEXT("UNKNOWN"))
37     Вызывает LoadPackageAsync(LongPackageName, FLoadPackageAsyncDelegate::CreateLambda( [WeakOverrideMaterial = MakeWeakObjectPtr(OverrideMaterialEditor)](const FName&, UPackage*, EAsyncLoadingResult::Type) { if (UMaterialInterface* Material = WeakOverrideMaterial.Get()) { // Use a MaterialUpdateContext to make sure dependent interfaces (e.g. MIDs) update as well FMaterialUpdateContext UpdateContext; UpdateContext.AddMaterialInterface(Material); Material->ForceRecompileForRendering(); } }))
50   Иначе
53     Вызывает OverrideMaterialEditor->ConditionalPostLoad()
57   Вызывает OverrideMaterialRef.Reset()
58   Возвращает true
60   Ветка препроцессора — #else
61     Возвращает false
```

<a id="sym-1337560"></a>

## FMaterialOverrideNanite::FixupLegacySoftReference::__anon4e3a7c370102

Source/Runtime/Engine/Private/Materials/MaterialOverrideNanite.cpp, строка 39 · function

```
FMaterialOverrideNanite::FixupLegacySoftReference::__anon4e3a7c370102(const FName&, UPackage*, EAsyncLoadingResult::Type)
```

Лямбда AST · строки 39–48

```
38 Захват лямбды — [WeakOverrideMaterial = MakeWeakObjectPtr(OverrideMaterialEditor)]
40 Если (UMaterialInterface* Material = WeakOverrideMaterial.Get())
43   Объявляет — FMaterialUpdateContext UpdateContext;
44   Вызывает UpdateContext.AddMaterialInterface(Material)
46   Вызывает Material->ForceRecompileForRendering()
```

<a id="sym-1337561"></a>

## FMaterialOverrideNanite::Serialize

Source/Runtime/Engine/Private/Materials/MaterialOverrideNanite.cpp, строка 65 · function

```
bool FMaterialOverrideNanite::Serialize(FArchive & Ar)
```

AST · строки 65–138

```
67 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
69 Объявляет — const bool bEditorOnlyCook = Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) >= FFortniteReleaseBranchCustomObjectVersion::NaniteMaterialOverrideUsesEditorOnly;
72 Если (!bEditorOnlyCook)
74   Операция — Ar << OverrideMaterialRef
75   Операция — Ar << bEnableOverride
76   Операция — Ar << OverrideMaterial
78   Возвращает true
83 Объявляет — bool bCookOverrideMaterial = false;
85 Ветка препроцессора — #if WITH_EDITOR
86   Если (Ar.IsCooking())
88     Объявляет — TArray<FName> ShaderFormats;
89     Вызывает Ar.CookingTarget()->GetAllTargetedShaderFormats(ShaderFormats)
90     Перебор — for (FName ShaderFormat : ShaderFormats)
92       Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormat);
93       Если (DoesPlatformSupportNanite(ShaderPlatform))
95         Записывает в bCookOverrideMaterial значение true
96         Выходит из ближайшего цикла или switch — break;
102 Объявляет — bool bSerializeAsCookedData = Ar.IsCooking();
103 Операция — Ar << bSerializeAsCookedData
105 Если (bSerializeAsCookedData)
108   Если (Ar.IsSaving())
110     Ветка препроцессора — #if WITH_EDITORONLY_DATA
113       Объявляет — UObject* SavedOverrideMaterial = bCookOverrideMaterial ? OverrideMaterialEditor.Get() : nullptr;
114       Ветка препроцессора — #else
115         Объявляет — UObject* SavedOverrideMaterial = OverrideMaterial;
117     Операция — Ar << SavedOverrideMaterial
119   Иначе
121     Ветка препроцессора — #if WITH_EDITORONLY_DATA
124       Операция — Ar << OverrideMaterialEditor
125       Ветка препроцессора — #else
126         Операция — Ar << OverrideMaterial
130 Иначе
137 Возвращает false
```

<a id="sym-1337562"></a>

## FMaterialOverrideNanite::SetOverrideMaterial

Source/Runtime/Engine/Private/Materials/MaterialOverrideNanite.cpp, строка 140 · function

```
void FMaterialOverrideNanite::SetOverrideMaterial(UMaterialInterface * InMaterial,bool bInOverride)
```

AST · строки 140–148

```
142 Ветка препроцессора — #if WITH_EDITORONLY_DATA
143   Записывает в OverrideMaterialEditor значение InMaterial
144   Ветка препроцессора — #else
145     Записывает в OverrideMaterial значение InMaterial
147 Записывает в bEnableOverride значение bInOverride
```

<a id="sym-1337563"></a>

## FUniformExpressionCache::~FUniformExpressionCache

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 40 · function

```
FUniformExpressionCache::~FUniformExpressionCache()
```

AST · строки 40–45

```
42 Вызывает ResetAllocatedVTs()
43 Вызывает UniformBuffer.SafeRelease()
44 Вызывает UniformBufferVS.SafeRelease()
```

<a id="sym-1337564"></a>

## FUniformExpressionCacheAsyncUpdateTask::Begin

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 50 · function

```
void FUniformExpressionCacheAsyncUpdateTask::Begin()
```

AST · строки 50–53

```
52 Операция — ReferenceCount++
```

<a id="sym-1337565"></a>

## FUniformExpressionCacheAsyncUpdateTask::End

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 55 · function

```
void FUniformExpressionCacheAsyncUpdateTask::End()
```

AST · строки 55–63

```
57 Вызывает check(ReferenceCount > 0)
58 Если (--ReferenceCount == 0)
60   Вызывает Wait()
61   Записывает в Task значение {}
```

<a id="sym-1337566"></a>

## FUniformExpressionCacheAsyncUpdateTask::IsEnabled

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 65 · function

```
bool FUniformExpressionCacheAsyncUpdateTask::IsEnabled() const
```

AST · строки 65–68

```
67 Возвращает ReferenceCount > 0 && GUniformExpressionCacheAsyncUpdates > 0 && !GRHICommandList.Bypass()
```

<a id="sym-1337567"></a>

## FUniformExpressionCacheAsyncUpdateTask::SetTask

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 70 · function

```
void FUniformExpressionCacheAsyncUpdateTask::SetTask(const UE::Tasks::FTask & InTask)
```

AST · строки 70–74

```
72 Вызывает check(IsEnabled())
73 Записывает в Task значение InTask
```

<a id="sym-1337568"></a>

## FUniformExpressionCacheAsyncUpdateTask::GetTask

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 76 · function

```
const UE::Tasks::FTask & FUniformExpressionCacheAsyncUpdateTask::GetTask()
```

Границы Ctags · строки 76–76

```
76 Возвращает Task
```

<a id="sym-1337569"></a>

## FUniformExpressionCacheAsyncUpdateTask::Wait

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 78 · function

```
void FUniformExpressionCacheAsyncUpdateTask::Wait()
```

Передаёт управление Task.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Task.Wait()
```

<a id="sym-1337570"></a>

## FUniformExpressionCacheAsyncUpdateScope::FUniformExpressionCacheAsyncUpdateScope

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 89 · function

```
FUniformExpressionCacheAsyncUpdateScope::FUniformExpressionCacheAsyncUpdateScope()
```

AST · строки 89–96

```
91 Вызывает ENQUEUE_RENDER_COMMAND(BeginAsyncUniformExpressionCacheUpdates)( [](FRHICommandList&) { GUniformExpressionCacheAsyncUpdateTask.Begin(); })
```

<a id="sym-1337571"></a>

## FUniformExpressionCacheAsyncUpdateScope::FUniformExpressionCacheAsyncUpdateScope::__anon09e10d9a0102

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 93 · function

```
FUniformExpressionCacheAsyncUpdateScope::FUniformExpressionCacheAsyncUpdateScope::__anon09e10d9a0102(FRHICommandList&)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Вызывает GUniformExpressionCacheAsyncUpdateTask.Begin()
```

<a id="sym-1337572"></a>

## FUniformExpressionCacheAsyncUpdateScope::~FUniformExpressionCacheAsyncUpdateScope

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 98 · function

```
FUniformExpressionCacheAsyncUpdateScope::~FUniformExpressionCacheAsyncUpdateScope()
```

AST · строки 98–105

```
100 Вызывает ENQUEUE_RENDER_COMMAND(EndAsyncUniformExpressionCacheUpdates)( [](FRHICommandList&) { GUniformExpressionCacheAsyncUpdateTask.End(); })
```

<a id="sym-1337573"></a>

## FUniformExpressionCacheAsyncUpdateScope::~FUniformExpressionCacheAsyncUpdateScope::__anon09e10d9a0202

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 102 · function

```
FUniformExpressionCacheAsyncUpdateScope::~FUniformExpressionCacheAsyncUpdateScope::__anon09e10d9a0202(FRHICommandList&)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — []
103 Вызывает GUniformExpressionCacheAsyncUpdateTask.End()
```

<a id="sym-1337574"></a>

## FUniformExpressionCacheAsyncUpdateScope::WaitForTask

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 107 · function

```
void FUniformExpressionCacheAsyncUpdateScope::WaitForTask()
```

Передаёт управление GUniformExpressionCacheAsyncUpdateTask.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает GUniformExpressionCacheAsyncUpdateTask.Wait()
```

<a id="sym-1337575"></a>

## FUniformExpressionCacheAsyncUpdater::Add

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 115 · function

```
void FUniformExpressionCacheAsyncUpdater::Add(FUniformExpressionCache * UniformExpressionCache,const FUniformExpressionSet * UniformExpressionSet,const FRHIUniformBufferLayout * UniformBufferLayout,const FRHIUniformBufferLayout * InUniformBufferLayoutVS,const FMaterialRenderContext & Context)
```

Передаёт управление Items.Emplace с аргументами UniformExpressionCache, UniformExpressionSet, UniformBufferLayout, InUniformBufferLayoutVS, Context. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Items.Emplace(UniformExpressionCache, UniformExpressionSet, UniformBufferLayout, InUniformBufferLayoutVS, Context)
```

<a id="sym-1337576"></a>

## FUniformExpressionCacheAsyncUpdater::Update

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 120 · function

```
void FUniformExpressionCacheAsyncUpdater::Update(FRHICommandListBase & RHICmdList)
```

AST · строки 120–169

```
122 Вызывает check(!RHICmdList.IsImmediate())
124 Если (Items.IsEmpty())
126   Вызывает RHICmdList.FinishRecording()
127   Завершает вызов без значения
130 Объявляет — UE::Tasks::FTask Task = UE::Tasks::Launch( UE_SOURCE_LOCATION, [Items = MoveTemp(Items), &RHICmdList] { TRACE_CPUPROFILER_EVENT_SCOPE(FUniformExpressionCacheAsyncUpdater::Update); FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); { FRHICommandListScopedFence ScopedFence(RHICmdList); FMemMark Mark(FMemStack::Get()); for (const FItem& Item : Items) { uint32 TempBufferSize = Item.UniformBufferLayout->ConstantBufferSize + Item.UniformExpressionSet->GetTemporaryBufferSize() * (4 * sizeof(float)); uint8* TempBuffer = FMemStack::Get().PushBytes(TempBufferSize, SHADER_PARAMETER_STRUCT_ALIGNMENT); FMaterialRenderContext Context(Item.MaterialRenderProxy, *Item.Material, Item.bShowSelection); Item.UniformExpressionSet->FillUniformBuffer(Context, Item.AllocatedVTs, Item.UniformBufferLayout, TempBuffer, TempBufferSize); if (Item.UniformBufferVS) { check(Item.UniformBufferVS != Item.UniformBuffer); check(Item.UniformBufferLayoutVS); check(Item.UniformsVS); uint8* UniformsVSTempBuffer = FMemStack::Get().PushBytes(Item.UniformBufferLayoutVS->ConstantBufferSize, SHADER_PARAMETER_STRUCT_ALIGNMENT); FUniformExpressionSet::CompactUniformBuffer(UniformsVSTempBuffer, Item.UniformBufferLayoutVS->ConstantBufferSize, TempBuffer, Item.UniformBufferLayout->ConstantBufferSize, *Item.UniformsVS); RHICmdList.UpdateUniformBuffer(Item.UniformBufferVS, UniformsVSTempBuffer); } RHICmdList.UpdateUniformBuffer(Item.UniformBuffer, TempBuffer); } } RHICmdList.FinishRecording(); }, GUniformExpressionCacheAsyncUpdateTask.GetTask());
168 Вызывает GUniformExpressionCacheAsyncUpdateTask.SetTask(Task)
```

<a id="sym-1337577"></a>

## FUniformExpressionCacheAsyncUpdater::Update::__anon09e10d9a0302

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 133 · function

```
FUniformExpressionCacheAsyncUpdater::Update::__anon09e10d9a0302
```

Лямбда AST · строки 133–166

```
132 Захват лямбды — [Items = MoveTemp(Items), &RHICmdList]
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUniformExpressionCacheAsyncUpdater::Update)
135 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
138 Объявляет — FRHICommandListScopedFence ScopedFence(RHICmdList);
139 Объявляет — FMemMark Mark(FMemStack::Get());
141 Перебор — for (const FItem& Item : Items)
143   Объявляет — uint32 TempBufferSize = Item.UniformBufferLayout->ConstantBufferSize + Item.UniformExpressionSet->GetTemporaryBufferSize() * (4 * sizeof(float));
144   Объявляет — uint8* TempBuffer = FMemStack::Get().PushBytes(TempBufferSize, SHADER_PARAMETER_STRUCT_ALIGNMENT);
146   Объявляет — FMaterialRenderContext Context(Item.MaterialRenderProxy, *Item.Material, Item.bShowSelection);
148   Вызывает Item.UniformExpressionSet->FillUniformBuffer(Context, Item.AllocatedVTs, Item.UniformBufferLayout, TempBuffer, TempBufferSize)
150   Если (Item.UniformBufferVS)
152     Вызывает check(Item.UniformBufferVS != Item.UniformBuffer)
153     Вызывает check(Item.UniformBufferLayoutVS)
154     Вызывает check(Item.UniformsVS)
155     Объявляет — uint8* UniformsVSTempBuffer = FMemStack::Get().PushBytes(Item.UniformBufferLayoutVS->ConstantBufferSize, SHADER_PARAMETER_STRUCT_ALIGNMENT);
156     Вызывает FUniformExpressionSet::CompactUniformBuffer(UniformsVSTempBuffer, Item.UniformBufferLayoutVS->ConstantBufferSize, TempBuffer, Item.UniformBufferLayout->ConstantBufferSize, *Item.UniformsVS)
157     Вызывает RHICmdList.UpdateUniformBuffer(Item.UniformBufferVS, UniformsVSTempBuffer)
160   Вызывает RHICmdList.UpdateUniformBuffer(Item.UniformBuffer, TempBuffer)
164 Вызывает RHICmdList.FinishRecording()
```

<a id="sym-1337578"></a>

## FUniformExpressionCacheAsyncUpdater::FItem::FItem

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 174 · prototype

```
FUniformExpressionCacheAsyncUpdater::FItem::FItem()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1337579"></a>

## FUniformExpressionCacheAsyncUpdater::FItem::FItem

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 175 · function

```
FUniformExpressionCacheAsyncUpdater::FItem::FItem(FUniformExpressionCache * InUniformExpressionCache,const FUniformExpressionSet * InUniformExpressionSet,const FRHIUniformBufferLayout * InUniformBufferLayout,const FRHIUniformBufferLayout * InUniformBufferLayoutVS,const FMaterialRenderContext & Context)
```

AST · строки 175–188

```
176 Инициализирует — : UniformBuffer(InUniformExpressionCache->UniformBuffer) , UniformBufferVS(InUniformExpressionCache->UniformBufferVS) , AllocatedVTs(InUniformExpressionCache->AllocatedVTs) , UniformExpressionSet(InUniformExpressionSet) , UniformBufferLayout(InUniformBufferLayout) , UniformBufferLayoutVS(InUniformBufferLayoutVS) , MaterialRenderProxy(Context.MaterialRenderProxy) , Material(&Context.Material) , UniformsVS( InUniformExpressionSet->GetCompactUniformsVS()) , bShowSelection(Context.bShowSelection)
187 Вызывает check((UniformBufferVS == nullptr) || (UniformBufferVS != UniformBuffer))
```

<a id="sym-1337580"></a>

## FUniformExpressionCache::ResetAllocatedVTs

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 205 · function

```
void FUniformExpressionCache::ResetAllocatedVTs()
```

AST · строки 205–213

```
207 Цикл — for (int32 i = 0; i < OwnedAllocatedVTs.Num(); ++i)
209   Вызывает GetRendererModule().DestroyVirtualTexture(OwnedAllocatedVTs[i])
211 Вызывает AllocatedVTs.Reset()
212 Вызывает OwnedAllocatedVTs.Reset()
```

<a id="sym-1337581"></a>

## FMaterialRenderProxy::GetVectorValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 216 · function

```
bool FMaterialRenderProxy::GetVectorValue(const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor * OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 216–225

```
218 Объявляет — FMaterialParameterValue Value;
219 Если (GetParameterValue(EMaterialParameterType::Vector, ParameterInfo, Value, Context))
221   Записывает в *OutValue значение Value.AsLinearColor()
222   Возвращает true
224 Возвращает false
```

<a id="sym-1337582"></a>

## FMaterialRenderProxy::GetScalarValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 227 · function

```
bool FMaterialRenderProxy::GetScalarValue(const FHashedMaterialParameterInfo & ParameterInfo,float * OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 227–236

```
229 Объявляет — FMaterialParameterValue Value;
230 Если (GetParameterValue(EMaterialParameterType::Scalar, ParameterInfo, Value, Context))
232   Записывает в *OutValue значение Value.AsScalar()
233   Возвращает true
235 Возвращает false
```

<a id="sym-1337583"></a>

## FMaterialRenderProxy::GetTextureValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 238 · function

```
bool FMaterialRenderProxy::GetTextureValue(const FHashedMaterialParameterInfo & ParameterInfo,const UTexture ** OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 238–247

```
240 Объявляет — FMaterialParameterValue Value;
241 Если (GetParameterValue(EMaterialParameterType::Texture, ParameterInfo, Value, Context))
243   Записывает в *OutValue значение Value.Texture
244   Возвращает true
246 Возвращает false
```

<a id="sym-1337584"></a>

## FMaterialRenderProxy::GetTextureValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 249 · function

```
bool FMaterialRenderProxy::GetTextureValue(const FHashedMaterialParameterInfo & ParameterInfo,const URuntimeVirtualTexture ** OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 249–258

```
251 Объявляет — FMaterialParameterValue Value;
252 Если (GetParameterValue(EMaterialParameterType::RuntimeVirtualTexture, ParameterInfo, Value, Context))
254   Записывает в *OutValue значение Value.RuntimeVirtualTexture
255   Возвращает true
257 Возвращает false
```

<a id="sym-1337585"></a>

## FMaterialRenderProxy::GetTextureValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 260 · function

```
bool FMaterialRenderProxy::GetTextureValue(const FHashedMaterialParameterInfo & ParameterInfo,const USparseVolumeTexture ** OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 260–269

```
262 Объявляет — FMaterialParameterValue Value;
263 Если (GetParameterValue(EMaterialParameterType::SparseVolumeTexture, ParameterInfo, Value, Context))
265   Записывает в *OutValue значение Value.SparseVolumeTexture
266   Возвращает true
268 Возвращает false
```

<a id="sym-1337586"></a>

## FMaterialRenderProxy::GetTextureCollectionValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 271 · function

```
bool FMaterialRenderProxy::GetTextureCollectionValue(const FHashedMaterialParameterInfo & ParameterInfo,const UTextureCollection ** OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 271–280

```
273 Объявляет — FMaterialParameterValue Value;
274 Если (GetParameterValue(EMaterialParameterType::TextureCollection, ParameterInfo, Value, Context))
276   Записывает в *OutValue значение Value.TextureCollection
277   Возвращает true
279 Возвращает false
```

<a id="sym-1337587"></a>

## FMaterialRenderProxy::GetParameterCollectionValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 282 · function

```
bool FMaterialRenderProxy::GetParameterCollectionValue(const FHashedMaterialParameterInfo & ParameterInfo,const UMaterialParameterCollection ** OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 282–291

```
284 Объявляет — FMaterialParameterValue Value;
285 Если (GetParameterValue(EMaterialParameterType::ParameterCollection, ParameterInfo, Value, Context))
287   Записывает в *OutValue значение Value.ParameterCollection
288   Возвращает true
290 Возвращает false
```

<a id="sym-1337588"></a>

## FMaterialRenderProxy::GetParameterShaderValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 293 · function

```
bool FMaterialRenderProxy::GetParameterShaderValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,UE::Shader::FValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 293–302

```
295 Объявляет — FMaterialParameterValue Value;
296 Если (GetParameterValue(Type, ParameterInfo, Value, Context))
298   Записывает в OutValue значение Value.AsShaderValue()
299   Возвращает true
301 Возвращает false
```

<a id="sym-1337589"></a>

## FMaterialRenderProxy::GetUserSceneTextureOutput

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 304 · function

```
FName FMaterialRenderProxy::GetUserSceneTextureOutput(const FMaterial * Base) const
```

AST · строки 304–320

```
306 Объявляет — FName Result = NAME_None;
309 Если (Base->GetBlendableLocation() != BL_ReplacingTonemapper)
313   Если (!GetUserSceneTextureOverride(Result) && Base)
316     Записывает в Result значение FName(Base->GetRenderingThreadShaderMap()->GetUserSceneTextureOutput())
319 Возвращает Result
```

<a id="sym-1337590"></a>

## FMaterialRenderProxy::GetBlendableLocation

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 322 · function

```
EBlendableLocation FMaterialRenderProxy::GetBlendableLocation(const FMaterial * Base) const
```

AST · строки 322–326

```
324 Вызывает check(Base)
325 Возвращает (EBlendableLocation)Base->GetBlendableLocation()
```

<a id="sym-1337591"></a>

## FMaterialRenderProxy::GetBlendablePriority

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 328 · function

```
int32 FMaterialRenderProxy::GetBlendablePriority(const FMaterial * Base) const
```

AST · строки 328–332

```
330 Вызывает check(Base)
331 Возвращает Base->GetBlendablePriority()
```

<a id="sym-1337592"></a>

## InvalidateMaterialRenderProxyExpressionCache

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 334 · function

```
void InvalidateMaterialRenderProxyExpressionCache(FMaterialRenderProxy * MaterialProxy)
```

AST · строки 334–342

```
336 Вызывает MaterialProxy->InvalidateUniformExpressionCache(false)
338 Вызывает UMaterialInterface::IterateOverActiveFeatureLevels([&](ERHIFeatureLevel::Type InFeatureLevel) { MaterialProxy->UpdateUniformExpressionCacheIfNeeded(InFeatureLevel); })
```

<a id="sym-1337593"></a>

## InvalidateMaterialRenderProxyExpressionCache::__anon09e10d9a0402

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 339 · function

```
InvalidateMaterialRenderProxyExpressionCache::__anon09e10d9a0402(ERHIFeatureLevel::Type InFeatureLevel)
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [&]
340 Вызывает MaterialProxy->UpdateUniformExpressionCacheIfNeeded(InFeatureLevel)
```

<a id="sym-1337594"></a>

## OnVirtualTextureDestroyedCB

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 344 · function

```
void OnVirtualTextureDestroyedCB(const FVirtualTextureProducerHandle &,void * Baton)
```

AST · строки 344–347

```
346 Вызывает InvalidateMaterialRenderProxyExpressionCache(static_cast<FMaterialRenderProxy*>(Baton))
```

<a id="sym-1337595"></a>

## OnTagChangedCB

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 349 · function

```
void OnTagChangedCB(void * Baton)
```

AST · строки 349–352

```
351 Вызывает InvalidateMaterialRenderProxyExpressionCache(static_cast<FMaterialRenderProxy*>(Baton))
```

<a id="sym-1337596"></a>

## FMaterialRenderProxy::GetPreallocatedVTStack

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 354 · function

```
IAllocatedVirtualTexture * FMaterialRenderProxy::GetPreallocatedVTStack(const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,const FMaterialVirtualTextureStack & VTStack) const
```

AST · строки 354–373

```
356 Вызывает check(VTStack.IsPreallocatedStack())
358 Объявляет — const URuntimeVirtualTexture* Texture;
359 Вызывает VTStack.GetTextureValue(Context, UniformExpressionSet, Texture)
361 Если (Texture == nullptr)
363   Возвращает nullptr
366 Если (!bMarkedTransient)
368   Вызывает GetRendererModule().AddVirtualTextureProducerDestroyedCallback(Texture->GetProducerHandle(), &OnVirtualTextureDestroyedCB, const_cast<FMaterialRenderProxy*>(this))
369   Записывает в bHasVirtualTextureCallbacks значение true
372 Возвращает Texture->GetAllocatedVirtualTexture()
```

<a id="sym-1337597"></a>

## FMaterialRenderProxy::AllocateVTStack

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 375 · function

```
IAllocatedVirtualTexture * FMaterialRenderProxy::AllocateVTStack(FRHICommandListBase & RHICmdList,const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,const FMaterialVirtualTextureStack & VTStack) const
```

AST с фрагментами · строки 375–455

```
377 Вызывает check(!VTStack.IsPreallocatedStack())
378 Объявляет — const uint32 NumLayers = VTStack.GetNumLayers();
379 Если (NumLayers == 0u)
381   Возвращает nullptr
384 Объявляет — const UTexture* LayerTextures[VIRTUALTEXTURE_SPACE_MAXLAYERS] = { nullptr };
385 Вызывает VTStack.GetTextureValues(Context, UniformExpressionSet, LayerTextures)
387 Объявляет — const UMaterialInterface* MaterialInterface = GetMaterialInterface();
389 Объявляет — FAllocatedVTDescription VTDesc;
390 Если (MaterialInterface)
392   Записывает в VTDesc.Name значение MaterialInterface->GetFName()
394 Записывает в VTDesc.Dimensions значение 2
395 Записывает в VTDesc.NumTextureLayers значение NumLayers
396 Объявляет — bool bFoundValidLayer = false;
397 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLayers; ++LayerIndex)
399   Объявляет — const UTexture* Texture = LayerTextures[LayerIndex];
400   Если (!Texture)
402     Переходит к следующей итерации — continue;
406   Объявляет — const FTextureResource* TextureResource = Texture->GetResource();
407   Если (TextureResource)
409     Объявляет — const FVirtualTexture2DResource* VirtualTextureResourceForLayer = TextureResource->GetVirtualTexture2DResource();
411     Если (VirtualTextureResourceForLayer == nullptr)
416       Ветка препроцессора — #if WITH_EDITOR
417         Если (!TextureResource->IsProxy())
417           Операция — 
420       Вызывает UE_LOGF(LogMaterial, Warning, "Material '%ls' expects texture '%ls' to be Virtual", *GetFriendlyName(), *Texture->GetName())
423       Переходит к следующей итерации — continue;
425     Иначе
428       Вызывает check(!bFoundValidLayer || VTDesc.TileSize == VirtualTextureResourceForLayer->GetTileSize())
429       Вызывает check(!bFoundValidLayer || VTDesc.TileBorderSize == VirtualTextureResourceForLayer->GetBorderSize())
431       Объявляет — const FVirtualTextureProducerHandle& ProducerHandle = VirtualTextureResourceForLayer->GetProducerHandle();
432       Если (ProducerHandle.IsValid())
434         Записывает в VTDesc.TileSize значение VirtualTextureResourceForLayer->GetTileSize()
435         Записывает в VTDesc.TileBorderSize значение VirtualTextureResourceForLayer->GetBorderSize()
436         Записывает в VTDesc.ProducerHandle[LayerIndex] значение ProducerHandle
437         Записывает в VTDesc.ProducerLayerIndex[LayerIndex] значение 0u
438         Записывает в bFoundValidLayer значение true
440         Если (!bMarkedTransient)
442           Вызывает GetRendererModule().AddVirtualTextureProducerDestroyedCallback(ProducerHandle, &OnVirtualTextureDestroyedCB, const_cast<FMaterialRenderProxy*>(this))
443           Записывает в bHasVirtualTextureCallbacks значение true
450 Если (bFoundValidLayer)
452   Возвращает GetRendererModule().AllocateVirtualTexture(RHICmdList, VTDesc)
454 Возвращает nullptr
```

<a id="sym-1337598"></a>

## FMaterialRenderProxy::EvaluateUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 458 · function

```
void FMaterialRenderProxy::EvaluateUniformExpressions(FRHICommandListBase & RHICmdList,FUniformExpressionCache & OutUniformExpressionCache,const FMaterialRenderContext & Context,FUniformExpressionCacheAsyncUpdater * Updater) const
```

AST · строки 458–640

```
460 Вызывает SCOPE_CYCLE_COUNTER(STAT_CacheUniformExpressions)
462 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialRenderProxy::EvaluateUniformExpressions)
465 Объявляет — FMaterialShaderMap* ShaderMap = Context.Material.GetRenderingThreadShaderMap();
466 Объявляет — const FUniformExpressionSet& UniformExpressionSet = ShaderMap->GetUniformExpressionSet();
471 Записывает в OutUniformExpressionCache.CachedUniformExpressionShaderMap значение nullptr
473 Вызывает OutUniformExpressionCache.ResetAllocatedVTs()
474 Вызывает OutUniformExpressionCache.AllocatedVTs.Empty(UniformExpressionSet.VTStacks.Num())
475 Вызывает OutUniformExpressionCache.OwnedAllocatedVTs.Empty(UniformExpressionSet.VTStacks.Num())
477 Если (bHasVirtualTextureCallbacks)
479   Вызывает GetRendererModule().RemoveAllVirtualTextureProducerDestroyedCallbacks(this)
480   Записывает в bHasVirtualTextureCallbacks значение false
483 Цикл — for (int32 i = 0; i < UniformExpressionSet.VTStacks.Num(); ++i)
485   Объявляет — const FMaterialVirtualTextureStack& VTStack = UniformExpressionSet.VTStacks[i];
486   Объявляет — IAllocatedVirtualTexture* AllocatedVT = nullptr;
487   Если (VTStack.IsPreallocatedStack())
489     Записывает в AllocatedVT значение GetPreallocatedVTStack(Context, UniformExpressionSet, VTStack)
491   Иначе
493     Записывает в AllocatedVT значение AllocateVTStack(RHICmdList, Context, UniformExpressionSet, VTStack)
494     Если (AllocatedVT != nullptr)
496       Вызывает OutUniformExpressionCache.OwnedAllocatedVTs.Add(AllocatedVT)
499   Вызывает OutUniformExpressionCache.AllocatedVTs.Add(AllocatedVT)
502 Цикл — for (int32 TagIndex = 0; TagIndex < UniformExpressionSet.MaterialCacheTagStacks.Num(); ++TagIndex)
504   Объявляет — const FMaterialCacheTagStack& Stack = UniformExpressionSet.MaterialCacheTagStacks[TagIndex];
507   Объявляет — IMaterialCacheTagProvider* TagProvider = GetRendererModule().GetMaterialCacheTagProvider();
508   Вызывает TagProvider->AddTagSceneInvalidationCallback(Stack.TagGuid, &OnTagChangedCB, const_cast<FMaterialRenderProxy*>(this))
509   Записывает в bHasMaterialCacheCallbacks значение true
512 Цикл — for (int32 VTCIndex = 0; VTCIndex < UniformExpressionSet.UniformTextureCollectionParameters.Num(); ++VTCIndex)
514   Объявляет — const FMaterialTextureCollectionParameterInfo& Parameter = UniformExpressionSet.UniformTextureCollectionParameters[VTCIndex];
515   Если (!Parameter.bIsVirtualCollection)
517     Переходит к следующей итерации — continue;
520   Объявляет — const UTextureCollection* Texture = nullptr;
521   Вызывает UniformExpressionSet.GetTextureCollectionValue(VTCIndex, Context, Context.Material, Texture)
524   Если (!Texture || !ensure(Texture->IsVirtualCollection()))
526     Переходит к следующей итерации — continue;
530   Объявляет — FVirtualTextureCollectionResource* Resource = static_cast<FVirtualTextureCollectionResource*>(Texture->GetResource());
531   Если (!Resource || !ensure(!Resource->bIsBindless))
533     Переходит к следующей итерации — continue;
537   Вызывает GetRendererModule().AddVirtualTextureProducerDestroyedCallback(Resource->GetProducerHandle(), &OnVirtualTextureDestroyedCB, const_cast<FMaterialRenderProxy*>(this))
538   Записывает в bHasVirtualTextureCallbacks значение true
541 Объявляет — const FRHIUniformBufferLayout* UniformBufferLayout = ShaderMap->GetUniformBufferLayout();
542 Объявляет — const FRHIUniformBufferLayout* UniformBufferLayoutVS = ShaderMap->GetUniformBufferLayoutVS();
544 Объявляет — auto ValidateLayout = [](FUniformBufferRHIRef& UniformBuffer, const FRHIUniformBufferLayout* UniformBufferLayout) { if (IsValidRef(UniformBuffer)) { if (!UniformBuffer->IsValid()) { UE_LOGF(LogMaterial, Fatal, "The Uniformbuffer needs to be valid if it has been set"); } /** * The actual pointer may not match because there are cases(in the editor, during the shader compilation) when material's shader map gets updated without proxy's cache * getting invalidated, but the layout contents must match. */ #if WITH_EDITOR /** * If we are in the editor, this is likely occuring due to a mismatch of buffer invalidations and the type of shaders that need processing, so we can safely reset the * Buffer layout to avoid any engine crashes. However we still want this check in project builds for safety when doing QA passes. */ if (UniformBuffer->GetLayoutPtr() != UniformBufferLayout || *UniformBuffer->GetLayoutPtr() != *UniformBufferLayout) { UniformBuffer = nullptr; } #else check(UniformBuffer->GetLayoutPtr() == UniformBufferLayout || *UniformBuffer->GetLayoutPtr() == *UniformBufferLayout); #endif } };
572 Вызывает ValidateLayout(OutUniformExpressionCache.UniformBuffer, UniformBufferLayout)
573 Вызывает ValidateLayout(OutUniformExpressionCache.UniformBufferVS, UniformBufferLayoutVS)
575 Объявляет — const FCompactUniformExpressionSet* CompactUniformsVS = UniformExpressionSet.GetCompactUniformsVS();
576 Объявляет — bool bShouldHaveDedicatedMaterialUB = (CompactUniformsVS != nullptr && !CompactUniformsVS->CompactionSegments.IsEmpty());
578 Если (Updater)
580   Если (!IsValidRef(OutUniformExpressionCache.UniformBuffer))
582     Записывает в OutUniformExpressionCache.UniformBuffer значение RHICreateUniformBuffer(nullptr, UniformBufferLayout, UniformBuffer_MultiFrame)
585   Если (bShouldHaveDedicatedMaterialUB)
587     Если (!IsValidRef(OutUniformExpressionCache.UniformBufferVS))
589       Записывает в OutUniformExpressionCache.UniformBufferVS значение RHICreateUniformBuffer(nullptr, UniformBufferLayoutVS, UniformBuffer_MultiFrame)
592   Иначе
594     Записывает в OutUniformExpressionCache.UniformBufferVS значение nullptr
597   Вызывает Updater->Add(&OutUniformExpressionCache, &UniformExpressionSet, UniformBufferLayout, UniformBufferLayoutVS, Context)
599 Иначе
601   Объявляет — FMemMark Mark(FMemStack::Get());
602   Объявляет — uint32 TempBufferSize = UniformBufferLayout->ConstantBufferSize + UniformExpressionSet.GetTemporaryBufferSize() * (4 * sizeof(float));
603   Объявляет — uint8* TempBuffer = FMemStack::Get().PushBytes(TempBufferSize, SHADER_PARAMETER_STRUCT_ALIGNMENT);
604   Вызывает UniformExpressionSet.FillUniformBuffer(Context, OutUniformExpressionCache, UniformBufferLayout, TempBuffer, TempBufferSize)
606   Объявляет — auto CreateOrUpdateUniformBuffer = [](FRHICommandListBase& RHICmdList, FUniformBufferRHIRef& UniformBuffer, const uint8* TempBuffer, const FRHIUniformBufferLayout* UniformBufferLayout) { if (IsValidRef(UniformBuffer)) { RHICmdList.UpdateUniformBuffer(UniformBuffer, TempBuffer); } else { UniformBuffer = RHICreateUniformBuffer(TempBuffer, UniformBufferLayout, UniformBuffer_MultiFrame); } };
619   Вызывает CreateOrUpdateUniformBuffer(RHICmdList, OutUniformExpressionCache.UniformBuffer, TempBuffer, UniformBufferLayout)
621   Если (bShouldHaveDedicatedMaterialUB)
623     Объявляет — uint8* UniformsVSTempBuffer = FMemStack::Get().PushBytes(UniformBufferLayoutVS->ConstantBufferSize, SHADER_PARAMETER_STRUCT_ALIGNMENT);
624     Вызывает FUniformExpressionSet::CompactUniformBuffer(UniformsVSTempBuffer, UniformBufferLayoutVS->ConstantBufferSize, TempBuffer, UniformBufferLayout->ConstantBufferSize, *CompactUniformsVS)
626     Вызывает CreateOrUpdateUniformBuffer(RHICmdList, OutUniformExpressionCache.UniformBufferVS, UniformsVSTempBuffer, UniformBufferLayoutVS)
628   Иначе
630     Записывает в OutUniformExpressionCache.UniformBufferVS значение nullptr
634 Вызывает EvaluateParameterCollections(RHICmdList, OutUniformExpressionCache, Context, Updater)
637 Записывает в OutUniformExpressionCache.CachedUniformExpressionShaderMap значение ShaderMap
639 Операция — ++UniformExpressionCacheSerialNumber
```

<a id="sym-1337599"></a>

## FMaterialRenderProxy::EvaluateUniformExpressions::__anon09e10d9a0502

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 545 · function

```
FMaterialRenderProxy::EvaluateUniformExpressions::__anon09e10d9a0502(FUniformBufferRHIRef& UniformBuffer, const FRHIUniformBufferLayout* UniformBufferLayout)
```

Лямбда AST · строки 545–570

```
544 Захват лямбды — []
546 Если (IsValidRef(UniformBuffer))
548   Если (!UniformBuffer->IsValid())
550     Вызывает UE_LOGF(LogMaterial, Fatal, "The Uniformbuffer needs to be valid if it has been set")
557   Ветка препроцессора — #if WITH_EDITOR
562     Если (UniformBuffer->GetLayoutPtr() != UniformBufferLayout || *UniformBuffer->GetLayoutPtr() != *UniformBufferLayout)
564       Записывает в UniformBuffer значение nullptr
566     Ветка препроцессора — #else
567       Вызывает check(UniformBuffer->GetLayoutPtr() == UniformBufferLayout || *UniformBuffer->GetLayoutPtr() == *UniformBufferLayout)
```

<a id="sym-1337600"></a>

## FMaterialRenderProxy::EvaluateUniformExpressions::__anon09e10d9a0602

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 607 · function

```
FMaterialRenderProxy::EvaluateUniformExpressions::__anon09e10d9a0602(FRHICommandListBase& RHICmdList, FUniformBufferRHIRef& UniformBuffer, const uint8* TempBuffer, const FRHIUniformBufferLayout* UniformBufferLayout)
```

Лямбда AST · строки 607–617

```
606 Захват лямбды — []
608 Если (IsValidRef(UniformBuffer))
610   Вызывает RHICmdList.UpdateUniformBuffer(UniformBuffer, TempBuffer)
612 Иначе
614   Записывает в UniformBuffer значение RHICreateUniformBuffer(TempBuffer, UniformBufferLayout, UniformBuffer_MultiFrame)
```

<a id="sym-1337601"></a>

## FMaterialRenderProxy::EvaluateParameterCollections

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 642 · function

```
void FMaterialRenderProxy::EvaluateParameterCollections(FRHICommandListBase & RHICmdList,FUniformExpressionCache & OutUniformExpressionCache,const FMaterialRenderContext & Context,FUniformExpressionCacheAsyncUpdater * Updater) const
```

AST · строки 642–649

```
645 Объявляет — FMaterialShaderMap* ShaderMap = Context.Material.GetRenderingThreadShaderMap();
646 Объявляет — const FUniformExpressionSet& UniformExpressionSet = ShaderMap->GetUniformExpressionSet();
648 Записывает в OutUniformExpressionCache.ParameterCollections значение UniformExpressionSet.ParameterCollections
```

<a id="sym-1337602"></a>

## FMaterialRenderProxy::CacheUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 651 · function

```
void FMaterialRenderProxy::CacheUniformExpressions(FRHICommandListBase & RHICmdList,bool bRecreateUniformBuffer)
```

AST · строки 651–678

```
654 Вызывает InitResource(RHICmdList)
656 Объявляет — bool bUsingNewLoader = FPlatformProperties::RequiresCookedData();
658 Вызывает check((bUsingNewLoader && GIsInitialLoad) || // The EDL at boot time maybe not load the default materials first; we need to intialize materials before the default materials are done UMaterial::GetDefaultMaterial(MD_Surface))
662 Если (IsMarkedForGarbageCollection())
664   Вызывает UE_LOGF(LogMaterial, Fatal, "Cannot queue the Expression Cache for Material %ls when it is about to be deleted", *MaterialName)
666 Вызывает StartCacheUniformExpressions()
668 Вызывает DeferredUniformExpressionCacheRequestsMutex.Lock()
669 Вызывает DeferredUniformExpressionCacheRequests.Add(this)
670 Вызывает DeferredUniformExpressionCacheRequestsMutex.Unlock()
672 Вызывает InvalidateUniformExpressionCache(bRecreateUniformBuffer)
674 Если (!GDeferUniformExpressionCaching)
676   Вызывает FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions(RHICmdList)
```

<a id="sym-1337603"></a>

## FMaterialRenderProxy::CacheUniformExpressions_GameThread

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 680 · function

```
void FMaterialRenderProxy::CacheUniformExpressions_GameThread(bool bRecreateUniformBuffer)
```

AST · строки 680–693

```
682 Если (FApp::CanEverRender())
684   Вызывает UE_LOGF(LogMaterial, VeryVerbose, "Caching uniform expressions for material: %ls", *GetFriendlyName())
686   Объявляет — FMaterialRenderProxy* RenderProxy = this;
687   Вызывает ENQUEUE_RENDER_COMMAND(FCacheUniformExpressionsCommand)( [RenderProxy, bRecreateUniformBuffer](FRHICommandListImmediate& RHICmdList) { RenderProxy->CacheUniformExpressions(RHICmdList, bRecreateUniformBuffer); })
```

<a id="sym-1337604"></a>

## FMaterialRenderProxy::CacheUniformExpressions_GameThread::__anon09e10d9a0702

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 689 · function

```
FMaterialRenderProxy::CacheUniformExpressions_GameThread::__anon09e10d9a0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 689–691

```
688 Захват лямбды — [RenderProxy, bRecreateUniformBuffer]
690 Вызывает RenderProxy->CacheUniformExpressions(RHICmdList, bRecreateUniformBuffer)
```

<a id="sym-1337605"></a>

## FMaterialRenderProxy::InvalidateUniformExpressionCache

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 695 · function

```
void FMaterialRenderProxy::InvalidateUniformExpressionCache(bool bRecreateUniformBuffer)
```

AST · строки 695–736

```
697 Вызывает GUniformExpressionCacheAsyncUpdateTask.Wait()
700 Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
702 Ветка препроцессора — #if WITH_EDITOR
703   Вызывает FStaticLightingSystemInterface::OnMaterialInvalidated.Broadcast(this)
706 Объявляет — UE::TScopeLock Lock(Mutex);
708 Если (bHasVirtualTextureCallbacks)
710   Вызывает GetRendererModule().RemoveAllVirtualTextureProducerDestroyedCallbacks(this)
711   Записывает в bHasVirtualTextureCallbacks значение false
714 Если (bHasMaterialCacheCallbacks)
716   Объявляет — IMaterialCacheTagProvider* TagProvider = GetRendererModule().GetMaterialCacheTagProvider();
717   Вызывает TagProvider->RemoveTagSceneInvalidationCallbacks(this)
718   Записывает в bHasMaterialCacheCallbacks значение false
721 Операция — ++UniformExpressionCacheSerialNumber
722 Цикл — for (int32 i = 0; i < ERHIFeatureLevel::Num; ++i)
724   Записывает в UniformExpressionCache[i].CachedUniformExpressionShaderMap значение nullptr
725   Вызывает UniformExpressionCache[i].ResetAllocatedVTs()
727   Если (bRecreateUniformBuffer)
732     Записывает в UniformExpressionCache[i].UniformBuffer значение nullptr
733     Записывает в UniformExpressionCache[i].UniformBufferVS значение nullptr
```

<a id="sym-1337606"></a>

## FMaterialRenderProxy::UpdateUniformExpressionCacheIfNeeded

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 738 · function

```
const FMaterial * FMaterialRenderProxy::UpdateUniformExpressionCacheIfNeeded(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 738–755

```
741 Объявляет — const FMaterial* Material = GetMaterialNoFallback(InFeatureLevel);
744 Объявляет — UE::TScopeLock Lock(Mutex);
745 Если (Material && Material->GetRenderingThreadShaderMap() != UniformExpressionCache[InFeatureLevel].CachedUniformExpressionShaderMap)
748   Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
749   Объявляет — FMaterialRenderContext MaterialRenderContext(this, *Material, nullptr);
750   Записывает в MaterialRenderContext.bShowSelection значение GIsEditor
751   Вызывает EvaluateUniformExpressions(RHICmdList, UniformExpressionCache[InFeatureLevel], MaterialRenderContext, nullptr)
754 Возвращает Material
```

<a id="sym-1337607"></a>

## FMaterialRenderProxy::UpdateUniformExpressionCacheIfNeeded

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 757 · function

```
void FMaterialRenderProxy::UpdateUniformExpressionCacheIfNeeded(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 757–760

```
759 Вызывает UpdateUniformExpressionCacheIfNeeded(FRHICommandListImmediate::Get(), InFeatureLevel)
```

<a id="sym-1337608"></a>

## FMaterialRenderProxy::FMaterialRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 762 · function

```
FMaterialRenderProxy::FMaterialRenderProxy(FString InMaterialName)
```

AST · строки 762–771

```
763 Инициализирует — : SubsurfaceProfileRT(nullptr) , MaterialName(MoveTemp(InMaterialName)) , MarkedForGarbageCollection(0) , DeletedFlag(0) , bMarkedTransient(false) , bHasVirtualTextureCallbacks(false) , bHasMaterialCacheCallbacks(false)
770 Пустое тело функции.
```

<a id="sym-1337609"></a>

## FMaterialRenderProxy::~FMaterialRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 773 · function

```
FMaterialRenderProxy::~FMaterialRenderProxy()
```

AST · строки 773–800

```
776 Если (IsInRenderingThread())
778   Вызывает GUniformExpressionCacheAsyncUpdateTask.Wait()
781 Если (IsInitialized())
783   Вызывает ReleaseResource()
786 Если (bHasVirtualTextureCallbacks)
788   Вызывает GetRendererModule().RemoveAllVirtualTextureProducerDestroyedCallbacks(this)
789   Записывает в bHasVirtualTextureCallbacks значение false
792 Если (bHasMaterialCacheCallbacks)
794   Объявляет — IMaterialCacheTagProvider* TagProvider = GetRendererModule().GetMaterialCacheTagProvider();
795   Вызывает TagProvider->RemoveTagSceneInvalidationCallbacks(this)
796   Записывает в bHasMaterialCacheCallbacks значение false
799 Записывает в DeletedFlag значение -1
```

<a id="sym-1337610"></a>

## FMaterialRenderProxy::InitRHI

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 802 · function

```
void FMaterialRenderProxy::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 802–812

```
804 Ветка препроцессора — #if WITH_EDITOR
806   Если (!FPlatformProperties::RequiresCookedData())
808     Объявляет — FScopeLock Locker(&MaterialRenderProxyMapLock);
809     Вызывает FMaterialRenderProxy::MaterialRenderProxyMap.Add(this)
```

<a id="sym-1337611"></a>

## FMaterialRenderProxy::CancelCacheUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 817 · function

```
void FMaterialRenderProxy::CancelCacheUniformExpressions()
```

AST · строки 817–823

```
819 Вызывает DeferredUniformExpressionCacheRequestsMutex.Lock()
820 Вызывает DeferredUniformExpressionCacheRequests.Remove(this)
821 Вызывает GPendingShaderMapUniformExpressionCacheRequests.Remove(this)
822 Вызывает DeferredUniformExpressionCacheRequestsMutex.Unlock()
```

<a id="sym-1337612"></a>

## FMaterialRenderProxy::ReleaseRHI

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 825 · function

```
void FMaterialRenderProxy::ReleaseRHI()
```

AST · строки 825–849

```
827 Ветка препроцессора — #if WITH_EDITOR
828   Если (!FPlatformProperties::RequiresCookedData())
830     Объявляет — FScopeLock Locker(&MaterialRenderProxyMapLock);
831     Вызывает FMaterialRenderProxy::MaterialRenderProxyMap.Remove(this)
835 Вызывает DeferredUniformExpressionCacheRequestsMutex.Lock()
836 Объявляет — bool bRemoved = DeferredUniformExpressionCacheRequests.Remove(this) != 0;
837 Обновляет bRemoved операцией |= с GPendingShaderMapUniformExpressionCacheRequests.Remove(this) != 0
838 Вызывает DeferredUniformExpressionCacheRequestsMutex.Unlock()
840 Если (bRemoved)
843   Вызывает FinishCacheUniformExpressions()
846 Вызывает InvalidateUniformExpressionCache(true)
848 Вызывает FExternalTextureRegistry::Get().RemoveMaterialRenderProxyReference(this)
```

<a id="sym-1337613"></a>

## FMaterialRenderProxy::ReleaseResource

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 851 · function

```
void FMaterialRenderProxy::ReleaseResource()
```

AST · строки 851–867

```
853 Записывает в ReleaseResourceFlag значение -1
854 Вызывает FRenderResource::ReleaseResource()
855 Если (bHasVirtualTextureCallbacks)
857   Вызывает GetRendererModule().RemoveAllVirtualTextureProducerDestroyedCallbacks(this)
858   Записывает в bHasVirtualTextureCallbacks значение false
861 Если (bHasMaterialCacheCallbacks)
863   Объявляет — IMaterialCacheTagProvider* TagProvider = GetRendererModule().GetMaterialCacheTagProvider();
864   Вызывает TagProvider->RemoveTagSceneInvalidationCallbacks(this)
865   Записывает в bHasMaterialCacheCallbacks значение false
```

<a id="sym-1337614"></a>

## FMaterialRenderProxy::GetMaterialWithFallback

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 870 · function

```
const FMaterial & FMaterialRenderProxy::GetMaterialWithFallback(ERHIFeatureLevel::Type InFeatureLevel,const FMaterialRenderProxy * & OutFallbackMaterialRenderProxy) const
```

Границы Ctags · строки 870–893

```
872 Объявляет — const FMaterial* BaseMaterial = GetMaterialNoFallback(InFeatureLevel);
873 Объявляет — const FMaterial* Material = BaseMaterial;
874 Если (!Material || !Material->IsRenderingThreadShaderMapComplete())
876   Объявляет — const FMaterialRenderProxy* FallbackMaterialProxy = this;
877   Тело цикла — do
879     Записывает в FallbackMaterialProxy значение FallbackMaterialProxy->GetFallback(InFeatureLevel)
880     Вызывает check(FallbackMaterialProxy)
881     Записывает в Material значение FallbackMaterialProxy->GetMaterialNoFallback(InFeatureLevel)
877   Условие продолжения — (!Material || !Material->IsRenderingThreadShaderMapComplete())
883   Записывает в OutFallbackMaterialRenderProxy значение FallbackMaterialProxy
885   Ветка препроцессора — #if WITH_EDITOR
886     Если (BaseMaterial)
888       Вызывает BaseMaterial->SubmitCompileJobs_RenderThread(EShaderCompileJobPriority::Normal)
892 Возвращает *Material
```

<a id="sym-1337615"></a>

## FMaterialRenderProxy::GetIncompleteMaterialWithFallback

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 895 · function

```
const FMaterial & FMaterialRenderProxy::GetIncompleteMaterialWithFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Границы Ctags · строки 895–909

```
897 Объявляет — const FMaterial* Material = GetMaterialNoFallback(InFeatureLevel);
898 Если (!Material)
900   Объявляет — const FMaterialRenderProxy* FallbackMaterialProxy = this;
901   Тело цикла — do
903     Записывает в FallbackMaterialProxy значение FallbackMaterialProxy->GetFallback(InFeatureLevel)
904     Вызывает check(FallbackMaterialProxy)
905     Записывает в Material значение FallbackMaterialProxy->GetMaterialNoFallback(InFeatureLevel)
901   Условие продолжения — (!Material)
908 Возвращает *Material
```

<a id="sym-1337616"></a>

## EvaluateUniformExpressionsForActiveFeatureLevels

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 911 · function

```
void EvaluateUniformExpressionsForActiveFeatureLevels(FRHICommandListBase & RHICmdList,FMaterialRenderProxy & MaterialProxy,FUniformExpressionCacheAsyncUpdater * Updater,bool & bOutShaderMapPending)
```

AST · строки 911–936

```
913 Записывает в bOutShaderMapPending значение false
915 Вызывает UMaterialInterface::IterateOverActiveFeatureLevels([&](ERHIFeatureLevel::Type InFeatureLevel) { // Don't bother caching if we'll be falling back to a different FMaterialRenderProxy for rendering anyway const FMaterial* Material = MaterialProxy.GetMaterialNoFallback(InFeatureLevel); if (!Material || !Material->GetRenderingThreadShaderMap()) { // Retiring this request would strand the invalidated cache until an unrelated recache. bOutShaderMapPending = true; return; } FUniformExpressionCache& UniformExpressionCache = MaterialProxy.UniformExpressionCache[(int32)InFeatureLevel]; if (UniformExpressionCache.CachedUniformExpressionShaderMap == Material->GetRenderingThreadShaderMap()) { return; } FMaterialRenderContext MaterialRenderContext(&MaterialProxy, *Material, nullptr); MaterialRenderContext.bShowSelection = GIsEditor; MaterialProxy.EvaluateUniformExpressions(RHICmdList, UniformExpressionCache, MaterialRenderContext, Updater); })
```

<a id="sym-1337617"></a>

## EvaluateUniformExpressionsForActiveFeatureLevels::__anon09e10d9a0802

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 916 · function

```
EvaluateUniformExpressionsForActiveFeatureLevels::__anon09e10d9a0802(ERHIFeatureLevel::Type InFeatureLevel)
```

Лямбда AST · строки 916–935

```
915 Захват лямбды — [&]
918 Объявляет — const FMaterial* Material = MaterialProxy.GetMaterialNoFallback(InFeatureLevel);
919 Если (!Material || !Material->GetRenderingThreadShaderMap())
922   Записывает в bOutShaderMapPending значение true
923   Завершает вызов без значения
926 Объявляет — FUniformExpressionCache& UniformExpressionCache = MaterialProxy.UniformExpressionCache[(int32)InFeatureLevel];
927 Если (UniformExpressionCache.CachedUniformExpressionShaderMap == Material->GetRenderingThreadShaderMap())
929   Завершает вызов без значения
932 Объявляет — FMaterialRenderContext MaterialRenderContext(&MaterialProxy, *Material, nullptr);
933 Записывает в MaterialRenderContext.bShowSelection значение GIsEditor
934 Вызывает MaterialProxy.EvaluateUniformExpressions(RHICmdList, UniformExpressionCache, MaterialRenderContext, Updater)
```

<a id="sym-1337618"></a>

## FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 938 · function

```
void FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions(FRHICommandListBase & RHICmdList,UE::Tasks::FTask * TaskIfAsync)
```

AST · строки 938–1014

```
940 Вызывает LLM_SCOPE(ELLMTag::Materials)
942 Объявляет — const bool bAllowAsyncUpdate = RHICmdList.IsImmediate() && GUniformExpressionCacheAsyncUpdateTask.IsEnabled();
944 Объявляет — FRHICommandListBase* RHICmdListTask = &RHICmdList;
947 Если (bAllowAsyncUpdate)
949   Записывает в RHICmdListTask значение new FRHICommandList(FRHIGPUMask::All())
950   Вызывает RHICmdListTask->SwitchPipeline(ERHIPipeline::Graphics)
952 Иначе
954   Вызывает GUniformExpressionCacheAsyncUpdateTask.Wait()
957 Вызывает DeferredUniformExpressionCacheRequestsMutex.Lock()
958 Объявляет — TSet<FMaterialRenderProxy*> UniformExpressions = MoveTemp(DeferredUniformExpressionCacheRequests);
959 Вызывает UniformExpressions.Append(MoveTemp(GPendingShaderMapUniformExpressionCacheRequests))
960 Вызывает GPendingShaderMapUniformExpressionCacheRequests.Reset()
961 Вызывает DeferredUniformExpressionCacheRequestsMutex.Unlock()
963 Объявляет — auto EvaluateUniformExpressionsLambda = [RHICmdListTask, bAllowAsyncUpdate, UniformExpressions = MoveTemp(UniformExpressions)] { TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions); CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Material_UpdateDeferredCachedUniformExpressions); QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateDeferredCachedUniformExpressions); FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); FUniformExpressionCacheAsyncUpdater Updater; FUniformExpressionCacheAsyncUpdater* UpdaterIfEnabled = bAllowAsyncUpdate ? &Updater : nullptr; for (TSet<FMaterialRenderProxy*>::TConstIterator It(UniformExpressions); It; ++It) { FMaterialRenderProxy* MaterialProxy = *It; if (MaterialProxy->IsDeleted()) { UE_LOGF(LogMaterial, Fatal, "FMaterialRenderProxy deleted and GC mark was: %i", MaterialProxy->IsMarkedForGarbageCollection()); } bool bShaderMapPending = false; EvaluateUniformExpressionsForActiveFeatureLevels(*RHICmdListTask, *MaterialProxy, UpdaterIfEnabled, bShaderMapPending); if (bShaderMapPending) { UE::TScopeLock Lock(DeferredUniformExpressionCacheRequestsMutex); GPendingShaderMapUniformExpressionCacheRequests.Add(MaterialProxy); } else { MaterialProxy->FinishCacheUniformExpressions(); } } if (UpdaterIfEnabled) { UpdaterIfEnabled->Update(*RHICmdListTask); } };
1001 Если (TaskIfAsync && bAllowAsyncUpdate)
1003   Записывает в *TaskIfAsync значение UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(EvaluateUniformExpressionsLambda))
1005 Иначе
1007   Вызывает EvaluateUniformExpressionsLambda()
1010 Если (bAllowAsyncUpdate)
1012   Вызывает FRHICommandListImmediate::Get(RHICmdList).QueueAsyncCommandListSubmit(RHICmdListTask)
```

<a id="sym-1337619"></a>

## FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions::__anon09e10d9a0902

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 964 · function

```
FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions::__anon09e10d9a0902
```

Лямбда AST · строки 964–999

```
963 Захват лямбды — [RHICmdListTask, bAllowAsyncUpdate, UniformExpressions = MoveTemp(UniformExpressions)]
965 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions)
966 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Material_UpdateDeferredCachedUniformExpressions)
967 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateDeferredCachedUniformExpressions)
969 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
970 Объявляет — FUniformExpressionCacheAsyncUpdater Updater;
971 Объявляет — FUniformExpressionCacheAsyncUpdater* UpdaterIfEnabled = bAllowAsyncUpdate ? &Updater : nullptr;
973 Цикл — for (TSet<FMaterialRenderProxy*>::TConstIterator It(UniformExpressions); It; ++It)
975   Объявляет — FMaterialRenderProxy* MaterialProxy = *It;
976   Если (MaterialProxy->IsDeleted())
978     Вызывает UE_LOGF(LogMaterial, Fatal, "FMaterialRenderProxy deleted and GC mark was: %i", MaterialProxy->IsMarkedForGarbageCollection())
981   Объявляет — bool bShaderMapPending = false;
982   Вызывает EvaluateUniformExpressionsForActiveFeatureLevels(*RHICmdListTask, *MaterialProxy, UpdaterIfEnabled, bShaderMapPending)
984   Если (bShaderMapPending)
986     Объявляет — UE::TScopeLock Lock(DeferredUniformExpressionCacheRequestsMutex);
987     Вызывает GPendingShaderMapUniformExpressionCacheRequests.Add(MaterialProxy)
989   Иначе
991     Вызывает MaterialProxy->FinishCacheUniformExpressions()
995 Если (UpdaterIfEnabled)
997   Вызывает UpdaterIfEnabled->Update(*RHICmdListTask)
```

<a id="sym-1337620"></a>

## FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1016 · function

```
void FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions()
```

AST · строки 1016–1019

```
1018 Вызывает UpdateDeferredCachedUniformExpressions(FRHICommandListImmediate::Get())
```

<a id="sym-1337621"></a>

## IsWaitingForRenderingThreadShaderMap

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1021 · function

```
bool IsWaitingForRenderingThreadShaderMap(const FMaterialRenderProxy & MaterialProxy)
```

AST · строки 1021–1035

```
1023 Объявляет — bool bWaiting = false;
1025 Вызывает UMaterialInterface::IterateOverActiveFeatureLevels([&MaterialProxy, &bWaiting](ERHIFeatureLevel::Type InFeatureLevel) { const FMaterial* Material = MaterialProxy.GetMaterialNoFallback(InFeatureLevel); if (!Material || !Material->GetRenderingThreadShaderMap()) { bWaiting = true; } })
1034 Возвращает bWaiting
```

<a id="sym-1337622"></a>

## IsWaitingForRenderingThreadShaderMap::__anon09e10d9a0a02

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1026 · function

```
IsWaitingForRenderingThreadShaderMap::__anon09e10d9a0a02(ERHIFeatureLevel::Type InFeatureLevel)
```

Лямбда AST · строки 1026–1032

```
1025 Захват лямбды — [&MaterialProxy, &bWaiting]
1027 Объявляет — const FMaterial* Material = MaterialProxy.GetMaterialNoFallback(InFeatureLevel);
1028 Если (!Material || !Material->GetRenderingThreadShaderMap())
1030   Записывает в bWaiting значение true
```

<a id="sym-1337623"></a>

## FMaterialRenderProxy::HasDeferredUniformExpressionCacheRequests

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1037 · function

```
bool FMaterialRenderProxy::HasDeferredUniformExpressionCacheRequests()
```

AST · строки 1037–1055

```
1039 Объявляет — UE::TScopeLock Lock(DeferredUniformExpressionCacheRequestsMutex);
1041 Если (DeferredUniformExpressionCacheRequests.Num() > 0)
1043   Возвращает true
1046 Перебор — for (const FMaterialRenderProxy* MaterialProxy : GPendingShaderMapUniformExpressionCacheRequests)
1048   Если (!IsWaitingForRenderingThreadShaderMap(*MaterialProxy))
1050     Возвращает true
1054 Возвращает false
```

<a id="sym-1337624"></a>

## FColoredMaterialRenderProxy::FColoredMaterialRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1068 · function

```
FColoredMaterialRenderProxy::FColoredMaterialRenderProxy(const FMaterialRenderProxy * InParent,const FLinearColor & InColor,FName InColorParamName)
```

AST · строки 1068–1074

```
1069 Инициализирует — : FMaterialRenderProxy(InParent ? InParent->GetMaterialName() : TEXT("FColoredMaterialRenderProxy")) , Parent(InParent) , Color(InColor) , ColorParamName(InColorParamName)
1073 Пустое тело функции.
```

<a id="sym-1337625"></a>

## FColoredMaterialRenderProxy::GetMaterialNoFallback

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1076 · function

```
const FMaterial * FColoredMaterialRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetMaterialNoFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1076–1079

```
1078 Возвращает Parent->GetMaterialNoFallback(InFeatureLevel)
```

<a id="sym-1337626"></a>

## FColoredMaterialRenderProxy::GetFallback

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1081 · function

```
const FMaterialRenderProxy * FColoredMaterialRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1084

```
1083 Возвращает Parent->GetFallback(InFeatureLevel)
```

<a id="sym-1337627"></a>

## FColoredMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1086 · function

```
bool FColoredMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 1086–1097

```
1088 Если (Type == EMaterialParameterType::Vector && ParameterInfo.Name == ColorParamName)
1090   Записывает в OutValue значение Color
1091   Возвращает true
1093 Иначе
1095   Возвращает Parent->GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1337628"></a>

## FColoredTexturedMaterialRenderProxy::FColoredTexturedMaterialRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1103 · function

```
FColoredTexturedMaterialRenderProxy::FColoredTexturedMaterialRenderProxy(const FMaterialRenderProxy * InParent,const FLinearColor & InColor,FName InColorParamName,const UTexture * InTexture,FName InTextureParamName)
```

AST · строки 1103–1108

```
1104 Инициализирует — : FColoredMaterialRenderProxy(InParent, InColor, InColorParamName) , Texture(InTexture) , TextureParamName(InTextureParamName)
1107 Пустое тело функции.
```

<a id="sym-1337629"></a>

## FColoredTexturedMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1110 · function

```
bool FColoredTexturedMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 1110–1130

```
1112 Если (Type == EMaterialParameterType::Texture && ParameterInfo.Name == TextureParamName)
1114   Записывает в OutValue значение Texture
1115   Возвращает true
1117 Иначе
1119   Если (Type == EMaterialParameterType::Scalar && ParameterInfo.Name == UVChannelParamName)
1121     Записывает в OutValue значение UVChannel
1122     Возвращает true
1124   Иначе
1127     Возвращает FColoredMaterialRenderProxy::GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1337630"></a>

## FOverrideSelectionColorMaterialRenderProxy::FOverrideSelectionColorMaterialRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1136 · function

```
FOverrideSelectionColorMaterialRenderProxy::FOverrideSelectionColorMaterialRenderProxy(const FMaterialRenderProxy * InParent,const FLinearColor & InSelectionColor)
```

AST · строки 1136–1141

```
1137 Инициализирует — : FMaterialRenderProxy(InParent ? InParent->GetMaterialName() : TEXT("FOverrideSelectionColorMaterialRenderProxy")) , Parent(InParent) , SelectionColor(FLinearColor(InSelectionColor.R, InSelectionColor.G, InSelectionColor.B, 1))
1140 Пустое тело функции.
```

<a id="sym-1337631"></a>

## FOverrideSelectionColorMaterialRenderProxy::GetMaterialNoFallback

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1143 · function

```
const FMaterial * FOverrideSelectionColorMaterialRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetMaterialNoFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1146

```
1145 Возвращает Parent->GetMaterialNoFallback(InFeatureLevel)
```

<a id="sym-1337632"></a>

## FOverrideSelectionColorMaterialRenderProxy::GetFallback

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1148 · function

```
const FMaterialRenderProxy * FOverrideSelectionColorMaterialRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1148–1151

```
1150 Возвращает Parent->GetFallback(InFeatureLevel)
```

<a id="sym-1337633"></a>

## FOverrideSelectionColorMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1153 · function

```
bool FOverrideSelectionColorMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 1153–1164

```
1155 Если (Type == EMaterialParameterType::Vector && ParameterInfo.Name == FName(NAME_SelectionColor))
1157   Записывает в OutValue значение SelectionColor
1158   Возвращает true
1160 Иначе
1162   Возвращает Parent->GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1337634"></a>

## FLightingDensityMaterialRenderProxy::FLightingDensityMaterialRenderProxy

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1170 · function

```
FLightingDensityMaterialRenderProxy::FLightingDensityMaterialRenderProxy(const FMaterialRenderProxy * InParent,const FLinearColor & InColor,const FVector2D & InLightmapResolution)
```

AST · строки 1170–1174

```
1171 Инициализирует — : FColoredMaterialRenderProxy(InParent, InColor) , LightmapResolution(InLightmapResolution)
1173 Пустое тело функции.
```

<a id="sym-1337635"></a>

## FLightingDensityMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialRenderProxy.cpp, строка 1178 · function

```
bool FLightingDensityMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 1178–1186

```
1180 Если (Type == EMaterialParameterType::Vector && ParameterInfo.Name == NAME_LightmapRes)
1182   Записывает в OutValue значение FLinearColor(LightmapResolution.X, LightmapResolution.Y, 0.0f, 0.0f)
1183   Возвращает true
1185 Возвращает FColoredMaterialRenderProxy::GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1337636"></a>

## MaterialShaderCookStats::__anon0ecdfd4f0102

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 92 · function

```
MaterialShaderCookStats::__anon0ecdfd4f0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — []
93 Вызывает UsageStats.LogStats(AddStat, TEXT("MaterialShader.Usage"), TEXT(""))
```

<a id="sym-1337637"></a>

## PoolSpecialMaterialsCompileJobs

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 108 · prototype

```
bool PoolSpecialMaterialsCompileJobs()
```

Комментарий исходника

```
defined in the same module (Material.cpp)
```

<a id="sym-1337638"></a>

## GetShadingModelString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 118 · function

```
FString GetShadingModelString(EMaterialShadingModel ShadingModel)
```

AST · строки 118–138

```
120 Объявляет — FString ShadingModelName;
121 Выбор ветви — switch(ShadingModel)
123   Ветка MSM_Unlit
123     Записывает в ShadingModelName значение TEXT("MSM_Unlit")
123     Выходит из ближайшего цикла или switch — break;
124   Ветка MSM_DefaultLit
124     Записывает в ShadingModelName значение TEXT("MSM_DefaultLit")
124     Выходит из ближайшего цикла или switch — break;
125   Ветка MSM_Subsurface
125     Записывает в ShadingModelName значение TEXT("MSM_Subsurface")
125     Выходит из ближайшего цикла или switch — break;
126   Ветка MSM_PreintegratedSkin
126     Записывает в ShadingModelName значение TEXT("MSM_PreintegratedSkin")
126     Выходит из ближайшего цикла или switch — break;
127   Ветка MSM_ClearCoat
127     Записывает в ShadingModelName значение TEXT("MSM_ClearCoat")
127     Выходит из ближайшего цикла или switch — break;
128   Ветка MSM_SubsurfaceProfile
128     Записывает в ShadingModelName значение TEXT("MSM_SubsurfaceProfile")
128     Выходит из ближайшего цикла или switch — break;
129   Ветка MSM_TwoSidedFoliage
129     Записывает в ShadingModelName значение TEXT("MSM_TwoSidedFoliage")
129     Выходит из ближайшего цикла или switch — break;
130   Ветка MSM_Hair
130     Записывает в ShadingModelName значение TEXT("MSM_Hair")
130     Выходит из ближайшего цикла или switch — break;
131   Ветка MSM_Cloth
131     Записывает в ShadingModelName значение TEXT("MSM_Cloth")
131     Выходит из ближайшего цикла или switch — break;
132   Ветка MSM_Eye
132     Записывает в ShadingModelName значение TEXT("MSM_Eye")
132     Выходит из ближайшего цикла или switch — break;
133   Ветка MSM_SingleLayerWater
133     Записывает в ShadingModelName значение TEXT("MSM_SingleLayerWater")
133     Выходит из ближайшего цикла или switch — break;
134   Ветка MSM_ThinTranslucent
134     Записывает в ShadingModelName значение TEXT("MSM_ThinTranslucent")
134     Выходит из ближайшего цикла или switch — break;
135   Ветка default
135     Записывает в ShadingModelName значение TEXT("Unknown")
135     Выходит из ближайшего цикла или switch — break;
137 Возвращает ShadingModelName
```

<a id="sym-1337639"></a>

## FPipelinedShaderFilter::FPipelinedShaderFilter

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 149 · function

```
FPipelinedShaderFilter::FPipelinedShaderFilter(EShaderPlatform ShaderPlatform,TArray<FShaderPipelineType * > Pipelines)
```

AST · строки 149–163

```
151 Если (ExcludeNonPipelinedShaderTypes(ShaderPlatform))
153   Перебор — for (FShaderPipelineType* Pipeline : Pipelines)
155     Если (Pipeline->ShouldOptimizeUnusedOutputs(ShaderPlatform))
157       Вызывает PipelinedShaderTypes.Append(Pipeline->GetStages())
161   Записывает в bAnyTypesExcluded значение PipelinedShaderTypes.Num() != 0
```

<a id="sym-1337640"></a>

## FPipelinedShaderFilter::IsPipelinedType

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 165 · function

```
bool FPipelinedShaderFilter::IsPipelinedType(const FShaderType * Type) const
```

AST · строки 165–168

```
167 Возвращает bAnyTypesExcluded ? PipelinedShaderTypes.Contains(Type) : false
```

<a id="sym-1337641"></a>

## GetShadingModelFieldString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 172 · function

```
FString GetShadingModelFieldString(FMaterialShadingModelField ShadingModels,const FShadingModelToStringDelegate & Delegate,const FString & Delimiter)
```

AST · строки 172–191

```
174 Объявляет — FString ShadingModelsName;
175 Объявляет — uint32 TempShadingModels = (uint32)ShadingModels.GetShadingModelField();
177 Цикл с условием — while (TempShadingModels)
179   Объявляет — uint32 BitIndex = FMath::CountTrailingZeros(TempShadingModels);
180   Обновляет TempShadingModels операцией &= с ~(1 << BitIndex)
181   Обновляет ShadingModelsName операцией += с Delegate.Execute((EMaterialShadingModel)BitIndex)
184   Если (TempShadingModels)
186     Вызывает ShadingModelsName.Append(Delimiter)
190 Возвращает ShadingModelsName
```

<a id="sym-1337642"></a>

## GetShadingModelFieldString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 194 · function

```
FString GetShadingModelFieldString(FMaterialShadingModelField ShadingModels)
```

AST · строки 194–197

```
196 Возвращает GetShadingModelFieldString(ShadingModels, FShadingModelToStringDelegate::CreateStatic(&GetShadingModelString), TEXT("|"))
```

<a id="sym-1337643"></a>

## GetBlendModeString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 200 · function

```
FString GetBlendModeString(EBlendMode BlendMode)
```

AST · строки 200–203

```
202 Возвращает FString(UMaterial::GetBlendModeString(BlendMode))
```

<a id="sym-1337644"></a>

## GetMaterialShaderMapKeyString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 207 · function

```
FString GetMaterialShaderMapKeyString(const FMaterialShaderMapId & ShaderMapId,const FConservativeShaderParameters & ShaderParameters,EShaderPlatform Platform,bool bIncludeKeyStringShaderDependencies)
```

AST · строки 207–219

```
211 Объявляет — FString ShaderMapKeyString;
212 Вызывает ShaderMapKeyString.Reserve(1024 * 1024 * 2)
213 Объявляет — FMaterialKeyGeneratorContext Context(ShaderMapKeyString, Platform);
214 Вызывает Context.SetFlags(EMaterialKeyInclude::ShaderDependencies, bIncludeKeyStringShaderDependencies)
215 Вызывает RecordOrEmitMaterialShaderMapKey(Context, ShaderMapId, ShaderParameters)
216 Вызывает ShaderMapKeyString.Shrink()
218 Возвращает ShaderMapKeyString
```

<a id="sym-1337645"></a>

## RecordOrEmitMaterialShaderMapKey

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 221 · function

```
void RecordOrEmitMaterialShaderMapKey(FMaterialKeyGeneratorContext & Context,const FMaterialShaderMapId & ShaderMapId,const FConservativeShaderParameters & ShaderParameters)
```

AST · строки 221–227

```
224 Вызывает check(!Context.IsLoading())
225 Вызывает RecordOrEmitMaterialShaderMapKey(Context, const_cast<FMaterialShaderMapId&>(ShaderMapId), const_cast<FConservativeShaderParameters&>(ShaderParameters))
```

<a id="sym-1337646"></a>

## RecordOrEmitMaterialShaderMapKey

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 233 · function

```
void RecordOrEmitMaterialShaderMapKey(FMaterialKeyGeneratorContext & Context,FMaterialShaderMapId & ShaderMapId,FConservativeShaderParameters & ShaderParameters)
```

AST · строки 233–318

```
236 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RecordOrEmitMaterialShaderMapKey)
238 Объявляет — FName Format = Context.GetShaderFormat();
239 Объявляет — EShaderPlatform Platform = Context.GetShaderPlatform();
242 Вызывает check(!(Context.IsRecording() && Context.IsEmitting()))
244 Если (Context.IsRecording())
246   Вызывает Context.RecordObjectStart("ShaderMapId")
247   Вызывает ShaderMapId.RecordAndEmit(Context)
248   Вызывает Context.RecordObjectEnd()
250   Вызывает Context.RecordObjectStart("ShaderParameters")
251   Вызывает ShaderParameters.Record(Context)
252   Вызывает Context.RecordObjectEnd()
254 Иначе
256   Объявляет — FShaderKeyGenerator& KeyGen = Context.GetKeyGenIfEmittingChecked();
258   Вызывает KeyGen.AppendDebugText(TEXTVIEW("MATSM_"))
259   Вызывает KeyGen.Append(GetMaterialShaderMapDDCGuid())
260   Вызывает KeyGen.AppendSeparator()
262   Вызывает KeyGen.Append(Format)
263   Вызывает KeyGen.AppendSeparator()
264   Вызывает KeyGen.Append(GetTargetPlatformManagerRef().ShaderFormatVersion(Format))
265   Вызывает KeyGen.AppendSeparator()
267   Если (Context.HasAllFlags(EMaterialKeyInclude::Globals))
269     Вызывает ShaderMapAppendKey(Platform, KeyGen)
271   Вызывает ShaderMapId.RecordAndEmit(Context)
273   Объявляет — FMemoryHasherBlake3 EnvHasher;
278   Перебор — for (const FShaderTypeDependency& TypeDep : ShaderMapId.ShaderTypeDependencies)
280     Объявляет — const FShaderType* ShaderType = FindShaderTypeByName(TypeDep.ShaderTypeName);
281     Если (const FMaterialShaderType* MatShaderType = ShaderType->GetMaterialShaderType())
283       Если (MatShaderType->ShouldCompilePermutation(Platform, ShaderParameters, TypeDep.PermutationId, ShaderMapId.GetPermutationFlags()))
285         Объявляет — FShaderCompilerEnvironment EnvModifications(EnvHasher);
286         Вызывает MatShaderType->SetupCompileEnvironment(Platform, ShaderParameters, TypeDep.PermutationId, ShaderMapId.GetPermutationFlags(), EnvModifications)
287         Вызывает EnvModifications.SerializeEverythingButFiles(EnvHasher)
290     Иначе
290       Если (const FMeshMaterialShaderType* MeshMatShaderType = ShaderType->GetMeshMaterialShaderType())
292         Перебор — for (const FVertexFactoryTypeDependency& VFDep : ShaderMapId.VertexFactoryTypeDependencies)
294           Объявляет — const FVertexFactoryType* VFType = FindVertexFactoryType(VFDep.VertexFactoryTypeName);
295           Объявляет — const bool bVFShouldCache = FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(Platform, ShaderParameters, VFType, ShaderType, ShaderMapId.GetPermutationFlags());
296           Объявляет — const bool bShaderShouldCache = MeshMatShaderType->ShouldCompilePermutation(Platform, ShaderParameters, VFType, TypeDep.PermutationId, ShaderMapId.GetPermutationFlags());
297           Если (bVFShouldCache && bShaderShouldCache)
299             Объявляет — FShaderCompilerEnvironment EnvModifications(EnvHasher);
300             Вызывает VFType->ModifyCompilationEnvironment(FVertexFactoryShaderPermutationParameters(Platform, ShaderParameters, VFType, ShaderType, ShaderMapId.GetPermutationFlags()), EnvModifications)
301             Вызывает MeshMatShaderType->SetupCompileEnvironment(Platform, ShaderParameters, VFType, TypeDep.PermutationId, ShaderMapId.GetPermutationFlags(), EnvModifications)
302             Вызывает EnvModifications.SerializeEverythingButFiles(EnvHasher)
307   Вызывает KeyGen.AppendDebugText(TEXTVIEW("_EMH_"))
308   Вызывает KeyGen.Append(EnvHasher.Finalize())
309   Вызывает KeyGen.AppendSeparator()
311   Если (Context.HasAllFlags(EMaterialKeyInclude::Globals))
313     Вызывает FMaterialAttributeDefinitionMap::AppendDDCKey(KeyGen)
315   Вызывает FShaderCompileUtilities::AppendGBufferDDCKey(Platform, KeyGen)
316   Вызывает FHLSLMaterialTranslator::AppendVersion(KeyGen, Platform)
```

<a id="sym-1337647"></a>

## GetMaterialShaderMapKey

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 320 · function

```
UE::DerivedData::FCacheKey GetMaterialShaderMapKey(const FStringView MaterialShaderMapKey)
```

AST · строки 320–324

```
322 Объявляет — static UE::DerivedData::FCacheBucket Bucket(ANSITEXTVIEW("MaterialShaderMap"), TEXTVIEW("MaterialShader"));
323 Возвращает {Bucket, FIoHash::HashBuffer(MakeMemoryView(FTCHARToUTF8(MaterialShaderMapKey)))}
```

<a id="sym-1337648"></a>

## GetMaterialShaderMapName

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 326 · function

```
UE::FSharedString GetMaterialShaderMapName(const FStringView MaterialPath,const FMaterialShaderMapId & ShaderMapId,const EShaderPlatform Platform)
```

AST · строки 326–335

```
328 Объявляет — FName FeatureLevelName;
329 Вызывает GetFeatureLevelName(ShaderMapId.FeatureLevel, FeatureLevelName)
330 Возвращает UE::FSharedString(WriteToString<256>(MaterialPath, TEXTVIEW(" ["), FDataDrivenShaderPlatformInfo::GetName(Platform), TEXTVIEW(", "), FeatureLevelName, TEXTVIEW(", "), LexToString(ShaderMapId.QualityLevel), TEXTVIEW("]")))
```

<a id="sym-1337649"></a>

## operator <<

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 338 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const EShaderPermutationFlags & PermutationFlags)
```

Границы Ctags · строки 338–342

```
340 Операция — Writer << static_cast<uint32>(PermutationFlags)
341 Возвращает Writer
```

<a id="sym-1337650"></a>

## LoadFromCompactBinary

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 344 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,EShaderPermutationFlags & OutPermutationFlags)
```

AST · строки 344–354

```
346 Записывает в OutPermutationFlags значение EShaderPermutationFlags::None
347 Объявляет — uint32 IntValue = Field.AsUInt32();
348 Если (Field.HasError())
350   Возвращает false
352 Записывает в OutPermutationFlags значение static_cast<EShaderPermutationFlags>(IntValue)
353 Возвращает true
```

<a id="sym-1337651"></a>

## UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking::Save

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 363 · function

```
void UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking::Save(FCbWriter & Writer) const
```

AST · строки 363–374

```
365 Вызывает Writer.BeginArray()
366 Операция — Writer << ShaderPlatform
367 Операция — Writer << ExpressionIncludes
368 Вызывает Writer.BeginObject()
369 Объявляет — FMaterialKeyGeneratorContext KeyGenContext(Writer, ShaderPlatform);
370 Вызывает KeyGenContext.RemoveFlags(EMaterialKeyInclude::Globals | EMaterialKeyInclude::UObjectData)
371 Вызывает RecordOrEmitMaterialShaderMapKey(KeyGenContext, ShaderMapId, ShaderParameters)
372 Вызывает Writer.EndObject()
373 Вызывает Writer.EndArray()
```

<a id="sym-1337652"></a>

## UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking::TryLoad

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 376 · function

```
bool UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking::TryLoad(FCbFieldView Field)
```

AST · строки 376–402

```
378 Записывает в *this значение FRecordedMaterialResourceForCooking()
380 Объявляет — FCbFieldViewIterator ElementIter = Field.CreateViewIterator();
381 Если (!LoadFromCompactBinary(ElementIter++, ShaderPlatform))
383   Возвращает false
385 Если (!LoadFromCompactBinary(ElementIter++, ExpressionIncludes))
387   Возвращает false
389 Объявляет — FCbObjectView ObjectView = ElementIter.AsObjectView();
390 Если ((ElementIter++).HasError())
392   Возвращает false
394 Объявляет — FMaterialKeyGeneratorContext KeyGenContext(ObjectView, ShaderPlatform);
395 Вызывает KeyGenContext.RemoveFlags(EMaterialKeyInclude::Globals | EMaterialKeyInclude::UObjectData)
396 Вызывает RecordOrEmitMaterialShaderMapKey(KeyGenContext, ShaderMapId, ShaderParameters)
397 Если (KeyGenContext.HasLoadError())
399   Возвращает false
401 Возвращает true
```

<a id="sym-1337653"></a>

## LoadFromCompactBinary

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 406 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::MaterialInterface::Private::FRecordedMaterialResourceForCooking & OutValue)
```

Возвращает результат OutValue.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–410

```
409 Возвращает OutValue.TryLoad(Field)
```

<a id="sym-1337654"></a>

## UE::MaterialInterface::Private::GetShaderPlatformIncrementalCookHash

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 422 · function

```
FBlake3Hash UE::MaterialInterface::Private::GetShaderPlatformIncrementalCookHash(EShaderPlatform ShaderPlatform)
```

AST · строки 422–444

```
425 Объявляет — FReadScopeLock ScopeLock(GShaderMapPlatformHashesLock);
426 Объявляет — const FBlake3Hash* ExistingHash = GShaderMapPlatformHashes.Find(ShaderPlatform);
427 Если (ExistingHash)
429   Возвращает *ExistingHash
433 Объявляет — FBlake3 Hasher;
434 Объявляет — FShaderKeyGenerator KeyGen([&Hasher](const void* Data, uint64 Size) { Hasher.Update(Data, Size); });
438 Вызывает ShaderMapAppendKey(ShaderPlatform, KeyGen)
439 Объявляет — FBlake3Hash Hash = Hasher.Finalize();
441 Объявляет — FWriteScopeLock ScopeLock(GShaderMapPlatformHashesLock);
442 Вызывает GShaderMapPlatformHashes.FindOrAdd(ShaderPlatform, Hash)
443 Возвращает Hash
```

<a id="sym-1337655"></a>

## UE::MaterialInterface::Private::GetShaderPlatformIncrementalCookHash::__anon0ecdfd4f0202

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 435 · function

```
UE::MaterialInterface::Private::GetShaderPlatformIncrementalCookHash::__anon0ecdfd4f0202(const void* Data, uint64 Size)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [&Hasher]
436 Вызывает Hasher.Update(Data, Size)
```

<a id="sym-1337656"></a>

## UE::MaterialInterface::Private::HashMaterialStaticClassDependenciesForCook

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 446 · function

```
void UE::MaterialInterface::Private::HashMaterialStaticClassDependenciesForCook(FAppendToClassSchemaContext & Context)
```

AST · строки 446–481

```
448 Вызывает Context.Update(&GetMaterialShaderMapDDCGuid(), sizeof(GetMaterialShaderMapDDCGuid()))
450 Объявляет — FShaderKeyGenerator KeyGen([&Context](const void* Data, uint64 Size) { Context.Update(Data, Size); });
451 Вызывает FMaterialAttributeDefinitionMap::AppendDDCKey(KeyGen)
454 Объявляет — FPlatformTypeLayoutParameters LayoutParams;
455 Вызывает LayoutParams.Append(KeyGen)
457 Объявляет — bool bSupportCookedEditorConfigValue = false;
458 Вызывает GConfig->GetBool(TEXT("CookedEditorSettings"), TEXT("bSupportCookedEditor"), bSupportCookedEditorConfigValue, GGameIni)
459 Объявляет — uint8 Byte = bSupportCookedEditorConfigValue ? 1 : 0;
460 Вызывает Context.Update(&Byte, sizeof(Byte))
462 Цикл — for (EMaterialQualityLevel::Type QualityLevel = static_cast<EMaterialQualityLevel::Type>(0); QualityLevel < EMaterialQualityLevel::Type::Num; QualityLevel = static_cast<EMaterialQualityLevel::Type>(static_cast<uint32>(QualityLevel) + 1))
466   Объявляет — TStringBuilder<32> QualityLevelName(InPlace, GetMaterialQualityLevelFName(QualityLevel));
467   Вызывает Context.Update(*QualityLevelName, QualityLevelName.Len() * sizeof((*QualityLevelName)[0]))
469 Цикл — for (ERHIFeatureLevel::Type FeatureLevel = static_cast<ERHIFeatureLevel::Type>(0); FeatureLevel < ERHIFeatureLevel::Type::Num; FeatureLevel = static_cast<ERHIFeatureLevel::Type>(static_cast<uint32>(FeatureLevel) + 1))
473   Объявляет — FName FeatureLevelName;
474   Вызывает GetFeatureLevelName(FeatureLevel, FeatureLevelName)
475   Объявляет — TStringBuilder<32> FeatureLevelNameStr(InPlace, FeatureLevelName);
476   Вызывает Context.Update(*FeatureLevelNameStr, FeatureLevelNameStr.Len() * sizeof((*FeatureLevelNameStr)[0]))
479 Объявляет — FStringView VersionString(MATERIAL_CLASS_INCREMENTALCOOK_VER);
480 Вызывает Context.Update(VersionString.GetData(), VersionString.Len() * sizeof(VersionString[0]))
```

<a id="sym-1337657"></a>

## UE::MaterialInterface::Private::HashMaterialStaticClassDependenciesForCook::__anon0ecdfd4f0302

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 450 · function

```
UE::MaterialInterface::Private::HashMaterialStaticClassDependenciesForCook::__anon0ecdfd4f0302(const void* Data, uint64 Size)
```

Лямбда AST · строки 450–450

```
450 Захват лямбды — [&Context]
450 Вызывает Context.Update(Data, Size)
```

<a id="sym-1337658"></a>

## UE::MaterialInterface::Private::HashMaterialDependenciesForCook

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 484 · function

```
void UE::MaterialInterface::Private::HashMaterialDependenciesForCook(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

AST · строки 484–527

```
486 Объявляет — int32 ArgsVersion = -1;
487 Объявляет — bool bValid = false;
489 Объявляет — TArray<FRecordedMaterialResourceForCooking> CookResources;
490 Объявляет — FCbFieldViewIterator ArgField(Args);
491 Записывает в ArgsVersion значение (ArgField++).AsInt32()
492 Если (ArgsVersion == HashMaterialDependenciesForCookArgsVersion)
494   Записывает в bValid значение LoadFromCompactBinary(ArgField++, CookResources)
496 Если (!bValid)
498   Вызывает Context.LogError(FString::Printf(TEXT("Unsupported arguments version %d."), ArgsVersion))
499   Завершает вызов без значения
502 Перебор — for (FRecordedMaterialResourceForCooking& Resource : CookResources)
504   Объявляет — FMaterialKeyGeneratorContext KeyGenContext([&Context](const void* Data, uint64 Size) { Context.Update(Data, Size); }, Resource.ShaderPlatform);
508   Вызывает KeyGenContext.RemoveFlags(EMaterialKeyInclude::Globals | EMaterialKeyInclude::UObjectData)
509   Вызывает RecordOrEmitMaterialShaderMapKey(KeyGenContext, Resource.ShaderMapId, Resource.ShaderParameters)
510   Перебор — for (const FString& FileName : Resource.ExpressionIncludes)
512     Объявляет — const FSHAHash* Hash = TryGetShaderFileHash(*FileName, Resource.ShaderPlatform);
513     Если (!Hash)
515       Вызывает Context.LogError(FString::Printf(TEXT("Could not find file %s for hashing."), *FileName))
516       Переходит к следующей итерации — continue;
518     Вызывает Context.Update(&Hash->Hash, sizeof(Hash->Hash))
520   Объявляет — const FMaterialShaderMapLayout& Layout = AcquireMaterialShaderMapLayout(Resource.ShaderPlatform, GetShaderPermutationFlags(Resource.ShaderMapId.LayoutParams), Resource.ShaderParameters);
522   Вызывает Context.Update(&Layout.ShaderCompileHash.Hash, sizeof(Layout.ShaderCompileHash.Hash))
524   Объявляет — FBlake3Hash ShaderMapPlatformHash = GetShaderPlatformIncrementalCookHash(Resource.ShaderPlatform);
525   Вызывает Context.Update(&ShaderMapPlatformHash.GetBytes(), sizeof(ShaderMapPlatformHash.GetBytes()))
```

<a id="sym-1337659"></a>

## UE::MaterialInterface::Private::HashMaterialDependenciesForCook::__anon0ecdfd4f0402

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 505 · function

```
UE::MaterialInterface::Private::HashMaterialDependenciesForCook::__anon0ecdfd4f0402(const void* Data, uint64 Size)
```

Лямбда AST · строки 505–507

```
504 Захват лямбды — [&Context]
506 Вызывает Context.Update(Data, Size)
```

<a id="sym-1337660"></a>

## UE::MaterialInterface::Private::UE_COOK_DEPENDENCY_FUNCTION

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 529 · prototype

```
UE::MaterialInterface::Private::UE_COOK_DEPENDENCY_FUNCTION(HashMaterialDependenciesForCook,UE::MaterialInterface::Private::HashMaterialDependenciesForCook)
```

[Одноимённые определения макроса](macros.md#macro-1910)

<a id="sym-1337661"></a>

## UE::MaterialInterface::Private::RecordMaterialDependenciesForCook

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 531 · function

```
void UE::MaterialInterface::Private::RecordMaterialDependenciesForCook(UE::Cook::FCookEventContext CookContext,TConstArrayView<FMaterialResourceForCooking> Resources)
```

AST · строки 531–579

```
534 Объявляет — const ITargetPlatform* TargetPlatform = CookContext.GetTargetPlatform();
535 Вызывает check(TargetPlatform)
537 Объявляет — TArray<FRecordedMaterialResourceForCooking> RecordedResources;
538 Вызывает RecordedResources.Reserve(Resources.Num())
541 Объявляет — TArray<FMaterialResourceForCooking> SortedResources(Resources);
542 Вызывает Algo::Sort(SortedResources, [](const FMaterialResourceForCooking& A, const FMaterialResourceForCooking& B) { return static_cast<uint32>(A.Platform) < static_cast<uint32>(B.Platform); })
549 Перебор — for (const FMaterialResourceForCooking& ResourceForCooking : SortedResources)
551   Объявляет — const FMaterialResource& Resource = *ResourceForCooking.Resource;
553   Объявляет — FRecordedMaterialResourceForCooking& RecordedResource = RecordedResources.Emplace_GetRef();
554   Записывает в RecordedResource.ShaderPlatform значение ResourceForCooking.Platform
555   Записывает в RecordedResource.ShaderParameters значение FConservativeShaderParameters(&Resource)
557   Объявляет — EMaterialKeyInclude IncludeFlags = EMaterialKeyInclude::All & ~EMaterialKeyInclude::Globals;
558   Вызывает Resource.BuildShaderMapId(RecordedResource.ShaderMapId, TargetPlatform, IncludeFlags)
561   Объявляет — TSet<FString>& ExpressionIncludes = Resource.GetCachedExpressionData().EditorOnlyData->ExpressionIncludeFilePaths;
563   Вызывает RecordedResource.ExpressionIncludes.Reserve(ExpressionIncludes.Num())
564   Перебор — for (const FString& FilePath : ExpressionIncludes)
566     Вызывает RecordedResource.ExpressionIncludes.Add(FilePath)
572 Объявляет — FCbWriter Writer;
573 Операция — Writer << HashMaterialDependenciesForCookArgsVersion
574 Операция — Writer << RecordedResources
576 Вызывает CookContext.AddLoadBuildDependency( UE::Cook::FCookDependency::Function( UE_COOK_DEPENDENCY_FUNCTION_CALL(HashMaterialDependenciesForCook), Writer.Save()))
```

<a id="sym-1337662"></a>

## UE::MaterialInterface::Private::RecordMaterialDependenciesForCook::__anon0ecdfd4f0502

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 543 · function

```
UE::MaterialInterface::Private::RecordMaterialDependenciesForCook::__anon0ecdfd4f0502(const FMaterialResourceForCooking& A, const FMaterialResourceForCooking& B)
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — []
544 Возвращает static_cast<uint32>(A.Platform) < static_cast<uint32>(B.Platform)
```

<a id="sym-1337663"></a>

## UE::MaterialTranslatorUtils::GetVTAddressMode

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 586 · function

```
const TCHAR * UE::MaterialTranslatorUtils::GetVTAddressMode(TextureAddress Address)
```

AST · строки 586–595

```
588 Выбор ветви — switch (Address)
590   Ветка TA_Wrap
590     Возвращает TEXT("VTADDRESSMODE_WRAP")
591   Ветка TA_Clamp
591     Возвращает TEXT("VTADDRESSMODE_CLAMP")
592   Ветка TA_Mirror
592     Возвращает TEXT("VTADDRESSMODE_MIRROR")
593   Ветка default
593     Вызывает checkNoEntry()
593     Возвращает nullptr
```

<a id="sym-1337664"></a>

## UE::MaterialTranslatorUtils::GetTextureAddressForSamplerSource

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 597 · function

```
void UE::MaterialTranslatorUtils::GetTextureAddressForSamplerSource(const UTexture * InTexture,ESamplerSourceMode InSamplerSource,TextureAddress & OutStaticAddressX,TextureAddress & OutStaticAddressY,TextureAddress & OutStaticAddressZ)
```

AST · строки 597–641

```
601 Записывает в OutStaticAddressX значение TA_Wrap
602 Записывает в OutStaticAddressY значение TA_Wrap
603 Записывает в OutStaticAddressZ значение TA_Wrap
605 Если (InTexture && InTexture->Source.GetNumBlocks() > 1)
609   Записывает в OutStaticAddressX значение TA_Wrap
610   Записывает в OutStaticAddressY значение TA_Wrap
611   Записывает в OutStaticAddressZ значение TA_Wrap
613 Иначе
615   Выбор ветви — switch (InSamplerSource)
617     Ветка SSM_FromTextureAsset
618       Если (InTexture)
620         Записывает в OutStaticAddressX значение InTexture->GetTextureAddressX()
621         Записывает в OutStaticAddressY значение InTexture->GetTextureAddressY()
622         Записывает в OutStaticAddressZ значение InTexture->GetTextureAddressZ()
624       Выходит из ближайшего цикла или switch — break;
625     Ветка SSM_Wrap_WorldGroupSettings
626       Записывает в OutStaticAddressX значение TA_Wrap
627       Записывает в OutStaticAddressY значение TA_Wrap
628       Записывает в OutStaticAddressZ значение TA_Wrap
629       Выходит из ближайшего цикла или switch — break;
630     Ветка SSM_Clamp_WorldGroupSettings
631     Ветка SSM_TerrainWeightmapGroupSettings
632       Записывает в OutStaticAddressX значение TA_Clamp
633       Записывает в OutStaticAddressY значение TA_Clamp
634       Записывает в OutStaticAddressZ значение TA_Clamp
635       Выходит из ближайшего цикла или switch — break;
636     Ветка default
637       Вызывает checkNoEntry()
638       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1337665"></a>

## UE::MaterialTranslatorUtils::IsLWCEnabled

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 643 · function

```
bool UE::MaterialTranslatorUtils::IsLWCEnabled()
```

AST · строки 643–648

```
645 Объявляет — static IConsoleVariable* CVarLWCIsEnabled = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MaterialEditor.LWCEnabled"));
646 Объявляет — const bool bLWCIsEnabled = CVarLWCIsEnabled ? CVarLWCIsEnabled->GetBool() : true;
647 Возвращает bLWCIsEnabled
```

<a id="sym-1337666"></a>

## UE::MaterialTranslatorUtils::GetLWCTruncateMode

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 650 · function

```
int32 UE::MaterialTranslatorUtils::GetLWCTruncateMode()
```

AST · строки 650–655

```
652 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MaterialEditor.LWCTruncateMode"));
653 Объявляет — const int32 LWCTruncateValue = CVar ? CVar->GetValueOnAnyThread() : 0;
654 Возвращает LWCTruncateValue
```

<a id="sym-1337667"></a>

## UE::MaterialTranslatorUtils::GetMaterialCommonBasis

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 657 · function

```
EMaterialCommonBasis UE::MaterialTranslatorUtils::GetMaterialCommonBasis(EMaterialVectorCoordTransformSource X)
```

AST · строки 657–672

```
659 Объявляет — static const EMaterialCommonBasis ConversionTable[] = { MCB_Tangent, // TRANSFORMSOURCE_Tangent MCB_Local, // TRANSFORMSOURCE_Local MCB_World, // TRANSFORMSOURCE_World MCB_View, // TRANSFORMSOURCE_View MCB_Camera, // TRANSFORMSOURCE_Camera MCB_MeshParticle, // TRANSFORMSOURCE_Particle MCB_Instance, // TRANSFORMSOURCE_Instance };
668 Операция — static_assert( EMaterialVectorCoordTransformSource::TRANSFORMSOURCE_MAX == UE_ARRAY_COUNT(ConversionTable), "Mapping of enum EMaterialVectorCoordTransformSource to EMaterialCommonBasis is out of sync; ConversionTable[] array needs to be updated!");
671 Возвращает ConversionTable[X]
```

<a id="sym-1337668"></a>

## UE::MaterialTranslatorUtils::GetMaterialCommonBasis

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 674 · function

```
EMaterialCommonBasis UE::MaterialTranslatorUtils::GetMaterialCommonBasis(EMaterialVectorCoordTransform X)
```

AST · строки 674–689

```
676 Объявляет — static const EMaterialCommonBasis ConversionTable[] = { MCB_Tangent, // TRANSFORM_Tangent MCB_Local, // TRANSFORM_Local MCB_World, // TRANSFORM_World MCB_View, // TRANSFORM_View MCB_Camera, // TRANSFORM_Camera MCB_MeshParticle, // TRANSFORM_Particle MCB_Instance, // TRANSFORM_Instance };
685 Операция — static_assert( EMaterialVectorCoordTransform::TRANSFORM_MAX == UE_ARRAY_COUNT(ConversionTable), "Mapping of enum EMaterialVectorCoordTransform to EMaterialCommonBasis is out of sync; ConversionTable[] array needs to be updated!");
688 Возвращает ConversionTable[X]
```

<a id="sym-1337669"></a>

## UE::MaterialTranslatorUtils::GetMaterialCommonBasis

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 691 · function

```
EMaterialCommonBasis UE::MaterialTranslatorUtils::GetMaterialCommonBasis(EMaterialPositionTransformSource X)
```

AST · строки 691–708

```
693 Объявляет — static const EMaterialCommonBasis ConversionTable[] = { MCB_Local, // TRANSFORMPOSSOURCE_Local MCB_World, // TRANSFORMPOSSOURCE_World MCB_PeriodicWorld, // TRANSFORMPOSSOURCE_PeriodicWorld MCB_TranslatedWorld, // TRANSFORMPOSSOURCE_TranslatedWorld MCB_FirstPerson, // TRANSFORMPOSSOURCE_FirstPersonTranslatedWorld MCB_View, // TRANSFORMPOSSOURCE_View MCB_Camera, // TRANSFORMPOSSOURCE_Camera MCB_MeshParticle, // TRANSFORMPOSSOURCE_Particle MCB_Instance, // TRANSFORMPOSSOURCE_Instance };
704 Операция — static_assert( EMaterialPositionTransformSource::TRANSFORMPOSSOURCE_MAX == UE_ARRAY_COUNT(ConversionTable), "Mapping of enum EMaterialPositionTransformSource to EMaterialCommonBasis is out of sync; ConversionTable[] array needs to be updated!");
707 Возвращает ConversionTable[X]
```

<a id="sym-1337670"></a>

## UE::MaterialTranslatorUtils::IsFloatPowerOfTwo

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 710 · function

```
bool UE::MaterialTranslatorUtils::IsFloatPowerOfTwo(float InValue)
```

AST · строки 710–713

```
712 Возвращает ((*reinterpret_cast<int*>(&InValue)) & 0x007FFFFF) == 0
```

<a id="sym-1337671"></a>

## UpdateMaterialShaderCompilingStats

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 720 · function

```
void UpdateMaterialShaderCompilingStats(const FMaterial * Material)
```

AST · строки 720–755

```
722 Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumTotalMaterialShaders,1)
724 Выбор ветви — switch(Material->GetBlendMode())
726   Ветка BLEND_Opaque
726     Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumOpaqueMaterialShaders,1)
726     Выходит из ближайшего цикла или switch — break;
727   Ветка BLEND_Masked
727     Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumMaskedMaterialShaders,1)
727     Выходит из ближайшего цикла или switch — break;
728   Ветка default
728     Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumTransparentMaterialShaders,1)
728     Выходит из ближайшего цикла или switch — break;
731 Объявляет — FMaterialShadingModelField ShadingModels = Material->GetShadingModels();
733 Если (ShadingModels.HasOnlyShadingModel(MSM_Unlit))
735   Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumUnlitMaterialShaders, 1)
737 Иначе
737   Если (ShadingModels.HasAnyShadingModel({ MSM_DefaultLit, MSM_Subsurface, MSM_PreintegratedSkin, MSM_ClearCoat, MSM_Cloth, MSM_SubsurfaceProfile, MSM_TwoSidedFoliage, MSM_SingleLayerWater, MSM_ThinTranslucent }))
739     Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumLitMaterialShaders, 1)
743 Если (Material->IsSpecialEngineMaterial())
745   Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumSpecialMaterialShaders,1)
747 Если (Material->IsUsedWithParticleSystem())
749   Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumParticleMaterialShaders,1)
751 Если (Material->IsUsedWithSkeletalMesh())
753   Вызывает INC_DWORD_STAT_BY(STAT_ShaderCompiling_NumSkinnedMaterialShaders,1)
```

<a id="sym-1337672"></a>

## FStaticParameterBase::AppendKeyString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 757 · function

```
void FStaticParameterBase::AppendKeyString(FString & KeyString) const
```

AST · строки 757–761

```
759 Объявляет — FShaderKeyGenerator KeyGen(KeyString);
760 Вызывает Append(KeyGen)
```

<a id="sym-1337673"></a>

## FStaticParameterBase::Append

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 763 · function

```
void FStaticParameterBase::Append(FShaderKeyGenerator & KeyGen) const
```

AST · строки 763–768

```
765 Вызывает ParameterInfo.Append(KeyGen)
766 Вызывает KeyGen.AppendBoolInt(bOverride)
767 Вызывает KeyGen.Append(ExpressionGUID)
```

<a id="sym-1337674"></a>

## FStaticSwitchParameter::AppendKeyString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 770 · function

```
void FStaticSwitchParameter::AppendKeyString(FString & KeyString) const
```

AST · строки 770–774

```
772 Объявляет — FShaderKeyGenerator KeyGen(KeyString);
773 Вызывает Append(KeyGen)
```

<a id="sym-1337675"></a>

## FStaticSwitchParameter::Append

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 776 · function

```
void FStaticSwitchParameter::Append(FShaderKeyGenerator & KeyGen) const
```

AST · строки 776–780

```
778 Вызывает FStaticParameterBase::Append(KeyGen)
779 Вызывает KeyGen.Append(Value)
```

<a id="sym-1337676"></a>

## FStaticComponentMaskParameter::AppendKeyString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 782 · function

```
void FStaticComponentMaskParameter::AppendKeyString(FString & KeyString) const
```

AST · строки 782–786

```
784 Объявляет — FShaderKeyGenerator KeyGen(KeyString);
785 Вызывает Append(KeyGen)
```

<a id="sym-1337677"></a>

## FStaticComponentMaskParameter::Append

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 788 · function

```
void FStaticComponentMaskParameter::Append(FShaderKeyGenerator & KeyGen) const
```

AST · строки 788–795

```
790 Вызывает FStaticParameterBase::Append(KeyGen)
791 Вызывает KeyGen.AppendBoolInt(R)
792 Вызывает KeyGen.AppendBoolInt(G)
793 Вызывает KeyGen.AppendBoolInt(B)
794 Вызывает KeyGen.AppendBoolInt(A)
```

<a id="sym-1337678"></a>

## FStaticTerrainLayerWeightParameter::AppendKeyString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 797 · function

```
void FStaticTerrainLayerWeightParameter::AppendKeyString(FString & KeyString) const
```

AST · строки 797–801

```
799 Объявляет — FShaderKeyGenerator KeyGen(KeyString);
800 Вызывает Append(KeyGen)
```

<a id="sym-1337679"></a>

## FStaticTerrainLayerWeightParameter::Append

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 803 · function

```
void FStaticTerrainLayerWeightParameter::Append(FShaderKeyGenerator & KeyGen) const
```

AST · строки 803–807

```
805 Вызывает KeyGen.Append(LayerName)
806 Вызывает KeyGen.Append(WeightmapIndex)
```

<a id="sym-1337680"></a>

## FStaticParameterSet::FStaticParameterSet

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 809 · prototype

```
FStaticParameterSet::FStaticParameterSet(const FStaticParameterSet & InValue)
```

Явное объявление · строки 809–809

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1337681"></a>

## FStaticParameterSet::operator =

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 811 · function

```
FStaticParameterSet & FStaticParameterSet::operator =(const FStaticParameterSet & InValue)
```

Границы Ctags · строки 811–828

```
813 Записывает в StaticSwitchParameters значение InValue.StaticSwitchParameters
814 Ветка препроцессора — #if WITH_EDITORONLY_DATA
815   Записывает в EditorOnly.StaticComponentMaskParameters значение InValue.EditorOnly.StaticComponentMaskParameters
816   Записывает в EditorOnly.TerrainLayerWeightParameters значение InValue.EditorOnly.TerrainLayerWeightParameters
818 Записывает в MaterialLayers значение InValue.MaterialLayers
819 Записывает в bHasMaterialLayers значение InValue.bHasMaterialLayers
820 Если (bHasMaterialLayers)
822   Записывает в MaterialLayers значение InValue.MaterialLayers
823   Ветка препроцессора — #if WITH_EDITORONLY_DATA
824     Записывает в EditorOnly.MaterialLayers значение InValue.EditorOnly.MaterialLayers
827 Возвращает *this
```

<a id="sym-1337682"></a>

## FStaticParameterSet::PostSerialize

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 830 · function

```
void FStaticParameterSet::PostSerialize(const FArchive & Ar)
```

AST · строки 830–856

```
832 Ветка препроцессора — #if WITH_EDITORONLY_DATA
833   Если (StaticSwitchParameters_DEPRECATED.Num() > 0)
835     Записывает в EditorOnly.StaticSwitchParameters_DEPRECATED значение MoveTemp(StaticSwitchParameters_DEPRECATED)
837   Если (EditorOnly.StaticSwitchParameters_DEPRECATED.Num() > 0)
839     Записывает в StaticSwitchParameters значение MoveTemp(EditorOnly.StaticSwitchParameters_DEPRECATED)
841   Если (StaticComponentMaskParameters_DEPRECATED.Num() > 0)
843     Записывает в EditorOnly.StaticComponentMaskParameters значение MoveTemp(StaticComponentMaskParameters_DEPRECATED)
845   Если (TerrainLayerWeightParameters_DEPRECATED.Num() > 0)
847     Записывает в EditorOnly.TerrainLayerWeightParameters значение MoveTemp(TerrainLayerWeightParameters_DEPRECATED)
850   Если (MaterialLayers.LegacySerializedEditorOnlyData)
852     Записывает в EditorOnly.MaterialLayers значение MoveTemp(*MaterialLayers.LegacySerializedEditorOnlyData)
853     Вызывает MaterialLayers.LegacySerializedEditorOnlyData.Reset()
```

<a id="sym-1337683"></a>

## FStaticParameterSet::SerializeLegacy

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 859 · function

```
void FStaticParameterSet::SerializeLegacy(FArchive & Ar)
```

AST с фрагментами · строки 859–890

```
866 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
867 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
868 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
870 Операция — Ar << EditorOnly.StaticSwitchParameters_DEPRECATED
871 Операция — Ar << EditorOnly.StaticComponentMaskParameters
872 Операция — Ar << EditorOnly.TerrainLayerWeightParameters
874 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::MaterialLayersParameterSerializationRefactor)
876   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::MaterialLayerStacksAreNotParameters)
878     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Ar << MaterialLayersParameters_DEPRECATED;
880     Если (MaterialLayersParameters_DEPRECATED.Num() > 0)
882       Записывает в bHasMaterialLayers значение true
883       Записывает в MaterialLayers значение MoveTemp(MaterialLayersParameters_DEPRECATED[0].Value.GetRuntime())
884       Записывает в EditorOnly.MaterialLayers значение MoveTemp(MaterialLayersParameters_DEPRECATED[0].Value.EditorOnly)
885       Вызывает MaterialLayersParameters_DEPRECATED.Empty()
887     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1337684"></a>

## FStaticParameterSet::UpdateLegacyTerrainLayerWeightData

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 892 · function

```
void FStaticParameterSet::UpdateLegacyTerrainLayerWeightData()
```

AST с фрагментами · строки 892–911

```
894 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 ParameterIndex = 0;
896 Цикл с условием — while (ParameterIndex < EditorOnly.TerrainLayerWeightParameters.Num())
898   Объявляет — FStaticTerrainLayerWeightParameter& TerrainParameter = EditorOnly.TerrainLayerWeightParameters[ParameterIndex];
899   Если (TerrainParameter.bOverride_DEPRECATED)
901     Записывает в TerrainParameter.LayerName значение TerrainParameter.ParameterInfo_DEPRECATED.Name
902     Операция — ParameterIndex++
904   Иначе
907     Вызывает EditorOnly.TerrainLayerWeightParameters.RemoveAt(ParameterIndex)
910 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1337685"></a>

## FStaticParameterSet::UpdateLegacyMaterialLayersData

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 913 · function

```
void FStaticParameterSet::UpdateLegacyMaterialLayersData()
```

AST с фрагментами · строки 913–924

```
915 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (MaterialLayersParameters_DEPRECATED.Num() > 0)
918 Записывает в bHasMaterialLayers значение true
919 Записывает в MaterialLayers значение MoveTemp(MaterialLayersParameters_DEPRECATED[0].Value.GetRuntime())
920 Записывает в EditorOnly.MaterialLayers значение MoveTemp(MaterialLayersParameters_DEPRECATED[0].Value.EditorOnly)
921 Вызывает MaterialLayersParameters_DEPRECATED.Empty()
923 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1337686"></a>

## FStaticParameterSet::GetMaterialLayers

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 926 · function

```
bool FStaticParameterSet::GetMaterialLayers(FMaterialLayersFunctions & OutMaterialLayers) const
```

AST · строки 926–935

```
928 Если (bHasMaterialLayers)
930   Записывает в OutMaterialLayers.GetRuntime() значение MaterialLayers
931   Записывает в OutMaterialLayers.EditorOnly значение EditorOnly.MaterialLayers
932   Возвращает true
934 Возвращает false
```

<a id="sym-1337687"></a>

## FStaticParameterSet::Validate

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 937 · function

```
void FStaticParameterSet::Validate(const FStaticParameterSetRuntimeData & Runtime,const FStaticParameterSetEditorOnlyData & EditorOnly)
```

Передаёт управление FMaterialLayersFunctions::Validate с аргументами Runtime.MaterialLayers, EditorOnly.MaterialLayers. Сам вызов записан как отдельная инструкция.

AST · строки 937–940

```
939 Вызывает FMaterialLayersFunctions::Validate(Runtime.MaterialLayers, EditorOnly.MaterialLayers)
```

<a id="sym-1337688"></a>

## FStaticParameterSet::operator ==

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 944 · function

```
bool FStaticParameterSet::operator ==(const FStaticParameterSet & ReferenceSet) const
```

AST · строки 944–994

```
946 Если (bHasMaterialLayers != ReferenceSet.bHasMaterialLayers)
948   Возвращает false
951 Если (StaticSwitchParameters.Num() != ReferenceSet.StaticSwitchParameters.Num())
953   Возвращает false
956 Ветка препроцессора — #if WITH_EDITORONLY_DATA
957   Если (EditorOnly.StaticComponentMaskParameters.Num() != ReferenceSet.EditorOnly.StaticComponentMaskParameters.Num() || EditorOnly.TerrainLayerWeightParameters.Num() != ReferenceSet.EditorOnly.TerrainLayerWeightParameters.Num())
960     Возвращает false
963   Если (EditorOnly.StaticComponentMaskParameters != ReferenceSet.EditorOnly.StaticComponentMaskParameters)
965     Возвращает false
968   Если (EditorOnly.TerrainLayerWeightParameters != ReferenceSet.EditorOnly.TerrainLayerWeightParameters)
970     Возвращает false
974 Если (StaticSwitchParameters != ReferenceSet.StaticSwitchParameters)
976   Возвращает false
979 Если (bHasMaterialLayers)
981   Если (MaterialLayers != ReferenceSet.MaterialLayers)
983     Возвращает false
985   Ветка препроцессора — #if WITH_EDITORONLY_DATA
986     Если (EditorOnly.MaterialLayers != ReferenceSet.EditorOnly.MaterialLayers)
988       Возвращает false
993 Возвращает true
```

<a id="sym-1337689"></a>

## FStaticParameterSet::SortForEquivalent

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 996 · function

```
void FStaticParameterSet::SortForEquivalent()
```

AST · строки 996–1003

```
998 Вызывает StaticSwitchParameters.Sort([](const FStaticSwitchParameter& A, const FStaticSwitchParameter& B) { return B.ExpressionGUID < A.ExpressionGUID; })
999 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1000   Вызывает EditorOnly.StaticComponentMaskParameters.Sort([](const FStaticComponentMaskParameter& A, const FStaticComponentMaskParameter& B) { return B.ExpressionGUID < A.ExpressionGUID; })
1001   Вызывает EditorOnly.TerrainLayerWeightParameters.Sort([](const FStaticTerrainLayerWeightParameter& A, const FStaticTerrainLayerWeightParameter& B) { return B.LayerName.LexicalLess(A.LayerName); })
```

<a id="sym-1337690"></a>

## FStaticParameterSet::SortForEquivalent::__anon0ecdfd4f0602

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 998 · function

```
FStaticParameterSet::SortForEquivalent::__anon0ecdfd4f0602(const FStaticSwitchParameter& A, const FStaticSwitchParameter& B)
```

Лямбда AST · строки 998–998

```
998 Захват лямбды — []
998 Возвращает B.ExpressionGUID < A.ExpressionGUID
```

<a id="sym-1337691"></a>

## FStaticParameterSet::SortForEquivalent::__anon0ecdfd4f0702

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1000 · function

```
FStaticParameterSet::SortForEquivalent::__anon0ecdfd4f0702(const FStaticComponentMaskParameter& A, const FStaticComponentMaskParameter& B)
```

Лямбда AST · строки 1000–1000

```
1000 Захват лямбды — []
1000 Возвращает B.ExpressionGUID < A.ExpressionGUID
```

<a id="sym-1337692"></a>

## FStaticParameterSet::SortForEquivalent::__anon0ecdfd4f0802

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1001 · function

```
FStaticParameterSet::SortForEquivalent::__anon0ecdfd4f0802(const FStaticTerrainLayerWeightParameter& A, const FStaticTerrainLayerWeightParameter& B)
```

Лямбда AST · строки 1001–1001

```
1001 Захват лямбды — []
1001 Возвращает B.LayerName.LexicalLess(A.LayerName)
```

<a id="sym-1337693"></a>

## FStaticParameterSet::Equivalent

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1005 · function

```
bool FStaticParameterSet::Equivalent(const FStaticParameterSet & ReferenceSet) const
```

AST · строки 1005–1031

```
1007 Если (bHasMaterialLayers != ReferenceSet.bHasMaterialLayers)
1009   Возвращает false
1012 Если (StaticSwitchParameters.Num() != ReferenceSet.StaticSwitchParameters.Num())
1014   Возвращает false
1017 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1018   Если (EditorOnly.StaticComponentMaskParameters.Num() != ReferenceSet.EditorOnly.StaticComponentMaskParameters.Num() || EditorOnly.TerrainLayerWeightParameters.Num() != ReferenceSet.EditorOnly.TerrainLayerWeightParameters.Num())
1021     Возвращает false
1026 Объявляет — FStaticParameterSet Temp1 = *this;
1027 Объявляет — FStaticParameterSet Temp2 = ReferenceSet;
1028 Вызывает Temp1.SortForEquivalent()
1029 Вызывает Temp2.SortForEquivalent()
1030 Возвращает (Temp1 == Temp2)
```

<a id="sym-1337694"></a>

## FStaticParameterSet::SetParameterValue

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1034 · function

```
void FStaticParameterSet::SetParameterValue(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta,EMaterialSetParameterValueFlags Flags)
```

AST · строки 1034–1043

```
1036 Объявляет — const FMaterialParameterValue& Value = Meta.Value;
1037 Выбор ветви — switch (Value.Type)
1039   Ветка EMaterialParameterType::StaticSwitch
1039     Вызывает SetStaticSwitchParameterValue(ParameterInfo, Meta.ExpressionGuid, Value.AsStaticSwitch())
1039     Выходит из ближайшего цикла или switch — break;
1040   Ветка EMaterialParameterType::StaticComponentMask
1040     Вызывает SetStaticComponentMaskParameterValue(ParameterInfo, Meta.ExpressionGuid, Value.Bool[0], Value.Bool[1], Value.Bool[2], Value.Bool[3])
1040     Выходит из ближайшего цикла или switch — break;
1041   Ветка default
1041     Вызывает checkNoEntry()
```

<a id="sym-1337695"></a>

## FStaticParameterSet::AddParametersOfType

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1045 · function

```
void FStaticParameterSet::AddParametersOfType(EMaterialParameterType Type,const TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & Values)
```

AST · строки 1045–1078

```
1047 Выбор ветви — switch (Type)
1049   Ветка EMaterialParameterType::StaticSwitch
1050     Вызывает StaticSwitchParameters.Empty(Values.Num())
1051     Перебор — for (const auto& It : Values)
1053       Объявляет — const FMaterialParameterMetadata& Meta = It.Value;
1054       Вызывает check(Meta.Value.Type == Type)
1055       Если (!Meta.bDynamicSwitchParameter)
1057         Вызывает StaticSwitchParameters.Emplace(It.Key, Meta.Value.AsStaticSwitch(), Meta.bOverride, Meta.ExpressionGuid)
1060     Выходит из ближайшего цикла или switch — break;
1061   Ветка EMaterialParameterType::StaticComponentMask
1062     Вызывает EditorOnly.StaticComponentMaskParameters.Empty(Values.Num())
1063     Перебор — for (const auto& It : Values)
1065       Объявляет — const FMaterialParameterMetadata& Meta = It.Value;
1066       Вызывает check(Meta.Value.Type == Type)
1067       Вызывает EditorOnly.StaticComponentMaskParameters.Emplace(It.Key, Meta.Value.Bool[0], Meta.Value.Bool[1], Meta.Value.Bool[2], Meta.Value.Bool[3], Meta.bOverride, Meta.ExpressionGuid)
1075     Выходит из ближайшего цикла или switch — break;
1076   Ветка default
1076     Вызывает checkNoEntry()
```

<a id="sym-1337696"></a>

## FStaticParameterSet::SetStaticSwitchParameterValue

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1080 · function

```
void FStaticParameterSet::SetStaticSwitchParameterValue(const FMaterialParameterInfo & ParameterInfo,const FGuid & ExpressionGuid,bool Value)
```

AST · строки 1080–1093

```
1082 Перебор — for (FStaticSwitchParameter& Parameter : StaticSwitchParameters)
1084   Если (Parameter.ParameterInfo == ParameterInfo)
1086     Записывает в Parameter.bOverride значение true
1087     Записывает в Parameter.Value значение Value
1088     Завершает вызов без значения
1092 Операция — new(StaticSwitchParameters) FStaticSwitchParameter(ParameterInfo, Value, true, ExpressionGuid)
```

<a id="sym-1337697"></a>

## FStaticParameterSet::SetStaticComponentMaskParameterValue

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1095 · function

```
void FStaticParameterSet::SetStaticComponentMaskParameterValue(const FMaterialParameterInfo & ParameterInfo,const FGuid & ExpressionGuid,bool R,bool G,bool B,bool A)
```

AST · строки 1095–1111

```
1097 Перебор — for (FStaticComponentMaskParameter& Parameter : EditorOnly.StaticComponentMaskParameters)
1099   Если (Parameter.ParameterInfo == ParameterInfo)
1101     Записывает в Parameter.bOverride значение true
1102     Записывает в Parameter.R значение R
1103     Записывает в Parameter.G значение G
1104     Записывает в Parameter.B значение B
1105     Записывает в Parameter.A значение A
1106     Завершает вызов без значения
1110 Операция — new(EditorOnly.StaticComponentMaskParameters) FStaticComponentMaskParameter(ParameterInfo, R, G, B, A, true, ExpressionGuid)
```

<a id="sym-1337698"></a>

## FSubstrateCompilationConfig::GetShaderMapKeyString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1117 · function

```
FString FSubstrateCompilationConfig::GetShaderMapKeyString() const
```

AST · строки 1117–1123

```
1119 Объявляет — FString SubStrateCompStr;
1120 Объявляет — FShaderKeyGenerator KeyGen(SubStrateCompStr);
1121 Вызывает Append(KeyGen)
1122 Возвращает SubStrateCompStr
```

<a id="sym-1337699"></a>

## FSubstrateCompilationConfig::Append

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1124 · function

```
void FSubstrateCompilationConfig::Append(FShaderKeyGenerator & KeyGen) const
```

AST · строки 1124–1141

```
1126 Если (bFullSimplify)
1128   Вызывает KeyGen.AppendSeparator()
1129   Вызывает KeyGen.Append(TEXT("SBSTRFS"))
1131 Если (BytesPerPixelOverride >= 0)
1133   Вызывает KeyGen.AppendSeparator()
1134   Вызывает KeyGen.Append(TEXT("SBSTRBS"))
1136 Если (ClosuresPerPixelOverride >= 0)
1138   Вызывает KeyGen.AppendSeparator()
1139   Вызывает KeyGen.Append(TEXT("SBSTRCS"))
```

<a id="sym-1337700"></a>

## FSubstrateCompilationConfig::UpdateHash

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1143 · function

```
void FSubstrateCompilationConfig::UpdateHash(FXxHash64Builder & Hasher) const
```

AST · строки 1143–1148

```
1145 Вызывает Hasher.Update((const uint8*)(&bFullSimplify), sizeof(bFullSimplify))
1146 Вызывает Hasher.Update((const uint8*)(&BytesPerPixelOverride), sizeof(BytesPerPixelOverride))
1147 Вызывает Hasher.Update((const uint8*)(&ClosuresPerPixelOverride), sizeof(ClosuresPerPixelOverride))
```

<a id="sym-1337701"></a>

## FSubstrateCompilationConfig::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1150 · function

```
void FSubstrateCompilationConfig::Serialize(FArchive & Ar)
```

AST · строки 1150–1155

```
1152 Операция — Ar << bFullSimplify
1153 Операция — Ar << BytesPerPixelOverride
1154 Операция — Ar << ClosuresPerPixelOverride
```

<a id="sym-1337702"></a>

## FMaterialShaderMapId::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1158 · function

```
void FMaterialShaderMapId::Serialize(FArchive & Ar,bool bLoadingCooked)
```

AST с фрагментами · строки 1158–1337

```
1160 Вызывает SCOPED_LOADTIMER(FMaterialShaderMapId_Serialize)
1166 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
1167 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
1168 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
1169 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
1171 Объявляет — const bool bIsLegacyPackage = Ar.UEVer() < VER_UE4_PURGED_FMATERIAL_COMPILE_OUTPUTS;
1174 Вызывает check(!Ar.IsSaving() || IsContentValid())
1176 Ветка препроцессора — #if WITH_EDITOR
1177   Объявляет — const bool bIsSavingCooked = Ar.IsSaving() && Ar.IsCooking();
1178   Записывает в bIsCookedId значение bLoadingCooked
1180   Если (!bIsSavingCooked && !bLoadingCooked)
1182     Объявляет — uint32 UsageInt = Usage;
1183     Операция — Ar << UsageInt
1184     Записывает в Usage значение (EMaterialShaderMapUsage::Type)UsageInt
1186     Если (Usage == EMaterialShaderMapUsage::MaterialExportCustomOutput)
1188       Операция — Ar << UsageCustomOutput
1191     Операция — Ar << BaseMaterialId
1195 Если (!bIsLegacyPackage)
1197   Операция — static_assert(sizeof(QualityLevel) == 1, "If you change the size of QualityLevel, you must adjust this serialization code and bump MATERIALSHADERMAP_DERIVEDDATA_VER");
1198   Операция — Ar << (uint8&)QualityLevel
1199   Операция — Ar << (int32&)FeatureLevel
1201 Иначе
1203   Объявляет — uint8 LegacyQualityLevel;
1204   Операция — Ar << LegacyQualityLevel
1207 Ветка препроцессора — #if WITH_EDITOR
1208   Если (!bIsSavingCooked && !bLoadingCooked)
1210     Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MaterialShaderMapIdSerialization)
1213       Объявляет — FStaticParameterSet ParameterSet;
1214       Вызывает ParameterSet.SerializeLegacy(Ar)
1215       Вызывает UpdateFromParameterSet(ParameterSet)
1217     Иначе
1219       Операция — Ar << StaticSwitchParameters
1220       Операция — Ar << StaticComponentMaskParameters
1221       Операция — Ar << TerrainLayerWeightParameters
1222       Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::MaterialLayerStacksAreNotParameters)
1224         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FStaticMaterialLayersParameter::ID> MaterialLayersParameterIDs;
1226         Операция — Ar << MaterialLayersParameterIDs
1227         Если (MaterialLayersParameterIDs.Num() > 0)
1229           Записывает в MaterialLayersId значение MoveTemp(MaterialLayersParameterIDs[0].Functions)
1231         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1233       Иначе
1235         Операция — Ar << MaterialLayersId
1239     Операция — Ar << ReferencedFunctions
1241     Если (Ar.UEVer() >= VER_UE4_COLLECTIONS_IN_SHADERMAPID)
1243       Операция — Ar << ReferencedParameterCollections
1246     Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::AddedMaterialSharedInputs && Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::RemovedMaterialSharedInputCollection)
1249       Объявляет — TArray<FGuid> Deprecated;
1250       Операция — Ar << Deprecated
1253     Операция — Ar << ShaderTypeDependencies
1254     Если (!bIsLegacyPackage)
1256       Операция — Ar << ShaderPipelineTypeDependencies
1258     Операция — Ar << VertexFactoryTypeDependencies
1260     Если (!bIsLegacyPackage)
1262       Операция — Ar << TextureReferencesHash
1264     Иначе
1266       Объявляет — FSHAHash LegacyHash;
1267       Операция — Ar << LegacyHash
1268       Записывает в TextureReferencesHash значение 0u
1271     Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::AddedMaterialExpressionIncludesHash)
1273       Операция — Ar << ExpressionIncludesHash
1275     Иначе
1277       Записывает в ExpressionIncludesHash значение 0u
1280     Если (Ar.UEVer() >= VER_UE4_MATERIAL_INSTANCE_BASE_PROPERTY_OVERRIDES)
1282       Операция — Ar << BasePropertyOverridesHash
1284     Иначе
1286       Записывает в BasePropertyOverridesHash значение 0u
1289     Если (!bIsLegacyPackage)
1291       Операция — Ar << bUsingNewHLSLGenerator
1292       Операция — Ar << PreferredShaderCodeFormat
1293       Операция — Ar << ExternalCodeReferencesHash
1294       Операция — Ar << BaseMaterialPathHash
1296     Иначе
1298       Записывает в bUsingNewHLSLGenerator значение false
1299       Записывает в PreferredShaderCodeFormat значение NAME_None
1300       Записывает в ExternalCodeReferencesHash значение 0u
1301       Записывает в BaseMaterialPathHash значение 0u
1309   Иначе
1311     Если (bIsSavingCooked)
1314       Записывает в CookedShaderMapIdHash значение GetMaterialHash()
1315       Вызывает checkf(CookedShaderMapIdHash != 0u, TEXT("Tried to save an invalid shadermap id hash during cook"))
1318     Операция — Ar << CookedShaderMapIdHash
1320   Ветка препроцессора — #else
1322     Операция — Ar << CookedShaderMapIdHash
1323     Вызывает checkf(CookedShaderMapIdHash != 0u, TEXT("Loaded an invalid cooked shadermap id hash"))
1326 Если (!bIsLegacyPackage)
1328   Операция — Ar << LayoutParams
1330 Иначе
1332   Вызывает LayoutParams.InitializeForCurrent()
1336 Вызывает check(!Ar.IsLoading() || IsContentValid())
```

<a id="sym-1337703"></a>

## FMaterialShaderMapId::GetMaterialHash

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1341 · function

```
uint64 FMaterialShaderMapId::GetMaterialHash(bool bWithStaticParameters) const
```

AST · строки 1341–1416

```
1343 Вызывает check(IsContentValid())
1344 Объявляет — FXxHash64Builder HashState;
1346 Вызывает HashState.Update((const uint8*)&Usage, sizeof(Usage))
1347 Если (Usage == EMaterialShaderMapUsage::MaterialExportCustomOutput)
1349   Вызывает HashState.Update(*UsageCustomOutput, UsageCustomOutput.NumBytesWithoutNull())
1352 Вызывает HashState.Update((const uint8*)&BaseMaterialId, sizeof(BaseMaterialId))
1354 Объявляет — FString QualityLevelString;
1355 Вызывает GetMaterialQualityLevelName(QualityLevel, QualityLevelString)
1356 Вызывает HashState.Update(*QualityLevelString, QualityLevelString.NumBytesWithoutNull())
1358 Вызывает HashState.Update((const uint8*)&FeatureLevel, sizeof(FeatureLevel))
1362 Если (bWithStaticParameters)
1364   Перебор — for (const FStaticSwitchParameter& StaticSwitchParameter : StaticSwitchParameters)
1366     Вызывает StaticSwitchParameter.UpdateHash(HashState)
1369 Перебор — for (const FStaticComponentMaskParameter& StaticComponentMaskParameter : StaticComponentMaskParameters)
1371   Вызывает StaticComponentMaskParameter.UpdateHash(HashState)
1373 Перебор — for (const FStaticTerrainLayerWeightParameter& StaticTerrainLayerWeightParameter : TerrainLayerWeightParameters)
1375   Вызывает StaticTerrainLayerWeightParameter.UpdateHash(HashState)
1377 Если (MaterialLayersId)
1379   Вызывает MaterialLayersId->UpdateHash(HashState)
1382 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < ReferencedFunctions.Num(); FunctionIndex++)
1384   Вызывает HashState.Update((const uint8*)&ReferencedFunctions[FunctionIndex], sizeof(ReferencedFunctions[FunctionIndex]))
1387 Цикл — for (int32 CollectionIndex = 0; CollectionIndex < ReferencedParameterCollections.Num(); CollectionIndex++)
1389   Вызывает HashState.Update((const uint8*)&ReferencedParameterCollections[CollectionIndex], sizeof(ReferencedParameterCollections[CollectionIndex]))
1392 Цикл — for (int32 VertexFactoryIndex = 0; VertexFactoryIndex < VertexFactoryTypeDependencies.Num(); VertexFactoryIndex++)
1394   Вызывает HashState.Update((const uint8*)&VertexFactoryTypeDependencies[VertexFactoryIndex].VFSourceHash, sizeof(VertexFactoryTypeDependencies[VertexFactoryIndex].VFSourceHash))
1397 Вызывает HashState.Update((const uint8*)&TextureReferencesHash, sizeof(TextureReferencesHash))
1399 Вызывает HashState.Update((const uint8*)&ExpressionIncludesHash, sizeof(ExpressionIncludesHash))
1401 Вызывает HashState.Update((const uint8*)&BasePropertyOverridesHash, sizeof(BasePropertyOverridesHash))
1403 Вызывает HashState.Update((const uint8*)&bUsingNewHLSLGenerator, sizeof(bUsingNewHLSLGenerator))
1405 Если (PreferredShaderCodeFormat != NAME_None)
1407   Объявляет — const FString PreferredShaderCodeFormatString = PreferredShaderCodeFormat.ToString();
1408   Вызывает HashState.Update((const uint8*)PreferredShaderCodeFormatString.GetCharArray().GetData(), PreferredShaderCodeFormatString.GetCharArray().NumBytes())
1411 Вызывает HashState.Update((const uint8*)&ExternalCodeReferencesHash, sizeof(ExternalCodeReferencesHash))
1413 Вызывает SubstrateCompilationConfig.UpdateHash(HashState)
1415 Возвращает HashState.Finalize().Hash
```

<a id="sym-1337704"></a>

## FMaterialShaderMapId::Equals

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1425 · function

```
bool FMaterialShaderMapId::Equals(const FMaterialShaderMapId & ReferenceSet,bool bWithStaticParameters) const
```

AST с фрагментами · строки 1425–1587

```
1428 Вызывает check(IsContentValid() && ReferenceSet.IsContentValid())
1430 Ветка препроцессора — #if WITH_EDITOR
1431   Если (IsCookedId() != ReferenceSet.IsCookedId())
1433     Возвращает false
1436   Если (bUsingNewHLSLGenerator != ReferenceSet.bUsingNewHLSLGenerator)
1438     Возвращает false
1441   Если (PreferredShaderCodeFormat != ReferenceSet.PreferredShaderCodeFormat)
1443     Возвращает false
1446   Если (SubstrateCompilationConfig != ReferenceSet.SubstrateCompilationConfig)
1448     Возвращает false
1451   Если (!IsCookedId())
1453     Если (BaseMaterialId != ReferenceSet.BaseMaterialId)
1455       Возвращает false
1458   Фрагмент с неоднозначным синтаксисом — else
1461 Если (CookedShaderMapIdHash != ReferenceSet.CookedShaderMapIdHash)
1463   Возвращает false
1467 Ветка препроцессора — #if WITH_EDITOR
1468   Если (Usage != ReferenceSet.Usage || UsageCustomOutput != ReferenceSet.UsageCustomOutput)
1471     Возвращает false
1475 Если (QualityLevel != ReferenceSet.QualityLevel || FeatureLevel != ReferenceSet.FeatureLevel)
1478   Возвращает false
1481 Если (LayoutParams != ReferenceSet.LayoutParams)
1483   Возвращает false
1486 Ветка препроцессора — #if WITH_EDITOR
1487   Если (!IsCookedId())
1489     Если ((bWithStaticParameters && StaticSwitchParameters.Num() != ReferenceSet.StaticSwitchParameters.Num()) || StaticComponentMaskParameters.Num() != ReferenceSet.StaticComponentMaskParameters.Num() || TerrainLayerWeightParameters.Num() != ReferenceSet.TerrainLayerWeightParameters.Num() || ReferencedFunctions.Num() != ReferenceSet.ReferencedFunctions.Num() || ReferencedParameterCollections.Num() != ReferenceSet.ReferencedParameterCollections.Num() || ShaderTypeDependencies.Num() != ReferenceSet.ShaderTypeDependencies.Num() || ShaderPipelineTypeDependencies.Num() != ReferenceSet.ShaderPipelineTypeDependencies.Num() || VertexFactoryTypeDependencies.Num() != ReferenceSet.VertexFactoryTypeDependencies.Num())
1498       Возвращает false
1501     Если ((bWithStaticParameters && StaticSwitchParameters != ReferenceSet.StaticSwitchParameters) || StaticComponentMaskParameters != ReferenceSet.StaticComponentMaskParameters || TerrainLayerWeightParameters != ReferenceSet.TerrainLayerWeightParameters || MaterialLayersId != ReferenceSet.MaterialLayersId)
1506       Возвращает false
1509     Цикл — for (int32 RefFunctionIndex = 0; RefFunctionIndex < ReferenceSet.ReferencedFunctions.Num(); RefFunctionIndex++)
1511       Объявляет — const FGuid& ReferenceGuid = ReferenceSet.ReferencedFunctions[RefFunctionIndex];
1513       Если (ReferencedFunctions[RefFunctionIndex] != ReferenceGuid)
1515         Возвращает false
1519     Цикл — for (int32 RefCollectionIndex = 0; RefCollectionIndex < ReferenceSet.ReferencedParameterCollections.Num(); RefCollectionIndex++)
1521       Объявляет — const FGuid& ReferenceGuid = ReferenceSet.ReferencedParameterCollections[RefCollectionIndex];
1523       Если (ReferencedParameterCollections[RefCollectionIndex] != ReferenceGuid)
1525         Возвращает false
1529     Цикл — for (int32 ShaderIndex = 0; ShaderIndex < ShaderTypeDependencies.Num(); ShaderIndex++)
1531       Объявляет — const FShaderTypeDependency& ShaderTypeDependency = ShaderTypeDependencies[ShaderIndex];
1533       Если (ShaderTypeDependency != ReferenceSet.ShaderTypeDependencies[ShaderIndex])
1535         Возвращает false
1539     Цикл — for (int32 ShaderPipelineIndex = 0; ShaderPipelineIndex < ShaderPipelineTypeDependencies.Num(); ShaderPipelineIndex++)
1541       Объявляет — const FShaderPipelineTypeDependency& ShaderPipelineTypeDependency = ShaderPipelineTypeDependencies[ShaderPipelineIndex];
1543       Если (ShaderPipelineTypeDependency != ReferenceSet.ShaderPipelineTypeDependencies[ShaderPipelineIndex])
1545         Возвращает false
1549     Цикл — for (int32 VFIndex = 0; VFIndex < VertexFactoryTypeDependencies.Num(); VFIndex++)
1551       Объявляет — const FVertexFactoryTypeDependency& VFDependency = VertexFactoryTypeDependencies[VFIndex];
1553       Если (VFDependency != ReferenceSet.VertexFactoryTypeDependencies[VFIndex])
1555         Возвращает false
1559     Если (TextureReferencesHash != ReferenceSet.TextureReferencesHash)
1561       Возвращает false
1564     Если (ExpressionIncludesHash != ReferenceSet.ExpressionIncludesHash)
1566       Возвращает false
1569     Если (BasePropertyOverridesHash != ReferenceSet.BasePropertyOverridesHash)
1571       Возвращает false
1574     Если (ExternalCodeReferencesHash != ReferenceSet.ExternalCodeReferencesHash)
1576       Возвращает false
1579     Если (BaseMaterialPathHash != ReferenceSet.BaseMaterialPathHash)
1581       Возвращает false
1586 Возвращает true
```

<a id="sym-1337705"></a>

## FMaterialShaderMapId::IsContentValid

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1590 · function

```
bool FMaterialShaderMapId::IsContentValid() const
```

AST · строки 1590–1615

```
1592 Ветка препроцессора — #if WITH_EDITOR
1593   Если (!LayoutParams.IsInitialized())
1595     Возвращает false
1599   Перебор — for (const FStaticSwitchParameter& StaticSwitchParameter : StaticSwitchParameters)
1601     Если (StaticSwitchParameter.bOverride != false)
1603       Возвращает false
1606   Перебор — for (const FStaticComponentMaskParameter& StaticComponentMaskParameter : StaticComponentMaskParameters)
1608     Если (StaticComponentMaskParameter.bOverride != false)
1610       Возвращает false
1614 Возвращает true
```

<a id="sym-1337706"></a>

## FMaterialShaderMapId::UpdateFromParameterSet

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1619 · function

```
void FMaterialShaderMapId::UpdateFromParameterSet(const FStaticParameterSet & StaticParameters)
```

AST · строки 1619–1662

```
1621 Операция — struct FStaticParameterCompare { bool operator()(const FStaticParameterBase& Lhs, const FStaticParameterBase& Rhs) const { if (Lhs.ParameterInfo.Association != Rhs.ParameterInfo.Association) return Lhs.ParameterInfo.Association < Rhs.ParameterInfo.Association; else if (Lhs.ParameterInfo.Index != Rhs.ParameterInfo.Index) return Lhs.ParameterInfo.Index < Rhs.ParameterInfo.Index; else return Lhs.ParameterInfo.Name.LexicalLess(Rhs.ParameterInfo.Name); } }
1631 Операция — struct FStaticTerrainLayerWeightParameterCompare { bool operator()(const FStaticTerrainLayerWeightParameter& Lhs, const FStaticTerrainLayerWeightParameter& Rhs) const { return Lhs.LayerName.LexicalLess(Rhs.LayerName); } }
1639 Записывает в StaticSwitchParameters значение StaticParameters.StaticSwitchParameters
1640 Записывает в StaticComponentMaskParameters значение StaticParameters.EditorOnly.StaticComponentMaskParameters
1641 Записывает в TerrainLayerWeightParameters значение StaticParameters.EditorOnly.TerrainLayerWeightParameters
1642 Если (StaticParameters.bHasMaterialLayers)
1644   Записывает в MaterialLayersId значение StaticParameters.MaterialLayers.GetID(StaticParameters.EditorOnly.MaterialLayers)
1648 Вызывает StaticSwitchParameters.Sort(FStaticParameterCompare())
1649 Вызывает StaticComponentMaskParameters.Sort(FStaticParameterCompare())
1650 Вызывает TerrainLayerWeightParameters.Sort(FStaticTerrainLayerWeightParameterCompare())
1654 Перебор — for (FStaticSwitchParameter& StaticSwitchParameter : StaticSwitchParameters)
1656   Записывает в StaticSwitchParameter.bOverride значение false
1658 Перебор — for (FStaticComponentMaskParameter& StaticComponentMaskParameter : StaticComponentMaskParameters)
1660   Записывает в StaticComponentMaskParameter.bOverride значение false
```

<a id="sym-1337707"></a>

## FMaterialShaderMapId::UpdateFromParameterSet::FStaticParameterCompare::operator ()

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1623 · function

```
bool FMaterialShaderMapId::UpdateFromParameterSet::FStaticParameterCompare::operator ()(const FStaticParameterBase & Lhs,const FStaticParameterBase & Rhs) const
```

AST · строки 1623–1628

```
1625 Если (Lhs.ParameterInfo.Association != Rhs.ParameterInfo.Association)
1625   Возвращает Lhs.ParameterInfo.Association < Rhs.ParameterInfo.Association
1626 Иначе
1626   Если (Lhs.ParameterInfo.Index != Rhs.ParameterInfo.Index)
1626     Возвращает Lhs.ParameterInfo.Index < Rhs.ParameterInfo.Index
1627   Иначе
1627     Возвращает Lhs.ParameterInfo.Name.LexicalLess(Rhs.ParameterInfo.Name)
```

<a id="sym-1337708"></a>

## FMaterialShaderMapId::UpdateFromParameterSet::FStaticTerrainLayerWeightParameterCompare::operator ()

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1633 · function

```
bool FMaterialShaderMapId::UpdateFromParameterSet::FStaticTerrainLayerWeightParameterCompare::operator ()(const FStaticTerrainLayerWeightParameter & Lhs,const FStaticTerrainLayerWeightParameter & Rhs) const
```

Возвращает результат Lhs.LayerName.LexicalLess с аргументами Rhs.LayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1633–1636

```
1635 Возвращает Lhs.LayerName.LexicalLess(Rhs.LayerName)
```

<a id="sym-1337709"></a>

## GetTypeHash

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1664 · function

```
uint32 GetTypeHash(FPlatformTypeLayoutParameters Params)
```

Возвращает результат HashCombine с аргументами Params.Flags, Params.MaxFieldAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1664–1664

```
1664 Возвращает HashCombine(Params.Flags, Params.MaxFieldAlignment)
```

<a id="sym-1337710"></a>

## FMaterialShaderMapId::AppendStaticParameters

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1666 · function

```
void FMaterialShaderMapId::AppendStaticParameters(FShaderKeyGenerator & KeyGen) const
```

AST · строки 1666–1680

```
1668 Перебор — for (const FStaticSwitchParameter& StaticSwitchParameter : StaticSwitchParameters)
1670   Вызывает StaticSwitchParameter.Append(KeyGen)
1672 Перебор — for (const FStaticComponentMaskParameter& StaticComponentMaskParameter : StaticComponentMaskParameters)
1674   Вызывает StaticComponentMaskParameter.Append(KeyGen)
1676 Перебор — for (const FStaticTerrainLayerWeightParameter& StaticTerrainLayerWeightParameter : TerrainLayerWeightParameters)
1678   Вызывает StaticTerrainLayerWeightParameter.Append(KeyGen)
```

<a id="sym-1337711"></a>

## FMaterialShaderMapId::AppendKeyString

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1682 · function

```
void FMaterialShaderMapId::AppendKeyString(FString & KeyString,bool bIncludeSourceAndMaterialState,bool bIncludeKeyStringShaderDependencies) const
```

AST · строки 1682–1688

```
1684 Объявляет — FMaterialKeyGeneratorContext Context(KeyString, EShaderPlatform::SP_NumPlatforms);
1685 Вызывает Context.SetFlags(EMaterialKeyInclude::SourceAndMaterialState, bIncludeSourceAndMaterialState)
1686 Вызывает Context.SetFlags(EMaterialKeyInclude::ShaderDependencies, bIncludeKeyStringShaderDependencies)
1687 Вызывает const_cast<FMaterialShaderMapId&>(*this).RecordAndEmit(Context)
```

<a id="sym-1337712"></a>

## FMaterialShaderMapId::RecordAndEmit

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1692 · function

```
void FMaterialShaderMapId::RecordAndEmit(FMaterialKeyGeneratorContext & Context)
```

AST · строки 1692–1834

```
1694 Вызывает check(Context.IsLoading() || IsContentValid())
1695 Если (Context.HasAllFlags(EMaterialKeyInclude::SourceAndMaterialState | EMaterialKeyInclude::UObjectData))
1697   Вызывает Context.RecordAndEmit("BaseMaterialId", BaseMaterialId)
1698   Вызывает Context.EmitSeparator()
1701 Если (Context.HasAllFlags(EMaterialKeyInclude::UObjectData))
1703   Вызывает Context.Record("QualityLevel", QualityLevel)
1704   Вызывает Context.Emit(GetMaterialQualityLevelFName(QualityLevel))
1705   Вызывает Context.EmitSeparator()
1707   Вызывает Context.Record("FeatureLevel", FeatureLevel)
1708   Объявляет — FName FeatureLevelName;
1709   Вызывает GetFeatureLevelName(FeatureLevel, FeatureLevelName)
1710   Вызывает Context.Emit(FeatureLevelName)
1711   Вызывает Context.EmitSeparator()
1714 Вызывает Context.RecordAndEmit("LayoutParams", LayoutParams)
1715 Вызывает Context.RecordAndEmit("BaseMaterialPathHash", BaseMaterialPathHash)
1718 Вызывает check(!Context.HasAllFlags(EMaterialKeyInclude::UObjectData) || !Context.IsRecording())
1719 Если (Context.HasAllFlags(EMaterialKeyInclude::UObjectData) && Context.IsEmitting())
1721   Объявляет — FShaderKeyGenerator& KeyGen = Context.GetKeyGenIfEmittingChecked();
1722   Вызывает AppendStaticParameters(KeyGen)
1724   Если (MaterialLayersId)
1726     Вызывает MaterialLayersId->Append(KeyGen)
1729   Вызывает KeyGen.AppendSeparator()
1730   Вызывает KeyGen.Append(static_cast<int32>(Usage))
1731   Вызывает KeyGen.AppendSeparator()
1733   Если (Usage == EMaterialShaderMapUsage::MaterialExportCustomOutput)
1735     Вызывает KeyGen.Append(UsageCustomOutput)
1736     Вызывает KeyGen.AppendSeparator()
1739   Если (Context.HasAllFlags(EMaterialKeyInclude::SourceAndMaterialState))
1742     Вызывает ::Append(KeyGen, ReferencedFunctions)
1746 Если (Context.HasAllFlags(EMaterialKeyInclude::Globals))
1748   Объявляет — const FSHAHash LayoutHash = GetShaderTypeLayoutHash(StaticGetTypeLayoutDesc<FMaterialShaderMapContent>(), LayoutParams);
1749   Вызывает Context.EmitSeparator()
1750   Вызывает Context.Emit(LayoutHash)
1751   Вызывает Context.EmitSeparator()
1754 Вызывает Context.EmitSeparator()
1756 Если (Context.HasAllFlags(EMaterialKeyInclude::SourceAndMaterialState | EMaterialKeyInclude::UObjectData))
1758   Вызывает Context.RecordAndEmit("ReferencedParameterCollections", ReferencedParameterCollections)
1763 Вызывает Context.Record("ShaderTypeDependencies", ShaderTypeDependencies)
1764 Вызывает Context.Record("ShaderPipelineTypeDependencies", ShaderPipelineTypeDependencies)
1765 Вызывает Context.Record("VertexFactoryTypeDependencies", VertexFactoryTypeDependencies)
1766 Вызывает Context.PostLoad([this, ShaderPlatform=Context.GetShaderPlatform()]() { for (FShaderTypeDependency& Value : ShaderTypeDependencies) { Value.RefreshCachedSourceHash(ShaderPlatform); } for (FShaderPipelineTypeDependency& Value : ShaderPipelineTypeDependencies) { Value.RefreshCachedSourceHash(ShaderPlatform); } for (FVertexFactoryTypeDependency& Value : VertexFactoryTypeDependencies) { Value.RefreshCachedSourceHash(ShaderPlatform); } })
1781 Если (Context.HasAllFlags(EMaterialKeyInclude::ShaderDependencies) && Context.IsEmitting())
1783   Объявляет — FShaderKeyGenerator& KeyGen = Context.GetKeyGenIfEmittingChecked();
1784   Вызывает AppendShaderDependencies( KeyGen, MakeArrayView(ShaderTypeDependencies), MakeArrayView(ShaderPipelineTypeDependencies), MakeArrayView(VertexFactoryTypeDependencies), LayoutParams, Context.HasAllFlags(EMaterialKeyInclude::SourceAndMaterialState))
1795 Вызывает check(!Context.HasAllFlags(EMaterialKeyInclude::UObjectData) || !Context.IsRecording())
1796 Если (Context.HasAllFlags(EMaterialKeyInclude::UObjectData))
1798   Вызывает Context.RecordAndEmit("TextureReferencesHash", TextureReferencesHash)
1799   Вызывает Context.RecordAndEmit("ExpressionIncludesHash", ExpressionIncludesHash)
1800   Вызывает Context.RecordAndEmit("BasePropertyOverridesHash", BasePropertyOverridesHash)
1801   Вызывает Context.RecordAndEmit("ExternalCodeReferencesHash", ExternalCodeReferencesHash)
1804 Вызывает Context.RecordAndEmit("bUsingNewHLSLGenerator", bUsingNewHLSLGenerator)
1806 Если (PreferredShaderCodeFormat != NAME_None)
1808   Вызывает Context.RecordAndEmit("PreferredShaderCodeFormat", PreferredShaderCodeFormat)
1812 Вызывает check(!Context.HasAllFlags(EMaterialKeyInclude::UObjectData) || !Context.IsRecording())
1813 Если (Context.HasAllFlags(EMaterialKeyInclude::UObjectData) && Context.IsEmitting())
1815   Объявляет — FShaderKeyGenerator& KeyGen = Context.GetKeyGenIfEmittingChecked();
1816   Вызывает SubstrateCompilationConfig.Append(KeyGen)
1821 Объявляет — uint32 MiscFlags = 0;
1822 Если (UseMaterialVSUniformBuffer())
1824   Обновляет MiscFlags операцией |= с 1 << 0
1827 Если (GAllowSkipAlphaComputationForMaterialBlend)
1829   Обновляет MiscFlags операцией |= с 1 << 1
1832 Вызывает Context.Emit(MiscFlags)
```

<a id="sym-1337713"></a>

## FMaterialShaderMapId::RecordAndEmit::__anon0ecdfd4f0902

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1767 · function

```
FMaterialShaderMapId::RecordAndEmit::__anon0ecdfd4f0902()
```

Лямбда AST · строки 1767–1780

```
1766 Захват лямбды — [this, ShaderPlatform=Context.GetShaderPlatform()]
1768 Перебор — for (FShaderTypeDependency& Value : ShaderTypeDependencies)
1770   Вызывает Value.RefreshCachedSourceHash(ShaderPlatform)
1772 Перебор — for (FShaderPipelineTypeDependency& Value : ShaderPipelineTypeDependencies)
1774   Вызывает Value.RefreshCachedSourceHash(ShaderPlatform)
1776 Перебор — for (FVertexFactoryTypeDependency& Value : VertexFactoryTypeDependencies)
1778   Вызывает Value.RefreshCachedSourceHash(ShaderPlatform)
```

<a id="sym-1337714"></a>

## FMaterialShaderMapId::SetShaderDependencies

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1836 · function

```
void FMaterialShaderMapId::SetShaderDependencies(const TArray<FShaderType * > & ShaderTypes,const TArray<const FShaderPipelineType * > & ShaderPipelineTypes,const TArray<FVertexFactoryType * > & VFTypes,EShaderPlatform ShaderPlatform)
```

AST · строки 1836–1868

```
1838 Если (!FPlatformProperties::RequiresCookedData() && AllowShaderCompiling())
1840   Перебор — for (const FShaderType* ShaderType : ShaderTypes)
1842     Объявляет — FShaderTypeDependency Dependency;
1843     Записывает в Dependency.ShaderTypeName значение ShaderType->GetHashedName()
1844     Записывает в Dependency.SourceHash значение ShaderType->GetSourceHash(ShaderPlatform)
1845     Цикл — for (int32 Id = 0; Id < ShaderType->GetPermutationCount(); ++Id)
1847       Записывает в Dependency.PermutationId значение Id
1848       Вызывает ShaderTypeDependencies.Add(Dependency)
1852   Перебор — for (const FVertexFactoryType* VFType : VFTypes)
1854     Объявляет — FVertexFactoryTypeDependency Dependency;
1855     Записывает в Dependency.VertexFactoryTypeName значение VFType->GetHashedName()
1856     Записывает в Dependency.VFSourceHash значение VFType->GetSourceHash(ShaderPlatform)
1857     Вызывает VertexFactoryTypeDependencies.Add(Dependency)
1860   Перебор — for (const FShaderPipelineType* Pipeline : ShaderPipelineTypes)
1862     Объявляет — FShaderPipelineTypeDependency Dependency;
1863     Записывает в Dependency.ShaderPipelineTypeName значение Pipeline->GetHashedName()
1864     Записывает в Dependency.StagesSourceHash значение Pipeline->GetSourceHash(ShaderPlatform)
1865     Вызывает ShaderPipelineTypeDependencies.Add(Dependency)
```

<a id="sym-1337715"></a>

## PrepareMaterialShaderCompileJob

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1870 · function

```
void PrepareMaterialShaderCompileJob(EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,const FShaderPipelineType * ShaderPipeline,const FString & DebugGroupName,const FString & DebugDescription,const FString & DebugExtension,FShaderCompileJob * NewJob)
```

AST · строки 1870–1913

```
1881 Объявляет — const FShaderCompileJobKey& Key = NewJob->Key;
1882 Объявляет — const FMaterialShaderType* ShaderType = Key.ShaderType->AsMaterialShaderType();
1884 Записывает в NewJob->bBypassCache значение Material->IsPreview() || !Material->IsPersistent()
1885 Записывает в NewJob->Input.SharedEnvironment значение MaterialEnvironment
1886 Объявляет — FShaderCompilerEnvironment& ShaderEnvironment = NewJob->Input.Environment;
1888 Вызывает UE_LOGF(LogShaders, Verbose, "			%ls", ShaderType->GetName())
1891 Вызывает UpdateMaterialShaderCompilingStats(Material)
1893 Вызывает Material->SetupExtraCompilationSettings(NewJob->Input.ExtraSettings)
1896 Вызывает ShaderType->SetupCompileEnvironment(Platform, FCompilationShaderParameters(Material, CompilationOutput), Key.PermutationId, PermutationFlags, ShaderEnvironment)
1899 Вызывает ::GlobalBeginCompileShader( DebugGroupName, nullptr, ShaderType, ShaderPipeline, Key.PermutationId, ShaderType->GetShaderFilename(), ShaderType->GetFunctionName(), FShaderTarget(ShaderType->GetFrequency(), Platform), NewJob->Input, true, DebugDescription, DebugExtension )
```

<a id="sym-1337716"></a>

## FMaterialShaderType::BeginCompileShader

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1919 · function

```
void FMaterialShaderType::BeginCompileShader(EShaderCompileJobPriority Priority,uint32 ShaderMapJobId,int32 PermutationId,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,TArray<FShaderCommonCompileJobPtr> & NewJobs,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension) const
```

AST · строки 1919–1940

```
1934 Объявляет — FShaderCompileJob* NewJob = GShaderCompilingManager->PrepareShaderCompileJob(ShaderMapJobId, FShaderCompileJobKey(this, Platform, nullptr, PermutationId), Priority);
1935 Если (NewJob)
1937   Вызывает PrepareMaterialShaderCompileJob(Platform, PermutationFlags, Material, CompilationOutput, MaterialEnvironment, nullptr, DebugGroupName, DebugDescription, DebugExtension, NewJob)
1938   Вызывает NewJobs.Add(FShaderCommonCompileJobPtr(NewJob))
```

<a id="sym-1337717"></a>

## FMaterialShaderType::BeginCompileShaderPipeline

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1942 · function

```
void FMaterialShaderType::BeginCompileShaderPipeline(EShaderCompileJobPriority Priority,uint32 ShaderMapJobId,EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,const FShaderPipelineType * ShaderPipeline,TArray<FShaderCommonCompileJobPtr> & NewJobs,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension)
```

AST · строки 1942–1969

```
1956 Вызывает check(ShaderPipeline)
1957 Вызывает UE_LOGF(LogShaders, Verbose, "	Pipeline: %ls", ShaderPipeline->GetName())
1960 Объявляет — auto* NewPipelineJob = GShaderCompilingManager->PreparePipelineCompileJob(ShaderMapJobId, FShaderPipelineCompileJobKey(ShaderPipeline, Platform, nullptr, kUniqueShaderPermutationId), Priority);
1961 Если (NewPipelineJob)
1963   Перебор — for (FShaderCompileJob* StageJob : NewPipelineJob->StageJobs)
1965     Вызывает PrepareMaterialShaderCompileJob(Platform, PermutationFlags, Material, CompilationOutput, MaterialEnvironment, ShaderPipeline, DebugGroupName, DebugDescription, DebugExtension, StageJob)
1967   Вызывает NewJobs.Add(FShaderCommonCompileJobPtr(NewPipelineJob))
```

<a id="sym-1337718"></a>

## FMaterialShaderType::FinishCompileShader

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1976 · function

```
FShader * FMaterialShaderType::FinishCompileShader(const FUniformExpressionSet & UniformExpressionSet,uint64 MaterialShaderMapHash,const FShaderCompileJob & CurrentJob,const FShaderPipelineType * ShaderPipelineType,const FString & InDebugDescription) const
```

AST · строки 1976–1996

```
1984 Вызывает check(CurrentJob.bSucceeded)
1986 Если (ShaderPipelineType && !ShaderPipelineType->ShouldOptimizeUnusedOutputs(CurrentJob.Input.Target.GetPlatform()))
1989   Записывает в ShaderPipelineType значение nullptr
1992 Объявляет — FShader* Shader = ConstructCompiled(CompiledShaderInitializerType(this, CurrentJob.Key.PermutationId, CurrentJob.Output, UniformExpressionSet, MaterialShaderMapHash, ShaderPipelineType, nullptr, InDebugDescription));
1993 Вызывает CurrentJob.Output.ParameterMap.VerifyBindingsAreComplete(GetName(), CurrentJob.Output.Target, CurrentJob.Key.VFType)
1995 Возвращает Shader
```

<a id="sym-1337719"></a>

## FMaterialShaderType::ShouldCompilePermutation

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 1999 · function

```
bool FMaterialShaderType::ShouldCompilePermutation(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,int32 PermutationId,EShaderPermutationFlags Flags) const
```

AST · строки 1999–2002

```
2001 Возвращает FShaderType::ShouldCompilePermutation(FMaterialShaderPermutationParameters(Platform, MaterialParameters, PermutationId, Flags))
```

<a id="sym-1337720"></a>

## FMaterialShaderType::ShouldCompilePipeline

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2004 · function

```
bool FMaterialShaderType::ShouldCompilePipeline(const FShaderPipelineType * ShaderPipelineType,EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,EShaderPermutationFlags Flags)
```

AST · строки 2004–2016

```
2006 Объявляет — const FMaterialShaderPermutationParameters Parameters(Platform, MaterialParameters, kUniqueShaderPermutationId, Flags);
2007 Перебор — for (const FShaderType* ShaderType : ShaderPipelineType->GetStages())
2009   Вызывает checkSlow(ShaderType->GetMaterialShaderType())
2010   Если (!ShaderType->ShouldCompilePermutation(Parameters))
2012     Возвращает false
2015 Возвращает true
```

<a id="sym-1337721"></a>

## FMaterialShaderType::SetupCompileEnvironment

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2019 · function

```
void FMaterialShaderType::SetupCompileEnvironment(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,int32 PermutationId,EShaderPermutationFlags PermutationFlags,FShaderCompilerEnvironment & Environment) const
```

AST · строки 2019–2023

```
2022 Вызывает ModifyCompilationEnvironment(FMaterialShaderPermutationParameters(Platform, MaterialParameters, PermutationId, PermutationFlags), Environment)
```

<a id="sym-1337722"></a>

## FMaterialShaderMap::FindId

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2032 · function

```
TRefCountPtr<FMaterialShaderMap> FMaterialShaderMap::FindId(const FMaterialShaderMapId & ShaderMapId,EShaderPlatform InPlatform)
```

AST · строки 2032–2039

```
2034 Объявляет — FScopeLock ScopeLock(&GIdToMaterialShaderMapCS);
2035 Вызывает check(ShaderMapId.IsValid())
2036 Объявляет — TRefCountPtr<FMaterialShaderMap> Result = GIdToMaterialShaderMap[InPlatform].FindRef(ShaderMapId);
2037 Вызывает check(Result == nullptr || (!Result->bDeletedThroughDeferredCleanup && Result->bRegistered) )
2038 Возвращает Result
```

<a id="sym-1337723"></a>

## FMaterialShaderMap::GetAllOutdatedTypes

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2042 · function

```
void FMaterialShaderMap::GetAllOutdatedTypes(TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes)
```

AST · строки 2042–2051

```
2044 Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
2045   Объявляет — FScopeLock AllMatSMAccess(&AllMaterialShaderMapsGuard);
2046   Перебор — for (const FMaterialShaderMap* ShaderMap : AllMaterialShaderMaps)
2048     Вызывает ShaderMap->GetOutdatedTypes(OutdatedShaderTypes, OutdatedShaderPipelineTypes, OutdatedFactoryTypes)
```

<a id="sym-1337724"></a>

## FMaterialShaderMap::LoadFromDerivedDataCache

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2058 · function

```
void FMaterialShaderMap::LoadFromDerivedDataCache(const FMaterial * Material,const FMaterialShaderMapId & ShaderMapId,EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,TRefCountPtr<FMaterialShaderMap> & InOutShaderMap,FString & OutDDCKeyDesc)
```

AST · строки 2058–2061

```
2060 Записывает в InOutShaderMap значение BeginLoadFromDerivedDataCache(Material, ShaderMapId, InPlatform, TargetPlatform, InOutShaderMap, OutDDCKeyDesc)->Get()
```

<a id="sym-1337725"></a>

## FMaterialShaderMapAsyncLoadContext::IsReady

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2072 · function

```
bool FMaterialShaderMapAsyncLoadContext::IsReady() const
```

Возвращает результат RequestOwner.Poll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2072–2075

```
2074 Возвращает RequestOwner.Poll()
```

<a id="sym-1337726"></a>

## FMaterialShaderMapAsyncLoadContext::Get

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2077 · function

```
TRefCountPtr<FMaterialShaderMap> FMaterialShaderMapAsyncLoadContext::Get()
```

AST с фрагментами · строки 2077–2132

```
2080 Если (!RequestOwner.Poll())
2082   Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = MaterialShaderCookStats::UsageStats.TimeAsyncWait())
2082   Операция — ;
2083   Вызывает COOK_STAT(Timer.TrackCyclesOnly())
2084   Вызывает RequestOwner.Wait()
2087 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMap::FinishLoadFromDerivedDataCache)
2088 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = MaterialShaderCookStats::UsageStats.TimeSyncWork())
2088 Операция — ;
2090 Если (LoadContext.HasData())
2092   Вызывает TRACE_COUNTER_INCREMENT(Shaders_FMaterialShaderMapDDCHits)
2094   Объявляет — int64 BytesReceived = LoadContext.GetSerializedSize();
2095   Вызывает TRACE_COUNTER_ADD(Shaders_FMaterialShaderMapDDCBytesReceived, BytesReceived)
2096   Вызывает COOK_STAT(Timer.AddHit(BytesReceived))
2098   Записывает в ShaderMap значение new FMaterialShaderMap()
2100   Вызывает ShaderMap->Serialize(LoadContext)
2102   Вызывает check(Material != nullptr)
2104   Объявляет — const FString InDataKey = GetMaterialShaderMapKeyString(ShaderMap->GetShaderMapId(), FConservativeShaderParameters(Material), Platform, true);
2106   Если (InDataKey != DataKey)
2108     Вызывает UE_LOGF(LogMaterial, Warning, "Shader map key recomputed from DDC data: %ls", *InDataKey)
2109     Вызывает UE_LOGF(LogMaterial, Warning, "Shader map key from request: %ls", *DataKey)
2110     Вызывает UE_LOGF(LogMaterial, Warning, "Cached data size %llu", BytesReceived)
2111     Вызывает checkf(false, TEXT("DDC key constructed from deserialized shadermap does not match request key!"))
2115   Вызывает ShaderMap->Register(Platform)
2117   Вызывает GShaderCompilerStats->AddDDCHit(1)
2119   Объявляет — UE::DerivedData::FCacheKey DdcKey = GetMaterialShaderMapKey(DataKey);
2120   Вызывает UE_LOGF(LogMaterial, Verbose, "Loaded shaders for %ls from DDC (key hash: %ls)", *Material->GetAssetName(), *LexToString(DdcKey.Hash))
2122 Иначе
2124   Вызывает TRACE_COUNTER_INCREMENT(Shaders_FMaterialShaderMapDDCRequests)
2126   Вызывает COOK_STAT(Timer.TrackCyclesOnly())
2128   Вызывает GShaderCompilerStats->AddDDCMiss(1)
2131 Возвращает ShaderMap
```

<a id="sym-1337727"></a>

## FMaterialShaderMap::BeginLoadFromDerivedDataCache

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2135 · function

```
TSharedRef<FMaterialShaderMap::FAsyncLoadContext> FMaterialShaderMap::BeginLoadFromDerivedDataCache(const FMaterial * Material,const FMaterialShaderMapId & ShaderMapId,EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,TRefCountPtr<FMaterialShaderMap> & InShaderMap,FString & OutDDCKeyDesc)
```

AST с фрагментами · строки 2135–2218

```
2137 Объявляет — using namespace UE::DerivedData;
2139 Объявляет — TSharedRef<FMaterialShaderMapAsyncLoadContext> Result = MakeShared<FMaterialShaderMapAsyncLoadContext>();
2141 Если (InShaderMap != nullptr)
2143   Вызывает check(InShaderMap->GetShaderPlatform() == InPlatform)
2144   Записывает в Result->ShaderMap значение InShaderMap
2146 Иначе
2149   Вложенное определение — STAT(double MaterialDDCTime = 0);
2214   Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_DDCLoading,(float)MaterialDDCTime)
2217 Возвращает Result
```

<a id="sym-1337728"></a>

## FMaterialShaderMap::BeginLoadFromDerivedDataCache::__anon0ecdfd4f0a02

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2199 · function

```
FMaterialShaderMap::BeginLoadFromDerivedDataCache::__anon0ecdfd4f0a02(FCacheGetResponse&& Response)
```

Лямбда AST · строки 2199–2211

```
2198 Захват лямбды — [Result, bCheckCache]
2200 Если (bCheckCache)
2202   Если (Response.Status == EStatus::Ok)
2204     Вызывает Result->LoadContext.ReadFromRecord(Response.Record, /* bIsPersisent */ true)
2209   Вызывает Result->RequestOwner.KeepAlive()
```

<a id="sym-1337729"></a>

## FMaterialShaderMap::SaveToDerivedDataCache

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2220 · function

```
void FMaterialShaderMap::SaveToDerivedDataCache(const FConservativeShaderParameters & ShaderParameters)
```

AST с фрагментами · строки 2220–2259

```
2222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMap::SaveToDerivedDataCache)
2223 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = MaterialShaderCookStats::UsageStats.TimeSyncWork())
2223 Операция — ;
2225 Объявляет — FShaderCacheSaveContext Ctx;
2226 Вызывает Serialize(Ctx)
2228 Объявляет — const FString DataKey = GetMaterialShaderMapKeyString(ShaderMapId, ShaderParameters, GetShaderPlatform());
2230 Объявляет — using namespace UE::DerivedData;
2231 Объявляет — FCacheKey Key = GetMaterialShaderMapKey(DataKey);
2233 Объявляет — UE::FSharedString RequestName = GetMaterialShaderMapName(GetMaterialPath(), ShaderMapId, GetShaderPlatform());
2234 Вызывает UE_LOGF(LogMaterial, Verbose, "Saved shaders for %ls to DDC (key hash: %ls)", *RequestName, *LexToString(Key.Hash))
2235 Вызывает UE_LOGF(LogMaterial, VeryVerbose, "Full DDC data key for %ls: %ls", *RequestName, *DataKey)
2237 Если (!CVarMaterialShaderMapDump->GetString().IsEmpty() && CVarMaterialShaderMapDump->GetString() == GetMaterialPath())
2239   Объявляет — TStringBuilder<256> Path;
2240   Вызывает FPathViews::Append(Path, FPaths::ProjectSavedDir(), TEXT("MaterialShaderMaps"), TEXT(""))
2241   Операция — Path << Key.Hash << ".txt"
2242   Объявляет — FArchive* DumpAr = IFileManager::Get().CreateFileWriter(*Path, FILEWRITE_Silent);
2243   Если (DumpAr)
2245     Объявляет — FTCHARToUTF8 Converter(*ToString());
2246     Вызывает DumpAr->Serialize(const_cast<UTF8CHAR*>(reinterpret_cast<const UTF8CHAR*>(Converter.Get())), Converter.Length())
2250 Объявляет — FRequestOwner AsyncOwner(EPriority::Normal);
2251 Объявляет — FRequestBarrier AsyncBarrier(AsyncOwner);
2252 Вызывает GetCache().Put({ { RequestName, Ctx.BuildCacheRecord(Key) } }, AsyncOwner)
2254 Объявляет — uint64 SerializedSize = Ctx.GetSerializedSize();
2255 Вызывает TRACE_COUNTER_ADD(Shaders_FMaterialShaderMapDDCBytesSent, SerializedSize)
2256 Вызывает COOK_STAT(Timer.AddMiss(SerializedSize))
2258 Вызывает AsyncOwner.KeepAlive()
```

<a id="sym-1337730"></a>

## FMaterialShaderMap::SaveForRemoteRecompile

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2262 · function

```
void FMaterialShaderMap::SaveForRemoteRecompile(FArchive & Ar,const TMap<FString,TArray<TRefCountPtr<FMaterialShaderMap>>> & CompiledShaderMaps)
```

AST · строки 2262–2295

```
2265 Объявляет — int32 MapSize = CompiledShaderMaps.Num();
2266 Операция — Ar << MapSize
2268 Цикл — for (TMap<FString, TArray<TRefCountPtr<FMaterialShaderMap> > >::TConstIterator It(CompiledShaderMaps); It; ++It)
2270   Объявляет — const TArray<TRefCountPtr<FMaterialShaderMap> >& ShaderMapArray = It.Value();
2272   Объявляет — FString MaterialName = It.Key();
2273   Операция — Ar << MaterialName
2275   Объявляет — int32 NumShaderMaps = ShaderMapArray.Num();
2276   Операция — Ar << NumShaderMaps
2278   Цикл — for (int32 Index = 0; Index < ShaderMapArray.Num(); Index++)
2280     Объявляет — FMaterialShaderMap* ShaderMap = ShaderMapArray[Index];
2281     Если (ShaderMap)
2283       Объявляет — uint8 bIsValid = 1;
2284       Операция — Ar << bIsValid
2285       Объявляет — FShaderSerializeContext Ctx(Ar);
2286       Вызывает ShaderMap->Serialize(Ctx)
2288     Иначе
2290       Объявляет — uint8 bIsValid = 0;
2291       Операция — Ar << bIsValid
```

<a id="sym-1337731"></a>

## FMaterialShaderMap::LoadForRemoteRecompile

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2297 · function

```
void FMaterialShaderMap::LoadForRemoteRecompile(FArchive & Ar,EShaderPlatform ShaderPlatform,TArray<UMaterialInterface * > & OutLoadedMaterials)
```

AST · строки 2297–2406

```
2299 Объявляет — TMap<FMaterialShaderMapId, TRefCountPtr<FMaterialShaderMap>> LoadedShaderMapsDictionary;
2301 Операция — struct FMaterialShaderMapData { FString MaterialName; TArray<FMaterialShaderMapId> LoadedShaderMapsIds; }
2307 Объявляет — TArray<FMaterialShaderMapData> MaterialShaderMapDataArray;
2309 Объявляет — int32 MapSize;
2310 Операция — Ar << MapSize
2312 Вызывает MaterialShaderMapDataArray.Reserve(MapSize)
2313 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MapSize; MaterialIndex++)
2315   Объявляет — FMaterialShaderMapData& MaterialShaderMapData = MaterialShaderMapDataArray.Emplace_GetRef();
2316   Операция — Ar << MaterialShaderMapData.MaterialName
2318   Объявляет — int32 ActorSeparator = MaterialShaderMapData.MaterialName.Find(TEXT(":::"));
2319   Если (ActorSeparator != INDEX_NONE)
2321     Вызывает MaterialShaderMapData.MaterialName.LeftInline(ActorSeparator)
2324   Объявляет — int32 NumShaderMaps = 0;
2325   Операция — Ar << NumShaderMaps
2327   Вызывает MaterialShaderMapData.LoadedShaderMapsIds.Reserve(NumShaderMaps)
2328   Цикл — for (int32 ShaderMapIndex = 0; ShaderMapIndex < NumShaderMaps; ShaderMapIndex++)
2330     Объявляет — uint8 bIsValid = 0;
2331     Операция — Ar << bIsValid
2333     Если (bIsValid)
2335       Объявляет — TRefCountPtr<FMaterialShaderMap> ShaderMap = new FMaterialShaderMap();
2338       Объявляет — FShaderSerializeContext Ctx(Ar);
2339       Вызывает ShaderMap->Serialize(Ctx)
2341       Вызывает LoadedShaderMapsDictionary.Add(ShaderMap->GetShaderMapId(), ShaderMap)
2342       Вызывает MaterialShaderMapData.LoadedShaderMapsIds.Add(ShaderMap->GetShaderMapId())
2347 Цикл — for (auto IterLoadedShaderMaps = LoadedShaderMapsDictionary.CreateIterator(); IterLoadedShaderMaps; ++IterLoadedShaderMaps)
2350   Вызывает IterLoadedShaderMaps.Value()->RegisterForODSC(ShaderPlatform)
2353 Вызывает check(MaterialShaderMapDataArray.Num() == MapSize)
2354 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MapSize; MaterialIndex++)
2356   Объявляет — TArray<TRefCountPtr<FMaterialShaderMap>> LoadedShaderMaps;
2357   Объявляет — const FMaterialShaderMapData& MaterialShaderMapData = MaterialShaderMapDataArray[MaterialIndex];
2358   Объявляет — const FString MaterialName = MaterialShaderMapData.MaterialName;
2361   Вызывает LoadedShaderMaps.Reserve(MaterialShaderMapData.LoadedShaderMapsIds.Num())
2362   Перебор — for (const FMaterialShaderMapId& MaterialShaderMapId : MaterialShaderMapData.LoadedShaderMapsIds)
2364     Вызывает LoadedShaderMaps.Add(LoadedShaderMapsDictionary.FindChecked(MaterialShaderMapId))
2367   Ветка препроцессора — #if WITH_ODSC
2368     Вызывает FODSCManager::RegisterMaterialShaderMaps(MaterialName, LoadedShaderMaps)
2371   Объявляет — UMaterialInterface* MatchingMaterial = FindObject<UMaterialInterface>(nullptr, *MaterialName);
2372   Если (!MatchingMaterial)
2374     Переходит к следующей итерации — continue;
2376   Вызывает OutLoadedMaterials.Add(MatchingMaterial)
2380   Цикл — for (int32 PassIndex = 0; PassIndex < 2; PassIndex++)
2382     Цикл — for (int32 ShaderMapIndex = 0; ShaderMapIndex < LoadedShaderMaps.Num(); ShaderMapIndex++)
2384       Объявляет — FMaterialShaderMap* LoadedShaderMap = LoadedShaderMaps[ShaderMapIndex];
2386       Если (LoadedShaderMap->GetShaderPlatform() == ShaderPlatform && LoadedShaderMap->GetShaderMapId().FeatureLevel == GetMaxSupportedFeatureLevel(ShaderPlatform))
2389         Объявляет — EMaterialQualityLevel::Type LoadedQualityLevel = LoadedShaderMap->GetShaderMapId().QualityLevel;
2391         Цикл — for (int32 QualityLevelIndex = 0; QualityLevelIndex < EMaterialQualityLevel::Num; QualityLevelIndex++)
2394           Если ((PassIndex == 0 && LoadedQualityLevel == EMaterialQualityLevel::Num) // Second pass: assign shader maps with a specified quality level to only the appropriate material resource || (PassIndex == 1 && QualityLevelIndex == LoadedQualityLevel))
2398             Объявляет — FMaterialResource* MaterialResource = MatchingMaterial->GetMaterialResource(ShaderPlatform, (EMaterialQualityLevel::Type)QualityLevelIndex);
2399             Вызывает MaterialResource->SetGameThreadShaderMap(LoadedShaderMap)
```

<a id="sym-1337732"></a>

## FMaterialShaderMapContent::Finalize

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2408 · function

```
void FMaterialShaderMapContent::Finalize(const FShaderMapResourceCode * Code)
```

AST · строки 2408–2421

```
2410 Объявляет — FShaderHashBuilder Hasher;
2411 Вызывает FShaderMapContent::Finalize(Code)
2412 Вызывает UpdateHash(Hasher)
2414 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : OrderedMeshShaderMaps)
2416   Вызывает MeshShaderMap->Finalize(Code)
2417   Вызывает MeshShaderMap->UpdateHash(Hasher)
2420 Записывает в ShaderContentHash значение Hasher.Finalize()
```

<a id="sym-1337733"></a>

## GetCompilingShaderMapLookup

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2425 · function

```
TMap<uint32,TRefCountPtr<FMaterialShaderMap>> & GetCompilingShaderMapLookup()
```

Границы Ctags · строки 2425–2429

```
2427 Объявляет — static TMap<uint32, TRefCountPtr<FMaterialShaderMap>> Map;
2428 Возвращает Map
```

<a id="sym-1337734"></a>

## FMaterialShaderMap::FindCompilingShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2433 · function

```
FMaterialShaderMap * FMaterialShaderMap::FindCompilingShaderMap(uint32 CompilingId)
```

AST · строки 2433–2437

```
2435 Объявляет — FReadScopeLock Locker(GCompilingShaderMapLock);
2436 Возвращает GetCompilingShaderMapLookup().FindRef(CompilingId)
```

<a id="sym-1337735"></a>

## FMaterialShaderMap::AcquireCompilingId

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2439 · function

```
uint32 FMaterialShaderMap::AcquireCompilingId(const TRefCountPtr<FSharedShaderCompilerEnvironment> & InMaterialEnvironment)
```

AST · строки 2439–2453

```
2441 Вызывает check(IsInGameThread())
2442 Если (CompilingId == 0u)
2444   Записывает в PendingCompilerEnvironment значение InMaterialEnvironment
2445   Объявляет — FWriteScopeLock Locker(GCompilingShaderMapLock);
2446   Записывает в CompilingId значение FShaderCommonCompileJob::GetNextJobId()
2447   Вызывает GetCompilingShaderMapLookup().Add(CompilingId, this)
2450 Вызывает check(PendingCompilerEnvironment == InMaterialEnvironment)
2452 Возвращает CompilingId
```

<a id="sym-1337736"></a>

## FMaterialShaderMap::ReleaseCompilingId

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2455 · function

```
void FMaterialShaderMap::ReleaseCompilingId()
```

AST · строки 2455–2474

```
2457 Вызывает check(IsInGameThread())
2458 Если (CompilingId != 0u)
2460   Объявляет — FWriteScopeLock Locker(GCompilingShaderMapLock);
2461   Вызывает check(CompilingMaterialDependencies.Num() == 0)
2462   Вызывает check(CompilingMaterialNumExternalDependencies == 0)
2463   Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
2464     Если (IsRunningCookCommandlet())
2466       Вызывает InFlightJobs.Empty()
2469   Вызывает verify(GetCompilingShaderMapLookup().Remove(CompilingId) == 1)
2470   Записывает в CompilingId значение 0
2473 Вызывает PendingCompilerEnvironment.SafeRelease()
```

<a id="sym-1337737"></a>

## FMaterialShaderMap::AddCompilingDependency

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2476 · function

```
void FMaterialShaderMap::AddCompilingDependency(FMaterial * Material)
```

AST · строки 2476–2481

```
2478 Вызывает CompilingMaterialDependencies.AddUnique(Material)
2480 Обновляет bIsPersistent операцией |= с Material->IsPersistent()
```

<a id="sym-1337738"></a>

## FMaterialShaderMap::RemoveCompilingDependency

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2483 · function

```
void FMaterialShaderMap::RemoveCompilingDependency(FMaterial * Material)
```

AST · строки 2483–2490

```
2485 Вызывает check(CompilingId != 0u)
2486 Объявляет — const int32 NumRemoved = CompilingMaterialDependencies.RemoveSingle(Material);
2487 Вызывает check(NumRemoved == 1)
2488 Вызывает checkSlow(!CompilingMaterialDependencies.Contains(Material))
2489 Вызывает CheckReleaseCompilingId()
```

<a id="sym-1337739"></a>

## FMaterialShaderMap::CheckReleaseCompilingId

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2492 · function

```
void FMaterialShaderMap::CheckReleaseCompilingId()
```

AST · строки 2492–2501

```
2494 Если (CompilingMaterialDependencies.Num() == 0 && CompilingMaterialNumExternalDependencies==0)
2496   Объявляет — const TArray<int32> CompilingIdsToCancel = { (int32)CompilingId };
2497   Вызывает GShaderCompilingManager->CancelCompilation(GetFriendlyName(), CompilingIdsToCancel)
2499   Вызывает ReleaseCompilingId()
```

<a id="sym-1337740"></a>

## FMaterialShaderMap::SubmitCompileJobs

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2503 · function

```
int32 FMaterialShaderMap::SubmitCompileJobs(uint32 CompilingShaderMapId,const FMaterial * Material,const TRefCountPtr<FSharedShaderCompilerEnvironment> & MaterialEnvironment,EShaderCompileJobPriority InPriority) const
```

AST · строки 2503–2766

```
2508 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMap::SubmitCompileJobs)
2510 Вызывает check(CompilingShaderMapId != 0u)
2511 Вызывает check(MaterialEnvironment)
2513 Объявляет — TArray<FShaderCommonCompileJobPtr> CompileJobs;
2515 Объявляет — uint32 NumShaders = 0;
2516 Объявляет — uint32 NumVertexFactories = 0;
2518 Объявляет — const EShaderPlatform ShaderPlatform = GetShaderPlatform();
2519 Объявляет — const EShaderPermutationFlags LocalPermutationFlags = ShaderMapId.GetPermutationFlags();
2521 Объявляет — const FMaterialCompilationOutput& CompilationOutput = GetCompilationOutput();
2522 Объявляет — const FCompilationShaderParameters MaterialParameters(Material, CompilationOutput);
2524 Объявляет — const FMaterialShaderMapLayout& Layout = AcquireMaterialShaderMapLayout(ShaderPlatform, LocalPermutationFlags, MaterialParameters);
2526 Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
2527   Объявляет — FString DebugExtensionStr;
2528   Объявляет — FString DebugDescriptionStr;
2530   Записывает в DebugExtensionStr значение FString::Printf(TEXT("_%08x%08x"), ShaderMapId.BaseMaterialId.A, ShaderMapId.BaseMaterialId.B)
2531   Записывает в DebugDescriptionStr значение GetDebugDescription()
2533   Объявляет — const TCHAR* DebugExtension = *DebugExtensionStr;
2534   Объявляет — const TCHAR* DebugDescription = *DebugDescriptionStr;
2536   Ветка препроцессора — #else
2537     Объявляет — const TCHAR* DebugExtension = nullptr;
2538     Объявляет — const TCHAR* DebugDescription = nullptr;
2542 Перебор — for (const FMeshMaterialShaderMapLayout& MeshLayout : Layout.MeshShaderMaps)
2544   Объявляет — const FMeshMaterialShaderMap* MeshShaderMap = GetMeshShaderMap(MeshLayout.VertexFactoryType);
2546   Объявляет — uint32 NumShadersPerVF = 0;
2547   Объявляет — TSet<FString> ShaderTypeNames;
2551   Объявляет — FPipelinedShaderFilter PipelinedShaderFilter(ShaderPlatform, MeshLayout.ShaderPipelines);
2554   Объявляет — TMap<TShaderTypePermutation<const FShaderType>, FShaderCompileJob*> SharedShaderJobs;
2555   Перебор — for (const FShaderLayoutEntry& Shader : MeshLayout.Shaders)
2557     Объявляет — FMeshMaterialShaderType* ShaderType = static_cast<FMeshMaterialShaderType*>(Shader.ShaderType);
2558     Если (!Material->ShouldCache(ShaderType, MeshLayout.VertexFactoryType))
2560       Переходит к следующей итерации — continue;
2564     Вызывает checkf(ShaderMapId.ContainsVertexFactoryType(MeshLayout.VertexFactoryType), TEXT("Material shader map %s from material %s is missing expected vertex factory type %s. Parameters Differences:\n%s"), GetFriendlyName(), *Material->GetAssetPath().ToString(), MeshLayout.VertexFactoryType->GetName(), *DescribeCompilationShaderParametersDifferences(Material, MaterialParameters))
2566     Вызывает checkf(ShaderMapId.ContainsShaderType(ShaderType, kUniqueShaderPermutationId), TEXT("Material shader map %s from material %s is missing expected shader type %s. Parameters Differences:\n%s"), GetFriendlyName(), *Material->GetAssetPath().ToString(), ShaderType->GetName(), *DescribeCompilationShaderParametersDifferences(Material, MaterialParameters))
2569     Операция — NumShadersPerVF++
2571     Если (!PipelinedShaderFilter.IsPipelinedType(ShaderType) && (!MeshShaderMap || !MeshShaderMap->HasShader(ShaderType, Shader.PermutationId)))
2574       Вызывает ShaderType->BeginCompileShader(InPriority, CompilingShaderMapId, Shader.PermutationId, ShaderPlatform, LocalPermutationFlags, Material, CompilationOutput, MaterialEnvironment, MeshLayout.VertexFactoryType, CompileJobs, Material->GetDebugGroupName(), DebugDescription, DebugExtension )
2592   Перебор — for (FShaderPipelineType* Pipeline : MeshLayout.ShaderPipelines)
2594     Если (!Material->ShouldCachePipeline(Pipeline, MeshLayout.VertexFactoryType))
2596       Переходит к следующей итерации — continue;
2599     Объявляет — auto& StageTypes = Pipeline->GetStages();
2602     Вызывает checkf(ShaderMapId.ContainsShaderPipelineType(Pipeline), TEXT("Material shader map %s from material %s missing expected pipeline type %s. Parameters Differences:\n%s"), GetFriendlyName(), *Material->GetAssetPath().ToString(), Pipeline->GetName(), *DescribeCompilationShaderParametersDifferences(Material, MaterialParameters))
2605     Вызывает checkf(ShaderMapId.ContainsVertexFactoryType(MeshLayout.VertexFactoryType), TEXT("Material shader map %s from material %s missing expected Vertex Factory type %s. Parameters Differences:\n%s"), GetFriendlyName(), *Material->GetAssetPath().ToString(), MeshLayout.VertexFactoryType->GetName(), *DescribeCompilationShaderParametersDifferences(Material, MaterialParameters))
2608     Если (Pipeline->ShouldOptimizeUnusedOutputs(ShaderPlatform))
2610       Обновляет NumShadersPerVF операцией += с StageTypes.Num()
2612       Перебор — for (auto* ShaderType : StageTypes)
2615         Вызывает checkf(ShaderMapId.ContainsShaderType(ShaderType, kUniqueShaderPermutationId), TEXT("Material shader map %s from material %s missing expected shader type %s. Parameters Differences:\n%s"), GetFriendlyName(), *Material->GetAssetPath().ToString(), ShaderType->GetName(), *DescribeCompilationShaderParametersDifferences(Material, MaterialParameters))
2621       Вызывает FMeshMaterialShaderType::BeginCompileShaderPipeline(InPriority, CompilingShaderMapId, kUniqueShaderPermutationId, ShaderPlatform, LocalPermutationFlags, Material, CompilationOutput, MaterialEnvironment, MeshLayout.VertexFactoryType, Pipeline, CompileJobs, Material->GetDebugGroupName(), DebugDescription, DebugExtension)
2636     Иначе
2639       Перебор — for (const FShaderType* ShaderType : StageTypes)
2641         Объявляет — TShaderTypePermutation<const FShaderType> ShaderTypePermutation(ShaderType, kUniqueShaderPermutationId);
2642         Объявляет — FShaderCompileJob** Job = SharedShaderJobs.Find(ShaderTypePermutation);
2643         Вызывает checkf(Job, TEXT("Couldn't find existing shared job for mesh shader %s on pipeline %s!"), ShaderType->GetName(), Pipeline->GetName())
2644         Объявляет — auto* SingleJob = (*Job)->GetSingleShaderJob();
2645         Объявляет — auto& PipelinesToShare = SingleJob->SharingPipelines.FindOrAdd(MeshLayout.VertexFactoryType);
2646         Вызывает check(!PipelinesToShare.Contains(Pipeline))
2647         Вызывает PipelinesToShare.Add(Pipeline)
2652   Обновляет NumShaders операцией += с NumShadersPerVF
2653   Если (NumShadersPerVF > 0)
2655     Вызывает UE_LOGF(LogShaders, Verbose, "			%ls - %u shaders", MeshLayout.VertexFactoryType->GetName(), NumShadersPerVF)
2656     Операция — NumVertexFactories++
2662 Объявляет — FPipelinedShaderFilter PipelinedShaderFilter(ShaderPlatform, Layout.ShaderPipelines);
2665 Объявляет — TMap<TShaderTypePermutation<const FShaderType>, FShaderCompileJob*> SharedShaderJobs;
2666 Перебор — for (const FShaderLayoutEntry& Shader : Layout.Shaders)
2668   Объявляет — FMaterialShaderType* ShaderType = static_cast<FMaterialShaderType*>(Shader.ShaderType);
2669   Если (!Material->ShouldCache(ShaderType, nullptr))
2671     Переходит к следующей итерации — continue;
2675   Вызывает checkf(ShaderMapId.ContainsShaderType(ShaderType, kUniqueShaderPermutationId), TEXT("Material shader map %s from Material %s missing expected shader type %s. Parameters Differences:\n%s"), GetFriendlyName(), *Material->GetAssetPath().ToString(), ShaderType->GetName(), *DescribeCompilationShaderParametersDifferences(Material, MaterialParameters))
2679   Объявляет — TArray<FString> ShaderErrors;
2682   Если (!PipelinedShaderFilter.IsPipelinedType(ShaderType) && !GetContent()->HasShader(ShaderType, Shader.PermutationId))
2684     Вызывает ShaderType->BeginCompileShader(InPriority, CompilingShaderMapId, Shader.PermutationId, Material, CompilationOutput, MaterialEnvironment, ShaderPlatform, LocalPermutationFlags, CompileJobs, Material->GetDebugGroupName(), DebugDescription, DebugExtension )
2698   Операция — NumShaders++
2701 Если (RHISupportsShaderPipelines(ShaderPlatform))
2703   Перебор — for (FShaderPipelineType* Pipeline : Layout.ShaderPipelines)
2705     Если (!Material->ShouldCachePipeline(Pipeline, nullptr))
2707       Переходит к следующей итерации — continue;
2710     Объявляет — auto& StageTypes = Pipeline->GetStages();
2713     Вызывает checkf(ShaderMapId.ContainsShaderPipelineType(Pipeline), TEXT("Material shader map %s from material %s missing expected pipeline type %s. Parameters Differences:\n%s"), GetFriendlyName(), *Material->GetAssetPath().ToString(), Pipeline->GetName(), *DescribeCompilationShaderParametersDifferences(Material, MaterialParameters))
2716     Если (Pipeline->ShouldOptimizeUnusedOutputs(ShaderPlatform))
2718       Обновляет NumShaders операцией += с StageTypes.Num()
2719       Вызывает FMaterialShaderType::BeginCompileShaderPipeline(InPriority, CompilingShaderMapId, ShaderPlatform, LocalPermutationFlags, Material, CompilationOutput, MaterialEnvironment, Pipeline, CompileJobs, Material->GetDebugGroupName(), DebugDescription, DebugExtension)
2732     Иначе
2735       Перебор — for (const FShaderType* ShaderType : StageTypes)
2737         Объявляет — TShaderTypePermutation<const FShaderType> ShaderTypePermutation(ShaderType, kUniqueShaderPermutationId);
2738         Объявляет — FShaderCompileJob** Job = SharedShaderJobs.Find(ShaderTypePermutation);
2739         Вызывает checkf(Job, TEXT("Couldn't find existing shared job for material shader %s on pipeline %s!"), ShaderType->GetName(), Pipeline->GetName())
2740         Объявляет — auto* SingleJob = (*Job)->GetSingleShaderJob();
2741         Объявляет — auto& PipelinesToShare = SingleJob->SharingPipelines.FindOrAdd(nullptr);
2742         Вызывает check(!PipelinesToShare.Contains(Pipeline))
2743         Вызывает PipelinesToShare.Add(Pipeline)
2749 Вызывает UE_LOGF(LogShaders, Verbose, "		%u Shaders among %u VertexFactories", NumShaders, NumVertexFactories)
2751 Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
2752   Если (IsRunningCookCommandlet())
2754     Перебор — for (const FShaderCommonCompileJobPtr& Job : CompileJobs)
2756       Объявляет — TStringBuilder<2048> JobName;
2757       Вызывает Job->AppendDebugName(JobName)
2758       Вызывает InFlightJobs.Add(Job->Hash, { JobName.ToString(), Job->JobStatusPtr })
2763 Вызывает GShaderCompilingManager->SubmitJobs(CompileJobs, Material->GetBaseMaterialPathName(), GetDebugDescription())
2765 Возвращает CompileJobs.Num()
```

<a id="sym-1337741"></a>

## FMaterialShaderMap::Compile

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2774 · function

```
void FMaterialShaderMap::Compile(FMaterial * Material,const FMaterialShaderMapId & InShaderMapId,const TRefCountPtr<FSharedShaderCompilerEnvironment> & MaterialEnvironment,const FMaterialCompilationOutput & InMaterialCompilationOutput,EShaderPlatform InPlatform,EMaterialShaderPrecompileMode PrecompileMode)
```

AST · строки 2774–2951

```
2782 Если (FPlatformProperties::RequiresCookedData())
2784   Вызывает UE_LOGF(LogMaterial, Fatal, "Trying to compile %ls at run-time, which is not supported on consoles!", *Material->GetFriendlyName())
2785   Завершает вызов без значения
2788 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMap::Compile)
2789 Вызывает check(!Material->bContainsInlineShaders)
2792 Вызывает AcquireCompilingId(MaterialEnvironment)
2794 Объявляет — FMaterialShaderMapContent* NewContent = new FMaterialShaderMapContent(InPlatform);
2795 Записывает в NewContent->MaterialCompilationOutput значение InMaterialCompilationOutput
2796 Вызывает AssignContent(NewContent)
2798 Записывает в ShaderMapId значение InShaderMapId
2799 Записывает в bIsPersistent значение Material->IsPersistent()
2802 Объявляет — const UMaterial* MaterialObject = Material->GetMaterialInterface()->GetMaterial();
2803 Если (MaterialObject && MaterialObject->MaterialDomain == EMaterialDomain::MD_PostProcess && MaterialObject->BlendableLocation != EBlendableLocation::BL_ReplacingTonemapper)
2805   Записывает в NewContent->UserSceneTextureOutput значение FScriptName(MaterialObject->UserSceneTexture)
2806   Записывает в NewContent->UserTextureDivisorX значение MaterialObject->UserTextureDivisor.X
2807   Записывает в NewContent->UserTextureDivisorY значение MaterialObject->UserTextureDivisor.Y
2808   Записывает в NewContent->ResolutionRelativeToInput значение FScriptName(MaterialObject->ResolutionRelativeToInput)
2811 Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
2814   Записывает в NewContent->FriendlyName значение Material->GetFriendlyName()
2815   Записывает в NewContent->MaterialPath значение Material->GetAssetPath().ToString()
2818   Объявляет — const FString MaterialUsage = Material->GetMaterialUsageDescription();
2819   Объявляет — FString WorkingDebugDescription = FString::Printf( TEXT("Compiling %s: Platform=%s, Usage=%s"), *NewContent->FriendlyName, *FDataDrivenShaderPlatformInfo::GetName(InPlatform).ToString(), *MaterialUsage );
2825   Цикл — for (int32 StaticSwitchIndex = 0; StaticSwitchIndex < ShaderMapId.GetStaticSwitchParameters().Num(); ++StaticSwitchIndex)
2827     Объявляет — const FStaticSwitchParameter& StaticSwitchParameter = ShaderMapId.GetStaticSwitchParameters()[StaticSwitchIndex];
2828     Обновляет WorkingDebugDescription операцией += с FString::Printf( TEXT(", StaticSwitch'%s'=%s"), *StaticSwitchParameter.ParameterInfo.ToString(), StaticSwitchParameter.Value ? TEXT("True") : TEXT("False") )
2834   Цикл — for (int32 StaticMaskIndex = 0; StaticMaskIndex < ShaderMapId.GetStaticComponentMaskParameters().Num(); ++StaticMaskIndex)
2836     Объявляет — const FStaticComponentMaskParameter& StaticComponentMaskParameter = ShaderMapId.GetStaticComponentMaskParameters()[StaticMaskIndex];
2837     Обновляет WorkingDebugDescription операцией += с FString::Printf( TEXT(", StaticMask'%s'=%s%s%s%s"), *StaticComponentMaskParameter.ParameterInfo.ToString(), StaticComponentMaskParameter.R ? TEXT("R") : TEXT(""), StaticComponentMaskParameter.G ? TEXT("G") : TEXT(""), StaticComponentMaskParameter.B ? TEXT("B") : TEXT(""), StaticComponentMaskParameter.A ? TEXT("A") : TEXT("") )
2846   Цикл — for (int32 StaticLayerIndex = 0; StaticLayerIndex < ShaderMapId.GetTerrainLayerWeightParameters().Num(); ++StaticLayerIndex)
2848     Объявляет — const FStaticTerrainLayerWeightParameter& StaticTerrainLayerWeightParameter = ShaderMapId.GetTerrainLayerWeightParameters()[StaticLayerIndex];
2849     Обновляет WorkingDebugDescription операцией += с FString::Printf( TEXT(", StaticTerrainLayer'%s'=%s"), *StaticTerrainLayerWeightParameter.LayerName.ToString(), *FString::Printf(TEXT("Weightmap%u"), StaticTerrainLayerWeightParameter.WeightmapIndex) )
2856   Если (ShaderMapId.GetMaterialLayersId())
2858     Объявляет — const FMaterialLayersFunctions::ID& MaterialLayersId = *ShaderMapId.GetMaterialLayersId();
2859     Обновляет WorkingDebugDescription операцией += с TEXT("Layers:")
2860     Объявляет — bool StartWithComma = false;
2861     Перебор — for (const auto &Layer : MaterialLayersId.LayerIDs)
2863       Обновляет WorkingDebugDescription операцией += с (StartWithComma ? TEXT(", ") : TEXT("")) + Layer.ToString()
2864       Записывает в StartWithComma значение true
2866     Обновляет WorkingDebugDescription операцией += с TEXT(", Blends:")
2867     Записывает в StartWithComma значение false
2868     Перебор — for (const auto &Blend : MaterialLayersId.BlendIDs)
2870       Обновляет WorkingDebugDescription операцией += с (StartWithComma ? TEXT(", ") : TEXT("")) + Blend.ToString()
2871       Записывает в StartWithComma значение true
2873     Обновляет WorkingDebugDescription операцией += с TEXT(", LayerStates:")
2874     Записывает в StartWithComma значение false
2875     Перебор — for (bool State : MaterialLayersId.LayerStates)
2877       Обновляет WorkingDebugDescription операцией += с (StartWithComma ? TEXT(", ") : TEXT(""))
2878       Обновляет WorkingDebugDescription операцией += с (State ? TEXT("1") : TEXT("0"))
2879       Записывает в StartWithComma значение true
2884   Если (PrecompileMode != EMaterialShaderPrecompileMode::None)
2886     Вызывает UE_LOGF(LogShaders, Verbose, "	%ls", *WorkingDebugDescription)
2888   Записывает в NewContent->DebugDescription значение *WorkingDebugDescription
2889   Ветка препроцессора — #else
2890     Объявляет — FString DebugExtension;
2893 Вызывает Material->SetCompilingShaderMap(this)
2896 Вызывает Register(InPlatform)
2899 Записывает в bCompilationFinalized значение false
2902 Записывает в bCompiledSuccessfully значение false
2904 Если (PrecompileMode != EMaterialShaderPrecompileMode::None)
2906   Объявляет — EShaderCompileJobPriority CompilePriority = EShaderCompileJobPriority::Low;
2907   Если (PrecompileMode == EMaterialShaderPrecompileMode::Synchronous)
2909     Записывает в CompilePriority значение EShaderCompileJobPriority::High
2911   Иначе
2911     Если (!Material->IsPersistent())
2914       Записывает в CompilePriority значение EShaderCompileJobPriority::Normal
2921   Если (SubmitCompileJobs(CompilingId, Material, MaterialEnvironment, CompilePriority) == 0)
2923     Вызывает RemoveCompilingDependency(Material)
2924     Если (CompilingId == 0u)
2926       Записывает в bCompilationFinalized значение true
2927       Записывает в bCompiledSuccessfully значение true
2929       Вызывает GetResourceCode()
2931       Ветка препроцессора — #if WITH_EDITOR
2932         Если (bIsPersistent)
2934           Вызывает SaveToDerivedDataCache(FConservativeShaderParameters(Material))
2943 Если (CompilingId != 0u && PrecompileMode == EMaterialShaderPrecompileMode::Synchronous && !PoolSpecialMaterialsCompileJobs())
2945   Объявляет — TArray<int32> CurrentShaderMapId;
2946   Вызывает CurrentShaderMapId.Add(CompilingId)
2947   Вызывает GShaderCompilingManager->FinishCompilation( GetFriendlyName(), CurrentShaderMapId)
```

<a id="sym-1337742"></a>

## GetPreprocessedSourceKey

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2953 · function

```
FHashedName GetPreprocessedSourceKey(const FVertexFactoryType * VertexFactoryType,const FShaderType * ShaderType,int32 PermutationId)
```

AST · строки 2953–2963

```
2955 Если (VertexFactoryType)
2957   Возвращает FHashedName(FString::Printf(TEXT("%s/%s/%d"), VertexFactoryType->GetName(), ShaderType->GetName(), PermutationId))
2959 Иначе
2961   Возвращает FHashedName(FString::Printf(TEXT("%s/%d"), ShaderType->GetName(), PermutationId))
```

<a id="sym-1337743"></a>

## FMaterialShaderMap::ProcessCompilationResultsForSingleJob

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 2965 · function

```
FShader * FMaterialShaderMap::ProcessCompilationResultsForSingleJob(FShaderCompileJob * SingleJob,const FShaderPipelineType * ShaderPipeline,uint64 MaterialShaderMapHash)
```

AST · строки 2965–3027

```
2967 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMap::ProcessCompilationResultsForSingleJob)
2969 Вызывает check(SingleJob)
2970 Объявляет — const FShaderCompileJob& CurrentJob = *SingleJob;
2971 Вызывает check(CurrentJob.Id == CompilingId)
2972 Вызывает checkf(CurrentJob.Input.Target.Platform == GetShaderPlatform(), TEXT("Job %s platform %s does not match shader map platform %s"), *CurrentJob.Input.ShaderName, *LexToString(CurrentJob.Input.Target.GetPlatform()), *LexToString(GetShaderPlatform()))
2977 Вызывает GetResourceCode()->AddShaderCompilerOutput(CurrentJob.Output, CurrentJob.Key, SingleJob->Input.GenerateDebugInfo())
2979 Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
2980   Обновляет CompileTime операцией += с SingleJob->Output.CompileTime
2982 Объявляет — FShader* Shader = nullptr;
2983 Если (CurrentJob.Key.VFType)
2985   Объявляет — const FVertexFactoryType* VertexFactoryType = CurrentJob.Key.VFType;
2986   Вызывает check(VertexFactoryType->IsUsedWithMaterials())
2987   Объявляет — FMeshMaterialShaderMap* MeshShaderMap = AcquireMeshShaderMap(VertexFactoryType);
2989   Вызывает check(MeshShaderMap)
2990   Объявляет — const FMeshMaterialShaderType* MeshMaterialShaderType = CurrentJob.Key.ShaderType->GetMeshMaterialShaderType();
2991   Вызывает check(MeshMaterialShaderType)
2992   Записывает в Shader значение MeshMaterialShaderType->FinishCompileShader(GetContent()->MaterialCompilationOutput.UniformExpressionSet, MaterialShaderMapHash, CurrentJob, ShaderPipeline, GetFriendlyName())
2993   Вызывает check(Shader)
2994   Если (!ShaderPipeline)
2997     Записывает в Shader значение MeshShaderMap->FindOrAddShader(MeshMaterialShaderType->GetHashedName(), CurrentJob.Key.PermutationId, Shader)
3000 Иначе
3002   Объявляет — const FMaterialShaderType* MaterialShaderType = CurrentJob.Key.ShaderType->GetMaterialShaderType();
3003   Вызывает check(MaterialShaderType)
3004   Записывает в Shader значение MaterialShaderType->FinishCompileShader(GetContent()->MaterialCompilationOutput.UniformExpressionSet, MaterialShaderMapHash, CurrentJob, ShaderPipeline, GetFriendlyName())
3006   Вызывает check(Shader)
3007   Если (!ShaderPipeline)
3010     Записывает в Shader значение GetMutableContent()->FindOrAddShader(MaterialShaderType->GetHashedName(), CurrentJob.Key.PermutationId, Shader)
3017 Объявляет — const FHashedName Key = GetPreprocessedSourceKey(CurrentJob.Key.VFType, CurrentJob.Key.ShaderType, CurrentJob.Key.PermutationId);
3019 Объявляет — const int32 Index = Algo::LowerBoundBy(GetMutableContent()->ShaderProcessedSource, Key, [](const FMaterialProcessedSource& Value) { return Value.Name; });
3020 Если (Index >= GetMutableContent()->ShaderProcessedSource.Num() || GetMutableContent()->ShaderProcessedSource[Index].Name != Key)
3022   Вызывает GetMutableContent()->ShaderProcessedSource.EmplaceAt(Index, Key, CurrentJob.GetFinalSourceView().GetData())
3026 Возвращает Shader
```

<a id="sym-1337744"></a>

## FMaterialShaderMap::ProcessCompilationResultsForSingleJob::__anon0ecdfd4f0b02

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3019 · function

```
FMaterialShaderMap::ProcessCompilationResultsForSingleJob::__anon0ecdfd4f0b02(const FMaterialProcessedSource& Value)
```

Лямбда AST · строки 3019–3019

```
3019 Захват лямбды — []
3019 Возвращает Value.Name
```

<a id="sym-1337745"></a>

## FMaterialShaderMap::AppendCompileStateDebugInfo

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3029 · function

```
void FMaterialShaderMap::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

AST · строки 3029–3044

```
3031 Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
3032   Вызывает check(IsRunningCookCommandlet())
3033   Перебор — for (const TPair<uint32, TPair<FString, TSharedPtr<FShaderCompileJobStatus>>>& StatusPair : InFlightJobs)
3035     Объявляет — TSharedPtr<FShaderCompileJobStatus> Status = StatusPair.Value.Value;
3036     Операция — OutDebugInfo << "Waiting on job [" << StatusPair.Value.Key << "]"
3037     Если (!Status->GetInputHash().IsZero())
3039       Операция — OutDebugInfo << " (input hash " << LexToString(Status->GetInputHash()) << ")"
3041     Операция — OutDebugInfo << "; current status is: " << LexToString(Status->GetStatus()) << ", completion method is: " << LexToString(Status->GetCompletionMethod()) << "\n"
```

<a id="sym-1337746"></a>

## FMaterialShaderMap::ProcessCompilationResults

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3046 · function

```
void FMaterialShaderMap::ProcessCompilationResults(const TArray<FShaderCommonCompileJobPtr> & InCompilationResults,int32 & InOutJobIndex,float & TimeBudget)
```

AST · строки 3046–3128

```
3048 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMap::ProcessCompilationResults)
3050 Вызывает check(!bCompilationFinalized)
3052 Объявляет — double StartTime = FPlatformTime::Seconds();
3054 Объявляет — uint64 MaterialShaderMapHash = ShaderMapId.GetMaterialHash();
3056 Тело цикла — do
3058   Объявляет — auto& BaseJob = InCompilationResults[InOutJobIndex++];
3059   Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
3060     Если (IsRunningCookCommandlet())
3062       Вызывает InFlightJobs.Remove(BaseJob->Hash)
3066   Объявляет — FShaderCompileJob* SingleJob = BaseJob->GetSingleShaderJob();
3067   Если (SingleJob)
3069     Объявляет — FShader* Shader = ProcessCompilationResultsForSingleJob(SingleJob, nullptr, MaterialShaderMapHash);
3070     Перебор — for (const auto& Pair : SingleJob->SharingPipelines)
3072       Объявляет — const FVertexFactoryType* VFType = Pair.Key;
3073       Объявляет — FShaderMapContent* ShaderMapForPipeline = GetMutableContent();
3074       Если (VFType)
3076         Записывает в ShaderMapForPipeline значение AcquireMeshShaderMap(VFType->GetHashedName())
3079       Перебор — for (const FShaderPipelineType* PipelineType : Pair.Value)
3081         Объявляет — FShaderPipeline* Pipeline = ShaderMapForPipeline->GetShaderPipeline(PipelineType);
3082         Если (!Pipeline)
3084           Записывает в Pipeline значение new FShaderPipeline(PipelineType)
3085           Вызывает ShaderMapForPipeline->AddShaderPipeline(Pipeline)
3087         Вызывает Pipeline->AddShader(Shader, SingleJob->Key.PermutationId)
3091   Иначе
3093     Объявляет — auto* PipelineJob = BaseJob->GetShaderPipelineJob();
3094     Вызывает check(PipelineJob)
3096     Объявляет — const FShaderPipelineCompileJob& CurrentJob = *PipelineJob;
3097     Вызывает check(CurrentJob.Id == CompilingId)
3099     Объявляет — const FVertexFactoryType* VertexFactoryType = CurrentJob.StageJobs[0]->GetSingleShaderJob()->Key.VFType;
3100     Объявляет — FShaderPipeline* ShaderPipeline = new FShaderPipeline(CurrentJob.Key.ShaderPipeline);
3101     Если (VertexFactoryType)
3103       Вызывает check(VertexFactoryType->IsUsedWithMaterials())
3104       Объявляет — FMeshMaterialShaderMap* MeshShaderMap = AcquireMeshShaderMap(VertexFactoryType);
3105       Вызывает check(MeshShaderMap)
3106       Записывает в ShaderPipeline значение MeshShaderMap->FindOrAddShaderPipeline(ShaderPipeline)
3108     Иначе
3110       Записывает в ShaderPipeline значение GetMutableContent()->FindOrAddShaderPipeline(ShaderPipeline)
3113     Цикл — for (int32 Index = 0; Index < CurrentJob.StageJobs.Num(); ++Index)
3115       Записывает в SingleJob значение CurrentJob.StageJobs[Index]->GetSingleShaderJob()
3116       Объявляет — FShader* Shader = ProcessCompilationResultsForSingleJob(SingleJob, PipelineJob->Key.ShaderPipeline, MaterialShaderMapHash);
3117       Записывает в Shader значение ShaderPipeline->FindOrAddShader(Shader, SingleJob->Key.PermutationId)
3118       Вызывает check(VertexFactoryType == CurrentJob.StageJobs[Index]->GetSingleShaderJob()->Key.VFType)
3120     Вызывает ShaderPipeline->Validate(CurrentJob.Key.ShaderPipeline)
3123   Объявляет — double NewStartTime = FPlatformTime::Seconds();
3124   Обновляет TimeBudget операцией -= с NewStartTime - StartTime
3125   Записывает в StartTime значение NewStartTime
3056 Условие продолжения — ((TimeBudget > 0.0f) && InOutJobIndex < InCompilationResults.Num())
```

<a id="sym-1337747"></a>

## GetMaterialShaderParametersHash

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3132 · function

```
uint64 GetMaterialShaderParametersHash(const FMaterialShaderParameters & MaterialParameters,uint64 Seed)
```

AST · строки 3132–3141

```
3134 Если (MaterialParameters.MaterialShaderTags.Num())
3136   Объявляет — uint32 ShaderTagsHash = GetArrayHash<FName>(MaterialParameters.MaterialShaderTags.GetData(), MaterialParameters.MaterialShaderTags.Num());
3137   Записывает в Seed значение Seed ^ (uint64)ShaderTagsHash
3140 Возвращает CityHash64WithSeed((char*)&static_cast<const FMaterialShaderParametersBase&>(MaterialParameters), sizeof(FMaterialShaderParametersBase), Seed)
```

<a id="sym-1337748"></a>

## FMaterialShaderMapLayoutCache::Get

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3146 · function

```
FMaterialShaderMapLayoutCache & FMaterialShaderMapLayoutCache::Get()
```

Границы Ctags · строки 3146–3150

```
3148 Объявляет — static FMaterialShaderMapLayoutCache Instance;
3149 Возвращает Instance
```

<a id="sym-1337749"></a>

## FMaterialShaderMapLayoutCache::AcquireLayout

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3152 · function

```
const FMaterialShaderMapLayout & FMaterialShaderMapLayoutCache::AcquireLayout(EShaderPlatform Platform,EShaderPermutationFlags Flags,const FMaterialShaderParameters & MaterialParameters)
```

Границы Ctags · строки 3152–3159

```
3154 Объявляет — const uint64 ParameterHash = GetMaterialShaderParametersHash(MaterialParameters, (uint64)Platform | ((uint64)Flags << 32));
3156 Объявляет — FMaterialShaderMapLayout* Layout = FindOrCreateLayout(Platform, Flags, ParameterHash, MaterialParameters);
3158 Возвращает *Layout
```

<a id="sym-1337750"></a>

## FMaterialShaderMapLayoutCache::FindOrCreateLayout

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3162 · function

```
FMaterialShaderMapLayout * FMaterialShaderMapLayoutCache::FindOrCreateLayout(const EShaderPlatform Platform,const EShaderPermutationFlags Flags,const uint64 ParameterHash,const FMaterialShaderParameters & MaterialParameters)
```

AST · строки 3162–3194

```
3164 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMapLayoutCache::FindOrCreateLayout)
3166 Объявляет — FMaterialShaderMapLayout* Layout = nullptr;
3168 Объявляет — FReadScopeLock Locker(LayoutLock);
3169 Записывает в Layout значение FindLayout(ParameterHash)
3172 Если (!Layout)
3174   Объявляет — FWriteScopeLock Locker(LayoutLock);
3177   Записывает в Layout значение FindLayout(ParameterHash)
3178   Если (!Layout)
3180     Записывает в Layout значение new FMaterialShaderMapLayout()
3181     Вызывает CreateLayout(*Layout, Platform, Flags, MaterialParameters)
3182     Записывает в Layout->Platform значение Platform
3184     Объявляет — const int32 Index = ShaderMapLayouts.Add(TUniquePtr<FMaterialShaderMapLayout>(Layout));
3185     Вызывает MaterialParameterHashes.Add(ParameterHash)
3186     Вызывает ShaderMapHashTable.Add(ParameterHash, Index)
3188     Вызывает check(MaterialParameterHashes.Num() == ShaderMapLayouts.Num())
3192 Вызывает check(Layout)
3193 Возвращает Layout
```

<a id="sym-1337751"></a>

## FMaterialShaderMapLayoutCache::FindLayout

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3196 · function

```
FMaterialShaderMapLayout * FMaterialShaderMapLayoutCache::FindLayout(uint64 ParameterHash)
```

AST · строки 3196–3206

```
3198 Цикл — for (int32 Index = ShaderMapHashTable.First(ParameterHash); ShaderMapHashTable.IsValid(Index); Index = ShaderMapHashTable.Next(Index))
3200   Если (MaterialParameterHashes[Index] == ParameterHash)
3202     Возвращает ShaderMapLayouts[Index].Get()
3205 Возвращает nullptr
```

<a id="sym-1337752"></a>

## FMaterialShaderMapLayoutCache::CreateLayout

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3208 · function

```
void FMaterialShaderMapLayoutCache::CreateLayout(FMaterialShaderMapLayout & Layout,EShaderPlatform Platform,EShaderPermutationFlags Flags,const FMaterialShaderParameters & MaterialParameters)
```

AST · строки 3208–3340

```
3210 Вызывает SCOPED_LOADTIMER(FMaterialShaderMapLayoutCache_CreateLayout)
3212 Объявляет — const TArray<FShaderType*>& SortedMaterialShaderTypes = FShaderType::GetSortedTypes(FShaderType::EShaderTypeForDynamicCast::Material);
3213 Объявляет — const TArray<FShaderType*>& SortedMeshMaterialShaderTypes = FShaderType::GetSortedTypes(FShaderType::EShaderTypeForDynamicCast::MeshMaterial);
3214 Объявляет — const TArray<FShaderPipelineType*>& SortedMaterialPipelineTypes = FShaderPipelineType::GetSortedTypes(FShaderType::EShaderTypeForDynamicCast::Material);
3215 Объявляет — const TArray<FShaderPipelineType*>& SortedMeshMaterialPipelineTypes = FShaderPipelineType::GetSortedTypes(FShaderType::EShaderTypeForDynamicCast::MeshMaterial);
3217 Объявляет — FShaderHashBuilder Hasher;
3218 Ветка препроцессора — #if WITH_EDITOR
3222   Вызывает check(AllowShaderCompiling())
3223   Объявляет — FShaderHashBuilder ShaderCompileHasher;
3226 Перебор — for (FShaderType* BaseShaderType : SortedMaterialShaderTypes)
3229   Объявляет — FMaterialShaderType* ShaderType = static_cast<FMaterialShaderType*>(BaseShaderType);
3230   Объявляет — const int32 PermutationCount = ShaderType->GetPermutationCount();
3231   Цикл — for (int32 PermutationId = 0; PermutationId < PermutationCount; ++PermutationId)
3233     Если (ShaderType->ShouldCompilePermutation(Platform, MaterialParameters, PermutationId, Flags))
3235       Вызывает Layout.Shaders.Add(FShaderLayoutEntry(ShaderType, PermutationId))
3237       Объявляет — const uint64 TypeNameHash = ShaderType->GetHashedName().GetHash();
3238       Вызывает Hasher.Update((uint8*)&TypeNameHash, sizeof(TypeNameHash))
3239       Вызывает Hasher.Update((uint8*)&PermutationId, sizeof(PermutationId))
3240       Ветка препроцессора — #if WITH_EDITOR
3241         Объявляет — const FSHAHash& Hash = ShaderType->GetSourceHash(Platform);
3242         Вызывает ShaderCompileHasher.Update((uint8*)&Hash, sizeof(Hash))
3248 Если (RHISupportsShaderPipelines(Platform))
3251   Перебор — for (FShaderPipelineType* ShaderPipelineType : SortedMaterialPipelineTypes)
3253     Если (FMaterialShaderType::ShouldCompilePipeline(ShaderPipelineType, Platform, MaterialParameters, Flags))
3255       Вызывает Layout.ShaderPipelines.Add(ShaderPipelineType)
3257       Объявляет — const uint64 TypeNameHash = ShaderPipelineType->GetHashedName().GetHash();
3258       Вызывает Hasher.Update((uint8*)&TypeNameHash, sizeof(TypeNameHash))
3259       Ветка препроцессора — #if WITH_EDITOR
3260         Объявляет — const FSHAHash& Hash = ShaderPipelineType->GetSourceHash(Platform);
3261         Вызывает ShaderCompileHasher.Update((uint8*)&Hash, sizeof(Hash))
3267 Перебор — for (FVertexFactoryType* VertexFactoryType : FVertexFactoryType::GetSortedMaterialTypes())
3269   Объявляет — FMeshMaterialShaderMapLayout* MeshLayout = nullptr;
3270   Перебор — for (FShaderType* BaseShaderType : SortedMeshMaterialShaderTypes)
3272     Объявляет — FMeshMaterialShaderType* ShaderType = static_cast<FMeshMaterialShaderType*>(BaseShaderType);
3274     Если (!FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(Platform, MaterialParameters, VertexFactoryType, ShaderType, Flags))
3276       Переходит к следующей итерации — continue;
3279     Ветка препроцессора — #if WITH_EDITOR
3280       Объявляет — const FSHAHash& VertexFactorySourceHash = VertexFactoryType->GetSourceHash(Platform);
3281       Вызывает ShaderCompileHasher.Update((uint8*)&VertexFactorySourceHash, sizeof(VertexFactorySourceHash))
3284     Объявляет — const int32 PermutationCount = ShaderType->GetPermutationCount();
3285     Цикл — for (int32 PermutationId = 0; PermutationId < PermutationCount; ++PermutationId)
3287       Если (ShaderType->ShouldCompilePermutation(Platform, MaterialParameters, VertexFactoryType, PermutationId, Flags))
3289         Если (!MeshLayout)
3291           Записывает в MeshLayout значение new(Layout.MeshShaderMaps) FMeshMaterialShaderMapLayout(VertexFactoryType)
3293         Вызывает MeshLayout->Shaders.Add(FShaderLayoutEntry(ShaderType, PermutationId))
3295         Объявляет — const uint64 TypeNameHash = ShaderType->GetHashedName().GetHash();
3296         Вызывает Hasher.Update((uint8*)&TypeNameHash, sizeof(TypeNameHash))
3297         Вызывает Hasher.Update((uint8*)&PermutationId, sizeof(PermutationId))
3298         Ветка препроцессора — #if WITH_EDITOR
3299           Объявляет — const FSHAHash& Hash = ShaderType->GetSourceHash(Platform);
3300           Вызывает ShaderCompileHasher.Update((uint8*)&Hash, sizeof(Hash))
3306   Если (RHISupportsShaderPipelines(Platform))
3308     Перебор — for (FShaderPipelineType* ShaderPipelineType : SortedMeshMaterialPipelineTypes)
3310       Если (!FMeshMaterialShaderType::ShouldCompileVertexFactoryPipeline(ShaderPipelineType, Platform, MaterialParameters, VertexFactoryType, Flags))
3312         Переходит к следующей итерации — continue;
3315       Если (FMeshMaterialShaderType::ShouldCompilePipeline(ShaderPipelineType, Platform, MaterialParameters, VertexFactoryType, Flags))
3318         Если (!MeshLayout)
3320           Записывает в MeshLayout значение new(Layout.MeshShaderMaps) FMeshMaterialShaderMapLayout(VertexFactoryType)
3322         Вызывает MeshLayout->ShaderPipelines.Add(ShaderPipelineType)
3324         Объявляет — const uint64 TypeNameHash = ShaderPipelineType->GetHashedName().GetHash();
3325         Вызывает Hasher.Update((uint8*)&TypeNameHash, sizeof(TypeNameHash))
3326         Ветка препроцессора — #if WITH_EDITOR
3327           Объявляет — const FSHAHash& Hash = ShaderPipelineType->GetSourceHash(Platform);
3328           Вызывает ShaderCompileHasher.Update((uint8*)&Hash, sizeof(Hash))
3335 Записывает в Layout.ShaderMapHash значение Hasher.Finalize()
3336 Ветка препроцессора — #if WITH_EDITOR
3337   Вызывает ShaderCompileHasher.Update((uint8*)&Layout.ShaderMapHash, sizeof(Layout.ShaderMapHash))
3338   Записывает в Layout.ShaderCompileHash значение ShaderCompileHasher.Finalize()
```

<a id="sym-1337753"></a>

## AcquireMaterialShaderMapLayout

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3348 · function

```
const FMaterialShaderMapLayout & AcquireMaterialShaderMapLayout(EShaderPlatform Platform,EShaderPermutationFlags Flags,const FMaterialShaderParameters & MaterialParameters)
```

Границы Ctags · строки 3348–3351

```
3350 Возвращает FMaterialShaderMapLayoutCache::Get().AcquireLayout(Platform, Flags, MaterialParameters)
```

<a id="sym-1337754"></a>

## FMaterialShaderMap::IsComplete

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3353 · function

```
bool FMaterialShaderMap::IsComplete(const FMaterial * Material,bool bSilent)
```

AST · строки 3353–3460

```
3355 Вызывает SCOPED_LOADTIMER(FMaterialShaderMap_IsComplete)
3357 Объявляет — const FMaterialShaderMapContent* LocalContent = GetContent();
3358 Объявляет — const EShaderPlatform Platform = LocalContent->GetShaderPlatform();
3359 Объявляет — const FMaterialCompilationOutput& CompilationOutput = GetCompilationOutput();
3360 Объявляет — const FCompilationShaderParameters MaterialParameters(Material, CompilationOutput);
3364 Объявляет — EShaderPermutationFlags Flags = ShaderMapId.GetPermutationFlags() & ~EShaderPermutationFlags::IsODSCOnly;
3365 Объявляет — const FMaterialShaderMapLayout& Layout = AcquireMaterialShaderMapLayout(Platform, Flags, MaterialParameters);
3366 Если (Layout.ShaderMapHash == LocalContent->ShaderContentHash)
3368   Возвращает true
3376 Объявляет — FPipelinedShaderFilter PipelinedShaderFilter(Platform, Layout.ShaderPipelines);
3377 Перебор — for (const FShaderLayoutEntry& Shader : Layout.Shaders)
3379   Если (!LocalContent->HasShader(Shader.ShaderType, Shader.PermutationId))
3381     Если (!PipelinedShaderFilter.IsPipelinedType(Shader.ShaderType) && Material->ShouldCache(Shader.ShaderType, nullptr))
3383       Если (!bSilent)
3385         Вызывает UE_LOGF(LogMaterial, Warning, "Incomplete material %ls, missing FMaterialShader (%ls, %d).", *Material->GetFriendlyName(), Shader.ShaderType->GetName(), Shader.PermutationId)
3387       Возвращает false
3393 Перебор — for (const FShaderPipelineType* Pipeline : Layout.ShaderPipelines)
3395   Если (!LocalContent->HasShaderPipeline(Pipeline))
3397     Если (Material->ShouldCachePipeline(Pipeline, nullptr))
3399       Если (!bSilent)
3401         Вызывает UE_LOGF(LogMaterial, Warning, "Incomplete material %ls, missing pipeline %ls.", *Material->GetFriendlyName(), Pipeline->GetName())
3403       Возвращает false
3408 Перебор — for (const FMeshMaterialShaderMapLayout& MeshLayout : Layout.MeshShaderMaps)
3410   Объявляет — FPipelinedShaderFilter PipelinedShaderFilter(Platform, MeshLayout.ShaderPipelines);
3411   Объявляет — const FMeshMaterialShaderMap* MeshShaderMap = LocalContent->GetMeshShaderMap(MeshLayout.VertexFactoryType->GetHashedName());
3413   Перебор — for (const FShaderLayoutEntry& Shader : MeshLayout.Shaders)
3415     Если (Material->ShouldCache(Shader.ShaderType, MeshLayout.VertexFactoryType))
3417       Если (!PipelinedShaderFilter.IsPipelinedType(Shader.ShaderType) && (!MeshShaderMap || !MeshShaderMap->HasShader(Shader.ShaderType, Shader.PermutationId)))
3419         Если (!bSilent)
3421           Если (!MeshShaderMap)
3423             Вызывает UE_LOGF(LogMaterial, Warning, "Incomplete material %ls, missing Vertex Factory %ls.", *Material->GetFriendlyName(), MeshLayout.VertexFactoryType->GetName())
3425           Иначе
3427             Вызывает UE_LOGF(LogMaterial, Warning, "Incomplete material %ls, missing (%ls, %d) from %ls.", *Material->GetFriendlyName(), Shader.ShaderType->GetName(), Shader.PermutationId, MeshLayout.VertexFactoryType->GetName())
3430         Возвращает false
3435   Перебор — for (const FShaderPipelineType* Pipeline : MeshLayout.ShaderPipelines)
3437     Если (!MeshShaderMap || !MeshShaderMap->HasShaderPipeline(Pipeline))
3439       Если (Material->ShouldCachePipeline(Pipeline, MeshLayout.VertexFactoryType))
3441         Если (!bSilent)
3443           Если (!MeshShaderMap)
3445             Вызывает UE_LOGF(LogMaterial, Warning, "Incomplete material %ls, missing Vertex Factory %ls.", *Material->GetFriendlyName(), MeshLayout.VertexFactoryType->GetName())
3447           Иначе
3449             Вызывает UE_LOGF(LogMaterial, Warning, "Incomplete material %ls, missing pipeline %ls from %ls.", *Material->GetFriendlyName(), Pipeline->GetName(), MeshLayout.VertexFactoryType->GetName())
3452         Возвращает false
3459 Возвращает true
```

<a id="sym-1337755"></a>

## FMaterialShaderMap::CollectPSOPrecacheData

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3462 · function

```
FPSOPrecacheDataArray FMaterialShaderMap::CollectPSOPrecacheData(const FMaterialPSOPrecacheParams & PrecacheParams)
```

AST · строки 3462–3526

```
3464 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMap::CollectPSOPrecacheData)
3467 Вызывает check(PrecacheParams.VertexFactoryData.VertexFactoryType == nullptr || PrecacheParams.VertexFactoryData.VertexFactoryType->SupportsPSOPrecaching())
3469 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
3470   Вызывает ConditionalBreakOnPSOPrecacheMaterial(*PrecacheParams.Material, INDEX_NONE)
3474 Объявляет — const FMaterialShaderMapContent* LocalContent = GetContent();
3475 Если (LocalContent == nullptr)
3477   Возвращает FPSOPrecacheDataArray()
3483 Если (!ensureMsgf(GetResource() && GetResource()->IsResolved(), TEXT("Shadermap resource '%s' is not resolved during PSO precaching"), PrecacheParams.Material ? *PrecacheParams.Material->GetAssetName() : TEXT("<Unknown>")))
3485   Возвращает FPSOPrecacheDataArray()
3488 Объявляет — bool bHasShaderMapForVFType = PrecacheParams.Material->IsUIMaterial() || (PrecacheParams.VertexFactoryData.VertexFactoryType && LocalContent->GetMeshShaderMap(PrecacheParams.VertexFactoryData.VertexFactoryType->GetHashedName()));
3489 Если (!bHasShaderMapForVFType)
3491   Возвращает FPSOPrecacheDataArray()
3496 Объявляет — FSceneTexturesConfigInitSettings SceneTexturesConfigInitSettings;
3497 Записывает в SceneTexturesConfigInitSettings.FeatureLevel значение PrecacheParams.FeatureLevel
3499 Объявляет — FSceneTexturesConfig SceneTexturesConfig;
3500 Вызывает SceneTexturesConfig.Init(SceneTexturesConfigInitSettings)
3502 Объявляет — const EShadingPath ShadingPath = GetFeatureLevelShadingPath(PrecacheParams.FeatureLevel);
3504 Объявляет — FPSOPrecacheDataArray PSOInitializers;
3505 Вызывает PSOInitializers.Reserve(32)
3507 Цикл — for (int32 Index = 0; Index < FPSOCollectorCreateManager::GetPSOCollectorCount(ShadingPath); ++Index)
3509   Объявляет — PSOCollectorCreateFunction CreateFunction = FPSOCollectorCreateManager::GetCreateFunction(ShadingPath, Index);
3510   Если (CreateFunction)
3512     Объявляет — IPSOCollector* PSOCollector = CreateFunction(PrecacheParams.FeatureLevel);
3513     Если (PSOCollector != nullptr)
3515       Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
3516         Вызывает ConditionalBreakOnPSOPrecacheMaterial(*PrecacheParams.Material, Index)
3519       Вызывает PSOCollector->CollectPSOInitializers(SceneTexturesConfig, *PrecacheParams.Material, PrecacheParams.VertexFactoryData, PrecacheParams.PrecachePSOParams, PSOInitializers)
3520       Операция — delete PSOCollector
3525 Возвращает PSOInitializers
```

<a id="sym-1337756"></a>

## FMaterialShaderMap::GetShaderSource

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3532 · function

```
const FMemoryImageString * FMaterialShaderMap::GetShaderSource(const FVertexFactoryType * VertexFactoryType,const FShaderType * ShaderType,int32 PermutationId) const
```

AST · строки 3532–3544

```
3534 Объявляет — FHashedName Key = GetPreprocessedSourceKey(VertexFactoryType, ShaderType, PermutationId);
3535 Перебор — for (const FMaterialProcessedSource& Source : GetContent()->ShaderProcessedSource)
3537   Если (Source.Name == Key)
3539     Возвращает &Source.Source
3543 Возвращает nullptr
```

<a id="sym-1337757"></a>

## FMaterialShaderMap::DumpShaderList

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3548 · function

```
void FMaterialShaderMap::DumpShaderList(FShaderListReport & Out) const
```

AST · строки 3548–3559

```
3550 Вызывает Super::DumpShaderList(Out)
3552 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : GetContent()->OrderedMeshShaderMaps)
3554   Если (MeshShaderMap)
3556     Вызывает MeshShaderMap->DumpShaderList(*this, Out)
```

<a id="sym-1337758"></a>

## FMaterialShaderMap::GetShaderList

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3562 · function

```
void FMaterialShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 3562–3579

```
3564 Объявляет — uint64 MaterialShaderMapHash;
3565 Ветка препроцессора — #if WITH_EDITOR
3566   Записывает в MaterialShaderMapHash значение ShaderMapId.IsCookedId() ? ShaderMapId.CookedShaderMapIdHash : ShaderMapId.GetMaterialHash()
3567   Ветка препроцессора — #else
3568     Записывает в MaterialShaderMapHash значение ShaderMapId.CookedShaderMapIdHash
3571 Вызывает GetContent()->GetShaderList(*this, MaterialShaderMapHash, OutShaders)
3572 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : GetContent()->OrderedMeshShaderMaps)
3574   Если (MeshShaderMap)
3576     Вызывает MeshShaderMap->GetShaderList(*this, MaterialShaderMapHash, OutShaders)
```

<a id="sym-1337759"></a>

## FMaterialShaderMap::GetShaderList

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3581 · function

```
void FMaterialShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 3581–3591

```
3583 Вызывает GetContent()->GetShaderList(*this, OutShaders)
3584 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : GetContent()->OrderedMeshShaderMaps)
3586   Если (MeshShaderMap)
3588     Вызывает MeshShaderMap->GetShaderList(*this, OutShaders)
```

<a id="sym-1337760"></a>

## FMaterialShaderMap::GetShaderPipelineList

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3593 · function

```
void FMaterialShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

AST · строки 3593–3603

```
3595 Вызывает GetContent()->GetShaderPipelineList(*this, OutShaderPipelines, FShaderPipeline::EAll)
3596 Перебор — for(FMeshMaterialShaderMap* MeshShaderMap : GetContent()->OrderedMeshShaderMaps)
3598   Если (MeshShaderMap)
3600     Вызывает MeshShaderMap->GetShaderPipelineList(*this, OutShaderPipelines, FShaderPipeline::EAll)
```

<a id="sym-1337761"></a>

## FMaterialShaderMap::GetShaderNum

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3605 · function

```
uint32 FMaterialShaderMap::GetShaderNum() const
```

AST · строки 3605–3608

```
3607 Возвращает GetContent()->GetNumShaders()
```

<a id="sym-1337762"></a>

## FMaterialShaderMap::Register

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3613 · function

```
void FMaterialShaderMap::Register(EShaderPlatform InShaderPlatform)
```

AST · строки 3613–3661

```
3616 Объявляет — static struct FMaterialShaderMapInnerLazyInitializer { FMaterialShaderMapInnerLazyInitializer() { OnSharedShaderMapResourceExplicitRelease.BindStatic(&FMaterialShaderMap::ShaderMapResourceExplicitRelease); } } MaterialShaderMapInnerLazyInitializer;
3624 Если (CreateShadersOnLoad() && GMaxRHIShaderPlatform == InShaderPlatform)
3626   Объявляет — FShaderMapResource* ShaderResource = GetResource();
3627   Если (ShaderResource)
3629     Вызывает ShaderResource->BeginCreateAllShaders()
3633 Если (!bRegistered)
3635   Вызывает INC_DWORD_STAT(STAT_Shaders_NumShaderMaps)
3637   Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
3638     Объявляет — TCsvPersistentCustomStat<int>* CsvStatNumShaderMaps = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShaderMaps"), CSV_CATEGORY_INDEX(Shaders));
3639     Вызывает CsvStatNumShaderMaps->Add(1)
3644 Объявляет — FScopeLock ScopeLock(&GIdToMaterialShaderMapCS);
3646 Объявляет — FMaterialShaderMap *CachedMap = GIdToMaterialShaderMap[GetShaderPlatform()].FindRef(ShaderMapId);
3650 Если (CachedMap == nullptr)
3652   Вызывает GIdToMaterialShaderMap[GetShaderPlatform()].Add(ShaderMapId,this)
3653   Записывает в bRegistered значение true
3655 Иначе
3658   Вызывает check((bRegistered == false && CachedMap != this) || (bRegistered == true && CachedMap == this))
```

<a id="sym-1337763"></a>

## FMaterialShaderMap::Register::FMaterialShaderMapInnerLazyInitializer::FMaterialShaderMapInnerLazyInitializer

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3618 · function

```
FMaterialShaderMap::Register::FMaterialShaderMapInnerLazyInitializer::FMaterialShaderMapInnerLazyInitializer()
```

Передаёт управление OnSharedShaderMapResourceExplicitRelease.BindStatic с аргументами &FMaterialShaderMap::ShaderMapResourceExplicitRelease. Сам вызов записан как отдельная инструкция.

AST · строки 3618–3621

```
3620 Вызывает OnSharedShaderMapResourceExplicitRelease.BindStatic(&FMaterialShaderMap::ShaderMapResourceExplicitRelease)
```

<a id="sym-1337764"></a>

## FMaterialShaderMap::RegisterForODSC

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3663 · function

```
void FMaterialShaderMap::RegisterForODSC(EShaderPlatform InShaderPlatform)
```

AST · строки 3663–3695

```
3665 Вызывает Register(InShaderPlatform)
3668 Объявляет — FScopeLock ScopeLock(&GIdToMaterialShaderMapCS);
3670 Объявляет — FMaterialShaderMap* CachedMap = GIdToMaterialShaderMap[GetShaderPlatform()].FindRef(ShaderMapId);
3671 Если (CachedMap == nullptr)
3673   Вызывает GIdToMaterialShaderMap[GetShaderPlatform()].Add(ShaderMapId, this)
3674   Записывает в bRegistered значение true
3676 Иначе
3678   Если (CachedMap != this)
3681     Объявляет — int RemoveIndex = GIdToMaterialShaderMap[GetShaderPlatform()].Remove(ShaderMapId);
3682     Вызывает check(RemoveIndex != INDEX_NONE)
3683     Записывает в CachedMap->bRegistered значение false
3686     Вызывает GIdToMaterialShaderMap[GetShaderPlatform()].Add(ShaderMapId, this)
3687     Записывает в bRegistered значение true
3691 Ветка препроцессора — #if WITH_ODSC
3692   Записывает в bIsFromODSC значение true
```

<a id="sym-1337765"></a>

## FMaterialShaderMap::AddRef

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3697 · function

```
void FMaterialShaderMap::AddRef()
```

AST · строки 3697–3702

```
3699 Объявляет — FScopeLock ScopeLock(&GIdToMaterialShaderMapCS);
3700 Вызывает check(!bDeletedThroughDeferredCleanup)
3701 Операция — ++NumRefs
```

<a id="sym-1337766"></a>

## FMaterialShaderMap::Release

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3704 · function

```
void FMaterialShaderMap::Release()
```

AST · строки 3704–3750

```
3707 Объявляет — FScopeLock ScopeLock(&GIdToMaterialShaderMapCS);
3709 Вызывает check(NumRefs.load() > 0)
3710 Если (--NumRefs == 0)
3712   Если (bRegistered)
3714     Записывает в bRegistered значение false
3715     Вызывает DEC_DWORD_STAT(STAT_Shaders_NumShaderMaps)
3717     Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
3718       Объявляет — TCsvPersistentCustomStat<int>* CsvStatNumShaderMaps = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShaderMaps"), CSV_CATEGORY_INDEX(Shaders));
3719       Вызывает CsvStatNumShaderMaps->Sub(1)
3722     Объявляет — FMaterialShaderMap *CachedMap = GIdToMaterialShaderMap[GetShaderPlatform()].FindRef(ShaderMapId);
3726     Вызывает check(CachedMap == this)
3728     Если (CachedMap == this)
3730       Вызывает GIdToMaterialShaderMap[GetShaderPlatform()].Remove(ShaderMapId)
3733   Иначе
3736     Вызывает check(GetShaderPlatform()>= EShaderPlatform::SP_NumPlatforms || GIdToMaterialShaderMap[GetShaderPlatform()].FindRef(ShaderMapId) != this)
3739   Ветка препроцессора — #if WITH_EDITOR
3740     Вызывает FinalizedClone.SafeRelease()
3742   Вызывает check(!bDeletedThroughDeferredCleanup)
3743   Записывает в bDeletedThroughDeferredCleanup значение true
3746 Если (bDeletedThroughDeferredCleanup)
3748   Вызывает BeginCleanup(this)
```

<a id="sym-1337767"></a>

## FMaterialShaderMap::FMaterialShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3752 · function

```
FMaterialShaderMap::FMaterialShaderMap()
```

AST · строки 3752–3771

```
3752 Инициализирует — : NumRefs(0), bDeletedThroughDeferredCleanup(false), bRegistered(false), bCompilationFinalized(true), bCompiledSuccessfully(true), bIsPersistent(false) #if WITH_ODSC , bIsFromODSC(false)
3763 Вызывает checkSlow(IsInGameThread() || IsAsyncLoading())
3764 Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
3765   Записывает в CompileTime значение 0.f
3767   Объявляет — FScopeLock AllMatSMAccess(&AllMaterialShaderMapsGuard);
3768   Вызывает AllMaterialShaderMaps.Add(this)
```

<a id="sym-1337768"></a>

## FMaterialShaderMap::~FMaterialShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3773 · function

```
FMaterialShaderMap::~FMaterialShaderMap()
```

AST · строки 3773–3811

```
3775 Вызывает checkSlow(IsInGameThread() || IsAsyncLoading())
3776 Вызывает check(bDeletedThroughDeferredCleanup)
3777 Вызывает check(!bRegistered)
3778 Ветка препроцессора — #if ALLOW_SHADERMAP_DEBUG_DATA
3779   Если (GShaderCompilerStats != 0 && GetContent())
3781     Объявляет — FString Path = GetMaterialPath();
3782     Если (Path.IsEmpty())
3784       Записывает в Path значение GetFriendlyName()
3786     Вызывает GShaderCompilerStats->RegisterCookedShaders(GetShaderNum(), CompileTime, GetShaderPlatform(), Path, GetDebugDescription())
3789   Объявляет — FScopeLock AllMatSMAccess(&AllMaterialShaderMapsGuard);
3790   Вызывает AllMaterialShaderMaps.RemoveSwap(this)
3796 Ветка препроцессора — #if STATS || CSV_PROFILER_STATS
3797   Если (GetContent())
3800     Объявляет — uint32 BaseClassShaders = FShaderMapBase::GetContent()->GetNumShaders();
3801     Объявляет — uint32 TotalShadersIncludingBaseClass = GetContent()->GetNumShaders();
3802     Объявляет — uint32 OwnShaders = TotalShadersIncludingBaseClass - BaseClassShaders;
3803     Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_NumShadersLoaded, OwnShaders)
3805     Ветка препроцессора — #if CSV_PROFILER_STATS
3806       Объявляет — static TCsvPersistentCustomStat<int>* CsvStatNumShadersLoaded = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersLoaded"), CSV_CATEGORY_INDEX(Shaders));
3807       Вызывает CsvStatNumShadersLoaded->Sub(OwnShaders)
```

<a id="sym-1337769"></a>

## FMaterialShaderMap::AcquireFinalizedClone

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3814 · function

```
FMaterialShaderMap * FMaterialShaderMap::AcquireFinalizedClone()
```

AST · строки 3814–3850

```
3816 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialShaderMap::AcquireFinalizedClone)
3818 Вызывает checkSlow(IsInGameThread())
3820 Объявляет — const FMaterialShaderMapContent* LocalContent = GetContent();
3821 Объявляет — const FShaderMapResourceCode* LocalCode = GetResourceCode();
3823 Вызывает checkf(LocalContent, TEXT("Can't clone shader map %s"), GetFriendlyName())
3824 Вызывает checkf(LocalCode, TEXT("Can't clone shader map %s"), GetFriendlyName())
3826 Если (GetFrozenContentSize() == 0u)
3829   Вызывает const_cast<FMaterialShaderMapContent*>(LocalContent)->Finalize(LocalCode)
3832 Вызывает LocalContent->Validate(*this)
3834 Если (FinalizedClone && FinalizedClone->GetShaderContentHash() == GetShaderContentHash())
3837   Возвращает FinalizedClone
3840 Объявляет — FMaterialShaderMap* Clone = new FMaterialShaderMap();
3841 Записывает в Clone->ShaderMapId значение ShaderMapId
3842 Записывает в Clone->bCompilationFinalized значение bCompilationFinalized
3843 Записывает в Clone->bCompiledSuccessfully значение bCompiledSuccessfully
3844 Записывает в Clone->bIsPersistent значение bIsPersistent
3845 Вызывает Clone->AssignCopy(*this)
3846 Вызывает Clone->AssociateWithAssets(GetAssociatedAssets())
3848 Записывает в FinalizedClone значение Clone
3849 Возвращает Clone
```

<a id="sym-1337770"></a>

## FMaterialShaderMap::GetFinalizedClone

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3852 · function

```
FMaterialShaderMap * FMaterialShaderMap::GetFinalizedClone() const
```

AST · строки 3852–3855

```
3854 Возвращает FinalizedClone
```

<a id="sym-1337771"></a>

## FMaterialShaderMap::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3858 · function

```
bool FMaterialShaderMap::Serialize(FShaderSerializeContext & Ctx)
```

AST · строки 3858–3885

```
3860 Вызывает SCOPED_LOADTIMER(FMaterialShaderMap_Serialize)
3864 Объявляет — FArchive& Ar = Ctx.GetMainArchive();
3865 Вызывает ShaderMapId.Serialize(Ar, Ctx.bLoadingCooked)
3866 Объявляет — bool bSerialized = Super::Serialize(Ctx);
3867 Ветка препроцессора — #if STATS || CSV_PROFILER_STATS
3870   Если (bSerialized && Ar.IsLoading())
3873     Объявляет — uint32 BaseClassShaders = FShaderMapBase::GetContent()->GetNumShaders();
3874     Объявляет — uint32 TotalShadersIncludingBaseClass = GetContent()->GetNumShaders();
3875     Объявляет — uint32 OwnShaders = TotalShadersIncludingBaseClass - BaseClassShaders;
3876     Вызывает INC_DWORD_STAT_BY(STAT_Shaders_NumShadersLoaded, OwnShaders)
3878     Ветка препроцессора — #if CSV_PROFILER_STATS
3879       Объявляет — static TCsvPersistentCustomStat<int>* CsvStatNumShadersLoaded = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersLoaded"), CSV_CATEGORY_INDEX(Shaders));
3880       Вызывает CsvStatNumShadersLoaded->Add(OwnShaders)
3884 Возвращает bSerialized
```

<a id="sym-1337772"></a>

## FMaterialShaderMap::GetMaxTextureSamplers

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3888 · function

```
uint32 FMaterialShaderMap::GetMaxTextureSamplers() const
```

AST · строки 3888–3902

```
3890 Объявляет — uint32 MaxTextureSamplers = GetContent()->GetMaxTextureSamplersShaderMap(*this);
3892 Цикл — for (int32 Index = 0;Index < GetContent()->OrderedMeshShaderMaps.Num();Index++)
3894   Объявляет — const FMeshMaterialShaderMap* MeshShaderMap = GetContent()->OrderedMeshShaderMaps[Index];
3895   Если (MeshShaderMap)
3897     Записывает в MaxTextureSamplers значение FMath::Max(MaxTextureSamplers, MeshShaderMap->GetMaxTextureSamplersShaderMap(*this))
3901 Возвращает MaxTextureSamplers
```

<a id="sym-1337773"></a>

## FMaterialShaderMapContent::~FMaterialShaderMapContent

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3905 · function

```
FMaterialShaderMapContent::~FMaterialShaderMapContent()
```

AST · строки 3905–3908

```
3907 Объявляет — int a = 0;
```

<a id="sym-1337774"></a>

## FMaterialShaderMapContent::GetMeshShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3910 · function

```
const FMeshMaterialShaderMap * FMaterialShaderMapContent::GetMeshShaderMap(const FHashedName & VertexFactoryTypeName) const
```

AST · строки 3910–3920

```
3912 Объявляет — const int32 Index = Algo::BinarySearchBy(OrderedMeshShaderMaps, VertexFactoryTypeName, FProjectMeshShaderMapToKey());
3913 Если (Index != INDEX_NONE)
3915   Объявляет — FMeshMaterialShaderMap* MeshShaderMap = OrderedMeshShaderMaps[Index].Get();
3916   Вызывает checkSlow(MeshShaderMap->GetVertexFactoryTypeName() == VertexFactoryTypeName)
3917   Возвращает MeshShaderMap
3919 Возвращает nullptr
```

<a id="sym-1337775"></a>

## FMaterialShaderMapContent::AcquireMeshShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3922 · function

```
FMeshMaterialShaderMap * FMaterialShaderMapContent::AcquireMeshShaderMap(const FHashedName & VertexFactoryTypeName)
```

AST · строки 3922–3931

```
3924 Объявляет — FMeshMaterialShaderMap* ShaderMap = const_cast<FMeshMaterialShaderMap*>(GetMeshShaderMap(VertexFactoryTypeName));
3925 Если (!ShaderMap)
3927   Записывает в ShaderMap значение new FMeshMaterialShaderMap(GetShaderPlatform(), VertexFactoryTypeName)
3928   Вызывает AddMeshShaderMap(VertexFactoryTypeName, ShaderMap)
3930 Возвращает ShaderMap
```

<a id="sym-1337776"></a>

## FMaterialShaderMapContent::AddMeshShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3933 · function

```
void FMaterialShaderMapContent::AddMeshShaderMap(const FHashedName & VertexFactoryTypeName,FMeshMaterialShaderMap * MeshShaderMap)
```

AST · строки 3933–3939

```
3935 Вызывает check(VertexFactoryTypeName == MeshShaderMap->GetVertexFactoryTypeName())
3936 Вызывает checkSlow(GetMeshShaderMap(VertexFactoryTypeName) == nullptr)
3937 Объявляет — const int32 Index = Algo::LowerBoundBy(OrderedMeshShaderMaps, VertexFactoryTypeName, FProjectMeshShaderMapToKey());
3938 Вызывает OrderedMeshShaderMaps.Insert(MeshShaderMap, Index)
```

<a id="sym-1337777"></a>

## FMaterialShaderMapContent::RemoveMeshShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3941 · function

```
void FMaterialShaderMapContent::RemoveMeshShaderMap(const FHashedName & VertexFactoryTypeName)
```

AST · строки 3941–3950

```
3943 Объявляет — const int32 Index = Algo::BinarySearchBy(OrderedMeshShaderMaps, VertexFactoryTypeName, FProjectMeshShaderMapToKey());
3944 Если (Index != INDEX_NONE)
3946   Объявляет — FMeshMaterialShaderMap* MeshShaderMap = OrderedMeshShaderMaps[Index].Get();
3947   Операция — delete MeshShaderMap
3948   Вызывает OrderedMeshShaderMaps.RemoveAt(Index)
```

<a id="sym-1337778"></a>

## FMaterialShaderMap::GetEstimatedLWCFuncUsageComplexity

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3953 · function

```
void FMaterialShaderMap::GetEstimatedLWCFuncUsageComplexity(uint32 & LWCComplexityVS,uint32 & LWCComplexityPS,uint32 & LWCComplexityCS) const
```

AST · строки 3953–3991

```
3955 Объявляет — auto GetLWCComplexity = [](const uint16 (&Usages)[(int)ELWCFunctionKind::Max]) { int Complexity = 0; for (int Idx = 0; Idx < (int)ELWCFunctionKind::Max; Idx++) { int CurUsages = Usages[Idx]; int Cost; switch ((ELWCFunctionKind)Idx) { // Somewhat arbitrary, but broadly assigns cost classes compared to working in a local/translated space instead. case ELWCFunctionKind::Constructor: case ELWCFunctionKind::Promote: Cost = 0; break; case ELWCFunctionKind::Demote: Cost = 10; break; case ELWCFunctionKind::Add: case ELWCFunctionKind::Subtract: Cost = 20; break; case ELWCFunctionKind::MultiplyVectorVector: case ELWCFunctionKind::MultiplyVectorMatrix: case ELWCFunctionKind::MultiplyMatrixMatrix: case ELWCFunctionKind::Divide: Cost = 30; break; default: Cost = 40; } Complexity += Cost * CurUsages; } return Complexity; };
3988 Записывает в LWCComplexityVS значение GetLWCComplexity(GetContent()->MaterialCompilationOutput.EstimatedLWCFuncUsagesVS)
3989 Записывает в LWCComplexityPS значение GetLWCComplexity(GetContent()->MaterialCompilationOutput.EstimatedLWCFuncUsagesPS)
3990 Записывает в LWCComplexityCS значение GetLWCComplexity(GetContent()->MaterialCompilationOutput.EstimatedLWCFuncUsagesCS)
```

<a id="sym-1337779"></a>

## FMaterialShaderMap::GetEstimatedLWCFuncUsageComplexity::__anon0ecdfd4f0c02

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3955 · function

```
FMaterialShaderMap::GetEstimatedLWCFuncUsageComplexity::__anon0ecdfd4f0c02(const uint16 (&Usages)[(int)ELWCFunctionKind::Max])
```

Лямбда AST · строки 3955–3987

```
3955 Захват лямбды — []
3956 Объявляет — int Complexity = 0;
3957 Цикл — for (int Idx = 0; Idx < (int)ELWCFunctionKind::Max; Idx++)
3959   Объявляет — int CurUsages = Usages[Idx];
3960   Объявляет — int Cost;
3961   Выбор ветви — switch ((ELWCFunctionKind)Idx)
3964     Ветка ELWCFunctionKind::Constructor
3965     Ветка ELWCFunctionKind::Promote
3966       Записывает в Cost значение 0
3967       Выходит из ближайшего цикла или switch — break;
3968     Ветка ELWCFunctionKind::Demote
3969       Записывает в Cost значение 10
3970       Выходит из ближайшего цикла или switch — break;
3971     Ветка ELWCFunctionKind::Add
3972     Ветка ELWCFunctionKind::Subtract
3973       Записывает в Cost значение 20
3974       Выходит из ближайшего цикла или switch — break;
3975     Ветка ELWCFunctionKind::MultiplyVectorVector
3976     Ветка ELWCFunctionKind::MultiplyVectorMatrix
3977     Ветка ELWCFunctionKind::MultiplyMatrixMatrix
3978     Ветка ELWCFunctionKind::Divide
3979       Записывает в Cost значение 30
3980       Выходит из ближайшего цикла или switch — break;
3981     Ветка default
3982       Записывает в Cost значение 40
3984   Обновляет Complexity операцией += с Cost * CurUsages
3986 Возвращает Complexity
```

<a id="sym-1337780"></a>

## FMaterialShaderMap::DumpDebugInfo

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 3994 · function

```
void FMaterialShaderMap::DumpDebugInfo(FOutputDevice & OutputDevice) const
```

AST · строки 3994–4044

```
3997 Объявляет — TGuardValue DisableLogTimes(GPrintLogTimes, ELogTimes::None);
3999 Вызывает OutputDevice.Logf(TEXT("Frequency, Target, VFType, ShaderType, SourceHash, VFSourceHash, OutputHash, IsShaderPipeline"))
4002 Объявляет — TMap<FShaderId, TShaderRef<FShader>> ShadersL;
4003 Вызывает GetShaderList(ShadersL)
4004 Перебор — for (auto& KeyValue : ShadersL)
4006   Объявляет — FShader* Shader = KeyValue.Value.GetShader();
4007   Объявляет — const FVertexFactoryType* VertexFactoryType = Shader->GetVertexFactoryType(GetPointerTable());
4008   Вызывает OutputDevice.Logf(TEXT("%s, %s, %s, %s, %s, %s, %s, %s"), GetShaderFrequencyString(Shader->GetFrequency()), *LegacyShaderPlatformToShaderFormat(GetShaderPlatform()).ToString(), VertexFactoryType ? VertexFactoryType->GetName() : TEXT("null"), Shader->GetType(GetPointerTable())->GetName(), *Shader->GetHash().ToString(), *Shader->GetVertexFactoryHash().ToString(), *Shader->GetOutputHash().ToString(), TEXT("false") )
4022 Объявляет — TArray<FShaderPipelineRef> ShaderPipelinesL;
4023 Вызывает GetShaderPipelineList(ShaderPipelinesL)
4024 Перебор — for (FShaderPipelineRef Value : ShaderPipelinesL)
4026   Объявляет — FShaderPipeline* ShaderPipeline = Value.GetPipeline();
4027   Объявляет — TArray<TShaderRef<FShader>> ShadersL = ShaderPipeline->GetShaders(*this);
4028   Перебор — for (TShaderRef<FShader>& Shader : ShadersL)
4030     Объявляет — const FVertexFactoryType* VertexFactoryType = Shader->GetVertexFactoryType(GetPointerTable());
4031     Вызывает OutputDevice.Logf(TEXT("%s, %s, %s, %s, %s, %s, %s, %s"), GetShaderFrequencyString(Shader->GetFrequency()), *LegacyShaderPlatformToShaderFormat(GetShaderPlatform()).ToString(), VertexFactoryType ? VertexFactoryType->GetName() : TEXT("null"), Shader->GetType(GetPointerTable())->GetName(), *Shader->GetHash().ToString(), *Shader->GetVertexFactoryHash().ToString(), *Shader->GetOutputHash().ToString(), TEXT("true") )
```

<a id="sym-1337781"></a>

## FMaterialShaderMap::InitializeForODSC

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 4047 · function

```
void FMaterialShaderMap::InitializeForODSC(EShaderPlatform TargetShaderPlatform,const FMaterialCompilationOutput & NewCompilationOutput)
```

AST · строки 4047–4056

```
4050 Объявляет — FMaterialShaderMapContent* NewContent = new FMaterialShaderMapContent(TargetShaderPlatform);
4051 Записывает в NewContent->MaterialCompilationOutput значение NewCompilationOutput
4052 Вызывает AssignContent(NewContent)
4055 Вызывает GetResourceCode()
```

<a id="sym-1337782"></a>

## FMaterialShaderMap::PostFinalizeContent

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 4059 · function

```
void FMaterialShaderMap::PostFinalizeContent()
```

AST · строки 4059–4073

```
4061 Вызывает UniformBufferLayout.SafeRelease()
4062 Вызывает UniformBufferLayoutVS.SafeRelease()
4064 Если (GetContent())
4066   Записывает в UniformBufferLayout значение RHICreateUniformBufferLayout(GetUniformExpressionSet().GetUniformBufferLayoutInitializer())
4067   Объявляет — const FCompactUniformExpressionSet* CompactUniformsVS = GetUniformExpressionSet().GetCompactUniformsVS();
4068   Если (CompactUniformsVS)
4070     Записывает в UniformBufferLayoutVS значение RHICreateUniformBufferLayout(CompactUniformsVS->UniformBufferLayoutInitializer)
```

<a id="sym-1337783"></a>

## FMaterialShaderMap::GetOutdatedTypes

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 4076 · function

```
void FMaterialShaderMap::GetOutdatedTypes(TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes) const
```

AST · строки 4076–4087

```
4078 Вызывает FShaderMapBase::GetOutdatedTypes(OutdatedShaderTypes, OutdatedShaderPipelineTypes, OutdatedFactoryTypes)
4080 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : GetContent()->OrderedMeshShaderMaps)
4082   Если (MeshShaderMap)
4084     Вызывает MeshShaderMap->GetOutdatedTypes(*this, OutdatedShaderTypes, OutdatedShaderPipelineTypes, OutdatedFactoryTypes)
```

<a id="sym-1337784"></a>

## FMaterialShaderMap::SaveShaderStableKeys

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 4089 · function

```
void FMaterialShaderMap::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform,const FStableShaderKeyAndValue & SaveKeyVal)
```

AST · строки 4089–4099

```
4091 Вызывает FShaderMapBase::SaveShaderStableKeys(TargetShaderPlatform, SaveKeyVal)
4092 Перебор — for (FMeshMaterialShaderMap* MeshShaderMap : GetContent()->OrderedMeshShaderMaps)
4094   Если (MeshShaderMap)
4096     Вызывает MeshShaderMap->SaveShaderStableKeys(*this, TargetShaderPlatform, SaveKeyVal)
```

<a id="sym-1337785"></a>

## FMaterialShaderMap::ShaderMapResourceExplicitRelease

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 4102 · function

```
void FMaterialShaderMap::ShaderMapResourceExplicitRelease(const FShaderMapResource * ShaderMapResource)
```

AST · строки 4102–4118

```
4104 Объявляет — EShaderPlatform ShaderPlatform = ShaderMapResource->GetPlatform();
4107 Объявляет — FScopeLock ScopeLock(&GIdToMaterialShaderMapCS);
4108 Цикл — for (auto MaterialMapIterator = GIdToMaterialShaderMap[ShaderPlatform].CreateIterator(); MaterialMapIterator; ++MaterialMapIterator)
4110   Если (MaterialMapIterator->Value->GetResource() == ShaderMapResource)
4114     Записывает в MaterialMapIterator->Value->bRegistered значение false
4115     Вызывает MaterialMapIterator.RemoveCurrent()
```

<a id="sym-1337786"></a>

## DumpMaterialStats

Source/Runtime/Engine/Private/Materials/MaterialShader.cpp, строка 4125 · function

```
void DumpMaterialStats(EShaderPlatform Platform)
```

AST · строки 4125–4248

```
4127 Ветка препроцессора — #if ALLOW_DEBUG_FILES && ALLOW_SHADERMAP_DEBUG_DATA
4128   Объявляет — FDiagnosticTableViewer MaterialViewer(*FDiagnosticTableViewer::GetUniqueTemporaryFilePath(TEXT("MaterialStats")));
4133   Объявляет — TMultiMap<FString, TShaderRef<FShader>> MaterialToShaderMap;
4134   Объявляет — TMultiMap<FString, FShaderPipeline*> MaterialToShaderPipelineMap;
4136   Операция — struct FMaterialInfo { uint32 CodeSize; bool bUseForRendering; }
4143   Объявляет — TMap<FString, FMaterialInfo> MaterialStats;
4146   Объявляет — FScopeLock AllMatSMAccess(&FMaterialShaderMap::AllMaterialShaderMapsGuard);
4147   Цикл — for (int32 ShaderMapIndex = 0; ShaderMapIndex < FMaterialShaderMap::AllMaterialShaderMaps.Num(); ShaderMapIndex++)
4149     Объявляет — FMaterialShaderMap* MaterialShaderMap = FMaterialShaderMap::AllMaterialShaderMaps[ShaderMapIndex];
4150     Объявляет — TMap<FShaderId, TShaderRef<FShader>> Shaders;
4151     Объявляет — TArray<FShaderPipelineRef> ShaderPipelines;
4152     Вызывает MaterialShaderMap->GetShaderList(Shaders)
4153     Вызывает MaterialShaderMap->GetShaderPipelineList(ShaderPipelines)
4154     Объявляет — FShaderMapResource* Resource = MaterialShaderMap->GetResource();
4156     Объявляет — FMaterialInfo MI;
4157     Записывает в MI.CodeSize значение 0
4160     Объявляет — FString FriendlyName = MaterialShaderMap->GetFriendlyName();
4162     Ветка препроцессора — #if !WITH_EDITORONLY_DATA
4163       Если (FriendlyName.IsEmpty() && Resource != nullptr)
4165         Записывает в FriendlyName значение Resource->GetOwnerName().ToString()
4166         Записывает в MI.CodeSize значение MaterialShaderMap->GetFrozenContentSize() + Resource->GetSizeBytes()
4167         Записывает в MI.bUseForRendering значение Resource->ContainsAtLeastOneRHIShaderCreated()
4171     Вызывает MaterialStats.FindOrAdd(FriendlyName, MI)
4174     Перебор — for (auto& KeyValue : Shaders)
4176       Вызывает MaterialToShaderMap.AddUnique(FriendlyName, KeyValue.Value)
4179     Перебор — for (const FShaderPipelineRef& Pipeline : ShaderPipelines)
4181       Перебор — for (const TShaderRef<FShader>& Shader : Pipeline.GetShaders())
4183         Вызывает MaterialToShaderMap.AddUnique(FriendlyName, Shader)
4185       Вызывает MaterialToShaderPipelineMap.AddUnique(FriendlyName, Pipeline.GetPipeline())
4190   Вызывает MaterialViewer.AddColumn(TEXT("Name"))
4191   Вызывает MaterialViewer.AddColumn(TEXT("Shaders"))
4192   Вызывает MaterialViewer.AddColumn(TEXT("Code Size"))
4193   Вызывает MaterialViewer.AddColumn(TEXT("Used For Rendering"))
4194   Вызывает MaterialViewer.AddColumn(TEXT("Pipelines"))
4195   Вызывает MaterialViewer.CycleRow()
4198   Объявляет — int32 TotalCodeSize = 0;
4199   Объявляет — int32 TotalShaderCount = 0;
4200   Объявляет — int32 TotalShaderPipelineCount = 0;
4201   Объявляет — int32 TotalUsedShaderMapCount = 0;
4203   Цикл — for (TMap<FString, FMaterialInfo>::TIterator It(MaterialStats); It; ++It)
4206     Объявляет — TArray<TShaderRef<FShader>> Shaders;
4207     Вызывает MaterialToShaderMap.MultiFind(It.Key(), Shaders)
4208     Объявляет — TArray<FShaderPipeline*> ShaderPipelines;
4209     Вызывает MaterialToShaderPipelineMap.MultiFind(It.Key(), ShaderPipelines)
4212     Объявляет — FMaterialInfo& MI = It.Value();
4214     Ветка препроцессора — #if WITH_EDITORONLY_DATA
4215       Если (MI.CodeSize == 0)
4217         Цикл — for (int32 ShaderIndex = 0; ShaderIndex < Shaders.Num(); ShaderIndex++)
4219           Объявляет — const TShaderRef<FShader>& Shader = Shaders[ShaderIndex];
4220           Обновляет MI.CodeSize операцией += с Shader->GetCodeSize()
4225     Обновляет TotalCodeSize операцией += с MI.CodeSize
4226     Обновляет TotalShaderCount операцией += с Shaders.Num()
4227     Обновляет TotalShaderPipelineCount операцией += с ShaderPipelines.Num()
4228     Обновляет TotalUsedShaderMapCount операцией += с MI.bUseForRendering ? 1 : 0
4231     Вызывает MaterialViewer.AddColumn(*It.Key())
4232     Вызывает MaterialViewer.AddColumn(TEXT("%u"), Shaders.Num())
4233     Вызывает MaterialViewer.AddColumn(TEXT("%u"), MI.CodeSize)
4234     Вызывает MaterialViewer.AddColumn(TEXT("%u"), MI.bUseForRendering)
4235     Вызывает MaterialViewer.AddColumn(TEXT("%u"), ShaderPipelines.Num())
4236     Вызывает MaterialViewer.CycleRow()
4240   Вызывает MaterialViewer.CycleRow()
4241   Вызывает MaterialViewer.AddColumn(TEXT("Total"))
4242   Вызывает MaterialViewer.AddColumn(TEXT("%u"), TotalShaderCount)
4243   Вызывает MaterialViewer.AddColumn(TEXT("%u"), TotalCodeSize)
4244   Вызывает MaterialViewer.AddColumn(TEXT("%u"), TotalUsedShaderMapCount)
4245   Вызывает MaterialViewer.AddColumn(TEXT("%u"), TotalShaderPipelineCount)
4246   Вызывает MaterialViewer.CycleRow()
```

<a id="sym-1337787"></a>

## FShaderLayoutEntry::FShaderLayoutEntry

Source/Runtime/Engine/Private/Materials/MaterialShaderMapLayout.h, строка 19 · function

```
FShaderLayoutEntry::FShaderLayoutEntry()
```

AST · строки 19–19

```
19 Инициализирует — : ShaderType(nullptr), PermutationId(0)
19 Пустое тело функции.
```

<a id="sym-1337788"></a>

## FShaderLayoutEntry::FShaderLayoutEntry

Source/Runtime/Engine/Private/Materials/MaterialShaderMapLayout.h, строка 20 · function

```
FShaderLayoutEntry::FShaderLayoutEntry(FShaderType * InShaderType,int32 InPermutationId)
```

AST · строки 20–20

```
20 Инициализирует — : ShaderType(InShaderType), PermutationId(InPermutationId)
20 Пустое тело функции.
```

<a id="sym-1337789"></a>

## FMeshMaterialShaderMapLayout::FMeshMaterialShaderMapLayout

Source/Runtime/Engine/Private/Materials/MaterialShaderMapLayout.h, строка 37 · function

```
FMeshMaterialShaderMapLayout::FMeshMaterialShaderMapLayout(FVertexFactoryType * InVertexFactoryType)
```

AST · строки 37–37

```
37 Инициализирует — : VertexFactoryType(InVertexFactoryType)
37 Пустое тело функции.
```

<a id="sym-1337790"></a>

## AcquireMaterialShaderMapLayout

Source/Runtime/Engine/Private/Materials/MaterialShaderMapLayout.h, строка 53 · prototype

```
const FMaterialShaderMapLayout & AcquireMaterialShaderMapLayout(EShaderPlatform Platform,EShaderPermutationFlags Flags,const FMaterialShaderParameters & MaterialParameters)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337753)

<a id="sym-1337791"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 80 · prototype

```
DEFINE_LOG_CATEGORY(LogMaterial)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1337792"></a>

## MaterialSharedCookStats::__anon437ff8cf0102

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 90 · function

```
MaterialSharedCookStats::__anon437ff8cf0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 90–94

```
89 Захват лямбды — []
91 Вызывает AddStat(TEXT("Material"), FCookStatsManager::CreateKeyValueArray( TEXT("FinishCacheShadersSec"), FinishCacheShadersSec ))
```

<a id="sym-1337793"></a>

## IsUsingNewMaterialTranslatorPrototype

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 120 · function

```
bool IsUsingNewMaterialTranslatorPrototype()
```

Возвращает результат CVarUsingUseNewMaterialTranslatorPrototype.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает CVarUsingUseNewMaterialTranslatorPrototype.GetValueOnAnyThread()
```

<a id="sym-1337794"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 125 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FHashedMaterialParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337795"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 126 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FUniformExpressionSet)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337796"></a>

## FUniformExpressionSet::CountTextureCollections

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 128 · function

```
void FUniformExpressionSet::CountTextureCollections(uint32 & BindlessCollections,uint32 & VirtualCollections) const
```

AST · строки 128–138

```
130 Записывает в VirtualCollections значение 0
132 Перебор — for (const FMaterialTextureCollectionParameterInfo& UniformTextureCollectionParameter : UniformTextureCollectionParameters)
134   Обновляет VirtualCollections операцией += с UniformTextureCollectionParameter.bIsVirtualCollection
137 Записывает в BindlessCollections значение UniformTextureCollectionParameters.Num() - VirtualCollections
```

<a id="sym-1337797"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 140 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialCompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337798"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 141 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMeshMaterialShaderMap)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337799"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 142 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialProcessedSource)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337800"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 143 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialShaderMapContent)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337801"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 144 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialUniformParameterEvaluation)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337802"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 145 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialUniformPreshaderHeader)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337803"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 146 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialNumericParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337804"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 147 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialTextureParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337805"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 148 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialTextureCollectionParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337806"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 149 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialExternalTextureParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337807"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 150 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialVirtualTextureStack)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337808"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 151 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FMaterialCacheTagStack)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337809"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 152 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FCompactionMetaDataSegment)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337810"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 153 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FCompactUniformExpressionSet)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1337811"></a>

## FAllowCachingStaticParameterValues::FAllowCachingStaticParameterValues

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 157 · function

```
FAllowCachingStaticParameterValues::FAllowCachingStaticParameterValues(FMaterial & InMaterial)
```

Границы Ctags · строки 157–165

```
162 Ветка препроцессора — #if WITH_EDITOR
163   Вызывает Material.BeginAllowCachingStaticParameterValues()
```

<a id="sym-1337812"></a>

## FAllowCachingStaticParameterValues::~FAllowCachingStaticParameterValues

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 168 · function

```
FAllowCachingStaticParameterValues::~FAllowCachingStaticParameterValues()
```

Передаёт управление Material.EndAllowCachingStaticParameterValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Material.EndAllowCachingStaticParameterValues()
```

<a id="sym-1337813"></a>

## __anon437ff8cf0202

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 183 · function

```
__anon437ff8cf0202()
```

Лямбда AST · строки 183–193

```
182 Захват лямбды — []
184 Цикл — for (TObjectIterator<UMaterialInterface> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
186   Объявляет — UMaterialInterface* Material = *It;
187   Объявляет — FMaterialRenderProxy* MaterialProxy = Material->GetRenderProxy();
188   Если (MaterialProxy)
190     Вызывает MaterialProxy->CacheUniformExpressions_GameThread(false)
```

<a id="sym-1337814"></a>

## FMaterialDumpDebugInfoExecHelper::Exec_Editor

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 199 · function

```
bool FMaterialDumpDebugInfoExecHelper::Exec_Editor(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 199–220

```
201 Если (FParse::Command(&Cmd, TEXT("material dumpdebuginfo")))
203   Объявляет — FString RequestedMaterialName(FParse::Token(Cmd, 0));
205   Если (RequestedMaterialName.Len() > 0)
207     Цикл — for (TObjectIterator<UMaterialInterface> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
209       Объявляет — UMaterialInterface* Material = *It;
210       Если (Material && Material->GetName() == RequestedMaterialName)
212         Вызывает Material->DumpDebugInfo(Ar)
213         Выходит из ближайшего цикла или switch — break;
216     Возвращает true
219 Возвращает false
```

<a id="sym-1337815"></a>

## PoolSpecialMaterialsCompileJobs

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 226 · prototype

```
bool PoolSpecialMaterialsCompileJobs()
```

Комментарий исходника

```
defined in the same module (Material.cpp)
```

<a id="sym-1337816"></a>

## AllowDitheredLODTransition

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 229 · function

```
bool AllowDitheredLODTransition(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 229–233

```
231 Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(FeatureLevel);
232 Возвращает AllowDitheredLODTransition(ShaderPlatform)
```

<a id="sym-1337817"></a>

## AllowDitheredLODTransition

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 235 · function

```
bool AllowDitheredLODTransition(EShaderPlatform ShaderPlatform)
```

AST · строки 235–243

```
238 Если (IsMobilePlatform(ShaderPlatform) && !FReadOnlyCVARCache::MobileAllowDitheredLODTransition(ShaderPlatform))
240   Возвращает false
242 Возвращает true
```

<a id="sym-1337818"></a>

## UE_ARRAY_COUNT

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 254 · prototype

```
static_assert (==EMaterialQualityLevel::Num+1,"Missing entry from material quality level names.") UE_ARRAY_COUNT(MaterialQualityLevelNames)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1337819"></a>

## GetMaterialQualityLevelName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 256 · function

```
void GetMaterialQualityLevelName(EMaterialQualityLevel::Type InQualityLevel,FString & OutName)
```

AST · строки 256–260

```
258 Вызывает check(InQualityLevel < UE_ARRAY_COUNT(MaterialQualityLevelNames))
259 Вызывает MaterialQualityLevelNames[(int32)InQualityLevel].ToString(OutName)
```

<a id="sym-1337820"></a>

## GetMaterialQualityLevelFName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 262 · function

```
FName GetMaterialQualityLevelFName(EMaterialQualityLevel::Type InQualityLevel)
```

AST · строки 262–266

```
264 Вызывает check(InQualityLevel < UE_ARRAY_COUNT(MaterialQualityLevelNames))
265 Возвращает MaterialQualityLevelNames[(int32)InQualityLevel]
```

<a id="sym-1337821"></a>

## GetCmdLineShaderFormatToCache

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 276 · function

```
FName GetCmdLineShaderFormatToCache()
```

AST · строки 276–281

```
278 Объявляет — FString ShaderFormat;
279 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-CacheShaderFormat="), ShaderFormat)
280 Возвращает ShaderFormat.Len() ? FName(ShaderFormat) : NAME_None
```

<a id="sym-1337822"></a>

## GetCmdLineFilterShaderFormats

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 283 · function

```
void GetCmdLineFilterShaderFormats(TArray<FName> & InOutShderFormats)
```

AST · строки 283–297

```
286 Объявляет — static const FName CommandLineShaderFormat = GetCmdLineShaderFormatToCache();
287 Если (CommandLineShaderFormat != NAME_None)
290   Если (InOutShderFormats.Contains(CommandLineShaderFormat))
293     Вызывает InOutShderFormats.Reset(1)
294     Вызывает InOutShderFormats.Add(CommandLineShaderFormat)
```

<a id="sym-1337823"></a>

## GetCmdLineMaterialQualityToCache

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 299 · function

```
int32 GetCmdLineMaterialQualityToCache()
```

AST · строки 299–304

```
301 Объявляет — int32 MaterialQuality = INDEX_NONE;
302 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-CacheMaterialQuality="), MaterialQuality)
303 Возвращает MaterialQuality
```

<a id="sym-1337824"></a>

## __anon437ff8cf0302

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 310 · function

```
__anon437ff8cf0302
```

Лямбда AST · строки 310–319

```
309 Захват лямбды — []
311 Вызывает UE::Cook::FDelegates::PackageBlocked.AddLambda([](const UObject* Obj, FStringBuilderBase& OutDebugInfo) { const UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(Obj); if (MaterialInterface) { MaterialInterface->AppendCompileStateDebugInfo(OutDebugInfo); } })
```

<a id="sym-1337825"></a>

## __anon437ff8cf0302::__anon437ff8cf0402

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 312 · function

```
__anon437ff8cf0302::__anon437ff8cf0402(const UObject* Obj, FStringBuilderBase& OutDebugInfo)
```

Лямбда AST · строки 312–318

```
311 Захват лямбды — []
313 Объявляет — const UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(Obj);
314 Если (MaterialInterface)
316   Вызывает MaterialInterface->AppendCompileStateDebugInfo(OutDebugInfo)
```

<a id="sym-1337826"></a>

## FMaterialCompiler::Errorf

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 322 · function

```
int32 FMaterialCompiler::Errorf(const TCHAR * Format,...)
```

AST · строки 322–327

```
324 Объявляет — TCHAR ErrorText[2048];
325 Вызывает GET_TYPED_VARARGS( TCHAR, ErrorText, UE_ARRAY_COUNT(ErrorText), UE_ARRAY_COUNT(ErrorText)-1, Format, Format )
326 Возвращает Error(ErrorText)
```

<a id="sym-1337827"></a>

## FMaterialCompiler::ScalarParameter

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 329 · function

```
int32 FMaterialCompiler::ScalarParameter(FName ParameterName,float DefaultValue)
```

Возвращает результат NumericParameter с аргументами EMaterialParameterType::Scalar, ParameterName, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает NumericParameter(EMaterialParameterType::Scalar, ParameterName, DefaultValue)
```

<a id="sym-1337828"></a>

## FMaterialCompiler::VectorParameter

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 334 · function

```
int32 FMaterialCompiler::VectorParameter(FName ParameterName,const FLinearColor & DefaultValue)
```

Возвращает результат NumericParameter с аргументами EMaterialParameterType::Vector, ParameterName, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает NumericParameter(EMaterialParameterType::Vector, ParameterName, DefaultValue)
```

<a id="sym-1337829"></a>

## GetConnectionMask

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 358 · function

```
FConnectionMask GetConnectionMask(const FExpressionInput * Input)
```

AST · строки 358–380

```
360 Объявляет — FConnectionMask CM = { (bool)Input->Mask, (bool)Input->MaskR, (bool)Input->MaskG, (bool)Input->MaskB, (bool)Input->MaskA, };
369 Если (!Input->Mask && Input->Expression->GetOutputs().IsValidIndex(Input->OutputIndex))
371   Объявляет — FExpressionOutput& Output = Input->Expression->GetOutputs()[Input->OutputIndex];
372   Записывает в CM.Mask значение (bool)Output.Mask
373   Записывает в CM.MaskR значение (bool)Output.MaskR
374   Записывает в CM.MaskG значение (bool)Output.MaskG
375   Записывает в CM.MaskB значение (bool)Output.MaskB
376   Записывает в CM.MaskA значение (bool)Output.MaskA
379 Возвращает CM
```

<a id="sym-1337830"></a>

## FExpressionInput::Compile

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 382 · function

```
int32 FExpressionInput::Compile(class FMaterialCompiler * Compiler)
```

AST · строки 382–409

```
384 Если (!Expression)
386   Возвращает INDEX_NONE
389 Вызывает Expression->ValidateState()
390 Объявляет — int32 ExpressionResult = Compiler->CallExpression(FMaterialExpressionKey(Expression, OutputIndex, Compiler->GetMaterialAttribute(), Compiler->IsCurrentlyCompilingForPreviousFrame()),Compiler);
393 Если (ExpressionResult == INDEX_NONE)
395   Возвращает INDEX_NONE
402 Объявляет — FConnectionMask CM = GetConnectionMask(this);
403 Если (CM.Mask)
405   Записывает в ExpressionResult значение Compiler->ComponentMask(ExpressionResult, CM.MaskR, CM.MaskG, CM.MaskB, CM.MaskA)
408 Возвращает ExpressionResult
```

<a id="sym-1337831"></a>

## FExpressionInput::Connect

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 411 · function

```
void FExpressionInput::Connect(int32 InOutputIndex,class UMaterialExpression * InExpression)
```

Передаёт управление InExpression->ConnectExpression с аргументами this, InOutputIndex. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает InExpression->ConnectExpression(this, InOutputIndex)
```

<a id="sym-1337832"></a>

## FExpressionInput::GetTracedInput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 416 · function

```
FExpressionInput FExpressionInput::GetTracedInput() const
```

AST · строки 416–424

```
418 Если (Expression != nullptr && Expression->IsA(UMaterialExpressionRerouteBase::StaticClass()))
420   Объявляет — UMaterialExpressionRerouteBase* Reroute = CastChecked<UMaterialExpressionRerouteBase>(Expression);
421   Возвращает Reroute->TraceInputsToRealInput()
423 Возвращает *this
```

<a id="sym-1337833"></a>

## FExpressionInput::GetConnectedOutput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 426 · function

```
FExpressionOutput * FExpressionInput::GetConnectedOutput() const
```

AST · строки 426–434

```
428 Если (IsConnected())
430   Объявляет — TArray<FExpressionOutput>& ExpressionOutputs = Expression->GetOutputs();
431   Возвращает ExpressionOutputs.IsValidIndex(OutputIndex) ? &ExpressionOutputs[OutputIndex] : nullptr
433 Возвращает nullptr
```

<a id="sym-1337834"></a>

## SerializeExpressionInput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 439 · function

```
bool SerializeExpressionInput(FArchive & Ar,FExpressionInput & Input)
```

AST · строки 439–470

```
441 Вызывает Ar.UsingCustomVersion(FCoreObjectVersion::GUID)
442 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
444 Если (Ar.CustomVer(FCoreObjectVersion::GUID) < FCoreObjectVersion::MaterialInputNativeSerialize)
446   Возвращает false
449 Операция — Ar << Input.Expression
451 Операция — Ar << Input.OutputIndex
452 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::PinsStoreFName)
454   Операция — Ar << Input.InputName
456 Иначе
458   Объявляет — FString InputNameStr;
459   Операция — Ar << InputNameStr
460   Записывает в Input.InputName значение *InputNameStr
463 Операция — Ar << Input.Mask
464 Операция — Ar << Input.MaskR
465 Операция — Ar << Input.MaskG
466 Операция — Ar << Input.MaskB
467 Операция — Ar << Input.MaskA
469 Возвращает true
```

<a id="sym-1337835"></a>

## SerializeMaterialInput

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 473 · function

```
bool SerializeMaterialInput(FArchive & Ar,FMaterialInput<InputType> & Input)
```

AST · строки 473–487

```
475 Если (SerializeExpressionInput(Ar, Input))
477   Объявляет — bool bUseConstantValue = Input.UseConstant;
478   Операция — Ar << bUseConstantValue
479   Записывает в Input.UseConstant значение bUseConstantValue
480   Операция — Ar << Input.Constant
481   Возвращает true
483 Иначе
485   Возвращает false
```

<a id="sym-1337836"></a>

## FExpressionInput::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 489 · function

```
bool FExpressionInput::Serialize(FArchive & Ar)
```

Возвращает результат SerializeExpressionInput с аргументами Ar, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает SerializeExpressionInput(Ar, *this)
```

<a id="sym-1337837"></a>

## FColorMaterialInput::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 494 · function

```
bool FColorMaterialInput::Serialize(FArchive & Ar)
```

AST · строки 494–522

```
496 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MaterialInputUsesLinearColor)
498   Объявляет — FMaterialInput<FColor> OldValue;
499   Если (SerializeMaterialInput<FColor>(Ar, OldValue))
501     Записывает в this->Expression значение OldValue.Expression
502     Записывает в this->OutputIndex значение OldValue.OutputIndex
503     Записывает в this->InputName значение OldValue.InputName
504     Записывает в this->Mask значение OldValue.Mask
505     Записывает в this->MaskR значение OldValue.MaskR
506     Записывает в this->MaskG значение OldValue.MaskG
507     Записывает в this->MaskB значение OldValue.MaskB
508     Записывает в this->MaskA значение OldValue.MaskA
509     Записывает в this->UseConstant значение OldValue.UseConstant
510     Записывает в this->Constant значение OldValue.Constant.ReinterpretAsLinear()
511     Возвращает true
513   Иначе
515     Возвращает false
518 Иначе
520   Возвращает SerializeMaterialInput<FLinearColor>(Ar, *this)
```

<a id="sym-1337838"></a>

## FScalarMaterialInput::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 524 · function

```
bool FScalarMaterialInput::Serialize(FArchive & Ar)
```

AST · строки 524–527

```
526 Возвращает SerializeMaterialInput<float>(Ar, *this)
```

<a id="sym-1337839"></a>

## FShadingModelMaterialInput::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 529 · function

```
bool FShadingModelMaterialInput::Serialize(FArchive & Ar)
```

AST · строки 529–532

```
531 Возвращает SerializeMaterialInput<uint32>(Ar, *this)
```

<a id="sym-1337840"></a>

## FSubstrateMaterialInput::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 534 · function

```
bool FSubstrateMaterialInput::Serialize(FArchive & Ar)
```

AST · строки 534–537

```
536 Возвращает SerializeMaterialInput<uint32>(Ar, *this)
```

<a id="sym-1337841"></a>

## FVectorMaterialInput::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 540 · function

```
bool FVectorMaterialInput::Serialize(FArchive & Ar)
```

AST · строки 540–543

```
542 Возвращает SerializeMaterialInput<FVector3f>(Ar, *this)
```

<a id="sym-1337842"></a>

## FVector2MaterialInput::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 545 · function

```
bool FVector2MaterialInput::Serialize(FArchive & Ar)
```

AST · строки 545–548

```
547 Возвращает SerializeMaterialInput<FVector2f>(Ar, *this)
```

<a id="sym-1337843"></a>

## FMaterialAttributesInput::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 550 · function

```
bool FMaterialAttributesInput::Serialize(FArchive & Ar)
```

Возвращает результат SerializeExpressionInput с аргументами Ar, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает SerializeExpressionInput(Ar, *this)
```

<a id="sym-1337844"></a>

## FColorMaterialInput::DefaultValueChanged

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 555 · function

```
void FColorMaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

AST · строки 555–561

```
557 Ветка препроцессора — #if WITH_EDITOR
558   Вызывает Constant.InitFromString(DefaultValue)
559   Записывает в UseConstant значение true
```

<a id="sym-1337845"></a>

## FColorMaterialInput::GetDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 563 · function

```
FString FColorMaterialInput::GetDefaultValue() const
```

AST · строки 563–570

```
565 Объявляет — FString DefaultValue;
566 Ветка препроцессора — #if WITH_EDITOR
567   Записывает в DefaultValue значение Constant.ToString()
569 Возвращает DefaultValue
```

<a id="sym-1337846"></a>

## FScalarMaterialInput::DefaultValueChanged

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 572 · function

```
void FScalarMaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

AST · строки 572–578

```
574 Ветка препроцессора — #if WITH_EDITOR
575   Записывает в Constant значение FCString::Atof(*DefaultValue)
576   Записывает в UseConstant значение true
```

<a id="sym-1337847"></a>

## FScalarMaterialInput::GetDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 580 · function

```
FString FScalarMaterialInput::GetDefaultValue() const
```

AST · строки 580–587

```
582 Объявляет — FString DefaultValue;
583 Ветка препроцессора — #if WITH_EDITOR
584   Записывает в DefaultValue значение FString::SanitizeFloat(Constant)
586 Возвращает DefaultValue
```

<a id="sym-1337848"></a>

## FVector2MaterialInput::DefaultValueChanged

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 589 · function

```
void FVector2MaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

AST · строки 589–597

```
591 Ветка препроцессора — #if WITH_EDITOR
592   Объявляет — FVector2f Value;
593   Вызывает Value.InitFromString(DefaultValue)
594   Записывает в Constant значение Value
595   Записывает в UseConstant значение true
```

<a id="sym-1337849"></a>

## FVector2MaterialInput::GetDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 599 · function

```
FString FVector2MaterialInput::GetDefaultValue() const
```

AST · строки 599–606

```
601 Объявляет — FString DefaultValue;
602 Ветка препроцессора — #if WITH_EDITOR
603   Записывает в DefaultValue значение FString("(X=") + FString::SanitizeFloat(Constant.X) + FString(",Y=") + FString::SanitizeFloat(Constant.Y) + FString(")")
605 Возвращает DefaultValue
```

<a id="sym-1337850"></a>

## FVectorMaterialInput::DefaultValueChanged

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 608 · function

```
void FVectorMaterialInput::DefaultValueChanged(const FString & DefaultValue)
```

AST · строки 608–620

```
610 Ветка препроцессора — #if WITH_EDITOR
612   Объявляет — TArray<FString> Elements;
613   Вызывает DefaultValue.ParseIntoArray(Elements, TEXT(","), true)
614   Вызывает check(Elements.Num() == 3)
615   Записывает в Constant.X значение FCString::Atof(*Elements[0])
616   Записывает в Constant.Y значение FCString::Atof(*Elements[1])
617   Записывает в Constant.Z значение FCString::Atof(*Elements[2])
618   Записывает в UseConstant значение true
```

<a id="sym-1337851"></a>

## FVectorMaterialInput::GetDefaultValue

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 622 · function

```
FString FVectorMaterialInput::GetDefaultValue() const
```

AST · строки 622–629

```
624 Объявляет — FString DefaultValue;
625 Ветка препроцессора — #if WITH_EDITOR
626   Записывает в DefaultValue значение FString::SanitizeFloat(Constant.X) + FString(",") + FString::SanitizeFloat(Constant.Y) + FString(",") + FString::SanitizeFloat(Constant.Z)
628 Возвращает DefaultValue
```

<a id="sym-1337852"></a>

## IsValidPropertyForInlineConst

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 635 · function

```
bool IsValidPropertyForInlineConst(const EMaterialProperty InProp)
```

AST · строки 635–638

```
637 Возвращает InProp != MP_WorldPositionOffset && InProp != MP_Anisotropy && InProp != MP_PixelDepthOffset && InProp != MP_Displacement
```

<a id="sym-1337853"></a>

## FColorMaterialInput::CompileWithDefault

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 640 · function

```
int32 FColorMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

AST · строки 640–658

```
642 Объявляет — const bool bValidPropertyForInlineConstant = IsValidPropertyForInlineConst(Property);
644 Если (UseConstant && bValidPropertyForInlineConstant)
646   Возвращает Compiler->Constant3(Constant.R, Constant.G, Constant.B)
648 Иначе
648   Если (Expression)
650     Объявляет — int32 ResultIndex = FExpressionInput::Compile(Compiler);
651     Если (ResultIndex != INDEX_NONE)
653       Возвращает ResultIndex
657 Возвращает Compiler->ForceCast(FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Property), MCT_Float3)
```

<a id="sym-1337854"></a>

## FScalarMaterialInput::CompileWithDefault

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 662 · function

```
int32 FScalarMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

AST · строки 662–680

```
664 Объявляет — const bool bValidPropertyForInlineConstant = IsValidPropertyForInlineConst(Property);
666 Если (UseConstant && bValidPropertyForInlineConstant)
668   Возвращает Compiler->Constant(Constant)
670 Иначе
670   Если (Expression)
672     Объявляет — int32 ResultIndex = FExpressionInput::Compile(Compiler);
673     Если (ResultIndex != INDEX_NONE)
675       Возвращает ResultIndex
679 Возвращает Compiler->ForceCast(FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Property), MCT_Float1)
```

<a id="sym-1337855"></a>

## FShadingModelMaterialInput::CompileWithDefault

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 682 · function

```
int32 FShadingModelMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

AST · строки 682–694

```
684 Если (Expression)
686   Объявляет — int32 ResultIndex = FExpressionInput::Compile(Compiler);
687   Если (ResultIndex != INDEX_NONE)
689     Возвращает ResultIndex
693 Возвращает Compiler->ForceCast(FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Property), MCT_ShadingModel, MFCF_ExactMatch)
```

<a id="sym-1337856"></a>

## FSubstrateMaterialInput::CompileWithDefault

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 696 · function

```
int32 FSubstrateMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

AST · строки 696–708

```
698 Если (Expression)
700   Объявляет — int32 ResultIndex = FExpressionInput::Compile(Compiler);
701   Если (ResultIndex != INDEX_NONE)
703     Возвращает ResultIndex
707 Возвращает Compiler->ForceCast(FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Property), MCT_Substrate)
```

<a id="sym-1337857"></a>

## FVectorMaterialInput::CompileWithDefault

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 711 · function

```
int32 FVectorMaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

AST · строки 711–728

```
713 Объявляет — const bool bValidPropertyForInlineConstant = IsValidPropertyForInlineConst(Property);
715 Если (UseConstant && bValidPropertyForInlineConstant)
717   Возвращает Compiler->Constant3(Constant.X, Constant.Y, Constant.Z)
719 Иначе
719   Если (Expression)
721     Объявляет — int32 ResultIndex = FExpressionInput::Compile(Compiler);
722     Если (ResultIndex != INDEX_NONE)
724       Возвращает ResultIndex
727 Возвращает Compiler->ForceCast(FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Property), MCT_Float3)
```

<a id="sym-1337858"></a>

## FVector2MaterialInput::CompileWithDefault

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 730 · function

```
int32 FVector2MaterialInput::CompileWithDefault(class FMaterialCompiler * Compiler,EMaterialProperty Property)
```

AST · строки 730–748

```
732 Объявляет — const bool bValidPropertyForInlineConstant = IsValidPropertyForInlineConst(Property);
734 Если (UseConstant && bValidPropertyForInlineConstant)
736   Возвращает Compiler->Constant2(Constant.X, Constant.Y)
738 Иначе
738   Если (Expression)
740     Объявляет — int32 ResultIndex = FExpressionInput::Compile(Compiler);
741     Если (ResultIndex != INDEX_NONE)
743       Возвращает ResultIndex
747 Возвращает Compiler->ForceCast(FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Property), MCT_Float2)
```

<a id="sym-1337859"></a>

## FMaterialAttributesInput::CompileWithDefault

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 750 · function

```
int32 FMaterialAttributesInput::CompileWithDefault(class FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

AST · строки 750–773

```
752 Объявляет — int32 Ret = INDEX_NONE;
753 Если (Expression)
755   Объявляет — FScopedMaterialCompilerAttribute ScopedMaterialCompilerAttribute(Compiler, AttributeID);
756   Записывает в Ret значение FExpressionInput::Compile(Compiler)
758   Если (Ret != INDEX_NONE && !Expression->IsResultMaterialAttributes(OutputIndex))
760     Вызывает Compiler->Error(TEXT("Cannot connect a non MaterialAttributes node to a MaterialAttributes pin."))
764 Объявляет — EMaterialProperty Property = FMaterialAttributeDefinitionMap::GetProperty(AttributeID);
765 Вызывает SetConnectedProperty(Property, Ret != INDEX_NONE)
767 Если ( Ret == INDEX_NONE )
769   Записывает в Ret значение FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, AttributeID)
772 Возвращает Ret
```

<a id="sym-1337860"></a>

## FMaterial::BuildShaderMapIdOverride

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 776 · function

```
void FMaterial::BuildShaderMapIdOverride(const FBuildShaderMapIdArgs & Args) const
```

AST · строки 776–835

```
778 Объявляет — FMaterialShaderMapId& OutId = *Args.OutId;
779 Если (bLoadedCookedShaderMapId)
781   Если (GameThreadShaderMap && (IsInGameThread() || IsInAsyncLoadingThread()))
783     Записывает в OutId значение GameThreadShaderMap->GetShaderMapId()
785   Иначе
785     Если (RenderingThreadShaderMap && IsInParallelRenderingThread())
787       Записывает в OutId значение RenderingThreadShaderMap->GetShaderMapId()
789     Иначе
791       Вызывает UE_LOGF(LogMaterial, Fatal, "Tried to access cooked shader map ID from unknown thread")
794 Иначе
796   Ветка препроцессора — #if WITH_EDITOR
797     Вызывает OutId.LayoutParams.InitializeForPlatform(Args.TargetPlatform)
799     Объявляет — TArray<FShaderType*> ShaderTypes;
800     Объявляет — TArray<FVertexFactoryType*> VFTypes;
801     Объявляет — TArray<const FShaderPipelineType*> ShaderPipelineTypes;
803     Если (EnumHasAnyFlags(Args.IncludeFlags, EMaterialKeyInclude::Globals))
805       Вызывает GetDependentShaderAndVFTypes(OutId.LayoutParams, ShaderTypes, ShaderPipelineTypes, VFTypes)
808     Записывает в OutId.BaseMaterialPathHash значение FXxHash64::HashBuffer(Args.BaseMaterialPath.GetCharArray().GetData(), Args.BaseMaterialPath.NumBytesWithoutNull()).Hash
809     Записывает в OutId.Usage значение GetShaderMapUsage()
810     Записывает в OutId.bUsingNewHLSLGenerator значение IsUsingNewHLSLGenerator()
811     Записывает в OutId.PreferredShaderCodeFormat значение FDataDrivenShaderPlatformInfo::GetPreferredShaderCodeFormat(Args.Platform)
812     Записывает в OutId.BaseMaterialId значение GetMaterialId()
813     Записывает в OutId.QualityLevel значение GetQualityLevel()
814     Записывает в OutId.FeatureLevel значение GetFeatureLevel()
815     Вызывает OutId.SetShaderDependencies(ShaderTypes, ShaderPipelineTypes, VFTypes, Args.Platform)
816     Записывает в OutId.TextureReferencesHash значение GetReferencedTexturesHash()
817     Записывает в OutId.ExpressionIncludesHash значение GetExpressionIncludesHash()
818     Записывает в OutId.ExternalCodeReferencesHash значение GetExternalCodeReferencesHash()
820     Записывает в OutId.SubstrateCompilationConfig значение GetSubstrateCompilationConfig()
822     Ветка препроцессора — #else
823       Записывает в OutId.QualityLevel значение GetQualityLevel()
824       Записывает в OutId.FeatureLevel значение GetFeatureLevel()
826       Если (Args.TargetPlatform != nullptr)
828         Вызывает UE_LOGF(LogMaterial, Error, "FMaterial::GetShaderMapId: TargetPlatform is not null, but a cooked executable cannot target platforms other than its own.")
830       Вызывает OutId.LayoutParams.InitializeForCurrent()
832       Вызывает UE_LOGF(LogMaterial, Error, "Tried to access an uncooked shader map ID in a cooked application")
```

<a id="sym-1337861"></a>

## FMaterial::GetStaticParameterSet

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 839 · function

```
void FMaterial::GetStaticParameterSet(EShaderPlatform Platform,FStaticParameterSet & OutSet) const
```

Передаёт управление GetStaticParameterSet с аргументами OutSet. Сам вызов записан как отдельная инструкция.

AST · строки 839–842

```
841 Вызывает GetStaticParameterSet(OutSet)
```

<a id="sym-1337862"></a>

## FMaterial::GetStaticParameterSet

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 844 · function

```
void FMaterial::GetStaticParameterSet(FStaticParameterSet & OutSet) const
```

AST · строки 844–848

```
847 Записывает в OutSet значение FStaticParameterSet()
```

<a id="sym-1337863"></a>

## FMaterial::GetRefractionMode

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 851 · function

```
ERefractionMode FMaterial::GetRefractionMode() const
```

AST · строки 851–854

```
853 Возвращает RM_None
```

<a id="sym-1337864"></a>

## FMaterial::GetCachedExpressionData

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 856 · function

```
const FMaterialCachedExpressionData & FMaterial::GetCachedExpressionData() const
```

Границы Ctags · строки 856–860

```
858 Объявляет — const UMaterialInterface* MaterialInterface = GetMaterialInterface();
859 Возвращает MaterialInterface ? MaterialInterface->GetCachedExpressionData() : FMaterialCachedExpressionData::EmptyData
```

<a id="sym-1337865"></a>

## FMaterial::IsRequiredComplete

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 862 · function

```
bool FMaterial::IsRequiredComplete() const
```

AST · строки 862–865

```
864 Возвращает IsDefaultMaterial() || IsSpecialEngineMaterial()
```

<a id="sym-1337866"></a>

## FMaterial::AddShaderMapIDsWithUnfinishedCompilation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 868 · function

```
void FMaterial::AddShaderMapIDsWithUnfinishedCompilation(TArray<int32> & ShaderMapIds)
```

AST · строки 868–874

```
870 Если (GameThreadCompilingShaderMapId != 0u && GShaderCompilingManager->IsCompilingShaderMap(GameThreadCompilingShaderMapId))
872   Вызывает ShaderMapIds.Add(GameThreadCompilingShaderMapId)
```

<a id="sym-1337867"></a>

## FMaterial::IsCompilationFinished

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 876 · function

```
bool FMaterial::IsCompilationFinished() const
```

AST · строки 876–890

```
878 Если (CacheShadersPending.IsValid() && !CacheShadersPending->IsReady())
880   Возвращает false
883 Вызывает FinishCacheShaders()
885 Если (GameThreadCompilingShaderMapId != 0u)
887   Возвращает !GShaderCompilingManager->IsCompilingShaderMap(GameThreadCompilingShaderMapId)
889 Возвращает true
```

<a id="sym-1337868"></a>

## FMaterial::CancelCompilation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 892 · function

```
void FMaterial::CancelCompilation()
```

AST · строки 892–912

```
894 Если (CacheShadersPending.IsValid())
896   Вызывает CacheShadersPending.Reset()
899 Если (CacheShadersCompletion)
901   Вызывает CacheShadersCompletion.Reset()
904 Объявляет — TArray<int32> ShaderMapIdsToCancel;
905 Вызывает AddShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToCancel)
907 Если (ShaderMapIdsToCancel.Num() > 0)
910   Вызывает GShaderCompilingManager->CancelCompilation(*GetFriendlyName(), ShaderMapIdsToCancel)
```

<a id="sym-1337869"></a>

## FMaterial::FinishCompilation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 914 · function

```
void FMaterial::FinishCompilation()
```

AST · строки 914–926

```
916 Вызывает FinishCacheShaders()
918 Объявляет — TArray<int32> ShaderMapIdsToFinish;
919 Вызывает AddShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish)
921 Если (ShaderMapIdsToFinish.Num() > 0)
924   Вызывает GShaderCompilingManager->FinishCompilation(*GetFriendlyName(), ShaderMapIdsToFinish)
```

<a id="sym-1337870"></a>

## FMaterial::FinishCompilation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 928 · function

```
void FMaterial::FinishCompilation(const TCHAR * MaterialName,const TArray<FMaterial * > & MaterialsToCompile)
```

AST · строки 928–946

```
930 Перебор — for(const FMaterial* Material: MaterialsToCompile)
932   Вызывает Material->FinishCacheShaders()
935 Объявляет — TArray<int32> ShaderMapIdsToFinish;
936 Перебор — for(FMaterial* Material: MaterialsToCompile)
938   Вызывает Material->AddShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish)
941 Если (ShaderMapIdsToFinish.Num() > 0)
944   Вызывает GShaderCompilingManager->FinishCompilation(MaterialName, ShaderMapIdsToFinish)
```

<a id="sym-1337871"></a>

## FMaterial::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 948 · function

```
bool FMaterial::IsUsingNewHLSLGenerator() const
```

AST · строки 948–952

```
950 Объявляет — const UMaterialInterface* MaterialInterface = GetMaterialInterface();
951 Возвращает MaterialInterface ? MaterialInterface->IsUsingNewHLSLGenerator() : false
```

<a id="sym-1337872"></a>

## FMaterial::GetSubstrateCompilationConfig

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 954 · function

```
const FSubstrateCompilationConfig & FMaterial::GetSubstrateCompilationConfig() const
```

Границы Ctags · строки 954–959

```
956 Объявляет — const UMaterialInterface* MaterialInterface = GetMaterialInterface();
957 Объявляет — static FSubstrateCompilationConfig DefaultFSubstrateCompilationConfig = FSubstrateCompilationConfig();
958 Возвращает MaterialInterface ? MaterialInterface->GetSubstrateCompilationConfig() : DefaultFSubstrateCompilationConfig
```

<a id="sym-1337873"></a>

## FMaterial::SetSubstrateCompilationConfig

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 961 · function

```
void FMaterial::SetSubstrateCompilationConfig(FSubstrateCompilationConfig & SubstrateCompilationConfig)
```

AST · строки 961–968

```
963 Объявляет — UMaterialInterface* MaterialInterface = GetMaterialInterface();
964 Если (MaterialInterface)
966   Вызывает MaterialInterface->SetSubstrateCompilationConfig(SubstrateCompilationConfig)
```

<a id="sym-1337874"></a>

## FMaterial::HasValidGameThreadShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 972 · function

```
bool FMaterial::HasValidGameThreadShaderMap() const
```

AST · строки 972–979

```
974 Если (!GameThreadShaderMap || !GameThreadShaderMap->IsCompilationFinalized())
976   Возвращает false
978 Возвращает true
```

<a id="sym-1337875"></a>

## FMaterial::GetShaderMapToUse

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 981 · function

```
const FMaterialShaderMap * FMaterial::GetShaderMapToUse() const
```

AST с фрагментами · строки 981–1006

```
983 Объявляет — const FMaterialShaderMap* ShaderMapToUse = NULL;
985 Если (!IsInAnyRenderingThread())
989   Записывает в ShaderMapToUse значение GameThreadShaderMap
991   Ветка препроцессора — #if WITH_EDITOR
992     Если (!ShaderMapToUse && GameThreadCompilingShaderMapId != 0u)
994       Записывает в ShaderMapToUse значение FMaterialShaderMap::FindCompilingShaderMap(GameThreadCompilingShaderMapId)
998   Вызывает checkf(!ShaderMapToUse || ShaderMapToUse->GetNumRefs() > 0, TEXT("NumRefs %i, GameThreadShaderMap 0x%08" PTRINT_x_FMT), ShaderMapToUse->GetNumRefs(), GetGameThreadShaderMap())
1000 Иначе
1002   Записывает в ShaderMapToUse значение GetRenderingThreadShaderMap()
1005 Возвращает ShaderMapToUse
```

<a id="sym-1337876"></a>

## FMaterial::GetUniformExpressions

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1008 · function

```
const FUniformExpressionSet & FMaterial::GetUniformExpressions() const
```

Границы Ctags · строки 1008–1018

```
1010 Объявляет — const FMaterialShaderMap* ShaderMapToUse = GetShaderMapToUse();
1011 Если (ShaderMapToUse)
1013   Возвращает ShaderMapToUse->GetUniformExpressionSet()
1016 Объявляет — static const FUniformExpressionSet EmptyExpressions;
1017 Возвращает EmptyExpressions
```

<a id="sym-1337877"></a>

## FMaterial::GetUniformTextureExpressions

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1020 · function

```
TArrayView<const FMaterialTextureParameterInfo> FMaterial::GetUniformTextureExpressions(EMaterialTextureParameterType Type) const
```

AST · строки 1020–1023

```
1022 Возвращает GetUniformExpressions().UniformTextureParameters[(uint32)Type]
```

<a id="sym-1337878"></a>

## FMaterial::GetUniformTextureCollectionExpressions

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1025 · function

```
TConstArrayView<FMaterialTextureCollectionParameterInfo> FMaterial::GetUniformTextureCollectionExpressions() const
```

AST · строки 1025–1028

```
1027 Возвращает GetUniformExpressions().UniformTextureCollectionParameters
```

<a id="sym-1337879"></a>

## FMaterial::GetUniformNumericParameterExpressions

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1030 · function

```
TArrayView<const FMaterialNumericParameterInfo> FMaterial::GetUniformNumericParameterExpressions() const
```

AST · строки 1030–1033

```
1032 Возвращает GetUniformExpressions().UniformNumericParameters
```

<a id="sym-1337880"></a>

## FMaterial::RequiresSceneColorCopy_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1035 · function

```
bool FMaterial::RequiresSceneColorCopy_GameThread() const
```

AST · строки 1035–1038

```
1037 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->RequiresSceneColorCopy() : false
```

<a id="sym-1337881"></a>

## FMaterial::RequiresSceneColorCopy_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1040 · function

```
bool FMaterial::RequiresSceneColorCopy_RenderThread() const
```

AST · строки 1040–1048

```
1042 Вызывает check(IsInParallelRenderingThread())
1043 Если (RenderingThreadShaderMap)
1045   Возвращает RenderingThreadShaderMap->RequiresSceneColorCopy()
1047 Возвращает false
```

<a id="sym-1337882"></a>

## FMaterial::NeedsSceneTextures

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1050 · function

```
bool FMaterial::NeedsSceneTextures() const
```

AST · строки 1050–1060

```
1052 Вызывает check(IsInParallelRenderingThread())
1054 Если (RenderingThreadShaderMap)
1056   Возвращает RenderingThreadShaderMap->NeedsSceneTextures()
1059 Возвращает false
```

<a id="sym-1337883"></a>

## FMaterial::NeedsGBuffer

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1062 · function

```
bool FMaterial::NeedsGBuffer() const
```

AST · строки 1062–1078

```
1064 Вызывает check(IsInParallelRenderingThread())
1066 Если ((IsOpenGLPlatform(GMaxRHIShaderPlatform) || FDataDrivenShaderPlatformInfo::GetOverrideFMaterial_NeedsGBufferEnabled(GMaxRHIShaderPlatform)) // @todo: TTP #341211 && !IsMobilePlatform(GMaxRHIShaderPlatform))
1069   Возвращает true
1072 Если (RenderingThreadShaderMap)
1074   Возвращает RenderingThreadShaderMap->NeedsGBuffer()
1077 Возвращает false
```

<a id="sym-1337884"></a>

## FMaterial::UsesEyeAdaptation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1081 · function

```
bool FMaterial::UsesEyeAdaptation() const
```

AST · строки 1081–1091

```
1083 Вызывает check(IsInParallelRenderingThread())
1085 Если (RenderingThreadShaderMap)
1087   Возвращает RenderingThreadShaderMap->UsesEyeAdaptation()
1090 Возвращает false
```

<a id="sym-1337885"></a>

## FMaterial::UsesGlobalDistanceField_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1093 · function

```
bool FMaterial::UsesGlobalDistanceField_GameThread() const
```

AST · строки 1093–1096

```
1095 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->UsesGlobalDistanceField() : false
```

<a id="sym-1337886"></a>

## FMaterial::MaterialUsesWorldPositionOffset_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1098 · function

```
bool FMaterial::MaterialUsesWorldPositionOffset_RenderThread() const
```

AST · строки 1098–1102

```
1100 Вызывает check(IsInParallelRenderingThread())
1101 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->UsesWorldPositionOffset() : false
```

<a id="sym-1337887"></a>

## FMaterial::MaterialUsesWorldPositionOffset_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1104 · function

```
bool FMaterial::MaterialUsesWorldPositionOffset_GameThread() const
```

AST · строки 1104–1107

```
1106 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->UsesWorldPositionOffset() : false
```

<a id="sym-1337888"></a>

## FMaterial::MaterialUsesDisplacement_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1109 · function

```
bool FMaterial::MaterialUsesDisplacement_RenderThread() const
```

AST · строки 1109–1113

```
1111 Вызывает check(IsInParallelRenderingThread())
1112 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->UsesDisplacement() : false
```

<a id="sym-1337889"></a>

## FMaterial::MaterialUsesDisplacement_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1115 · function

```
bool FMaterial::MaterialUsesDisplacement_GameThread() const
```

AST · строки 1115–1118

```
1117 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->UsesDisplacement() : false
```

<a id="sym-1337890"></a>

## FMaterial::MaterialModifiesMeshPosition_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1120 · function

```
bool FMaterial::MaterialModifiesMeshPosition_RenderThread() const
```

AST · строки 1120–1124

```
1122 Вызывает check(IsInParallelRenderingThread())
1123 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->ModifiesMeshPosition() : false
```

<a id="sym-1337891"></a>

## FMaterial::MaterialModifiesMeshPosition_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1126 · function

```
bool FMaterial::MaterialModifiesMeshPosition_GameThread() const
```

AST · строки 1126–1130

```
1128 Объявляет — FMaterialShaderMap* ShaderMap = GameThreadShaderMap.GetReference();
1129 Возвращает ShaderMap ? ShaderMap->ModifiesMeshPosition() : false
```

<a id="sym-1337892"></a>

## FMaterial::MaterialMayModifyMeshPosition

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1132 · function

```
bool FMaterial::MaterialMayModifyMeshPosition() const
```

AST · строки 1132–1137

```
1136 Возвращает HasVertexPositionOffsetConnected() || HasPixelDepthOffsetConnected() || HasDisplacementConnected() || HasFirstPersonOutput()
```

<a id="sym-1337893"></a>

## FMaterial::MaterialUsesPixelDepthOffset_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1139 · function

```
bool FMaterial::MaterialUsesPixelDepthOffset_GameThread() const
```

AST · строки 1139–1142

```
1141 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->UsesPixelDepthOffset() : false
```

<a id="sym-1337894"></a>

## FMaterial::MaterialUsesPixelDepthOffset_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1144 · function

```
bool FMaterial::MaterialUsesPixelDepthOffset_RenderThread() const
```

AST · строки 1144–1148

```
1146 Вызывает check(IsInParallelRenderingThread())
1147 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->UsesPixelDepthOffset() : false
```

<a id="sym-1337895"></a>

## FMaterial::MaterialUsesTemporalResponsiveness_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1150 · function

```
bool FMaterial::MaterialUsesTemporalResponsiveness_GameThread() const
```

AST · строки 1150–1153

```
1152 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->UsesTemporalResponsiveness() : false
```

<a id="sym-1337896"></a>

## FMaterial::MaterialUsesTemporalResponsiveness_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1155 · function

```
bool FMaterial::MaterialUsesTemporalResponsiveness_RenderThread() const
```

AST · строки 1155–1159

```
1157 Вызывает check(IsInParallelRenderingThread())
1158 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->UsesTemporalResponsiveness() : false
```

<a id="sym-1337897"></a>

## FMaterial::MaterialUsesMotionVectorWorldOffset_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1161 · function

```
bool FMaterial::MaterialUsesMotionVectorWorldOffset_GameThread() const
```

AST · строки 1161–1164

```
1163 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->UsesMotionVectorWorldOffset() : false
```

<a id="sym-1337898"></a>

## FMaterial::MaterialUsesMotionVectorWorldOffset_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1166 · function

```
bool FMaterial::MaterialUsesMotionVectorWorldOffset_RenderThread() const
```

AST · строки 1166–1170

```
1168 Вызывает check(IsInParallelRenderingThread())
1169 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->UsesMotionVectorWorldOffset() : false
```

<a id="sym-1337899"></a>

## FMaterial::MaterialUsesDistanceCullFade_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1172 · function

```
bool FMaterial::MaterialUsesDistanceCullFade_GameThread() const
```

AST · строки 1172–1175

```
1174 Возвращает GameThreadShaderMap ? GameThreadShaderMap->UsesDistanceCullFade() : false
```

<a id="sym-1337900"></a>

## FMaterial::MaterialUsesSceneDepthLookup_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1177 · function

```
bool FMaterial::MaterialUsesSceneDepthLookup_RenderThread() const
```

AST · строки 1177–1181

```
1179 Вызывает check(IsInParallelRenderingThread())
1180 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->UsesSceneDepthLookup() : false
```

<a id="sym-1337901"></a>

## FMaterial::MaterialUsesSceneDepthLookup_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1183 · function

```
bool FMaterial::MaterialUsesSceneDepthLookup_GameThread() const
```

AST · строки 1183–1186

```
1185 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->UsesSceneDepthLookup() : false
```

<a id="sym-1337902"></a>

## FMaterial::GetCustomDepthStencilUsageMask_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1188 · function

```
uint8 FMaterial::GetCustomDepthStencilUsageMask_GameThread() const
```

AST · строки 1188–1197

```
1190 Объявляет — uint8 CustomDepthStencilUsageMask = 0;
1191 Если (GameThreadShaderMap.GetReference())
1193   Обновляет CustomDepthStencilUsageMask операцией |= с GameThreadShaderMap->UsesSceneTexture(PPI_CustomDepth) ? 1 : 0
1194   Обновляет CustomDepthStencilUsageMask операцией |= с GameThreadShaderMap->UsesSceneTexture(PPI_CustomStencil) ? 1 << 1 : 0
1196 Возвращает CustomDepthStencilUsageMask
```

<a id="sym-1337903"></a>

## FMaterial::GetRuntimeVirtualTextureOutputAttibuteMask_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1199 · function

```
uint8 FMaterial::GetRuntimeVirtualTextureOutputAttibuteMask_GameThread() const
```

AST · строки 1199–1202

```
1201 Возвращает GameThreadShaderMap.GetReference() ? GameThreadShaderMap->GetRuntimeVirtualTextureOutputAttributeMask() : 0
```

<a id="sym-1337904"></a>

## FMaterial::GetRuntimeVirtualTextureOutputAttibuteMask_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1204 · function

```
uint8 FMaterial::GetRuntimeVirtualTextureOutputAttibuteMask_RenderThread() const
```

AST · строки 1204–1208

```
1206 Вызывает check(IsInParallelRenderingThread())
1207 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->GetRuntimeVirtualTextureOutputAttributeMask() : 0
```

<a id="sym-1337905"></a>

## FMaterial::MaterialUsesAnisotropy_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1210 · function

```
bool FMaterial::MaterialUsesAnisotropy_GameThread() const
```

AST · строки 1210–1213

```
1212 Возвращает GameThreadShaderMap ? (GameThreadShaderMap->UsesAnisotropy() || EnumHasAnyFlags(GameThreadShaderMap->GetSubstrateMaterialBsdfFeatures(), ESubstrateBsdfFeature::Anisotropy)) : false
```

<a id="sym-1337906"></a>

## FMaterial::MaterialUsesAnisotropy_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1215 · function

```
bool FMaterial::MaterialUsesAnisotropy_RenderThread() const
```

AST · строки 1215–1219

```
1217 Вызывает check(IsInParallelRenderingThread())
1218 Возвращает RenderingThreadShaderMap ? (RenderingThreadShaderMap->UsesAnisotropy() || EnumHasAnyFlags(RenderingThreadShaderMap->GetSubstrateMaterialBsdfFeatures(), ESubstrateBsdfFeature::Anisotropy)) : false
```

<a id="sym-1337907"></a>

## FMaterial::MaterialUsesVertexInterpolator_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1221 · function

```
bool FMaterial::MaterialUsesVertexInterpolator_GameThread() const
```

AST · строки 1221–1224

```
1223 Возвращает GameThreadShaderMap ? GameThreadShaderMap->UsesVertexInterpolator() : false
```

<a id="sym-1337908"></a>

## FMaterial::MaterialUsesVertexInterpolator_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1226 · function

```
bool FMaterial::MaterialUsesVertexInterpolator_RenderThread() const
```

AST · строки 1226–1230

```
1228 Вызывает check(IsInParallelRenderingThread())
1229 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->UsesVertexInterpolator() : false
```

<a id="sym-1337909"></a>

## FMaterial::MaterialIsLightFunctionAtlasCompatible_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1232 · function

```
bool FMaterial::MaterialIsLightFunctionAtlasCompatible_GameThread() const
```

AST · строки 1232–1235

```
1234 Возвращает GameThreadShaderMap ? GameThreadShaderMap->IsLightFunctionAtlasCompatible() : false
```

<a id="sym-1337910"></a>

## FMaterial::MaterialIsLightFunctionAtlasCompatible_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1237 · function

```
bool FMaterial::MaterialIsLightFunctionAtlasCompatible_RenderThread() const
```

AST · строки 1237–1241

```
1239 Вызывает check(IsInParallelRenderingThread())
1240 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->IsLightFunctionAtlasCompatible() : false
```

<a id="sym-1337911"></a>

## FMaterial::MaterialGetSubstrateMaterialType_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1243 · function

```
uint8 FMaterial::MaterialGetSubstrateMaterialType_GameThread() const
```

AST · строки 1243–1246

```
1245 Возвращает GameThreadShaderMap ? GameThreadShaderMap->GetSubstrateMaterialType() : false
```

<a id="sym-1337912"></a>

## FMaterial::MaterialGetSubstrateMaterialType_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1248 · function

```
uint8 FMaterial::MaterialGetSubstrateMaterialType_RenderThread() const
```

AST · строки 1248–1252

```
1250 Вызывает check(IsInParallelRenderingThread())
1251 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->GetSubstrateMaterialType() : false
```

<a id="sym-1337913"></a>

## FMaterial::MaterialGetSubstrateClosureCount_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1254 · function

```
uint8 FMaterial::MaterialGetSubstrateClosureCount_GameThread() const
```

AST · строки 1254–1257

```
1256 Возвращает GameThreadShaderMap ? GameThreadShaderMap->GetSubstrateClosureCount() : false
```

<a id="sym-1337914"></a>

## FMaterial::MaterialGetSubstrateClosureCount_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1259 · function

```
uint8 FMaterial::MaterialGetSubstrateClosureCount_RenderThread() const
```

AST · строки 1259–1263

```
1261 Вызывает check(IsInParallelRenderingThread())
1262 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->GetSubstrateClosureCount() : false
```

<a id="sym-1337915"></a>

## FMaterial::MaterialGetSubstrateUintPerPixel_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1265 · function

```
uint8 FMaterial::MaterialGetSubstrateUintPerPixel_GameThread() const
```

AST · строки 1265–1268

```
1267 Возвращает GameThreadShaderMap ? GameThreadShaderMap->GetSubstrateUintPerPixel() : false
```

<a id="sym-1337916"></a>

## FMaterial::MaterialGetSubstrateUintPerPixel_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1270 · function

```
uint8 FMaterial::MaterialGetSubstrateUintPerPixel_RenderThread() const
```

AST · строки 1270–1274

```
1272 Вызывает check(IsInParallelRenderingThread())
1273 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->GetSubstrateUintPerPixel() : false
```

<a id="sym-1337917"></a>

## FMaterial::MaterialGetSubstrateTileType_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1276 · function

```
ESubstrateTileType FMaterial::MaterialGetSubstrateTileType_GameThread() const
```

AST · строки 1276–1279

```
1278 Возвращает GameThreadShaderMap ? GameThreadShaderMap->GetSubstrateTileType() : ESubstrateTileType::ECount
```

<a id="sym-1337918"></a>

## FMaterial::MaterialGetSubstrateTileType_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1281 · function

```
ESubstrateTileType FMaterial::MaterialGetSubstrateTileType_RenderThread() const
```

AST · строки 1281–1285

```
1283 Вызывает check(IsInParallelRenderingThread())
1284 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->GetSubstrateTileType() : ESubstrateTileType::ECount
```

<a id="sym-1337919"></a>

## FMaterial::MaterialGetSubstrateMaterialBsdfFeatures_GameThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1287 · function

```
ESubstrateBsdfFeature FMaterial::MaterialGetSubstrateMaterialBsdfFeatures_GameThread() const
```

AST · строки 1287–1290

```
1289 Возвращает GameThreadShaderMap ? GameThreadShaderMap->GetSubstrateMaterialBsdfFeatures() : ESubstrateBsdfFeature::None
```

<a id="sym-1337920"></a>

## FMaterial::MaterialGetSubstrateMaterialBsdfFeatures_RenderThread

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1292 · function

```
ESubstrateBsdfFeature FMaterial::MaterialGetSubstrateMaterialBsdfFeatures_RenderThread() const
```

AST · строки 1292–1296

```
1294 Вызывает check(IsInParallelRenderingThread())
1295 Возвращает RenderingThreadShaderMap ? RenderingThreadShaderMap->GetSubstrateMaterialBsdfFeatures() : ESubstrateBsdfFeature::None
```

<a id="sym-1337921"></a>

## FMaterial::SetGameThreadShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1298 · function

```
void FMaterial::SetGameThreadShaderMap(FMaterialShaderMap * InMaterialShaderMap)
```

AST · строки 1298–1321

```
1300 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
1302 Объявляет — bool bAssumeShaderMapIsComplete = false;
1303 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
1304   Записывает в bAssumeShaderMapIsComplete значение FPlatformProperties::RequiresCookedData()
1306 Объявляет — const bool bIsComplete = bAssumeShaderMapIsComplete || (InMaterialShaderMap ? InMaterialShaderMap->IsComplete(this, true) : false);
1307 Записывает в GameThreadShaderMap значение InMaterialShaderMap
1308 Если (LIKELY(GameThreadShaderMap))
1310   Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
1312 Вызывает bGameThreadShaderMapIsComplete.store(bIsComplete, std::memory_order_relaxed)
1314 Объявляет — TRefCountPtr<FMaterial> Material = this;
1315 Объявляет — TRefCountPtr<FMaterialShaderMap> ShaderMap = InMaterialShaderMap;
1316 Вызывает ENQUEUE_RENDER_COMMAND(SetGameThreadShaderMap)([Material = MoveTemp(Material), ShaderMap = MoveTemp(ShaderMap), bIsComplete](FRHICommandListImmediate& RHICmdList) mutable { Material->RenderingThreadShaderMap = MoveTemp(ShaderMap); Material->bRenderingThreadShaderMapIsComplete = bIsComplete; })
```

<a id="sym-1337922"></a>

## FMaterial::SetGameThreadShaderMap::__anon437ff8cf0502

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1317 · function

```
FMaterial::SetGameThreadShaderMap::__anon437ff8cf0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1317–1320

```
1316 Захват лямбды — [Material = MoveTemp(Material), ShaderMap = MoveTemp(ShaderMap), bIsComplete]
1318 Записывает в Material->RenderingThreadShaderMap значение MoveTemp(ShaderMap)
1319 Записывает в Material->bRenderingThreadShaderMapIsComplete значение bIsComplete
```

<a id="sym-1337923"></a>

## FMaterial::UpdateInlineShaderMapIsComplete

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1323 · function

```
void FMaterial::UpdateInlineShaderMapIsComplete()
```

AST · строки 1323–1342

```
1325 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
1326 Вызывает check(bContainsInlineShaders)
1328 Объявляет — const bool bSilent = false;
1330 Объявляет — bool bAssumeShaderMapIsComplete = false;
1331 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
1332   Записывает в bAssumeShaderMapIsComplete значение FPlatformProperties::RequiresCookedData()
1334 Объявляет — const bool bIsComplete = bAssumeShaderMapIsComplete || GameThreadShaderMap->IsComplete(this, bSilent);
1336 Вызывает bGameThreadShaderMapIsComplete.store(bIsComplete, std::memory_order_relaxed)
1337 Объявляет — TRefCountPtr<FMaterial> Material = this;
1338 Вызывает ENQUEUE_RENDER_COMMAND(UpdateGameThreadShaderMapIsComplete)([Material = MoveTemp(Material), bIsComplete](FRHICommandListImmediate& RHICmdList) mutable { Material->bRenderingThreadShaderMapIsComplete.store(bIsComplete, std::memory_order_relaxed); })
```

<a id="sym-1337924"></a>

## FMaterial::UpdateInlineShaderMapIsComplete::__anon437ff8cf0602

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1339 · function

```
FMaterial::UpdateInlineShaderMapIsComplete::__anon437ff8cf0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1339–1341

```
1338 Захват лямбды — [Material = MoveTemp(Material), bIsComplete]
1340 Вызывает Material->bRenderingThreadShaderMapIsComplete.store(bIsComplete, std::memory_order_relaxed)
```

<a id="sym-1337925"></a>

## FMaterial::SetInlineShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1344 · function

```
void FMaterial::SetInlineShaderMap(FMaterialShaderMap * InMaterialShaderMap)
```

AST · строки 1344–1367

```
1346 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
1347 Вызывает check(InMaterialShaderMap)
1349 Записывает в GameThreadShaderMap значение InMaterialShaderMap
1350 Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
1351 Записывает в bContainsInlineShaders значение true
1352 Записывает в bLoadedCookedShaderMapId значение true
1356 Вызывает bGameThreadShaderMapIsComplete.store(false, std::memory_order_relaxed)
1357 Записывает в GameThreadShaderMapSubmittedPriority значение EShaderCompileJobPriority::None
1359 Объявляет — TRefCountPtr<FMaterial> Material = this;
1360 Объявляет — TRefCountPtr<FMaterialShaderMap> ShaderMap = InMaterialShaderMap;
1361 Вызывает ENQUEUE_RENDER_COMMAND(SetInlineShaderMap)([Material = MoveTemp(Material), ShaderMap = MoveTemp(ShaderMap)](FRHICommandListImmediate& RHICmdList) mutable { Material->RenderingThreadShaderMap = MoveTemp(ShaderMap); Material->bRenderingThreadShaderMapIsComplete = false; Material->RenderingThreadShaderMapSubmittedPriority = -1; })
```

<a id="sym-1337926"></a>

## FMaterial::SetInlineShaderMap::__anon437ff8cf0702

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1362 · function

```
FMaterial::SetInlineShaderMap::__anon437ff8cf0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1362–1366

```
1361 Захват лямбды — [Material = MoveTemp(Material), ShaderMap = MoveTemp(ShaderMap)]
1363 Записывает в Material->RenderingThreadShaderMap значение MoveTemp(ShaderMap)
1364 Записывает в Material->bRenderingThreadShaderMapIsComplete значение false
1365 Записывает в Material->RenderingThreadShaderMapSubmittedPriority значение -1
```

<a id="sym-1337927"></a>

## FMaterial::SetCompilingShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1370 · function

```
void FMaterial::SetCompilingShaderMap(FMaterialShaderMap * InMaterialShaderMap)
```

AST · строки 1370–1394

```
1372 Вызывает checkSlow(IsInGameThread())
1373 Объявляет — const uint32 CompilingShaderMapId = InMaterialShaderMap->GetCompilingId();
1374 Если (CompilingShaderMapId != GameThreadCompilingShaderMapId)
1376   Вызывает ReleaseGameThreadCompilingShaderMap()
1378   Записывает в GameThreadCompilingShaderMapId значение CompilingShaderMapId
1379   Вызывает check(GameThreadCompilingShaderMapId != 0u)
1380   Вызывает InMaterialShaderMap->AddCompilingDependency(this)
1382   Записывает в GameThreadPendingCompilerEnvironment значение InMaterialShaderMap->GetPendingCompilerEnvironment()
1383   Записывает в GameThreadShaderMapSubmittedPriority значение EShaderCompileJobPriority::None
1385   Объявляет — TRefCountPtr<FMaterial> Material = this;
1386   Объявляет — TRefCountPtr<FSharedShaderCompilerEnvironment> PendingCompilerEnvironment = InMaterialShaderMap->GetPendingCompilerEnvironment();
1387   Вызывает ENQUEUE_RENDER_COMMAND(SetCompilingShaderMap)([Material = MoveTemp(Material), CompilingShaderMapId, PendingCompilerEnvironment = MoveTemp(PendingCompilerEnvironment)](FRHICommandListImmediate& RHICmdList) mutable { Material->RenderingThreadCompilingShaderMapId = CompilingShaderMapId; Material->RenderingThreadPendingCompilerEnvironment = MoveTemp(PendingCompilerEnvironment); Material->RenderingThreadShaderMapSubmittedPriority = -1; })
```

<a id="sym-1337928"></a>

## FMaterial::SetCompilingShaderMap::__anon437ff8cf0802

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1388 · function

```
FMaterial::SetCompilingShaderMap::__anon437ff8cf0802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1388–1392

```
1387 Захват лямбды — [Material = MoveTemp(Material), CompilingShaderMapId, PendingCompilerEnvironment = MoveTemp(PendingCompilerEnvironment)]
1389 Записывает в Material->RenderingThreadCompilingShaderMapId значение CompilingShaderMapId
1390 Записывает в Material->RenderingThreadPendingCompilerEnvironment значение MoveTemp(PendingCompilerEnvironment)
1391 Записывает в Material->RenderingThreadShaderMapSubmittedPriority значение -1
```

<a id="sym-1337929"></a>

## FMaterial::ReleaseGameThreadCompilingShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1396 · function

```
bool FMaterial::ReleaseGameThreadCompilingShaderMap()
```

AST · строки 1396–1410

```
1398 Объявляет — bool bReleased = false;
1399 Если (GameThreadCompilingShaderMapId != 0u)
1401   Объявляет — FMaterialShaderMap* PrevShaderMap = FMaterialShaderMap::FindCompilingShaderMap(GameThreadCompilingShaderMapId);
1402   Если (PrevShaderMap)
1404     Вызывает PrevShaderMap->RemoveCompilingDependency(this)
1406   Записывает в GameThreadCompilingShaderMapId значение 0u
1407   Записывает в bReleased значение true
1409 Возвращает bReleased
```

<a id="sym-1337930"></a>

## FMaterial::ReleaseRenderThreadCompilingShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1413 · function

```
void FMaterial::ReleaseRenderThreadCompilingShaderMap()
```

AST · строки 1413–1422

```
1415 Вызывает checkSlow(IsInGameThread())
1417 Объявляет — TRefCountPtr<FMaterial> Material = this;
1418 Вызывает ENQUEUE_RENDER_COMMAND(DeferredDestroyMaterial)([Material = MoveTemp(Material)](FRHICommandListImmediate& RHICmdList) mutable { Material->PrepareDestroy_RenderThread(); })
```

<a id="sym-1337931"></a>

## FMaterial::ReleaseRenderThreadCompilingShaderMap::__anon437ff8cf0902

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1419 · function

```
FMaterial::ReleaseRenderThreadCompilingShaderMap::__anon437ff8cf0902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1419–1421

```
1418 Захват лямбды — [Material = MoveTemp(Material)]
1420 Вызывает Material->PrepareDestroy_RenderThread()
```

<a id="sym-1337932"></a>

## FMaterial::GetRenderingThreadShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1424 · function

```
FMaterialShaderMap * FMaterial::GetRenderingThreadShaderMap() const
```

AST · строки 1424–1428

```
1426 Вызывает check(IsInParallelRenderingThread())
1427 Возвращает RenderingThreadShaderMap
```

<a id="sym-1337933"></a>

## FMaterial::SetRenderingThreadShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1430 · function

```
void FMaterial::SetRenderingThreadShaderMap(TRefCountPtr<FMaterialShaderMap> & InMaterialShaderMap)
```

AST · строки 1430–1442

```
1432 Вызывает check(IsInRenderingThread())
1433 Записывает в RenderingThreadShaderMap значение MoveTemp(InMaterialShaderMap)
1434 Записывает в bRenderingThreadShaderMapIsComplete значение RenderingThreadShaderMap ? RenderingThreadShaderMap->IsComplete(this, true) : false
1438 Если (bRenderingThreadShaderMapIsComplete)
1440   Записывает в RenderingThreadShaderMapSubmittedPriority значение -1
```

<a id="sym-1337934"></a>

## FMaterial::AddReferencedObjects

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1444 · function

```
void FMaterial::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1444–1449

```
1446 Ветка препроцессора — #if WITH_EDITOR
1447   Вызывает Collector.AddStableReferenceArray(&ErrorExpressions)
```

<a id="sym-1337935"></a>

## FLegacyTextureLookup::Serialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1453 · function

```
void FLegacyTextureLookup::Serialize(FArchive & Ar)
```

AST · строки 1453–1459

```
1455 Операция — Ar << TexCoordIndex
1456 Операция — Ar << TextureIndex
1457 Операция — Ar << UScale
1458 Операция — Ar << VScale
```

<a id="sym-1337936"></a>

## operator <<

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1468 · function

```
FArchive & operator <<(FArchive & Ar,FLegacyTextureLookup & Ref)
```

Границы Ctags · строки 1468–1472

```
1470 Вызывает Ref.Serialize( Ar )
1471 Возвращает Ar
```

<a id="sym-1337937"></a>

## FMaterial::LegacySerialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1474 · function

```
void FMaterial::LegacySerialize(FArchive & Ar)
```

AST · строки 1474–1512

```
1476 Если (Ar.UEVer() < VER_UE4_PURGED_FMATERIAL_COMPILE_OUTPUTS)
1478   Объявляет — TArray<FString> LegacyStrings;
1479   Операция — Ar << LegacyStrings
1481   Объявляет — TMap<UMaterialExpression*,int32> LegacyMap;
1482   Операция — Ar << LegacyMap
1483   Объявляет — int32 LegacyInt;
1484   Операция — Ar << LegacyInt
1486   Записывает в FeatureLevel значение ERHIFeatureLevel::SM4_REMOVED
1487   Записывает в QualityLevel значение EMaterialQualityLevel::High
1489   Ветка препроцессора — #if !WITH_EDITOR
1490     Объявляет — FGuid Id_DEPRECATED;
1491     Вызывает UE_LOGF(LogMaterial, Error, "Attempted to serialize legacy material data at runtime, this content should be re-saved and re-cooked")
1493   Операция — Ar << Id_DEPRECATED
1495   Объявляет — TArray<UTexture*> LegacyTextures;
1496   Операция — Ar << LegacyTextures
1498   Объявляет — bool bTemp2;
1499   Операция — Ar << bTemp2
1501   Объявляет — bool bTemp;
1502   Операция — Ar << bTemp
1504   Объявляет — TArray<FLegacyTextureLookup> LegacyLookups;
1505   Операция — Ar << LegacyLookups
1507   Объявляет — uint32 DummyDroppedFallbackComponents = 0;
1508   Операция — Ar << DummyDroppedFallbackComponents
1511 Вызывает SerializeInlineShaderMap(Ar)
```

<a id="sym-1337938"></a>

## FMaterial::SerializeInlineShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1514 · function

```
void FMaterial::SerializeInlineShaderMap(FArchive & Ar,const FName & SerializingAsset)
```

AST · строки 1514–1607

```
1516 Объявляет — bool bCooked = Ar.IsCooking();
1517 Операция — Ar << bCooked
1519 Если (FPlatformProperties::RequiresCookedData() && !bCooked && Ar.IsLoading())
1521   Вызывает UE_LOGF(LogShaders, Fatal, "This platform requires cooked packages, and shaders were not cooked into this material %ls.", *GetFriendlyName())
1524 Если (bCooked)
1526   Если (Ar.IsCooking())
1528     Ветка препроцессора — #if WITH_EDITOR
1529       Вызывает FinishCompilation()
1531       Объявляет — bool bValid = GameThreadShaderMap != nullptr && GameThreadShaderMap->CompiledSuccessfully() && (GameThreadShaderMap->GetShaderNum() > 0);
1533       Операция — Ar << bValid
1535       Если (bValid)
1537         Объявляет — FShaderSerializeContext Ctx{ Ar };
1538         Вызывает GameThreadShaderMap->Serialize(Ctx)
1540       Иначе
1542         Объявляет — bool bShouldWarn = true;
1543         Объявляет — FString InvalidShadermapReason;
1545         Если (!GameThreadShaderMap)
1547           Обновляет InvalidShadermapReason операцией += с TEXT("Shadermap pointer is null.")
1549         Иначе
1551           Если (!GameThreadShaderMap->CompiledSuccessfully())
1553             Обновляет InvalidShadermapReason операцией += с TEXT("Shadermap exists but wasn't compiled successfully (yet?)")
1555           Иначе
1557             Если (HasAnyUsage())
1559               Обновляет InvalidShadermapReason операцией += с TEXT("Shadermap exists, has usage flags but has no shaders")
1561             Иначе
1563               Вызывает UE_LOGF(LogMaterial, Log, "Material resource (in %ls hierarchy) has no usage flags and will have an empty ShaderMap.", *GetFriendlyName())
1565               Записывает в bShouldWarn значение false
1571         Если (bShouldWarn)
1573           Вызывает UE_LOGF(LogMaterial, Warning, "Cooking a material resource (in %ls hierarchy) that doesn't have a valid ShaderMap! %ls", *GetFriendlyName(), *InvalidShadermapReason)
1577       Ветка препроцессора — #else
1578         Вызывает UE_LOGF(LogMaterial, Fatal, "Internal error: cooking outside the editor is not possible.")
1582   Иначе
1584     Объявляет — bool bValid = false;
1585     Операция — Ar << bValid
1587     Если (bValid)
1589       Объявляет — TRefCountPtr<FMaterialShaderMap> LoadedShaderMap = new FMaterialShaderMap();
1590       Объявляет — FShaderSerializeContext Ctx(Ar);
1591       Записывает в Ctx.bLoadingCooked значение bCooked && Ar.IsLoading()
1592       Записывает в Ctx.SerializingAsset значение SerializingAsset
1593       Если (LoadedShaderMap->Serialize(Ctx))
1595         Записывает в GameThreadShaderMap значение MoveTemp(LoadedShaderMap)
1596         Ветка препроцессора — #if WITH_EDITOR
1597           Вызывает GameThreadShaderMap->AssociateWithAsset(GetAssetPath())
1601     Иначе
1603       Вызывает UE_LOGF(LogMaterial, Error, "Loading a material resource %ls with an invalid ShaderMap!", *GetFriendlyName())
```

<a id="sym-1337939"></a>

## FMaterial::RegisterInlineShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1609 · function

```
void FMaterial::RegisterInlineShaderMap(bool bLoadingCooked)
```

AST · строки 1609–1621

```
1611 Если (GameThreadShaderMap)
1615   Если (FApp::CanEverRender())
1617     Записывает в RenderingThreadShaderMap значение GameThreadShaderMap
1618     Записывает в bRenderingThreadShaderMapIsComplete значение GameThreadShaderMap->IsValidForRendering()
```

<a id="sym-1337940"></a>

## FMaterial::GetOwnerFName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1623 · function

```
FName FMaterial::GetOwnerFName() const
```

AST · строки 1623–1627

```
1625 Объявляет — UMaterialInterface* Owner = GetMaterialInterface();
1626 Возвращает Owner ? Owner->GetOutermost()->GetFName() : NAME_None
```

<a id="sym-1337941"></a>

## FMaterialResource::LegacySerialize

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1629 · function

```
void FMaterialResource::LegacySerialize(FArchive & Ar)
```

AST · строки 1629–1641

```
1631 Вызывает FMaterial::LegacySerialize(Ar)
1633 Если (Ar.UEVer() < VER_UE4_PURGED_FMATERIAL_COMPILE_OUTPUTS)
1635   Объявляет — int32 BlendModeOverrideValueTemp = 0;
1636   Операция — Ar << BlendModeOverrideValueTemp
1637   Объявляет — bool bDummyBool = false;
1638   Операция — Ar << bDummyBool
1639   Операция — Ar << bDummyBool
```

<a id="sym-1337942"></a>

## FMaterialResource::GetMatDefaultTextureAtIdx

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1643 · function

```
TObjectPtr<UObject> FMaterialResource::GetMatDefaultTextureAtIdx(const int32 InIdx) const
```

AST · строки 1643–1660

```
1645 Если (MaterialInstance)
1647   Объявляет — TObjectPtr<UObject> Texture = MaterialInstance->GetDefaultTextureAtIdx(InIdx);
1648   Если (Texture)
1650     Возвращает Texture
1654 Если (Material)
1656   Возвращает Material->GetDefaultTextureAtIdx(InIdx)
1659 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)->GetDefaultTextureAtIdx(InIdx)
```

<a id="sym-1337943"></a>

## FMaterialResource::GetMatDefaultTextureIdx

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1663 · function

```
int32 FMaterialResource::GetMatDefaultTextureIdx(TObjectPtr<UObject> InTexture) const
```

AST · строки 1663–1680

```
1665 Если (MaterialInstance)
1667   Объявляет — const int32 Idx = MaterialInstance->GetDefaultTextureIdx(InTexture);
1668   Если (Idx != INDEX_NONE)
1670     Возвращает Idx
1674 Если (Material)
1676   Возвращает Material->GetDefaultTextureIdx(InTexture)
1679 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)->GetDefaultTextureIdx(InTexture)
```

<a id="sym-1337944"></a>

## FMaterialResource::GetMatDefaultTextures

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1682 · function

```
const TArray<TObjectPtr<UObject>> & FMaterialResource::GetMatDefaultTextures() const
```

Границы Ctags · строки 1682–1699

```
1684 Если (MaterialInstance)
1686   Объявляет — const TArray<TObjectPtr<UObject>>& Textures = MaterialInstance->GetDefaultTextures();
1687   Если (Textures.Num() > 0)
1689     Возвращает Textures
1693 Если (Material)
1695   Возвращает Material->GetDefaultTextures()
1698 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)->GetDefaultTextures()
```

<a id="sym-1337945"></a>

## FMaterialResource::GetReferencedTextures

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1702 · function

```
TArrayView<const TObjectPtr<UObject>> FMaterialResource::GetReferencedTextures() const
```

AST · строки 1702–1719

```
1704 Если (MaterialInstance)
1706   Объявляет — const TArrayView<const TObjectPtr<UObject>> Textures = MaterialInstance->GetReferencedTextures();
1707   Если (Textures.Num())
1709     Возвращает Textures
1713 Если (Material)
1715   Возвращает Material->GetReferencedTextures()
1718 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)->GetReferencedTextures()
```

<a id="sym-1337946"></a>

## FMaterialResource::GetReferencedTextureCollections

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1721 · function

```
TConstArrayView<TObjectPtr<UTextureCollection>> FMaterialResource::GetReferencedTextureCollections() const
```

AST · строки 1721–1738

```
1723 Если (MaterialInstance)
1725   Объявляет — TConstArrayView<TObjectPtr<UTextureCollection>> TextureCollections = MaterialInstance->GetReferencedTextureCollections();
1726   Если (TextureCollections.Num())
1728     Возвращает TextureCollections
1732 Если (Material)
1734   Возвращает Material->GetReferencedTextureCollections()
1737 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)->GetReferencedTextureCollections()
```

<a id="sym-1337947"></a>

## FMaterialResource::FeedbackMaterialLayersInstancedGraphFromCompilation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1740 · function

```
void FMaterialResource::FeedbackMaterialLayersInstancedGraphFromCompilation(const FMaterialLayersFunctions * InLayers)
```

AST · строки 1740–1746

```
1742 Если (InLayers)
1744   Записывает в MaterialLayersFunctions значение *(InLayers)
```

<a id="sym-1337948"></a>

## FMaterialResource::GetMaterialLayers

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1748 · function

```
const FMaterialLayersFunctions * FMaterialResource::GetMaterialLayers() const
```

Применяет унарный оператор & к MaterialLayersFunctions и возвращает результат.

AST · строки 1748–1751

```
1750 Возвращает &MaterialLayersFunctions
```

<a id="sym-1337949"></a>

## FMaterialResource::AddReferencedObjects

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1753 · function

```
void FMaterialResource::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1753–1759

```
1755 Вызывает FMaterial::AddReferencedObjects(Collector)
1757 Вызывает Collector.AddStableReference(&Material)
1758 Вызывает Collector.AddStableReference(&MaterialInstance)
```

<a id="sym-1337950"></a>

## FMaterialResource::GetAllowDevelopmentShaderCompile

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1761 · function

```
bool FMaterialResource::GetAllowDevelopmentShaderCompile() const
```

AST · строки 1761–1764

```
1763 Возвращает Material->bAllowDevelopmentShaderCompile
```

<a id="sym-1337951"></a>

## FMaterial::ReleaseShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1766 · function

```
void FMaterial::ReleaseShaderMap()
```

AST · строки 1766–1782

```
1768 Вызывает UE_CLOGF(IsOwnerBeginDestroyed(), LogMaterial, Error, "ReleaseShaderMap called on FMaterial %ls, owner is BeginDestroyed", *GetDebugName())
1770 Если (GameThreadShaderMap)
1772   Записывает в GameThreadShaderMap значение nullptr
1774   Объявляет — TRefCountPtr<FMaterial> Material = this;
1775   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseShaderMap)( [Material = MoveTemp(Material)](FRHICommandList& RHICmdList) { Material->RenderingThreadShaderMap = nullptr; Material->bRenderingThreadShaderMapIsComplete = false; })
```

<a id="sym-1337952"></a>

## FMaterial::ReleaseShaderMap::__anon437ff8cf0a02

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1777 · function

```
FMaterial::ReleaseShaderMap::__anon437ff8cf0a02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1777–1780

```
1776 Захват лямбды — [Material = MoveTemp(Material)]
1778 Записывает в Material->RenderingThreadShaderMap значение nullptr
1779 Записывает в Material->bRenderingThreadShaderMapIsComplete значение false
```

<a id="sym-1337953"></a>

## FMaterial::DiscardShaderMap

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1784 · function

```
void FMaterial::DiscardShaderMap()
```

AST · строки 1784–1791

```
1786 Вызывает check(RenderingThreadShaderMap == nullptr)
1787 Если (GameThreadShaderMap)
1789   Записывает в GameThreadShaderMap значение nullptr
```

<a id="sym-1337954"></a>

## FMaterialResource::GetMaterialDomain

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1793 · function

```
EMaterialDomain FMaterialResource::GetMaterialDomain() const
```

AST · строки 1793–1793

```
1793 Возвращает Material->MaterialDomain
```

<a id="sym-1337955"></a>

## FMaterialResource::IsTangentSpaceNormal

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1794 · function

```
bool FMaterialResource::IsTangentSpaceNormal() const
```

AST · строки 1794–1794

```
1794 Возвращает Material->bTangentSpaceNormal
```

<a id="sym-1337956"></a>

## FMaterialResource::ShouldGenerateSphericalParticleNormals

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1795 · function

```
bool FMaterialResource::ShouldGenerateSphericalParticleNormals() const
```

AST · строки 1795–1795

```
1795 Возвращает Material->bGenerateSphericalParticleNormals
```

<a id="sym-1337957"></a>

## FMaterialResource::ShouldDisableDepthTest

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1796 · function

```
bool FMaterialResource::ShouldDisableDepthTest() const
```

AST · строки 1796–1796

```
1796 Возвращает Material->bDisableDepthTest
```

<a id="sym-1337958"></a>

## FMaterialResource::ShouldWriteOnlyAlpha

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1797 · function

```
bool FMaterialResource::ShouldWriteOnlyAlpha() const
```

AST · строки 1797–1797

```
1797 Возвращает Material->bWriteOnlyAlpha
```

<a id="sym-1337959"></a>

## FMaterialResource::ShouldEnableResponsiveAA

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1798 · function

```
bool FMaterialResource::ShouldEnableResponsiveAA() const
```

AST · строки 1798–1798

```
1798 Возвращает Material->bEnableResponsiveAA
```

<a id="sym-1337960"></a>

## FMaterialResource::ShouldDoSSR

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1799 · function

```
bool FMaterialResource::ShouldDoSSR() const
```

AST · строки 1799–1799

```
1799 Возвращает Material->bScreenSpaceReflections
```

<a id="sym-1337961"></a>

## FMaterialResource::ShouldDoContactShadows

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1800 · function

```
bool FMaterialResource::ShouldDoContactShadows() const
```

AST · строки 1800–1800

```
1800 Возвращает Material->bContactShadows
```

<a id="sym-1337962"></a>

## FMaterialResource::HasPixelAnimation

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1801 · function

```
bool FMaterialResource::HasPixelAnimation() const
```

AST · строки 1801–1801

```
1801 Возвращает (MaterialInstance ? MaterialInstance->HasPixelAnimation() : Material->HasPixelAnimation()) && GetMaterialDomain() == MD_Surface && IsOpaqueOrMaskedBlendMode(GetBlendMode())
```

<a id="sym-1337963"></a>

## FMaterialResource::UsesTemporalResponsiveness

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1802 · function

```
bool FMaterialResource::UsesTemporalResponsiveness() const
```

AST · строки 1802–1802

```
1802 Возвращает GetCachedExpressionData().bUsesTemporalResponsiveness
```

<a id="sym-1337964"></a>

## FMaterialResource::UsesMotionVectorWorldOffset

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1803 · function

```
bool FMaterialResource::UsesMotionVectorWorldOffset() const
```

AST · строки 1803–1803

```
1803 Возвращает GetCachedExpressionData().bUsesMotionVectorWorldOffset
```

<a id="sym-1337965"></a>

## FMaterialResource::IsWireframe

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1804 · function

```
bool FMaterialResource::IsWireframe() const
```

AST · строки 1804–1804

```
1804 Возвращает Material->Wireframe
```

<a id="sym-1337966"></a>

## FMaterialResource::IsUIMaterial

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1805 · function

```
bool FMaterialResource::IsUIMaterial() const
```

Результат определяет оператор == для левого операнда Material->MaterialDomain и правого операнда MD_UI.

AST · строки 1805–1805

```
1805 Возвращает Material->MaterialDomain == MD_UI
```

<a id="sym-1337967"></a>

## FMaterialResource::IsPostProcessMaterial

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1806 · function

```
bool FMaterialResource::IsPostProcessMaterial() const
```

Результат определяет оператор == для левого операнда Material->MaterialDomain и правого операнда MD_PostProcess.

AST · строки 1806–1806

```
1806 Возвращает Material->MaterialDomain == MD_PostProcess
```

<a id="sym-1337968"></a>

## FMaterialResource::IsLightFunction

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1807 · function

```
bool FMaterialResource::IsLightFunction() const
```

Результат определяет оператор == для левого операнда Material->MaterialDomain и правого операнда MD_LightFunction.

AST · строки 1807–1807

```
1807 Возвращает Material->MaterialDomain == MD_LightFunction
```

<a id="sym-1337969"></a>

## FMaterialResource::IsDeferredDecal

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1808 · function

```
bool FMaterialResource::IsDeferredDecal() const
```

Результат определяет оператор == для левого операнда Material->MaterialDomain и правого операнда MD_DeferredDecal.

AST · строки 1808–1808

```
1808 Возвращает Material->MaterialDomain == MD_DeferredDecal
```

<a id="sym-1337970"></a>

## FMaterialResource::IsVolumetricPrimitive

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1809 · function

```
bool FMaterialResource::IsVolumetricPrimitive() const
```

Результат определяет оператор == для левого операнда Material->MaterialDomain и правого операнда MD_Volume.

AST · строки 1809–1809

```
1809 Возвращает Material->MaterialDomain == MD_Volume
```

<a id="sym-1337971"></a>

## FMaterialResource::IsSpecialEngineMaterial

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1810 · function

```
bool FMaterialResource::IsSpecialEngineMaterial() const
```

AST · строки 1810–1810

```
1810 Возвращает Material->bUsedAsSpecialEngineMaterial
```

<a id="sym-1337972"></a>

## FMaterialResource::HasVertexPositionOffsetConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1811 · function

```
bool FMaterialResource::HasVertexPositionOffsetConnected() const
```

AST · строки 1811–1811

```
1811 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_WorldPositionOffset)
```

<a id="sym-1337973"></a>

## FMaterialResource::HasPixelDepthOffsetConnected

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1812 · function

```
bool FMaterialResource::HasPixelDepthOffsetConnected() const
```

AST · строки 1812–1812

```
1812 Возвращает GetCachedExpressionData().IsPropertyConnected(MP_PixelDepthOffset)
```

<a id="sym-1337974"></a>

## FMaterialResource::GetShadingRate

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1813 · function

```
EMaterialShadingRate FMaterialResource::GetShadingRate() const
```

AST · строки 1813–1813

```
1813 Возвращает Material->ShadingRate
```

<a id="sym-1337975"></a>

## FMaterialResource::IsVariableRateShadingAllowed

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1814 · function

```
bool FMaterialResource::IsVariableRateShadingAllowed() const
```

AST · строки 1814–1814

```
1814 Возвращает Material->bAllowVariableRateShading
```

<a id="sym-1337976"></a>

## FMaterialResource::GetBaseMaterialPathName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1815 · function

```
FString FMaterialResource::GetBaseMaterialPathName() const
```

Возвращает результат Material->GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1815–1815

```
1815 Возвращает Material->GetPathName()
```

<a id="sym-1337977"></a>

## FMaterialResource::GetDebugName

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1816 · function

```
FString FMaterialResource::GetDebugName() const
```

AST · строки 1816–1824

```
1818 Если (MaterialInstance)
1820   Возвращает FString::Printf(TEXT("%s (MI:%s)"), *GetBaseMaterialPathName(), *MaterialInstance->GetPathName())
1823 Возвращает GetBaseMaterialPathName()
```

<a id="sym-1337978"></a>

## FMaterialResource::IsUsedWithEditorCompositing

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1826 · function

```
bool FMaterialResource::IsUsedWithEditorCompositing() const
```

AST · строки 1826–1829

```
1828 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_EditorCompositing) : Material->GetUsageByFlag(MATUSAGE_EditorCompositing)
```

<a id="sym-1337979"></a>

## FMaterialResource::IsUsedWithSkeletalMesh

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1831 · function

```
bool FMaterialResource::IsUsedWithSkeletalMesh() const
```

AST · строки 1831–1834

```
1833 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_SkeletalMesh) : Material->GetUsageByFlag(MATUSAGE_SkeletalMesh)
```

<a id="sym-1337980"></a>

## FMaterialResource::IsUsedWithGeometryCache

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1836 · function

```
bool FMaterialResource::IsUsedWithGeometryCache() const
```

AST · строки 1836–1839

```
1838 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_GeometryCache) : Material->GetUsageByFlag(MATUSAGE_GeometryCache)
```

<a id="sym-1337981"></a>

## FMaterialResource::IsUsedWithWater

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1841 · function

```
bool FMaterialResource::IsUsedWithWater() const
```

AST · строки 1841–1844

```
1843 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_Water) : Material->GetUsageByFlag(MATUSAGE_Water)
```

<a id="sym-1337982"></a>

## FMaterialResource::IsUsedWithHairStrands

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1846 · function

```
bool FMaterialResource::IsUsedWithHairStrands() const
```

AST · строки 1846–1849

```
1848 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_HairStrands) : Material->GetUsageByFlag(MATUSAGE_HairStrands)
```

<a id="sym-1337983"></a>

## FMaterialResource::IsUsedWithLidarPointCloud

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1851 · function

```
bool FMaterialResource::IsUsedWithLidarPointCloud() const
```

AST · строки 1851–1854

```
1853 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_LidarPointCloud) : Material->GetUsageByFlag(MATUSAGE_LidarPointCloud)
```

<a id="sym-1337984"></a>

## FMaterialResource::IsUsedWithVirtualHeightfieldMesh

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1856 · function

```
bool FMaterialResource::IsUsedWithVirtualHeightfieldMesh() const
```

AST · строки 1856–1859

```
1858 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_VirtualHeightfieldMesh) : Material->GetUsageByFlag(MATUSAGE_VirtualHeightfieldMesh)
```

<a id="sym-1337985"></a>

## FMaterialResource::IsUsedWithNeuralNetworks

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1861 · function

```
bool FMaterialResource::IsUsedWithNeuralNetworks() const
```

AST · строки 1861–1868

```
1863 Если (!Material->IsPostProcessMaterial())
1865   Возвращает false
1867 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_NeuralNetworks) : Material->GetUsageByFlag(MATUSAGE_NeuralNetworks)
```

<a id="sym-1337986"></a>

## FMaterialResource::IsUsedWithMeshDeformer

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1870 · function

```
bool FMaterialResource::IsUsedWithMeshDeformer() const
```

AST · строки 1870–1873

```
1872 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_MeshDeformer) : Material->GetUsageByFlag(MATUSAGE_MeshDeformer)
```

<a id="sym-1337987"></a>

## FMaterialResource::IsUsedWithInstancedSkinnedMesh

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1875 · function

```
bool FMaterialResource::IsUsedWithInstancedSkinnedMesh() const
```

AST · строки 1875–1878

```
1877 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_InstancedSkinnedMesh) : Material->GetUsageByFlag(MATUSAGE_InstancedSkinnedMesh)
```

<a id="sym-1337988"></a>

## FMaterialResource::IsUsedWithLandscape

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1880 · function

```
bool FMaterialResource::IsUsedWithLandscape() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1880–1883

```
1882 Возвращает false
```

<a id="sym-1337989"></a>

## FMaterialResource::IsUsedWithParticleSystem

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1885 · function

```
bool FMaterialResource::IsUsedWithParticleSystem() const
```

AST · строки 1885–1890

```
1887 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_ParticleSprites) || MaterialInstance->GetUsageByFlag(MATUSAGE_BeamTrails) : Material->GetUsageByFlag(MATUSAGE_ParticleSprites) || Material->GetUsageByFlag(MATUSAGE_BeamTrails)
```

<a id="sym-1337990"></a>

## FMaterialResource::IsUsedWithParticleSprites

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1892 · function

```
bool FMaterialResource::IsUsedWithParticleSprites() const
```

AST · строки 1892–1895

```
1894 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_ParticleSprites) : Material->GetUsageByFlag(MATUSAGE_ParticleSprites)
```

<a id="sym-1337991"></a>

## FMaterialResource::IsUsedWithBeamTrails

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1897 · function

```
bool FMaterialResource::IsUsedWithBeamTrails() const
```

AST · строки 1897–1900

```
1899 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_BeamTrails) : Material->GetUsageByFlag(MATUSAGE_BeamTrails)
```

<a id="sym-1337992"></a>

## FMaterialResource::IsUsedWithMeshParticles

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1902 · function

```
bool FMaterialResource::IsUsedWithMeshParticles() const
```

AST · строки 1902–1905

```
1904 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_MeshParticles) : Material->GetUsageByFlag(MATUSAGE_MeshParticles)
```

<a id="sym-1337993"></a>

## FMaterialResource::IsUsedWithNiagaraSprites

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1907 · function

```
bool FMaterialResource::IsUsedWithNiagaraSprites() const
```

AST · строки 1907–1910

```
1909 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_NiagaraSprites) : Material->GetUsageByFlag(MATUSAGE_NiagaraSprites)
```

<a id="sym-1337994"></a>

## FMaterialResource::IsUsedWithNiagaraRibbons

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1912 · function

```
bool FMaterialResource::IsUsedWithNiagaraRibbons() const
```

AST · строки 1912–1915

```
1914 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_NiagaraRibbons) : Material->GetUsageByFlag(MATUSAGE_NiagaraRibbons)
```

<a id="sym-1337995"></a>

## FMaterialResource::IsUsedWithNiagaraMeshParticles

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1917 · function

```
bool FMaterialResource::IsUsedWithNiagaraMeshParticles() const
```

AST · строки 1917–1920

```
1919 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_NiagaraMeshParticles) : Material->GetUsageByFlag(MATUSAGE_NiagaraMeshParticles)
```

<a id="sym-1337996"></a>

## FMaterialResource::IsUsedWithStaticLighting

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1922 · function

```
bool FMaterialResource::IsUsedWithStaticLighting() const
```

AST · строки 1922–1925

```
1924 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_StaticLighting) : Material->GetUsageByFlag(MATUSAGE_StaticLighting)
```

<a id="sym-1337997"></a>

## FMaterialResource::IsUsedWithMorphTargets

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1927 · function

```
bool FMaterialResource::IsUsedWithMorphTargets() const
```

AST · строки 1927–1930

```
1929 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_MorphTargets) : Material->GetUsageByFlag(MATUSAGE_MorphTargets)
```

<a id="sym-1337998"></a>

## FMaterialResource::IsUsedWithSplineMeshes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1932 · function

```
bool FMaterialResource::IsUsedWithSplineMeshes() const
```

AST · строки 1932–1935

```
1934 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_SplineMesh) : Material->GetUsageByFlag(MATUSAGE_SplineMesh)
```

<a id="sym-1337999"></a>

## FMaterialResource::IsUsedWithInstancedStaticMeshes

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1937 · function

```
bool FMaterialResource::IsUsedWithInstancedStaticMeshes() const
```

AST · строки 1937–1940

```
1939 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_InstancedStaticMeshes) : Material->GetUsageByFlag(MATUSAGE_InstancedStaticMeshes)
```

<a id="sym-1338000"></a>

## FMaterialResource::IsUsedWithGeometryCollections

Source/Runtime/Engine/Private/Materials/MaterialShared.cpp, строка 1942 · function

```
bool FMaterialResource::IsUsedWithGeometryCollections() const
```

AST · строки 1942–1945

```
1944 Возвращает MaterialInstance ? MaterialInstance->GetUsageByFlag(MATUSAGE_GeometryCollections) : Material->GetUsageByFlag(MATUSAGE_GeometryCollections)
```

