# Записи 1378001–1379000

[По модулям](README.md) · [Предыдущий том](symbols-1378.md) · [Следующий том](symbols-1380.md)

<a id="sym-1378001"></a>

## UMaterialInterface::GetSubsurfaceProfileOverride_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1279 · prototype

```
USubsurfaceProfile * UMaterialInterface::GetSubsurfaceProfileOverride_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337490)

<a id="sym-1378002"></a>

## UMaterialInterface::NumSpecularProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1280 · prototype

```
uint32 UMaterialInterface::NumSpecularProfile_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337497)

<a id="sym-1378003"></a>

## UMaterialInterface::GetSpecularProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1281 · prototype

```
USpecularProfile * UMaterialInterface::GetSpecularProfile_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337491)

<a id="sym-1378004"></a>

## UMaterialInterface::GetSpecularProfileOverride_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1282 · prototype

```
USpecularProfile * UMaterialInterface::GetSpecularProfileOverride_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337492)

<a id="sym-1378005"></a>

## UMaterialInterface::NumToonProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1283 · prototype

```
uint32 UMaterialInterface::NumToonProfile_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337498)

<a id="sym-1378006"></a>

## UMaterialInterface::GetToonProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1284 · prototype

```
UToonProfile * UMaterialInterface::GetToonProfile_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337493)

<a id="sym-1378007"></a>

## UMaterialInterface::GetToonProfileOverride_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1285 · prototype

```
UToonProfile * UMaterialInterface::GetToonProfileOverride_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337494)

<a id="sym-1378008"></a>

## UMaterialInterface::GetNeuralProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1286 · prototype

```
UNeuralProfile * UMaterialInterface::GetNeuralProfile_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337495)

<a id="sym-1378009"></a>

## UMaterialInterface::CastsRayTracedShadows

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1287 · prototype

```
bool UMaterialInterface::CastsRayTracedShadows() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337499)

<a id="sym-1378010"></a>

## UMaterialInterface::IsTessellationEnabled

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1288 · prototype

```
bool UMaterialInterface::IsTessellationEnabled() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337500)

<a id="sym-1378011"></a>

## UMaterialInterface::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1289 · prototype

```
bool UMaterialInterface::HasSubstrateRoughnessTracking() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337501)

<a id="sym-1378012"></a>

## UMaterialInterface::IsCompatibleWithLumenCardSharing

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1290 · prototype

```
bool UMaterialInterface::IsCompatibleWithLumenCardSharing() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337502)

<a id="sym-1378013"></a>

## UMaterialInterface::SetForceMipLevelsToBeResident

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1303 · prototype

```
void UMaterialInterface::SetForceMipLevelsToBeResident(bool OverrideForceMiplevelsToBeResident,bool bForceMiplevelsToBeResidentValue,float ForceDuration,int32 CinematicTextureGroups=0,bool bFastResponse=false)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337387)

Комментарий исходника

```
Force the streaming system to disregard the normal logic for the specified duration and
instead always load all mip-levels for all textures used by this material.

@param OverrideForceMiplevelsToBeResident	- Whether to use (true) or ignore (false) the bForceMiplevelsToBeResidentValue parameter.
@param bForceMiplevelsToBeResidentValue		- true forces all mips to stream in. false lets other factors decide what to do with the mips.
@param ForceDuration							- Number of seconds to keep all mip-levels in memory, disregarding the normal priority logic. Negative value turns it off.
@param CinematicTextureGroups				- Bitfield indicating texture groups that should use extra high-resolution mips
@param bFastResponse							- USE WITH EXTREME CAUTION! Fast response textures incur sizable GT overhead and disturb streaming metric calculation. Avoid whenever possible.
```

<a id="sym-1378014"></a>

## UMaterialInterface::RecacheAllMaterialUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1312 · prototype

```
void UMaterialInterface::RecacheAllMaterialUniformExpressions(bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337388)

Комментарий исходника

```
Re-caches uniform expressions for all material interfaces
Set bRecreateUniformBuffer to true if uniform buffer layout will change (e.g. FMaterial is being recompiled).
In that case calling needs to use FMaterialUpdateContext to recreate the rendering state of primitives using this material.

@param bRecreateUniformBuffer - true forces uniform buffer recreation.
```

<a id="sym-1378015"></a>

## UMaterialInterface::SubmitRemainingJobsForWorld

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1334 · prototype

```
void UMaterialInterface::SubmitRemainingJobsForWorld(UWorld * World,EMaterialShaderPrecompileMode CompileMode=EMaterialShaderPrecompileMode::Default)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337389)

Комментарий исходника

```
@brief Submits shaders to be compiled for all the materials in the world.

This function will submit any remaining shaders to be compiled for all the materials in the passed in world.  By default
these shader compilation jobs will be compiled in the background so if you need the results immediately you can call
FinishAllCompilation() to block on the results.

If the world is nullptr this will submit remaining shaders to be compiled for all the loaded materials.

@code
GShaderCompilingManager->SubmitRemainingJobsForWorld(World);
GShaderCompilingManager->FinishAllCompilation();
@endcode

@param World Only compile shaders for materials that are used on primitives in this world.
@param CompileMode Controls whether or not we block on the shader compile results.

@note This will only submit shader compile jobs for missing shaders on each material.  Calling this multiple times on the same world
will result in a no-op.
```

<a id="sym-1378016"></a>

## UMaterialInterface::RecacheUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1343 · function

```
void UMaterialInterface::RecacheUniformExpressions(bool bRecreateUniformBuffer) const
```

AST · строки 1343–1343

```
1343 Пустое тело функции.
```

<a id="sym-1378017"></a>

## UMaterialInterface::CacheShaders

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1352 · function

```
void UMaterialInterface::CacheShaders(EMaterialShaderPrecompileMode CompileMode=EMaterialShaderPrecompileMode::Default)
```

AST · строки 1352–1352

```
1352 Пустое тело функции.
```

<a id="sym-1378018"></a>

## UMaterialInterface::CacheGivenTypesForCooking

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1355 · function

```
void UMaterialInterface::CacheGivenTypesForCooking(EShaderPlatform Platform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

AST · строки 1355–1355

```
1355 Пустое тело функции.
```

<a id="sym-1378019"></a>

## UMaterialInterface::AppendCompileStateDebugInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1356 · function

```
void UMaterialInterface::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

AST · строки 1356–1356

```
1356 Пустое тело функции.
```

<a id="sym-1378020"></a>

## UMaterialInterface::IsComplete

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1369 · function

```
bool UMaterialInterface::IsComplete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1369–1369

```
1369 Возвращает true
```

<a id="sym-1378021"></a>

## UMaterialInterface::IsCompiling

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1372 · function

```
bool UMaterialInterface::IsCompiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1372–1372

```
1372 Возвращает false
```

<a id="sym-1378022"></a>

## UMaterialInterface::IsCompiling

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1374 · function

```
bool UMaterialInterface::IsCompiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1374–1374

```
1374 Возвращает false
```

<a id="sym-1378023"></a>

## UMaterialInterface::EnsureIsComplete

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1386 · prototype

```
void UMaterialInterface::EnsureIsComplete()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337528)

Комментарий исходника

```
@brief Checks to see if this material has all its shaders cached and if not, will perform a synchronous compilation of those.

Materials are not guaranteed to have all their shaders compiled after loading and using this function before a draw will ensure that the material will not render until it's 
ready to (and use a fallback material instead). This needs to be avoided in the common render path but can be useful in critical tools (e.g. landscape) that rely on the 
material and cannot afford a fallback material. 
In the editor, it will display a toast when waiting for the shaders to compile.

@see CacheShaders
```

<a id="sym-1378024"></a>

## UMaterialInterface::ForceRecompileForRendering

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1390 · function

```
void UMaterialInterface::ForceRecompileForRendering(EMaterialShaderPrecompileMode CompileMode=EMaterialShaderPrecompileMode::Default)
```

AST · строки 1390–1390

```
1390 Пустое тело функции.
```

<a id="sym-1378025"></a>

## UMaterialInterface::AssertDefaultMaterialsExist

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1396 · prototype

```
void UMaterialInterface::AssertDefaultMaterialsExist()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333786)

Комментарий исходника

```
Asserts if any default material does not exist.
```

<a id="sym-1378026"></a>

## UMaterialInterface::AssertDefaultMaterialsPostLoaded

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1401 · prototype

```
void UMaterialInterface::AssertDefaultMaterialsPostLoaded()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333787)

Комментарий исходника

```
Asserts if any default material has not been post-loaded.
```

<a id="sym-1378027"></a>

## UMaterialInterface::InitDefaultMaterials

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1406 · prototype

```
void UMaterialInterface::InitDefaultMaterials()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333779)

Комментарий исходника

```
Initializes all default materials.
```

<a id="sym-1378028"></a>

## UMaterialInterface::IsDefaultMaterialInitialized

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1411 · prototype

```
bool UMaterialInterface::IsDefaultMaterialInitialized()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333775)

Комментарий исходника

```
Check if default materials as been initialized.
```

<a id="sym-1378029"></a>

## UMaterialInterface::PrecacheFallbackMaterialPSOs

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1416 · prototype

```
void UMaterialInterface::PrecacheFallbackMaterialPSOs(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333782)

Комментарий исходника

```
Precache PSOs for fallback material usage.
```

<a id="sym-1378030"></a>

## UMaterialInterface::PrecacheDefaultMaterialPSOs

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1419 · prototype

```
void UMaterialInterface::PrecacheDefaultMaterialPSOs()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333781)

<a id="sym-1378031"></a>

## UMaterialInterface::IsPropertyActive

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1422 · prototype

```
bool UMaterialInterface::IsPropertyActive(EMaterialProperty InProperty) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338215)

Комментарий исходника

```
Checks to see if an input property should be active, based on the state of the material
```

<a id="sym-1378032"></a>

## UMaterialInterface::CompileProperty

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1426 · prototype

```
int32 UMaterialInterface::CompileProperty(FMaterialCompiler * Compiler,EMaterialProperty Property,uint32 ForceCastFlags=0)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338217)

Комментарий исходника

```
Compiles a material property.
```

<a id="sym-1378033"></a>

## UMaterialInterface::CompilePropertyEx

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1429 · prototype

```
int32 UMaterialInterface::CompilePropertyEx(class FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338216)

Комментарий исходника

```
Allows material properties to be compiled with the option of being overridden by the material attributes input.
```

<a id="sym-1378034"></a>

## UMaterialInterface::ShouldForcePlanePreview

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1432 · function

```
bool UMaterialInterface::ShouldForcePlanePreview()
```

AST · строки 1432–1435

```
1434 Возвращает bShouldForcePlanePreview
```

<a id="sym-1378035"></a>

## UMaterialInterface::SetShouldForcePlanePreview

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1438 · function

```
void UMaterialInterface::SetShouldForcePlanePreview(const bool bInShouldForcePlanePreview)
```

Выполняет присваивание bShouldForcePlanePreview из bInShouldForcePlanePreview. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1438–1441

```
1440 Записывает в bShouldForcePlanePreview значение bInShouldForcePlanePreview
```

<a id="sym-1378036"></a>

## UMaterialInterface::GetFeatureLevelsToCompileForAllMaterials

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1445 · prototype

```
uint32 UMaterialInterface::GetFeatureLevelsToCompileForAllMaterials()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337522)

Комментарий исходника

```
Get bitfield indicating which feature levels should be compiled by default
```

<a id="sym-1378037"></a>

## UMaterialInterface::AnalyzeMaterialProperty

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1448 · prototype

```
void UMaterialInterface::AnalyzeMaterialProperty(EMaterialProperty InProperty,int32 & OutNumTextureCoordinates,bool & bOutRequiresVertexData)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338218)

Комментарий исходника

```
Return number of used texture coordinates and whether or not the Vertex data is used in the shader graph
```

<a id="sym-1378038"></a>

## UMaterialInterface::AnalyzeMaterialPropertyEx

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1451 · prototype

```
void UMaterialInterface::AnalyzeMaterialPropertyEx(EMaterialProperty InProperty,FMaterialAnalysisResult & OutResult)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338219)

Комментарий исходника

```
Return insight on what (e.g. texture coordinates, vertex data, etc) is used in the shader graph of a material property
```

<a id="sym-1378039"></a>

## UMaterialInterface::AnalyzeMaterialCustomOutput

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1454 · prototype

```
void UMaterialInterface::AnalyzeMaterialCustomOutput(UMaterialExpressionCustomOutput * InCustomOutput,int32 InOutputIndex,FMaterialAnalysisResult & OutResult)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338221)

Комментарий исходника

```
Return insight on what (e.g. texture coordinates, vertex data, etc) is used in the shader graph of a material custom output
```

<a id="sym-1378040"></a>

## UMaterialInterface::AnalyzeMaterialCompilationInCallback

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1457 · prototype

```
void UMaterialInterface::AnalyzeMaterialCompilationInCallback(TFunctionRef<void (FMaterialCompiler *)> InCompilationCallback,FMaterialAnalysisResult & OutResult)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338223)

Комментарий исходника

```
Return insight on what (e.g. texture coordinates, vertex data, etc) is used in the shader graph compiled by a callback
```

<a id="sym-1378041"></a>

## UMaterialInterface::AnalyzeMaterialTranslationOutput

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1461 · prototype

```
void UMaterialInterface::AnalyzeMaterialTranslationOutput(FMaterialResource * MaterialResource,EShaderPlatform ShaderPlatform,FMaterialAnalysisResult & OutResult)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338225)

Комментарий исходника

```
Return insight on errors or warnings generated during translation
```

<a id="sym-1378042"></a>

## UMaterialInterface::AnalyzeMaterialTranslationOutput

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1462 · prototype

```
void UMaterialInterface::AnalyzeMaterialTranslationOutput(FMaterialResource * MaterialResource,EShaderPlatform ShaderPlatform,bool ValidationMode,FMaterialAnalysisResult & OutResult)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338226)

<a id="sym-1378043"></a>

## UMaterialInterface::IsTextureReferencedByProperty

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1466 · prototype

```
bool UMaterialInterface::IsTextureReferencedByProperty(EMaterialProperty InProperty,const UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338227)

Комментарий исходника

```
Checks to see if the given property references the texture
```

<a id="sym-1378044"></a>

## UMaterialInterface::IterateOverActiveFeatureLevels

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1471 · function

```
void UMaterialInterface::IterateOverActiveFeatureLevels(FunctionType InHandler)
```

AST · строки 1471–1478

```
1473 Объявляет — uint32 FeatureLevels = GetFeatureLevelsToCompileForAllMaterials();
1474 Цикл с условием — while (FeatureLevels != 0)
1476   Вызывает InHandler((ERHIFeatureLevel::Type)FBitSet::GetAndClearNextBit(FeatureLevels))
```

<a id="sym-1378045"></a>

## UMaterialInterface::GetSamplerTypeEnum

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1481 · function

```
UEnum * UMaterialInterface::GetSamplerTypeEnum()
```

AST · строки 1481–1485

```
1483 Вызывает check(SamplerTypeEnum)
1484 Возвращает SamplerTypeEnum
```

<a id="sym-1378046"></a>

## UMaterialInterface::UseAnyStreamingTexture

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1488 · prototype

```
bool UMaterialInterface::UseAnyStreamingTexture() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337523)

Комментарий исходника

```
Return whether this material refer to any streaming textures.
```

<a id="sym-1378047"></a>

## UMaterialInterface::HasTextureStreamingData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1490 · function

```
bool UMaterialInterface::HasTextureStreamingData() const
```

AST · строки 1490–1490

```
1490 Возвращает TextureStreamingData.Num() != 0
```

<a id="sym-1378048"></a>

## UMaterialInterface::GetTextureStreamingData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1492 · function

```
const TArray<FMaterialTextureInfo> & UMaterialInterface::GetTextureStreamingData() const
```

Границы Ctags · строки 1492–1492

```
1492 Возвращает TextureStreamingData
```

<a id="sym-1378049"></a>

## UMaterialInterface::GetTextureStreamingData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1493 · function

```
TArray<FMaterialTextureInfo> & UMaterialInterface::GetTextureStreamingData()
```

Границы Ctags · строки 1493–1493

```
1493 Возвращает TextureStreamingData
```

<a id="sym-1378050"></a>

## UMaterialInterface::FindTextureStreamingDataIndexRange

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1495 · prototype

```
bool UMaterialInterface::FindTextureStreamingDataIndexRange(FName TextureName,int32 & LowerIndex,int32 & HigherIndex) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337518)

Комментарий исходника

```
Find entries within TextureStreamingData that match the given name.
```

<a id="sym-1378051"></a>

## UMaterialInterface::SetTextureStreamingData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1498 · prototype

```
void UMaterialInterface::SetTextureStreamingData(const TArray<FMaterialTextureInfo> & InTextureStreamingData)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337519)

Комментарий исходника

```
Set new texture streaming data.
```

<a id="sym-1378052"></a>

## UMaterialInterface::GetTextureDensity

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1507 · prototype

```
float UMaterialInterface::GetTextureDensity(FName TextureName,const struct FMeshUVChannelInfo & UVChannelData) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337521)

Комментарий исходника

```
Returns the density of a texture in (LocalSpace Unit / Texture). Used for texture streaming metrics.

@param TextureName			The name of the texture to get the data for.
@param UVChannelData			The mesh UV density in (LocalSpace Unit / UV Unit).
@return						The density, or zero if no data is available for this texture.
```

<a id="sym-1378053"></a>

## UMaterialInterface::GetTextureDensityWithCache

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1511 · function

```
float UMaterialInterface::GetTextureDensityWithCache(const FTextureSamplingInfo & TextureSamplingInfo,const FMeshUVChannelInfo & UVChannelData) const
```

AST · строки 1511–1511

```
1511 Возвращает 0.0f
```

<a id="sym-1378054"></a>

## UMaterialInterface::PreSave

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1514 · prototype

```
void UMaterialInterface::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337524)

<a id="sym-1378055"></a>

## UMaterialInterface::SortTextureStreamingData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1522 · prototype

```
void UMaterialInterface::SortTextureStreamingData(bool bForceSort,bool bFinalSort)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337516)

Комментарий исходника

```
Sort the texture streaming data by names to accelerate search. Only sorts if required.

@param bForceSort			If true, force the operation even though the data might be already sorted.
@param bFinalSort			If true, the means there won't be any other sort after. This allows to remove null entries (platform dependent).
```

<a id="sym-1378056"></a>

## UMaterialInterface::GetShaderTypes

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1534 · function

```
void UMaterialInterface::GetShaderTypes(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,TArray<FDebugShaderTypeInfo> & OutShaderInfo)
```

Границы Ctags · строки 1534–1534

```
1534 Пустое тело функции.
```

<a id="sym-1378057"></a>

## UMaterialInterface::FilterOutPlatformShadingModels

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1538 · prototype

```
void UMaterialInterface::FilterOutPlatformShadingModels(EShaderPlatform Platform,FMaterialShadingModelField & ShadingModels)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337529)

Комментарий исходника

```
Filter out ShadingModels field to a shader platform settings
```

<a id="sym-1378058"></a>

## UMaterialInterface::BuildQualityLevelRange

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1541 · prototype

```
FInt32Range UMaterialInterface::BuildQualityLevelRange(TOptional<EMaterialQualityLevel::Type> InQualityLevel)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337530)

Комментарий исходника

```
Helper function for building a Range from a given Quality Level
```

<a id="sym-1378059"></a>

## UMaterialInterface::BuildShaderPlatformRange

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1544 · prototype

```
FInt32Range UMaterialInterface::BuildShaderPlatformRange(TOptional<EShaderPlatform> InShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337531)

Комментарий исходника

```
Helper function for building a Range from a given Shader Platform
```

<a id="sym-1378060"></a>

## UMaterialInterface::GetFeatureLevelsToCompileForRendering

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1552 · prototype

```
uint32 UMaterialInterface::GetFeatureLevelsToCompileForRendering() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337505)

Комментарий исходника

```
Returns a bitfield indicating which feature levels should be compiled for rendering. GMaxRHIFeatureLevel is always present
```

<a id="sym-1378061"></a>

## UMaterialInterface::UpdateMaterialRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1554 · prototype

```
void UMaterialInterface::UpdateMaterialRenderProxy(FMaterialRenderProxy & Proxy)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337506)

<a id="sym-1378062"></a>

## UMaterialInterface::ShouldStripUnusedDefaultTextures

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1571 · prototype

```
bool UMaterialInterface::ShouldStripUnusedDefaultTextures()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337512)

Комментарий исходника

```
returns whether unused default textures should be removed during the cooking process.
```

<a id="sym-1378063"></a>

## UMaterialInterface::TryGetUsedTexturesInCookCache

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1574 · prototype

```
bool UMaterialInterface::TryGetUsedTexturesInCookCache(TArray<TObjectPtr<UObject>> & OutTextures)
```

Явное объявление · строки 1574–1574

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1378064"></a>

## UMaterialInterface::GetCookedCacheMaterialResources

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1577 · prototype

```
TArray<const FMaterialResource *,TInlineAllocator<4>> UMaterialInterface::GetCookedCacheMaterialResources() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337513)

Комментарий исходника

```
@return All FMaterialResources created during the cooking process.
```

<a id="sym-1378065"></a>

## UMaterialInterface::StripUnusedDefaultTextures

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1580 · prototype

```
void UMaterialInterface::StripUnusedDefaultTextures(const bool bInKeepProjectPrivateTextures)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337514)

Комментарий исходника

```
Removes all unused default textures based on the Cook Shader Compilation output.
```

<a id="sym-1378066"></a>

## UMaterialInterface::PostLoadDefaultMaterials

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1590 · prototype

```
void UMaterialInterface::PostLoadDefaultMaterials()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333785)

Комментарий исходника

```
Post loads all default materials.
```

<a id="sym-1378067"></a>

## UMaterialInterface::SetMarkTextureAsEditorStreamingPool

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1603 · prototype

```
void UMaterialInterface::SetMarkTextureAsEditorStreamingPool(bool bInMarkAsEditorStreamingPool)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337544)

Комментарий исходника

```
Set the bMarkAsEditorStreamingPool on all textures used by this MaterialInterface.
@param bInMarkAsEditorStreamingPool		Whether textures should only be counted for the Editor pool stats.
```

<a id="sym-1378068"></a>

## UE::MaterialInterface::Private::SerializeInlineShaderMaps

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1621 · prototype

```
void UE::MaterialInterface::Private::SerializeInlineShaderMaps(FArchive & Ar,TArray<FMaterialResource> & OutLoadedResources,const FName & SerializingAsset=NAME_None,const TMap<const ITargetPlatform *,TArray<FMaterialResourceForCooking>> * PlatformMaterialResourcesToSave=nullptr)
```

[Разбор связанной реализации](symbols-1334.md#sym-1333789)

Комментарий исходника

```
Helper function to serialize inline shader maps for the given material resources.
```

<a id="sym-1378069"></a>

## ProcessSerializedInlineShaderMaps

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1633 · prototype

```
void ProcessSerializedInlineShaderMaps(UMaterialInterface * Owner,TArray<FMaterialResource> & LoadedResources,TArray<FMaterialResource * > & OutMaterialResourcesLoaded)
```

Комментарий исходника

```
Helper function to process (register) serialized inline shader maps for the given material resources.
```

<a id="sym-1378070"></a>

## FindMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1636 · prototype

```
FMaterialResource * FindMaterialResource(const TArray<FMaterialResource * > & MaterialResources,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type QualityLevel,bool bAllowDefaultQuality)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378071"></a>

## FindMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1638 · prototype

```
FMaterialResource * FindMaterialResource(TArray<FMaterialResource * > & MaterialResources,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type QualityLevel,bool bAllowDefaultQuality)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378072"></a>

## FindMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1640 · prototype

```
FMaterialResource * FindMaterialResource(const TArray<FMaterialResource * > & MaterialResources,EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel,bool bAllowDefaultQuality)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378073"></a>

## FindMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1641 · prototype

```
FMaterialResource * FindMaterialResource(TArray<FMaterialResource * > & MaterialResources,EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel,bool bAllowDefaultQuality)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378074"></a>

## FindOrCreateMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1644 · prototype

```
FMaterialResource * FindOrCreateMaterialResource(TArray<FMaterialResource * > & MaterialResources,UMaterial * OwnerMaterial,UMaterialInstance * OwnerMaterialInstance,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type QualityLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378075"></a>

## FindOrCreateMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1650 · prototype

```
FMaterialResource * FindOrCreateMaterialResource(TArray<FMaterialResource * > & MaterialResources,UMaterial * OwnerMaterial,UMaterialInstance * OwnerMaterialInstance,EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378076"></a>

## FMaterialLayersFunctionsID::operator ==

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 37 · prototype

```
bool FMaterialLayersFunctionsID::operator ==(const FMaterialLayersFunctionsID & Reference) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335440)

<a id="sym-1378077"></a>

## FMaterialLayersFunctionsID::operator !=

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 38 · function

```
bool FMaterialLayersFunctionsID::operator !=(const FMaterialLayersFunctionsID & Reference) const
```

AST · строки 38–38

```
38 Возвращает !operator==(Reference)
```

<a id="sym-1378078"></a>

## FMaterialLayersFunctionsID::SerializeForDDC

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 40 · prototype

```
void FMaterialLayersFunctionsID::SerializeForDDC(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335441)

<a id="sym-1378079"></a>

## operator <<

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 42 · function

```
FMaterialLayersFunctionsID & operator <<(FArchive & Ar,FMaterialLayersFunctionsID & Ref)
```

Границы Ctags · строки 42–46

```
44 Вызывает Ref.SerializeForDDC(Ar)
45 Возвращает Ref
```

<a id="sym-1378080"></a>

## FMaterialLayersFunctionsID::UpdateHash

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 48 · prototype

```
void FMaterialLayersFunctionsID::UpdateHash(FXxHash64Builder & HashState) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335442)

<a id="sym-1378081"></a>

## FMaterialLayersFunctionsID::AppendKeyString

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 51 · prototype

```
void FMaterialLayersFunctionsID::AppendKeyString(FString & KeyString) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335443)

Комментарий исходника

```
TODO: Investigate whether this is really required given it is only used by FMaterialShaderMapId AND that one also uses UpdateHash
```

<a id="sym-1378082"></a>

## FMaterialLayersFunctionsID::Append

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 52 · prototype

```
void FMaterialLayersFunctionsID::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335444)

<a id="sym-1378083"></a>

## FMaterialLayersFunctionsEditorOnlyData::operator ==

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 91 · function

```
bool FMaterialLayersFunctionsEditorOnlyData::operator ==(const FMaterialLayersFunctionsEditorOnlyData & Other) const
```

AST · строки 91–100

```
93 Если (LayerStates != Other.LayerStates || LayerLinkStates != Other.LayerLinkStates || DeletedParentLayerGuids != Other.DeletedParentLayerGuids)
97   Возвращает false
99 Возвращает true
```

<a id="sym-1378084"></a>

## FMaterialLayersFunctionsEditorOnlyData::operator !=

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 102 · function

```
bool FMaterialLayersFunctionsEditorOnlyData::operator !=(const FMaterialLayersFunctionsEditorOnlyData & Other) const
```

AST · строки 102–105

```
104 Возвращает !operator==(Other)
```

<a id="sym-1378085"></a>

## FMaterialLayersFunctionsEditorOnlyData::Empty

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 109 · function

```
void FMaterialLayersFunctionsEditorOnlyData::Empty()
```

AST · строки 109–117

```
111 Вызывает LayerStates.Empty()
112 Вызывает LayerNames.Empty()
113 Вызывает RestrictToLayerRelatives.Empty()
114 Вызывает RestrictToBlendRelatives.Empty()
115 Вызывает LayerGuids.Empty()
116 Вызывает LayerLinkStates.Empty()
```

<a id="sym-1378086"></a>

## FMaterialLayersFunctionsEditorOnlyData::LinkAllLayersToParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 119 · prototype

```
void FMaterialLayersFunctionsEditorOnlyData::LinkAllLayersToParent()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335462)

<a id="sym-1378087"></a>

## FMaterialLayersFunctionsRuntimeData::FMaterialLayersFunctionsRuntimeData

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 145 · prototype

```
FMaterialLayersFunctionsRuntimeData::FMaterialLayersFunctionsRuntimeData()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378088"></a>

## FMaterialLayersFunctionsRuntimeData::FMaterialLayersFunctionsRuntimeData

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 146 · function

```
FMaterialLayersFunctionsRuntimeData::FMaterialLayersFunctionsRuntimeData(const FMaterialLayersFunctionsRuntimeData & Rhs)
```

AST · строки 146–150

```
147 Инициализирует — : Layers(Rhs.Layers) , Blends(Rhs.Blends) , LayerStackCache(Rhs.LayerStackCache)
150 Пустое тело функции.
```

<a id="sym-1378089"></a>

## FMaterialLayersFunctionsRuntimeData::FMaterialLayersFunctionsRuntimeData

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 152 · prototype

```
FMaterialLayersFunctionsRuntimeData::FMaterialLayersFunctionsRuntimeData(const FMaterialLayersFunctions & Rhs)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1378090"></a>

## FMaterialLayersFunctionsRuntimeData::operator =

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 154 · function

```
FMaterialLayersFunctionsRuntimeData & FMaterialLayersFunctionsRuntimeData::operator =(const FMaterialLayersFunctionsRuntimeData & Rhs)
```

Границы Ctags · строки 154–160

```
156 Записывает в Layers значение Rhs.Layers
157 Записывает в Blends значение Rhs.Blends
158 Записывает в LayerStackCache значение Rhs.LayerStackCache
159 Возвращает *this
```

<a id="sym-1378091"></a>

## FMaterialLayersFunctionsRuntimeData::operator =

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 162 · prototype

```
FMaterialLayersFunctionsRuntimeData & FMaterialLayersFunctionsRuntimeData::operator =(const FMaterialLayersFunctions & Rhs)
```

Явное объявление · строки 162–162

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1378092"></a>

## FMaterialLayersFunctionsRuntimeData::~FMaterialLayersFunctionsRuntimeData

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 164 · prototype

```
FMaterialLayersFunctionsRuntimeData::~FMaterialLayersFunctionsRuntimeData()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335445)

<a id="sym-1378093"></a>

## FMaterialLayersFunctionsRuntimeData::Empty

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 166 · function

```
void FMaterialLayersFunctionsRuntimeData::Empty()
```

AST · строки 166–171

```
168 Вызывает Layers.Empty()
169 Вызывает Blends.Empty()
170 Вызывает LayerStackCache.Reset()
```

<a id="sym-1378094"></a>

## FMaterialLayersFunctionsRuntimeData::operator ==

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 173 · function

```
bool FMaterialLayersFunctionsRuntimeData::operator ==(const FMaterialLayersFunctionsRuntimeData & Other) const
```

AST · строки 173–190

```
175 Если (Layers != Other.Layers || Blends != Other.Blends)
177   Возвращает false
180 Если (LayerStackCache || Other.LayerStackCache)
182   Если (!LayerStackCache || !Other.LayerStackCache || LayerStackCache->AvailableLayerPaths != Other.LayerStackCache->AvailableLayerPaths || LayerStackCache->AvailableBlendPaths != Other.LayerStackCache->AvailableBlendPaths)
186     Возвращает false
189 Возвращает true
```

<a id="sym-1378095"></a>

## FMaterialLayersFunctionsRuntimeData::operator !=

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 192 · function

```
bool FMaterialLayersFunctionsRuntimeData::operator !=(const FMaterialLayersFunctionsRuntimeData & Other) const
```

AST · строки 192–195

```
194 Возвращает !operator==(Other)
```

<a id="sym-1378096"></a>

## FMaterialLayersFunctionsRuntimeData::SerializeFromMismatchedTag

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 197 · prototype

```
bool FMaterialLayersFunctionsRuntimeData::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335446)

<a id="sym-1378097"></a>

## FMaterialLayersFunctionsRuntimeData::GetID

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 200 · prototype

```
const FMaterialLayersFunctionsID FMaterialLayersFunctionsRuntimeData::GetID(const FMaterialLayersFunctionsEditorOnlyData & EditorOnly) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335447)

<a id="sym-1378098"></a>

## FMaterialLayersFunctions::FMaterialLayersFunctions

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 231 · prototype

```
FMaterialLayersFunctions::FMaterialLayersFunctions()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378099"></a>

## FMaterialLayersFunctions::FMaterialLayersFunctions

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 232 · prototype

```
FMaterialLayersFunctions::FMaterialLayersFunctions(const FMaterialLayersFunctionsRuntimeData &)
```

Явное объявление · строки 232–232

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1378100"></a>

## FMaterialLayersFunctions::GetRuntime

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 234 · function

```
FMaterialLayersFunctionsRuntimeData & FMaterialLayersFunctions::GetRuntime()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 234–234

```
234 Возвращает *this
```

<a id="sym-1378101"></a>

## FMaterialLayersFunctions::GetRuntime

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 235 · function

```
const FMaterialLayersFunctionsRuntimeData & FMaterialLayersFunctions::GetRuntime() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 235–235

```
235 Возвращает *this
```

<a id="sym-1378102"></a>

## FMaterialLayersFunctions::Empty

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 240 · function

```
void FMaterialLayersFunctions::Empty()
```

AST · строки 240–246

```
242 Вызывает FMaterialLayersFunctionsRuntimeData::Empty()
243 Ветка препроцессора — #if WITH_EDITOR
244   Вызывает EditorOnly.Empty()
```

<a id="sym-1378103"></a>

## FMaterialLayersFunctions::IsEmpty

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 248 · function

```
bool FMaterialLayersFunctions::IsEmpty() const
```

AST · строки 248–248

```
248 Возвращает Layers.Num() == 0
```

<a id="sym-1378104"></a>

## FMaterialLayersFunctions::AddDefaultBackgroundLayer

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 251 · prototype

```
void FMaterialLayersFunctions::AddDefaultBackgroundLayer()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335452)

<a id="sym-1378105"></a>

## FMaterialLayersFunctions::AppendBlendedLayer

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 253 · prototype

```
int32 FMaterialLayersFunctions::AppendBlendedLayer()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335453)

<a id="sym-1378106"></a>

## FMaterialLayersFunctions::AddLayerCopy

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 255 · prototype

```
int32 FMaterialLayersFunctions::AddLayerCopy(const FMaterialLayersFunctionsRuntimeData & Source,const FMaterialLayersFunctionsEditorOnlyData & SourceEditorOnly,int32 SourceLayerIndex,bool bVisible,EMaterialLayerLinkState LinkState)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335454)

<a id="sym-1378107"></a>

## FMaterialLayersFunctions::AddLayerCopy

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 261 · function

```
int32 FMaterialLayersFunctions::AddLayerCopy(const FMaterialLayersFunctions & Source,int32 SourceLayerIndex,bool bVisible,EMaterialLayerLinkState LinkState)
```

Возвращает результат AddLayerCopy с аргументами Source, Source.EditorOnly, SourceLayerIndex, bVisible, LinkState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–267

```
266 Возвращает AddLayerCopy(Source, Source.EditorOnly, SourceLayerIndex, bVisible, LinkState)
```

<a id="sym-1378108"></a>

## FMaterialLayersFunctions::InsertLayerCopy

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 269 · prototype

```
void FMaterialLayersFunctions::InsertLayerCopy(const FMaterialLayersFunctionsRuntimeData & Source,const FMaterialLayersFunctionsEditorOnlyData & SourceEditorOnly,int32 SourceLayerIndex,EMaterialLayerLinkState LinkState,int32 LayerIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335455)

<a id="sym-1378109"></a>

## FMaterialLayersFunctions::InsertLayerCopy

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 275 · function

```
void FMaterialLayersFunctions::InsertLayerCopy(const FMaterialLayersFunctions & Source,int32 SourceLayerIndex,EMaterialLayerLinkState LinkState,int32 LayerIndex)
```

Возвращает результат InsertLayerCopy с аргументами Source, Source.EditorOnly, SourceLayerIndex, LinkState, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–281

```
280 Возвращает InsertLayerCopy(Source, Source.EditorOnly, SourceLayerIndex, LinkState, LayerIndex)
```

<a id="sym-1378110"></a>

## FMaterialLayersFunctions::RemoveBlendedLayerAt

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 283 · prototype

```
void FMaterialLayersFunctions::RemoveBlendedLayerAt(int32 Index)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335456)

<a id="sym-1378111"></a>

## FMaterialLayersFunctions::MoveBlendedLayer

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 285 · prototype

```
void FMaterialLayersFunctions::MoveBlendedLayer(int32 SrcLayerIndex,int32 DstLayerIndex)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335457)

<a id="sym-1378112"></a>

## FMaterialLayersFunctions::GetID

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 287 · function

```
const ID FMaterialLayersFunctions::GetID() const
```

Возвращает результат FMaterialLayersFunctionsRuntimeData::GetID с аргументами EditorOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает FMaterialLayersFunctionsRuntimeData::GetID(EditorOnly)
```

<a id="sym-1378113"></a>

## FMaterialLayersFunctions::GetStaticPermutationString

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 290 · prototype

```
FString FMaterialLayersFunctions::GetStaticPermutationString() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335448)

Комментарий исходника

```
Gets a string representation of the ID
```

<a id="sym-1378114"></a>

## FMaterialLayersFunctions::AppendStaticPermutationKey

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 291 · prototype

```
void FMaterialLayersFunctions::AppendStaticPermutationKey(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335449)

<a id="sym-1378115"></a>

## FMaterialLayersFunctions::UnlinkLayerFromParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 293 · prototype

```
void FMaterialLayersFunctions::UnlinkLayerFromParent(int32 Index)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335458)

<a id="sym-1378116"></a>

## FMaterialLayersFunctions::IsLayerLinkedToParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 294 · prototype

```
bool FMaterialLayersFunctions::IsLayerLinkedToParent(int32 Index) const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335459)

<a id="sym-1378117"></a>

## FMaterialLayersFunctions::RelinkLayersToParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 295 · prototype

```
void FMaterialLayersFunctions::RelinkLayersToParent()
```

[Разбор связанной реализации](symbols-1336.md#sym-1335460)

<a id="sym-1378118"></a>

## FMaterialLayersFunctions::HasAnyUnlinkedLayers

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 296 · prototype

```
bool FMaterialLayersFunctions::HasAnyUnlinkedLayers() const
```

[Разбор связанной реализации](symbols-1336.md#sym-1335461)

<a id="sym-1378119"></a>

## FMaterialLayersFunctions::ToggleBlendedLayerVisibility

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 298 · function

```
void FMaterialLayersFunctions::ToggleBlendedLayerVisibility(int32 Index)
```

AST · строки 298–304

```
300 Если (Index < 0)
301   Завершает вызов без значения
302 Вызывает check(EditorOnly.LayerStates.IsValidIndex(Index))
303 Записывает в EditorOnly.LayerStates[Index] значение !EditorOnly.LayerStates[Index]
```

<a id="sym-1378120"></a>

## FMaterialLayersFunctions::SetBlendedLayerVisibility

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 306 · function

```
void FMaterialLayersFunctions::SetBlendedLayerVisibility(int32 Index,bool InNewVisibility)
```

AST · строки 306–312

```
308 Если (Index < 0)
309   Завершает вызов без значения
310 Вызывает check(EditorOnly.LayerStates.IsValidIndex(Index))
311 Записывает в EditorOnly.LayerStates[Index] значение InNewVisibility
```

<a id="sym-1378121"></a>

## FMaterialLayersFunctions::GetLayerVisibility

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 314 · function

```
bool FMaterialLayersFunctions::GetLayerVisibility(int32 Index) const
```

AST · строки 314–320

```
316 Если (Index < 0)
317   Возвращает true
318 Вызывает check(EditorOnly.LayerStates.IsValidIndex(Index))
319 Возвращает EditorOnly.LayerStates[Index]
```

<a id="sym-1378122"></a>

## FMaterialLayersFunctions::GetLayerName

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 322 · function

```
FText FMaterialLayersFunctions::GetLayerName(int32 Counter) const
```

AST · строки 322–330

```
324 Объявляет — FText LayerName = FText::Format(LOCTEXT("LayerPrefix", "Layer {0}"), Counter);
325 Если (EditorOnly.LayerNames.IsValidIndex(Counter))
327   Записывает в LayerName значение EditorOnly.LayerNames[Counter]
329 Возвращает LayerName
```

<a id="sym-1378123"></a>

## FMaterialLayersFunctions::LinkAllLayersToParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 332 · function

```
void FMaterialLayersFunctions::LinkAllLayersToParent()
```

Передаёт управление EditorOnly.LinkAllLayersToParent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает EditorOnly.LinkAllLayersToParent()
```

<a id="sym-1378124"></a>

## FMaterialLayersFunctions::MatchesParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 337 · prototype

```
bool FMaterialLayersFunctions::MatchesParent(const FMaterialLayersFunctionsRuntimeData & Runtime,const FMaterialLayersFunctionsEditorOnlyData & EditorOnly,const FMaterialLayersFunctionsRuntimeData & ParentRuntime,const FMaterialLayersFunctionsEditorOnlyData & ParentEditorOnly)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335463)

<a id="sym-1378125"></a>

## FMaterialLayersFunctions::MatchesParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 342 · function

```
bool FMaterialLayersFunctions::MatchesParent(const FMaterialLayersFunctions & Parent) const
```

AST · строки 342–345

```
344 Возвращает MatchesParent(GetRuntime(), EditorOnly, Parent.GetRuntime(), Parent.EditorOnly)
```

<a id="sym-1378126"></a>

## FMaterialLayersFunctions::ResolveParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 347 · prototype

```
bool FMaterialLayersFunctions::ResolveParent(const FMaterialLayersFunctionsRuntimeData & ParentRuntime,const FMaterialLayersFunctionsEditorOnlyData & ParentEditorOnly,FMaterialLayersFunctionsRuntimeData & Runtime,FMaterialLayersFunctionsEditorOnlyData & EditorOnly,TArray<int32> & OutRemapLayerIndices)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335464)

<a id="sym-1378127"></a>

## FMaterialLayersFunctions::ResolveParent

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 353 · function

```
bool FMaterialLayersFunctions::ResolveParent(const FMaterialLayersFunctions & Parent,TArray<int32> & OutRemapLayerIndices)
```

AST · строки 353–356

```
355 Возвращает FMaterialLayersFunctions::ResolveParent(Parent.GetRuntime(), Parent.EditorOnly, GetRuntime(), EditorOnly, OutRemapLayerIndices)
```

<a id="sym-1378128"></a>

## FMaterialLayersFunctions::Validate

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 358 · prototype

```
void FMaterialLayersFunctions::Validate(const FMaterialLayersFunctionsRuntimeData & Runtime,const FMaterialLayersFunctionsEditorOnlyData & EditorOnly)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335465)

<a id="sym-1378129"></a>

## FMaterialLayersFunctions::Validate

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 360 · function

```
void FMaterialLayersFunctions::Validate()
```

AST · строки 360–363

```
362 Вызывает Validate(GetRuntime(), EditorOnly)
```

<a id="sym-1378130"></a>

## FMaterialLayersFunctions::SerializeLegacy

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 365 · prototype

```
void FMaterialLayersFunctions::SerializeLegacy(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335450)

<a id="sym-1378131"></a>

## FMaterialLayersFunctions::PostSerialize

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 369 · prototype

```
void FMaterialLayersFunctions::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1336.md#sym-1335451)

<a id="sym-1378132"></a>

## FMaterialLayersFunctions::operator ==

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 371 · function

```
bool FMaterialLayersFunctions::operator ==(const FMaterialLayersFunctions & Other) const
```

AST · строки 371–384

```
373 Если (!FMaterialLayersFunctionsRuntimeData::operator==(Other))
375   Возвращает false
377 Ветка препроцессора — #if WITH_EDITORONLY_DATA
378   Если (EditorOnly != Other.EditorOnly)
380     Возвращает false
383 Возвращает true
```

<a id="sym-1378133"></a>

## FMaterialLayersFunctions::operator !=

Source/Runtime/Engine/Public/Materials/MaterialLayersFunctions.h, строка 386 · function

```
bool FMaterialLayersFunctions::operator !=(const FMaterialLayersFunctions & Other) const
```

AST · строки 386–389

```
388 Возвращает !operator==(Other)
```

<a id="sym-1378134"></a>

## FMaterialOverrideNanite::GetOverrideMaterial

Source/Runtime/Engine/Public/Materials/MaterialOverrideNanite.h, строка 27 · function

```
UMaterialInterface * FMaterialOverrideNanite::GetOverrideMaterial() const
```

AST · строки 27–34

```
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Возвращает OverrideMaterialEditor
31   Ветка препроцессора — #else
32     Возвращает OverrideMaterial
```

<a id="sym-1378135"></a>

## FMaterialOverrideNanite::SetOverrideMaterial

Source/Runtime/Engine/Public/Materials/MaterialOverrideNanite.h, строка 37 · prototype

```
void FMaterialOverrideNanite::SetOverrideMaterial(UMaterialInterface * InMaterial,bool bInOverride)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337562)

Комментарий исходника

```
Setup the object directly.
```

<a id="sym-1378136"></a>

## FMaterialOverrideNanite::Serialize

Source/Runtime/Engine/Public/Materials/MaterialOverrideNanite.h, строка 40 · prototype

```
bool FMaterialOverrideNanite::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337561)

Комментарий исходника

```
Serialize function as declared in the TStructOpsTypeTraits.
```

<a id="sym-1378137"></a>

## FMaterialOverrideNanite::FixupLegacySoftReference

Source/Runtime/Engine/Public/Materials/MaterialOverrideNanite.h, строка 47 · prototype

```
bool FMaterialOverrideNanite::FixupLegacySoftReference(UObject * OptionalOwner=nullptr)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337559)

Комментарий исходника

```
Resolve and fixup anylegacy soft pointer. 
Call this from the owning object's PostLoad(). 
Returns true if any fixup was done.
```

<a id="sym-1378138"></a>

## FCollectionParameterBase::FCollectionParameterBase

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 27 · function

```
GENERATED_USTRUCT_BODY () FCollectionParameterBase::FCollectionParameterBase()
```

Передаёт управление FPlatformMisc::CreateGuid с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FPlatformMisc::CreateGuid(Id)
```

<a id="sym-1378139"></a>

## FCollectionScalarParameter::FCollectionScalarParameter

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 47 · function

```
GENERATED_USTRUCT_BODY () FCollectionScalarParameter::FCollectionScalarParameter()
```

AST · строки 47–51

```
48 Инициализирует — : DefaultValue(0.0f)
50 Записывает в ParameterName значение FName("Scalar")
```

<a id="sym-1378140"></a>

## FCollectionVectorParameter::FCollectionVectorParameter

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 63 · function

```
GENERATED_USTRUCT_BODY () FCollectionVectorParameter::FCollectionVectorParameter()
```

AST · строки 63–67

```
64 Инициализирует — : DefaultValue(ForceInitToZero)
66 Записывает в ParameterName значение FName("Vector")
```

<a id="sym-1378141"></a>

## UMaterialParameterCollection::SetScalarParameterDefaultValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 98 · prototype

```
bool UMaterialParameterCollection::SetScalarParameterDefaultValueByInfo(FCollectionScalarParameter ScalarParameter)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338842)

Комментарий исходника

```
Set the default value of a scalar parameter on the Material Parameter Collection asset itself by struct *
```

<a id="sym-1378142"></a>

## UMaterialParameterCollection::SetScalarParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 101 · prototype

```
bool UMaterialParameterCollection::SetScalarParameterDefaultValue(FName ParameterName,const float Value)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338843)

Комментарий исходника

```
Set the default value of a scalar parameter on the Material Parameter Collection asset itself by name *
```

<a id="sym-1378143"></a>

## UMaterialParameterCollection::SetVectorParameterDefaultValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 104 · prototype

```
bool UMaterialParameterCollection::SetVectorParameterDefaultValueByInfo(FCollectionVectorParameter VectorParameter)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338844)

Комментарий исходника

```
Set the default value of a vector parameter on the Material Parameter Collection asset itself by struct *
```

<a id="sym-1378144"></a>

## UMaterialParameterCollection::SetVectorParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 107 · prototype

```
bool UMaterialParameterCollection::SetVectorParameterDefaultValue(FName ParameterName,const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338845)

Комментарий исходника

```
Set the default value of a vector parameter on the Material Parameter Collection asset itself by name *
```

<a id="sym-1378145"></a>

## UMaterialParameterCollection::GetScalarParameterIndexByName

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 111 · prototype

```
int32 UMaterialParameterCollection::GetScalarParameterIndexByName(FName ParameterName) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338853)

Комментарий исходника

```
Get the index in the ScalarParameters array of the parameter matching the input parameter name, returns -1 if not found *
```

<a id="sym-1378146"></a>

## UMaterialParameterCollection::GetVectorParameterIndexByName

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 114 · prototype

```
int32 UMaterialParameterCollection::GetVectorParameterIndexByName(FName ParameterName) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338854)

Комментарий исходника

```
Get the index in the VectorParameters array of the parameter matching the input parameter name, returns -1 if not found *
```

<a id="sym-1378147"></a>

## UMaterialParameterCollection::GetScalarParameterNames

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 118 · prototype

```
TArray<FName> UMaterialParameterCollection::GetScalarParameterNames() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338855)

Комментарий исходника

```
Returns an array of the names of all the scalar parameters in this Material Parameter Collection *
```

<a id="sym-1378148"></a>

## UMaterialParameterCollection::GetVectorParameterNames

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 122 · prototype

```
TArray<FName> UMaterialParameterCollection::GetVectorParameterNames() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338856)

Комментарий исходника

```
Returns an array of the names of all the vector parameters in this Material Parameter Collection *
```

<a id="sym-1378149"></a>

## UMaterialParameterCollection::GetScalarParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 130 · prototype

```
float UMaterialParameterCollection::GetScalarParameterDefaultValue(FName ParameterName,bool & bParameterFound) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338857)

Комментарий исходника

```
Gets the default value of a scalar parameter from a material collection.
@param ParameterName - The name of the value to get the value of
@param bParameterFound - if a parameter with the input name was found
@returns the value of the parameter
```

<a id="sym-1378150"></a>

## UMaterialParameterCollection::GetVectorParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 138 · prototype

```
FLinearColor UMaterialParameterCollection::GetVectorParameterDefaultValue(FName ParameterName,bool & bParameterFound) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338858)

Комментарий исходника

```
Gets the default value of a scalar parameter from a material collection.
@param ParameterName - The name of the value to get the value of
@param bParameterFound - if a parameter with the input name was found
@returns the value of the parameter
```

<a id="sym-1378151"></a>

## UMaterialParameterCollection::GetBaseParameterCollection

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 142 · prototype

```
UMaterialParameterCollection * UMaterialParameterCollection::GetBaseParameterCollection() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338859)

Комментарий исходника

```
Gets the base Material Parameter Collection for this one. Returns nullptr if not set.
```

<a id="sym-1378152"></a>

## UMaterialParameterCollection::PreEditChange

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 147 · prototype

```
void UMaterialParameterCollection::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338846)

<a id="sym-1378153"></a>

## UMaterialParameterCollection::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 148 · prototype

```
void UMaterialParameterCollection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338847)

<a id="sym-1378154"></a>

## UMaterialParameterCollection::PostInitProperties

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 150 · prototype

```
void UMaterialParameterCollection::PostInitProperties()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338835)

<a id="sym-1378155"></a>

## UMaterialParameterCollection::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 151 · prototype

```
void UMaterialParameterCollection::PostLoad()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338836)

<a id="sym-1378156"></a>

## UMaterialParameterCollection::BeginDestroy

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 152 · prototype

```
void UMaterialParameterCollection::BeginDestroy()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338838)

<a id="sym-1378157"></a>

## UMaterialParameterCollection::CanBeInCluster

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 153 · function

```
bool UMaterialParameterCollection::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–153

```
153 Возвращает false
```

<a id="sym-1378158"></a>

## UMaterialParameterCollection::GetParameterName

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 157 · prototype

```
FName UMaterialParameterCollection::GetParameterName(const FGuid & Id) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338860)

Комментарий исходника

```
Finds a parameter name given an Id, returns NAME_None if the parameter was not found.
```

<a id="sym-1378159"></a>

## UMaterialParameterCollection::GetParameterId

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 160 · prototype

```
FGuid UMaterialParameterCollection::GetParameterId(FName ParameterName) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338861)

Комментарий исходника

```
Finds a parameter id given a name, returns the default guid if the parameter was not found.
```

<a id="sym-1378160"></a>

## UMaterialParameterCollection::GetParameterIndex

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 163 · prototype

```
void UMaterialParameterCollection::GetParameterIndex(const FGuid & Id,int32 & OutIndex,int32 & OutComponentIndex) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338862)

Комментарий исходника

```
Gets a vector and component index for the given parameter, used when compiling materials, to know where to access a certain parameter.
```

<a id="sym-1378161"></a>

## UMaterialParameterCollection::GetTotalVectorStorage

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 166 · prototype

```
int32 UMaterialParameterCollection::GetTotalVectorStorage() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338863)

Комментарий исходника

```
Returns total vector storage of the parameter collection, used for math involving OutIndex returned by GetParameterIndex above, when compiling materials.
```

<a id="sym-1378162"></a>

## UMaterialParameterCollection::GetParameterNames

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 169 · prototype

```
void UMaterialParameterCollection::GetParameterNames(TArray<FName> & OutParameterNames,bool bVectorParameters) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338864)

Комментарий исходника

```
Populates an array with either scalar or vector parameter names.
```

<a id="sym-1378163"></a>

## UMaterialParameterCollection::GetScalarParameterByName

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 172 · prototype

```
const FCollectionScalarParameter * UMaterialParameterCollection::GetScalarParameterByName(FName ParameterName) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338865)

Комментарий исходника

```
Utility to find a scalar parameter struct given a parameter name.  Returns NULL if not found.
```

<a id="sym-1378164"></a>

## UMaterialParameterCollection::GetVectorParameterByName

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 175 · prototype

```
const FCollectionVectorParameter * UMaterialParameterCollection::GetVectorParameterByName(FName ParameterName) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338866)

Комментарий исходника

```
Utility to find a vector parameter struct given a parameter name.  Returns NULL if not found.
```

<a id="sym-1378165"></a>

## UMaterialParameterCollection::GetUniformBufferStruct

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 178 · function

```
const FShaderParametersMetadata & UMaterialParameterCollection::GetUniformBufferStruct() const
```

Границы Ctags · строки 178–182

```
180 Вызывает check(UniformBufferStruct)
181 Возвращает *UniformBufferStruct
```

<a id="sym-1378166"></a>

## UMaterialParameterCollection::HasValidUniformBufferStruct

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 185 · function

```
bool UMaterialParameterCollection::HasValidUniformBufferStruct() const
```

Возвращает результат UniformBufferStruct.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает UniformBufferStruct.IsValid()
```

<a id="sym-1378167"></a>

## UMaterialParameterCollection::SetupWorldParameterCollectionInstances

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 191 · prototype

```
void UMaterialParameterCollection::SetupWorldParameterCollectionInstances()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338837)

Комментарий исходника

```
Create an instance for this collection in every world.
```

<a id="sym-1378168"></a>

## UMaterialParameterCollection::GetParameterData

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 193 · prototype

```
void UMaterialParameterCollection::GetParameterData(TArray<FVector4f> & ParameterData,const TMap<FName,float> * ScalarParameterInstanceOverrides,const TMap<FName,FLinearColor> * VectorParameterInstanceOverrides) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338869)

<a id="sym-1378169"></a>

## UMaterialParameterCollection::IsInstanceOf

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 195 · prototype

```
bool UMaterialParameterCollection::IsInstanceOf(const FGuid & CollectionStateId) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336960)

<a id="sym-1378170"></a>

## UMaterialParameterCollection::GetBaseParameterCollectionMemberName

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 198 · prototype

```
FName UMaterialParameterCollection::GetBaseParameterCollectionMemberName()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338848)

<a id="sym-1378171"></a>

## UMaterialParameterCollection::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 200 · prototype

```
UMaterialParameterCollection::DECLARE_MULTICAST_DELEGATE(FOnCollectionChanged)
```

Явное объявление · строки 200–200

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCollectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1378172"></a>

## UMaterialParameterCollection::OnCollectionChanged

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 201 · function

```
FOnCollectionChanged & UMaterialParameterCollection::OnCollectionChanged() const
```

Границы Ctags · строки 201–204

```
203 Возвращает CollectionChangedDelegate
```

<a id="sym-1378173"></a>

## UMaterialParameterCollection::FinishDestroy

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 208 · prototype

```
void UMaterialParameterCollection::FinishDestroy()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338841)

<a id="sym-1378174"></a>

## UMaterialParameterCollection::IsReadyForFinishDestroy

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 209 · prototype

```
bool UMaterialParameterCollection::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338840)

<a id="sym-1378175"></a>

## UMaterialParameterCollection::SanitizeParameters

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 212 · prototype

```
void UMaterialParameterCollection::SanitizeParameters(TArray<FCollectionParameterType> UMaterialParameterCollection::* CollectionParameters)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338851)

<a id="sym-1378176"></a>

## UMaterialParameterCollection::UpdateOverrides

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 214 · prototype

```
bool UMaterialParameterCollection::UpdateOverrides(UMaterialParameterCollection * BaseCollection)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338852)

<a id="sym-1378177"></a>

## UMaterialParameterCollection::CreateBufferStruct

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 243 · prototype

```
void UMaterialParameterCollection::CreateBufferStruct()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338867)

<a id="sym-1378178"></a>

## UMaterialParameterCollection::GetDefaultParameterData

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 246 · prototype

```
void UMaterialParameterCollection::GetDefaultParameterData(TArray<FVector4f> & ParameterData) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338868)

Комментарий исходника

```
Gets default values into data to be set on the uniform buffer.
```

<a id="sym-1378179"></a>

## UMaterialParameterCollection::UpdateDefaultResource

Source/Runtime/Engine/Public/Materials/MaterialParameterCollection.h, строка 248 · prototype

```
void UMaterialParameterCollection::UpdateDefaultResource(bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338870)

<a id="sym-1378180"></a>

## UMaterialParameterCollectionInstance::PostInitProperties

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 29 · prototype

```
void UMaterialParameterCollectionInstance::PostInitProperties()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338873)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1378181"></a>

## UMaterialParameterCollectionInstance::FinishDestroy

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 30 · prototype

```
void UMaterialParameterCollectionInstance::FinishDestroy()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338885)

<a id="sym-1378182"></a>

## UMaterialParameterCollectionInstance::SetCollection

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 34 · prototype

```
void UMaterialParameterCollectionInstance::SetCollection(UMaterialParameterCollection * InCollection,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338874)

Комментарий исходника

```
Initializes the instance with the collection it is based off of and the world it is owned by.
```

<a id="sym-1378183"></a>

## UMaterialParameterCollectionInstance::IsCollectionValid

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 36 · function

```
bool UMaterialParameterCollectionInstance::IsCollectionValid() const
```

Возвращает результат Collection.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Collection.IsValid()
```

<a id="sym-1378184"></a>

## UMaterialParameterCollectionInstance::SetScalarParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 39 · prototype

```
bool UMaterialParameterCollectionInstance::SetScalarParameterValue(FName ParameterName,float ParameterValue)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338875)

Комментарий исходника

```
Sets parameter value overrides, returns false if the parameter was not found.
```

<a id="sym-1378185"></a>

## UMaterialParameterCollectionInstance::SetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 40 · prototype

```
bool UMaterialParameterCollectionInstance::SetVectorParameterValue(FName ParameterName,const FLinearColor & ParameterValue)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338876)

<a id="sym-1378186"></a>

## UMaterialParameterCollectionInstance::SetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 41 · function

```
bool UMaterialParameterCollectionInstance::SetVectorParameterValue(FName ParameterName,const FVector & ParameterValue)
```

AST · строки 41–41

```
41 Возвращает SetVectorParameterValue(ParameterName, FLinearColor(ParameterValue))
```

<a id="sym-1378187"></a>

## UMaterialParameterCollectionInstance::SetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 42 · function

```
bool UMaterialParameterCollectionInstance::SetVectorParameterValue(FName ParameterName,const FVector4 & ParameterValue)
```

AST · строки 42–42

```
42 Возвращает SetVectorParameterValue(ParameterName, FLinearColor(ParameterValue))
```

<a id="sym-1378188"></a>

## UMaterialParameterCollectionInstance::GetScalarParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 45 · prototype

```
bool UMaterialParameterCollectionInstance::GetScalarParameterValue(FName ParameterName,float & OutParameterValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338877)

Комментарий исходника

```
Gets parameter values, returns false if the parameter was not found.
```

<a id="sym-1378189"></a>

## UMaterialParameterCollectionInstance::GetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 46 · prototype

```
bool UMaterialParameterCollectionInstance::GetVectorParameterValue(FName ParameterName,FLinearColor & OutParameterValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338878)

<a id="sym-1378190"></a>

## UMaterialParameterCollectionInstance::GetScalarParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 49 · prototype

```
bool UMaterialParameterCollectionInstance::GetScalarParameterValue(const FCollectionScalarParameter & Parameter,float & OutParameterValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338879)

Комментарий исходника

```
Alternate Get method for parameter values where the Collection parameter is provided
```

<a id="sym-1378191"></a>

## UMaterialParameterCollectionInstance::GetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 50 · prototype

```
bool UMaterialParameterCollectionInstance::GetVectorParameterValue(const FCollectionVectorParameter & Parameter,FLinearColor & OutParameterValue) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338880)

<a id="sym-1378192"></a>

## UMaterialParameterCollectionInstance::GetResource

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 52 · function

```
class:FMaterialParameterCollectionInstanceResource * UMaterialParameterCollectionInstance::GetResource()
```

AST · строки 52–55

```
54 Возвращает Resource
```

<a id="sym-1378193"></a>

## UMaterialParameterCollectionInstance::GetCollection

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 57 · function

```
const UMaterialParameterCollection * UMaterialParameterCollectionInstance::GetCollection() const
```

Возвращает результат Collection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Collection.Get()
```

<a id="sym-1378194"></a>

## UMaterialParameterCollectionInstance::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 63 · prototype

```
UMaterialParameterCollectionInstance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnScalarParameterUpdated,ScalarParameterUpdate)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScalarParameterUpdated,ScalarParameterUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1378195"></a>

## UMaterialParameterCollectionInstance::OnScalarParameterUpdated

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 64 · function

```
FOnScalarParameterUpdated & UMaterialParameterCollectionInstance::OnScalarParameterUpdated()
```

Границы Ctags · строки 64–67

```
66 Возвращает ScalarParameterUpdatedDelegate
```

<a id="sym-1378196"></a>

## UMaterialParameterCollectionInstance::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 70 · prototype

```
UMaterialParameterCollectionInstance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVectorParameterUpdated,VectorParameterUpdate)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVectorParameterUpdated,VectorParameterUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1378197"></a>

## UMaterialParameterCollectionInstance::OnVectorParameterUpdated

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 71 · function

```
FOnVectorParameterUpdated & UMaterialParameterCollectionInstance::OnVectorParameterUpdated()
```

Границы Ctags · строки 71–74

```
73 Возвращает VectorParameterUpdatedDelegate
```

<a id="sym-1378198"></a>

## UMaterialParameterCollectionInstance::UpdateRenderState

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 76 · prototype

```
void UMaterialParameterCollectionInstance::UpdateRenderState(bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338881)

<a id="sym-1378199"></a>

## UMaterialParameterCollectionInstance::DeferredUpdateRenderState

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 78 · prototype

```
void UMaterialParameterCollectionInstance::DeferredUpdateRenderState(bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338882)

<a id="sym-1378200"></a>

## UMaterialParameterCollectionInstance::ForceReturnToDefaultValues

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 80 · prototype

```
void UMaterialParameterCollectionInstance::ForceReturnToDefaultValues()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338883)

<a id="sym-1378201"></a>

## UMaterialParameterCollectionInstance::GetParameterData

Source/Runtime/Engine/Public/Materials/MaterialParameterCollectionInstance.h, строка 110 · prototype

```
void UMaterialParameterCollectionInstance::GetParameterData(TArray<FVector4f> & ParameterData) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338884)

Комментарий исходника

```
Boils down the instance overrides and default values into data to be set on the uniform buffer.
```

<a id="sym-1378202"></a>

## FMaterialParameterInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 35 · prototype

```
FMaterialParameterInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1378203"></a>

## FMaterialParameterInfo::FMaterialParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 48 · function

```
FMaterialParameterInfo::FMaterialParameterInfo(const TCHAR * InName,EMaterialParameterAssociation InAssociation=EMaterialParameterAssociation::GlobalParameter,int32 InIndex=INDEX_NONE)
```

AST · строки 48–53

```
49 Инициализирует — : Name(InName) , Association(InAssociation) , Index(InIndex)
52 Пустое тело функции.
```

<a id="sym-1378204"></a>

## FMaterialParameterInfo::FMaterialParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 54 · function

```
FMaterialParameterInfo::FMaterialParameterInfo(FName InName=FName (),EMaterialParameterAssociation InAssociation=EMaterialParameterAssociation::GlobalParameter,int32 InIndex=INDEX_NONE)
```

AST · строки 54–59

```
55 Инициализирует — : Name(InName) , Association(InAssociation) , Index(InIndex)
58 Пустое тело функции.
```

<a id="sym-1378205"></a>

## FMaterialParameterInfo::FMaterialParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 61 · prototype

```
FMaterialParameterInfo::FMaterialParameterInfo(const struct FMemoryImageMaterialParameterInfo & Rhs)
```

[Разбор связанной реализации](symbols-1379.md#sym-1378232)

<a id="sym-1378206"></a>

## FMaterialParameterInfo::AppendString

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 63 · prototype

```
void FMaterialParameterInfo::AppendString(FString & Out) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338254)

<a id="sym-1378207"></a>

## FMaterialParameterInfo::Append

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 64 · prototype

```
void FMaterialParameterInfo::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338255)

<a id="sym-1378208"></a>

## FMaterialParameterInfo::ToString

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 65 · function

```
FString FMaterialParameterInfo::ToString() const
```

AST · строки 65–70

```
67 Объявляет — FString Out;
68 Вызывает AppendString(Out)
69 Возвращает Out
```

<a id="sym-1378209"></a>

## operator <<

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 72 · function

```
FArchive & operator <<(FArchive & Ar,FMaterialParameterInfo & Ref)
```

Границы Ctags · строки 72–76

```
74 Операция — Ar << Ref.Name << Ref.Association << Ref.Index
75 Возвращает Ar
```

<a id="sym-1378210"></a>

## FMaterialParameterInfo::RemapLayerIndex

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 78 · prototype

```
bool FMaterialParameterInfo::RemapLayerIndex(TArrayView<const int32> IndexRemap,FMaterialParameterInfo & OutResult) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338256)

<a id="sym-1378211"></a>

## operator ==

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 80 · function

```
bool operator ==(const FMaterialParameterInfo & Lhs,const FMaterialParameterInfo & Rhs)
```

AST · строки 80–83

```
82 Возвращает Lhs.Name.IsEqual(Rhs.Name) && Lhs.Association == Rhs.Association && Lhs.Index == Rhs.Index
```

<a id="sym-1378212"></a>

## operator !=

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 85 · function

```
bool operator !=(const FMaterialParameterInfo & Lhs,const FMaterialParameterInfo & Rhs)
```

AST · строки 85–88

```
87 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1378213"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 90 · function

```
uint32 GetTypeHash(const FMaterialParameterInfo & Value)
```

AST · строки 90–93

```
92 Возвращает HashCombine(HashCombine(GetTypeHash(NameToScriptName(Value.Name)), Value.Index), (uint32)Value.Association)
```

<a id="sym-1378214"></a>

## FMemoryImageMaterialParameterInfo::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 98 · prototype

```
FMemoryImageMaterialParameterInfo::DECLARE_TYPE_LAYOUT(FMemoryImageMaterialParameterInfo,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1378215"></a>

## FMemoryImageMaterialParameterInfo::FMemoryImageMaterialParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 100 · function

```
FMemoryImageMaterialParameterInfo::FMemoryImageMaterialParameterInfo(const TCHAR * InName,EMaterialParameterAssociation InAssociation=EMaterialParameterAssociation::GlobalParameter,int32 InIndex=INDEX_NONE)
```

AST · строки 100–104

```
101 Инициализирует — : Name(NameToScriptName(FName(InName))) , Index(InIndex) , Association(InAssociation)
104 Пустое тело функции.
```

<a id="sym-1378216"></a>

## FMemoryImageMaterialParameterInfo::FMemoryImageMaterialParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 106 · function

```
FMemoryImageMaterialParameterInfo::FMemoryImageMaterialParameterInfo(const FName & InName,EMaterialParameterAssociation InAssociation=EMaterialParameterAssociation::GlobalParameter,int32 InIndex=INDEX_NONE)
```

AST · строки 106–110

```
107 Инициализирует — : Name(NameToScriptName(InName)) , Index(InIndex) , Association(InAssociation)
110 Пустое тело функции.
```

<a id="sym-1378217"></a>

## FMemoryImageMaterialParameterInfo::FMemoryImageMaterialParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 112 · function

```
FMemoryImageMaterialParameterInfo::FMemoryImageMaterialParameterInfo(const FScriptName & InName=FScriptName (),EMaterialParameterAssociation InAssociation=EMaterialParameterAssociation::GlobalParameter,int32 InIndex=INDEX_NONE)
```

AST · строки 112–116

```
113 Инициализирует — : Name(InName) , Index(InIndex) , Association(InAssociation)
116 Пустое тело функции.
```

<a id="sym-1378218"></a>

## FMemoryImageMaterialParameterInfo::FMemoryImageMaterialParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 118 · function

```
FMemoryImageMaterialParameterInfo::FMemoryImageMaterialParameterInfo(const FMaterialParameterInfo & Rhs)
```

AST · строки 118–122

```
119 Инициализирует — : Name(NameToScriptName(Rhs.Name)) , Index(Rhs.Index) , Association(Rhs.Association)
122 Пустое тело функции.
```

<a id="sym-1378219"></a>

## FMemoryImageMaterialParameterInfo::GetName

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 124 · function

```
FName FMemoryImageMaterialParameterInfo::GetName() const
```

Возвращает результат ScriptNameToName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает ScriptNameToName(Name)
```

<a id="sym-1378220"></a>

## operator <<

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 126 · function

```
FArchive & operator <<(FArchive & Ar,FMemoryImageMaterialParameterInfo & Ref)
```

Границы Ctags · строки 126–132

```
128 Объявляет — FName RefName = ScriptNameToName(Ref.Name);
129 Операция — Ar << RefName << Ref.Association << Ref.Index
130 Записывает в Ref.Name значение NameToScriptName(RefName)
131 Возвращает Ar
```

<a id="sym-1378221"></a>

## FMemoryImageMaterialParameterInfo::RemapLayerIndex

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 134 · prototype

```
bool FMemoryImageMaterialParameterInfo::RemapLayerIndex(TArrayView<const int32> IndexRemap,FMemoryImageMaterialParameterInfo & OutResult) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338257)

<a id="sym-1378222"></a>

## FMemoryImageMaterialParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 136 · prototype

```
FMemoryImageMaterialParameterInfo::LAYOUT_FIELD(FScriptName,Name)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1378223"></a>

## FMemoryImageMaterialParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 137 · prototype

```
FMemoryImageMaterialParameterInfo::LAYOUT_FIELD(int32,Index)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1378224"></a>

## FMemoryImageMaterialParameterInfo::LAYOUT_FIELD

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 138 · prototype

```
FMemoryImageMaterialParameterInfo::LAYOUT_FIELD(TEnumAsByte<EMaterialParameterAssociation>,Association)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1378225"></a>

## operator ==

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 140 · function

```
bool operator ==(const FMemoryImageMaterialParameterInfo & Lhs,const FMemoryImageMaterialParameterInfo & Rhs)
```

AST · строки 140–143

```
142 Возвращает Lhs.Name == Rhs.Name && Lhs.Association == Rhs.Association && Lhs.Index == Rhs.Index
```

<a id="sym-1378226"></a>

## operator !=

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 145 · function

```
bool operator !=(const FMemoryImageMaterialParameterInfo & Lhs,const FMemoryImageMaterialParameterInfo & Rhs)
```

AST · строки 145–148

```
147 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1378227"></a>

## operator ==

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 150 · function

```
bool operator ==(const FMaterialParameterInfo & Lhs,const FMemoryImageMaterialParameterInfo & Rhs)
```

AST · строки 150–153

```
152 Возвращает Lhs.Name == Rhs.Name && Lhs.Index == Rhs.Index && Lhs.Association == Rhs.Association
```

<a id="sym-1378228"></a>

## operator !=

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 155 · function

```
bool operator !=(const FMaterialParameterInfo & Lhs,const FMemoryImageMaterialParameterInfo & Rhs)
```

AST · строки 155–158

```
157 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1378229"></a>

## operator ==

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 160 · function

```
bool operator ==(const FMemoryImageMaterialParameterInfo & Lhs,const FMaterialParameterInfo & Rhs)
```

AST · строки 160–163

```
162 Возвращает Lhs.Name == Rhs.Name && Lhs.Index == Rhs.Index && Lhs.Association == Rhs.Association
```

<a id="sym-1378230"></a>

## operator !=

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 165 · function

```
bool operator !=(const FMemoryImageMaterialParameterInfo & Lhs,const FMaterialParameterInfo & Rhs)
```

AST · строки 165–168

```
167 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1378231"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 170 · function

```
uint32 GetTypeHash(const FMemoryImageMaterialParameterInfo & Value)
```

AST · строки 170–173

```
172 Возвращает HashCombine(HashCombine(GetTypeHash(Value.Name), Value.Index), (uint32)Value.Association)
```

<a id="sym-1378232"></a>

## FMaterialParameterInfo::FMaterialParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 176 · function

```
FMaterialParameterInfo::FMaterialParameterInfo(const struct FMemoryImageMaterialParameterInfo & Rhs)
```

AST · строки 176–181

```
177 Инициализирует — : Name(ScriptNameToName(Rhs.Name)) , Association(Rhs.Association) , Index(Rhs.Index)
180 Пустое тело функции.
```

<a id="sym-1378233"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 208 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(EMaterialParameterType)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1378234"></a>

## IsNumericMaterialParameter

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 214 · function

```
bool IsNumericMaterialParameter(EMaterialParameterType InType)
```

AST · строки 214–225

```
216 Выбор ветви — switch (InType)
218   Ветка EMaterialParameterType::Scalar
219   Ветка EMaterialParameterType::Vector
220   Ветка EMaterialParameterType::DoubleVector
221     Возвращает true
222   Ветка default
223     Возвращает false
```

<a id="sym-1378235"></a>

## IsStaticMaterialParameter

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 227 · function

```
bool IsStaticMaterialParameter(EMaterialParameterType InType)
```

AST · строки 227–237

```
229 Выбор ветви — switch (InType)
231   Ветка EMaterialParameterType::StaticSwitch
232   Ветка EMaterialParameterType::StaticComponentMask
233     Возвращает true
234   Ветка default
235     Возвращает false
```

<a id="sym-1378236"></a>

## GetShaderValueType

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 239 · prototype

```
UE::Shader::FType GetShaderValueType(EMaterialParameterType Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378237"></a>

## GetStaticMaterialParameterTypeEnum

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 241 · function

```
const UEnum * GetStaticMaterialParameterTypeEnum()
```

AST · строки 241–246

```
243 Объявляет — const UEnum* Enum = StaticEnum<EMaterialParameterType>();
244 Вызывает check(Enum)
245 Возвращает Enum
```

<a id="sym-1378238"></a>

## MaterialParameterTypeToString

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 248 · function

```
FString MaterialParameterTypeToString(EMaterialParameterType Type)
```

AST · строки 248–252

```
250 Объявляет — const UEnum* Enum = GetStaticMaterialParameterTypeEnum();
251 Возвращает Enum->GetNameStringByValue(int64(Type))
```

<a id="sym-1378239"></a>

## GetMaterialParameterTypeFromString

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 254 · function

```
EMaterialParameterType GetMaterialParameterTypeFromString(FString TypeName)
```

AST · строки 254–258

```
256 Объявляет — const UEnum* Enum = GetStaticMaterialParameterTypeEnum();
257 Возвращает static_cast<EMaterialParameterType>(Enum->GetValueByName(FName(TypeName)))
```

<a id="sym-1378240"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 269 · prototype

```
ENUM_CLASS_FLAGS(EMaterialGetParameterValueFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1378241"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 276 · prototype

```
ENUM_CLASS_FLAGS(EMaterialSetParameterValueFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1378242"></a>

## FParameterChannelNames::FParameterChannelNames

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 283 · prototype

```
GENERATED_USTRUCT_BODY () FParameterChannelNames::FParameterChannelNames()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378243"></a>

## FParameterChannelNames::FParameterChannelNames

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 284 · function

```
FParameterChannelNames::FParameterChannelNames(const FText & InR,const FText & InG,const FText & InB,const FText & InA)
```

AST · строки 284–284

```
284 Инициализирует — : R(InR), G(InG), B(InB), A(InA)
284 Пустое тело функции.
```

<a id="sym-1378244"></a>

## FParameterChannelNames::operator ==

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 298 · function

```
bool FParameterChannelNames::operator ==(const FParameterChannelNames & Other) const
```

AST · строки 298–301

```
300 Возвращает R.EqualTo(Other.R) && G.EqualTo(Other.G) && B.EqualTo(Other.B) && A.EqualTo(Other.A)
```

<a id="sym-1378245"></a>

## FStaticComponentMaskValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 307 · prototype

```
FStaticComponentMaskValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1378246"></a>

## FStaticComponentMaskValue::FStaticComponentMaskValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 309 · function

```
FStaticComponentMaskValue::FStaticComponentMaskValue()
```

AST · строки 309–309

```
309 Инициализирует — : R(false), G(false), B(false), A(false)
309 Пустое тело функции.
```

<a id="sym-1378247"></a>

## FStaticComponentMaskValue::FStaticComponentMaskValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 310 · function

```
FStaticComponentMaskValue::FStaticComponentMaskValue(bool InR,bool InG,bool InB,bool InA)
```

AST · строки 310–310

```
310 Инициализирует — : R(InR), G(InG), B(InB), A(InA)
310 Пустое тело функции.
```

<a id="sym-1378248"></a>

## FStaticComponentMaskValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 324 · function

```
bool FStaticComponentMaskValue::operator ==(const FStaticComponentMaskValue & Other) const
```

AST · строки 324–327

```
326 Возвращает R == Other.R && G == Other.G && B == Other.B && A == Other.A
```

<a id="sym-1378249"></a>

## FMaterialTextureValue::GetTypeName

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 332 · function

```
FName FMaterialTextureValue::GetTypeName()
```

Возвращает результат TEXT с аргументами "FMaterialTextureValue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–332

```
332 Возвращает TEXT("FMaterialTextureValue")
```

<a id="sym-1378250"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 343 · function

```
FMaterialParameterValue::FMaterialParameterValue()
```

AST · строки 343–343

```
343 Инициализирует — : Type(EMaterialParameterType::None)
343 Пустое тело функции.
```

<a id="sym-1378251"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 344 · function

```
FMaterialParameterValue::FMaterialParameterValue(float InValue)
```

AST · строки 344–344

```
344 Инициализирует — : Type(EMaterialParameterType::Scalar)
344 Записывает в Float[0] значение InValue
```

<a id="sym-1378252"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 345 · function

```
FMaterialParameterValue::FMaterialParameterValue(const FLinearColor & InValue)
```

AST · строки 345–345

```
345 Инициализирует — : Type(EMaterialParameterType::Vector)
345 Записывает в Float[0] значение InValue.R
345 Записывает в Float[1] значение InValue.G
345 Записывает в Float[2] значение InValue.B
345 Записывает в Float[3] значение InValue.A
```

<a id="sym-1378253"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 346 · function

```
FMaterialParameterValue::FMaterialParameterValue(const FVector3f & InValue)
```

AST · строки 346–346

```
346 Инициализирует — : Type(EMaterialParameterType::Vector)
346 Записывает в Float[0] значение InValue.X
346 Записывает в Float[1] значение InValue.Y
346 Записывает в Float[2] значение InValue.Z
346 Записывает в Float[3] значение 0.0f
```

<a id="sym-1378254"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 347 · function

```
FMaterialParameterValue::FMaterialParameterValue(const FVector4d & InValue)
```

AST · строки 347–347

```
347 Инициализирует — : Type(EMaterialParameterType::DoubleVector)
347 Записывает в Double[0] значение InValue.X
347 Записывает в Double[1] значение InValue.Y
347 Записывает в Double[2] значение InValue.Z
347 Записывает в Double[3] значение InValue.W
```

<a id="sym-1378255"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 348 · function

```
FMaterialParameterValue::FMaterialParameterValue(UTexture * InValue)
```

AST · строки 348–348

```
348 Инициализирует — : Type(EMaterialParameterType::Texture)
348 Записывает в Texture значение InValue
```

<a id="sym-1378256"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 349 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<UTexture> & InValue)
```

AST · строки 349–349

```
349 Инициализирует — : Type(EMaterialParameterType::Texture)
349 Записывает в Texture значение InValue
```

<a id="sym-1378257"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 350 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<UTextureCollection> & InValue)
```

AST · строки 350–350

```
350 Инициализирует — : Type(EMaterialParameterType::TextureCollection)
350 Записывает в TextureCollection значение InValue
```

<a id="sym-1378258"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 351 · function

```
FMaterialParameterValue::FMaterialParameterValue(URuntimeVirtualTexture * InValue)
```

AST · строки 351–351

```
351 Инициализирует — : Type(EMaterialParameterType::RuntimeVirtualTexture)
351 Записывает в RuntimeVirtualTexture значение InValue
```

<a id="sym-1378259"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 352 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<URuntimeVirtualTexture> & InValue)
```

AST · строки 352–352

```
352 Инициализирует — : Type(EMaterialParameterType::RuntimeVirtualTexture)
352 Записывает в RuntimeVirtualTexture значение InValue
```

<a id="sym-1378260"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 353 · function

```
FMaterialParameterValue::FMaterialParameterValue(USparseVolumeTexture * InValue)
```

AST · строки 353–353

```
353 Инициализирует — : Type(EMaterialParameterType::SparseVolumeTexture)
353 Записывает в SparseVolumeTexture значение InValue
```

<a id="sym-1378261"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 354 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<USparseVolumeTexture> & InValue)
```

AST · строки 354–354

```
354 Инициализирует — : Type(EMaterialParameterType::SparseVolumeTexture)
354 Записывает в SparseVolumeTexture значение InValue
```

<a id="sym-1378262"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 355 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<UMaterialParameterCollection> & InValue)
```

AST · строки 355–355

```
355 Инициализирует — : Type(EMaterialParameterType::ParameterCollection)
355 Записывает в ParameterCollection значение InValue
```

<a id="sym-1378263"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 359 · function

```
FMaterialParameterValue::FMaterialParameterValue(const UTexture * InValue)
```

AST · строки 359–359

```
359 Инициализирует — : Type(EMaterialParameterType::Texture)
359 Записывает в Texture значение const_cast<UTexture*>(InValue)
```

<a id="sym-1378264"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 360 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<const UTexture> & InValue)
```

AST · строки 360–360

```
360 Инициализирует — : Type(EMaterialParameterType::Texture)
360 Записывает в Texture значение const_cast<UTexture*>(InValue.Get())
```

<a id="sym-1378265"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 361 · function

```
FMaterialParameterValue::FMaterialParameterValue(const UTextureCollection * InValue)
```

AST · строки 361–361

```
361 Инициализирует — : Type(EMaterialParameterType::TextureCollection)
361 Записывает в TextureCollection значение const_cast<UTextureCollection*>(InValue)
```

<a id="sym-1378266"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 362 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<const UTextureCollection> & InValue)
```

AST · строки 362–362

```
362 Инициализирует — : Type(EMaterialParameterType::TextureCollection)
362 Записывает в TextureCollection значение const_cast<UTextureCollection*>(InValue.Get())
```

<a id="sym-1378267"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 363 · function

```
FMaterialParameterValue::FMaterialParameterValue(const URuntimeVirtualTexture * InValue)
```

AST · строки 363–363

```
363 Инициализирует — : Type(EMaterialParameterType::RuntimeVirtualTexture)
363 Записывает в RuntimeVirtualTexture значение const_cast<URuntimeVirtualTexture*>(InValue)
```

<a id="sym-1378268"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 364 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<const URuntimeVirtualTexture> & InValue)
```

AST · строки 364–364

```
364 Инициализирует — : Type(EMaterialParameterType::RuntimeVirtualTexture)
364 Записывает в RuntimeVirtualTexture значение const_cast<URuntimeVirtualTexture*>(InValue.Get())
```

<a id="sym-1378269"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 365 · function

```
FMaterialParameterValue::FMaterialParameterValue(const USparseVolumeTexture * InValue)
```

AST · строки 365–365

```
365 Инициализирует — : Type(EMaterialParameterType::SparseVolumeTexture)
365 Записывает в SparseVolumeTexture значение const_cast<USparseVolumeTexture*>(InValue)
```

<a id="sym-1378270"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 366 · function

```
FMaterialParameterValue::FMaterialParameterValue(const TObjectPtr<const USparseVolumeTexture> & InValue)
```

AST · строки 366–366

```
366 Инициализирует — : Type(EMaterialParameterType::SparseVolumeTexture)
366 Записывает в SparseVolumeTexture значение const_cast<USparseVolumeTexture*>(InValue.Get())
```

<a id="sym-1378271"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 367 · function

```
FMaterialParameterValue::FMaterialParameterValue(const UMaterialParameterCollection * InValue)
```

AST · строки 367–367

```
367 Инициализирует — : Type(EMaterialParameterType::ParameterCollection)
367 Записывает в ParameterCollection значение const_cast<UMaterialParameterCollection*>(InValue)
```

<a id="sym-1378272"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 369 · function

```
FMaterialParameterValue::FMaterialParameterValue(UFont * InValue,int32 InPage)
```

AST · строки 369–369

```
369 Инициализирует — : Type(EMaterialParameterType::Font)
369 Записывает в Font.Value значение InValue
369 Записывает в Font.Page значение InPage
```

<a id="sym-1378273"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 370 · function

```
FMaterialParameterValue::FMaterialParameterValue(bool InValue)
```

AST · строки 370–370

```
370 Инициализирует — : Type(EMaterialParameterType::StaticSwitch)
370 Записывает в Bool[0] значение InValue
```

<a id="sym-1378274"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 371 · function

```
FMaterialParameterValue::FMaterialParameterValue(const FStaticComponentMaskValue & InValue)
```

AST · строки 371–371

```
371 Инициализирует — : Type(EMaterialParameterType::StaticComponentMask)
371 Записывает в Bool[0] значение InValue.R
371 Записывает в Bool[1] значение InValue.G
371 Записывает в Bool[2] значение InValue.B
371 Записывает в Bool[3] значение InValue.A
```

<a id="sym-1378275"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 372 · function

```
FMaterialParameterValue::FMaterialParameterValue(bool bMaskR,bool bMaskG,bool bMaskB,bool bMaskA)
```

AST · строки 372–372

```
372 Инициализирует — : Type(EMaterialParameterType::StaticComponentMask)
372 Записывает в Bool[0] значение bMaskR
372 Записывает в Bool[1] значение bMaskG
372 Записывает в Bool[2] значение bMaskB
372 Записывает в Bool[3] значение bMaskA
```

<a id="sym-1378276"></a>

## FMaterialParameterValue::FMaterialParameterValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 373 · prototype

```
FMaterialParameterValue::FMaterialParameterValue(EMaterialParameterType Type,const UE::Shader::FValue & InValue)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338249)

<a id="sym-1378277"></a>

## FMaterialParameterValue::AsScalar

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 375 · function

```
float FMaterialParameterValue::AsScalar() const
```

AST · строки 375–375

```
375 Вызывает check(Type == EMaterialParameterType::Scalar)
375 Возвращает Float[0]
```

<a id="sym-1378278"></a>

## FMaterialParameterValue::AsLinearColor

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 376 · function

```
FLinearColor FMaterialParameterValue::AsLinearColor() const
```

AST · строки 376–376

```
376 Вызывает check(Type == EMaterialParameterType::Vector)
376 Возвращает FLinearColor(Float[0], Float[1], Float[2], Float[3])
```

<a id="sym-1378279"></a>

## FMaterialParameterValue::AsVector4d

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 377 · function

```
FVector4d FMaterialParameterValue::AsVector4d() const
```

AST · строки 377–377

```
377 Вызывает check(Type == EMaterialParameterType::DoubleVector)
377 Возвращает FVector4d(Double[0], Double[1], Double[2], Double[3])
```

<a id="sym-1378280"></a>

## FMaterialParameterValue::AsStaticSwitch

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 378 · function

```
bool FMaterialParameterValue::AsStaticSwitch() const
```

AST · строки 378–378

```
378 Вызывает check(Type == EMaterialParameterType::StaticSwitch)
378 Возвращает Bool[0]
```

<a id="sym-1378281"></a>

## FMaterialParameterValue::AsStaticComponentMask

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 379 · function

```
FStaticComponentMaskValue FMaterialParameterValue::AsStaticComponentMask() const
```

AST · строки 379–379

```
379 Вызывает check(Type == EMaterialParameterType::StaticComponentMask)
379 Возвращает FStaticComponentMaskValue(Bool[0], Bool[1], Bool[2], Bool[3])
```

<a id="sym-1378282"></a>

## FMaterialParameterValue::AsShaderValue

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 380 · prototype

```
UE::Shader::FValue FMaterialParameterValue::AsShaderValue() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338250)

<a id="sym-1378283"></a>

## FMaterialParameterValue::AsTextureObject

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 381 · prototype

```
UObject * FMaterialParameterValue::AsTextureObject() const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338251)

<a id="sym-1378284"></a>

## operator ==

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 402 · function

```
bool operator ==(const FMaterialParameterValue & Lhs,const FMaterialParameterValue & Rhs)
```

AST · строки 402–437

```
404 Объявляет — const EMaterialParameterType ParameterType = Lhs.Type;
405 Если (ParameterType != Rhs.Type)
407   Возвращает false
409 Выбор ветви — switch (ParameterType)
411   Ветка EMaterialParameterType::None
411     Возвращает true
412   Ветка EMaterialParameterType::Scalar
412     Возвращает Lhs.Float[0] == Rhs.Float[0]
413   Ветка EMaterialParameterType::Vector
413     Возвращает Lhs.Float[0] == Rhs.Float[0] && Lhs.Float[1] == Rhs.Float[1] && Lhs.Float[2] == Rhs.Float[2] && Lhs.Float[3] == Rhs.Float[3]
418   Ветка EMaterialParameterType::DoubleVector
418     Возвращает Lhs.Double[0] == Rhs.Double[0] && Lhs.Double[1] == Rhs.Double[1] && Lhs.Double[2] == Rhs.Double[2] && Lhs.Double[3] == Rhs.Double[3]
423   Ветка EMaterialParameterType::Texture
423     Возвращает Lhs.Texture == Rhs.Texture
424   Ветка EMaterialParameterType::TextureCollection
424     Возвращает Lhs.TextureCollection == Rhs.TextureCollection
425   Ветка EMaterialParameterType::Font
425     Возвращает Lhs.Font.Value == Rhs.Font.Value && Lhs.Font.Page == Rhs.Font.Page
426   Ветка EMaterialParameterType::RuntimeVirtualTexture
426     Возвращает Lhs.RuntimeVirtualTexture == Rhs.RuntimeVirtualTexture
427   Ветка EMaterialParameterType::SparseVolumeTexture
427     Возвращает Lhs.SparseVolumeTexture == Rhs.SparseVolumeTexture
428   Ветка EMaterialParameterType::StaticSwitch
428     Возвращает Lhs.Bool[0] == Rhs.Bool[0]
429   Ветка EMaterialParameterType::ParameterCollection
429     Возвращает Lhs.ParameterCollection == Rhs.ParameterCollection
430   Ветка EMaterialParameterType::StaticComponentMask
430     Возвращает Lhs.Bool[0] == Rhs.Bool[0] && Lhs.Bool[1] == Rhs.Bool[1] && Lhs.Bool[2] == Rhs.Bool[2] && Lhs.Bool[3] == Rhs.Bool[3]
435   Ветка default
435     Вызывает checkNoEntry()
435     Возвращает false
```

<a id="sym-1378285"></a>

## operator !=

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 439 · function

```
bool operator !=(const FMaterialParameterValue & Lhs,const FMaterialParameterValue & Rhs)
```

AST · строки 439–442

```
441 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1378286"></a>

## FMaterialParameterMetadata::FMaterialParameterMetadata

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 451 · prototype

```
FMaterialParameterMetadata::FMaterialParameterMetadata()
```

Явное объявление · строки 451–451

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378287"></a>

## FMaterialParameterMetadata::FMaterialParameterMetadata

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 452 · function

```
FMaterialParameterMetadata::FMaterialParameterMetadata(const FMaterialParameterValue & InValue)
```

AST · строки 452–452

```
452 Инициализирует — : Value(InValue)
452 Пустое тело функции.
```

<a id="sym-1378288"></a>

## FMaterialParameterMetadata::FMaterialParameterMetadata

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 453 · function

```
FMaterialParameterMetadata::FMaterialParameterMetadata(EMaterialParameterType Type,const UE::Shader::FValue & InValue)
```

AST · строки 453–453

```
453 Инициализирует — : Value(Type, InValue)
453 Пустое тело функции.
```

<a id="sym-1378289"></a>

## FSubstrateCompilationConfig::GetShaderMapKeyString

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 507 · prototype

```
FString FSubstrateCompilationConfig::GetShaderMapKeyString() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337698)

<a id="sym-1378290"></a>

## FSubstrateCompilationConfig::Append

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 508 · prototype

```
void FSubstrateCompilationConfig::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337699)

<a id="sym-1378291"></a>

## FSubstrateCompilationConfig::UpdateHash

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 510 · prototype

```
void FSubstrateCompilationConfig::UpdateHash(FXxHash64Builder & Hasher) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337700)

<a id="sym-1378292"></a>

## FSubstrateCompilationConfig::Serialize

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 512 · prototype

```
void FSubstrateCompilationConfig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337701)

<a id="sym-1378293"></a>

## operator ==

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 515 · function

```
bool operator ==(const FSubstrateCompilationConfig & Lhs,const FSubstrateCompilationConfig & Rhs)
```

AST · строки 515–518

```
517 Возвращает Lhs.bFullSimplify == Rhs.bFullSimplify && Lhs.BytesPerPixelOverride == Rhs.BytesPerPixelOverride && Lhs.ClosuresPerPixelOverride == Rhs.ClosuresPerPixelOverride
```

<a id="sym-1378294"></a>

## operator !=

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 520 · function

```
bool operator !=(const FSubstrateCompilationConfig & Lhs,const FSubstrateCompilationConfig & Rhs)
```

AST · строки 520–523

```
522 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1378295"></a>

## Append

Source/Runtime/Engine/Public/Materials/MaterialParameters.h, строка 527 · function

```
void Append(FShaderKeyGenerator & KeyGen,const FSubstrateCompilationConfig & Value)
```

Передаёт управление Value.Append с аргументами KeyGen. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает Value.Append(KeyGen)
```

<a id="sym-1378296"></a>

## FMaterialRelevance::FMaterialRelevance

Source/Runtime/Engine/Public/Materials/MaterialRelevance.h, строка 62 · function

```
FMaterialRelevance::FMaterialRelevance()
```

AST · строки 62–65

```
63 Инициализирует — : Raw(0)
64 Пустое тело функции.
```

<a id="sym-1378297"></a>

## FMaterialRelevance::operator |=

Source/Runtime/Engine/Public/Materials/MaterialRelevance.h, строка 68 · function

```
FMaterialRelevance & FMaterialRelevance::operator |=(const FMaterialRelevance & B)
```

Границы Ctags · строки 68–74

```
70 Объявляет — const uint32 LocalSubstrateUintPerPixel = SubstrateUintPerPixel;
71 Обновляет Raw операцией |= с B.Raw
72 Записывает в SubstrateUintPerPixel значение FMath::Max(LocalSubstrateUintPerPixel, B.SubstrateUintPerPixel)
73 Возвращает *this
```

<a id="sym-1378298"></a>

## FMaterialRelevance::SetPrimitiveViewRelevance

Source/Runtime/Engine/Public/Materials/MaterialRelevance.h, строка 77 · prototype

```
void FMaterialRelevance::SetPrimitiveViewRelevance(FPrimitiveViewRelevance & OutViewRelevance) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337346)

Комментарий исходника

```
Copies the material's relevance flags to a primitive's view relevance flags.
```

<a id="sym-1378299"></a>

## FUniformExpressionCache::~FUniformExpressionCache

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 64 · prototype

```
FUniformExpressionCache::~FUniformExpressionCache()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337563)

Комментарий исходника

```
Destructor.
```

<a id="sym-1378300"></a>

## FUniformExpressionCache::ResetAllocatedVTs

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 66 · prototype

```
void FUniformExpressionCache::ResetAllocatedVTs()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337580)

<a id="sym-1378301"></a>

## FUniformExpressionCacheContainer::operator []

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 71 · function

```
FUniformExpressionCache & FUniformExpressionCacheContainer::operator [](int32 Index)
```

Границы Ctags · строки 71–78

```
73 Ветка препроцессора — #if WITH_EDITOR
74   Возвращает Elements[Index]
75   Ветка препроцессора — #else
76     Возвращает Elements
```

<a id="sym-1378302"></a>

## FUniformExpressionCacheAsyncUpdateScope::FUniformExpressionCacheAsyncUpdateScope

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 93 · prototype

```
FUniformExpressionCacheAsyncUpdateScope::FUniformExpressionCacheAsyncUpdateScope()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337570)

<a id="sym-1378303"></a>

## FUniformExpressionCacheAsyncUpdateScope::~FUniformExpressionCacheAsyncUpdateScope

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 94 · prototype

```
FUniformExpressionCacheAsyncUpdateScope::~FUniformExpressionCacheAsyncUpdateScope()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337572)

<a id="sym-1378304"></a>

## FUniformExpressionCacheAsyncUpdateScope::WaitForTask

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 97 · prototype

```
void FUniformExpressionCacheAsyncUpdateScope::WaitForTask()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337574)

Комментарий исходника

```
Call if a wait is required within the scope.
```

<a id="sym-1378305"></a>

## FMaterialRenderProxy::FMaterialRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 111 · prototype

```
FMaterialRenderProxy::FMaterialRenderProxy(FString InMaterialName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337608)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1378306"></a>

## FMaterialRenderProxy::~FMaterialRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 114 · prototype

```
FMaterialRenderProxy::~FMaterialRenderProxy()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337609)

Комментарий исходника

```
Destructor.
```

<a id="sym-1378307"></a>

## FMaterialRenderProxy::EvaluateUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 121 · prototype

```
void FMaterialRenderProxy::EvaluateUniformExpressions(FRHICommandListBase & RHICmdList,FUniformExpressionCache & OutUniformExpressionCache,const FMaterialRenderContext & Context,FUniformExpressionCacheAsyncUpdater * Updater=nullptr) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337598)

Комментарий исходника

```
Evaluates uniform expressions and stores them in OutUniformExpressionCache.
@param OutUniformExpressionCache - The uniform expression cache to build.
@param MaterialRenderContext - The context for which to cache expressions.
```

<a id="sym-1378308"></a>

## FMaterialRenderProxy::CacheUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 126 · prototype

```
void FMaterialRenderProxy::CacheUniformExpressions(FRHICommandListBase & RHICmdList,bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337602)

Комментарий исходника

```
Caches uniform expressions for efficient runtime evaluation.
```

<a id="sym-1378309"></a>

## FMaterialRenderProxy::CancelCacheUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 129 · prototype

```
void FMaterialRenderProxy::CancelCacheUniformExpressions()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337611)

Комментарий исходника

```
Cancels an in-flight cache operation.
```

<a id="sym-1378310"></a>

## FMaterialRenderProxy::CacheUniformExpressions_GameThread

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 137 · prototype

```
void FMaterialRenderProxy::CacheUniformExpressions_GameThread(bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337603)

Комментарий исходника

```
Enqueues a rendering command to cache uniform expressions for efficient runtime evaluation.
bRecreateUniformBuffer - whether to recreate the material uniform buffer.
	This is required if the FMaterial is being recompiled (the uniform buffer layout will change).
	This should only be done if the calling code is using FMaterialUpdateContext to recreate the rendering state of primitives using this material, since cached mesh commands also cache uniform buffer pointers.
```

<a id="sym-1378311"></a>

## FMaterialRenderProxy::InvalidateUniformExpressionCache

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 142 · prototype

```
void FMaterialRenderProxy::InvalidateUniformExpressionCache(bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337605)

Комментарий исходника

```
Invalidates the uniform expression cache.
```

<a id="sym-1378312"></a>

## FMaterialRenderProxy::UpdateUniformExpressionCacheIfNeeded

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 144 · prototype

```
void FMaterialRenderProxy::UpdateUniformExpressionCacheIfNeeded(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337607)

<a id="sym-1378313"></a>

## FMaterialRenderProxy::UpdateUniformExpressionCacheIfNeeded

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 145 · prototype

```
const FMaterial * FMaterialRenderProxy::UpdateUniformExpressionCacheIfNeeded(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337606)

<a id="sym-1378314"></a>

## FMaterialRenderProxy::GetMaterialNoFallback

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 148 · prototype

```
const FMaterial * FMaterialRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1378315"></a>

## FMaterialRenderProxy::GetFallback

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 149 · prototype

```
const FMaterialRenderProxy * FMaterialRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1378316"></a>

## FMaterialRenderProxy::GetMaterialWithFallback

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 158 · prototype

```
const FMaterial & FMaterialRenderProxy::GetMaterialWithFallback(ERHIFeatureLevel::Type InFeatureLevel,const FMaterialRenderProxy * & OutFallbackMaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337614)

Комментарий исходника

```
Finds the FMaterial to use for rendering this FMaterialRenderProxy.  Will fall back to a default material if needed due to a content error, or async compilation.
The returned FMaterial is guaranteed to have a complete shader map, so all relevant shaders should be available
OutFallbackMaterialRenderProxy - The proxy that corresponds to the returned FMaterial, should be used for further rendering.  May be a fallback material, or 'this' if no fallback was needed
```

<a id="sym-1378317"></a>

## FMaterialRenderProxy::GetIncompleteMaterialWithFallback

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 164 · prototype

```
const FMaterial & FMaterialRenderProxy::GetIncompleteMaterialWithFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337615)

Комментарий исходника

```
Finds the FMaterial to use for rendering this FMaterialRenderProxy.  Will fall back to a default material if needed due to a content error, or async compilation.
Will always return a valid FMaterial, but unlike GetMaterialWithFallback, FMaterial's shader map may be incomplete
```

<a id="sym-1378318"></a>

## FMaterialRenderProxy::GetMaterialInterface

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 166 · function

```
UMaterialInterface * FMaterialRenderProxy::GetMaterialInterface() const
```

AST · строки 166–166

```
166 Возвращает NULL
```

<a id="sym-1378319"></a>

## FMaterialRenderProxy::GetVectorValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 168 · prototype

```
bool FMaterialRenderProxy::GetVectorValue(const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor * OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337581)

<a id="sym-1378320"></a>

## FMaterialRenderProxy::GetScalarValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 169 · prototype

```
bool FMaterialRenderProxy::GetScalarValue(const FHashedMaterialParameterInfo & ParameterInfo,float * OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337582)

<a id="sym-1378321"></a>

## FMaterialRenderProxy::GetTextureValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 170 · prototype

```
bool FMaterialRenderProxy::GetTextureValue(const FHashedMaterialParameterInfo & ParameterInfo,const UTexture ** OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337583)

<a id="sym-1378322"></a>

## FMaterialRenderProxy::GetTextureValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 171 · prototype

```
bool FMaterialRenderProxy::GetTextureValue(const FHashedMaterialParameterInfo & ParameterInfo,const URuntimeVirtualTexture ** OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337584)

<a id="sym-1378323"></a>

## FMaterialRenderProxy::GetTextureValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 172 · prototype

```
bool FMaterialRenderProxy::GetTextureValue(const FHashedMaterialParameterInfo & ParameterInfo,const USparseVolumeTexture ** OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337585)

<a id="sym-1378324"></a>

## FMaterialRenderProxy::GetTextureCollectionValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 173 · prototype

```
bool FMaterialRenderProxy::GetTextureCollectionValue(const FHashedMaterialParameterInfo & ParameterInfo,const UTextureCollection ** OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337586)

<a id="sym-1378325"></a>

## FMaterialRenderProxy::GetParameterCollectionValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 174 · prototype

```
bool FMaterialRenderProxy::GetParameterCollectionValue(const FHashedMaterialParameterInfo & ParameterInfo,const UMaterialParameterCollection ** OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337587)

<a id="sym-1378326"></a>

## FMaterialRenderProxy::GetParameterShaderValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 175 · prototype

```
bool FMaterialRenderProxy::GetParameterShaderValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,UE::Shader::FValue & OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337588)

<a id="sym-1378327"></a>

## FMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 176 · prototype

```
bool FMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1378328"></a>

## FMaterialRenderProxy::GetUserSceneTextureOverride

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 177 · function

```
bool FMaterialRenderProxy::GetUserSceneTextureOverride(FName & InOutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–177

```
177 Возвращает false
```

<a id="sym-1378329"></a>

## FMaterialRenderProxy::GetUserSceneTextureOutput

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 178 · prototype

```
FName FMaterialRenderProxy::GetUserSceneTextureOutput(const FMaterial * Base) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337589)

<a id="sym-1378330"></a>

## FMaterialRenderProxy::GetBlendableLocation

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 179 · prototype

```
EBlendableLocation FMaterialRenderProxy::GetBlendableLocation(const FMaterial * Base) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337590)

<a id="sym-1378331"></a>

## FMaterialRenderProxy::GetBlendablePriority

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 180 · prototype

```
int32 FMaterialRenderProxy::GetBlendablePriority(const FMaterial * Base) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337591)

<a id="sym-1378332"></a>

## FMaterialRenderProxy::IsDeleted

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 183 · function

```
bool FMaterialRenderProxy::IsDeleted() const
```

Результат определяет оператор != для левого операнда DeletedFlag и правого операнда 0.

AST · строки 183–186

```
185 Возвращает DeletedFlag != 0
```

<a id="sym-1378333"></a>

## FMaterialRenderProxy::MarkForGarbageCollection

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 188 · function

```
void FMaterialRenderProxy::MarkForGarbageCollection()
```

Выполняет присваивание MarkedForGarbageCollection из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в MarkedForGarbageCollection значение -1
```

<a id="sym-1378334"></a>

## FMaterialRenderProxy::IsMarkedForGarbageCollection

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 193 · function

```
bool FMaterialRenderProxy::IsMarkedForGarbageCollection() const
```

Результат определяет оператор != для левого операнда MarkedForGarbageCollection и правого операнда 0.

AST · строки 193–196

```
195 Возвращает MarkedForGarbageCollection != 0
```

<a id="sym-1378335"></a>

## FMaterialRenderProxy::MarkTransient

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 198 · function

```
void FMaterialRenderProxy::MarkTransient()
```

Выполняет присваивание bMarkedTransient из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в bMarkedTransient значение 1
```

<a id="sym-1378336"></a>

## FMaterialRenderProxy::InitRHI

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 204 · prototype

```
void FMaterialRenderProxy::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337610)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1378337"></a>

## FMaterialRenderProxy::ReleaseRHI

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 205 · prototype

```
void FMaterialRenderProxy::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337612)

<a id="sym-1378338"></a>

## FMaterialRenderProxy::ReleaseResource

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 206 · prototype

```
void FMaterialRenderProxy::ReleaseResource()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337613)

<a id="sym-1378339"></a>

## FMaterialRenderProxy::GetMaterialRenderProxyMap

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 209 · function

```
const TSet<FMaterialRenderProxy * > & FMaterialRenderProxy::GetMaterialRenderProxyMap()
```

Границы Ctags · строки 209–213

```
211 Вызывает check(!FPlatformProperties::RequiresCookedData())
212 Возвращает MaterialRenderProxyMap
```

<a id="sym-1378340"></a>

## FMaterialRenderProxy::GetMaterialRenderProxyMapLock

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 215 · function

```
FCriticalSection & FMaterialRenderProxy::GetMaterialRenderProxyMapLock()
```

Границы Ctags · строки 215–218

```
217 Возвращает MaterialRenderProxyMapLock
```

<a id="sym-1378341"></a>

## FMaterialRenderProxy::SetSubsurfaceProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 223 · function

```
void FMaterialRenderProxy::SetSubsurfaceProfileRT(const USubsurfaceProfile * Ptr)
```

Выполняет присваивание SubsurfaceProfileRT из Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–223

```
223 Записывает в SubsurfaceProfileRT значение Ptr
```

<a id="sym-1378342"></a>

## FMaterialRenderProxy::GetSubsurfaceProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 224 · function

```
const USubsurfaceProfile * FMaterialRenderProxy::GetSubsurfaceProfileRT() const
```

AST · строки 224–224

```
224 Возвращает SubsurfaceProfileRT
```

<a id="sym-1378343"></a>

## FMaterialRenderProxy::ClearSubsurfaceProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 227 · function

```
void FMaterialRenderProxy::ClearSubsurfaceProfileRT()
```

Передаёт управление SubsurfaceProfilesRT.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 227–227

```
227 Вызывает SubsurfaceProfilesRT.Empty()
```

<a id="sym-1378344"></a>

## FMaterialRenderProxy::AddSubsurfaceProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 228 · function

```
void FMaterialRenderProxy::AddSubsurfaceProfileRT(const USubsurfaceProfile * Ptr)
```

Передаёт управление SubsurfaceProfilesRT.Add с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает SubsurfaceProfilesRT.Add(Ptr)
```

<a id="sym-1378345"></a>

## FMaterialRenderProxy::GetSubsurfaceProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 229 · function

```
const USubsurfaceProfile * FMaterialRenderProxy::GetSubsurfaceProfileRT(uint32 Index) const
```

AST · строки 229–229

```
229 Вызывает check(Index<uint32(SubsurfaceProfilesRT.Num()))
229 Возвращает SubsurfaceProfilesRT[Index]
```

<a id="sym-1378346"></a>

## FMaterialRenderProxy::NumSubsurfaceProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 230 · function

```
const uint32 FMaterialRenderProxy::NumSubsurfaceProfileRT() const
```

Возвращает результат SubsurfaceProfilesRT.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает SubsurfaceProfilesRT.Num()
```

<a id="sym-1378347"></a>

## FMaterialRenderProxy::AddSpecularProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 233 · function

```
void FMaterialRenderProxy::AddSpecularProfileRT(const USpecularProfile * Ptr)
```

Передаёт управление SpecularProfilesRT.Add с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 233–233

```
233 Вызывает SpecularProfilesRT.Add(Ptr)
```

<a id="sym-1378348"></a>

## FMaterialRenderProxy::GetSpecularProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 234 · function

```
const USpecularProfile * FMaterialRenderProxy::GetSpecularProfileRT(uint32 Index) const
```

AST · строки 234–234

```
234 Вызывает check(Index<uint32(SpecularProfilesRT.Num()))
234 Возвращает SpecularProfilesRT[Index]
```

<a id="sym-1378349"></a>

## FMaterialRenderProxy::NumSpecularProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 235 · function

```
const uint32 FMaterialRenderProxy::NumSpecularProfileRT() const
```

Возвращает результат SpecularProfilesRT.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает SpecularProfilesRT.Num()
```

<a id="sym-1378350"></a>

## FMaterialRenderProxy::SetSpecularProfileOverrideRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 237 · function

```
void FMaterialRenderProxy::SetSpecularProfileOverrideRT(const USpecularProfile * Ptr)
```

Выполняет присваивание SpecularProfileOverrideRT из Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–237

```
237 Записывает в SpecularProfileOverrideRT значение Ptr
```

<a id="sym-1378351"></a>

## FMaterialRenderProxy::GetSpecularProfileOverrideRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 238 · function

```
const USpecularProfile * FMaterialRenderProxy::GetSpecularProfileOverrideRT() const
```

AST · строки 238–238

```
238 Возвращает SpecularProfileOverrideRT
```

<a id="sym-1378352"></a>

## FMaterialRenderProxy::AddToonProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 241 · function

```
void FMaterialRenderProxy::AddToonProfileRT(const UToonProfile * Ptr)
```

Передаёт управление ToonProfilesRT.Add с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 241–241

```
241 Вызывает ToonProfilesRT.Add(Ptr)
```

<a id="sym-1378353"></a>

## FMaterialRenderProxy::GetToonProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 242 · function

```
const UToonProfile * FMaterialRenderProxy::GetToonProfileRT(uint32 Index) const
```

AST · строки 242–242

```
242 Вызывает check(Index<uint32(ToonProfilesRT.Num()))
242 Возвращает ToonProfilesRT[Index]
```

<a id="sym-1378354"></a>

## FMaterialRenderProxy::NumToonProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 243 · function

```
const uint32 FMaterialRenderProxy::NumToonProfileRT() const
```

Возвращает результат ToonProfilesRT.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает ToonProfilesRT.Num()
```

<a id="sym-1378355"></a>

## FMaterialRenderProxy::SetToonProfileOverrideRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 245 · function

```
void FMaterialRenderProxy::SetToonProfileOverrideRT(const UToonProfile * Ptr)
```

Выполняет присваивание ToonProfileOverrideRT из Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в ToonProfileOverrideRT значение Ptr
```

<a id="sym-1378356"></a>

## FMaterialRenderProxy::GetToonProfileOverrideRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 246 · function

```
const UToonProfile * FMaterialRenderProxy::GetToonProfileOverrideRT() const
```

AST · строки 246–246

```
246 Возвращает ToonProfileOverrideRT
```

<a id="sym-1378357"></a>

## FMaterialRenderProxy::SetNeuralProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 249 · function

```
void FMaterialRenderProxy::SetNeuralProfileRT(const UNeuralProfile * Ptr)
```

Выполняет присваивание NeuralProfileRT из Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в NeuralProfileRT значение Ptr
```

<a id="sym-1378358"></a>

## FMaterialRenderProxy::GetNeuralProfileRT

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 250 · function

```
const UNeuralProfile * FMaterialRenderProxy::GetNeuralProfileRT() const
```

AST · строки 250–250

```
250 Возвращает NeuralProfileRT
```

<a id="sym-1378359"></a>

## FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 252 · prototype

```
void FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337620)

<a id="sym-1378360"></a>

## FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 253 · prototype

```
void FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions(FRHICommandListBase & RHICmdList,UE::Tasks::FTask * TaskIfAsync=nullptr)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337618)

<a id="sym-1378361"></a>

## FMaterialRenderProxy::HasDeferredUniformExpressionCacheRequests

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 255 · prototype

```
bool FMaterialRenderProxy::HasDeferredUniformExpressionCacheRequests()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337623)

<a id="sym-1378362"></a>

## FMaterialRenderProxy::GetExpressionCacheSerialNumber

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 257 · function

```
int32 FMaterialRenderProxy::GetExpressionCacheSerialNumber() const
```

AST · строки 257–257

```
257 Возвращает UniformExpressionCacheSerialNumber
```

<a id="sym-1378363"></a>

## FMaterialRenderProxy::GetMaterialName

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 259 · function

```
const FString & FMaterialRenderProxy::GetMaterialName() const
```

Границы Ctags · строки 259–259

```
259 Возвращает MaterialName
```

<a id="sym-1378364"></a>

## FMaterialRenderProxy::EvaluateParameterCollections

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 262 · prototype

```
void FMaterialRenderProxy::EvaluateParameterCollections(FRHICommandListBase & RHICmdList,FUniformExpressionCache & OutUniformExpressionCache,const FMaterialRenderContext & Context,FUniformExpressionCacheAsyncUpdater * Updater) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337601)

<a id="sym-1378365"></a>

## FMaterialRenderProxy::GetPreallocatedVTStack

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 265 · prototype

```
IAllocatedVirtualTexture * FMaterialRenderProxy::GetPreallocatedVTStack(const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,const FMaterialVirtualTextureStack & VTStack) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337596)

<a id="sym-1378366"></a>

## FMaterialRenderProxy::AllocateVTStack

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 266 · prototype

```
IAllocatedVirtualTexture * FMaterialRenderProxy::AllocateVTStack(FRHICommandListBase & RHICmdList,const FMaterialRenderContext & Context,const FUniformExpressionSet & UniformExpressionSet,const FMaterialVirtualTextureStack & VTStack) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337597)

<a id="sym-1378367"></a>

## FMaterialRenderProxy::StartCacheUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 268 · function

```
void FMaterialRenderProxy::StartCacheUniformExpressions() const
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1378368"></a>

## FMaterialRenderProxy::FinishCacheUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 269 · function

```
void FMaterialRenderProxy::FinishCacheUniformExpressions() const
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-1378369"></a>

## FColoredMaterialRenderProxy::FColoredMaterialRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 325 · prototype

```
FColoredMaterialRenderProxy::FColoredMaterialRenderProxy(const FMaterialRenderProxy * InParent,const FLinearColor & InColor,FName InColorParamName=NAME_Color)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337624)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1378370"></a>

## FColoredMaterialRenderProxy::GetMaterialNoFallback

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 328 · prototype

```
const FMaterial * FColoredMaterialRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337625)

Комментарий исходника

```
FMaterialRenderProxy interface.
```

<a id="sym-1378371"></a>

## FColoredMaterialRenderProxy::GetFallback

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 329 · prototype

```
const FMaterialRenderProxy * FColoredMaterialRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337626)

<a id="sym-1378372"></a>

## FColoredMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 330 · prototype

```
bool FColoredMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337627)

<a id="sym-1378373"></a>

## FColoredTexturedMaterialRenderProxy::FColoredTexturedMaterialRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 345 · prototype

```
FColoredTexturedMaterialRenderProxy::FColoredTexturedMaterialRenderProxy(const FMaterialRenderProxy * InParent,const FLinearColor & InColor,FName InColorParamName,const UTexture * InTexture,FName InTextureParamName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337628)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1378374"></a>

## FColoredTexturedMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 347 · prototype

```
bool FColoredTexturedMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337629)

<a id="sym-1378375"></a>

## FOverrideSelectionColorMaterialRenderProxy::FOverrideSelectionColorMaterialRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 360 · prototype

```
FOverrideSelectionColorMaterialRenderProxy::FOverrideSelectionColorMaterialRenderProxy(const FMaterialRenderProxy * InParent,const FLinearColor & InSelectionColor)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337630)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1378376"></a>

## FOverrideSelectionColorMaterialRenderProxy::GetMaterialNoFallback

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 363 · prototype

```
const FMaterial * FOverrideSelectionColorMaterialRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337631)

Комментарий исходника

```
FMaterialRenderProxy interface.
```

<a id="sym-1378377"></a>

## FOverrideSelectionColorMaterialRenderProxy::GetFallback

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 364 · prototype

```
const FMaterialRenderProxy * FOverrideSelectionColorMaterialRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337632)

<a id="sym-1378378"></a>

## FOverrideSelectionColorMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 365 · prototype

```
bool FOverrideSelectionColorMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337633)

<a id="sym-1378379"></a>

## FLightingDensityMaterialRenderProxy::FLightingDensityMaterialRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 377 · prototype

```
FLightingDensityMaterialRenderProxy::FLightingDensityMaterialRenderProxy(const FMaterialRenderProxy * InParent,const FLinearColor & InColor,const FVector2D & InLightmapResolution)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337634)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1378380"></a>

## FLightingDensityMaterialRenderProxy::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialRenderProxy.h, строка 380 · prototype

```
bool FLightingDensityMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337635)

Комментарий исходника

```
FMaterialRenderProxy interface.
```

<a id="sym-1378381"></a>

## FMatrix3x4::SetMatrix

Source/Runtime/Engine/Public/Matrix3x4.h, строка 16 · function

```
void FMatrix3x4::SetMatrix(const FMatrix & Mat)
```

AST с фрагментами · строки 16–35

```
18 Объявляет — const FMatrix::FReal* RESTRICT Src = &(Mat.M[0][0]);
19 Объявляет — float* RESTRICT Dest = &(M[0][0]);
21 Записывает в Dest[0] значение (float)Src[0]
22 Записывает в Dest[1] значение (float)Src[1]
23 Записывает в Dest[2] значение (float)Src[2]
24 Записывает в Dest[3] значение (float)Src[3]
26 Записывает в Dest[4] значение (float)Src[4]
27 Записывает в Dest[5] значение (float)Src[5]
28 Записывает в Dest[6] значение (float)Src[6]
29 Записывает в Dest[7] значение (float)Src[7]
31 Записывает в Dest[8] значение (float)Src[8]
32 Записывает в Dest[9] значение (float)Src[9]
33 Записывает в Dest[10] значение (float)Src[10]
34 Записывает в Dest[11] значение (float)Src[11]
```

<a id="sym-1378382"></a>

## FMatrix3x4::SetMatrixTranspose

Source/Runtime/Engine/Public/Matrix3x4.h, строка 37 · function

```
void FMatrix3x4::SetMatrixTranspose(const FMatrix & Mat)
```

AST с фрагментами · строки 37–56

```
39 Объявляет — const FMatrix::FReal* RESTRICT Src = &(Mat.M[0][0]);
40 Объявляет — float* RESTRICT Dest = &(M[0][0]);
42 Записывает в Dest[0] значение (float)Src[0]
43 Записывает в Dest[1] значение (float)Src[4]
44 Записывает в Dest[2] значение (float)Src[8]
45 Записывает в Dest[3] значение (float)Src[12]
47 Записывает в Dest[4] значение (float)Src[1]
48 Записывает в Dest[5] значение (float)Src[5]
49 Записывает в Dest[6] значение (float)Src[9]
50 Записывает в Dest[7] значение (float)Src[13]
52 Записывает в Dest[8] значение (float)Src[2]
53 Записывает в Dest[9] значение (float)Src[6]
54 Записывает в Dest[10] значение (float)Src[10]
55 Записывает в Dest[11] значение (float)Src[14]
```

<a id="sym-1378383"></a>

## FMatrix3x4::SetIdentity

Source/Runtime/Engine/Public/Matrix3x4.h, строка 58 · function

```
void FMatrix3x4::SetIdentity()
```

AST с фрагментами · строки 58–76

```
60 Объявляет — float* RESTRICT Dest = &(M[0][0]);
62 Записывает в Dest[ 0] значение 1.0f
63 Записывает в Dest[ 1] значение 0.0f
64 Записывает в Dest[ 2] значение 0.0f
65 Записывает в Dest[ 3] значение 0.0f
67 Записывает в Dest[ 4] значение 0.0f
68 Записывает в Dest[ 5] значение 1.0f
69 Записывает в Dest[ 6] значение 0.0f
70 Записывает в Dest[ 7] значение 0.0f
72 Записывает в Dest[ 8] значение 0.0f
73 Записывает в Dest[ 9] значение 0.0f
74 Записывает в Dest[10] значение 1.0f
75 Записывает в Dest[11] значение 0.0f
```

<a id="sym-1378384"></a>

## operator <<

Source/Runtime/Engine/Public/Matrix3x4.h, строка 80 · function

```
FArchive & operator <<(FArchive & Ar,FMatrix3x4 & M)
```

Границы Ctags · строки 80–86

```
82 Операция — Ar << M.M[0][0] << M.M[0][1] << M.M[0][2] << M.M[0][3]
83 Операция — Ar << M.M[1][0] << M.M[1][1] << M.M[1][2] << M.M[1][3]
84 Операция — Ar << M.M[2][0] << M.M[2][1] << M.M[2][2] << M.M[2][3]
85 Возвращает Ar
```

<a id="sym-1378385"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/Engine/Public/Matrix3x4.h, строка 100 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

AST · строки 100–100

```
100 Возвращает NULL
```

<a id="sym-1378386"></a>

## TransposeTransform

Source/Runtime/Engine/Public/Matrix3x4.h, строка 103 · function

```
void TransposeTransform(FMatrix3x4 & DstTransform,const FMatrix44f & SrcTransform)
```

AST · строки 103–122

```
105 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
106   Объявляет — VectorRegister4Float InRow0 = VectorLoadAligned(&(SrcTransform.M[0][0]));
107   Объявляет — VectorRegister4Float InRow1 = VectorLoadAligned(&(SrcTransform.M[1][0]));
108   Объявляет — VectorRegister4Float InRow2 = VectorLoadAligned(&(SrcTransform.M[2][0]));
109   Объявляет — VectorRegister4Float InRow3 = VectorLoadAligned(&(SrcTransform.M[3][0]));
111   Объявляет — VectorRegister4Float Temp0 = VectorShuffle(InRow0, InRow1, 0, 1, 0, 1);
112   Объявляет — VectorRegister4Float Temp1 = VectorShuffle(InRow2, InRow3, 0, 1, 0, 1);
113   Объявляет — VectorRegister4Float Temp2 = VectorShuffle(InRow0, InRow1, 2, 3, 2, 3);
114   Объявляет — VectorRegister4Float Temp3 = VectorShuffle(InRow2, InRow3, 2, 3, 2, 3);
116   Вызывает VectorStoreAligned(VectorShuffle(Temp0, Temp1, 0, 2, 0, 2), &(DstTransform.M[0][0]))
117   Вызывает VectorStoreAligned(VectorShuffle(Temp0, Temp1, 1, 3, 1, 3), &(DstTransform.M[1][0]))
118   Вызывает VectorStoreAligned(VectorShuffle(Temp2, Temp3, 0, 2, 0, 2), &(DstTransform.M[2][0]))
119   Ветка препроцессора — #else
120     Вызывает SrcTransform.To3x4MatrixTranspose((float*)DstTransform.M)
```

<a id="sym-1378387"></a>

## TransposeTransforms

Source/Runtime/Engine/Public/Matrix3x4.h, строка 124 · prototype

```
void TransposeTransforms(FMatrix3x4 * DstTransforms,const FMatrix44f * SrcTransforms,int64 Count)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339036)

<a id="sym-1378388"></a>

## FMegaLightsVisualizationData::FMegaLightsVisualizationData

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 52 · function

```
FMegaLightsVisualizationData::FMegaLightsVisualizationData()
```

AST · строки 52–55

```
53 Инициализирует — : bIsInitialized(false)
54 Пустое тело функции.
```

<a id="sym-1378389"></a>

## FMegaLightsVisualizationData::Initialize

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 58 · prototype

```
void FMegaLightsVisualizationData::Initialize()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339037)

Комментарий исходника

```
Initialize the system.
```

<a id="sym-1378390"></a>

## FMegaLightsVisualizationData::IsInitialized

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 61 · function

```
bool FMegaLightsVisualizationData::IsInitialized() const
```

AST · строки 61–61

```
61 Возвращает bIsInitialized
```

<a id="sym-1378391"></a>

## FMegaLightsVisualizationData::IsActive

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 64 · prototype

```
bool FMegaLightsVisualizationData::IsActive() const
```

Комментарий исходника

```
Check if visualization is active.
```

<a id="sym-1378392"></a>

## FMegaLightsVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 67 · prototype

```
FText FMegaLightsVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339040)

Комментарий исходника

```
Get the display name of a named mode from the available mode map. *
```

<a id="sym-1378393"></a>

## FMegaLightsVisualizationData::GetModeID

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 69 · prototype

```
EModeID FMegaLightsVisualizationData::GetModeID(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339041)

<a id="sym-1378394"></a>

## FMegaLightsVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 71 · prototype

```
bool FMegaLightsVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339042)

<a id="sym-1378395"></a>

## FMegaLightsVisualizationData::GetModeMap

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 73 · function

```
const TModeMap & FMegaLightsVisualizationData::GetModeMap() const
```

Границы Ctags · строки 73–76

```
75 Возвращает ModeMap
```

<a id="sym-1378396"></a>

## FMegaLightsVisualizationData::GetVisualizeConsoleCommandName

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 79 · function

```
const TCHAR * FMegaLightsVisualizationData::GetVisualizeConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.MegaLights.Visualize.ViewMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("r.MegaLights.Visualize.ViewMode")
```

<a id="sym-1378397"></a>

## FMegaLightsVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 86 · prototype

```
void FMegaLightsVisualizationData::ConfigureConsoleCommand()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339038)

Комментарий исходника

```
Internal helper function for creating the Lumen visualization system console commands.
```

<a id="sym-1378398"></a>

## FMegaLightsVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 88 · prototype

```
void FMegaLightsVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,EModeType ModeType,EModeID ModeID,bool DefaultComposited)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339039)

<a id="sym-1378399"></a>

## GetMegaLightsVisualizationData

Source/Runtime/Engine/Public/MegaLightsVisualizationData.h, строка 110 · prototype

```
FMegaLightsVisualizationData & GetMegaLightsVisualizationData()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339043)

<a id="sym-1378400"></a>

## FGPUSceneWriteDelegateRef::IsBound

Source/Runtime/Engine/Public/MeshBatch.h, строка 46 · function

```
bool FGPUSceneWriteDelegateRef::IsBound() const
```

Результат определяет оператор != для левого операнда GPUSceneWriteDelegate и правого операнда nullptr.

AST · строки 46–46

```
46 Возвращает GPUSceneWriteDelegate != nullptr
```

<a id="sym-1378401"></a>

## FGPUSceneWriteDelegateRef::operator ->

Source/Runtime/Engine/Public/MeshBatch.h, строка 48 · function

```
FGPUSceneWriteDelegate * FGPUSceneWriteDelegateRef::operator ->() const
```

AST · строки 48–52

```
50 Вызывает check( IsBound() )
51 Возвращает GPUSceneWriteDelegate
```

<a id="sym-1378402"></a>

## FMeshBatchElementDynamicIndexBuffer::IsValid

Source/Runtime/Engine/Public/MeshBatch.h, строка 108 · function

```
bool FMeshBatchElementDynamicIndexBuffer::IsValid() const
```

Результат определяет оператор != для левого операнда IndexBuffer и правого операнда NULL.

AST · строки 108–111

```
110 Возвращает IndexBuffer != NULL
```

<a id="sym-1378403"></a>

## AreCompressedTransformsSupported

Source/Runtime/Engine/Public/MeshBatch.h, строка 114 · prototype

```
bool AreCompressedTransformsSupported()
```

Реализация для этой записи пока не установлена.

<a id="sym-1378404"></a>

## FMeshBatchDynamicPrimitiveData::SetPayloadDataFlags

Source/Runtime/Engine/Public/MeshBatch.h, строка 134 · function

```
void FMeshBatchDynamicPrimitiveData::SetPayloadDataFlags(uint16 Flags,bool bValue)
```

AST · строки 134–144

```
136 Если (bValue)
138   Обновляет PayloadDataFlags операцией |= с Flags
140 Иначе
142   Обновляет PayloadDataFlags операцией &= с ~Flags
```

<a id="sym-1378405"></a>

## FMeshBatchDynamicPrimitiveData::EnableInstanceDynamicData

Source/Runtime/Engine/Public/MeshBatch.h, строка 146 · function

```
void FMeshBatchDynamicPrimitiveData::EnableInstanceDynamicData(bool bEnable)
```

Передаёт управление SetPayloadDataFlags с аргументами INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA, bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 146–146

```
146 Вызывает SetPayloadDataFlags(INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA, bEnable)
```

<a id="sym-1378406"></a>

## FMeshBatchDynamicPrimitiveData::EnableInstanceSkinningData

Source/Runtime/Engine/Public/MeshBatch.h, строка 147 · function

```
void FMeshBatchDynamicPrimitiveData::EnableInstanceSkinningData(bool bEnable)
```

Передаёт управление SetPayloadDataFlags с аргументами INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA, bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 147–147

```
147 Вызывает SetPayloadDataFlags(INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA, bEnable)
```

<a id="sym-1378407"></a>

## FMeshBatchDynamicPrimitiveData::EnableInstanceLocalBounds

Source/Runtime/Engine/Public/MeshBatch.h, строка 148 · function

```
void FMeshBatchDynamicPrimitiveData::EnableInstanceLocalBounds(bool bEnable)
```

Передаёт управление SetPayloadDataFlags с аргументами INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS, bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 148–148

```
148 Вызывает SetPayloadDataFlags(INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS, bEnable)
```

<a id="sym-1378408"></a>

## FMeshBatchDynamicPrimitiveData::SetNumInstanceCustomDataFloats

Source/Runtime/Engine/Public/MeshBatch.h, строка 149 · function

```
void FMeshBatchDynamicPrimitiveData::SetNumInstanceCustomDataFloats(uint32 NumFloats)
```

AST · строки 149–153

```
151 Вызывает SetPayloadDataFlags(INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA, NumFloats > 0)
152 Записывает в NumInstanceCustomDataFloats значение NumFloats
```

<a id="sym-1378409"></a>

## FMeshBatchDynamicPrimitiveData::GetPayloadFloat4Stride

Source/Runtime/Engine/Public/MeshBatch.h, строка 159 · function

```
uint32 FMeshBatchDynamicPrimitiveData::GetPayloadFloat4Stride() const
```

AST · строки 159–200

```
161 Объявляет — uint32 Total = 0;
163 Если (PayloadDataFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS)
165   Обновляет Total операцией += с 2
167 Иначе
167   Если (PayloadDataFlags & (INSTANCE_SCENE_DATA_FLAG_HAS_HIERARCHY_OFFSET | INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA))
169     Обновляет Total операцией += с 1
172 Если (PayloadDataFlags & INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA)
174   Если (AreCompressedTransformsSupported())
176     Обновляет Total операцией += с 2
178   Иначе
180     Обновляет Total операцией += с 3
184 Если (PayloadDataFlags & INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA)
186   Обновляет Total операцией += с 1
189 Если (PayloadDataFlags & INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS)
191   Обновляет Total операцией += с 1
194 Если (PayloadDataFlags & INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA)
196   Обновляет Total операцией += с FMath::DivideAndRoundUp(NumInstanceCustomDataFloats, 4u)
199 Возвращает Total
```

<a id="sym-1378410"></a>

## FMeshBatchDynamicPrimitiveData::Validate

Source/Runtime/Engine/Public/MeshBatch.h, строка 202 · function

```
void FMeshBatchDynamicPrimitiveData::Validate(uint32 NumInstances) const
```

AST · строки 202–225

```
204 Ветка препроцессора — #if DO_CHECK
206   Объявляет — const bool bGPUWrite = DataWriterGPU.IsBound();
207   Вызывает checkf(uint32(InstanceSceneData.Num()) == NumInstances || (bGPUWrite && InstanceSceneData.Num() == 0), TEXT("DynamicPrimitiveData provided should have %u instances in InstanceSceneData. Found %d"), NumInstances, InstanceSceneData.Num())
210   Если (PayloadDataFlags & INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA)
212     Вызывает checkf(uint32(InstanceDynamicData.Num()) == NumInstances || (bGPUWrite && InstanceDynamicData.Num() == 0), TEXT("DynamicPrimitiveData provided should have %u elements in InstanceDynamicData. Found %d"), NumInstances, InstanceDynamicData.Num())
216   Если (PayloadDataFlags & INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA)
218     Вызывает checkf(NumInstanceCustomDataFloats > 0, TEXT("DynamicPrimitiveData provided has the custom data flag set, but NumInstanceCustomDataFloats == 0"))
220     Вызывает checkf(uint32(InstanceCustomData.Num()) == NumInstances * NumInstanceCustomDataFloats || (bGPUWrite && InstanceCustomData.Num() == 0), TEXT("DynamicPrimitiveData provided should have %u elements in InstanceCustomData. Found %d"), NumInstances * NumInstanceCustomDataFloats, InstanceCustomData.Num())
```

<a id="sym-1378411"></a>

## FMeshBatchElement::GetNumPrimitives

Source/Runtime/Engine/Public/MeshBatch.h, строка 307 · function

```
int32 FMeshBatchElement::GetNumPrimitives() const
```

AST · строки 307–322

```
309 Если (bIsInstanceRuns && InstanceRuns)
311   Объявляет — int32 Count = 0;
312   Цикл — for (uint32 Run = 0; Run < NumInstances; Run++)
314     Обновляет Count операцией += с NumPrimitives * (InstanceRuns[Run * 2 + 1] - InstanceRuns[Run * 2] + 1)
316   Возвращает Count
318 Иначе
320   Возвращает NumPrimitives * NumInstances
```

<a id="sym-1378412"></a>

## FMeshBatchElement::FMeshBatchElement

Source/Runtime/Engine/Public/MeshBatch.h, строка 324 · function

```
FMeshBatchElement::FMeshBatchElement()
```

AST · строки 324–353

```
325 Инициализирует — : PrimitiveUniformBuffer(nullptr) , PrimitiveUniformBufferResource(nullptr) , IndexBuffer(nullptr) , InstanceRuns(nullptr) , UserData(nullptr) , VertexFactoryUserData(nullptr) , IndirectArgsBuffer(nullptr) , IndirectArgsOffset(0) , PrimitiveIdMode(PrimID_FromPrimitiveSceneInfo) , NumInstances(1) , BaseVertexIndex(0) , UserIndex(-1) , MinScreenSize(0.0f) , MaxScreenSize(1.0f) , InstancedLODIndex(0) , InstancedLODRange(0) , bUserDataIsColorVertexBuffer(false) , bIsInstanceRuns(false) , bForceInstanceCulling(false) , bPreserveInstanceOrder(false) , bFetchInstanceCountFromScene(false) #if UE_ENABLE_DEBUG_DRAWING , VisualizeElementIndex(INDEX_NONE) #endif , DynamicPrimitiveData(nullptr) , DynamicPrimitiveIndex(INDEX_NONE) , DynamicPrimitiveInstanceSceneDataOffset(INDEX_NONE)
352 Пустое тело функции.
```

<a id="sym-1378413"></a>

## IsHairStrandsGeometrySupported

Source/Runtime/Engine/Public/MeshBatch.h, строка 357 · prototype

```
bool IsHairStrandsGeometrySupported(const EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337340)

Комментарий исходника

```
Helper functions for hair strands shaders
```

<a id="sym-1378414"></a>

## IsCompatibleWithHairStrands

Source/Runtime/Engine/Public/MeshBatch.h, строка 358 · prototype

```
bool IsCompatibleWithHairStrands(const FMaterial * Material,const ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337341)

<a id="sym-1378415"></a>

## IsCompatibleWithHairStrands

Source/Runtime/Engine/Public/MeshBatch.h, строка 359 · prototype

```
bool IsCompatibleWithHairStrands(EShaderPlatform Platform,const FMaterialShaderParameters & Parameters)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337342)

<a id="sym-1378416"></a>

## FMeshBatch::IsTranslucent

Source/Runtime/Engine/Public/MeshBatch.h, строка 475 · prototype

```
bool FMeshBatch::IsTranslucent(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339073)

<a id="sym-1378417"></a>

## FMeshBatch::IsDecal

Source/Runtime/Engine/Public/MeshBatch.h, строка 478 · prototype

```
bool FMeshBatch::IsDecal(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339074)

Комментарий исходника

```
todo: can be optimized with a single function that returns multiple states (Translucent, Decal, Masked)
```

<a id="sym-1378418"></a>

## FMeshBatch::IsDualBlend

Source/Runtime/Engine/Public/MeshBatch.h, строка 480 · prototype

```
bool FMeshBatch::IsDualBlend(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339075)

<a id="sym-1378419"></a>

## FMeshBatch::UseForHairStrands

Source/Runtime/Engine/Public/MeshBatch.h, строка 482 · prototype

```
bool FMeshBatch::UseForHairStrands(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339076)

<a id="sym-1378420"></a>

## FMeshBatch::IsMasked

Source/Runtime/Engine/Public/MeshBatch.h, строка 484 · prototype

```
bool FMeshBatch::IsMasked(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339077)

<a id="sym-1378421"></a>

## FMeshBatch::GetNumPrimitives

Source/Runtime/Engine/Public/MeshBatch.h, строка 486 · function

```
int32 FMeshBatch::GetNumPrimitives() const
```

AST · строки 486–494

```
488 Объявляет — int32 Count = 0;
489 Цикл — for (int32 ElementIdx = 0; ElementIdx < Elements.Num(); ++ElementIdx)
491   Обновляет Count операцией += с Elements[ElementIdx].GetNumPrimitives()
493 Возвращает Count
```

<a id="sym-1378422"></a>

## FMeshBatch::HasAnyDrawCalls

Source/Runtime/Engine/Public/MeshBatch.h, строка 496 · function

```
bool FMeshBatch::HasAnyDrawCalls() const
```

AST · строки 496–506

```
498 Цикл — for (int32 ElementIdx = 0; ElementIdx < Elements.Num(); ++ElementIdx)
500   Если (Elements[ElementIdx].GetNumPrimitives() > 0 || Elements[ElementIdx].IndirectArgsBuffer || Elements[ElementIdx].bFetchInstanceCountFromScene)
502     Возвращает true
505 Возвращает false
```

<a id="sym-1378423"></a>

## FMeshBatch::PreparePrimitiveUniformBuffer

Source/Runtime/Engine/Public/MeshBatch.h, строка 508 · prototype

```
void FMeshBatch::PreparePrimitiveUniformBuffer(const FPrimitiveSceneProxy * PrimitiveSceneProxy,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349381)

<a id="sym-1378424"></a>

## FMeshBatch::Validate

Source/Runtime/Engine/Public/MeshBatch.h, строка 511 · prototype

```
bool FMeshBatch::Validate(const FPrimitiveSceneProxy * SceneProxy,ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-1379.md#sym-1378425)

<a id="sym-1378425"></a>

## FMeshBatch::Validate

Source/Runtime/Engine/Public/MeshBatch.h, строка 513 · function

```
bool FMeshBatch::Validate(const FPrimitiveSceneProxy * SceneProxy,ERHIFeatureLevel::Type FeatureLevel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 513–513

```
513 Возвращает true
```

<a id="sym-1378426"></a>

## FMeshBatch::FMeshBatch

Source/Runtime/Engine/Public/MeshBatch.h, строка 517 · function

```
FMeshBatch::FMeshBatch()
```

AST · строки 517–557

```
518 Инициализирует — : VertexFactory(nullptr) , MaterialRenderProxy(nullptr) , LCI(nullptr) , SegmentIndex(INDEX_NONE) , MeshIdInPrimitive(0) , LODIndex(INDEX_NONE) , ReverseCulling(false) , bDisableBackfaceCulling(false) , CastShadow(true) , bUseForMaterial(true) , bUseForDepthPass(true) , bUseAsOccluder(true) , bWireframe(false) , Type(PT_TriangleList) , DepthPriorityGroup(SDPG_World) , bCanApplyViewModeOverrides(false) , bUseWireframeSelectionColoring(false) , bUseSelectionOutline(true) , bSelectable(true) , bDitheredLODTransition(false) , bRenderToVirtualTexture(false) , RuntimeVirtualTextureMaterialType(0) , bOverlayMaterial(false) #if RHI_RAYTRACING , CastRayTracedShadow(true) , bForceTwoSidedInRayTracing(false) #endif , bViewDependentArguments(false) , bUseForWaterInfoTextureDepth(false) , bUseForLumenSurfaceCacheCapture(false) #if (!(UE_BUILD_SHIPPING || UE_BUILD_TEST) || WITH_EDITOR) , VisualizeHLODIndex(INDEX_NONE) #endif #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , VisualizeLODIndex(INDEX_NONE)
556 Вызывает Elements.AddDefaulted()
```

<a id="sym-1378427"></a>

## FMeshBudgetProjectSettingsUtils::SetLodGroupForStaticMesh

Source/Runtime/Engine/Public/MeshBudgetProjectSettings.h, строка 57 · prototype

```
void FMeshBudgetProjectSettingsUtils::SetLodGroupForStaticMesh(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339079)

<a id="sym-1378428"></a>

## FOverlappingThresholds::FOverlappingThresholds

Source/Runtime/Engine/Public/MeshBuild.h, строка 16 · function

```
FOverlappingThresholds::FOverlappingThresholds()
```

AST · строки 16–21

```
17 Инициализирует — : ThresholdPosition(UE_THRESH_POINTS_ARE_SAME) , ThresholdTangentNormal(UE_THRESH_NORMALS_ARE_SAME) , ThresholdUV(UE_THRESH_UVS_ARE_SAME) , MorphThresholdPosition(UE_THRESH_POINTS_ARE_NEAR)
21 Пустое тело функции.
```

<a id="sym-1378429"></a>

## PointsEqual

Source/Runtime/Engine/Public/MeshBuild.h, строка 40 · function

```
bool PointsEqual(const FVector3f & V1,const FVector3f & V2,bool bUseEpsilonCompare=true)
```

AST · строки 40–44

```
42 Объявляет — const float Epsilon = bUseEpsilonCompare ? UE_THRESH_POINTS_ARE_SAME : 0.0f;
43 Возвращает FMath::Abs(V1.X - V2.X) <= Epsilon && FMath::Abs(V1.Y - V2.Y) <= Epsilon && FMath::Abs(V1.Z - V2.Z) <= Epsilon
```

<a id="sym-1378430"></a>

## PointsEqual

Source/Runtime/Engine/Public/MeshBuild.h, строка 46 · function

```
bool PointsEqual(const FVector3f & V1,const FVector3f & V2,const FOverlappingThresholds & OverlappingThreshold)
```

AST · строки 46–50

```
48 Объявляет — const float Epsilon = OverlappingThreshold.ThresholdPosition;
49 Возвращает FMath::Abs(V1.X - V2.X) <= Epsilon && FMath::Abs(V1.Y - V2.Y) <= Epsilon && FMath::Abs(V1.Z - V2.Z) <= Epsilon
```

<a id="sym-1378431"></a>

## NormalsEqual

Source/Runtime/Engine/Public/MeshBuild.h, строка 55 · function

```
bool NormalsEqual(const FVector3f & V1,const FVector3f & V2)
```

AST · строки 55–59

```
57 Объявляет — const float Epsilon = UE_THRESH_NORMALS_ARE_SAME;
58 Возвращает FMath::Abs(V1.X - V2.X) <= Epsilon && FMath::Abs(V1.Y - V2.Y) <= Epsilon && FMath::Abs(V1.Z - V2.Z) <= Epsilon
```

<a id="sym-1378432"></a>

## UVsEqual

Source/Runtime/Engine/Public/MeshBuild.h, строка 61 · function

```
bool UVsEqual(const FVector2f & V1,const FVector2f & V2)
```

AST · строки 61–65

```
63 Объявляет — const float Epsilon = 1.0f / 1024.0f;
64 Возвращает FMath::Abs(V1.X - V2.X) <= Epsilon && FMath::Abs(V1.Y - V2.Y) <= Epsilon
```

<a id="sym-1378433"></a>

## NormalsEqual

Source/Runtime/Engine/Public/MeshBuild.h, строка 67 · function

```
bool NormalsEqual(const FVector3f & V1,const FVector3f & V2,const FOverlappingThresholds & OverlappingThreshold)
```

AST · строки 67–71

```
69 Объявляет — const float Epsilon = OverlappingThreshold.ThresholdTangentNormal;
70 Возвращает FMath::Abs(V1.X - V2.X) <= Epsilon && FMath::Abs(V1.Y - V2.Y) <= Epsilon && FMath::Abs(V1.Z - V2.Z) <= Epsilon
```

<a id="sym-1378434"></a>

## UVsEqual

Source/Runtime/Engine/Public/MeshBuild.h, строка 73 · function

```
bool UVsEqual(const FVector2f & V1,const FVector2f & V2,const FOverlappingThresholds & OverlappingThreshold)
```

AST · строки 73–77

```
75 Объявляет — const float Epsilon = OverlappingThreshold.ThresholdUV;
76 Возвращает FMath::Abs(V1.X - V2.X) <= Epsilon && FMath::Abs(V1.Y - V2.Y) <= Epsilon
```

<a id="sym-1378435"></a>

## FMeshBuilderOneFrameResources::~FMeshBuilderOneFrameResources

Source/Runtime/Engine/Public/MeshBuilderOneFrameResources.h, строка 14 · prototype

```
FMeshBuilderOneFrameResources::~FMeshBuilderOneFrameResources()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325900)

<a id="sym-1378436"></a>

## FMeshBuilderOneFrameResources::IsValidForRendering

Source/Runtime/Engine/Public/MeshBuilderOneFrameResources.h, строка 16 · function

```
bool FMeshBuilderOneFrameResources::IsValidForRendering()
```

AST · строки 16–19

```
18 Возвращает VertexBuffer && IndexBuffer && PrimitiveUniformBuffer && VertexFactory
```

<a id="sym-1378437"></a>

## FLumenCardBuildData::ContainsNaN

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 31 · function

```
bool FLumenCardBuildData::ContainsNaN() const
```

Возвращает результат OBB.ContainsNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает OBB.ContainsNaN()
```

<a id="sym-1378438"></a>

## operator <<

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 36 · function

```
FArchive & operator <<(FArchive & Ar,FLumenCardBuildData & Data)
```

Границы Ctags · строки 36–42

```
39 Операция — Ar << Data.OBB
40 Операция — Ar << Data.AxisAlignedDirectionIndex
41 Возвращает Ar
```

<a id="sym-1378439"></a>

## FLumenCardBuildDebugData::Init

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 86 · function

```
void FLumenCardBuildDebugData::Init()
```

AST · строки 86–92

```
88 Вызывает Surfels.Reset()
89 Вызывает SurfelRays.Reset()
90 Вызывает Clusters.Reset()
91 Записывает в NumSurfels значение 0
```

<a id="sym-1378440"></a>

## FMeshCardsBuildData::ContainsNaN

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 105 · function

```
bool FMeshCardsBuildData::ContainsNaN() const
```

AST · строки 105–108

```
107 Возвращает Bounds.ContainsNaN() || CardBuildData.ContainsByPredicate([](const FLumenCardBuildData& Data) { return Data.ContainsNaN(); })
```

<a id="sym-1378441"></a>

## FMeshCardsBuildData::ContainsNaN::__anonecfa49580102

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 107 · function

```
FMeshCardsBuildData::ContainsNaN::__anonecfa49580102(const FLumenCardBuildData& Data)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Возвращает Data.ContainsNaN()
```

<a id="sym-1378442"></a>

## FMeshCardsBuildData::FitToNewBounds

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 110 · prototype

```
void FMeshCardsBuildData::FitToNewBounds(const FBox & NewBounds)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339096)

<a id="sym-1378443"></a>

## operator <<

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 112 · function

```
FArchive & operator <<(FArchive & Ar,FMeshCardsBuildData & Data)
```

Границы Ctags · строки 112–119

```
115 Операция — Ar << Data.Bounds
116 Операция — Ar << Data.bMostlyTwoSided
117 Операция — Ar << Data.CardBuildData
118 Возвращает Ar
```

<a id="sym-1378444"></a>

## FCardRepresentationDataId::IsValid

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 128 · function

```
bool FCardRepresentationDataId::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

AST · строки 128–131

```
130 Возвращает Value != 0
```

<a id="sym-1378445"></a>

## FCardRepresentationDataId::operator ==

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 133 · function

```
bool FCardRepresentationDataId::operator ==(FCardRepresentationDataId B) const
```

Результат определяет оператор == для левого операнда Value и правого операнда B.Value.

AST · строки 133–136

```
135 Возвращает Value == B.Value
```

<a id="sym-1378446"></a>

## GetTypeHash

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 138 · function

```
uint32 GetTypeHash(FCardRepresentationDataId DataId)
```

Возвращает результат GetTypeHash с аргументами DataId.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает GetTypeHash(DataId.Value)
```

<a id="sym-1378447"></a>

## FCardRepresentationData::FCardRepresentationData

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 153 · function

```
FCardRepresentationData::FCardRepresentationData()
```

AST · строки 153–158

```
156 Объявляет — static std::atomic<uint32> NextCardRepresentationId { 1 };
157 Записывает в CardRepresentationDataId.Value значение NextCardRepresentationId++
```

<a id="sym-1378448"></a>

## FCardRepresentationData::GetResourceSizeEx

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 160 · function

```
void FCardRepresentationData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 160–163

```
162 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
```

<a id="sym-1378449"></a>

## FCardRepresentationData::GetResourceSizeBytes

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 165 · function

```
SIZE_T FCardRepresentationData::GetResourceSizeBytes() const
```

AST · строки 165–170

```
167 Объявляет — FResourceSizeEx ResSize;
168 Вызывает GetResourceSizeEx(ResSize)
169 Возвращает ResSize.GetTotalMemoryBytes()
```

<a id="sym-1378450"></a>

## FCardRepresentationData::ContainsNaN

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 172 · function

```
bool FCardRepresentationData::ContainsNaN() const
```

Возвращает результат MeshCardsBuildData.ContainsNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает MeshCardsBuildData.ContainsNaN()
```

<a id="sym-1378451"></a>

## FCardRepresentationData::CacheDerivedData

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 179 · prototype

```
void FCardRepresentationData::CacheDerivedData(const FString & InDDCKey,UStaticMesh * Mesh,UStaticMesh * GenerateSource,int32 MaxLumenMeshCards,bool bGenerateDistanceFieldAsIfTwoSided,FSourceMeshDataForDerivedDataTask && OptionalSourceMeshData=FSourceMeshDataForDerivedDataTask (),TArray<FSignedDistanceFieldBuildPartData> && OptionalPartData=TArray<FSignedDistanceFieldBuildPartData> ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339095)

<a id="sym-1378452"></a>

## FCardRepresentationData::CacheDerivedData

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 189 · function

```
void FCardRepresentationData::CacheDerivedData(const FString & InDDCKey,const ITargetPlatform * TargetPlatform,UStaticMesh * Mesh,UStaticMesh * GenerateSource,int32 MaxLumenMeshCards,bool bGenerateDistanceFieldAsIfTwoSided,FSourceMeshDataForDerivedDataTask * OptionalSourceMeshData)
```

AST · строки 189–199

```
198 Вызывает CacheDerivedData(InDDCKey, Mesh, GenerateSource, MaxLumenMeshCards, bGenerateDistanceFieldAsIfTwoSided, OptionalSourceMeshData ? *OptionalSourceMeshData : FSourceMeshDataForDerivedDataTask())
```

<a id="sym-1378453"></a>

## operator <<

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 203 · function

```
FArchive & operator <<(FArchive & Ar,FCardRepresentationData & Data)
```

Границы Ctags · строки 203–208

```
206 Операция — Ar << Data.MeshCardsBuildData
207 Возвращает Ar
```

<a id="sym-1378454"></a>

## FAsyncCardRepresentationTaskWorker::FAsyncCardRepresentationTaskWorker

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 216 · function

```
FAsyncCardRepresentationTaskWorker::FAsyncCardRepresentationTaskWorker(FAsyncCardRepresentationTask & InTask)
```

AST · строки 216–219

```
217 Инициализирует — : Task(InTask)
218 Пустое тело функции.
```

<a id="sym-1378455"></a>

## FAsyncCardRepresentationTaskWorker::GetStatId

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 221 · function

```
TStatId FAsyncCardRepresentationTaskWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncCardRepresentationTaskWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncCardRepresentationTaskWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1378456"></a>

## FAsyncCardRepresentationTaskWorker::DoWork

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 226 · prototype

```
void FAsyncCardRepresentationTaskWorker::DoWork()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339102)

<a id="sym-1378457"></a>

## FCardRepresentationAsyncQueue::FCardRepresentationAsyncQueue

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 258 · prototype

```
FCardRepresentationAsyncQueue::FCardRepresentationAsyncQueue()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339097)

<a id="sym-1378458"></a>

## FCardRepresentationAsyncQueue::~FCardRepresentationAsyncQueue

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 260 · prototype

```
FCardRepresentationAsyncQueue::~FCardRepresentationAsyncQueue()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339099)

<a id="sym-1378459"></a>

## FCardRepresentationAsyncQueue::AddTask

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 263 · prototype

```
void FCardRepresentationAsyncQueue::AddTask(FAsyncCardRepresentationTask * Task)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339117)

Комментарий исходника

```
Adds a new build task.
```

<a id="sym-1378460"></a>

## FCardRepresentationAsyncQueue::CancelBuild

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 266 · prototype

```
void FCardRepresentationAsyncQueue::CancelBuild(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339118)

Комментарий исходника

```
Cancel the build on this specific static mesh or block until it is completed if already started.
```

<a id="sym-1378461"></a>

## FCardRepresentationAsyncQueue::CancelBuilds

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 269 · prototype

```
void FCardRepresentationAsyncQueue::CancelBuilds(const TSet<UStaticMesh * > & InStaticMeshes)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339119)

Комментарий исходника

```
Cancel the build on these meshes or block until they are completed if already started.
```

<a id="sym-1378462"></a>

## FCardRepresentationAsyncQueue::CancelAllOutstandingBuilds

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 272 · prototype

```
void FCardRepresentationAsyncQueue::CancelAllOutstandingBuilds()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339121)

Комментарий исходника

```
Blocks the main thread until the async build are either canceled or completed.
```

<a id="sym-1378463"></a>

## FCardRepresentationAsyncQueue::BlockUntilBuildComplete

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 275 · prototype

```
void FCardRepresentationAsyncQueue::BlockUntilBuildComplete(UStaticMesh * InStaticMesh,bool bWarnIfBlocked)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339127)

Комментарий исходника

```
Blocks the main thread until the async build of the specified mesh is complete.
```

<a id="sym-1378464"></a>

## FCardRepresentationAsyncQueue::BlockUntilAllBuildsComplete

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 278 · prototype

```
void FCardRepresentationAsyncQueue::BlockUntilAllBuildsComplete()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339128)

Комментарий исходника

```
Blocks the main thread until all async builds complete.
```

<a id="sym-1378465"></a>

## FCardRepresentationAsyncQueue::ProcessAsyncTasks

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 281 · prototype

```
void FCardRepresentationAsyncQueue::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339130)

Комментарий исходника

```
Called once per frame, fetches completed tasks and applies them to the scene.
```

<a id="sym-1378466"></a>

## FCardRepresentationAsyncQueue::ProcessAsyncTasksForMesh

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 284 · prototype

```
void FCardRepresentationAsyncQueue::ProcessAsyncTasksForMesh(const UStaticMesh * InStaticMesh,bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339131)

Комментарий исходника

```
Fetches completed tasks for a specific static mesh and applies them to the scene
```

<a id="sym-1378467"></a>

## FCardRepresentationAsyncQueue::Shutdown

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 287 · prototype

```
void FCardRepresentationAsyncQueue::Shutdown()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339133)

Комментарий исходника

```
Blocks until it is safe to shut down (worker threads are idle).
```

<a id="sym-1378468"></a>

## FCardRepresentationAsyncQueue::GetNumOutstandingTasks

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 289 · function

```
int32 FCardRepresentationAsyncQueue::GetNumOutstandingTasks() const
```

AST · строки 289–293

```
291 Объявляет — FScopeLock Lock(&CriticalSection);
292 Возвращает ReferencedTasks.Num()
```

<a id="sym-1378469"></a>

## FCardRepresentationAsyncQueue::GetNumOutstandingTasks

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 296 · prototype

```
int32 FCardRepresentationAsyncQueue::GetNumOutstandingTasks(const UStaticMesh * InStaticMesh) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339126)

Комментарий исходника

```
Returns the number of outstanding referenced tasks for a specific static mesh.
```

<a id="sym-1378470"></a>

## FCardRepresentationAsyncQueue::GetStaticAssetTypeName

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 299 · prototype

```
FName FCardRepresentationAsyncQueue::GetStaticAssetTypeName()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339103)

Комментарий исходника

```
Get the name of the asset type this compiler handles
```

<a id="sym-1378471"></a>

## FCardRepresentationAsyncQueue::GetAssetTypeName

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 305 · prototype

```
FName FCardRepresentationAsyncQueue::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339104)

<a id="sym-1378472"></a>

## FCardRepresentationAsyncQueue::GetAssetNameFormat

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 306 · prototype

```
FTextFormat FCardRepresentationAsyncQueue::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339105)

<a id="sym-1378473"></a>

## FCardRepresentationAsyncQueue::GetDependentTypeNames

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 307 · prototype

```
TArrayView<FName> FCardRepresentationAsyncQueue::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339106)

<a id="sym-1378474"></a>

## FCardRepresentationAsyncQueue::GetNumRemainingAssets

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 308 · prototype

```
int32 FCardRepresentationAsyncQueue::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339107)

<a id="sym-1378475"></a>

## FCardRepresentationAsyncQueue::FinishAllCompilation

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 309 · prototype

```
void FCardRepresentationAsyncQueue::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339108)

<a id="sym-1378476"></a>

## FCardRepresentationAsyncQueue::ProcessPendingTasks

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 311 · prototype

```
void FCardRepresentationAsyncQueue::ProcessPendingTasks()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339115)

<a id="sym-1378477"></a>

## FCardRepresentationAsyncQueue::ProcessPendingTasksForMesh

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 312 · prototype

```
void FCardRepresentationAsyncQueue::ProcessPendingTasksForMesh(const UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339116)

<a id="sym-1378478"></a>

## FCardRepresentationAsyncQueue::Build

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 317 · prototype

```
void FCardRepresentationAsyncQueue::Build(FAsyncCardRepresentationTask * Task)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339129)

Комментарий исходника

```
Builds a single task. Called from the worker thread.
```

<a id="sym-1378479"></a>

## FCardRepresentationAsyncQueue::RescheduleBackgroundTask

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 320 · prototype

```
void FCardRepresentationAsyncQueue::RescheduleBackgroundTask(FAsyncCardRepresentationTask * InTask,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339122)

Комментарий исходника

```
Change the priority of the background task.
```

<a id="sym-1378480"></a>

## FCardRepresentationAsyncQueue::StartBackgroundTask

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 323 · prototype

```
void FCardRepresentationAsyncQueue::StartBackgroundTask(FAsyncCardRepresentationTask * Task)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339113)

Комментарий исходника

```
Task will be sent to a background worker.
```

<a id="sym-1378481"></a>

## FCardRepresentationAsyncQueue::RunImmediateTask

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 326 · prototype

```
void FCardRepresentationAsyncQueue::RunImmediateTask(FAsyncCardRepresentationTask * Task)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339114)

Комментарий исходника

```
Task is being run immediately from an existing background worker (typically FAsyncDistanceFieldTask).
```

<a id="sym-1378482"></a>

## FCardRepresentationAsyncQueue::CancelAndDeleteTaskByPredicate

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 329 · prototype

```
void FCardRepresentationAsyncQueue::CancelAndDeleteTaskByPredicate(TFunctionRef<bool (FAsyncCardRepresentationTask *)> ShouldCancelPredicate)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339110)

Комментарий исходника

```
Cancel or finish any work for any task matching the predicate.
```

<a id="sym-1378483"></a>

## FCardRepresentationAsyncQueue::CancelAndDeleteTask

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 332 · prototype

```
void FCardRepresentationAsyncQueue::CancelAndDeleteTask(const TSet<FAsyncCardRepresentationTask * > & Tasks)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339112)

Комментарий исходника

```
Cancel or finish any work for the given task.
```

<a id="sym-1378484"></a>

## FCardRepresentationAsyncQueue::FinishCompilationForObjects

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 335 · prototype

```
void FCardRepresentationAsyncQueue::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339123)

Комментарий исходника

```
Handle generic finish compilation
```

<a id="sym-1378485"></a>

## FCardRepresentationAsyncQueue::MarkCompilationAsCanceled

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 338 · prototype

```
void FCardRepresentationAsyncQueue::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339124)

Комментарий исходника

```
Mark compilation of the provided objects as canceled.
```

<a id="sym-1378486"></a>

## FCardRepresentationAsyncQueue::IsTaskInvalid

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 341 · prototype

```
bool FCardRepresentationAsyncQueue::IsTaskInvalid(FAsyncCardRepresentationTask * Task) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339109)

Комментарий исходника

```
Return whether the task has become invalid and should be canceled (i.e. reference unreachable objects)
```

<a id="sym-1378487"></a>

## FCardRepresentationAsyncQueue::OnPostReachabilityAnalysis

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 344 · prototype

```
void FCardRepresentationAsyncQueue::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339100)

Комментарий исходника

```
Used to cancel tasks that are not needed anymore when garbage collection occurs
```

<a id="sym-1378488"></a>

## FCardRepresentationAsyncQueue::FinalizeAndDeleteTask

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 348 · prototype

```
void FCardRepresentationAsyncQueue::FinalizeAndDeleteTask(FAsyncCardRepresentationTask * InTask,FObjectCacheContextScope & InObjectCacheScope)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339132)

Комментарий исходника

```
Finishes a singular async task to completion and deletes its owner task
```

<a id="sym-1378489"></a>

## AppendMeshCardConstantsToClassSchema

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 378 · prototype

```
void AppendMeshCardConstantsToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339089)

Комментарий исходника

```
IncrementalCook: Any UClass that uses data created by BeginCacheMeshCardRepresentation must add the version
numbers for that calculation to their ClassSchema, to invalidate their cooked data when those constants change.
This function handles that appending.
```

<a id="sym-1378490"></a>

## BuildCardRepresentationDerivedDataKey

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 380 · prototype

```
FString BuildCardRepresentationDerivedDataKey(const FString & InMeshKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378491"></a>

## BeginCacheMeshCardRepresentation

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 382 · prototype

```
void BeginCacheMeshCardRepresentation(UStaticMesh * StaticMeshAsset,class FStaticMeshRenderData & RenderData,const FString & DistanceFieldKey,FSourceMeshDataForDerivedDataTask && OptionalSourceMeshData=FSourceMeshDataForDerivedDataTask (),TArray<FSignedDistanceFieldBuildPartData> && OptionalPartData=TArray<FSignedDistanceFieldBuildPartData> ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339094)

<a id="sym-1378492"></a>

## BeginCacheMeshCardRepresentation

Source/Runtime/Engine/Public/MeshCardBuild.h, строка 390 · function

```
void BeginCacheMeshCardRepresentation(const ITargetPlatform * TargetPlatform,UStaticMesh * StaticMeshAsset,class FStaticMeshRenderData & RenderData,const FString & DistanceFieldKey,FSourceMeshDataForDerivedDataTask * OptionalSourceMeshData)
```

AST · строки 390–398

```
397 Вызывает BeginCacheMeshCardRepresentation(StaticMeshAsset, RenderData, DistanceFieldKey, OptionalSourceMeshData ? *OptionalSourceMeshData : FSourceMeshDataForDerivedDataTask())
```

<a id="sym-1378493"></a>

## MeshCardRepresentation::GetMinDensity

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 26 · prototype

```
float MeshCardRepresentation::GetMinDensity()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339082)

Комментарий исходника

```
Generation config
```

<a id="sym-1378494"></a>

## MeshCardRepresentation::GetNormalTreshold

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 27 · prototype

```
float MeshCardRepresentation::GetNormalTreshold()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339083)

<a id="sym-1378495"></a>

## MeshCardRepresentation::IsDebugMode

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 30 · prototype

```
bool MeshCardRepresentation::IsDebugMode()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339084)

Комментарий исходника

```
Debugging
```

<a id="sym-1378496"></a>

## MeshCardRepresentation::GetDebugSurfelDirection

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 31 · prototype

```
int32 MeshCardRepresentation::GetDebugSurfelDirection()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339085)

<a id="sym-1378497"></a>

## MeshCardRepresentation::GetAxisAlignedDirection

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 34 · prototype

```
FVector3f MeshCardRepresentation::GetAxisAlignedDirection(uint32 AxisAlignedDirectionIndex)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339086)

Комментарий исходника

```
Util
```

<a id="sym-1378498"></a>

## MeshCardRepresentation::GetAxisAlignedDirectionIndex

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 35 · prototype

```
int32 MeshCardRepresentation::GetAxisAlignedDirectionIndex(const FVector3f & Direction)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339087)

<a id="sym-1378499"></a>

## MeshCardRepresentation::SetCardsFromBounds

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 36 · prototype

```
void MeshCardRepresentation::SetCardsFromBounds(FMeshCardsBuildData & CardData,ELumenCardDilationMode DilationMode=ELumenCardDilationMode::Disabled,bool bCardCoversHalfBounds=false)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339088)

<a id="sym-1378500"></a>

## TLumenCardOBB::TLumenCardOBB

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 50 · prototype

```
TLumenCardOBB::TLumenCardOBB()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378501"></a>

## TLumenCardOBB::TLumenCardOBB

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 57 · function

```
TLumenCardOBB::TLumenCardOBB(EForceInit)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Reset()
```

<a id="sym-1378502"></a>

## TLumenCardOBB::TLumenCardOBB

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 64 · function

```
TLumenCardOBB::TLumenCardOBB(const TLumenCardOBB<FArg> & From)
```

AST · строки 64–71

```
66 Записывает в Origin значение UE::Math::TVector<T>(From.Origin)
67 Записывает в AxisX значение From.AxisX
68 Записывает в AxisY значение From.AxisY
69 Записывает в AxisZ значение From.AxisZ
70 Записывает в Extent значение From.Extent
```

<a id="sym-1378503"></a>

## TLumenCardOBB::Reset

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 73 · function

```
void TLumenCardOBB::Reset()
```

AST · строки 73–80

```
75 Записывает в Origin значение UE::Math::TVector<T>::ZeroVector
76 Записывает в AxisX значение UE::Math::TVector<float>::ZeroVector
77 Записывает в AxisY значение UE::Math::TVector<float>::ZeroVector
78 Записывает в AxisZ значение UE::Math::TVector<float>::ZeroVector
79 Записывает в Extent значение UE::Math::TVector<float>::ZeroVector
```

<a id="sym-1378504"></a>

## TLumenCardOBB::GetDirection

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 82 · function

```
UE::Math::TVector<float> TLumenCardOBB::GetDirection() const
```

AST · строки 82–85

```
84 Возвращает AxisZ
```

<a id="sym-1378505"></a>

## TLumenCardOBB::GetCardToLocal

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 87 · function

```
UE::Math::TMatrix<T> TLumenCardOBB::GetCardToLocal() const
```

AST · строки 87–94

```
89 Возвращает UE::Math::TMatrix<T>( UE::Math::TVector<T>(AxisX), UE::Math::TVector<T>(AxisY), UE::Math::TVector<T>(AxisZ), Origin)
```

<a id="sym-1378506"></a>

## TLumenCardOBB::RotateCardToLocal

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 96 · function

```
UE::Math::TVector<float> TLumenCardOBB::RotateCardToLocal(UE::Math::TVector<float> Vector3) const
```

AST · строки 96–99

```
98 Возвращает Vector3.X * AxisX + Vector3.Y * AxisY + Vector3.Z * AxisZ
```

<a id="sym-1378507"></a>

## TLumenCardOBB::RotateLocalToCard

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 101 · function

```
UE::Math::TVector<float> TLumenCardOBB::RotateLocalToCard(UE::Math::TVector<float> Vector3) const
```

AST · строки 101–104

```
103 Возвращает UE::Math::TVector<float>(Vector3 | AxisX, Vector3 | AxisY, Vector3 | AxisZ)
```

<a id="sym-1378508"></a>

## TLumenCardOBB::TransformLocalToCard

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 106 · function

```
UE::Math::TVector<float> TLumenCardOBB::TransformLocalToCard(UE::Math::TVector<T> LocalPosition) const
```

AST · строки 106–110

```
108 Объявляет — const UE::Math::TVector<float> Offset(LocalPosition - Origin);
109 Возвращает UE::Math::TVector<float>(Offset | AxisX, Offset | AxisY, Offset | AxisZ)
```

<a id="sym-1378509"></a>

## TLumenCardOBB::TransformCardToLocal

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 112 · function

```
UE::Math::TVector<T> TLumenCardOBB::TransformCardToLocal(UE::Math::TVector<float> CardPosition) const
```

AST · строки 112–115

```
114 Возвращает Origin + UE::Math::TVector<T>(CardPosition.X * AxisX + CardPosition.Y * AxisY + CardPosition.Z * AxisZ)
```

<a id="sym-1378510"></a>

## TLumenCardOBB::ComputeSquaredDistanceToPoint

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 117 · function

```
float TLumenCardOBB::ComputeSquaredDistanceToPoint(UE::Math::TVector<T> WorldPosition) const
```

AST · строки 117–121

```
119 Объявляет — const UE::Math::TVector<float> CardPositon = TransformLocalToCard(WorldPosition);
120 Возвращает ::ComputeSquaredDistanceFromBoxToPoint(-Extent, Extent, CardPositon)
```

<a id="sym-1378511"></a>

## TLumenCardOBB::Transform

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 124 · function

```
TLumenCardOBB<TT> TLumenCardOBB::Transform(UE::Math::TMatrix<TT> LocalToWorld,bool * bAxisXFlippedPtr=nullptr) const
```

AST · строки 124–151

```
126 Объявляет — TLumenCardOBB<TT> WorldOBB;
127 Записывает в WorldOBB.Origin значение LocalToWorld.TransformPosition(UE::Math::TVector<TT>(Origin))
129 Объявляет — const UE::Math::TVector<TT> ScaledXAxis(LocalToWorld.TransformVector(UE::Math::TVector<TT>(AxisX)));
130 Объявляет — const UE::Math::TVector<TT> ScaledYAxis(LocalToWorld.TransformVector(UE::Math::TVector<TT>(AxisY)));
131 Объявляет — const UE::Math::TVector<TT> ScaledZAxis(LocalToWorld.TransformVector(UE::Math::TVector<TT>(AxisZ)));
132 Объявляет — const TT XAxisLength = ScaledXAxis.Size();
133 Объявляет — const TT YAxisLength = ScaledYAxis.Size();
134 Объявляет — const TT ZAxisLength = ScaledZAxis.Size();
137 Записывает в WorldOBB.AxisY значение FVector3f(ScaledYAxis / FMath::Max(YAxisLength, TT(UE_DELTA)))
138 Записывает в WorldOBB.AxisZ значение FVector3f(ScaledZAxis / FMath::Max(ZAxisLength, TT(UE_DELTA)))
139 Записывает в WorldOBB.AxisX значение FVector3f::CrossProduct(WorldOBB.AxisZ, WorldOBB.AxisY)
140 Вызывает FVector3f::CreateOrthonormalBasis(WorldOBB.AxisX, WorldOBB.AxisY, WorldOBB.AxisZ)
142 Если (bAxisXFlippedPtr)
144   Записывает в *bAxisXFlippedPtr значение FVector3f::DotProduct(FVector3f(ScaledXAxis), WorldOBB.AxisX) < 0.0f
147 Записывает в WorldOBB.Extent значение Extent * UE::Math::TVector<float>(XAxisLength, YAxisLength, ZAxisLength)
148 Записывает в WorldOBB.Extent.Z значение FMath::Max(WorldOBB.Extent.Z, 1.0f)
150 Возвращает WorldOBB
```

<a id="sym-1378512"></a>

## TLumenCardOBB::GetBox

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 153 · function

```
UE::Math::TBox<T> TLumenCardOBB::GetBox() const
```

AST · строки 153–158

```
155 Объявляет — UE::Math::TVector<T> BoxMin(AxisX.GetAbs() * -Extent.X + AxisY.GetAbs() * -Extent.Y + AxisZ.GetAbs() * -Extent.Z);
156 Объявляет — UE::Math::TVector<T> BoxMax(AxisX.GetAbs() * +Extent.X + AxisY.GetAbs() * +Extent.Y + AxisZ.GetAbs() * +Extent.Z);
157 Возвращает UE::Math::TBox<T>(BoxMin + Origin, BoxMax + Origin)
```

<a id="sym-1378513"></a>

## TLumenCardOBB::ContainsNaN

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 160 · function

```
bool TLumenCardOBB::ContainsNaN() const
```

AST · строки 160–163

```
162 Возвращает Origin.ContainsNaN() || AxisX.ContainsNaN() || AxisY.ContainsNaN() || AxisZ.ContainsNaN() || Extent.ContainsNaN()
```

<a id="sym-1378514"></a>

## operator <<

Source/Runtime/Engine/Public/MeshCardRepresentation.h, строка 165 · function

```
FArchive & operator <<(FArchive & Ar,TLumenCardOBB<T> & Data)
```

Границы Ctags · строки 165–173

```
167 Операция — Ar << Data.AxisX
168 Операция — Ar << Data.AxisY
169 Операция — Ar << Data.AxisZ
170 Операция — Ar << Data.Origin
171 Операция — Ar << Data.Extent
172 Возвращает Ar
```

<a id="sym-1378515"></a>

## FMeshComponentHelper::GetMaterialRelevance

Source/Runtime/Engine/Public/MeshComponentHelper.h, строка 16 · prototype

```
FMaterialRelevance FMeshComponentHelper::GetMaterialRelevance(const T & Component,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1379.md#sym-1378517)

<a id="sym-1378516"></a>

## FMeshComponentHelper::GetMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Public/MeshComponentHelper.h, строка 19 · prototype

```
void FMeshComponentHelper::GetMaterialSlotsOverlayMaterial(const T & Component,TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials)
```

[Разбор связанной реализации](symbols-1379.md#sym-1378518)

<a id="sym-1378517"></a>

## FMeshComponentHelper::GetMaterialRelevance

Source/Runtime/Engine/Public/MeshComponentHelper.h, строка 23 · function

```
FMaterialRelevance FMeshComponentHelper::GetMaterialRelevance(const T & Component,EShaderPlatform InShaderPlatform)
```

AST · строки 23–63

```
26 Объявляет — FMaterialRelevance Result;
27 Цикл — for (int32 ElementIndex = 0; ElementIndex < Component.GetNumMaterials(); ElementIndex++)
29   Объявляет — UMaterialInterface const* MaterialInterface = Component.GetMaterial(ElementIndex);
30   Если (!MaterialInterface)
32     Записывает в MaterialInterface значение UMaterial::GetDefaultMaterial(MD_Surface)
34   Обновляет Result операцией |= с MaterialInterface->GetRelevance_Concurrent(InShaderPlatform)
37 Объявляет — TArray<TObjectPtr<UMaterialInterface>> AssetAndComponentMaterialSlotsOverlayMaterial;
38 Вызывает Component.GetMaterialSlotsOverlayMaterial(AssetAndComponentMaterialSlotsOverlayMaterial)
39 Объявляет — bool bAllMaterialSlotOverride = true;
40 Перебор — for (const TObjectPtr<UMaterialInterface>& MaterialInterface : AssetAndComponentMaterialSlotsOverlayMaterial)
42   Если (MaterialInterface)
44     Обновляет Result операцией |= с MaterialInterface->GetRelevance_Concurrent(InShaderPlatform)
46   Иначе
48     Записывает в bAllMaterialSlotOverride значение false
53 Если (!bAllMaterialSlotOverride)
55   Объявляет — UMaterialInterface const* OverlayMaterialInterface = Component.GetOverlayMaterial();
56   Если (OverlayMaterialInterface != nullptr)
58     Обновляет Result операцией |= с OverlayMaterialInterface->GetRelevance_Concurrent(InShaderPlatform)
62 Возвращает Result
```

<a id="sym-1378518"></a>

## FMeshComponentHelper::GetMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Public/MeshComponentHelper.h, строка 66 · function

```
void FMeshComponentHelper::GetMaterialSlotsOverlayMaterial(const T & Component,TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials)
```

AST · строки 66–88

```
69 Записывает в OutMaterialSlotOverlayMaterials значение Component.GetComponentMaterialSlotsOverlayMaterial()
72 Объявляет — TArray<TObjectPtr<UMaterialInterface>> AssetMaterialSlotOverlayMaterials;
73 Вызывает Component.GetDefaultMaterialSlotsOverlayMaterial(AssetMaterialSlotOverlayMaterials)
76 Цикл — for (int32 SlotIndex = 0; SlotIndex < AssetMaterialSlotOverlayMaterials.Num(); ++SlotIndex)
78   Если (!OutMaterialSlotOverlayMaterials.IsValidIndex(SlotIndex))
80     Вызывает OutMaterialSlotOverlayMaterials.AddZeroed()
83   Если (!OutMaterialSlotOverlayMaterials[SlotIndex])
85     Записывает в OutMaterialSlotOverlayMaterials[SlotIndex] значение AssetMaterialSlotOverlayMaterials[SlotIndex]
```

<a id="sym-1378519"></a>

## FMeshElementCollector::GetPDI

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 30 · prototype

```
FPrimitiveDrawInterface * FMeshElementCollector::GetPDI(int32 ViewIndex)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349333)

Комментарий исходника

```
Accesses the PDI for drawing lines, sprites, etc.
```

<a id="sym-1378520"></a>

## FMeshElementCollector::GetDebugPDI

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 33 · prototype

```
FPrimitiveDrawInterface * FMeshElementCollector::GetDebugPDI(int32 ViewIndex)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349334)

<a id="sym-1378521"></a>

## FMeshElementCollector::AllocateMesh

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 40 · function

```
FMeshBatch & FMeshElementCollector::AllocateMesh()
```

Границы Ctags · строки 40–44

```
42 Объявляет — const int32 Index = MeshBatchStorage.Add(1);
43 Возвращает MeshBatchStorage[Index]
```

<a id="sym-1378522"></a>

## FMeshElementCollector::GetDynamicIndexBuffer

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 47 · function

```
FGlobalDynamicIndexBuffer & FMeshElementCollector::GetDynamicIndexBuffer()
```

Границы Ctags · строки 47–51

```
49 Вызывает check(DynamicIndexBuffer)
50 Возвращает *DynamicIndexBuffer
```

<a id="sym-1378523"></a>

## FMeshElementCollector::GetDynamicVertexBuffer

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 54 · function

```
FGlobalDynamicVertexBuffer & FMeshElementCollector::GetDynamicVertexBuffer()
```

Границы Ctags · строки 54–58

```
56 Вызывает check(DynamicVertexBuffer)
57 Возвращает *DynamicVertexBuffer
```

<a id="sym-1378524"></a>

## FMeshElementCollector::GetDynamicReadBuffer

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 61 · function

```
FGlobalDynamicReadBuffer & FMeshElementCollector::GetDynamicReadBuffer()
```

Границы Ctags · строки 61–65

```
63 Вызывает check(DynamicReadBuffer)
64 Возвращает *DynamicReadBuffer
```

<a id="sym-1378525"></a>

## FMeshElementCollector::GetRHICommandList

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 68 · function

```
FRHICommandList & FMeshElementCollector::GetRHICommandList()
```

Границы Ctags · строки 68–72

```
70 Вызывает check(RHICmdList)
71 Возвращает *RHICmdList
```

<a id="sym-1378526"></a>

## FMeshElementCollector::GetMeshBatchCount

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 75 · function

```
uint32 FMeshElementCollector::GetMeshBatchCount(uint32 ViewIndex) const
```

AST · строки 75–78

```
77 Возвращает MeshBatches[ViewIndex]->Num()
```

<a id="sym-1378527"></a>

## FMeshElementCollector::GetMeshElementCount

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 81 · function

```
uint32 FMeshElementCollector::GetMeshElementCount(uint32 ViewIndex) const
```

Возвращает результат индексирования NumMeshBatchElementsPerView значением ViewIndex. Проверка допустимости индекса внутри оператора [] зависит от типа NumMeshBatchElementsPerView.

AST · строки 81–84

```
83 Возвращает NumMeshBatchElementsPerView[ViewIndex]
```

<a id="sym-1378528"></a>

## FMeshElementCollector::AddMesh

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 89 · prototype

```
void FMeshElementCollector::AddMesh(int32 ViewIndex,FMeshBatch & MeshBatch)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349342)

Комментарий исходника

```
Adds a mesh batch to the collector for the specified view so that it can be rendered.
```

<a id="sym-1378529"></a>

## FMeshElementCollector::RegisterOneFrameMaterialProxy

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 92 · prototype

```
void FMeshElementCollector::RegisterOneFrameMaterialProxy(FMaterialRenderProxy * Proxy)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349332)

Комментарий исходника

```
Add a material render proxy that will be cleaned up automatically
```

<a id="sym-1378530"></a>

## FMeshElementCollector::CacheUniformExpressions

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 95 · prototype

```
void FMeshElementCollector::CacheUniformExpressions(FMaterialRenderProxy * Proxy,bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349341)

Комментарий исходника

```
Adds a request to force caching of uniform expressions for a material render proxy.
```

<a id="sym-1378531"></a>

## FMeshElementCollector::AllocateOneFrameResource

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 99 · function

```
T & FMeshElementCollector::AllocateOneFrameResource(ARGS &&...Args)
```

Границы Ctags · строки 99–102

```
101 Возвращает *OneFrameResources.Create<T>(Forward<ARGS>(Args)...)
```

<a id="sym-1378532"></a>

## FMeshElementCollector::ShouldUseTasks

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 105 · function

```
bool FMeshElementCollector::ShouldUseTasks() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-1378533"></a>

## FMeshElementCollector::AddTask

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 111 · function

```
void FMeshElementCollector::AddTask(TFunction<void ()> && Task)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1378534"></a>

## FMeshElementCollector::AddTask

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 114 · function

```
void FMeshElementCollector::AddTask(const TFunction<void ()> & Task)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1378535"></a>

## FMeshElementCollector::ProcessTasks

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 117 · function

```
void FMeshElementCollector::ProcessTasks()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1378536"></a>

## FMeshElementCollector::GetFeatureLevel

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 119 · function

```
ERHIFeatureLevel::Type FMeshElementCollector::GetFeatureLevel() const
```

AST · строки 119–122

```
121 Возвращает FeatureLevel
```

<a id="sym-1378537"></a>

## FMeshElementCollector::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 137 · prototype

```
FMeshElementCollector::FRIEND_ENUM_CLASS_FLAGS(ECommitFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1378538"></a>

## FMeshElementCollector::FMeshElementCollector

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 139 · prototype

```
FMeshElementCollector::FMeshElementCollector(ERHIFeatureLevel::Type InFeatureLevel,FSceneRenderingBulkObjectAllocator & InBulkAllocator,ECommitFlags CommitFlags=ECommitFlags::None)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349330)

<a id="sym-1378539"></a>

## FMeshElementCollector::~FMeshElementCollector

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 141 · prototype

```
FMeshElementCollector::~FMeshElementCollector()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349331)

<a id="sym-1378540"></a>

## FMeshElementCollector::SetPrimitive

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 143 · prototype

```
void FMeshElementCollector::SetPrimitive(const FPrimitiveSceneProxy * InPrimitiveSceneProxy,const FHitProxyId & DefaultHitProxyId)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349335)

<a id="sym-1378541"></a>

## FMeshElementCollector::Start

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 145 · prototype

```
void FMeshElementCollector::Start(FRHICommandList & RHICmdList,FGlobalDynamicVertexBuffer & DynamicVertexBuffer,FGlobalDynamicIndexBuffer & DynamicIndexBuffer,FGlobalDynamicReadBuffer & DynamicReadBuffer)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349336)

<a id="sym-1378542"></a>

## FMeshElementCollector::AddViewMeshArrays

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 151 · prototype

```
void FMeshElementCollector::AddViewMeshArrays(const FSceneView * InView,TArray<FMeshBatchAndRelevance,SceneRenderingAllocator> * ViewMeshes,FSimpleElementCollector * ViewSimpleElementCollector,FGPUScenePrimitiveCollector * DynamicPrimitiveCollector,FSimpleElementCollector * DebugSimpleElementCollector=nullptr)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349337)

<a id="sym-1378543"></a>

## FMeshElementCollector::ClearViewMeshArrays

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 161 · prototype

```
void FMeshElementCollector::ClearViewMeshArrays()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349338)

<a id="sym-1378544"></a>

## FMeshElementCollector::Commit

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 163 · prototype

```
void FMeshElementCollector::Commit()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349339)

<a id="sym-1378545"></a>

## FMeshElementCollector::Finish

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 165 · prototype

```
void FMeshElementCollector::Finish()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349340)

<a id="sym-1378546"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/MeshElementCollector.h, строка 236 · prototype

```
ENUM_CLASS_FLAGS(FMeshElementCollector::ECommitFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1378547"></a>

## FMeshMaterialShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 31 · function

```
FMeshMaterialShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType(const FShaderType * InType,int32 PermutationId,const FShaderCompilerOutput & CompilerOutput,const FUniformExpressionSet & InUniformExpressionSet,uint64 InMaterialShaderMapHash,const FString & InDebugDescription,const FShaderPipelineType * InShaderPipeline,const FVertexFactoryType * InVertexFactoryType)
```

AST · строки 31–43

```
40 Инициализирует — : FMaterialShaderType::CompiledShaderInitializerType(InType,PermutationId,CompilerOutput,InUniformExpressionSet,InMaterialShaderMapHash,InShaderPipeline,InVertexFactoryType,InDebugDescription), VertexFactoryType(InVertexFactoryType)
43 Пустое тело функции.
```

<a id="sym-1378548"></a>

## FMeshMaterialShaderType::BeginCompileShader

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 55 · prototype

```
void FMeshMaterialShaderType::BeginCompileShader(EShaderCompileJobPriority Priority,uint32 ShaderMapJobId,int32 PermutationId,EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,const FVertexFactoryType * VertexFactoryType,TArray<TRefCountPtr<FShaderCommonCompileJob>> & NewJobs,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension) const
```

Комментарий исходника

```
Enqueues a compilation for a new shader of this type.
@param Platform - The platform to compile for.
@param Material - The material to link the shader with.
@param VertexFactoryType - The vertex factory to compile with.
```

<a id="sym-1378549"></a>

## FMeshMaterialShaderType::BeginCompileShaderPipeline

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 71 · prototype

```
void FMeshMaterialShaderType::BeginCompileShaderPipeline(EShaderCompileJobPriority Priority,uint32 ShaderMapJobId,int32 PermutationId,EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,const FMaterial * Material,const FMaterialCompilationOutput & CompilationOutput,FSharedShaderCompilerEnvironment * MaterialEnvironment,const FVertexFactoryType * VertexFactoryType,const FShaderPipelineType * ShaderPipeline,TArray<TRefCountPtr<FShaderCommonCompileJob>> & NewJobs,const FString & DebugGroupName,const TCHAR * DebugDescription,const TCHAR * DebugExtension)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2621](symbols-1338.md#sym-1337740) · [строка 3457](symbols-1339.md#sym-1338145) · [строка 4102](symbols-1339.md#sym-1338158)

<a id="sym-1378550"></a>

## FMeshMaterialShaderType::FinishCompileShader

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 93 · prototype

```
FShader * FMeshMaterialShaderType::FinishCompileShader(const FUniformExpressionSet & UniformExpressionSet,uint64 MaterialShaderMapHash,const FShaderCompileJob & CurrentJob,const FShaderPipelineType * ShaderPipeline,const FString & InDebugDescription) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338828)

Комментарий исходника

```
Either creates a new instance of this type or returns an equivalent existing shader.
@param Material - The material to link the shader with.
@param CurrentJob - Compile job that was enqueued by BeginCompileShader.
```

<a id="sym-1378551"></a>

## FMeshMaterialShaderType::ShouldCompilePermutation

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 109 · prototype

```
bool FMeshMaterialShaderType::ShouldCompilePermutation(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,int32 PermutationId,EShaderPermutationFlags Flags) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338829)

Комментарий исходника

```
Checks if the shader type should be cached for a particular platform, material, and vertex factory type.
@param Platform - The platform to check.
@param Material - The material to check.
@param VertexFactoryType - The vertex factory type to check.
@return True if this shader type should be cached.
```

<a id="sym-1378552"></a>

## FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 111 · prototype

```
bool FMeshMaterialShaderType::ShouldCompileVertexFactoryPermutation(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,const FShaderType * ShaderType,EShaderPermutationFlags Flags)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338830)

<a id="sym-1378553"></a>

## FMeshMaterialShaderType::ShouldCompileVertexFactoryPipeline

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 113 · prototype

```
bool FMeshMaterialShaderType::ShouldCompileVertexFactoryPipeline(const FShaderPipelineType * ShaderPipelineType,EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,EShaderPermutationFlags Flags)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338832)

<a id="sym-1378554"></a>

## FMeshMaterialShaderType::ShouldCompilePipeline

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 115 · prototype

```
bool FMeshMaterialShaderType::ShouldCompilePipeline(const FShaderPipelineType * ShaderPipelineType,EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,EShaderPermutationFlags Flags)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338831)

<a id="sym-1378555"></a>

## FMeshMaterialShaderType::SetupCompileEnvironment

Source/Runtime/Engine/Public/MeshMaterialShaderType.h, строка 123 · prototype

```
void FMeshMaterialShaderType::SetupCompileEnvironment(EShaderPlatform Platform,const FMaterialShaderParameters & MaterialParameters,const FVertexFactoryType * VertexFactoryType,int32 PermutationId,EShaderPermutationFlags PermutationFlags,FShaderCompilerEnvironment & Environment) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338833)

Комментарий исходника

```
Sets up the environment used to compile an instance of this shader type.
@param Platform - Platform to compile for.
@param Environment - The shader compile environment that the function modifies.
```

<a id="sym-1378556"></a>

## FMeshApproximationSettings::operator ==

Source/Runtime/Engine/Public/MeshMerge/MeshApproximationSettings.h, строка 273 · prototype

```
bool FMeshApproximationSettings::operator ==(const FMeshApproximationSettings & Other) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339134)

Комментарий исходника

```
Equality operator.
```

<a id="sym-1378557"></a>

## FMeshApproximationSettings::operator !=

Source/Runtime/Engine/Public/MeshMerge/MeshApproximationSettings.h, строка 276 · prototype

```
bool FMeshApproximationSettings::operator !=(const FMeshApproximationSettings & Other) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339135)

Комментарий исходника

```
Inequality.
```

<a id="sym-1378558"></a>

## FMeshApproximationSettings::PostSerialize

Source/Runtime/Engine/Public/MeshMerge/MeshApproximationSettings.h, строка 280 · prototype

```
void FMeshApproximationSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339136)

Комментарий исходника

```
Handles deprecated properties
```

<a id="sym-1378559"></a>

## FMeshInstancingSettings::FMeshInstancingSettings

Source/Runtime/Engine/Public/MeshMerge/MeshInstancingSettings.h, строка 19 · prototype

```
FMeshInstancingSettings::FMeshInstancingSettings()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339137)

<a id="sym-1378560"></a>

## FMeshMergingSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MeshMerge/MeshMergingSettings.h, строка 59 · prototype

```
FMeshMergingSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1378561"></a>

## FMeshMergingSettings::FMeshMergingSettings

Source/Runtime/Engine/Public/MeshMerge/MeshMergingSettings.h, строка 202 · prototype

```
FMeshMergingSettings::FMeshMergingSettings()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339138)

Комментарий исходника

```
Default settings.
```

<a id="sym-1378562"></a>

## FMeshMergingSettings::PostSerialize

Source/Runtime/Engine/Public/MeshMerge/MeshMergingSettings.h, строка 206 · prototype

```
void FMeshMergingSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339139)

Комментарий исходника

```
Handles deprecated properties
```

<a id="sym-1378563"></a>

## FMeshProxySettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MeshMerge/MeshProxySettings.h, строка 35 · prototype

```
FMeshProxySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1378564"></a>

## FMeshProxySettings::FMeshProxySettings

Source/Runtime/Engine/Public/MeshMerge/MeshProxySettings.h, строка 165 · prototype

```
FMeshProxySettings::FMeshProxySettings()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339140)

Комментарий исходника

```
Default settings.
```

<a id="sym-1378565"></a>

## FMeshProxySettings::operator ==

Source/Runtime/Engine/Public/MeshMerge/MeshProxySettings.h, строка 168 · prototype

```
bool FMeshProxySettings::operator ==(const FMeshProxySettings & Other) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339141)

Комментарий исходника

```
Equality operator.
```

<a id="sym-1378566"></a>

## FMeshProxySettings::operator !=

Source/Runtime/Engine/Public/MeshMerge/MeshProxySettings.h, строка 171 · prototype

```
bool FMeshProxySettings::operator !=(const FMeshProxySettings & Other) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339142)

Комментарий исходника

```
Inequality.
```

<a id="sym-1378567"></a>

## FMeshProxySettings::PostSerialize

Source/Runtime/Engine/Public/MeshMerge/MeshProxySettings.h, строка 175 · prototype

```
void FMeshProxySettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339143)

Комментарий исходника

```
Handles deprecated properties
```

<a id="sym-1378568"></a>

## MeshPaintVisualize::SetPaintMode

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 58 · prototype

```
void MeshPaintVisualize::SetPaintMode(EMeshPaintVisualizePaintMode::Type PaintMode)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339146)

<a id="sym-1378569"></a>

## MeshPaintVisualize::SetShowMode

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 60 · prototype

```
void MeshPaintVisualize::SetShowMode(EMeshPaintVisualizeShowMode::Type ShowMode)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339147)

<a id="sym-1378570"></a>

## MeshPaintVisualize::GetShowMode

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 61 · prototype

```
EMeshPaintVisualizeShowMode::Type MeshPaintVisualize::GetShowMode()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339148)

<a id="sym-1378571"></a>

## MeshPaintVisualize::SetChannelMode

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 63 · prototype

```
void MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Type ChannelMode)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339149)

<a id="sym-1378572"></a>

## MeshPaintVisualize::GetChannelMode

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 64 · prototype

```
EVertexColorViewMode::Type MeshPaintVisualize::GetChannelMode()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339150)

<a id="sym-1378573"></a>

## MeshPaintVisualize::SetTextureAsset

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 66 · prototype

```
void MeshPaintVisualize::SetTextureAsset(TWeakObjectPtr<UTexture> Texture)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339151)

<a id="sym-1378574"></a>

## MeshPaintVisualize::GetTextureAsset_RenderThread

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 67 · prototype

```
FRHITexture * MeshPaintVisualize::GetTextureAsset_RenderThread()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339153)

<a id="sym-1378575"></a>

## MeshPaintVisualize::SetTextureCoordinateIndex

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 69 · prototype

```
void MeshPaintVisualize::SetTextureCoordinateIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339154)

<a id="sym-1378576"></a>

## MeshPaintVisualize::GetTextureCoordinateIndex

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 70 · prototype

```
int32 MeshPaintVisualize::GetTextureCoordinateIndex()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339155)

<a id="sym-1378577"></a>

## MeshPaintVisualize::GetMaterialRenderProxy

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 73 · prototype

```
FMaterialRenderProxy * MeshPaintVisualize::GetMaterialRenderProxy(bool bIsSelected,bool bIsHovered)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339156)

Комментарий исходника

```
Get the mesh paint visualization material proxy based on the current global settings.
```

<a id="sym-1378578"></a>

## ShouldProxyUseVertexColorVisualization

Source/Runtime/Engine/Public/MeshPaintVisualize.h, строка 86 · prototype

```
bool ShouldProxyUseVertexColorVisualization(FName OwnerName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339145)

<a id="sym-1378579"></a>

## FMeshParticleVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 47 · prototype

```
FMeshParticleVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FMeshParticleVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-1378580"></a>

## FMeshParticleVertexFactory::FMeshParticleVertexFactory

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 49 · function

```
FMeshParticleVertexFactory::FMeshParticleVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 49–52

```
50 Инициализирует — : FParticleVertexFactoryBase(InFeatureLevel)
51 Пустое тело функции.
```

<a id="sym-1378581"></a>

## FMeshParticleVertexFactory::FDataType::FDataType

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 74 · function

```
FMeshParticleVertexFactory::FDataType::FDataType()
```

AST · строки 74–77

```
75 Инициализирует — : bInitialized(false)
76 Пустое тело функции.
```

<a id="sym-1378582"></a>

## FMeshParticleVertexFactory::FMeshParticleVertexFactory

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 89 · function

```
FMeshParticleVertexFactory::FMeshParticleVertexFactory(EParticleVertexFactoryType InType,ERHIFeatureLevel::Type InFeatureLevel,int32 InDynamicVertexStride,int32 InDynamicParameterVertexStride)
```

AST · строки 89–95

```
90 Инициализирует — : FParticleVertexFactoryBase(InType, InFeatureLevel) , LODIdx(0xff) , DynamicVertexStride(InDynamicVertexStride) , DynamicParameterVertexStride(InDynamicParameterVertexStride) , InstanceVerticesCPU(nullptr)
95 Пустое тело функции.
```

<a id="sym-1378583"></a>

## FMeshParticleVertexFactory::FMeshParticleVertexFactory

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 97 · function

```
FMeshParticleVertexFactory::FMeshParticleVertexFactory()
```

AST · строки 97–103

```
98 Инициализирует — : FParticleVertexFactoryBase(PVFT_MAX, ERHIFeatureLevel::Num) , LODIdx(0xff) , DynamicVertexStride(-1) , DynamicParameterVertexStride(-1) , InstanceVerticesCPU(nullptr)
103 Пустое тело функции.
```

<a id="sym-1378584"></a>

## FMeshParticleVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 108 · prototype

```
bool FMeshParticleVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339177)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1378585"></a>

## FMeshParticleVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 115 · prototype

```
void FMeshParticleVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339176)

Комментарий исходника

```
Modify compile environment to enable instancing
@param OutEnvironment - shader compile environment to modify
```

<a id="sym-1378586"></a>

## FMeshParticleVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 120 · prototype

```
void FMeshParticleVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339178)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-1378587"></a>

## FMeshParticleVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 121 · prototype

```
void FMeshParticleVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,int32 InDynamicVertexStride,int32 InDynamicParameterVertexStride,FDataType & Data,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339170)

<a id="sym-1378588"></a>

## FMeshParticleVertexFactory::SetData

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 126 · prototype

```
void FMeshParticleVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FDataType & InData)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339179)

Комментарий исходника

```
An implementation of the interface used by TSynchronizedResource to update the resource with new data from the game thread.
```

<a id="sym-1378589"></a>

## FMeshParticleVertexFactory::SetData

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 129 · prototype

```
void FMeshParticleVertexFactory::SetData(const FDataType & InData)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339180)

<a id="sym-1378590"></a>

## FMeshParticleVertexFactory::SetUniformBuffer

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 134 · function

```
void FMeshParticleVertexFactory::SetUniformBuffer(const FMeshParticleUniformBufferRef & InMeshParticleUniformBuffer)
```

Выполняет присваивание MeshParticleUniformBuffer из InMeshParticleUniformBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в MeshParticleUniformBuffer значение InMeshParticleUniformBuffer
```

<a id="sym-1378591"></a>

## FMeshParticleVertexFactory::GetUniformBuffer

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 142 · function

```
FRHIUniformBuffer * FMeshParticleVertexFactory::GetUniformBuffer()
```

AST · строки 142–145

```
144 Возвращает MeshParticleUniformBuffer
```

<a id="sym-1378592"></a>

## FMeshParticleVertexFactory::SetStrides

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 150 · function

```
void FMeshParticleVertexFactory::SetStrides(int32 InDynamicVertexStride,int32 InDynamicParameterVertexStride)
```

AST · строки 150–155

```
152 Вызывает ensure(!IsInitialized())
153 Записывает в DynamicVertexStride значение InDynamicVertexStride
154 Записывает в DynamicParameterVertexStride значение InDynamicParameterVertexStride
```

<a id="sym-1378593"></a>

## FMeshParticleVertexFactory::SetInstanceBuffer

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 160 · prototype

```
void FMeshParticleVertexFactory::SetInstanceBuffer(const FVertexBuffer * InstanceBuffer,uint32 StreamOffset,uint32 Stride)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339171)

Комментарий исходника

```
Set the source vertex buffer that contains particle instance data.
```

<a id="sym-1378594"></a>

## FMeshParticleVertexFactory::SetDynamicParameterBuffer

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 165 · prototype

```
void FMeshParticleVertexFactory::SetDynamicParameterBuffer(const FVertexBuffer * InDynamicParameterBuffer,uint32 StreamOffset,uint32 Stride)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339172)

Комментарий исходника

```
Set the source vertex buffer that contains particle dynamic parameter data.
```

<a id="sym-1378595"></a>

## FMeshParticleVertexFactory::LockPreviousTransformBuffer

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 167 · prototype

```
uint8 * FMeshParticleVertexFactory::LockPreviousTransformBuffer(FRHICommandListBase & RHICmdList,uint32 ParticleCount)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339173)

<a id="sym-1378596"></a>

## FMeshParticleVertexFactory::UnlockPreviousTransformBuffer

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 168 · prototype

```
void FMeshParticleVertexFactory::UnlockPreviousTransformBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339174)

<a id="sym-1378597"></a>

## FMeshParticleVertexFactory::GetPreviousTransformBufferSRV

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 169 · prototype

```
FRHIShaderResourceView * FMeshParticleVertexFactory::GetPreviousTransformBufferSRV() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339175)

<a id="sym-1378598"></a>

## FMeshParticleVertexFactory::Copy

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 175 · prototype

```
void FMeshParticleVertexFactory::Copy(const FMeshParticleVertexFactory & Other)
```

Комментарий исходника

```
Copy the data from another vertex factory
@param Other - factory to copy from
```

<a id="sym-1378599"></a>

## FMeshParticleVertexFactory::InitRHI

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 178 · prototype

```
void FMeshParticleVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339169)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1378600"></a>

## FMeshParticleVertexFactory::GetInstanceVerticesCPU

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 180 · function

```
FMeshParticleInstanceVertices * & FMeshParticleVertexFactory::GetInstanceVerticesCPU()
```

Границы Ctags · строки 180–183

```
182 Возвращает InstanceVerticesCPU
```

<a id="sym-1378601"></a>

## FMeshParticleVertexFactory::SetLODIdx

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 185 · function

```
void FMeshParticleVertexFactory::SetLODIdx(uint8 InLODIdx)
```

Выполняет присваивание LODIdx из InLODIdx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в LODIdx значение InLODIdx
```

<a id="sym-1378602"></a>

## FMeshParticleVertexFactory::GetLODIdx

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 190 · function

```
uint8 FMeshParticleVertexFactory::GetLODIdx() const
```

AST · строки 190–193

```
192 Возвращает LODIdx
```

<a id="sym-1378603"></a>

## FMeshParticleVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 195 · prototype

```
void FMeshParticleVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,int32 InDynamicVertexStride,int32 InDynamicParameterVertexStride,FDataType & Data,FVertexDeclarationElementList & Elements,FVertexStreamList & InOutStreams)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339168)

<a id="sym-1378604"></a>

## ConstructMeshParticleVertexFactory

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 216 · function

```
FMeshParticleVertexFactory * ConstructMeshParticleVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 216–219

```
218 Возвращает new FMeshParticleVertexFactory(InFeatureLevel)
```

<a id="sym-1378605"></a>

## ConstructMeshParticleVertexFactory

Source/Runtime/Engine/Public/MeshParticleVertexFactory.h, строка 221 · function

```
FMeshParticleVertexFactory * ConstructMeshParticleVertexFactory(EParticleVertexFactoryType InType,ERHIFeatureLevel::Type InFeatureLevel,int32 InDynamicVertexStride,int32 InDynamicParameterVertexStride)
```

AST · строки 221–224

```
223 Возвращает new FMeshParticleVertexFactory(InType, InFeatureLevel, InDynamicVertexStride, InDynamicParameterVertexStride)
```

<a id="sym-1378606"></a>

## FMeshReductionSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/MeshReductionSettings.h, строка 36 · prototype

```
FMeshReductionSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1378607"></a>

## FMeshReductionSettings::FMeshReductionSettings

Source/Runtime/Engine/Public/MeshReductionSettings.h, строка 113 · prototype

```
FMeshReductionSettings::FMeshReductionSettings()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339182)

Комментарий исходника

```
Default settings.
```

<a id="sym-1378608"></a>

## FMeshReductionSettings::operator ==

Source/Runtime/Engine/Public/MeshReductionSettings.h, строка 116 · prototype

```
bool FMeshReductionSettings::operator ==(const FMeshReductionSettings & Other) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339183)

Комментарий исходника

```
Equality operator.
```

<a id="sym-1378609"></a>

## FMeshReductionSettings::operator !=

Source/Runtime/Engine/Public/MeshReductionSettings.h, строка 119 · prototype

```
bool FMeshReductionSettings::operator !=(const FMeshReductionSettings & Other) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339184)

Комментарий исходника

```
Inequality.
```

<a id="sym-1378610"></a>

## FMeshUVChannelInfo::FMeshUVChannelInfo

Source/Runtime/Engine/Public/MeshUVChannelInfo.h, строка 17 · function

```
GENERATED_USTRUCT_BODY () FMeshUVChannelInfo::FMeshUVChannelInfo()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 17–17

```
17 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1378611"></a>

## FMeshUVChannelInfo::FMeshUVChannelInfo

Source/Runtime/Engine/Public/MeshUVChannelInfo.h, строка 20 · function

```
FMeshUVChannelInfo::FMeshUVChannelInfo(ENoInit)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1378612"></a>

## FMeshUVChannelInfo::FMeshUVChannelInfo

Source/Runtime/Engine/Public/MeshUVChannelInfo.h, строка 22 · function

```
FMeshUVChannelInfo::FMeshUVChannelInfo(float DefaultDensity)
```

AST · строки 22–28

```
22 Инициализирует — : bInitialized(true), bOverrideDensities(false)
24 Перебор — for (float& Density : LocalUVDensities)
26   Записывает в Density значение DefaultDensity
```

<a id="sym-1378613"></a>

## FMeshUVChannelInfo::IsInitialized

Source/Runtime/Engine/Public/MeshUVChannelInfo.h, строка 31 · function

```
bool FMeshUVChannelInfo::IsInitialized() const
```

AST · строки 31–44

```
33 Если (bInitialized)
35   Перебор — for (float Density : LocalUVDensities)
37     Если (Density != 0)
39       Возвращает true
43 Возвращает false
```

<a id="sym-1378614"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Misc/StatusLog.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGlobalStatus,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1378615"></a>

## operator <<

Source/Runtime/Engine/Public/Model.h, строка 58 · function

```
FArchive & operator <<(FArchive & Ar,FVert & Vert)
```

Границы Ctags · строки 58–66

```
62 Операция — Ar << Vert.pVertex << Vert.iSide
63 Операция — Ar << Vert.ShadowTexCoord
64 Операция — Ar << Vert.BackfaceShadowTexCoord
65 Возвращает Ar
```

<a id="sym-1378616"></a>

## FBspNode::IsCsg

Source/Runtime/Engine/Public/Model.h, строка 135 · function

```
bool FBspNode::IsCsg(uint32 ExtraFlags=0) const
```

AST · строки 135–138

```
137 Возвращает (NumVertices>0) && !(NodeFlags & (NF_IsNew | NF_NotCsg | ExtraFlags))
```

<a id="sym-1378617"></a>

## FBspNode::ChildOutside

Source/Runtime/Engine/Public/Model.h, строка 139 · function

```
bool FBspNode::ChildOutside(int32 IniChild,bool Outside,uint32 ExtraFlags=0) const
```

AST · строки 139–142

```
141 Возвращает IniChild ? (Outside || IsCsg(ExtraFlags)) : (Outside && !IsCsg(ExtraFlags))
```

<a id="sym-1378618"></a>

## FZoneSet::FZoneSet

Source/Runtime/Engine/Public/Model.h, строка 152 · function

```
FZoneSet::FZoneSet()
```

AST · строки 152–152

```
152 Инициализирует — : MaskBits(0)
152 Пустое тело функции.
```

<a id="sym-1378619"></a>

## FZoneSet::FZoneSet

Source/Runtime/Engine/Public/Model.h, строка 153 · function

```
FZoneSet::FZoneSet(uint64 InMaskBits)
```

AST · строки 153–153

```
153 Инициализирует — : MaskBits(InMaskBits)
153 Пустое тело функции.
```

<a id="sym-1378620"></a>

## operator <<

Source/Runtime/Engine/Public/Model.h, строка 155 · function

```
FArchive & operator <<(FArchive & Ar,FZoneSet & S)
```

Границы Ctags · строки 155–158

```
157 Возвращает Ar << S.MaskBits
```

<a id="sym-1378621"></a>

## FLeaf::FLeaf

Source/Runtime/Engine/Public/Model.h, строка 185 · function

```
FLeaf::FLeaf()
```

AST · строки 185–186

```
186 Пустое тело функции.
```

<a id="sym-1378622"></a>

## FLeaf::FLeaf

Source/Runtime/Engine/Public/Model.h, строка 187 · function

```
FLeaf::FLeaf(int32 iInZone)
```

AST · строки 187–189

```
187 Инициализирует — : iZone(iInZone)
189 Пустое тело функции.
```

<a id="sym-1378623"></a>

## operator <<

Source/Runtime/Engine/Public/Model.h, строка 190 · function

```
FArchive & operator <<(FArchive & Ar,FLeaf & L)
```

Границы Ctags · строки 190–196

```
194 Операция — Ar << L.iZone
195 Возвращает Ar
```

<a id="sym-1378624"></a>

## FBspSurf::IsHiddenEd

Source/Runtime/Engine/Public/Model.h, строка 236 · prototype

```
bool FBspSurf::IsHiddenEd() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339199)

Комментарий исходника

```
@return true if this surface is hidden in the editor; false otherwise
```

<a id="sym-1378625"></a>

## FBspSurf::IsHiddenEdAtStartup

Source/Runtime/Engine/Public/Model.h, строка 239 · prototype

```
bool FBspSurf::IsHiddenEdAtStartup() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339200)

Комментарий исходника

```
Returns true if this surface is hidden at editor startup
```

<a id="sym-1378626"></a>

## FBspSurf::AddReferencedObjects

Source/Runtime/Engine/Public/Model.h, строка 244 · prototype

```
void FBspSurf::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339205)

<a id="sym-1378627"></a>

## FModelVertex::GetTangentY

Source/Runtime/Engine/Public/Model.h, строка 286 · function

```
FVector3f FModelVertex::GetTangentY() const
```

AST · строки 286–292

```
288 Объявляет — FVector3f TanX = TangentX;
289 Объявляет — FVector3f TanZ = TangentZ;
291 Возвращает (TanZ ^ TanX) * TangentZ.W
```

<a id="sym-1378628"></a>

## FDepecatedModelVertex::operator FModelVertex

Source/Runtime/Engine/Public/Model.h, строка 312 · function

```
FDepecatedModelVertex::operator FModelVertex() const
```

Границы Ctags · строки 312–321

```
314 Объявляет — FModelVertex Ret;
315 Записывает в Ret.Position значение Position
316 Записывает в Ret.TangentX значение TangentX
317 Записывает в Ret.TangentZ значение TangentZ
318 Записывает в Ret.TexCoord значение TexCoord
319 Записывает в Ret.ShadowTexCoord значение ShadowTexCoord
320 Возвращает Ret
```

<a id="sym-1378629"></a>

## FModelVertexBuffer::FModelVertexBuffer

Source/Runtime/Engine/Public/Model.h, строка 343 · prototype

```
FModelVertexBuffer::FModelVertexBuffer(UModel * InModel)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339286)

Комментарий исходника

```
Minimal initialization constructor.
```

<a id="sym-1378630"></a>

## FNodeGroup::~FNodeGroup

Source/Runtime/Engine/Public/Model.h, строка 363 · prototype

```
FNodeGroup::~FNodeGroup()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339211)

<a id="sym-1378631"></a>

## UModel::UModel

Source/Runtime/Engine/Public/Model.h, строка 404 · prototype

```
UModel::UModel(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339231)

<a id="sym-1378632"></a>

## UModel::UModel

Source/Runtime/Engine/Public/Model.h, строка 483 · prototype

```
UModel::UModel(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339230)

Комментарий исходника

```
Constructors.
```

<a id="sym-1378633"></a>

## UModel::Initialize

Source/Runtime/Engine/Public/Model.h, строка 484 · prototype

```
void UModel::Initialize()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339233)

<a id="sym-1378634"></a>

## UModel::Initialize

Source/Runtime/Engine/Public/Model.h, строка 485 · prototype

```
void UModel::Initialize(ABrush * Owner,bool InRootOutside=true)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339232)

<a id="sym-1378635"></a>

## UModel::Serialize

Source/Runtime/Engine/Public/Model.h, строка 488 · prototype

```
void UModel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339212)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1378636"></a>

## UModel::PostLoad

Source/Runtime/Engine/Public/Model.h, строка 489 · prototype

```
void UModel::PostLoad()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339215)

<a id="sym-1378637"></a>

## UModel::PreSave

Source/Runtime/Engine/Public/Model.h, строка 490 · prototype

```
void UModel::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339216)

<a id="sym-1378638"></a>

## UModel::PostEditUndo

Source/Runtime/Engine/Public/Model.h, строка 492 · prototype

```
void UModel::PostEditUndo()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339217)

<a id="sym-1378639"></a>

## UModel::Modify

Source/Runtime/Engine/Public/Model.h, строка 493 · prototype

```
bool UModel::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339227)

<a id="sym-1378640"></a>

## UModel::Rename

Source/Runtime/Engine/Public/Model.h, строка 495 · prototype

```
bool UModel::Rename(const TCHAR * InName=NULL,UObject * NewOuter=NULL,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339222)

<a id="sym-1378641"></a>

## UModel::AddReferencedObjects

Source/Runtime/Engine/Public/Model.h, строка 496 · prototype

```
void UModel::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339213)

<a id="sym-1378642"></a>

## UModel::GetGlobalBSPTexelScale

Source/Runtime/Engine/Public/Model.h, строка 501 · function

```
float UModel::GetGlobalBSPTexelScale()
```

AST · строки 501–501

```
501 Возвращает BSPTexelScale
```

<a id="sym-1378643"></a>

## UModel::SetGlobalBSPTexelScale

Source/Runtime/Engine/Public/Model.h, строка 508 · function

```
void UModel::SetGlobalBSPTexelScale(float InBSPTexelScale)
```

Выполняет присваивание BSPTexelScale из InBSPTexelScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 508–508

```
508 Записывает в BSPTexelScale значение InBSPTexelScale
```

<a id="sym-1378644"></a>

## UModel::PostDuplicate

Source/Runtime/Engine/Public/Model.h, строка 514 · prototype

```
void UModel::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339223)

Комментарий исходника

```
Called after duplication & serialization and before PostLoad. Used to make sure UModel's FPolys
get duplicated as well.
```

<a id="sym-1378645"></a>

## UModel::BeginDestroy

Source/Runtime/Engine/Public/Model.h, строка 515 · prototype

```
void UModel::BeginDestroy()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339224)

<a id="sym-1378646"></a>

## UModel::IsReadyForFinishDestroy

Source/Runtime/Engine/Public/Model.h, строка 516 · prototype

```
bool UModel::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339225)

<a id="sym-1378647"></a>

## UModel::IsAsset

Source/Runtime/Engine/Public/Model.h, строка 518 · function

```
bool UModel::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 518–518

```
518 Возвращает false
```

<a id="sym-1378648"></a>

## UModel::GetResourceSizeEx

Source/Runtime/Engine/Public/Model.h, строка 523 · prototype

```
void UModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339226)

Комментарий исходника

```
@return		Sum of the size of textures referenced by this material.
```

<a id="sym-1378649"></a>

## UModel::EmptyModel

Source/Runtime/Engine/Public/Model.h, строка 526 · prototype

```
void UModel::EmptyModel(int32 EmptySurfInfo,int32 EmptyPolys)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339229)

Комментарий исходника

```
UModel interface.
```

<a id="sym-1378650"></a>

## UModel::BeginReleaseResources

Source/Runtime/Engine/Public/Model.h, строка 529 · prototype

```
void UModel::BeginReleaseResources()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339237)

Комментарий исходника

```
Begins releasing the model's resources.
```

<a id="sym-1378651"></a>

## UModel::UpdateVertices

Source/Runtime/Engine/Public/Model.h, строка 532 · prototype

```
void UModel::UpdateVertices()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339238)

Комментарий исходника

```
Begins initializing the model's VertexBuffer.
```

<a id="sym-1378652"></a>

## UModel::GetCenter

Source/Runtime/Engine/Public/Model.h, строка 535 · prototype

```
FVector UModel::GetCenter()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339239)

Комментарий исходника

```
Compute the "center" location of all the verts
```

<a id="sym-1378653"></a>

## UModel::GetSurfacePlanes

Source/Runtime/Engine/Public/Model.h, строка 537 · prototype

```
void UModel::GetSurfacePlanes(const AActor * Owner,TArray<FPlane> & OutPlanes)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339242)

<a id="sym-1378654"></a>

## UModel::BuildBound

Source/Runtime/Engine/Public/Model.h, строка 543 · prototype

```
void UModel::BuildBound()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339234)

Комментарий исходника

```
Build the model's bounds (min and max).
```

<a id="sym-1378655"></a>

## UModel::Transform

Source/Runtime/Engine/Public/Model.h, строка 546 · prototype

```
void UModel::Transform(ABrush * Owner)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339235)

Комментарий исходника

```
Transform this model by its coordinate system.
```

<a id="sym-1378656"></a>

## UModel::ShrinkModel

Source/Runtime/Engine/Public/Model.h, строка 549 · prototype

```
void UModel::ShrinkModel()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339236)

Комментарий исходника

```
Shrink all stuff to its minimum size.
```

<a id="sym-1378657"></a>

## UModel::BuildVertexBuffers

Source/Runtime/Engine/Public/Model.h, строка 555 · prototype

```
int32 UModel::BuildVertexBuffers()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339240)

Комментарий исходника

```
Initialize vertex buffer data from UModel data
Returns the number of vertices in the vertex buffer.
```

<a id="sym-1378658"></a>

## UModel::ModifySelectedSurfs

Source/Runtime/Engine/Public/Model.h, строка 558 · prototype

```
void UModel::ModifySelectedSurfs(bool UpdateBrushes)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339220)

Комментарий исходника

```
UModel transactions.
```

<a id="sym-1378659"></a>

## UModel::ModifyAllSurfs

Source/Runtime/Engine/Public/Model.h, строка 559 · prototype

```
void UModel::ModifyAllSurfs(bool UpdateBrushes)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339219)

<a id="sym-1378660"></a>

## UModel::ModifySurf

Source/Runtime/Engine/Public/Model.h, строка 560 · prototype

```
void UModel::ModifySurf(int32 InIndex,bool UpdateBrushes)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339218)

<a id="sym-1378661"></a>

## UModel::HasSelectedSurfaces

Source/Runtime/Engine/Public/Model.h, строка 561 · prototype

```
bool UModel::HasSelectedSurfaces() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339221)

<a id="sym-1378662"></a>

## UModel::FindNearestVertex

Source/Runtime/Engine/Public/Model.h, строка 564 · prototype

```
float UModel::FindNearestVertex(const FVector3f & SourcePoint,FVector3f & DestPoint,float MinRadius,int32 & pVertex) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339244)

<a id="sym-1378663"></a>

## UModel::PrecomputeSphereFilter

Source/Runtime/Engine/Public/Model.h, строка 571 · prototype

```
void UModel::PrecomputeSphereFilter(const FPlane & Sphere)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339249)

<a id="sym-1378664"></a>

## UModel::FindBrush

Source/Runtime/Engine/Public/Model.h, строка 577 · prototype

```
ABrush * UModel::FindBrush(const FVector3f & SourcePoint) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339247)

Комментарий исходника

```
Find the source brush actor associated with this point, or NULL if the point does not lie on a BSP surface.
```

<a id="sym-1378665"></a>

## UModel::GetNodeBoundingBox

Source/Runtime/Engine/Public/Model.h, строка 585 · prototype

```
void UModel::GetNodeBoundingBox(const FBspNode & Node,FBox & OutBox) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339250)

Комментарий исходника

```
Creates a bounding box for the passed in node

@param	Node	Node to create a bounding box for
@param	OutBox	The created box
```

<a id="sym-1378666"></a>

## UModel::GroupAllNodes

Source/Runtime/Engine/Public/Model.h, строка 593 · prototype

```
void UModel::GroupAllNodes(ULevel * Level,const TArray<class ULightComponentBase * > & Lights)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339281)

Комментарий исходника

```
Groups all nodes in the model into NodeGroups (cached in the NodeGroups object)

@param Level The level for this model
@param Lights The possible lights that will be cached in the NodeGroups
```

<a id="sym-1378667"></a>

## UModel::ApplyStaticLighting

Source/Runtime/Engine/Public/Model.h, строка 598 · prototype

```
void UModel::ApplyStaticLighting(const FStaticLightingBuildContext * LightingContext)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339282)

Комментарий исходника

```
Applies all of the finished lighting cached in the NodeGroups
```

<a id="sym-1378668"></a>

## UModel::ApplyWorldOffset

Source/Runtime/Engine/Public/Model.h, строка 603 · prototype

```
void UModel::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

Комментарий исходника

```
Apply world origin changes
```

<a id="sym-1378669"></a>

## UModel::ClearLocalMaterialIndexBuffersData

Source/Runtime/Engine/Public/Model.h, строка 608 · prototype

```
void UModel::ClearLocalMaterialIndexBuffersData()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339241)

Комментарий исходника

```
Clears local (non RHI) data associated with MaterialIndexBuffers
```

<a id="sym-1378670"></a>

## UModel::CalculateUniqueVertCount

Source/Runtime/Engine/Public/Model.h, строка 610 · prototype

```
void UModel::CalculateUniqueVertCount()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339214)

<a id="sym-1378671"></a>

## UModel::ConstructLightingGuid

Source/Runtime/Engine/Public/Model.h, строка 619 · prototype

```
FGuid UModel::ConstructLightingGuid() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339228)

<a id="sym-1378672"></a>

## FModelElement::FModelElement

Source/Runtime/Engine/Public/Model.h, строка 664 · prototype

```
FModelElement::FModelElement(UModelComponent * InComponent,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321362)

Комментарий исходника

```
Minimal initialization constructor.
```

<a id="sym-1378673"></a>

## FModelElement::FModelElement

Source/Runtime/Engine/Public/Model.h, строка 665 · prototype

```
FModelElement::FModelElement()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321363)

<a id="sym-1378674"></a>

## FModelElement::~FModelElement

Source/Runtime/Engine/Public/Model.h, строка 666 · prototype

```
FModelElement::~FModelElement()
```

[Разбор связанной реализации](symbols-1322.md#sym-1321364)

<a id="sym-1378675"></a>

## FModelElement::GetMeshMapBuildData

Source/Runtime/Engine/Public/Model.h, строка 668 · prototype

```
const FMeshMapBuildData * FModelElement::GetMeshMapBuildData() const
```

[Разбор связанной реализации](symbols-1322.md#sym-1321365)

<a id="sym-1378676"></a>

## FBSPSurfaceStaticLighting::FBSPSurfaceStaticLighting

Source/Runtime/Engine/Public/ModelLight.h, строка 39 · prototype

```
FBSPSurfaceStaticLighting::FBSPSurfaceStaticLighting(const FNodeGroup * InNodeGroup,UModel * Model,UModelComponent * Component)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339253)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1378677"></a>

## FBSPSurfaceStaticLighting::GetTriangle

Source/Runtime/Engine/Public/ModelLight.h, строка 46 · prototype

```
void FBSPSurfaceStaticLighting::GetTriangle(int32 TriangleIndex,FStaticLightingVertex & OutV0,FStaticLightingVertex & OutV1,FStaticLightingVertex & OutV2) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339254)

Комментарий исходника

```
FStaticLightingMesh interface.
```

<a id="sym-1378678"></a>

## FBSPSurfaceStaticLighting::GetTriangleIndices

Source/Runtime/Engine/Public/ModelLight.h, строка 47 · prototype

```
void FBSPSurfaceStaticLighting::GetTriangleIndices(int32 TriangleIndex,int32 & OutI0,int32 & OutI1,int32 & OutI2) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339255)

<a id="sym-1378679"></a>

## FBSPSurfaceStaticLighting::IntersectLightRay

Source/Runtime/Engine/Public/ModelLight.h, строка 48 · prototype

```
FLightRayIntersection FBSPSurfaceStaticLighting::IntersectLightRay(const FVector & Start,const FVector & End,bool bFindNearestIntersection) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339256)

<a id="sym-1378680"></a>

## FBSPSurfaceStaticLighting::IsInstancedMesh

Source/Runtime/Engine/Public/ModelLight.h, строка 51 · function

```
bool FBSPSurfaceStaticLighting::IsInstancedMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1378681"></a>

## FBSPSurfaceStaticLighting::IsValidMapping

Source/Runtime/Engine/Public/ModelLight.h, строка 53 · function

```
bool FBSPSurfaceStaticLighting::IsValidMapping() const
```

AST · строки 53–56

```
55 Возвращает Model.IsValid() && !Model->bInvalidForStaticLighting
```

<a id="sym-1378682"></a>

## FBSPSurfaceStaticLighting::Apply

Source/Runtime/Engine/Public/ModelLight.h, строка 59 · prototype

```
void FBSPSurfaceStaticLighting::Apply(FQuantizedLightmapData * QuantizedData,const TMap<ULightComponent *,FShadowMapData2D * > & ShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339257)

<a id="sym-1378683"></a>

## FBSPSurfaceStaticLighting::DebugThisMapping

Source/Runtime/Engine/Public/ModelLight.h, строка 60 · prototype

```
bool FBSPSurfaceStaticLighting::DebugThisMapping() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339258)

<a id="sym-1378684"></a>

## FBSPSurfaceStaticLighting::ExportMapping

Source/Runtime/Engine/Public/ModelLight.h, строка 66 · prototype

```
void FBSPSurfaceStaticLighting::ExportMapping(class FLightmassExporter * Exporter)
```

Комментарий исходника

```
Export static lighting mapping instance data to an exporter 
@param Exporter - export interface to process static lighting data
```

<a id="sym-1378685"></a>

## FBSPSurfaceStaticLighting::GetLightingGuid

Source/Runtime/Engine/Public/ModelLight.h, строка 73 · function

```
const FGuid & FBSPSurfaceStaticLighting::GetLightingGuid() const
```

Границы Ctags · строки 73–76

```
75 Возвращает Guid
```

<a id="sym-1378686"></a>

## FBSPSurfaceStaticLighting::GetDescription

Source/Runtime/Engine/Public/ModelLight.h, строка 78 · function

```
FString FBSPSurfaceStaticLighting::GetDescription() const
```

Возвращает результат FString с аргументами "BSPMapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FString("BSPMapping")
```

<a id="sym-1378687"></a>

## FBSPSurfaceStaticLighting::GetModel

Source/Runtime/Engine/Public/ModelLight.h, строка 83 · function

```
const UModel * FBSPSurfaceStaticLighting::GetModel() const
```

Возвращает результат Model.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Model.Get()
```

<a id="sym-1378688"></a>

## FBSPSurfaceStaticLighting::GetMappedObject

Source/Runtime/Engine/Public/ModelLight.h, строка 92 · prototype

```
UObject * FBSPSurfaceStaticLighting::GetMappedObject() const
```

Комментарий исходника

```
@return	UOject*		The object that is mapped by this mapping
```

<a id="sym-1378689"></a>

## FNaniteAssemblyDataBuilder::FMaterialSlot::FMaterialSlot

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 23 · prototype

```
FNaniteAssemblyDataBuilder::FMaterialSlot::FMaterialSlot()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378690"></a>

## FNaniteAssemblyDataBuilder::FMaterialSlot::FMaterialSlot

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 24 · function

```
FNaniteAssemblyDataBuilder::FMaterialSlot::FMaterialSlot(const TObjectPtr<UMaterialInterface> & InMaterial,int32 InMaterialSlotGroup=0)
```

AST · строки 24–27

```
24 Инициализирует — : MaterialSlotGroup(InMaterialSlotGroup), Name(InMaterial.GetFName()), Material(InMaterial)
26 Пустое тело функции.
```

<a id="sym-1378691"></a>

## FNaniteAssemblyDataBuilder::FMaterialSlot::FMaterialSlot

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 29 · function

```
FNaniteAssemblyDataBuilder::FMaterialSlot::FMaterialSlot(const TObjectPtr<UMaterialInterface> & InMaterial,FName SlotName,int32 InMaterialSlotGroup=0)
```

AST · строки 29–32

```
29 Инициализирует — : MaterialSlotGroup(InMaterialSlotGroup), Name(SlotName), Material(InMaterial)
31 Пустое тело функции.
```

<a id="sym-1378692"></a>

## FNaniteAssemblyDataBuilder::FNaniteAssemblyDataBuilder

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 37 · function

```
FNaniteAssemblyDataBuilder::FNaniteAssemblyDataBuilder()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает Reset()
```

<a id="sym-1378693"></a>

## FNaniteAssemblyDataBuilder::Reset

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 38 · prototype

```
void FNaniteAssemblyDataBuilder::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339409)

<a id="sym-1378694"></a>

## FNaniteAssemblyDataBuilder::GetData

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 40 · function

```
const FNaniteAssemblyData & FNaniteAssemblyDataBuilder::GetData() const
```

Границы Ctags · строки 40–40

```
40 Возвращает AssemblyData
```

<a id="sym-1378695"></a>

## FNaniteAssemblyDataBuilder::AddPart

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 42 · prototype

```
int32 FNaniteAssemblyDataBuilder::AddPart(const FSoftObjectPath & MeshPath,int32 MaterialSlotGroup=0)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339410)

<a id="sym-1378696"></a>

## FNaniteAssemblyDataBuilder::FindPart

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 43 · prototype

```
int32 FNaniteAssemblyDataBuilder::FindPart(const FSoftObjectPath & MeshPath)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339411)

<a id="sym-1378697"></a>

## FNaniteAssemblyDataBuilder::FindOrAddPart

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 44 · prototype

```
int32 FNaniteAssemblyDataBuilder::FindOrAddPart(const FSoftObjectPath & MeshPath,int32 MaterialSlotGroup,bool & bOutNewPart)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339413)

<a id="sym-1378698"></a>

## FNaniteAssemblyDataBuilder::FindOrAddPart

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 45 · function

```
int32 FNaniteAssemblyDataBuilder::FindOrAddPart(const FSoftObjectPath & MeshPath,int32 MaterialSlotGroup=0)
```

AST · строки 45–49

```
47 Объявляет — bool bNewPart;
48 Возвращает FindOrAddPart(MeshPath, MaterialSlotGroup, bNewPart)
```

<a id="sym-1378699"></a>

## FNaniteAssemblyDataBuilder::AddNode

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 51 · prototype

```
int32 FNaniteAssemblyDataBuilder::AddNode(int32 PartIndex,const FTransform3f & Transform=FTransform3f::Identity,ENaniteAssemblyNodeTransformSpace TransformSpace=ENaniteAssemblyNodeTransformSpace::Local,TArrayView<const FNaniteAssemblyBoneInfluence> AttachWeights={} )
```

[Разбор связанной реализации](symbols-1340.md#sym-1339414)

<a id="sym-1378700"></a>

## FNaniteAssemblyDataBuilder::AddMaterialSlotGroup

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 58 · function

```
int32 FNaniteAssemblyDataBuilder::AddMaterialSlotGroup()
```

Возвращает результат MaterialSlotGroups.AddDefaulted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает MaterialSlotGroups.AddDefaulted()
```

<a id="sym-1378701"></a>

## FNaniteAssemblyDataBuilder::NumMaterialSlotGroups

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 59 · function

```
int32 FNaniteAssemblyDataBuilder::NumMaterialSlotGroups() const
```

Возвращает результат MaterialSlotGroups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает MaterialSlotGroups.Num()
```

<a id="sym-1378702"></a>

## FNaniteAssemblyDataBuilder::IsValidMaterialSlotGroup

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 60 · function

```
int32 FNaniteAssemblyDataBuilder::IsValidMaterialSlotGroup(int32 MaterialSlotGroup) const
```

Возвращает результат MaterialSlotGroups.IsValidIndex с аргументами MaterialSlotGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает MaterialSlotGroups.IsValidIndex(MaterialSlotGroup)
```

<a id="sym-1378703"></a>

## FNaniteAssemblyDataBuilder::GetMaterialSlots

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 61 · function

```
const TArray<FMaterialSlot> & FNaniteAssemblyDataBuilder::GetMaterialSlots(int32 MaterialSlotGroup=0) const
```

Возвращает результат индексирования MaterialSlotGroups значением MaterialSlotGroup. Проверка допустимости индекса внутри оператора [] зависит от типа MaterialSlotGroups.

Границы Ctags · строки 61–61

```
61 Возвращает MaterialSlotGroups[MaterialSlotGroup]
```

<a id="sym-1378704"></a>

## FNaniteAssemblyDataBuilder::AddMaterialSlot

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 63 · function

```
int32 FNaniteAssemblyDataBuilder::AddMaterialSlot(const FMaterialSlot & NewSlot)
```

AST · строки 63–66

```
65 Возвращает MaterialSlotGroups[NewSlot.MaterialSlotGroup].Add(NewSlot)
```

<a id="sym-1378705"></a>

## FNaniteAssemblyDataBuilder::AddMaterialSlot

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 67 · function

```
int32 FNaniteAssemblyDataBuilder::AddMaterialSlot(int32 MaterialSlotGroup,TObjectPtr<UMaterialInterface> Material={})
```

AST · строки 67–70

```
69 Возвращает AddMaterialSlot(FMaterialSlot(Material, MaterialSlotGroup))
```

<a id="sym-1378706"></a>

## FNaniteAssemblyDataBuilder::AddMaterialSlot

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 71 · function

```
int32 FNaniteAssemblyDataBuilder::AddMaterialSlot(TObjectPtr<UMaterialInterface> Material={})
```

Возвращает результат AddMaterialSlot с аргументами 0, Material. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает AddMaterialSlot(0, Material)
```

<a id="sym-1378707"></a>

## FNaniteAssemblyDataBuilder::SetNumMaterialSlots

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 73 · prototype

```
void FNaniteAssemblyDataBuilder::SetNumMaterialSlots(int32 MaterialSlotGroup,int32 NumMaterialSlots)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339415)

<a id="sym-1378708"></a>

## FNaniteAssemblyDataBuilder::SetNumMaterialSlots

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 74 · function

```
void FNaniteAssemblyDataBuilder::SetNumMaterialSlots(int32 NumMaterialSlots)
```

Передаёт управление SetNumMaterialSlots с аргументами 0, NumMaterialSlots. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает SetNumMaterialSlots(0, NumMaterialSlots)
```

<a id="sym-1378709"></a>

## FNaniteAssemblyDataBuilder::SetMaterialSlot

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 76 · function

```
void FNaniteAssemblyDataBuilder::SetMaterialSlot(int32 MaterialSlotIndex,const FMaterialSlot & Slot)
```

AST · строки 76–79

```
78 Записывает в MaterialSlotGroups[Slot.MaterialSlotGroup][MaterialSlotIndex] значение Slot
```

<a id="sym-1378710"></a>

## FNaniteAssemblyDataBuilder::SetMaterial

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 80 · function

```
void FNaniteAssemblyDataBuilder::SetMaterial(int32 MaterialSlotGroup,int32 MaterialSlotIndex,TObjectPtr<UMaterialInterface> Material)
```

AST · строки 80–83

```
82 Вызывает SetMaterialSlot(MaterialSlotIndex, FMaterialSlot(Material, MaterialSlotGroup))
```

<a id="sym-1378711"></a>

## FNaniteAssemblyDataBuilder::SetMaterial

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 84 · function

```
void FNaniteAssemblyDataBuilder::SetMaterial(int32 MaterialSlotIndex,TObjectPtr<UMaterialInterface> Material)
```

Передаёт управление SetMaterial с аргументами 0, MaterialSlotIndex, Material. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает SetMaterial(0, MaterialSlotIndex, Material)
```

<a id="sym-1378712"></a>

## FNaniteAssemblyDataBuilder::RemapPartMaterial

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 86 · prototype

```
void FNaniteAssemblyDataBuilder::RemapPartMaterial(int32 PartIndex,int32 LocalMaterialIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339416)

<a id="sym-1378713"></a>

## FNaniteAssemblyDataBuilder::RemapBaseMeshMaterial

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 87 · prototype

```
void FNaniteAssemblyDataBuilder::RemapBaseMeshMaterial(int32 LocalMaterialIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339417)

<a id="sym-1378714"></a>

## FNaniteAssemblyDataBuilder::ApplyToStaticMesh

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 89 · prototype

```
bool FNaniteAssemblyDataBuilder::ApplyToStaticMesh(UStaticMesh & TargetMesh,const UStaticMesh::FCommitMeshDescriptionParams & CommitParams=UStaticMesh::FCommitMeshDescriptionParams ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339418)

<a id="sym-1378715"></a>

## FNaniteAssemblyDataBuilder::ApplyToSkeletalMesh

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 94 · prototype

```
bool FNaniteAssemblyDataBuilder::ApplyToSkeletalMesh(USkeletalMesh & TargetMesh,const USkeletalMesh::FCommitMeshDescriptionParams & CommitParams=USkeletalMesh::FCommitMeshDescriptionParams ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339420)

<a id="sym-1378716"></a>

## FNaniteAssemblyDataBuilder::RemapBaseMaterialIndex

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 100 · prototype

```
int32 FNaniteAssemblyDataBuilder::RemapBaseMaterialIndex(int32 MaterialIndex,int32 NumMaterialSlots)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339422)

<a id="sym-1378717"></a>

## FNaniteAssemblyDataBuilder::FinalizeMaterialSlots

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 102 · prototype

```
TArray<FMaterialSlot> FNaniteAssemblyDataBuilder::FinalizeMaterialSlots(const TArray<TMaterial> & PreviousMaterials,FNaniteAssemblyData & InOutData,FMeshDescription & InOutMeshDescription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378718"></a>

## operator <<

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 117 · function

```
FArchive & operator <<(FArchive & Ar,FNaniteAssemblyDataBuilder::FMaterialSlot & Slot)
```

Границы Ctags · строки 117–124

```
119 Операция — Ar << Slot.MaterialSlotGroup
120 Операция — Ar << Slot.Name
121 Операция — Ar << Slot.Material
123 Возвращает Ar
```

<a id="sym-1378719"></a>

## operator <<

Source/Runtime/Engine/Public/NaniteAssemblyDataBuilder.h, строка 126 · function

```
FArchive & operator <<(FArchive & Ar,FNaniteAssemblyDataBuilder & Builder)
```

Границы Ctags · строки 126–134

```
128 Операция — Ar << Builder.AssemblyData
129 Операция — Ar << Builder.MaterialSlotGroups
130 Операция — Ar << Builder.PartMaterialSlotGroups
131 Операция — Ar << Builder.BaseMeshMaterialRemap
133 Возвращает Ar
```

<a id="sym-1378720"></a>

## Nanite::FMaterialAudit::FMaterialAudit

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 76 · function

```
Nanite::FMaterialAudit::FMaterialAudit()
```

AST · строки 76–82

```
77 Инициализирует — : FallbackMaterial(nullptr) , bHasAnyError(false) , bHasMasked(false) , bHasSky(false) , bCompatibleWithLumenCardSharing(false)
82 Пустое тело функции.
```

<a id="sym-1378721"></a>

## Nanite::FMaterialAudit::IsValid

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 84 · function

```
bool Nanite::FMaterialAudit::IsValid(bool bAllowMasked) const
```

AST · строки 84–87

```
86 Возвращает !bHasAnyError && !bHasSky && (bAllowMasked || !bHasMasked)
```

<a id="sym-1378722"></a>

## Nanite::FMaterialAudit::GetMaterial

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 89 · function

```
UMaterialInterface * Nanite::FMaterialAudit::GetMaterial(int32 MaterialIndex) const
```

AST · строки 89–97

```
91 Если (Entries.IsValidIndex(MaterialIndex))
93   Возвращает Entries[MaterialIndex].Material
96 Возвращает nullptr
```

<a id="sym-1378723"></a>

## Nanite::FMaterialAudit::GetSafeMaterial

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 99 · function

```
UMaterialInterface * Nanite::FMaterialAudit::GetSafeMaterial(int32 MaterialIndex) const
```

AST · строки 99–108

```
101 Если (Entries.IsValidIndex(MaterialIndex))
103   Объявляет — const FMaterialAuditEntry& AuditEntry = Entries[MaterialIndex];
104   Возвращает AuditEntry.bHasAnyError ? FallbackMaterial : AuditEntry.Material
107 Возвращает nullptr
```

<a id="sym-1378724"></a>

## Nanite::FMaterialAudit::HasPerInstanceRandomID

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 110 · function

```
bool Nanite::FMaterialAudit::HasPerInstanceRandomID(int32 MaterialIndex) const
```

AST · строки 110–118

```
112 Если (Entries.IsValidIndex(MaterialIndex))
114   Возвращает Entries[MaterialIndex].bHasPerInstanceRandomID
117 Возвращает false
```

<a id="sym-1378725"></a>

## Nanite::FMaterialAudit::HasPerInstanceCustomData

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 120 · function

```
bool Nanite::FMaterialAudit::HasPerInstanceCustomData(int32 MaterialIndex) const
```

AST · строки 120–128

```
122 Если (Entries.IsValidIndex(MaterialIndex))
124   Возвращает Entries[MaterialIndex].bHasPerInstanceCustomData
127 Возвращает false
```

<a id="sym-1378726"></a>

## Nanite::FMaterialAudit::GetLocalUVDensities

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 130 · function

```
FVector4f Nanite::FMaterialAudit::GetLocalUVDensities(int32 MaterialIndex) const
```

AST · строки 130–137

```
132 Если (Entries.IsValidIndex(MaterialIndex))
134   Возвращает Entries[MaterialIndex].LocalUVDensities
136 Возвращает FVector4f(1.0f)
```

<a id="sym-1378727"></a>

## Nanite::FMaterialAudit::HasTranslucency

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 139 · function

```
bool Nanite::FMaterialAudit::HasTranslucency(int32 MaterialIndex) const
```

AST · строки 139–147

```
141 Если (Entries.IsValidIndex(MaterialIndex))
143   Возвращает Entries[MaterialIndex].bHasTranslucency
146 Возвращает false
```

<a id="sym-1378728"></a>

## Nanite::AuditMaterials

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 150 · prototype

```
void Nanite::AuditMaterials(const USkinnedMeshComponent * Component,FMaterialAudit & Audit,bool bSetMaterialUsage=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347942)

<a id="sym-1378729"></a>

## Nanite::AuditMaterials

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 151 · prototype

```
void Nanite::AuditMaterials(const UStaticMeshComponent * Component,FMaterialAudit & Audit,bool bSetMaterialUsage=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347943)

<a id="sym-1378730"></a>

## Nanite::AuditMaterials

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 152 · prototype

```
void Nanite::AuditMaterials(const FStaticMeshSceneProxyDesc * ProxyDesc,FMaterialAudit & Audit,bool bSetMaterialUsage=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347944)

<a id="sym-1378731"></a>

## Nanite::AuditMaterials

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 153 · prototype

```
void Nanite::AuditMaterials(const FSkinnedMeshSceneProxyDesc * ProxyDesc,FMaterialAudit & Audit,bool bSetMaterialUsage=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347945)

<a id="sym-1378732"></a>

## Nanite::IsSupportedBlendMode

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 155 · prototype

```
bool Nanite::IsSupportedBlendMode(EBlendMode Mode)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347946)

<a id="sym-1378733"></a>

## Nanite::IsSupportedBlendMode

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 156 · prototype

```
bool Nanite::IsSupportedBlendMode(const FMaterial & In)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347948)

<a id="sym-1378734"></a>

## Nanite::IsSupportedBlendMode

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 157 · prototype

```
bool Nanite::IsSupportedBlendMode(const FMaterialShaderParameters & In)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347947)

<a id="sym-1378735"></a>

## Nanite::IsSupportedBlendMode

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 158 · prototype

```
bool Nanite::IsSupportedBlendMode(const UMaterialInterface & In)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347949)

<a id="sym-1378736"></a>

## Nanite::IsSupportedMaterialDomain

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 159 · prototype

```
bool Nanite::IsSupportedMaterialDomain(EMaterialDomain Domain)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347950)

<a id="sym-1378737"></a>

## Nanite::IsSupportedShadingModel

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 160 · prototype

```
bool Nanite::IsSupportedShadingModel(FMaterialShadingModelField ShadingModelField)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347951)

<a id="sym-1378738"></a>

## Nanite::IsMaskingAllowed

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 162 · prototype

```
bool Nanite::IsMaskingAllowed(UWorld * World,bool bForceNaniteForMasked)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347952)

<a id="sym-1378739"></a>

## Nanite::GetProxyRenderMode

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 171 · prototype

```
EProxyRenderMode Nanite::GetProxyRenderMode()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347953)

<a id="sym-1378740"></a>

## Nanite::FResourcePrimitiveInfo::FResourcePrimitiveInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 199 · prototype

```
Nanite::FResourcePrimitiveInfo::FResourcePrimitiveInfo()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378741"></a>

## Nanite::FResourcePrimitiveInfo::FResourcePrimitiveInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 200 · prototype

```
Nanite::FResourcePrimitiveInfo::FResourcePrimitiveInfo(const FResources & Resources)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347837)

<a id="sym-1378742"></a>

## Nanite::FSceneProxyBase::FMaterialSection::ResetToDefaultMaterial

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 259 · prototype

```
void Nanite::FSceneProxyBase::FMaterialSection::ResetToDefaultMaterial(bool bShading=true,bool bRaster=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347855)

<a id="sym-1378743"></a>

## Nanite::FSceneProxyBase::FMaterialSection::IsProgrammableRaster

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 261 · function

```
bool Nanite::FSceneProxyBase::FMaterialSection::IsProgrammableRaster(bool bEvaluateWPO) const
```

AST · строки 261–264

```
263 Возвращает IsVertexProgrammableRaster(bEvaluateWPO) || IsPixelProgrammableRaster()
```

<a id="sym-1378744"></a>

## Nanite::FSceneProxyBase::FMaterialSection::IsVertexProgrammableRaster

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 266 · function

```
bool Nanite::FSceneProxyBase::FMaterialSection::IsVertexProgrammableRaster(bool bEvaluateWPO) const
```

AST · строки 266–271

```
268 Объявляет — const bool bEnableWPO = (bEvaluateWPO && MaterialRelevance.bUsesWorldPositionOffset);
269 Объявляет — const bool bEnableVertexUVs = MaterialRelevance.bUsesCustomizedUVs && IsPixelProgrammableRaster();
270 Возвращает bEnableWPO || bEnableVertexUVs || MaterialRelevance.bUsesDisplacement || MaterialRelevance.bUsesFirstPersonInterpolation
```

<a id="sym-1378745"></a>

## Nanite::FSceneProxyBase::FMaterialSection::IsPixelProgrammableRaster

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 273 · function

```
bool Nanite::FSceneProxyBase::FMaterialSection::IsPixelProgrammableRaster() const
```

AST · строки 273–278

```
277 Возвращает MaterialRelevance.bUsesPixelDepthOffset || MaterialRelevance.bMasked
```

<a id="sym-1378746"></a>

## Nanite::FSceneProxyBase::FSceneProxyBase

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 283 · function

```
Nanite::FSceneProxyBase::FSceneProxyBase(const FPrimitiveSceneProxyDesc & Desc)
```

AST · строки 283–299

```
284 Инициализирует — : FPrimitiveSceneProxy(Desc)
286 Записывает в bIsNaniteMesh значение true
287 Записывает в bIsAlwaysVisible значение SupportsAlwaysVisible()
288 Записывает в bHasVertexProgrammableRaster значение false
289 Записывает в bHasPixelProgrammableRaster значение false
290 Записывает в bHasDynamicDisplacement значение false
291 Записывает в bHasVoxels значение false
292 Записывает в bHasCurves значение false
293 Записывает в bReverseCulling значение false
294 Записывает в bHasPerClusterDisplacementFallbackRaster значение false
295 Записывает в bImplementsStreamableAssetGathering значение true
296 Ветка препроцессора — #if WITH_EDITOR
297   Записывает в bHasSelectedInstances значение false
```

<a id="sym-1378747"></a>

## Nanite::FSceneProxyBase::FSceneProxyBase

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 301 · function

```
Nanite::FSceneProxyBase::FSceneProxyBase(const UPrimitiveComponent * Component)
```

AST · строки 301–317

```
302 Инициализирует — : FPrimitiveSceneProxy(Component)
304 Записывает в bIsNaniteMesh значение true
305 Записывает в bIsAlwaysVisible значение SupportsAlwaysVisible()
306 Записывает в bHasVertexProgrammableRaster значение false
307 Записывает в bHasPixelProgrammableRaster значение false
308 Записывает в bHasDynamicDisplacement значение false
309 Записывает в bHasVoxels значение false
310 Записывает в bHasCurves значение false
311 Записывает в bReverseCulling значение false
312 Записывает в bHasPerClusterDisplacementFallbackRaster значение false
313 Записывает в bImplementsStreamableAssetGathering значение true
314 Ветка препроцессора — #if WITH_EDITOR
315   Записывает в bHasSelectedInstances значение false
```

<a id="sym-1378748"></a>

## Nanite::FSceneProxyBase::~FSceneProxyBase

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 319 · prototype

```
Nanite::FSceneProxyBase::~FSceneProxyBase()
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378749"></a>

## Nanite::FSceneProxyBase::CreateHitProxies

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 322 · prototype

```
HHitProxy * Nanite::FSceneProxyBase::CreateHitProxies(IPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347857)

<a id="sym-1378750"></a>

## Nanite::FSceneProxyBase::CreateHitProxies

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 323 · prototype

```
HHitProxy * Nanite::FSceneProxyBase::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347856)

<a id="sym-1378751"></a>

## Nanite::FSceneProxyBase::IsVisibleInNanite

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 326 · function

```
bool Nanite::FSceneProxyBase::IsVisibleInNanite() const
```

AST · строки 326–333

```
328 Ветка препроцессора — #if !WITH_EDITOR
329   Возвращает IsDrawnInGame() || CastsHiddenShadow() || IsVisibleInLumenScene()
330   Ветка препроцессора — #else
331     Возвращает true
```

<a id="sym-1378752"></a>

## Nanite::FSceneProxyBase::IsUsingDistanceCullFade

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 335 · function

```
bool Nanite::FSceneProxyBase::IsUsingDistanceCullFade() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 335–339

```
338 Возвращает false
```

<a id="sym-1378753"></a>

## Nanite::FSceneProxyBase::CanBeOccluded

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 341 · function

```
bool Nanite::FSceneProxyBase::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 341–345

```
344 Возвращает false
```

<a id="sym-1378754"></a>

## Nanite::FSceneProxyBase::HasVertexProgrammableRaster

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 347 · function

```
bool Nanite::FSceneProxyBase::HasVertexProgrammableRaster() const
```

AST · строки 347–350

```
349 Возвращает bHasVertexProgrammableRaster
```

<a id="sym-1378755"></a>

## Nanite::FSceneProxyBase::HasPixelProgrammableRaster

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 352 · function

```
bool Nanite::FSceneProxyBase::HasPixelProgrammableRaster() const
```

AST · строки 352–355

```
354 Возвращает bHasPixelProgrammableRaster
```

<a id="sym-1378756"></a>

## Nanite::FSceneProxyBase::HasProgrammableRaster

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 357 · function

```
bool Nanite::FSceneProxyBase::HasProgrammableRaster() const
```

AST · строки 357–360

```
359 Возвращает HasVertexProgrammableRaster() || HasPixelProgrammableRaster()
```

<a id="sym-1378757"></a>

## Nanite::FSceneProxyBase::HasDynamicDisplacement

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 362 · function

```
bool Nanite::FSceneProxyBase::HasDynamicDisplacement() const
```

AST · строки 362–365

```
364 Возвращает bHasDynamicDisplacement
```

<a id="sym-1378758"></a>

## Nanite::FSceneProxyBase::HasVoxels

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 367 · function

```
bool Nanite::FSceneProxyBase::HasVoxels() const
```

AST · строки 367–370

```
369 Возвращает bHasVoxels
```

<a id="sym-1378759"></a>

## Nanite::FSceneProxyBase::HasCurves

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 372 · function

```
bool Nanite::FSceneProxyBase::HasCurves() const
```

AST · строки 372–375

```
374 Возвращает bHasCurves
```

<a id="sym-1378760"></a>

## Nanite::FSceneProxyBase::GetMaterialSections

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 377 · function

```
const TArray<FMaterialSection> & Nanite::FSceneProxyBase::GetMaterialSections() const
```

Границы Ctags · строки 377–380

```
379 Возвращает MaterialSections
```

<a id="sym-1378761"></a>

## Nanite::FSceneProxyBase::GetMaterialSections

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 382 · function

```
TArray<FMaterialSection> & Nanite::FSceneProxyBase::GetMaterialSections()
```

Границы Ctags · строки 382–385

```
384 Возвращает MaterialSections
```

<a id="sym-1378762"></a>

## Nanite::FSceneProxyBase::GetMaterialMaxIndex

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 387 · function

```
int32 Nanite::FSceneProxyBase::GetMaterialMaxIndex() const
```

AST · строки 387–390

```
389 Возвращает MaterialMaxIndex
```

<a id="sym-1378763"></a>

## Nanite::FSceneProxyBase::GetFilterFlags

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 392 · function

```
EFilterFlags Nanite::FSceneProxyBase::GetFilterFlags() const
```

AST · строки 392–395

```
394 Возвращает FilterFlags
```

<a id="sym-1378764"></a>

## Nanite::FSceneProxyBase::IsCullingReversedByComponent

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 397 · function

```
bool Nanite::FSceneProxyBase::IsCullingReversedByComponent() const
```

AST · строки 397–404

```
399 Ветка препроцессора — #if SUPPORT_REVERSE_CULLING_IN_NANITE
400   Возвращает bReverseCulling
401   Ветка препроцессора — #else
402     Возвращает false
```

<a id="sym-1378765"></a>

## Nanite::FSceneProxyBase::GetCombinedMaterialRelevance

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 406 · function

```
const FMaterialRelevance & Nanite::FSceneProxyBase::GetCombinedMaterialRelevance() const
```

Границы Ctags · строки 406–409

```
408 Возвращает CombinedMaterialRelevance
```

<a id="sym-1378766"></a>

## Nanite::FSceneProxyBase::GetResourceMeshInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 411 · prototype

```
FResourceMeshInfo Nanite::FSceneProxyBase::GetResourceMeshInfo() const
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1378767"></a>

## Nanite::FSceneProxyBase::GetResourcePrimitiveInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 412 · prototype

```
FResourcePrimitiveInfo Nanite::FSceneProxyBase::GetResourcePrimitiveInfo() const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1378768"></a>

## Nanite::FSceneProxyBase::SetRayTracingId

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 414 · function

```
void Nanite::FSceneProxyBase::SetRayTracingId(uint32 InRayTracingId)
```

Выполняет присваивание RayTracingId из InRayTracingId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 414–414

```
414 Записывает в RayTracingId значение InRayTracingId
```

<a id="sym-1378769"></a>

## Nanite::FSceneProxyBase::GetRayTracingId

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 415 · function

```
uint32 Nanite::FSceneProxyBase::GetRayTracingId() const
```

AST · строки 415–415

```
415 Возвращает RayTracingId
```

<a id="sym-1378770"></a>

## Nanite::FSceneProxyBase::SetRayTracingDataOffset

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 417 · function

```
void Nanite::FSceneProxyBase::SetRayTracingDataOffset(uint32 InRayTracingDataOffset)
```

Выполняет присваивание RayTracingDataOffset из InRayTracingDataOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 417–417

```
417 Записывает в RayTracingDataOffset значение InRayTracingDataOffset
```

<a id="sym-1378771"></a>

## Nanite::FSceneProxyBase::GetRayTracingDataOffset

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 418 · function

```
uint32 Nanite::FSceneProxyBase::GetRayTracingDataOffset() const
```

AST · строки 418–418

```
418 Возвращает RayTracingDataOffset
```

<a id="sym-1378772"></a>

## Nanite::FSceneProxyBase::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 420 · prototype

```
void Nanite::FSceneProxyBase::GetStreamableRenderAssetInfo(const FBoxSphereBounds & PrimitiveBounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamableRenderAssets) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347972)

<a id="sym-1378773"></a>

## Nanite::FSceneProxyBase::GetHitProxyIds

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 422 · function

```
const TConstArrayView<const FHitProxyId> Nanite::FSceneProxyBase::GetHitProxyIds() const
```

AST · строки 422–425

```
424 Возвращает HitProxyIds
```

<a id="sym-1378774"></a>

## Nanite::FSceneProxyBase::GetHitProxyMode

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 427 · function

```
EHitProxyMode Nanite::FSceneProxyBase::GetHitProxyMode() const
```

AST · строки 427–430

```
429 Возвращает HitProxyMode
```

<a id="sym-1378775"></a>

## Nanite::FSceneProxyBase::HasSelectedInstances

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 432 · function

```
bool Nanite::FSceneProxyBase::HasSelectedInstances() const
```

AST · строки 432–435

```
434 Возвращает bHasSelectedInstances
```

<a id="sym-1378776"></a>

## Nanite::FSceneProxyBase::GetCurrentFirstLODIdx_RenderThread

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 439 · function

```
uint8 Nanite::FSceneProxyBase::GetCurrentFirstLODIdx_RenderThread() const
```

AST · строки 439–439

```
439 Возвращает 0
```

<a id="sym-1378777"></a>

## Nanite::FSceneProxyBase::GetPixelProgrammableDistance

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 441 · function

```
float Nanite::FSceneProxyBase::GetPixelProgrammableDistance() const
```

AST · строки 441–444

```
443 Возвращает HasPixelProgrammableRaster() ? PixelProgrammableDistance : 0.0f
```

<a id="sym-1378778"></a>

## Nanite::FSceneProxyBase::GetMaterialDisplacementFadeOutSize

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 446 · prototype

```
float Nanite::FSceneProxyBase::GetMaterialDisplacementFadeOutSize() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347858)

<a id="sym-1378779"></a>

## Nanite::FSceneProxyBase::HasPerClusterDisplacementFallbackRaster

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 448 · function

```
bool Nanite::FSceneProxyBase::HasPerClusterDisplacementFallbackRaster() const
```

AST · строки 448–451

```
450 Возвращает bHasPerClusterDisplacementFallbackRaster
```

<a id="sym-1378780"></a>

## Nanite::FSceneProxyBase::DrawStaticElementsInternal

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 454 · prototype

```
void Nanite::FSceneProxyBase::DrawStaticElementsInternal(FStaticPrimitiveDrawInterface * PDI,const FLightCacheInterface * LCI)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347859)

<a id="sym-1378781"></a>

## Nanite::FSceneProxyBase::OnMaterialsUpdated

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 455 · prototype

```
void Nanite::FSceneProxyBase::OnMaterialsUpdated(bool bOverrideMaterialRelevance=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347860)

<a id="sym-1378782"></a>

## Nanite::FSceneProxyBase::SupportsAlwaysVisible

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 456 · prototype

```
bool Nanite::FSceneProxyBase::SupportsAlwaysVisible() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347861)

<a id="sym-1378783"></a>

## Nanite::FSceneProxyBase::SetupRayTracingMaterials

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 459 · prototype

```
void Nanite::FSceneProxyBase::SetupRayTracingMaterials(TArray<FMeshBatch> & OutMaterials) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347862)

<a id="sym-1378784"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 495 · prototype

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,const FStaticMeshSceneProxyDesc & ProxyDesc,const TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> & InInstanceDataSceneProxy={})
```

[Разбор связанной реализации](symbols-1348.md#sym-1347863)

<a id="sym-1378785"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 496 · prototype

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,const FInstancedStaticMeshSceneProxyDesc & ProxyDesc)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347864)

<a id="sym-1378786"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 498 · prototype

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,UStaticMeshComponent * Component,const TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> & InInstanceDataSceneProxy={})
```

[Разбор связанной реализации](symbols-1348.md#sym-1347865)

<a id="sym-1378787"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 499 · prototype

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,UInstancedStaticMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347866)

<a id="sym-1378788"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 500 · prototype

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,UHierarchicalInstancedStaticMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347867)

<a id="sym-1378789"></a>

## Nanite::FSceneProxy::~FSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 502 · prototype

```
Nanite::FSceneProxy::~FSceneProxy()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347868)

<a id="sym-1378790"></a>

## Nanite::FSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 506 · prototype

```
SIZE_T Nanite::FSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347871)

Комментарий исходника

```
FPrimitiveSceneProxy interface.
```

<a id="sym-1378791"></a>

## Nanite::FSceneProxy::GetViewRelevance

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 507 · prototype

```
FPrimitiveViewRelevance Nanite::FSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347872)

<a id="sym-1378792"></a>

## Nanite::FSceneProxy::GetLightRelevance

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 508 · prototype

```
void Nanite::FSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347873)

<a id="sym-1378793"></a>

## Nanite::FSceneProxy::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 509 · prototype

```
void Nanite::FSceneProxy::GetStreamableRenderAssetInfo(const FBoxSphereBounds & PrimitiveBounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamableRenderAssets) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347973)

<a id="sym-1378794"></a>

## Nanite::FSceneProxy::CanApplyStreamableRenderAssetScaleFactor

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 510 · function

```
bool Nanite::FSceneProxy::CanApplyStreamableRenderAssetScaleFactor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 510–510

```
510 Возвращает true
```

<a id="sym-1378795"></a>

## Nanite::FSceneProxy::CreateHitProxies

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 513 · prototype

```
HHitProxy * Nanite::FSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378796"></a>

## Nanite::FSceneProxy::CreateHitProxies

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 514 · prototype

```
HHitProxy * Nanite::FSceneProxy::CreateHitProxies(IPrimitiveComponent * ComponentInterface,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1378797"></a>

## Nanite::FSceneProxy::DrawStaticElements

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 516 · prototype

```
void Nanite::FSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347880)

<a id="sym-1378798"></a>

## Nanite::FSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 517 · prototype

```
void Nanite::FSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347881)

<a id="sym-1378799"></a>

## Nanite::FSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 519 · prototype

```
void Nanite::FSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347882)

<a id="sym-1378800"></a>

## Nanite::FSceneProxy::GetCollisionMeshElement

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 523 · prototype

```
bool Nanite::FSceneProxy::GetCollisionMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,const FMaterialRenderProxy * RenderProxy,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347883)

Комментарий исходника

```
Sets up a collision FMeshBatch for a specific LOD and element.
```

<a id="sym-1378801"></a>

## Nanite::FSceneProxy::HasRayTracingRepresentation

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 533 · prototype

```
bool Nanite::FSceneProxy::HasRayTracingRepresentation() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347891)

<a id="sym-1378802"></a>

## Nanite::FSceneProxy::IsRayTracingRelevant

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 534 · function

```
bool Nanite::FSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 534–534

```
534 Возвращает true
```

<a id="sym-1378803"></a>

## Nanite::FSceneProxy::IsRayTracingStaticRelevant

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 535 · function

```
bool Nanite::FSceneProxy::IsRayTracingStaticRelevant() const
```

Возвращает результат применения оператора ! к bDynamicRayTracingGeometry.

AST · строки 535–535

```
535 Возвращает !bDynamicRayTracingGeometry
```

<a id="sym-1378804"></a>

## Nanite::FSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 536 · prototype

```
void Nanite::FSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347896)

<a id="sym-1378805"></a>

## Nanite::FSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 537 · prototype

```
ERayTracingPrimitiveFlags Nanite::FSceneProxy::GetRayTracingPrimitiveFlags()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347898)

<a id="sym-1378806"></a>

## Nanite::FSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 538 · prototype

```
void Nanite::FSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347899)

<a id="sym-1378807"></a>

## Nanite::FSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 539 · prototype

```
RayTracing::FGeometryGroupHandle Nanite::FSceneProxy::GetRayTracingGeometryGroupHandle() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347900)

<a id="sym-1378808"></a>

## Nanite::FSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 542 · prototype

```
uint32 Nanite::FSceneProxy::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347910)

<a id="sym-1378809"></a>

## Nanite::FSceneProxy::GetLCIs

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 544 · function

```
void Nanite::FSceneProxy::GetLCIs(FLCIArray & LCIs)
```

AST · строки 544–548

```
546 Объявляет — FLightCacheInterface* LCI = &MeshInfo;
547 Вызывает LCIs.Add(LCI)
```

<a id="sym-1378810"></a>

## Nanite::FSceneProxy::GetDistanceFieldAtlasData

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 550 · prototype

```
void Nanite::FSceneProxy::GetDistanceFieldAtlasData(const FDistanceFieldVolumeData * & OutDistanceFieldData,float & SelfShadowBias) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347906)

<a id="sym-1378811"></a>

## Nanite::FSceneProxy::HasDistanceFieldRepresentation

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 551 · prototype

```
bool Nanite::FSceneProxy::HasDistanceFieldRepresentation() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347907)

<a id="sym-1378812"></a>

## Nanite::FSceneProxy::GetMeshCardRepresentation

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 553 · prototype

```
const FCardRepresentationData * Nanite::FSceneProxy::GetMeshCardRepresentation() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347905)

<a id="sym-1378813"></a>

## Nanite::FSceneProxy::GetLightMapCoordinateIndex

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 555 · prototype

```
int32 Nanite::FSceneProxy::GetLightMapCoordinateIndex() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347908)

<a id="sym-1378814"></a>

## Nanite::FSceneProxy::GetResourceMeshInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 557 · prototype

```
FResourceMeshInfo Nanite::FSceneProxy::GetResourceMeshInfo() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347903)

<a id="sym-1378815"></a>

## Nanite::FSceneProxy::GetResourcePrimitiveInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 558 · prototype

```
FResourcePrimitiveInfo Nanite::FSceneProxy::GetResourcePrimitiveInfo() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347904)

<a id="sym-1378816"></a>

## Nanite::FSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 560 · prototype

```
bool Nanite::FSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutCullRange) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347884)

<a id="sym-1378817"></a>

## Nanite::FSceneProxy::GetInstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 561 · prototype

```
bool Nanite::FSceneProxy::GetInstanceWorldPositionOffsetDisableDistance(float & OutWPODisableDistance) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347885)

<a id="sym-1378818"></a>

## Nanite::FSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 563 · prototype

```
void Nanite::FSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread(int32 NewValue)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347886)

<a id="sym-1378819"></a>

## Nanite::FSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 565 · prototype

```
void Nanite::FSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing(FRHICommandListBase & RHICmdList,bool bEvaluate)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347890)

<a id="sym-1378820"></a>

## Nanite::FSceneProxy::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 567 · prototype

```
void Nanite::FSceneProxy::SetInstanceCullDistance_RenderThread(float StartCullDistance,float EndCullDistance)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347888)

<a id="sym-1378821"></a>

## Nanite::FSceneProxy::GetInstanceDataUpdateTaskInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 569 · prototype

```
FInstanceDataUpdateTaskInfo * Nanite::FSceneProxy::GetInstanceDataUpdateTaskInfo() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347889)

<a id="sym-1378822"></a>

## Nanite::FSceneProxy::GetMeshPaintTextureDescriptor

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 571 · function

```
FUintVector2 Nanite::FSceneProxy::GetMeshPaintTextureDescriptor() const
```

AST · строки 571–571

```
571 Возвращает MeshPaintTextureDescriptor
```

<a id="sym-1378823"></a>

## Nanite::FSceneProxy::GetStaticMesh

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 573 · function

```
const UStaticMesh * Nanite::FSceneProxy::GetStaticMesh() const
```

AST · строки 573–576

```
575 Возвращает StaticMesh
```

<a id="sym-1378824"></a>

## Nanite::FSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 579 · prototype

```
void Nanite::FSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347869)

<a id="sym-1378825"></a>

## Nanite::FSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 581 · prototype

```
void Nanite::FSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347870)

<a id="sym-1378826"></a>

## Nanite::FSceneProxy::FMeshInfo::FMeshInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 586 · prototype

```
Nanite::FSceneProxy::FMeshInfo::FMeshInfo(const FStaticMeshSceneProxyDesc & InProxyDesc)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347876)

<a id="sym-1378827"></a>

## Nanite::FSceneProxy::FMeshInfo::GetInteraction

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 589 · prototype

```
FLightInteraction Nanite::FSceneProxy::FMeshInfo::GetInteraction(const FLightSceneProxy * LightSceneProxy) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347877)

Комментарий исходника

```
FLightCacheInterface.
```

<a id="sym-1378828"></a>

## Nanite::FSceneProxy::IsCollisionView

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 595 · prototype

```
bool Nanite::FSceneProxy::IsCollisionView(const FEngineShowFlags & EngineShowFlags,bool & bDrawSimpleCollision,bool & bDrawComplexCollision) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347909)

<a id="sym-1378829"></a>

## Nanite::FSceneProxy::GetFirstValidRaytracingGeometryLODIndex

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 598 · prototype

```
int32 Nanite::FSceneProxy::GetFirstValidRaytracingGeometryLODIndex(ERayTracingMode RayTracingMode,bool bForDynamicUpdate=false) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347892)

<a id="sym-1378830"></a>

## Nanite::FSceneProxy::SetupFallbackRayTracingMaterials

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 599 · prototype

```
void Nanite::FSceneProxy::SetupFallbackRayTracingMaterials(int32 LODIndex,TArray<FMeshBatch> & OutMaterials) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347893)

<a id="sym-1378831"></a>

## Nanite::FSceneProxy::GetDynamicRayTracingInstances_Internal

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 600 · prototype

```
void Nanite::FSceneProxy::GetDynamicRayTracingInstances_Internal(FRayTracingInstanceCollector & Collector,FRWBuffer * DynamicVertexBuffer=nullptr,bool bUpdateRayTracingGeometry=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347897)

<a id="sym-1378832"></a>

## Nanite::FSceneProxy::IsReversedCullingNeeded

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 604 · prototype

```
bool Nanite::FSceneProxy::IsReversedCullingNeeded(bool bUseReversedIndices) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347902)

<a id="sym-1378833"></a>

## Nanite::FSceneProxy::CreateDynamicRayTracingGeometries

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 637 · prototype

```
void Nanite::FSceneProxy::CreateDynamicRayTracingGeometries(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347894)

<a id="sym-1378834"></a>

## Nanite::FSceneProxy::ReleaseDynamicRayTracingGeometries

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 638 · prototype

```
void Nanite::FSceneProxy::ReleaseDynamicRayTracingGeometries()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347895)

<a id="sym-1378835"></a>

## Nanite::FSceneProxy::FFallbackLODInfo::FSectionInfo::FSectionInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 693 · function

```
Nanite::FSceneProxy::FFallbackLODInfo::FSectionInfo::FSectionInfo()
```

AST · строки 693–699

```
694 Инициализирует — : MaterialProxy(nullptr) #if WITH_EDITOR , bSelected(false) , HitProxy(nullptr)
699 Пустое тело функции.
```

<a id="sym-1378836"></a>

## Nanite::FSceneProxy::FFallbackLODInfo::FFallbackLODInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 726 · prototype

```
Nanite::FSceneProxy::FFallbackLODInfo::FFallbackLODInfo(const FStaticMeshSceneProxyDesc & InProxyDesc,const FStaticMeshVertexBuffers & InVertexBuffers,const FStaticMeshSectionArray & InSections,const FStaticMeshVertexFactories & InVertexFactories,int32 InLODIndex,int32 InClampedMinLOD)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347878)

<a id="sym-1378837"></a>

## Nanite::FSceneProxy::SetMeshElementGeometrySource

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 737 · prototype

```
uint32 Nanite::FSceneProxy::SetMeshElementGeometrySource(const FStaticMeshSection & Section,const FFallbackLODInfo::FSectionInfo & SectionInfo,const FRawStaticIndexBuffer & IndexBuffer,const FAdditionalStaticMeshIndexBuffers * AdditionalIndexBuffers,const::FVertexFactory * VertexFactory,bool bWireframe,bool bUseReversedIndices,FMeshBatch & OutMeshElement) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347901)

Комментарий исходника

```
Configures mesh batch vertex / index state. Returns the number of primitives used in the element.
```

<a id="sym-1378838"></a>

## Nanite::FSkinnedSceneProxy::FSkinnedSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 763 · prototype

```
Nanite::FSkinnedSceneProxy::FSkinnedSceneProxy(const FMaterialAudit & MaterialAudit,const USkinnedMeshComponent * InComponent,FSkeletalMeshRenderData * InRenderData,bool bAllowScaling=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347911)

<a id="sym-1378839"></a>

## Nanite::FSkinnedSceneProxy::FSkinnedSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 770 · prototype

```
Nanite::FSkinnedSceneProxy::FSkinnedSceneProxy(const FMaterialAudit & MaterialAudit,const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData,bool bAllowScaling=true)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347912)

<a id="sym-1378840"></a>

## Nanite::FSkinnedSceneProxy::~FSkinnedSceneProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 777 · prototype

```
Nanite::FSkinnedSceneProxy::~FSkinnedSceneProxy()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347913)

<a id="sym-1378841"></a>

## Nanite::FSkinnedSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 781 · prototype

```
void Nanite::FSkinnedSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347914)

Комментарий исходника

```
FPrimitiveSceneProxy interface.
```

<a id="sym-1378842"></a>

## Nanite::FSkinnedSceneProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 782 · prototype

```
void Nanite::FSkinnedSceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347915)

<a id="sym-1378843"></a>

## Nanite::FSkinnedSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 783 · prototype

```
SIZE_T Nanite::FSkinnedSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347916)

<a id="sym-1378844"></a>

## Nanite::FSkinnedSceneProxy::GetViewRelevance

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 784 · prototype

```
FPrimitiveViewRelevance Nanite::FSkinnedSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347917)

<a id="sym-1378845"></a>

## Nanite::FSkinnedSceneProxy::CreateHitProxies

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 786 · prototype

```
HHitProxy * Nanite::FSkinnedSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347919)

<a id="sym-1378846"></a>

## Nanite::FSkinnedSceneProxy::DrawStaticElements

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 788 · prototype

```
void Nanite::FSkinnedSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347920)

<a id="sym-1378847"></a>

## Nanite::FSkinnedSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 789 · prototype

```
void Nanite::FSkinnedSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347921)

<a id="sym-1378848"></a>

## Nanite::FSkinnedSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 791 · prototype

```
void Nanite::FSkinnedSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347922)

<a id="sym-1378849"></a>

## Nanite::FSkinnedSceneProxy::CanApplyStreamableRenderAssetScaleFactor

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 793 · function

```
bool Nanite::FSkinnedSceneProxy::CanApplyStreamableRenderAssetScaleFactor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 793–793

```
793 Возвращает true
```

<a id="sym-1378850"></a>

## Nanite::FSkinnedSceneProxy::DebugDrawSkeleton

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 796 · prototype

```
void Nanite::FSkinnedSceneProxy::DebugDrawSkeleton(int32 ViewIndex,FMeshElementCollector & Collector,const FEngineShowFlags & EngineShowFlags) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347923)

Комментарий исходника

```
Render the bones of the skeleton for debug display
```

<a id="sym-1378851"></a>

## Nanite::FSkinnedSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 798 · prototype

```
uint32 Nanite::FSkinnedSceneProxy::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347932)

<a id="sym-1378852"></a>

## Nanite::FSkinnedSceneProxy::GetResourceMeshInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 800 · prototype

```
FResourceMeshInfo Nanite::FSkinnedSceneProxy::GetResourceMeshInfo() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347933)

<a id="sym-1378853"></a>

## Nanite::FSkinnedSceneProxy::GetResourcePrimitiveInfo

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 801 · prototype

```
FResourcePrimitiveInfo Nanite::FSkinnedSceneProxy::GetResourcePrimitiveInfo() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347934)

<a id="sym-1378854"></a>

## Nanite::FSkinnedSceneProxy::GetInstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 803 · prototype

```
bool Nanite::FSkinnedSceneProxy::GetInstanceWorldPositionOffsetDisableDistance(float & OutWPODisableDistance) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347935)

<a id="sym-1378855"></a>

## Nanite::FSkinnedSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 804 · prototype

```
void Nanite::FSkinnedSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread(int32 NewValue)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347936)

<a id="sym-1378856"></a>

## Nanite::FSkinnedSceneProxy::GetSkinningSceneExtensionProxy

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 806 · function

```
FSkinningSceneExtensionProxy * Nanite::FSkinnedSceneProxy::GetSkinningSceneExtensionProxy() const
```

AST · строки 806–813

```
808 Если (IsVisibleInNanite())
810   Возвращает SceneExtensionProxy.Get()
812 Возвращает nullptr
```

<a id="sym-1378857"></a>

## Nanite::FSkinnedSceneProxy::GetMeshObject

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 815 · function

```
FSkeletalMeshObject * Nanite::FSkinnedSceneProxy::GetMeshObject() const
```

AST · строки 815–818

```
817 Возвращает MeshObject
```

<a id="sym-1378858"></a>

## Nanite::FSkinnedSceneProxy::GetSkinnedAsset

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 820 · function

```
USkinnedAsset * Nanite::FSkinnedSceneProxy::GetSkinnedAsset() const
```

AST · строки 820–823

```
822 Возвращает SkinnedAsset
```

<a id="sym-1378859"></a>

## Nanite::FSkinnedSceneProxy::GetDesiredLODLevel_RenderThread

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 825 · prototype

```
FDesiredLODLevel Nanite::FSkinnedSceneProxy::GetDesiredLODLevel_RenderThread(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347938)

<a id="sym-1378860"></a>

## Nanite::FSkinnedSceneProxy::GetCurrentFirstLODIdx_RenderThread

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 827 · prototype

```
uint8 Nanite::FSkinnedSceneProxy::GetCurrentFirstLODIdx_RenderThread() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347939)

<a id="sym-1378861"></a>

## Nanite::FSkinnedSceneProxy::GetFirstValidStaticRayTracingGeometryLODIndex

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 830 · prototype

```
int32 Nanite::FSkinnedSceneProxy::GetFirstValidStaticRayTracingGeometryLODIndex() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347925)

<a id="sym-1378862"></a>

## Nanite::FSkinnedSceneProxy::SetupFallbackRayTracingMaterials

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 832 · prototype

```
void Nanite::FSkinnedSceneProxy::SetupFallbackRayTracingMaterials(int32 LODIndex,bool bUseStaticRayTracingGeometry,bool bWillCacheInstance,TArray<FMeshBatch> & OutMaterials) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347926)

<a id="sym-1378863"></a>

## Nanite::FSkinnedSceneProxy::HasRayTracingRepresentation

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 834 · function

```
bool Nanite::FSkinnedSceneProxy::HasRayTracingRepresentation() const
```

AST · строки 834–834

```
834 Возвращает bHasRayTracingRepresentation
```

<a id="sym-1378864"></a>

## Nanite::FSkinnedSceneProxy::IsRayTracingRelevant

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 835 · function

```
bool Nanite::FSkinnedSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 835–835

```
835 Возвращает true
```

<a id="sym-1378865"></a>

## Nanite::FSkinnedSceneProxy::IsRayTracingStaticRelevant

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 836 · function

```
bool Nanite::FSkinnedSceneProxy::IsRayTracingStaticRelevant() const
```

Возвращает результат применения оператора ! к bDynamicRayTracingGeometry.

AST · строки 836–836

```
836 Возвращает !bDynamicRayTracingGeometry
```

<a id="sym-1378866"></a>

## Nanite::FSkinnedSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 837 · prototype

```
void Nanite::FSkinnedSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347927)

<a id="sym-1378867"></a>

## Nanite::FSkinnedSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 838 · prototype

```
ERayTracingPrimitiveFlags Nanite::FSkinnedSceneProxy::GetRayTracingPrimitiveFlags()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347928)

<a id="sym-1378868"></a>

## Nanite::FSkinnedSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 839 · prototype

```
void Nanite::FSkinnedSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347929)

<a id="sym-1378869"></a>

## Nanite::FSkinnedSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 840 · prototype

```
RayTracing::FGeometryGroupHandle Nanite::FSkinnedSceneProxy::GetRayTracingGeometryGroupHandle() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347930)

<a id="sym-1378870"></a>

## Nanite::FSkinnedSceneProxy::GetStaticRayTracingGeometries

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 841 · prototype

```
TArray<FRayTracingGeometry * > Nanite::FSkinnedSceneProxy::GetStaticRayTracingGeometries() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347931)

<a id="sym-1378871"></a>

## Nanite::FSkinnedSceneProxy::GetMeshCardRepresentation

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 844 · prototype

```
const FCardRepresentationData * Nanite::FSkinnedSceneProxy::GetMeshCardRepresentation() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347941)

<a id="sym-1378872"></a>

## Nanite::FSkinnedSceneProxy::UpdateLumenCardsFromBounds

Source/Runtime/Engine/Public/NaniteSceneProxy.h, строка 848 · prototype

```
void Nanite::FSkinnedSceneProxy::UpdateLumenCardsFromBounds(bool bMostlyTwoSided)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347940)

<a id="sym-1378873"></a>

## FNaniteVertexFactory::FNaniteVertexFactory

Source/Runtime/Engine/Public/NaniteVertexFactory.h, строка 19 · prototype

```
FNaniteVertexFactory::FNaniteVertexFactory(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347960)

<a id="sym-1378874"></a>

## FNaniteVertexFactory::~FNaniteVertexFactory

Source/Runtime/Engine/Public/NaniteVertexFactory.h, строка 20 · prototype

```
FNaniteVertexFactory::~FNaniteVertexFactory()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347961)

<a id="sym-1378875"></a>

## FNaniteVertexFactory::InitRHI

Source/Runtime/Engine/Public/NaniteVertexFactory.h, строка 22 · prototype

```
void FNaniteVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347962)

<a id="sym-1378876"></a>

## FNaniteVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/NaniteVertexFactory.h, строка 24 · prototype

```
bool FNaniteVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347963)

<a id="sym-1378877"></a>

## FNaniteVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/NaniteVertexFactory.h, строка 25 · prototype

```
void FNaniteVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347964)

<a id="sym-1378878"></a>

## FNaniteVisualizationData::FNaniteVisualizationData

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 39 · function

```
FNaniteVisualizationData::FNaniteVisualizationData()
```

AST · строки 39–42

```
40 Инициализирует — : bIsInitialized(false)
41 Пустое тело функции.
```

<a id="sym-1378879"></a>

## FNaniteVisualizationData::Initialize

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 45 · prototype

```
void FNaniteVisualizationData::Initialize()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339425)

Комментарий исходника

```
Initialize the system.
```

<a id="sym-1378880"></a>

## FNaniteVisualizationData::IsInitialized

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 48 · function

```
bool FNaniteVisualizationData::IsInitialized() const
```

AST · строки 48–48

```
48 Возвращает bIsInitialized
```

<a id="sym-1378881"></a>

## FNaniteVisualizationData::IsActive

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 51 · prototype

```
bool FNaniteVisualizationData::IsActive() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339429)

Комментарий исходника

```
Check if visualization is active.
```

<a id="sym-1378882"></a>

## FNaniteVisualizationData::Update

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 54 · prototype

```
bool FNaniteVisualizationData::Update(const FName & InViewMode)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339430)

Комментарий исходника

```
Update state and check if visualization is active.
```

<a id="sym-1378883"></a>

## FNaniteVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 57 · prototype

```
FText FNaniteVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339431)

Комментарий исходника

```
Get the display name of a named mode from the available mode map. *
```

<a id="sym-1378884"></a>

## FNaniteVisualizationData::GetModeID

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 59 · prototype

```
int32 FNaniteVisualizationData::GetModeID(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339434)

<a id="sym-1378885"></a>

## FNaniteVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 61 · prototype

```
bool FNaniteVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339435)

<a id="sym-1378886"></a>

## FNaniteVisualizationData::ShouldDrawLegend

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 63 · prototype

```
bool FNaniteVisualizationData::ShouldDrawLegend(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339432)

<a id="sym-1378887"></a>

## FNaniteVisualizationData::GetLegendEntries

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 64 · prototype

```
TArray<FVisualizationDataLegendEntry> FNaniteVisualizationData::GetLegendEntries(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339433)

<a id="sym-1378888"></a>

## FNaniteVisualizationData::SetCurrentOverviewModeList

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 67 · prototype

```
void FNaniteVisualizationData::SetCurrentOverviewModeList(const FString & InNameList)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339436)

Комментарий исходника

```
We cache the overview mode name list from the console command here, so all dynamically created views can re-use the existing cached list of modes.
```

<a id="sym-1378889"></a>

## FNaniteVisualizationData::IsDifferentToCurrentOverviewModeList

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 68 · prototype

```
bool FNaniteVisualizationData::IsDifferentToCurrentOverviewModeList(const FString & InNameList)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339437)

<a id="sym-1378890"></a>

## FNaniteVisualizationData::GetActiveModeID

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 70 · function

```
int32 FNaniteVisualizationData::GetActiveModeID() const
```

AST · строки 70–73

```
72 Возвращает ActiveVisualizationModeID
```

<a id="sym-1378891"></a>

## FNaniteVisualizationData::GetActiveModeName

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 75 · function

```
const FName & FNaniteVisualizationData::GetActiveModeName() const
```

Границы Ctags · строки 75–78

```
77 Возвращает ActiveVisualizationModeName
```

<a id="sym-1378892"></a>

## FNaniteVisualizationData::GetActiveModeDefaultComposited

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 80 · function

```
bool FNaniteVisualizationData::GetActiveModeDefaultComposited() const
```

AST · строки 80–83

```
82 Возвращает bActiveVisualizationModeComposited
```

<a id="sym-1378893"></a>

## FNaniteVisualizationData::GetOverviewModeNames

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 86 · function

```
const TArray<FName,TInlineAllocator<32>> & FNaniteVisualizationData::GetOverviewModeNames() const
```

Границы Ctags · строки 86–89

```
88 Возвращает CurrentOverviewModeNames
```

<a id="sym-1378894"></a>

## FNaniteVisualizationData::GetOverviewModeIDs

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 91 · function

```
const TArray<int32,TInlineAllocator<32>> & FNaniteVisualizationData::GetOverviewModeIDs() const
```

Границы Ctags · строки 91–94

```
93 Возвращает CurrentOverviewModeIDs
```

<a id="sym-1378895"></a>

## FNaniteVisualizationData::GetModeMap

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 96 · function

```
const TModeMap & FNaniteVisualizationData::GetModeMap() const
```

Границы Ctags · строки 96–99

```
98 Возвращает ModeMap
```

<a id="sym-1378896"></a>

## FNaniteVisualizationData::GetVisualizeConsoleCommandName

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 102 · function

```
const TCHAR * FNaniteVisualizationData::GetVisualizeConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.Nanite.Visualize". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TEXT("r.Nanite.Visualize")
```

<a id="sym-1378897"></a>

## FNaniteVisualizationData::GetOverviewConsoleCommandName

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 108 · function

```
const TCHAR * FNaniteVisualizationData::GetOverviewConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.Nanite.VisualizeOverview". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает TEXT("r.Nanite.VisualizeOverview")
```

<a id="sym-1378898"></a>

## FNaniteVisualizationData::Pick

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 113 · prototype

```
void FNaniteVisualizationData::Pick(UWorld * World)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339439)

<a id="sym-1378899"></a>

## FNaniteVisualizationData::GetPickingMousePos

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 115 · function

```
const FVector2f & FNaniteVisualizationData::GetPickingMousePos() const
```

Границы Ctags · строки 115–118

```
117 Возвращает MousePos
```

<a id="sym-1378900"></a>

## FNaniteVisualizationData::GetPickingScreenSize

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 120 · function

```
const FIntPoint & FNaniteVisualizationData::GetPickingScreenSize() const
```

Границы Ctags · строки 120–123

```
122 Возвращает ScreenSize
```

<a id="sym-1378901"></a>

## FNaniteVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 127 · prototype

```
void FNaniteVisualizationData::ConfigureConsoleCommand()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339426)

Комментарий исходника

```
Internal helper function for creating the Nanite visualization system console commands.
```

<a id="sym-1378902"></a>

## FNaniteVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 129 · prototype

```
void FNaniteVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FModeType ModeType,int32 ModeID,bool DefaultComposited,bool bDrawLegend=true,TArray<FVisualizationDataLegendEntry> && LegendEntries=TArray<FVisualizationDataLegendEntry> ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339427)

<a id="sym-1378903"></a>

## FNaniteVisualizationData::SetActiveMode

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 139 · prototype

```
void FNaniteVisualizationData::SetActiveMode(int32 ModeID,const FName & ModeName,bool bDefaultComposited)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339428)

<a id="sym-1378904"></a>

## GetNaniteVisualizationData

Source/Runtime/Engine/Public/NaniteVisualizationData.h, строка 172 · prototype

```
FNaniteVisualizationData & GetNaniteVisualizationData()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339438)

<a id="sym-1378905"></a>

## FBandwidthTestGenerator::NetDeltaSerialize

Source/Runtime/Engine/Public/Net/BandwidthTestActor.h, строка 29 · prototype

```
bool FBandwidthTestGenerator::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339465)

<a id="sym-1378906"></a>

## FBandwidthTestGenerator::FillBufferForSize

Source/Runtime/Engine/Public/Net/BandwidthTestActor.h, строка 34 · prototype

```
void FBandwidthTestGenerator::FillBufferForSize(int32 SizeInKilobytes)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339463)

<a id="sym-1378907"></a>

## FBandwidthTestGenerator::OnSpikePeriod

Source/Runtime/Engine/Public/Net/BandwidthTestActor.h, строка 36 · prototype

```
void FBandwidthTestGenerator::OnSpikePeriod()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339466)

<a id="sym-1378908"></a>

## ABandwidthTestActor::ABandwidthTestActor

Source/Runtime/Engine/Public/Net/BandwidthTestActor.h, строка 64 · prototype

```
ABandwidthTestActor::ABandwidthTestActor()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339458)

<a id="sym-1378909"></a>

## ABandwidthTestActor::StartGeneratingBandwidth

Source/Runtime/Engine/Public/Net/BandwidthTestActor.h, строка 69 · prototype

```
void ABandwidthTestActor::StartGeneratingBandwidth(float BandwidthInKilobytesPerSec)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339460)

<a id="sym-1378910"></a>

## ABandwidthTestActor::StopGeneratingBandwidth

Source/Runtime/Engine/Public/Net/BandwidthTestActor.h, строка 70 · prototype

```
void ABandwidthTestActor::StopGeneratingBandwidth()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339461)

<a id="sym-1378911"></a>

## ABandwidthTestActor::StartBandwidthSpike

Source/Runtime/Engine/Public/Net/BandwidthTestActor.h, строка 72 · prototype

```
void ABandwidthTestActor::StartBandwidthSpike(float SpikeInKilobytes,int32 PeriodInMS)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339462)

<a id="sym-1378912"></a>

## FOutBunch::SetDebugString

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 56 · function

```
void FOutBunch::SetDebugString(FString DebugStr)
```

Выполняет присваивание DebugString из DebugStr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в DebugString значение DebugStr
```

<a id="sym-1378913"></a>

## FOutBunch::GetDebugString

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 60 · function

```
FString FOutBunch::GetDebugString() const
```

AST · строки 60–63

```
62 Возвращает DebugString
```

<a id="sym-1378914"></a>

## FOutBunch::SetDebugString

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 65 · function

```
void FOutBunch::SetDebugString(FString DebugStr)
```

AST · строки 65–68

```
66 Пустое тело функции.
```

<a id="sym-1378915"></a>

## FOutBunch::GetDebugString

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 69 · function

```
FString FOutBunch::GetDebugString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FString()
```

<a id="sym-1378916"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 76 · prototype

```
FOutBunch::FOutBunch()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324404)

Комментарий исходника

```
Functions.
```

<a id="sym-1378917"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 77 · prototype

```
FOutBunch::FOutBunch(int64 InMaxBits)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324407)

<a id="sym-1378918"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 78 · prototype

```
FOutBunch::FOutBunch(class UChannel * InChannel,bool bClose)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324405)

<a id="sym-1378919"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 79 · prototype

```
FOutBunch::FOutBunch(UPackageMap * PackageMap,int64 InMaxBits=1024)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324406)

<a id="sym-1378920"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 82 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOutBunch::FOutBunch(FOutBunch &&)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378921"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 83 · prototype

```
FOutBunch::FOutBunch(const FOutBunch &)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378922"></a>

## FOutBunch::operator =

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 84 · prototype

```
FOutBunch & FOutBunch::operator =(FOutBunch &&)
```

Явное объявление · строки 84–84

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1378923"></a>

## FOutBunch::operator =

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 85 · prototype

```
FOutBunch & FOutBunch::operator =(const FOutBunch &)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1378924"></a>

## FOutBunch::~FOutBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 88 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FOutBunch::~FOutBunch()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324410)

<a id="sym-1378925"></a>

## FOutBunch::ToString

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 90 · function

```
FString FOutBunch::ToString()
```

AST с фрагментами · строки 90–117

```
93 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
94   Объявляет — FString Str("FOutBunch: ");
95   Обновляет Str операцией += с FString::Printf(TEXT("Channel[%d] "), ChIndex)
96   Обновляет Str операцией += с FString::Printf(TEXT("ChSequence: %d "), ChSequence)
97   Обновляет Str операцией += с FString::Printf(TEXT("NumBits: %lld "), GetNumBits())
98   Обновляет Str операцией += с FString::Printf(TEXT("PacketId: %d "), PacketId)
99   Обновляет Str операцией += с FString::Printf(TEXT("bOpen: %d "), bOpen)
100   Обновляет Str операцией += с FString::Printf(TEXT("bClose: %d "), bClose)
101   Если (bClose)
103     Обновляет Str операцией += с FString::Printf(TEXT("CloseReason: %s "), LexToString(CloseReason))
105   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Str += FString::Printf(TEXT("bIsReplicationPaused: %d "), bIsReplicationPaused);
107   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Str += FString::Printf(TEXT("bReliable: %d "), bReliable);
109   Обновляет Str операцией += с FString::Printf(TEXT("bPartial: %d//%d//%d "), bPartial, bPartialInitial, bPartialFinal)
110   Обновляет Str операцией += с FString::Printf(TEXT("bHasPackageMapExports: %d "), bHasPackageMapExports)
111   Обновляет Str операцией += с FString::Printf(TEXT("NetTokensPendingExport: %d "), NetTokensPendingExport.Num())
112   Обновляет Str операцией += с GetDebugString()
113   Ветка препроцессора — #else
114     Объявляет — FString Str = FString::Printf(TEXT("Channel[%d]. Seq %d. PacketId: %d"), ChIndex, ChSequence, PacketId);
116 Возвращает Str
```

<a id="sym-1378926"></a>

## FOutBunch::CountMemory

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 119 · prototype

```
void FOutBunch::CountMemory(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324409)

<a id="sym-1378927"></a>

## FOutBunch::Reset

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 120 · prototype

```
void FOutBunch::Reset()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324408)

<a id="sym-1378928"></a>

## FInBunch::ToString

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 151 · function

```
FString FInBunch::ToString()
```

AST с фрагментами · строки 151–179

```
154 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
155   Объявляет — FString Str("FInBunch: ");
156   Обновляет Str операцией += с FString::Printf(TEXT("Channel[%d] "), ChIndex)
157   Обновляет Str операцией += с FString::Printf(TEXT("ChSequence: %d "), ChSequence)
158   Обновляет Str операцией += с FString::Printf(TEXT("NumBits: %lld "), GetNumBits())
159   Обновляет Str операцией += с FString::Printf(TEXT("PacketId: %d "), PacketId)
160   Обновляет Str операцией += с FString::Printf(TEXT("bOpen: %d "), bOpen)
161   Обновляет Str операцией += с FString::Printf(TEXT("bClose: %d "), bClose)
162   Если (bClose)
164     Обновляет Str операцией += с FString::Printf(TEXT("CloseReason: %s "), LexToString(CloseReason))
166   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Str += FString::Printf(TEXT("bIsReplicationPaused: %d "), bIsReplicationPaused);
168   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Str += FString::Printf(TEXT("bReliable: %d "), bReliable);
170   Обновляет Str операцией += с FString::Printf(TEXT("bPartial: %d//%d//%d "), bPartial, bPartialInitial, bPartialFinal)
171   Обновляет Str операцией += с FString::Printf(TEXT("bHasPackageMapExports: %d "), bHasPackageMapExports )
172   Обновляет Str операцией += с FString::Printf(TEXT("bHasMustBeMappedGUIDs: %d "), bHasMustBeMappedGUIDs )
173   Обновляет Str операцией += с FString::Printf(TEXT("bPartialCustomExportsFinal: %d "), bPartialCustomExportsFinal)
174   Обновляет Str операцией += с FString::Printf(TEXT("bIgnoreRPCs: %d "), bIgnoreRPCs )
175   Ветка препроцессора — #else
176     Объявляет — FString Str = FString::Printf(TEXT("Channel[%d]. Seq %d. PacketId: %d"), ChIndex, ChSequence, PacketId);
178 Возвращает Str
```

<a id="sym-1378929"></a>

## FInBunch::FInBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 182 · prototype

```
FInBunch::FInBunch(UNetConnection * InConnection,uint8 * Src=NULL,int64 CountBits=0)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324397)

Комментарий исходника

```
Functions.
```

<a id="sym-1378930"></a>

## FInBunch::FInBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 183 · prototype

```
FInBunch::FInBunch(FInBunch & InBunch,bool CopyBuffer)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324398)

<a id="sym-1378931"></a>

## FInBunch::FInBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 186 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInBunch::FInBunch(FInBunch &&)
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378932"></a>

## FInBunch::FInBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 187 · prototype

```
FInBunch::FInBunch(const FInBunch &)
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1378933"></a>

## FInBunch::operator =

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 188 · prototype

```
FInBunch & FInBunch::operator =(FInBunch &&)
```

Явное объявление · строки 188–188

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1378934"></a>

## FInBunch::operator =

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 189 · prototype

```
FInBunch & FInBunch::operator =(const FInBunch &)
```

Явное объявление · строки 189–189

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1378935"></a>

## FInBunch::CountMemory

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 192 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FInBunch::CountMemory(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324399)

<a id="sym-1378936"></a>

## FInBunch::EngineNetVer

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 194 · prototype

```
uint32 FInBunch::EngineNetVer() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324400)

<a id="sym-1378937"></a>

## FInBunch::GameNetVer

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 195 · prototype

```
uint32 FInBunch::GameNetVer() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324401)

<a id="sym-1378938"></a>

## FInBunch::SetEngineNetVer

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 196 · prototype

```
void FInBunch::SetEngineNetVer(const uint32 InEngineNetVer)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324402)

<a id="sym-1378939"></a>

## FInBunch::SetGameNetVer

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 197 · prototype

```
void FInBunch::SetGameNetVer(const uint32 InGameNetVer)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324403)

<a id="sym-1378940"></a>

## FControlChannelOutBunch::FControlChannelOutBunch

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 203 · prototype

```
FControlChannelOutBunch::FControlChannelOutBunch(class UChannel * InChannel,bool bClose)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324411)

<a id="sym-1378941"></a>

## FControlChannelOutBunch::operator <<

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 205 · function

```
FArchive & FControlChannelOutBunch::operator <<(FName & Name)
```

Границы Ctags · строки 205–210

```
207 Вызывает UE_LOGF(LogNet, Fatal,"Cannot send Names on the control channel")
208 Вызывает SetError()
209 Возвращает *this
```

<a id="sym-1378942"></a>

## FControlChannelOutBunch::operator <<

Source/Runtime/Engine/Public/Net/DataBunch.h, строка 211 · function

```
FArchive & FControlChannelOutBunch::operator <<(UObject * & Object)
```

Границы Ctags · строки 211–216

```
213 Вызывает UE_LOGF(LogNet, Fatal,"Cannot send Objects on the control channel")
214 Вызывает SetError()
215 Возвращает *this
```

<a id="sym-1378943"></a>

## FNetControlMessageInfo::GetName

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 48 · function

```
const TCHAR * FNetControlMessageInfo::GetName(uint8 MessageIndex)
```

AST · строки 48–52

```
50 Вызывает CheckInitialized()
51 Возвращает Names[MessageIndex]
```

<a id="sym-1378944"></a>

## FNetControlMessageInfo::IsRegistered

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 53 · function

```
bool FNetControlMessageInfo::IsRegistered(uint8 MessageIndex)
```

AST · строки 53–57

```
55 Вызывает CheckInitialized()
56 Возвращает Names[MessageIndex][0] != 0
```

<a id="sym-1378945"></a>

## FNetControlMessageInfo::CheckInitialized

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 60 · function

```
void FNetControlMessageInfo::CheckInitialized()
```

AST · строки 60–70

```
62 Если (!bInitialized)
64   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(Names); i++)
66     Записывает в Names[i] значение TEXT("")
68   Записывает в bInitialized значение true
```

<a id="sym-1378946"></a>

## FNetControlMessageInfo::SetName

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 71 · function

```
void FNetControlMessageInfo::SetName(uint8 MessageType,const TCHAR * InName)
```

AST · строки 71–75

```
73 Вызывает CheckInitialized()
74 Записывает в Names[MessageType] значение InName
```

<a id="sym-1378947"></a>

## FNetControlMessageInfo::SendParams

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 78 · function

```
void FNetControlMessageInfo::SendParams(FControlChannelOutBunch & Bunch,ParamTypes &...Params)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1378948"></a>

## FNetControlMessageInfo::SendParams

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 81 · function

```
void FNetControlMessageInfo::SendParams(FControlChannelOutBunch & Bunch,FirstParamType & FirstParam,ParamTypes &...Params)
```

AST · строки 81–85

```
83 Операция — Bunch << FirstParam
84 Вызывает SendParams(Bunch, Params...)
```

<a id="sym-1378949"></a>

## FNetControlMessageInfo::ReceiveParams

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 88 · function

```
void FNetControlMessageInfo::ReceiveParams(FInBunch & Bunch,ParamTypes &...Params)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1378950"></a>

## FNetControlMessageInfo::ReceiveParams

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 91 · function

```
void FNetControlMessageInfo::ReceiveParams(FInBunch & Bunch,FirstParamType & FirstParam,ParamTypes &...Params)
```

AST · строки 91–95

```
93 Операция — Bunch << FirstParam
94 Вызывает ReceiveParams(Bunch, Params...)
```

<a id="sym-1378951"></a>

## UE::Net::TNetControlMessageImpl::Initialize

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 109 · function

```
uint8 UE::Net::TNetControlMessageImpl::Initialize(const TCHAR * InName)
```

AST · строки 109–113

```
111 Вызывает FNetControlMessageInfo::SetName(Index, InName)
112 Возвращает 0
```

<a id="sym-1378952"></a>

## UE::Net::TNetControlMessageImpl::Send

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 119 · function

```
void UE::Net::TNetControlMessageImpl::Send(UNetConnection * Conn,ParamTypes &...Params)
```

AST · строки 119–131

```
121 Операция — static_assert(Index < FNetControlMessageInfo::MaxNames, "Control channel message must be a byte.");
122 Вызывает checkSlow(!Conn->IsA(UChildConnection::StaticClass()))
123 Если (Conn->Channels[0] != nullptr && !Conn->Channels[0]->Closing)
125   Объявляет — FControlChannelOutBunch Bunch(Conn->Channels[0], false);
126   Объявляет — uint8 MessageType = Index;
127   Операция — Bunch << MessageType
128   Вызывает FNetControlMessageInfo::SendParams(Bunch, Params...)
129   Вызывает Conn->Channels[0]->SendBunch(&Bunch, true)
```

<a id="sym-1378953"></a>

## UE::Net::TNetControlMessageImpl::Receive

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 134 · function

```
bool UE::Net::TNetControlMessageImpl::Receive(FInBunch & Bunch,ParamTypes &...Params)
```

AST · строки 134–138

```
136 Вызывает FNetControlMessageInfo::ReceiveParams(Bunch, Params...)
137 Возвращает !Bunch.IsError()
```

<a id="sym-1378954"></a>

## UE::Net::TNetControlMessageImpl::Discard

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 141 · function

```
void UE::Net::TNetControlMessageImpl::Discard(FInBunch & Bunch)
```

AST · строки 141–149

```
143 Объявляет — TTuple<ParamTypes...> Params;
144 Вызывает VisitTupleElements([&Bunch](auto& Param) { Bunch << Param; }, Params)
```

<a id="sym-1378955"></a>

## UE::Net::TNetControlMessageImpl::Discard::__anon7a4f7cea0102

Source/Runtime/Engine/Public/Net/DataChannel.h, строка 145 · function

```
UE::Net::TNetControlMessageImpl::Discard::__anon7a4f7cea0102(auto& Param)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [&Bunch]
146 Операция — Bunch << Param
```

<a id="sym-1378956"></a>

## IsCustomDeltaProperty

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 29 · function

```
bool IsCustomDeltaProperty(const FStructProperty * StructProperty)
```

Возвращает результат EnumHasAnyFlags с аргументами StructProperty->Struct->StructFlags, STRUCT_NetDeltaSerializeNative. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает EnumHasAnyFlags(StructProperty->Struct->StructFlags, STRUCT_NetDeltaSerializeNative)
```

<a id="sym-1378957"></a>

## IsCustomDeltaProperty

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 34 · function

```
bool IsCustomDeltaProperty(const FProperty * Property)
```

AST · строки 34–38

```
36 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
37 Возвращает StructProperty && IsCustomDeltaProperty(StructProperty)
```

<a id="sym-1378958"></a>

## FReplicatedActorProperty::FReplicatedActorProperty

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 49 · function

```
FReplicatedActorProperty::FReplicatedActorProperty(int32 InOffset,const FObjectPropertyBase * InProperty)
```

AST · строки 49–52

```
50 Инициализирует — : Offset(InOffset) , Property(InProperty)
52 Пустое тело функции.
```

<a id="sym-1378959"></a>

## FObjectReplicator::FObjectReplicator

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 89 · prototype

```
FObjectReplicator::FObjectReplicator()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324604)

<a id="sym-1378960"></a>

## FObjectReplicator::~FObjectReplicator

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 90 · prototype

```
FObjectReplicator::~FObjectReplicator()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324605)

<a id="sym-1378961"></a>

## FObjectReplicator::FRPCPendingLocalCall::FRPCPendingLocalCall

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 119 · function

```
FObjectReplicator::FRPCPendingLocalCall::FRPCPendingLocalCall(const FFieldNetCache * InRPCField,const FReplicationFlags & InRepFlags,FNetBitReader & InReader,uint32 InReplicationFrame,const TSet<FNetworkGUID> & InUnmappedGuids)
```

AST · строки 119–131

```
125 Инициализирует — : RPCFieldIndex(InRPCField->FieldNetIndex) , RepFlags(InRepFlags) , Buffer(InReader.GetBuffer()) , NumBits(InReader.GetNumBits()) , FrameQueuedAt(InReplicationFrame) , UnmappedGuids(InUnmappedGuids)
131 Пустое тело функции.
```

<a id="sym-1378962"></a>

## FObjectReplicator::FRPCPendingLocalCall::CountBytes

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 133 · prototype

```
void FObjectReplicator::FRPCPendingLocalCall::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324632)

<a id="sym-1378963"></a>

## FObjectReplicator::InitWithObject

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 136 · prototype

```
void FObjectReplicator::InitWithObject(UObject * InObject,UNetConnection * InConnection,bool bUseDefaultState=true)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324609)

<a id="sym-1378964"></a>

## FObjectReplicator::CleanUp

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 141 · prototype

```
void FObjectReplicator::CleanUp()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324610)

<a id="sym-1378965"></a>

## FObjectReplicator::StartReplicating

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 143 · prototype

```
void FObjectReplicator::StartReplicating(class UActorChannel * InActorChannel)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324611)

<a id="sym-1378966"></a>

## FObjectReplicator::StopReplicating

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 144 · prototype

```
void FObjectReplicator::StopReplicating(class UActorChannel * InActorChannel)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324613)

<a id="sym-1378967"></a>

## FObjectReplicator::InitRecentProperties

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 147 · prototype

```
void FObjectReplicator::InitRecentProperties(uint8 * Source)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324607)

Комментарий исходника

```
Recent/dirty related functions
```

<a id="sym-1378968"></a>

## FObjectReplicator::ValidateAgainstState

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 150 · prototype

```
bool FObjectReplicator::ValidateAgainstState(const UObject * ObjectState)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324608)

Комментарий исходника

```
Takes Data, and compares against shadow state to log differences
```

<a id="sym-1378969"></a>

## FObjectReplicator::SendCustomDeltaProperty

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 154 · prototype

```
bool FObjectReplicator::SendCustomDeltaProperty(UObject * InObject,uint16 CustomDeltaProperty,FNetBitWriter & OutBunch,TSharedPtr<INetDeltaBaseState> & NewFullState,TSharedPtr<INetDeltaBaseState> & OldState)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324606)

Комментарий исходника

```
~ Both of these should be private, IMO, but we'll leave them public for now for back compat
~ in case anyone was using SerializeCustomDeltaProperty already.
```

<a id="sym-1378970"></a>

## FObjectReplicator::ReceivedNak

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 162 · prototype

```
void FObjectReplicator::ReceivedNak(int32 NakPacketId)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324614)

Комментарий исходника

```
Packet was dropped
```

<a id="sym-1378971"></a>

## FObjectReplicator::CountBytes

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 164 · prototype

```
void FObjectReplicator::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324633)

<a id="sym-1378972"></a>

## FObjectReplicator::ReplicateCustomDeltaProperties

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 166 · prototype

```
void FObjectReplicator::ReplicateCustomDeltaProperties(FNetBitWriter & Bunch,FReplicationFlags RepFlags,bool & bSkippedPropertyCondition)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324625)

<a id="sym-1378973"></a>

## FObjectReplicator::ReplicateProperties

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 167 · prototype

```
bool FObjectReplicator::ReplicateProperties(FOutBunch & Bunch,FReplicationFlags RepFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324628)

<a id="sym-1378974"></a>

## FObjectReplicator::ReplicateProperties

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 168 · prototype

```
bool FObjectReplicator::ReplicateProperties(FOutBunch & Bunch,FReplicationFlags RepFlags,FNetBitWriter & Writer)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324627)

<a id="sym-1378975"></a>

## FObjectReplicator::ReplicateProperties_r

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 169 · prototype

```
bool FObjectReplicator::ReplicateProperties_r(FOutBunch & Bunch,FReplicationFlags RepFlags,FNetBitWriter & Writer)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324629)

<a id="sym-1378976"></a>

## FObjectReplicator::PostSendBunch

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 171 · prototype

```
void FObjectReplicator::PostSendBunch(FPacketIdRange & PacketRange,uint8 bReliable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324631)

<a id="sym-1378977"></a>

## FObjectReplicator::ReceivedBunch

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 173 · prototype

```
bool FObjectReplicator::ReceivedBunch(FNetBitReader & Bunch,const FReplicationFlags & RepFlags,const bool bHasRepLayout,bool & bOutHasUnmapped)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324615)

<a id="sym-1378978"></a>

## FObjectReplicator::ReceivedRPC

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 190 · prototype

```
bool FObjectReplicator::ReceivedRPC(FNetBitReader & Reader,TSet<FNetworkGUID> & OutUnmappedGuids,bool & bOutSkippedRpcExec,const FReplicationFlags & RepFlags,const FFieldNetCache * FieldCache,ESkipRpcBehavior SkipRpcBehavior)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324619)

Комментарий исходника

```
@param Reader the buffer that contains the RPC (this function reads RPC parameters from the current position)
@param OutUnmappedGuids any GUIDs that are not yet resolvable because we do not have the data (yet)
@param bOutSkippedRpcExec did we skip execution of this RPC? If so, the caller must handle execution (e.g. delay).
@param RepFlags the replication flags (state) of the replicated object
@param FieldCache the RPC FieldCache used to speed-up property lookups.  This cannot be null.
@param SkipRpcBehavior under what circumstances should we skip the execution of the RPC?

@return True if the Reader is still valid. False if the Reader should be abandoned.
@see ReceivedBunch(), UpdateUnmappedObjects()
```

<a id="sym-1378979"></a>

## FObjectReplicator::ReceivedRPC

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 198 · function

```
bool FObjectReplicator::ReceivedRPC(FNetBitReader & Reader,const FReplicationFlags & RepFlags,const FFieldNetCache * FieldCache,const bool bCanDelayRPC,bool & bOutDelayRPC,TSet<FNetworkGUID> & OutUnmappedGuids)
```

Возвращает результат ReceivedRPC с аргументами Reader, OutUnmappedGuids, bOutDelayRPC, RepFlags, FieldCache, bCanDelayRPC ? ESkipRpcBehavior::SkipIfNotReady : ESkipRpcBehavior::NeverSkip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–207

```
206 Возвращает ReceivedRPC(Reader, OutUnmappedGuids, bOutDelayRPC, RepFlags, FieldCache, bCanDelayRPC ? ESkipRpcBehavior::SkipIfNotReady : ESkipRpcBehavior::NeverSkip)
```

<a id="sym-1378980"></a>

## FObjectReplicator::UpdateGuidToReplicatorMap

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 209 · prototype

```
void FObjectReplicator::UpdateGuidToReplicatorMap()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324621)

<a id="sym-1378981"></a>

## FObjectReplicator::MoveMappedObjectToUnmapped

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 210 · prototype

```
bool FObjectReplicator::MoveMappedObjectToUnmapped(const FNetworkGUID & GUID)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324622)

<a id="sym-1378982"></a>

## FObjectReplicator::PostReceivedBunch

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 211 · prototype

```
void FObjectReplicator::PostReceivedBunch()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324623)

<a id="sym-1378983"></a>

## FObjectReplicator::ForceRefreshUnreliableProperties

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 213 · prototype

```
void FObjectReplicator::ForceRefreshUnreliableProperties()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324630)

<a id="sym-1378984"></a>

## FObjectReplicator::QueueRemoteFunctionBunch

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 215 · prototype

```
void FObjectReplicator::QueueRemoteFunctionBunch(UFunction * Func,FOutBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324634)

<a id="sym-1378985"></a>

## FObjectReplicator::ReadyForDormancy

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 217 · prototype

```
bool FObjectReplicator::ReadyForDormancy(bool bDebug=false)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324635)

<a id="sym-1378986"></a>

## FObjectReplicator::StartBecomingDormant

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 219 · prototype

```
void FObjectReplicator::StartBecomingDormant()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324636)

<a id="sym-1378987"></a>

## FObjectReplicator::CallRepNotifies

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 221 · prototype

```
void FObjectReplicator::CallRepNotifies(bool bSkipIfChannelHasQueuedBunches) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324637)

<a id="sym-1378988"></a>

## FObjectReplicator::UpdateUnmappedObjects

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 223 · prototype

```
void FObjectReplicator::UpdateUnmappedObjects(bool & bOutHasMoreUnmapped)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324638)

<a id="sym-1378989"></a>

## FObjectReplicator::EnqueuePendingTransactionalRPCs

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 229 · prototype

```
void FObjectReplicator::EnqueuePendingTransactionalRPCs()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324639)

Комментарий исходника

```
Enqueue any pending RPCs meant to be done within an AutoRTFM transaction.
@see UNetDriver::PostTickDispatch
```

<a id="sym-1378990"></a>

## FObjectReplicator::GetWeakObjectPtr

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 231 · function

```
TWeakObjectPtr<UObject> FObjectReplicator::GetWeakObjectPtr() const
```

AST · строки 231–234

```
233 Возвращает WeakObjectPtr
```

<a id="sym-1378991"></a>

## FObjectReplicator::GetObject

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 236 · function

```
UObject * FObjectReplicator::GetObject() const
```

AST · строки 236–240

```
239 Возвращает ObjectPtr ? ObjectPtr : WeakObjectPtr.Get()
```

<a id="sym-1378992"></a>

## FObjectReplicator::SetObject

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 242 · function

```
void FObjectReplicator::SetObject(UObject * NewObj)
```

AST · строки 242–246

```
244 Записывает в ObjectPtr значение NewObj
245 Записывает в WeakObjectPtr значение NewObj
```

<a id="sym-1378993"></a>

## FObjectReplicator::ReleaseStrongReference

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 248 · function

```
void FObjectReplicator::ReleaseStrongReference()
```

Выполняет присваивание ObjectPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в ObjectPtr значение nullptr
```

<a id="sym-1378994"></a>

## FObjectReplicator::PreNetReceive

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 253 · function

```
void FObjectReplicator::PreNetReceive()
```

AST · строки 253–260

```
255 Объявляет — UObject* Object = GetObject();
256 Если ( Object != NULL )
258   Вызывает Object->PreNetReceive()
```

<a id="sym-1378995"></a>

## FObjectReplicator::PostNetReceive

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 262 · function

```
void FObjectReplicator::PostNetReceive()
```

AST · строки 262–269

```
264 Объявляет — UObject* Object = GetObject();
265 Если ( Object != NULL )
267   Вызывает Object->PostNetReceive()
```

<a id="sym-1378996"></a>

## FObjectReplicator::QueuePropertyRepNotify

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 271 · prototype

```
void FObjectReplicator::QueuePropertyRepNotify(UObject * Object,FProperty * Property,const int32 ElementIndex,TArray<uint8> & MetaData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324642)

<a id="sym-1378997"></a>

## FObjectReplicator::WritePropertyHeaderAndPayload

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 277 · prototype

```
void FObjectReplicator::WritePropertyHeaderAndPayload(UObject * Object,FProperty * Property,FNetFieldExportGroup * NetFieldExportGroup,FNetBitWriter & Bunch,FNetBitWriter & Payload) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324643)

<a id="sym-1378998"></a>

## FObjectReplicator::CanSkipUpdate

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 288 · prototype

```
bool FObjectReplicator::CanSkipUpdate(FReplicationFlags Flags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324626)

Комментарий исходника

```
@return True if we've determined nothing needs to be updated / resent by the replicator, meaning
		we can safely skip updating it this frame.
```

<a id="sym-1378999"></a>

## FObjectReplicator::IsDirtyForReplay

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 290 · function

```
bool FObjectReplicator::IsDirtyForReplay() const
```

AST · строки 290–290

```
290 Возвращает bDirtyForReplay
```

<a id="sym-1379000"></a>

## FObjectReplicator::ResetReplayDirtyTracking

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 291 · function

```
void FObjectReplicator::ResetReplayDirtyTracking()
```

Выполняет присваивание bDirtyForReplay из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–291

```
291 Записывает в bDirtyForReplay значение true
```

