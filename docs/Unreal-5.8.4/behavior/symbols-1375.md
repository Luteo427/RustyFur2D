# Записи 1374001–1375000

[По модулям](README.md) · [Предыдущий том](symbols-1374.md) · [Следующий том](symbols-1376.md)

<a id="sym-1374001"></a>

## FMaterial::GetMatDefaultTextureIdx

Source/Runtime/Engine/Public/MaterialShared.h, строка 2810 · prototype

```
int32 FMaterial::GetMatDefaultTextureIdx(TObjectPtr<UObject> InTexture) const
```

Явное объявление · строки 2810–2810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374002"></a>

## FMaterial::GetMatDefaultTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 2811 · prototype

```
const TArray<TObjectPtr<UObject>> & FMaterial::GetMatDefaultTextures() const
```

Явное объявление · строки 2811–2811

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374003"></a>

## FMaterial::GetReferencedTextureCollections

Source/Runtime/Engine/Public/MaterialShared.h, строка 2814 · prototype

```
TConstArrayView<TObjectPtr<UTextureCollection>> FMaterial::GetReferencedTextureCollections() const
```

Явное объявление · строки 2814–2814

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374004"></a>

## FMaterial::GetShader

Source/Runtime/Engine/Public/MaterialShared.h, строка 2821 · function

```
TShaderRef<ShaderType> FMaterial::GetShader(FVertexFactoryType * VertexFactoryType,const typename ShaderType::FPermutationDomain & PermutationVector,bool bFatalIfMissing=true) const
```

AST · строки 2821–2824

```
2823 Возвращает GetShader<ShaderType>(VertexFactoryType, PermutationVector.ToDimensionValueId(), bFatalIfMissing)
```

<a id="sym-1374005"></a>

## FMaterial::GetShader

Source/Runtime/Engine/Public/MaterialShared.h, строка 2827 · function

```
TShaderRef<ShaderType> FMaterial::GetShader(FVertexFactoryType * VertexFactoryType,int32 PermutationId=0,bool bFatalIfMissing=true) const
```

AST · строки 2827–2830

```
2829 Возвращает TShaderRef<ShaderType>::Cast(GetShader(&ShaderType::GetStaticType(), VertexFactoryType, PermutationId, bFatalIfMissing))
```

<a id="sym-1374006"></a>

## FMaterial::GetShaderPipeline

Source/Runtime/Engine/Public/MaterialShared.h, строка 2832 · prototype

```
FShaderPipelineRef FMaterial::GetShaderPipeline(class FShaderPipelineType * ShaderPipelineType,FVertexFactoryType * VertexFactoryType,bool bFatalIfNotFound=true) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338163)

<a id="sym-1374007"></a>

## FMaterial::TryGetShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2834 · prototype

```
bool FMaterial::TryGetShaders(const FMaterialShaderTypes & InTypes,const FVertexFactoryType * InVertexFactoryType,FMaterialShaders & OutShaders) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338158)

<a id="sym-1374008"></a>

## FMaterial::HasShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2836 · prototype

```
bool FMaterial::HasShaders(const FMaterialShaderTypes & InTypes,const FVertexFactoryType * InVertexFactoryType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338160)

<a id="sym-1374009"></a>

## FMaterial::ShouldCacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2839 · prototype

```
bool FMaterial::ShouldCacheShaders(const EShaderPlatform ShaderPlatform,const FMaterialShaderTypes & InTypes,const FVertexFactoryType * InVertexFactoryType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338161)

<a id="sym-1374010"></a>

## FMaterial::ShouldCacheShaders

Source/Runtime/Engine/Public/MaterialShared.h, строка 2840 · prototype

```
bool FMaterial::ShouldCacheShaders(const FMaterialShaderTypes & InTypes,const FVertexFactoryType * InVertexFactoryType) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338162)

<a id="sym-1374011"></a>

## FMaterial::SubmitCompileJobs_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2843 · prototype

```
void FMaterial::SubmitCompileJobs_GameThread(EShaderCompileJobPriority Priority)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338174)

<a id="sym-1374012"></a>

## FMaterial::SubmitCompileJobs_RenderThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 2844 · prototype

```
void FMaterial::SubmitCompileJobs_RenderThread(EShaderCompileJobPriority Priority) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338175)

<a id="sym-1374013"></a>

## FMaterial::GetMaterialUsageDescription

Source/Runtime/Engine/Public/MaterialShared.h, строка 2848 · prototype

```
FString FMaterial::GetMaterialUsageDescription() const
```

Явное объявление · строки 2848–2848

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374014"></a>

## FMaterial::GetAllowDevelopmentShaderCompile

Source/Runtime/Engine/Public/MaterialShared.h, строка 2851 · function

```
bool FMaterial::GetAllowDevelopmentShaderCompile() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2851–2851

```
2851 Возвращает true
```

<a id="sym-1374015"></a>

## FMaterial::GetMaterialShaderMapUsage

Source/Runtime/Engine/Public/MaterialShared.h, строка 2854 · function

```
EMaterialShaderMapUsage::Type FMaterial::GetMaterialShaderMapUsage() const
```

AST · строки 2854–2854

```
2854 Возвращает EMaterialShaderMapUsage::Default
```

<a id="sym-1374016"></a>

## FMaterial::GetMaterialExpressionSource

Source/Runtime/Engine/Public/MaterialShared.h, строка 2862 · prototype

```
bool FMaterial::GetMaterialExpressionSource(FString & OutSource)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338192)

Комментарий исходника

```
Get user source code for the material, with a list of code snippets to highlight representing the code for each MaterialExpression
@param OutSource - generated source code
@param OutHighlightMap - source code highlight list
@return - true on Success
```

<a id="sym-1374017"></a>

## FMaterial::GetPreshaderStats

Source/Runtime/Engine/Public/MaterialShared.h, строка 2865 · prototype

```
void FMaterial::GetPreshaderStats(uint32 & TotalParameters,uint32 & TotalOps) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338194)

Комментарий исходника

```
Returns summary statistics for preshaders
```

<a id="sym-1374018"></a>

## FMaterial::WritesEveryPixel

Source/Runtime/Engine/Public/MaterialShared.h, строка 2868 · prototype

```
bool FMaterial::WritesEveryPixel(bool bShadowPass=false) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338195)

Комментарий исходника

```
Helper function to look at both IsMasked and IsDitheredLODTransition to determine if it writes every pixel
```

<a id="sym-1374019"></a>

## FMaterial::WritesEveryPixel

Source/Runtime/Engine/Public/MaterialShared.h, строка 2869 · prototype

```
bool FMaterial::WritesEveryPixel(bool bShadowPass,bool bVFTypeSupportsNullPixelShader) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338196)

<a id="sym-1374020"></a>

## FMaterial::WritesEveryPixel

Source/Runtime/Engine/Public/MaterialShared.h, строка 2870 · prototype

```
bool FMaterial::WritesEveryPixel(bool bShadowPass,bool bVFTypeSupportsNullPixelShader,bool bOpacityMaskIsOpaque) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338197)

<a id="sym-1374021"></a>

## FMaterial::SetupExtraCompilationSettings

Source/Runtime/Engine/Public/MaterialShared.h, строка 2874 · function

```
void FMaterial::SetupExtraCompilationSettings(const EShaderPlatform Platform,FExtraShaderCompilerSettings & Settings) const
```

Передаёт управление SetupExtraCompilationSettings с аргументами Settings. Сам вызов записан как отдельная инструкция.

AST · строки 2874–2874

```
2874 Вызывает SetupExtraCompilationSettings(Settings)
```

<a id="sym-1374022"></a>

## FMaterial::SetupExtraCompilationSettings

Source/Runtime/Engine/Public/MaterialShared.h, строка 2875 · function

```
void FMaterial::SetupExtraCompilationSettings(FExtraShaderCompilerSettings & Settings) const
```

AST · строки 2875–2875

```
2875 Пустое тело функции.
```

<a id="sym-1374023"></a>

## FMaterial::DumpDebugInfo

Source/Runtime/Engine/Public/MaterialShared.h, строка 2877 · prototype

```
void FMaterial::DumpDebugInfo(FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338199)

<a id="sym-1374024"></a>

## FMaterial::SaveShaderStableKeys

Source/Runtime/Engine/Public/MaterialShared.h, строка 2879 · prototype

```
void FMaterial::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform,struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338200)

<a id="sym-1374025"></a>

## FMaterial::SaveShaderStableKeys

Source/Runtime/Engine/Public/MaterialShared.h, строка 2880 · prototype

```
void FMaterial::SaveShaderStableKeys(struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338201)

<a id="sym-1374026"></a>

## FMaterial::GetShaderTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2892 · prototype

```
void FMaterial::GetShaderTypes(EShaderPlatform Platform,const FPlatformTypeLayoutParameters & LayoutParams,TArray<FDebugShaderTypeInfo> & OutShaderInfo) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338204)

Комментарий исходника

```
Gathers a list of shader types sorted by vertex factory types that should be cached for this material.  Avoids doing expensive material
and shader compilation to acquire this information.

@param	Platform		The shader platform to get info for.
@param	OutShaderInfo	Array of results sorted by vertex factory type, and shader type.
```

<a id="sym-1374027"></a>

## FMaterial::GetShaderTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2896 · prototype

```
void FMaterial::GetShaderTypes(const FPlatformTypeLayoutParameters & LayoutParams,TArray<FDebugShaderTypeInfo> & OutShaderInfo) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338205)

Комментарий исходника

```
Returns shader types based on conservative Shader Parameters.
```

<a id="sym-1374028"></a>

## FMaterial::GetShaderTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 2899 · prototype

```
void FMaterial::GetShaderTypes(const FPlatformTypeLayoutParameters & LayoutParams,TArray<FDebugShaderTypeInfo> & OutShaderInfo,const FMaterialShaderParameters & InParameters) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338206)

Комментарий исходника

```
Returns shader types based on given Shader Parameters.
```

<a id="sym-1374029"></a>

## FMaterial::GetShaderTypesForLayout

Source/Runtime/Engine/Public/MaterialShared.h, строка 2902 · prototype

```
void FMaterial::GetShaderTypesForLayout(EShaderPlatform Platform,const FShaderMapLayout & Layout,FVertexFactoryType * VertexFactory,TArray<FDebugShaderTypeInfo> & OutShaderInfo) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338202)

<a id="sym-1374030"></a>

## FMaterial::GetShaderTypesForLayout

Source/Runtime/Engine/Public/MaterialShared.h, строка 2903 · prototype

```
void FMaterial::GetShaderTypesForLayout(const FShaderMapLayout & Layout,FVertexFactoryType * VertexFactory,TArray<FDebugShaderTypeInfo> & OutShaderInfo) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338203)

<a id="sym-1374031"></a>

## FMaterial::AddEditorLoadedMaterialResource

Source/Runtime/Engine/Public/MaterialShared.h, строка 2911 · function

```
void FMaterial::AddEditorLoadedMaterialResource(FMaterial * Material)
```

Передаёт управление EditorLoadedMaterialResources.Add с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 2911–2914

```
2913 Вызывает EditorLoadedMaterialResources.Add(Material)
```

<a id="sym-1374032"></a>

## FMaterial::UpdateEditorLoadedMaterialResources

Source/Runtime/Engine/Public/MaterialShared.h, строка 2917 · prototype

```
void FMaterial::UpdateEditorLoadedMaterialResources(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338198)

Комментарий исходника

```
Recompiles any materials in the EditorLoadedMaterialResources list if they are not complete.
```

<a id="sym-1374033"></a>

## FMaterial::GetAssetPath

Source/Runtime/Engine/Public/MaterialShared.h, строка 2920 · function

```
FName FMaterial::GetAssetPath() const
```

AST · строки 2920–2920

```
2920 Возвращает NAME_None
```

<a id="sym-1374034"></a>

## FMaterial::GetFullPath

Source/Runtime/Engine/Public/MaterialShared.h, строка 2924 · function

```
FString FMaterial::GetFullPath() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2924–2924

```
2924 Возвращает TEXT("")
```

<a id="sym-1374035"></a>

## FMaterial::BeginAllowCachingStaticParameterValues

Source/Runtime/Engine/Public/MaterialShared.h, строка 2927 · function

```
void FMaterial::BeginAllowCachingStaticParameterValues()
```

Границы Ctags · строки 2927–2927

```
2927 Пустое тело функции.
```

<a id="sym-1374036"></a>

## FMaterial::EndAllowCachingStaticParameterValues

Source/Runtime/Engine/Public/MaterialShared.h, строка 2928 · function

```
void FMaterial::EndAllowCachingStaticParameterValues()
```

Границы Ctags · строки 2928–2928

```
2928 Пустое тело функции.
```

<a id="sym-1374037"></a>

## FMaterial::SetOwnerBeginDestroyed

Source/Runtime/Engine/Public/MaterialShared.h, строка 2932 · function

```
void FMaterial::SetOwnerBeginDestroyed()
```

Выполняет присваивание bOwnerBeginDestroyed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2932–2932

```
2932 Записывает в bOwnerBeginDestroyed значение true
```

<a id="sym-1374038"></a>

## FMaterial::IsOwnerBeginDestroyed

Source/Runtime/Engine/Public/MaterialShared.h, строка 2933 · function

```
bool FMaterial::IsOwnerBeginDestroyed() const
```

AST · строки 2933–2933

```
2933 Возвращает bOwnerBeginDestroyed
```

<a id="sym-1374039"></a>

## FMaterial::SetOwnerBeginDestroyed

Source/Runtime/Engine/Public/MaterialShared.h, строка 2935 · function

```
void FMaterial::SetOwnerBeginDestroyed()
```

AST · строки 2935–2935

```
2935 Пустое тело функции.
```

<a id="sym-1374040"></a>

## FMaterial::IsOwnerBeginDestroyed

Source/Runtime/Engine/Public/MaterialShared.h, строка 2936 · function

```
bool FMaterial::IsOwnerBeginDestroyed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2936–2936

```
2936 Возвращает false
```

<a id="sym-1374041"></a>

## FMaterial::GatherCustomOutputExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 2941 · function

```
void FMaterial::GatherCustomOutputExpressions(TArray<class UMaterialExpressionCustomOutput * > & OutCustomOutputs) const
```

AST · строки 2941–2941

```
2941 Пустое тело функции.
```

<a id="sym-1374042"></a>

## FMaterial::GatherExpressionsForCustomInterpolators

Source/Runtime/Engine/Public/MaterialShared.h, строка 2944 · function

```
void FMaterial::GatherExpressionsForCustomInterpolators(TArray<class UMaterialExpression * > & OutExpressions) const
```

AST · строки 2944–2944

```
2944 Пустое тело функции.
```

<a id="sym-1374043"></a>

## FMaterial::GetODSCMetaData

Source/Runtime/Engine/Public/MaterialShared.h, строка 2948 · function

```
uint8 FMaterial::GetODSCMetaData() const
```

Возвращает результат ODSCMetaData.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2948–2948

```
2948 Возвращает ODSCMetaData.load(std::memory_order_relaxed)
```

<a id="sym-1374044"></a>

## FMaterial::SetODSCMetaData

Source/Runtime/Engine/Public/MaterialShared.h, строка 2949 · function

```
void FMaterial::SetODSCMetaData(uint8 InODSCMetaData) const
```

Передаёт управление ODSCMetaData.store с аргументами InODSCMetaData, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 2949–2949

```
2949 Вызывает ODSCMetaData.store(InODSCMetaData, std::memory_order_relaxed)
```

<a id="sym-1374045"></a>

## FMaterial::FeedbackMaterialLayersInstancedGraphFromCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2952 · function

```
void FMaterial::FeedbackMaterialLayersInstancedGraphFromCompilation(const FMaterialLayersFunctions * InLayers)
```

AST · строки 2952–2952

```
2952 Пустое тело функции.
```

<a id="sym-1374046"></a>

## FMaterial::GetMaterialLayers

Source/Runtime/Engine/Public/MaterialShared.h, строка 2953 · function

```
const FMaterialLayersFunctions * FMaterial::GetMaterialLayers() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2953–2953

```
2953 Возвращает nullptr
```

<a id="sym-1374047"></a>

## FMaterial::GetShaderMapToUse

Source/Runtime/Engine/Public/MaterialShared.h, строка 2958 · prototype

```
const FMaterialShaderMap * FMaterial::GetShaderMapToUse() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337875)

Комментарий исходника

```
shared code needed for GetUniformScalarParameterExpressions, GetUniformVectorParameterExpressions, GetUniformCubeTextureExpressions..
@return can be 0
```

<a id="sym-1374048"></a>

## FMaterial::AddShaderMapIDsWithUnfinishedCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2964 · prototype

```
void FMaterial::AddShaderMapIDsWithUnfinishedCompilation(TArray<int32> & ShaderMapIds)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337866)

Комментарий исходника

```
Fills the passed array with IDs of shader maps unfinished compilation jobs.
```

<a id="sym-1374049"></a>

## FMaterial::GetGameThreadCompilingShaderMapId

Source/Runtime/Engine/Public/MaterialShared.h, строка 2966 · function

```
uint32 FMaterial::GetGameThreadCompilingShaderMapId() const
```

AST · строки 2966–2966

```
2966 Возвращает GameThreadCompilingShaderMapId
```

<a id="sym-1374050"></a>

## FMaterial::CheckInValidStateForCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 2972 · function

```
bool FMaterial::CheckInValidStateForCompilation(class FMaterialCompiler * Compiler) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2972–2972

```
2972 Возвращает true
```

<a id="sym-1374051"></a>

## FMaterial::CompilePropertyAndSetMaterialProperty

Source/Runtime/Engine/Public/MaterialShared.h, строка 2980 · prototype

```
int32 FMaterial::CompilePropertyAndSetMaterialProperty(EMaterialProperty Property,class FMaterialCompiler * Compiler,EShaderFrequency OverrideShaderFrequency=SF_NumFrequencies,bool bUsePreviousFrameTime=false) const
```

Явное объявление · строки 2980–2980

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374052"></a>

## FMaterial::CompileCustomAttribute

Source/Runtime/Engine/Public/MaterialShared.h, строка 2983 · function

```
int32 FMaterial::CompileCustomAttribute(const FGuid & AttributeID,class FMaterialCompiler * Compiler) const
```

AST · строки 2983–2983

```
2983 Возвращает INDEX_NONE
```

<a id="sym-1374053"></a>

## FMaterial::GetBaseMaterialPathName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2986 · function

```
FString FMaterial::GetBaseMaterialPathName() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2986–2986

```
2986 Возвращает TEXT("")
```

<a id="sym-1374054"></a>

## FMaterial::GetDebugName

Source/Runtime/Engine/Public/MaterialShared.h, строка 2988 · function

```
FString FMaterial::GetDebugName() const
```

Возвращает результат GetBaseMaterialPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2988–2988

```
2988 Возвращает GetBaseMaterialPathName()
```

<a id="sym-1374055"></a>

## FMaterial::SetQualityLevelProperties

Source/Runtime/Engine/Public/MaterialShared.h, строка 2991 · function

```
void FMaterial::SetQualityLevelProperties(ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQualityLevel=EMaterialQualityLevel::Num)
```

AST · строки 2991–2994

```
2993 Вызывает SetQualityLevelProperties(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel), InQualityLevel)
```

<a id="sym-1374056"></a>

## FMaterial::SetQualityLevelProperties

Source/Runtime/Engine/Public/MaterialShared.h, строка 2996 · function

```
void FMaterial::SetQualityLevelProperties(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type InQualityLevel=EMaterialQualityLevel::Num)
```

AST · строки 2996–3006

```
2998 Записывает в QualityLevel значение InQualityLevel
3000 Ветка препроцессора — #if WITH_EDITOR
3001   Записывает в FeatureLevel значение FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(InShaderPlatform)
3002   Записывает в ShaderPlatform значение InShaderPlatform
3003   Ветка препроцессора — #else
3004     Записывает в FeatureLevel значение GMaxRHIFeatureLevel
```

<a id="sym-1374057"></a>

## FMaterial::GetShaderMapUsage

Source/Runtime/Engine/Public/MaterialShared.h, строка 3013 · function

```
EMaterialShaderMapUsage::Type FMaterial::GetShaderMapUsage() const
```

AST · строки 3013–3013

```
3013 Возвращает EMaterialShaderMapUsage::Default
```

<a id="sym-1374058"></a>

## FMaterial::GetMaterialId

Source/Runtime/Engine/Public/MaterialShared.h, строка 3016 · prototype

```
FGuid FMaterial::GetMaterialId() const
```

Явное объявление · строки 3016–3016

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374059"></a>

## FMaterial::GetDependentShaderAndVFTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 3020 · prototype

```
void FMaterial::GetDependentShaderAndVFTypes(EShaderPlatform Platform,const FPlatformTypeLayoutParameters & LayoutParams,TArray<FShaderType * > & OutShaderTypes,TArray<const FShaderPipelineType * > & OutShaderPipelineTypes,TArray<FVertexFactoryType * > & OutVFTypes) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338187)

Комментарий исходника

```
Produces arrays of any shader and vertex factory type that this material is dependent on, using conservative parameters.
```

<a id="sym-1374060"></a>

## FMaterial::GetDependentShaderAndVFTypes

Source/Runtime/Engine/Public/MaterialShared.h, строка 3021 · prototype

```
void FMaterial::GetDependentShaderAndVFTypes(const FPlatformTypeLayoutParameters & LayoutParams,TArray<FShaderType * > & OutShaderTypes,TArray<const FShaderPipelineType * > & OutShaderPipelineTypes,TArray<FVertexFactoryType * > & OutVFTypes) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338188)

<a id="sym-1374061"></a>

## FMaterial::GetLoadedCookedShaderMapId

Source/Runtime/Engine/Public/MaterialShared.h, строка 3023 · function

```
bool FMaterial::GetLoadedCookedShaderMapId() const
```

AST · строки 3023–3023

```
3023 Возвращает bLoadedCookedShaderMapId
```

<a id="sym-1374062"></a>

## FMaterial::SetCompilingShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 3026 · prototype

```
void FMaterial::SetCompilingShaderMap(FMaterialShaderMap * InMaterialShaderMap)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337927)

<a id="sym-1374063"></a>

## FMaterial::GetMaterialGraphNodePreviewExpression

Source/Runtime/Engine/Public/MaterialShared.h, строка 3033 · function

```
UMaterialExpression * FMaterial::GetMaterialGraphNodePreviewExpression() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 3033–3033

```
3033 Возвращает nullptr
```

<a id="sym-1374064"></a>

## FMaterial::SetAllowPixelDepthOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 3036 · function

```
void FMaterial::SetAllowPixelDepthOffset(bool bEnable)
```

Выполняет присваивание bAllowPixelDepthOffset из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3036–3036

```
3036 Записывает в bAllowPixelDepthOffset значение bEnable
```

<a id="sym-1374065"></a>

## FMaterial::AllowPixelDepthOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 3037 · function

```
bool FMaterial::AllowPixelDepthOffset() const
```

AST · строки 3037–3037

```
3037 Возвращает bAllowPixelDepthOffset
```

<a id="sym-1374066"></a>

## FMaterial::ReleaseGameThreadCompilingShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 3041 · prototype

```
bool FMaterial::ReleaseGameThreadCompilingShaderMap()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337929)

<a id="sym-1374067"></a>

## FMaterial::ReleaseRenderThreadCompilingShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 3043 · prototype

```
void FMaterial::ReleaseRenderThreadCompilingShaderMap()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337930)

<a id="sym-1374068"></a>

## FMaterial::BeginCompileShaderMap

Source/Runtime/Engine/Public/MaterialShared.h, строка 3151 · prototype

```
bool FMaterial::BeginCompileShaderMap(const FMaterialShaderMapId & ShaderMapId,const FStaticParameterSet & StaticParameterSet,EMaterialShaderPrecompileMode PrecompileMode,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338150)

Комментарий исходника

```
Compiles this material for Platform, storing the result in OutShaderMap if the compile was synchronous
```

<a id="sym-1374069"></a>

## FMaterial::Translate_Legacy

Source/Runtime/Engine/Public/MaterialShared.h, строка 3157 · prototype

```
bool FMaterial::Translate_Legacy(const FMaterialShaderMapId & InShaderMapId,const FStaticParameterSet & InStaticParameters,const ITargetPlatform * InTargetPlatform,FMaterialCompilationOutput & OutCompilationOutput,TRefCountPtr<FSharedShaderCompilerEnvironment> & OutMaterialEnvironment)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338146)

<a id="sym-1374070"></a>

## FMaterial::Translate_New

Source/Runtime/Engine/Public/MaterialShared.h, строка 3163 · prototype

```
bool FMaterial::Translate_New(const FMaterialShaderMapId & InShaderMapId,const FStaticParameterSet & InStaticParameters,const ITargetPlatform * InTargetPlatform,FMaterialCompilationOutput & OutCompilationOutput,TRefCountPtr<FSharedShaderCompilerEnvironment> & OutMaterialEnvironment)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338148)

<a id="sym-1374071"></a>

## FMaterial::Translate

Source/Runtime/Engine/Public/MaterialShared.h, строка 3169 · prototype

```
bool FMaterial::Translate(const FMaterialShaderMapId & InShaderMapId,const FStaticParameterSet & InStaticParameters,const ITargetPlatform * InTargetPlatform,FMaterialCompilationOutput & OutCompilationOutput,TRefCountPtr<FSharedShaderCompilerEnvironment> & OutMaterialEnvironment)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338149)

<a id="sym-1374072"></a>

## FMaterial::SetupMaterialEnvironment

Source/Runtime/Engine/Public/MaterialShared.h, строка 3176 · prototype

```
void FMaterial::SetupMaterialEnvironment(TConstArrayView<FShaderParametersMetadata * > InUniformBufferStructs,const FUniformExpressionSet & InUniformExpressionSet,FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338124)

Комментарий исходника

```
Populates OutEnvironment with defines needed to compile shaders for this material.
```

<a id="sym-1374073"></a>

## FMaterial::GetOutputPrecision

Source/Runtime/Engine/Public/MaterialShared.h, строка 3184 · prototype

```
void FMaterial::GetOutputPrecision(EMaterialFloatPrecisionMode FloatPrecisionMode,bool & bFullPrecisionInPS,bool & bFullPrecisionInMaterial)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338157)

Комментарий исходника

```
Get the float precision mode for the material and shader taking into account any project wide precision values
```

<a id="sym-1374074"></a>

## FMaterial::GetShader

Source/Runtime/Engine/Public/MaterialShared.h, строка 3189 · prototype

```
TShaderRef<FShader> FMaterial::GetShader(class FMeshMaterialShaderType * ShaderType,FVertexFactoryType * VertexFactoryType,int32 PermutationId,bool bFatalIfMissing=true) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338155)

Комментарий исходника

```
Finds the shader matching the template type and the passed in vertex factory, asserts if not found.
```

<a id="sym-1374075"></a>

## FMaterial::GetReferencedTexturesHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 3192 · prototype

```
uint64 FMaterial::GetReferencedTexturesHash() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338189)

<a id="sym-1374076"></a>

## FMaterial::GetExpressionIncludesHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 3194 · prototype

```
uint64 FMaterial::GetExpressionIncludesHash() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338190)

<a id="sym-1374077"></a>

## FMaterial::GetExternalCodeReferencesHash

Source/Runtime/Engine/Public/MaterialShared.h, строка 3196 · prototype

```
uint64 FMaterial::GetExternalCodeReferencesHash() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338191)

<a id="sym-1374078"></a>

## FMaterialResource::FMaterialResource

Source/Runtime/Engine/Public/MaterialShared.h, строка 3215 · prototype

```
FMaterialResource::FMaterialResource()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333753)

<a id="sym-1374079"></a>

## FMaterialResource::~FMaterialResource

Source/Runtime/Engine/Public/MaterialShared.h, строка 3216 · prototype

```
FMaterialResource::~FMaterialResource()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333754)

<a id="sym-1374080"></a>

## FMaterialResource::SetMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3218 · function

```
void FMaterialResource::SetMaterial(UMaterial * InMaterial,UMaterialInstance * InInstance,EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type InQualityLevel=EMaterialQualityLevel::Num)
```

AST · строки 3218–3223

```
3220 Записывает в Material значение InMaterial
3221 Записывает в MaterialInstance значение InInstance
3222 Вызывает SetQualityLevelProperties(InShaderPlatform, InQualityLevel)
```

<a id="sym-1374081"></a>

## FMaterialResource::GetSamplerUsage

Source/Runtime/Engine/Public/MaterialShared.h, строка 3227 · prototype

```
int32 FMaterialResource::GetSamplerUsage() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338176)

Комментарий исходника

```
Returns the number of samplers used in this material, or -1 if the material does not have a valid shader map (compile error or still compiling).
```

<a id="sym-1374082"></a>

## FMaterialResource::GetUserInterpolatorUsage

Source/Runtime/Engine/Public/MaterialShared.h, строка 3231 · prototype

```
void FMaterialResource::GetUserInterpolatorUsage(uint32 & NumUsedUVScalars,uint32 & NumUsedCustomInterpolatorScalars) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338177)

<a id="sym-1374083"></a>

## FMaterialResource::GetEstimatedNumTextureSamples

Source/Runtime/Engine/Public/MaterialShared.h, строка 3232 · prototype

```
void FMaterialResource::GetEstimatedNumTextureSamples(uint32 & VSSamples,uint32 & PSSamples) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338178)

<a id="sym-1374084"></a>

## FMaterialResource::GetEstimatedNumVirtualTextureLookups

Source/Runtime/Engine/Public/MaterialShared.h, строка 3233 · prototype

```
uint32 FMaterialResource::GetEstimatedNumVirtualTextureLookups() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338179)

<a id="sym-1374085"></a>

## FMaterialResource::GetEstimatedLWCFuncUsages

Source/Runtime/Engine/Public/MaterialShared.h, строка 3235 · prototype

```
void FMaterialResource::GetEstimatedLWCFuncUsages(FLWCUsagesArray & UsagesVS,FLWCUsagesArray & UsagesPS,FLWCUsagesArray & UsagesCS) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338180)

<a id="sym-1374086"></a>

## FMaterialResource::GetNumVirtualTextureStacks

Source/Runtime/Engine/Public/MaterialShared.h, строка 3237 · prototype

```
uint32 FMaterialResource::GetNumVirtualTextureStacks() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338181)

<a id="sym-1374087"></a>

## FMaterialResource::GetMaterialUsageDescription

Source/Runtime/Engine/Public/MaterialShared.h, строка 3239 · prototype

```
FString FMaterialResource::GetMaterialUsageDescription() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338182)

<a id="sym-1374088"></a>

## FMaterialResource::BuildShaderMapIdOverride

Source/Runtime/Engine/Public/MaterialShared.h, строка 3243 · prototype

```
void FMaterialResource::BuildShaderMapIdOverride(const FBuildShaderMapIdArgs & Args) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333761)

<a id="sym-1374089"></a>

## FMaterialResource::GetStaticParameterSet

Source/Runtime/Engine/Public/MaterialShared.h, строка 3246 · prototype

```
void FMaterialResource::GetStaticParameterSet(FStaticParameterSet & OutSet) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333762)

<a id="sym-1374090"></a>

## FMaterialResource::BeginAllowCachingStaticParameterValues

Source/Runtime/Engine/Public/MaterialShared.h, строка 3249 · prototype

```
void FMaterialResource::BeginAllowCachingStaticParameterValues()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333759)

<a id="sym-1374091"></a>

## FMaterialResource::EndAllowCachingStaticParameterValues

Source/Runtime/Engine/Public/MaterialShared.h, строка 3250 · prototype

```
void FMaterialResource::EndAllowCachingStaticParameterValues()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333760)

<a id="sym-1374092"></a>

## FMaterialResource::GetMaterialDomain

Source/Runtime/Engine/Public/MaterialShared.h, строка 3252 · prototype

```
EMaterialDomain FMaterialResource::GetMaterialDomain() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337954)

<a id="sym-1374093"></a>

## FMaterialResource::IsTwoSided

Source/Runtime/Engine/Public/MaterialShared.h, строка 3253 · prototype

```
bool FMaterialResource::IsTwoSided() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338036)

<a id="sym-1374094"></a>

## FMaterialResource::IsThinSurface

Source/Runtime/Engine/Public/MaterialShared.h, строка 3254 · prototype

```
bool FMaterialResource::IsThinSurface() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338037)

<a id="sym-1374095"></a>

## FMaterialResource::IsDitheredLODTransition

Source/Runtime/Engine/Public/MaterialShared.h, строка 3255 · prototype

```
bool FMaterialResource::IsDitheredLODTransition() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338038)

<a id="sym-1374096"></a>

## FMaterialResource::IsTranslucencyWritingCustomDepth

Source/Runtime/Engine/Public/MaterialShared.h, строка 3256 · prototype

```
bool FMaterialResource::IsTranslucencyWritingCustomDepth() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338039)

<a id="sym-1374097"></a>

## FMaterialResource::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Public/MaterialShared.h, строка 3257 · prototype

```
bool FMaterialResource::IsTranslucencyWritingVelocity() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338040)

<a id="sym-1374098"></a>

## FMaterialResource::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Public/MaterialShared.h, строка 3258 · prototype

```
bool FMaterialResource::IsTranslucencyVelocityFromDepth() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338041)

<a id="sym-1374099"></a>

## FMaterialResource::IsTranslucencyWritingFrontLayerTransparency

Source/Runtime/Engine/Public/MaterialShared.h, строка 3259 · prototype

```
bool FMaterialResource::IsTranslucencyWritingFrontLayerTransparency() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338042)

<a id="sym-1374100"></a>

## FMaterialResource::IsTangentSpaceNormal

Source/Runtime/Engine/Public/MaterialShared.h, строка 3260 · prototype

```
bool FMaterialResource::IsTangentSpaceNormal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337955)

<a id="sym-1374101"></a>

## FMaterialResource::ShouldGenerateSphericalParticleNormals

Source/Runtime/Engine/Public/MaterialShared.h, строка 3261 · prototype

```
bool FMaterialResource::ShouldGenerateSphericalParticleNormals() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337956)

<a id="sym-1374102"></a>

## FMaterialResource::ShouldDisableDepthTest

Source/Runtime/Engine/Public/MaterialShared.h, строка 3262 · prototype

```
bool FMaterialResource::ShouldDisableDepthTest() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337957)

<a id="sym-1374103"></a>

## FMaterialResource::ShouldWriteOnlyAlpha

Source/Runtime/Engine/Public/MaterialShared.h, строка 3263 · prototype

```
bool FMaterialResource::ShouldWriteOnlyAlpha() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337958)

<a id="sym-1374104"></a>

## FMaterialResource::ShouldEnableResponsiveAA

Source/Runtime/Engine/Public/MaterialShared.h, строка 3264 · prototype

```
bool FMaterialResource::ShouldEnableResponsiveAA() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337959)

<a id="sym-1374105"></a>

## FMaterialResource::ShouldDoSSR

Source/Runtime/Engine/Public/MaterialShared.h, строка 3265 · prototype

```
bool FMaterialResource::ShouldDoSSR() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337960)

<a id="sym-1374106"></a>

## FMaterialResource::ShouldDoContactShadows

Source/Runtime/Engine/Public/MaterialShared.h, строка 3266 · prototype

```
bool FMaterialResource::ShouldDoContactShadows() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337961)

<a id="sym-1374107"></a>

## FMaterialResource::HasPixelAnimation

Source/Runtime/Engine/Public/MaterialShared.h, строка 3267 · prototype

```
bool FMaterialResource::HasPixelAnimation() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337962)

<a id="sym-1374108"></a>

## FMaterialResource::UsesTemporalResponsiveness

Source/Runtime/Engine/Public/MaterialShared.h, строка 3268 · prototype

```
bool FMaterialResource::UsesTemporalResponsiveness() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337963)

<a id="sym-1374109"></a>

## FMaterialResource::UsesMotionVectorWorldOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 3269 · prototype

```
bool FMaterialResource::UsesMotionVectorWorldOffset() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337964)

<a id="sym-1374110"></a>

## FMaterialResource::IsLightFunction

Source/Runtime/Engine/Public/MaterialShared.h, строка 3270 · prototype

```
bool FMaterialResource::IsLightFunction() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337968)

<a id="sym-1374111"></a>

## FMaterialResource::IsUsedWithEditorCompositing

Source/Runtime/Engine/Public/MaterialShared.h, строка 3271 · prototype

```
bool FMaterialResource::IsUsedWithEditorCompositing() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337978)

<a id="sym-1374112"></a>

## FMaterialResource::IsDeferredDecal

Source/Runtime/Engine/Public/MaterialShared.h, строка 3272 · prototype

```
bool FMaterialResource::IsDeferredDecal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337969)

<a id="sym-1374113"></a>

## FMaterialResource::IsVolumetricPrimitive

Source/Runtime/Engine/Public/MaterialShared.h, строка 3273 · prototype

```
bool FMaterialResource::IsVolumetricPrimitive() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337970)

<a id="sym-1374114"></a>

## FMaterialResource::IsWireframe

Source/Runtime/Engine/Public/MaterialShared.h, строка 3274 · prototype

```
bool FMaterialResource::IsWireframe() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337965)

<a id="sym-1374115"></a>

## FMaterialResource::IsVariableRateShadingAllowed

Source/Runtime/Engine/Public/MaterialShared.h, строка 3275 · prototype

```
bool FMaterialResource::IsVariableRateShadingAllowed() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337975)

<a id="sym-1374116"></a>

## FMaterialResource::GetShadingRate

Source/Runtime/Engine/Public/MaterialShared.h, строка 3276 · prototype

```
EMaterialShadingRate FMaterialResource::GetShadingRate() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337974)

<a id="sym-1374117"></a>

## FMaterialResource::IsUIMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3277 · prototype

```
bool FMaterialResource::IsUIMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337966)

<a id="sym-1374118"></a>

## FMaterialResource::IsPostProcessMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3278 · prototype

```
bool FMaterialResource::IsPostProcessMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337967)

<a id="sym-1374119"></a>

## FMaterialResource::IsSpecialEngineMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3279 · prototype

```
bool FMaterialResource::IsSpecialEngineMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337971)

<a id="sym-1374120"></a>

## FMaterialResource::IsUsedWithSkeletalMesh

Source/Runtime/Engine/Public/MaterialShared.h, строка 3280 · prototype

```
bool FMaterialResource::IsUsedWithSkeletalMesh() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337979)

<a id="sym-1374121"></a>

## FMaterialResource::IsUsedWithLandscape

Source/Runtime/Engine/Public/MaterialShared.h, строка 3281 · prototype

```
bool FMaterialResource::IsUsedWithLandscape() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337988)

<a id="sym-1374122"></a>

## FMaterialResource::IsUsedWithParticleSystem

Source/Runtime/Engine/Public/MaterialShared.h, строка 3282 · prototype

```
bool FMaterialResource::IsUsedWithParticleSystem() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337989)

<a id="sym-1374123"></a>

## FMaterialResource::IsUsedWithParticleSprites

Source/Runtime/Engine/Public/MaterialShared.h, строка 3283 · prototype

```
bool FMaterialResource::IsUsedWithParticleSprites() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337990)

<a id="sym-1374124"></a>

## FMaterialResource::IsUsedWithBeamTrails

Source/Runtime/Engine/Public/MaterialShared.h, строка 3284 · prototype

```
bool FMaterialResource::IsUsedWithBeamTrails() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337991)

<a id="sym-1374125"></a>

## FMaterialResource::IsUsedWithMeshParticles

Source/Runtime/Engine/Public/MaterialShared.h, строка 3285 · prototype

```
bool FMaterialResource::IsUsedWithMeshParticles() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337992)

<a id="sym-1374126"></a>

## FMaterialResource::IsUsedWithNiagaraSprites

Source/Runtime/Engine/Public/MaterialShared.h, строка 3286 · prototype

```
bool FMaterialResource::IsUsedWithNiagaraSprites() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337993)

<a id="sym-1374127"></a>

## FMaterialResource::IsUsedWithNiagaraRibbons

Source/Runtime/Engine/Public/MaterialShared.h, строка 3287 · prototype

```
bool FMaterialResource::IsUsedWithNiagaraRibbons() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337994)

<a id="sym-1374128"></a>

## FMaterialResource::IsUsedWithNiagaraMeshParticles

Source/Runtime/Engine/Public/MaterialShared.h, строка 3288 · prototype

```
bool FMaterialResource::IsUsedWithNiagaraMeshParticles() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337995)

<a id="sym-1374129"></a>

## FMaterialResource::IsUsedWithStaticLighting

Source/Runtime/Engine/Public/MaterialShared.h, строка 3289 · prototype

```
bool FMaterialResource::IsUsedWithStaticLighting() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337996)

<a id="sym-1374130"></a>

## FMaterialResource::IsUsedWithMorphTargets

Source/Runtime/Engine/Public/MaterialShared.h, строка 3290 · prototype

```
bool FMaterialResource::IsUsedWithMorphTargets() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337997)

<a id="sym-1374131"></a>

## FMaterialResource::IsUsedWithSplineMeshes

Source/Runtime/Engine/Public/MaterialShared.h, строка 3291 · prototype

```
bool FMaterialResource::IsUsedWithSplineMeshes() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337998)

<a id="sym-1374132"></a>

## FMaterialResource::IsUsedWithInstancedStaticMeshes

Source/Runtime/Engine/Public/MaterialShared.h, строка 3292 · prototype

```
bool FMaterialResource::IsUsedWithInstancedStaticMeshes() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337999)

<a id="sym-1374133"></a>

## FMaterialResource::IsUsedWithGeometryCollections

Source/Runtime/Engine/Public/MaterialShared.h, строка 3293 · prototype

```
bool FMaterialResource::IsUsedWithGeometryCollections() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1338000)

<a id="sym-1374134"></a>

## FMaterialResource::IsUsedWithAPEXCloth

Source/Runtime/Engine/Public/MaterialShared.h, строка 3294 · prototype

```
bool FMaterialResource::IsUsedWithAPEXCloth() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338001)

<a id="sym-1374135"></a>

## FMaterialResource::IsUsedWithGeometryCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 3295 · prototype

```
bool FMaterialResource::IsUsedWithGeometryCache() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337980)

<a id="sym-1374136"></a>

## FMaterialResource::IsUsedWithWater

Source/Runtime/Engine/Public/MaterialShared.h, строка 3296 · prototype

```
bool FMaterialResource::IsUsedWithWater() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337981)

<a id="sym-1374137"></a>

## FMaterialResource::IsUsedWithHairStrands

Source/Runtime/Engine/Public/MaterialShared.h, строка 3297 · prototype

```
bool FMaterialResource::IsUsedWithHairStrands() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337982)

<a id="sym-1374138"></a>

## FMaterialResource::IsUsedWithLidarPointCloud

Source/Runtime/Engine/Public/MaterialShared.h, строка 3298 · prototype

```
bool FMaterialResource::IsUsedWithLidarPointCloud() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337983)

<a id="sym-1374139"></a>

## FMaterialResource::IsUsedWithVirtualHeightfieldMesh

Source/Runtime/Engine/Public/MaterialShared.h, строка 3299 · prototype

```
bool FMaterialResource::IsUsedWithVirtualHeightfieldMesh() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337984)

<a id="sym-1374140"></a>

## FMaterialResource::IsUsedWithNeuralNetworks

Source/Runtime/Engine/Public/MaterialShared.h, строка 3300 · prototype

```
bool FMaterialResource::IsUsedWithNeuralNetworks() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337985)

<a id="sym-1374141"></a>

## FMaterialResource::IsUsedWithMeshDeformer

Source/Runtime/Engine/Public/MaterialShared.h, строка 3301 · prototype

```
bool FMaterialResource::IsUsedWithMeshDeformer() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337986)

<a id="sym-1374142"></a>

## FMaterialResource::IsUsedWithInstancedSkinnedMesh

Source/Runtime/Engine/Public/MaterialShared.h, строка 3302 · prototype

```
bool FMaterialResource::IsUsedWithInstancedSkinnedMesh() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337987)

<a id="sym-1374143"></a>

## FMaterialResource::IsUsedWithNanite

Source/Runtime/Engine/Public/MaterialShared.h, строка 3303 · prototype

```
bool FMaterialResource::IsUsedWithNanite() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338002)

<a id="sym-1374144"></a>

## FMaterialResource::IsUsedWithVoxels

Source/Runtime/Engine/Public/MaterialShared.h, строка 3304 · prototype

```
bool FMaterialResource::IsUsedWithVoxels() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338003)

<a id="sym-1374145"></a>

## FMaterialResource::IsUsedWithCurves

Source/Runtime/Engine/Public/MaterialShared.h, строка 3305 · prototype

```
bool FMaterialResource::IsUsedWithCurves() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338004)

<a id="sym-1374146"></a>

## FMaterialResource::IsUsedWithVolumetricCloud

Source/Runtime/Engine/Public/MaterialShared.h, строка 3306 · prototype

```
bool FMaterialResource::IsUsedWithVolumetricCloud() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338005)

<a id="sym-1374147"></a>

## FMaterialResource::IsUsedWithHeterogeneousVolumes

Source/Runtime/Engine/Public/MaterialShared.h, строка 3307 · prototype

```
bool FMaterialResource::IsUsedWithHeterogeneousVolumes() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338006)

<a id="sym-1374148"></a>

## FMaterialResource::IsUsedWithStaticMesh

Source/Runtime/Engine/Public/MaterialShared.h, строка 3308 · prototype

```
bool FMaterialResource::IsUsedWithStaticMesh() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338007)

<a id="sym-1374149"></a>

## FMaterialResource::HasAnyUsage

Source/Runtime/Engine/Public/MaterialShared.h, строка 3309 · prototype

```
bool FMaterialResource::HasAnyUsage() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338008)

<a id="sym-1374150"></a>

## FMaterialResource::SamplesMaterialCache

Source/Runtime/Engine/Public/MaterialShared.h, строка 3310 · prototype

```
bool FMaterialResource::SamplesMaterialCache() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338009)

<a id="sym-1374151"></a>

## FMaterialResource::HasMaterialCacheOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 3311 · prototype

```
bool FMaterialResource::HasMaterialCacheOutput() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338010)

<a id="sym-1374152"></a>

## FMaterialResource::IsFullyRough

Source/Runtime/Engine/Public/MaterialShared.h, строка 3312 · prototype

```
bool FMaterialResource::IsFullyRough() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338015)

<a id="sym-1374153"></a>

## FMaterialResource::GetForceCompatibleWithLightFunctionAtlas

Source/Runtime/Engine/Public/MaterialShared.h, строка 3313 · prototype

```
bool FMaterialResource::GetForceCompatibleWithLightFunctionAtlas() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338016)

<a id="sym-1374154"></a>

## FMaterialResource::UseNormalCurvatureToRoughness

Source/Runtime/Engine/Public/MaterialShared.h, строка 3314 · prototype

```
bool FMaterialResource::UseNormalCurvatureToRoughness() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338017)

<a id="sym-1374155"></a>

## FMaterialResource::GetMaterialFloatPrecisionMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 3315 · prototype

```
enum:EMaterialFloatPrecisionMode FMaterialResource::GetMaterialFloatPrecisionMode() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338018)

<a id="sym-1374156"></a>

## FMaterialResource::IsUsingAlphaToCoverage

Source/Runtime/Engine/Public/MaterialShared.h, строка 3316 · prototype

```
bool FMaterialResource::IsUsingAlphaToCoverage() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338019)

<a id="sym-1374157"></a>

## FMaterialResource::IsUsingPreintegratedGFForSimpleIBL

Source/Runtime/Engine/Public/MaterialShared.h, строка 3317 · prototype

```
bool FMaterialResource::IsUsingPreintegratedGFForSimpleIBL() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338020)

<a id="sym-1374158"></a>

## FMaterialResource::IsUsingHQForwardReflections

Source/Runtime/Engine/Public/MaterialShared.h, строка 3318 · prototype

```
bool FMaterialResource::IsUsingHQForwardReflections() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338021)

<a id="sym-1374159"></a>

## FMaterialResource::GetForwardBlendsSkyLightCubemaps

Source/Runtime/Engine/Public/MaterialShared.h, строка 3319 · prototype

```
bool FMaterialResource::GetForwardBlendsSkyLightCubemaps() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338022)

<a id="sym-1374160"></a>

## FMaterialResource::IsUsingPlanarForwardReflections

Source/Runtime/Engine/Public/MaterialShared.h, строка 3320 · prototype

```
bool FMaterialResource::IsUsingPlanarForwardReflections() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338023)

<a id="sym-1374161"></a>

## FMaterialResource::IsNonmetal

Source/Runtime/Engine/Public/MaterialShared.h, строка 3321 · prototype

```
bool FMaterialResource::IsNonmetal() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338024)

<a id="sym-1374162"></a>

## FMaterialResource::UseLmDirectionality

Source/Runtime/Engine/Public/MaterialShared.h, строка 3322 · prototype

```
bool FMaterialResource::UseLmDirectionality() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338025)

<a id="sym-1374163"></a>

## FMaterialResource::GetBlendMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 3323 · prototype

```
enum:EBlendMode FMaterialResource::GetBlendMode() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338031)

<a id="sym-1374164"></a>

## FMaterialResource::GetRefractionMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 3324 · prototype

```
enum:ERefractionMode FMaterialResource::GetRefractionMode() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338032)

<a id="sym-1374165"></a>

## FMaterialResource::GetRootNodeOverridesDefaultRefraction

Source/Runtime/Engine/Public/MaterialShared.h, строка 3326 · prototype

```
bool FMaterialResource::GetRootNodeOverridesDefaultRefraction() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338033)

<a id="sym-1374166"></a>

## FMaterialResource::GetMaterialDecalResponse

Source/Runtime/Engine/Public/MaterialShared.h, строка 3327 · prototype

```
uint32 FMaterialResource::GetMaterialDecalResponse() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338071)

<a id="sym-1374167"></a>

## FMaterialResource::HasBaseColorConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3328 · prototype

```
bool FMaterialResource::HasBaseColorConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338072)

<a id="sym-1374168"></a>

## FMaterialResource::HasNormalConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3329 · prototype

```
bool FMaterialResource::HasNormalConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338073)

<a id="sym-1374169"></a>

## FMaterialResource::HasRoughnessConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3330 · prototype

```
bool FMaterialResource::HasRoughnessConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338074)

<a id="sym-1374170"></a>

## FMaterialResource::HasSpecularConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3331 · prototype

```
bool FMaterialResource::HasSpecularConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338075)

<a id="sym-1374171"></a>

## FMaterialResource::HasMetallicConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3332 · prototype

```
bool FMaterialResource::HasMetallicConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338076)

<a id="sym-1374172"></a>

## FMaterialResource::HasEmissiveColorConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3333 · prototype

```
bool FMaterialResource::HasEmissiveColorConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338077)

<a id="sym-1374173"></a>

## FMaterialResource::HasAnisotropyConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3334 · prototype

```
bool FMaterialResource::HasAnisotropyConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338078)

<a id="sym-1374174"></a>

## FMaterialResource::HasAmbientOcclusionConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3335 · prototype

```
bool FMaterialResource::HasAmbientOcclusionConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338079)

<a id="sym-1374175"></a>

## FMaterialResource::HasDisplacementConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3336 · prototype

```
bool FMaterialResource::HasDisplacementConnected() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338080)

<a id="sym-1374176"></a>

## FMaterialResource::IsSubstrateMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3337 · prototype

```
bool FMaterialResource::IsSubstrateMaterial() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338081)

<a id="sym-1374177"></a>

## FMaterialResource::HasMaterialPropertyConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3338 · prototype

```
bool FMaterialResource::HasMaterialPropertyConnected(EMaterialProperty In) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338082)

<a id="sym-1374178"></a>

## FMaterialResource::GetShadingModels

Source/Runtime/Engine/Public/MaterialShared.h, строка 3339 · prototype

```
FMaterialShadingModelField FMaterialResource::GetShadingModels() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338034)

<a id="sym-1374179"></a>

## FMaterialResource::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Public/MaterialShared.h, строка 3340 · prototype

```
bool FMaterialResource::IsShadingModelFromMaterialExpression() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338035)

<a id="sym-1374180"></a>

## FMaterialResource::GetTranslucencyLightingMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 3341 · prototype

```
enum:ETranslucencyLightingMode FMaterialResource::GetTranslucencyLightingMode() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338028)

<a id="sym-1374181"></a>

## FMaterialResource::GetOpacityMaskClipValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 3342 · prototype

```
float FMaterialResource::GetOpacityMaskClipValue() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338029)

<a id="sym-1374182"></a>

## FMaterialResource::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Public/MaterialShared.h, строка 3343 · prototype

```
bool FMaterialResource::GetCastDynamicShadowAsMasked() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338030)

<a id="sym-1374183"></a>

## FMaterialResource::IsDistorted

Source/Runtime/Engine/Public/MaterialShared.h, строка 3344 · prototype

```
bool FMaterialResource::IsDistorted() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338046)

<a id="sym-1374184"></a>

## FMaterialResource::GetRefractionCoverageMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 3345 · prototype

```
ERefractionCoverageMode FMaterialResource::GetRefractionCoverageMode() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338047)

<a id="sym-1374185"></a>

## FMaterialResource::GetPixelDepthOffsetMode

Source/Runtime/Engine/Public/MaterialShared.h, строка 3346 · prototype

```
EPixelDepthOffsetMode FMaterialResource::GetPixelDepthOffsetMode() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338048)

<a id="sym-1374186"></a>

## FMaterialResource::GetTranslucencyDirectionalLightingIntensity

Source/Runtime/Engine/Public/MaterialShared.h, строка 3347 · prototype

```
float FMaterialResource::GetTranslucencyDirectionalLightingIntensity() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338049)

<a id="sym-1374187"></a>

## FMaterialResource::GetTranslucentShadowDensityScale

Source/Runtime/Engine/Public/MaterialShared.h, строка 3348 · prototype

```
float FMaterialResource::GetTranslucentShadowDensityScale() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338050)

<a id="sym-1374188"></a>

## FMaterialResource::GetTranslucentSelfShadowDensityScale

Source/Runtime/Engine/Public/MaterialShared.h, строка 3349 · prototype

```
float FMaterialResource::GetTranslucentSelfShadowDensityScale() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338051)

<a id="sym-1374189"></a>

## FMaterialResource::GetTranslucentSelfShadowSecondDensityScale

Source/Runtime/Engine/Public/MaterialShared.h, строка 3350 · prototype

```
float FMaterialResource::GetTranslucentSelfShadowSecondDensityScale() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338052)

<a id="sym-1374190"></a>

## FMaterialResource::GetTranslucentSelfShadowSecondOpacity

Source/Runtime/Engine/Public/MaterialShared.h, строка 3351 · prototype

```
float FMaterialResource::GetTranslucentSelfShadowSecondOpacity() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338053)

<a id="sym-1374191"></a>

## FMaterialResource::GetTranslucentBackscatteringExponent

Source/Runtime/Engine/Public/MaterialShared.h, строка 3352 · prototype

```
float FMaterialResource::GetTranslucentBackscatteringExponent() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338054)

<a id="sym-1374192"></a>

## FMaterialResource::IsTranslucencyAfterDOFEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 3353 · prototype

```
bool FMaterialResource::IsTranslucencyAfterDOFEnabled() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338011)

<a id="sym-1374193"></a>

## FMaterialResource::IsTranslucencyAfterMotionBlurEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 3354 · prototype

```
bool FMaterialResource::IsTranslucencyAfterMotionBlurEnabled() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338012)

<a id="sym-1374194"></a>

## FMaterialResource::IsDualBlendingEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 3355 · prototype

```
bool FMaterialResource::IsDualBlendingEnabled() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338013)

<a id="sym-1374195"></a>

## FMaterialResource::IsMobileSeparateTranslucencyEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 3356 · prototype

```
bool FMaterialResource::IsMobileSeparateTranslucencyEnabled() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338014)

<a id="sym-1374196"></a>

## FMaterialResource::GetDisplacementScaling

Source/Runtime/Engine/Public/MaterialShared.h, строка 3357 · prototype

```
FDisplacementScaling FMaterialResource::GetDisplacementScaling() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338068)

<a id="sym-1374197"></a>

## FMaterialResource::IsDisplacementFadeEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 3358 · prototype

```
bool FMaterialResource::IsDisplacementFadeEnabled() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338069)

<a id="sym-1374198"></a>

## FMaterialResource::GetDisplacementFadeRange

Source/Runtime/Engine/Public/MaterialShared.h, строка 3359 · prototype

```
FDisplacementFadeRange FMaterialResource::GetDisplacementFadeRange() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338070)

<a id="sym-1374199"></a>

## FMaterialResource::GetTranslucentMultipleScatteringExtinction

Source/Runtime/Engine/Public/MaterialShared.h, строка 3360 · prototype

```
FLinearColor FMaterialResource::GetTranslucentMultipleScatteringExtinction() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338055)

<a id="sym-1374200"></a>

## FMaterialResource::GetTranslucentShadowStartOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 3361 · prototype

```
float FMaterialResource::GetTranslucentShadowStartOffset() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338056)

<a id="sym-1374201"></a>

## FMaterialResource::IsMasked

Source/Runtime/Engine/Public/MaterialShared.h, строка 3362 · prototype

```
bool FMaterialResource::IsMasked() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338043)

<a id="sym-1374202"></a>

## FMaterialResource::IsDitherMasked

Source/Runtime/Engine/Public/MaterialShared.h, строка 3363 · prototype

```
bool FMaterialResource::IsDitherMasked() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338044)

<a id="sym-1374203"></a>

## FMaterialResource::AllowNegativeEmissiveColor

Source/Runtime/Engine/Public/MaterialShared.h, строка 3364 · prototype

```
bool FMaterialResource::AllowNegativeEmissiveColor() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338045)

<a id="sym-1374204"></a>

## FMaterialResource::GetFriendlyName

Source/Runtime/Engine/Public/MaterialShared.h, строка 3365 · prototype

```
FString FMaterialResource::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338066)

<a id="sym-1374205"></a>

## FMaterialResource::GetAssetName

Source/Runtime/Engine/Public/MaterialShared.h, строка 3366 · prototype

```
FString FMaterialResource::GetAssetName() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338067)

<a id="sym-1374206"></a>

## FMaterialResource::RequiresSynchronousCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 3367 · prototype

```
bool FMaterialResource::RequiresSynchronousCompilation() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338083)

<a id="sym-1374207"></a>

## FMaterialResource::IsDefaultMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3368 · prototype

```
bool FMaterialResource::IsDefaultMaterial() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338084)

<a id="sym-1374208"></a>

## FMaterialResource::GetNumCustomizedUVs

Source/Runtime/Engine/Public/MaterialShared.h, строка 3369 · prototype

```
int32 FMaterialResource::GetNumCustomizedUVs() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338085)

<a id="sym-1374209"></a>

## FMaterialResource::GetNumMaterialCacheTags

Source/Runtime/Engine/Public/MaterialShared.h, строка 3370 · prototype

```
int32 FMaterialResource::GetNumMaterialCacheTags() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338086)

<a id="sym-1374210"></a>

## FMaterialResource::GetBlendableLocation

Source/Runtime/Engine/Public/MaterialShared.h, строка 3371 · prototype

```
int32 FMaterialResource::GetBlendableLocation() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338087)

<a id="sym-1374211"></a>

## FMaterialResource::GetBlendablePriority

Source/Runtime/Engine/Public/MaterialShared.h, строка 3372 · prototype

```
int32 FMaterialResource::GetBlendablePriority() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338088)

<a id="sym-1374212"></a>

## FMaterialResource::GetBlendableOutputAlpha

Source/Runtime/Engine/Public/MaterialShared.h, строка 3373 · prototype

```
bool FMaterialResource::GetBlendableOutputAlpha() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338089)

<a id="sym-1374213"></a>

## FMaterialResource::GetDisablePreExposureScale

Source/Runtime/Engine/Public/MaterialShared.h, строка 3374 · prototype

```
bool FMaterialResource::GetDisablePreExposureScale() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338090)

<a id="sym-1374214"></a>

## FMaterialResource::IsStencilTestEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 3375 · prototype

```
bool FMaterialResource::IsStencilTestEnabled() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338091)

<a id="sym-1374215"></a>

## FMaterialResource::GetStencilRefValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 3376 · prototype

```
uint32 FMaterialResource::GetStencilRefValue() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338092)

<a id="sym-1374216"></a>

## FMaterialResource::GetStencilCompare

Source/Runtime/Engine/Public/MaterialShared.h, строка 3377 · prototype

```
uint32 FMaterialResource::GetStencilCompare() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338095)

<a id="sym-1374217"></a>

## FMaterialResource::GetRefractionDepthBiasValue

Source/Runtime/Engine/Public/MaterialShared.h, строка 3378 · prototype

```
float FMaterialResource::GetRefractionDepthBiasValue() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338057)

<a id="sym-1374218"></a>

## FMaterialResource::ShouldApplyFogging

Source/Runtime/Engine/Public/MaterialShared.h, строка 3379 · prototype

```
bool FMaterialResource::ShouldApplyFogging() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338058)

<a id="sym-1374219"></a>

## FMaterialResource::ShouldApplyCloudFogging

Source/Runtime/Engine/Public/MaterialShared.h, строка 3380 · prototype

```
bool FMaterialResource::ShouldApplyCloudFogging() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338059)

<a id="sym-1374220"></a>

## FMaterialResource::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Public/MaterialShared.h, строка 3381 · prototype

```
bool FMaterialResource::ShouldAlwaysEvaluateWorldPositionOffset() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338060)

<a id="sym-1374221"></a>

## FMaterialResource::IsSky

Source/Runtime/Engine/Public/MaterialShared.h, строка 3382 · prototype

```
bool FMaterialResource::IsSky() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338061)

<a id="sym-1374222"></a>

## FMaterialResource::ComputeFogPerPixel

Source/Runtime/Engine/Public/MaterialShared.h, строка 3383 · prototype

```
bool FMaterialResource::ComputeFogPerPixel() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338065)

<a id="sym-1374223"></a>

## FMaterialResource::HasPerInstanceCustomData

Source/Runtime/Engine/Public/MaterialShared.h, строка 3384 · prototype

```
bool FMaterialResource::HasPerInstanceCustomData() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338096)

<a id="sym-1374224"></a>

## FMaterialResource::HasPerInstanceRandom

Source/Runtime/Engine/Public/MaterialShared.h, строка 3385 · prototype

```
bool FMaterialResource::HasPerInstanceRandom() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338097)

<a id="sym-1374225"></a>

## FMaterialResource::HasVertexInterpolator

Source/Runtime/Engine/Public/MaterialShared.h, строка 3386 · prototype

```
bool FMaterialResource::HasVertexInterpolator() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338098)

<a id="sym-1374226"></a>

## FMaterialResource::HasRuntimeVirtualTextureOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 3387 · prototype

```
bool FMaterialResource::HasRuntimeVirtualTextureOutput() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338099)

<a id="sym-1374227"></a>

## FMaterialResource::HasFirstPersonOutput

Source/Runtime/Engine/Public/MaterialShared.h, строка 3388 · prototype

```
bool FMaterialResource::HasFirstPersonOutput() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338100)

<a id="sym-1374228"></a>

## FMaterialResource::CastsRayTracedShadows

Source/Runtime/Engine/Public/MaterialShared.h, строка 3389 · prototype

```
bool FMaterialResource::CastsRayTracedShadows() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338101)

<a id="sym-1374229"></a>

## FMaterialResource::IsTessellationEnabled

Source/Runtime/Engine/Public/MaterialShared.h, строка 3390 · prototype

```
bool FMaterialResource::IsTessellationEnabled() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338102)

<a id="sym-1374230"></a>

## FMaterialResource::HasRenderTracePhysicalMaterialOutputs

Source/Runtime/Engine/Public/MaterialShared.h, строка 3391 · prototype

```
bool FMaterialResource::HasRenderTracePhysicalMaterialOutputs() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338103)

<a id="sym-1374231"></a>

## FMaterialResource::GetPreshaderGap

Source/Runtime/Engine/Public/MaterialShared.h, строка 3392 · prototype

```
uint16 FMaterialResource::GetPreshaderGap() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338104)

<a id="sym-1374232"></a>

## FMaterialResource::GetMaterialInterface

Source/Runtime/Engine/Public/MaterialShared.h, строка 3393 · prototype

```
UMaterialInterface * FMaterialResource::GetMaterialInterface() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338105)

<a id="sym-1374233"></a>

## FMaterialResource::GetNeuralProfileId

Source/Runtime/Engine/Public/MaterialShared.h, строка 3394 · prototype

```
int32 FMaterialResource::GetNeuralProfileId() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338093)

<a id="sym-1374234"></a>

## FMaterialResource::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Public/MaterialShared.h, строка 3395 · prototype

```
bool FMaterialResource::HasSubstrateRoughnessTracking() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338094)

<a id="sym-1374235"></a>

## FMaterialResource::AllowTranslucentLocalLightShadow

Source/Runtime/Engine/Public/MaterialShared.h, строка 3396 · prototype

```
bool FMaterialResource::AllowTranslucentLocalLightShadow() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338062)

<a id="sym-1374236"></a>

## FMaterialResource::GetTranslucentLocalLightShadowQuality

Source/Runtime/Engine/Public/MaterialShared.h, строка 3397 · prototype

```
float FMaterialResource::GetTranslucentLocalLightShadowQuality() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338063)

<a id="sym-1374237"></a>

## FMaterialResource::GetTranslucentDirectionalLightShadowQuality

Source/Runtime/Engine/Public/MaterialShared.h, строка 3398 · prototype

```
float FMaterialResource::GetTranslucentDirectionalLightShadowQuality() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338064)

<a id="sym-1374238"></a>

## FMaterialResource::IsPersistent

Source/Runtime/Engine/Public/MaterialShared.h, строка 3403 · prototype

```
bool FMaterialResource::IsPersistent() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338026)

Комментарий исходника

```
Should shaders compiled for this material be saved to disk?
```

<a id="sym-1374239"></a>

## FMaterialResource::GetMaterialId

Source/Runtime/Engine/Public/MaterialShared.h, строка 3404 · prototype

```
FGuid FMaterialResource::GetMaterialId() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338027)

<a id="sym-1374240"></a>

## FMaterialResource::GetShaderTags

Source/Runtime/Engine/Public/MaterialShared.h, строка 3407 · prototype

```
void FMaterialResource::GetShaderTags(TArray<FName> & OutShaderTags) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338106)

<a id="sym-1374241"></a>

## FMaterialResource::GetMaterialTranslateValidationFlags

Source/Runtime/Engine/Public/MaterialShared.h, строка 3408 · prototype

```
EMaterialTranslateValidationFlags FMaterialResource::GetMaterialTranslateValidationFlags() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338107)

<a id="sym-1374242"></a>

## FMaterialResource::NotifyCompilationFinished

Source/Runtime/Engine/Public/MaterialShared.h, строка 3409 · prototype

```
void FMaterialResource::NotifyCompilationFinished()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338108)

<a id="sym-1374243"></a>

## FMaterialResource::GetAssetPath

Source/Runtime/Engine/Public/MaterialShared.h, строка 3411 · prototype

```
FName FMaterialResource::GetAssetPath() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338109)

Комментарий исходника

```
Allows to associate the shader resources with the asset for load order.
```

<a id="sym-1374244"></a>

## FMaterialResource::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Public/MaterialShared.h, строка 3412 · prototype

```
bool FMaterialResource::IsUsingNewHLSLGenerator() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338110)

<a id="sym-1374245"></a>

## FMaterialResource::CheckInValidStateForCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 3413 · prototype

```
bool FMaterialResource::CheckInValidStateForCompilation(FMaterialCompiler * Compiler) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338111)

<a id="sym-1374246"></a>

## FMaterialResource::GetMatDefaultTextureIdx

Source/Runtime/Engine/Public/MaterialShared.h, строка 3416 · prototype

```
int32 FMaterialResource::GetMatDefaultTextureIdx(TObjectPtr<UObject> InTexture) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337943)

Комментарий исходника

```
@return The index at which the given texture sits in the default textures array for this material.
```

<a id="sym-1374247"></a>

## FMaterialResource::GetMatDefaultTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 3419 · prototype

```
const TArray<TObjectPtr<UObject>> & FMaterialResource::GetMatDefaultTextures() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337944)

Комментарий исходника

```
@return All default textures present in this material.
```

<a id="sym-1374248"></a>

## FMaterialResource::GetFullPath

Source/Runtime/Engine/Public/MaterialShared.h, строка 3422 · prototype

```
FString FMaterialResource::GetFullPath() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338113)

<a id="sym-1374249"></a>

## FMaterialResource::GetResourceSizeEx

Source/Runtime/Engine/Public/MaterialShared.h, строка 3424 · prototype

```
void FMaterialResource::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338114)

<a id="sym-1374250"></a>

## FMaterialResource::LegacySerialize

Source/Runtime/Engine/Public/MaterialShared.h, строка 3426 · prototype

```
void FMaterialResource::LegacySerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337941)

<a id="sym-1374251"></a>

## FMaterialResource::GetMatDefaultTextureAtIdx

Source/Runtime/Engine/Public/MaterialShared.h, строка 3434 · prototype

```
TObjectPtr<UObject> FMaterialResource::GetMatDefaultTextureAtIdx(const int32 InIdx) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337942)

Комментарий исходника

```
Returns the relevant texture for the given Idx.
In editor, it looks through all default textures. 
In non-editor, it has access to default textures based on cook output, if ShouldStripUnusedDefaultTextures returns true.
@return The texture present at the given Idx or nullptr if not available.
```

<a id="sym-1374252"></a>

## FMaterialResource::GetReferencedTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 3437 · prototype

```
TArrayView<const TObjectPtr<UObject>> FMaterialResource::GetReferencedTextures() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337945)

<a id="sym-1374253"></a>

## FMaterialResource::GetReferencedTextureCollections

Source/Runtime/Engine/Public/MaterialShared.h, строка 3438 · prototype

```
TConstArrayView<TObjectPtr<UTextureCollection>> FMaterialResource::GetReferencedTextureCollections() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337946)

<a id="sym-1374254"></a>

## FMaterialResource::AddReferencedObjects

Source/Runtime/Engine/Public/MaterialShared.h, строка 3440 · prototype

```
void FMaterialResource::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337949)

<a id="sym-1374255"></a>

## FMaterialResource::GetAllowDevelopmentShaderCompile

Source/Runtime/Engine/Public/MaterialShared.h, строка 3442 · prototype

```
bool FMaterialResource::GetAllowDevelopmentShaderCompile() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337950)

<a id="sym-1374256"></a>

## FMaterialResource::GetMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3444 · function

```
const UMaterial * FMaterialResource::GetMaterial() const
```

AST · строки 3444–3444

```
3444 Возвращает Material
```

<a id="sym-1374257"></a>

## FMaterialResource::GetMaterialInstance

Source/Runtime/Engine/Public/MaterialShared.h, строка 3445 · function

```
const UMaterialInstance * FMaterialResource::GetMaterialInstance() const
```

AST · строки 3445–3445

```
3445 Возвращает MaterialInstance
```

<a id="sym-1374258"></a>

## FMaterialResource::SetMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3446 · function

```
void FMaterialResource::SetMaterial(UMaterial * InMaterial)
```

Выполняет присваивание Material из InMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3446–3446

```
3446 Записывает в Material значение InMaterial
```

<a id="sym-1374259"></a>

## FMaterialResource::SetMaterialInstance

Source/Runtime/Engine/Public/MaterialShared.h, строка 3447 · function

```
void FMaterialResource::SetMaterialInstance(UMaterialInstance * InMaterialInstance)
```

Выполняет присваивание MaterialInstance из InMaterialInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3447–3447

```
3447 Записывает в MaterialInstance значение InMaterialInstance
```

<a id="sym-1374260"></a>

## FMaterialResource::FeedbackMaterialLayersInstancedGraphFromCompilation

Source/Runtime/Engine/Public/MaterialShared.h, строка 3449 · prototype

```
void FMaterialResource::FeedbackMaterialLayersInstancedGraphFromCompilation(const FMaterialLayersFunctions * InLayers)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337947)

<a id="sym-1374261"></a>

## FMaterialResource::GetMaterialLayers

Source/Runtime/Engine/Public/MaterialShared.h, строка 3450 · prototype

```
const FMaterialLayersFunctions * FMaterialResource::GetMaterialLayers() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337948)

<a id="sym-1374262"></a>

## FMaterialResource::CompilePropertyAndSetMaterialProperty

Source/Runtime/Engine/Public/MaterialShared.h, строка 3458 · prototype

```
int32 FMaterialResource::CompilePropertyAndSetMaterialProperty(EMaterialProperty Property,class FMaterialCompiler * Compiler,EShaderFrequency OverrideShaderFrequency,bool bUsePreviousFrameTime) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333755)

Комментарий исходника

```
Entry point for compiling a specific material property.  This must call SetMaterialProperty.
```

<a id="sym-1374263"></a>

## FMaterialResource::CompileCustomAttribute

Source/Runtime/Engine/Public/MaterialShared.h, строка 3460 · prototype

```
int32 FMaterialResource::CompileCustomAttribute(const FGuid & AttributeID,FMaterialCompiler * Compiler) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333756)

Комментарий исходника

```
Used to translate code for custom output attributes such as ClearCoatBottomNormal
```

<a id="sym-1374264"></a>

## FMaterialResource::GatherCustomOutputExpressions

Source/Runtime/Engine/Public/MaterialShared.h, строка 3464 · prototype

```
void FMaterialResource::GatherCustomOutputExpressions(TArray<class UMaterialExpressionCustomOutput * > & OutCustomOutputs) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333757)

Комментарий исходника

```
Gives the material a chance to compile any custom output nodes it has added
```

<a id="sym-1374265"></a>

## FMaterialResource::GatherExpressionsForCustomInterpolators

Source/Runtime/Engine/Public/MaterialShared.h, строка 3465 · prototype

```
void FMaterialResource::GatherExpressionsForCustomInterpolators(TArray<class UMaterialExpression * > & OutExpressions) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333758)

<a id="sym-1374266"></a>

## FMaterialResource::HasVertexPositionOffsetConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3468 · prototype

```
bool FMaterialResource::HasVertexPositionOffsetConnected() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337972)

<a id="sym-1374267"></a>

## FMaterialResource::HasPixelDepthOffsetConnected

Source/Runtime/Engine/Public/MaterialShared.h, строка 3469 · prototype

```
bool FMaterialResource::HasPixelDepthOffsetConnected() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337973)

<a id="sym-1374268"></a>

## FMaterialResource::GetBaseMaterialPathName

Source/Runtime/Engine/Public/MaterialShared.h, строка 3472 · prototype

```
FString FMaterialResource::GetBaseMaterialPathName() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337976)

Комментарий исходника

```
Useful for debugging.
```

<a id="sym-1374269"></a>

## FMaterialResource::GetDebugName

Source/Runtime/Engine/Public/MaterialShared.h, строка 3473 · prototype

```
FString FMaterialResource::GetDebugName() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337977)

<a id="sym-1374270"></a>

## FMaterialUpdateContext::FMaterialUpdateContext

Source/Runtime/Engine/Public/MaterialShared.h, строка 3530 · prototype

```
FMaterialUpdateContext::FMaterialUpdateContext(uint32 Options=EOptions::Default,EShaderPlatform InShaderPlatform=GMaxRHIShaderPlatform)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338207)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1374271"></a>

## FMaterialUpdateContext::~FMaterialUpdateContext

Source/Runtime/Engine/Public/MaterialShared.h, строка 3533 · prototype

```
FMaterialUpdateContext::~FMaterialUpdateContext()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338211)

Комментарий исходника

```
Destructor.
```

<a id="sym-1374272"></a>

## FMaterialUpdateContext::AddMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3536 · prototype

```
void FMaterialUpdateContext::AddMaterial(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338208)

Комментарий исходника

```
Add a material that has been updated to the context.
```

<a id="sym-1374273"></a>

## FMaterialUpdateContext::AddMaterialInstance

Source/Runtime/Engine/Public/MaterialShared.h, строка 3539 · prototype

```
void FMaterialUpdateContext::AddMaterialInstance(UMaterialInstance * Instance)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338209)

Комментарий исходника

```
Adds a material instance that has been updated to the context.
```

<a id="sym-1374274"></a>

## FMaterialUpdateContext::AddMaterialInterface

Source/Runtime/Engine/Public/MaterialShared.h, строка 3542 · prototype

```
void FMaterialUpdateContext::AddMaterialInterface(UMaterialInterface * Instance)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338210)

Комментарий исходника

```
Adds a material interface that has been updated to the context.
```

<a id="sym-1374275"></a>

## FMaterialUpdateContext::GetUpdatedMaterials

Source/Runtime/Engine/Public/MaterialShared.h, строка 3544 · function

```
const TSet<UMaterialInterface * > & FMaterialUpdateContext::GetUpdatedMaterials() const
```

Границы Ctags · строки 3544–3544

```
3544 Возвращает UpdatedMaterialInterfaces
```

<a id="sym-1374276"></a>

## DoesMaterialUseTexture

Source/Runtime/Engine/Public/MaterialShared.h, строка 3552 · prototype

```
bool DoesMaterialUseTexture(const UMaterialInterface * Material,const UTexture * CheckTexture)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337458)

Комментарий исходника

```
Check whether the specified texture is needed to render the material instance.
@param Texture	The texture to check.
@return bool - true if the material uses the specified texture.
```

<a id="sym-1374277"></a>

## DoMaterialAttributeReorder

Source/Runtime/Engine/Public/MaterialShared.h, строка 3556 · prototype

```
void DoMaterialAttributeReorder(FExpressionInput * Input,const FPackageFileVersion &,int32 RenderObjVer,int32 UE5MainVer)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338230)

Комментарий исходника

```
TODO - This can be removed whenever VER_UE4_MATERIAL_ATTRIBUTES_REORDERING is no longer relevant.
```

<a id="sym-1374278"></a>

## operator <<

Source/Runtime/Engine/Public/MaterialShared.h, строка 3569 · function

```
FArchive & operator <<(FArchive & Ar,FMaterialResourceLocOnDisk & Loc)
```

Границы Ctags · строки 3569–3575

```
3571 Операция — Ar << Loc.Offset
3572 Операция — Ar << Loc.FeatureLevel
3573 Операция — Ar << Loc.QualityLevel
3574 Возвращает Ar
```

<a id="sym-1374279"></a>

## FMaterialResourceMemoryWriter::FMaterialResourceMemoryWriter

Source/Runtime/Engine/Public/MaterialShared.h, строка 3580 · prototype

```
FMaterialResourceMemoryWriter::FMaterialResourceMemoryWriter(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338237)

<a id="sym-1374280"></a>

## FMaterialResourceMemoryWriter::~FMaterialResourceMemoryWriter

Source/Runtime/Engine/Public/MaterialShared.h, строка 3582 · prototype

```
FMaterialResourceMemoryWriter::~FMaterialResourceMemoryWriter()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338238)

<a id="sym-1374281"></a>

## FMaterialResourceMemoryWriter::FMaterialResourceMemoryWriter

Source/Runtime/Engine/Public/MaterialShared.h, строка 3584 · prototype

```
FMaterialResourceMemoryWriter::FMaterialResourceMemoryWriter(const FMaterialResourceMemoryWriter &)
```

Явное объявление · строки 3584–3584

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1374282"></a>

## FMaterialResourceMemoryWriter::FMaterialResourceMemoryWriter

Source/Runtime/Engine/Public/MaterialShared.h, строка 3585 · prototype

```
FMaterialResourceMemoryWriter::FMaterialResourceMemoryWriter(FMaterialResourceMemoryWriter &&)
```

Явное объявление · строки 3585–3585

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1374283"></a>

## FMaterialResourceMemoryWriter::operator =

Source/Runtime/Engine/Public/MaterialShared.h, строка 3586 · prototype

```
FMaterialResourceMemoryWriter & FMaterialResourceMemoryWriter::operator =(const FMaterialResourceMemoryWriter &)
```

Явное объявление · строки 3586–3586

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1374284"></a>

## FMaterialResourceMemoryWriter::operator =

Source/Runtime/Engine/Public/MaterialShared.h, строка 3587 · prototype

```
FMaterialResourceMemoryWriter & FMaterialResourceMemoryWriter::operator =(FMaterialResourceMemoryWriter &&)
```

Явное объявление · строки 3587–3587

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1374285"></a>

## FMaterialResourceMemoryWriter::operator <<

Source/Runtime/Engine/Public/MaterialShared.h, строка 3589 · prototype

```
FArchive & FMaterialResourceMemoryWriter::operator <<(class FName & Name)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338239)

<a id="sym-1374286"></a>

## FMaterialResourceMemoryWriter::GetCustomVersions

Source/Runtime/Engine/Public/MaterialShared.h, строка 3591 · function

```
const FCustomVersionContainer & FMaterialResourceMemoryWriter::GetCustomVersions() const
```

Возвращает результат ParentAr->GetCustomVersions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3591–3591

```
3591 Возвращает ParentAr->GetCustomVersions()
```

<a id="sym-1374287"></a>

## FMaterialResourceMemoryWriter::GetArchiveName

Source/Runtime/Engine/Public/MaterialShared.h, строка 3593 · function

```
FString FMaterialResourceMemoryWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FMaterialResourceMemoryWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3593–3593

```
3593 Возвращает TEXT("FMaterialResourceMemoryWriter")
```

<a id="sym-1374288"></a>

## FMaterialResourceMemoryWriter::BeginSerializingMaterialResource

Source/Runtime/Engine/Public/MaterialShared.h, строка 3595 · function

```
void FMaterialResourceMemoryWriter::BeginSerializingMaterialResource()
```

AST · строки 3595–3600

```
3597 Вызывает Locs.AddUninitialized()
3598 Объявляет — int64 ResourceOffset = this->Tell();
3599 Записывает в Locs.Last().Offset значение IntCastChecked<uint32>(ResourceOffset)
```

<a id="sym-1374289"></a>

## FMaterialResourceMemoryWriter::EndSerializingMaterialResource

Source/Runtime/Engine/Public/MaterialShared.h, строка 3602 · function

```
void FMaterialResourceMemoryWriter::EndSerializingMaterialResource(const FMaterialResource & Resource)
```

AST · строки 3602–3609

```
3604 Операция — static_assert(ERHIFeatureLevel::Num <= 256, "ERHIFeatureLevel doesn't fit into a byte");
3605 Операция — static_assert(EMaterialQualityLevel::Num <= 256, "EMaterialQualityLevel doesn't fit into a byte");
3606 Вызывает check(Resource.GetMaterialInterface())
3607 Записывает в Locs.Last().FeatureLevel значение uint8(Resource.GetFeatureLevel())
3608 Записывает в Locs.Last().QualityLevel значение uint8(Resource.GetQualityLevel())
```

<a id="sym-1374290"></a>

## FMaterialResourceMemoryWriter::SerializeToParentArchive

Source/Runtime/Engine/Public/MaterialShared.h, строка 3617 · prototype

```
void FMaterialResourceMemoryWriter::SerializeToParentArchive()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338240)

<a id="sym-1374291"></a>

## FMaterialResourceWriteScope::FMaterialResourceWriteScope

Source/Runtime/Engine/Public/MaterialShared.h, строка 3623 · function

```
FMaterialResourceWriteScope::FMaterialResourceWriteScope(FMaterialResourceMemoryWriter * InAr,const FMaterialResource & InResource)
```

AST · строки 3623–3631

```
3625 Инициализирует — : Ar(InAr), Resource(InResource)
3629 Вызывает check(Ar)
3630 Вызывает Ar->BeginSerializingMaterialResource()
```

<a id="sym-1374292"></a>

## FMaterialResourceWriteScope::~FMaterialResourceWriteScope

Source/Runtime/Engine/Public/MaterialShared.h, строка 3633 · function

```
FMaterialResourceWriteScope::~FMaterialResourceWriteScope()
```

Передаёт управление Ar->EndSerializingMaterialResource с аргументами Resource. Сам вызов записан как отдельная инструкция.

AST · строки 3633–3636

```
3635 Вызывает Ar->EndSerializingMaterialResource(Resource)
```

<a id="sym-1374293"></a>

## FMaterialResourceProxyReader::FMaterialResourceProxyReader

Source/Runtime/Engine/Public/MaterialShared.h, строка 3646 · prototype

```
FMaterialResourceProxyReader::FMaterialResourceProxyReader(FArchive & Ar,ERHIFeatureLevel::Type FeatureLevel=ERHIFeatureLevel::Num,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338241)

<a id="sym-1374294"></a>

## FMaterialResourceProxyReader::FMaterialResourceProxyReader

Source/Runtime/Engine/Public/MaterialShared.h, строка 3651 · prototype

```
FMaterialResourceProxyReader::FMaterialResourceProxyReader(const TCHAR * Filename,uint32 NameMapOffset,ERHIFeatureLevel::Type FeatureLevel=ERHIFeatureLevel::Num,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338242)

<a id="sym-1374295"></a>

## FMaterialResourceProxyReader::~FMaterialResourceProxyReader

Source/Runtime/Engine/Public/MaterialShared.h, строка 3657 · prototype

```
FMaterialResourceProxyReader::~FMaterialResourceProxyReader()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338243)

<a id="sym-1374296"></a>

## FMaterialResourceProxyReader::FMaterialResourceProxyReader

Source/Runtime/Engine/Public/MaterialShared.h, строка 3659 · prototype

```
FMaterialResourceProxyReader::FMaterialResourceProxyReader(const FMaterialResourceProxyReader &)
```

Явное объявление · строки 3659–3659

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1374297"></a>

## FMaterialResourceProxyReader::FMaterialResourceProxyReader

Source/Runtime/Engine/Public/MaterialShared.h, строка 3660 · prototype

```
FMaterialResourceProxyReader::FMaterialResourceProxyReader(FMaterialResourceProxyReader &&)
```

Явное объявление · строки 3660–3660

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1374298"></a>

## FMaterialResourceProxyReader::operator =

Source/Runtime/Engine/Public/MaterialShared.h, строка 3661 · prototype

```
FMaterialResourceProxyReader & FMaterialResourceProxyReader::operator =(const FMaterialResourceProxyReader &)
```

Явное объявление · строки 3661–3661

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1374299"></a>

## FMaterialResourceProxyReader::operator =

Source/Runtime/Engine/Public/MaterialShared.h, строка 3662 · prototype

```
FMaterialResourceProxyReader & FMaterialResourceProxyReader::operator =(FMaterialResourceProxyReader &&)
```

Явное объявление · строки 3662–3662

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1374300"></a>

## FMaterialResourceProxyReader::Tell

Source/Runtime/Engine/Public/MaterialShared.h, строка 3664 · function

```
int64 FMaterialResourceProxyReader::Tell()
```

AST · строки 3664–3667

```
3666 Возвращает InnerArchive.Tell() - OffsetToFirstResource
```

<a id="sym-1374301"></a>

## FMaterialResourceProxyReader::Seek

Source/Runtime/Engine/Public/MaterialShared.h, строка 3669 · function

```
void FMaterialResourceProxyReader::Seek(int64 InPos)
```

Передаёт управление InnerArchive.Seek с аргументами OffsetToFirstResource + InPos. Сам вызов записан как отдельная инструкция.

AST · строки 3669–3672

```
3671 Вызывает InnerArchive.Seek(OffsetToFirstResource + InPos)
```

<a id="sym-1374302"></a>

## FMaterialResourceProxyReader::operator <<

Source/Runtime/Engine/Public/MaterialShared.h, строка 3674 · prototype

```
FArchive & FMaterialResourceProxyReader::operator <<(class FName & Name)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338244)

<a id="sym-1374303"></a>

## FMaterialResourceProxyReader::GetArchiveName

Source/Runtime/Engine/Public/MaterialShared.h, строка 3676 · function

```
FString FMaterialResourceProxyReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FMaterialResourceProxyReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3676–3676

```
3676 Возвращает TEXT("FMaterialResourceProxyReader")
```

<a id="sym-1374304"></a>

## FMaterialResourceProxyReader::Initialize

Source/Runtime/Engine/Public/MaterialShared.h, строка 3683 · prototype

```
void FMaterialResourceProxyReader::Initialize(ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,bool bSeekToEnd=false)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338245)

<a id="sym-1374305"></a>

## GetRayTracingMaskFromMaterial

Source/Runtime/Engine/Public/MaterialShared.h, строка 3689 · prototype

```
uint8 GetRayTracingMaskFromMaterial(const EBlendMode BlendMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1374306"></a>

## FEditorMaterialResourceBase::GetMatDefaultTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 3703 · prototype

```
const TArray<TObjectPtr<UObject>> & FEditorMaterialResourceBase::GetMatDefaultTextures() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338285)

<a id="sym-1374307"></a>

## FEditorMaterialResourceBase::GetMatDefaultTextureIdx

Source/Runtime/Engine/Public/MaterialShared.h, строка 3704 · prototype

```
int32 FEditorMaterialResourceBase::GetMatDefaultTextureIdx(TObjectPtr<UObject> InTexture) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338286)

<a id="sym-1374308"></a>

## FEditorMaterialResourceBase::GetMatDefaultTextureAtIdx

Source/Runtime/Engine/Public/MaterialShared.h, строка 3705 · prototype

```
TObjectPtr<UObject> FEditorMaterialResourceBase::GetMatDefaultTextureAtIdx(const int32 InIdx) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338287)

<a id="sym-1374309"></a>

## FEditorMaterialResourceBase::GetReferencedTextures

Source/Runtime/Engine/Public/MaterialShared.h, строка 3707 · prototype

```
TArrayView<const TObjectPtr<UObject>> FEditorMaterialResourceBase::GetReferencedTextures() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338288)

<a id="sym-1374310"></a>

## FEditorMaterialResourceBase::GetReferencedTextureCollections

Source/Runtime/Engine/Public/MaterialShared.h, строка 3708 · prototype

```
TConstArrayView<TObjectPtr<UTextureCollection>> FEditorMaterialResourceBase::GetReferencedTextureCollections() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338289)

<a id="sym-1374311"></a>

## GetShadersUsingCompilationParameters_GameThread

Source/Runtime/Engine/Public/MaterialShared.h, строка 3719 · prototype

```
TArray<FDebugShaderTypeInfo> GetShadersUsingCompilationParameters_GameThread(UMaterialInterface * InMaterial,const EShaderPlatform InShaderPlatform=GMaxRHIShaderPlatform)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338293)

Комментарий исходника

```
Utility method for getting the shaders for the current platform, using FCompilationShaderParameters.
In case the ShaderMap is available, it uses the Compilation output within to generate the shaders.
In case it is not, it handles creating that output efficiently, without triggering shader compilation.
```

<a id="sym-1374312"></a>

## ShouldIncludeMaterialInDefaultOpaquePass

Source/Runtime/Engine/Public/MaterialShared.h, строка 3722 · function

```
bool ShouldIncludeMaterialInDefaultOpaquePass(const FMaterial & Material)
```

AST · строки 3722–3726

```
3724 Возвращает !Material.IsSky() && !Material.GetShadingModels().HasShadingModel(MSM_SingleLayerWater)
```

<a id="sym-1374313"></a>

## FMaterialsWithDirtyUsageFlags::FMaterialsWithDirtyUsageFlags

Source/Runtime/Engine/Public/Materials/Material.h, строка 47 · function

```
FMaterialsWithDirtyUsageFlags::FMaterialsWithDirtyUsageFlags()
```

AST · строки 47–50

```
47 Инициализирует — : MaterialFlagsThatHaveChanged(0)
49 Пустое тело функции.
```

<a id="sym-1374314"></a>

## FMaterialsWithDirtyUsageFlags::IsDefault

Source/Runtime/Engine/Public/Materials/Material.h, строка 56 · function

```
bool FMaterialsWithDirtyUsageFlags::IsDefault()
```

Результат определяет оператор == для левого операнда MaterialFlagsThatHaveChanged и правого операнда DefaultAnnotation.MaterialFlagsThatHaveChanged.

AST · строки 56–59

```
58 Возвращает MaterialFlagsThatHaveChanged == DefaultAnnotation.MaterialFlagsThatHaveChanged
```

<a id="sym-1374315"></a>

## FMaterialsWithDirtyUsageFlags::MarkUsageFlagDirty

Source/Runtime/Engine/Public/Materials/Material.h, строка 62 · prototype

```
void FMaterialsWithDirtyUsageFlags::MarkUsageFlagDirty(EMaterialUsage UsageFlag)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333751)

Комментарий исходника

```
Mark the specificed flag as changed in this annotation
```

<a id="sym-1374316"></a>

## FMaterialsWithDirtyUsageFlags::IsUsageFlagDirty

Source/Runtime/Engine/Public/Materials/Material.h, строка 65 · prototype

```
bool FMaterialsWithDirtyUsageFlags::IsUsageFlagDirty(EMaterialUsage UsageFlag)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333752)

Комментарий исходника

```
Query the annotation to see if the specified flag has been changed
```

<a id="sym-1374317"></a>

## FColorMaterialInput::FColorMaterialInput

Source/Runtime/Engine/Public/Materials/Material.h, строка 201 · function

```
FColorMaterialInput::FColorMaterialInput()
```

AST · строки 201–202

```
201 Инициализирует — : UseConstant(0)
202 Пустое тело функции.
```

<a id="sym-1374318"></a>

## FScalarMaterialInput::FScalarMaterialInput

Source/Runtime/Engine/Public/Materials/Material.h, строка 216 · function

```
FScalarMaterialInput::FScalarMaterialInput()
```

AST · строки 216–217

```
216 Инициализирует — : UseConstant(0)
217 Пустое тело функции.
```

<a id="sym-1374319"></a>

## FParameterGroupData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/Material.h, строка 282 · prototype

```
FParameterGroupData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1374320"></a>

## FParameterGroupData::FParameterGroupData

Source/Runtime/Engine/Public/Materials/Material.h, строка 290 · function

```
FParameterGroupData::FParameterGroupData()
```

AST · строки 290–294

```
292 Записывает в GroupName значение FString()
293 Записывает в GroupSortPriority значение 0
```

<a id="sym-1374321"></a>

## FParameterGroupData::FParameterGroupData

Source/Runtime/Engine/Public/Materials/Material.h, строка 296 · function

```
FParameterGroupData::FParameterGroupData(const FString & InString)
```

AST · строки 296–300

```
297 Инициализирует — : GroupName(InString), GroupSortPriority(0)
299 Пустое тело функции.
```

<a id="sym-1374322"></a>

## FParameterGroupData::FParameterGroupData

Source/Runtime/Engine/Public/Materials/Material.h, строка 302 · function

```
FParameterGroupData::FParameterGroupData(const FString & InString,int32 InSortPriority)
```

AST · строки 302–306

```
303 Инициализирует — : GroupName(InString), GroupSortPriority(InSortPriority)
305 Пустое тело функции.
```

<a id="sym-1374323"></a>

## FParameterGroupData::operator <

Source/Runtime/Engine/Public/Materials/Material.h, строка 308 · function

```
bool FParameterGroupData::operator <(const FParameterGroupData & Other) const
```

Результат определяет оператор < для левого операнда GroupName и правого операнда Other.GroupName.

AST · строки 308–311

```
310 Возвращает GroupName < Other.GroupName
```

<a id="sym-1374324"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Materials/Material.h, строка 313 · function

```
uint32 GetTypeHash(const FParameterGroupData & InGroupData)
```

Возвращает результат GetTypeHash с аргументами InGroupData.GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает GetTypeHash(InGroupData.GroupName)
```

<a id="sym-1374325"></a>

## FParameterGroupData::operator ==

Source/Runtime/Engine/Public/Materials/Material.h, строка 318 · function

```
bool FParameterGroupData::operator ==(const FParameterGroupData & Other) const
```

Результат определяет оператор == для левого операнда GroupName и правого операнда Other.GroupName.

AST · строки 318–321

```
320 Возвращает GroupName == Other.GroupName
```

<a id="sym-1374326"></a>

## UMaterialEditorOnlyData::UMaterialEditorOnlyData

Source/Runtime/Engine/Public/Materials/Material.h, строка 329 · prototype

```
UMaterialEditorOnlyData::UMaterialEditorOnlyData()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334081)

<a id="sym-1374327"></a>

## UMaterialEditorOnlyData::ResetSubstrateConversionVersion

Source/Runtime/Engine/Public/Materials/Material.h, строка 435 · prototype

```
void UMaterialEditorOnlyData::ResetSubstrateConversionVersion()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334082)

Комментарий исходника

```
Reset the version of the Substrate's auto-conversion applied to this material
```

<a id="sym-1374328"></a>

## UMaterialEditorOnlyData::IsSubstrateAutoConverted

Source/Runtime/Engine/Public/Materials/Material.h, строка 438 · prototype

```
bool UMaterialEditorOnlyData::IsSubstrateAutoConverted() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334083)

Комментарий исходника

```
Return true if the Substrate's auto-conversion applied to this material
```

<a id="sym-1374329"></a>

## UMaterial::GetEditorOnlyDataClass

Source/Runtime/Engine/Public/Materials/Material.h, строка 453 · function

```
const UClass * UMaterial::GetEditorOnlyDataClass() const
```

Возвращает результат UMaterialEditorOnlyData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–453

```
453 Возвращает UMaterialEditorOnlyData::StaticClass()
```

<a id="sym-1374330"></a>

## UMaterial::GetEditorOnlyData

Source/Runtime/Engine/Public/Materials/Material.h, строка 455 · function

```
UMaterialEditorOnlyData * UMaterial::GetEditorOnlyData()
```

AST · строки 455–455

```
455 Возвращает CastChecked<UMaterialEditorOnlyData>(Super::GetEditorOnlyData(), ECastCheckedType::NullAllowed)
```

<a id="sym-1374331"></a>

## UMaterial::GetEditorOnlyData

Source/Runtime/Engine/Public/Materials/Material.h, строка 456 · function

```
const UMaterialEditorOnlyData * UMaterial::GetEditorOnlyData() const
```

AST · строки 456–456

```
456 Возвращает CastChecked<UMaterialEditorOnlyData>(Super::GetEditorOnlyData(), ECastCheckedType::NullAllowed)
```

<a id="sym-1374332"></a>

## UMaterial::UMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1284 · prototype

```
UMaterial::UMaterial()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333799)

<a id="sym-1374333"></a>

## UMaterial::UMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1285 · prototype

```
UMaterial::UMaterial(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333801)

<a id="sym-1374334"></a>

## UMaterial::GetMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1288 · prototype

```
UMaterial * UMaterial::GetMaterial()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333848)

Комментарий исходника

```
~ Begin UMaterialInterface Interface.
```

<a id="sym-1374335"></a>

## UMaterial::GetMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1289 · prototype

```
const UMaterial * UMaterial::GetMaterial() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333849)

<a id="sym-1374336"></a>

## UMaterial::GetMaterial_Concurrent

Source/Runtime/Engine/Public/Materials/Material.h, строка 1290 · prototype

```
const UMaterial * UMaterial::GetMaterial_Concurrent(TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333850)

<a id="sym-1374337"></a>

## UMaterial::GetMaterialInheritanceChain

Source/Runtime/Engine/Public/Materials/Material.h, строка 1291 · prototype

```
void UMaterial::GetMaterialInheritanceChain(FMaterialInheritanceChain & OutChain) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333851)

<a id="sym-1374338"></a>

## UMaterial::GetParameterValue

Source/Runtime/Engine/Public/Materials/Material.h, строка 1292 · prototype

```
bool UMaterial::GetParameterValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutValue,EMaterialGetParameterValueFlags Flags=EMaterialGetParameterValueFlags::Default) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333858)

<a id="sym-1374339"></a>

## UMaterial::GetRefractionSettings

Source/Runtime/Engine/Public/Materials/Material.h, строка 1294 · prototype

```
bool UMaterial::GetRefractionSettings(float & OutBiasValue) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333860)

<a id="sym-1374340"></a>

## UMaterial::GetBlendableLocation

Source/Runtime/Engine/Public/Materials/Material.h, строка 1295 · prototype

```
EBlendableLocation UMaterial::GetBlendableLocation(const UMaterial * Base) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333861)

<a id="sym-1374341"></a>

## UMaterial::GetBlendablePriority

Source/Runtime/Engine/Public/Materials/Material.h, строка 1296 · prototype

```
int32 UMaterial::GetBlendablePriority(const UMaterial * Base) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333862)

<a id="sym-1374342"></a>

## UMaterial::GetDependencies

Source/Runtime/Engine/Public/Materials/Material.h, строка 1297 · prototype

```
void UMaterial::GetDependencies(TSet<UMaterialInterface * > & Dependencies)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333863)

<a id="sym-1374343"></a>

## UMaterial::GetRenderProxy

Source/Runtime/Engine/Public/Materials/Material.h, строка 1298 · prototype

```
FMaterialRenderProxy * UMaterial::GetRenderProxy() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333864)

<a id="sym-1374344"></a>

## UMaterial::GetPhysicalMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1299 · prototype

```
UPhysicalMaterial * UMaterial::GetPhysicalMaterial() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333865)

<a id="sym-1374345"></a>

## UMaterial::GetPhysicalMaterialMask

Source/Runtime/Engine/Public/Materials/Material.h, строка 1300 · prototype

```
UPhysicalMaterialMask * UMaterial::GetPhysicalMaterialMask() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333866)

<a id="sym-1374346"></a>

## UMaterial::GetPhysicalMaterialFromMap

Source/Runtime/Engine/Public/Materials/Material.h, строка 1301 · prototype

```
UPhysicalMaterial * UMaterial::GetPhysicalMaterialFromMap(int32 Index) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333867)

<a id="sym-1374347"></a>

## UMaterial::GetNaniteOverride

Source/Runtime/Engine/Public/Materials/Material.h, строка 1302 · prototype

```
UMaterialInterface * UMaterial::GetNaniteOverride(TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333872)

<a id="sym-1374348"></a>

## UMaterial::GetUsedTextures

Source/Runtime/Engine/Public/Materials/Material.h, строка 1303 · prototype

```
void UMaterial::GetUsedTextures(TArray<UTexture * > & OutTextures,TOptional<EMaterialQualityLevel::Type> InSpecificQualityLevel=TOptional<EMaterialQualityLevel::Type> (),TOptional<EShaderPlatform> InSpecificShaderPlatform=TOptional<EShaderPlatform> ()) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333807)

<a id="sym-1374349"></a>

## UMaterial::GetUsedTexturesAndIndices

Source/Runtime/Engine/Public/Materials/Material.h, строка 1304 · prototype

```
void UMaterial::GetUsedTexturesAndIndices(TArray<UTexture * > & OutTextures,TArray<TArray<int32>> & OutIndices,EMaterialQualityLevel::Type QualityLevel,EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333808)

<a id="sym-1374350"></a>

## UMaterial::OverrideTexture

Source/Runtime/Engine/Public/Materials/Material.h, строка 1305 · prototype

```
void UMaterial::OverrideTexture(const UTexture * InTextureToOverride,UTexture * OverrideTexture,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333812)

<a id="sym-1374351"></a>

## UMaterial::SetNumericParameterDefault

Source/Runtime/Engine/Public/Materials/Material.h, строка 1306 · prototype

```
void UMaterial::SetNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,const UE::Shader::FValue & Value,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333814)

<a id="sym-1374352"></a>

## UMaterial::ClearNumericParameterDefault

Source/Runtime/Engine/Public/Materials/Material.h, строка 1307 · prototype

```
void UMaterial::ClearNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333815)

<a id="sym-1374353"></a>

## UMaterial::GetUsageFlags

Source/Runtime/Engine/Public/Materials/Material.h, строка 1308 · prototype

```
uint32 UMaterial::GetUsageFlags() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333817)

<a id="sym-1374354"></a>

## UMaterial::GetUsageByFlag

Source/Runtime/Engine/Public/Materials/Material.h, строка 1309 · prototype

```
bool UMaterial::GetUsageByFlag(EMaterialUsage Usage) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333818)

<a id="sym-1374355"></a>

## UMaterial::SetMaterialUsage

Source/Runtime/Engine/Public/Materials/Material.h, строка 1310 · prototype

```
bool UMaterial::SetMaterialUsage(EMaterialUsage Usage)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333839)

<a id="sym-1374356"></a>

## UMaterial::AllocateResource

Source/Runtime/Engine/Public/Materials/Material.h, строка 1311 · prototype

```
FMaterialResource * UMaterial::AllocateResource()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333806)

<a id="sym-1374357"></a>

## UMaterial::GetMaterialResource

Source/Runtime/Engine/Public/Materials/Material.h, строка 1312 · prototype

```
FMaterialResource * UMaterial::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333895)

<a id="sym-1374358"></a>

## UMaterial::GetMaterialResource

Source/Runtime/Engine/Public/Materials/Material.h, строка 1313 · prototype

```
const FMaterialResource * UMaterial::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333896)

<a id="sym-1374359"></a>

## UMaterial::GetMaterialLayers

Source/Runtime/Engine/Public/Materials/Material.h, строка 1314 · prototype

```
bool UMaterial::GetMaterialLayers(FMaterialLayersFunctions & OutLayers,TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333859)

<a id="sym-1374360"></a>

## UMaterial::UpdateLightmassTextureTracking

Source/Runtime/Engine/Public/Materials/Material.h, строка 1315 · prototype

```
bool UMaterial::UpdateLightmassTextureTracking()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333990)

<a id="sym-1374361"></a>

## UMaterial::GetGroupSortPriority

Source/Runtime/Engine/Public/Materials/Material.h, строка 1317 · prototype

```
bool UMaterial::GetGroupSortPriority(const FString & InGroupName,int32 & OutSortPriority) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334006)

<a id="sym-1374362"></a>

## UMaterial::GetTexturesInPropertyChain

Source/Runtime/Engine/Public/Materials/Material.h, строка 1318 · prototype

```
bool UMaterial::GetTexturesInPropertyChain(EMaterialProperty InProperty,TArray<UTexture * > & OutTextures,TArray<FName> * OutTextureParamNames,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQuality)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334008)

<a id="sym-1374363"></a>

## UMaterial::RecacheUniformExpressions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1322 · prototype

```
void UMaterial::RecacheUniformExpressions(bool bRecreateUniformBuffer) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333816)

<a id="sym-1374364"></a>

## UMaterial::GetOpacityMaskClipValue

Source/Runtime/Engine/Public/Materials/Material.h, строка 1324 · prototype

```
float UMaterial::GetOpacityMaskClipValue() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334023)

<a id="sym-1374365"></a>

## UMaterial::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Public/Materials/Material.h, строка 1325 · prototype

```
bool UMaterial::GetCastDynamicShadowAsMasked() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334024)

<a id="sym-1374366"></a>

## UMaterial::GetBlendMode

Source/Runtime/Engine/Public/Materials/Material.h, строка 1326 · prototype

```
EBlendMode UMaterial::GetBlendMode() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334025)

<a id="sym-1374367"></a>

## UMaterial::GetShadingModels

Source/Runtime/Engine/Public/Materials/Material.h, строка 1327 · prototype

```
FMaterialShadingModelField UMaterial::GetShadingModels() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334026)

<a id="sym-1374368"></a>

## UMaterial::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Public/Materials/Material.h, строка 1328 · prototype

```
bool UMaterial::IsShadingModelFromMaterialExpression() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334027)

<a id="sym-1374369"></a>

## UMaterial::IsTwoSided

Source/Runtime/Engine/Public/Materials/Material.h, строка 1329 · prototype

```
bool UMaterial::IsTwoSided() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334028)

<a id="sym-1374370"></a>

## UMaterial::IsThinSurface

Source/Runtime/Engine/Public/Materials/Material.h, строка 1330 · prototype

```
bool UMaterial::IsThinSurface() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334029)

<a id="sym-1374371"></a>

## UMaterial::IsDitheredLODTransition

Source/Runtime/Engine/Public/Materials/Material.h, строка 1331 · prototype

```
bool UMaterial::IsDitheredLODTransition() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334030)

<a id="sym-1374372"></a>

## UMaterial::IsTranslucencyWritingCustomDepth

Source/Runtime/Engine/Public/Materials/Material.h, строка 1332 · prototype

```
bool UMaterial::IsTranslucencyWritingCustomDepth() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334031)

<a id="sym-1374373"></a>

## UMaterial::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Public/Materials/Material.h, строка 1333 · prototype

```
bool UMaterial::IsTranslucencyWritingVelocity() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334032)

<a id="sym-1374374"></a>

## UMaterial::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Public/Materials/Material.h, строка 1334 · prototype

```
bool UMaterial::IsTranslucencyVelocityFromDepth() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334033)

<a id="sym-1374375"></a>

## UMaterial::IsTranslucencyWritingFrontLayerTransparency

Source/Runtime/Engine/Public/Materials/Material.h, строка 1335 · prototype

```
bool UMaterial::IsTranslucencyWritingFrontLayerTransparency() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334034)

<a id="sym-1374376"></a>

## UMaterial::IsMasked

Source/Runtime/Engine/Public/Materials/Material.h, строка 1336 · prototype

```
bool UMaterial::IsMasked() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334035)

<a id="sym-1374377"></a>

## UMaterial::IsDeferredDecal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1337 · prototype

```
bool UMaterial::IsDeferredDecal() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334036)

<a id="sym-1374378"></a>

## UMaterial::IsUIMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1338 · prototype

```
bool UMaterial::IsUIMaterial() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334037)

<a id="sym-1374379"></a>

## UMaterial::IsPostProcessMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1339 · prototype

```
bool UMaterial::IsPostProcessMaterial() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334038)

<a id="sym-1374380"></a>

## UMaterial::IsLightFunctionMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1340 · prototype

```
bool UMaterial::IsLightFunctionMaterial() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334039)

<a id="sym-1374381"></a>

## UMaterial::IsPostProcessMaterialOutputingAlpha

Source/Runtime/Engine/Public/Materials/Material.h, строка 1341 · prototype

```
bool UMaterial::IsPostProcessMaterialOutputingAlpha() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334040)

<a id="sym-1374382"></a>

## UMaterial::GetSubsurfaceProfile_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1342 · prototype

```
USubsurfaceProfile * UMaterial::GetSubsurfaceProfile_Internal() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334046)

<a id="sym-1374383"></a>

## UMaterial::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1343 · prototype

```
USubsurfaceProfile * UMaterial::GetSubsurfaceProfileRoot_Internal() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334047)

<a id="sym-1374384"></a>

## UMaterial::NumSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1344 · prototype

```
uint32 UMaterial::NumSubsurfaceProfileRoot_Internal() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334048)

<a id="sym-1374385"></a>

## UMaterial::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1345 · prototype

```
USubsurfaceProfile * UMaterial::GetSubsurfaceProfileRoot_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334049)

<a id="sym-1374386"></a>

## UMaterial::GetSubsurfaceProfileOverride_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1346 · prototype

```
USubsurfaceProfile * UMaterial::GetSubsurfaceProfileOverride_Internal() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334050)

<a id="sym-1374387"></a>

## UMaterial::NumSpecularProfile_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1347 · prototype

```
uint32 UMaterial::NumSpecularProfile_Internal() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334051)

<a id="sym-1374388"></a>

## UMaterial::GetSpecularProfile_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1348 · prototype

```
USpecularProfile * UMaterial::GetSpecularProfile_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334052)

<a id="sym-1374389"></a>

## UMaterial::GetNeuralProfile_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1349 · prototype

```
UNeuralProfile * UMaterial::GetNeuralProfile_Internal() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334055)

<a id="sym-1374390"></a>

## UMaterial::NumToonProfile_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1350 · prototype

```
uint32 UMaterial::NumToonProfile_Internal() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334053)

<a id="sym-1374391"></a>

## UMaterial::GetToonProfile_Internal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1351 · prototype

```
UToonProfile * UMaterial::GetToonProfile_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334054)

<a id="sym-1374392"></a>

## UMaterial::CastsRayTracedShadows

Source/Runtime/Engine/Public/Materials/Material.h, строка 1352 · prototype

```
bool UMaterial::CastsRayTracedShadows() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334056)

<a id="sym-1374393"></a>

## UMaterial::IsTessellationEnabled

Source/Runtime/Engine/Public/Materials/Material.h, строка 1353 · prototype

```
bool UMaterial::IsTessellationEnabled() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334057)

<a id="sym-1374394"></a>

## UMaterial::GetDisplacementScaling

Source/Runtime/Engine/Public/Materials/Material.h, строка 1354 · prototype

```
FDisplacementScaling UMaterial::GetDisplacementScaling() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334058)

<a id="sym-1374395"></a>

## UMaterial::IsDisplacementFadeEnabled

Source/Runtime/Engine/Public/Materials/Material.h, строка 1355 · prototype

```
bool UMaterial::IsDisplacementFadeEnabled() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334059)

<a id="sym-1374396"></a>

## UMaterial::GetDisplacementFadeRange

Source/Runtime/Engine/Public/Materials/Material.h, строка 1356 · prototype

```
FDisplacementFadeRange UMaterial::GetDisplacementFadeRange() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334060)

<a id="sym-1374397"></a>

## UMaterial::GetMaxWorldPositionOffsetDisplacement

Source/Runtime/Engine/Public/Materials/Material.h, строка 1357 · prototype

```
float UMaterial::GetMaxWorldPositionOffsetDisplacement() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334061)

<a id="sym-1374398"></a>

## UMaterial::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Public/Materials/Material.h, строка 1358 · prototype

```
bool UMaterial::ShouldAlwaysEvaluateWorldPositionOffset() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334062)

<a id="sym-1374399"></a>

## UMaterial::HasPixelAnimation

Source/Runtime/Engine/Public/Materials/Material.h, строка 1359 · prototype

```
bool UMaterial::HasPixelAnimation() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334063)

<a id="sym-1374400"></a>

## UMaterial::HasVertexInterpolator

Source/Runtime/Engine/Public/Materials/Material.h, строка 1360 · prototype

```
bool UMaterial::HasVertexInterpolator() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334043)

<a id="sym-1374401"></a>

## UMaterial::HasCustomizedUVs

Source/Runtime/Engine/Public/Materials/Material.h, строка 1361 · prototype

```
bool UMaterial::HasCustomizedUVs() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334044)

<a id="sym-1374402"></a>

## UMaterial::WritesToRuntimeVirtualTexture

Source/Runtime/Engine/Public/Materials/Material.h, строка 1362 · prototype

```
bool UMaterial::WritesToRuntimeVirtualTexture() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334041)

<a id="sym-1374403"></a>

## UMaterial::HasMeshPaintTexture

Source/Runtime/Engine/Public/Materials/Material.h, строка 1363 · prototype

```
bool UMaterial::HasMeshPaintTexture() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334042)

<a id="sym-1374404"></a>

## UMaterial::HasCustomPrimitiveData

Source/Runtime/Engine/Public/Materials/Material.h, строка 1364 · prototype

```
bool UMaterial::HasCustomPrimitiveData() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334045)

<a id="sym-1374405"></a>

## UMaterial::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Public/Materials/Material.h, строка 1365 · prototype

```
bool UMaterial::HasSubstrateRoughnessTracking() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334064)

<a id="sym-1374406"></a>

## UMaterial::IsCompatibleWithLumenCardSharing

Source/Runtime/Engine/Public/Materials/Material.h, строка 1366 · prototype

```
bool UMaterial::IsCompatibleWithLumenCardSharing() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334065)

<a id="sym-1374407"></a>

## UMaterial::IsMobileSeparateTranslucencyEnabled

Source/Runtime/Engine/Public/Materials/Material.h, строка 1368 · prototype

```
bool UMaterial::IsMobileSeparateTranslucencyEnabled() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334066)

<a id="sym-1374408"></a>

## UMaterial::PrecachePSOs

Source/Runtime/Engine/Public/Materials/Material.h, строка 1370 · prototype

```
FGraphEventArray UMaterial::PrecachePSOs(const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const FPSOPrecacheParams & PreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333891)

<a id="sym-1374409"></a>

## UMaterial::SetShadingModel

Source/Runtime/Engine/Public/Materials/Material.h, строка 1372 · prototype

```
void UMaterial::SetShadingModel(EMaterialShadingModel NewModel)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334067)

<a id="sym-1374410"></a>

## UMaterial::IsPropertyActive

Source/Runtime/Engine/Public/Materials/Material.h, строка 1375 · prototype

```
bool UMaterial::IsPropertyActive(EMaterialProperty InProperty) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334071)

Комментарий исходника

```
Checks to see if an input property should be active, based on the state of the material
```

<a id="sym-1374411"></a>

## UMaterial::SupportsShadingModelOverride

Source/Runtime/Engine/Public/Materials/Material.h, строка 1379 · prototype

```
bool UMaterial::SupportsShadingModelOverride() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334003)

Комментарий исходника

```
Return true if the material support shading model override
```

<a id="sym-1374412"></a>

## UMaterial::IsPropertyActiveInEditor

Source/Runtime/Engine/Public/Materials/Material.h, строка 1389 · prototype

```
bool UMaterial::IsPropertyActiveInEditor(EMaterialProperty InProperty) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334072)

Комментарий исходника

```
Like IsPropertyActive(), but should be used in context of editor.
For example, there is an optimization that transforms masked materials into opaque materials in certain situations.  If this optimization is active,
the opacity mask input will no longer be active normally (since blend mode will be reported as opaque),
but we still want to be able to connect this input from within the material editor.
```

<a id="sym-1374413"></a>

## UMaterial::IsPropertyActiveInDerived

Source/Runtime/Engine/Public/Materials/Material.h, строка 1393 · prototype

```
bool UMaterial::IsPropertyActiveInDerived(EMaterialProperty InProperty,const UMaterialInterface * DerivedMaterial) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334073)

Комментарий исходника

```
Like IsPropertyActive(), but considers any state overriden by DerivedMaterial
```

<a id="sym-1374414"></a>

## UMaterial::CompilePropertyEx

Source/Runtime/Engine/Public/Materials/Material.h, строка 1397 · prototype

```
int32 UMaterial::CompilePropertyEx(class FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334012)

Комментарий исходника

```
Allows material properties to be compiled with the option of being overridden by the material attributes input.
```

<a id="sym-1374415"></a>

## UMaterial::ShouldForcePlanePreview

Source/Runtime/Engine/Public/Materials/Material.h, строка 1398 · prototype

```
bool UMaterial::ShouldForcePlanePreview()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334013)

<a id="sym-1374416"></a>

## UMaterial::ForceRecompileForRendering

Source/Runtime/Engine/Public/Materials/Material.h, строка 1399 · prototype

```
void UMaterial::ForceRecompileForRendering(EMaterialShaderPrecompileMode CompileMode=EMaterialShaderPrecompileMode::Default)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334015)

<a id="sym-1374417"></a>

## UMaterial::TryGetUsedTexturesInCookCache

Source/Runtime/Engine/Public/Materials/Material.h, строка 1402 · prototype

```
bool UMaterial::TryGetUsedTexturesInCookCache(TArray<TObjectPtr<UObject>> & OutTextures)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334016)

Комментарий исходника

```
returns whether valid compilation output exists. Outputs all default textures used by the material, based on the compilation output.
```

<a id="sym-1374418"></a>

## UMaterial::PreSave

Source/Runtime/Engine/Public/Materials/Material.h, строка 1407 · prototype

```
void UMaterial::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333803)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1374419"></a>

## UMaterial::OnCookEvent

Source/Runtime/Engine/Public/Materials/Material.h, строка 1409 · prototype

```
void UMaterial::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333804)

<a id="sym-1374420"></a>

## UMaterial::PostInitProperties

Source/Runtime/Engine/Public/Materials/Material.h, строка 1411 · prototype

```
void UMaterial::PostInitProperties()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333805)

<a id="sym-1374421"></a>

## UMaterial::Serialize

Source/Runtime/Engine/Public/Materials/Material.h, строка 1412 · prototype

```
void UMaterial::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333897)

<a id="sym-1374422"></a>

## UMaterial::PostDuplicate

Source/Runtime/Engine/Public/Materials/Material.h, строка 1413 · prototype

```
void UMaterial::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333898)

<a id="sym-1374423"></a>

## UMaterial::PostLoad

Source/Runtime/Engine/Public/Materials/Material.h, строка 1414 · prototype

```
void UMaterial::PostLoad()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333927)

<a id="sym-1374424"></a>

## UMaterial::DeclareConstructClasses

Source/Runtime/Engine/Public/Materials/Material.h, строка 1416 · prototype

```
void UMaterial::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333929)

<a id="sym-1374425"></a>

## UMaterial::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Public/Materials/Material.h, строка 1419 · prototype

```
void UMaterial::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333951)

<a id="sym-1374426"></a>

## UMaterial::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Public/Materials/Material.h, строка 1420 · prototype

```
bool UMaterial::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333952)

<a id="sym-1374427"></a>

## UMaterial::ClearCachedCookedPlatformData

Source/Runtime/Engine/Public/Materials/Material.h, строка 1421 · prototype

```
void UMaterial::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333954)

<a id="sym-1374428"></a>

## UMaterial::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Public/Materials/Material.h, строка 1422 · prototype

```
void UMaterial::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333955)

<a id="sym-1374429"></a>

## UMaterial::PreEditChange

Source/Runtime/Engine/Public/Materials/Material.h, строка 1425 · prototype

```
void UMaterial::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333958)

<a id="sym-1374430"></a>

## UMaterial::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/Material.h, строка 1426 · prototype

```
void UMaterial::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333959)

<a id="sym-1374431"></a>

## UMaterial::CanEditChange

Source/Runtime/Engine/Public/Materials/Material.h, строка 1427 · prototype

```
bool UMaterial::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333956)

<a id="sym-1374432"></a>

## UMaterial::Modify

Source/Runtime/Engine/Public/Materials/Material.h, строка 1428 · prototype

```
bool UMaterial::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333957)

<a id="sym-1374433"></a>

## UMaterial::BeginDestroy

Source/Runtime/Engine/Public/Materials/Material.h, строка 1430 · prototype

```
void UMaterial::BeginDestroy()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333977)

<a id="sym-1374434"></a>

## UMaterial::IsReadyForFinishDestroy

Source/Runtime/Engine/Public/Materials/Material.h, строка 1431 · prototype

```
bool UMaterial::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333979)

<a id="sym-1374435"></a>

## UMaterial::FinishDestroy

Source/Runtime/Engine/Public/Materials/Material.h, строка 1432 · prototype

```
void UMaterial::FinishDestroy()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333981)

<a id="sym-1374436"></a>

## UMaterial::GetResourceSizeEx

Source/Runtime/Engine/Public/Materials/Material.h, строка 1433 · prototype

```
void UMaterial::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333982)

<a id="sym-1374437"></a>

## UMaterial::AddReferencedObjects

Source/Runtime/Engine/Public/Materials/Material.h, строка 1434 · prototype

```
void UMaterial::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333983)

<a id="sym-1374438"></a>

## UMaterial::CanBeClusterRoot

Source/Runtime/Engine/Public/Materials/Material.h, строка 1435 · prototype

```
bool UMaterial::CanBeClusterRoot() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333984)

<a id="sym-1374439"></a>

## UMaterial::GetAssetRegistryTags

Source/Runtime/Engine/Public/Materials/Material.h, строка 1436 · prototype

```
void UMaterial::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333985)

<a id="sym-1374440"></a>

## UMaterial::PostEditChangePropertyInternal

Source/Runtime/Engine/Public/Materials/Material.h, строка 1445 · prototype

```
void UMaterial::PostEditChangePropertyInternal(FPropertyChangedEvent & PropertyChangedEvent,const EPostEditChangeEffectOnShaders EffectOnShaders)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333962)

<a id="sym-1374441"></a>

## UMaterial::CancelOutstandingCompilation

Source/Runtime/Engine/Public/Materials/Material.h, строка 1449 · prototype

```
void UMaterial::CancelOutstandingCompilation()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333986)

Комментарий исходника

```
Cancels any currently outstanding compilation jobs for this material. Useful in the material editor when some edits superceds existing, in flight compilation jobs.
```

<a id="sym-1374442"></a>

## UMaterial::GetDefaultMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1455 · prototype

```
UMaterial * UMaterial::GetDefaultMaterial(EMaterialDomain Domain)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333797)

Комментарий исходника

```
Return the default material, loading it if necessary
```

<a id="sym-1374443"></a>

## UMaterial::IsDefaultMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1460 · prototype

```
bool UMaterial::IsDefaultMaterial() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333798)

Комментарий исходника

```
Returns true if the material is one of the default materials.
```

<a id="sym-1374444"></a>

## UMaterial::ReleaseResources

Source/Runtime/Engine/Public/Materials/Material.h, строка 1467 · prototype

```
void UMaterial::ReleaseResources()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333980)

Комментарий исходника

```
Releases rendering resources used by this material. 
This should only be called directly if the material will not be deleted through the GC system afterward.
FlushRenderingCommands() must have been called before this.
```

<a id="sym-1374445"></a>

## UMaterial::IsUsageFlagDirty

Source/Runtime/Engine/Public/Materials/Material.h, строка 1470 · prototype

```
bool UMaterial::IsUsageFlagDirty(EMaterialUsage Usage)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333819)

Комментарий исходника

```
Checks to see if the Usage flag has an annotation marking it as needing to be saved
```

<a id="sym-1374446"></a>

## UMaterial::IsCompilingOrHadCompileError

Source/Runtime/Engine/Public/Materials/Material.h, строка 1473 · prototype

```
bool UMaterial::IsCompilingOrHadCompileError(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333820)

<a id="sym-1374447"></a>

## UMaterial::IsCompilingOrHadCompileError

Source/Runtime/Engine/Public/Materials/Material.h, строка 1476 · prototype

```
bool UMaterial::IsCompilingOrHadCompileError(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333821)

Комментарий исходника

```
Useful to customize rendering if that case (e.g. hide the object)
```

<a id="sym-1374448"></a>

## UMaterial::GetExpressions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1479 · prototype

```
TConstArrayView<TObjectPtr<UMaterialExpression>> UMaterial::GetExpressions() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333822)

<a id="sym-1374449"></a>

## UMaterial::GetEditorComments

Source/Runtime/Engine/Public/Materials/Material.h, строка 1483 · prototype

```
TConstArrayView<TObjectPtr<UMaterialExpressionComment>> UMaterial::GetEditorComments() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333823)

<a id="sym-1374450"></a>

## UMaterial::GetExpressionCollection

Source/Runtime/Engine/Public/Materials/Material.h, строка 1484 · prototype

```
const FMaterialExpressionCollection & UMaterial::GetExpressionCollection() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333824)

<a id="sym-1374451"></a>

## UMaterial::GetExpressionCollection

Source/Runtime/Engine/Public/Materials/Material.h, строка 1485 · prototype

```
FMaterialExpressionCollection & UMaterial::GetExpressionCollection()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333825)

<a id="sym-1374452"></a>

## UMaterial::AssignExpressionCollection

Source/Runtime/Engine/Public/Materials/Material.h, строка 1486 · prototype

```
void UMaterial::AssignExpressionCollection(const FMaterialExpressionCollection & InCollection)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333826)

<a id="sym-1374453"></a>

## UMaterial::SetParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1488 · prototype

```
bool UMaterial::SetParameterValueEditorOnly(const FName & ParameterName,const FMaterialParameterMetadata & Meta)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333827)

<a id="sym-1374454"></a>

## UMaterial::SetVectorParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1489 · prototype

```
bool UMaterial::SetVectorParameterValueEditorOnly(FName ParameterName,FLinearColor InValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333828)

<a id="sym-1374455"></a>

## UMaterial::SetScalarParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1490 · prototype

```
bool UMaterial::SetScalarParameterValueEditorOnly(FName ParameterName,float InValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333829)

<a id="sym-1374456"></a>

## UMaterial::SetTextureParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1491 · prototype

```
bool UMaterial::SetTextureParameterValueEditorOnly(FName ParameterName,class UTexture * InValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333830)

<a id="sym-1374457"></a>

## UMaterial::SetTextureCollectionParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1492 · prototype

```
bool UMaterial::SetTextureCollectionParameterValueEditorOnly(FName ParameterName,class UTextureCollection * InValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333831)

<a id="sym-1374458"></a>

## UMaterial::SetRuntimeVirtualTextureParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1493 · prototype

```
bool UMaterial::SetRuntimeVirtualTextureParameterValueEditorOnly(FName ParameterName,class URuntimeVirtualTexture * InValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333832)

<a id="sym-1374459"></a>

## UMaterial::SetSparseVolumeTextureParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1494 · prototype

```
bool UMaterial::SetSparseVolumeTextureParameterValueEditorOnly(FName ParameterName,class USparseVolumeTexture * InValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333833)

<a id="sym-1374460"></a>

## UMaterial::SetFontParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1495 · prototype

```
bool UMaterial::SetFontParameterValueEditorOnly(FName ParameterName,class UFont * InFontValue,int32 InFontPage)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333834)

<a id="sym-1374461"></a>

## UMaterial::SetStaticComponentMaskParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1496 · prototype

```
bool UMaterial::SetStaticComponentMaskParameterValueEditorOnly(FName ParameterName,bool R,bool G,bool B,bool A,FGuid OutExpressionGuid)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333836)

<a id="sym-1374462"></a>

## UMaterial::SetStaticSwitchParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/Material.h, строка 1497 · prototype

```
bool UMaterial::SetStaticSwitchParameterValueEditorOnly(FName ParameterName,bool OutValue,FGuid OutExpressionGuid)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333835)

<a id="sym-1374463"></a>

## UMaterial::StartCacheUniformExpressions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1501 · prototype

```
void UMaterial::StartCacheUniformExpressions() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333809)

Комментарий исходника

```
Tracking of in-flight uniform expression cache update operations for the DefaultMaterialInstance, for thread safety destroying the resource.
```

<a id="sym-1374464"></a>

## UMaterial::FinishCacheUniformExpressions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1502 · prototype

```
void UMaterial::FinishCacheUniformExpressions() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333810)

<a id="sym-1374465"></a>

## UMaterial::LogMaterialsAndTextures

Source/Runtime/Engine/Public/Materials/Material.h, строка 1509 · prototype

```
void UMaterial::LogMaterialsAndTextures(FOutputDevice & Ar,int32 Indent) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333811)

Комментарий исходника

```
Output to the log which materials and textures are used by this material.
@param Indent	Number of tabs to put before the log.
```

<a id="sym-1374466"></a>

## UMaterial::GetLightingGuidChain

Source/Runtime/Engine/Public/Materials/Material.h, строка 1519 · prototype

```
void UMaterial::GetLightingGuidChain(bool bIncludeTextures,TArray<FGuid> & OutGuids) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334078)

Комментарий исходника

```
Returns all the Guids related to this material. For material instances, this includes the parent hierarchy.
 Used for versioning as parent changes don't update the child instance Guids.

@param	bIncludeTextures	Whether to include the referenced texture Guids.
@param	OutGuids			The list of all resource guids affecting the precomputed lighting system and texture streamer.
```

<a id="sym-1374467"></a>

## UMaterial::ComputeAllStateCRC

Source/Runtime/Engine/Public/Materials/Material.h, строка 1529 · prototype

```
uint32 UMaterial::ComputeAllStateCRC() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334079)

Комментарий исходника

```
Returns a CRC of all the Guids related to this material's shader.
 This includes Guids from the parent hierarchy (for material instances),
 material function state, and parameter assignment state.
 NOTE this function does NOT include texture content state or texture streaming state.
 Used as a faster way to detect changes than GetLightingGuidChain.
```

<a id="sym-1374468"></a>

## UMaterial::CheckInValidStateForCompilation

Source/Runtime/Engine/Public/Materials/Material.h, строка 1536 · prototype

```
bool UMaterial::CheckInValidStateForCompilation(class FMaterialCompiler * Compiler) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334017)

Комментарий исходника

```
Checks that no pre-compilation errors have been detected and if so it reports them using specified compiler.
@return whether no errors occurred.
```

<a id="sym-1374469"></a>

## UMaterial::SetInitialValues

Source/Runtime/Engine/Public/Materials/Material.h, строка 1539 · prototype

```
void UMaterial::SetInitialValues()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333802)

<a id="sym-1374470"></a>

## UMaterial::MarkUsageFlagDirty

Source/Runtime/Engine/Public/Materials/Material.h, строка 1542 · prototype

```
void UMaterial::MarkUsageFlagDirty(EMaterialUsage Usage,bool CurrentValue,bool NewValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333837)

Комментарий исходника

```
Handles setting up an annotation for this object if a flag has changed value
```

<a id="sym-1374471"></a>

## UMaterial::PropagateDataToMaterialProxy

Source/Runtime/Engine/Public/Materials/Material.h, строка 1545 · prototype

```
void UMaterial::PropagateDataToMaterialProxy()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333950)

Комментарий исходника

```
to share code for PostLoad() and PostEditChangeProperty(), and UMaterialInstance::InitResources(), needs to be refactored
```

<a id="sym-1374472"></a>

## UMaterial::BackwardsCompatibilityInputConversion

Source/Runtime/Engine/Public/Materials/Material.h, строка 1548 · prototype

```
void UMaterial::BackwardsCompatibilityInputConversion()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333899)

<a id="sym-1374473"></a>

## UMaterial::BackwardsCompatibilityVirtualTextureOutputConversion

Source/Runtime/Engine/Public/Materials/Material.h, строка 1549 · prototype

```
void UMaterial::BackwardsCompatibilityVirtualTextureOutputConversion()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333900)

<a id="sym-1374474"></a>

## UMaterial::BackwardsCompatibilityDecalConversion

Source/Runtime/Engine/Public/Materials/Material.h, строка 1550 · prototype

```
void UMaterial::BackwardsCompatibilityDecalConversion()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333901)

<a id="sym-1374475"></a>

## UMaterial::ConvertMaterialToSubstrateMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1551 · prototype

```
bool UMaterial::ConvertMaterialToSubstrateMaterial(bool bAllowEmptyMaterialUpdate,bool bRequestedByUser=false)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333910)

<a id="sym-1374476"></a>

## UMaterial::FixupMaterialUsageAfterLoad

Source/Runtime/Engine/Public/Materials/Material.h, строка 1557 · prototype

```
void UMaterial::FixupMaterialUsageAfterLoad()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333840)

Комментарий исходника

```
Marks the material's package dirty in order to make a material usage change set during map load persistent. 
This couldn't be done during map load as loading cannot mark packages dirty. Invoked manually by the user 
from the Map Check message log.
```

<a id="sym-1374477"></a>

## UMaterial::UserRequestsConvertMaterialToSubstrateMaterial

Source/Runtime/Engine/Public/Materials/Material.h, строка 1563 · prototype

```
bool UMaterial::UserRequestsConvertMaterialToSubstrateMaterial()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333909)

<a id="sym-1374478"></a>

## UMaterial::SetUsageByFlag

Source/Runtime/Engine/Public/Materials/Material.h, строка 1567 · prototype

```
void UMaterial::SetUsageByFlag(EMaterialUsage Usage,bool NewValue)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333838)

Комментарий исходника

```
Directly set the usage flag on this material. This doesn't validate the usage flag for the material, and it doesn't trigger recompilation.
```

<a id="sym-1374479"></a>

## UMaterial::SetMaterialUsage

Source/Runtime/Engine/Public/Materials/Material.h, строка 1570 · function

```
bool UMaterial::SetMaterialUsage(bool & bNeedsRecompile,EMaterialUsage Usage,UMaterialInterface * MaterialInstance=nullptr)
```

Возвращает результат SetMaterialUsage с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1570–1570

```
1570 Возвращает SetMaterialUsage(Usage)
```

<a id="sym-1374480"></a>

## UMaterial::CacheShaders

Source/Runtime/Engine/Public/Materials/Material.h, строка 1572 · prototype

```
void UMaterial::CacheShaders(EMaterialShaderPrecompileMode CompileMode)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333887)

<a id="sym-1374481"></a>

## UMaterial::CacheGivenTypesForCooking

Source/Runtime/Engine/Public/Materials/Material.h, строка 1574 · prototype

```
void UMaterial::CacheGivenTypesForCooking(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333888)

<a id="sym-1374482"></a>

## UMaterial::IsComplete

Source/Runtime/Engine/Public/Materials/Material.h, строка 1576 · prototype

```
bool UMaterial::IsComplete() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333889)

<a id="sym-1374483"></a>

## UMaterial::IsCompiling

Source/Runtime/Engine/Public/Materials/Material.h, строка 1579 · prototype

```
bool UMaterial::IsCompiling() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333890)

<a id="sym-1374484"></a>

## UMaterial::IterateDependentFunctions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1583 · prototype

```
bool UMaterial::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333841)

<a id="sym-1374485"></a>

## UMaterial::GetDependentFunctions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1584 · prototype

```
void UMaterial::GetDependentFunctions(TArray<class UMaterialFunctionInterface * > & DependentFunctions) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333842)

<a id="sym-1374486"></a>

## UMaterial::GetMaterialDecalResponse

Source/Runtime/Engine/Public/Materials/Material.h, строка 1588 · function

```
uint32 UMaterial::GetMaterialDecalResponse() const
```

AST · строки 1588–1588

```
1588 Возвращает MaterialDecalResponse
```

<a id="sym-1374487"></a>

## UMaterial::FindExpressionByGUID

Source/Runtime/Engine/Public/Materials/Material.h, строка 1595 · function

```
ExpressionType * UMaterial::FindExpressionByGUID(const FGuid & InGUID)
```

AST · строки 1595–1602

```
1597 Если (InGUID.IsValid())
1599   Возвращает FindExpressionByGUIDRecursive<ExpressionType>(InGUID, GetExpressions())
1601 Возвращает nullptr
```

<a id="sym-1374488"></a>

## UMaterial::BuildExpressionParametersGuidsMap

Source/Runtime/Engine/Public/Materials/Material.h, строка 1605 · prototype

```
void UMaterial::BuildExpressionParametersGuidsMap(TMap<FGuid,TObjectPtr<UMaterialExpression>> & OutExpressionMap)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333845)

Комментарий исходника

```
Builds a map with Guids as keys and Expressions as Values
```

<a id="sym-1374489"></a>

## UMaterial::GetAllExpressionsOfType

Source/Runtime/Engine/Public/Materials/Material.h, строка 1609 · function

```
void UMaterial::GetAllExpressionsOfType(TArray<const ExpressionType * > & OutExpressions) const
```

AST · строки 1609–1619

```
1611 Перебор — for (UMaterialExpression* Expression : GetExpressions())
1613   Объявляет — ExpressionType* ExpressionPtr = Cast<ExpressionType>(Expression);
1614   Если (ExpressionPtr)
1616     Вызывает OutExpressions.Add(ExpressionPtr)
```

<a id="sym-1374490"></a>

## UMaterial::GetExpressionFunctionPointer

Source/Runtime/Engine/Public/Materials/Material.h, строка 1621 · prototype

```
UMaterialFunctionInterface * UMaterial::GetExpressionFunctionPointer(const UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333852)

<a id="sym-1374491"></a>

## UMaterial::GetExpressionLayers

Source/Runtime/Engine/Public/Materials/Material.h, строка 1628 · prototype

```
TOptional<FLayersInterfaces> UMaterial::GetExpressionLayers(const UMaterialExpression * Expression)
```

Реализация для этой записи пока не установлена.

<a id="sym-1374492"></a>

## UMaterial::GetAllExpressionsInMaterialAndFunctionsOfType

Source/Runtime/Engine/Public/Materials/Material.h, строка 1632 · function

```
void UMaterial::GetAllExpressionsInMaterialAndFunctionsOfType(TArray<ExpressionType * > & OutExpressions) const
```

AST · строки 1632–1665

```
1634 Перебор — for (UMaterialExpression* Expression : GetExpressions())
1636   Объявляет — ExpressionType* ExpressionOfType = Cast<ExpressionType>(Expression);
1637   Если (ExpressionOfType)
1639     Вызывает OutExpressions.Add(ExpressionOfType)
1642   Если (UMaterialFunctionInterface* MaterialFunction = GetExpressionFunctionPointer(Expression))
1644     Вызывает MaterialFunction->GetAllExpressionsOfType<ExpressionType>(OutExpressions)
1646   Иначе
1646     Если (TOptional<FLayersInterfaces> LayersInterfaces = GetExpressionLayers(Expression))
1648       Перебор — for (UMaterialFunctionInterface* Layer : LayersInterfaces->Layers)
1650         Если (Layer)
1652           Вызывает Layer->GetAllExpressionsOfType<ExpressionType>(OutExpressions)
1656       Перебор — for (UMaterialFunctionInterface* Blend : LayersInterfaces->Blends)
1658         Если (Blend)
1660           Вызывает Blend->GetAllExpressionsOfType<ExpressionType>(OutExpressions)
```

<a id="sym-1374493"></a>

## UMaterial::HasAnyExpressionsInMaterialAndFunctionsOfType

Source/Runtime/Engine/Public/Materials/Material.h, строка 1669 · function

```
bool UMaterial::HasAnyExpressionsInMaterialAndFunctionsOfType() const
```

AST · строки 1669–1707

```
1671 Перебор — for (UMaterialExpression* Expression : GetExpressions())
1673   Объявляет — ExpressionType* ExpressionOfType = Cast<ExpressionType>(Expression);
1674   Если (ExpressionOfType)
1676     Возвращает true
1679   Если (UMaterialFunctionInterface* MaterialFunction = GetExpressionFunctionPointer(Expression))
1681     Если (MaterialFunction->HasAnyExpressionsOfType<ExpressionType>())
1683       Возвращает true
1686   Иначе
1686     Если (TOptional<FLayersInterfaces> LayersInterfaces = GetExpressionLayers(Expression))
1688       Перебор — for (auto* Layer : LayersInterfaces->Layers)
1690         Если (Layer && Layer->HasAnyExpressionsOfType<ExpressionType>())
1692           Возвращает true
1696       Перебор — for (auto* Blend : LayersInterfaces->Blends)
1698         Если (Blend && Blend->HasAnyExpressionsOfType<ExpressionType>())
1700           Возвращает true
1706 Возвращает false
```

<a id="sym-1374494"></a>

## UMaterial::UpdateTransientExpressionData

Source/Runtime/Engine/Public/Materials/Material.h, строка 1709 · prototype

```
void UMaterial::UpdateTransientExpressionData()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333854)

<a id="sym-1374495"></a>

## UMaterial::UpdateCachedExpressionData

Source/Runtime/Engine/Public/Materials/Material.h, строка 1713 · prototype

```
void UMaterial::UpdateCachedExpressionData()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333857)

<a id="sym-1374496"></a>

## UMaterial::GetSortingGroup

Source/Runtime/Engine/Public/Materials/Material.h, строка 1717 · prototype

```
const FParameterGroupData * UMaterial::GetSortingGroup(const FString & InGroupName)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333893)

Комментарий исходника

```
Try to get an existing sorting group with the given name. Nullptr if none is found.
```

<a id="sym-1374497"></a>

## UMaterial::AttemptInsertNewGroupName

Source/Runtime/Engine/Public/Materials/Material.h, строка 1720 · prototype

```
bool UMaterial::AttemptInsertNewGroupName(const FString & InNewName)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333894)

Комментарий исходника

```
Attempts to add a new group name to the Group Data struct. True if new name was added.
```

<a id="sym-1374498"></a>

## UMaterial::ReleaseResourcesAndMutateDDCKey

Source/Runtime/Engine/Public/Materials/Material.h, строка 1728 · prototype

```
void UMaterial::ReleaseResourcesAndMutateDDCKey(const FGuid & TransformationId=FGuid ())
```

[Разбор связанной реализации](symbols-1334.md#sym-1333892)

Комментарий исходника

```
Flush existing resource shader maps and combines the material resource's Ids with another unique guid that represent the transformation applied so we can stay deterministic.
If the guid given is non-valid (default value) we generate an entirely new guid for the resource.
@param	TransformationId	If valid, combine this guid with the current material resource's Ids yielding a new but deterministic Ids.
```

<a id="sym-1374499"></a>

## UMaterial::CacheResourceShadersForRendering

Source/Runtime/Engine/Public/Materials/Material.h, строка 1736 · prototype

```
void UMaterial::CacheResourceShadersForRendering(bool bRegenerateId,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default)
```

Комментарий исходника

```
Cache resource shaders for rendering. 
If a matching shader map is not found in memory or the DDC, a new one will be compiled.
The results will be applied to this FMaterial in the renderer when they are finished compiling.
Note: This modifies material variables used for rendering and is assumed to be called within a FMaterialUpdateContext!
```

<a id="sym-1374500"></a>

## UMaterial::CacheResourceShadersForCooking

Source/Runtime/Engine/Public/Materials/Material.h, строка 1746 · prototype

```
void UMaterial::CacheResourceShadersForCooking(EShaderPlatform Platform,TArray<FMaterialResourceForCooking> & OutCachedMaterialResources,const ITargetPlatform * TargetPlatform=nullptr,bool bBlocking=false)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333881)

Комментарий исходника

```
Cache resource shaders for cooking on the given shader platform.
If a matching shader map is not found in memory or the DDC, a new one will be compiled.
This does not apply completed results to the renderer scenes.
Caller is responsible for deleting OutCachedMaterialResources.
Note: This modifies material variables used for rendering and is assumed to be called within a FMaterialUpdateContext!
```

<a id="sym-1374501"></a>

## UMaterial::GetNewResources

Source/Runtime/Engine/Public/Materials/Material.h, строка 1750 · prototype

```
void UMaterial::GetNewResources(EShaderPlatform ShaderPlatform,TArray<FMaterialResource * > & NewResourcesToCache)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333882)

<a id="sym-1374502"></a>

## UMaterial::CacheShadersForResources

Source/Runtime/Engine/Public/Materials/Material.h, строка 1753 · prototype

```
void UMaterial::CacheShadersForResources(EShaderPlatform ShaderPlatform,const TArray<FMaterialResource * > & ResourcesToCache,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333884)

Комментарий исходника

```
Caches shader maps for an array of material resources.
```

<a id="sym-1374503"></a>

## UMaterial::BeginCacheShadersForResources

Source/Runtime/Engine/Public/Materials/Material.h, строка 1758 · prototype

```
void UMaterial::BeginCacheShadersForResources(EShaderPlatform ShaderPlatform,const TArray<FMaterialResource * > & ResourcesToCache,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333885)

Комментарий исходника

```
Begins caching shader maps for an array of material resources.
```

<a id="sym-1374504"></a>

## UMaterial::GetForceRecompileTextureIdsHash

Source/Runtime/Engine/Public/Materials/Material.h, строка 1763 · prototype

```
uint64 UMaterial::GetForceRecompileTextureIdsHash() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333877)

Комментарий исходника

```
Retrieves a hash of all texture references which should force a recompile of this material
```

<a id="sym-1374505"></a>

## UMaterial::IsTextureForceRecompileCacheRessource

Source/Runtime/Engine/Public/Materials/Material.h, строка 1768 · prototype

```
bool UMaterial::IsTextureForceRecompileCacheRessource(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333878)

<a id="sym-1374506"></a>

## UMaterial::UpdateMaterialShaderCacheAndTextureReferences

Source/Runtime/Engine/Public/Materials/Material.h, строка 1773 · prototype

```
void UMaterial::UpdateMaterialShaderCacheAndTextureReferences()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333879)

Комментарий исходника

```
Recompute the ddc cache key and reload the material in case the key is not the same.
It will also make sure lightmass texture reference are up to date
```

<a id="sym-1374507"></a>

## UMaterial::UpdateMaterialShaders

Source/Runtime/Engine/Public/Materials/Material.h, строка 1779 · prototype

```
void UMaterial::UpdateMaterialShaders(TArray<const FShaderType * > & ShaderTypesToFlush,TArray<const FShaderPipelineType * > & ShaderPipelineTypesToFlush,TArray<const FVertexFactoryType * > & VFTypesToFlush,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333987)

Комментарий исходника

```
Go through every material, flush the specified types and re-initialize the material's shader maps.
```

<a id="sym-1374508"></a>

## UMaterial::CompileMaterialsForRemoteRecompile

Source/Runtime/Engine/Public/Materials/Material.h, строка 1783 · prototype

```
void UMaterial::CompileMaterialsForRemoteRecompile(const TArray<UMaterialInterface * > & MaterialsToCompile,EShaderPlatform ShaderPlatform,class ITargetPlatform * TargetPlatform,TMap<FString,TArray<TRefCountPtr<class FMaterialShaderMap>>> & OutShaderMaps)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333988)

Комментарий исходника

```
Builds a map from UMaterialInterface name to the shader maps that are needed for rendering on the given platform.
```

<a id="sym-1374509"></a>

## UMaterial::CompileODSCMaterialsForRemoteRecompile

Source/Runtime/Engine/Public/Materials/Material.h, строка 1789 · prototype

```
void UMaterial::CompileODSCMaterialsForRemoteRecompile(TArray<FODSCRequestPayload> ShadersToRecompile,TMap<FString,TArray<TRefCountPtr<class FMaterialShaderMap>>> & OutShaderMaps,TFunction<UMaterialInterface * (const FString &)> ODSCCustomLoadMaterial={})
```

[Разбор связанной реализации](symbols-1334.md#sym-1333989)

<a id="sym-1374510"></a>

## UMaterial::AddExpressionParameter

Source/Runtime/Engine/Public/Materials/Material.h, строка 1795 · prototype

```
bool UMaterial::AddExpressionParameter(UMaterialExpression * Expression,TMap<FName,TArray<UMaterialExpression * >> & ParameterTypeMap)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333963)

Комментарий исходника

```
Add an expression node that represents a parameter to the list of material parameters.
@param	Expression	Pointer to the node that is going to be inserted if it's a parameter type.
```

<a id="sym-1374511"></a>

## UMaterial::RemoveExpressionParameter

Source/Runtime/Engine/Public/Materials/Material.h, строка 1801 · prototype

```
bool UMaterial::RemoveExpressionParameter(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333964)

Комментарий исходника

```
Removes an expression node that represents a parameter from the list of material parameters.
@param	Expression	Pointer to the node that is going to be removed if it's a parameter type.
```

<a id="sym-1374512"></a>

## UMaterial::PropagateExpressionParameterChanges

Source/Runtime/Engine/Public/Materials/Material.h, строка 1808 · prototype

```
void UMaterial::PropagateExpressionParameterChanges(const UMaterialExpression * Parameter)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333971)

Комментарий исходника

```
A parameter with duplicates has to update its peers so that they all have the same value. If this step isn't performed then
the expression nodes will not accurately display the final compiled material.
@param	Parameter	Pointer to the expression node whose state needs to be propagated.
```

<a id="sym-1374513"></a>

## UMaterial::PropagateExpressionParameterChanges

Source/Runtime/Engine/Public/Materials/Material.h, строка 1816 · prototype

```
void UMaterial::PropagateExpressionParameterChanges(const FName & ParameterName,const FMaterialParameterMetadata & Meta)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333972)

Комментарий исходника

```
A parameter with duplicates has to update its peers so that they all have the same value. If this step isn't performed then
the expression nodes will not accurately display the final compiled material.
@param	ParameterName	Name of the parameter to update
@param	Meta			New value of the parameter
```

<a id="sym-1374514"></a>

## UMaterial::UpdateExpressionParameterName

Source/Runtime/Engine/Public/Materials/Material.h, строка 1822 · prototype

```
void UMaterial::UpdateExpressionParameterName(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333973)

Комментарий исходника

```
Remove the expression from the editor parameters list (if it exists) and then re-adds it.
@param	Expression	The expression node that represents a parameter that needs updating.
```

<a id="sym-1374515"></a>

## UMaterial::BuildEditorParameterList

Source/Runtime/Engine/Public/Materials/Material.h, строка 1827 · prototype

```
void UMaterial::BuildEditorParameterList()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333967)

Комментарий исходника

```
Iterate through all of the expression nodes in the material and finds any parameters to put in EditorParameters.
```

<a id="sym-1374516"></a>

## UMaterial::HasDuplicateParameters

Source/Runtime/Engine/Public/Materials/Material.h, строка 1833 · prototype

```
bool UMaterial::HasDuplicateParameters(const UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333968)

Комментарий исходника

```
Return whether the provided expression parameter has duplicates.
@param	Expression	The expression parameter to check for duplicates.
```

<a id="sym-1374517"></a>

## UMaterial::HasDuplicateDynamicParameters

Source/Runtime/Engine/Public/Materials/Material.h, строка 1839 · prototype

```
bool UMaterial::HasDuplicateDynamicParameters(const UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333969)

Комментарий исходника

```
Return whether the provided expression dynamic parameter has duplicates.
@param	Expression	The expression dynamic parameter to check for duplicates.
```

<a id="sym-1374518"></a>

## UMaterial::UpdateExpressionDynamicParameters

Source/Runtime/Engine/Public/Materials/Material.h, строка 1847 · prototype

```
void UMaterial::UpdateExpressionDynamicParameters(const UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333970)

Комментарий исходника

```
Iterate through all of the expression nodes and fix up changed properties on
matching dynamic parameters when a change occurs.

@param	Expression	The expression dynamic parameter.
```

<a id="sym-1374519"></a>

## UMaterial::RebuildShadingModelField

Source/Runtime/Engine/Public/Materials/Material.h, строка 1850 · prototype

```
void UMaterial::RebuildShadingModelField()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333974)

Комментарий исходника

```
Collect all material expressions fomr this material and all its functions and figure out which possible shading models exist in this material
```

<a id="sym-1374520"></a>

## UMaterial::GetExpressionParameterName

Source/Runtime/Engine/Public/Materials/Material.h, строка 1858 · prototype

```
bool UMaterial::GetExpressionParameterName(const UMaterialExpression * Expression,FName & OutName)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333976)

Комментарий исходника

```
Get the name of a parameter.
@param	Expression	The expression to retrieve the name from.
@param	OutName		The variable that will hold the parameter name.
@return	true if the expression is a parameter with a name.
```

<a id="sym-1374521"></a>

## UMaterial::IsParameter

Source/Runtime/Engine/Public/Materials/Material.h, строка 1865 · prototype

```
bool UMaterial::IsParameter(const UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333965)

Комментарий исходника

```
Return whether the provided expression node is a parameter.

@param	Expression	The expression node to inspect.
```

<a id="sym-1374522"></a>

## UMaterial::IsDynamicParameter

Source/Runtime/Engine/Public/Materials/Material.h, строка 1872 · prototype

```
bool UMaterial::IsDynamicParameter(const UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333966)

Комментарий исходника

```
Return whether the provided expression node is a dynamic parameter.

@param	Expression	The expression node to inspect.
```

<a id="sym-1374523"></a>

## UMaterial::GetMaterialShadingModelString

Source/Runtime/Engine/Public/Materials/Material.h, строка 1876 · prototype

```
const TCHAR * UMaterial::GetMaterialShadingModelString(EMaterialShadingModel InMaterialShadingModel)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333873)

Комментарий исходника

```
Helper functions for text output of properties.
```

<a id="sym-1374524"></a>

## UMaterial::GetMaterialShadingModelFromString

Source/Runtime/Engine/Public/Materials/Material.h, строка 1877 · prototype

```
EMaterialShadingModel UMaterial::GetMaterialShadingModelFromString(const TCHAR * InMaterialShadingModelStr)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333874)

<a id="sym-1374525"></a>

## UMaterial::GetBlendModeString

Source/Runtime/Engine/Public/Materials/Material.h, строка 1878 · prototype

```
const TCHAR * UMaterial::GetBlendModeString(EBlendMode InBlendMode)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333875)

<a id="sym-1374526"></a>

## UMaterial::GetBlendModeFromString

Source/Runtime/Engine/Public/Materials/Material.h, строка 1879 · prototype

```
EBlendMode UMaterial::GetBlendModeFromString(const TCHAR * InBlendModeStr)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333876)

<a id="sym-1374527"></a>

## UMaterial::GetExpressionInputForProperty

Source/Runtime/Engine/Public/Materials/Material.h, строка 1890 · prototype

```
FExpressionInput * UMaterial::GetExpressionInputForProperty(EMaterialProperty InProperty)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333991)

Комментарий исходника

```
Get the expression input for the given property

@param	InProperty				The material property chain to inspect, such as MP_BaseColor.

@return	FExpressionInput*		A pointer to the expression input of the property specified, 
								or NULL if an invalid property was requested (some properties have been removed from UI, those return NULL).
```

<a id="sym-1374528"></a>

## UMaterial::GetExpressionInputDescription

Source/Runtime/Engine/Public/Materials/Material.h, строка 1892 · prototype

```
bool UMaterial::GetExpressionInputDescription(EMaterialProperty InProperty,FMaterialInputDescription & OutDescription)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333999)

<a id="sym-1374529"></a>

## UMaterial::GetAllFunctionOutputExpressions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1897 · prototype

```
void UMaterial::GetAllFunctionOutputExpressions(TArray<class UMaterialExpressionFunctionOutput * > & OutFunctionOutputs) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1334000)

Комментарий исходника

```
Returns any UMaterialExpressionFunctionOutput expressions
```

<a id="sym-1374530"></a>

## UMaterial::GetAllCustomOutputExpressions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1899 · prototype

```
void UMaterial::GetAllCustomOutputExpressions(TArray<class UMaterialExpressionCustomOutput * > & OutCustomOutputs) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334001)

Комментарий исходника

```
Returns any UMaterialExpressionCustomOutput expressions
```

<a id="sym-1374531"></a>

## UMaterial::GetAllExpressionsForCustomInterpolators

Source/Runtime/Engine/Public/Materials/Material.h, строка 1900 · prototype

```
void UMaterial::GetAllExpressionsForCustomInterpolators(TArray<class UMaterialExpression * > & OutExpressions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334002)

<a id="sym-1374532"></a>

## UMaterial::GetAllReferencedExpressions

Source/Runtime/Engine/Public/Materials/Material.h, строка 1917 · prototype

```
bool UMaterial::GetAllReferencedExpressions(TArray<UMaterialExpression * > & OutExpressions,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel=ERHIFeatureLevel::Num,EMaterialQualityLevel::Type InQuality=EMaterialQualityLevel::Num,ERHIShadingPath::Type InShadingPath=ERHIShadingPath::Num,const bool bInRecurseIntoMaterialFunctions=false,TSet<UClass * > * InMobileCustomOutputExpressionTypesToQuery=nullptr)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334004)

Комментарий исходника

```
Get all referenced expressions (returns the chains for all properties).

@param	OutExpressions						The array to fill in all of the expressions.
@param	InStaticParameterSet				Optional static parameter set - if supplied only walk the StaticSwitch branches according to it.
@Param	InFeatureLevel						Optional feature level - if supplied, only walk FeatureLevelSwitch branches according to it.
@Param	InQuality							Optional quality switch - if supplied, only walk QualitySwitch branches according to it.
@Param	InShadingPath						Optional shading path switch - if supplied, only walk ShadingPathSwitch branches according to it.
 @Param	bInRecurseIntoMaterialFunctions		Optional enable recursion into Material Functions - if true, will also return expressions from inside of MaterialFunctions.
 @Param	InMobileCustomOutputExpressionTypesToQuery	Optional a list of material expression custom output types to include in the query on mobile devices.  On non-mobile devices, all custom output types are queried.

@return	bool					true if successful, false if not.
```

<a id="sym-1374533"></a>

## UMaterial::GetExpressionsInPropertyChain

Source/Runtime/Engine/Public/Materials/Material.h, строка 1934 · prototype

```
bool UMaterial::GetExpressionsInPropertyChain(EMaterialProperty InProperty,TArray<UMaterialExpression * > & OutExpressions,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel=ERHIFeatureLevel::Num,EMaterialQualityLevel::Type InQuality=EMaterialQualityLevel::Num,ERHIShadingPath::Type InShadingPath=ERHIShadingPath::Num,const bool bInRecurseIntoMaterialFunctions=false)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334005)

Комментарий исходника

```
Get the expression chain for the given property (ie fill in the given array with all expressions in the chain).

@param	InProperty							The material property chain to inspect, such as MP_BaseColor.
@param	OutExpressions						The array to fill in all of the expressions.
@param	InStaticParameterSet				Optional static parameter set - if supplied only walk the StaticSwitch branches according to it.
@Param	InFeatureLevel						Optional feature level - if supplied, only walk FeatureLevelSwitch branches according to it.
@Param	InQuality							Optional quality switch - if supplied, only walk QualitySwitch branches according to it.
@Param	InShadingPath						Optional shading path switch - if supplied, only walk ShadingPathSwitch branches according to it.
 @Param	bInRecurseIntoMaterialFunctions		Optional enable recursion into Material Functions - if true, will also return expressions from inside of MaterialFunctions.

@return	bool					true if successful, false if not.
```

<a id="sym-1374534"></a>

## UMaterial::RecursiveGetExpressionChain

Source/Runtime/Engine/Public/Materials/Material.h, строка 1958 · prototype

```
bool UMaterial::RecursiveGetExpressionChain(UMaterialExpression * InExpression,TSet<FExpressionInput * > & InOutProcessedInputs,TSet<UMaterialExpression * > & OutExpressions,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel=ERHIFeatureLevel::Num,EMaterialQualityLevel::Type InQuality=EMaterialQualityLevel::Num,ERHIShadingPath::Type InShadingPath=ERHIShadingPath::Num,EShaderFrequency InShaderFrequency=SF_NumFrequencies,EMaterialProperty InProperty=MP_MAX,const bool bInRecurseIntoMaterialFunctions=false)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334009)

Комментарий исходника

```
Recursively retrieve the expressions contained in the chain of the given expression.

@param	InExpression						The expression to start at.
@param	InOutProcessedInputs				A set of processed expression inputs. (To avoid circular loops causing infinite recursion)
@param	OutExpressions						The set to fill in all of the expressions.
@param	InStaticParameterSet				Optional static parameter set - if supplied only walk the StaticSwitch branches according to it.
@Param	InFeatureLevel						Optional feature level - if supplied, only walk FeatureLevelSwitch branches according to it.
@Param	InQuality							Optional quality switch - if supplied, only walk QualitySwitch branches according to it.
@Param	InShadingPath						Optional shading path switch - if supplied, only walk ShadingPathSwitch branches according to it.
@Param	InShaderFrequency					Optional shader frequency - if supplied, only walk ShaderFrequencySwitch branches according to it.
 @Param	bInRecurseIntoMaterialFunctions		Optional enable recursion into Material Functions - if true, will also return expressions from inside of MaterialFunctions.

@return	bool					true if successful, false if not.
```

<a id="sym-1374535"></a>

## UMaterial::RecursiveUpdateRealtimePreview

Source/Runtime/Engine/Public/Materials/Material.h, строка 1975 · prototype

```
void UMaterial::RecursiveUpdateRealtimePreview(UMaterialExpression * InExpression,TArray<UMaterialExpression * > & InOutExpressionsToProcess)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334011)

Комментарий исходника

```
Recursively update the bRealtimePreview for each expression based on whether it is connected to something that is time-varying.
This is determined based on the result of UMaterialExpression::NeedsRealtimePreview();

@param	InExpression				The expression to start at.
@param	InOutExpressionsToProcess	Array of expressions we still need to process.
```

<a id="sym-1374536"></a>

## UMaterial::GetDefaultTextureAtIdx

Source/Runtime/Engine/Public/Materials/Material.h, строка 1985 · prototype

```
TObjectPtr<UObject> UMaterial::GetDefaultTextureAtIdx(const int32 InIdx,TMicRecursionGuard RecursionGuard=TMicRecursionGuard ())
```

[Разбор связанной реализации](symbols-1334.md#sym-1333931)

Комментарий исходника

```
Looks through the ReferencedDefaultTextures array for the texture present at the given Idx.
At editor time, it looks through all default textures. 
At runtime, it has access to default textures based on cook output, if ShouldStripUnusedDefaultTextures returns true.
@return The default texture that is relevant to the given Idx or nullptr if not present.
```

<a id="sym-1374537"></a>

## UMaterial::DumpDebugInfo

Source/Runtime/Engine/Public/Materials/Material.h, строка 1986 · prototype

```
void UMaterial::DumpDebugInfo(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333930)

<a id="sym-1374538"></a>

## UMaterial::SaveShaderStableKeys

Source/Runtime/Engine/Public/Materials/Material.h, строка 1987 · prototype

```
void UMaterial::SaveShaderStableKeys(const class ITargetPlatform * TP)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333932)

<a id="sym-1374539"></a>

## UMaterial::SaveShaderStableKeysInner

Source/Runtime/Engine/Public/Materials/Material.h, строка 1988 · prototype

```
void UMaterial::SaveShaderStableKeysInner(const class ITargetPlatform * TP,const struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333933)

<a id="sym-1374540"></a>

## UMaterial::GetShaderTypes

Source/Runtime/Engine/Public/Materials/Material.h, строка 1991 · prototype

```
void UMaterial::GetShaderTypes(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,TArray<FDebugShaderTypeInfo> & OutShaderInfo)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333934)

<a id="sym-1374541"></a>

## UMaterial::AppendCompileStateDebugInfo

Source/Runtime/Engine/Public/Materials/Material.h, строка 1993 · prototype

```
void UMaterial::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333935)

<a id="sym-1374542"></a>

## UMaterial::IsPropertyConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 1996 · prototype

```
bool UMaterial::IsPropertyConnected(EMaterialProperty Property) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333936)

<a id="sym-1374543"></a>

## UMaterial::HasBaseColorConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 1997 · prototype

```
bool UMaterial::HasBaseColorConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333937)

<a id="sym-1374544"></a>

## UMaterial::HasRoughnessConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 1998 · prototype

```
bool UMaterial::HasRoughnessConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333938)

<a id="sym-1374545"></a>

## UMaterial::HasAmbientOcclusionConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 1999 · prototype

```
bool UMaterial::HasAmbientOcclusionConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333939)

<a id="sym-1374546"></a>

## UMaterial::HasNormalConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2000 · prototype

```
bool UMaterial::HasNormalConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333940)

<a id="sym-1374547"></a>

## UMaterial::HasSpecularConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2001 · prototype

```
bool UMaterial::HasSpecularConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333941)

<a id="sym-1374548"></a>

## UMaterial::HasMetallicConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2002 · prototype

```
bool UMaterial::HasMetallicConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333942)

<a id="sym-1374549"></a>

## UMaterial::HasEmissiveColorConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2003 · prototype

```
bool UMaterial::HasEmissiveColorConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333943)

<a id="sym-1374550"></a>

## UMaterial::HasAnisotropyConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2004 · prototype

```
bool UMaterial::HasAnisotropyConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333944)

<a id="sym-1374551"></a>

## UMaterial::HasSurfaceThicknessConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2005 · prototype

```
bool UMaterial::HasSurfaceThicknessConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333945)

<a id="sym-1374552"></a>

## UMaterial::HasSubstrateFrontMaterialConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2006 · prototype

```
bool UMaterial::HasSubstrateFrontMaterialConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333946)

<a id="sym-1374553"></a>

## UMaterial::HasVertexPositionOffsetConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2007 · prototype

```
bool UMaterial::HasVertexPositionOffsetConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333947)

<a id="sym-1374554"></a>

## UMaterial::HasDisplacementConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2008 · prototype

```
bool UMaterial::HasDisplacementConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333948)

<a id="sym-1374555"></a>

## UMaterial::HasPixelDepthOffsetConnected

Source/Runtime/Engine/Public/Materials/Material.h, строка 2009 · prototype

```
bool UMaterial::HasPixelDepthOffsetConnected() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333949)

<a id="sym-1374556"></a>

## UMaterial::IsPropertySupported

Source/Runtime/Engine/Public/Materials/Material.h, строка 2012 · prototype

```
bool UMaterial::IsPropertySupported(EMaterialProperty InProperty) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334068)

Комментарий исходника

```
Return true if the property is supported
```

<a id="sym-1374557"></a>

## UMaterial::IsPropertyRelevantForMobile

Source/Runtime/Engine/Public/Materials/Material.h, строка 2015 · prototype

```
bool UMaterial::IsPropertyRelevantForMobile(EMaterialProperty InProperty)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334069)

Комментарий исходника

```
Returns true if the material property is relevant for mobile platforms
```

<a id="sym-1374558"></a>

## UMaterial::NotifyCompilationFinished

Source/Runtime/Engine/Public/Materials/Material.h, строка 2018 · prototype

```
void UMaterial::NotifyCompilationFinished(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334014)

<a id="sym-1374559"></a>

## UMaterial::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/Materials/Material.h, строка 2020 · prototype

```
UMaterial::DECLARE_EVENT_OneParam(UMaterial,FMaterialCompilationFinished,UMaterialInterface *)
```

Явное объявление · строки 2020–2020

```
Объявляет событие. Аргументы объявления — (UMaterial,FMaterialCompilationFinished,UMaterialInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1374560"></a>

## UMaterial::OnMaterialCompilationFinished

Source/Runtime/Engine/Public/Materials/Material.h, строка 2021 · prototype

```
FMaterialCompilationFinished & UMaterial::OnMaterialCompilationFinished()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334018)

<a id="sym-1374561"></a>

## UMaterial::AllMaterialsCacheResourceShadersForRendering

Source/Runtime/Engine/Public/Materials/Material.h, строка 2025 · prototype

```
void UMaterial::AllMaterialsCacheResourceShadersForRendering(bool bUpdateProgressDialog=false,bool bCacheAllRemainingShaders=true)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334019)

Комментарий исходника

```
For all materials, UMaterial::CacheResourceShadersForRendering
```

<a id="sym-1374562"></a>

## UMaterial::FlipExpressionPositions

Source/Runtime/Engine/Public/Materials/Material.h, строка 2036 · prototype

```
void UMaterial::FlipExpressionPositions(TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions,TConstArrayView<TObjectPtr<UMaterialExpressionComment>> Comments,bool bScaleCoords,UMaterial * Material=NULL)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334074)

Комментарий исходника

```
Flip the X coordinates of a material's expressions and space them out more

@param	Expressions		Array of material expressions
@param	Comments		Array of material expression comments
@param	bScaleCoords	Whether to scale the coordinates to space out nodes
@param	Material		The Material to flip its home coords (optional)
```

<a id="sym-1374563"></a>

## UMaterial::FixCommentPositions

Source/Runtime/Engine/Public/Materials/Material.h, строка 2043 · prototype

```
void UMaterial::FixCommentPositions(TConstArrayView<TObjectPtr<UMaterialExpressionComment>> Comments)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334075)

Комментарий исходника

```
Shifts the positions of comments so that they are aligned correctly with other expressions

@param	Comments	Array of comments to fix
```

<a id="sym-1374564"></a>

## UMaterial::HasFlippedCoordinates

Source/Runtime/Engine/Public/Materials/Material.h, строка 2048 · prototype

```
bool UMaterial::HasFlippedCoordinates()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334076)

Комментарий исходника

```
Checks whether a Material is arranged in the old style, with inputs flowing from right to left
```

<a id="sym-1374565"></a>

## UMaterial::FixFeatureLevelNodesForSM6

Source/Runtime/Engine/Public/Materials/Material.h, строка 2051 · prototype

```
bool UMaterial::FixFeatureLevelNodesForSM6(TArray<UMaterialExpression * > const & InExpressions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334077)

Комментарий исходника

```
Fixup feature level nodes that haven't set the SM6 pin. Returns true if a fixup was needed.
```

<a id="sym-1374566"></a>

## UMaterial::GetRenderTracePhysicalMaterialOutputs

Source/Runtime/Engine/Public/Materials/Material.h, строка 2058 · prototype

```
TArrayView<const TObjectPtr<UPhysicalMaterial>> UMaterial::GetRenderTracePhysicalMaterialOutputs() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333868)

Комментарий исходника

```
Return the array of physical materials associated with the RenderTrace material outputs.
@return The physical material array.
```

<a id="sym-1374567"></a>

## UMaterial::SetRenderTracePhysicalMaterialOutputs

Source/Runtime/Engine/Public/Materials/Material.h, строка 2063 · prototype

```
void UMaterial::SetRenderTracePhysicalMaterialOutputs(TArrayView<TObjectPtr<UPhysicalMaterial>> PhysicalMaterials)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333869)

Комментарий исходника

```
Set the array of physical materials associated with the RenderTrace material outputs.
```

<a id="sym-1374568"></a>

## UMaterial::GetShaderTags

Source/Runtime/Engine/Public/Materials/Material.h, строка 2067 · prototype

```
void UMaterial::GetShaderTags(TArray<FName> & OutShaderTags) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333870)

Комментарий исходника

```
Get collection of shader tags from this material's expressions.
```

<a id="sym-1374569"></a>

## UMaterial::GetMaterialTranslateValidationFlags

Source/Runtime/Engine/Public/Materials/Material.h, строка 2069 · prototype

```
EMaterialTranslateValidationFlags UMaterial::GetMaterialTranslateValidationFlags() const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333871)

Комментарий исходника

```
Get user flags on the material that influence translation validation errors.
```

<a id="sym-1374570"></a>

## UMaterial::IsRefractionPinPluggedIn

Source/Runtime/Engine/Public/Materials/Material.h, строка 2076 · prototype

```
bool UMaterial::IsRefractionPinPluggedIn(const UMaterialEditorOnlyData * EditorOnly)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334080)

<a id="sym-1374571"></a>

## UMaterial::ForceNoCompilationInPostLoad

Source/Runtime/Engine/Public/Materials/Material.h, строка 2087 · prototype

```
void UMaterial::ForceNoCompilationInPostLoad(bool bForceNoCompilation)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333774)

Комментарий исходника

```
DO NOT CALL outside of FMaterialEditor!
```

<a id="sym-1374572"></a>

## UMaterial::FindExpressionByGUIDRecursive

Source/Runtime/Engine/Public/Materials/Material.h, строка 2092 · function

```
ExpressionType * UMaterial::FindExpressionByGUIDRecursive(const FGuid & InGUID,TConstArrayView<TObjectPtr<UMaterialExpression>> InMaterialExpression)
```

AST · строки 2092–2137

```
2094 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < InMaterialExpression.Num(); ExpressionIndex++)
2096   Объявляет — UMaterialExpression* ExpressionPtr = InMaterialExpression[ExpressionIndex];
2098   Если (ExpressionPtr && ExpressionPtr->GetParameterExpressionId() == InGUID)
2100     Вызывает check(ExpressionPtr->bIsParameterExpression)
2101     Возвращает Cast<ExpressionType>(ExpressionPtr)
2103   Иначе
2103     Если (UMaterialFunctionInterface* MaterialFunction = GetExpressionFunctionPointer(ExpressionPtr))
2105       Если (ExpressionType* Expression = FindExpressionByGUIDRecursive<ExpressionType>(InGUID, MaterialFunction->GetExpressions()))
2107         Возвращает Expression
2110     Иначе
2110       Если (TOptional<FLayersInterfaces> LayersInterfaces = UMaterial::GetExpressionLayers(ExpressionPtr))
2112         Перебор — for (const auto* Layer : LayersInterfaces->Layers)
2114           Если (Layer)
2116             Если (ExpressionType* Expression = FindExpressionByGUIDRecursive<ExpressionType>(InGUID, Layer->GetExpressions()))
2118               Возвращает Expression
2123         Перебор — for (const auto* Blend : LayersInterfaces->Blends)
2125           Если (Blend)
2127             Если (ExpressionType* Expression = FindExpressionByGUIDRecursive<ExpressionType>(InGUID, Blend->GetExpressions()))
2129               Возвращает Expression
2136 Возвращает nullptr
```

<a id="sym-1374573"></a>

## FMaterialAggregateAttribute::ToMaterialValueType

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 75 · prototype

```
EMaterialValueType FMaterialAggregateAttribute::ToMaterialValueType() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334084)

Комментарий исходника

```
Converts this attribute's type to a corresponding material value type.
```

<a id="sym-1374574"></a>

## UMaterialAggregate::FindAttributeIndexByName

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 95 · prototype

```
int32 UMaterialAggregate::FindAttributeIndexByName(FName Name) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334087)

Комментарий исходника

```
Finds the index of an attribute in the aggregate by name.
```

<a id="sym-1374575"></a>

## UMaterialAggregate::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 97 · prototype

```
void UMaterialAggregate::PostLoad()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334089)

<a id="sym-1374576"></a>

## UMaterialAggregate::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 98 · prototype

```
void UMaterialAggregate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334090)

<a id="sym-1374577"></a>

## MaterialAttributesAggregate::GetMaterialProperties

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 110 · prototype

```
const TConstArrayView<EMaterialProperty> MaterialAttributesAggregate::GetMaterialProperties()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334098)

Комментарий исходника

```
Returns an array of all the MaterialAttributes properties.
```

<a id="sym-1374578"></a>

## MaterialAttributesAggregate::Get

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 113 · prototype

```
const UMaterialAggregate * MaterialAttributesAggregate::Get()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334099)

Комментарий исходника

```
Returns a reference to the global material attributes aggregate used by the engine.
```

<a id="sym-1374579"></a>

## MaterialAttributesAggregate::GetAttribute

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 116 · prototype

```
const FMaterialAggregateAttribute * MaterialAttributesAggregate::GetAttribute(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334101)

Комментарий исходника

```
Returns a single cached aggregate for the specified material property.
```

<a id="sym-1374580"></a>

## MaterialAttributesAggregate::MaterialPropertyToAttributeIndex

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 119 · prototype

```
int32 MaterialAttributesAggregate::MaterialPropertyToAttributeIndex(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334102)

Комментарий исходника

```
Maps a material property to the corresponding attribute index in the aggregate.
```

<a id="sym-1374581"></a>

## MaterialAttributesAggregate::AttributeIndexToMaterialProperty

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 122 · prototype

```
EMaterialProperty MaterialAttributesAggregate::AttributeIndexToMaterialProperty(int32 MaterialAttributeIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334103)

Комментарий исходника

```
Maps an attribute index back to the corresponding material property.
```

<a id="sym-1374582"></a>

## MaterialAttributesAggregate::IsPropertyEnabled

Source/Runtime/Engine/Public/Materials/MaterialAggregate.h, строка 125 · function

```
bool MaterialAttributesAggregate::IsPropertyEnabled(EMaterialProperty Property)
```

AST · строки 125–128

```
127 Возвращает MaterialPropertyToAttributeIndex(Property) != INDEX_NONE
```

<a id="sym-1374583"></a>

## FMaterialAttributeDefintion::FMaterialAttributeDefintion

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 34 · prototype

```
FMaterialAttributeDefintion::FMaterialAttributeDefintion(const FGuid & InGUID,const FString & AttributeName,EMaterialProperty InProperty,EMaterialValueType InValueType,const FVector4 & InDefaultValue,EShaderFrequency InShaderFrequency,int32 InTexCoordIndex=INDEX_NONE,bool bInIsHidden=false,MaterialAttributeBlendFunction InBlendFunction=nullptr)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334104)

<a id="sym-1374584"></a>

## FMaterialAttributeDefintion::CompileDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 38 · prototype

```
int32 FMaterialAttributeDefintion::CompileDefaultValue(FMaterialCompiler * Compiler) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334105)

<a id="sym-1374585"></a>

## FMaterialAttributeDefintion::operator ==

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 40 · function

```
bool FMaterialAttributeDefintion::operator ==(const FMaterialAttributeDefintion & Other) const
```

AST · строки 40–43

```
42 Возвращает (AttributeID == Other.AttributeID)
```

<a id="sym-1374586"></a>

## FMaterialCustomOutputAttributeDefintion::FMaterialCustomOutputAttributeDefintion

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 66 · prototype

```
FMaterialCustomOutputAttributeDefintion::FMaterialCustomOutputAttributeDefintion(const FGuid & InGUID,UClass * InExpressionClass,const FString & InAttributeName,const FString & InFunctionName,int32 InOutputIndex,bool bInNeedsPreviousFrameEvaluation,EMaterialProperty InProperty,EMaterialValueType InValueType,const FVector4 & InDefaultValue,EShaderFrequency InShaderFrequency,MaterialAttributeBlendFunction InBlendFunction=nullptr)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334106)

<a id="sym-1374587"></a>

## FMaterialCustomOutputAttributeDefintion::operator ==

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 69 · function

```
bool FMaterialCustomOutputAttributeDefintion::operator ==(const FMaterialCustomOutputAttributeDefintion & Other) const
```

AST · строки 69–72

```
71 Возвращает (AttributeID == Other.AttributeID)
```

<a id="sym-1374588"></a>

## FMaterialAttributeDefinitionMap::FMaterialAttributeDefinitionMap

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 86 · prototype

```
FMaterialAttributeDefinitionMap::FMaterialAttributeDefinitionMap()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334107)

<a id="sym-1374589"></a>

## FMaterialAttributeDefinitionMap::CompileDefaultExpression

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 89 · prototype

```
int32 FMaterialAttributeDefinitionMap::CompileDefaultExpression(FMaterialCompiler * Compiler,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334108)

Комментарий исходника

```
Compiles the default expression for a material attribute
```

<a id="sym-1374590"></a>

## FMaterialAttributeDefinitionMap::CompileDefaultExpression

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 92 · prototype

```
int32 FMaterialAttributeDefinitionMap::CompileDefaultExpression(FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334109)

Комментарий исходника

```
Compiles the default expression for a material attribute
```

<a id="sym-1374591"></a>

## FMaterialAttributeDefinitionMap::GetAttributeName

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 95 · prototype

```
const FString & FMaterialAttributeDefinitionMap::GetAttributeName(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334110)

Комментарий исходника

```
Returns the display name of a material attribute
```

<a id="sym-1374592"></a>

## FMaterialAttributeDefinitionMap::GetAttributeName

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 98 · prototype

```
const FString & FMaterialAttributeDefinitionMap::GetAttributeName(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334111)

Комментарий исходника

```
Returns the display name of a material attribute
```

<a id="sym-1374593"></a>

## FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 101 · prototype

```
FText FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(EMaterialProperty Property,UMaterial * Material)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334112)

Комментарий исходника

```
Returns the display name of a material attribute, accounting for overrides based on properties of a given material
```

<a id="sym-1374594"></a>

## FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 104 · prototype

```
FText FMaterialAttributeDefinitionMap::GetDisplayNameForMaterial(const FGuid & AttributeID,UMaterial * Material)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334113)

Комментарий исходника

```
Returns the display name of a material attribute, accounting for overrides based on properties of a given material
```

<a id="sym-1374595"></a>

## FMaterialAttributeDefinitionMap::GetValueType

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 107 · prototype

```
EMaterialValueType FMaterialAttributeDefinitionMap::GetValueType(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334114)

Комментарий исходника

```
Returns the value type of a material attribute
```

<a id="sym-1374596"></a>

## FMaterialAttributeDefinitionMap::GetValueType

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 110 · prototype

```
EMaterialValueType FMaterialAttributeDefinitionMap::GetValueType(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334115)

Комментарий исходника

```
Returns the value type of a material attribute
```

<a id="sym-1374597"></a>

## FMaterialAttributeDefinitionMap::GetDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 113 · prototype

```
FVector4f FMaterialAttributeDefinitionMap::GetDefaultValue(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334116)

Комментарий исходника

```
Returns the default value of a material property
```

<a id="sym-1374598"></a>

## FMaterialAttributeDefinitionMap::GetDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 116 · prototype

```
FVector4f FMaterialAttributeDefinitionMap::GetDefaultValue(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334117)

Комментарий исходника

```
Returns the default value of a material attribute
```

<a id="sym-1374599"></a>

## FMaterialAttributeDefinitionMap::GetShaderFrequency

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 119 · prototype

```
EShaderFrequency FMaterialAttributeDefinitionMap::GetShaderFrequency(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334118)

Комментарий исходника

```
Returns the shader frequency of a material attribute
```

<a id="sym-1374600"></a>

## FMaterialAttributeDefinitionMap::GetShaderFrequency

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 122 · prototype

```
EShaderFrequency FMaterialAttributeDefinitionMap::GetShaderFrequency(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334119)

Комментарий исходника

```
Returns the shader frequency of a material attribute
```

<a id="sym-1374601"></a>

## FMaterialAttributeDefinitionMap::GetIndex

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 125 · prototype

```
int32 FMaterialAttributeDefinitionMap::GetIndex(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334120)

Комментарий исходника

```
Returns the bit index of this property in the bitmasks returned by GetBitmask(), GetConnectedMaterialAttributesBitmask()
```

<a id="sym-1374602"></a>

## FMaterialAttributeDefinitionMap::GetIndex

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 128 · prototype

```
int32 FMaterialAttributeDefinitionMap::GetIndex(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334122)

Комментарий исходника

```
Returns the bit index of this attribute in the bitmasks returned by GetBitmask(), GetConnectedMaterialAttributesBitmask() and GetCustomOutputNodesBitmask()
```

<a id="sym-1374603"></a>

## FMaterialAttributeDefinitionMap::GetBitmask

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 131 · prototype

```
uint64 FMaterialAttributeDefinitionMap::GetBitmask(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334125)

Комментарий исходника

```
Returns a bitmask with just the bit corresponding to this property set
```

<a id="sym-1374604"></a>

## FMaterialAttributeDefinitionMap::GetBitmask

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 134 · prototype

```
uint64 FMaterialAttributeDefinitionMap::GetBitmask(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334127)

Комментарий исходника

```
Returns a bitmask with just the bit corresponding to this attribute set
```

<a id="sym-1374605"></a>

## FMaterialAttributeDefinitionMap::IsAttributeInBitmask

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 137 · prototype

```
bool FMaterialAttributeDefinitionMap::IsAttributeInBitmask(uint64 Bitmask,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334129)

Комментарий исходника

```
Checks if the bit corresponding to the property/attribute is set in the bitmask
```

<a id="sym-1374606"></a>

## FMaterialAttributeDefinitionMap::IsAttributeInBitmask

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 140 · prototype

```
bool FMaterialAttributeDefinitionMap::IsAttributeInBitmask(uint64 Bitmask,const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334130)

Комментарий исходника

```
Checks if the bit corresponding to the property/attribute is set in the bitmask
```

<a id="sym-1374607"></a>

## FMaterialAttributeDefinitionMap::GetID

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 143 · prototype

```
FGuid FMaterialAttributeDefinitionMap::GetID(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334131)

Комментарий исходника

```
Returns the attribute ID for a matching material property
```

<a id="sym-1374608"></a>

## FMaterialAttributeDefinitionMap::GetProperty

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 146 · prototype

```
EMaterialProperty FMaterialAttributeDefinitionMap::GetProperty(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334132)

Комментарий исходника

```
Returns a the material property matching the specified attribute AttributeID
```

<a id="sym-1374609"></a>

## FMaterialAttributeDefinitionMap::GetBlendFunction

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 149 · prototype

```
MaterialAttributeBlendFunction FMaterialAttributeDefinitionMap::GetBlendFunction(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334133)

Комментарий исходника

```
Returns the custom blend function of a material attribute
```

<a id="sym-1374610"></a>

## FMaterialAttributeDefinitionMap::GetDefaultID

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 152 · prototype

```
FGuid FMaterialAttributeDefinitionMap::GetDefaultID()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334134)

Комментарий исходника

```
Returns a default attribute AttributeID
```

<a id="sym-1374611"></a>

## FMaterialAttributeDefinitionMap::AppendDDCKeyString

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 155 · prototype

```
void FMaterialAttributeDefinitionMap::AppendDDCKeyString(FString & String)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334141)

Комментарий исходника

```
Appends a hash of the property map intended for use with the DDC key
```

<a id="sym-1374612"></a>

## FMaterialAttributeDefinitionMap::AppendDDCKey

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 156 · prototype

```
void FMaterialAttributeDefinitionMap::AppendDDCKey(FShaderKeyGenerator & KeyGen)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334142)

<a id="sym-1374613"></a>

## FMaterialAttributeDefinitionMap::AddCustomAttribute

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 159 · prototype

```
void FMaterialAttributeDefinitionMap::AddCustomAttribute(const FGuid & AttributeID,UClass * ExpressionClass,const FString & AttributeName,const FString & FunctionName,int32 OutputIndex,EMaterialValueType ValueType,const FVector4 & DefaultValue,EShaderFrequency ShaderFrequency,bool bNeedsPreviousFrameEvaluation=false,MaterialAttributeBlendFunction BlendFunction=nullptr)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334143)

Комментарий исходника

```
Appends a new attribute definition to the custom output list
```

<a id="sym-1374614"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttributeID

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 165 · prototype

```
FGuid FMaterialAttributeDefinitionMap::GetCustomAttributeID(const FString & AttributeName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334145)

Комментарий исходника

```
Returns the first custom attribute ID that has the specificed attribute name
```

<a id="sym-1374615"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttribute

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 172 · prototype

```
const FMaterialCustomOutputAttributeDefintion * FMaterialAttributeDefinitionMap::GetCustomAttribute(const FString & AttributeName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334146)

Комментарий исходника

```
Returns the first custom attribute definition that has the specificed attribute name.
This function is not threadsafe, do not use. Use GetCustomAttributeCopy instead.
TODO: Deprecate this function.
```

<a id="sym-1374616"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttributeCopy

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 174 · prototype

```
TOptional<FMaterialCustomOutputAttributeDefintion> FMaterialAttributeDefinitionMap::GetCustomAttributeCopy(const FString & AttributeName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334147)

Комментарий исходника

```
Returns the first custom attribute definition that has the specificed attribute name.
```

<a id="sym-1374617"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttribute

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 181 · prototype

```
const FMaterialCustomOutputAttributeDefintion * FMaterialAttributeDefinitionMap::GetCustomAttribute(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334148)

Комментарий исходника

```
Returns the first custom attribute definition that has the specificed attribute AttributeID.
This function is not threadsafe, do not use. Use GetCustomAttributeCopy instead.
TODO: Deprecate this function.
```

<a id="sym-1374618"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttributeCopy

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 183 · prototype

```
TOptional<FMaterialCustomOutputAttributeDefintion> FMaterialAttributeDefinitionMap::GetCustomAttributeCopy(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334149)

Комментарий исходника

```
Returns the first custom attribute definition that has the specificed attribute AttributeID.
```

<a id="sym-1374619"></a>

## FMaterialAttributeDefinitionMap::GetCustomAttributeList

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 186 · prototype

```
void FMaterialAttributeDefinitionMap::GetCustomAttributeList(TArray<FMaterialCustomOutputAttributeDefintion> & CustomAttributeList)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334150)

Комментарий исходника

```
Returns a list of registered custom attributes
```

<a id="sym-1374620"></a>

## FMaterialAttributeDefinitionMap::GetOrderedVisibleAttributeList

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 192 · prototype

```
const TArray<FGuid> & FMaterialAttributeDefinitionMap::GetOrderedVisibleAttributeList()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334151)

Комментарий исходника

```
This function is not threadsafe, do not use. Use GetReadLockedOrderedVisibleAttributeList instead.
TODO: Deprecate this function.
```

<a id="sym-1374621"></a>

## FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::~FReadLockedOrderVisibleAttributeList

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 197 · prototype

```
FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::~FReadLockedOrderVisibleAttributeList()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334153)

<a id="sym-1374622"></a>

## FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::FReadLockedOrderVisibleAttributeList

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 200 · prototype

```
FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::FReadLockedOrderVisibleAttributeList()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334152)

<a id="sym-1374623"></a>

## FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::FReadLockedOrderVisibleAttributeList

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 201 · prototype

```
FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::FReadLockedOrderVisibleAttributeList(FReadLockedOrderVisibleAttributeList &&)
```

Явное объявление · строки 201–201

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1374624"></a>

## FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::operator =

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 202 · prototype

```
FReadLockedOrderVisibleAttributeList & FMaterialAttributeDefinitionMap::FReadLockedOrderVisibleAttributeList::operator =(FReadLockedOrderVisibleAttributeList &&)
```

Явное объявление · строки 202–202

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1374625"></a>

## FMaterialAttributeDefinitionMap::GetReadLockedOrderedVisibleAttributeList

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 205 · prototype

```
FReadLockedOrderVisibleAttributeList FMaterialAttributeDefinitionMap::GetReadLockedOrderedVisibleAttributeList()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334154)

<a id="sym-1374626"></a>

## FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 209 · prototype

```
uint64 FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask(TConstArrayView<TObjectPtr<class UMaterialExpression>> Expressions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334155)

Комментарий исходника

```
Returns a bitmask of all attributes/properties that are set via Set/MakeMaterialAttribute expressions, taking material function calls into account
```

<a id="sym-1374627"></a>

## FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 211 · prototype

```
uint64 FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask(TConstArrayView<class UMaterialExpression * > Expressions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334156)

Комментарий исходника

```
Returns a bitmask of all attributes/properties that are set via Set/MakeMaterialAttribute expressions, taking material function calls into account
```

<a id="sym-1374628"></a>

## FMaterialAttributeDefinitionMap::GetCustomOutputNodesBitmask

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 213 · prototype

```
uint64 FMaterialAttributeDefinitionMap::GetCustomOutputNodesBitmask(TConstArrayView<class UMaterialExpressionCustomOutput * > Expressions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334158)

Комментарий исходника

```
Returns a bitmask of all supported custom output attributes in the given array of custom output expressions
```

<a id="sym-1374629"></a>

## FMaterialAttributeDefinitionMap::GetAttributeNameToIDList

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 217 · prototype

```
void FMaterialAttributeDefinitionMap::GetAttributeNameToIDList(TArray<TPair<FString,FGuid>> & NameToIDList)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334159)

Комментарий исходника

```
Returns a list of display names and their associated GUIDs for material properties
```

<a id="sym-1374630"></a>

## FMaterialAttributeDefinitionMap::InitializeAttributeMap

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 222 · prototype

```
void FMaterialAttributeDefinitionMap::InitializeAttributeMap()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334135)

Комментарий исходника

```
Internal map management
```

<a id="sym-1374631"></a>

## FMaterialAttributeDefinitionMap::Add

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 224 · prototype

```
void FMaterialAttributeDefinitionMap::Add(const FGuid & AttributeID,const FString & AttributeName,EMaterialProperty Property,EMaterialValueType ValueType,const FVector4 & DefaultValue,EShaderFrequency ShaderFrequency,int32 TexCoordIndex=INDEX_NONE,bool bIsHidden=false,MaterialAttributeBlendFunction BlendFunction=nullptr)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334136)

<a id="sym-1374632"></a>

## FMaterialAttributeDefinitionMap::AddCustomAttributeInner

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 227 · prototype

```
void FMaterialAttributeDefinitionMap::AddCustomAttributeInner(const FGuid & AttributeID,UClass * ExpressionClass,const FString & AttributeName,const FString & FunctionName,int32 OutputIndex,EMaterialValueType ValueType,const FVector4 & DefaultValue,EShaderFrequency ShaderFrequency,bool bNeedsPreviousFrameEvaluation=false,MaterialAttributeBlendFunction BlendFunction=nullptr)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334144)

<a id="sym-1374633"></a>

## FMaterialAttributeDefinitionMap::Find

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 233 · prototype

```
FMaterialAttributeDefintion * FMaterialAttributeDefinitionMap::Find(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334137)

<a id="sym-1374634"></a>

## FMaterialAttributeDefinitionMap::Find

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 234 · prototype

```
FMaterialAttributeDefintion * FMaterialAttributeDefinitionMap::Find(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334138)

<a id="sym-1374635"></a>

## FMaterialAttributeDefinitionMap::GetAttributeOverrideForMaterialInLock

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 237 · prototype

```
FText FMaterialAttributeDefinitionMap::GetAttributeOverrideForMaterialInLock(const FGuid & AttributeID,UMaterial * Material)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334139)

Комментарий исходника

```
Helper functions to determine display name based on shader model, material domain, etc.
```

<a id="sym-1374636"></a>

## FMaterialAttributeDefinitionMap::GetPinNameFromShadingModelFieldInLock

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 238 · prototype

```
FString FMaterialAttributeDefinitionMap::GetPinNameFromShadingModelFieldInLock(FMaterialShadingModelField InShadingModels,const TArray<TKeyValuePair<EMaterialShadingModel,FString>> & InCustomShadingModelPinNames,const FString & InDefaultPinName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334140)

<a id="sym-1374637"></a>

## FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask_Internal

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 244 · prototype

```
uint64 FMaterialAttributeDefinitionMap::GetConnectedMaterialAttributesBitmask_Internal(const ExpressionsArrayType & Expressions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334157)

<a id="sym-1374638"></a>

## FMaterialAttributeDefinitionMap::GetIndexInLock

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 249 · prototype

```
int32 FMaterialAttributeDefinitionMap::GetIndexInLock(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334121)

Комментарий исходника

```
Functions that we call internally from other functions on the class, the caller guarantees that the readlock
is already held.
```

<a id="sym-1374639"></a>

## FMaterialAttributeDefinitionMap::GetIndexInLock

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 250 · prototype

```
int32 FMaterialAttributeDefinitionMap::GetIndexInLock(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334123)

<a id="sym-1374640"></a>

## FMaterialAttributeDefinitionMap::GetBitmaskInLock

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 251 · prototype

```
uint64 FMaterialAttributeDefinitionMap::GetBitmaskInLock(EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334126)

<a id="sym-1374641"></a>

## FMaterialAttributeDefinitionMap::GetBitmaskInLock

Source/Runtime/Engine/Public/Materials/MaterialAttributeDefinitionMap.h, строка 252 · prototype

```
uint64 FMaterialAttributeDefinitionMap::GetBitmaskInLock(const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334128)

<a id="sym-1374642"></a>

## FMaterialDependencySearchMetadata::FMaterialDependencySearchMetadata

Source/Runtime/Engine/Public/Materials/MaterialDependencyWalker.h, строка 12 · function

```
FMaterialDependencySearchMetadata::FMaterialDependencySearchMetadata()
```

AST · строки 12–15

```
12 Инициализирует — : bHasTextureInput(0)
14 Пустое тело функции.
```

<a id="sym-1374643"></a>

## WalkMaterialDependencyGraph

Source/Runtime/Engine/Public/Materials/MaterialDependencyWalker.h, строка 29 · prototype

```
int32 WalkMaterialDependencyGraph(const UMaterialExpression * Expression,int32 MaxDepth,uint32 SearchFlags,FMaterialDependencySearchMetadata & OutMetaData)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334195)

Комментарий исходника

```
Walks the dependency graph (i.e. all expression inputs) of the specified material expression.
Returns the maxmium depth the search went or INDEX_NONE if the limit has reached before finding anything.
@param SearchFlags can be a bitwise OR combination of EMaterialDependencySearchFlags.
```

<a id="sym-1374644"></a>

## IMaterialEnumerationProvider::ResolveValue

Source/Runtime/Engine/Public/Materials/MaterialEnumeration.h, строка 17 · prototype

```
bool IMaterialEnumerationProvider::ResolveValue(FName EntryName,int32 & OutValue,int32 DefaultValue=0) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374645"></a>

## IMaterialEnumerationProvider::ForEachEntry

Source/Runtime/Engine/Public/Materials/MaterialEnumeration.h, строка 20 · prototype

```
void IMaterialEnumerationProvider::ForEachEntry(TFunctionRef<void (FName Name,int32 Value)> Iterator) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1374646"></a>

## IMaterialEnumerationProvider::GetValueOrDefault

Source/Runtime/Engine/Public/Materials/MaterialEnumeration.h, строка 23 · prototype

```
int32 IMaterialEnumerationProvider::GetValueOrDefault(FName EntryName,int32 DefaultValue=0) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334196)

Комментарий исходника

```
Helper to get the value for a name, or return default if not found.
```

<a id="sym-1374647"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 122 · prototype

```
ENUM_CLASS_FLAGS(EMaterialExpressionSetParameterValueFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1374648"></a>

## FMaterialExpressionCollection::AddExpression

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 129 · prototype

```
void FMaterialExpressionCollection::AddExpression(UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334540)

<a id="sym-1374649"></a>

## FMaterialExpressionCollection::RemoveExpression

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 130 · prototype

```
void FMaterialExpressionCollection::RemoveExpression(UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334541)

<a id="sym-1374650"></a>

## FMaterialExpressionCollection::AddComment

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 131 · prototype

```
void FMaterialExpressionCollection::AddComment(UMaterialExpressionComment * InExpression)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334542)

<a id="sym-1374651"></a>

## FMaterialExpressionCollection::RemoveComment

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 132 · prototype

```
void FMaterialExpressionCollection::RemoveComment(UMaterialExpressionComment * InExpression)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334543)

<a id="sym-1374652"></a>

## FMaterialExpressionCollection::Empty

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 133 · prototype

```
void FMaterialExpressionCollection::Empty()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334544)

<a id="sym-1374653"></a>

## UMaterialExpression::PostInitProperties

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 250 · prototype

```
void UMaterialExpression::PostInitProperties()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334552)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1374654"></a>

## UMaterialExpression::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 251 · prototype

```
void UMaterialExpression::PostLoad()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334553)

<a id="sym-1374655"></a>

## UMaterialExpression::PostDuplicate

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 252 · prototype

```
void UMaterialExpression::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334554)

<a id="sym-1374656"></a>

## UMaterialExpression::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 254 · prototype

```
void UMaterialExpression::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334563)

<a id="sym-1374657"></a>

## UMaterialExpression::PostEditImport

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 255 · prototype

```
void UMaterialExpression::PostEditImport()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334564)

<a id="sym-1374658"></a>

## UMaterialExpression::CanEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 256 · prototype

```
bool UMaterialExpression::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334565)

<a id="sym-1374659"></a>

## UMaterialExpression::Modify

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 258 · prototype

```
bool UMaterialExpression::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334585)

<a id="sym-1374660"></a>

## UMaterialExpression::Serialize

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 260 · prototype

```
void UMaterialExpression::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334551)

<a id="sym-1374661"></a>

## UMaterialExpression::GetAssetOwner

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 263 · prototype

```
UObject * UMaterialExpression::GetAssetOwner() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334546)

<a id="sym-1374662"></a>

## UMaterialExpression::GetAssetPathName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 264 · prototype

```
FString UMaterialExpression::GetAssetPathName() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334547)

<a id="sym-1374663"></a>

## UMaterialExpression::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 273 · prototype

```
int32 UMaterialExpression::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334548)

Комментарий исходника

```
Create the new shader code chunk needed for the Abs expression

@param	Compiler - UMaterial compiler that knows how to handle this expression.
@return	Index to the new FMaterialCompiler::CodeChunk entry for this expression
```

<a id="sym-1374664"></a>

## UMaterialExpression::CompilePreview

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 274 · function

```
int32 UMaterialExpression::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

Возвращает результат Compile с аргументами Compiler, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает Compile(Compiler, OutputIndex)
```

<a id="sym-1374665"></a>

## UMaterialExpression::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 276 · prototype

```
bool UMaterialExpression::IsUsingNewHLSLGenerator() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334609)

<a id="sym-1374666"></a>

## UMaterialExpression::Build

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 284 · prototype

```
void UMaterialExpression::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336048)

Комментарий исходника

```
Builds this expression's material IR.

This function is responsible for doing the semantic analysis on this error, error checking and reporting and
implementing this expression's logic by emitting appropriate material IR values.
```

<a id="sym-1374667"></a>

## UMaterialExpression::GetShaderTags

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 290 · function

```
void UMaterialExpression::GetShaderTags(TArray<FName> & ShaderTagsOut)
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-1374668"></a>

## UMaterialExpression::CreateCustomGraphNodeWidget

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 292 · function

```
TSharedPtr<class SGraphNodeMaterialBase> UMaterialExpression::CreateCustomGraphNodeWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 292–292

```
292 Возвращает nullptr
```

<a id="sym-1374669"></a>

## UMaterialExpression::IsAllowedIn

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 301 · prototype

```
bool UMaterialExpression::IsAllowedIn(const UObject * MaterialOrFunction) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334612)

Комментарий исходника

```
Returns whether the creation of this expression is allowed in a given material or material function

@param MaterialOrFunction - The material or function for this expression to test against
@return True if this expression can be created in this material or function, false otherwise.
```

<a id="sym-1374670"></a>

## UMaterialExpression::GetTexturesForceMaterialRecompile

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 307 · function

```
void UMaterialExpression::GetTexturesForceMaterialRecompile(TArray<UTexture * > & Textures) const
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-1374671"></a>

## UMaterialExpression::GetReferencedTexture

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 315 · function

```
UObject * UMaterialExpression::GetReferencedTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 315–315

```
315 Возвращает nullptr
```

<a id="sym-1374672"></a>

## UMaterialExpression::GetReferencedTextures

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 318 · function

```
ReferencedTextureArray UMaterialExpression::GetReferencedTextures() const
```

AST · строки 318–318

```
318 Возвращает { GetReferencedTexture() }
```

<a id="sym-1374673"></a>

## UMaterialExpression::CanReferenceTexture

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 321 · function

```
bool UMaterialExpression::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 321–321

```
321 Возвращает false
```

<a id="sym-1374674"></a>

## UMaterialExpression::GetReferencedTextureCollection

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 323 · function

```
UTextureCollection * UMaterialExpression::GetReferencedTextureCollection() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 323–323

```
323 Возвращает nullptr
```

<a id="sym-1374675"></a>

## UMaterialExpression::CountInputs

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 328 · prototype

```
int32 UMaterialExpression::CountInputs() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334568)

Комментарий исходника

```
Counts the number of inputs this expression has. Default implementation has O(n) complexity.
```

<a id="sym-1374676"></a>

## UMaterialExpression::GetOutput

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 333 · function

```
FExpressionOutput * UMaterialExpression::GetOutput(int32 OutputIndex)
```

AST · строки 333–333

```
333 Возвращает Outputs.IsValidIndex(OutputIndex) ? &Outputs[OutputIndex] : nullptr
```

<a id="sym-1374677"></a>

## UMaterialExpression::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 339 · prototype

```
FExpressionInput * UMaterialExpression::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334569)

Комментарий исходника

```
Returns the input at index InputIndex if valid, nullptr otherwise.
Note: Implementations are required to return nullptr for invalid input indices.
```

<a id="sym-1374678"></a>

## UMaterialExpression::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 340 · function

```
const FExpressionInput * UMaterialExpression::GetInput(int32 InputIndex) const
```

AST · строки 340–340

```
340 Возвращает const_cast<UMaterialExpression*>(this)->GetInput(InputIndex)
```

<a id="sym-1374679"></a>

## UMaterialExpression::GetInputsView

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 343 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpression::GetInputsView()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334567)

<a id="sym-1374680"></a>

## UMaterialExpression::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 345 · prototype

```
FName UMaterialExpression::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334570)

<a id="sym-1374681"></a>

## UMaterialExpression::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 347 · prototype

```
bool UMaterialExpression::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334574)

<a id="sym-1374682"></a>

## UMaterialExpression::GetInputType

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 350 · prototype

```
uint32 UMaterialExpression::GetInputType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334575)

<a id="sym-1374683"></a>

## UMaterialExpression::GetOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 352 · prototype

```
TArray<FExpressionOutput> & UMaterialExpression::GetOutputs()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334566)

<a id="sym-1374684"></a>

## UMaterialExpression::GetOutputType

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 355 · prototype

```
uint32 UMaterialExpression::GetOutputType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334576)

<a id="sym-1374685"></a>

## UMaterialExpression::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 357 · function

```
EMaterialValueType UMaterialExpression::GetInputValueType(int32 InputIndex)
```

AST с фрагментами · строки 357–362

```
359 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return static_cast<EMaterialValueType>(GetInputType(InputIndex));
361 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1374686"></a>

## UMaterialExpression::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 364 · function

```
EMaterialValueType UMaterialExpression::GetOutputValueType(int32 OutputIndex)
```

AST с фрагментами · строки 364–369

```
366 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return static_cast<EMaterialValueType>(GetOutputType(OutputIndex));
368 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1374687"></a>

## UMaterialExpression::IsStaticExpression

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 371 · function

```
bool UMaterialExpression::IsStaticExpression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 371–371

```
371 Возвращает false
```

<a id="sym-1374688"></a>

## UMaterialExpression::CanUserDeleteExpression

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 372 · function

```
bool UMaterialExpression::CanUserDeleteExpression() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 372–372

```
372 Возвращает true
```

<a id="sym-1374689"></a>

## UMaterialExpression::GetInputPinProperty

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 375 · prototype

```
TArray<FProperty * > UMaterialExpression::GetInputPinProperty(int32 PinIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334555)

Комментарий исходника

```
Find the property that is associated with the input pin.
```

<a id="sym-1374690"></a>

## UMaterialExpression::GetInputPinSubCategory

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 376 · prototype

```
FName UMaterialExpression::GetInputPinSubCategory(int32 PinIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334556)

<a id="sym-1374691"></a>

## UMaterialExpression::GetInputPinSubCategoryObject

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 377 · prototype

```
UObject * UMaterialExpression::GetInputPinSubCategoryObject(int32 PinIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334557)

<a id="sym-1374692"></a>

## UMaterialExpression::PinDefaultValueChanged

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 378 · prototype

```
void UMaterialExpression::PinDefaultValueChanged(int32 PinIndex,const FString & DefaultValue)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334558)

<a id="sym-1374693"></a>

## UMaterialExpression::ForcePropertyValueChanged

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 379 · prototype

```
void UMaterialExpression::ForcePropertyValueChanged(FProperty * Property,bool bUpdatePreview=true)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334559)

<a id="sym-1374694"></a>

## UMaterialExpression::RefreshNode

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 380 · prototype

```
void UMaterialExpression::RefreshNode(bool bUpdatePreview=true)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334560)

<a id="sym-1374695"></a>

## UMaterialExpression::GetInputPinDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 381 · prototype

```
FString UMaterialExpression::GetInputPinDefaultValue(int32 PinIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334561)

<a id="sym-1374696"></a>

## UMaterialExpression::GetPropertyInputs

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 382 · prototype

```
TArray<FProperty * > UMaterialExpression::GetPropertyInputs() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334562)

<a id="sym-1374697"></a>

## UMaterialExpression::GetCreationDescription

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 384 · prototype

```
FText UMaterialExpression::GetCreationDescription() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334571)

<a id="sym-1374698"></a>

## UMaterialExpression::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 385 · prototype

```
FText UMaterialExpression::GetCreationName() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334572)

<a id="sym-1374699"></a>

## UMaterialExpression::GetWidth

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 392 · prototype

```
int32 UMaterialExpression::GetWidth() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334577)

Комментарий исходника

```
Get the width required by this expression (in the material editor).

@return	int32			The width in pixels.
```

<a id="sym-1374700"></a>

## UMaterialExpression::GetHeight

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 393 · prototype

```
int32 UMaterialExpression::GetHeight() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334578)

<a id="sym-1374701"></a>

## UMaterialExpression::UsesLeftGutter

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 394 · prototype

```
bool UMaterialExpression::UsesLeftGutter() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334579)

<a id="sym-1374702"></a>

## UMaterialExpression::UsesRightGutter

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 395 · prototype

```
bool UMaterialExpression::UsesRightGutter() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334580)

<a id="sym-1374703"></a>

## UMaterialExpression::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 402 · prototype

```
void UMaterialExpression::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334581)

Комментарий исходника

```
Returns the text to display on the material expression (in the material editor).

@return	FString		The text to display.
```

<a id="sym-1374704"></a>

## UMaterialExpression::GetDescription

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 404 · prototype

```
FString UMaterialExpression::GetDescription() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334582)

Комментарий исходника

```
Get a single line description of the material expression (used for lists)
```

<a id="sym-1374705"></a>

## UMaterialExpression::GetConnectorToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 406 · prototype

```
void UMaterialExpression::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334583)

Комментарий исходника

```
Get a tooltip for the specified connector.
```

<a id="sym-1374706"></a>

## UMaterialExpression::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 409 · prototype

```
void UMaterialExpression::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334573)

Комментарий исходника

```
Get a tooltip for the expression itself.
```

<a id="sym-1374707"></a>

## UMaterialExpression::GetLabelPadding

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 415 · function

```
int UMaterialExpression::GetLabelPadding()
```

AST · строки 415–415

```
415 Возвращает 0
```

<a id="sym-1374708"></a>

## UMaterialExpression::CompilerError

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 416 · prototype

```
int32 UMaterialExpression::CompilerError(class FMaterialCompiler * Compiler,const TCHAR * pcMessage)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334584)

<a id="sym-1374709"></a>

## UMaterialExpression::NeedsRealtimePreview

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 423 · function

```
bool UMaterialExpression::NeedsRealtimePreview()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 423–423

```
423 Возвращает false
```

<a id="sym-1374710"></a>

## UMaterialExpression::GetPreviewOverlayText

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 428 · function

```
FText UMaterialExpression::GetPreviewOverlayText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает FText()
```

<a id="sym-1374711"></a>

## UMaterialExpression::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 435 · prototype

```
bool UMaterialExpression::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334586)

Комментарий исходника

```
MatchesSearchQuery: Check this expression to see if it matches the search query
@param SearchQuery - User's search query (never blank)
@return true if the expression matches the search query
```

<a id="sym-1374712"></a>

## UMaterialExpression::DeepSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 444 · prototype

```
bool UMaterialExpression::DeepSearchQuery(const TCHAR * SearchQuery,TSharedPtr<FFindInMaterialResult> SearchResult)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334587)

Комментарий исходника

```
MatchesSearchQuery: Check this expression and, if applicable, it's subobjects,to see if it matches the search query.
Also provides an FFindInMaterialResult object to return additional data for the result. 
@param SearchQuery - User's search query (never blank)
@param SearchResult - Result data
@return true if the expression matches the search query
```

<a id="sym-1374713"></a>

## UMaterialExpression::CopyMaterialExpressions

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 450 · prototype

```
void UMaterialExpression::CopyMaterialExpressions(const TArray<class UMaterialExpression * > & SrcExpressions,const TArray<class UMaterialExpressionComment * > & SrcExpressionComments,class UMaterial * Material,class UMaterialFunction * Function,TArray<class UMaterialExpression * > & OutNewExpressions,TArray<class UMaterialExpression * > & OutNewComments)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334549)

Комментарий исходника

```
Copy the SrcExpressions into the specified material, preserving internal references.
New material expressions are created within the specified material.
```

<a id="sym-1374714"></a>

## UMaterialExpression::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 456 · function

```
bool UMaterialExpression::IsResultMaterialAttributes(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 456–456

```
456 Возвращает false
```

<a id="sym-1374715"></a>

## UMaterialExpression::IsResultSubstrateMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 461 · function

```
bool UMaterialExpression::IsResultSubstrateMaterial(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 461–461

```
461 Возвращает false
```

<a id="sym-1374716"></a>

## UMaterialExpression::GetCompositeOutput

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 466 · prototype

```
EMaterialValueType UMaterialExpression::GetCompositeOutput(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334550)

Комментарий исходника

```
Returns specific EMaterialValueType when the result is MaterialAttributes or Substrate Material, MCT_Unknown otherwise
```

<a id="sym-1374717"></a>

## UMaterialExpression::GatherSubstrateMaterialInfo

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 471 · function

```
void UMaterialExpression::GatherSubstrateMaterialInfo(FSubstrateMaterialInfo & SubstrateMaterialInfo,int32 OutputIndex)
```

AST · строки 471–471

```
471 Пустое тело функции.
```

<a id="sym-1374718"></a>

## UMaterialExpression::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 474 · prototype

```
FSubstrateOperator * UMaterialExpression::SubstrateGenerateMaterialTopologyTree(class FMaterialCompiler * Compiler,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334610)

<a id="sym-1374719"></a>

## UMaterialExpression::SubstrateGenerateMaterialTopologyTree

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 481 · prototype

```
FSubstrateOperator * UMaterialExpression::SubstrateGenerateMaterialTopologyTree(struct FSubstrateTranslatorDataInterface & SubstrateTranslatorData,class UMaterialExpression * Parent,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334611)

Комментарий исходника

```
A Substrate material is a tree with FrontMaterial being its root and BSDF being leaves, with operators in the middle.
This recursively parse nodes outputing Substrate material in order to gather the maximum distance to any leaves.
This is used to drive the bottom up order processing of those nodes.
```

<a id="sym-1374720"></a>

## UMaterialExpression::CanIgnoreOutputIndex

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 486 · function

```
bool UMaterialExpression::CanIgnoreOutputIndex()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 486–486

```
486 Возвращает false
```

<a id="sym-1374721"></a>

## UMaterialExpression::ConnectToPreviewMaterial

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 491 · prototype

```
void UMaterialExpression::ConnectToPreviewMaterial(UMaterial * InMaterial,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334593)

Комментарий исходника

```
Connects the specified output to the passed material for previewing.
```

<a id="sym-1374722"></a>

## UMaterialExpression::IsExpressionConnected

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 498 · prototype

```
bool UMaterialExpression::IsExpressionConnected(FExpressionInput * Input,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334588)

Комментарий исходника

```
Check if input exppresion is directly connected to the material.
```

<a id="sym-1374723"></a>

## UMaterialExpression::ConnectExpression

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 503 · prototype

```
void UMaterialExpression::ConnectExpression(FExpressionInput * Input,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334589)

Комментарий исходника

```
Connects the specified input expression to the specified output of this expression.
```

<a id="sym-1374724"></a>

## UMaterialExpression::UpdateParameterGuid

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 511 · prototype

```
void UMaterialExpression::UpdateParameterGuid(bool bForceGeneration,bool bAllowMarkingPackageDirty)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334591)

Комментарий исходника

```
Generates a GUID for the parameter expression if one doesn't already exist and we are one.

@param bForceGeneration	Whether we should generate a GUID even if it is already valid.
```

<a id="sym-1374725"></a>

## UMaterialExpression::GetParameterExpressionId

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 514 · function

```
FGuid & UMaterialExpression::GetParameterExpressionId()
```

Границы Ctags · строки 514–519

```
516 Вызывает checkf(!bIsParameterExpression, TEXT("Expressions with bIsParameterExpression==true must implement their own GetParameterExpressionId!"))
517 Объявляет — static FGuid Dummy;
518 Возвращает Dummy
```

<a id="sym-1374726"></a>

## UMaterialExpression::UpdateMaterialExpressionGuid

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 526 · prototype

```
void UMaterialExpression::UpdateMaterialExpressionGuid(bool bForceGeneration,bool bAllowMarkingPackageDirty)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334590)

Комментарий исходника

```
Generates a GUID for this expression if one doesn't already exist.

@param bForceGeneration	Whether we should generate a GUID even if it is already valid.
```

<a id="sym-1374727"></a>

## UMaterialExpression::GetMaterialExpressionId

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 529 · function

```
FGuid & UMaterialExpression::GetMaterialExpressionId()
```

Границы Ctags · строки 529–537

```
531 Ветка препроцессора — #if WITH_EDITORONLY_DATA
532   Возвращает MaterialExpressionGuid
533   Ветка препроцессора — #else
534     Объявляет — static FGuid Dummy;
535     Возвращает Dummy
```

<a id="sym-1374728"></a>

## UMaterialExpression::ValidateState

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 540 · prototype

```
void UMaterialExpression::ValidateState()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334594)

Комментарий исходника

```
Asserts if the expression is not contained by its Material or Function's expressions array.
```

<a id="sym-1374729"></a>

## UMaterialExpression::ShouldShowPreview

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 545 · prototype

```
bool UMaterialExpression::ShouldShowPreview() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334595)

Комментарий исходника

```
Returns whether or not this expression should show the preview widget
```

<a id="sym-1374730"></a>

## UMaterialExpression::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 548 · function

```
FText UMaterialExpression::GetKeywords() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает FText::GetEmpty()
```

<a id="sym-1374731"></a>

## UMaterialExpression::GetAllInputExpressions

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 558 · prototype

```
bool UMaterialExpression::GetAllInputExpressions(TArray<UMaterialExpression * > & InputExpressions)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334596)

Комментарий исходника

```
Recursively gets a list of all expressions that are connected to this
Checks for repeats so that it can't end up in an infinite loop

@param InputExpressions Array to contain/pass on expressions

@return Whether a repeat was found while getting expressions
```

<a id="sym-1374732"></a>

## UMaterialExpression::CanRenameNode

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 563 · prototype

```
bool UMaterialExpression::CanRenameNode() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334597)

Комментарий исходника

```
Can this node be renamed?
```

<a id="sym-1374733"></a>

## UMaterialExpression::GetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 569 · prototype

```
FString UMaterialExpression::GetEditableName() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334598)

Комментарий исходника

```
Returns the current 'name' of the node (typically a parameter name).
Only valid to call on a node that previously returned CanRenameNode() = true.
```

<a id="sym-1374734"></a>

## UMaterialExpression::SetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 575 · prototype

```
void UMaterialExpression::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334599)

Комментарий исходника

```
Sets the current 'name' of the node (typically a parameter name)
Only valid to call on a node that previously returned CanRenameNode() = true.
```

<a id="sym-1374735"></a>

## UMaterialExpression::HasAParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 580 · function

```
bool UMaterialExpression::HasAParameterName() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 580–580

```
580 Возвращает false
```

<a id="sym-1374736"></a>

## UMaterialExpression::ValidateParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 581 · prototype

```
void UMaterialExpression::ValidateParameterName(const bool bAllowDuplicateName=true)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334601)

<a id="sym-1374737"></a>

## UMaterialExpression::HasClassAndNameCollision

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 582 · prototype

```
bool UMaterialExpression::HasClassAndNameCollision(UMaterialExpression * OtherExpression) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334602)

<a id="sym-1374738"></a>

## UMaterialExpression::GetParameterType

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 584 · prototype

```
EMaterialParameterType UMaterialExpression::GetParameterType() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334600)

<a id="sym-1374739"></a>

## UMaterialExpression::GetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 586 · function

```
FName UMaterialExpression::GetParameterName() const
```

AST · строки 586–586

```
586 Возвращает NAME_None
```

<a id="sym-1374740"></a>

## UMaterialExpression::SetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 587 · function

```
void UMaterialExpression::SetParameterName(const FName & Name)
```

AST · строки 587–587

```
587 Пустое тело функции.
```

<a id="sym-1374741"></a>

## UMaterialExpression::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 588 · function

```
bool UMaterialExpression::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 588–588

```
588 Возвращает false
```

<a id="sym-1374742"></a>

## UMaterialExpression::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 589 · function

```
bool UMaterialExpression::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags=EMaterialExpressionSetParameterValueFlags::None)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 589–589

```
589 Возвращает false
```

<a id="sym-1374743"></a>

## UMaterialExpression::GetLandscapeLayerNames

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 591 · function

```
void UMaterialExpression::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

AST · строки 591–591

```
591 Пустое тело функции.
```

<a id="sym-1374744"></a>

## UMaterialExpression::GetIncludeFilePaths

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 592 · function

```
void UMaterialExpression::GetIncludeFilePaths(TSet<FString> & OutIncludeFilePaths) const
```

AST · строки 592–592

```
592 Пустое тело функции.
```

<a id="sym-1374745"></a>

## UMaterialExpression::PostCopyNode

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 598 · function

```
void UMaterialExpression::PostCopyNode(const TArray<UMaterialExpression * > & CopiedExpressions)
```

AST · строки 598–598

```
598 Пустое тело функции.
```

<a id="sym-1374746"></a>

## UMaterialExpression::HasConnectedOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 600 · prototype

```
bool UMaterialExpression::HasConnectedOutputs() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334603)

<a id="sym-1374747"></a>

## UMaterialExpression::ContainsInputLoop

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 603 · prototype

```
bool UMaterialExpression::ContainsInputLoop(const bool bStopOnFunctionCall=true)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334606)

Комментарий исходника

```
Checks whether any inputs to this expression create a loop
```

<a id="sym-1374748"></a>

## UMaterialExpression::ContainsInputLoop

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 606 · prototype

```
bool UMaterialExpression::ContainsInputLoop(TSet<UMaterialExpression * > & VisitedExpressions,const bool bStopOnFunctionCall=true)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334607)

Комментарий исходника

```
This overload accepts the set of visited expressions to avoid visiting them again when checking at once whether multiple expressions contain a loop.
```

<a id="sym-1374749"></a>

## UMaterialExpression::CanDeletePin

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 614 · function

```
bool UMaterialExpression::CanDeletePin(EEdGraphPinDirection PinDirection,int32 PinIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 614–614

```
614 Возвращает false
```

<a id="sym-1374750"></a>

## UMaterialExpression::DeletePin

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 621 · function

```
void UMaterialExpression::DeletePin(EEdGraphPinDirection PinDirection,int32 PinIndex)
```

AST · строки 621–621

```
621 Пустое тело функции.
```

<a id="sym-1374751"></a>

## UMaterialExpression::RegisterAdditionalMenuActions

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 628 · function

```
void UMaterialExpression::RegisterAdditionalMenuActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FText & CategoryName)
```

AST · строки 628–628

```
628 Пустое тело функции.
```

<a id="sym-1374752"></a>

## UMaterialExpression::ContainsInputLoopInternal

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 648 · prototype

```
bool UMaterialExpression::ContainsInputLoopInternal(const FContainsInputLoopInternalExpressionStack & ExpressionStack,TSet<UMaterialExpression * > & VisitedExpressions,const bool bStopOnFunctionCall)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334608)

Комментарий исходника

```
Checks whether any inputs to this expression create a loop by recursively
calling itself and keeping a list of inputs as expression keys.

@param ExpressionStack    Stack of expressions that have been checked already
@param VisitedExpressions List of all expression keys that have been visited
```

<a id="sym-1374753"></a>

## FExpressionInputIterator::FExpressionInputIterator

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 695 · function

```
FExpressionInputIterator::FExpressionInputIterator(UMaterialExpression * InExpression)
```

AST · строки 695–700

```
696 Инициализирует — : Expression{ InExpression } , Input{ InExpression->GetInput(0) } , Index{ 0 }
699 Пустое тело функции.
```

<a id="sym-1374754"></a>

## FExpressionInputIterator::operator bool

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 702 · function

```
FExpressionInputIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Input и правого операнда nullptr.

Границы Ctags · строки 702–705

```
704 Возвращает Input != nullptr
```

<a id="sym-1374755"></a>

## FExpressionInputIterator::operator ++

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 707 · function

```
FExpressionInputIterator & FExpressionInputIterator::operator ++()
```

Границы Ctags · строки 707–712

```
709 Обновляет Index операцией += с 1
710 Записывает в Input значение Expression->GetInput(Index)
711 Возвращает *this
```

<a id="sym-1374756"></a>

## FExpressionInputIterator::operator ->

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 714 · function

```
FExpressionInput * FExpressionInputIterator::operator ->()
```

AST · строки 714–717

```
716 Возвращает Input
```

<a id="sym-1374757"></a>

## FExpressionOutputIterator::FExpressionOutputIterator

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 748 · function

```
FExpressionOutputIterator::FExpressionOutputIterator(UMaterialExpression * InExpression)
```

AST · строки 748–753

```
749 Инициализирует — : Expression{ InExpression } , Output{ InExpression->GetOutput(0) } , Index{ 0 }
752 Пустое тело функции.
```

<a id="sym-1374758"></a>

## FExpressionOutputIterator::operator bool

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 755 · function

```
FExpressionOutputIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Output и правого операнда nullptr.

Границы Ctags · строки 755–758

```
757 Возвращает Output != nullptr
```

<a id="sym-1374759"></a>

## FExpressionOutputIterator::operator ++

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 760 · function

```
FExpressionOutputIterator & FExpressionOutputIterator::operator ++()
```

Границы Ctags · строки 760–765

```
762 Обновляет Index операцией += с 1
763 Записывает в Output значение Expression->GetOutput(Index)
764 Возвращает *this
```

<a id="sym-1374760"></a>

## FExpressionOutputIterator::operator ->

Source/Runtime/Engine/Public/Materials/MaterialExpression.h, строка 767 · function

```
FExpressionOutput * FExpressionOutputIterator::operator ->()
```

AST · строки 767–770

```
769 Возвращает Output
```

<a id="sym-1374761"></a>

## UMaterialExpressionAbs::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbs.h, строка 30 · prototype

```
void UMaterialExpressionAbs::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336085)

<a id="sym-1374762"></a>

## UMaterialExpressionAbs::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbs.h, строка 31 · prototype

```
int32 UMaterialExpressionAbs::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335218)

<a id="sym-1374763"></a>

## UMaterialExpressionAbs::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbs.h, строка 32 · prototype

```
void UMaterialExpressionAbs::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335219)

<a id="sym-1374764"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbsorptionMediumMaterialOutput.h, строка 23 · prototype

```
void UMaterialExpressionAbsorptionMediumMaterialOutput::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336331)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1374765"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbsorptionMediumMaterialOutput.h, строка 24 · prototype

```
int32 UMaterialExpressionAbsorptionMediumMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335904)

<a id="sym-1374766"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbsorptionMediumMaterialOutput.h, строка 25 · prototype

```
void UMaterialExpressionAbsorptionMediumMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335905)

<a id="sym-1374767"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::GetNumOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbsorptionMediumMaterialOutput.h, строка 30 · prototype

```
int32 UMaterialExpressionAbsorptionMediumMaterialOutput::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335906)

Комментарий исходника

```
~ Begin UMaterialExpressionCustomOutput Interface
```

<a id="sym-1374768"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbsorptionMediumMaterialOutput.h, строка 31 · prototype

```
FString UMaterialExpressionAbsorptionMediumMaterialOutput::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335907)

<a id="sym-1374769"></a>

## UMaterialExpressionAbsorptionMediumMaterialOutput::GetDisplayName

Source/Runtime/Engine/Public/Materials/MaterialExpressionAbsorptionMediumMaterialOutput.h, строка 32 · prototype

```
FString UMaterialExpressionAbsorptionMediumMaterialOutput::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335908)

<a id="sym-1374770"></a>

## UMaterialExpressionActorPositionWS::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionActorPositionWS.h, строка 23 · prototype

```
void UMaterialExpressionActorPositionWS::Build(MIR::FEmitter & Em)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336246)

<a id="sym-1374771"></a>

## UMaterialExpressionActorPositionWS::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionActorPositionWS.h, строка 24 · prototype

```
int32 UMaterialExpressionActorPositionWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335314)

<a id="sym-1374772"></a>

## UMaterialExpressionActorPositionWS::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionActorPositionWS.h, строка 25 · prototype

```
void UMaterialExpressionActorPositionWS::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335315)

<a id="sym-1374773"></a>

## UMaterialExpressionAdd::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionAdd.h, строка 35 · prototype

```
void UMaterialExpressionAdd::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336119)

<a id="sym-1374774"></a>

## UMaterialExpressionAdd::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionAdd.h, строка 36 · prototype

```
int32 UMaterialExpressionAdd::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334748)

<a id="sym-1374775"></a>

## UMaterialExpressionAdd::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAdd.h, строка 37 · prototype

```
void UMaterialExpressionAdd::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334749)

<a id="sym-1374776"></a>

## UMaterialExpressionAdd::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionAdd.h, строка 38 · function

```
FText UMaterialExpressionAdd::GetKeywords() const
```

AST · строки 38–38

```
38 Возвращает FText::FromString(TEXT("+"))
```

<a id="sym-1374777"></a>

## UMaterialExpressionAdd::GetCreationName

Source/Runtime/Engine/Public/Materials/MaterialExpressionAdd.h, строка 39 · function

```
FText UMaterialExpressionAdd::GetCreationName() const
```

AST · строки 39–39

```
39 Возвращает FText::FromString(TEXT("Add"))
```

<a id="sym-1374778"></a>

## UMaterialExpressionAggregate::UMaterialExpressionAggregate

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 52 · prototype

```
UMaterialExpressionAggregate::UMaterialExpressionAggregate(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336013)

<a id="sym-1374779"></a>

## UMaterialExpressionAggregate::GetAggregate

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 56 · prototype

```
const UMaterialAggregate * UMaterialExpressionAggregate::GetAggregate() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336014)

Комментарий исходника

```
Returns the aggregate currently bound to this expression.
```

<a id="sym-1374780"></a>

## UMaterialExpressionAggregate::GetAggregateAttribute

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 59 · prototype

```
const FMaterialAggregateAttribute * UMaterialExpressionAggregate::GetAggregateAttribute(int32 Index) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336015)

Комментарий исходника

```
Returns the attribute with given index of the aggregate currently bound to this expression.
```

<a id="sym-1374781"></a>

## UMaterialExpressionAggregate::GetPossibleAttributeNames

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 63 · prototype

```
TArray<FString> UMaterialExpressionAggregate::GetPossibleAttributeNames() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336017)

Комментарий исходника

```
Utility function to list the attribute names in the attribute selection combobox.
```

<a id="sym-1374782"></a>

## UMaterialExpressionAggregate::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 66 · prototype

```
void UMaterialExpressionAggregate::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336018)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1374783"></a>

## UMaterialExpressionAggregate::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 67 · prototype

```
FExpressionInput * UMaterialExpressionAggregate::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336019)

<a id="sym-1374784"></a>

## UMaterialExpressionAggregate::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 68 · prototype

```
FName UMaterialExpressionAggregate::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336020)

<a id="sym-1374785"></a>

## UMaterialExpressionAggregate::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 69 · prototype

```
EMaterialValueType UMaterialExpressionAggregate::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336022)

<a id="sym-1374786"></a>

## UMaterialExpressionAggregate::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 70 · prototype

```
EMaterialValueType UMaterialExpressionAggregate::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336023)

<a id="sym-1374787"></a>

## UMaterialExpressionAggregate::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 71 · prototype

```
bool UMaterialExpressionAggregate::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336024)

<a id="sym-1374788"></a>

## UMaterialExpressionAggregate::PreEditChange

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 72 · prototype

```
void UMaterialExpressionAggregate::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336025)

<a id="sym-1374789"></a>

## UMaterialExpressionAggregate::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 73 · prototype

```
void UMaterialExpressionAggregate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336027)

<a id="sym-1374790"></a>

## UMaterialExpressionAggregate::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionAggregate.h, строка 74 · prototype

```
void UMaterialExpressionAggregate::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336263)

<a id="sym-1374791"></a>

## UMaterialExpressionAntialiasedTextureMask::TextureIsValid

Source/Runtime/Engine/Public/Materials/MaterialExpressionAntialiasedTextureMask.h, строка 36 · prototype

```
bool UMaterialExpressionAntialiasedTextureMask::TextureIsValid(UTexture * InTexture,FString & OutMessage)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335730)

Комментарий исходника

```
~ Begin UMaterialExpressionTextureSampleParameter Interface
```

<a id="sym-1374792"></a>

## UMaterialExpressionAntialiasedTextureMask::SetDefaultTexture

Source/Runtime/Engine/Public/Materials/MaterialExpressionAntialiasedTextureMask.h, строка 37 · prototype

```
void UMaterialExpressionAntialiasedTextureMask::SetDefaultTexture()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335731)

<a id="sym-1374793"></a>

## UMaterialExpressionAntialiasedTextureMask::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionAntialiasedTextureMask.h, строка 41 · prototype

```
void UMaterialExpressionAntialiasedTextureMask::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336168)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1374794"></a>

## UMaterialExpressionAntialiasedTextureMask::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionAntialiasedTextureMask.h, строка 42 · prototype

```
int32 UMaterialExpressionAntialiasedTextureMask::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335728)

<a id="sym-1374795"></a>

## UMaterialExpressionAntialiasedTextureMask::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAntialiasedTextureMask.h, строка 43 · prototype

```
void UMaterialExpressionAntialiasedTextureMask::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335729)

<a id="sym-1374796"></a>

## UMaterialExpressionAppendVector::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionAppendVector.h, строка 28 · prototype

```
void UMaterialExpressionAppendVector::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336084)

<a id="sym-1374797"></a>

## UMaterialExpressionAppendVector::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionAppendVector.h, строка 29 · prototype

```
int32 UMaterialExpressionAppendVector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334863)

<a id="sym-1374798"></a>

## UMaterialExpressionAppendVector::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAppendVector.h, строка 30 · prototype

```
void UMaterialExpressionAppendVector::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334864)

<a id="sym-1374799"></a>

## UMaterialExpressionArccosine::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosine.h, строка 23 · prototype

```
void UMaterialExpressionArccosine::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336098)

<a id="sym-1374800"></a>

## UMaterialExpressionArccosine::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosine.h, строка 24 · prototype

```
int32 UMaterialExpressionArccosine::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334842)

<a id="sym-1374801"></a>

## UMaterialExpressionArccosine::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosine.h, строка 25 · prototype

```
void UMaterialExpressionArccosine::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334843)

<a id="sym-1374802"></a>

## UMaterialExpressionArccosine::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosine.h, строка 26 · prototype

```
void UMaterialExpressionArccosine::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334844)

<a id="sym-1374803"></a>

## UMaterialExpressionArccosine::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosine.h, строка 27 · function

```
FText UMaterialExpressionArccosine::GetKeywords() const
```

AST · строки 27–27

```
27 Возвращает FText::FromString(TEXT("acos"))
```

<a id="sym-1374804"></a>

## UMaterialExpressionArccosineFast::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosineFast.h, строка 23 · prototype

```
void UMaterialExpressionArccosineFast::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336101)

<a id="sym-1374805"></a>

## UMaterialExpressionArccosineFast::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosineFast.h, строка 24 · prototype

```
int32 UMaterialExpressionArccosineFast::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334845)

<a id="sym-1374806"></a>

## UMaterialExpressionArccosineFast::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosineFast.h, строка 25 · prototype

```
void UMaterialExpressionArccosineFast::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334846)

<a id="sym-1374807"></a>

## UMaterialExpressionArccosineFast::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosineFast.h, строка 26 · prototype

```
void UMaterialExpressionArccosineFast::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334847)

<a id="sym-1374808"></a>

## UMaterialExpressionArccosineFast::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionArccosineFast.h, строка 27 · function

```
FText UMaterialExpressionArccosineFast::GetKeywords() const
```

AST · строки 27–27

```
27 Возвращает FText::FromString(TEXT("acosfast"))
```

<a id="sym-1374809"></a>

## UMaterialExpressionArcsine::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsine.h, строка 23 · prototype

```
void UMaterialExpressionArcsine::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336099)

<a id="sym-1374810"></a>

## UMaterialExpressionArcsine::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsine.h, строка 24 · prototype

```
int32 UMaterialExpressionArcsine::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334836)

<a id="sym-1374811"></a>

## UMaterialExpressionArcsine::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsine.h, строка 25 · prototype

```
void UMaterialExpressionArcsine::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334837)

<a id="sym-1374812"></a>

## UMaterialExpressionArcsine::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsine.h, строка 26 · prototype

```
void UMaterialExpressionArcsine::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334838)

<a id="sym-1374813"></a>

## UMaterialExpressionArcsine::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsine.h, строка 27 · function

```
FText UMaterialExpressionArcsine::GetKeywords() const
```

AST · строки 27–27

```
27 Возвращает FText::FromString(TEXT("asin"))
```

<a id="sym-1374814"></a>

## UMaterialExpressionArcsineFast::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsineFast.h, строка 23 · prototype

```
void UMaterialExpressionArcsineFast::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336102)

<a id="sym-1374815"></a>

## UMaterialExpressionArcsineFast::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsineFast.h, строка 24 · prototype

```
int32 UMaterialExpressionArcsineFast::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334839)

<a id="sym-1374816"></a>

## UMaterialExpressionArcsineFast::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsineFast.h, строка 25 · prototype

```
void UMaterialExpressionArcsineFast::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334840)

<a id="sym-1374817"></a>

## UMaterialExpressionArcsineFast::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsineFast.h, строка 26 · prototype

```
void UMaterialExpressionArcsineFast::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334841)

<a id="sym-1374818"></a>

## UMaterialExpressionArcsineFast::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionArcsineFast.h, строка 27 · function

```
FText UMaterialExpressionArcsineFast::GetKeywords() const
```

AST · строки 27–27

```
27 Возвращает FText::FromString(TEXT("asinfast"))
```

<a id="sym-1374819"></a>

## UMaterialExpressionArctangent::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent.h, строка 23 · prototype

```
void UMaterialExpressionArctangent::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336100)

<a id="sym-1374820"></a>

## UMaterialExpressionArctangent::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent.h, строка 24 · prototype

```
int32 UMaterialExpressionArctangent::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334848)

<a id="sym-1374821"></a>

## UMaterialExpressionArctangent::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent.h, строка 25 · prototype

```
void UMaterialExpressionArctangent::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334849)

<a id="sym-1374822"></a>

## UMaterialExpressionArctangent::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent.h, строка 26 · prototype

```
void UMaterialExpressionArctangent::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334850)

<a id="sym-1374823"></a>

## UMaterialExpressionArctangent::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent.h, строка 27 · function

```
FText UMaterialExpressionArctangent::GetKeywords() const
```

AST · строки 27–27

```
27 Возвращает FText::FromString(TEXT("atan"))
```

<a id="sym-1374824"></a>

## UMaterialExpressionArctangent2::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2.h, строка 26 · prototype

```
void UMaterialExpressionArctangent2::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336129)

<a id="sym-1374825"></a>

## UMaterialExpressionArctangent2::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2.h, строка 27 · prototype

```
int32 UMaterialExpressionArctangent2::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334854)

<a id="sym-1374826"></a>

## UMaterialExpressionArctangent2::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2.h, строка 28 · prototype

```
void UMaterialExpressionArctangent2::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334855)

<a id="sym-1374827"></a>

## UMaterialExpressionArctangent2::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2.h, строка 29 · prototype

```
void UMaterialExpressionArctangent2::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334856)

<a id="sym-1374828"></a>

## UMaterialExpressionArctangent2::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2.h, строка 30 · function

```
FText UMaterialExpressionArctangent2::GetKeywords() const
```

AST · строки 30–30

```
30 Возвращает FText::FromString(TEXT("atan2"))
```

<a id="sym-1374829"></a>

## UMaterialExpressionArctangent2Fast::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2Fast.h, строка 26 · prototype

```
void UMaterialExpressionArctangent2Fast::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336130)

<a id="sym-1374830"></a>

## UMaterialExpressionArctangent2Fast::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2Fast.h, строка 27 · prototype

```
int32 UMaterialExpressionArctangent2Fast::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334857)

<a id="sym-1374831"></a>

## UMaterialExpressionArctangent2Fast::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2Fast.h, строка 28 · prototype

```
void UMaterialExpressionArctangent2Fast::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334858)

<a id="sym-1374832"></a>

## UMaterialExpressionArctangent2Fast::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2Fast.h, строка 29 · prototype

```
void UMaterialExpressionArctangent2Fast::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334859)

<a id="sym-1374833"></a>

## UMaterialExpressionArctangent2Fast::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangent2Fast.h, строка 30 · function

```
FText UMaterialExpressionArctangent2Fast::GetKeywords() const
```

AST · строки 30–30

```
30 Возвращает FText::FromString(TEXT("atan2fast"))
```

<a id="sym-1374834"></a>

## UMaterialExpressionArctangentFast::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangentFast.h, строка 23 · prototype

```
void UMaterialExpressionArctangentFast::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336103)

<a id="sym-1374835"></a>

## UMaterialExpressionArctangentFast::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangentFast.h, строка 24 · prototype

```
int32 UMaterialExpressionArctangentFast::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334851)

<a id="sym-1374836"></a>

## UMaterialExpressionArctangentFast::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangentFast.h, строка 25 · prototype

```
void UMaterialExpressionArctangentFast::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334852)

<a id="sym-1374837"></a>

## UMaterialExpressionArctangentFast::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangentFast.h, строка 26 · prototype

```
void UMaterialExpressionArctangentFast::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334853)

<a id="sym-1374838"></a>

## UMaterialExpressionArctangentFast::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionArctangentFast.h, строка 27 · function

```
FText UMaterialExpressionArctangentFast::GetKeywords() const
```

AST · строки 27–27

```
27 Возвращает FText::FromString(TEXT("atanfast"))
```

<a id="sym-1374839"></a>

## UMaterialExpressionAtmosphericFogColor::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionAtmosphericFogColor.h, строка 26 · prototype

```
void UMaterialExpressionAtmosphericFogColor::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336269)

<a id="sym-1374840"></a>

## UMaterialExpressionAtmosphericFogColor::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionAtmosphericFogColor.h, строка 27 · prototype

```
FName UMaterialExpressionAtmosphericFogColor::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335773)

<a id="sym-1374841"></a>

## UMaterialExpressionAtmosphericFogColor::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionAtmosphericFogColor.h, строка 28 · prototype

```
void UMaterialExpressionAtmosphericFogColor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335774)

<a id="sym-1374842"></a>

## UMaterialExpressionAtmosphericFogColor::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionAtmosphericFogColor.h, строка 29 · prototype

```
int32 UMaterialExpressionAtmosphericFogColor::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335775)

<a id="sym-1374843"></a>

## UMaterialExpressionAtmosphericFogColor::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAtmosphericFogColor.h, строка 30 · prototype

```
void UMaterialExpressionAtmosphericFogColor::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335776)

<a id="sym-1374844"></a>

## UMaterialExpressionAtmosphericLightColor::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAtmosphericLightColor.h, строка 20 · prototype

```
void UMaterialExpressionAtmosphericLightColor::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335806)

<a id="sym-1374845"></a>

## UMaterialExpressionAtmosphericLightVector::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionAtmosphericLightVector.h, строка 20 · prototype

```
void UMaterialExpressionAtmosphericLightVector::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335805)

<a id="sym-1374846"></a>

## UMaterialExpressionBentNormalCustomOutput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionBentNormalCustomOutput.h, строка 22 · prototype

```
void UMaterialExpressionBentNormalCustomOutput::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336321)

<a id="sym-1374847"></a>

## UMaterialExpressionBentNormalCustomOutput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionBentNormalCustomOutput.h, строка 23 · prototype

```
int32 UMaterialExpressionBentNormalCustomOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335795)

<a id="sym-1374848"></a>

## UMaterialExpressionBentNormalCustomOutput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionBentNormalCustomOutput.h, строка 24 · prototype

```
void UMaterialExpressionBentNormalCustomOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335796)

<a id="sym-1374849"></a>

## UMaterialExpressionBentNormalCustomOutput::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionBentNormalCustomOutput.h, строка 25 · function

```
EMaterialValueType UMaterialExpressionBentNormalCustomOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 25–25

```
25 Возвращает MCT_Float3
```

<a id="sym-1374850"></a>

## UMaterialExpressionBentNormalCustomOutput::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionBentNormalCustomOutput.h, строка 26 · prototype

```
FExpressionInput * UMaterialExpressionBentNormalCustomOutput::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335797)

<a id="sym-1374851"></a>

## UMaterialExpressionBentNormalCustomOutput::GetNumOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionBentNormalCustomOutput.h, строка 28 · function

```
int32 UMaterialExpressionBentNormalCustomOutput::GetNumOutputs() const
```

AST · строки 28–28

```
28 Возвращает 1
```

<a id="sym-1374852"></a>

## UMaterialExpressionBentNormalCustomOutput::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionBentNormalCustomOutput.h, строка 29 · function

```
FString UMaterialExpressionBentNormalCustomOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "GetBentNormal". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("GetBentNormal")
```

<a id="sym-1374853"></a>

## UMaterialExpressionBentNormalCustomOutput::GetDisplayName

Source/Runtime/Engine/Public/Materials/MaterialExpressionBentNormalCustomOutput.h, строка 30 · function

```
FString UMaterialExpressionBentNormalCustomOutput::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "BentNormal". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("BentNormal")
```

<a id="sym-1374854"></a>

## UMaterialExpressionBindlessSwitch::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionBindlessSwitch.h, строка 23 · prototype

```
void UMaterialExpressionBindlessSwitch::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336352)

<a id="sym-1374855"></a>

## UMaterialExpressionBindlessSwitch::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionBindlessSwitch.h, строка 24 · prototype

```
int32 UMaterialExpressionBindlessSwitch::Compile(FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335070)

<a id="sym-1374856"></a>

## UMaterialExpressionBindlessSwitch::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionBindlessSwitch.h, строка 25 · prototype

```
void UMaterialExpressionBindlessSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335071)

<a id="sym-1374857"></a>

## UMaterialExpressionBindlessSwitch::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionBindlessSwitch.h, строка 26 · prototype

```
bool UMaterialExpressionBindlessSwitch::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335072)

<a id="sym-1374858"></a>

## UMaterialExpressionBindlessSwitch::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionBindlessSwitch.h, строка 27 · prototype

```
bool UMaterialExpressionBindlessSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335073)

<a id="sym-1374859"></a>

## UMaterialExpressionBindlessSwitch::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionBindlessSwitch.h, строка 28 · prototype

```
void UMaterialExpressionBindlessSwitch::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335074)

<a id="sym-1374860"></a>

## UMaterialExpressionBlackBody::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlackBody.h, строка 25 · prototype

```
void UMaterialExpressionBlackBody::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336270)

<a id="sym-1374861"></a>

## UMaterialExpressionBlackBody::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlackBody.h, строка 26 · prototype

```
int32 UMaterialExpressionBlackBody::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335677)

<a id="sym-1374862"></a>

## UMaterialExpressionBlackBody::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlackBody.h, строка 27 · prototype

```
void UMaterialExpressionBlackBody::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335678)

<a id="sym-1374863"></a>

## UMaterialExpressionBlend::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlend.h, строка 42 · prototype

```
void UMaterialExpressionBlend::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336028)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1374864"></a>

## UMaterialExpressionBlend::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlend.h, строка 43 · prototype

```
EMaterialValueType UMaterialExpressionBlend::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336029)

<a id="sym-1374865"></a>

## UMaterialExpressionBlend::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlend.h, строка 44 · prototype

```
EMaterialValueType UMaterialExpressionBlend::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336030)

<a id="sym-1374866"></a>

## UMaterialExpressionBlend::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlend.h, строка 45 · prototype

```
void UMaterialExpressionBlend::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336264)

<a id="sym-1374867"></a>

## UMaterialExpressionBlendMaterialAttributes::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlendMaterialAttributes.h, строка 57 · prototype

```
void UMaterialExpressionBlendMaterialAttributes::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336262)

<a id="sym-1374868"></a>

## UMaterialExpressionBlendMaterialAttributes::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlendMaterialAttributes.h, строка 58 · prototype

```
FExpressionInput * UMaterialExpressionBlendMaterialAttributes::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334911)

<a id="sym-1374869"></a>

## UMaterialExpressionBlendMaterialAttributes::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlendMaterialAttributes.h, строка 59 · prototype

```
int32 UMaterialExpressionBlendMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334913)

<a id="sym-1374870"></a>

## UMaterialExpressionBlendMaterialAttributes::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlendMaterialAttributes.h, строка 60 · prototype

```
void UMaterialExpressionBlendMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334914)

<a id="sym-1374871"></a>

## UMaterialExpressionBlendMaterialAttributes::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlendMaterialAttributes.h, строка 61 · prototype

```
FName UMaterialExpressionBlendMaterialAttributes::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334915)

<a id="sym-1374872"></a>

## UMaterialExpressionBlendMaterialAttributes::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlendMaterialAttributes.h, строка 62 · function

```
bool UMaterialExpressionBlendMaterialAttributes::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-1374873"></a>

## UMaterialExpressionBlendMaterialAttributes::IsResultMaterialAttributes

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlendMaterialAttributes.h, строка 63 · function

```
bool UMaterialExpressionBlendMaterialAttributes::IsResultMaterialAttributes(int32 OutputIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-1374874"></a>

## UMaterialExpressionBlendMaterialAttributes::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionBlendMaterialAttributes.h, строка 64 · function

```
EMaterialValueType UMaterialExpressionBlendMaterialAttributes::GetInputValueType(int32 InputIndex)
```

AST · строки 64–64

```
64 Возвращает InputIndex == 2 ? MCT_Float1 : MCT_MaterialAttributes
```

<a id="sym-1374875"></a>

## UMaterialExpressionBounds::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionBounds.h, строка 43 · prototype

```
void UMaterialExpressionBounds::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336299)

Комментарий исходника

```
~ Begin UMaterialExpression Interface
```

<a id="sym-1374876"></a>

## UMaterialExpressionBounds::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionBounds.h, строка 44 · prototype

```
int32 UMaterialExpressionBounds::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335300)

<a id="sym-1374877"></a>

## UMaterialExpressionBounds::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionBounds.h, строка 45 · prototype

```
void UMaterialExpressionBounds::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335301)

<a id="sym-1374878"></a>

## UMaterialExpressionBounds::GetConnectorToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionBounds.h, строка 46 · prototype

```
void UMaterialExpressionBounds::GetConnectorToolTip(int32 InputIndex,int32 OutputIndex,TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335302)

<a id="sym-1374879"></a>

## UMaterialExpressionBounds::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionBounds.h, строка 47 · prototype

```
void UMaterialExpressionBounds::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335303)

<a id="sym-1374880"></a>

## UMaterialExpressionBreakMaterialAttributes::Serialize

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 22 · prototype

```
void UMaterialExpressionBreakMaterialAttributes::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334873)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1374881"></a>

## UMaterialExpressionBreakMaterialAttributes::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 27 · prototype

```
void UMaterialExpressionBreakMaterialAttributes::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336253)

<a id="sym-1374882"></a>

## UMaterialExpressionBreakMaterialAttributes::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 28 · function

```
FExpressionInput * UMaterialExpressionBreakMaterialAttributes::GetInput(int32 InputIndex)
```

AST · строки 28–28

```
28 Возвращает InputIndex == 0 ? &MaterialAttributes : nullptr
```

<a id="sym-1374883"></a>

## UMaterialExpressionBreakMaterialAttributes::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 29 · prototype

```
int32 UMaterialExpressionBreakMaterialAttributes::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334875)

<a id="sym-1374884"></a>

## UMaterialExpressionBreakMaterialAttributes::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 30 · prototype

```
void UMaterialExpressionBreakMaterialAttributes::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334876)

<a id="sym-1374885"></a>

## UMaterialExpressionBreakMaterialAttributes::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 31 · prototype

```
FName UMaterialExpressionBreakMaterialAttributes::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334877)

<a id="sym-1374886"></a>

## UMaterialExpressionBreakMaterialAttributes::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 32 · prototype

```
bool UMaterialExpressionBreakMaterialAttributes::IsInputConnectionRequired(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334878)

<a id="sym-1374887"></a>

## UMaterialExpressionBreakMaterialAttributes::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 33 · function

```
EMaterialValueType UMaterialExpressionBreakMaterialAttributes::GetInputValueType(int32 InputIndex)
```

AST · строки 33–33

```
33 Возвращает MCT_MaterialAttributes
```

<a id="sym-1374888"></a>

## UMaterialExpressionBreakMaterialAttributes::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 34 · prototype

```
EMaterialValueType UMaterialExpressionBreakMaterialAttributes::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334879)

<a id="sym-1374889"></a>

## UMaterialExpressionBreakMaterialAttributes::BuildPropertyToIOIndexMap

Source/Runtime/Engine/Public/Materials/MaterialExpressionBreakMaterialAttributes.h, строка 37 · prototype

```
void UMaterialExpressionBreakMaterialAttributes::BuildPropertyToIOIndexMap()
```

[Разбор связанной реализации](symbols-1335.md#sym-1334874)

<a id="sym-1374890"></a>

## UMaterialExpressionBumpOffset::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionBumpOffset.h, строка 39 · prototype

```
void UMaterialExpressionBumpOffset::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336300)

<a id="sym-1374891"></a>

## UMaterialExpressionBumpOffset::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionBumpOffset.h, строка 40 · prototype

```
int32 UMaterialExpressionBumpOffset::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334861)

<a id="sym-1374892"></a>

## UMaterialExpressionBumpOffset::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionBumpOffset.h, строка 41 · prototype

```
void UMaterialExpressionBumpOffset::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334862)

<a id="sym-1374893"></a>

## UMaterialExpressionCameraPositionWS::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionCameraPositionWS.h, строка 20 · prototype

```
void UMaterialExpressionCameraPositionWS::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336226)

<a id="sym-1374894"></a>

## UMaterialExpressionCameraPositionWS::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCameraPositionWS.h, строка 21 · prototype

```
int32 UMaterialExpressionCameraPositionWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334820)

<a id="sym-1374895"></a>

## UMaterialExpressionCameraPositionWS::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCameraPositionWS.h, строка 22 · prototype

```
void UMaterialExpressionCameraPositionWS::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334821)

<a id="sym-1374896"></a>

## UMaterialExpressionCameraVectorWS::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCameraVectorWS.h, строка 20 · prototype

```
int32 UMaterialExpressionCameraVectorWS::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334818)

<a id="sym-1374897"></a>

## UMaterialExpressionCameraVectorWS::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCameraVectorWS.h, строка 21 · prototype

```
void UMaterialExpressionCameraVectorWS::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334819)

<a id="sym-1374898"></a>

## UMaterialExpressionCeil::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionCeil.h, строка 25 · prototype

```
void UMaterialExpressionCeil::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336086)

<a id="sym-1374899"></a>

## UMaterialExpressionCeil::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCeil.h, строка 26 · prototype

```
int32 UMaterialExpressionCeil::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334944)

<a id="sym-1374900"></a>

## UMaterialExpressionCeil::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionCeil.h, строка 27 · prototype

```
EMaterialValueType UMaterialExpressionCeil::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334945)

<a id="sym-1374901"></a>

## UMaterialExpressionCeil::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCeil.h, строка 28 · prototype

```
void UMaterialExpressionCeil::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334946)

<a id="sym-1374902"></a>

## UMaterialExpressionChannelMaskParameter::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 24 · function

```
bool UMaterialExpressionChannelMaskParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

AST · строки 24–32

```
26 Если (Super::GetParameterValue(OutMeta))
28   Записывает в OutMeta.bUsedAsChannelMask значение true
29   Возвращает true
31 Возвращает false
```

<a id="sym-1374903"></a>

## UMaterialExpressionChannelMaskParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 34 · prototype

```
bool UMaterialExpressionChannelMaskParameter::SetParameterValue(FName InParameterName,FLinearColor InValue,EMaterialExpressionSetParameterValueFlags Flags)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334989)

<a id="sym-1374904"></a>

## UMaterialExpressionChannelMaskParameter::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 35 · prototype

```
void UMaterialExpressionChannelMaskParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334990)

<a id="sym-1374905"></a>

## UMaterialExpressionChannelMaskParameter::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 37 · prototype

```
void UMaterialExpressionChannelMaskParameter::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336065)

<a id="sym-1374906"></a>

## UMaterialExpressionChannelMaskParameter::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 38 · prototype

```
int32 UMaterialExpressionChannelMaskParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334991)

<a id="sym-1374907"></a>

## UMaterialExpressionChannelMaskParameter::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 39 · prototype

```
void UMaterialExpressionChannelMaskParameter::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334993)

<a id="sym-1374908"></a>

## UMaterialExpressionChannelMaskParameter::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 40 · prototype

```
void UMaterialExpressionChannelMaskParameter::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334994)

<a id="sym-1374909"></a>

## UMaterialExpressionChannelMaskParameter::IsInputConnectionRequired

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 42 · function

```
bool UMaterialExpressionChannelMaskParameter::IsInputConnectionRequired(int32 InputIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1374910"></a>

## UMaterialExpressionChannelMaskParameter::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 43 · function

```
EMaterialValueType UMaterialExpressionChannelMaskParameter::GetInputValueType(int32 InputIndex)
```

AST · строки 43–43

```
43 Возвращает MCT_Float4
```

<a id="sym-1374911"></a>

## UMaterialExpressionChannelMaskParameter::IsUsedAsChannelMask

Source/Runtime/Engine/Public/Materials/MaterialExpressionChannelMaskParameter.h, строка 47 · function

```
bool UMaterialExpressionChannelMaskParameter::IsUsedAsChannelMask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1374912"></a>

## UMaterialExpressionClamp::Serialize

Source/Runtime/Engine/Public/Materials/MaterialExpressionClamp.h, строка 47 · prototype

```
void UMaterialExpressionClamp::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334791)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1374913"></a>

## UMaterialExpressionClamp::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionClamp.h, строка 52 · prototype

```
void UMaterialExpressionClamp::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336211)

<a id="sym-1374914"></a>

## UMaterialExpressionClamp::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionClamp.h, строка 53 · prototype

```
int32 UMaterialExpressionClamp::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334792)

<a id="sym-1374915"></a>

## UMaterialExpressionClamp::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionClamp.h, строка 54 · prototype

```
void UMaterialExpressionClamp::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334793)

<a id="sym-1374916"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionClearCoatNormalCustomOutput.h, строка 23 · prototype

```
void UMaterialExpressionClearCoatNormalCustomOutput::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336322)

<a id="sym-1374917"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionClearCoatNormalCustomOutput.h, строка 24 · prototype

```
int32 UMaterialExpressionClearCoatNormalCustomOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335791)

<a id="sym-1374918"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionClearCoatNormalCustomOutput.h, строка 25 · prototype

```
void UMaterialExpressionClearCoatNormalCustomOutput::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335792)

<a id="sym-1374919"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionClearCoatNormalCustomOutput.h, строка 26 · prototype

```
FExpressionInput * UMaterialExpressionClearCoatNormalCustomOutput::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335793)

<a id="sym-1374920"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionClearCoatNormalCustomOutput.h, строка 27 · function

```
EMaterialValueType UMaterialExpressionClearCoatNormalCustomOutput::GetInputValueType(int32 InputIndex)
```

AST · строки 27–27

```
27 Возвращает MCT_Float3
```

<a id="sym-1374921"></a>

## UMaterialExpressionClearCoatNormalCustomOutput::GetFunctionName

Source/Runtime/Engine/Public/Materials/MaterialExpressionClearCoatNormalCustomOutput.h, строка 31 · function

```
FString UMaterialExpressionClearCoatNormalCustomOutput::GetFunctionName() const
```

Возвращает результат TEXT с аргументами "ClearCoatBottomNormal". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("ClearCoatBottomNormal")
```

<a id="sym-1374922"></a>

## UMaterialExpressionCloudSampleAttribute::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCloudLayer.h, строка 17 · prototype

```
void UMaterialExpressionCloudSampleAttribute::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335894)

<a id="sym-1374923"></a>

## UMaterialExpressionCloudSampleAttribute::GetExpressionToolTip

Source/Runtime/Engine/Public/Materials/MaterialExpressionCloudLayer.h, строка 18 · prototype

```
void UMaterialExpressionCloudSampleAttribute::GetExpressionToolTip(TArray<FString> & OutToolTip)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335895)

<a id="sym-1374924"></a>

## UMaterialExpressionCollectionParameter::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 48 · prototype

```
void UMaterialExpressionCollectionParameter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335551)

<a id="sym-1374925"></a>

## UMaterialExpressionCollectionParameter::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 50 · prototype

```
void UMaterialExpressionCollectionParameter::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335550)

<a id="sym-1374926"></a>

## UMaterialExpressionCollectionParameter::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 55 · prototype

```
void UMaterialExpressionCollectionParameter::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336267)

<a id="sym-1374927"></a>

## UMaterialExpressionCollectionParameter::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 56 · prototype

```
int32 UMaterialExpressionCollectionParameter::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335552)

<a id="sym-1374928"></a>

## UMaterialExpressionCollectionParameter::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 57 · prototype

```
void UMaterialExpressionCollectionParameter::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335553)

<a id="sym-1374929"></a>

## UMaterialExpressionCollectionParameter::HasAParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 59 · function

```
bool UMaterialExpressionCollectionParameter::HasAParameterName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1374930"></a>

## UMaterialExpressionCollectionParameter::GetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 60 · function

```
FName UMaterialExpressionCollectionParameter::GetParameterName() const
```

AST · строки 60–60

```
60 Возвращает ParameterName
```

<a id="sym-1374931"></a>

## UMaterialExpressionCollectionParameter::SetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 61 · function

```
void UMaterialExpressionCollectionParameter::SetParameterName(const FName & Name)
```

Выполняет присваивание ParameterName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в ParameterName значение Name
```

<a id="sym-1374932"></a>

## UMaterialExpressionCollectionParameter::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 63 · prototype

```
bool UMaterialExpressionCollectionParameter::GetParameterValue(FMaterialParameterMetadata & OutMeta) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335554)

<a id="sym-1374933"></a>

## UMaterialExpressionCollectionParameter::SetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 64 · prototype

```
bool UMaterialExpressionCollectionParameter::SetParameterValue(const FName & Name,const FMaterialParameterMetadata & Meta,EMaterialExpressionSetParameterValueFlags Flags=EMaterialExpressionSetParameterValueFlags::None)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335555)

<a id="sym-1374934"></a>

## UMaterialExpressionCollectionParameter::ValidateParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 66 · function

```
void UMaterialExpressionCollectionParameter::ValidateParameterName(const bool bAllowDuplicateName)
```

Границы Ctags · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1374935"></a>

## UMaterialExpressionCollectionParameter::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionParameter.h, строка 68 · prototype

```
bool UMaterialExpressionCollectionParameter::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335556)

<a id="sym-1374936"></a>

## UMaterialExpressionCollectionTransform::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 53 · prototype

```
void UMaterialExpressionCollectionTransform::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335559)

<a id="sym-1374937"></a>

## UMaterialExpressionCollectionTransform::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 55 · prototype

```
void UMaterialExpressionCollectionTransform::PostLoad()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335558)

<a id="sym-1374938"></a>

## UMaterialExpressionCollectionTransform::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 60 · prototype

```
void UMaterialExpressionCollectionTransform::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336268)

<a id="sym-1374939"></a>

## UMaterialExpressionCollectionTransform::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 61 · prototype

```
int32 UMaterialExpressionCollectionTransform::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335560)

<a id="sym-1374940"></a>

## UMaterialExpressionCollectionTransform::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 62 · prototype

```
void UMaterialExpressionCollectionTransform::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335561)

<a id="sym-1374941"></a>

## UMaterialExpressionCollectionTransform::HasAParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 64 · function

```
bool UMaterialExpressionCollectionTransform::HasAParameterName() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-1374942"></a>

## UMaterialExpressionCollectionTransform::GetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 65 · function

```
FName UMaterialExpressionCollectionTransform::GetParameterName() const
```

AST · строки 65–65

```
65 Возвращает ParameterName
```

<a id="sym-1374943"></a>

## UMaterialExpressionCollectionTransform::SetParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 66 · function

```
void UMaterialExpressionCollectionTransform::SetParameterName(const FName & Name)
```

Выполняет присваивание ParameterName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в ParameterName значение Name
```

<a id="sym-1374944"></a>

## UMaterialExpressionCollectionTransform::ValidateParameterName

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 67 · function

```
void UMaterialExpressionCollectionTransform::ValidateParameterName(const bool bAllowDuplicateName)
```

Границы Ctags · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1374945"></a>

## UMaterialExpressionCollectionTransform::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionCollectionTransform.h, строка 69 · prototype

```
bool UMaterialExpressionCollectionTransform::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335562)

<a id="sym-1374946"></a>

## UMaterialExpressionColorRamp::UMaterialExpressionColorRamp

Source/Runtime/Engine/Public/Materials/MaterialExpressionColorRamp.h, строка 28 · prototype

```
UMaterialExpressionColorRamp::UMaterialExpressionColorRamp(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334764)

<a id="sym-1374947"></a>

## UMaterialExpressionColorRamp::Serialize

Source/Runtime/Engine/Public/Materials/MaterialExpressionColorRamp.h, строка 31 · prototype

```
void UMaterialExpressionColorRamp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334765)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1374948"></a>

## UMaterialExpressionColorRamp::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionColorRamp.h, строка 36 · prototype

```
void UMaterialExpressionColorRamp::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336213)

<a id="sym-1374949"></a>

## UMaterialExpressionColorRamp::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionColorRamp.h, строка 37 · prototype

```
int32 UMaterialExpressionColorRamp::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334767)

<a id="sym-1374950"></a>

## UMaterialExpressionColorRamp::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionColorRamp.h, строка 38 · prototype

```
void UMaterialExpressionColorRamp::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334769)

<a id="sym-1374951"></a>

## UMaterialExpressionColorRamp::HandleCurvePropertyChanged

Source/Runtime/Engine/Public/Materials/MaterialExpressionColorRamp.h, строка 39 · prototype

```
void UMaterialExpressionColorRamp::HandleCurvePropertyChanged(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334766)

<a id="sym-1374952"></a>

## UMaterialExpressionComment::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionComment.h, строка 51 · prototype

```
void UMaterialExpressionComment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335230)

<a id="sym-1374953"></a>

## UMaterialExpressionComment::Modify

Source/Runtime/Engine/Public/Materials/MaterialExpressionComment.h, строка 52 · prototype

```
bool UMaterialExpressionComment::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335231)

<a id="sym-1374954"></a>

## UMaterialExpressionComment::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionComment.h, строка 58 · prototype

```
void UMaterialExpressionComment::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335232)

<a id="sym-1374955"></a>

## UMaterialExpressionComment::MatchesSearchQuery

Source/Runtime/Engine/Public/Materials/MaterialExpressionComment.h, строка 59 · prototype

```
bool UMaterialExpressionComment::MatchesSearchQuery(const TCHAR * SearchQuery)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335233)

<a id="sym-1374956"></a>

## UMaterialExpressionComment::IsAllowedIn

Source/Runtime/Engine/Public/Materials/MaterialExpressionComment.h, строка 61 · function

```
bool UMaterialExpressionComment::IsAllowedIn(const UObject * MaterialOrFunction) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1374957"></a>

## UMaterialExpressionComponentMask::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionComponentMask.h, строка 37 · prototype

```
void UMaterialExpressionComponentMask::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336104)

<a id="sym-1374958"></a>

## UMaterialExpressionComponentMask::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionComponentMask.h, строка 38 · prototype

```
int32 UMaterialExpressionComponentMask::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334810)

<a id="sym-1374959"></a>

## UMaterialExpressionComponentMask::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionComponentMask.h, строка 39 · prototype

```
void UMaterialExpressionComponentMask::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334811)

<a id="sym-1374960"></a>

## UMaterialExpressionComponentMask::GetKeywords

Source/Runtime/Engine/Public/Materials/MaterialExpressionComponentMask.h, строка 40 · function

```
FText UMaterialExpressionComponentMask::GetKeywords() const
```

AST · строки 40–40

```
40 Возвращает FText::FromString(TEXT("component mask"))
```

<a id="sym-1374961"></a>

## UMaterialExpressionComposite::GetCurrentReroutes

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 64 · prototype

```
TArray<UMaterialExpressionReroute * > UMaterialExpressionComposite::GetCurrentReroutes() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335235)

Комментарий исходника

```
Get all reroute expressions used by this composite & its pin bases
```

<a id="sym-1374962"></a>

## UMaterialExpressionComposite::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 67 · prototype

```
void UMaterialExpressionComposite::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335236)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1374963"></a>

## UMaterialExpressionComposite::CanRenameNode

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 71 · function

```
bool UMaterialExpressionComposite::CanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1374964"></a>

## UMaterialExpressionComposite::GetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 72 · prototype

```
FString UMaterialExpressionComposite::GetEditableName() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335237)

<a id="sym-1374965"></a>

## UMaterialExpressionComposite::SetEditableName

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 73 · prototype

```
void UMaterialExpressionComposite::SetEditableName(const FString & NewName)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335238)

<a id="sym-1374966"></a>

## UMaterialExpressionComposite::GetOutputs

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 75 · prototype

```
TArray<FExpressionOutput> & UMaterialExpressionComposite::GetOutputs()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335239)

<a id="sym-1374967"></a>

## UMaterialExpressionComposite::GetInputsView

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 76 · prototype

```
TArrayView<FExpressionInput * > UMaterialExpressionComposite::GetInputsView()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335240)

<a id="sym-1374968"></a>

## UMaterialExpressionComposite::GetInput

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 77 · prototype

```
FExpressionInput * UMaterialExpressionComposite::GetInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335241)

<a id="sym-1374969"></a>

## UMaterialExpressionComposite::GetInputName

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 78 · prototype

```
FName UMaterialExpressionComposite::GetInputName(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335242)

<a id="sym-1374970"></a>

## UMaterialExpressionComposite::GetInputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 79 · prototype

```
EMaterialValueType UMaterialExpressionComposite::GetInputValueType(int32 InputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335243)

<a id="sym-1374971"></a>

## UMaterialExpressionComposite::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 80 · prototype

```
EMaterialValueType UMaterialExpressionComposite::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335244)

<a id="sym-1374972"></a>

## UMaterialExpressionComposite::IsExpressionConnected

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 81 · prototype

```
bool UMaterialExpressionComposite::IsExpressionConnected(FExpressionInput * Input,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335245)

<a id="sym-1374973"></a>

## UMaterialExpressionComposite::ConnectExpression

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 82 · prototype

```
void UMaterialExpressionComposite::ConnectExpression(FExpressionInput * Input,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335246)

<a id="sym-1374974"></a>

## UMaterialExpressionComposite::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 84 · prototype

```
void UMaterialExpressionComposite::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335247)

<a id="sym-1374975"></a>

## UMaterialExpressionComposite::Modify

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 88 · prototype

```
bool UMaterialExpressionComposite::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335248)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1374976"></a>

## UMaterialExpressionComposite::ModifyCompositeOnly

Source/Runtime/Engine/Public/Materials/MaterialExpressionComposite.h, строка 91 · prototype

```
bool UMaterialExpressionComposite::ModifyCompositeOnly(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335249)

<a id="sym-1374977"></a>

## UMaterialExpressionConstant::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant.h, строка 22 · prototype

```
void UMaterialExpressionConstant::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336053)

<a id="sym-1374978"></a>

## UMaterialExpressionConstant::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant.h, строка 23 · prototype

```
int32 UMaterialExpressionConstant::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334776)

<a id="sym-1374979"></a>

## UMaterialExpressionConstant::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant.h, строка 24 · prototype

```
void UMaterialExpressionConstant::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334777)

<a id="sym-1374980"></a>

## UMaterialExpressionConstant::GetDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant.h, строка 25 · prototype

```
FString UMaterialExpressionConstant::GetDescription() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334778)

<a id="sym-1374981"></a>

## UMaterialExpressionConstant2Vector::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant2Vector.h, строка 26 · prototype

```
void UMaterialExpressionConstant2Vector::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336054)

<a id="sym-1374982"></a>

## UMaterialExpressionConstant2Vector::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant2Vector.h, строка 27 · prototype

```
int32 UMaterialExpressionConstant2Vector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334780)

<a id="sym-1374983"></a>

## UMaterialExpressionConstant2Vector::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant2Vector.h, строка 28 · prototype

```
void UMaterialExpressionConstant2Vector::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334781)

<a id="sym-1374984"></a>

## UMaterialExpressionConstant2Vector::GetDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant2Vector.h, строка 29 · prototype

```
FString UMaterialExpressionConstant2Vector::GetDescription() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334782)

<a id="sym-1374985"></a>

## UMaterialExpressionConstant2Vector::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant2Vector.h, строка 30 · function

```
EMaterialValueType UMaterialExpressionConstant2Vector::GetOutputValueType(int32 OutputIndex)
```

AST · строки 30–30

```
30 Возвращает MCT_Float2
```

<a id="sym-1374986"></a>

## UMaterialExpressionConstant3Vector::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant3Vector.h, строка 24 · prototype

```
void UMaterialExpressionConstant3Vector::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336055)

<a id="sym-1374987"></a>

## UMaterialExpressionConstant3Vector::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant3Vector.h, строка 25 · prototype

```
int32 UMaterialExpressionConstant3Vector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334784)

<a id="sym-1374988"></a>

## UMaterialExpressionConstant3Vector::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant3Vector.h, строка 26 · prototype

```
void UMaterialExpressionConstant3Vector::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334785)

<a id="sym-1374989"></a>

## UMaterialExpressionConstant3Vector::GetDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant3Vector.h, строка 27 · prototype

```
FString UMaterialExpressionConstant3Vector::GetDescription() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334786)

<a id="sym-1374990"></a>

## UMaterialExpressionConstant3Vector::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant3Vector.h, строка 28 · function

```
EMaterialValueType UMaterialExpressionConstant3Vector::GetOutputValueType(int32 OutputIndex)
```

AST · строки 28–28

```
28 Возвращает MCT_Float3
```

<a id="sym-1374991"></a>

## UMaterialExpressionConstant4Vector::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant4Vector.h, строка 22 · prototype

```
void UMaterialExpressionConstant4Vector::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336056)

<a id="sym-1374992"></a>

## UMaterialExpressionConstant4Vector::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant4Vector.h, строка 23 · prototype

```
int32 UMaterialExpressionConstant4Vector::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1335.md#sym-1334788)

<a id="sym-1374993"></a>

## UMaterialExpressionConstant4Vector::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant4Vector.h, строка 24 · prototype

```
void UMaterialExpressionConstant4Vector::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334789)

<a id="sym-1374994"></a>

## UMaterialExpressionConstant4Vector::GetDescription

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant4Vector.h, строка 25 · prototype

```
FString UMaterialExpressionConstant4Vector::GetDescription() const
```

[Разбор связанной реализации](symbols-1335.md#sym-1334790)

<a id="sym-1374995"></a>

## UMaterialExpressionConstant4Vector::GetOutputValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstant4Vector.h, строка 26 · function

```
EMaterialValueType UMaterialExpressionConstant4Vector::GetOutputValueType(int32 OutputIndex)
```

AST · строки 26–26

```
26 Возвращает MCT_Float4
```

<a id="sym-1374996"></a>

## UMaterialExpressionConstantBiasScale::Build

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstantBiasScale.h, строка 30 · prototype

```
void UMaterialExpressionConstantBiasScale::Build(MIR::FEmitter & Emitter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336058)

<a id="sym-1374997"></a>

## UMaterialExpressionConstantBiasScale::Compile

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstantBiasScale.h, строка 31 · prototype

```
int32 UMaterialExpressionConstantBiasScale::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335318)

<a id="sym-1374998"></a>

## UMaterialExpressionConstantBiasScale::GetCaption

Source/Runtime/Engine/Public/Materials/MaterialExpressionConstantBiasScale.h, строка 32 · prototype

```
void UMaterialExpressionConstantBiasScale::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335319)

<a id="sym-1374999"></a>

## MaterialExpressionConvertType::GetComponentCount

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 28 · function

```
int32 MaterialExpressionConvertType::GetComponentCount(const EMaterialExpressionConvertType InConvertType)
```

AST · строки 28–38

```
30 Выбор ветви — switch (InConvertType)
32   Ветка EMaterialExpressionConvertType::Scalar
32     Возвращает 1
33   Ветка EMaterialExpressionConvertType::Vector2
33     Возвращает 2
34   Ветка EMaterialExpressionConvertType::Vector3
34     Возвращает 3
35   Ветка EMaterialExpressionConvertType::Vector4
35     Возвращает 4
36   Ветка default
36     Вызывает checkNoEntry()
36     Возвращает INDEX_NONE
```

<a id="sym-1375000"></a>

## MaterialExpressionConvertType::ToMaterialValueType

Source/Runtime/Engine/Public/Materials/MaterialExpressionConvert.h, строка 40 · function

```
EMaterialValueType MaterialExpressionConvertType::ToMaterialValueType(const EMaterialExpressionConvertType InConvertType)
```

AST · строки 40–50

```
42 Выбор ветви — switch (InConvertType)
44   Ветка EMaterialExpressionConvertType::Scalar
44     Возвращает MCT_Float1
45   Ветка EMaterialExpressionConvertType::Vector2
45     Возвращает MCT_Float2
46   Ветка EMaterialExpressionConvertType::Vector3
46     Возвращает MCT_Float3
47   Ветка EMaterialExpressionConvertType::Vector4
47     Возвращает MCT_Float4
48   Ветка default
48     Вызывает checkNoEntry()
48     Возвращает MCT_Float
```

