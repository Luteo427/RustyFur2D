# Записи 130001–131000

[По модулям](README.md) · [Предыдущий том](symbols-0130.md) · [Следующий том](symbols-0132.md)

<a id="sym-130001"></a>

## FOpenColorIOColorConversionSettings::IsValid

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 183 · prototype

```
bool FOpenColorIOColorConversionSettings::IsValid() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129763)

Комментарий исходника

```
Returns true if the source and destination color spaces are found in the configuration file
```

<a id="sym-130002"></a>

## FOpenColorIOColorConversionSettings::GetSourceString

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 186 · prototype

```
FString FOpenColorIOColorConversionSettings::GetSourceString() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129764)

Комментарий исходника

```
Returns a string representing the settings' source
```

<a id="sym-130003"></a>

## FOpenColorIOColorConversionSettings::GetDestinationString

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 189 · prototype

```
FString FOpenColorIOColorConversionSettings::GetDestinationString() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129765)

Комментарий исходника

```
Returns a string representing the settings' destination
```

<a id="sym-130004"></a>

## FOpenColorIOColorConversionSettings::Reset

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 195 · prototype

```
void FOpenColorIOColorConversionSettings::Reset(bool bResetConfigurationSource=false)
```

[Разбор связанной реализации](symbols-0130.md#sym-129766)

Комментарий исходника

```
Reset members to default/empty values.
@param InDepth Desired depth in the family string. 0 == First layer.
```

<a id="sym-130005"></a>

## FOpenColorIOColorConversionSettings::ValidateColorSpaces

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 200 · prototype

```
void FOpenColorIOColorConversionSettings::ValidateColorSpaces()
```

[Разбор связанной реализации](symbols-0130.md#sym-129767)

Комментарий исходника

```
Ensure that the selected source and destination color spaces are valid, resets them otherwise.
```

<a id="sym-130006"></a>

## FOpenColorIOColorConversionSettings::operator ==

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 202 · function

```
bool FOpenColorIOColorConversionSettings::operator ==(const FOpenColorIOColorConversionSettings & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает Equals(Other)
```

<a id="sym-130007"></a>

## FOpenColorIOColorConversionSettings::operator !=

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 203 · function

```
bool FOpenColorIOColorConversionSettings::operator !=(const FOpenColorIOColorConversionSettings & Other) const
```

AST · строки 203–203

```
203 Возвращает !Equals(Other)
```

<a id="sym-130008"></a>

## FOpenColorIOColorConversionSettings::Equals

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 206 · function

```
bool FOpenColorIOColorConversionSettings::Equals(const FOpenColorIOColorConversionSettings & Other) const
```

AST · строки 206–213

```
208 Возвращает ConfigurationSource == Other.ConfigurationSource && SourceColorSpace == Other.SourceColorSpace && DestinationColorSpace == Other.DestinationColorSpace && DestinationDisplayView == Other.DestinationDisplayView && DisplayViewDirection == Other.DisplayViewDirection
```

<a id="sym-130009"></a>

## FOpenColorIOColorConversionSettings::IsDisplayView

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 216 · prototype

```
bool FOpenColorIOColorConversionSettings::IsDisplayView() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129768)

Комментарий исходника

```
Whether or not these settings are of the display-view type.
```

<a id="sym-130010"></a>

## FOpenColorIODisplayConfiguration::Serialize

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 247 · prototype

```
bool FOpenColorIODisplayConfiguration::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0130.md#sym-129769)

<a id="sym-130011"></a>

## FOpenColorIODisplayConfiguration::PostSerialize

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 248 · prototype

```
void FOpenColorIODisplayConfiguration::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0130.md#sym-129770)

<a id="sym-130012"></a>

## FOpenColorIODisplayConfiguration::Equals

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorSpace.h, строка 251 · function

```
bool FOpenColorIODisplayConfiguration::Equals(const FOpenColorIODisplayConfiguration & Other) const
```

AST · строки 251–254

```
253 Возвращает bIsEnabled == Other.bIsEnabled && ColorConfiguration.Equals(Other.ColorConfiguration)
```

<a id="sym-130013"></a>

## UOpenColorIOColorTransform::UOpenColorIOColorTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 35 · prototype

```
UE_API UOpenColorIOColorTransform::UOpenColorIOColorTransform(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0130.md#sym-129775)

<a id="sym-130014"></a>

## UOpenColorIOColorTransform::~UOpenColorIOColorTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 38 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UOpenColorIOColorTransform::~UOpenColorIOColorTransform()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-130015"></a>

## UOpenColorIOColorTransform::Initialize

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 44 · prototype

```
bool UOpenColorIOColorTransform::Initialize(const FString & InSourceColorSpace,const FString & InDestinationColorSpace)
```

[Разбор связанной реализации](symbols-0130.md#sym-129777)

Комментарий исходника

```
Initialize resources for color space transform.
```

<a id="sym-130016"></a>

## UOpenColorIOColorTransform::Initialize

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 47 · prototype

```
UE_API bool UOpenColorIOColorTransform::Initialize(const FString & InSourceColorSpace,const FString & InDisplay,const FString & InView,EOpenColorIOViewTransformDirection InDirection)
```

[Разбор связанной реализации](symbols-0130.md#sym-129778)

Комментарий исходника

```
Initialize resources for display-view transform.
```

<a id="sym-130017"></a>

## UOpenColorIOColorTransform::GetRenderResources

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 52 · prototype

```
UE_API bool UOpenColorIOColorTransform::GetRenderResources(ERHIFeatureLevel::Type InFeatureLevel,FOpenColorIOTransformResource * & OutShaderResource,TArray<TWeakObjectPtr<UTexture>> & OutTextureResources) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129785)

Комментарий исходника

```
Returns the desired resources required to apply this transform during rendering.
```

<a id="sym-130018"></a>

## UOpenColorIOColorTransform::AreRenderResourcesReady

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 57 · prototype

```
UE_API bool UOpenColorIOColorTransform::AreRenderResourcesReady() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129786)

Комментарий исходника

```
Returns true if shader/texture resources have finished compiling and are ready for use (to be called on the game thread).
```

<a id="sym-130019"></a>

## UOpenColorIOColorTransform::IsTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 62 · prototype

```
UE_API bool UOpenColorIOColorTransform::IsTransform(const FString & InSourceColorSpace,const FString & InDestinationColorSpace) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129787)

Комментарий исходника

```
Returns true if the current transform corresponds to the specified color spaces.
```

<a id="sym-130020"></a>

## UOpenColorIOColorTransform::IsTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 67 · prototype

```
UE_API bool UOpenColorIOColorTransform::IsTransform(const FString & InSourceColorSpace,const FString & InDisplay,const FString & InView,EOpenColorIOViewTransformDirection InDirection) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129788)

Комментарий исходника

```
Returns true if the current transform corresponds to the specified color space and display/view & direction.
```

<a id="sym-130021"></a>

## UOpenColorIOColorTransform::GetTransformProcessor

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 75 · prototype

```
UE_API bool UOpenColorIOColorTransform::GetTransformProcessor(FOpenColorIOWrapperProcessor & OutProcessor,const TMap<FString,FString> & InContextOverride={}) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129789)

Комментарий исходника

```
Get the transform processor.

@param OutProcessor Processor wrapper for the current transform.
@return True if the processor was created and is valid.
```

<a id="sym-130022"></a>

## UOpenColorIOColorTransform::TransformColor

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 78 · prototype

```
UE_API bool UOpenColorIOColorTransform::TransformColor(FLinearColor & InOutColor) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129790)

Комментарий исходника

```
Apply the color transform in-place to the specified color.
```

<a id="sym-130023"></a>

## UOpenColorIOColorTransform::TransformImage

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 81 · prototype

```
UE_API bool UOpenColorIOColorTransform::TransformImage(const FImageView & InOutImage) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129791)

Комментарий исходника

```
Apply the color transform in-place to the specified image.
```

<a id="sym-130024"></a>

## UOpenColorIOColorTransform::TransformImage

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 84 · prototype

```
UE_API bool UOpenColorIOColorTransform::TransformImage(const FImageView & SrcImage,const FImageView & DestImage) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129792)

Комментарий исходника

```
Apply the color transform from the source image to the destination image. (The destination FImageView is const but what it points at is not.)
```

<a id="sym-130025"></a>

## UOpenColorIOColorTransform::GetDisplayViewDirection

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 92 · prototype

```
UE_API bool UOpenColorIOColorTransform::GetDisplayViewDirection(EOpenColorIOViewTransformDirection & OutDirection) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129793)

Комментарий исходника

```
Get the display view direction type, when applicable.

@param OutDirection The returned direction.
@return True if the transformation is of display-view type.
```

<a id="sym-130026"></a>

## UOpenColorIOColorTransform::AllColorTransformsCacheResourceShadersForRendering

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 95 · prototype

```
UE_API void UOpenColorIOColorTransform::AllColorTransformsCacheResourceShadersForRendering()
```

[Разбор связанной реализации](symbols-0130.md#sym-129794)

Комментарий исходника

```
For all ColorTransforms, UOpenColorIOColorTransform::CacheResourceShadersForRendering
```

<a id="sym-130027"></a>

## UOpenColorIOColorTransform::GetContextKeyValues

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 98 · prototype

```
UE_API TMap<FString,FString> UOpenColorIOColorTransform::GetContextKeyValues() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129795)

Комментарий исходника

```
Get the owner config's context key-values.
```

<a id="sym-130028"></a>

## UOpenColorIOColorTransform::CacheResourceShadersForRendering

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 106 · prototype

```
UE_API void UOpenColorIOColorTransform::CacheResourceShadersForRendering(bool bRegenerateId=false)
```

[Разбор связанной реализации](symbols-0130.md#sym-129783)

Комментарий исходника

```
Cache resource shaders for rendering.
If a matching shader map is not found in memory or the DDC, a new one will be compiled.
```

<a id="sym-130029"></a>

## UOpenColorIOColorTransform::CacheShadersForResources

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 108 · prototype

```
UE_API void UOpenColorIOColorTransform::CacheShadersForResources(EShaderPlatform InShaderPlatform,FOpenColorIOTransformResource * InResourcesToCache,bool bApplyCompletedShaderMapForRendering,bool bIsCooking,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-0130.md#sym-129784)

<a id="sym-130030"></a>

## UOpenColorIOColorTransform::SerializeOpenColorIOShaderMaps

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 113 · prototype

```
UE_API void UOpenColorIOColorTransform::SerializeOpenColorIOShaderMaps(const TMap<const ITargetPlatform *,TArray<FOpenColorIOTransformResource * >> * PlatformColorTransformResourcesToSavePtr,FArchive & Ar,TArray<FOpenColorIOTransformResource> & OutLoadedResources)
```

[Разбор связанной реализации](symbols-0130.md#sym-129772)

Комментарий исходника

```
Helper function to serialize shader maps for the given color transform resources.
```

<a id="sym-130031"></a>

## UOpenColorIOColorTransform::ProcessSerializedShaderMaps

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 118 · prototype

```
UE_API void UOpenColorIOColorTransform::ProcessSerializedShaderMaps(UOpenColorIOColorTransform * Owner,TArray<FOpenColorIOTransformResource> & LoadedResources,FOpenColorIOTransformResource * (& OutColorTransformResourcesLoaded)[ERHIFeatureLevel::Num])
```

[Разбор связанной реализации](symbols-0130.md#sym-129773)

Комментарий исходника

```
Helper function to register serialized shader maps for the given color transform resources
```

<a id="sym-130032"></a>

## UOpenColorIOColorTransform::GetOpenColorIOLUTKeyGuid

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 123 · prototype

```
UE_API void UOpenColorIOColorTransform::GetOpenColorIOLUTKeyGuid(const FString & InProcessorIdentifier,const FName & InName,FGuid & OutLutGuid)
```

[Разбор связанной реализации](symbols-0130.md#sym-129774)

Комментарий исходника

```
Returns a Guid for the LUT based on its unique identifier, name and the OCIO DDC key.
```

<a id="sym-130033"></a>

## UOpenColorIOColorTransform::GetTransformFriendlyName

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 128 · prototype

```
UE_API FString UOpenColorIOColorTransform::GetTransformFriendlyName() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129796)

Комментарий исходника

```
Helper function returning the color space transform name based on source and destination color spaces.
```

<a id="sym-130034"></a>

## UOpenColorIOColorTransform::UpdateShaderInfo

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 135 · prototype

```
UE_API bool UOpenColorIOColorTransform::UpdateShaderInfo(FString & OutShaderCodeHash,FString & OutShaderCode,FString & OutRawConfigHash)
```

[Разбор связанной реализации](symbols-0130.md#sym-129804)

Комментарий исходника

```
Fetch shader code and hash from the OCIO library
@return: true if shader could be generated from the library
```

<a id="sym-130035"></a>

## UOpenColorIOColorTransform::CreateTexture3DLUT

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 140 · prototype

```
UE_API TObjectPtr<UTexture> UOpenColorIOColorTransform::CreateTexture3DLUT(const FString & InProcessorIdentifier,const FName & InName,uint32 InLutLength,TextureFilter InFilter,const float * InSourceData)
```

[Разбор связанной реализации](symbols-0130.md#sym-129781)

Комментарий исходника

```
Helper function taking raw 3D LUT data coming from the library and initializing a UVolumeTexture with it.
```

<a id="sym-130036"></a>

## UOpenColorIOColorTransform::CreateTexture1DLUT

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 145 · prototype

```
UE_API TObjectPtr<UTexture> UOpenColorIOColorTransform::CreateTexture1DLUT(const FString & InProcessorIdentifier,const FName & InName,uint32 InTextureWidth,uint32 InTextureHeight,TextureFilter InFilter,bool bRedChannelOnly,const float * InSourceData)
```

[Разбор связанной реализации](symbols-0130.md#sym-129782)

Комментарий исходника

```
Helper function taking raw 1D LUT data coming from the library and initializing a UTexture with it.
```

<a id="sym-130037"></a>

## UOpenColorIOColorTransform::ProcessTransformForGPU

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 150 · prototype

```
UE_API void UOpenColorIOColorTransform::ProcessTransformForGPU()
```

[Разбор связанной реализации](symbols-0130.md#sym-129780)

Комментарий исходника

```
Create the transform processor(s) and generate its resources. Editor-only, in game mode GPU resources are already present.
```

<a id="sym-130038"></a>

## UOpenColorIOColorTransform::FlushResourceShaderMaps

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 154 · prototype

```
UE_API void UOpenColorIOColorTransform::FlushResourceShaderMaps()
```

[Разбор связанной реализации](symbols-0130.md#sym-129797)

Комментарий исходника

```
Release all shader maps.
```

<a id="sym-130039"></a>

## UOpenColorIOColorTransform::BuildShaderParamMetadata

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 157 · prototype

```
UE_API FShaderParametersMetadata * UOpenColorIOColorTransform::BuildShaderParamMetadata()
```

[Разбор связанной реализации](symbols-0130.md#sym-129798)

Комментарий исходника

```
Create the shader parameter metadata, using our built-in struct and any LUT-associated texture and sampler resources.
```

<a id="sym-130040"></a>

## UOpenColorIOColorTransform::Serialize

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 162 · prototype

```
UE_API void UOpenColorIOColorTransform::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0130.md#sym-129776)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-130041"></a>

## UOpenColorIOColorTransform::PostLoad

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 163 · prototype

```
UE_API void UOpenColorIOColorTransform::PostLoad()
```

[Разбор связанной реализации](symbols-0130.md#sym-129799)

<a id="sym-130042"></a>

## UOpenColorIOColorTransform::DeclareConstructClasses

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 165 · prototype

```
UE_API void UOpenColorIOColorTransform::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0130.md#sym-129800)

<a id="sym-130043"></a>

## UOpenColorIOColorTransform::BeginDestroy

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 168 · prototype

```
UE_API void UOpenColorIOColorTransform::BeginDestroy()
```

[Разбор связанной реализации](symbols-0130.md#sym-129801)

<a id="sym-130044"></a>

## UOpenColorIOColorTransform::IsReadyForFinishDestroy

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 169 · prototype

```
UE_API bool UOpenColorIOColorTransform::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0130.md#sym-129802)

<a id="sym-130045"></a>

## UOpenColorIOColorTransform::FinishDestroy

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 170 · prototype

```
UE_API void UOpenColorIOColorTransform::FinishDestroy()
```

[Разбор связанной реализации](symbols-0130.md#sym-129803)

<a id="sym-130046"></a>

## UOpenColorIOColorTransform::CacheResourceShadersForCooking

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 179 · prototype

```
UE_API void UOpenColorIOColorTransform::CacheResourceShadersForCooking(EShaderPlatform InShaderPlatform,const ITargetPlatform * TargetPlatform,const FString & InShaderHash,const FString & InShaderCode,const FString & InRawConfigHash,TArray<FOpenColorIOTransformResource * > & OutCachedResources)
```

[Разбор связанной реализации](symbols-0130.md#sym-129779)

Комментарий исходника

```
Cache resource shaders for cooking on the given shader platform.
If a matching shader map is not found in memory or the DDC, a new one will be compiled.
This does not apply completed results to the renderer scenes.
Caller is responsible for deleting OutCachedResource.
```

<a id="sym-130047"></a>

## UOpenColorIOColorTransform::BeginCacheForCookedPlatformData

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 181 · prototype

```
UE_API void UOpenColorIOColorTransform::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0130.md#sym-129805)

<a id="sym-130048"></a>

## UOpenColorIOColorTransform::IsCachedCookedPlatformDataLoaded

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 182 · prototype

```
UE_API bool UOpenColorIOColorTransform::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0130.md#sym-129806)

<a id="sym-130049"></a>

## UOpenColorIOColorTransform::ClearCachedCookedPlatformData

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 183 · prototype

```
UE_API void UOpenColorIOColorTransform::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0130.md#sym-129807)

<a id="sym-130050"></a>

## UOpenColorIOColorTransform::ClearAllCachedCookedPlatformData

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 184 · prototype

```
UE_API void UOpenColorIOColorTransform::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-0130.md#sym-129808)

<a id="sym-130051"></a>

## UOpenColorIOColorTransform::ReleaseResources

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOColorTransform.h, строка 194 · prototype

```
UE_API void UOpenColorIOColorTransform::ReleaseResources()
```

[Разбор связанной реализации](symbols-0130.md#sym-129809)

Комментарий исходника

```
Releases rendering resources used by this color transform.
This should only be called directly if the ColorTransform will not be deleted through the GC system afterward.
FlushRenderingCommands() must have been called before this.
```

<a id="sym-130052"></a>

## UOpenColorIOConfiguration::UOpenColorIOConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 35 · prototype

```
UE_API UOpenColorIOConfiguration::UOpenColorIOConfiguration(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0130.md#sym-129810)

<a id="sym-130053"></a>

## UOpenColorIOConfiguration::IsTransformReady

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 40 · prototype

```
UE_API bool UOpenColorIOConfiguration::IsTransformReady(const FOpenColorIOColorConversionSettings & InSettings)
```

[Разбор связанной реализации](symbols-0130.md#sym-129812)

Комментарий исходника

```
Check if the transform resources (shader & optionally lookup textures) are ready for use.
```

<a id="sym-130054"></a>

## UOpenColorIOConfiguration::GetRenderResources

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 43 · prototype

```
UE_API bool UOpenColorIOConfiguration::GetRenderResources(ERHIFeatureLevel::Type InFeatureLevel,const FOpenColorIOColorConversionSettings & InSettings,FOpenColorIOTransformResource * & OutShaderResource,TArray<TWeakObjectPtr<UTexture>> & OutTextureResources)
```

[Разбор связанной реализации](symbols-0130.md#sym-129813)

Комментарий исходника

```
Get the shader and optionally lookup texture resources to be used by the color transform render pass specified by the settings parameter.
```

<a id="sym-130055"></a>

## UOpenColorIOConfiguration::HasTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 46 · prototype

```
UE_API bool UOpenColorIOConfiguration::HasTransform(const FString & InSourceColorSpace,const FString & InDestinationColorSpace)
```

[Разбор связанной реализации](symbols-0130.md#sym-129814)

Комментарий исходника

```
Check if this configuration contains a transform from the specified source & destination color spaces.
```

<a id="sym-130056"></a>

## UOpenColorIOConfiguration::HasTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 49 · prototype

```
UE_API bool UOpenColorIOConfiguration::HasTransform(const FString & InSourceColorSpace,const FString & InDisplay,const FString & InView,EOpenColorIOViewTransformDirection InDirection)
```

[Разбор связанной реализации](symbols-0130.md#sym-129816)

Комментарий исходника

```
Check if this configuration contains a transform from the specified source color space & view destination.
```

<a id="sym-130057"></a>

## UOpenColorIOConfiguration::HasDesiredColorSpace

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 52 · prototype

```
UE_API bool UOpenColorIOConfiguration::HasDesiredColorSpace(const FOpenColorIOColorSpace & ColorSpace) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129818)

Комментарий исходника

```
Check if this configuration contains a color space.
```

<a id="sym-130058"></a>

## UOpenColorIOConfiguration::HasDesiredDisplayView

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 55 · prototype

```
UE_API bool UOpenColorIOConfiguration::HasDesiredDisplayView(const FOpenColorIODisplayView & DisplayView) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129819)

Комментарий исходника

```
Check if this configuration contains a display-view.
```

<a id="sym-130059"></a>

## UOpenColorIOConfiguration::Validate

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 58 · prototype

```
UE_API bool UOpenColorIOConfiguration::Validate() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129820)

Комментарий исходника

```
Check if this configuration is valid. (TODO: Rename to avoid confusion with config validation calls provided by the library.)
```

<a id="sym-130060"></a>

## UOpenColorIOConfiguration::TransformColor

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 61 · prototype

```
UE_API bool UOpenColorIOConfiguration::TransformColor(const FOpenColorIOColorConversionSettings & InSettings,FLinearColor & InOutColor) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129821)

Комментарий исходника

```
Apply the color transform in-place to the specified image.
```

<a id="sym-130061"></a>

## UOpenColorIOConfiguration::TransformImage

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 64 · prototype

```
UE_API bool UOpenColorIOConfiguration::TransformImage(const FOpenColorIOColorConversionSettings & InSettings,const FImageView & InOutImage) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129822)

Комментарий исходника

```
Apply the color transform in-place to the specified image.
```

<a id="sym-130062"></a>

## UOpenColorIOConfiguration::TransformImage

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 67 · prototype

```
UE_API bool UOpenColorIOConfiguration::TransformImage(const FOpenColorIOColorConversionSettings & InSettings,const FImageView & SrcImage,const FImageView & DestImage) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129823)

Комментарий исходника

```
Apply the color transform from the source image to the destination image. (The destination FImageView is const but what it points at is not.)
```

<a id="sym-130063"></a>

## UOpenColorIOConfiguration::ReloadExistingColorspaces

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 71 · prototype

```
UE_API void UOpenColorIOConfiguration::ReloadExistingColorspaces(bool bForce=false)
```

[Разбор связанной реализации](symbols-0130.md#sym-129824)

Комментарий исходника

```
This forces to reload colorspaces and corresponding shaders if those are not loaded already.
```

<a id="sym-130064"></a>

## UOpenColorIOConfiguration::ConfigPathChangedEvent

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 77 · prototype

```
UE_API void UOpenColorIOConfiguration::ConfigPathChangedEvent(const TArray<FFileChangeData> & InFileChanges,const FString InFileMountPath)
```

[Разбор связанной реализации](symbols-0130.md#sym-129825)

Комментарий исходника

```
This method is called by directory watcher when any file or folder is changed in the 
directory where raw ocio config is located.
```

<a id="sym-130065"></a>

## UOpenColorIOConfiguration::GetConfigWrapper

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 82 · prototype

```
UE_API FOpenColorIOWrapperConfig * UOpenColorIOConfiguration::GetConfigWrapper() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129828)

Комментарий исходника

```
Get the private wrapper implementation of the OCIO config.
```

<a id="sym-130066"></a>

## UOpenColorIOConfiguration::GetOrCreateConfigWrapper

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 88 · prototype

```
UE_API FOpenColorIOWrapperConfig * UOpenColorIOConfiguration::GetOrCreateConfigWrapper()
```

[Разбор связанной реализации](symbols-0130.md#sym-129829)

Комментарий исходника

```
Get or create the private wrapper implementation of the OCIO config.
Useful for non-editor modes where the config isn't automatically loaded.
```

<a id="sym-130067"></a>

## UOpenColorIOConfiguration::FindTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 91 · prototype

```
UE_API TObjectPtr<const UOpenColorIOColorTransform> UOpenColorIOConfiguration::FindTransform(const FOpenColorIOColorConversionSettings & InSettings) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129832)

Комментарий исходника

```
Find the color transform object that corresponds to the specified settings, nullptr if not found.
```

<a id="sym-130068"></a>

## UOpenColorIOConfiguration::CreateColorTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 95 · prototype

```
UE_API void UOpenColorIOConfiguration::CreateColorTransform(const FString & InSourceColorSpace,const FString & InDestinationColorSpace)
```

[Разбор связанной реализации](symbols-0130.md#sym-129834)

<a id="sym-130069"></a>

## UOpenColorIOConfiguration::CreateColorTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 96 · prototype

```
UE_API void UOpenColorIOConfiguration::CreateColorTransform(const FString & InSourceColorSpace,const FString & InDisplay,const FString & InView,EOpenColorIOViewTransformDirection InDirection)
```

[Разбор связанной реализации](symbols-0130.md#sym-129835)

<a id="sym-130070"></a>

## UOpenColorIOConfiguration::CleanupTransforms

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 98 · prototype

```
UE_API void UOpenColorIOConfiguration::CleanupTransforms()
```

[Разбор связанной реализации](symbols-0130.md#sym-129836)

<a id="sym-130071"></a>

## UOpenColorIOConfiguration::StartDirectoryWatch

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 101 · prototype

```
UE_API void UOpenColorIOConfiguration::StartDirectoryWatch(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0130.md#sym-129830)

Комментарий исходника

```
Same as above except user can specify the path manually.
```

<a id="sym-130072"></a>

## UOpenColorIOConfiguration::StopDirectoryWatch

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 104 · prototype

```
UE_API void UOpenColorIOConfiguration::StopDirectoryWatch()
```

[Разбор связанной реализации](symbols-0130.md#sym-129831)

Комментарий исходника

```
Stop watching the current directory.
```

<a id="sym-130073"></a>

## UOpenColorIOConfiguration::PostInitProperties

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 109 · prototype

```
UE_API void UOpenColorIOConfiguration::PostInitProperties()
```

[Разбор связанной реализации](symbols-0130.md#sym-129841)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-130074"></a>

## UOpenColorIOConfiguration::Serialize

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 110 · prototype

```
UE_API void UOpenColorIOConfiguration::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0130.md#sym-129842)

<a id="sym-130075"></a>

## UOpenColorIOConfiguration::PostLoad

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 111 · prototype

```
UE_API void UOpenColorIOConfiguration::PostLoad()
```

[Разбор связанной реализации](symbols-0130.md#sym-129843)

<a id="sym-130076"></a>

## UOpenColorIOConfiguration::GetAssetRegistryTags

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 112 · prototype

```
UE_API void UOpenColorIOConfiguration::GetAssetRegistryTags(FAssetRegistryTagsContext RegistryTagsContext) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129844)

<a id="sym-130077"></a>

## UOpenColorIOConfiguration::DeclareConstructClasses

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 114 · prototype

```
UE_API void UOpenColorIOConfiguration::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0130.md#sym-129845)

<a id="sym-130078"></a>

## UOpenColorIOConfiguration::PreSave

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 117 · prototype

```
UE_API void UOpenColorIOConfiguration::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0130.md#sym-129847)

<a id="sym-130079"></a>

## UOpenColorIOConfiguration::BeginDestroy

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 118 · prototype

```
UE_API void UOpenColorIOConfiguration::BeginDestroy()
```

[Разбор связанной реализации](symbols-0130.md#sym-129811)

<a id="sym-130080"></a>

## UOpenColorIOConfiguration::PostEditChangeProperty

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 121 · prototype

```
UE_API void UOpenColorIOConfiguration::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0130.md#sym-129850)

<a id="sym-130081"></a>

## UOpenColorIOConfiguration::LoadConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 128 · prototype

```
UE_API void UOpenColorIOConfiguration::LoadConfiguration()
```

[Разбор связанной реализации](symbols-0130.md#sym-129848)

Комментарий исходника

```
Load the config file to initialize the configuration wrapper object. Automatically called internally.
```

<a id="sym-130082"></a>

## UOpenColorIOConfiguration::GetHash

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 131 · prototype

```
UE_API bool UOpenColorIOConfiguration::GetHash(FString & OutHash) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129849)

Комментарий исходника

```
Obtain the hash of the config and additional dependent state such as library version, working color space and context.
```

<a id="sym-130083"></a>

## UOpenColorIOConfiguration::OnToastCallback

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 135 · prototype

```
UE_API void UOpenColorIOConfiguration::OnToastCallback(bool bInReloadColorspaces)
```

[Разбор связанной реализации](symbols-0130.md#sym-129851)

Комментарий исходника

```
This method resets the status of Notification dialog and reacts depending on user's choice.
```

<a id="sym-130084"></a>

## UOpenColorIOConfiguration::GetConfigurationFile

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 142 · function

```
const FFilePath & UOpenColorIOConfiguration::GetConfigurationFile() const
```

Границы Ctags · строки 142–142

```
142 Возвращает ConfigurationFile
```

<a id="sym-130085"></a>

## UOpenColorIOConfiguration::SetConfigurationFile

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOConfiguration.h, строка 146 · prototype

```
UE_API void UOpenColorIOConfiguration::SetConfigurationFile(const FFilePath & InFilePath)
```

[Разбор связанной реализации](symbols-0130.md#sym-129852)

Комментарий исходника

```
Set the configuration file path.
```

<a id="sym-130086"></a>

## FOpenColorIODisplayExtension::FOpenColorIODisplayExtension

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 27 · prototype

```
UE_API FOpenColorIODisplayExtension::FOpenColorIODisplayExtension(const FAutoRegister & AutoRegister,FViewportClient * AssociatedViewportClient=nullptr)
```

[Разбор связанной реализации](symbols-0130.md#sym-129853)

<a id="sym-130087"></a>

## FOpenColorIODisplayExtension::GetPriority

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 30 · function

```
int32 FOpenColorIODisplayExtension::GetPriority() const
```

AST · строки 30–30

```
30 Возвращает OPENCOLORIO_SCENE_VIEW_EXTENSION_PRIORITY
```

<a id="sym-130088"></a>

## FOpenColorIODisplayExtension::SetupView

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 31 · prototype

```
UE_API void FOpenColorIODisplayExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0130.md#sym-129856)

<a id="sym-130089"></a>

## FOpenColorIODisplayExtension::SubscribeToPostProcessingPass

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 33 · prototype

```
UE_API void FOpenColorIODisplayExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

[Разбор связанной реализации](symbols-0130.md#sym-129858)

<a id="sym-130090"></a>

## FOpenColorIODisplayExtension::IsActiveThisFrame_Internal

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 34 · prototype

```
UE_API bool FOpenColorIODisplayExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129854)

<a id="sym-130091"></a>

## FOpenColorIODisplayExtension::PostProcessPassAfterTonemap_RenderThread

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 37 · prototype

```
UE_API FScreenPassTexture FOpenColorIODisplayExtension::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs)
```

[Разбор связанной реализации](symbols-0130.md#sym-129859)

<a id="sym-130092"></a>

## FOpenColorIODisplayExtension::AddReferencedObjects

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 40 · prototype

```
UE_API void FOpenColorIODisplayExtension::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0130.md#sym-129855)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-130093"></a>

## FOpenColorIODisplayExtension::GetReferencerName

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 41 · function

```
FString FOpenColorIODisplayExtension::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FOpenColorIODisplayExtension". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("FOpenColorIODisplayExtension")
```

<a id="sym-130094"></a>

## FOpenColorIODisplayExtension::SetDisplayConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 47 · function

```
void FOpenColorIODisplayExtension::SetDisplayConfiguration(const FOpenColorIODisplayConfiguration & InDisplayConfiguration)
```

Выполняет присваивание DisplayConfiguration из InDisplayConfiguration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в DisplayConfiguration значение InDisplayConfiguration
```

<a id="sym-130095"></a>

## FOpenColorIODisplayExtension::GetAssociatedViewportClient

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 50 · function

```
FViewportClient * FOpenColorIODisplayExtension::GetAssociatedViewportClient()
```

AST · строки 50–50

```
50 Возвращает LinkedViewportClient
```

<a id="sym-130096"></a>

## FOpenColorIODisplayExtension::GetDisplayConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 53 · function

```
const FOpenColorIODisplayConfiguration & FOpenColorIODisplayExtension::GetDisplayConfiguration() const
```

Границы Ctags · строки 53–53

```
53 Возвращает DisplayConfiguration
```

<a id="sym-130097"></a>

## FOpenColorIODisplayExtension::GetDisplayConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtension.h, строка 56 · function

```
FOpenColorIODisplayConfiguration & FOpenColorIODisplayExtension::GetDisplayConfiguration()
```

Границы Ctags · строки 56–56

```
56 Возвращает DisplayConfiguration
```

<a id="sym-130098"></a>

## UOpenColorIODisplayExtensionWrapper::GetOpenColorIOConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtensionWrapper.h, строка 25 · prototype

```
UE_API FOpenColorIODisplayConfiguration UOpenColorIODisplayExtensionWrapper::GetOpenColorIOConfiguration() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129861)

Комментарий исходника

```
Gets the display extension OCIO configuration.
```

<a id="sym-130099"></a>

## UOpenColorIODisplayExtensionWrapper::SetOpenColorIOConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtensionWrapper.h, строка 29 · prototype

```
UE_API void UOpenColorIODisplayExtensionWrapper::SetOpenColorIOConfiguration(FOpenColorIODisplayConfiguration InDisplayConfiguration)
```

[Разбор связанной реализации](symbols-0130.md#sym-129862)

Комментарий исходника

```
Sets the display extension OCIO configuration.
```

<a id="sym-130100"></a>

## UOpenColorIODisplayExtensionWrapper::SetSceneExtensionIsActiveFunction

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtensionWrapper.h, строка 33 · prototype

```
UE_API void UOpenColorIODisplayExtensionWrapper::SetSceneExtensionIsActiveFunction(const FSceneViewExtensionIsActiveFunctor & IsActiveFunction)
```

[Разбор связанной реализации](symbols-0130.md#sym-129863)

Комментарий исходника

```
Sets a single activation function. Will remove any others.
```

<a id="sym-130101"></a>

## UOpenColorIODisplayExtensionWrapper::SetSceneExtensionIsActiveFunctions

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtensionWrapper.h, строка 37 · prototype

```
UE_API void UOpenColorIODisplayExtensionWrapper::SetSceneExtensionIsActiveFunctions(const TArray<FSceneViewExtensionIsActiveFunctor> & IsActiveFunctions)
```

[Разбор связанной реализации](symbols-0130.md#sym-129864)

Комментарий исходника

```
Sets an array of activation functions. Will remove any others.
```

<a id="sym-130102"></a>

## UOpenColorIODisplayExtensionWrapper::RemoveSceneExtension

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtensionWrapper.h, строка 41 · prototype

```
UE_API void UOpenColorIODisplayExtensionWrapper::RemoveSceneExtension()
```

[Разбор связанной реализации](symbols-0130.md#sym-129865)

Комментарий исходника

```
Removes the extension.
```

<a id="sym-130103"></a>

## UOpenColorIODisplayExtensionWrapper::CreateOpenColorIODisplayExtension

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtensionWrapper.h, строка 45 · prototype

```
UE_API UOpenColorIODisplayExtensionWrapper * UOpenColorIODisplayExtensionWrapper::CreateOpenColorIODisplayExtension(FOpenColorIODisplayConfiguration InDisplayConfiguration,const FSceneViewExtensionIsActiveFunctor & IsActiveFunction)
```

[Разбор связанной реализации](symbols-0130.md#sym-129866)

Комментарий исходника

```
Creates an instance of this object, configured with the given arguments (OCIO and activation function).
```

<a id="sym-130104"></a>

## UOpenColorIODisplayExtensionWrapper::CreateInGameOpenColorIODisplayExtension

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtensionWrapper.h, строка 51 · prototype

```
UE_API UOpenColorIODisplayExtensionWrapper * UOpenColorIODisplayExtensionWrapper::CreateInGameOpenColorIODisplayExtension(FOpenColorIODisplayConfiguration InDisplayConfiguration)
```

[Разбор связанной реализации](symbols-0130.md#sym-129867)

Комментарий исходника

```
Creates an instance of this object, configured for use in game with the given OCIO configuration.
```

<a id="sym-130105"></a>

## UOpenColorIODisplayExtensionWrapper::CreateDisplayExtensionIfNotExists

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayExtensionWrapper.h, строка 56 · prototype

```
UE_API void UOpenColorIODisplayExtensionWrapper::CreateDisplayExtensionIfNotExists()
```

[Разбор связанной реализации](symbols-0130.md#sym-129860)

Комментарий исходника

```
Creates OCIO Extension if it doesn't exist.
```

<a id="sym-130106"></a>

## FOpenColorIODisplayManager::FindOrAddDisplayConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayManager.h, строка 20 · prototype

```
UE_API FOpenColorIODisplayConfiguration & FOpenColorIODisplayManager::FindOrAddDisplayConfiguration(FViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0130.md#sym-129869)

Комментарий исходника

```
Will return the configuration associated to the desired viewport or create one if it's not tracked
```

<a id="sym-130107"></a>

## FOpenColorIODisplayManager::GetDisplayConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayManager.h, строка 23 · prototype

```
UE_API const FOpenColorIODisplayConfiguration * FOpenColorIODisplayManager::GetDisplayConfiguration(const FViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129871)

Комментарий исходника

```
Returns the configuration for a given viewport if it was found, nullptr otherwise
```

<a id="sym-130108"></a>

## FOpenColorIODisplayManager::RemoveDisplayConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayManager.h, строка 26 · prototype

```
UE_API bool FOpenColorIODisplayManager::RemoveDisplayConfiguration(const FViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0130.md#sym-129873)

Комментарий исходника

```
Remove display configuration associated with this viewport
```

<a id="sym-130109"></a>

## FOpenColorIODisplayManager::IsTrackingViewport

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIODisplayManager.h, строка 29 · prototype

```
UE_API bool FOpenColorIODisplayManager::IsTrackingViewport(const FViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129875)

Комментарий исходника

```
Whether or not InViewport has a display configuration linked to it
```

<a id="sym-130110"></a>

## FOpenColorIORenderPassResources::IsValid

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIORendering.h, строка 37 · function

```
bool FOpenColorIORenderPassResources::IsValid() const
```

Результат определяет оператор != для левого операнда ShaderResource и правого операнда nullptr.

AST · строки 37–37

```
37 Возвращает ShaderResource != nullptr
```

<a id="sym-130111"></a>

## FOpenColorIORendering::FOpenColorIORendering

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIORendering.h, строка 52 · prototype

```
FOpenColorIORendering::FOpenColorIORendering()
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-130112"></a>

## FOpenColorIORendering::ApplyColorTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIORendering.h, строка 63 · prototype

```
UE_API bool FOpenColorIORendering::ApplyColorTransform(UWorld * InWorld,const FOpenColorIOColorConversionSettings & InSettings,UTexture * InTexture,UTextureRenderTarget2D * OutRenderTarget)
```

[Разбор связанной реализации](symbols-0130.md#sym-129895)

Комментарий исходника

```
Applies the color transform described in the settings

@param InWorld World from which to get the actual shader feature level we need to render
@param InSettings Settings describing the color space transform to apply
@param InTexture Texture in the source color space
@param OutRenderTarget RenderTarget where to draw the input texture in the destination color space
@return True if a rendering command to apply the transform was queued.
```

<a id="sym-130113"></a>

## FOpenColorIORendering::GetRenderPassResources

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIORendering.h, строка 73 · prototype

```
UE_API FOpenColorIORenderPassResources FOpenColorIORendering::GetRenderPassResources(const FOpenColorIOColorConversionSettings & InSettings,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-0130.md#sym-129894)

Комментарий исходника

```
Get render pass resources on the game thread, to be enqueue-copied for later use by the `AddPass_RenderThread` function.

@param InSettings Settings describing the color space transform to apply
@param InFeatureLevel Rendering feature level
@return FOpenColorIORenderPassResources Render pass resources to be enqueue-copied onto the render thread.
```

<a id="sym-130114"></a>

## FOpenColorIORendering::AddPass_RenderThread

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIORendering.h, строка 87 · prototype

```
UE_API void FOpenColorIORendering::AddPass_RenderThread(FRDGBuilder & GraphBuilder,FScreenPassViewInfo ViewInfo,ERHIFeatureLevel::Type FeatureLevel,const FScreenPassTexture & Input,const FScreenPassRenderTarget & Output,const FOpenColorIORenderPassResources & InPassInfo,float InGamma,EOpenColorIOTransformAlpha TransformAlpha=EOpenColorIOTransformAlpha::None)
```

[Разбор связанной реализации](symbols-0130.md#sym-129889)

Комментарий исходника

```
Applies the color transform RDG pass with the provided resources.

@param GraphBuilder Render graph builder
@param ViewInfo Scene view with additional information
@param FeatureLevel - Shader model.
@param Input Input color texture
@param Output Destination render target
@param InPassInfo OpenColorIO shader and texture resources
@param InGamma Display gamma
@param TransformAlpha Whether to unpremult/invert before applying the color transform
```

<a id="sym-130115"></a>

## FOpenColorIORendering::AddPass_RenderThread

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIORendering.h, строка 107 · prototype

```
UE_API void FOpenColorIORendering::AddPass_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FScreenPassTexture & Input,const FScreenPassRenderTarget & Output,const FOpenColorIORenderPassResources & InPassInfo,EOpenColorIOTransformAlpha TransformAlpha=EOpenColorIOTransformAlpha::None)
```

[Разбор связанной реализации](symbols-0130.md#sym-129892)

Комментарий исходника

```
Similar to the above, except gamma and feature level are handled by the function itself based on provided View.

@param GraphBuilder Render graph builder
@param View Scene view with additional information
@param Input Input color texture
@param Output Destination render target
@param InPassInfo OpenColorIO shader and texture resources
@param TransformAlpha Whether to unpremult/invert before applying the color transform
```

<a id="sym-130116"></a>

## FOpenColorIORendering::PrepareView

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIORendering.h, строка 118 · prototype

```
UE_API void FOpenColorIORendering::PrepareView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0130.md#sym-129893)

Комментарий исходника

```
This function sets up provided view and related family to properly support OCIO.
```

<a id="sym-130117"></a>

## UOpenColorIOSettings::UOpenColorIOSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOSettings.h, строка 23 · prototype

```
UE_API UOpenColorIOSettings::UOpenColorIOSettings()
```

[Разбор связанной реализации](symbols-0130.md#sym-129897)

<a id="sym-130118"></a>

## UOpenColorIOSettings::GetCategoryName

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOSettings.h, строка 26 · prototype

```
UE_API FName UOpenColorIOSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129898)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-130119"></a>

## UOpenColorIOSettings::GetSectionText

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOSettings.h, строка 28 · prototype

```
UE_API FText UOpenColorIOSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129899)

<a id="sym-130120"></a>

## UOpenColorIOSettings::GetSectionName

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOSettings.h, строка 29 · prototype

```
UE_API FName UOpenColorIOSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129900)

<a id="sym-130121"></a>

## FOpenColorIOPixelShader::FOpenColorIOPixelShader

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShader.h, строка 31 · prototype

```
FOpenColorIOPixelShader::FOpenColorIOPixelShader()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-130122"></a>

## FOpenColorIOPixelShader::FOpenColorIOPixelShader

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShader.h, строка 32 · prototype

```
FOpenColorIOPixelShader::FOpenColorIOPixelShader(const FOpenColorIOShaderType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-0130.md#sym-129901)

<a id="sym-130123"></a>

## FOpenColorIOInvalidPixelShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShader.h, строка 52 · prototype

```
FOpenColorIOInvalidPixelShader::SHADER_USE_PARAMETER_STRUCT(FOpenColorIOInvalidPixelShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-130124"></a>

## OpenColorIOGetMiniFontTexture

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShader.h, строка 57 · prototype

```
FRHITexture * OpenColorIOGetMiniFontTexture()
```

[Разбор связанной реализации](symbols-0130.md#sym-129902)

<a id="sym-130125"></a>

## FOpenColorIOShaderCompileWorkerInfo::FOpenColorIOShaderCompileWorkerInfo

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 34 · function

```
FOpenColorIOShaderCompileWorkerInfo::FOpenColorIOShaderCompileWorkerInfo()
```

AST · строки 34–40

```
34 Инициализирует — : bIssuedTasksToWorker(false), bLaunchedWorker(false), bComplete(false), StartTime(0)
39 Пустое тело функции.
```

<a id="sym-130126"></a>

## FOpenColorIOShaderCompileWorkerInfo::~FOpenColorIOShaderCompileWorkerInfo

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 43 · function

```
FOpenColorIOShaderCompileWorkerInfo::~FOpenColorIOShaderCompileWorkerInfo()
```

AST · строки 43–50

```
45 Если (WorkerProcess.IsValid())
47   Вызывает FPlatformProcess::TerminateProc(WorkerProcess)
48   Вызывает FPlatformProcess::CloseProc(WorkerProcess)
```

<a id="sym-130127"></a>

## FOpenColorIOShaderMapCompileResults::FOpenColorIOShaderMapCompileResults

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 57 · function

```
FOpenColorIOShaderMapCompileResults::FOpenColorIOShaderMapCompileResults()
```

AST · строки 57–60

```
57 Инициализирует — : NumJobsQueued(0), bAllJobsSucceeded(true)
60 Пустое тело функции.
```

<a id="sym-130128"></a>

## FOpenColorIOShaderMapFinalizeResults::FOpenColorIOShaderMapFinalizeResults

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 74 · function

```
FOpenColorIOShaderMapFinalizeResults::FOpenColorIOShaderMapFinalizeResults(const FOpenColorIOShaderMapCompileResults & InCompileResults)
```

AST · строки 74–77

```
74 Инициализирует — : FOpenColorIOShaderMapCompileResults(InCompileResults), FinalizeJobIndex(0)
77 Пустое тело функции.
```

<a id="sym-130129"></a>

## FOpenColorIOShaderCompilationManager::FOpenColorIOShaderCompilationManager

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 86 · prototype

```
FOpenColorIOShaderCompilationManager::FOpenColorIOShaderCompilationManager()
```

[Разбор связанной реализации](symbols-0130.md#sym-129905)

<a id="sym-130130"></a>

## FOpenColorIOShaderCompilationManager::~FOpenColorIOShaderCompilationManager

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 87 · prototype

```
FOpenColorIOShaderCompilationManager::~FOpenColorIOShaderCompilationManager()
```

[Разбор связанной реализации](symbols-0130.md#sym-129906)

<a id="sym-130131"></a>

## FOpenColorIOShaderCompilationManager::Tick

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 89 · prototype

```
void FOpenColorIOShaderCompilationManager::Tick(float DeltaSeconds=0.0f)
```

[Разбор связанной реализации](symbols-0130.md#sym-129904)

<a id="sym-130132"></a>

## FOpenColorIOShaderCompilationManager::AddJobs

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 90 · prototype

```
void FOpenColorIOShaderCompilationManager::AddJobs(TArray<FShaderCommonCompileJobPtr> InNewJobs)
```

[Разбор связанной реализации](symbols-0130.md#sym-129908)

<a id="sym-130133"></a>

## FOpenColorIOShaderCompilationManager::ProcessAsyncResults

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 91 · prototype

```
void FOpenColorIOShaderCompilationManager::ProcessAsyncResults()
```

[Разбор связанной реализации](symbols-0130.md#sym-129909)

<a id="sym-130134"></a>

## FOpenColorIOShaderCompilationManager::FinishCompilation

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 93 · prototype

```
void FOpenColorIOShaderCompilationManager::FinishCompilation(const TCHAR * InTransformName,const TArray<int32> & ShaderMapIdsToFinishCompiling)
```

[Разбор связанной реализации](symbols-0130.md#sym-129912)

<a id="sym-130135"></a>

## FOpenColorIOShaderCompilationManager::ProcessCompiledOpenColorIOShaderMaps

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 96 · prototype

```
void FOpenColorIOShaderCompilationManager::ProcessCompiledOpenColorIOShaderMaps(TMap<int32,FOpenColorIOShaderMapFinalizeResults> & CompiledShaderMaps,float TimeBudget)
```

[Разбор связанной реализации](symbols-0130.md#sym-129910)

<a id="sym-130136"></a>

## FOpenColorIOShaderCompilationManager::InitWorkerInfo

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderCompilationManager.h, строка 98 · prototype

```
void FOpenColorIOShaderCompilationManager::InitWorkerInfo()
```

[Разбор связанной реализации](symbols-0130.md#sym-129907)

<a id="sym-130137"></a>

## UpdateOpenColorIOShaderCompilingStats

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 31 · prototype

```
void UpdateOpenColorIOShaderCompilingStats(const FOpenColorIOTransformResource * InShader)
```

Комментарий исходника

```
Called for every OpenColorIO shader to update the appropriate stats.
```

<a id="sym-130138"></a>

## FOpenColorIOShaderPermutationParameters::FOpenColorIOShaderPermutationParameters

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 37 · function

```
FOpenColorIOShaderPermutationParameters::FOpenColorIOShaderPermutationParameters(FName InGlobalShaderName,EShaderPlatform InPlatform,const FOpenColorIOTransformResource * InTransform)
```

AST · строки 37–40

```
38 Инициализирует — : FGlobalShaderPermutationParameters(InGlobalShaderName, InPlatform) , Transform(InTransform)
40 Пустое тело функции.
```

<a id="sym-130139"></a>

## FOpenColorIOShaderType::FParameters::FParameters

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 53 · function

```
FOpenColorIOShaderType::FParameters::FParameters(const TSharedRef<const FShaderParametersMetadata> & InShaderParamMetadata)
```

AST · строки 53–56

```
54 Инициализирует — : ShaderParamMetadata(InShaderParamMetadata)
55 Пустое тело функции.
```

<a id="sym-130140"></a>

## FOpenColorIOShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 63 · function

```
FOpenColorIOShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType(const FShaderType * InType,const FParameters * InParameters,int32 InPermutationId,const FShaderCompilerOutput & CompilerOutput,uint64 InOCIOShaderMapHash,const FString & InDebugDescription)
```

AST · строки 63–73

```
71 Инициализирует — : FShaderCompiledShaderInitializerType(InType, InParameters, InPermutationId, CompilerOutput, InOCIOShaderMapHash, nullptr, nullptr) , DebugDescription(InDebugDescription)
73 Пустое тело функции.
```

<a id="sym-130141"></a>

## FOpenColorIOShaderType::FOpenColorIOShaderType

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 76 · function

```
FOpenColorIOShaderType::FOpenColorIOShaderType(FTypeLayoutDesc & InTypeLayout,const TCHAR * InName,const TCHAR * InSourceFilename,const TCHAR * InFunctionName,uint32 InFrequency,int32 InTotalPermutationCount,int32 InTotalSpecializationCount,ConstructSerializedType InConstructSerializedRef,ConstructCompiledType InConstructCompiledRef,ShouldCompilePermutationType InShouldCompilePermutationRef,ShouldPrecachePermutationType InShouldPrecachePermutationRef,GetUnspecializedIdType InGetUnspecializedIdRef,GetSpecializationValuesType InGetSpecializationValuesRef,GetRayTracingPayloadTypeType InGetRayTracingPayloadTypeRef,GetShaderBindingLayoutType InGetShaderBindingLayoutTypeRef,ModifyCompilationEnvironmentType InModifyCompilationEnvironmentRef,ValidateCompiledResultType InValidateCompiledResultRef,GetOverrideJobPriorityType InGetOverrideJobPriorityRef,uint32 InTypeSize,const FShaderParametersMetadata * InRootParametersMetadata=nullptr,GetPermutationIdStringType InGetPermutationIdStringRef=nullptr)
```

AST · строки 76–126

```
102 Инициализирует — : FShaderType(EShaderTypeForDynamicCast::OCIO, InTypeLayout, InName, InSourceFilename, InFunctionName, SF_Pixel, InTotalPermutationCount, InTotalSpecializationCount, InConstructSerializedRef, InConstructCompiledRef, InShouldCompilePermutationRef, InShouldPrecachePermutationRef, InGetUnspecializedIdRef, InGetSpecializationValuesRef, InGetRayTracingPayloadTypeRef, InGetShaderBindingLayoutTypeRef, #if WITH_EDITOR InModifyCompilationEnvironmentRef, InValidateCompiledResultRef, InGetOverrideJobPriorityRef, #endif // WITH_EDITOR InTypeSize, InRootParametersMetadata #if WITH_EDITOR , InGetPermutationIdStringRef #endif // WITH_EDITOR )
125 Вызывает check(InTotalPermutationCount == 1)
```

<a id="sym-130142"></a>

## FOpenColorIOShaderType::BeginCompileShader

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 133 · prototype

```
void FOpenColorIOShaderType::BeginCompileShader(uint32 ShaderMapId,const FOpenColorIOTransformResource * InColorTransform,FSharedShaderCompilerEnvironment * CompilationEnvironment,EShaderPlatform Platform,TArray<TRefCountPtr<class FShaderCommonCompileJob>> & NewJobs,FShaderTarget Target)
```

Комментарий исходника

```
Enqueues a compilation for a new shader of this type.
@param InColorTransform - The ColorTransform to link the shader with.
```

<a id="sym-130143"></a>

## FOpenColorIOShaderType::FinishCompileShader

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 149 · prototype

```
FShader * FOpenColorIOShaderType::FinishCompileShader(uint64 InOCIOShaderMapHash,const FShaderCompileJob & CurrentJob,const FString & InDebugDescription) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129920)

Комментарий исходника

```
Either creates a new instance of this type or returns an equivalent existing shader.
@param InOCIOShaderMapHash - The hash value of the shadermap which will reference this shader
@param CurrentJob - Compile job that was enqueued by BeginCompileShader.
@param InDebugDescription - Description of the shader job (type, permutation ID, etc.)
@return The constructed FShader instance for the completed job
```

<a id="sym-130144"></a>

## FOpenColorIOShaderType::ShouldCache

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 162 · function

```
bool FOpenColorIOShaderType::ShouldCache(EShaderPlatform InPlatform,const FOpenColorIOTransformResource * InColorTransform) const
```

AST · строки 162–165

```
164 Возвращает ShouldCompilePermutation(FOpenColorIOShaderPermutationParameters(GetFName(), InPlatform, InColorTransform))
```

<a id="sym-130145"></a>

## FOpenColorIOShaderType::SetupCompileEnvironment

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShaderType.h, строка 174 · prototype

```
void FOpenColorIOShaderType::SetupCompileEnvironment(EShaderPlatform InPlatform,const FOpenColorIOTransformResource * InColorTransform,FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129921)

Комментарий исходника

```
Sets up the environment used to compile an instance of this shader type.
@param InPlatform - Platform to compile for.
@param OutEnvironment - The shader compile environment that the function modifies.
```

<a id="sym-130146"></a>

## FOpenColorIOCompilationOutput::DECLARE_TYPE_LAYOUT

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 38 · prototype

```
FOpenColorIOCompilationOutput::DECLARE_TYPE_LAYOUT(FOpenColorIOCompilationOutput,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-130147"></a>

## FOpenColorIOCompilationOutput::FOpenColorIOCompilationOutput

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 40 · function

```
FOpenColorIOCompilationOutput::FOpenColorIOCompilationOutput()
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-130148"></a>

## FOpenColorIOShaderMapId::DECLARE_TYPE_LAYOUT

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 47 · prototype

```
FOpenColorIOShaderMapId::DECLARE_TYPE_LAYOUT(FOpenColorIOShaderMapId,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-130149"></a>

## FOpenColorIOShaderMapId::LAYOUT_FIELD

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 50 · prototype

```
FOpenColorIOShaderMapId::LAYOUT_FIELD(ERHIFeatureLevel::Type,FeatureLevel)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Feature level that the shader map is going to be compiled for.
```

<a id="sym-130150"></a>

## FOpenColorIOShaderMapId::LAYOUT_FIELD

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 55 · prototype

```
FOpenColorIOShaderMapId::LAYOUT_FIELD(FMemoryImageString,ShaderCodeAndConfigHash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The hash computed from the shader code has and config hash.
```

<a id="sym-130151"></a>

## FOpenColorIOShaderMapId::LAYOUT_FIELD

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 58 · prototype

```
FOpenColorIOShaderMapId::LAYOUT_FIELD(TMemoryImageArray<FShaderTypeDependency>,ShaderTypeDependencies)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Shader types of shaders that are inlined in this shader map in the DDC.
```

<a id="sym-130152"></a>

## FOpenColorIOShaderMapId::LAYOUT_FIELD

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 63 · prototype

```
FOpenColorIOShaderMapId::LAYOUT_FIELD(FPlatformTypeLayoutParameters,LayoutParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Type layout parameters of the memory image
```

<a id="sym-130153"></a>

## FOpenColorIOShaderMapId::FOpenColorIOShaderMapId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 66 · function

```
FOpenColorIOShaderMapId::FOpenColorIOShaderMapId()
```

AST · строки 66–68

```
67 Инициализирует — : FeatureLevel(ERHIFeatureLevel::SM5)
68 Пустое тело функции.
```

<a id="sym-130154"></a>

## FOpenColorIOShaderMapId::~FOpenColorIOShaderMapId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 70 · prototype

```
FOpenColorIOShaderMapId::~FOpenColorIOShaderMapId()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-130155"></a>

## FOpenColorIOShaderMapId::SetShaderDependencies

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 73 · prototype

```
void FOpenColorIOShaderMapId::SetShaderDependencies(const TArray<FShaderType * > & InShaderTypes,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0130.md#sym-129971)

<a id="sym-130156"></a>

## GetTypeHash

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 78 · function

```
uint32 GetTypeHash(const FOpenColorIOShaderMapId & Ref)
```

Возвращает результат GetTypeHash с аргументами Ref.ShaderCodeAndConfigHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GetTypeHash(Ref.ShaderCodeAndConfigHash)
```

<a id="sym-130157"></a>

## FOpenColorIOShaderMapId::GetSizeBytes

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 83 · function

```
SIZE_T FOpenColorIOShaderMapId::GetSizeBytes() const
```

AST · строки 83–86

```
85 Возвращает sizeof(*this) + ShaderTypeDependencies.GetAllocatedSize()
```

<a id="sym-130158"></a>

## FOpenColorIOShaderMapId::GetOpenColorIOHash

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 89 · prototype

```
uint64 FOpenColorIOShaderMapId::GetOpenColorIOHash() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129916)

Комментарий исходника

```
Hashes the color transform-specific part of this shader map Id.
```

<a id="sym-130159"></a>

## FOpenColorIOShaderMapId::operator ==

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 97 · prototype

```
bool FOpenColorIOShaderMapId::operator ==(const FOpenColorIOShaderMapId & InReferenceSet) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129917)

Комментарий исходника

```
Tests this set against another for equality, disregarding override settings.

@param InReferenceSet	The set to compare against
@return					true if the sets are equal
```

<a id="sym-130160"></a>

## FOpenColorIOShaderMapId::operator !=

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 99 · function

```
bool FOpenColorIOShaderMapId::operator !=(const FOpenColorIOShaderMapId & InReferenceSet) const
```

AST · строки 99–102

```
101 Возвращает !(*this == InReferenceSet)
```

<a id="sym-130161"></a>

## FOpenColorIOShaderMapId::AppendKeyString

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 106 · prototype

```
void FOpenColorIOShaderMapId::AppendKeyString(FString & OutKeyString) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129918)

Комментарий исходника

```
Appends string representations of this Id to a key string.
```

<a id="sym-130162"></a>

## FOpenColorIOShaderMapId::ContainsShaderType

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 110 · prototype

```
bool FOpenColorIOShaderMapId::ContainsShaderType(const FShaderType * ShaderType) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129972)

Комментарий исходника

```
Returns true if the requested shader type is a dependency of this shader map Id.
```

<a id="sym-130163"></a>

## FOpenColorIOShaderMapContent::DECLARE_TYPE_LAYOUT

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 117 · prototype

```
FOpenColorIOShaderMapContent::DECLARE_TYPE_LAYOUT(FOpenColorIOShaderMapContent,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-130164"></a>

## FOpenColorIOShaderMapContent::FOpenColorIOShaderMapContent

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 119 · function

```
FOpenColorIOShaderMapContent::FOpenColorIOShaderMapContent(EShaderPlatform InPlatform)
```

AST · строки 119–119

```
119 Инициализирует — : Super(InPlatform)
119 Пустое тело функции.
```

<a id="sym-130165"></a>

## FOpenColorIOShaderMapContent::LAYOUT_FIELD

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 122 · prototype

```
FOpenColorIOShaderMapContent::LAYOUT_FIELD(FMemoryImageString,FriendlyName)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The ColorTransform's user friendly name, typically the source and destination color spaces.
```

<a id="sym-130166"></a>

## FOpenColorIOShaderMapContent::LAYOUT_FIELD

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 125 · prototype

```
FOpenColorIOShaderMapContent::LAYOUT_FIELD(FOpenColorIOShaderMapId,ShaderMapId)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The static parameter set that this shader map was compiled with
```

<a id="sym-130167"></a>

## FOpenColorIOShaderMapContent::LAYOUT_FIELD

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 128 · prototype

```
FOpenColorIOShaderMapContent::LAYOUT_FIELD(FOpenColorIOCompilationOutput,OpenColorIOCompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Shader compilation output
```

<a id="sym-130168"></a>

## FOpenColorIOShaderMap::FindId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 146 · prototype

```
FOpenColorIOShaderMap * FOpenColorIOShaderMap::FindId(const FOpenColorIOShaderMapId & InShaderMapId,EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-0130.md#sym-129922)

Комментарий исходника

```
Finds the shader map for a color transform.
@param InShaderMapId - Id to find
@param Platform - The platform to lookup for
@return nullptr if no cached shader map was found.
```

<a id="sym-130169"></a>

## FOpenColorIOShaderMap::GetShader

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 149 · function

```
TShaderRef<ShaderType> FOpenColorIOShaderMap::GetShader() const
```

AST · строки 149–149

```
149 Возвращает TShaderRef<ShaderType>(GetContent()->GetShader<ShaderType>(), *this)
```

<a id="sym-130170"></a>

## FOpenColorIOShaderMap::GetShader

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 150 · function

```
TShaderRef<FShader> FOpenColorIOShaderMap::GetShader(FShaderType * ShaderType) const
```

AST · строки 150–150

```
150 Возвращает TShaderRef<FShader>(GetContent()->GetShader(ShaderType), *this)
```

<a id="sym-130171"></a>

## FOpenColorIOShaderMap::LoadFromDerivedDataCache

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 157 · prototype

```
void FOpenColorIOShaderMap::LoadFromDerivedDataCache(const FOpenColorIOTransformResource * InColorTransform,const FOpenColorIOShaderMapId & InShaderMapId,EShaderPlatform InPlatform,TRefCountPtr<FOpenColorIOShaderMap> & InOutShaderMap)
```

[Разбор связанной реализации](symbols-0130.md#sym-129925)

Комментарий исходника

```
Attempts to load the shader map for the given color transform from the Derived Data Cache.
If InOutShaderMap is valid, attempts to load the individual missing shaders instead.
```

<a id="sym-130172"></a>

## FOpenColorIOShaderMap::FOpenColorIOShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 160 · prototype

```
FOpenColorIOShaderMap::FOpenColorIOShaderMap()
```

[Разбор связанной реализации](symbols-0130.md#sym-129940)

<a id="sym-130173"></a>

## FOpenColorIOShaderMap::~FOpenColorIOShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 163 · prototype

```
FOpenColorIOShaderMap::~FOpenColorIOShaderMap()
```

[Разбор связанной реализации](symbols-0130.md#sym-129941)

Комментарий исходника

```
Destructor.
```

<a id="sym-130174"></a>

## FOpenColorIOShaderMap::Compile

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 172 · prototype

```
void FOpenColorIOShaderMap::Compile(FOpenColorIOTransformResource * InColorTransform,const FOpenColorIOShaderMapId & InShaderMapId,TRefCountPtr<FSharedShaderCompilerEnvironment> InCompilationEnvironment,const FOpenColorIOCompilationOutput & InOpenColorIOCompilationOutput,EShaderPlatform InPlatform,bool bSynchronousCompile,bool bApplyCompletedShaderMapForRendering)
```

[Разбор связанной реализации](symbols-0130.md#sym-129928)

Комментарий исходника

```
Compiles the shaders for a color transform and caches them in this shader map.
@param InColorTransform - The color transform to compile shaders for.
@param InShaderMapId - the set of static parameters to compile for
@param InPlatform - The platform to compile to
```

<a id="sym-130175"></a>

## FOpenColorIOShaderMap::ProcessCompilationResults

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 183 · prototype

```
bool FOpenColorIOShaderMap::ProcessCompilationResults(const TArray<TRefCountPtr<class FShaderCommonCompileJob>> & InCompilationResults,int32 & InOutResultIndex,float & InOutTimeBudget)
```

Комментарий исходника

```
Sorts the incoming compiled jobs into the appropriate OCIO shader maps, and finalizes this shader map so that it can be used for rendering.
```

<a id="sym-130176"></a>

## FOpenColorIOShaderMap::IsComplete

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 191 · prototype

```
bool FOpenColorIOShaderMap::IsComplete(const FOpenColorIOTransformResource * InColorTransform,bool bSilent)
```

[Разбор связанной реализации](symbols-0130.md#sym-129933)

Комментарий исходника

```
Checks whether the shader map is missing any shader types necessary for the given color transform.
@param InColorTransform - The OpenColorIO ColorTransform which is checked.
@return True if the shader map has all of the shader types necessary.
```

<a id="sym-130177"></a>

## FOpenColorIOShaderMap::TryToAddToExistingCompilationTask

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 200 · prototype

```
bool FOpenColorIOShaderMap::TryToAddToExistingCompilationTask(FOpenColorIOTransformResource * InColorTransform)
```

[Разбор связанной реализации](symbols-0130.md#sym-129931)

Комментарий исходника

```
Checks to see if the shader map is already being compiled for another color transform, and if so
adds the specified color transform to the list to be applied to once the compile finishes.
@param InColorTransform - The OpenColorIO ColorTransform we also wish to apply the compiled shader map to.
@return True if the shader map was being compiled and we added ColorTransform to the list to be applied.
```

<a id="sym-130178"></a>

## FOpenColorIOShaderMap::GetShaderList

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 204 · prototype

```
void FOpenColorIOShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129934)

Комментарий исходника

```
Builds a list of the shaders in a shader map.
```

<a id="sym-130179"></a>

## FOpenColorIOShaderMap::GetShaderList

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 205 · prototype

```
void FOpenColorIOShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129935)

<a id="sym-130180"></a>

## FOpenColorIOShaderMap::GetShaderPipelineList

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 206 · prototype

```
void FOpenColorIOShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129936)

<a id="sym-130181"></a>

## FOpenColorIOShaderMap::Register

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 209 · prototype

```
void FOpenColorIOShaderMap::Register(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0130.md#sym-129937)

Комментарий исходника

```
Registers a OpenColorIO shader map in the global map so it can be used by OpenColorIO ColorTransform.
```

<a id="sym-130182"></a>

## FOpenColorIOShaderMap::AddRef

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 211 · prototype

```
void FOpenColorIOShaderMap::AddRef()
```

[Разбор связанной реализации](symbols-0130.md#sym-129938)

Комментарий исходника

```
Reference counting.
```

<a id="sym-130183"></a>

## FOpenColorIOShaderMap::Release

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 212 · prototype

```
void FOpenColorIOShaderMap::Release()
```

[Разбор связанной реализации](symbols-0130.md#sym-129939)

<a id="sym-130184"></a>

## FOpenColorIOShaderMap::RemovePendingColorTransform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 216 · prototype

```
void FOpenColorIOShaderMap::RemovePendingColorTransform(FOpenColorIOTransformResource * InColorTransform)
```

[Разбор связанной реализации](symbols-0130.md#sym-129943)

Комментарий исходника

```
Removes a ColorTransform from OpenColorIOShaderMapsBeingCompiled.
```

<a id="sym-130185"></a>

## FOpenColorIOShaderMap::Serialize

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 220 · prototype

```
bool FOpenColorIOShaderMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0130.md#sym-129942)

Комментарий исходника

```
Serializes the shader map.
```

<a id="sym-130186"></a>

## FOpenColorIOShaderMap::SaveToDerivedDataCache

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 224 · prototype

```
void FOpenColorIOShaderMap::SaveToDerivedDataCache()
```

[Разбор связанной реализации](symbols-0130.md#sym-129927)

Комментарий исходника

```
Saves this shader map to the derived data cache.
```

<a id="sym-130187"></a>

## FOpenColorIOShaderMap::GetShaderMapId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 228 · function

```
const FOpenColorIOShaderMapId & FOpenColorIOShaderMap::GetShaderMapId() const
```

Границы Ctags · строки 228–228

```
228 Возвращает GetContent()->ShaderMapId
```

<a id="sym-130188"></a>

## FOpenColorIOShaderMap::GetShaderPlatform

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 229 · function

```
EShaderPlatform FOpenColorIOShaderMap::GetShaderPlatform() const
```

AST · строки 229–229

```
229 Возвращает GetContent()->GetShaderPlatform()
```

<a id="sym-130189"></a>

## FOpenColorIOShaderMap::GetFriendlyName

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 230 · function

```
const FMemoryImageString & FOpenColorIOShaderMap::GetFriendlyName() const
```

Границы Ctags · строки 230–230

```
230 Возвращает GetContent()->FriendlyName
```

<a id="sym-130190"></a>

## FOpenColorIOShaderMap::GetCompilingId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 231 · function

```
uint32 FOpenColorIOShaderMap::GetCompilingId() const
```

AST · строки 231–231

```
231 Возвращает CompilingId
```

<a id="sym-130191"></a>

## FOpenColorIOShaderMap::IsCompilationFinalized

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 232 · function

```
bool FOpenColorIOShaderMap::IsCompilationFinalized() const
```

AST · строки 232–232

```
232 Возвращает bCompilationFinalized
```

<a id="sym-130192"></a>

## FOpenColorIOShaderMap::CompiledSuccessfully

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 233 · function

```
bool FOpenColorIOShaderMap::CompiledSuccessfully() const
```

AST · строки 233–233

```
233 Возвращает bCompiledSuccessfully
```

<a id="sym-130193"></a>

## FOpenColorIOShaderMap::IsValid

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 235 · function

```
bool FOpenColorIOShaderMap::IsValid() const
```

AST · строки 235–238

```
237 Возвращает bCompilationFinalized && bCompiledSuccessfully && !bDeletedThroughDeferredCleanup
```

<a id="sym-130194"></a>

## FOpenColorIOShaderMap::GetNumRefs

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 240 · function

```
int32 FOpenColorIOShaderMap::GetNumRefs() const
```

AST · строки 240–240

```
240 Возвращает NumRefs
```

<a id="sym-130195"></a>

## FOpenColorIOShaderMap::GetCompilingId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 241 · function

```
uint32 FOpenColorIOShaderMap::GetCompilingId()
```

AST · строки 241–241

```
241 Возвращает CompilingId
```

<a id="sym-130196"></a>

## FOpenColorIOShaderMap::GetInFlightShaderMaps

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 244 · function

```
TMap<TRefCountPtr<FOpenColorIOShaderMap>,TArray<FOpenColorIOTransformResource * >> & FOpenColorIOShaderMap::GetInFlightShaderMaps()
```

Границы Ctags · строки 244–244

```
244 Возвращает OpenColorIOShaderMapsBeingCompiled
```

<a id="sym-130197"></a>

## FOpenColorIOShaderMap::SetCompiledSuccessfully

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 246 · function

```
void FOpenColorIOShaderMap::SetCompiledSuccessfully(bool bSuccess)
```

Выполняет присваивание bCompiledSuccessfully из bSuccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–246

```
246 Записывает в bCompiledSuccessfully значение bSuccess
```

<a id="sym-130198"></a>

## FOpenColorIOShaderMap::ProcessCompilationResultsForSingleJob

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 296 · prototype

```
FShader * FOpenColorIOShaderMap::ProcessCompilationResultsForSingleJob(const TRefCountPtr<class FShaderCommonCompileJob> & SingleJob,uint64 InShaderMapHash)
```

[Разбор связанной реализации](symbols-0130.md#sym-129929)

<a id="sym-130199"></a>

## FOpenColorIOShaderMap::IsOpenColorIOShaderComplete

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 299 · prototype

```
bool FOpenColorIOShaderMap::IsOpenColorIOShaderComplete(const FOpenColorIOTransformResource * InColorTransform,const FOpenColorIOShaderType * InShaderType,bool bSilent)
```

[Разбор связанной реализации](symbols-0130.md#sym-129932)

<a id="sym-130200"></a>

## FOpenColorIOTransformResource::FOpenColorIOTransformResource

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 315 · prototype

```
FOpenColorIOTransformResource::FOpenColorIOTransformResource()
```

[Разбор связанной реализации](symbols-0130.md#sym-129947)

Комментарий исходника

```
Minimal initialization constructor.
```

<a id="sym-130201"></a>

## FOpenColorIOTransformResource::~FOpenColorIOTransformResource

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 320 · prototype

```
FOpenColorIOTransformResource::~FOpenColorIOTransformResource()
```

[Разбор связанной реализации](symbols-0130.md#sym-129948)

Комментарий исходника

```
Destructor
```

<a id="sym-130202"></a>

## FOpenColorIOTransformResource::CacheShaders

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 326 · prototype

```
bool FOpenColorIOTransformResource::CacheShaders(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

[Разбор связанной реализации](symbols-0130.md#sym-129964)

Комментарий исходника

```
Caches the shaders for this color transform with no static parameters on the given platform.
This is used by UOpenColorIOColorTransform
```

<a id="sym-130203"></a>

## FOpenColorIOTransformResource::CacheShaders

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 327 · prototype

```
bool FOpenColorIOTransformResource::CacheShaders(const FOpenColorIOShaderMapId & InShaderMapId,EShaderPlatform InPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

[Разбор связанной реализации](symbols-0130.md#sym-129965)

<a id="sym-130204"></a>

## FOpenColorIOTransformResource::GetShaderParamMetadata

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 330 · prototype

```
TSharedPtr<const FShaderParametersMetadata,ESPMode::ThreadSafe> FOpenColorIOTransformResource::GetShaderParamMetadata() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129967)

Комментарий исходника

```
Returns the shader parameter metadata for the generated shader (built-in FOpenColorIOPixelShaderParameters, followed by dynamic textures & samplers).
```

<a id="sym-130205"></a>

## FOpenColorIOTransformResource::ShouldCache

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 341 · prototype

```
bool FOpenColorIOTransformResource::ShouldCache(EShaderPlatform InPlatform,const FShaderType * InShaderType) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129950)

Комментарий исходника

```
Should the shader for this color transform with the given platform, shader type and vertex
factory type combination be compiled

@param InPlatform		The platform currently being compiled for
@param InShaderType		Which shader is being compiled

@return true if the shader should be compiled
```

<a id="sym-130206"></a>

## FOpenColorIOTransformResource::SerializeShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 343 · prototype

```
void FOpenColorIOTransformResource::SerializeShaderMap(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0130.md#sym-129960)

<a id="sym-130207"></a>

## FOpenColorIOTransformResource::ReleaseShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 346 · prototype

```
void FOpenColorIOTransformResource::ReleaseShaderMap()
```

[Разбор связанной реализации](symbols-0130.md#sym-129957)

Комментарий исходника

```
Releases this color transform's shader map.  Must only be called on ColorTransforms not exposed to the rendering thread!
```

<a id="sym-130208"></a>

## FOpenColorIOTransformResource::DiscardShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 349 · prototype

```
void FOpenColorIOTransformResource::DiscardShaderMap()
```

[Разбор связанной реализации](symbols-0130.md#sym-129959)

Комментарий исходника

```
Discards loaded shader maps if the application can't render
```

<a id="sym-130209"></a>

## FOpenColorIOTransformResource::GetDependentShaderTypes

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 351 · prototype

```
void FOpenColorIOTransformResource::GetDependentShaderTypes(EShaderPlatform InPlatform,TArray<FShaderType * > & OutShaderTypes) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129955)

<a id="sym-130210"></a>

## FOpenColorIOTransformResource::GetShaderMapId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 352 · prototype

```
void FOpenColorIOTransformResource::GetShaderMapId(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,FOpenColorIOShaderMapId & OutId) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129956)

<a id="sym-130211"></a>

## FOpenColorIOTransformResource::Invalidate

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 354 · prototype

```
void FOpenColorIOTransformResource::Invalidate()
```

[Разбор связанной реализации](symbols-0130.md#sym-129953)

<a id="sym-130212"></a>

## FOpenColorIOTransformResource::IsPersistent

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 359 · function

```
bool FOpenColorIOTransformResource::IsPersistent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 359–359

```
359 Возвращает true
```

<a id="sym-130213"></a>

## FOpenColorIOTransformResource::CancelCompilation

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 365 · prototype

```
void FOpenColorIOTransformResource::CancelCompilation()
```

[Разбор связанной реализации](symbols-0130.md#sym-129951)

Комментарий исходника

```
Cancels all outstanding compilation jobs
```

<a id="sym-130214"></a>

## FOpenColorIOTransformResource::FinishCompilation

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 370 · prototype

```
void FOpenColorIOTransformResource::FinishCompilation()
```

[Разбор связанной реализации](symbols-0130.md#sym-129968)

Комментарий исходника

```
Blocks until compilation has completed. Returns immediately if a compilation is not outstanding.
```

<a id="sym-130215"></a>

## FOpenColorIOTransformResource::IsCompilationFinished

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 378 · prototype

```
bool FOpenColorIOTransformResource::IsCompilationFinished() const
```

[Разбор связанной реализации](symbols-0130.md#sym-129963)

Комментарий исходника

```
Checks if the compilation for this shader is finished

@return returns true if compilation is complete false otherwise
```

<a id="sym-130216"></a>

## FOpenColorIOTransformResource::GetCompileErrors

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 381 · function

```
const TArray<FString> & FOpenColorIOTransformResource::GetCompileErrors() const
```

Границы Ctags · строки 381–381

```
381 Возвращает CompileErrors
```

<a id="sym-130217"></a>

## FOpenColorIOTransformResource::SetCompileErrors

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 382 · function

```
void FOpenColorIOTransformResource::SetCompileErrors(const TArray<FString> & InCompileErrors)
```

Выполняет присваивание CompileErrors из InCompileErrors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 382–382

```
382 Записывает в CompileErrors значение InCompileErrors
```

<a id="sym-130218"></a>

## FOpenColorIOTransformResource::GetFeatureLevel

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 384 · function

```
ERHIFeatureLevel::Type FOpenColorIOTransformResource::GetFeatureLevel() const
```

AST · строки 384–384

```
384 Возвращает FeatureLevel
```

<a id="sym-130219"></a>

## FOpenColorIOTransformResource::GetGameThreadShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 386 · function

```
FOpenColorIOShaderMap * FOpenColorIOTransformResource::GetGameThreadShaderMap() const
```

AST · строки 386–390

```
388 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
389 Возвращает GameThreadShaderMap
```

<a id="sym-130220"></a>

## FOpenColorIOTransformResource::GetOwnerFName

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 393 · function

```
FName FOpenColorIOTransformResource::GetOwnerFName() const
```

AST · строки 393–396

```
395 Возвращает AssetPath
```

<a id="sym-130221"></a>

## FOpenColorIOTransformResource::SetGameThreadShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 399 · function

```
void FOpenColorIOTransformResource::SetGameThreadShaderMap(FOpenColorIOShaderMap * InShaderMap)
```

AST · строки 399–407

```
401 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
402 Записывает в GameThreadShaderMap значение InShaderMap
403 Если (LIKELY(GameThreadShaderMap))
405   Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
```

<a id="sym-130222"></a>

## FOpenColorIOTransformResource::SetRenderingThreadShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 410 · prototype

```
void FOpenColorIOTransformResource::SetRenderingThreadShaderMap(FOpenColorIOShaderMap * InShaderMap)
```

[Разбор связанной реализации](symbols-0130.md#sym-129962)

Комментарий исходника

```
Note: SetGameThreadShaderMap must also be called with the same value, but from the game thread.
```

<a id="sym-130223"></a>

## FOpenColorIOTransformResource::AddCompileId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 413 · function

```
void FOpenColorIOTransformResource::AddCompileId(uint32 InIdentifier)
```

Передаёт управление OutstandingCompileShaderMapIds.Add с аргументами InIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает OutstandingCompileShaderMapIds.Add(InIdentifier)
```

<a id="sym-130224"></a>

## FOpenColorIOTransformResource::SetInlineShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 419 · function

```
void FOpenColorIOTransformResource::SetInlineShaderMap(FOpenColorIOShaderMap * InShaderMap)
```

AST · строки 419–430

```
421 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
422 Записывает в GameThreadShaderMap значение InShaderMap
423 Если (LIKELY(GameThreadShaderMap))
425   Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
427 Записывает в bContainsInlineShaders значение true
428 Записывает в bLoadedCookedShaderMapId значение true
429 Записывает в CookedShaderMapId значение InShaderMap->GetShaderMapId()
```

<a id="sym-130225"></a>

## FOpenColorIOTransformResource::RemoveOutstandingCompileId

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 433 · prototype

```
void FOpenColorIOTransformResource::RemoveOutstandingCompileId(const int32 InOldOutstandingCompileShaderMapId)
```

[Разбор связанной реализации](symbols-0130.md#sym-129952)

<a id="sym-130226"></a>

## FOpenColorIOTransformResource::GetColorTransformHLSLSource

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 441 · function

```
bool FOpenColorIOTransformResource::GetColorTransformHLSLSource(FString & OutSource)
```

AST · строки 441–445

```
443 Записывает в OutSource значение ShaderCode
444 Возвращает true
```

<a id="sym-130227"></a>

## FOpenColorIOTransformResource::GetFriendlyName

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 447 · function

```
const FString & FOpenColorIOTransformResource::GetFriendlyName() const
```

Границы Ctags · строки 447–447

```
447 Возвращает FriendlyName
```

<a id="sym-130228"></a>

## FOpenColorIOTransformResource::SetupResource

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 450 · prototype

```
void FOpenColorIOTransformResource::SetupResource(ERHIFeatureLevel::Type InFeatureLevel,const FString & InShaderCodeHash,const FString & InShadercode,const FString & InRawConfigHash,const FString & InFriendlyName,const FName & InAssetPath,FShaderParametersMetadata * InShaderParameterMetadata)
```

[Разбор связанной реализации](symbols-0130.md#sym-129961)

Комментарий исходника

```
Note: Takes ownership of the shader parameter metadata.
```

<a id="sym-130229"></a>

## FOpenColorIOTransformResource::SetCompileErrors

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 460 · function

```
void FOpenColorIOTransformResource::SetCompileErrors(TArray<FString> & InErrors)
```

Выполняет присваивание CompileErrors из InErrors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–463

```
462 Записывает в CompileErrors значение InErrors
```

<a id="sym-130230"></a>

## FOpenColorIOTransformResource::GetShader

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 468 · function

```
TShaderRef<ShaderType> FOpenColorIOTransformResource::GetShader() const
```

AST · строки 468–476

```
470 Вызывает check(!GIsThreadedRendering || !IsInGameThread())
471 Если (!GIsEditor || RenderingThreadShaderMap)
473   Возвращает RenderingThreadShaderMap->GetShader<ShaderType>()
475 Возвращает TShaderRef<ShaderType>()
```

<a id="sym-130231"></a>

## FOpenColorIOTransformResource::GetShaderGameThread

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 480 · function

```
TShaderRef<ShaderType> FOpenColorIOTransformResource::GetShaderGameThread() const
```

AST · строки 480–488

```
482 Если (GameThreadShaderMap)
484   Возвращает GameThreadShaderMap->GetShader<ShaderType>()
487 Возвращает TShaderRef<ShaderType>()
```

<a id="sym-130232"></a>

## FOpenColorIOTransformResource::IsSame

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 491 · prototype

```
bool FOpenColorIOTransformResource::IsSame(const FOpenColorIOShaderMapId & InId) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129954)

<a id="sym-130233"></a>

## FOpenColorIOTransformResource::GetShaderMapIDsWithUnfinishedCompilation

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 498 · prototype

```
void FOpenColorIOTransformResource::GetShaderMapIDsWithUnfinishedCompilation(TArray<int32> & OutShaderMapIds)
```

[Разбор связанной реализации](symbols-0130.md#sym-129969)

Комментарий исходника

```
Fills the passed array with IDs of shader maps unfinished compilation jobs.
```

<a id="sym-130234"></a>

## FOpenColorIOTransformResource::SetFeatureLevel

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 501 · function

```
void FOpenColorIOTransformResource::SetFeatureLevel(ERHIFeatureLevel::Type InFeatureLevel)
```

Выполняет присваивание FeatureLevel из InFeatureLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 501–504

```
503 Записывает в FeatureLevel значение InFeatureLevel
```

<a id="sym-130235"></a>

## FOpenColorIOTransformResource::BeginCompileShaderMap

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 559 · prototype

```
bool FOpenColorIOTransformResource::BeginCompileShaderMap(const FOpenColorIOShaderMapId & InShaderMapId,EShaderPlatform InPlatform,TRefCountPtr<class FOpenColorIOShaderMap> & OutShaderMap,bool bApplyCompletedShaderMapForRendering,bool bSynchronous=false)
```

[Разбор связанной реализации](symbols-0130.md#sym-129970)

Комментарий исходника

```
Compiles this color transform for InPlatform, storing the result in OutShaderMap if the compile was synchronous
```

<a id="sym-130236"></a>

## FOpenColorIOTransformResource::SetupShaderCompilationEnvironment

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/Public/OpenColorIOShared.h, строка 567 · prototype

```
void FOpenColorIOTransformResource::SetupShaderCompilationEnvironment(EShaderPlatform InPlatform,FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0130.md#sym-129949)

Комментарий исходника

```
Populates OutEnvironment with defines needed to compile shaders for this color transform.
```

<a id="sym-130237"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetDescription

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.cpp, строка 15 · function

```
FText UAssetDefinition_OpenColorIOConfiguration::GetAssetDescription(const struct FAssetData & AssetData) const
```

AST · строки 15–18

```
17 Возвращает FText::FromString(AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UOpenColorIOConfiguration, ConfigurationFile)))
```

<a id="sym-130238"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetClass

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_OpenColorIOConfiguration::GetAssetClass() const
```

Возвращает результат UOpenColorIOConfiguration::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UOpenColorIOConfiguration::StaticClass()
```

<a id="sym-130239"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetCategories

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.cpp, строка 27 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_OpenColorIOConfiguration::GetAssetCategories() const
```

AST · строки 27–31

```
29 Объявляет — static const auto Categories = { FAssetCategoryPath(LOCTEXT("OpenColorIOConfiguration_AssetCategory", "Virtual Production")) };
30 Возвращает Categories
```

<a id="sym-130240"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetDisplayName

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.cpp, строка 33 · function

```
FText UAssetDefinition_OpenColorIOConfiguration::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_OpenColorIOConfiguration", "OpenColorIO Configuration". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("AssetTypeActions_OpenColorIOConfiguration", "OpenColorIO Configuration")
```

<a id="sym-130241"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetColor

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.cpp, строка 38 · function

```
FLinearColor UAssetDefinition_OpenColorIOConfiguration::GetAssetColor() const
```

AST · строки 38–41

```
40 Возвращает FLinearColor::White
```

<a id="sym-130242"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetCategories

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.h, строка 16 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_OpenColorIOConfiguration::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130239)

Комментарий исходника

```
Begin UAssetDefinition interface
```

<a id="sym-130243"></a>

## UAssetDefinition_OpenColorIOConfiguration::CanImport

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.h, строка 17 · function

```
bool UAssetDefinition_OpenColorIOConfiguration::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-130244"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetDisplayName

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.h, строка 19 · prototype

```
FText UAssetDefinition_OpenColorIOConfiguration::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130240)

<a id="sym-130245"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetDescription

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.h, строка 20 · prototype

```
FText UAssetDefinition_OpenColorIOConfiguration::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130237)

<a id="sym-130246"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetClass

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.h, строка 21 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_OpenColorIOConfiguration::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130238)

<a id="sym-130247"></a>

## UAssetDefinition_OpenColorIOConfiguration::GetAssetColor

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/AssetDefinition_OpenColorIOConfiguration.h, строка 22 · prototype

```
FLinearColor UAssetDefinition_OpenColorIOConfiguration::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130241)

<a id="sym-130248"></a>

## UOpenColorIOConfigurationFactory::UOpenColorIOConfigurationFactory

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactory.cpp, строка 18 · function

```
UOpenColorIOConfigurationFactory::UOpenColorIOConfigurationFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–24

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в SupportedClass значение UOpenColorIOConfiguration::StaticClass()
22 Записывает в bEditorImport значение true
23 Вызывает Formats.Add(TEXT("ocio;OpenColorIO Config File"))
```

<a id="sym-130249"></a>

## UOpenColorIOConfigurationFactory::FactoryCreateFile

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactory.cpp, строка 30 · function

```
UObject * UOpenColorIOConfigurationFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Params,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 30–50

```
32 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, TEXT("ocio"))
33 Объявляет — UOpenColorIOConfiguration* Asset = NewObject<UOpenColorIOConfiguration>(InParent, InClass, InName, Flags);
35 Если (Asset)
37   Объявляет — FString ConfigFilename = CurrentFilename;
38   Вызывает FPaths::MakePathRelativeTo(ConfigFilename, *FPaths::ProjectDir())
40   Вызывает Asset->SetConfigurationFile(FFilePath{ ConfigFilename })
42   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Asset)
44 Иначе
46   Записывает в bOutOperationCanceled значение true
49 Возвращает Asset
```

<a id="sym-130250"></a>

## UOpenColorIOConfigurationFactory::FactoryCanImport

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactory.cpp, строка 52 · function

```
bool UOpenColorIOConfigurationFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 52–55

```
54 Возвращает FPaths::GetExtension(Filename) == TEXT("ocio")
```

<a id="sym-130251"></a>

## UOpenColorIOConfigurationFactory::GetMenuCategories

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactory.cpp, строка 57 · function

```
uint32 UOpenColorIOConfigurationFactory::GetMenuCategories() const
```

AST · строки 57–61

```
59 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
60 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-130252"></a>

## UOpenColorIOConfigurationFactory::FactoryCreateFile

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactory.h, строка 21 · prototype

```
UObject * UOpenColorIOConfigurationFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Params,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0131.md#sym-130249)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-130253"></a>

## UOpenColorIOConfigurationFactory::FactoryCanImport

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactory.h, строка 22 · prototype

```
bool UOpenColorIOConfigurationFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0131.md#sym-130250)

<a id="sym-130254"></a>

## UOpenColorIOConfigurationFactory::GetMenuCategories

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactory.h, строка 23 · prototype

```
uint32 UOpenColorIOConfigurationFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130251)

<a id="sym-130255"></a>

## UOpenColorIOConfigurationFactoryNew::UOpenColorIOConfigurationFactoryNew

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactoryNew.cpp, строка 16 · function

```
UOpenColorIOConfigurationFactoryNew::UOpenColorIOConfigurationFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–22

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в SupportedClass значение UOpenColorIOConfiguration::StaticClass()
20 Записывает в bCreateNew значение true
21 Записывает в bEditAfterNew значение true
```

<a id="sym-130256"></a>

## UOpenColorIOConfigurationFactoryNew::FactoryCreateNew

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactoryNew.cpp, строка 28 · function

```
UObject * UOpenColorIOConfigurationFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 28–31

```
30 Возвращает NewObject<UOpenColorIOConfiguration>(InParent, InClass, InName, Flags)
```

<a id="sym-130257"></a>

## UOpenColorIOConfigurationFactoryNew::GetMenuCategories

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactoryNew.cpp, строка 34 · function

```
uint32 UOpenColorIOConfigurationFactoryNew::GetMenuCategories() const
```

AST · строки 34–38

```
36 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
37 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-130258"></a>

## UOpenColorIOConfigurationFactoryNew::ShouldShowInNewMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactoryNew.cpp, строка 41 · function

```
bool UOpenColorIOConfigurationFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-130259"></a>

## UOpenColorIOConfigurationFactoryNew::FactoryCreateNew

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactoryNew.h, строка 22 · prototype

```
UObject * UOpenColorIOConfigurationFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0131.md#sym-130256)

<a id="sym-130260"></a>

## UOpenColorIOConfigurationFactoryNew::GetMenuCategories

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactoryNew.h, строка 23 · prototype

```
uint32 UOpenColorIOConfigurationFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130257)

<a id="sym-130261"></a>

## UOpenColorIOConfigurationFactoryNew::ShouldShowInNewMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Factories/OpenColorIOConfigurationFactoryNew.h, строка 24 · prototype

```
bool UOpenColorIOConfigurationFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130258)

<a id="sym-130262"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeHeader

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 22 · function

```
void FOpenColorIOColorConversionSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–61

```
24 Записывает в ColorSpaceSettingsProperty значение InPropertyHandle
26 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
28   Вызывает ColorSpaceConversion->ValidateColorSpaces()
30   Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
32   Вызывает HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(512) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { if (ColorSpaceConversion->IsValid()) { return FText::FromString(*ColorSpaceConversion->ToString()); } } return FText::FromString(TEXT("<Invalid Conversion>")); })) ] ].IsEnabled(MakeAttributeLambda([InPropertyHandle, PropertyUtils] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-130263"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeHeader::__anoncc17cad60102

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 46 · function

```
FOpenColorIOColorConversionSettingsCustomization::CustomizeHeader::__anoncc17cad60102
```

Лямбда AST · строки 46–57

```
45 Захват лямбды — [this]
47 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
49   Если (ColorSpaceConversion->IsValid())
51     Возвращает FText::FromString(*ColorSpaceConversion->ToString())
55 Возвращает FText::FromString(TEXT("<Invalid Conversion>"))
```

<a id="sym-130264"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeHeader::__anoncc17cad60202

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 59 · function

```
FOpenColorIOColorConversionSettingsCustomization::CustomizeHeader::__anoncc17cad60202
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [InPropertyHandle, PropertyUtils]
59 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-130265"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 63 · function

```
void FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 63–270

```
65 Объявляет — FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings();
66 Если (ColorSpaceConversion == nullptr)
68   Завершает вызов без значения
71 Объявляет — uint32 NumberOfChild;
72 Если (InStructPropertyHandle->GetNumChildren(NumberOfChild) == FPropertyAccess::Success)
74   Цикл — for (uint32 Index = 0; Index < NumberOfChild; ++Index)
76     Объявляет — TSharedRef<IPropertyHandle> ChildHandle = InStructPropertyHandle->GetChildHandle(Index).ToSharedRef();
78     Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, ConfigurationSource))
80       Вызывает StructBuilder.AddProperty(ChildHandle).IsEnabled(true).ShowPropertyButtons(false)
82       Объявляет — const TSharedRef<IPropertyUtilities> PropertyUtilities = StructCustomizationUtils.GetPropertyUtilities().ToSharedRef();
84       Вызывает ChildHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this, PropertyUtilities] { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { ColorSpaceConversion->Reset(); TransformPicker[OCIO_Src]->SetConfiguration(ColorSpaceConversion->ConfigurationSource); TransformPicker[OCIO_Dst]->SetConfiguration(ColorSpaceConversion->ConfigurationSource); } PropertyUtilities->ForceRefresh(); }))
97     Иначе
97       Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, SourceColorSpace))
99         Записывает в SourceColorSpaceProperty значение ChildHandle
101       Иначе
101         Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, DestinationColorSpace))
103           Записывает в DestinationColorSpaceProperty значение ChildHandle
105         Иначе
105           Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, DestinationDisplayView))
107             Записывает в DestinationDisplayViewProperty значение ChildHandle
109           Иначе
109             Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, DisplayViewDirection))
111               Записывает в DisplayViewDirectionProperty значение ChildHandle
116   Вызывает InStructPropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &FOpenColorIOColorConversionSettingsCustomization::OnConfigurationReset))
117   Если (TSharedPtr<IPropertyHandle> ParentHandle = InStructPropertyHandle->GetParentHandle())
119     Вызывает ParentHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &FOpenColorIOColorConversionSettingsCustomization::OnConfigurationReset))
123   Записывает в TransformPicker[OCIO_Src] значение SNew(SOpenColorIOColorSpacePicker) .Config(ColorSpaceConversion->ConfigurationSource) .Selection_Lambda([this]() -> FText { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { return FText::FromString(ColorSpaceConversion->GetSourceString()); } return {}; }) .SelectionRestriction_Lambda([this]() -> FString { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { return ColorSpaceConversion->GetDestinationString(); } return {}; }) .IsDestination(false) .OnColorSpaceChanged(FOnColorSpaceChanged::CreateSP(this, &FOpenColorIOColorConversionSettingsCustomization::OnSelectionChanged))
146   Записывает в TransformPicker[OCIO_Dst] значение SNew(SOpenColorIOColorSpacePicker) .Config(ColorSpaceConversion->ConfigurationSource) .Selection_Lambda([this]() -> FText { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { return FText::FromString(ColorSpaceConversion->GetDestinationString()); } return {}; }) .SelectionRestriction_Lambda([this]() -> FString { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { return ColorSpaceConversion->GetSourceString(); } return {}; }) .IsDestination(true) .OnColorSpaceChanged(FOnColorSpaceChanged::CreateSP(this, &FOpenColorIOColorConversionSettingsCustomization::OnSelectionChanged))
169   Операция — StructBuilder.AddCustomRow(LOCTEXT("TransformSource", "Transform Source")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("TransformSource", "Transform Source")) .ToolTipText(LOCTEXT("TransformSource_Tooltip", "The source color space used for the transform.")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() .MaxDesiredWidth(512) [ TransformPicker[OCIO_Src].ToSharedRef() ]
183   Операция — StructBuilder.AddCustomRow(LOCTEXT("TransformDestination", "Transform Destination")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("TransformDestination", "Transform Destination")) .ToolTipText(LOCTEXT("TransformDestination_Tooltip", "The destination color space used for the transform.")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() .MaxDesiredWidth(512) [ TransformPicker[OCIO_Dst].ToSharedRef() ]
197   Объявляет — const UOpenColorIOSettings* Settings = GetDefault<UOpenColorIOSettings>();
198   Если (Settings->bSupportInverseViewTransforms)
200     Операция — StructBuilder.AddCustomRow(LOCTEXT("InvertViewTransform", "Invert View Transform")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("InvertViewTransform", "Invert View Transform")) .ToolTipText(LOCTEXT("InvertViewTransform_Tooltip", "Option to invert the display-view transform.")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() .MaxDesiredWidth(512) [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { if (ColorSpaceConversion->IsDisplayView()) { return ColorSpaceConversion->DisplayViewDirection == EOpenColorIOViewTransformDirection::Inverse ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (DisplayViewDirectionProperty.IsValid()) { DisplayViewDirectionProperty->SetValue((NewState == ECheckBoxState::Checked) ? (uint8)EOpenColorIOViewTransformDirection::Inverse : (uint8)EOpenColorIOViewTransformDirection::Forward); } }) .IsEnabled_Lambda([this]() { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { return ColorSpaceConversion->IsDisplayView(); } return false; }) ]
243   Если (IsValid(ColorSpaceConversion->ConfigurationSource))
245     Объявляет — const TArray<UObject*> ConfigurationObjects = { ColorSpaceConversion->ConfigurationSource.Get() };
247     Объявляет — IDetailPropertyRow* ContextRow = StructBuilder.AddExternalObjectProperty(ConfigurationObjects, GET_MEMBER_NAME_CHECKED(UOpenColorIOConfiguration, Context));
248     Если (ContextRow)
250       Вызывает ContextRow->DisplayName(LOCTEXT("BaseContext", "Base Context"))
251       Вызывает ContextRow->IsEnabled(false)
252       Вызывает ContextRow->Visibility(MakeAttributeLambda([this]() { if (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings()) { if (IsValid(ColorSpaceConversion->ConfigurationSource) && !ColorSpaceConversion->ConfigurationSource->Context.IsEmpty()) { return EVisibility::Visible; } } return EVisibility::Hidden; }) )
269 Вызывает InStructPropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-130266"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60302

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 85 · function

```
FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60302
```

Лямбда AST · строки 85–95

```
84 Захват лямбды — [this, PropertyUtilities]
86 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
88   Вызывает ColorSpaceConversion->Reset()
90   Вызывает TransformPicker[OCIO_Src]->SetConfiguration(ColorSpaceConversion->ConfigurationSource)
91   Вызывает TransformPicker[OCIO_Dst]->SetConfiguration(ColorSpaceConversion->ConfigurationSource)
94 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-130267"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60402

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 126 · function

```
FText FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60402()
```

Лямбда AST · строки 126–133

```
126 Захват лямбды — [this]
127 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
129   Возвращает FText::FromString(ColorSpaceConversion->GetSourceString())
132 Возвращает {}
```

<a id="sym-130268"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60502

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 134 · function

```
FString FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60502()
```

Лямбда AST · строки 134–141

```
134 Захват лямбды — [this]
135 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
137   Возвращает ColorSpaceConversion->GetDestinationString()
140 Возвращает {}
```

<a id="sym-130269"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60602

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 149 · function

```
FText FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60602()
```

Лямбда AST · строки 149–156

```
149 Захват лямбды — [this]
150 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
152   Возвращает FText::FromString(ColorSpaceConversion->GetDestinationString())
155 Возвращает {}
```

<a id="sym-130270"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60702

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 157 · function

```
FString FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60702()
```

Лямбда AST · строки 157–164

```
157 Захват лямбды — [this]
158 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
160   Возвращает ColorSpaceConversion->GetSourceString()
163 Возвращает {}
```

<a id="sym-130271"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60802

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 213 · function

```
ECheckBoxState FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60802()
```

Лямбда AST · строки 213–223

```
212 Захват лямбды — [this]
214 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
216   Если (ColorSpaceConversion->IsDisplayView())
218     Возвращает ColorSpaceConversion->DisplayViewDirection == EOpenColorIOViewTransformDirection::Inverse ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
222 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-130272"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60902

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 225 · function

```
FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60902(ECheckBoxState NewState)
```

Лямбда AST · строки 225–230

```
224 Захват лямбды — [this]
226 Если (DisplayViewDirectionProperty.IsValid())
228   Вызывает DisplayViewDirectionProperty->SetValue((NewState == ECheckBoxState::Checked) ? (uint8)EOpenColorIOViewTransformDirection::Inverse : (uint8)EOpenColorIOViewTransformDirection::Forward)
```

<a id="sym-130273"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60a02

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 232 · function

```
FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60a02()
```

Лямбда AST · строки 232–239

```
231 Захват лямбды — [this]
233 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
235   Возвращает ColorSpaceConversion->IsDisplayView()
238 Возвращает false
```

<a id="sym-130274"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60b02

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 253 · function

```
FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren::__anoncc17cad60b02()
```

Лямбда AST · строки 253–263

```
252 Захват лямбды — [this]
254 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
256   Если (IsValid(ColorSpaceConversion->ConfigurationSource) && !ColorSpaceConversion->ConfigurationSource->Context.IsEmpty())
258     Возвращает EVisibility::Visible
262 Возвращает EVisibility::Hidden
```

<a id="sym-130275"></a>

## FOpenColorIOColorConversionSettingsCustomization::OnSelectionChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 272 · function

```
void FOpenColorIOColorConversionSettingsCustomization::OnSelectionChanged(const FOpenColorIOColorSpace & NewColorSpace,const FOpenColorIODisplayView & NewDisplayView,bool bIsDestination)
```

AST · строки 272–321

```
274 Объявляет — TArray<TSharedPtr<IPropertyHandle>> Properties = { SourceColorSpaceProperty, DestinationColorSpaceProperty, DestinationDisplayViewProperty };
276 Объявляет — const FScopedTransaction Transaction(LOCTEXT("OCIOConfigurationSelectionUpdate", "OCIO Configuration Selection Update"));
279 Объявляет — TArray<UObject*> Objects;
280 Вызывает Properties[0]->GetOuterObjects(Objects)
281 Перебор — for (UObject* OuterObject : Objects)
283   Вызывает OuterObject->Modify()
286 Перебор — for (const TSharedPtr<IPropertyHandle>& Property : Properties)
288   Вызывает check(Property.IsValid())
289   Вызывает Property->NotifyPreChange()
292 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
294   Если (bIsDestination)
296     Если (NewDisplayView.IsValid())
298       Вызывает ColorSpaceConversion->DestinationColorSpace.Reset()
299       Записывает в ColorSpaceConversion->DestinationDisplayView значение NewDisplayView
301     Иначе
303       Вызывает ColorSpaceConversion->DestinationDisplayView.Reset()
304       Записывает в ColorSpaceConversion->DestinationColorSpace значение NewColorSpace
307   Иначе
309     Записывает в ColorSpaceConversion->SourceColorSpace значение NewColorSpace
313 Перебор — for (const TSharedPtr<IPropertyHandle>& Property : Properties)
315   Вызывает Property->NotifyPostChange(EPropertyChangeType::ValueSet)
317 Перебор — for (const TSharedPtr<IPropertyHandle>& Property : Properties)
319   Вызывает Property->NotifyFinishedChangingProperties()
```

<a id="sym-130276"></a>

## FOpenColorIOColorConversionSettingsCustomization::OnConfigurationReset

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 323 · function

```
void FOpenColorIOColorConversionSettingsCustomization::OnConfigurationReset()
```

AST · строки 323–332

```
325 Вызывает TransformPicker[OCIO_Src]->SetConfiguration(nullptr)
326 Вызывает TransformPicker[OCIO_Dst]->SetConfiguration(nullptr)
328 Если (FOpenColorIOColorConversionSettings* ColorSpaceConversion = GetConversionSettings())
330   Вызывает ColorSpaceConversion->Reset()
```

<a id="sym-130277"></a>

## FOpenColorIOColorConversionSettingsCustomization::GetConversionSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.cpp, строка 334 · function

```
FOpenColorIOColorConversionSettings * FOpenColorIOColorConversionSettingsCustomization::GetConversionSettings() const
```

AST · строки 334–346

```
336 Если (ColorSpaceSettingsProperty->IsValidHandle())
338   Объявляет — void* Data = nullptr;
339   Если (ColorSpaceSettingsProperty->GetValueData(Data) == FPropertyAccess::Success)
341     Возвращает static_cast<FOpenColorIOColorConversionSettings*>(Data)
345 Возвращает nullptr
```

<a id="sym-130278"></a>

## FOpenColorIOColorConversionSettingsCustomization::MakeInstance

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FOpenColorIOColorConversionSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FOpenColorIOColorConversionSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FOpenColorIOColorConversionSettingsCustomization)
```

<a id="sym-130279"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeHeader

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.h, строка 23 · prototype

```
void FOpenColorIOColorConversionSettingsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130262)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-130280"></a>

## FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.h, строка 24 · prototype

```
void FOpenColorIOColorConversionSettingsCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130265)

<a id="sym-130281"></a>

## FOpenColorIOColorConversionSettingsCustomization::OnSelectionChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.h, строка 26 · prototype

```
void FOpenColorIOColorConversionSettingsCustomization::OnSelectionChanged(const FOpenColorIOColorSpace & NewColorSpace,const FOpenColorIODisplayView & NewDisplayView,bool bIsDestination)
```

[Разбор связанной реализации](symbols-0131.md#sym-130275)

<a id="sym-130282"></a>

## FOpenColorIOColorConversionSettingsCustomization::OnConfigurationReset

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.h, строка 30 · prototype

```
void FOpenColorIOColorConversionSettingsCustomization::OnConfigurationReset()
```

[Разбор связанной реализации](symbols-0131.md#sym-130276)

Комментарий исходника

```
Callback to reset the configuration in the transform source/destination pickers.
```

<a id="sym-130283"></a>

## FOpenColorIOColorConversionSettingsCustomization::GetConversionSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceConversionCustomization.h, строка 33 · prototype

```
struct:FOpenColorIOColorConversionSettings * FOpenColorIOColorConversionSettingsCustomization::GetConversionSettings() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130277)

Комментарий исходника

```
Get the struct value of the color space settings member property.
```

<a id="sym-130284"></a>

## FOpenColorIOColorSpaceCustomization::CustomizeHeader

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 15 · function

```
void FOpenColorIOColorSpaceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 15–73

```
18 Записывает в CachedProperty значение InPropertyHandle
20 Если (CachedProperty->GetNumPerObjectValues() == 1 && CachedProperty->IsValidHandle())
22   Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
24   Вызывает HeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(512) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(MakeAttributeLambda([WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)] { TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle()) { TArray<void*> RawData; PropertyHandle->AccessRawData(RawData); check(RawData.Num() == 1); const FOpenColorIOColorSpace* ColorSpaceValue = reinterpret_cast<FOpenColorIOColorSpace*>(RawData[0]); if (ColorSpaceValue != nullptr) { const FString ColorSpaceName = ColorSpaceValue->ToString(); if (!ColorSpaceName.IsEmpty()) { return FText::FromString(ColorSpaceName); } } } return LOCTEXT("None", "<None>"); })) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &FOpenColorIOColorSpaceCustomization::HandleSourceComboButtonMenuContent) .ContentPadding(FMargin(4.0, 2.0)) ] ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-130285"></a>

## FOpenColorIOColorSpaceCustomization::CustomizeHeader::__anonc1212ff00102

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 39 · function

```
FOpenColorIOColorSpaceCustomization::CustomizeHeader::__anonc1212ff00102
```

Лямбда AST · строки 39–60

```
38 Захват лямбды — [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
40 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
41 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
43   Объявляет — TArray<void*> RawData;
44   Вызывает PropertyHandle->AccessRawData(RawData)
45   Вызывает check(RawData.Num() == 1)
47   Объявляет — const FOpenColorIOColorSpace* ColorSpaceValue = reinterpret_cast<FOpenColorIOColorSpace*>(RawData[0]);
48   Если (ColorSpaceValue != nullptr)
50     Объявляет — const FString ColorSpaceName = ColorSpaceValue->ToString();
52     Если (!ColorSpaceName.IsEmpty())
54       Возвращает FText::FromString(ColorSpaceName)
59 Возвращает LOCTEXT("None", "<None>")
```

<a id="sym-130286"></a>

## FOpenColorIOColorSpaceCustomization::CustomizeHeader::__anonc1212ff00202

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 71 · function

```
FOpenColorIOColorSpaceCustomization::CustomizeHeader::__anonc1212ff00202
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [=]
71 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-130287"></a>

## FOpenColorIODisplayViewCustomization::CustomizeHeader

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 75 · function

```
void FOpenColorIODisplayViewCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 75–136

```
78 Записывает в CachedProperty значение InPropertyHandle
80 Если (CachedProperty->GetNumPerObjectValues() == 1 && CachedProperty->IsValidHandle())
82   Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
84   Вызывает HeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(512) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(MakeAttributeLambda([WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)] { TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle()) { FProperty* Property = PropertyHandle->GetProperty(); check(Property && CastField<FStructProperty>(Property) && CastField<FStructProperty>(Property)->Struct && CastField<FStructProperty>(Property)->Struct->IsChildOf(FOpenColorIODisplayView::StaticStruct())); TArray<void*> RawData; PropertyHandle->AccessRawData(RawData); check(RawData.Num() == 1); const FOpenColorIODisplayView* DisplayViewValue = reinterpret_cast<const FOpenColorIODisplayView*>(RawData[0]); if (DisplayViewValue != nullptr) { const FString DisplayViewName = DisplayViewValue->ToString(); if (!DisplayViewName.IsEmpty()) { return FText::FromString(DisplayViewName); } } } return LOCTEXT("None", "<None>"); })) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &FOpenColorIODisplayViewCustomization::HandleSourceComboButtonMenuContent) .ContentPadding(FMargin(4.0, 2.0)) ] ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-130288"></a>

## FOpenColorIODisplayViewCustomization::CustomizeHeader::__anonc1212ff00302

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 99 · function

```
FOpenColorIODisplayViewCustomization::CustomizeHeader::__anonc1212ff00302
```

Лямбда AST · строки 99–123

```
98 Захват лямбды — [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
100 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
101 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
103   Объявляет — FProperty* Property = PropertyHandle->GetProperty();
104   Вызывает check(Property && CastField<FStructProperty>(Property) && CastField<FStructProperty>(Property)->Struct && CastField<FStructProperty>(Property)->Struct->IsChildOf(FOpenColorIODisplayView::StaticStruct()))
106   Объявляет — TArray<void*> RawData;
107   Вызывает PropertyHandle->AccessRawData(RawData)
108   Вызывает check(RawData.Num() == 1)
110   Объявляет — const FOpenColorIODisplayView* DisplayViewValue = reinterpret_cast<const FOpenColorIODisplayView*>(RawData[0]);
111   Если (DisplayViewValue != nullptr)
113     Объявляет — const FString DisplayViewName = DisplayViewValue->ToString();
115     Если (!DisplayViewName.IsEmpty())
117       Возвращает FText::FromString(DisplayViewName)
122 Возвращает LOCTEXT("None", "<None>")
```

<a id="sym-130289"></a>

## FOpenColorIODisplayViewCustomization::CustomizeHeader::__anonc1212ff00402

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 134 · function

```
FOpenColorIODisplayViewCustomization::CustomizeHeader::__anonc1212ff00402
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [=]
134 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-130290"></a>

## IPropertyTypeCustomizationOpenColorIO::IPropertyTypeCustomizationOpenColorIO

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 138 · function

```
IPropertyTypeCustomizationOpenColorIO::IPropertyTypeCustomizationOpenColorIO(TSharedPtr<IPropertyHandle> InConfigurationObjectProperty)
```

AST · строки 138–141

```
139 Инициализирует — : ConfigurationObjectProperty(MoveTemp(InConfigurationObjectProperty))
140 Пустое тело функции.
```

<a id="sym-130291"></a>

## IPropertyTypeCustomizationOpenColorIO::GetConfigWrapper

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 143 · function

```
FOpenColorIOWrapperConfig * IPropertyTypeCustomizationOpenColorIO::GetConfigWrapper(const TSharedPtr<IPropertyHandle> & InConfigurationAssetProperty)
```

AST · строки 143–158

```
145 Если (InConfigurationAssetProperty.IsValid())
147   Объявляет — TArray<void*> RawData;
148   Вызывает InConfigurationAssetProperty->AccessRawData(RawData)
149   Вызывает check(RawData.Num() == 1)
151   Объявляет — UOpenColorIOConfiguration* Configuration = reinterpret_cast<UOpenColorIOConfiguration*>(RawData[0]);
152   Вызывает check(Configuration)
154   Возвращает Configuration->GetConfigWrapper()
157 Возвращает nullptr
```

<a id="sym-130292"></a>

## FOpenColorIOColorSpaceCustomization::ProcessColorSpaceForMenuGeneration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 160 · function

```
void FOpenColorIOColorSpaceCustomization::ProcessColorSpaceForMenuGeneration(FMenuBuilder & InMenuBuilder,const int32 InMenuDepth,const FString & InPreviousFamilyHierarchy,const FOpenColorIOColorSpace & InColorSpace,TArray<FString> & InOutExistingMenuFilter)
```

AST · строки 160–184

```
162 Объявляет — const FString NextFamilyName = InColorSpace.GetFamilyNameAtDepth(InMenuDepth);
163 Если (!NextFamilyName.IsEmpty())
165   Если (!InOutExistingMenuFilter.Contains(NextFamilyName))
168     Объявляет — const FString PreviousHierarchyToAdd = !InPreviousFamilyHierarchy.IsEmpty() ? InPreviousFamilyHierarchy + FOpenColorIOColorSpace::FamilyDelimiter : TEXT("");
169     Объявляет — const FString NewHierarchy = PreviousHierarchyToAdd + NextFamilyName;
169     Операция — ;
170     Объявляет — const int32 NextMenuDepth = InMenuDepth + 1;
171     Вызывает InMenuBuilder.AddSubMenu( FText::FromString(NextFamilyName), LOCTEXT("OpensFamilySubMenu", "ColorSpace Family Sub Menu"), FNewMenuDelegate::CreateRaw(this, &FOpenColorIOColorSpaceCustomization::PopulateSubMenu, NextMenuDepth, NewHierarchy) )
177     Вызывает InOutExistingMenuFilter.Add(NextFamilyName)
180 Иначе
182   Вызывает AddMenuEntry(InMenuBuilder, InColorSpace)
```

<a id="sym-130293"></a>

## FOpenColorIOColorSpaceCustomization::PopulateSubMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 186 · function

```
void FOpenColorIOColorSpaceCustomization::PopulateSubMenu(FMenuBuilder & InMenuBuilder,int32 InMenuDepth,FString InPreviousFamilyHierarchy)
```

AST · строки 186–213

```
189 Вызывает check(InMenuDepth > 0)
192 Объявляет — TArray<FString> ExistingSubMenus;
194 Объявляет — const FOpenColorIOWrapperConfig* ConfigWrapper = GetConfigWrapper(ConfigurationObjectProperty);
196 Если (ConfigWrapper)
198   Цикл — for (int32 i = 0; i < ConfigWrapper->GetNumColorSpaces(); ++i)
200     Объявляет — FOpenColorIOColorSpace ColorSpace;
201     Записывает в ColorSpace.ColorSpaceName значение ConfigWrapper->GetColorSpaceName(i)
202     Записывает в ColorSpace.FamilyName значение ConfigWrapper->GetColorSpaceFamilyName(*ColorSpace.ColorSpaceName)
203     Записывает в ColorSpace.Description значение ConfigWrapper->GetColorSpaceDescription(*ColorSpace.ColorSpaceName)
206     Если (InPreviousFamilyHierarchy.IsEmpty() || ColorSpace.FamilyName.Contains(InPreviousFamilyHierarchy))
208       Вызывает ProcessColorSpaceForMenuGeneration(InMenuBuilder, InMenuDepth, InPreviousFamilyHierarchy, ColorSpace, ExistingSubMenus)
```

<a id="sym-130294"></a>

## FOpenColorIOColorSpaceCustomization::AddMenuEntry

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 215 · function

```
void FOpenColorIOColorSpaceCustomization::AddMenuEntry(FMenuBuilder & InMenuBuilder,const FOpenColorIOColorSpace & InColorSpace)
```

AST · строки 215–248

```
217 Вызывает InMenuBuilder.AddMenuEntry( FText::FromString(InColorSpace.ToString()), FText::FromString(InColorSpace.Description), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, InColorSpace] { if (FStructProperty* StructProperty = CastField<FStructProperty>(CachedProperty->GetProperty())) { TArray<void*> RawData; CachedProperty->AccessRawData(RawData); FOpenColorIOColorSpace* PreviousColorSpaceValue = reinterpret_cast<FOpenColorIOColorSpace*>(RawData[0]); FString TextValue; StructProperty->Struct->ExportText(TextValue, &InColorSpace, PreviousColorSpaceValue, nullptr, EPropertyPortFlags::PPF_None, nullptr); ensure(CachedProperty->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, InColorSpace] { TArray<void*> RawData; CachedProperty->AccessRawData(RawData); FOpenColorIOColorSpace* ColorSpaceValue = reinterpret_cast<FOpenColorIOColorSpace*>(RawData[0]); return *ColorSpaceValue == InColorSpace; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-130295"></a>

## FOpenColorIOColorSpaceCustomization::AddMenuEntry::__anonc1212ff00502

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 223 · function

```
FOpenColorIOColorSpaceCustomization::AddMenuEntry::__anonc1212ff00502
```

Лямбда AST · строки 223–234

```
222 Захват лямбды — [this, InColorSpace]
224 Если (FStructProperty* StructProperty = CastField<FStructProperty>(CachedProperty->GetProperty()))
226   Объявляет — TArray<void*> RawData;
227   Вызывает CachedProperty->AccessRawData(RawData)
228   Объявляет — FOpenColorIOColorSpace* PreviousColorSpaceValue = reinterpret_cast<FOpenColorIOColorSpace*>(RawData[0]);
230   Объявляет — FString TextValue;
231   Вызывает StructProperty->Struct->ExportText(TextValue, &InColorSpace, PreviousColorSpaceValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
232   Вызывает ensure(CachedProperty->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-130296"></a>

## FOpenColorIOColorSpaceCustomization::AddMenuEntry::__anonc1212ff00602

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 238 · function

```
FOpenColorIOColorSpaceCustomization::AddMenuEntry::__anonc1212ff00602
```

Лямбда AST · строки 238–243

```
237 Захват лямбды — [this, InColorSpace]
239 Объявляет — TArray<void*> RawData;
240 Вызывает CachedProperty->AccessRawData(RawData)
241 Объявляет — FOpenColorIOColorSpace* ColorSpaceValue = reinterpret_cast<FOpenColorIOColorSpace*>(RawData[0]);
242 Возвращает *ColorSpaceValue == InColorSpace
```

<a id="sym-130297"></a>

## FOpenColorIOColorSpaceCustomization::HandleSourceComboButtonMenuContent

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 250 · function

```
TSharedRef<SWidget> FOpenColorIOColorSpaceCustomization::HandleSourceComboButtonMenuContent()
```

AST · строки 250–290

```
252 Объявляет — const FOpenColorIOWrapperConfig* ConfigWrapper = GetConfigWrapper(ConfigurationObjectProperty);
255 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
256 Объявляет — TArray<FString> ExistingSubMenus;
258 Вызывает MenuBuilder.BeginSection("AllColorSpaces", LOCTEXT("AllColorSpacesSection", "ColorSpaces"))
260 Если (ConfigWrapper)
262   Объявляет — const int32 ColorSpaceCount = ConfigWrapper->GetNumColorSpaces();
264   Цикл — for (int32 i = 0; i < ColorSpaceCount; ++i)
266     Объявляет — FOpenColorIOColorSpace ColorSpace;
267     Записывает в ColorSpace.ColorSpaceName значение ConfigWrapper->GetColorSpaceName(i)
268     Записывает в ColorSpace.FamilyName значение ConfigWrapper->GetColorSpaceFamilyName(*ColorSpace.ColorSpaceName)
269     Записывает в ColorSpace.Description значение ConfigWrapper->GetColorSpaceDescription(*ColorSpace.ColorSpaceName)
272     Объявляет — const int32 CurrentMenuDepth = 0;
273     Объявляет — const FString PreviousHierarchy = FString();
274     Вызывает ProcessColorSpaceForMenuGeneration(MenuBuilder, CurrentMenuDepth, PreviousHierarchy, ColorSpace, ExistingSubMenus)
277   Если (ColorSpaceCount <= 0)
279     Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("NoColorSpaceFound", "No color space found"), false, false)
282 Иначе
284   Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("InvalidConfigurationFile", "Invalid configuration file"), false, false)
287 Вызывает MenuBuilder.EndSection()
289 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-130298"></a>

## FOpenColorIODisplayViewCustomization::PopulateViewSubMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 292 · function

```
void FOpenColorIODisplayViewCustomization::PopulateViewSubMenu(FMenuBuilder & InMenuBuilder,FOpenColorIODisplayView InDisplayView)
```

AST · строки 292–306

```
294 Объявляет — const FOpenColorIOWrapperConfig* ConfigWrapper = GetConfigWrapper(ConfigurationObjectProperty);
296 Если (ConfigWrapper)
298   Цикл — for (int32 i = 0; i < ConfigWrapper->GetNumViews(*InDisplayView.Display); ++i)
300     Записывает в InDisplayView.View значение ConfigWrapper->GetViewName(*InDisplayView.Display, i)
301     Записывает в InDisplayView.Description значение ConfigWrapper->GetDisplayViewTransformDescription(*InDisplayView.Display, *InDisplayView.View)
303     Вызывает AddMenuEntry(InMenuBuilder, InDisplayView)
```

<a id="sym-130299"></a>

## FOpenColorIODisplayViewCustomization::AddMenuEntry

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 308 · function

```
void FOpenColorIODisplayViewCustomization::AddMenuEntry(FMenuBuilder & InMenuBuilder,const FOpenColorIODisplayView & InDisplayView)
```

AST · строки 308–341

```
310 Вызывает InMenuBuilder.AddMenuEntry( FText::FromString(InDisplayView.View), FText::FromString(InDisplayView.Description), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, InDisplayView] { if (FStructProperty* StructProperty = CastField<FStructProperty>(CachedProperty->GetProperty())) { TArray<void*> RawData; CachedProperty->AccessRawData(RawData); FOpenColorIODisplayView* PreviousDisplayViewValue = reinterpret_cast<FOpenColorIODisplayView*>(RawData[0]); FString TextValue; StructProperty->Struct->ExportText(TextValue, &InDisplayView, PreviousDisplayViewValue, nullptr, EPropertyPortFlags::PPF_None, nullptr); ensure(CachedProperty->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, InDisplayView] { TArray<void*> RawData; CachedProperty->AccessRawData(RawData); FOpenColorIODisplayView* DisplayViewValue = reinterpret_cast<FOpenColorIODisplayView*>(RawData[0]); return *DisplayViewValue == InDisplayView; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-130300"></a>

## FOpenColorIODisplayViewCustomization::AddMenuEntry::__anonc1212ff00702

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 316 · function

```
FOpenColorIODisplayViewCustomization::AddMenuEntry::__anonc1212ff00702
```

Лямбда AST · строки 316–327

```
315 Захват лямбды — [this, InDisplayView]
317 Если (FStructProperty* StructProperty = CastField<FStructProperty>(CachedProperty->GetProperty()))
319   Объявляет — TArray<void*> RawData;
320   Вызывает CachedProperty->AccessRawData(RawData)
321   Объявляет — FOpenColorIODisplayView* PreviousDisplayViewValue = reinterpret_cast<FOpenColorIODisplayView*>(RawData[0]);
323   Объявляет — FString TextValue;
324   Вызывает StructProperty->Struct->ExportText(TextValue, &InDisplayView, PreviousDisplayViewValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
325   Вызывает ensure(CachedProperty->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-130301"></a>

## FOpenColorIODisplayViewCustomization::AddMenuEntry::__anonc1212ff00802

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 331 · function

```
FOpenColorIODisplayViewCustomization::AddMenuEntry::__anonc1212ff00802
```

Лямбда AST · строки 331–336

```
330 Захват лямбды — [this, InDisplayView]
332 Объявляет — TArray<void*> RawData;
333 Вызывает CachedProperty->AccessRawData(RawData)
334 Объявляет — FOpenColorIODisplayView* DisplayViewValue = reinterpret_cast<FOpenColorIODisplayView*>(RawData[0]);
335 Возвращает *DisplayViewValue == InDisplayView
```

<a id="sym-130302"></a>

## FOpenColorIODisplayViewCustomization::HandleSourceComboButtonMenuContent

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.cpp, строка 343 · function

```
TSharedRef<SWidget> FOpenColorIODisplayViewCustomization::HandleSourceComboButtonMenuContent()
```

AST · строки 343–381

```
345 Объявляет — const FOpenColorIOWrapperConfig* ConfigWrapper = GetConfigWrapper(ConfigurationObjectProperty);
348 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
349 Объявляет — TArray<FString> ExistingSubMenus;
351 Вызывает MenuBuilder.BeginSection("AllDisplayViews", LOCTEXT("AllDisplayViewsSection", "Display - View"))
353 Если (ConfigWrapper)
355   Объявляет — const int32 DisplayCount = ConfigWrapper->GetNumDisplays();
357   Цикл — for (int32 i = 0; i < DisplayCount; ++i)
359     Объявляет — const FOpenColorIODisplayView DisplayViewValue = { ConfigWrapper->GetDisplayName(i), FStringView{} };
361     Вызывает MenuBuilder.AddSubMenu( FText::FromString(DisplayViewValue.Display), LOCTEXT("OpensDisplayViewSubMenu", "Display - View Family Sub Menu"), FNewMenuDelegate::CreateRaw(this, &FOpenColorIODisplayViewCustomization::PopulateViewSubMenu, DisplayViewValue) )
368   Если (DisplayCount <= 0)
370     Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("NoDisplayFound", "No display found"), false, false)
373 Иначе
375   Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("InvalidConfigurationFile", "Invalid configuration file"), false, false)
378 Вызывает MenuBuilder.EndSection()
380 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-130303"></a>

## IPropertyTypeCustomizationOpenColorIO::IPropertyTypeCustomizationOpenColorIO

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 20 · prototype

```
IPropertyTypeCustomizationOpenColorIO::IPropertyTypeCustomizationOpenColorIO(TSharedPtr<IPropertyHandle> InConfigurationObjectProperty)
```

[Разбор связанной реализации](symbols-0131.md#sym-130290)

<a id="sym-130304"></a>

## IPropertyTypeCustomizationOpenColorIO::CustomizeHeader

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 23 · function

```
void IPropertyTypeCustomizationOpenColorIO::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-130305"></a>

## IPropertyTypeCustomizationOpenColorIO::CustomizeChildren

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 24 · function

```
void IPropertyTypeCustomizationOpenColorIO::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-130306"></a>

## IPropertyTypeCustomizationOpenColorIO::GetConfigWrapper

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 28 · prototype

```
FOpenColorIOWrapperConfig * IPropertyTypeCustomizationOpenColorIO::GetConfigWrapper(const TSharedPtr<IPropertyHandle> & InConfigurationObjectProperty)
```

[Разбор связанной реализации](symbols-0131.md#sym-130291)

<a id="sym-130307"></a>

## FOpenColorIOColorSpaceCustomization::MakeInstance

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 45 · function

```
TSharedRef<IPropertyTypeCustomization> FOpenColorIOColorSpaceCustomization::MakeInstance(TSharedPtr<IPropertyHandle> InConfigurationObjectProperty)
```

AST · строки 45–48

```
47 Возвращает MakeShared<FOpenColorIOColorSpaceCustomization>(MoveTemp(InConfigurationObjectProperty))
```

<a id="sym-130308"></a>

## FOpenColorIOColorSpaceCustomization::CustomizeHeader

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 50 · prototype

```
void FOpenColorIOColorSpaceCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130284)

<a id="sym-130309"></a>

## FOpenColorIOColorSpaceCustomization::ProcessColorSpaceForMenuGeneration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 53 · prototype

```
void FOpenColorIOColorSpaceCustomization::ProcessColorSpaceForMenuGeneration(FMenuBuilder & InMenuBuilder,const int32 InMenuDepth,const FString & InPreviousFamilyHierarchy,const FOpenColorIOColorSpace & InColorSpace,TArray<FString> & InOutExistingMenuFilter)
```

[Разбор связанной реализации](symbols-0131.md#sym-130292)

<a id="sym-130310"></a>

## FOpenColorIOColorSpaceCustomization::PopulateSubMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 54 · prototype

```
void FOpenColorIOColorSpaceCustomization::PopulateSubMenu(FMenuBuilder & InMenuBuilder,const int32 InMenuDepth,FString InPreviousFamilyHierarchy)
```

[Разбор связанной реализации](symbols-0131.md#sym-130293)

<a id="sym-130311"></a>

## FOpenColorIOColorSpaceCustomization::AddMenuEntry

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 55 · prototype

```
void FOpenColorIOColorSpaceCustomization::AddMenuEntry(FMenuBuilder & InMenuBuilder,const FOpenColorIOColorSpace & InColorSpace)
```

[Разбор связанной реализации](symbols-0131.md#sym-130294)

<a id="sym-130312"></a>

## FOpenColorIOColorSpaceCustomization::HandleSourceComboButtonMenuContent

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 57 · prototype

```
TSharedRef<SWidget> FOpenColorIOColorSpaceCustomization::HandleSourceComboButtonMenuContent()
```

[Разбор связанной реализации](symbols-0131.md#sym-130297)

<a id="sym-130313"></a>

## FOpenColorIODisplayViewCustomization::MakeInstance

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 66 · function

```
TSharedRef<IPropertyTypeCustomization> FOpenColorIODisplayViewCustomization::MakeInstance(TSharedPtr<IPropertyHandle> InConfigurationObjectProperty)
```

AST · строки 66–69

```
68 Возвращает MakeShared<FOpenColorIODisplayViewCustomization>(MoveTemp(InConfigurationObjectProperty))
```

<a id="sym-130314"></a>

## FOpenColorIODisplayViewCustomization::CustomizeHeader

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 71 · prototype

```
void FOpenColorIODisplayViewCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130287)

<a id="sym-130315"></a>

## FOpenColorIODisplayViewCustomization::PopulateViewSubMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 74 · prototype

```
void FOpenColorIODisplayViewCustomization::PopulateViewSubMenu(FMenuBuilder & InMenuBuilder,FOpenColorIODisplayView InDisplayView)
```

[Разбор связанной реализации](symbols-0131.md#sym-130298)

<a id="sym-130316"></a>

## FOpenColorIODisplayViewCustomization::AddMenuEntry

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 75 · prototype

```
void FOpenColorIODisplayViewCustomization::AddMenuEntry(FMenuBuilder & InMenuBuilder,const FOpenColorIODisplayView & InDisplayView)
```

[Разбор связанной реализации](symbols-0131.md#sym-130299)

<a id="sym-130317"></a>

## FOpenColorIODisplayViewCustomization::HandleSourceComboButtonMenuContent

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOColorSpaceCustomization.h, строка 77 · prototype

```
TSharedRef<SWidget> FOpenColorIODisplayViewCustomization::HandleSourceComboButtonMenuContent()
```

[Разбор связанной реализации](symbols-0131.md#sym-130302)

<a id="sym-130318"></a>

## FOpenColorIOConfigurationCustomization::CustomizeDetails

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 20 · function

```
void FOpenColorIOConfigurationCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–119

```
22 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
23 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
25 Если (Objects.Num() != 1)
27   Завершает вызов без значения
30 Если (UOpenColorIOConfiguration* OpenColorIOConfig = Cast<UOpenColorIOConfiguration>(Objects[0].Get()))
32   Если (FOpenColorIOWrapperConfig* Wrapper = OpenColorIOConfig->GetConfigWrapper())
34     Объявляет — constexpr bool bRecommendedOnly = false;
35     Объявляет — constexpr bool bShortenUIName = true;
36     Записывает в CachedConfigNamePairs значение Wrapper->GetBuiltInConfigNames(bRecommendedOnly, bShortenUIName)
40 Вызывает ConfigTypes.Reset(CachedConfigNamePairs.Num())
42 Перебор — for (const TPair<FString, FString>& Pair : CachedConfigNamePairs)
44   Вызывает ConfigTypes.Add(MakeShared<FString>(Pair.Value))
47 Вызывает ConfigTypes.Add(MakeShared<FString>(TEXT("External File")))
49 Записывает в ConfigurationFilePropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UOpenColorIOConfiguration, ConfigurationFile))
52 Вызывает OnConfigurationFileChanged()
54 Вызывает ConfigurationFilePropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged))
55 Вызывает ConfigurationFilePropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged))
56 Вызывает ConfigurationFilePropertyHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateSP(this, &FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged))
58 Объявляет — IDetailCategoryBuilder& ConfigCategory = DetailBuilder.EditCategory("Config");
60 Объявляет — const FText TooltipTypes = LOCTEXT("ConfigTypesTooltip", "Types of OpenColorIO configuration, which facilitates the selection of built-ins (latest, or version locked).");
62 Операция — ConfigCategory.AddCustomRow(LOCTEXT("ConfigTypes", "Types")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ConfigTypeLabel", "Type")) .ToolTipText(TooltipTypes) ] .ValueContent() [ SAssignNew(TypeCombo, SComboBox<TSharedPtr<FString>>) .OptionsSource(&ConfigTypes) .OnSelectionChanged(this, &FOpenColorIOConfigurationCustomization::OnConfigTypeChanged) .OnGenerateWidget(this, &FOpenColorIOConfigurationCustomization::MakeConfigTypeWidget) .InitiallySelectedItem(CurrentConfigType) [ SNew(STextBlock) .Text(this, &FOpenColorIOConfigurationCustomization::GetCurrentConfigTypeLabel) ] ]
83 Вызывает ConfigCategory.AddProperty(ConfigurationFilePropertyHandle)
85 Операция — ConfigCategory.AddCustomRow(LOCTEXT("Config", "Reload and Rebuild")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ButtonCategory", "Rebuild from Raw Config")) ] .ValueContent() [ SNew(SButton) .Text(LOCTEXT("ButtonName", "Reload and Rebuild")) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("ButtonToolTip", "Reload the current OCIO config file and rebuild shaders.")) .OnClicked_Lambda([Objects]() { if(UOpenColorIOConfiguration* OpenColorIOConfig = Cast<UOpenColorIOConfiguration>(Objects[0].Get())) { OpenColorIOWrapper::ClearAllCaches(); OpenColorIOConfig->ReloadExistingColorspaces(true); } return FReply::Handled(); }) ]
110 Объявляет — TSharedPtr<IPropertyHandle> ConfigurationObjectHandle = ConfigurationFilePropertyHandle->GetParentHandle();
112 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( FOpenColorIOColorSpace::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([ConfigurationObjectHandle] { return FOpenColorIOColorSpaceCustomization::MakeInstance(ConfigurationObjectHandle); }))
116 Вызывает DetailBuilder.RegisterInstancedCustomPropertyTypeLayout( FOpenColorIODisplayView::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([ConfigurationObjectHandle] { return FOpenColorIODisplayViewCustomization::MakeInstance(ConfigurationObjectHandle); }))
```

<a id="sym-130319"></a>

## FOpenColorIOConfigurationCustomization::CustomizeDetails::__anon2360173d0102

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 99 · function

```
FOpenColorIOConfigurationCustomization::CustomizeDetails::__anon2360173d0102()
```

Лямбда AST · строки 99–107

```
98 Захват лямбды — [Objects]
100 Если (UOpenColorIOConfiguration* OpenColorIOConfig = Cast<UOpenColorIOConfiguration>(Objects[0].Get()))
102   Вызывает OpenColorIOWrapper::ClearAllCaches()
104   Вызывает OpenColorIOConfig->ReloadExistingColorspaces(true)
106 Возвращает FReply::Handled()
```

<a id="sym-130320"></a>

## FOpenColorIOConfigurationCustomization::CustomizeDetails::__anon2360173d0202

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 114 · function

```
FOpenColorIOConfigurationCustomization::CustomizeDetails::__anon2360173d0202
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [ConfigurationObjectHandle]
114 Возвращает FOpenColorIOColorSpaceCustomization::MakeInstance(ConfigurationObjectHandle)
```

<a id="sym-130321"></a>

## FOpenColorIOConfigurationCustomization::CustomizeDetails::__anon2360173d0302

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 118 · function

```
FOpenColorIOConfigurationCustomization::CustomizeDetails::__anon2360173d0302
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [ConfigurationObjectHandle]
118 Возвращает FOpenColorIODisplayViewCustomization::MakeInstance(ConfigurationObjectHandle)
```

<a id="sym-130322"></a>

## FOpenColorIOConfigurationCustomization::OnConfigTypeChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 121 · function

```
void FOpenColorIOConfigurationCustomization::OnConfigTypeChanged(TSharedPtr<FString> InValue,ESelectInfo::Type InSelectInfo)
```

AST · строки 121–172

```
123 Если (InSelectInfo == ESelectInfo::Direct)
125   Завершает вызов без значения
128 Записывает в CurrentConfigType значение InValue
130 Если (ConfigurationFilePropertyHandle.IsValid() && InValue.IsValid())
132   Если (FStructProperty* StructProperty = CastField<FStructProperty>(ConfigurationFilePropertyHandle->GetProperty()))
134     Объявляет — TArray<void*> RawData;
135     Вызывает ConfigurationFilePropertyHandle->AccessRawData(RawData)
137     Объявляет — FFilePath* PreviousFilePath = nullptr;
138     Если (!RawData.IsEmpty())
140       Записывает в PreviousFilePath значение reinterpret_cast<FFilePath*>(RawData[0])
143     Если (PreviousFilePath)
145       Объявляет — FFilePath NewFilePath;
147       Если (InValue->Equals(*ConfigTypes.Last()))
150         Записывает в NewFilePath.FilePath значение TEXT("")
152       Иначе
154         Перебор — for (const TPair<FString, FString>& Pair : CachedConfigNamePairs)
156           Если (InValue->Equals(Pair.Value))
158             Записывает в NewFilePath.FilePath значение Pair.Key
159             Вызывает NewFilePath.FilePath.InsertAt(0, TEXT("ocio://"))
160             Выходит из ближайшего цикла или switch — break;
165       Объявляет — FString TextValue;
166       Вызывает StructProperty->Struct->ExportText(TextValue, &NewFilePath, PreviousFilePath, nullptr, EPropertyPortFlags::PPF_None, nullptr)
168       Вызывает ensure(ConfigurationFilePropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-130323"></a>

## FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 174 · function

```
void FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged()
```

AST · строки 174–220

```
176 Объявляет — bool bUpdated = false;
178 Если (ConfigurationFilePropertyHandle && ConfigurationFilePropertyHandle->IsValidHandle())
180   Объявляет — FFilePath* CurrentFilePath = nullptr;
183   Объявляет — TArray<void*> RawData;
184   Вызывает ConfigurationFilePropertyHandle->AccessRawData(RawData)
185   Если (!RawData.IsEmpty())
187     Записывает в CurrentFilePath значение reinterpret_cast<FFilePath*>(RawData[0])
190   Если (CurrentFilePath != nullptr)
192     Объявляет — FString ResolvedPath = FOpenColorIOWrapperConfig::ResolveConfigPath(*CurrentFilePath->FilePath);
193     Вызывает ResolvedPath.RemoveFromStart(TEXT("ocio://"))
195     Если (const FString* UIName = CachedConfigNamePairs.Find(ResolvedPath))
197       Объявляет — const TSharedPtr<FString>* FoundType = ConfigTypes.FindByPredicate([UIName](const TSharedPtr<FString>& InValue) -> bool { return InValue.IsValid() ? InValue->Equals(*UIName) : false; });
202       Если (FoundType)
204         Записывает в CurrentConfigType значение *FoundType
205         Записывает в bUpdated значение true
211 Если (!bUpdated)
213   Записывает в CurrentConfigType значение ConfigTypes.Last()
216 Если (TypeCombo.IsValid())
218   Вызывает TypeCombo->SetSelectedItem(CurrentConfigType)
```

<a id="sym-130324"></a>

## FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged::__anon2360173d0402

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 198 · function

```
bool FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged::__anon2360173d0402(const TSharedPtr<FString>& InValue)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [UIName]
199 Возвращает InValue.IsValid() ? InValue->Equals(*UIName) : false
```

<a id="sym-130325"></a>

## FOpenColorIOConfigurationCustomization::MakeConfigTypeWidget

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 222 · function

```
TSharedRef<SWidget> FOpenColorIOConfigurationCustomization::MakeConfigTypeWidget(TSharedPtr<FString> InOption)
```

AST · строки 222–225

```
224 Возвращает SNew(STextBlock).Text(FText::FromString(*InOption))
```

<a id="sym-130326"></a>

## FOpenColorIOConfigurationCustomization::GetCurrentConfigTypeLabel

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.cpp, строка 227 · function

```
FText FOpenColorIOConfigurationCustomization::GetCurrentConfigTypeLabel() const
```

AST · строки 227–235

```
229 Если (CurrentConfigType.IsValid())
231   Возвращает FText::FromString(*CurrentConfigType)
234 Возвращает LOCTEXT("Invalid", "Invalid")
```

<a id="sym-130327"></a>

## FOpenColorIOConfigurationCustomization::MakeInstance

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.h, строка 20 · function

```
TSharedRef<IDetailCustomization> FOpenColorIOConfigurationCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FOpenColorIOConfigurationCustomization>()
```

<a id="sym-130328"></a>

## FOpenColorIOConfigurationCustomization::CustomizeDetails

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.h, строка 25 · prototype

```
void FOpenColorIOConfigurationCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0131.md#sym-130318)

<a id="sym-130329"></a>

## FOpenColorIOConfigurationCustomization::OnConfigTypeChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.h, строка 30 · prototype

```
void FOpenColorIOConfigurationCustomization::OnConfigTypeChanged(TSharedPtr<FString> InValue,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0131.md#sym-130322)

Комментарий исходника

```
Callback for when the config type changes.
```

<a id="sym-130330"></a>

## FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.h, строка 33 · prototype

```
void FOpenColorIOConfigurationCustomization::OnConfigurationFileChanged()
```

[Разбор связанной реализации](symbols-0131.md#sym-130323)

Комментарий исходника

```
Callback for when the configuration file path changes.
```

<a id="sym-130331"></a>

## FOpenColorIOConfigurationCustomization::MakeConfigTypeWidget

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.h, строка 36 · prototype

```
TSharedRef<SWidget> FOpenColorIOConfigurationCustomization::MakeConfigTypeWidget(TSharedPtr<FString> InOption)
```

[Разбор связанной реализации](symbols-0131.md#sym-130325)

Комментарий исходника

```
Create the config type widget.
```

<a id="sym-130332"></a>

## FOpenColorIOConfigurationCustomization::GetCurrentConfigTypeLabel

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOConfigurationCustomization.h, строка 39 · prototype

```
FText FOpenColorIOConfigurationCustomization::GetCurrentConfigTypeLabel() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130326)

Комментарий исходника

```
Get the current config type label.
```

<a id="sym-130333"></a>

## UOpenColorIOEditorBlueprintLibrary::SetActiveViewportConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorBlueprintLibrary.cpp, строка 16 · function

```
void UOpenColorIOEditorBlueprintLibrary::SetActiveViewportConfiguration(const FOpenColorIODisplayConfiguration & InConfiguration)
```

AST · строки 16–21

```
18 Объявляет — FOpenColorIOEditorModule& OpenColorIOEditorModule = FModuleManager::LoadModuleChecked<FOpenColorIOEditorModule>("OpenColorIOEditor");
20 Вызывает OpenColorIOEditorModule.SetActiveViewportConfiguration(InConfiguration)
```

<a id="sym-130334"></a>

## UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToColor

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorBlueprintLibrary.cpp, строка 23 · function

```
bool UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToColor(const FOpenColorIOColorConversionSettings & ConversionSettings,const FLinearColor & InColor,FLinearColor & OutColor)
```

AST · строки 23–33

```
25 Если (IsValid(ConversionSettings.ConfigurationSource))
27   Записывает в OutColor значение InColor
29   Возвращает ConversionSettings.ConfigurationSource->TransformColor(ConversionSettings, OutColor)
32 Возвращает false
```

<a id="sym-130335"></a>

## UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToTexture

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorBlueprintLibrary.cpp, строка 35 · function

```
bool UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToTexture(const FOpenColorIOColorConversionSettings & ConversionSettings,UTexture * InOutTexture)
```

AST · строки 35–43

```
37 Если (IsValid(InOutTexture))
39   Возвращает ApplyColorSpaceTransformToTextureCompressed(ConversionSettings, InOutTexture->CompressionSettings, InOutTexture)
42 Возвращает false
```

<a id="sym-130336"></a>

## UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToTextureCompressed

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorBlueprintLibrary.cpp, строка 45 · function

```
bool UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToTextureCompressed(const FOpenColorIOColorConversionSettings & ConversionSettings,TextureCompressionSettings TargetCompression,UTexture * InOutTexture)
```

AST · строки 45–70

```
47 Если (IsValid(InOutTexture) && IsValid(ConversionSettings.ConfigurationSource))
49   Объявляет — FImage ImageMip0;
50   Если (InOutTexture->Source.GetMipImage(ImageMip0, 0))
52     Объявляет — bool bTransformSucceeded = ConversionSettings.ConfigurationSource->TransformImage(ConversionSettings, ImageMip0);
53     Если (bTransformSucceeded)
55       Вызывает InOutTexture->PreEditChange(nullptr)
56       Объявляет — void* TargetData = InOutTexture->Source.LockMip(0);
57       Вызывает FMemory::Memcpy(TargetData, ImageMip0.RawData.GetData(), ImageMip0.GetImageSizeBytes())
58       Вызывает InOutTexture->Source.UnlockMip(0)
59       Записывает в InOutTexture->CompressionSettings значение TargetCompression
60       Вызывает InOutTexture->PostEditChange()
62       Вызывает FTextureCompilingManager::Get().FinishCompilation({ InOutTexture })
64       Возвращает true
69 Возвращает false
```

<a id="sym-130337"></a>

## LLM_DEFINE_TAG

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 27 · prototype

```
LLM_DEFINE_TAG(OpenColorIO_OpenColorIOEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-130338"></a>

## DEFINE_LOG_CATEGORY

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogOpenColorIOEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-130339"></a>

## FOpenColorIOEditorModule::StartupModule

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 33 · function

```
void FOpenColorIOEditorModule::StartupModule()
```

AST · строки 33–47

```
35 Вызывает LLM_SCOPE_BYTAG(OpenColorIO_OpenColorIOEditor)
37 Вызывает FWorldDelegates::OnPreWorldInitialization.AddRaw(this, &FOpenColorIOEditorModule::OnWorldInit)
38 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FOpenColorIOEditorModule::OnEngineLoopInitComplete)
40 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
41 Вызывает AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
43 Вызывает RegisterCustomizations()
44 Вызывает RegisterStyle()
45 Вызывает RegisterViewMenuExtension()
46 Вызывает RegisterSettings()
```

<a id="sym-130340"></a>

## FOpenColorIOEditorModule::ShutdownModule

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 49 · function

```
void FOpenColorIOEditorModule::ShutdownModule()
```

AST · строки 49–61

```
51 Вызывает LLM_SCOPE_BYTAG(OpenColorIO_OpenColorIOEditor)
53 Вызывает UnregisterSettings()
54 Вызывает UnregisterViewMenuExtension()
55 Вызывает UnregisterStyle()
56 Вызывает UnregisterCustomizations()
58 Вызывает CleanFeatureLevelDelegate()
59 Вызывает FWorldDelegates::OnPreWorldInitialization.RemoveAll(this)
60 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
```

<a id="sym-130341"></a>

## FOpenColorIOEditorModule::SetActiveViewportConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 63 · function

```
void FOpenColorIOEditorModule::SetActiveViewportConfiguration(const FOpenColorIODisplayConfiguration & InConfiguration)
```

Передаёт управление OnDisplayConfigurationChanged с аргументами InConfiguration. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает OnDisplayConfigurationChanged(InConfiguration)
```

<a id="sym-130342"></a>

## FOpenColorIOEditorModule::RegisterCustomizations

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 68 · function

```
void FOpenColorIOEditorModule::RegisterCustomizations()
```

AST · строки 68–73

```
70 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
71 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FOpenColorIOColorConversionSettings::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FOpenColorIOColorConversionSettingsCustomization::MakeInstance))
72 Вызывает PropertyModule.RegisterCustomClassLayout(UOpenColorIOConfiguration::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FOpenColorIOConfigurationCustomization::MakeInstance))
```

<a id="sym-130343"></a>

## FOpenColorIOEditorModule::UnregisterCustomizations

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 75 · function

```
void FOpenColorIOEditorModule::UnregisterCustomizations()
```

AST · строки 75–85

```
77 Если (UObjectInitialized() == true)
79   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
80   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(UOpenColorIOConfiguration::StaticClass()->GetFName())
81   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FOpenColorIOColorSpace::StaticStruct()->GetFName())
82   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FOpenColorIODisplayView::StaticStruct()->GetFName())
83   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FOpenColorIOColorConversionSettings::StaticStruct()->GetFName())
```

<a id="sym-130344"></a>

## FOpenColorIOEditorModule::RegisterSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 87 · function

```
void FOpenColorIOEditorModule::RegisterSettings()
```

AST · строки 87–96

```
89 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
91   Вызывает SettingsModule->RegisterSettings("Editor", "Plugins", "OpenColorIO Editor", LOCTEXT("OpenColorIOSettingsName", "OpenColorIO Editor"), LOCTEXT("OpenColorIOSettingsDescription", "Configure default viewports settings for OpenColorIO."), GetMutableDefault<UOpenColorIODefaultViewportSettings>())
```

<a id="sym-130345"></a>

## FOpenColorIOEditorModule::UnregisterSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 98 · function

```
void FOpenColorIOEditorModule::UnregisterSettings()
```

AST · строки 98–104

```
100 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
102   Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "OpenColorIO Editor")
```

<a id="sym-130346"></a>

## FOpenColorIOEditorModule::OnWorldInit

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 106 · function

```
void FOpenColorIOEditorModule::OnWorldInit(UWorld * InWorld,const UWorld::InitializationValues InInitializationValues)
```

AST · строки 106–117

```
108 Вызывает LLM_SCOPE_BYTAG(OpenColorIO_OpenColorIOEditor)
109 Если (InWorld && InWorld->WorldType == EWorldType::Editor)
111   Вызывает CleanFeatureLevelDelegate()
112   Записывает в EditorWorld значение MakeWeakObjectPtr(InWorld)
114   Объявляет — FOnFeatureLevelChanged::FDelegate FeatureLevelChangedDelegate = FOnFeatureLevelChanged::FDelegate::CreateRaw(this, &FOpenColorIOEditorModule::OnLevelEditorFeatureLevelChanged);
115   Записывает в FeatureLevelChangedDelegateHandle значение EditorWorld->AddOnFeatureLevelChangedHandler(FeatureLevelChangedDelegate)
```

<a id="sym-130347"></a>

## FOpenColorIOEditorModule::OnLevelEditorFeatureLevelChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 119 · function

```
void FOpenColorIOEditorModule::OnLevelEditorFeatureLevelChanged(ERHIFeatureLevel::Type InFeatureLevel)
```

Передаёт управление UOpenColorIOColorTransform::AllColorTransformsCacheResourceShadersForRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает UOpenColorIOColorTransform::AllColorTransformsCacheResourceShadersForRendering()
```

<a id="sym-130348"></a>

## FOpenColorIOEditorModule::CleanFeatureLevelDelegate

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 124 · function

```
void FOpenColorIOEditorModule::CleanFeatureLevelDelegate()
```

AST · строки 124–136

```
126 Если (FeatureLevelChangedDelegateHandle.IsValid())
128   Объявляет — UWorld* RegisteredWorld = EditorWorld.Get();
129   Если (RegisteredWorld)
131     Вызывает RegisteredWorld->RemoveOnFeatureLevelChangedHandler(FeatureLevelChangedDelegateHandle)
134   Вызывает FeatureLevelChangedDelegateHandle.Reset()
```

<a id="sym-130349"></a>

## FOpenColorIOEditorModule::RegisterStyle

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 138 · function

```
void FOpenColorIOEditorModule::RegisterStyle()
```

AST · строки 138–159

```
140 Операция — #define IMAGE_BRUSH_SVG(RelativePath, ...) FSlateVectorImageBrush(StyleInstance->RootToContentDir(RelativePath, TEXT(".svg")), __VA_ARGS__)
142 Записывает в StyleInstance значение MakeUnique<FSlateStyleSet>("OpenColorIOStyle")
144 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("OpenColorIO"));
145 Если (Plugin.IsValid())
147   Вызывает StyleInstance->SetContentRoot(FPaths::Combine(Plugin->GetContentDir(), TEXT("Editor/Icons")))
150 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
151 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
153 Вызывает StyleInstance->Set("ClassThumbnail.OpenColorIOConfiguration", new IMAGE_BRUSH_SVG("OpenColorIOConfiguration_64", Icon64x64))
154 Вызывает StyleInstance->Set("ClassIcon.OpenColorIOConfiguration", new IMAGE_BRUSH_SVG("OpenColorIOConfiguration_16", Icon16x16))
156 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance.Get())
158 Операция — #undef IMAGE_BRUSH
```

<a id="sym-130350"></a>

## FOpenColorIOEditorModule::UnregisterStyle

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 161 · function

```
void FOpenColorIOEditorModule::UnregisterStyle()
```

AST · строки 161–165

```
163 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance.Get())
164 Вызывает StyleInstance.Reset()
```

<a id="sym-130351"></a>

## FOpenColorIOEditorModule::RegisterViewMenuExtension

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 167 · function

```
void FOpenColorIOEditorModule::RegisterViewMenuExtension()
```

AST · строки 167–180

```
170 Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScoped(this);
172 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelViewportToolBar.View");
173 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection( "ColorManagement", LOCTEXT("ColorManagement_Label", "Color Management"));
175 Вызывает Section.AddSubMenu("OCIODisplaySubMenu", LOCTEXT("OCIODisplaySubMenu_Label", "OCIO Display"), LOCTEXT("OCIODisplaySubMenu_ToolTip", "Configure the viewport to use an OCIO display configuration"), FNewToolMenuDelegate::CreateRaw(this, &FOpenColorIOEditorModule::AddOpenColorIODisplaySubMenu), false)
```

<a id="sym-130352"></a>

## FOpenColorIOEditorModule::UnregisterViewMenuExtension

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 182 · function

```
void FOpenColorIOEditorModule::UnregisterViewMenuExtension()
```

AST · строки 182–190

```
184 Если (UObjectInitialized() == true)
187   Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
188   Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-130353"></a>

## FOpenColorIOEditorModule::AddOpenColorIODisplaySubMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 192 · function

```
void FOpenColorIOEditorModule::AddOpenColorIODisplaySubMenu(UToolMenu * Menu)
```

AST · строки 192–229

```
196 Записывает в Menu->bSearchable значение false
198 Объявляет — FToolMenuSection& Section = Menu->AddDynamicSection("DynamicDisplayConfiguration", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* DynamicSectionMenu) -> void { // Viewport menu was clicked, get which one was hit FViewport* CurrentViewport = GEditor->GetActiveViewport(); // If no viewport has yet been set, we have nothing more to do. if (!CurrentViewport) { return; } // Make sure we know about that viewport TrackNewViewportIfRequired(CurrentViewport); // Fetch configuration for this viewport. If none were made, we'll populate UI with default values const FOpenColorIODisplayConfiguration& Configuration = IOpenColorIOModule::Get().GetDisplayManager().FindOrAddDisplayConfiguration(CurrentViewport->GetClient()); // Add OCIO display section FToolMenuSection& Section = DynamicSectionMenu->AddSection( "DisplayConfiguration", LOCTEXT("DisplayConfiguration_Label", "Display Configuration")); Section.AddEntry(FToolMenuEntry::InitWidget("DisplayConfigurationWidget", SNew(SOpenColorIODisplay) .Viewport(CurrentViewport) .InitialConfiguration(Configuration) .OnConfigurationChanged(FOnDisplayConfigurationChanged::CreateRaw( this, &FOpenColorIOEditorModule::OnDisplayConfigurationChanged)), FText::GetEmpty(), // No Label true, // bNoIndent false)); // bSearchable }));
```

<a id="sym-130354"></a>

## FOpenColorIOEditorModule::AddOpenColorIODisplaySubMenu::__anone3b250b90102

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 199 · function

```
void FOpenColorIOEditorModule::AddOpenColorIODisplaySubMenu::__anone3b250b90102(UToolMenu* DynamicSectionMenu)
```

Лямбда AST · строки 199–228

```
199 Захват лямбды — [this]
201 Объявляет — FViewport* CurrentViewport = GEditor->GetActiveViewport();
204 Если (!CurrentViewport)
206   Завершает вызов без значения
210 Вызывает TrackNewViewportIfRequired(CurrentViewport)
213 Объявляет — const FOpenColorIODisplayConfiguration& Configuration = IOpenColorIOModule::Get().GetDisplayManager().FindOrAddDisplayConfiguration(CurrentViewport->GetClient());
217 Объявляет — FToolMenuSection& Section = DynamicSectionMenu->AddSection( "DisplayConfiguration", LOCTEXT("DisplayConfiguration_Label", "Display Configuration"));
219 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("DisplayConfigurationWidget", SNew(SOpenColorIODisplay) .Viewport(CurrentViewport) .InitialConfiguration(Configuration) .OnConfigurationChanged(FOnDisplayConfigurationChanged::CreateRaw( this, &FOpenColorIOEditorModule::OnDisplayConfigurationChanged)), FText::GetEmpty(), // No Label true, // bNoIndent false))
```

<a id="sym-130355"></a>

## FOpenColorIOEditorModule::OnDisplayConfigurationChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 231 · function

```
void FOpenColorIOEditorModule::OnDisplayConfigurationChanged(const FOpenColorIODisplayConfiguration & NewConfiguration)
```

AST · строки 231–238

```
234 Объявляет — FViewport* CurrentViewport = GEditor->GetActiveViewport();
235 Объявляет — FOpenColorIODisplayConfiguration& Configuration = IOpenColorIOModule::Get().GetDisplayManager().FindOrAddDisplayConfiguration(CurrentViewport->GetClient());
236 Записывает в Configuration значение NewConfiguration
237 Вызывает CurrentViewport->Invalidate()
```

<a id="sym-130356"></a>

## FOpenColorIOEditorModule::OnLevelViewportClientListChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 240 · function

```
void FOpenColorIOEditorModule::OnLevelViewportClientListChanged()
```

AST · строки 240–272

```
242 Объявляет — FOpenColorIODisplayManager& DisplayManager = IOpenColorIOModule::Get().GetDisplayManager();
244 Объявляет — const TArray<FLevelEditorViewportClient*> LevelViewportClients = GEditor->GetLevelViewportClients();
245 Цикл — for (auto It = ConfiguredViewports.CreateIterator(); It; ++It)
247   Объявляет — FViewportPair& ViewportData = *It;
253   Если (!LevelViewportClients.ContainsByPredicate([ViewportData](const FLevelEditorViewportClient* Other) { return Other == ViewportData.Key; }))
255     Объявляет — const FOpenColorIODisplayConfiguration* Configuration = DisplayManager.GetDisplayConfiguration(ViewportData.Key);
256     Если (Configuration)
258       Вызывает GetMutableDefault<UOpenColorIOLevelViewportSettings>()->SetViewportSettings(ViewportData.Value, *Configuration)
259       Вызывает GetMutableDefault<UOpenColorIOLevelViewportSettings>()->SaveConfig()
260       Вызывает DisplayManager.RemoveDisplayConfiguration(ViewportData.Key)
263     Вызывает It.RemoveCurrent()
268 Перебор — for (FLevelEditorViewportClient* LevelViewportClient : LevelViewportClients)
270   Вызывает SetupViewportDisplaySettings(LevelViewportClient)
```

<a id="sym-130357"></a>

## FOpenColorIOEditorModule::OnLevelViewportClientListChanged::__anone3b250b90202

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 253 · function

```
FOpenColorIOEditorModule::OnLevelViewportClientListChanged::__anone3b250b90202(const FLevelEditorViewportClient* Other)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — [ViewportData]
253 Возвращает Other == ViewportData.Key
```

<a id="sym-130358"></a>

## FOpenColorIOEditorModule::OnEngineLoopInitComplete

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 274 · function

```
void FOpenColorIOEditorModule::OnEngineLoopInitComplete()
```

AST · строки 274–279

```
276 Вызывает LLM_SCOPE_BYTAG(OpenColorIO_OpenColorIOEditor)
278 Вызывает GEditor->OnLevelViewportClientListChanged().AddRaw(this, &FOpenColorIOEditorModule::OnLevelViewportClientListChanged)
```

<a id="sym-130359"></a>

## FOpenColorIOEditorModule::SetupViewportDisplaySettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 281 · function

```
void FOpenColorIOEditorModule::SetupViewportDisplaySettings(FLevelEditorViewportClient * Client)
```

AST · строки 281–305

```
284 Если (!ConfiguredViewports.ContainsByPredicate([Client](const FViewportPair& Other) { return Other.Key == Client; }))
286   Объявляет — TSharedPtr<SLevelViewport> LevelViewport = StaticCastSharedPtr<SLevelViewport>(Client->GetEditorViewportWidget());
288   Если (LevelViewport.IsValid())
290     Объявляет — const FOpenColorIODisplayConfiguration* PresetConfig = GetDefault<UOpenColorIOLevelViewportSettings>()->GetViewportSettings(LevelViewport->GetConfigKey());
291     Если (PresetConfig)
294       Объявляет — FOpenColorIODisplayConfiguration& ViewportConfig = IOpenColorIOModule::Get().GetDisplayManager().FindOrAddDisplayConfiguration(Client);
297       Записывает в ViewportConfig значение *PresetConfig
300       Объявляет — FViewportPair NewEntry(Client, LevelViewport->GetConfigKey());
301       Вызывает ConfiguredViewports.Emplace(MoveTemp(NewEntry))
```

<a id="sym-130360"></a>

## FOpenColorIOEditorModule::SetupViewportDisplaySettings::__anone3b250b90302

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 284 · function

```
FOpenColorIOEditorModule::SetupViewportDisplaySettings::__anone3b250b90302(const FViewportPair& Other)
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [Client]
284 Возвращает Other.Key == Client
```

<a id="sym-130361"></a>

## FOpenColorIOEditorModule::TrackNewViewportIfRequired

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 307 · function

```
void FOpenColorIOEditorModule::TrackNewViewportIfRequired(FViewport * Viewport)
```

AST · строки 307–326

```
309 Если (!ConfiguredViewports.ContainsByPredicate([Viewport](const FViewportPair& Other) { return Other.Key == Viewport->GetClient(); }))
312   Объявляет — const TArray<FLevelEditorViewportClient*> LevelViewportClients = GEditor->GetLevelViewportClients();
313   Объявляет — FLevelEditorViewportClient* const* AssociatedClient = LevelViewportClients.FindByPredicate([Viewport](const FLevelEditorViewportClient* Other) { return Other == Viewport->GetClient(); });
315   Если (AssociatedClient)
317     Объявляет — FLevelEditorViewportClient* Client = *AssociatedClient;
318     Объявляет — TSharedPtr<SLevelViewport> LevelViewport = StaticCastSharedPtr<SLevelViewport>(Client->GetEditorViewportWidget());
319     Если (LevelViewport.IsValid())
321       Объявляет — FViewportPair NewEntry(Client, LevelViewport->GetConfigKey());
322       Вызывает ConfiguredViewports.Emplace(MoveTemp(NewEntry))
```

<a id="sym-130362"></a>

## FOpenColorIOEditorModule::TrackNewViewportIfRequired::__anone3b250b90402

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 309 · function

```
FOpenColorIOEditorModule::TrackNewViewportIfRequired::__anone3b250b90402(const FViewportPair& Other)
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [Viewport]
309 Возвращает Other.Key == Viewport->GetClient()
```

<a id="sym-130363"></a>

## FOpenColorIOEditorModule::TrackNewViewportIfRequired::__anone3b250b90502

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 313 · function

```
FOpenColorIOEditorModule::TrackNewViewportIfRequired::__anone3b250b90502(const FLevelEditorViewportClient* Other)
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [Viewport]
313 Возвращает Other == Viewport->GetClient()
```

<a id="sym-130364"></a>

## IMPLEMENT_MODULE

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.cpp, строка 328 · prototype

```
IMPLEMENT_MODULE(FOpenColorIOEditorModule,OpenColorIOEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-130365"></a>

## FOpenColorIOEditorModule::~FOpenColorIOEditorModule

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 25 · prototype

```
FOpenColorIOEditorModule::~FOpenColorIOEditorModule()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-130366"></a>

## FOpenColorIOEditorModule::StartupModule

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 28 · prototype

```
void FOpenColorIOEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0131.md#sym-130339)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-130367"></a>

## FOpenColorIOEditorModule::ShutdownModule

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 29 · prototype

```
void FOpenColorIOEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0131.md#sym-130340)

<a id="sym-130368"></a>

## FOpenColorIOEditorModule::SetActiveViewportConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 33 · prototype

```
void FOpenColorIOEditorModule::SetActiveViewportConfiguration(const FOpenColorIODisplayConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0131.md#sym-130341)

Комментарий исходника

```
Set a color transform display configuration on the active editor viewport.
```

<a id="sym-130369"></a>

## FOpenColorIOEditorModule::RegisterCustomizations

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 36 · prototype

```
void FOpenColorIOEditorModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0131.md#sym-130342)

<a id="sym-130370"></a>

## FOpenColorIOEditorModule::UnregisterCustomizations

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 37 · prototype

```
void FOpenColorIOEditorModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-0131.md#sym-130343)

<a id="sym-130371"></a>

## FOpenColorIOEditorModule::RegisterSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 38 · prototype

```
void FOpenColorIOEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0131.md#sym-130344)

<a id="sym-130372"></a>

## FOpenColorIOEditorModule::UnregisterSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 39 · prototype

```
void FOpenColorIOEditorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0131.md#sym-130345)

<a id="sym-130373"></a>

## FOpenColorIOEditorModule::OnWorldInit

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 41 · prototype

```
void FOpenColorIOEditorModule::OnWorldInit(UWorld * InWorld,const UWorld::InitializationValues InInitializationValues)
```

[Разбор связанной реализации](symbols-0131.md#sym-130346)

<a id="sym-130374"></a>

## FOpenColorIOEditorModule::OnLevelEditorFeatureLevelChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 42 · prototype

```
void FOpenColorIOEditorModule::OnLevelEditorFeatureLevelChanged(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-0131.md#sym-130347)

<a id="sym-130375"></a>

## FOpenColorIOEditorModule::CleanFeatureLevelDelegate

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 43 · prototype

```
void FOpenColorIOEditorModule::CleanFeatureLevelDelegate()
```

[Разбор связанной реализации](symbols-0131.md#sym-130348)

<a id="sym-130376"></a>

## FOpenColorIOEditorModule::RegisterStyle

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 44 · prototype

```
void FOpenColorIOEditorModule::RegisterStyle()
```

[Разбор связанной реализации](symbols-0131.md#sym-130349)

<a id="sym-130377"></a>

## FOpenColorIOEditorModule::UnregisterStyle

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 45 · prototype

```
void FOpenColorIOEditorModule::UnregisterStyle()
```

[Разбор связанной реализации](symbols-0131.md#sym-130350)

<a id="sym-130378"></a>

## FOpenColorIOEditorModule::RegisterViewMenuExtension

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 48 · prototype

```
void FOpenColorIOEditorModule::RegisterViewMenuExtension()
```

[Разбор связанной реализации](symbols-0131.md#sym-130351)

Комментарий исходника

```
Registers and configure display look configuration in the View menu
```

<a id="sym-130379"></a>

## FOpenColorIOEditorModule::UnregisterViewMenuExtension

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 49 · prototype

```
void FOpenColorIOEditorModule::UnregisterViewMenuExtension()
```

[Разбор связанной реализации](symbols-0131.md#sym-130352)

<a id="sym-130380"></a>

## FOpenColorIOEditorModule::AddOpenColorIODisplaySubMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 50 · prototype

```
void FOpenColorIOEditorModule::AddOpenColorIODisplaySubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0131.md#sym-130353)

<a id="sym-130381"></a>

## FOpenColorIOEditorModule::OnDisplayConfigurationChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 53 · prototype

```
void FOpenColorIOEditorModule::OnDisplayConfigurationChanged(const FOpenColorIODisplayConfiguration & NewConfiguration)
```

[Разбор связанной реализации](symbols-0131.md#sym-130355)

Комментарий исходника

```
Callback when a configuration has changed to update the display manager of a new configuration
```

<a id="sym-130382"></a>

## FOpenColorIOEditorModule::OnLevelViewportClientListChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 56 · prototype

```
void FOpenColorIOEditorModule::OnLevelViewportClientListChanged()
```

[Разбор связанной реализации](symbols-0131.md#sym-130356)

Комментарий исходника

```
Callback when Level viewport list changed to be able to remove a configured one
```

<a id="sym-130383"></a>

## FOpenColorIOEditorModule::OnEngineLoopInitComplete

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 59 · prototype

```
void FOpenColorIOEditorModule::OnEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0131.md#sym-130358)

Комментарий исходника

```
Callback when engine loop is done to be able to register ourselves to LevelViewport when editor is valid.
```

<a id="sym-130384"></a>

## FOpenColorIOEditorModule::SetupViewportDisplaySettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 62 · prototype

```
void FOpenColorIOEditorModule::SetupViewportDisplaySettings(FLevelEditorViewportClient * Client)
```

[Разбор связанной реализации](symbols-0131.md#sym-130359)

Комментарий исходника

```
Verify in settings if a viewport's identifier is pre-configured and add it if yes
```

<a id="sym-130385"></a>

## FOpenColorIOEditorModule::TrackNewViewportIfRequired

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorModule.h, строка 65 · prototype

```
void FOpenColorIOEditorModule::TrackNewViewportIfRequired(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0131.md#sym-130361)

Комментарий исходника

```
Creates a new ViewportData entry if none exist for the given one
```

<a id="sym-130386"></a>

## UOpenColorIOLevelViewportSettings::GetViewportSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.cpp, строка 12 · function

```
const FOpenColorIODisplayConfiguration * UOpenColorIOLevelViewportSettings::GetViewportSettings(FName ViewportIdentifier) const
```

AST · строки 12–33

```
14 Объявляет — const FPerViewportDisplaySettingPair* Pair = ViewportsSettings.FindByPredicate([ViewportIdentifier](const FPerViewportDisplaySettingPair& Other) { return Other.ViewportIdentifier == ViewportIdentifier; });
19 Если (Pair)
21   Возвращает &Pair->DisplayConfiguration
24 Объявляет — const UOpenColorIODefaultViewportSettings* DefaultViewportSettings = GetDefault<UOpenColorIODefaultViewportSettings>();
26 Если (DefaultViewportSettings->DefaultDisplayConfiguration.bIsEnabled)
29   Возвращает &DefaultViewportSettings->DefaultDisplayConfiguration
32 Возвращает nullptr
```

<a id="sym-130387"></a>

## UOpenColorIOLevelViewportSettings::GetViewportSettings::__anoncbc4fe640102

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.cpp, строка 15 · function

```
UOpenColorIOLevelViewportSettings::GetViewportSettings::__anoncbc4fe640102(const FPerViewportDisplaySettingPair& Other)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [ViewportIdentifier]
16 Возвращает Other.ViewportIdentifier == ViewportIdentifier
```

<a id="sym-130388"></a>

## UOpenColorIOLevelViewportSettings::PostInitProperties

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.cpp, строка 35 · function

```
void UOpenColorIOLevelViewportSettings::PostInitProperties()
```

AST · строки 35–72

```
37 Вызывает Super::PostInitProperties()
41 Если (GConfig && FPaths::FileExists(GEditorPerProjectIni))
43   Объявляет — const TCHAR* SectionName = TEXT("/Script/OpenColorIOEditor.OpenColorIOLevelViewportSettings");
45   Если (GConfig->DoesSectionExist(SectionName, GEditorPerProjectIni))
47     Вызывает LoadConfig(UOpenColorIOLevelViewportSettings::StaticClass(), *GEditorPerProjectIni)
49     Вызывает SaveConfig()
51     Вызывает GConfig->EmptySection(SectionName, *GEditorPerProjectIni)
53     Вызывает UE_LOGF(LogOpenColorIOEditor, Warning, "Migrated EditorPerProjectUserSettings OpenColorIO settings to plugin-specific config file: %ls.", *GetClass()->GetConfigName())
58 Вызывает ViewportsSettings.RemoveAll([](const FPerViewportDisplaySettingPair& ViewportSetting) { return !ViewportSetting.DisplayConfiguration.bIsEnabled && !ViewportSetting.DisplayConfiguration.ColorConfiguration.IsValid(); } )
64 Объявляет — const bool bEnforceForwardViewDirectionOnly = !GetDefault<UOpenColorIOSettings>()->bSupportInverseViewTransforms;
65 Если (bEnforceForwardViewDirectionOnly)
67   Перебор — for (FPerViewportDisplaySettingPair& ViewportSetting : ViewportsSettings)
69     Записывает в ViewportSetting.DisplayConfiguration.ColorConfiguration.DisplayViewDirection значение EOpenColorIOViewTransformDirection::Forward
```

<a id="sym-130389"></a>

## UOpenColorIOLevelViewportSettings::PostInitProperties::__anoncbc4fe640202

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.cpp, строка 59 · function

```
UOpenColorIOLevelViewportSettings::PostInitProperties::__anoncbc4fe640202(const FPerViewportDisplaySettingPair& ViewportSetting)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает !ViewportSetting.DisplayConfiguration.bIsEnabled && !ViewportSetting.DisplayConfiguration.ColorConfiguration.IsValid()
```

<a id="sym-130390"></a>

## UOpenColorIOLevelViewportSettings::SetViewportSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.cpp, строка 74 · function

```
void UOpenColorIOLevelViewportSettings::SetViewportSettings(FName ViewportIdentifier,const FOpenColorIODisplayConfiguration & Configuration)
```

AST · строки 74–101

```
76 Объявляет — auto FindMatchingViewportFn = [ViewportIdentifier](const FPerViewportDisplaySettingPair& Other) { return Other.ViewportIdentifier == ViewportIdentifier; };
81 Объявляет — const bool bRemoveConfiguration = !Configuration.bIsEnabled && !Configuration.ColorConfiguration.IsValid();
82 Объявляет — const UOpenColorIODefaultViewportSettings* DefaultViewportSettings = GetDefault<UOpenColorIODefaultViewportSettings>();
84 Если (bRemoveConfiguration || DefaultViewportSettings->DefaultDisplayConfiguration.Equals(Configuration))
87   Вызывает ViewportsSettings.RemoveAll(FindMatchingViewportFn)
89 Иначе
89   Если (FPerViewportDisplaySettingPair* Pair = ViewportsSettings.FindByPredicate(FindMatchingViewportFn))
91     Записывает в Pair->DisplayConfiguration значение Configuration
93   Иначе
96     Объявляет — FPerViewportDisplaySettingPair NewEntry;
97     Записывает в NewEntry.ViewportIdentifier значение ViewportIdentifier
98     Записывает в NewEntry.DisplayConfiguration значение Configuration
99     Вызывает ViewportsSettings.Emplace(MoveTemp(NewEntry))
```

<a id="sym-130391"></a>

## UOpenColorIOLevelViewportSettings::SetViewportSettings::__anoncbc4fe640302

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.cpp, строка 77 · function

```
UOpenColorIOLevelViewportSettings::SetViewportSettings::__anoncbc4fe640302(const FPerViewportDisplaySettingPair& Other)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [ViewportIdentifier]
78 Возвращает Other.ViewportIdentifier == ViewportIdentifier
```

<a id="sym-130392"></a>

## UOpenColorIODefaultViewportSettings::PostInitProperties

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.cpp, строка 103 · function

```
void UOpenColorIODefaultViewportSettings::PostInitProperties()
```

AST · строки 103–112

```
105 Вызывает Super::PostInitProperties()
107 Объявляет — const bool bEnforceForwardViewDirectionOnly = !GetDefault<UOpenColorIOSettings>()->bSupportInverseViewTransforms;
108 Если (bEnforceForwardViewDirectionOnly)
110   Записывает в DefaultDisplayConfiguration.ColorConfiguration.DisplayViewDirection значение EOpenColorIOViewTransformDirection::Forward
```

<a id="sym-130393"></a>

## UOpenColorIOLevelViewportSettings::PostInitProperties

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.h, строка 42 · prototype

```
void UOpenColorIOLevelViewportSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0131.md#sym-130388)

<a id="sym-130394"></a>

## UOpenColorIOLevelViewportSettings::GetViewportSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.h, строка 45 · prototype

```
const FOpenColorIODisplayConfiguration * UOpenColorIOLevelViewportSettings::GetViewportSettings(FName ViewportIdentifier) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130386)

Комментарий исходника

```
Returns setting associated with a given viewport identifier
```

<a id="sym-130395"></a>

## UOpenColorIOLevelViewportSettings::SetViewportSettings

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.h, строка 48 · prototype

```
void UOpenColorIOLevelViewportSettings::SetViewportSettings(FName ViewportIdentifier,const FOpenColorIODisplayConfiguration & Configuration)
```

[Разбор связанной реализации](symbols-0131.md#sym-130390)

Комментарий исходника

```
Add or Update settings for a given viewport identifier
```

<a id="sym-130396"></a>

## UOpenColorIODefaultViewportSettings::PostInitProperties

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/OpenColorIOEditorSettings.h, строка 64 · prototype

```
void UOpenColorIODefaultViewportSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0131.md#sym-130392)

<a id="sym-130397"></a>

## SOpenColorIOColorSpacePicker::Construct

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 19 · function

```
void SOpenColorIOColorSpacePicker::Construct(const FArguments & InArgs)
```

AST · строки 19–72

```
21 Записывает в Configuration значение InArgs._Config
22 Записывает в bIsDestination значение InArgs._IsDestination
23 Записывает в Selection значение InArgs._Selection
24 Записывает в SelectionRestriction значение InArgs._SelectionRestriction
25 Записывает в OnColorSpaceChanged значение InArgs._OnColorSpaceChanged
27 Записывает в SelectionButton значение SNew(SComboButton) .OnGetMenuContent_Lambda([this]() { return HandleColorSpaceComboButtonMenuContent(); }) .ContentPadding(FMargin(4.0, 2.0))
31 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(MakeAttributeLambda([this] { if (Selection.IsSet() && !Selection.Get().IsEmpty()) { return Selection.Get(); } return LOCTEXT("None", "<None>"); })) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SelectionButton.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SButton) .ContentPadding(0) .ToolTipText(LOCTEXT("ResetToDefaultToolTip", "Reset to Default")) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .OnClicked(this, &SOpenColorIOColorSpacePicker::OnResetToDefault) .Visibility(this, &SOpenColorIOColorSpacePicker::ShouldShowResetToDefaultButton) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ] ]
```

<a id="sym-130398"></a>

## SOpenColorIOColorSpacePicker::Construct::__anonba765b4e0102

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 28 · function

```
SOpenColorIOColorSpacePicker::Construct::__anonba765b4e0102()
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [this]
28 Возвращает HandleColorSpaceComboButtonMenuContent()
```

<a id="sym-130399"></a>

## SOpenColorIOColorSpacePicker::Construct::__anonba765b4e0202

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 40 · function

```
SOpenColorIOColorSpacePicker::Construct::__anonba765b4e0202
```

Лямбда AST · строки 40–47

```
39 Захват лямбды — [this]
41 Если (Selection.IsSet() && !Selection.Get().IsEmpty())
43   Возвращает Selection.Get()
46 Возвращает LOCTEXT("None", "<None>")
```

<a id="sym-130400"></a>

## SOpenColorIOColorSpacePicker::SetConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 74 · function

```
void SOpenColorIOColorSpacePicker::SetConfiguration(TWeakObjectPtr<UOpenColorIOConfiguration> NewConfiguration)
```

Выполняет присваивание Configuration из NewConfiguration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в Configuration значение NewConfiguration
```

<a id="sym-130401"></a>

## SOpenColorIOColorSpacePicker::SetCurrentColorSpace

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 79 · function

```
void SOpenColorIOColorSpacePicker::SetCurrentColorSpace(const FOpenColorIOColorSpace & NewColorSpace)
```

AST · строки 79–89

```
82 Вызывает OnColorSpaceChanged.ExecuteIfBound(NewColorSpace, {}, bIsDestination)
85 Если (SelectionButton.IsValid())
87   Вызывает SelectionButton->SetIsOpen(false)
```

<a id="sym-130402"></a>

## SOpenColorIOColorSpacePicker::SetCurrentDisplayView

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 91 · function

```
void SOpenColorIOColorSpacePicker::SetCurrentDisplayView(const FOpenColorIODisplayView & NewDisplayView)
```

AST · строки 91–101

```
94 Вызывает OnColorSpaceChanged.ExecuteIfBound({}, NewDisplayView, bIsDestination)
97 Если (SelectionButton.IsValid())
99   Вызывает SelectionButton->SetIsOpen(false)
```

<a id="sym-130403"></a>

## SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 103 · function

```
TSharedRef<SWidget> SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent()
```

AST · строки 103–217

```
105 Если (UOpenColorIOConfiguration* ConfigurationObject = Configuration.Get())
108   Объявляет — const bool bShouldCloseWindowAfterClosing = false;
109   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
111   Вызывает MenuBuilder.BeginSection("AvailableColorSpaces", LOCTEXT("AvailableColorSpaces", "Available Color Spaces"))
113   Объявляет — bool ColorSpaceAdded = false;
115   Цикл — for (int32 i = 0; i < ConfigurationObject->DesiredColorSpaces.Num(); ++i)
117     Объявляет — const FOpenColorIOColorSpace& ColorSpace = ConfigurationObject->DesiredColorSpaces[i];
118     Если (!ColorSpace.IsValid())
120       Переходит к следующей итерации — continue;
123     Объявляет — const FString ColorSpaceStr = ColorSpace.ToString();
124     Если (ColorSpaceStr == SelectionRestriction.Get())
126       Переходит к следующей итерации — continue;
129     Вызывает MenuBuilder.AddMenuEntry ( FText::FromString(ColorSpaceStr), FText::FromString(ColorSpace.Description), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, ColorSpace] { SetCurrentColorSpace(ColorSpace); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ColorSpaceStr] { return Selection.Get().ToString() == ColorSpaceStr; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
150     Записывает в ColorSpaceAdded значение true
153   Если (!ColorSpaceAdded)
155     Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("NoColorSpaceFound", "No available color spaces"), false, false)
158   Вызывает MenuBuilder.EndSection()
160   Если (bIsDestination)
162     Вызывает MenuBuilder.BeginSection("AvailableDisplayViews", LOCTEXT("AvailableDisplayViews", "Available Display-Views"))
164     Объявляет — bool DisplayViewAdded = false;
166     Цикл — for (int32 i = 0; i < ConfigurationObject->DesiredDisplayViews.Num(); ++i)
168       Объявляет — const FOpenColorIODisplayView& DisplayView = ConfigurationObject->DesiredDisplayViews[i];
169       Если (!DisplayView.IsValid())
171         Переходит к следующей итерации — continue;
174       Объявляет — const FString DisplayViewStr = DisplayView.ToString();
175       Если (DisplayViewStr == SelectionRestriction.Get())
177         Переходит к следующей итерации — continue;
180       Вызывает MenuBuilder.AddMenuEntry ( FText::FromString(DisplayViewStr), FText::FromString(DisplayView.Description), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, DisplayView] { SetCurrentDisplayView(DisplayView); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, DisplayViewStr] { return Selection.Get().ToString() == DisplayViewStr; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
201       Записывает в DisplayViewAdded значение true
204     Если (!DisplayViewAdded)
206       Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("NoDisplayViewFound", "No available display-view"), false, false)
209     Вызывает MenuBuilder.EndSection()
213   Возвращает MenuBuilder.MakeWidget()
216 Возвращает SNullWidget::NullWidget
```

<a id="sym-130404"></a>

## SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent::__anonba765b4e0302

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 137 · function

```
SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent::__anonba765b4e0302
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this, ColorSpace]
138 Вызывает SetCurrentColorSpace(ColorSpace)
```

<a id="sym-130405"></a>

## SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent::__anonba765b4e0402

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 142 · function

```
SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent::__anonba765b4e0402
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this, ColorSpaceStr]
143 Возвращает Selection.Get().ToString() == ColorSpaceStr
```

<a id="sym-130406"></a>

## SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent::__anonba765b4e0502

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 188 · function

```
SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent::__anonba765b4e0502
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [this, DisplayView]
189 Вызывает SetCurrentDisplayView(DisplayView)
```

<a id="sym-130407"></a>

## SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent::__anonba765b4e0602

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 193 · function

```
SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent::__anonba765b4e0602
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [this, DisplayViewStr]
194 Возвращает Selection.Get().ToString() == DisplayViewStr
```

<a id="sym-130408"></a>

## SOpenColorIOColorSpacePicker::OnResetToDefault

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 219 · function

```
FReply SOpenColorIOColorSpacePicker::OnResetToDefault()
```

AST · строки 219–231

```
222 Вызывает OnColorSpaceChanged.ExecuteIfBound({}, {}, bIsDestination)
225 Если (SelectionButton.IsValid())
227   Вызывает SelectionButton->SetIsOpen(false)
230 Возвращает FReply::Handled()
```

<a id="sym-130409"></a>

## SOpenColorIOColorSpacePicker::ShouldShowResetToDefaultButton

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.cpp, строка 233 · function

```
EVisibility SOpenColorIOColorSpacePicker::ShouldShowResetToDefaultButton() const
```

AST · строки 233–236

```
235 Возвращает (Selection.IsSet() && !Selection.Get().IsEmpty()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-130410"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 19 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnColorSpaceChanged,const FOpenColorIOColorSpace &,const FOpenColorIODisplayView &,bool)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorSpaceChanged,const FOpenColorIOColorSpace &,const FOpenColorIODisplayView &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-130411"></a>

## SOpenColorIOColorSpacePicker::SLATE_BEGIN_ARGS

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 38 · function

```
SOpenColorIOColorSpacePicker::SLATE_BEGIN_ARGS(SOpenColorIOColorSpacePicker)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-130412"></a>

## SOpenColorIOColorSpacePicker::Construct

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 47 · prototype

```
void SOpenColorIOColorSpacePicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0131.md#sym-130397)

<a id="sym-130413"></a>

## SOpenColorIOColorSpacePicker::SetConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 50 · prototype

```
void SOpenColorIOColorSpacePicker::SetConfiguration(TWeakObjectPtr<UOpenColorIOConfiguration> NewConfiguration)
```

[Разбор связанной реализации](symbols-0131.md#sym-130400)

Комментарий исходника

```
Update current configuration asset for this picker
```

<a id="sym-130414"></a>

## SOpenColorIOColorSpacePicker::SetCurrentColorSpace

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 55 · prototype

```
void SOpenColorIOColorSpacePicker::SetCurrentColorSpace(const FOpenColorIOColorSpace & NewColorSpace)
```

[Разбор связанной реализации](symbols-0131.md#sym-130401)

Комментарий исходника

```
Called when a selection has been made
```

<a id="sym-130415"></a>

## SOpenColorIOColorSpacePicker::SetCurrentDisplayView

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 56 · prototype

```
void SOpenColorIOColorSpacePicker::SetCurrentDisplayView(const FOpenColorIODisplayView & NewDisplayView)
```

[Разбор связанной реализации](symbols-0131.md#sym-130402)

<a id="sym-130416"></a>

## SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 59 · prototype

```
TSharedRef<SWidget> SOpenColorIOColorSpacePicker::HandleColorSpaceComboButtonMenuContent()
```

[Разбор связанной реализации](symbols-0131.md#sym-130403)

Комментарий исходника

```
Handles color space list menu creation
```

<a id="sym-130417"></a>

## SOpenColorIOColorSpacePicker::OnResetToDefault

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 62 · prototype

```
FReply SOpenColorIOColorSpacePicker::OnResetToDefault()
```

[Разбор связанной реализации](symbols-0131.md#sym-130408)

Комментарий исходника

```
Reset to default triggered in UI
```

<a id="sym-130418"></a>

## SOpenColorIOColorSpacePicker::ShouldShowResetToDefaultButton

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIOColorSpacePicker.h, строка 65 · prototype

```
EVisibility SOpenColorIOColorSpacePicker::ShouldShowResetToDefaultButton() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130409)

Комментарий исходника

```
Whether or not ResetToDefault button should be shown
```

<a id="sym-130419"></a>

## SOpenColorIODisplay::Construct

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 27 · function

```
void SOpenColorIODisplay::Construct(const FArguments & InArgs)
```

AST · строки 27–140

```
29 Записывает в Viewport значение InArgs._Viewport
30 Записывает в Configuration значение InArgs._InitialConfiguration
31 Записывает в OnDisplayConfigurationChanged значение InArgs._OnConfigurationChanged
32 Вызывает check(Viewport)
35 Объявляет — UToolMenu* Menu = UToolMenus::Get()->FindMenu(OpenColorIODisplayMenuUtils::DisplayConfigMenuName);
36 Если (Menu == nullptr)
38   Записывает в Menu значение UToolMenus::Get()->RegisterMenu(OpenColorIODisplayMenuUtils::DisplayConfigMenuName)
41 Вызывает check(Menu)
44 Объявляет — FToolMenuSection& Section = Menu->AddSection("DisplayConfiguration", FText::GetEmpty());
45 Вызывает Section.AddMenuEntry( "EnableDisplay", LOCTEXT("EnableDisplay_Label", "Enable Display"), LOCTEXT("EnableDisplay_ToolTip", "Toggle Display color conversion"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SOpenColorIODisplay::ToggleEnableDisplay), FCanExecuteAction::CreateRaw(this, &SOpenColorIODisplay::CanEnableDisplayConfiguration), FIsActionChecked::CreateRaw(this, &SOpenColorIODisplay::GetDisplayConfigurationState)), EUserInterfaceActionType::ToggleButton)
57 Вызывает Section.AddEntry(FToolMenuEntry::InitSubMenu( "OCIOAssetSelection", TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SOpenColorIODisplay::GetConfigurationText)), LOCTEXT("OCIOAssetSelection_Tooltip", "Select the asset from which color spaces will be fetched"), FNewToolMenuDelegate::CreateRaw(this, &SOpenColorIODisplay::SelectConfigSubMenu), FUIAction(), EUserInterfaceActionType::None ))
67 Записывает в TransformPicker[OCIO_Src] значение SNew(SOpenColorIOColorSpacePicker) .Config(Configuration.ColorConfiguration.ConfigurationSource) .Selection_Lambda([this]() { return FText::FromString(Configuration.ColorConfiguration.GetSourceString()); }) .SelectionRestriction_Lambda([this]() { return Configuration.ColorConfiguration.GetDestinationString(); }) .IsDestination(false) .OnColorSpaceChanged(FOnColorSpaceChanged::CreateSP(this, &SOpenColorIODisplay::OnSelectionChanged))
76 Записывает в TransformPicker[OCIO_Dst] значение SNew(SOpenColorIOColorSpacePicker) .Config(Configuration.ColorConfiguration.ConfigurationSource) .Selection_Lambda([this]() { return FText::FromString(Configuration.ColorConfiguration.GetDestinationString()); }) .SelectionRestriction_Lambda([this]() { return Configuration.ColorConfiguration.GetSourceString(); }) .IsDestination(true) .OnColorSpaceChanged(FOnColorSpaceChanged::CreateSP(this, &SOpenColorIODisplay::OnSelectionChanged))
85 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("SourceColor", TransformPicker[OCIO_Src].ToSharedRef(), FText::FromString(TEXT(" ")), false, false))
86 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("DestinationColor", TransformPicker[OCIO_Dst].ToSharedRef(), FText::FromString(TEXT(" ")), false, false))
88 Объявляет — const UOpenColorIOSettings* Settings = GetDefault<UOpenColorIOSettings>();
89 Если (Settings->bSupportInverseViewTransforms)
91   Объявляет — TSharedRef<SWidget> InvertCheckbox = SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { if (Configuration.ColorConfiguration.IsDisplayView()) { return Configuration.ColorConfiguration.DisplayViewDirection == EOpenColorIOViewTransformDirection::Inverse ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { Configuration.ColorConfiguration.DisplayViewDirection = (NewState == ECheckBoxState::Checked) ? EOpenColorIOViewTransformDirection::Inverse : EOpenColorIOViewTransformDirection::Forward; OnDisplayConfigurationChanged.ExecuteIfBound(Configuration); }) .IsEnabled_Lambda([this]() { return Configuration.ColorConfiguration.IsDisplayView(); });
112   Вызывает Section.AddEntry( FToolMenuEntry::InitWidget( "InvertViewTransform", InvertCheckbox, LOCTEXT("InvertViewTransform", "Invert View Transform") ))
121 Объявляет — TSharedRef<SWidget> Widget = UToolMenus::Get()->GenerateWidget(Menu);
122 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0) .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 4.f, 0.f) .VAlign(VAlign_Center) .AutoWidth() [ Widget ] ] ]
```

<a id="sym-130420"></a>

## SOpenColorIODisplay::Construct::__anon81631c5b0102

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 70 · function

```
SOpenColorIODisplay::Construct::__anon81631c5b0102()
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [this]
70 Возвращает FText::FromString(Configuration.ColorConfiguration.GetSourceString())
```

<a id="sym-130421"></a>

## SOpenColorIODisplay::Construct::__anon81631c5b0202

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 71 · function

```
SOpenColorIODisplay::Construct::__anon81631c5b0202()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Возвращает Configuration.ColorConfiguration.GetDestinationString()
```

<a id="sym-130422"></a>

## SOpenColorIODisplay::Construct::__anon81631c5b0302

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 79 · function

```
SOpenColorIODisplay::Construct::__anon81631c5b0302()
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Возвращает FText::FromString(Configuration.ColorConfiguration.GetDestinationString())
```

<a id="sym-130423"></a>

## SOpenColorIODisplay::Construct::__anon81631c5b0402

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 80 · function

```
SOpenColorIODisplay::Construct::__anon81631c5b0402()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Возвращает Configuration.ColorConfiguration.GetSourceString()
```

<a id="sym-130424"></a>

## SOpenColorIODisplay::Construct::__anon81631c5b0502

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 93 · function

```
ECheckBoxState SOpenColorIODisplay::Construct::__anon81631c5b0502()
```

Лямбда AST · строки 93–100

```
92 Захват лямбды — [this]
94 Если (Configuration.ColorConfiguration.IsDisplayView())
96   Возвращает Configuration.ColorConfiguration.DisplayViewDirection == EOpenColorIOViewTransformDirection::Inverse ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
99 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-130425"></a>

## SOpenColorIODisplay::Construct::__anon81631c5b0602

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 102 · function

```
SOpenColorIODisplay::Construct::__anon81631c5b0602(ECheckBoxState NewState)
```

Лямбда AST · строки 102–106

```
101 Захват лямбды — [this]
103 Записывает в Configuration.ColorConfiguration.DisplayViewDirection значение (NewState == ECheckBoxState::Checked) ? EOpenColorIOViewTransformDirection::Inverse : EOpenColorIOViewTransformDirection::Forward
105 Вызывает OnDisplayConfigurationChanged.ExecuteIfBound(Configuration)
```

<a id="sym-130426"></a>

## SOpenColorIODisplay::Construct::__anon81631c5b0702

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 108 · function

```
SOpenColorIODisplay::Construct::__anon81631c5b0702()
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [this]
109 Возвращает Configuration.ColorConfiguration.IsDisplayView()
```

<a id="sym-130427"></a>

## SOpenColorIODisplay::GetConfigurationText

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 142 · function

```
FText SOpenColorIODisplay::GetConfigurationText() const
```

AST · строки 142–152

```
144 Если (Configuration.ColorConfiguration.ConfigurationSource)
146   Возвращает FText::FromName(Configuration.ColorConfiguration.ConfigurationSource->GetFName())
148 Иначе
150   Возвращает LOCTEXT("OCIOAssetSelection_Label", "Select an OCIO Asset")
```

<a id="sym-130428"></a>

## SOpenColorIODisplay::SelectConfigSubMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 154 · function

```
void SOpenColorIODisplay::SelectConfigSubMenu(UToolMenu * Menu)
```

AST · строки 154–178

```
156 Объявляет — FAssetData CurrentAssetData = Configuration.ColorConfiguration.ConfigurationSource ? FAssetData(Configuration.ColorConfiguration.ConfigurationSource) : FAssetData();
158 Объявляет — TArray<const UClass*> ClassFilters;
159 Вызывает ClassFilters.Add(UOpenColorIOConfiguration::StaticClass())
161 Объявляет — FToolMenuSection& AssetSelectionMenu = Menu->AddSection("OCIOAssetSelection", LOCTEXT("OCIOAssetSelection_GenericLabel", "Asset selection"));
162 Записывает в ClassPicker значение PropertyCustomizationHelpers::MakeAssetPickerWithMenu( CurrentAssetData, Configuration.ColorConfiguration.ConfigurationSource != nullptr, false, ClassFilters, TArray<UFactory*>(), FOnShouldFilterAsset::CreateLambda([CurrentAssetData](const FAssetData& InAssetData) { return InAssetData == CurrentAssetData; }), FOnAssetSelected::CreateSP(this, &SOpenColorIODisplay::OnConfigSelected), FSimpleDelegate() )
173 Вызывает AssetSelectionMenu.AddEntry(FToolMenuEntry::InitWidget("OCIOAssetPickerWidget", ClassPicker.ToSharedRef(), FText::GetEmpty(), true, //NoIndent false))
```

<a id="sym-130429"></a>

## SOpenColorIODisplay::SelectConfigSubMenu::__anon81631c5b0802

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 168 · function

```
SOpenColorIODisplay::SelectConfigSubMenu::__anon81631c5b0802(const FAssetData& InAssetData)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [CurrentAssetData]
168 Возвращает InAssetData == CurrentAssetData
```

<a id="sym-130430"></a>

## SOpenColorIODisplay::OnConfigSelected

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 180 · function

```
void SOpenColorIODisplay::OnConfigSelected(const FAssetData & AssetData)
```

AST · строки 180–192

```
182 Вызывает FSlateApplication::Get().DismissMenuByWidget(ClassPicker.ToSharedRef())
184 Объявляет — UOpenColorIOConfiguration* NewConfig = Cast<UOpenColorIOConfiguration>(AssetData.GetAsset());
186 Вызывает Configuration.ColorConfiguration.Reset()
187 Записывает в Configuration.ColorConfiguration.ConfigurationSource значение NewConfig
188 Вызывает TransformPicker[OCIO_Src]->SetConfiguration(NewConfig)
189 Вызывает TransformPicker[OCIO_Dst]->SetConfiguration(NewConfig)
191 Вызывает OnDisplayConfigurationChanged.ExecuteIfBound(Configuration)
```

<a id="sym-130431"></a>

## SOpenColorIODisplay::ToggleEnableDisplay

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 194 · function

```
void SOpenColorIODisplay::ToggleEnableDisplay()
```

AST · строки 194–199

```
196 Записывает в Configuration.bIsEnabled значение !Configuration.bIsEnabled
198 Вызывает OnDisplayConfigurationChanged.ExecuteIfBound(Configuration)
```

<a id="sym-130432"></a>

## SOpenColorIODisplay::CanEnableDisplayConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 201 · function

```
bool SOpenColorIODisplay::CanEnableDisplayConfiguration()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–205

```
204 Возвращает true
```

<a id="sym-130433"></a>

## SOpenColorIODisplay::GetDisplayConfigurationState

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 207 · function

```
bool SOpenColorIODisplay::GetDisplayConfigurationState()
```

AST · строки 207–210

```
209 Возвращает Configuration.bIsEnabled
```

<a id="sym-130434"></a>

## SOpenColorIODisplay::OnSelectionChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.cpp, строка 212 · function

```
void SOpenColorIODisplay::OnSelectionChanged(const FOpenColorIOColorSpace & NewColorSpace,const FOpenColorIODisplayView & NewDisplayView,bool bIsDestination)
```

AST · строки 212–235

```
214 Объявляет — FOpenColorIOColorConversionSettings& ConversionSettings = Configuration.ColorConfiguration;
216 Если (bIsDestination)
218   Если (NewDisplayView.IsValid())
220     Вызывает ConversionSettings.DestinationColorSpace.Reset()
221     Записывает в ConversionSettings.DestinationDisplayView значение NewDisplayView
223   Иначе
225     Вызывает ConversionSettings.DestinationDisplayView.Reset()
226     Записывает в ConversionSettings.DestinationColorSpace значение NewColorSpace
229 Иначе
231   Записывает в ConversionSettings.SourceColorSpace значение NewColorSpace
234 Вызывает OnDisplayConfigurationChanged.ExecuteIfBound(Configuration)
```

<a id="sym-130435"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDisplayConfigurationChanged,const FOpenColorIODisplayConfiguration &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDisplayConfigurationChanged,const FOpenColorIODisplayConfiguration &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-130436"></a>

## SOpenColorIODisplay::SLATE_BEGIN_ARGS

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 26 · function

```
SOpenColorIODisplay::SLATE_BEGIN_ARGS(SOpenColorIODisplay)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-130437"></a>

## SOpenColorIODisplay::Construct

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 33 · prototype

```
void SOpenColorIODisplay::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0131.md#sym-130419)

<a id="sym-130438"></a>

## SOpenColorIODisplay::GetConfigurationText

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 37 · prototype

```
FText SOpenColorIODisplay::GetConfigurationText() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130427)

<a id="sym-130439"></a>

## SOpenColorIODisplay::SelectConfigSubMenu

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 38 · prototype

```
void SOpenColorIODisplay::SelectConfigSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0131.md#sym-130428)

<a id="sym-130440"></a>

## SOpenColorIODisplay::OnConfigSelected

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 39 · prototype

```
void SOpenColorIODisplay::OnConfigSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0131.md#sym-130430)

<a id="sym-130441"></a>

## SOpenColorIODisplay::ToggleEnableDisplay

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 40 · prototype

```
void SOpenColorIODisplay::ToggleEnableDisplay()
```

[Разбор связанной реализации](symbols-0131.md#sym-130431)

<a id="sym-130442"></a>

## SOpenColorIODisplay::CanEnableDisplayConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 41 · prototype

```
bool SOpenColorIODisplay::CanEnableDisplayConfiguration()
```

[Разбор связанной реализации](symbols-0131.md#sym-130432)

<a id="sym-130443"></a>

## SOpenColorIODisplay::GetDisplayConfigurationState

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 42 · prototype

```
bool SOpenColorIODisplay::GetDisplayConfigurationState()
```

[Разбор связанной реализации](symbols-0131.md#sym-130433)

<a id="sym-130444"></a>

## SOpenColorIODisplay::OnSelectionChanged

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Private/Widgets/SOpenColorIODisplay.h, строка 43 · prototype

```
void SOpenColorIODisplay::OnSelectionChanged(const FOpenColorIOColorSpace & NewColorSpace,const FOpenColorIODisplayView & NewDisplayView,bool bIsDestination)
```

[Разбор связанной реализации](symbols-0131.md#sym-130434)

<a id="sym-130445"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Public/IOpenColorIOEditorModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOpenColorIOEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-130446"></a>

## UOpenColorIOEditorBlueprintLibrary::SetActiveViewportConfiguration

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Public/OpenColorIOEditorBlueprintLibrary.h, строка 24 · prototype

```
void UOpenColorIOEditorBlueprintLibrary::SetActiveViewportConfiguration(const FOpenColorIODisplayConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0131.md#sym-130333)

Комментарий исходника

```
Set the active editor viewport's display configuration color transform .

@param InDisplayConfiguration Display configuration color transform
```

<a id="sym-130447"></a>

## UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToColor

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Public/OpenColorIOEditorBlueprintLibrary.h, строка 34 · prototype

```
bool UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToColor(const FOpenColorIOColorConversionSettings & ConversionSettings,const FLinearColor & InColor,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-0131.md#sym-130334)

Комментарий исходника

```
Apply a color space transform to a color value.

@param ConversionSettings Color transformation settings.
@param InOutColor Color value transform.
@return true upon success.
```

<a id="sym-130448"></a>

## UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToTexture

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Public/OpenColorIOEditorBlueprintLibrary.h, строка 44 · prototype

```
bool UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToTexture(const FOpenColorIOColorConversionSettings & ConversionSettings,UTexture * InOutTexture)
```

[Разбор связанной реализации](symbols-0131.md#sym-130335)

Комментарий исходника

```
Apply a color space transform to a texture asset.

@param ConversionSettings Color transformation settings.
@param InOutTexture Texture object to transform.
@return true upon success.
```

<a id="sym-130449"></a>

## UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToTextureCompressed

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Public/OpenColorIOEditorBlueprintLibrary.h, строка 55 · prototype

```
bool UOpenColorIOEditorBlueprintLibrary::ApplyColorSpaceTransformToTextureCompressed(const FOpenColorIOColorConversionSettings & ConversionSettings,TextureCompressionSettings TargetCompression,UTexture * InOutTexture)
```

[Разбор связанной реализации](symbols-0131.md#sym-130336)

Комментарий исходника

```
Apply a color space transform with a target compression setting to a texture asset.

@param ConversionSettings Color transformation settings.
@param TargetCompression Target texture compression setting.
@param InOutTexture Texture object to transform.
@return true upon success.
```

<a id="sym-130450"></a>

## FOpenColorIOShaderProcessorTickable::GetTickableTickType

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Public/OpenColorIOShaderProcessor.h, строка 14 · function

```
ETickableTickType FOpenColorIOShaderProcessorTickable::GetTickableTickType() const
```

AST · строки 14–17

```
16 Возвращает ETickableTickType::Always
```

<a id="sym-130451"></a>

## FOpenColorIOShaderProcessorTickable::Tick

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Public/OpenColorIOShaderProcessor.h, строка 19 · function

```
void FOpenColorIOShaderProcessorTickable::Tick(float DeltaSeconds)
```

AST · строки 19–23

```
21 Вызывает GOpenColorIOShaderCompilationManager.Tick(DeltaSeconds)
22 Вызывает GOpenColorIOShaderCompilationManager.ProcessAsyncResults()
```

<a id="sym-130452"></a>

## FOpenColorIOShaderProcessorTickable::GetStatId

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/Public/OpenColorIOShaderProcessor.h, строка 25 · function

```
TStatId FOpenColorIOShaderProcessorTickable::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FOpenColorIOShaderProcessorTickable, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FOpenColorIOShaderProcessorTickable, STATGROUP_Tickables)
```

<a id="sym-130453"></a>

## OodleNet_Plugins_SetAllocators

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 59 · prototype

```
OOFUNC1 void OOFUNC2 OodleNet_Plugins_SetAllocators(t_fp_OodleNet_Plugin_MallocAligned * fp_OodleMallocAligned,t_fp_OodleNet_Plugin_Free * fp_OodleFree)
```

Реализация для этой записи пока не установлена.

<a id="sym-130454"></a>

## OodleNet_Plugins_SetJobSystem

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 123 · prototype

```
OOFUNC1 void OOFUNC2 OodleNet_Plugins_SetJobSystem(t_fp_OodleNet_Plugin_RunJob * fp_RunJob,t_fp_OodleNet_Plugin_WaitJob * fp_WaitJob)
```

Реализация для этой записи пока не установлена.

<a id="sym-130455"></a>

## OodleNet_Plugins_SetJobSystemAndCount

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 132 · prototype

```
OOFUNC1 void OOFUNC2 OodleNet_Plugins_SetJobSystemAndCount(t_fp_OodleNet_Plugin_RunJob * fp_RunJob,t_fp_OodleNet_Plugin_WaitJob * fp_WaitJob,int target_parallelism)
```

Реализация для этой записи пока не установлена.

<a id="sym-130456"></a>

## OodleNet_Plugins_SetPrintf

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 184 · prototype

```
OOFUNC1 t_fp_OodleNet_Plugin_Printf * OOFUNC2 OodleNet_Plugins_SetPrintf(t_fp_OodleNet_Plugin_Printf * fp_rrRawPrintf)
```

Реализация для этой записи пока не установлена.

<a id="sym-130457"></a>

## OodleNet_Plugins_SetAssertion

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 219 · prototype

```
OOFUNC1 t_fp_OodleNet_Plugin_DisplayAssertion * OOFUNC2 OodleNet_Plugins_SetAssertion(t_fp_OodleNet_Plugin_DisplayAssertion * fp_rrDisplayAssertion)
```

Реализация для этой записи пока не установлена.

<a id="sym-130458"></a>

## OodleNet_Plugin_MallocAligned_Default

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 238 · prototype

```
OOFUNC1 void * OOFUNC2 OodleNet_Plugin_MallocAligned_Default(OO_SINTa size,OO_S32 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-130459"></a>

## OodleNet_Plugin_Free_Default

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 239 · prototype

```
OOFUNC1 void OOFUNC2 OodleNet_Plugin_Free_Default(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-130460"></a>

## OodleNet_Plugin_Printf_Default

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 240 · prototype

```
OOFUNC1 void OOFUNC2 OodleNet_Plugin_Printf_Default(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-130461"></a>

## OodleNet_Plugin_Printf_Verbose

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 241 · prototype

```
OOFUNC1 void OOFUNC2 OodleNet_Plugin_Printf_Verbose(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-130462"></a>

## OodleNet_Plugin_DisplayAssertion_Default

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 242 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleNet_Plugin_DisplayAssertion_Default(const char * file,const int line,const char * function,const char * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-130463"></a>

## OodleNet_Plugin_RunJob_Default

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 243 · prototype

```
OOFUNC1 OO_U64 OOFUNC2 OodleNet_Plugin_RunJob_Default(t_fp_Oodle_Job * fp_job,void * job_data,OO_U64 * dependencies,int num_dependencies,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-130464"></a>

## OodleNet_Plugin_WaitJob_Default

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 244 · prototype

```
OOFUNC1 void OOFUNC2 OodleNet_Plugin_WaitJob_Default(OO_U64 job_handle,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-130465"></a>

## OodleNetwork1_Shared_Size

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 299 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1_Shared_Size(OO_S32 htbits)
```

Реализация для этой записи пока не установлена.

<a id="sym-130466"></a>

## OodleNetwork1TCP_State_Size

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 308 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1TCP_State_Size(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-130467"></a>

## OodleNetwork1_CompressedBufferSizeNeeded

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 315 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1_CompressedBufferSizeNeeded(OO_SINTa rawLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-130468"></a>

## OodleNetwork1_Shared_SetWindow

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 320 · prototype

```
OOFUNC1 void OOFUNC2 OodleNetwork1_Shared_SetWindow(OodleNetwork1_Shared * data,OO_S32 htbits,const void * window,OO_S32 window_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-130469"></a>

## OodleNetwork1TCP_State_Reset

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 343 · prototype

```
OOFUNC1 void OOFUNC2 OodleNetwork1TCP_State_Reset(OodleNetwork1TCP_State * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-130470"></a>

## OodleNetwork1TCP_State_InitAsCopy

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 355 · prototype

```
OOFUNC1 void OOFUNC2 OodleNetwork1TCP_State_InitAsCopy(OodleNetwork1TCP_State * state,const OodleNetwork1TCP_State * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-130471"></a>

## OodleNetwork1TCP_Train

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 367 · prototype

```
OOFUNC1 void OOFUNC2 OodleNetwork1TCP_Train(OodleNetwork1TCP_State * state,const OodleNetwork1_Shared * shared,const void ** training_packet_pointers,const OO_S32 * training_packet_sizes,OO_S32 num_training_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-130472"></a>

## OodleNetwork1TCP_Encode

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 390 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1TCP_Encode(OodleNetwork1TCP_State * state,const OodleNetwork1_Shared * shared,const void * raw,OO_SINTa rawLen,void * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-130473"></a>

## OodleNetwork1TCP_Decode

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 410 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleNetwork1TCP_Decode(OodleNetwork1TCP_State * state,const OodleNetwork1_Shared * shared,const void * comp,OO_SINTa compLen,void * raw,OO_SINTa rawLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-130474"></a>

## OodleNetwork1UDP_Train

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 450 · prototype

```
OOFUNC1 void OOFUNC2 OodleNetwork1UDP_Train(OodleNetwork1UDP_State * state,const OodleNetwork1_Shared * shared,const void ** training_packet_pointers,const OO_S32 * training_packet_sizes,OO_S32 num_training_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-130475"></a>

## OodleNetwork1UDP_State_Size

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 475 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1UDP_State_Size(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-130476"></a>

## OodleNetwork1UDP_Encode

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 482 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1UDP_Encode(const OodleNetwork1UDP_State * state,const OodleNetwork1_Shared * shared,const void * raw,OO_SINTa rawLen,void * comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-130477"></a>

## OodleNetwork1UDP_Decode

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 504 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleNetwork1UDP_Decode(const OodleNetwork1UDP_State * state,const OodleNetwork1_Shared * shared,const void * comp,OO_SINTa compLen,void * raw,OO_SINTa rawLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-130478"></a>

## OodleNetwork1UDP_StateCompacted_MaxSize

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 549 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1UDP_StateCompacted_MaxSize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-130479"></a>

## OodleNetwork1UDP_State_Compact_ForVersion

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 556 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1UDP_State_Compact_ForVersion(OodleNetwork1UDP_StateCompacted * to,const OodleNetwork1UDP_State * from,OO_S32 for_oodle_major_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-130480"></a>

## OodleNetwork1UDP_State_Compact

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 565 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleNetwork1UDP_State_Compact(OodleNetwork1UDP_StateCompacted * to,const OodleNetwork1UDP_State * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-130481"></a>

## OodleNetwork1UDP_State_Uncompact_ForVersion

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 580 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleNetwork1UDP_State_Uncompact_ForVersion(OodleNetwork1UDP_State * to,const OodleNetwork1UDP_StateCompacted * from,OO_S32 for_oodle_major_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-130482"></a>

## OodleNetwork1UDP_State_Uncompact

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 589 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleNetwork1UDP_State_Uncompact(OodleNetwork1UDP_State * to,const OodleNetwork1UDP_StateCompacted * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-130483"></a>

## OodleNetwork1_SelectDictionarySupported

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 606 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleNetwork1_SelectDictionarySupported(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-130484"></a>

## OodleNetwork1_SelectDictionaryFromPackets

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 613 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleNetwork1_SelectDictionaryFromPackets(void * dictionary_to_fill,OO_S32 dictionary_size,OO_S32 htbits,const void ** dictionary_packet_pointers,const OO_S32 * dictionary_packet_sizes,OO_S32 num_dictionary_packets,const void ** test_packet_pointers,const OO_S32 * test_packet_sizes,OO_S32 num_test_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-130485"></a>

## OodleNetwork1_SelectDictionaryFromPackets_Trials

Plugins/Compression/OodleNetwork/Sdks/2.9.16/include/oodle2net.h, строка 662 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleNetwork1_SelectDictionaryFromPackets_Trials(void * dictionary_to_fill,OO_S32 dictionary_size,OO_S32 htbits,const void ** dictionary_packet_pointers,const OO_S32 * dictionary_packet_sizes,OO_S32 num_dictionary_packets,const void ** test_packet_pointers,const OO_S32 * test_packet_sizes,OO_S32 num_test_packets,OO_S32 num_trials,double randomness_percent,OO_S32 num_generations)
```

Реализация для этой записи пока не установлена.

<a id="sym-130486"></a>

## UOodleNetworkTrainerCommandlet::UOodleNetworkTrainerCommandlet

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 100 · prototype

```
UOodleNetworkTrainerCommandlet::UOodleNetworkTrainerCommandlet(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0131.md#sym-130577)

<a id="sym-130487"></a>

## UOodleNetworkTrainerCommandlet::Main

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 102 · prototype

```
int32 UOodleNetworkTrainerCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0131.md#sym-130578)

<a id="sym-130488"></a>

## UOodleNetworkTrainerCommandlet::HandleEnable

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 110 · prototype

```
bool UOodleNetworkTrainerCommandlet::HandleEnable()
```

[Разбор связанной реализации](symbols-0131.md#sym-130579)

Комментарий исходника

```
Handles the 'enable' command, which enables the Oodle packet handler component

@return	Whether or not the command executed successfully
```

<a id="sym-130489"></a>

## UOodleNetworkTrainerCommandlet::HandleMergePackets

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 121 · prototype

```
bool UOodleNetworkTrainerCommandlet::HandleMergePackets(FString OutputCapFile,const TArray<FString> & MergeList)
```

[Разбор связанной реализации](symbols-0131.md#sym-130580)

Комментарий исходника

```
Handles the 'MergePackets' command, which is used to merge multiple packet capture files

@param OutputCapFile		The file which will contain the merged packets
@param MergeList			The list of packet capture files to merge, or if bMergeAll, the directory containing these files
@param bMergeAll			Whether or not MergeList refers to a directory, where all of the files it contains should be merged
@return					Whether or not the command executed successfully
```

<a id="sym-130490"></a>

## UOodleNetworkTrainerCommandlet::HandleAutoGenerateDictionaries

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 134 · prototype

```
bool UOodleNetworkTrainerCommandlet::HandleAutoGenerateDictionaries(int32 ChangelistNumber)
```

[Разбор связанной реализации](symbols-0131.md#sym-130584)

Комментарий исходника

```
Handles the 'AutoGenerateDictionaries' command, which is used to automatically detect packet captures and produce dictionaries

This is done, by iterating every directory within "*Game*\Saved\Oodle\Server", and using all capture files within each directory,
to generate a dictionary name "*Game**DirectoryName*.udic", stored in "*Game*\Content\Oodle".

For example, captures in "OrionGame\Saved\Oodle\Server\Input", generate "OrionGame\Content\Oodle\OrionGameInput.udic".

@return	Whether or not the command executed successfully
```

<a id="sym-130491"></a>

## UOodleNetworkTrainerCommandlet::HandleDebugDumpPackets

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 147 · prototype

```
bool UOodleNetworkTrainerCommandlet::HandleDebugDumpPackets(FString OutputDirectory,FString SourceDirectory,const TArray<FString> & DumpList)
```

[Разбор связанной реализации](symbols-0131.md#sym-130585)

Комментарий исходника

```
Handles the 'DebugDump' command, which is used to take a directory of .ucap files, and output a directory of Oodle-example-code
compatible .bin files, in SourceDirectory

NOTE: The directory structure of SourceDirectory is preserved

@param OutputDirectory	The directory where the .bin files should be output to (directory structure is preserved)
@param SourceDirectory	The directory where the .ucap files are located
@param DumpList	The list of packet capture files to dump
```

<a id="sym-130492"></a>

## UOodleNetworkTrainerCommandlet::GetMergeMapFromList

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 161 · prototype

```
bool UOodleNetworkTrainerCommandlet::GetMergeMapFromList(const TArray<FString> & FileList,TMap<FArchive *,FString> & OutMergeMap)
```

[Разбор связанной реализации](symbols-0131.md#sym-130587)

Комментарий исходника

```
Converts a list of capture files to merge, into a map of file archives vs file names (doing all necessary verification etc.)
NOTE: OutMergeMap FArchive*'s must be deleted by the caller.

@param MergeList			The list of capture files to merge (or the directory containing files to merge, if bMergeAll)
@param OutMergeMap		The output map of file archives vs file names
@param bMergeAll			If true, merges all capture files in the specified directory (with MergeList pointing to a directory)
@param bAllowSingleFile	Whether or not the function will error when only a single file is found
@return					Whether or not the list was successfully parsed, and merge map successfully assigned
```

<a id="sym-130493"></a>

## UOodleNetworkTrainerCommandlet::VerifyOutputFile

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 169 · prototype

```
bool UOodleNetworkTrainerCommandlet::VerifyOutputFile(FString OutputFile)
```

[Разбор связанной реализации](symbols-0131.md#sym-130588)

Комментарий исходника

```
Checks that the output file does not already exist, and prompts for an overwrite, if it does

@param OutputFile	The output file string
@return				Whether or not OutputFile is a valid path
```

<a id="sym-130494"></a>

## UOodleNetworkTrainerCommandlet::GetCaptureFiles

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 181 · prototype

```
void UOodleNetworkTrainerCommandlet::GetCaptureFiles(FString FilenameFilter,int32 ChangelistNumber,FString StartDirectory,TArray<FString> & OutFiles)
```

[Разбор связанной реализации](symbols-0131.md#sym-130581)

Комментарий исходника

```
Recursively searches a directory for capture files with an optional filename filter and changelist and puts
an array of the resulting files in OutFiles

@param FilenameFilter Filters by this character sequence found in the filename. Using "" will find all files.
@param ChangelistNumber Filters files with this changelist in their filename. Using -1 will find all files.
@param StartDirectory The top-level directory to begin the search from
@param OutFiles The list of capture files found
```

<a id="sym-130495"></a>

## UOodleNetworkTrainerCommandlet::GenerateDictionary

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 190 · prototype

```
bool UOodleNetworkTrainerCommandlet::GenerateDictionary(bool bIsInput,int32 ChangelistNumber)
```

[Разбор связанной реализации](symbols-0131.md#sym-130586)

Комментарий исходника

```
Called by HandleAutoGenerateDictionaries, will generate a dictionary for the capture files in either in the "Input"
or "Output" directory in Saved\Oodle

@param bIsInput true if we are generating the dictionary for Input captures, false if it is Output
@param ChangelistNumber OFilters files with this changelist in their filename. Using -1 will find all files.
```

<a id="sym-130496"></a>

## FOodleNetworkDictionaryGenerator::FOodleNetworkDictionaryGenerator

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 263 · function

```
FOodleNetworkDictionaryGenerator::FOodleNetworkDictionaryGenerator()
```

AST · строки 263–280

```
264 Инициализирует — : OutputDictionaryFile() , bCompressionTest(false) , HashTableSize(0) , DictionarySize(0) , DictionaryTrials(0) , TrialRandomness(0) , TrialGenerations(0) , bNoTrials(false) , MergeMap() , DictionaryPacketBytes(0) , DictionaryTestPacketBytes(0) , TrainerPacketBytes(0) , CompressionTestPacketBytes(0) , bDictionaryTestOverflow(false) , bDebugDump(false)
279 Пустое тело функции.
```

<a id="sym-130497"></a>

## FOodleNetworkDictionaryGenerator::BeginGenerateDictionary

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 289 · prototype

```
bool FOodleNetworkDictionaryGenerator::BeginGenerateDictionary(FString InOutputDictionaryFile,const TArray<FString> & InputCaptureFiles)
```

[Разбор связанной реализации](symbols-0131.md#sym-130589)

Комментарий исходника

```
Primary function handling generation of the dictionary

@param InOutputDictionaryFile	The path for the final dictionary file
@param InputCaptureFiles			The capture file to process, or if bMergeAll, the directory where all captures files are located
@return							Whether or not the dictionary generation was successful
```

<a id="sym-130498"></a>

## FOodleNetworkDictionaryGenerator::InitGenerator

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 298 · prototype

```
bool FOodleNetworkDictionaryGenerator::InitGenerator()
```

[Разбор связанной реализации](symbols-0131.md#sym-130590)

Комментарий исходника

```
Initialize the dictionary generate parameters and state

@return	Whether or not initialization was successful
```

<a id="sym-130499"></a>

## FOodleNetworkDictionaryGenerator::ReadPackets

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 307 · prototype

```
bool FOodleNetworkDictionaryGenerator::ReadPackets(const TArray<FString> & InputCaptureFiles)
```

[Разбор связанной реализации](symbols-0131.md#sym-130591)

Комментарий исходника

```
Reads the specified capture files, and loads/sorts them in memory, in preparation for processing

@param InputCaptureFiles		As per BeginGenerateDictionary
@param bMergeAll				As per BeginGenerateDictionary
@return						Whether or not the capture file packets were read successfully
```

<a id="sym-130500"></a>

## FOodleNetworkDictionaryGenerator::GenerateAndWriteDictionary

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 314 · prototype

```
bool FOodleNetworkDictionaryGenerator::GenerateAndWriteDictionary()
```

[Разбор связанной реализации](symbols-0131.md#sym-130592)

Комментарий исходника

```
Processes loaded packet data through the Oodle dictionary generation API, and then writes/compresses the result to the final file

@return	Whether or not final dictionary generation was successful
```

<a id="sym-130501"></a>

## FOodleNetworkDictionaryGenerator::DebugDumpPackets

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 321 · prototype

```
bool FOodleNetworkDictionaryGenerator::DebugDumpPackets()
```

[Разбор связанной реализации](symbols-0131.md#sym-130593)

Комментарий исходника

```
When debug dumping is enabled, dumps the read packets, instead of generating a dictionary

@return	Whether or not debug dumping was successful
```

<a id="sym-130502"></a>

## FOodleNetworkDictionaryGenerator::Cleanup

Plugins/Compression/OodleNetwork/Source/Classes/OodleNetworkTrainerCommandlet.h, строка 326 · prototype

```
void FOodleNetworkDictionaryGenerator::Cleanup()
```

[Разбор связанной реализации](symbols-0131.md#sym-130594)

Комментарий исходника

```
Cleans up any leftover allocated memory
```

<a id="sym-130503"></a>

## FOodleNetworkAnalyticsVars::FOodleNetworkAnalyticsVars

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkAnalytics.cpp, строка 13 · function

```
FOodleNetworkAnalyticsVars::FOodleNetworkAnalyticsVars()
```

AST · строки 13–37

```
14 Инициализирует — : FLocalNetAnalyticsStruct() , InCompressedNum(0) , InNotCompressedNum(0) , InCompressedWithOverheadLengthTotal(0) , InCompressedLengthTotal(0) , InDecompressedLengthTotal(0) , InNotCompressedLengthTotal(0) , OutCompressedNum(0) , OutNotCompressedFailedNum(0) , OutNotCompressedFailedAckOnlyNum(0) , OutNotCompressedFailedKeepAliveNum(0) , OutNotCompressedBoundedNum(0) , OutNotCompressedFlaggedNum(0) , OutNotCompressedClientDisabledNum(0) , OutNotCompressedTooSmallNum(0) , OutCompressedWithOverheadLengthTotal(0) , OutCompressedLengthTotal(0) , OutBeforeCompressedLengthTotal(0) , OutNotCompressedFailedLengthTotal(0) , OutNotCompressedSkippedLengthTotal(0) , NumOodleNetworkHandlers(0) , NumOodleNetworkHandlersCompressionEnabled(0)
36 Пустое тело функции.
```

<a id="sym-130504"></a>

## FOodleNetworkAnalyticsVars::operator ==

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkAnalytics.cpp, строка 39 · function

```
bool FOodleNetworkAnalyticsVars::operator ==(const FOodleNetworkAnalyticsVars & A) const
```

AST · строки 39–62

```
41 Возвращает A.InCompressedNum == InCompressedNum && A.InNotCompressedNum == InNotCompressedNum && A.InCompressedWithOverheadLengthTotal == InCompressedWithOverheadLengthTotal && A.InCompressedLengthTotal == InCompressedLengthTotal && A.InDecompressedLengthTotal == InDecompressedLengthTotal && A.InNotCompressedLengthTotal == InNotCompressedLengthTotal && A.OutCompressedNum == OutCompressedNum && A.OutNotCompressedFailedNum == OutNotCompressedFailedNum && A.OutNotCompressedFailedAckOnlyNum == OutNotCompressedFailedAckOnlyNum && A.OutNotCompressedFailedKeepAliveNum == OutNotCompressedFailedKeepAliveNum && A.OutNotCompressedBoundedNum == OutNotCompressedBoundedNum && A.OutNotCompressedFlaggedNum == OutNotCompressedFlaggedNum && A.OutNotCompressedClientDisabledNum == OutNotCompressedClientDisabledNum && A.OutNotCompressedTooSmallNum == OutNotCompressedTooSmallNum && A.OutCompressedWithOverheadLengthTotal == OutCompressedWithOverheadLengthTotal && A.OutCompressedLengthTotal == OutCompressedLengthTotal && A.OutBeforeCompressedLengthTotal == OutBeforeCompressedLengthTotal && A.OutNotCompressedFailedLengthTotal == OutNotCompressedFailedLengthTotal && A.OutNotCompressedSkippedLengthTotal == OutNotCompressedSkippedLengthTotal && A.NumOodleNetworkHandlers == NumOodleNetworkHandlers && A.NumOodleNetworkHandlersCompressionEnabled == NumOodleNetworkHandlersCompressionEnabled
```

<a id="sym-130505"></a>

## FOodleNetworkAnalyticsVars::CommitAnalytics

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkAnalytics.cpp, строка 64 · function

```
void FOodleNetworkAnalyticsVars::CommitAnalytics(FOodleNetworkAnalyticsVars & AggregatedData)
```

AST · строки 64–87

```
66 Обновляет AggregatedData.InCompressedNum операцией += с InCompressedNum
67 Обновляет AggregatedData.InNotCompressedNum операцией += с InNotCompressedNum
68 Обновляет AggregatedData.InCompressedWithOverheadLengthTotal операцией += с InCompressedWithOverheadLengthTotal
69 Обновляет AggregatedData.InCompressedLengthTotal операцией += с InCompressedLengthTotal
70 Обновляет AggregatedData.InDecompressedLengthTotal операцией += с InDecompressedLengthTotal
71 Обновляет AggregatedData.InNotCompressedLengthTotal операцией += с InNotCompressedLengthTotal
72 Обновляет AggregatedData.OutCompressedNum операцией += с OutCompressedNum
73 Обновляет AggregatedData.OutNotCompressedFailedNum операцией += с OutNotCompressedFailedNum
74 Обновляет AggregatedData.OutNotCompressedFailedAckOnlyNum операцией += с OutNotCompressedFailedAckOnlyNum
75 Обновляет AggregatedData.OutNotCompressedFailedKeepAliveNum операцией += с OutNotCompressedFailedKeepAliveNum
76 Обновляет AggregatedData.OutNotCompressedBoundedNum операцией += с OutNotCompressedBoundedNum
77 Обновляет AggregatedData.OutNotCompressedFlaggedNum операцией += с OutNotCompressedFlaggedNum
78 Обновляет AggregatedData.OutNotCompressedClientDisabledNum операцией += с OutNotCompressedClientDisabledNum
79 Записывает в AggregatedData.OutNotCompressedTooSmallNum значение OutNotCompressedTooSmallNum
80 Обновляет AggregatedData.OutCompressedWithOverheadLengthTotal операцией += с OutCompressedWithOverheadLengthTotal
81 Обновляет AggregatedData.OutCompressedLengthTotal операцией += с OutCompressedLengthTotal
82 Обновляет AggregatedData.OutBeforeCompressedLengthTotal операцией += с OutBeforeCompressedLengthTotal
83 Обновляет AggregatedData.OutNotCompressedFailedLengthTotal операцией += с OutNotCompressedFailedLengthTotal
84 Обновляет AggregatedData.OutNotCompressedSkippedLengthTotal операцией += с OutNotCompressedSkippedLengthTotal
85 Обновляет AggregatedData.NumOodleNetworkHandlers операцией += с NumOodleNetworkHandlers
86 Обновляет AggregatedData.NumOodleNetworkHandlersCompressionEnabled операцией += с NumOodleNetworkHandlersCompressionEnabled
```

<a id="sym-130506"></a>

## FOodleNetAnalyticsData::SendAnalytics

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkAnalytics.cpp, строка 94 · function

```
void FOodleNetAnalyticsData::SendAnalytics()
```

AST · строки 94–291

```
96 Объявляет — FOodleNetworkAnalyticsVars NullVars;
97 Объявляет — const TSharedPtr<IAnalyticsProvider>& AnalyticsProvider = Aggregator->GetAnalyticsProvider();
100 Если (!(*this == NullVars) && AnalyticsProvider.IsValid())
103   Объявляет — uint64 OutNotCompressedNumTotal = OutNotCompressedFailedNum + OutNotCompressedBoundedNum + OutNotCompressedFlaggedNum + OutNotCompressedClientDisabledNum + OutNotCompressedTooSmallNum;
106   Объявляет — uint64 OutNotCompressedSkippedNum = OutNotCompressedFlaggedNum + OutNotCompressedClientDisabledNum + OutNotCompressedTooSmallNum;
109   Объявляет — uint64 InPreLengthTotal = InCompressedLengthTotal + InNotCompressedLengthTotal;
110   Объявляет — uint64 InPreWithOverheadLengthTotal = InCompressedWithOverheadLengthTotal + InNotCompressedLengthTotal;
113   Объявляет — uint64 InPostLengthTotal = InDecompressedLengthTotal + InNotCompressedLengthTotal;
115   Объявляет — uint64 OutPreLengthTotal = OutBeforeCompressedLengthTotal + OutNotCompressedFailedLengthTotal + OutNotCompressedSkippedLengthTotal;
116   Объявляет — uint64 OutPostWithOverheadLengthTotal = OutCompressedWithOverheadLengthTotal + OutNotCompressedFailedLengthTotal + OutNotCompressedSkippedLengthTotal;
119   Объявляет — uint64 OutPostLengthTotal = OutCompressedLengthTotal + OutNotCompressedFailedLengthTotal + OutNotCompressedSkippedLengthTotal;
121   Объявляет — uint64 OutPreAttemptedLengthTotal = OutBeforeCompressedLengthTotal + OutNotCompressedFailedLengthTotal;
122   Объявляет — uint64 OutPostAttemptedWithOverheadLengthTotal = OutCompressedWithOverheadLengthTotal + OutNotCompressedFailedLengthTotal;
131   Объявляет — int8 InSavingsPercentTotal = (int8)((1.0 - ((double)InPreLengthTotal / (double)InPostLengthTotal)) * 100.0);
134   Объявляет — int8 OutSavingsPercentTotal = (int8)((1.0 - ((double)OutPostLengthTotal / (double)OutPreLengthTotal)) * 100.0);
137   Объявляет — int64 InSavingsBytesTotal = InPostLengthTotal - InPreLengthTotal;
140   Объявляет — int64 OutSavingsBytesTotal = OutPreLengthTotal - OutPostLengthTotal;
147   Объявляет — int8 InSavingsWithOverheadPercentTotal = (int8)((1.0 - ((double)InPreWithOverheadLengthTotal / (double)InPostLengthTotal)) * 100.0);
150   Объявляет — int8 OutSavingsWithOverheadPercentTotal = (int8)((1.0 - ((double)OutPostWithOverheadLengthTotal / (double)OutPreLengthTotal)) * 100.0);
153   Объявляет — int64 InSavingsWithOverheadBytesTotal = InPostLengthTotal - InPreWithOverheadLengthTotal;
156   Объявляет — int64 OutSavingsWithOverheadBytesTotal = OutPreLengthTotal - OutPostWithOverheadLengthTotal;
163   Объявляет — int8 InAttemptedSavingsWithOverheadPercentTotal = (int8)((1.0 - ((double)InCompressedWithOverheadLengthTotal / (double)InDecompressedLengthTotal)) * 100.0);
166   Объявляет — int8 OutAttemptedSavingsWithOverheadPercentTotal = (int8)((1.0 - ((double)OutPostAttemptedWithOverheadLengthTotal / (double)OutPreAttemptedLengthTotal)) * 100.0);
169   Объявляет — uint32 NumOodleNetworkHandlersCompressionDisabled = NumOodleNetworkHandlers - NumOodleNetworkHandlersCompressionEnabled;
172   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "OodleNetwork Analytics:")
173   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InCompressedNum: %llu", InCompressedNum)
174   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InNotCompressedNum: %llu", InNotCompressedNum)
175   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InCompressedWithOverheadLengthTotal: %llu", InCompressedWithOverheadLengthTotal)
176   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InCompressedLengthTotal: %llu", InCompressedLengthTotal)
177   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InDecompressedLengthTotal: %llu", InDecompressedLengthTotal)
178   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InNotCompressedLengthTotal: %llu", InNotCompressedLengthTotal)
179   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutCompressedNum: %llu", OutCompressedNum)
180   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedFailedNum: %llu", OutNotCompressedFailedNum)
181   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedFailedAckOnlyNum: %llu", OutNotCompressedFailedAckOnlyNum)
182   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedFailedKeepAliveNum: %llu", OutNotCompressedFailedKeepAliveNum)
183   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedBoundedNum: %llu", OutNotCompressedBoundedNum)
184   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedFlaggedNum: %llu", OutNotCompressedFlaggedNum)
185   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedSkippedNum: %llu", OutNotCompressedSkippedNum)
186   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedClientDisabledNum: %llu", OutNotCompressedClientDisabledNum)
187   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedTooSmallNum: %llu", OutNotCompressedTooSmallNum)
188   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutCompressedWithOverheadLengthTotal: %llu", OutCompressedWithOverheadLengthTotal)
189   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutCompressedLengthTotal: %llu", OutCompressedLengthTotal)
190   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutBeforeCompressedLengthTotal: %llu", OutBeforeCompressedLengthTotal)
191   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedFailedLengthTotal: %llu", OutNotCompressedFailedLengthTotal)
192   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedSkippedLengthTotal: %llu", OutNotCompressedSkippedLengthTotal)
193   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutNotCompressedNumTotal: %llu", OutNotCompressedNumTotal)
194   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutPostLengthTotal: %llu", OutPostLengthTotal)
195   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InPostLengthTotal: %llu", InPostLengthTotal)
196   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InSavingsPercentTotal: %i", InSavingsPercentTotal)
197   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutSavingsPercentTotal: %i", OutSavingsPercentTotal)
198   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InSavingsBytesTotal: %lli", InSavingsBytesTotal)
199   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutSavingsBytesTotal: %lli", OutSavingsBytesTotal)
200   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InSavingsWithOverheadPercentTotal: %i", InSavingsWithOverheadPercentTotal)
201   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutSavingsWithOverheadPercentTotal: %i", OutSavingsWithOverheadPercentTotal)
202   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InSavingsWithOverheadBytesTotal: %lli", InSavingsWithOverheadBytesTotal)
203   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutSavingsWithOverheadBytesTotal: %lli", OutSavingsWithOverheadBytesTotal)
204   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - InAttemptedSavingsWithOverheadPercentTotal: %i", InAttemptedSavingsWithOverheadPercentTotal)
205   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - OutAttemptedSavingsWithOverheadPercentTotal: %i", OutAttemptedSavingsWithOverheadPercentTotal)
206   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - NumOodleNetworkHandlers: %i", NumOodleNetworkHandlers)
207   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - NumOodleNetworkHandlersCompressionEnabled: %i", NumOodleNetworkHandlersCompressionEnabled)
208   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, " - NumOodleNetworkHandlersCompressionDisabled: %i", NumOodleNetworkHandlersCompressionDisabled)
211   Объявляет — static const FString EZAttrib_InCompressedNum = TEXT("InCompressedNum");
212   Объявляет — static const FString EZAttrib_InNotCompressedNum = TEXT("InNotCompressedNum");
213   Объявляет — static const FString EZAttrib_InCompressedWithOverheadLengthTotal = TEXT("InCompressedWithOverheadLengthTotal");
214   Объявляет — static const FString EZAttrib_InCompressedLengthTotal = TEXT("InCompressedLengthTotal");
215   Объявляет — static const FString EZAttrib_InDecompressedLengthTotal = TEXT("InDecompressedLengthTotal");
216   Объявляет — static const FString EZAttrib_InNotCompressedLengthTotal = TEXT("InNotCompressedLengthTotal");
217   Объявляет — static const FString EZAttrib_OutCompressedNum = TEXT("OutCompressedNum");
218   Объявляет — static const FString EZAttrib_OutNotCompressedFailedNum = TEXT("OutNotCompressedFailedNum");
219   Объявляет — static const FString EZAttrib_OutNotCompressedFailedAckOnlyNum = TEXT("OutNotCompressedFailedAckOnlyNum");
220   Объявляет — static const FString EZAttrib_OutNotCompressedFailedKeepAliveNum = TEXT("OutNotCompressedFailedKeepAliveNum");
221   Объявляет — static const FString EZAttrib_OutNotCompressedBoundedNum = TEXT("OutNotCompressedBoundedNum");
222   Объявляет — static const FString EZAttrib_OutNotCompressedFlaggedNum = TEXT("OutNotCompressedFlaggedNum");
223   Объявляет — static const FString EZAttrib_OutNotCompressedSkippedNum = TEXT("OutNotCompressedSkippedNum");
224   Объявляет — static const FString EZAttrib_OutNotCompressedClientDisabledNum = TEXT("OutNotCompressedClientDisabledNum");
225   Объявляет — static const FString EZAttrib_OutNotCompressedTooSmallNum = TEXT("OutNotCompressedTooSmallNum");
226   Объявляет — static const FString EZAttrib_OutCompressedWithOverheadLengthTotal = TEXT("OutCompressedWithOverheadLengthTotal");
227   Объявляет — static const FString EZAttrib_OutCompressedLengthTotal = TEXT("OutCompressedLengthTotal");
228   Объявляет — static const FString EZAttrib_OutBeforeCompressedLengthTotal = TEXT("OutBeforeCompressedLengthTotal");
229   Объявляет — static const FString EZAttrib_OutNotCompressedFailedLengthTotal = TEXT("OutNotCompressedFailedLengthTotal");
230   Объявляет — static const FString EZAttrib_OutNotCompressedSkippedLengthTotal = TEXT("OutNotCompressedSkippedLengthTotal");
231   Объявляет — static const FString EZAttrib_OutNotCompressedNumTotal = TEXT("OutNotCompressedNumTotal");
232   Объявляет — static const FString EZAttrib_OutPostLengthTotal = TEXT("OutPostLengthTotal");
233   Объявляет — static const FString EZAttrib_InPostLengthTotal = TEXT("InPostLengthTotal");
234   Объявляет — static const FString EZAttrib_InSavingsPercentTotal = TEXT("InSavingsPercentTotal");
235   Объявляет — static const FString EZAttrib_OutSavingsPercentTotal = TEXT("OutSavingsPercentTotal");
236   Объявляет — static const FString EZAttrib_InSavingsBytesTotal = TEXT("InSavingsBytesTotal");
237   Объявляет — static const FString EZAttrib_OutSavingsBytesTotal = TEXT("OutSavingsBytesTotal");
238   Объявляет — static const FString EZAttrib_InSavingsWithOverheadPercentTotal = TEXT("InSavingsWithOverheadPercentTotal");
239   Объявляет — static const FString EZAttrib_OutSavingsWithOverheadPercentTotal = TEXT("OutSavingsWithOverheadPercentTotal");
240   Объявляет — static const FString EZAttrib_InSavingsWithOverheadBytesTotal = TEXT("InSavingsWithOverheadBytesTotal");
241   Объявляет — static const FString EZAttrib_OutSavingsWithOverheadBytesTotal = TEXT("OutSavingsWithOverheadBytesTotal");
242   Объявляет — static const FString EZAttrib_InAttemptedSavingsWithOverheadPercentTotal = TEXT("InAttemptedSavingsWithOverheadPercentTotal");
243   Объявляет — static const FString EZAttrib_OutAttemptedSavingsWithOverheadPercentTotal = TEXT("OutAttemptedSavingsWithOverheadPercentTotal");
244   Объявляет — static const FString EZAttrib_NumOodleNetworkHandlers = TEXT("NumOodleNetworkHandlers");
245   Объявляет — static const FString EZAttrib_NumOodleNetworkHandlersCompressionEnabled = TEXT("NumOodleNetworkHandlersCompressionEnabled");
246   Объявляет — static const FString EZAttrib_NumOodleNetworkHandlersCompressionDisabled = TEXT("NumOodleNetworkHandlersCompressionDisabled");
248   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes = MakeAnalyticsEventAttributeArray( EZAttrib_InCompressedNum, InCompressedNum, EZAttrib_InNotCompressedNum, InNotCompressedNum, EZAttrib_InCompressedWithOverheadLengthTotal, InCompressedWithOverheadLengthTotal, EZAttrib_InCompressedLengthTotal, InCompressedLengthTotal, EZAttrib_InDecompressedLengthTotal, InDecompressedLengthTotal, EZAttrib_InNotCompressedLengthTotal, InNotCompressedLengthTotal, EZAttrib_OutCompressedNum, OutCompressedNum, EZAttrib_OutNotCompressedFailedNum, OutNotCompressedFailedNum, EZAttrib_OutNotCompressedFailedAckOnlyNum, OutNotCompressedFailedAckOnlyNum, EZAttrib_OutNotCompressedFailedKeepAliveNum, OutNotCompressedFailedKeepAliveNum, EZAttrib_OutNotCompressedBoundedNum, OutNotCompressedBoundedNum, EZAttrib_OutNotCompressedFlaggedNum, OutNotCompressedFlaggedNum, EZAttrib_OutNotCompressedSkippedNum, OutNotCompressedSkippedNum, EZAttrib_OutNotCompressedClientDisabledNum, OutNotCompressedClientDisabledNum, EZAttrib_OutNotCompressedTooSmallNum, OutNotCompressedTooSmallNum, EZAttrib_OutCompressedWithOverheadLengthTotal, OutCompressedWithOverheadLengthTotal, EZAttrib_OutCompressedLengthTotal, OutCompressedLengthTotal, EZAttrib_OutBeforeCompressedLengthTotal, OutBeforeCompressedLengthTotal, EZAttrib_OutNotCompressedFailedLengthTotal, OutNotCompressedFailedLengthTotal, EZAttrib_OutNotCompressedSkippedLengthTotal, OutNotCompressedSkippedLengthTotal, EZAttrib_OutNotCompressedNumTotal, OutNotCompressedNumTotal, EZAttrib_OutPostLengthTotal, OutPostLengthTotal, EZAttrib_InPostLengthTotal, InPostLengthTotal, EZAttrib_InSavingsPercentTotal, InSavingsPercentTotal, EZAttrib_OutSavingsPercentTotal, OutSavingsPercentTotal, EZAttrib_InSavingsBytesTotal, InSavingsBytesTotal, EZAttrib_OutSavingsBytesTotal, OutSavingsBytesTotal, EZAttrib_InSavingsWithOverheadPercentTotal, InSavingsWithOverheadPercentTotal, EZAttrib_OutSavingsWithOverheadPercentTotal, OutSavingsWithOverheadPercentTotal, EZAttrib_InSavingsWithOverheadBytesTotal, InSavingsWithOverheadBytesTotal, EZAttrib_OutSavingsWithOverheadBytesTotal, OutSavingsWithOverheadBytesTotal, EZAttrib_InAttemptedSavingsWithOverheadPercentTotal, InAttemptedSavingsWithOverheadPercentTotal, EZAttrib_OutAttemptedSavingsWithOverheadPercentTotal, OutAttemptedSavingsWithOverheadPercentTotal, EZAttrib_NumOodleNetworkHandlers, NumOodleNetworkHandlers, EZAttrib_NumOodleNetworkHandlersCompressionEnabled, NumOodleNetworkHandlersCompressionEnabled, EZAttrib_NumOodleNetworkHandlersCompressionDisabled, NumOodleNetworkHandlersCompressionDisabled );
287   Вызывает Aggregator->AppendGameInstanceAttributes(EventAttributes)
289   Вызывает AnalyticsProvider->RecordEvent(GetAnalyticsEventName(), EventAttributes)
```

<a id="sym-130507"></a>

## FOodleNetAnalyticsData::GetAnalyticsEventName

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkAnalytics.cpp, строка 293 · function

```
const TCHAR * FOodleNetAnalyticsData::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Oodle.Stats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает TEXT("Oodle.Stats")
```

<a id="sym-130508"></a>

## FClientOodleNetAnalyticsData::GetAnalyticsEventName

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkAnalytics.cpp, строка 298 · function

```
const TCHAR * FClientOodleNetAnalyticsData::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Oodle.ClientStats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает TEXT("Oodle.ClientStats")
```

<a id="sym-130509"></a>

## FOodleNetworkArchiveBase::FOodleCompressedData::Serialize

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 14 · function

```
void FOodleNetworkArchiveBase::FOodleCompressedData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 14–19

```
16 Операция — Ar << Offset
17 Операция — Ar << CompressedLength
18 Операция — Ar << DecompressedLength
```

<a id="sym-130510"></a>

## FOodleNetworkArchiveBase::SerializeOodleCompressData

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 26 · function

```
bool FOodleNetworkArchiveBase::SerializeOodleCompressData(FOodleCompressedData & OutDataInfo,uint8 * Data,uint32 DataBytes)
```

AST · строки 26–55

```
28 Объявляет — bool bSuccess = true;
30 Записывает в bSuccess значение ensure(Data != nullptr)
31 Записывает в bSuccess значение bSuccess && ensure(DataBytes > 0)
32 Записывает в bSuccess значение bSuccess && ensure(DataBytes <= MAX_COMPRESS_BUFFER)
34 Если (bSuccess)
36   Вызывает OutDataInfo.DecompressedLength.Set(*this, DataBytes)
39   Вызывает OutDataInfo.CompressedLength.Set(*this, DataBytes)
41   Объявляет — uint32 OffsetPos = static_cast<uint32>(InnerArchive.Tell());
42   Вызывает OutDataInfo.Offset.Set(*this, OffsetPos)
44   Вызывает InnerArchive.Serialize((void*)Data, DataBytes)
46   Записывает в bSuccess значение ! InnerArchive.IsError()
49 Если (!bSuccess)
51   Вызывает SetError()
54 Возвращает bSuccess
```

<a id="sym-130511"></a>

## FOodleNetworkArchiveBase::SerializeOodleDecompressData

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 57 · function

```
bool FOodleNetworkArchiveBase::SerializeOodleDecompressData(FOodleCompressedData & DataInfo,uint8 * & OutData,uint32 & OutDataBytes,bool bOutDataSlack)
```

AST · строки 57–125

```
60 Вызывает check(OutData == nullptr)
62 Объявляет — bool bSuccess = true;
63 Объявляет — uint32 DecompressedLength = DataInfo.DecompressedLength.Get();
64 Объявляет — uint32 CompressedLength = DataInfo.CompressedLength.Get();
65 Объявляет — uint32 DataOffset = DataInfo.Offset.Get();
67 Записывает в bSuccess значение ensure(CompressedLength <= (InnerArchive.TotalSize() - DataOffset))
68 Записывает в bSuccess значение bSuccess && ensure(DecompressedLength <= MAX_COMPRESS_BUFFER)
69 Записывает в bSuccess значение bSuccess && ensure(CompressedLength <= MAX_COMPRESS_BUFFER)
71 Если (bSuccess)
73   Вызывает SeekPush(DataOffset)
75   Объявляет — uint8* DecompressedData = new uint8[DecompressedLength];
77   Если (CompressedLength == DecompressedLength)
81     Вызывает InnerArchive.Serialize(DecompressedData, DecompressedLength)
83   Иначе
88     Объявляет — uint8* CompressedData = new uint8[CompressedLength];
90     Вызывает InnerArchive.Serialize(CompressedData, CompressedLength)
92     Если (!InnerArchive.IsError())
94       Записывает в bSuccess значение FOodleDataCompression::Decompress( (void*)DecompressedData, DecompressedLength, (void*)CompressedData, CompressedLength)
99     Операция — delete[] CompressedData
102   Записывает в bSuccess значение bSuccess && !InnerArchive.IsError()
104   Если (bSuccess)
106     Записывает в OutData значение DecompressedData
107     Записывает в OutDataBytes значение DecompressedLength
109   Иначе
111     Операция — delete[] DecompressedData
114   Вызывает SeekPop()
117 Записывает в bSuccess значение bSuccess && !InnerArchive.IsError()
119 Если (!bSuccess)
121   Вызывает SetError()
124 Возвращает bSuccess
```

<a id="sym-130512"></a>

## FPacketCaptureArchive::FCaptureHeader::SerializeHeader

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 133 · function

```
void FPacketCaptureArchive::FCaptureHeader::SerializeHeader(FPacketCaptureArchive & Ar)
```

Границы Ctags · строки 133–159

```
135 Объявляет — bool bSuccess = true;
137 Операция — Ar << Magic
138 Операция — Ar << CaptureVersion
140 Если (Ar.IsLoading())
142   Записывает в bSuccess значение ensure(Magic == CAPTURE_HEADER_MAGIC)
143   Записывает в bSuccess значение bSuccess && ensure(CaptureVersion <= CAPTURE_FILE_VERSION)
145   Если (!bSuccess)
147     Вызывает Ar.SetError()
151 Если (CaptureVersion >= CAPTURE_VER_PACKETCOUNT)
153   Операция — Ar << PacketCount
154   Операция — Ar << PacketDataOffset
155   Операция — Ar << PacketDataLength
158 Вызывает PacketDataOffset.Set(Ar, static_cast<uint32>(Ar.Tell()))
```

<a id="sym-130513"></a>

## FPacketCaptureArchive::SerializeCaptureHeader

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 166 · function

```
void FPacketCaptureArchive::SerializeCaptureHeader()
```

AST · строки 166–174

```
168 Вызывает Header.SerializeHeader(*this)
170 Если (IsSaving() && bImmediateFlush)
172   Вызывает Flush()
```

<a id="sym-130514"></a>

## FPacketCaptureArchive::SerializePacket

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 176 · function

```
void FPacketCaptureArchive::SerializePacket(void * PacketData,uint32 & PacketSize)
```

AST с фрагментами · строки 176–229

```
178 Вызывает check(Header.PacketDataOffset.Get() != 0)
179 Вызывает check(Tell() >= Header.PacketDataOffset.Get())
181 Объявляет — uint32 PacketBufferSize = (IsLoading() ? PacketSize : 0);
182 Объявляет — uint64 StartPos = Tell();
183 Операция — InnerArchive << PacketSize
185 Если (IsLoading())
187   Если (Header.CaptureVersion >= CAPTURE_VER_PACKETCOUNT)
190     Вызывает check(Tell() < Header.PacketDataOffset.Get() + Header.PacketDataLength.Get() + (uint32)sizeof(PacketSize) + PacketSize)
194   Если (PacketBufferSize < PacketSize || !ensure(PacketSize <= 134217728))
196     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Bad PacketSize value '%i' in loading packet capture file", PacketSize)
197     Вызывает SetError()
199     Завершает вызов без значения
202   Если (PacketSize > (InnerArchive.TotalSize() - InnerArchive.Tell()))
204     Вызывает UE_LOG(OodleNetworkHandlerComponentLog, Warning, TEXT("PacketSize '%i' greater than remaining file data '%" INT64_FMT "'. Truncated file? ") TEXT("(run server with -forcelogflush to reduce chance of truncated capture files)"), PacketSize, (InnerArchive.TotalSize() - InnerArchive.Tell()))
208     Вызывает SetError()
210     Завершает вызов без значения
214 Вызывает InnerArchive.Serialize(PacketData, PacketSize)
216 Если (IsSaving())
218   Объявляет — uint32 NewPacketCount = Header.PacketCount.Get() + 1;
219   Объявляет — uint32 NewPacketDataLength = Header.PacketDataLength.Get() + static_cast<uint32>(Tell() - StartPos);
221   Вызывает Header.PacketCount.Set(*this, NewPacketCount)
222   Вызывает Header.PacketDataLength.Set(*this, NewPacketDataLength)
224   Если (bImmediateFlush)
226     Вызывает Flush()
```

<a id="sym-130515"></a>

## FPacketCaptureArchive::AppendPacketFile

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 231 · function

```
void FPacketCaptureArchive::AppendPacketFile(FPacketCaptureArchive & InPacketFile)
```

AST · строки 231–272

```
233 Вызывает check(IsSaving())
234 Вызывает check(Tell() != 0)
235 Вызывает check(InPacketFile.IsLoading())
236 Вызывает check(InPacketFile.Tell() == 0)
239 Вызывает InPacketFile.SerializeCaptureHeader()
241 Вызывает check(Header.CaptureVersion == InPacketFile.Header.CaptureVersion)
244 Объявляет — const uint32 BufferSize = 1024 * 1024;
245 Объявляет — uint8* ReadBuffer = new uint8[BufferSize];
248 Цикл с условием — while (InPacketFile.Tell() < InPacketFile.TotalSize())
250   Объявляет — uint32 PacketSize = BufferSize;
252   Вызывает InPacketFile.SerializePacket((void*)ReadBuffer, PacketSize)
254   Если (InPacketFile.IsError())
256     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Error reading packet capture data. Skipping rest of file.")
258     Выходит из ближайшего цикла или switch — break;
262   Вызывает SerializePacket(ReadBuffer, PacketSize)
265 Операция — delete[] ReadBuffer
268 Если (IsSaving() && bImmediateFlush)
270   Вызывает Flush()
```

<a id="sym-130516"></a>

## FPacketCaptureArchive::GetPacketCount

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 275 · function

```
uint32 FPacketCaptureArchive::GetPacketCount()
```

AST · строки 275–326

```
277 Объявляет — uint32 ReturnVal = 0;
279 Если (IsSaving())
281   Записывает в ReturnVal значение Header.PacketCount.Get()
283 Иначе
285   Если (Header.CaptureVersion >= CAPTURE_VER_PACKETCOUNT)
287     Записывает в ReturnVal значение Header.PacketCount.Get()
291   Иначе
293     Объявляет — int64 ArcTotal = InnerArchive.TotalSize();
295     Если (Header.PacketDataOffset.Get() != 0)
297       Вызывает check(Header.PacketDataOffset.Get() != 0)
299       Вызывает SeekPush(Header.PacketDataOffset.Get())
301       Цикл с условием — while ((InnerArchive.Tell() + (int64)sizeof(uint32)) < ArcTotal)
303         Объявляет — uint32 PacketSize = 0;
305         Операция — InnerArchive << PacketSize
307         Объявляет — int64 NewPos = InnerArchive.Tell() + PacketSize;
309         Если (NewPos <= ArcTotal)
311           Вызывает InnerArchive.Seek(NewPos)
312           Операция — ReturnVal++
316       Вызывает SeekPop()
318     Иначе
320       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Skipping packet file because it is malformed.")
325 Возвращает ReturnVal
```

<a id="sym-130517"></a>

## FOodleNetworkDictionaryArchive::FDictionaryHeader::SerializeHeader

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 334 · function

```
void FOodleNetworkDictionaryArchive::FDictionaryHeader::SerializeHeader(FOodleNetworkDictionaryArchive & Ar)
```

Границы Ctags · строки 334–361

```
336 Объявляет — bool bSuccess = true;
338 Операция — Ar << Magic
339 Операция — Ar << DictionaryVersion
340 Операция — Ar << OodleMajorHeaderVersion
341 Операция — Ar << HashTableSize
342 Операция — Ar << DictionaryData
343 Операция — Ar << CompressorData
345 Если (Ar.IsLoading())
347   Если (Magic == 0x11235801)
349     Вызывает LowLevelFatalError(TEXT("Tried to load dictionary from old format. Regenerate dictionary using the trainer commandlet."))
350     Записывает в bSuccess значение false
353   Записывает в bSuccess значение bSuccess && ensure(Magic == DICTIONARY_HEADER_MAGIC)
354   Записывает в bSuccess значение bSuccess && ensure(DictionaryVersion <= DICTIONARY_FILE_VERSION)
357 Если (!bSuccess)
359   Вызывает Ar.SetError()
```

<a id="sym-130518"></a>

## FOodleNetworkDictionaryArchive::FOodleNetworkDictionaryArchive

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 368 · function

```
FOodleNetworkDictionaryArchive::FOodleNetworkDictionaryArchive(FArchive & InInnerArchive)
```

AST · строки 368–377

```
369 Инициализирует — : FOodleNetworkArchiveBase(InInnerArchive) , Header()
372 Если (IsSaving())
374   Записывает в Header.DictionaryVersion значение DICTIONARY_FILE_VERSION
375   Записывает в Header.OodleMajorHeaderVersion значение OODLE2NET_VERSION_MAJOR
```

<a id="sym-130519"></a>

## FOodleNetworkDictionaryArchive::SetDictionaryHeaderValues

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 379 · function

```
void FOodleNetworkDictionaryArchive::SetDictionaryHeaderValues(int32 InHashTableSize,uint32 InWritingOodleVersion)
```

AST · строки 379–385

```
381 Вызывает check(IsSaving())
383 Записывает в Header.HashTableSize значение InHashTableSize
384 Записывает в Header.OodleMajorHeaderVersion значение InWritingOodleVersion
```

<a id="sym-130520"></a>

## FOodleNetworkDictionaryArchive::SerializeHeader

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 387 · function

```
void FOodleNetworkDictionaryArchive::SerializeHeader()
```

Передаёт управление Header.SerializeHeader с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает Header.SerializeHeader(*this)
```

<a id="sym-130521"></a>

## FOodleNetworkDictionaryArchive::SerializeDictionaryAndState

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkArchives.cpp, строка 392 · function

```
void FOodleNetworkDictionaryArchive::SerializeDictionaryAndState(uint8 * & DictionaryData,uint32 & DictionaryBytes,uint8 * & CompactCompresorState,uint32 & CompactCompressorStateBytes)
```

AST · строки 392–412

```
395 Если (IsLoading())
397   Вызывает check(DictionaryData == nullptr)
398   Вызывает check(CompactCompresorState == nullptr)
401   Вызывает SerializeOodleDecompressData(Header.DictionaryData, DictionaryData, DictionaryBytes, true)
402   Вызывает SerializeOodleDecompressData(Header.CompressorData, CompactCompresorState, CompactCompressorStateBytes)
404 Иначе
406   Вызывает check(DictionaryBytes > 0)
407   Вызывает check(CompactCompressorStateBytes > 0)
409   Вызывает SerializeOodleCompressData(Header.DictionaryData, DictionaryData, DictionaryBytes)
410   Вызывает SerializeOodleCompressData(Header.CompressorData, CompactCompresorState, CompactCompressorStateBytes)
```

<a id="sym-130522"></a>

## LexToString

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkFaultHandler.cpp, строка 19 · function

```
const TCHAR * LexToString(EOodleNetResult Enum)
```

AST с фрагментами · строки 19–36

```
21 Объявляет — const TCHAR* ReturnVal = TEXT("::Invalid");
23 Выбор ветви — switch (Enum)
25   Вызывает FOREACH_ENUM_EOODLENETRESULT(CASE_ENUM_TO_TEXT_RET)
28 Цикл с условием — while (*ReturnVal != ':')
30   Операция — ReturnVal++
33 Обновляет ReturnVal операцией += с 2
35 Возвращает ReturnVal
```

<a id="sym-130523"></a>

## FOodleNetworkFaultHandler::InitFaultRecovery

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkFaultHandler.cpp, строка 43 · function

```
void FOodleNetworkFaultHandler::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

AST · строки 43–60

```
45 Объявляет — using namespace UE::Net;
47 Если (FaultRecovery == nullptr)
49   Записывает в FaultRecovery значение InFaultRecovery
51   Если (FaultRecovery != nullptr && CounterIndex == INDEX_NONE)
53     Вызывает FaultRecovery->GetFaultManager().AddResultHandlerPtr(this)
55     Записывает в CounterIndex значение FaultRecovery->AddNewCounter()
57     Вызывает FaultRecovery->RegisterCounterCategory(ENetFaultCounterCategory::NetworkCorruption, CounterIndex)
```

<a id="sym-130524"></a>

## FOodleNetworkFaultHandler::HandleNetResult

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkFaultHandler.cpp, строка 62 · function

```
UE::Net::EHandleNetResult FOodleNetworkFaultHandler::HandleNetResult(UE::Net::FNetResult && InResult)
```

AST · строки 62–102

```
64 Объявляет — using namespace UE::Net;
65 Операция — using FNetFaultEscalationHandler = FNetConnectionFaultRecoveryBase::FNetFaultEscalationHandler;
67 Объявляет — EHandleNetResult ReturnVal = EHandleNetResult::Handled;
68 Объявляет — TNetResult<EOodleNetResult>* CastedResult = Cast<EOodleNetResult>(&InResult);
69 Объявляет — EOodleNetResult OodleResult = (CastedResult != nullptr ? CastedResult->GetResult() : EOodleNetResult::Unknown);
70 Объявляет — FEscalationCounter CounterIncrement;
72 Выбор ветви — switch (OodleResult)
74   Ветка EOodleNetResult::OodleDecodeFailed
75   Ветка EOodleNetResult::OodleSerializePayloadFail
76   Ветка EOodleNetResult::OodleBadDecompressedLength
78     Операция — CounterIncrement.Counter++
80     Выходит из ближайшего цикла или switch — break;
83   Ветка default
85     Записывает в ReturnVal значение EHandleNetResult::NotHandled
87     Выходит из ближайшего цикла или switch — break;
92 Если (ReturnVal != EHandleNetResult::NotHandled && CounterIndex != INDEX_NONE)
94   Объявляет — FEscalationCounter& FrameCounter = FaultRecovery->GetFrameCounter(CounterIndex);
96   Вызывает FrameCounter.AccumulateCounter(CounterIncrement)
98   Записывает в ReturnVal значение FaultRecovery->NotifyHandledFault(MoveTemp(InResult))
101 Возвращает ReturnVal
```

<a id="sym-130525"></a>

## DEFINE_LOG_CATEGORY

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(OodleNetworkHandlerComponentLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-130526"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 54 · prototype

```
DEFINE_STAT(STAT_PacketReservedOodle)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130527"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 57 · prototype

```
DEFINE_STAT(STAT_Oodle_OutRaw)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130528"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 58 · prototype

```
DEFINE_STAT(STAT_Oodle_OutCompressed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130529"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 59 · prototype

```
DEFINE_STAT(STAT_Oodle_OutSavings)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130530"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 60 · prototype

```
DEFINE_STAT(STAT_Oodle_OutTotalSavings)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130531"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 61 · prototype

```
DEFINE_STAT(STAT_Oodle_InRaw)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130532"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 62 · prototype

```
DEFINE_STAT(STAT_Oodle_InCompressed)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130533"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 63 · prototype

```
DEFINE_STAT(STAT_Oodle_InSavings)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130534"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 64 · prototype

```
DEFINE_STAT(STAT_Oodle_InTotalSavings)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130535"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 65 · prototype

```
DEFINE_STAT(STAT_Oodle_CompressFailSavings)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130536"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 66 · prototype

```
DEFINE_STAT(STAT_Oodle_CompressFailSize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130537"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 70 · prototype

```
DEFINE_STAT(STAT_Oodle_InDecompressTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130538"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 71 · prototype

```
DEFINE_STAT(STAT_Oodle_OutCompressTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130539"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 74 · prototype

```
DEFINE_STAT(STAT_Oodle_DictionaryCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130540"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 75 · prototype

```
DEFINE_STAT(STAT_Oodle_DictionaryBytes)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130541"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 76 · prototype

```
DEFINE_STAT(STAT_Oodle_SharedBytes)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130542"></a>

## DEFINE_STAT

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 77 · prototype

```
DEFINE_STAT(STAT_Oodle_StateBytes)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-130543"></a>

## UEOodleDisplayAssert

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 180 · function

```
OO_BOOL STDCALL UEOodleDisplayAssert(const char * File,const int Line,const char * Function,const char * Message)
```

AST · строки 180–188

```
182 Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Oodle Assert: File: %ls, Line: %i, Function: %ls, Message: %ls", UTF8_TO_TCHAR(File), Line, UTF8_TO_TCHAR(Function), UTF8_TO_TCHAR(Message))
187 Возвращает false
```

<a id="sym-130544"></a>

## FOodleNetStats::UpdateStats

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 198 · function

```
void FOodleNetStats::UpdateStats(float DeltaTime)
```

AST · строки 198–242

```
201 Объявляет — const uint32 InRaw = FMath::TruncToInt((float)InDecompressedLength / DeltaTime);
202 Объявляет — const uint32 InCompressed = FMath::TruncToInt((float)InCompressedLength / DeltaTime);
204 Вызывает SET_DWORD_STAT(STAT_Oodle_InRaw, InRaw)
205 Вызывает SET_DWORD_STAT(STAT_Oodle_InCompressed, InCompressed)
207 Объявляет — double InSavings = InCompressedLength > 0 ? ((1.0 - ((double)InCompressedLength/(double)InDecompressedLength)) * 100.0) : 0.0;
209 Вызывает SET_FLOAT_STAT(STAT_Oodle_InSavings, InSavings)
213 Объявляет — uint32 OutRaw = FMath::TruncToInt((float)OutUncompressedLength / DeltaTime);
214 Объявляет — uint32 OutCompressed = FMath::TruncToInt((float)OutCompressedLength / DeltaTime);
216 Вызывает SET_DWORD_STAT(STAT_Oodle_OutRaw, OutRaw)
217 Вызывает SET_DWORD_STAT(STAT_Oodle_OutCompressed, OutCompressed)
219 Объявляет — double OutSavings = OutCompressedLength > 0 ? ((1.0 - ((double)OutCompressedLength/(double)OutUncompressedLength)) * 100.0) : 0.0;
221 Вызывает SET_FLOAT_STAT(STAT_Oodle_OutSavings, OutSavings)
225 Если (TotalInCompressedLength > 0)
227   Вызывает SET_FLOAT_STAT(STAT_Oodle_InTotalSavings, (1.0 - ((double)TotalInCompressedLength/(double)TotalInDecompressedLength)) * 100.0)
230 Если (TotalOutCompressedLength > 0)
232   Вызывает SET_FLOAT_STAT(STAT_Oodle_OutTotalSavings, (1.0 - ((double)TotalOutCompressedLength/(double)TotalOutUncompressedLength)) * 100.0)
238 Записывает в InCompressedLength значение 0
239 Записывает в InDecompressedLength значение 0
240 Записывает в OutCompressedLength значение 0
241 Записывает в OutUncompressedLength значение 0
```

<a id="sym-130545"></a>

## FOodleNetStats::ResetStats

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 244 · function

```
void FOodleNetStats::ResetStats()
```

AST · строки 244–263

```
246 Записывает в InCompressedLength значение 0
247 Записывает в InDecompressedLength значение 0
248 Записывает в OutCompressedLength значение 0
249 Записывает в OutUncompressedLength значение 0
250 Записывает в TotalInCompressedLength значение 0
251 Записывает в TotalInDecompressedLength значение 0
252 Записывает в TotalOutCompressedLength значение 0
253 Записывает в TotalOutUncompressedLength значение 0
255 Вызывает SET_DWORD_STAT(STAT_Oodle_InRaw, 0)
256 Вызывает SET_DWORD_STAT(STAT_Oodle_InCompressed, 0)
257 Вызывает SET_FLOAT_STAT(STAT_Oodle_InSavings, 0.0)
258 Вызывает SET_DWORD_STAT(STAT_Oodle_OutRaw, 0)
259 Вызывает SET_DWORD_STAT(STAT_Oodle_OutCompressed, 0)
260 Вызывает SET_FLOAT_STAT(STAT_Oodle_OutSavings, 0.0)
261 Вызывает SET_FLOAT_STAT(STAT_Oodle_InTotalSavings, 0.0)
262 Вызывает SET_FLOAT_STAT(STAT_Oodle_OutTotalSavings, 0.0)
```

<a id="sym-130546"></a>

## FOodleNetworkDictionary::FOodleNetworkDictionary

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 271 · function

```
FOodleNetworkDictionary::FOodleNetworkDictionary(uint32 InHashTableSize,uint8 * InDictionaryData,uint32 InDictionarySize,OodleNetwork1_Shared * InSharedDictionary,uint32 InSharedDictionarySize,OodleNetwork1UDP_State * InInitialCompressorState,uint32 InCompressorStateSize)
```

AST · строки 271–288

```
274 Инициализирует — : HashTableSize(InHashTableSize) , DictionaryData(InDictionaryData) , DictionarySize(InDictionarySize) , SharedDictionary(InSharedDictionary) , SharedDictionarySize(InSharedDictionarySize) , CompressorState(InInitialCompressorState) , CompressorStateSize(InCompressorStateSize)
282 Ветка препроцессора — #if STATS
283   Вызывает INC_DWORD_STAT(STAT_Oodle_DictionaryCount)
284   Вызывает INC_MEMORY_STAT_BY(STAT_Oodle_DictionaryBytes, (DictionarySize + OODLE_DICTIONARY_SLACK))
285   Вызывает INC_MEMORY_STAT_BY(STAT_Oodle_SharedBytes, SharedDictionarySize)
286   Вызывает INC_MEMORY_STAT_BY(STAT_Oodle_StateBytes, CompressorStateSize)
```

<a id="sym-130547"></a>

## FOodleNetworkDictionary::~FOodleNetworkDictionary

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 290 · function

```
FOodleNetworkDictionary::~FOodleNetworkDictionary()
```

AST · строки 290–313

```
292 Ветка препроцессора — #if STATS
293   Вызывает DEC_DWORD_STAT(STAT_Oodle_DictionaryCount)
294   Вызывает DEC_MEMORY_STAT_BY(STAT_Oodle_DictionaryBytes, (DictionarySize + OODLE_DICTIONARY_SLACK))
295   Вызывает DEC_MEMORY_STAT_BY(STAT_Oodle_SharedBytes, SharedDictionarySize)
296   Вызывает DEC_MEMORY_STAT_BY(STAT_Oodle_StateBytes, CompressorStateSize)
299 Если (DictionaryData != nullptr)
301   Операция — delete [] DictionaryData
304 Если (SharedDictionary != nullptr)
306   Вызывает FMemory::Free(SharedDictionary)
309 Если (CompressorState != nullptr)
311   Вызывает FMemory::Free(CompressorState)
```

<a id="sym-130548"></a>

## OodleNetworkHandlerComponent::OodleNetworkHandlerComponent

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 320 · function

```
OodleNetworkHandlerComponent::OodleNetworkHandlerComponent()
```

AST · строки 320–342

```
321 Инициализирует — : HandlerComponent(FName(TEXT("OodleNetworkHandlerComponent"))) , bEnableOodle(false) , ServerEnableMode(EOodleNetworkEnableMode::AlwaysEnabled) , ClientEnableMode(EOodleNetworkEnableMode::AlwaysEnabled) #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING , InPacketLog(nullptr) , OutPacketLog(nullptr) , bUseDictionaryIfPresent(false) , bCaptureMode(false) #endif , NetAnalyticsData() , bOodleNetworkAnalytics(false) , ServerDictionary() , ClientDictionary() , bInitializedDictionaries(false)
337 Вызывает SetActive(true)
339 Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
340   Вызывает OodleComponentList.Add(this)
```

<a id="sym-130549"></a>

## OodleNetworkHandlerComponent::~OodleNetworkHandlerComponent

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 344 · function

```
OodleNetworkHandlerComponent::~OodleNetworkHandlerComponent()
```

AST · строки 344–355

```
346 Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
347   Вызывает OodleComponentList.Remove(this)
349   Вызывает FreePacketLogs()
353 Вызывает FreeDictionary(ServerDictionary)
354 Вызывает FreeDictionary(ClientDictionary)
```

<a id="sym-130550"></a>

## OodleNetworkHandlerComponent::CountBytes

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 357 · function

```
void OodleNetworkHandlerComponent::CountBytes(FArchive & Ar) const
```

AST · строки 357–363

```
359 Вызывает HandlerComponent::CountBytes(Ar)
361 Объявляет — const SIZE_T SizeOfThis = sizeof(*this) - sizeof(HandlerComponent);
362 Вызывает Ar.CountBytes(SizeOfThis, SizeOfThis)
```

<a id="sym-130551"></a>

## OodleNetworkHandlerComponent::InitFirstRunConfig

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 365 · function

```
void OodleNetworkHandlerComponent::InitFirstRunConfig()
```

AST · строки 365–383

```
369 Если (!GConfig->DoesSectionExist(OODLE_INI_SECTION, GEngineIni))
371   Вызывает GConfig->SetBool(OODLE_INI_SECTION, TEXT("bEnableOodle"), true, GEngineIni)
373   Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
374     Вызывает GConfig->SetBool(OODLE_INI_SECTION, TEXT("bUseDictionaryIfPresent"), false, GEngineIni)
375     Вызывает GConfig->SetString(OODLE_INI_SECTION, TEXT("PacketLogFile"), TEXT("PacketDump"), GEngineIni)
378   Вызывает GConfig->SetString(OODLE_INI_SECTION, TEXT("ServerDictionary"), TEXT(""), GEngineIni)
379   Вызывает GConfig->SetString(OODLE_INI_SECTION, TEXT("ClientDictionary"), TEXT(""), GEngineIni)
381   Вызывает GConfig->Flush(false)
```

<a id="sym-130552"></a>

## OodleNetworkHandlerComponent::Initialize

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 385 · function

```
void OodleNetworkHandlerComponent::Initialize()
```

AST · строки 385–509

```
387 Ветка препроцессора — #if OODLE_HANDLER_VERBOSE_LOG
388   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "OodleNetworkHandlerComponent::Initialize")
392 Вызывает SET_DWORD_STAT(STAT_Oodle_CompressFailSavings, 0)
393 Вызывает SET_DWORD_STAT(STAT_Oodle_CompressFailSize, 0)
395 Вызывает InitFirstRunConfig()
398 Вызывает GConfig->GetBool(OODLE_INI_SECTION, TEXT("bEnableOodle"), bEnableOodle, GEngineIni)
400 Ветка препроцессора — #if OODLE_HANDLER_VERBOSE_LOG
401   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "OodleNetworkHandlerComponent::bEnableOodle = %ls", bEnableOodle ? TEXT("yes") : TEXT("no"))
404 Если (!bEnableOodle && bOodleForceEnable)
406   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Force-enabling Oodle from commandline.")
407   Записывает в bEnableOodle значение true
410 Объявляет — FString CurEnableModeStr;
411 Объявляет — UEnum* EnableModeEnum = StaticEnum<EOodleNetworkEnableMode>();
412 Объявляет — bool bSetServerEnableMode = false;
413 Объявляет — bool bSetClientEnableMode = false;
414 Объявляет — auto SetEnableModeFromStr = [&EnableModeEnum](EOodleNetworkEnableMode& OutMode, FString ModeStr) -> bool { bool bSuccess = false; int64 EnumVal = EnableModeEnum->GetValueByNameString(ModeStr); if (EnumVal != INDEX_NONE) { OutMode = (EOodleNetworkEnableMode)EnumVal; bSuccess = true; } else { UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Failed to parse EOodleNetworkEnableMode value '%ls'", *ModeStr); } return bSuccess; };
434 Записывает в CurEnableModeStr значение CVarOodleServerEnableMode.GetValueOnAnyThread()
436 Записывает в bSetServerEnableMode значение CurEnableModeStr.Len() > 0 && SetEnableModeFromStr(ServerEnableMode, CurEnableModeStr)
438 Если (!bSetServerEnableMode)
440   Записывает в bSetServerEnableMode значение GConfig->GetString(OODLE_INI_SECTION, TEXT("ServerEnableMode"), CurEnableModeStr, GEngineIni) && SetEnableModeFromStr(ServerEnableMode, CurEnableModeStr)
445 Записывает в CurEnableModeStr значение CVarOodleClientEnableMode.GetValueOnAnyThread()
447 Записывает в bSetClientEnableMode значение CurEnableModeStr.Len() > 0 && SetEnableModeFromStr(ClientEnableMode, CurEnableModeStr)
449 Если (!bSetClientEnableMode)
451   Записывает в bSetClientEnableMode значение GConfig->GetString(OODLE_INI_SECTION, TEXT("ClientEnableMode"), CurEnableModeStr, GEngineIni) && SetEnableModeFromStr(ClientEnableMode, CurEnableModeStr)
457 Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
458   Вызывает GConfig->GetBool(OODLE_INI_SECTION, TEXT("bUseDictionaryIfPresent"), bUseDictionaryIfPresent, GEngineIni)
460   Если (!bUseDictionaryIfPresent && bOodleForceEnable)
462     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Force-enabling 'bUseDictionaryIfPresent', due to -Oodle on commandline.")
463     Записывает в bUseDictionaryIfPresent значение true
467 Если (bEnableOodle)
470   Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
472     Записывает в bCaptureMode значение FParse::Param(FCommandLine::Get(), TEXT("OodleCapturing"))
474     Ветка препроцессора — #if OODLE_HANDLER_VERBOSE_LOG
475       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "OodleNetworkHandlerComponent::bCaptureMode = %ls", bCaptureMode ? TEXT("yes") : TEXT("no"))
478     Если (bCaptureMode)
480       Объявляет — int32 CapturePercentage = 100;
481       Вызывает FParse::Value(FCommandLine::Get(), TEXT("CapturePercentage="), CapturePercentage)
483       Объявляет — int32 RandNum = FMath::RandRange(0, 100);
484       Объявляет — const bool bShouldEnableCapture = (RandNum <= CapturePercentage);
485       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Enabling Oodle capture mode: [%ls]. Random number is: %d, Capture Percentage is: %d, random number must be less than capture percentage to capture.", bShouldEnableCapture ? TEXT("TRUE") : TEXT("FALSE"), RandNum, CapturePercentage)
486       Если (bShouldEnableCapture)
488         Вызывает InitializePacketLogs()
491     Ветка препроцессора — #else
494       Ветка препроцессора — #if OODLE_HANDLER_VERBOSE_LOG
495         Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "build config does not allow -OodleCapturing")
500   Объявляет — EOodleNetworkEnableMode EnableMode = (Handler->Mode == UE::Handler::Mode::Server ? ServerEnableMode : ClientEnableMode);
502   Если (EnableMode == EOodleNetworkEnableMode::AlwaysEnabled)
504     Вызывает InitializeDictionaries()
508 Вызывает Initialized()
```

<a id="sym-130553"></a>

## OodleNetworkHandlerComponent::Initialize::__anone2a6a38c0102

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 415 · function

```
bool OodleNetworkHandlerComponent::Initialize::__anone2a6a38c0102(EOodleNetworkEnableMode& OutMode, FString ModeStr)
```

Лямбда AST · строки 415–431

```
414 Захват лямбды — [&EnableModeEnum]
416 Объявляет — bool bSuccess = false;
418 Объявляет — int64 EnumVal = EnableModeEnum->GetValueByNameString(ModeStr);
420 Если (EnumVal != INDEX_NONE)
422   Записывает в OutMode значение (EOodleNetworkEnableMode)EnumVal
423   Записывает в bSuccess значение true
425 Иначе
427   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Failed to parse EOodleNetworkEnableMode value '%ls'", *ModeStr)
430 Возвращает bSuccess
```

<a id="sym-130554"></a>

## OodleNetworkHandlerComponent::InitFaultRecovery

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 511 · function

```
void OodleNetworkHandlerComponent::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

Передаёт управление OodleNetworkFaultHandler.InitFaultRecovery с аргументами InFaultRecovery. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает OodleNetworkFaultHandler.InitFaultRecovery(InFaultRecovery)
```

<a id="sym-130555"></a>

## OodleNetworkHandlerComponent::InitializeDictionaries

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 516 · function

```
void OodleNetworkHandlerComponent::InitializeDictionaries()
```

AST с фрагментами · строки 516–557

```
518 Объявляет — FString ServerDictionaryPath;
519 Объявляет — FString ClientDictionaryPath;
520 Объявляет — bool bGotDictionaryPath = false;
522 Записывает в bInitializedDictionaries значение true
524 Ветка препроцессора — #if (!UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING) && OODLE_USE_FALLBACK_DICTIONARY
525   Если (bUseDictionaryIfPresent)
527     Записывает в bGotDictionaryPath значение FindFallbackDictionaries(ServerDictionaryPath, ClientDictionaryPath)
531 Если (!bGotDictionaryPath)
533   Записывает в bGotDictionaryPath значение GetDictionaryPaths(ServerDictionaryPath, ClientDictionaryPath, false)
536 Если (bGotDictionaryPath)
538   Вызывает InitializeDictionary(ServerDictionaryPath, ServerDictionary)
539   Вызывает InitializeDictionary(ClientDictionaryPath, ClientDictionary)
541 Иначе
543   Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
544     Если (bCaptureMode)
546       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Failed to load Oodle dictionaries. Continuing due to capture mode.")
548     Фрагмент с неоднозначным синтаксисом — else
553   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Failed to load Oodle dictionaries.")
554   Записывает в bInitializedDictionaries значение false
```

<a id="sym-130556"></a>

## OodleNetworkHandlerComponent::RemoteInitializeDictionaries

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 559 · function

```
void OodleNetworkHandlerComponent::RemoteInitializeDictionaries()
```

AST · строки 559–571

```
561 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Oodle_RemoteInitializeDictionaries)
563 Вызывает InitializeDictionaries()
565 Если (bOodleNetworkAnalytics && NetAnalyticsData.IsValid())
567   Объявляет — FOodleNetworkAnalyticsVars* AnalyticsVars = NetAnalyticsData->GetLocalData();
569   Операция — AnalyticsVars->NumOodleNetworkHandlersCompressionEnabled++
```

<a id="sym-130557"></a>

## OodleNetworkHandlerComponent::InitializeDictionary

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 573 · function

```
void OodleNetworkHandlerComponent::InitializeDictionary(FString FilePath,TSharedPtr<FOodleNetworkDictionary> & OutDictionary)
```

AST · строки 573–661

```
575 Объявляет — TSharedPtr<FOodleNetworkDictionary>* DictionaryRef = DictionaryMap.Find(FilePath);
578 Если (DictionaryRef == nullptr)
580   Объявляет — TUniquePtr<FArchive> ReadArc(IFileManager::Get().CreateFileReader(*FilePath));
582   Если (ReadArc != nullptr)
584     Объявляет — FOodleNetworkDictionaryArchive BoundArc(*ReadArc);
586     Объявляет — uint8* DictionaryData = nullptr;
587     Объявляет — uint32 DictionaryBytes = 0;
588     Объявляет — uint8* CompactCompressorState = nullptr;
589     Объявляет — uint32 CompactCompressorStateBytes = 0;
591     Вызывает BoundArc.SerializeHeader()
592     Вызывает BoundArc.SerializeDictionaryAndState(DictionaryData, DictionaryBytes, CompactCompressorState, CompactCompressorStateBytes)
594     Если (!BoundArc.IsError())
596       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Loading dictionary file: %ls", *FilePath)
599       Объявляет — uint32 CompressorStateSize = static_cast<uint32>(OodleNetwork1UDP_State_Size());
600       Объявляет — OodleNetwork1UDP_State* CompressorState = (OodleNetwork1UDP_State*)FMemory::Malloc(CompressorStateSize);
602       Объявляет — OO_BOOL UncompactOk = OodleNetwork1UDP_State_Uncompact_ForVersion(CompressorState, (OodleNetwork1UDP_StateCompacted*)CompactCompressorState, BoundArc.Header.OodleMajorHeaderVersion);
603       Если ( ! UncompactOk )
605         Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "OodleNetwork1UDP_State_Uncompact failed!")
608         Записывает в bEnableOodle значение false
609         Завершает вызов без значения
613       Объявляет — int32 HashTableSize = BoundArc.Header.HashTableSize.Get();
614       Объявляет — uint32 SharedDictionarySize = static_cast<uint32>(OodleNetwork1_Shared_Size(HashTableSize));
615       Объявляет — OodleNetwork1_Shared* SharedDictionary = (OodleNetwork1_Shared*)FMemory::Malloc(SharedDictionarySize);
617       Вызывает OodleNetwork1_Shared_SetWindow(SharedDictionary, HashTableSize, (void*)DictionaryData, DictionaryBytes)
621       Объявляет — FOodleNetworkDictionary* NewDictionary = new FOodleNetworkDictionary(HashTableSize, DictionaryData, DictionaryBytes, SharedDictionary, SharedDictionarySize, CompressorState, CompressorStateSize);
624       Записывает в DictionaryRef значение &DictionaryMap.Add(FilePath, MakeShareable(NewDictionary))
627       Если (CompactCompressorState != nullptr)
629         Операция — delete [] CompactCompressorState
632     Иначе
634       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Error loading dictionary file: %ls", *FilePath)
636       Если (DictionaryData != nullptr)
638         Операция — delete [] DictionaryData
641       Если (CompactCompressorState != nullptr)
643         Операция — delete [] CompactCompressorState
648     Вызывает ReadArc->Close()
650   Иначе
652     Вызывает LowLevelFatalError(TEXT("Incorrect DictionaryFile Provided"))
657 Если (DictionaryRef != nullptr)
659   Записывает в OutDictionary значение *DictionaryRef
```

<a id="sym-130558"></a>

## OodleNetworkHandlerComponent::FreeDictionary

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 663 · function

```
void OodleNetworkHandlerComponent::FreeDictionary(TSharedPtr<FOodleNetworkDictionary> & InDictionary)
```

AST · строки 663–684

```
665 Если (InDictionary.IsValid())
668   Объявляет — bool bLastDictionaryRef = InDictionary.GetSharedReferenceCount() == 2;
670   Если (bLastDictionaryRef)
672     Цикл — for (FDictionaryMap::TIterator It(DictionaryMap); It; ++It)
674       Если (It.Value() == InDictionary)
676         Вызывает It.RemoveCurrent()
677         Выходит из ближайшего цикла или switch — break;
682   Вызывает InDictionary.Reset()
```

<a id="sym-130559"></a>

## OodleNetworkHandlerComponent::GetDictionaryPaths

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 686 · function

```
bool OodleNetworkHandlerComponent::GetDictionaryPaths(FString & OutServerDictionary,FString & OutClientDictionary,bool bFailFatal)
```

AST с фрагментами · строки 686–759

```
688 Объявляет — bool bSuccess = false;
690 Объявляет — FString ServerDictionaryPath;
691 Объявляет — FString ClientDictionaryPath;
693 Записывает в bSuccess значение GConfig->GetString(OODLE_INI_SECTION, TEXT("ServerDictionary"), ServerDictionaryPath, GEngineIni)
694 Записывает в bSuccess значение bSuccess && GConfig->GetString(OODLE_INI_SECTION, TEXT("ClientDictionary"), ClientDictionaryPath, GEngineIni)
696 Если (bSuccess && (ServerDictionaryPath.Len() <= 0 || ClientDictionaryPath.Len() <= 0))
698   Объявляет — const TCHAR* Msg = TEXT("Specify both Server/Client dictionaries for Oodle compressor in DefaultEngine.ini")
699   Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
700     Вызывает TEXT(", or run Server and Client with -OodleCapturing and generate a dictionary.")
702   Операция — ;
704   Если (bFailFatal)
706     Вызывает LowLevelFatalError(TEXT("%s"), Msg)
708   Иначе
710     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "%ls", Msg)
713   Записывает в bSuccess значение false
716 Если (bSuccess)
719   Записывает в ServerDictionaryPath значение FPaths::Combine(*FPaths::ProjectDir(), *ServerDictionaryPath)
720   Записывает в ClientDictionaryPath значение FPaths::Combine(*FPaths::ProjectDir(), *ClientDictionaryPath)
722   Вызывает FPaths::CollapseRelativeDirectories(ServerDictionaryPath)
723   Вызывает FPaths::CollapseRelativeDirectories(ClientDictionaryPath)
725   Вызывает FPaths::NormalizeDirectoryName(ServerDictionaryPath)
726   Вызывает FPaths::NormalizeDirectoryName(ClientDictionaryPath)
729   Если (!ServerDictionaryPath.StartsWith(FPaths::ProjectDir()) || !ClientDictionaryPath.StartsWith(FPaths::ProjectDir()))
731     Объявляет — const TCHAR* Msg = TEXT("DictionaryFile not allowed to use ../ paths to escape game directory.");
733     Если (bFailFatal)
735       Вызывает LowLevelFatalError(TEXT("%s"), Msg)
737     Иначе
739       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "%ls", Msg)
742     Записывает в bSuccess значение false
746 Если (bSuccess)
748   Записывает в OutServerDictionary значение ServerDictionaryPath
749   Записывает в OutClientDictionary значение ClientDictionaryPath
751 Иначе
753   Записывает в OutServerDictionary значение TEXT("")
754   Записывает в OutClientDictionary значение TEXT("")
758 Возвращает bSuccess
```

<a id="sym-130560"></a>

## OodleNetworkHandlerComponent::FindFallbackDictionaries

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 762 · function

```
bool OodleNetworkHandlerComponent::FindFallbackDictionaries(FString & OutServerDictionary,FString & OutClientDictionary,bool bTestOnly)
```

AST · строки 762–849

```
765 Объявляет — bool bSuccess = false;
767 Записывает в OutServerDictionary значение TEXT("")
768 Записывает в OutClientDictionary значение TEXT("")
771 Объявляет — FString DefaultServerDicPath;
772 Объявляет — FString DefaultClientDicPath;
773 Объявляет — IFileManager& FileMan = IFileManager::Get();
775 Записывает в bSuccess значение GetDictionaryPaths(DefaultServerDicPath, DefaultClientDicPath, false)
777 Записывает в bSuccess значение bSuccess && FileMan.FileExists(*DefaultServerDicPath)
778 Записывает в bSuccess значение bSuccess && FileMan.FileExists(*DefaultClientDicPath)
781 Если (bSuccess)
783   Записывает в OutServerDictionary значение DefaultServerDicPath
784   Записывает в OutClientDictionary значение DefaultClientDicPath
787 Иначе
789   Объявляет — TArray<FString> DictionaryList;
791   Вызывает FileMan.FindFilesRecursive(DictionaryList, *FPaths::ProjectDir(), TEXT("*.udic"), true, false)
793   Если (DictionaryList.Num() > 0)
796     Вызывает DictionaryList.Sort()
799     Объявляет — int32 FoundServerIdx = DictionaryList.IndexOfByPredicate( [](const FString& CurEntry) { return CurEntry.Contains(TEXT("Server")) || CurEntry.Contains(TEXT("Output")); });
805     Объявляет — int32 FoundClientIdx = DictionaryList.IndexOfByPredicate( [](const FString& CurEntry) { return CurEntry.Contains(TEXT("Client")) || CurEntry.Contains(TEXT("Input")); });
811     Записывает в bSuccess значение FoundServerIdx != INDEX_NONE && FoundClientIdx != INDEX_NONE
813     Если (!bTestOnly)
815       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Searched for Oodle dictionary files, and selected the following non-default dictionaries:")
819     Если (bSuccess)
821       Записывает в OutServerDictionary значение DictionaryList[FoundServerIdx]
822       Записывает в OutClientDictionary значение DictionaryList[FoundClientIdx]
824     Иначе
827       Объявляет — int32 DicIdx = FMath::Max3(0, FoundServerIdx, FoundClientIdx);
829       Записывает в OutServerDictionary значение DictionaryList[DicIdx]
830       Записывает в OutClientDictionary значение DictionaryList[DicIdx]
832       Записывает в bSuccess значение true
834       Если (!bTestOnly)
836         Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "WARNING: Using the same dictionary for both server/client!")
840     Если (!bTestOnly)
842       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "   Server: %ls", *OutServerDictionary)
843       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "   Client: %ls", *OutClientDictionary)
848 Возвращает bSuccess
```

<a id="sym-130561"></a>

## OodleNetworkHandlerComponent::FindFallbackDictionaries::__anone2a6a38c0202

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 801 · function

```
OodleNetworkHandlerComponent::FindFallbackDictionaries::__anone2a6a38c0202(const FString& CurEntry)
```

Лямбда AST · строки 801–803

```
800 Захват лямбды — []
802 Возвращает CurEntry.Contains(TEXT("Server")) || CurEntry.Contains(TEXT("Output"))
```

<a id="sym-130562"></a>

## OodleNetworkHandlerComponent::FindFallbackDictionaries::__anone2a6a38c0302

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 807 · function

```
OodleNetworkHandlerComponent::FindFallbackDictionaries::__anone2a6a38c0302(const FString& CurEntry)
```

Лямбда AST · строки 807–809

```
806 Захват лямбды — []
808 Возвращает CurEntry.Contains(TEXT("Client")) || CurEntry.Contains(TEXT("Input"))
```

<a id="sym-130563"></a>

## OodleNetworkHandlerComponent::InitializePacketLogs

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 851 · function

```
void OodleNetworkHandlerComponent::InitializePacketLogs()
```

AST · строки 851–911

```
856 Если (bCaptureMode && Handler->Mode == UE::Handler::Mode::Server && InPacketLog == nullptr && OutPacketLog == nullptr)
858   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
859   Объявляет — FString ReadOutputLogDirectory = FPaths::Combine(*GOodleSaveDir, TEXT("Server"));
860   Объявляет — FString BaseFilename;
862   Ветка препроцессора — #if OODLE_HANDLER_VERBOSE_LOG
863     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "ReadOutputLogDirectory : %ls", *ReadOutputLogDirectory )
866   Вызывает PlatformFile.CreateDirectoryTree(*ReadOutputLogDirectory)
867   Вызывает PlatformFile.CreateDirectoryTree(*FPaths::Combine(*ReadOutputLogDirectory, TEXT("Input")))
868   Вызывает PlatformFile.CreateDirectoryTree(*FPaths::Combine(*ReadOutputLogDirectory, TEXT("Output")))
869   Вызывает GConfig->GetString(OODLE_INI_SECTION, TEXT("PacketLogFile"), BaseFilename, GEngineIni)
871   Записывает в BaseFilename значение FPaths::GetBaseFilename(BaseFilename)
873   Записывает в BaseFilename значение BaseFilename + TEXT("_") + FApp::GetBranchName() + TEXT("_") + *FString::Printf(TEXT("%d"), FEngineVersion::Current().GetChangelist()) + TEXT("_") + *FString::Printf(TEXT("%d"), FPlatformProcess::GetCurrentProcessId()) + TEXT("_") + FDateTime::Now().ToString()
878   Объявляет — FString PreExtInFilePath = FPaths::Combine(*ReadOutputLogDirectory, TEXT("Input"), *(BaseFilename + TEXT("_Input")));
881   Объявляет — FString PreExtOutFilePath = FPaths::Combine(*ReadOutputLogDirectory, TEXT("Output"), *(BaseFilename + TEXT("_Output")));
884   Объявляет — FString InPath = PreExtInFilePath + CAPTURE_EXT;
885   Объявляет — FString OutPath = PreExtOutFilePath + CAPTURE_EXT;
888   Цикл — for (int32 i=1; PlatformFile.FileExists(*InPath) || PlatformFile.FileExists(*OutPath); i++)
890     Записывает в InPath значение PreExtInFilePath + FString::Printf(TEXT("_%i"), i) + CAPTURE_EXT
891     Записывает в OutPath значение PreExtOutFilePath + FString::Printf(TEXT("_%i"), i) + CAPTURE_EXT
894   Объявляет — FArchive* InArc = IFileManager::Get().CreateFileWriter(*InPath);
895   Объявляет — FArchive* OutArc = (InArc != nullptr ? IFileManager::Get().CreateFileWriter(*OutPath) : nullptr);
897   Записывает в InPacketLog значение (InArc != nullptr ? new FPacketCaptureArchive(*InArc) : nullptr)
898   Записывает в OutPacketLog значение (OutArc != nullptr ? new FPacketCaptureArchive(*OutArc) : nullptr)
901   Если (InPacketLog != nullptr && OutPacketLog != nullptr)
903     Вызывает InPacketLog->SerializeCaptureHeader()
904     Вызывает OutPacketLog->SerializeCaptureHeader()
906   Иначе
908     Вызывает LowLevelFatalError(TEXT("Failed to create files '%s' and '%s'"), *InPath, *OutPath)
```

<a id="sym-130564"></a>

## OodleNetworkHandlerComponent::FreePacketLogs

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 913 · function

```
void OodleNetworkHandlerComponent::FreePacketLogs()
```

AST · строки 913–936

```
915 Если (OutPacketLog != nullptr)
917   Вызывает OutPacketLog->Close()
919   Объявляет — TUniquePtr<FArchive> InnerDeleter(&OutPacketLog->GetInnerArchive());
921   Операция — delete OutPacketLog
923   Записывает в OutPacketLog значение nullptr
926 Если (InPacketLog != nullptr)
928   Вызывает InPacketLog->Close()
930   Объявляет — TUniquePtr<FArchive> InnerDeleter(&InPacketLog->GetInnerArchive());
932   Операция — delete InPacketLog
934   Записывает в InPacketLog значение nullptr
```

<a id="sym-130565"></a>

## OodleNetworkHandlerComponent::IsValid

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 939 · function

```
bool OodleNetworkHandlerComponent::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 939–942

```
941 Возвращает true
```

<a id="sym-130566"></a>

## OodleNetworkHandlerComponent::Incoming

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 944 · function

```
void OodleNetworkHandlerComponent::Incoming(FIncomingPacketRef PacketRef)
```

AST · строки 944–1138

```
946 Объявляет — using namespace UE::Net;
948 Объявляет — FBitReader& Packet = PacketRef.Packet;
949 Объявляет — FInPacketTraits& Traits = PacketRef.Traits;
951 Ветка препроцессора — #if !UE_BUILD_SHIPPING
953   Вызывает check(Packet.GetPosBits() == 0)
956 Если (bEnableOodle)
958   Объявляет — const uint8* PacketData = Packet.GetData();
959   Объявляет — uint32 PacketBytes = Packet.GetNumBytes();
962   Если (PacketBytes > 0 && PacketData[0] != 0)
964     Объявляет — const bool bIsServer = (Handler->Mode == UE::Handler::Mode::Server);
967     Если (!bInitializedDictionaries && (bIsServer ? ServerEnableMode : ClientEnableMode) == EOodleNetworkEnableMode::WhenCompressedPacketReceived)
969       Вызывает RemoteInitializeDictionaries()
972     Объявляет — FOodleNetworkDictionary* CurDict = (bIsServer ? ClientDictionary.Get() : ServerDictionary.Get());
974     Если (CurDict != nullptr)
976       Объявляет — uint32 BeforeDecompressedLength = static_cast<uint32>(Packet.GetBytesLeft());
979       Объявляет — uint32 ExtraBytes = 1;
980       Объявляет — uint32 DecompressedLength = PacketData[0];
981       Если (DecompressedLength >= 252)
983         Если (PacketBytes < 2)
985           Ветка препроцессора — #if !UE_BUILD_SHIPPING
986             Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Couldn't decode uncompressed length")
988           Завершает вызов без значения
991         Записывает в ExtraBytes значение 2
992         Обновляет DecompressedLength операцией += с PacketData[1] << 2
996       Операция — static_assert(MAX_OODLE_PACKET_BYTES <= 16384, "Oodle packet max size is too big");
998       Если (DecompressedLength < MAX_OODLE_PACKET_BYTES)
1003         Объявляет — uint32 CompressedData[MAX_OODLE_BUFFER];
1004         Операция — static_assert(MAX_OODLE_PACKET_BYTES + OODLENETWORK1_DECOMP_BUF_OVERREAD_LEN <= sizeof(CompressedData), "Bad MAX_OODLE_BUFFER value");
1006         Объявляет — uint32 CompressedLength = PacketBytes - ExtraBytes;
1007         Вызывает FPlatformMemory::Memcpy(CompressedData, PacketData + ExtraBytes, CompressedLength)
1009         Объявляет — FBitReader DecompressedPacket { nullptr, DecompressedLength * 8 };
1010         Объявляет — uint8* DecompressedData = DecompressedPacket.GetData();
1012         Объявляет — bool bSuccess;
1014         Вызывает UE_OODLE_LIGHTWEIGHT_TIME_GUARD_DECLARE(Incoming, UE::Oodle::GOodleTimeguardThresholdMS)
1017         Ветка препроцессора — #if !UE_BUILD_SHIPPING
1018           Вызывает SCOPE_CYCLE_COUNTER(STAT_Oodle_InDecompressTime)
1019           Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Oodle_InDecompressTime)
1024         Вызывает UE_OODLE_LIGHTWEIGHT_TIME_GUARD_BEGIN(Incoming)
1026         Записывает в bSuccess значение !!OodleNetwork1UDP_Decode(CurDict->CompressorState, CurDict->SharedDictionary, CompressedData, CompressedLength, DecompressedData, DecompressedLength)
1029         Вызывает UE_OODLE_LIGHTWEIGHT_TIME_GUARD_END(Incoming)
1032         Вызывает UE_OODLE_LIGHTWEIGHT_TIME_GUARD_REPORT(Incoming)
1035         Если (!bSuccess)
1037           Ветка препроцессора — #if !UE_BUILD_SHIPPING
1038             Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Error decoding Oodle network data.")
1043           Вызывает Packet.SetError()
1045           Вызывает AddToChainResultPtr(Traits.ExtendedError, EOodleNetResult::OodleDecodeFailed)
1049         Если (bSuccess)
1051           Записывает в Packet значение MoveTemp(DecompressedPacket)
1053           Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
1054             Если (bCaptureMode && Handler->Mode == UE::Handler::Mode::Server && InPacketLog != nullptr)
1056               Ветка препроцессора — #if !UE_BUILD_SHIPPING
1057                 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Oodle_InCaptureTime)
1058                 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Oodle_InCaptureTime)
1059                 Вызывает UE::Net::SetDiscardTimeguardMeasurement(true)
1062               Вызывает InPacketLog->SerializePacket((void*)Packet.GetData(), DecompressedLength)
1066           Ветка препроцессора — #if STATS
1067             Вызывает GOodleNetStats.IncomingStats(CompressedLength, DecompressedLength)
1070           Если (bOodleNetworkAnalytics && NetAnalyticsData.IsValid())
1072             Объявляет — FOodleNetworkAnalyticsVars* AnalyticsVars = NetAnalyticsData->GetLocalData();
1074             Операция — AnalyticsVars->InCompressedNum++
1075             Обновляет AnalyticsVars->InCompressedWithOverheadLengthTotal операцией += с BeforeDecompressedLength
1076             Обновляет AnalyticsVars->InCompressedLengthTotal операцией += с CompressedLength
1077             Обновляет AnalyticsVars->InDecompressedLengthTotal операцией += с DecompressedLength
1080         Иначе
1082           Вызывает Packet.SetError()
1085       Иначе
1087         Ветка препроцессора — #if !UE_BUILD_SHIPPING
1088           Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Received packet with DecompressedLength (%i) >= MAX_OODLE_PACKET_SIZE", DecompressedLength)
1092         Вызывает Packet.SetError()
1093         Вызывает AddToChainResultPtr(Traits.ExtendedError, EOodleNetResult::OodleBadDecompressedLength)
1096     Иначе
1098       Вызывает LowLevelFatalError(TEXT("Received compressed packet, but no dictionary is present for decompression."))
1100       Вызывает Packet.SetError()
1101       Вызывает AddToChainResultPtr(Traits.ExtendedError, EOodleNetResult::OodleNoDictionary)
1102       Вызывает AddToChainResultPtr(Traits.ExtendedError, ENetCloseResult::NotRecoverable)
1105   Иначе
1108     Вызывает Packet.Skip(8)
1110     Если (bOodleNetworkAnalytics && NetAnalyticsData.IsValid())
1112       Объявляет — FOodleNetworkAnalyticsVars* AnalyticsVars = NetAnalyticsData->GetLocalData();
1113       Объявляет — uint32 PacketSize = static_cast<uint32>(Packet.GetBytesLeft());
1115       Операция — AnalyticsVars->InNotCompressedNum++
1116       Обновляет AnalyticsVars->InNotCompressedLengthTotal операцией += с PacketSize
1119     Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
1120       Если (bCaptureMode && Handler->Mode == UE::Handler::Mode::Server && InPacketLog != nullptr)
1122         Объявляет — uint32 SizeOfPacket = static_cast<uint32>(Packet.GetBytesLeft());
1124         Если (SizeOfPacket > 0)
1126           Ветка препроцессора — #if !UE_BUILD_SHIPPING
1127             Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Oodle_InCaptureTime)
1128             Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Oodle_InCaptureTime)
1129             Вызывает UE::Net::SetDiscardTimeguardMeasurement(true)
1132           Вызывает InPacketLog->SerializePacket((void*)Packet.GetData(), SizeOfPacket)
```

<a id="sym-130567"></a>

## OodleNetworkHandlerComponent::Outgoing

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1140 · function

```
void OodleNetworkHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST · строки 1140–1405

```
1144 Если (bEnableOodle)
1146   Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
1147     Если (bCaptureMode && Handler->Mode == UE::Handler::Mode::Server && OutPacketLog != nullptr)
1149       Объявляет — uint32 SizeOfPacket = static_cast<uint32>(Packet.GetNumBytes());
1151       Если (SizeOfPacket > 0)
1153         Ветка препроцессора — #if !UE_BUILD_SHIPPING
1154           Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Oodle_OutCaptureTime)
1155           Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Oodle_OutCaptureTime)
1156           Вызывает UE::Net::SetDiscardTimeguardMeasurement(true)
1159         Вызывает OutPacketLog->SerializePacket((void*)Packet.GetData(), SizeOfPacket)
1164   Объявляет — FOodleNetworkAnalyticsVars* AnalyticsVars = (bOodleNetworkAnalytics && NetAnalyticsData.IsValid()) ? NetAnalyticsData->GetLocalData() : nullptr;
1165   Объявляет — const bool bIsServer = (Handler->Mode == UE::Handler::Mode::Server);
1166   Объявляет — FOodleNetworkDictionary* CurDict = (bIsServer ? ServerDictionary.Get() : ClientDictionary.Get());
1167   Объявляет — uint32 UncompressedBytes = static_cast<uint32>(Packet.GetNumBytes());
1168   Объявляет — bool bSkipCompressionClientDisabled = false;
1169   Объявляет — bool bSkipCompressionTooSmall = false;
1170   Объявляет — bool bSkipCompression = false;
1172   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1174     Записывает в bSkipCompression значение (CurDict == nullptr && bCaptureMode) || bOodleCompressionDisabled
1178   Если (!bSkipCompression && (!bInitializedDictionaries && (bIsServer ? ServerEnableMode : ClientEnableMode) == EOodleNetworkEnableMode::WhenCompressedPacketReceived))
1180     Записывает в bSkipCompression значение true
1181     Записывает в bSkipCompressionClientDisabled значение true
1185   Если (!bSkipCompression && (GOodleMinSizeForCompression > 0 && static_cast<int32>(UncompressedBytes) < GOodleMinSizeForCompression))
1187     Записывает в bSkipCompression значение true
1188     Записывает в bSkipCompressionTooSmall значение true
1191   Если (CurDict != nullptr && !bSkipCompression)
1193     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1194       Вызывает check(MaxOutgoingBits <= (MAX_OODLE_PACKET_BYTES * 8))
1196     Объявляет — uint32 MaxAdjustedLengthBits = MaxOutgoingBits - GetReservedPacketBits();
1197     Объявляет — uint32 UncompressedBits = static_cast<uint32>(Packet.GetNumBits());
1199     Объявляет — bool bWithinBitBounds = UncompressedBits > 0 && ensure(UncompressedBits <= MaxAdjustedLengthBits) && ensure(OodleNetwork1_CompressedBufferSizeNeeded(UncompressedBytes) <= MAX_OODLE_BUFFER);
1202     Если (bWithinBitBounds)
1204       Объявляет — uint8* UncompressedData = Packet.GetData();
1205       Объявляет — uint8 CompressedData[MAX_OODLE_BUFFER];
1207       Объявляет — OO_SINTa CompressedLengthSINT;
1209       Ветка препроцессора — #if !UE_BUILD_SHIPPING
1210         Вызывает SCOPE_CYCLE_COUNTER(STAT_Oodle_OutCompressTime)
1211         Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Oodle_OutCompressTime)
1214       Записывает в CompressedLengthSINT значение OodleNetwork1UDP_Encode(CurDict->CompressorState, CurDict->SharedDictionary, UncompressedData, UncompressedBytes, CompressedData)
1218       Объявляет — uint32 CompressedBytes = static_cast<uint32>(CompressedLengthSINT);
1220       Если (CompressedBytes <= UncompressedBytes)
1226         Операция — static_assert(MAX_OODLE_PACKET_BYTES <= 255 + (255 << 2), "Oodle packet max size is too big");
1228         Объявляет — int32 ExtraBytes = (UncompressedBytes < 252) ? 1 : 2;
1233         Записывает в bWithinBitBounds значение (CompressedBytes * 8) <= (MaxOutgoingBits - ExtraBytes * 8)
1236         Объявляет — uint8 bCompressedPacket = bWithinBitBounds && (CompressedBytes < UncompressedBytes);
1237         Записывает в Traits.bIsCompressed значение !!bCompressedPacket
1239         Если (bCompressedPacket)
1242           Объявляет — int64 NewPacketByteCount = ExtraBytes + CompressedBytes;
1243           Если (NewPacketByteCount * 8 > Packet.GetMaxBits())
1246             Вызывает check(NewPacketByteCount <= MAX_PACKET_SIZE)
1247             Записывает в Packet значение FBitWriter(MAX_PACKET_SIZE * 8)
1250           Объявляет — uint8* NewPacketData = Packet.GetData();
1251           Если (ExtraBytes == 1)
1254             Записывает в *NewPacketData++ значение static_cast<uint8>(UncompressedBytes)
1256           Иначе
1258             Записывает в *NewPacketData++ значение static_cast<uint8>(UncompressedBytes | 252)
1259             Записывает в *NewPacketData++ значение static_cast<uint8>((UncompressedBytes - 252) >> 2)
1263           Вызывает FPlatformMemory::Memcpy(NewPacketData, CompressedData, CompressedBytes)
1266           Вызывает Packet.SetNumBits((ExtraBytes + CompressedBytes) * 8)
1268           Ветка препроцессора — #if STATS
1269             Вызывает GOodleNetStats.OutgoingStats(CompressedBytes, UncompressedBytes)
1272           Если (AnalyticsVars != nullptr)
1274             Операция — AnalyticsVars->OutCompressedNum++
1275             Обновляет AnalyticsVars->OutCompressedWithOverheadLengthTotal операцией += с ((Packet.GetNumBits() - 1) + 7) >> 3
1276             Обновляет AnalyticsVars->OutCompressedLengthTotal операцией += с CompressedBytes
1277             Обновляет AnalyticsVars->OutBeforeCompressedLengthTotal операцией += с UncompressedBytes
1280         Иначе
1282           Если (AnalyticsVars != nullptr)
1284             Обновляет AnalyticsVars->OutNotCompressedFailedLengthTotal операцией += с UncompressedBytes
1288           Если (Packet.AllowAppend(8))
1291             Объявляет — uint8* PacketData = Packet.GetData();
1292             Вызывает FPlatformMemory::Memmove(PacketData + 1, PacketData, Packet.GetNumBytes())
1295             Записывает в PacketData[0] значение 0
1298             Вызывает Packet.SetNumBits(8 + Packet.GetNumBits())
1300           Иначе
1302             Вызывает Packet.SetOverflowed(Packet.GetNumBits())
1305           Если (!bWithinBitBounds)
1307             Ветка препроцессора — #if STATS
1308               Вызывает INC_DWORD_STAT(STAT_Oodle_CompressFailSize)
1311             Если (AnalyticsVars != nullptr)
1313               Операция — AnalyticsVars->OutNotCompressedBoundedNum++
1316           Иначе
1316             Если (CompressedBytes >= UncompressedBytes)
1318               Ветка препроцессора — #if STATS
1319                 Вызывает GOodleNetStats.OutgoingStats(UncompressedBytes, UncompressedBytes)
1321                 Вызывает INC_DWORD_STAT(STAT_Oodle_CompressFailSavings)
1324               Если (AnalyticsVars != nullptr)
1326                 Операция — AnalyticsVars->OutNotCompressedFailedNum++
1328                 Если (Traits.bIsKeepAlive)
1330                   Операция — AnalyticsVars->OutNotCompressedFailedKeepAliveNum++
1332                 Иначе
1332                   Если (Traits.NumAckBits > 0 && Traits.NumBunchBits == 0)
1334                     Операция — AnalyticsVars->OutNotCompressedFailedAckOnlyNum++
1338             Иначе
1343               Ветка препроцессора — #if 0
1344                 Если (AnalyticsVars != nullptr)
1346                   Операция — AnalyticsVars->OutNotCompressedFlaggedNum++
1352       Иначе
1354         Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Compressed packet larger than uncompressed packet! (%u vs %u)", CompressedBytes, UncompressedBytes)
1357         Вызывает Packet.Reset()
1358         Вызывает Packet.SetError()
1361     Иначе
1363       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Failed to compress packet of size: %u bytes (%u bits)", UncompressedBytes, UncompressedBits)
1366       Вызывает Packet.Reset()
1367       Вызывает Packet.SetError()
1370   Иначе
1370     Если (bSkipCompression || !bInitializedDictionaries)
1372       Если (AnalyticsVars != nullptr)
1374         Обновляет AnalyticsVars->OutNotCompressedSkippedLengthTotal операцией += с UncompressedBytes
1375         Обновляет AnalyticsVars->OutNotCompressedClientDisabledNum операцией += с (uint8)bSkipCompressionClientDisabled
1376         Обновляет AnalyticsVars->OutNotCompressedTooSmallNum операцией += с (uint8)bSkipCompressionTooSmall
1380       Если (Packet.AllowAppend(8))
1383         Объявляет — uint8* PacketData = Packet.GetData();
1384         Вызывает FPlatformMemory::Memmove(PacketData + 1, PacketData, Packet.GetNumBytes())
1387         Записывает в PacketData[0] значение 0
1390         Вызывает Packet.SetNumBits(8 + Packet.GetNumBits())
1392       Иначе
1394         Вызывает Packet.SetOverflowed(Packet.GetNumBits())
1397     Иначе
1399       Вызывает LowLevelFatalError(TEXT("Tried to compress a packet, but no dictionary is present for compression."))
1401       Вызывает Packet.Reset()
1402       Вызывает Packet.SetError()
```

<a id="sym-130568"></a>

## OodleNetworkHandlerComponent::IsCompressionActive

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1407 · function

```
bool OodleNetworkHandlerComponent::IsCompressionActive() const
```

AST с фрагментами · строки 1407–1432

```
1409 Объявляет — bool bResult = false;
1411 Если (bEnableOodle && Handler)
1413   Объявляет — const bool bIsServer = (Handler->Mode == UE::Handler::Mode::Server);
1414   Объявляет — FOodleNetworkDictionary* CurDict = (bIsServer ? ServerDictionary.Get() : ClientDictionary.Get());
1416   Объявляет — const bool bSkipCompression = #if !UE_BUILD_SHIPPING // Allow a lack of dictionary in capture mode, or when compression is disabled (CurDict == nullptr && bCaptureMode) || bOodleCompressionDisabled || #endif // Skip compression when we are waiting on the remote side to enable compression (!bInitializedDictionaries && (bIsServer ? ServerEnableMode : ClientEnableMode) == EOodleNetworkEnableMode::WhenCompressedPacketReceived) ;
1425   Если (CurDict != nullptr && !bSkipCompression)
1427     Записывает в bResult значение true
1431 Возвращает bResult
```

<a id="sym-130569"></a>

## OodleNetworkHandlerComponent::GetReservedPacketBits

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1434 · function

```
int32 OodleNetworkHandlerComponent::GetReservedPacketBits() const
```

Выбирает возвращаемое выражение по условию bEnableOodle. При истинном условии вычисляется 16, при ложном — 0.

AST · строки 1434–1439

```
1438 Возвращает bEnableOodle ? 16 : 0
```

<a id="sym-130570"></a>

## OodleNetworkHandlerComponent::NotifyAnalyticsProvider

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1441 · function

```
void OodleNetworkHandlerComponent::NotifyAnalyticsProvider()
```

AST · строки 1441–1478

```
1443 Если (!NetAnalyticsData.IsValid())
1445   Объявляет — TSharedPtr<FNetAnalyticsAggregator> Aggregator = Handler->GetAggregator();
1447   Если (Handler->GetProvider().IsValid() && Aggregator.IsValid())
1449     Объявляет — const bool bIsServer = (Handler->Mode == UE::Handler::Mode::Server);
1451     Если (bIsServer)
1453       Записывает в NetAnalyticsData значение REGISTER_NET_ANALYTICS(Aggregator, FOodleNetAnalyticsData, TEXT("Oodle.Stats"))
1455     Иначе
1457       Записывает в NetAnalyticsData значение REGISTER_NET_ANALYTICS(Aggregator, FClientOodleNetAnalyticsData, TEXT("Oodle.ClientStats"))
1462   Если (NetAnalyticsData.IsValid())
1464     Если (FOodleNetworkAnalyticsVars* AnalyticsVars = NetAnalyticsData->GetLocalData())
1466       Операция — AnalyticsVars->NumOodleNetworkHandlers++
1469       Если (IsCompressionActive())
1471         Операция — AnalyticsVars->NumOodleNetworkHandlersCompressionEnabled++
1477 Записывает в bOodleNetworkAnalytics значение NetAnalyticsData.IsValid()
```

<a id="sym-130571"></a>

## OodleNetworkHandlerComponent::SupportsParallelConnectionOutgoing

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1480 · function

```
bool OodleNetworkHandlerComponent::SupportsParallelConnectionOutgoing() const
```

AST · строки 1480–1488

```
1483 Ветка препроцессора — #if NET_ANALYTICS_MULTITHREADING
1484   Возвращает true
1485   Ветка препроцессора — #else
1486     Возвращает false
```

<a id="sym-130572"></a>

## OodleExec

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1494 · function

```
bool OodleExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 1494–1753

```
1497 Ветка препроцессора — #if OODLE_HANDLER_VERBOSE_LOG
1498   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "OodleExec" )
1501 Объявляет — bool bReturnVal = false;
1503 Если (FParse::Command(&Cmd, TEXT("Oodle")))
1507   Если (FParse::Command(&Cmd, TEXT("ForceEnable")))
1509     Объявляет — bool bTurnOn = false;
1511     Если (FParse::Command(&Cmd, TEXT("On")))
1513       Записывает в bTurnOn значение true
1515     Иначе
1515       Если (FParse::Command(&Cmd, TEXT("Off")))
1517         Записывает в bTurnOn значение false
1519       Иначе
1519         Если (FParse::Command(&Cmd, TEXT("Default")))
1521           Записывает в bTurnOn значение FParse::Param(FCommandLine::Get(), TEXT("Oodle"))
1523         Иначе
1525           Записывает в bTurnOn значение !bOodleForceEnable
1528     Если (bTurnOn != bOodleForceEnable)
1530       Записывает в bOodleForceEnable значение bTurnOn
1531       Ветка препроцессора — #if USE_OODLE_TRAINER_COMMANDLET
1532         Если (bOodleForceEnable)
1534           Вызывает UOodleNetworkTrainerCommandlet::HandleEnable()
1540   Иначе
1540     Если (FParse::Command(&Cmd, TEXT("Compression")))
1542       Объявляет — bool bTurnOff = false;
1544       Если (FParse::Command(&Cmd, TEXT("On")))
1546         Записывает в bOodleCompressionDisabled значение false
1548       Иначе
1548         Если (FParse::Command(&Cmd, TEXT("Off")))
1550           Записывает в bOodleCompressionDisabled значение true
1552         Иначе
1554           Записывает в bOodleCompressionDisabled значение !bOodleCompressionDisabled
1557       Если (bOodleCompressionDisabled)
1559         Вызывает Ar.Logf(TEXT("Oodle compression disabled (packets will still be decompressed, just not compressed on send)."))
1561       Иначе
1563         Вызывает Ar.Logf(TEXT("Oodle compression re-enabled."))
1568       Объявляет — bool bSendServerCommand = FModuleManager::Get().IsModuleLoaded(TEXT("NetcodeUnitTest"));
1570       Записывает в bSendServerCommand значение bSendServerCommand && OodleComponentList.Num() > 0 && OodleComponentList[0]->Handler->Mode == UE::Handler::Mode::Client
1573       Если (bSendServerCommand)
1575         Объявляет — FString ServerCmd = TEXT("Admin Oodle Compression ");
1577         Обновляет ServerCmd операцией += с (bOodleCompressionDisabled ? TEXT("Off") : TEXT("On"))
1579         Вызывает Ar.Logf(TEXT("Sending command '%s' to server."), *ServerCmd)
1581         Вызывает GEngine->Exec(nullptr, *ServerCmd, Ar)
1601     Иначе
1601       Если (FParse::Command(&Cmd, TEXT("Dictionary")))
1603         Объявляет — bool bLoadDic = false;
1604         Объявляет — bool bValidCmd = true;
1606         Если (FParse::Command(&Cmd, TEXT("Load")))
1608           Записывает в bLoadDic значение true
1610         Иначе
1610           Если (FParse::Command(&Cmd, TEXT("Unload")))
1612             Записывает в bLoadDic значение false
1614             Если (!bOodleCompressionDisabled)
1616               Вызывает Ar.Logf(TEXT("Can't unload dictionaries unless compression is disabled. Use 'Oodle Compression Off'"))
1618               Записывает в bValidCmd значение false
1623         Если (bValidCmd)
1625           Если (bLoadDic)
1628             Вызывает GEngine->Exec(nullptr, TEXT("Oodle ResetStats"), Ar)
1630             Вызывает Ar.Logf(TEXT("Loading Oodle dictionaries (has no effect, if they have not been unloaded prior to this)."))
1632           Иначе
1634             Вызывает Ar.Logf(TEXT("Unloading Oodle dictionaries."))
1638           Перебор — for (OodleNetworkHandlerComponent* CurComp : OodleComponentList)
1640             Если (CurComp != nullptr)
1642               Если (bLoadDic)
1644                 Если (!CurComp->ServerDictionary.IsValid() && !CurComp->ClientDictionary.IsValid())
1646                   Вызывает CurComp->InitializeDictionaries()
1648                 Иначе
1650                   Вызывает Ar.Logf(TEXT("An OodleNetworkHandlerComponent already had loaded dictionaries."))
1653               Иначе
1655                 Если (CurComp->ServerDictionary.IsValid())
1657                   Вызывает CurComp->FreeDictionary(CurComp->ServerDictionary)
1660                 Если (CurComp->ClientDictionary.IsValid())
1662                   Вызывает CurComp->FreeDictionary(CurComp->ClientDictionary)
1670           Объявляет — bool bSendServerCommand = FModuleManager::Get().IsModuleLoaded(TEXT("NetcodeUnitTest"));
1672           Записывает в bSendServerCommand значение bSendServerCommand && OodleComponentList.Num() > 0 && OodleComponentList[0]->Handler->Mode == UE::Handler::Mode::Client
1675           Если (bSendServerCommand)
1677             Объявляет — FString ServerCmd = TEXT("Admin Oodle Dictionary ");
1679             Обновляет ServerCmd операцией += с (bLoadDic ? TEXT("Load") : TEXT("Unload"))
1681             Вызывает Ar.Logf(TEXT("Sending command '%s' to server."), *ServerCmd)
1683             Вызывает GEngine->Exec(nullptr, *ServerCmd, Ar)
1687             Вызывает Ar.Logf(TEXT("Disabling packet capturing serverside (to allow dictionary generation)."))
1689             Вызывает GEngine->Exec(nullptr, TEXT("Admin Oodle Capture Off"), Ar)
1693   Ветка препроцессора — #if STATS
1695     Объявляет — else if (FParse::Command(&Cmd, TEXT("ResetStats")))
1697     Вызывает Ar.Logf(TEXT("Resetting Oodle stats."))
1699     Вызывает GOodleNetStats.ResetStats()
1701     Вызывает SET_DWORD_STAT(STAT_Oodle_CompressFailSavings, 0)
1702     Вызывает SET_DWORD_STAT(STAT_Oodle_CompressFailSize, 0)
1705   Объявляет — else if (FParse::Command(&Cmd, TEXT("Capture")))
1707   Объявляет — bool bDoCapture = false;
1709   Если (FParse::Command(&Cmd, TEXT("On")))
1711     Записывает в bDoCapture значение true
1713   Иначе
1713     Если (FParse::Command(&Cmd, TEXT("Off")))
1715       Записывает в bDoCapture значение false
1719   Если (bDoCapture)
1721     Вызывает Ar.Logf(TEXT("Enabling Oodle capturing."))
1723   Иначе
1725     Вызывает Ar.Logf(TEXT("Disabling Oodle capturing"))
1729   Перебор — for (OodleNetworkHandlerComponent* CurComp : OodleComponentList)
1731     Если (CurComp != nullptr)
1733       Если (bDoCapture)
1735         Вызывает CurComp->InitializePacketLogs()
1737       Иначе
1739         Вызывает CurComp->FreePacketLogs()
1744   Операция — else { Ar.Logf(TEXT("Unknown Oodle command 'Oodle %s'"), Cmd)
1749 Записывает в bReturnVal значение true
```

<a id="sym-130573"></a>

## FOodleComponentModuleInterface::CreateComponentInstance

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1763 · function

```
TSharedPtr<HandlerComponent> FOodleComponentModuleInterface::CreateComponentInstance(FString & Options)
```

Возвращает результат MakeShareable с аргументами new OodleNetworkHandlerComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1763–1766

```
1765 Возвращает MakeShareable(new OodleNetworkHandlerComponent)
```

<a id="sym-130574"></a>

## FOodleComponentModuleInterface::StartupModule

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1770 · function

```
void FOodleComponentModuleInterface::StartupModule()
```

AST · строки 1770–1793

```
1773 Ветка препроцессора — #if OODLE_HANDLER_VERBOSE_LOG
1774   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "FOodleComponentModuleInterface::StartupModule" )
1778 Записывает в bOodleForceEnable значение FParse::Param(FCommandLine::Get(), TEXT("Oodle"))
1780 Ветка препроцессора — #if USE_OODLE_TRAINER_COMMANDLET
1782   Если (bOodleForceEnable)
1784     Вызывает UOodleNetworkTrainerCommandlet::HandleEnable()
1790 Записывает в GOodleSaveDir значение FPaths::ConvertRelativePathToFull(FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Oodle")))
1791 Записывает в GOodleContentDir значение FPaths::ConvertRelativePathToFull(FPaths::Combine(*FPaths::ProjectContentDir(), TEXT("Oodle")))
```

<a id="sym-130575"></a>

## FOodleComponentModuleInterface::ShutdownModule

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1795 · function

```
void FOodleComponentModuleInterface::ShutdownModule()
```

AST · строки 1795–1797

```
1796 Пустое тело функции.
```

<a id="sym-130576"></a>

## IMPLEMENT_MODULE

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkHandlerComponent.cpp, строка 1799 · prototype

```
IMPLEMENT_MODULE(FOodleComponentModuleInterface,OodleNetworkHandlerComponent)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-130577"></a>

## UOodleNetworkTrainerCommandlet::UOodleNetworkTrainerCommandlet

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 33 · function

```
UOodleNetworkTrainerCommandlet::UOodleNetworkTrainerCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–44

```
34 Инициализирует — : Super(ObjectInitializer) , bCompressionTest(false) , HashTableSize(19) , DictionarySize(4 * 1024 * 1024) , DictionaryTrials(3) , TrialRandomness(200) , TrialGenerations(1) , bNoTrials(false)
43 Записывает в LogToConsole значение true
```

<a id="sym-130578"></a>

## UOodleNetworkTrainerCommandlet::Main

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 46 · function

```
int32 UOodleNetworkTrainerCommandlet::Main(const FString & Params)
```

AST с фрагментами · строки 46–221

```
48 Ветка препроцессора — #if USE_OODLE_TRAINER_COMMANDLET
49   Объявляет — TArray<FString> Tokens, Switches;
51   Вызывает ParseCommandLine(*Params, Tokens, Switches)
53   Если (Tokens.Num() > 0)
55     Объявляет — FString MainCmd = Tokens[0];
57     Если (MainCmd == TEXT("Enable"))
59       Вызывает HandleEnable()
61     Ветка препроцессора — #if !UE_BUILD_SHIPPING || OODLE_DEV_SHIPPING
62       Объявляет — else if (MainCmd == TEXT("MergePackets"))
64       Если (Tokens.Num() > 2)
66         Объявляет — FString OutputCapFile = Tokens[1];
68         Если (FPaths::IsRelative(OutputCapFile))
70           Записывает в OutputCapFile значение FPaths::Combine(*GOodleSaveDir, TEXT("Server"), *OutputCapFile)
73         Объявляет — FString MergeList = Tokens[2];
74         Объявляет — bool bMergeAll = MergeList == TEXT("all");
76         Если (!bMergeAll)
78           Объявляет — TArray<FString> MergeFiles;
79           Вызывает MergeList.ParseIntoArray(MergeFiles, TEXT(","))
80           Вызывает HandleMergePackets(OutputCapFile, MergeFiles)
82         Иначе
82           Если (Tokens.Num() > 3)
84             Записывает в MergeList значение Tokens[3]
86             Объявляет — FString MergeDir = MergeList;
89             Если (FPaths::IsRelative(MergeDir))
91               Записывает в MergeDir значение FPaths::Combine(*GOodleSaveDir, TEXT("Server"), *MergeDir)
94             Объявляет — TArray<FString> MergeFiles;
95             Вызывает GetCaptureFiles(TEXT(""), -1, MergeDir, MergeFiles)
96             Вызывает HandleMergePackets(OutputCapFile, MergeFiles)
98           Иначе
100             Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Need to specify a target directory, e.g: MergePackets OutFile All Dir")
104       Иначе
106         Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Error parsing 'MergePackets' parameters. Must specify an output file, and packet files to merge")
110       Объявляет — else if (MainCmd == TEXT("GenerateDictionary"))
112       Если (Tokens.Num() > 3)
114         Объявляет — FString OutputDictionaryFile = Tokens[1];
115         Если (FPaths::IsRelative(OutputDictionaryFile))
117           Записывает в OutputDictionaryFile значение FPaths::Combine(*GOodleContentDir, *FString::Printf(TEXT("%s%s.udic"), FApp::GetProjectName(), *OutputDictionaryFile))
120         Объявляет — FString FilenameFilter = Tokens[2];
121         Если (FilenameFilter == TEXT("all"))
123           Записывает в FilenameFilter значение TEXT("")
126         Объявляет — FString Changelist = Tokens[3];
127         Объявляет — FString InputCaptureFiles = Tokens[4];
128         Объявляет — bool bMergeAll = InputCaptureFiles == TEXT("all");
129         Объявляет — FOodleNetworkDictionaryGenerator Generator;
131         Объявляет — int32 ChangelistNumber = -1;
132         Если (Changelist != TEXT("all"))
134           Записывает в ChangelistNumber значение FCString::Atoi(*Changelist)
137         Если (!bMergeAll)
139           Объявляет — TArray<FString> InputCaptureFilesArray;
140           Вызывает InputCaptureFiles.ParseIntoArray(InputCaptureFilesArray, TEXT(","))
141           Вызывает Generator.BeginGenerateDictionary(OutputDictionaryFile, InputCaptureFilesArray)
143         Иначе
143           Если (Tokens.Num() > 4)
145             Записывает в InputCaptureFiles значение Tokens[5]
147             Объявляет — FString InputDir = InputCaptureFiles;
149             Если (FPaths::IsRelative(InputDir))
151               Записывает в InputDir значение FPaths::Combine(*GOodleSaveDir, TEXT("Server"), *InputDir)
154             Объявляет — TArray<FString> InputCaptureFilesArray;
155             Вызывает GetCaptureFiles(FilenameFilter, ChangelistNumber, InputDir, InputCaptureFilesArray)
156             Вызывает Generator.BeginGenerateDictionary(OutputDictionaryFile, InputCaptureFilesArray)
158           Иначе
160             Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Need to specify a target directory, e.g: GenerateDictionary OutFile All Dir")
164       Иначе
166         Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Error parsing 'GenerateDictionary' parameters. Must specify an output file, packet files as input, and a changelist (specify \"all\" to ignore changelist number)")
170       Объявляет — else if (MainCmd == TEXT("AutoGenerateDictionaries"))
172       Объявляет — int32 ChangelistNumber = -1;
173       Если (Tokens.Num() > 1)
175         Объявляет — FString Changelist = Tokens[1];
176         Если (Changelist != TEXT("all"))
178           Записывает в ChangelistNumber значение FCString::Atoi(*Changelist)
182       Вызывает HandleAutoGenerateDictionaries(ChangelistNumber)
184       Объявляет — else if (MainCmd == TEXT("DebugDump"))
186       Если (Tokens.Num() > 2)
188         Объявляет — FString OutputDirectory = Tokens[1];
189         Объявляет — FString SourceDirectory = Tokens[2];
190         Объявляет — int32 Changelist = (Tokens.Num() > 3 ? FCString::Atoi(*Tokens[3]) : -1);
191         Объявляет — TArray<FString> DumpFiles;
193         Вызывает GetCaptureFiles(TEXT(""), Changelist, SourceDirectory, DumpFiles)
195         Вызывает HandleDebugDumpPackets(OutputDirectory, SourceDirectory, DumpFiles)
197       Иначе
199         Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Error parsing 'DebugDump' parameters. Must specify an output directory, and a source directory")
204     Операция — else { UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Unrecognized sub-command '%ls'", *MainCmd); }
209   Иначе
211     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Error parsing main commandlet sub-command")
215   Ветка препроцессора — #else
216     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Oodle unavailable.")
220 Возвращает (GWarn->GetNumErrors() == 0 ? 0 : 1)
```

<a id="sym-130579"></a>

## UOodleNetworkTrainerCommandlet::HandleEnable

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 224 · function

```
bool UOodleNetworkTrainerCommandlet::HandleEnable()
```

AST · строки 224–262

```
226 Объявляет — bool bSuccess = true;
227 Объявляет — TArray<FString> Components;
228 Объявляет — bool bAlreadyEnabled = false;
230 Вызывает GConfig->GetArray(TEXT("PacketHandlerComponents"), TEXT("Components"), Components, GEngineIni)
232 Перебор — for (FString CurComponent : Components)
234   Если (CurComponent.StartsWith(TEXT("OodleNetworkHandlerComponent")))
236     Записывает в bAlreadyEnabled значение true
237     Выходит из ближайшего цикла или switch — break;
242 Если (!bAlreadyEnabled)
244   Вызывает GConfig->SetBool(TEXT("PacketHandlerComponents"), TEXT("bEnabled"), true, GEngineIni)
246   Вызывает Components.Add(TEXT("OodleNetworkHandlerComponent"))
247   Вызывает GConfig->SetArray(TEXT("PacketHandlerComponents"), TEXT("Components"), Components, GEngineIni)
249   Вызывает OodleNetworkHandlerComponent::InitFirstRunConfig()
251   Вызывает GConfig->Flush(false)
254   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Initialized first-run settings for Oodle (will start in Trainer mode).")
256 Иначе
258   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "The Oodle PacketHandler is already enabled.")
261 Возвращает bSuccess
```

<a id="sym-130580"></a>

## UOodleNetworkTrainerCommandlet::HandleMergePackets

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 265 · function

```
bool UOodleNetworkTrainerCommandlet::HandleMergePackets(FString OutputCapFile,const TArray<FString> & MergeList)
```

AST · строки 265–341

```
267 Объявляет — bool bSuccess = VerifyOutputFile(OutputCapFile);
269 Объявляет — TMap<FArchive*, FString> MergeMap;
270 Записывает в bSuccess значение bSuccess && GetMergeMapFromList(MergeList, MergeMap)
272 Если (bSuccess)
274   Объявляет — FArchive* OutArc = IFileManager::Get().CreateFileWriter(*OutputCapFile);
276   Если (OutArc != nullptr)
278     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Merging files into output file: %ls", *OutputCapFile)
281     Объявляет — FPacketCaptureArchive OutputFile(*OutArc);
282     Объявляет — bool bErrorAppending = false;
284     Вызывает OutputFile.SerializeCaptureHeader()
286     Цикл — for (TMap<FArchive*, FString>::TConstIterator It(MergeMap); It; ++It)
288       Объявляет — FArchive* CurReadArc = It.Key();
291       Объявляет — FPacketCaptureArchive ReadFile(*CurReadArc);
293       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "    Merging: %ls", *It.Value())
295       Вызывает OutputFile.AppendPacketFile(ReadFile)
298       Если (OutputFile.IsError())
300         Записывает в bErrorAppending значение true
301         Выходит из ближайшего цикла или switch — break;
304       Операция — delete CurReadArc
307     Вызывает MergeMap.Empty()
310     Если (!bErrorAppending)
312       Записывает в bSuccess значение true
314     Иначе
316       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Error appending packet file.")
317       Записывает в bSuccess значение false
321     Если (bSuccess)
323       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Merge packets success.")
327     Вызывает OutArc->Close()
329     Операция — delete OutArc
331     Записывает в OutArc значение nullptr
333   Иначе
335     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Could not create output file.")
336     Записывает в bSuccess значение false
340 Возвращает bSuccess
```

<a id="sym-130581"></a>

## UOodleNetworkTrainerCommandlet::GetCaptureFiles

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 343 · function

```
void UOodleNetworkTrainerCommandlet::GetCaptureFiles(FString FilenameFilter,int32 ChangelistNumber,FString StartDirectory,TArray<FString> & OutFiles)
```

AST · строки 343–380

```
345 Операция — class FLocalDirIterator : public IPlatformFile::FDirectoryVisitor { FString FilenameFilter; int32 ChangelistNumber; TArray<FString>& OutFiles; public: FLocalDirIterator(FString InFilenameFilter, int32 InChangelistNumber, TArray<FString>& InOutFiles) : FilenameFilter(InFilenameFilter) , ChangelistNumber(InChangelistNumber) , OutFiles(InOutFiles) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { FString FileOrDirectoryString(FilenameOrDirectory); if (!bIsDirectory && (ChangelistNumber == -1 || FileOrDirectoryString.Contains(FString::Printf(TEXT("%d"), ChangelistNumber)))) { if (FileOrDirectoryString.EndsWith(FString(TEXT("ucap")))) { if (FilenameFilter == TEXT("") || FileOrDirectoryString.Contains(FilenameFilter)) { OutFiles.Add(FString(FilenameOrDirectory)); } } } return true; } }
378 Объявляет — FLocalDirIterator DirIterator(FilenameFilter, ChangelistNumber, OutFiles);
379 Вызывает IFileManager::Get().IterateDirectoryRecursively(*StartDirectory, DirIterator)
```

<a id="sym-130582"></a>

## UOodleNetworkTrainerCommandlet::GetCaptureFiles::FLocalDirIterator::FLocalDirIterator

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 352 · function

```
UOodleNetworkTrainerCommandlet::GetCaptureFiles::FLocalDirIterator::FLocalDirIterator(FString InFilenameFilter,int32 InChangelistNumber,TArray<FString> & InOutFiles)
```

AST · строки 352–358

```
353 Инициализирует — : FilenameFilter(InFilenameFilter) , ChangelistNumber(InChangelistNumber) , OutFiles(InOutFiles)
357 Пустое тело функции.
```

<a id="sym-130583"></a>

## UOodleNetworkTrainerCommandlet::GetCaptureFiles::FLocalDirIterator::Visit

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 360 · function

```
bool UOodleNetworkTrainerCommandlet::GetCaptureFiles::FLocalDirIterator::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 360–375

```
362 Объявляет — FString FileOrDirectoryString(FilenameOrDirectory);
363 Если (!bIsDirectory && (ChangelistNumber == -1 || FileOrDirectoryString.Contains(FString::Printf(TEXT("%d"), ChangelistNumber))))
365   Если (FileOrDirectoryString.EndsWith(FString(TEXT("ucap"))))
367     Если (FilenameFilter == TEXT("") || FileOrDirectoryString.Contains(FilenameFilter))
369       Вызывает OutFiles.Add(FString(FilenameOrDirectory))
374 Возвращает true
```

<a id="sym-130584"></a>

## UOodleNetworkTrainerCommandlet::HandleAutoGenerateDictionaries

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 382 · function

```
bool UOodleNetworkTrainerCommandlet::HandleAutoGenerateDictionaries(int32 ChangelistNumber)
```

AST · строки 382–386

```
384 Возвращает GenerateDictionary(true, ChangelistNumber) && GenerateDictionary(false, ChangelistNumber)
```

<a id="sym-130585"></a>

## UOodleNetworkTrainerCommandlet::HandleDebugDumpPackets

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 388 · function

```
bool UOodleNetworkTrainerCommandlet::HandleDebugDumpPackets(FString OutputDirectory,FString SourceDirectory,const TArray<FString> & DumpList)
```

AST · строки 388–462

```
390 Объявляет — bool bSuccess = false;
391 Объявляет — TMap<FArchive*, FString> SourceMap;
393 Записывает в bSuccess значение GetMergeMapFromList(DumpList, SourceMap)
395 Если (bSuccess)
397   Цикл — for (TMap<FArchive*, FString>::TConstIterator It(SourceMap); It; ++It)
399     Объявляет — FArchive* CurReadArc = It.Key();
402     Объявляет — FPacketCaptureArchive ReadFile(*CurReadArc);
404     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "    Dumping: %ls", *It.Value())
406     Объявляет — FString PartialFileDir = FPaths::ChangeExtension(*(It.Value().Mid(SourceDirectory.Len())), TEXT(".bin"));
407     Объявляет — FString OutputFile = FPaths::Combine(*OutputDirectory, *PartialFileDir);
408     Объявляет — FArchive* OutputArc = IFileManager::Get().CreateFileWriter(*OutputFile);
414     Если (OutputArc != nullptr)
416       Объявляет — uint32 DudChannelNum = 0;
418       Вызывает OutputArc->ByteOrderSerialize(&DudChannelNum, sizeof(uint32))
420       Вызывает ReadFile.SerializeCaptureHeader()
422       Объявляет — uint32 InPacketCount = ReadFile.GetPacketCount();
424       Объявляет — const uint32 BufferSize = 1048576;
425       Объявляет — uint8* ReadBuffer = new uint8[BufferSize];
427       Цикл — for (int32 PacketIdx=0; PacketIdx<(int32)InPacketCount; PacketIdx++)
429         Объявляет — uint32 InPacketSize = BufferSize;
431         Вызывает ReadFile.SerializePacket(ReadBuffer, InPacketSize)
433         Объявляет — uint32 DudPacketChannel = 0;
435         Вызывает OutputArc->ByteOrderSerialize(&DudPacketChannel, sizeof(uint32))
436         Вызывает OutputArc->ByteOrderSerialize(&InPacketSize, sizeof(uint32))
437         Вызывает OutputArc->Serialize(ReadBuffer, InPacketSize)
440       Операция — delete[] ReadBuffer
441       Записывает в ReadBuffer значение nullptr
443       Вызывает OutputArc->Close()
445       Операция — delete OutputArc
447       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Successfully dumped packet data to file: %ls", *OutputFile)
449       Записывает в bSuccess значение true
453     Операция — delete CurReadArc
456 Иначе
458   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Failed to get a list of capture files for directory: %ls", *SourceDirectory)
461 Возвращает bSuccess
```

<a id="sym-130586"></a>

## UOodleNetworkTrainerCommandlet::GenerateDictionary

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 464 · function

```
bool UOodleNetworkTrainerCommandlet::GenerateDictionary(bool bIsInput,int32 ChangelistNumber)
```

AST · строки 464–537

```
467 Объявляет — FString OodleCaptureDir = FPaths::Combine(*GOodleSaveDir, TEXT("Server"));
468 Объявляет — TArray<FString> CaptureFiles;
470 Объявляет — FString InputOrOutput;
471 Если (bIsInput)
473   Записывает в InputOrOutput значение TEXT("Input")
475 Иначе
477   Записывает в InputOrOutput значение TEXT("Output")
480 Вызывает GetCaptureFiles(InputOrOutput, ChangelistNumber, OodleCaptureDir, CaptureFiles)
482 Объявляет — bool bSuccess = false;
484 Если (CaptureFiles.Num() > 0)
486   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Generating dictionaries for %ls folder", *InputOrOutput)
488   Объявляет — FString OutDic = FPaths::Combine(*GOodleContentDir, *FString::Printf(TEXT("%s%s.udic"), FApp::GetProjectName(), *InputOrOutput));
490   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Generating dictionary for folder '%ls', outputting to: %ls", *InputOrOutput, *OutDic)
492   Объявляет — FOodleNetworkDictionaryGenerator Generator;
494   Записывает в bSuccess значение Generator.BeginGenerateDictionary(OutDic, CaptureFiles)
496   Если (bSuccess)
498     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Successfully generated dictionary.")
500   Иначе
502     Объявляет — bool bTriggerFail = false;
504     Если (FApp::IsUnattended())
506       Записывает в bTriggerFail значение true
508     Иначе
510       Объявляет — FText Msg = FText::Format( LOCTEXT("OodleGenerateContinue", "Failed to generate dictionary for folder '{0}', continue anyway?"), FText::FromString(InputOrOutput));
514       Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Msg);
516       Записывает в bTriggerFail значение (Result != EAppReturnType::Yes)
519     Если (bTriggerFail)
521       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Failed to generate dictionary for folder '%ls', aborting.", *InputOrOutput)
523       Возвращает bSuccess
525     Иначе
527       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Failed to generate dictionary for folder '%ls', continuing to next folder", *InputOrOutput)
532 Иначе
534   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Could not find any packet captures for %ls.", *InputOrOutput)
536 Возвращает bSuccess
```

<a id="sym-130587"></a>

## UOodleNetworkTrainerCommandlet::GetMergeMapFromList

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 539 · function

```
bool UOodleNetworkTrainerCommandlet::GetMergeMapFromList(const TArray<FString> & FileList,TMap<FArchive *,FString> & OutMergeMap)
```

AST · строки 539–568

```
541 Объявляет — bool bSuccess = true;
543 Перебор — for (FString CurMergeFile : FileList)
545   Объявляет — FArchive* ReadArc = IFileManager::Get().CreateFileReader(*CurMergeFile);
547   Если (ReadArc != nullptr)
549     Вызывает OutMergeMap.Add(ReadArc, CurMergeFile)
551   Иначе
553     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Could not read packet capture file: %ls", *CurMergeFile)
555     Записывает в bSuccess значение false
556     Выходит из ближайшего цикла или switch — break;
560 Если (bSuccess && OutMergeMap.Num() == 0)
562   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Could not find any packet capture files!")
564   Записывает в bSuccess значение false
567 Возвращает bSuccess
```

<a id="sym-130588"></a>

## UOodleNetworkTrainerCommandlet::VerifyOutputFile

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 570 · function

```
bool UOodleNetworkTrainerCommandlet::VerifyOutputFile(FString OutputFile)
```

AST · строки 570–595

```
572 Объявляет — bool bSuccess = true;
574 Если (FPaths::FileExists(OutputFile))
576   Если (FApp::IsUnattended())
578     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Output file '%ls' already exists. Aborting (can't overwrite in unattended).", *OutputFile)
581     Записывает в bSuccess значение false
583   Иначе
585     Объявляет — FText Msg = FText::Format(LOCTEXT("OutputFileOverwrite", "Overwrite existing output file '{0}'?"), FText::FromString(OutputFile));
588     Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Msg);
590     Записывает в bSuccess значение (Result == EAppReturnType::Yes)
594 Возвращает bSuccess
```

<a id="sym-130589"></a>

## FOodleNetworkDictionaryGenerator::BeginGenerateDictionary

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 602 · function

```
bool FOodleNetworkDictionaryGenerator::BeginGenerateDictionary(FString InOutputDictionaryFile,const TArray<FString> & InputCaptureFiles)
```

AST · строки 602–624

```
604 Объявляет — bool bSuccess = false;
606 Записывает в OutputDictionaryFile значение InOutputDictionaryFile
608 Записывает в bSuccess значение InitGenerator()
609 Записывает в bSuccess значение bSuccess && UOodleNetworkTrainerCommandlet::GetMergeMapFromList(InputCaptureFiles, MergeMap)
610 Записывает в bSuccess значение bSuccess && ReadPackets(InputCaptureFiles)
612 Если (bDebugDump)
614   Записывает в bSuccess значение bSuccess && DebugDumpPackets()
616 Иначе
618   Записывает в bSuccess значение bSuccess && GenerateAndWriteDictionary()
621 Вызывает Cleanup()
623 Возвращает bSuccess
```

<a id="sym-130590"></a>

## FOodleNetworkDictionaryGenerator::InitGenerator

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 626 · function

```
bool FOodleNetworkDictionaryGenerator::InitGenerator()
```

AST · строки 626–744

```
628 Объявляет — bool bSuccess = false;
630 Записывает в bDebugDump значение FParse::Param(FCommandLine::Get(), TEXT("OodleDebugDump"))
633 Объявляет — const UOodleNetworkTrainerCommandlet* CDO = GetDefault<UOodleNetworkTrainerCommandlet>();
635 Записывает в HashTableSize значение CDO->HashTableSize
636 Записывает в DictionarySize значение CDO->DictionarySize
637 Записывает в DictionaryTrials значение CDO->DictionaryTrials
638 Записывает в TrialRandomness значение CDO->TrialRandomness
639 Записывает в TrialGenerations значение CDO->TrialGenerations
640 Записывает в bNoTrials значение CDO->bNoTrials
641 Записывает в bCompressionTest значение CDO->bCompressionTest
642 Записывает в bWriteV5Dictionaries значение CDO->bWriteV5Dictionaries
645 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-HashTableSize="), HashTableSize)
646 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-DictionarySize="), DictionarySize)
647 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-DictionaryTrials="), DictionaryTrials)
648 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-TrialRandomness="), TrialRandomness)
649 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-TrialGenerations="), TrialGenerations)
650 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("-WriteV5Dictionaries="), bWriteV5Dictionaries)
652 Записывает в bNoTrials значение FParse::Param(FCommandLine::Get(), TEXT("NoTrials"))
653 Записывает в bCompressionTest значение FParse::Param(FCommandLine::Get(), TEXT("CompressionTest"))
655 Если (HashTableSize < 17 || HashTableSize > 21)
658   Записывает в HashTableSize значение FMath::Clamp(HashTableSize, 17, 21)
660   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Hash table size is usually between 17-21. Clamping to: %i", HashTableSize)
663 Если (DictionarySize < (1024 * 1024) || DictionarySize > OODLENETWORK1_MAX_DICTIONARY_SIZE)
665   Записывает в DictionarySize значение FMath::Clamp(DictionarySize, 1024 * 1024, OODLENETWORK1_MAX_DICTIONARY_SIZE)
667   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Dictionary size is usually between 1MB and %iMB. Clamping to: %iMB", (OODLENETWORK1_MAX_DICTIONARY_SIZE / (1024 * 1024)), (DictionarySize / (1024 * 1024)))
671 Если (bNoTrials)
673   Записывает в DictionaryTrials значение 0
674   Записывает в TrialRandomness значение 0
675   Записывает в TrialGenerations значение 0
677 Иначе
679   Если (DictionaryTrials < 2)
681     Записывает в DictionaryTrials значение 2
683     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "DictionaryTrials must be at least two. Clamping to: 2. Specify -NoTrials to disable.")
687   Если (TrialRandomness < 50 || TrialRandomness > 200)
689     Записывает в TrialRandomness значение FMath::Clamp(TrialRandomness, 50, 200)
691     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Dictionary trial randomness is usually between 50-200%%. Clamping to: %i", TrialRandomness)
695   Если (TrialGenerations < 1)
697     Записывает в TrialGenerations значение 1
699     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Dictionary trial generations must be at least one. Clamping to: 1.")
701   Иначе
701     Если (TrialGenerations > 1)
703       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Dictionary trial generations higher than 1, can take a long time.")
708 Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Oodle trainer parameters:")
709 Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- HashTableSize: %i", HashTableSize)
710 Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- DictionarySize: %i (~%iMB)", DictionarySize, (DictionarySize / (1024 * 1024)))
711 Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- Performing Trials: %ls", (bNoTrials ? TEXT("No") : TEXT("Yes")))
713 Если (!bNoTrials)
715   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- DictionaryTrials: %i", DictionaryTrials)
716   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- TrialRandomness: %i", TrialRandomness)
717   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- TrialGenerations: %i", TrialGenerations)
720 Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- WriteDictionaryVersion: %i", bWriteV5Dictionaries ? 5 : OODLE2NET_VERSION_MAJOR)
725 Если (FPaths::IsRelative(OutputDictionaryFile))
727   Записывает в OutputDictionaryFile значение FPaths::Combine(*FPaths::ProjectDir(), TEXT("Server"), *OutputDictionaryFile)
730 Записывает в bSuccess значение UOodleNetworkTrainerCommandlet::VerifyOutputFile(OutputDictionaryFile)
733 Если (bSuccess && FPaths::FileExists(OutputDictionaryFile))
735   Записывает в bSuccess значение IFileManager::Get().Delete(*OutputDictionaryFile, true)
737   Если (!bSuccess)
739     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Failed to delete old dictionary file: %ls", *OutputDictionaryFile)
743 Возвращает bSuccess
```

<a id="sym-130591"></a>

## FOodleNetworkDictionaryGenerator::ReadPackets

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 747 · function

```
bool FOodleNetworkDictionaryGenerator::ReadPackets(const TArray<FString> & InputCaptureFiles)
```

AST · строки 747–968

```
750 Объявляет — bool bSuccess = true;
751 Объявляет — TArray<FArchive*> UnboundArchives;
752 Объявляет — TArray<TUniquePtr<FPacketCaptureArchive>> BoundArchives;
754 Записывает в bSuccess значение MergeMap.Num() > 0
756 Если (bSuccess)
758   Вызывает MergeMap.GenerateKeyArray(UnboundArchives)
760   Перебор — for (FArchive* CurArc : UnboundArchives)
762     Вызывает BoundArchives.Emplace(MakeUnique<FPacketCaptureArchive>(*CurArc))
765 Иначе
767   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "No capture files to process!")
772 Объявляет — int32 PacketCount = 0;
774 Если (bSuccess)
776   Перебор — for (TUniquePtr<FPacketCaptureArchive>& CurArc : BoundArchives)
778     Вызывает CurArc->SerializeCaptureHeader()
780     Если (!CurArc->IsError())
782       Обновляет PacketCount операцией += с CurArc->GetPacketCount()
786   Записывает в bSuccess значение PacketCount > 0
788   Если (!bSuccess)
790     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "No packets gathered from any capture files!")
790     Операция — ;
797 Объявляет — TArray<uint32> RandIndex;
799 Вызывает RandIndex.SetNum(PacketCount)
801 Цикл — for (int32 i=0; i<PacketCount; i++)
803   Записывает в RandIndex[i] значение i
807 Объявляет — int32 LastIdx = RandIndex.Num()-1;
809 Цикл — for (int32 i=0; i<LastIdx; i++)
811   Объявляет — int32 SwapIdx = i + FMath::RandRange(0, LastIdx - i);
813   Если (SwapIdx != i)
815     Вызывает RandIndex.Swap(i, SwapIdx)
820 Объявляет — uint8 ListSplitCount = 3 + (bCompressionTest ? 1 : 0);
821 Объявляет — TArray<uint8> PacketToListMap;
823 Вызывает PacketToListMap.SetNum(PacketCount)
826 Если (bDebugDump)
828   Цикл — for (int32 i=0; i<PacketCount; i++)
830     Записывает в PacketToListMap[i] значение 0
833   Вызывает DictionaryPackets.Empty(PacketCount)
834   Вызывает DictionaryPacketSizes.Empty(PacketCount)
836 Иначе
838   Цикл — for (int32 i=0; i<RandIndex.Num(); i++)
840     Записывает в PacketToListMap[RandIndex[i]] значение static_cast<uint8>(i % ListSplitCount)
844   Объявляет — int32 AvgSplitSize = (PacketCount / ListSplitCount) + 1;
846   Вызывает DictionaryPackets.Empty(AvgSplitSize)
847   Вызывает DictionaryPacketSizes.Empty(AvgSplitSize)
848   Вызывает DictionaryTestPackets.Empty(AvgSplitSize)
849   Вызывает DictionaryTestPacketSizes.Empty(AvgSplitSize)
852   Вызывает TrainerPackets.Empty(AvgSplitSize * 2)
853   Вызывает TrainerPacketSizes.Empty(AvgSplitSize * 2)
855   Если (bCompressionTest)
857     Вызывает CompressionTestPackets.Empty(AvgSplitSize)
858     Вызывает CompressionTestPacketSizes.Empty(AvgSplitSize)
863 Объявляет — const uint32 DictionaryTestLimit = 1024 * 1024 * 64;
864 Объявляет — const uint32 BufferSize = 1048576;
865 Объявляет — uint8* ReadBuffer = new uint8[BufferSize];
866 Объявляет — uint32 PacketIdx = 0;
868 Перебор — for (TUniquePtr<FPacketCaptureArchive>& CurArc : BoundArchives)
870   Объявляет — const uint32 PacketCountInCurArc = CurArc->GetPacketCount();
877   Цикл — for (uint32 PacketInCurArcIndex = 0; PacketInCurArcIndex < PacketCountInCurArc; ++PacketInCurArcIndex)
881     Вызывает check(PacketIdx < (uint32)PacketCount)
882     Объявляет — uint32 PacketSize = BufferSize;
884     Вызывает CurArc->SerializePacket(ReadBuffer, PacketSize)
886     Если (CurArc->IsError())
888       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Warning, "Error serializing packet from packet capture archive. Skipping.")
890       Выходит из ближайшего цикла или switch — break;
893     Вызывает check(PacketSize > 0)
896     Объявляет — int32 ListIdx = PacketToListMap[PacketIdx];
898     Вызывает check(ListIdx < ListSplitCount)
900     Объявляет — TArray<uint8*>& TargetPacketList = ( ListIdx == 0 ? DictionaryPackets : ListIdx == 1 ? (bDictionaryTestOverflow ? TrainerPackets : DictionaryTestPackets) : ListIdx == 2 ? TrainerPackets : /* ListIdx == 3 ? */ CompressionTestPackets );
908     Объявляет — TArray<int32>& TargetSizesList = ( ListIdx == 0 ? DictionaryPacketSizes : ListIdx == 1 ? (bDictionaryTestOverflow ? TrainerPacketSizes : DictionaryTestPacketSizes) : ListIdx == 2 ? TrainerPacketSizes : /* ListIdx == 3 ? */ CompressionTestPacketSizes );
916     Объявляет — uint32& TargetBytes = ( ListIdx == 0 ? DictionaryPacketBytes : ListIdx == 1 ? (bDictionaryTestOverflow ? TrainerPacketBytes : DictionaryTestPacketBytes) : ListIdx == 2 ? TrainerPacketBytes : /* ListIdx == 3 ? */ CompressionTestPacketBytes );
925     Объявляет — uint8* PacketDest = new uint8[PacketSize];
927     Вызывает TargetPacketList.Add(PacketDest)
930     Вызывает FMemory::Memcpy(PacketDest, ReadBuffer, PacketSize)
932     Вызывает TargetSizesList.Add(PacketSize)
933     Обновляет TargetBytes операцией += с PacketSize
937     Если (!bDictionaryTestOverflow && ListIdx == 1)
939       Записывает в bDictionaryTestOverflow значение DictionaryTestPacketBytes > DictionaryTestLimit
941       Если (bDictionaryTestOverflow)
943         Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "DictionaryTestPackets overflowed into TrainerPackets (normal).")
948     Операция — PacketIdx++
952 Если (bSuccess)
954   Записывает в bSuccess значение PacketIdx > 0
956   Если (!bSuccess)
958     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "No packets successfully processed from capture files!")
962 Вызывает BoundArchives.Empty()
964 Операция — delete[] ReadBuffer
965 Записывает в ReadBuffer значение nullptr
967 Возвращает bSuccess
```

<a id="sym-130592"></a>

## FOodleNetworkDictionaryGenerator::GenerateAndWriteDictionary

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 970 · function

```
bool FOodleNetworkDictionaryGenerator::GenerateAndWriteDictionary()
```

AST · строки 970–1171

```
972 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC || PLATFORM_LINUX
973   Объявляет — bool bSuccess = false;
974   Объявляет — uint8* NewDictionaryData = new uint8[DictionarySize];
977   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Beginning dictionary generation...")
979   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- DictionaryPackets: %i, Size: %u (~%uMB)", DictionaryPackets.Num(), DictionaryPacketBytes, (DictionaryPacketBytes / (1024 * 1024)))
982   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- DictionaryTestPackets: %i, Size: %u (~%uMB), Overflowed: %ls", DictionaryTestPackets.Num(), DictionaryTestPacketBytes, (DictionaryTestPacketBytes / (1024 * 1024)), (bDictionaryTestOverflow ? TEXT("Yes") : TEXT("No")))
986   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- TrainerPackets: %i, Size: %u (~%uMB)", TrainerPackets.Num(), TrainerPacketBytes, (TrainerPacketBytes / (1024 * 1024)))
989   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Dictionary generation may take a very long time (up to 7 mins for 1GB of packets).")
992   Если (bNoTrials)
994     Вызывает OodleNetwork1_SelectDictionaryFromPackets((void*)NewDictionaryData, DictionarySize, HashTableSize, (const void**)DictionaryPackets.GetData(), DictionaryPacketSizes.GetData(), DictionaryPackets.Num(), (const void**)DictionaryTestPackets.GetData(), DictionaryTestPacketSizes.GetData(), DictionaryTestPackets.Num())
998   Иначе
1000     Вызывает OodleNetwork1_SelectDictionaryFromPackets_Trials((void*)NewDictionaryData, DictionarySize, HashTableSize, (const void**)DictionaryPackets.GetData(), DictionaryPacketSizes.GetData(), DictionaryPackets.Num(), (const void**)DictionaryTestPackets.GetData(), DictionaryTestPacketSizes.GetData(), DictionaryTestPackets.Num(), DictionaryTrials, TrialRandomness, TrialGenerations)
1006   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Dictionary generation complete. Beginning Oodle state training...")
1010   Объявляет — const SSIZE_T SharedStruct_Size = OodleNetwork1_Shared_Size(HashTableSize);
1011   Объявляет — const SSIZE_T StateStruct_Size = OodleNetwork1UDP_State_Size();
1012   Объявляет — OodleNetwork1_Shared* SharedDictionary = (OodleNetwork1_Shared*)FMemory::Malloc(SharedStruct_Size);
1013   Объявляет — OodleNetwork1UDP_State* CompressorState = (OodleNetwork1UDP_State*)FMemory::Malloc(StateStruct_Size);
1015   Вызывает OodleNetwork1_Shared_SetWindow(SharedDictionary, HashTableSize, (void*)NewDictionaryData, (int32)DictionarySize)
1017   Вызывает OodleNetwork1UDP_Train(CompressorState, SharedDictionary, (const void**)TrainerPackets.GetData(), TrainerPacketSizes.GetData(), TrainerPackets.Num())
1023   Объявляет — const SSIZE_T CompactState_Size = OodleNetwork1UDP_StateCompacted_MaxSize();
1024   Объявляет — OodleNetwork1UDP_StateCompacted* CompactCompressorState = (OodleNetwork1UDP_StateCompacted*)FMemory::Malloc(CompactState_Size);
1026   Объявляет — uint32 CompactWriteVersion = 0;
1027   Объявляет — SSIZE_T CompactCompressorStateBytes = 0;
1028   Если (bWriteV5Dictionaries)
1030     Записывает в CompactCompressorStateBytes значение OodleNetwork1UDP_State_Compact_ForVersion(CompactCompressorState, CompressorState, 5)
1031     Записывает в CompactWriteVersion значение 5
1033   Иначе
1035     Записывает в CompactCompressorStateBytes значение OodleNetwork1UDP_State_Compact(CompactCompressorState, CompressorState)
1036     Записывает в CompactWriteVersion значение OODLE2NET_VERSION_MAJOR
1040   Объявляет — FArchive* OutArc = IFileManager::Get().CreateFileWriter(*OutputDictionaryFile);
1042   Если (OutArc != nullptr)
1044     Объявляет — bool bDeleteFile = false;
1047     Объявляет — FOodleNetworkDictionaryArchive OutputFile(*OutArc);
1049     Вызывает OutputFile.SetDictionaryHeaderValues(HashTableSize, CompactWriteVersion)
1050     Вызывает OutputFile.SerializeHeader()
1052     Записывает в bSuccess значение !OutputFile.IsError()
1054     Записывает в bSuccess значение bSuccess && OutputFile.SerializeOodleCompressData(OutputFile.Header.DictionaryData, NewDictionaryData, DictionarySize)
1056     Записывает в bSuccess значение bSuccess && OutputFile.SerializeOodleCompressData(OutputFile.Header.CompressorData, (uint8*)CompactCompressorState, static_cast<uint32>(CompactCompressorStateBytes))
1061     Если (bSuccess && OutputFile.TotalSize() < 65536)
1063       Объявляет — FText Msg = LOCTEXT("BadOodleNetworkDictionaryGen", "The generated dictionary is less than 64KB. This is unusually small, indicating a problem - do NOT use for production! Delete the file?");
1065       Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, Msg);
1067       Записывает в bDeleteFile значение (Result == EAppReturnType::Yes)
1068       Записывает в bSuccess значение false
1072     Если (bSuccess)
1074       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Successfully processed packet captures, and wrote dictionary file.")
1076     Иначе
1078       Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Error writing dictionary file.")
1083     Вызывает OutArc->Close()
1085     Операция — delete OutArc
1087     Если (bDeleteFile)
1089       Вызывает IFileManager::Get().Delete(*OutputDictionaryFile)
1092   Иначе
1094     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Error, "Failed to create output dictionary file '%ls'", *OutputDictionaryFile)
1098   Если (bSuccess && bCompressionTest)
1100     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Testing packet compression results...")
1102     Объявляет — uint8* CompressedData = new uint8[MAX_OODLE_BUFFER];
1103     Объявляет — uint64 TotalUncompressed = 0;
1104     Объявляет — uint64 TotalCompressed = 0;
1106     Цикл — for (int32 CurPacketIdx=0; CurPacketIdx<CompressionTestPackets.Num(); CurPacketIdx++)
1108       Объявляет — uint8* CurPacket = CompressionTestPackets[CurPacketIdx];
1109       Объявляет — int32 CurPacketSize = CompressionTestPacketSizes[CurPacketIdx];
1111       Объявляет — SSIZE_T CompressedLengthSINT = 0;
1113       Записывает в CompressedLengthSINT значение OodleNetwork1UDP_Encode(CompressorState, SharedDictionary, CurPacket, CurPacketSize, CompressedData)
1116       Вызывает check(CompressedLengthSINT <= CurPacketSize)
1118       Обновляет TotalUncompressed операцией += с CurPacketSize
1119       Обновляет TotalCompressed операцией += с (uint64)CompressedLengthSINT
1122     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Compression test results:")
1124     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- CompressionTestPackets: %i, Size: %u (~%uMB)", CompressionTestPackets.Num(), CompressionTestPacketBytes, (CompressionTestPacketBytes / (1024 * 1024)))
1127     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- Uncompressed: %llu (~%lluMB), Compressed: %llu (~%lluMB)", TotalUncompressed, (TotalUncompressed / (1024 * 1024)), TotalCompressed, (TotalCompressed / (1024 * 1024)))
1130     Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "- Total Savings: %f%%", ((float)(TotalUncompressed - TotalCompressed) * 100.f) / (float)TotalUncompressed)
1134     Операция — delete[] CompressedData
1139   Операция — delete[] NewDictionaryData
1140   Записывает в NewDictionaryData значение nullptr
1142   Если (CompactCompressorState != nullptr)
1144     Вызывает FMemory::Free(CompactCompressorState)
1147   Если (CompressorState != nullptr)
1149     Вызывает FMemory::Free(CompressorState)
1152   Если (SharedDictionary != nullptr)
1154     Вызывает FMemory::Free(SharedDictionary)
1157   Записывает в CompressorState значение nullptr
1158   Записывает в SharedDictionary значение nullptr
1167   Возвращает bSuccess
1168   Ветка препроцессора — #else
1169     Возвращает false
```

<a id="sym-130593"></a>

## FOodleNetworkDictionaryGenerator::DebugDumpPackets

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 1173 · function

```
bool FOodleNetworkDictionaryGenerator::DebugDumpPackets()
```

AST · строки 1173–1210

```
1175 Объявляет — bool bSuccess = false;
1177 Объявляет — FString PacketsFile = OutputDictionaryFile + TEXT(".bin");
1178 Объявляет — FArchive* OutPackets = IFileManager::Get().CreateFileWriter(*PacketsFile);
1184 Если (OutPackets != nullptr)
1186   Объявляет — uint32 DudChannelNum = 0;
1188   Вызывает OutPackets->ByteOrderSerialize(&DudChannelNum, sizeof(uint32))
1190   Цикл — for (int32 PacketIdx=0; PacketIdx<DictionaryPackets.Num(); PacketIdx++)
1192     Объявляет — uint32 DudPacketChannel = 0;
1193     Объявляет — uint32 PacketSize = DictionaryPacketSizes[PacketIdx];
1195     Вызывает OutPackets->ByteOrderSerialize(&DudPacketChannel, sizeof(uint32))
1196     Вызывает OutPackets->ByteOrderSerialize(&PacketSize, sizeof(uint32))
1197     Вызывает OutPackets->Serialize(DictionaryPackets[PacketIdx], PacketSize)
1200   Вызывает OutPackets->Close()
1202   Операция — delete OutPackets
1204   Вызывает UE_LOGF(OodleNetworkHandlerComponentLog, Log, "Successfully dumped packet data to file: %ls", *PacketsFile)
1206   Записывает в bSuccess значение true
1209 Возвращает bSuccess
```

<a id="sym-130594"></a>

## FOodleNetworkDictionaryGenerator::Cleanup

Plugins/Compression/OodleNetwork/Source/Private/OodleNetworkTrainerCommandlet.cpp, строка 1212 · function

```
void FOodleNetworkDictionaryGenerator::Cleanup()
```

AST · строки 1212–1266

```
1214 Перебор — for (uint8* CurPacket : DictionaryPackets)
1216   Если (CurPacket != nullptr)
1218     Операция — delete[] CurPacket
1222 Перебор — for (uint8* CurPacket : DictionaryTestPackets)
1224   Если (CurPacket != nullptr)
1226     Операция — delete[] CurPacket
1230 Перебор — for (uint8* CurPacket : TrainerPackets)
1232   Если (CurPacket != nullptr)
1234     Операция — delete[] CurPacket
1238 Перебор — for (uint8* CurPacket : CompressionTestPackets)
1240   Если (CurPacket != nullptr)
1242     Операция — delete[] CurPacket
1246 Вызывает DictionaryPackets.Empty()
1247 Вызывает DictionaryTestPackets.Empty()
1248 Вызывает TrainerPackets.Empty()
1249 Вызывает CompressionTestPackets.Empty()
1252 Если (MergeMap.Num() > 0)
1254   Цикл — for (TMap<FArchive*, FString>::TConstIterator It(MergeMap); It; ++It)
1256     Объявляет — FArchive* CurKey = It.Key();
1258     Если (CurKey != nullptr)
1260       Операция — delete CurKey
1264   Вызывает MergeMap.Empty()
```

<a id="sym-130595"></a>

## FOodleNetworkAnalyticsVars::FOodleNetworkAnalyticsVars

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkAnalytics.h, строка 19 · prototype

```
FOodleNetworkAnalyticsVars::FOodleNetworkAnalyticsVars()
```

[Разбор связанной реализации](symbols-0131.md#sym-130503)

Комментарий исходника

```
Default Constructor
```

<a id="sym-130596"></a>

## FOodleNetworkAnalyticsVars::operator ==

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkAnalytics.h, строка 21 · prototype

```
bool FOodleNetworkAnalyticsVars::operator ==(const FOodleNetworkAnalyticsVars & A) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130504)

<a id="sym-130597"></a>

## FOodleNetworkAnalyticsVars::CommitAnalytics

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkAnalytics.h, строка 26 · prototype

```
void FOodleNetworkAnalyticsVars::CommitAnalytics(FOodleNetworkAnalyticsVars & AggregatedData)
```

[Разбор связанной реализации](symbols-0131.md#sym-130505)

Комментарий исходника

```
Implements the TThreadedNetAnalyticsData CommitAnalytics interface
```

<a id="sym-130598"></a>

## FOodleNetAnalyticsData::SendAnalytics

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkAnalytics.h, строка 109 · prototype

```
void FOodleNetAnalyticsData::SendAnalytics()
```

[Разбор связанной реализации](symbols-0131.md#sym-130506)

<a id="sym-130599"></a>

## FOodleNetAnalyticsData::GetLocalData

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkAnalytics.h, строка 113 · function

```
FOodleNetworkAnalyticsVars * FOodleNetAnalyticsData::GetLocalData()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 113–116

```
115 Возвращает this
```

<a id="sym-130600"></a>

## FOodleNetAnalyticsData::GetAnalyticsEventName

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkAnalytics.h, строка 123 · prototype

```
const TCHAR * FOodleNetAnalyticsData::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130507)

Комментарий исходника

```
Returns the analytics event name to use - to be overridden in subclasses
```

<a id="sym-130601"></a>

## FClientOodleNetAnalyticsData::GetAnalyticsEventName

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkAnalytics.h, строка 131 · prototype

```
const TCHAR * FClientOodleNetAnalyticsData::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130508)

<a id="sym-130602"></a>

## FOodleNetworkArchiveBase::TRewritable::TRewritable

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 62 · function

```
FOodleNetworkArchiveBase::TRewritable::TRewritable()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-130603"></a>

## FOodleNetworkArchiveBase::TRewritable::TRewritable

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 68 · function

```
FOodleNetworkArchiveBase::TRewritable::TRewritable(Type DefaultVal)
```

AST · строки 68–72

```
69 Инициализирует — : Value(DefaultVal) , Offset(0)
71 Пустое тело функции.
```

<a id="sym-130604"></a>

## FOodleNetworkArchiveBase::TRewritable::Get

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 79 · function

```
Type FOodleNetworkArchiveBase::TRewritable::Get()
```

AST · строки 79–82

```
81 Возвращает Value
```

<a id="sym-130605"></a>

## FOodleNetworkArchiveBase::TRewritable::Set

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 90 · function

```
void FOodleNetworkArchiveBase::TRewritable::Set(FOodleNetworkArchiveBase & Ar,Type InValue)
```

AST · строки 90–100

```
92 Записывает в Value значение InValue
94 Если (Offset != 0)
96   Вызывает Ar.SeekPush(Offset)
97   Операция — Ar << InValue
98   Вызывает Ar.SeekPop()
```

<a id="sym-130606"></a>

## FOodleNetworkArchiveBase::TRewritable::Serialize

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 107 · function

```
void FOodleNetworkArchiveBase::TRewritable::Serialize(FArchive & Ar)
```

AST · строки 107–119

```
109 Если (Offset == 0)
111   Записывает в Offset значение static_cast<uint32>(Ar.Tell())
113 Иначе
115   Вызывает check(Offset == Ar.Tell())
118 Операция — Ar << Value
```

<a id="sym-130607"></a>

## FOodleNetworkArchiveBase::FOodleCompressedData::FOodleCompressedData

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 142 · function

```
FOodleNetworkArchiveBase::FOodleCompressedData::FOodleCompressedData()
```

AST · строки 142–147

```
143 Инициализирует — : Offset(0) , CompressedLength(0) , DecompressedLength(0)
146 Пустое тело функции.
```

<a id="sym-130608"></a>

## FOodleNetworkArchiveBase::FOodleCompressedData::Serialize

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 154 · prototype

```
void FOodleNetworkArchiveBase::FOodleCompressedData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0131.md#sym-130509)

Комментарий исходника

```
Serialize this struct to/from an archive

@param Ar	The archive to serialize to/from
```

<a id="sym-130609"></a>

## FOodleNetworkArchiveBase::FOodleNetworkArchiveBase

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 169 · function

```
FOodleNetworkArchiveBase::FOodleNetworkArchiveBase(FArchive & InInnerArchive)
```

AST · строки 169–173

```
170 Инициализирует — : FArchiveProxy(InInnerArchive)
172 Записывает в bImmediateFlush значение FParse::Param(FCommandLine::Get(), TEXT("FORCELOGFLUSH"))
```

<a id="sym-130610"></a>

## FOodleNetworkArchiveBase::GetInnerArchive

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 175 · function

```
FArchive & FOodleNetworkArchiveBase::GetInnerArchive()
```

Границы Ctags · строки 175–178

```
177 Возвращает InnerArchive
```

<a id="sym-130611"></a>

## FOodleNetworkArchiveBase::SeekPush

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 183 · function

```
void FOodleNetworkArchiveBase::SeekPush()
```

AST · строки 183–186

```
185 Вызывает SeekStack.Push(InnerArchive.Tell())
```

<a id="sym-130612"></a>

## FOodleNetworkArchiveBase::SeekPush

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 193 · function

```
void FOodleNetworkArchiveBase::SeekPush(int64 SeekPos)
```

AST · строки 193–197

```
195 Вызывает SeekStack.Push(InnerArchive.Tell())
196 Вызывает InnerArchive.Seek(SeekPos)
```

<a id="sym-130613"></a>

## FOodleNetworkArchiveBase::SeekPop

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 202 · function

```
void FOodleNetworkArchiveBase::SeekPop()
```

AST · строки 202–206

```
204 Вызывает check(SeekStack.Num() > 0)
205 Вызывает InnerArchive.Seek(SeekStack.Pop())
```

<a id="sym-130614"></a>

## FOodleNetworkArchiveBase::SerializeOodleCompressData

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 217 · prototype

```
bool FOodleNetworkArchiveBase::SerializeOodleCompressData(FOodleCompressedData & OutDataInfo,uint8 * Data,uint32 DataBytes)
```

[Разбор связанной реализации](symbols-0131.md#sym-130510)

Комментарий исходника

```
Compresses data and serializes it into the archive, and writes/serializes info to the specified FOodleCompressedData struct

@param OutDataInfo	The FOodleCompressedData struct in the file header, which will store info needed for decompression
@param Data			The data to be compressed
@param DataBytes		The length of Data
@return				Whether or not compression was successful
```

<a id="sym-130615"></a>

## FOodleNetworkArchiveBase::SerializeOodleDecompressData

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 228 · prototype

```
bool FOodleNetworkArchiveBase::SerializeOodleDecompressData(FOodleCompressedData & DataInfo,uint8 * & OutData,uint32 & OutDataBytes,bool bOutDataSlack=false)
```

[Разбор связанной реализации](symbols-0131.md#sym-130511)

Комментарий исходника

```
Decompresses the data referenced by the input FOodleCompressedData struct

@param DataInfo		The FOodleCompressedData struct, describing the location of the data, and info necessary for decompressing
@param OutData		Outputs the newly decompressed/allocated data, to a pointer (NOTE: Initialize the pointer to nullptr)
@param OutDataBytes	Outputs the size of OutData
@param bOutDataSlack	Adds some memory slack to OutData (@todo #JohnB: Remove after Oodle update, and after checking with Luigi)
@return				Whether or not decompression was successful
```

<a id="sym-130616"></a>

## operator <<

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 238 · function

```
FArchive & operator <<(FArchive & Ar,FOodleCompressedData & Value)
```

Границы Ctags · строки 238–242

```
240 Вызывает Value.Serialize(Ar)
241 Возвращает Ar
```

<a id="sym-130617"></a>

## operator <<

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 251 · function

```
FArchive & operator <<(FArchive & Ar,TRewritable<Type> & Value)
```

Границы Ctags · строки 251–255

```
253 Вызывает Value.Serialize(Ar)
254 Возвращает Ar
```

<a id="sym-130618"></a>

## FPacketCaptureArchive::FCaptureHeader::FCaptureHeader

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 293 · function

```
FPacketCaptureArchive::FCaptureHeader::FCaptureHeader()
```

AST · строки 293–300

```
294 Инициализирует — : Magic(CAPTURE_HEADER_MAGIC) , CaptureVersion(0) , PacketCount(0) , PacketDataOffset(0) , PacketDataLength(0)
299 Пустое тело функции.
```

<a id="sym-130619"></a>

## FPacketCaptureArchive::FCaptureHeader::SerializeHeader

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 307 · prototype

```
void FPacketCaptureArchive::FCaptureHeader::SerializeHeader(FPacketCaptureArchive & Ar)
```

[Разбор связанной реализации](symbols-0131.md#sym-130512)

Комментарий исходника

```
Serialize the capture file header

@param Ar	The capture archive being serialized to/from
```

<a id="sym-130620"></a>

## FPacketCaptureArchive::FPacketCaptureArchive

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 318 · function

```
FPacketCaptureArchive::FPacketCaptureArchive(FArchive & InInnerArchive)
```

AST · строки 318–330

```
319 Инициализирует — : FOodleNetworkArchiveBase(InInnerArchive) , Header()
322 Если (IsSaving())
324   Записывает в Header.CaptureVersion значение CAPTURE_FILE_VERSION
326 Иначе
328   Записывает в Header.CaptureVersion значение 0
```

<a id="sym-130621"></a>

## FPacketCaptureArchive::SerializeCaptureHeader

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 336 · prototype

```
void FPacketCaptureArchive::SerializeCaptureHeader()
```

[Разбор связанной реализации](symbols-0131.md#sym-130513)

Комментарий исходника

```
Serializes the file header, containing the file format UID (magic) and file version
```

<a id="sym-130622"></a>

## FPacketCaptureArchive::SerializePacket

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 345 · prototype

```
void FPacketCaptureArchive::SerializePacket(void * PacketData,uint32 & PacketSize)
```

[Разбор связанной реализации](symbols-0131.md#sym-130514)

Комментарий исходника

```
Serialize an individual packet to/from the archive.
It is possible for there to be an incomplete packet stored - in which case, attempting to read will set the archives error mode

@param PacketData	The location of/for the packet data
@param PacketSize	For saving, the size of the packet, for loading, inputs the size of the buffer, and outputs the packet size
```

<a id="sym-130623"></a>

## FPacketCaptureArchive::AppendPacketFile

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 353 · prototype

```
void FPacketCaptureArchive::AppendPacketFile(FPacketCaptureArchive & InPacketFile)
```

[Разбор связанной реализации](symbols-0131.md#sym-130515)

Комментарий исходника

```
Used for merging multiple packet files. Appends the specified packet file to this one.

@param InPacketFile	The packet file archive, to append to this one.
```

<a id="sym-130624"></a>

## FPacketCaptureArchive::GetPacketCount

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 358 · prototype

```
uint32 FPacketCaptureArchive::GetPacketCount()
```

[Разбор связанной реализации](symbols-0131.md#sym-130516)

Комментарий исходника

```
Returns PacketCount, the total number of packets in the file
```

<a id="sym-130625"></a>

## FOodleNetworkDictionaryArchive::FDictionaryHeader::FDictionaryHeader

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 397 · function

```
FOodleNetworkDictionaryArchive::FDictionaryHeader::FDictionaryHeader()
```

AST · строки 397–405

```
398 Инициализирует — : Magic(DICTIONARY_HEADER_MAGIC) , DictionaryVersion(0) , OodleMajorHeaderVersion(0) , HashTableSize(INDEX_NONE) , DictionaryData() , CompressorData()
404 Пустое тело функции.
```

<a id="sym-130626"></a>

## FOodleNetworkDictionaryArchive::FDictionaryHeader::SerializeHeader

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 413 · prototype

```
void FOodleNetworkDictionaryArchive::FDictionaryHeader::SerializeHeader(FOodleNetworkDictionaryArchive & Ar)
```

[Разбор связанной реализации](symbols-0131.md#sym-130517)

Комментарий исходника

```
Serializes the dictionary file header

@param Ar	The dictionary archive to serialize to/from
```

<a id="sym-130627"></a>

## FOodleNetworkDictionaryArchive::FOodleNetworkDictionaryArchive

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 424 · prototype

```
FOodleNetworkDictionaryArchive::FOodleNetworkDictionaryArchive(FArchive & InInnerArchive)
```

[Разбор связанной реализации](symbols-0131.md#sym-130518)

Комментарий исходника

```
Base constructor
```

<a id="sym-130628"></a>

## FOodleNetworkDictionaryArchive::SetDictionaryHeaderValues

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 433 · prototype

```
void FOodleNetworkDictionaryArchive::SetDictionaryHeaderValues(int32 InHashTableSize,uint32 InWritingOodleVersion)
```

[Разбор связанной реализации](symbols-0131.md#sym-130519)

Комментарий исходника

```
Sets dictionary header values, that should be set prior to serializing the header to file

@param InHashTableSize	The HashTableSize to set in the header
@param InWritingOodleVersion	The compatibility version we are writing.
```

<a id="sym-130629"></a>

## FOodleNetworkDictionaryArchive::SerializeHeader

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 438 · prototype

```
void FOodleNetworkDictionaryArchive::SerializeHeader()
```

[Разбор связанной реализации](symbols-0131.md#sym-130520)

Комментарий исходника

```
Serializes initial basic header values
```

<a id="sym-130630"></a>

## FOodleNetworkDictionaryArchive::SerializeDictionaryAndState

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkArchives.h, строка 450 · prototype

```
void FOodleNetworkDictionaryArchive::SerializeDictionaryAndState(uint8 * & DictionaryData,uint32 & DictionaryBytes,uint8 * & CompactCompresorState,uint32 & CompactCompressorStateBytes)
```

[Разбор связанной реализации](symbols-0131.md#sym-130521)

Комментарий исходника

```
Serializes raw dictionary data and compressor state to/from file, compressing/decompressing the data as needed

IMPORTANT: When serializing from disk, the caller is responsible for freeing DictionaryData and CompactCompressorState pointers

@param DictionaryData				Pointer to dictionary data, when saving, and reference to nullptr void*, when loading
@param DictionaryBytes				Inputs/Outputs the size of the dictionary
@param CompactCompressorState		Pointer to compressor data, when saving, and reference to nullptr void*, when loading
@param CompactCompressorStateBytes	Inputs/Outputs the size of the compressor data
```

<a id="sym-130631"></a>

## DECLARE_NETRESULT_ENUM

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkFaultHandler.h, строка 43 · prototype

```
DECLARE_NETRESULT_ENUM(EOodleNetResult)
```

[Одноимённые определения макроса](macros.md#macro-344)

<a id="sym-130632"></a>

## LexToString

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkFaultHandler.h, строка 45 · prototype

```
const TCHAR * LexToString(EOodleNetResult Enum)
```

[Разбор связанной реализации](symbols-0131.md#sym-130522)

<a id="sym-130633"></a>

## FOodleNetworkFaultHandler::InitFaultRecovery

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkFaultHandler.h, строка 56 · prototype

```
void FOodleNetworkFaultHandler::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

[Разбор связанной реализации](symbols-0131.md#sym-130523)

<a id="sym-130634"></a>

## FOodleNetworkFaultHandler::HandleNetResult

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkFaultHandler.h, строка 58 · prototype

```
UE::Net::EHandleNetResult FOodleNetworkFaultHandler::HandleNetResult(UE::Net::FNetResult && InResult)
```

[Разбор связанной реализации](symbols-0131.md#sym-130524)

<a id="sym-130635"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(OodleNetworkHandlerComponentLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-130636"></a>

## FOodleNetStats::FOodleNetStats

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 136 · function

```
FOodleNetStats::FOodleNetStats()
```

AST · строки 136–147

```
137 Инициализирует — : InCompressedLength(0) , InDecompressedLength(0) , OutCompressedLength(0) , OutUncompressedLength(0) , LastStatsUpdate(0.0) , TotalInCompressedLength(0) , TotalInDecompressedLength(0) , TotalOutCompressedLength(0) , TotalOutUncompressedLength(0)
146 Пустое тело функции.
```

<a id="sym-130637"></a>

## FOodleNetStats::IncomingStats

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 155 · function

```
void FOodleNetStats::IncomingStats(uint32 CompressedLength,uint32 DecompressedLength)
```

AST · строки 155–163

```
157 Обновляет InCompressedLength операцией += с CompressedLength
158 Обновляет TotalInCompressedLength операцией += с CompressedLength
159 Обновляет InDecompressedLength операцией += с DecompressedLength
160 Обновляет TotalInDecompressedLength операцией += с DecompressedLength
162 Вызывает CheckForUpdate()
```

<a id="sym-130638"></a>

## FOodleNetStats::OutgoingStats

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 171 · function

```
void FOodleNetStats::OutgoingStats(uint32 CompressedLength,uint32 UncompressedLength)
```

AST · строки 171–179

```
173 Обновляет OutCompressedLength операцией += с CompressedLength
174 Обновляет TotalOutCompressedLength операцией += с CompressedLength
175 Обновляет OutUncompressedLength операцией += с UncompressedLength
176 Обновляет TotalOutUncompressedLength операцией += с UncompressedLength
178 Вызывает CheckForUpdate()
```

<a id="sym-130639"></a>

## FOodleNetStats::CheckForUpdate

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 184 · function

```
void FOodleNetStats::CheckForUpdate()
```

AST · строки 184–193

```
186 Объявляет — float DeltaTime = static_cast<float>(FPlatformTime::Seconds() - LastStatsUpdate);
188 Если (DeltaTime > 1.f)
190   Вызывает UpdateStats(DeltaTime)
191   Записывает в LastStatsUpdate значение FPlatformTime::Seconds()
```

<a id="sym-130640"></a>

## FOodleNetStats::UpdateStats

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 200 · prototype

```
void FOodleNetStats::UpdateStats(float DeltaTime)
```

[Разбор связанной реализации](symbols-0131.md#sym-130544)

Комментарий исходника

```
Passes up the accumulated stats, to the main engine stats tracking

@param DeltaTime		The exact time since last stats update
```

<a id="sym-130641"></a>

## FOodleNetStats::ResetStats

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 205 · prototype

```
void FOodleNetStats::ResetStats()
```

[Разбор связанной реализации](symbols-0131.md#sym-130545)

Комментарий исходника

```
Resets the stat values
```

<a id="sym-130642"></a>

## FOodleNetworkDictionary::FOodleNetworkDictionary

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 247 · function

```
FOodleNetworkDictionary::FOodleNetworkDictionary()
```

AST · строки 247–249

```
248 Пустое тело функции.
```

<a id="sym-130643"></a>

## FOodleNetworkDictionary::FOodleNetworkDictionary

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 251 · prototype

```
FOodleNetworkDictionary::FOodleNetworkDictionary(const FOodleNetworkDictionary &)
```

Явное объявление · строки 251–251

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-130644"></a>

## FOodleNetworkDictionary::operator =

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 252 · prototype

```
FOodleNetworkDictionary & FOodleNetworkDictionary::operator =(const FOodleNetworkDictionary &)
```

Явное объявление · строки 252–252

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-130645"></a>

## FOodleNetworkDictionary::FOodleNetworkDictionary

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 259 · prototype

```
FOodleNetworkDictionary::FOodleNetworkDictionary(uint32 InHashTableSize,uint8 * InDictionaryData,uint32 InDictionarySize,OodleNetwork1_Shared * InSharedDictionary,uint32 InSharedDictionarySize,OodleNetwork1UDP_State * InInitialCompressorState,uint32 InCompressorStateSize)
```

[Разбор связанной реализации](symbols-0131.md#sym-130546)

Комментарий исходника

```
Base constructor
```

<a id="sym-130646"></a>

## FOodleNetworkDictionary::~FOodleNetworkDictionary

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 265 · prototype

```
FOodleNetworkDictionary::~FOodleNetworkDictionary()
```

[Разбор связанной реализации](symbols-0131.md#sym-130547)

Комментарий исходника

```
Base destructor
```

<a id="sym-130647"></a>

## OodleNetworkHandlerComponent::OodleNetworkHandlerComponent

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 278 · prototype

```
UE_API OodleNetworkHandlerComponent::OodleNetworkHandlerComponent()
```

[Разбор связанной реализации](symbols-0131.md#sym-130548)

Комментарий исходника

```
Initializes default data
```

<a id="sym-130648"></a>

## OodleNetworkHandlerComponent::~OodleNetworkHandlerComponent

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 281 · prototype

```
UE_API OodleNetworkHandlerComponent::~OodleNetworkHandlerComponent()
```

[Разбор связанной реализации](symbols-0131.md#sym-130549)

Комментарий исходника

```
Default Destructor
```

<a id="sym-130649"></a>

## OodleNetworkHandlerComponent::CountBytes

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 283 · prototype

```
UE_API void OodleNetworkHandlerComponent::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130550)

<a id="sym-130650"></a>

## OodleNetworkHandlerComponent::InitFirstRunConfig

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 288 · prototype

```
UE_API void OodleNetworkHandlerComponent::InitFirstRunConfig()
```

[Разбор связанной реализации](symbols-0131.md#sym-130551)

Комментарий исходника

```
Initializes first-run config settings
```

<a id="sym-130651"></a>

## OodleNetworkHandlerComponent::InitializeDictionaries

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 294 · prototype

```
UE_API void OodleNetworkHandlerComponent::InitializeDictionaries()
```

[Разбор связанной реализации](symbols-0131.md#sym-130555)

Комментарий исходника

```
Initializes all required dictionaries
```

<a id="sym-130652"></a>

## OodleNetworkHandlerComponent::RemoteInitializeDictionaries

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 299 · prototype

```
UE_API void OodleNetworkHandlerComponent::RemoteInitializeDictionaries()
```

[Разбор связанной реализации](symbols-0131.md#sym-130556)

Комментарий исходника

```
Lazy dictionary initialization, triggered by receiving a compressed packet from the remote connection
```

<a id="sym-130653"></a>

## OodleNetworkHandlerComponent::InitializeDictionary

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 307 · prototype

```
UE_API void OodleNetworkHandlerComponent::InitializeDictionary(FString FilePath,TSharedPtr<FOodleNetworkDictionary> & OutDictionary)
```

[Разбор связанной реализации](symbols-0131.md#sym-130557)

Комментарий исходника

```
Initializes FOodleNetworkDictionary data, from the specified dictionary file

@param FilePath			The dictionary file path
@param OutDictionary		The FOodleNetworkDictionary shared pointer to write to
```

<a id="sym-130654"></a>

## OodleNetworkHandlerComponent::FreeDictionary

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 314 · prototype

```
UE_API void OodleNetworkHandlerComponent::FreeDictionary(TSharedPtr<FOodleNetworkDictionary> & InDictionary)
```

[Разбор связанной реализации](symbols-0131.md#sym-130558)

Комментарий исходника

```
Frees the local reference to FOodleNetworkDictionary data, and removes it from memory if it was the last reference

@param InDictionary		The FOodleNetworkDictionary shared pointer being freed
```

<a id="sym-130655"></a>

## OodleNetworkHandlerComponent::GetDictionaryPaths

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 324 · prototype

```
UE_API bool OodleNetworkHandlerComponent::GetDictionaryPaths(FString & OutServerDictionary,FString & OutClientDictionary,bool bFailFatal=true)
```

[Разбор связанной реализации](symbols-0131.md#sym-130559)

Комментарий исходника

```
Resolves and returns the default dictionary file paths.

@param OutServerDictionary	The server dictionary path
@param OutClientDictionary	The client dictionary path
@param bFailFatal			Whether or not failure to set the dictionary paths, should be fatal
@return						Whether or not the dictionary paths were successfully set
```

<a id="sym-130656"></a>

## OodleNetworkHandlerComponent::FindFallbackDictionaries

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 336 · prototype

```
UE_API bool OodleNetworkHandlerComponent::FindFallbackDictionaries(FString & OutServerDictionary,FString & OutClientDictionary,bool bTestOnly=false)
```

[Разбор связанной реализации](symbols-0131.md#sym-130560)

Комментарий исходника

```
Searches the game directory for alternate/fallback dictionary files, using the *.udic file extension.
NOTE: This is non-shipping-only, as release games MUST have well-determined dictionary files (for net-binary-compatibility)

@param OutServerDictionary	The server dictionary path
@param OutClientDictionary	The client dictionary path
@param bTestOnly				Whether this is being used to test for presence of alternate dictionaries (disables some logging)
@return						Whether or not alternate dictionaries were found
```

<a id="sym-130657"></a>

## OodleNetworkHandlerComponent::InitializePacketLogs

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 342 · prototype

```
UE_API void OodleNetworkHandlerComponent::InitializePacketLogs()
```

[Разбор связанной реализации](symbols-0131.md#sym-130563)

Комментарий исходника

```
Initializes the packet capture archives
```

<a id="sym-130658"></a>

## OodleNetworkHandlerComponent::FreePacketLogs

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 347 · prototype

```
UE_API void OodleNetworkHandlerComponent::FreePacketLogs()
```

[Разбор связанной реализации](symbols-0131.md#sym-130564)

Комментарий исходника

```
Frees the packet capture archives
```

<a id="sym-130659"></a>

## OodleNetworkHandlerComponent::IsCompressionActive

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 355 · prototype

```
UE_API bool OodleNetworkHandlerComponent::IsCompressionActive() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130568)

Комментарий исходника

```
Check if component is currently compressing packets

@return	Whether or not compression is active
```

<a id="sym-130660"></a>

## OodleNetworkHandlerComponent::Initialize

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 357 · prototype

```
UE_API void OodleNetworkHandlerComponent::Initialize()
```

[Разбор связанной реализации](symbols-0131.md#sym-130552)

<a id="sym-130661"></a>

## OodleNetworkHandlerComponent::InitFaultRecovery

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 358 · prototype

```
UE_API void OodleNetworkHandlerComponent::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

[Разбор связанной реализации](symbols-0131.md#sym-130554)

<a id="sym-130662"></a>

## OodleNetworkHandlerComponent::IsValid

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 359 · prototype

```
UE_API bool OodleNetworkHandlerComponent::IsValid() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130565)

<a id="sym-130663"></a>

## OodleNetworkHandlerComponent::Incoming

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 360 · prototype

```
UE_API void OodleNetworkHandlerComponent::Incoming(FIncomingPacketRef PacketRef)
```

[Разбор связанной реализации](symbols-0131.md#sym-130566)

<a id="sym-130664"></a>

## OodleNetworkHandlerComponent::Outgoing

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 361 · prototype

```
UE_API void OodleNetworkHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-0131.md#sym-130567)

<a id="sym-130665"></a>

## OodleNetworkHandlerComponent::GetReservedPacketBits

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 362 · prototype

```
UE_API int32 OodleNetworkHandlerComponent::GetReservedPacketBits() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130569)

<a id="sym-130666"></a>

## OodleNetworkHandlerComponent::NotifyAnalyticsProvider

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 363 · prototype

```
UE_API void OodleNetworkHandlerComponent::NotifyAnalyticsProvider()
```

[Разбор связанной реализации](symbols-0131.md#sym-130570)

<a id="sym-130667"></a>

## OodleNetworkHandlerComponent::SupportsParallelConnectionOutgoing

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 366 · prototype

```
bool OodleNetworkHandlerComponent::SupportsParallelConnectionOutgoing() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130571)

Комментарий исходника

```
Whether or not this HandlerComponent supports running its Outgoing logic on multiple separate connections simultaneously.
```

<a id="sym-130668"></a>

## FOodleComponentModuleInterface::FOodleComponentModuleInterface

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 427 · function

```
FOodleComponentModuleInterface::FOodleComponentModuleInterface()
```

AST · строки 427–429

```
428 Пустое тело функции.
```

<a id="sym-130669"></a>

## FOodleComponentModuleInterface::CreateComponentInstance

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 431 · prototype

```
TSharedPtr<HandlerComponent> FOodleComponentModuleInterface::CreateComponentInstance(FString & Options)
```

[Разбор связанной реализации](symbols-0131.md#sym-130573)

<a id="sym-130670"></a>

## FOodleComponentModuleInterface::StartupModule

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 432 · prototype

```
void FOodleComponentModuleInterface::StartupModule()
```

[Разбор связанной реализации](symbols-0131.md#sym-130574)

<a id="sym-130671"></a>

## FOodleComponentModuleInterface::ShutdownModule

Plugins/Compression/OodleNetwork/Source/Public/OodleNetworkHandlerComponent.h, строка 433 · prototype

```
void FOodleComponentModuleInterface::ShutdownModule()
```

[Разбор связанной реализации](symbols-0131.md#sym-130575)

<a id="sym-130672"></a>

## UE::DataflowAssetDefinitionHelpers::CreateNewDataflowAssetInteractive

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 38 · function

```
UDataflow * UE::DataflowAssetDefinitionHelpers::CreateNewDataflowAssetInteractive(const UObject * BoundAsset,TFunction<UDataflow * (UPackage * const NewPackage,FName NewAssetName)> CreateAssetFunction)
```

AST · строки 38–79

```
40 Объявляет — const UClass* const DataflowClass = UDataflow::StaticClass();
42 Объявляет — FSaveAssetDialogConfig NewDataflowAssetDialogConfig;
44 Объявляет — const FString PackageName = BoundAsset->GetOutermost()->GetName();
45 Записывает в NewDataflowAssetDialogConfig.DefaultPath значение FPackageName::GetLongPackagePath(PackageName)
46 Объявляет — const FString AssetName = BoundAsset->GetName();
47 Записывает в NewDataflowAssetDialogConfig.DefaultAssetName значение "DF_" + AssetName
48 Вызывает NewDataflowAssetDialogConfig.AssetClassNames.Add(DataflowClass->GetClassPathName())
49 Записывает в NewDataflowAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
50 Записывает в NewDataflowAssetDialogConfig.DialogTitleOverride значение LOCTEXT("NewDataflowAssetDialogTitle", "Save Dataflow Asset As")
53 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
55 Объявляет — FString NewPackageName;
56 Объявляет — FText OutError;
57 Цикл — for (bool bFilenameValid = false; !bFilenameValid; bFilenameValid = FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError))
59   Объявляет — const FString AssetSavePath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(NewDataflowAssetDialogConfig);
60   Если (AssetSavePath.IsEmpty())
62     Возвращает nullptr
64   Записывает в NewPackageName значение FPackageName::ObjectPathToPackageName(AssetSavePath)
67 Объявляет — const FName NewAssetName(FPackageName::GetLongPackageAssetName(NewPackageName));
68 Объявляет — UPackage* const NewPackage = CreatePackage(*NewPackageName);
70 Объявляет — UDataflow* const NewDataflowAsset = CreateAssetFunction(NewPackage, NewAssetName);
71 Если (NewDataflowAsset)
73   Вызывает NewDataflowAsset->MarkPackageDirty()
76   Вызывает FAssetRegistryModule::AssetCreated(NewDataflowAsset)
78 Возвращает NewDataflowAsset
```

<a id="sym-130673"></a>

## UE::DataflowAssetDefinitionHelpers::CreateNewDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 82 · function

```
bool UE::DataflowAssetDefinitionHelpers::CreateNewDataflowAsset(const UObject * BoundAsset,UObject * & OutDataflowAsset)
```

AST · строки 82–91

```
84 Записывает в OutDataflowAsset значение CreateNewDataflowAssetInteractive( BoundAsset, [](UPackage* const NewPackage, FName NewAssetName) { return NewObject<UDataflow>(NewPackage, UDataflow::StaticClass(), NewAssetName, RF_Public | RF_Standalone | RF_Transactional); })
90 Возвращает (OutDataflowAsset != nullptr)
```

<a id="sym-130674"></a>

## UE::DataflowAssetDefinitionHelpers::CreateNewDataflowAsset::__anon919294b50102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 87 · function

```
UE::DataflowAssetDefinitionHelpers::CreateNewDataflowAsset::__anon919294b50102(UPackage* const NewPackage, FName NewAssetName)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — []
88 Возвращает NewObject<UDataflow>(NewPackage, UDataflow::StaticClass(), NewAssetName, RF_Public | RF_Standalone | RF_Transactional)
```

<a id="sym-130675"></a>

## UE::DataflowAssetDefinitionHelpers::MakeShareableDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 93 · function

```
bool UE::DataflowAssetDefinitionHelpers::MakeShareableDataflowAsset(UObject * BoundAsset,UDataflow * & OutDataflowAsset)
```

AST · строки 93–140

```
95 Объявляет — const UDataflow* DataflowObject = UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(BoundAsset);
96 Если (!DataflowObject)
99   Объявляет — UObject* OutObject = nullptr;
100   Если (CreateNewDataflowAsset(BoundAsset, OutObject))
102     Записывает в OutDataflowAsset значение Cast<UDataflow>(OutObject)
103     Возвращает true
105   Возвращает false
109 Если (DataflowObject->IsAsset())
111   Возвращает false
114 Объявляет — IDataflowInstanceInterface* Interface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(BoundAsset);
115 Если (!Interface)
118   Возвращает false
121 Записывает в OutDataflowAsset значение CreateNewDataflowAssetInteractive( BoundAsset, [&DataflowObject](UPackage* const NewPackage, FName NewAssetName) { UDataflow* const DuplicateDataflowObject = DuplicateObject<UDataflow>(DataflowObject, NewPackage, NewAssetName); if (DuplicateDataflowObject) { // Adjust flags, otherwise the bound Dataflow copy won't be showing in the package DuplicateDataflowObject->SetFlags(RF_Public | RF_Standalone); } return DuplicateDataflowObject; })
134 Если (OutDataflowAsset)
136   Вызывает Interface->GetDataflowInstance().SetDataflowAsset(OutDataflowAsset)
139 Возвращает (OutDataflowAsset != nullptr)
```

<a id="sym-130676"></a>

## UE::DataflowAssetDefinitionHelpers::MakeShareableDataflowAsset::__anon919294b50202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 124 · function

```
UE::DataflowAssetDefinitionHelpers::MakeShareableDataflowAsset::__anon919294b50202(UPackage* const NewPackage, FName NewAssetName)
```

Лямбда AST · строки 124–132

```
123 Захват лямбды — [&DataflowObject]
125 Объявляет — UDataflow* const DuplicateDataflowObject = DuplicateObject<UDataflow>(DataflowObject, NewPackage, NewAssetName);
126 Если (DuplicateDataflowObject)
129   Вызывает DuplicateDataflowObject->SetFlags(RF_Public | RF_Standalone)
131 Возвращает DuplicateDataflowObject
```

<a id="sym-130677"></a>

## UE::DataflowAssetDefinitionHelpers::EmbedDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 142 · function

```
bool UE::DataflowAssetDefinitionHelpers::EmbedDataflowAsset(UObject * BoundAsset,UDataflow * & OutDataflowAsset)
```

AST · строки 142–169

```
144 Объявляет — const UDataflow* ExistingDataflowAsset = UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(BoundAsset);
145 Если (ExistingDataflowAsset && !ExistingDataflowAsset->IsAsset())
148   Возвращает false
151 Объявляет — IDataflowInstanceInterface* Interface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(BoundAsset);
152 Если (!Interface)
155   Возвращает false
158 Записывает в OutDataflowAsset значение ExistingDataflowAsset ? DuplicateObject<UDataflow>(ExistingDataflowAsset, BoundAsset, TEXT("EmbeddedDataflow")) : NewObject<UDataflow>(BoundAsset, UDataflow::StaticClass(), TEXT("EmbeddedDataflow"), RF_Public | RF_Standalone | RF_Transactional)
164 Если (OutDataflowAsset)
166   Вызывает Interface->GetDataflowInstance().SetDataflowAsset(OutDataflowAsset)
168 Возвращает (OutDataflowAsset != nullptr)
```

<a id="sym-130678"></a>

## UE::DataflowAssetDefinitionHelpers::OpenDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 172 · function

```
bool UE::DataflowAssetDefinitionHelpers::OpenDataflowAsset(const UObject * Asset,UObject * & OutDataflowAsset)
```

AST · строки 172–195

```
174 Объявляет — const UClass* const DataflowClass = UDataflow::StaticClass();
176 Объявляет — FOpenAssetDialogConfig NewDataflowAssetDialogConfig;
178 Объявляет — const FString PackageName = Asset->GetOutermost()->GetName();
179 Записывает в NewDataflowAssetDialogConfig.DefaultPath значение FPackageName::GetLongPackagePath(PackageName)
180 Вызывает NewDataflowAssetDialogConfig.AssetClassNames.Add(DataflowClass->GetClassPathName())
181 Записывает в NewDataflowAssetDialogConfig.bAllowMultipleSelection значение false
182 Записывает в NewDataflowAssetDialogConfig.DialogTitleOverride значение LOCTEXT("OpenDataflowAssetDialogTitle", "Open Dataflow Asset")
185 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
186 Объявляет — TArray<FAssetData> AssetData = ContentBrowserModule.Get().CreateModalOpenAssetDialog(NewDataflowAssetDialogConfig);
188 Если (AssetData.Num() == 1)
190   Записывает в OutDataflowAsset значение AssetData[0].GetAsset()
191   Возвращает true
194 Возвращает false
```

<a id="sym-130679"></a>

## UE::DataflowAssetDefinitionHelpers::NewOrOpenDialog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 198 · function

```
bool UE::DataflowAssetDefinitionHelpers::NewOrOpenDialog(const UObject * Asset,UObject * & OutDataflowAsset)
```

AST · строки 198–221

```
200 Объявляет — TSharedRef<SMessageDialog> ConfirmDialog = SNew(SMessageDialog) .Title(FText(LOCTEXT("Dataflow_WindowTitle", "Create or Open Dataflow graph?"))) .Message(LOCTEXT("Dataflow_WindowText", "This Asset currently has no Dataflow graph")) .Buttons({ SMessageDialog::FButton(LOCTEXT("Dataflow_NewText", "Create new Dataflow")), SMessageDialog::FButton(LOCTEXT("Dataflow_OpenText", "Open existing Dataflow")), SMessageDialog::FButton(LOCTEXT("Dataflow_ContinueText", "Continue without Dataflow")), });
209 Объявляет — const int32 ResultButtonIdx = ConfirmDialog->ShowModal();
210 Выбор ветви — switch (ResultButtonIdx)
212   Ветка 0
213     Возвращает CreateNewDataflowAsset(Asset, OutDataflowAsset)
214   Ветка 1
215     Возвращает OpenDataflowAsset(Asset, OutDataflowAsset)
216   Ветка default
217     Выходит из ближайшего цикла или switch — break;
220 Возвращает true
```

<a id="sym-130680"></a>

## UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 231 · function

```
bool UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker(UObject * Asset,bool bShowDefaultBlankOption)
```

AST · строки 231–311

```
233 Объявляет — const bool bIsNotInteractive = GIsAutomationTesting || FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript;
234 Если (bIsNotInteractive)
236   Возвращает true
239 Если (!IsValid(Asset))
241   Возвращает true
244 Объявляет — const TArray<FDataflowTemplateOption> Templates = FDataflowTemplateRegistry::Get().GetTemplateOptions(Asset->GetClass(), bShowDefaultBlankOption);
247 Объявляет — const FDataflowPickerResult PickerResult = SDataflowTemplatePicker::ShowModal( Templates, FSlateApplication::Get().GetActiveTopLevelWindow());
251 Выбор ветви — switch (PickerResult.Type)
253   Ветка EDataflowPickerResult::Template
256     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetDataflowFromTemplate", "Set Dataflow From Template"));
257     Вызывает Asset->Modify()
260     Объявляет — const FString TemplatePath = PickerResult.TemplateId.ToString();
261     Объявляет — UDataflow* const Source = (TemplatePath.IsEmpty() || PickerResult.TemplateId.IsNone()) ? nullptr : LoadObject<UDataflow>(nullptr, *TemplatePath);
271     Объявляет — const FName DesiredName = TEXT("EmbeddedDataflow");
272     Объявляет — const FName EmbedName = StaticFindObjectFast(UDataflow::StaticClass(), Asset, DesiredName) != nullptr ? MakeUniqueObjectName(Asset, UDataflow::StaticClass(), DesiredName) : DesiredName;
278     Объявляет — UDataflow* Embedded = Source ? DuplicateObject<UDataflow>(Source, Asset, EmbedName) : NewObject<UDataflow>(Asset, UDataflow::StaticClass(), EmbedName, RF_Transactional);
282     Если (Embedded)
284       Если (Source)
286         Вызывает Embedded->ClearFlags(RF_Public | RF_Standalone)
287         Вызывает Embedded->SetFlags(RF_Transactional)
289       Вызывает UE::Dataflow::InstanceUtils::SetDataflowAssetOnObject(Embedded, Asset)
291     Возвращает true
294   Ветка EDataflowPickerResult::ExistingAsset
297     Если (UDataflow* const SharedDataflow = Cast<UDataflow>(PickerResult.SelectedAsset.GetAsset()))
299       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetDataflowFromExistingAsset", "Set Dataflow From Existing Asset"));
300       Вызывает Asset->Modify()
301       Вызывает UE::Dataflow::InstanceUtils::SetDataflowAssetOnObject(SharedDataflow, Asset)
303     Возвращает true
306   Ветка EDataflowPickerResult::None
307   Ветка EDataflowPickerResult::Cancelled
308   Ветка default
309     Возвращает true
```

<a id="sym-130681"></a>

## UE::DataflowAssetDefinitionHelpers::NewOrOpenDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 314 · function

```
UObject * UE::DataflowAssetDefinitionHelpers::NewOrOpenDataflowAsset(const UObject * Asset)
```

AST · строки 314–324

```
316 Объявляет — UObject* DataflowAsset = nullptr;
317 Объявляет — bool bDialogDone = false;
318 Цикл с условием — while (!bDialogDone)
320   Записывает в bDialogDone значение NewOrOpenDialog(Asset, DataflowAsset)
323 Возвращает DataflowAsset
```

<a id="sym-130682"></a>

## UE::DataflowAssetDefinitionHelpers::CanOpenDataflowAssetInEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 326 · function

```
bool UE::DataflowAssetDefinitionHelpers::CanOpenDataflowAssetInEditor(const UObject * Asset)
```

AST · строки 326–330

```
328 Объявляет — const UDataflow* const DataflowAsset = Cast<UDataflow>(Asset);
329 Возвращает DataflowAsset && (bCanEditDataflow || DataflowAsset->Type == EDataflowType::Simulation)
```

<a id="sym-130683"></a>

## UE::DataflowAssetDefinitionHelpers::ExecuteEmbedDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 334 · function

```
void UE::DataflowAssetDefinitionHelpers::ExecuteEmbedDataflow(const TArray<FAssetData> Assets)
```

AST · строки 334–347

```
336 Перебор — for (const FAssetData& AssetData: Assets)
338   Если (UObject* SelectedAsset = AssetData.GetAsset())
340     Объявляет — UDataflow* NewDataflow = nullptr;
341     Если (UE::DataflowAssetDefinitionHelpers::EmbedDataflowAsset(SelectedAsset, NewDataflow))
343       Вызывает SelectedAsset->Modify()
```

<a id="sym-130684"></a>

## UE::DataflowAssetDefinitionHelpers::CanExecuteEmbedDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 349 · function

```
bool UE::DataflowAssetDefinitionHelpers::CanExecuteEmbedDataflow(const TArray<FAssetData> Assets)
```

AST · строки 349–368

```
351 Перебор — for (const FAssetData& AssetData : Assets)
353   Если (UObject* SelectedAsset = AssetData.GetAsset())
355     Если (IDataflowInstanceInterface* Interface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(SelectedAsset))
357       Если (UDataflow* DataflowObject = Interface->GetDataflowInstance().GetDataflowAsset())
359         Если (DataflowObject->IsAsset())
361           Возвращает true
367 Возвращает false
```

<a id="sym-130685"></a>

## UE::DataflowAssetDefinitionHelpers::ExecuteSetDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 372 · function

```
void UE::DataflowAssetDefinitionHelpers::ExecuteSetDataflow(const TArray<FAssetData> Assets)
```

AST · строки 372–413

```
374 Перебор — for (const FAssetData& AssetData: Assets)
376   Если (UObject* AssetBase = AssetData.GetAsset())
378     Вызывает UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker(AssetBase)
380     Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
385       Объявляет — bool bDataflowEditorAlreadyOpened = false;
387       Объявляет — TArray<IAssetEditorInstance*> EditorInstances = AssetEditorSubsystem->FindEditorsForAssetAndSubObjects(AssetBase);
388       Перебор — for (IAssetEditorInstance* EditorInstance : EditorInstances)
390         Если (EditorInstance->GetEditorName() != "DataflowEditor")
392           Вызывает EditorInstance->CloseWindow(EAssetEditorCloseReason::CloseAllEditorsForAsset)
394         Иначе
394           Если (!bDataflowEditorAlreadyOpened && EditorInstance->GetEditorName() == "DataflowEditor")
396             Если (FDataflowEditorToolkit* DataflowEditorToolkit = static_cast<FDataflowEditorToolkit*>(EditorInstance))
398               Вызывает DataflowEditorToolkit->OnDataflowAssetChanged()
400             Записывает в bDataflowEditorAlreadyOpened значение true
403       Вызывает AssetEditorSubsystem->OnAssetEditorRequestClose().Broadcast(AssetBase, EAssetEditorCloseReason::CloseAllEditorsForAsset)
405       Если (!bDataflowEditorAlreadyOpened)
408         Вызывает AssetEditorSubsystem->OpenEditorForAsset(AssetBase)
```

<a id="sym-130686"></a>

## UE::DataflowAssetDefinitionHelpers::CanExecuteSetDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 415 · function

```
bool UE::DataflowAssetDefinitionHelpers::CanExecuteSetDataflow(const TArray<FAssetData> Assets)
```

AST · строки 415–419

```
418 Возвращает (Assets.Num() == 1)
```

<a id="sym-130687"></a>

## UE::DataflowAssetDefinitionHelpers::ExecuteReEvaluateDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 423 · function

```
void UE::DataflowAssetDefinitionHelpers::ExecuteReEvaluateDataflow(const TArray<FAssetData> Assets)
```

AST · строки 423–438

```
425 Перебор — for (const FAssetData& AssetData : Assets)
427   Если (UObject* SelectedAsset = AssetData.GetAsset())
429     Если (IDataflowInstanceInterface* Interface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(SelectedAsset))
431       Если (Interface->GetDataflowInstance().UpdateOwnerAsset(/*bUpdateDependentAsset*/true))
433         Вызывает SelectedAsset->Modify()
```

<a id="sym-130688"></a>

## UE::DataflowAssetDefinitionHelpers::CanReEvaluateDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 440 · function

```
bool UE::DataflowAssetDefinitionHelpers::CanReEvaluateDataflow(const TArray<FAssetData> Assets)
```

AST · строки 440–456

```
442 Перебор — for (const FAssetData& AssetData : Assets)
444   Если (UObject* SelectedAsset = AssetData.GetAsset())
446     Если (IDataflowInstanceInterface* Interface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(SelectedAsset))
448       Если (UDataflow* DataflowObject = Interface->GetDataflowInstance().GetDataflowAsset())
450         Возвращает true
455 Возвращает false
```

<a id="sym-130689"></a>

## UE::DataflowAssetDefinitionHelpers::ExecuteOpenDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 460 · function

```
void UE::DataflowAssetDefinitionHelpers::ExecuteOpenDataflowEditor(const TArray<FAssetData> Assets)
```

AST · строки 460–484

```
462 Если (UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
464   Перебор — for (const FAssetData& AssetData : Assets)
466     Если (UObject* SelectedAsset = AssetData.GetAsset())
468       Если (UDataflowAttachment* Attachment = UE::Dataflow::InstanceUtils::GetDataflowAttachmentFromObject(SelectedAsset))
470         Если (UDataflow* DataflowObject = Attachment->GetDataflowInstance().GetDataflowAsset())
472           Если (UDataflowEditor* const AssetEditor = NewObject<UDataflowEditor>(AssetEditorSubsystem, NAME_None, RF_Transient))
475             Объявляет — const FString PreviewActorClassPath = Attachment->GetPreviewActorPath();
476             Объявляет — const TSubclassOf<AActor> PreviewActorClass = StaticLoadClass(AActor::StaticClass(), nullptr, PreviewActorClassPath, nullptr, LOAD_None, nullptr);
477             Вызывает AssetEditor->Initialize({ Attachment }, PreviewActorClass)
```

<a id="sym-130690"></a>

## UE::DataflowAssetDefinitionHelpers::CanOpenDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 486 · function

```
bool UE::DataflowAssetDefinitionHelpers::CanOpenDataflowEditor(const TArray<FAssetData> Assets)
```

AST · строки 486–502

```
488 Перебор — for (const FAssetData& AssetData : Assets)
490   Если (UObject* SelectedAsset = AssetData.GetAsset())
492     Если (UDataflowAttachment* Attachment = UE::Dataflow::InstanceUtils::GetDataflowAttachmentFromObject(SelectedAsset))
494       Если (UDataflow* DataflowObject = Attachment->GetDataflowInstance().GetDataflowAsset())
496         Возвращает true
501 Возвращает false
```

<a id="sym-130691"></a>

## UE::DataflowAssetDefinitionHelpers::ExecuteCreateDerivedAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 506 · function

```
void UE::DataflowAssetDefinitionHelpers::ExecuteCreateDerivedAsset(const TArray<FAssetData> Assets)
```

AST · строки 506–560

```
508 Если (Assets.Num() == 1)
510   Если (UObject* SelectedAsset = Assets[0].GetAsset())
512     Если (UDataflow* DataflowAsset = UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(SelectedAsset))
514       Объявляет — const UClass* const AssetClass = SelectedAsset->GetClass();
515       Объявляет — FSaveAssetDialogConfig NewDataflowAssetDialogConfig;
517       Объявляет — const FString PackageName = SelectedAsset->GetOutermost()->GetName();
518       Записывает в NewDataflowAssetDialogConfig.DefaultPath значение FPackageName::GetLongPackagePath(PackageName)
519       Объявляет — const FString AssetName = SelectedAsset->GetName();
520       Записывает в NewDataflowAssetDialogConfig.DefaultAssetName значение AssetName + "_Derived"
521       Вызывает NewDataflowAssetDialogConfig.AssetClassNames.Add(AssetClass->GetClassPathName())
522       Записывает в NewDataflowAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
523       Записывает в NewDataflowAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveDerivedAssetAsDlg_Label", "Save Derived Asset As")
526       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
528       Объявляет — FString NewPackageName;
529       Объявляет — FText OutError;
530       Цикл — for (bool bFilenameValid = false; !bFilenameValid; bFilenameValid = FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError))
532         Объявляет — const FString AssetSavePath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(NewDataflowAssetDialogConfig);
533         Если (AssetSavePath.IsEmpty())
535           Завершает вызов без значения
537         Записывает в NewPackageName значение FPackageName::ObjectPathToPackageName(AssetSavePath)
540       Объявляет — const FName NewAssetName(FPackageName::GetLongPackageAssetName(NewPackageName));
541       Объявляет — UPackage* const NewPackage = CreatePackage(*NewPackageName);
543       Объявляет — UObject* const NewAsset = DuplicateObject<UObject>(SelectedAsset, NewPackage, NewAssetName);
544       Если (NewAsset)
547         Если (IDataflowInstanceInterface* Interface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(NewAsset))
549           Вызывает Interface->GetDataflowInstance().SyncVariables()
551         Вызывает NewAsset->SetFlags(RF_Public | RF_Standalone)
552         Вызывает NewAsset->MarkPackageDirty()
555         Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
```

<a id="sym-130692"></a>

## UE::DataflowAssetDefinitionHelpers::CanCreateDerivedAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 562 · function

```
bool UE::DataflowAssetDefinitionHelpers::CanCreateDerivedAsset(const TArray<FAssetData> Assets)
```

AST · строки 562–575

```
564 Если (Assets.Num() == 1)
566   Если (UObject* SelectedAsset = Assets[0].GetAsset())
568     Если (UDataflow* DataflowAsset = UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(SelectedAsset))
570       Возвращает (DataflowAsset->IsAsset() && DataflowAsset->ReferenceAsset == SelectedAsset)
574 Возвращает false
```

<a id="sym-130693"></a>

## UE::DataflowAssetDefinitionHelpers::Private::FillMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 581 · function

```
void UE::DataflowAssetDefinitionHelpers::Private::FillMenu(FMenuBuilder & MenuBuilder,const TArray<FAssetData> Assets,UClass * AssetClass)
```

AST · строки 581–644

```
583 Если (Assets.Num() == 1 && Assets[0].IsInstanceOf(AssetClass))
585   Вызывает MenuBuilder.BeginSection("DataflowActionsMenu_Dataflow", LOCTEXT("MenuSection", "DataFlow Actions"))
589   Объявляет — FMenuEntryParams Params;
590   Записывает в Params.DirectActions.ExecuteAction значение FExecuteAction::CreateStatic(&ExecuteSetDataflow, Assets)
591   Записывает в Params.DirectActions.CanExecuteAction значение FCanExecuteAction::CreateStatic(&CanExecuteSetDataflow, Assets)
592   Записывает в Params.LabelOverride значение LOCTEXT("SetDataflow_Label", "Set Dataflow...")
593   Записывает в Params.ToolTipOverride значение LOCTEXT("SetDataflow_Tooltip", "Select and set a Dataflow graph for this asset. This will open the Dataflow template selection dialog.")
594   Записывает в Params.IconOverride значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x")
595   Вызывает MenuBuilder.AddMenuEntry(Params)
600   Объявляет — FMenuEntryParams Params;
601   Записывает в Params.DirectActions.ExecuteAction значение FExecuteAction::CreateStatic(&ExecuteCreateDerivedAsset, Assets)
602   Записывает в Params.DirectActions.IsActionVisibleDelegate значение FCanExecuteAction::CreateStatic(&CanCreateDerivedAsset, Assets)
603   Записывает в Params.LabelOverride значение LOCTEXT("CreateDerivedAsset_Label", "Create a derived asset...")
604   Записывает в Params.ToolTipOverride значение LOCTEXT("CreateDerivedAsset_Tooltip", "Create a derived asset from this one. THe derived asset will share the same dataflow but won't be able to change the graph")
605   Записывает в Params.IconOverride значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x")
606   Вызывает MenuBuilder.AddMenuEntry(Params)
611   Объявляет — FMenuEntryParams Params;
612   Записывает в Params.DirectActions.ExecuteAction значение FExecuteAction::CreateStatic(&ExecuteEmbedDataflow, Assets)
613   Записывает в Params.DirectActions.CanExecuteAction значение FCanExecuteAction::CreateStatic(&CanExecuteEmbedDataflow, Assets)
614   Записывает в Params.LabelOverride значение LOCTEXT("EmbedDataflow_Label", "Embed Dataflow")
615   Записывает в Params.ToolTipOverride значение LOCTEXT("EmbedDataflow_Tooltip", "Embed the external Dataflow graph in the current asset, the external asset will remain but will be disconnected")
616   Записывает в Params.IconOverride значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x")
617   Вызывает MenuBuilder.AddMenuEntry(Params)
622   Объявляет — FMenuEntryParams Params;
623   Записывает в Params.DirectActions.ExecuteAction значение FExecuteAction::CreateStatic(&ExecuteReEvaluateDataflow, Assets)
624   Записывает в Params.DirectActions.CanExecuteAction значение FCanExecuteAction::CreateStatic(&CanReEvaluateDataflow, Assets)
625   Записывает в Params.LabelOverride значение LOCTEXT("ReEvaluateDataflow_Label", "Re-Evaluate Dataflow")
626   Записывает в Params.ToolTipOverride значение LOCTEXT("ReEvaluateDataflow_Tooltip", "Re-evaluate the associated Dataflow to regenerate the selected asset(s)")
627   Записывает в Params.IconOverride значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x")
628   Вызывает MenuBuilder.AddMenuEntry(Params)
633   Объявляет — FMenuEntryParams Params;
634   Записывает в Params.DirectActions.ExecuteAction значение FExecuteAction::CreateStatic(&ExecuteOpenDataflowEditor, Assets)
635   Записывает в Params.DirectActions.IsActionVisibleDelegate значение FCanExecuteAction::CreateStatic(&CanOpenDataflowEditor, Assets)
636   Записывает в Params.LabelOverride значение LOCTEXT("OpenDataflowEditor_Label", "Edit in Dataflow Editor")
637   Записывает в Params.ToolTipOverride значение LOCTEXT("OpenDataflowEditor_Tooltip", "Open the dataflow editor to edit the corresponding Dataflow graph")
638   Записывает в Params.IconOverride значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x")
639   Вызывает MenuBuilder.AddMenuEntry(Params)
642   Вызывает MenuBuilder.EndSection()
```

<a id="sym-130694"></a>

## UE::DataflowAssetDefinitionHelpers::Private::ExtendAssetContextMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 646 · function

```
TSharedRef<FExtender> UE::DataflowAssetDefinitionHelpers::Private::ExtendAssetContextMenu(const TArray<FAssetData> & Assets,UClass * AssetClass)
```

AST · строки 646–651

```
648 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
649 Вызывает Extender->AddMenuExtension("GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateStatic(&FillMenu, Assets, AssetClass))
650 Возвращает Extender
```

<a id="sym-130695"></a>

## UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 654 · function

```
FDelegateHandle UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus(UClass * AssetClass)
```

AST · строки 654–660

```
656 Объявляет — FContentBrowserModule& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
657 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& AssetMenuExtenders = ContentBrowser.GetAllAssetViewContextMenuExtenders();
658 Вызывает AssetMenuExtenders.Add(FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&Private::ExtendAssetContextMenu, AssetClass))
659 Возвращает AssetMenuExtenders.Last().GetHandle()
```

<a id="sym-130696"></a>

## UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 662 · function

```
void UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus(FDelegateHandle Handle)
```

AST · строки 662–676

```
664 Если (Handle.IsValid() && FModuleManager::Get().IsModuleLoaded(TEXT("ContentBrowser")))
666   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
667   Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& AssetMenuExtenders = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
669   Вызывает AssetMenuExtenders.RemoveAll([Handle](const FContentBrowserMenuExtender_SelectedAssets& InDelegate) { return InDelegate.GetHandle() == Handle; })
674   Вызывает Handle.Reset()
```

<a id="sym-130697"></a>

## UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus::__anon919294b50302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 670 · function

```
UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus::__anon919294b50302(const FContentBrowserMenuExtender_SelectedAssets& InDelegate)
```

Лямбда AST · строки 670–672

```
669 Захват лямбды — [Handle]
671 Возвращает InDelegate.GetHandle() == Handle
```

<a id="sym-130698"></a>

## UE::DataflowAssetDefinitionHelpers::FactoryCreateNew

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 678 · function

```
UObject * UE::DataflowAssetDefinitionHelpers::FactoryCreateNew(UClass * AssetClass,UObject * Parent,FName Name,EObjectFlags Flags,const FString * DataflowTemplatePath,bool bEmbedDataflow,const TCHAR * AssetPrefix)
```

AST · строки 678–793

```
687 Объявляет — UObject* const NewAsset = NewObject<UObject>(Parent, AssetClass, Name, Flags | RF_Transactional | RF_Public | RF_Standalone);
688 Если (!NewAsset)
690   Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ErrorCreatingNewAsset", "Failed to create a new asset {0}."), FText::FromName(Name)));
692   Записывает в NotificationInfo.ExpireDuration значение 10.f
693   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
694   Вызывает UE_LOGF(LogDataflowEditor, Error, "%ls", *NotificationInfo.Text.Get().ToString())
695   Возвращает nullptr
697 Вызывает NewAsset->MarkPackageDirty()
699 Если (!DataflowTemplatePath || !ensureMsgf(AssetClass->ImplementsInterface(UDataflowInstanceInterface::StaticClass()), TEXT("Only use UE::DataflowAssetDefinitionHelpers::FactoryCreateNew() with Dataflow asset types.")))
701   Возвращает NewAsset
704 Объявляет — UDataflow* DataflowTemplate = nullptr;
705 Если (!DataflowTemplatePath->IsEmpty())
707   Записывает в DataflowTemplate значение LoadObject<UDataflow>(nullptr, *DataflowTemplatePath)
708   Если (!DataflowTemplate)
710     Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ErrorLoadingTemplate", "Failed to load Dataflow template [{0}].\n" "An empty Dataflow will be used to create new asset {1}."), FText::FromString(*DataflowTemplatePath), FText::FromName(Name)));
713     Записывает в NotificationInfo.ExpireDuration значение 10.f
714     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
715     Вызывает UE_LOGF(LogDataflowEditor, Error, "%ls", *NotificationInfo.Text.Get().ToString())
718 Если (!DataflowTemplate)
720   Записывает в DataflowTemplate значение NewObject<UDataflow>()
723 Если (bEmbedDataflow)
726   Если (UDataflow* const Dataflow = DuplicateObject(DataflowTemplate, NewAsset, TEXT("EmbeddedDataflow")))
729     Вызывает Dataflow->ClearFlags(RF_Public | RF_Standalone)
732     Вызывает Dataflow->SetFlags(RF_Transactional)
735     Вызывает CastChecked<IDataflowInstanceInterface>(NewAsset)->GetDataflowInstance().SetDataflowAsset(Dataflow)
737   Иначе
739     Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ErrorEmbeddingDataflow", "Failed to embed a Dataflow into new asset {0}."), FText::FromName(Name)));
741     Записывает в NotificationInfo.ExpireDuration значение 10.f
742     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
743     Вызывает UE_LOGF(LogDataflowEditor, Error, "%ls", *NotificationInfo.Text.Get().ToString())
746 Иначе
749   Объявляет — static const TCHAR* DataflowAssetPrefix = TEXT("DF_");
750   Объявляет — const FString DataflowPath = FPackageName::GetLongPackagePath(NewAsset->GetOutermost()->GetName());
751   Объявляет — const FString OutfitAssetName = NewAsset->GetName();
752   Объявляет — FString DataflowName = FString(DataflowAssetPrefix) + (AssetPrefix && OutfitAssetName.StartsWith(AssetPrefix) ? OutfitAssetName.RightChop(FCString::Strlen(AssetPrefix)) : OutfitAssetName);
754   Объявляет — FString DataflowPackageName = FPaths::Combine(DataflowPath, DataflowName);
755   Если (FindPackage(nullptr, *DataflowPackageName))
758     Вызывает MakeUniqueObjectName(nullptr, UPackage::StaticClass(), FName(DataflowPackageName)).ToString(DataflowPackageName)
759     Записывает в DataflowName значение FPaths::GetBaseFilename(DataflowPackageName)
761   Если (UPackage* const DataflowPackage = CreatePackage(*DataflowPackageName))
764     Если (UDataflow* const Dataflow = DuplicateObject(DataflowTemplate, DataflowPackage, FName(DataflowName)))
767       Вызывает Dataflow->SetFlags(RF_Transactional | RF_Public | RF_Standalone)
768       Вызывает Dataflow->MarkPackageDirty()
769       Вызывает FAssetRegistryModule::AssetCreated(Dataflow)
772       Вызывает CastChecked<IDataflowInstanceInterface>(NewAsset)->GetDataflowInstance().SetDataflowAsset(Dataflow)
774     Иначе
776       Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ErrorCreatingDataflow", "Failed to create a new Dataflow for new asset {0}."), FText::FromName(Name)));
778       Записывает в NotificationInfo.ExpireDuration значение 10.f
779       Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
780       Вызывает UE_LOGF(LogDataflowEditor, Error, "%ls", *NotificationInfo.Text.Get().ToString())
783   Иначе
785     Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ErrorCreatingPackage", "Failed to create a new Dataflow package for new asset {0}."), FText::FromName(Name)));
787     Записывает в NotificationInfo.ExpireDuration значение 10.f
788     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
789     Вызывает UE_LOGF(LogDataflowEditor, Error, "%ls", *NotificationInfo.Text.Get().ToString())
792 Возвращает NewAsset
```

<a id="sym-130699"></a>

## UAssetDefinition_DataflowAsset::GetAssetDisplayName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 808 · function

```
FText UAssetDefinition_DataflowAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DataflowAsset", "DataflowAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–811

```
810 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DataflowAsset", "DataflowAsset")
```

<a id="sym-130700"></a>

## UAssetDefinition_DataflowAsset::GetAssetClass

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 813 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataflowAsset::GetAssetClass() const
```

Возвращает результат UDataflow::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–816

```
815 Возвращает UDataflow::StaticClass()
```

<a id="sym-130701"></a>

## UAssetDefinition_DataflowAsset::GetAssetColor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 818 · function

```
FLinearColor UAssetDefinition_DataflowAsset::GetAssetColor() const
```

AST · строки 818–821

```
820 Возвращает UE::Dataflow::DataflowAsset::FColorScheme::Asset
```

<a id="sym-130702"></a>

## UAssetDefinition_DataflowAsset::GetAssetCategories

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 823 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataflowAsset::GetAssetCategories() const
```

AST · строки 823–830

```
825 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, LOCTEXT("DataflowAsset_SubMenu", "Dataflow"), ECategoryMenuType::Section) };
829 Возвращает Categories
```

<a id="sym-130703"></a>

## UAssetDefinition_DataflowAsset::LoadThumbnailInfo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 832 · function

```
UThumbnailInfo * UAssetDefinition_DataflowAsset::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 832–835

```
834 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-130704"></a>

## UAssetDefinition_DataflowAsset::GetAssetOpenSupport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 837 · function

```
FAssetOpenSupport UAssetDefinition_DataflowAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат Super::GetAssetOpenSupport с аргументами OpenSupportArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает Super::GetAssetOpenSupport(OpenSupportArgs)
```

<a id="sym-130705"></a>

## UAssetDefinition_DataflowAsset::OpenAssets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 843 · function

```
EAssetCommandResult UAssetDefinition_DataflowAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 843–879

```
845 Объявляет — TArray<UDataflow*> DataflowObjects = OpenArgs.LoadObjects<UDataflow>();
848 Вызывает ensure(DataflowObjects.Num() == 0 || DataflowObjects.Num() == 1)
850 Если (DataflowObjects.Num() == 1)
852   Если (UE::DataflowAssetDefinitionHelpers::CanOpenDataflowAssetInEditor(DataflowObjects[0]))
854     Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
855     Объявляет — UDataflowEditor* const AssetEditor = NewObject<UDataflowEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
856     Вызывает AssetEditor->RegisterToolCategories({"General"})
859     Если (UDataflow* const DataflowAsset = CastChecked<UDataflow>(DataflowObjects[0]))
861       Вызывает AssetEditor->Initialize({ DataflowAsset })
862       Возвращает EAssetCommandResult::Handled
865   Иначе
867     Объявляет — TSharedRef<SMessageDialog> MessageDialog = SNew(SMessageDialog) .Title(FText(LOCTEXT("Dataflow_OpenAssetDialog_Title", "Dataflow Asset"))) .Message(LOCTEXT("Dataflow_OpenAssetDialog_Text", "Dataflow assets can only be changed while editing assets using them (Cloth, Flesh, Geometry Collection, ...)")) .Buttons({ SMessageDialog::FButton(LOCTEXT("Ok", "Ok")) .SetPrimary(true) });
874     Вызывает MessageDialog->ShowModal()
875     Возвращает EAssetCommandResult::Handled
878 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-130706"></a>

## FDataflowConnectionData::Set

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 881 · function

```
void FDataflowConnectionData::Set(const FDataflowOutput & Output,const FDataflowInput & Input)
```

AST · строки 881–890

```
883 Объявляет — static constexpr TCHAR Format[] = TEXT("/{0}:{1}|{2}");
885 Объявляет — const FDataflowNode* OutputNode = Output.GetOwningNode();
886 Объявляет — const FDataflowNode* InputNode = Input.GetOwningNode();
888 Записывает в Out значение FString::Format(Format, { OutputNode ? OutputNode->GetName().ToString() : FString(), Output.GetName().ToString(), Output.GetType().ToString() })
889 Записывает в In значение FString::Format(Format, { InputNode ? InputNode->GetName().ToString() : FString(), Input.GetName().ToString(), Input.GetType().ToString() })
```

<a id="sym-130707"></a>

## FDataflowConnectionData::GetNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 892 · function

```
FString FDataflowConnectionData::GetNode(const FString InConnection)
```

AST · строки 892–905

```
894 Объявляет — FString Left, Right;
896 Если (InConnection.Split(TEXT(":"), &Left, nullptr, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
898   Если (Left.Split(TEXT("/"), nullptr, &Right, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
900     Возвращает Right
904 Возвращает {}
```

<a id="sym-130708"></a>

## FDataflowConnectionData::GetProperty

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 907 · function

```
FString FDataflowConnectionData::GetProperty(const FString InConnection)
```

AST · строки 907–924

```
909 Объявляет — FString Left, Right;
911 Если (InConnection.Split(TEXT(":"), nullptr, &Right, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
913   Если (Right.Split(TEXT("|"), &Left, nullptr, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
915     Возвращает Left
917   Иначе
919     Возвращает Right
923 Возвращает {}
```

<a id="sym-130709"></a>

## FDataflowConnectionData::GetNodePropertyAndType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowAsset.cpp, строка 926 · function

```
void FDataflowConnectionData::GetNodePropertyAndType(const FString InConnection,FString & OutNode,FString & OutProperty,FString & OutType)
```

AST с фрагментами · строки 926–947

```
928 Объявляет — FString Left, Right;
931 Если (InConnection.Split(TEXT(":"), &Left, &Right, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
934   Объявляет — bool bTrimmed = false;
935   Записывает в OutNode значение Left.TrimChar('/', &bTrimmed)
937   Вызывает checkf(bTrimmed, TEXT("Invalid node name received in GetNodePropertyAndType, Attempted to get node name from: %s"), *Left)
940   Объявляет — const bool bHasType = Right.Split(TEXT("|"), &OutProperty, &OutType, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
941   Если (!bHasType)
943     Записывает в OutProperty значение Right
944     Записывает в OutType значение {}
```

<a id="sym-130710"></a>

## UAssetDefinition_DataflowContext::GetAssetDisplayName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.cpp, строка 34 · function

```
FText UAssetDefinition_DataflowContext::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DataflowContext", "DataflowContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DataflowContext", "DataflowContext")
```

<a id="sym-130711"></a>

## UAssetDefinition_DataflowContext::GetAssetClass

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.cpp, строка 39 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataflowContext::GetAssetClass() const
```

Возвращает результат UDataflowBaseContent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает UDataflowBaseContent::StaticClass()
```

<a id="sym-130712"></a>

## UAssetDefinition_DataflowContext::GetAssetColor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.cpp, строка 44 · function

```
FLinearColor UAssetDefinition_DataflowContext::GetAssetColor() const
```

AST · строки 44–47

```
46 Возвращает UE::Dataflow::DataflowContext::FColorScheme::Asset
```

<a id="sym-130713"></a>

## UAssetDefinition_DataflowContext::GetAssetCategories

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.cpp, строка 49 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataflowContext::GetAssetCategories() const
```

AST · строки 49–53

```
51 Объявляет — static const auto Categories = { EAssetCategoryPaths::Physics };
52 Возвращает Categories
```

<a id="sym-130714"></a>

## UAssetDefinition_DataflowContext::LoadThumbnailInfo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.cpp, строка 55 · function

```
UThumbnailInfo * UAssetDefinition_DataflowContext::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 55–58

```
57 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-130715"></a>

## UAssetDefinition_DataflowContext::GetAssetOpenSupport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.cpp, строка 60 · function

```
FAssetOpenSupport UAssetDefinition_DataflowContext::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами EAssetOpenMethod::View, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–64

```
63 Возвращает FAssetOpenSupport(EAssetOpenMethod::View, false)
```

<a id="sym-130716"></a>

## UAssetDefinition_DataflowContext::GetAssetDisplayName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.h, строка 18 · prototype

```
FText UAssetDefinition_DataflowContext::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130710)

<a id="sym-130717"></a>

## UAssetDefinition_DataflowContext::GetAssetClass

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DataflowContext::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130711)

<a id="sym-130718"></a>

## UAssetDefinition_DataflowContext::GetAssetColor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.h, строка 20 · prototype

```
FLinearColor UAssetDefinition_DataflowContext::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130712)

<a id="sym-130719"></a>

## UAssetDefinition_DataflowContext::GetAssetCategories

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataflowContext::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130713)

<a id="sym-130720"></a>

## UAssetDefinition_DataflowContext::LoadThumbnailInfo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.h, строка 22 · prototype

```
UThumbnailInfo * UAssetDefinition_DataflowContext::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130714)

<a id="sym-130721"></a>

## UAssetDefinition_DataflowContext::GetAssetOpenSupport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/AssetDefinition_DataflowContext.h, строка 23 · prototype

```
FAssetOpenSupport UAssetDefinition_DataflowContext::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130715)

<a id="sym-130722"></a>

## SCollectionSpreadSheetRow::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 22 · function

```
void SCollectionSpreadSheetRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,const TSharedPtr<const FCollectionSpreadSheetHeader> & InHeader,const TSharedPtr<const FCollectionSpreadSheetItem> & InItem)
```

AST · строки 22–31

```
24 Записывает в Header значение InHeader
25 Записывает в Item значение InItem
27 Вызывает SMultiColumnTableRow<TSharedPtr<const FCollectionSpreadSheetItem>>::Construct( FSuperRowType::FArguments() .Style(&FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) , OwnerTableView)
```

<a id="sym-130723"></a>

## SCollectionSpreadSheetRow::GenerateWidgetForColumn

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 34 · function

```
TSharedRef<SWidget> SCollectionSpreadSheetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 34–53

```
36 Объявляет — int32 FoundIndex;
37 Если (Header->ColumnNames.Find(ColumnName, FoundIndex))
39   Объявляет — const FString& AttrValue = Item->Values[FoundIndex];
41   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(AttrValue)) .ShadowColorAndOpacity(FLinearColor(0.1f, 0.1f, 0.1f, 1.f)) .Visibility(EVisibility::Visible) ]
52 Возвращает SNullWidget::NullWidget
```

<a id="sym-130724"></a>

## SCollectionSpreadSheet::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 59 · function

```
void SCollectionSpreadSheet::Construct(const FArguments & InArgs)
```

AST · строки 59–90

```
61 Записывает в SelectedOutput значение InArgs._SelectedOutput
63 Записывает в HeaderRowWidget значение SNew(SHeaderRow) .Visibility(EVisibility::Visible)
66 Если (!CollectionInfoMap.IsEmpty())
68   Вызывает RegenerateHeader()
69   Вызывает RepopulateListView()
72 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 3.f)) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<const FCollectionSpreadSheetItem>>) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&ListItems) .OnGenerateRow(this, &SCollectionSpreadSheet::GenerateRow) .HeaderRow(HeaderRowWidget) .ExternalScrollbar(InArgs._ExternalVerticalScrollBar) ] ] ]
```

<a id="sym-130725"></a>

## SCollectionSpreadSheet::SetSelectedOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 93 · function

```
void SCollectionSpreadSheet::SetSelectedOutput(const FName & InSelectedOutput)
```

AST · строки 93–99

```
95 Записывает в SelectedOutput значение InSelectedOutput
97 Вызывает RegenerateHeader()
98 Вызывает RepopulateListView()
```

<a id="sym-130726"></a>

## SCollectionSpreadSheet::GetSelectedOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 102 · function

```
const FName & SCollectionSpreadSheet::GetSelectedOutput() const
```

Границы Ctags · строки 102–105

```
104 Возвращает SelectedOutput
```

<a id="sym-130727"></a>

## SCollectionSpreadSheet::GetSelectedOutputStr

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 107 · function

```
const FString SCollectionSpreadSheet::GetSelectedOutputStr() const
```

Возвращает результат SelectedOutput.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает SelectedOutput.ToString()
```

<a id="sym-130728"></a>

## SCollectionSpreadSheet::SetSelectedGroup

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 112 · function

```
void SCollectionSpreadSheet::SetSelectedGroup(const FName & InSelectedGroup)
```

AST · строки 112–118

```
114 Записывает в SelectedGroup значение InSelectedGroup
116 Вызывает RegenerateHeader()
117 Вызывает RepopulateListView()
```

<a id="sym-130729"></a>

## SCollectionSpreadSheet::GetSelectedGroup

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 121 · function

```
const FName & SCollectionSpreadSheet::GetSelectedGroup() const
```

Границы Ctags · строки 121–124

```
123 Возвращает SelectedGroup
```

<a id="sym-130730"></a>

## SCollectionSpreadSheet::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 126 · function

```
void SCollectionSpreadSheet::RegenerateHeader()
```

AST · строки 126–201

```
128 Вызывает HeaderRowWidget->ClearColumns()
130 Записывает в Header значение MakeShared<FCollectionSpreadSheetHeader>()
131 Объявляет — TArray<FString> AttrTypes;
133 Если (CollectionInfoMap.Num() > 0 && !SelectedOutput.IsNone() && SelectedOutput.ToString() != "" && !SelectedGroup.IsNone() && SelectedGroup.ToString() != "")
136   Вызывает Header->ColumnNames.Add(FCollectionSpreadSheetHeader::IndexColumnName)
138   Если (const SCollectionInfo* CollectionInfo = CollectionInfoMap.Find(SelectedOutput.ToString()))
140     Если (CollectionInfo->Collection.IsValid())
142       Объявляет — const TArray<FName> AttributeNames = CollectionInfo->Collection->AttributeNames(SelectedGroup);
143       Объявляет — const int32 NumAttributes = AttributeNames.Num();
144       Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
147         Объявляет — const FName AttributeName = AttributeNames[AttributeIndex].IsNone() ? FCollectionSpreadSheetHeader::NoColumnName : AttributeNames[AttributeIndex];
148         Вызывает Header->ColumnNames.Add(AttributeName)
149         Вызывает AttrTypes.Add(UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(CollectionInfo->Collection->GetAttributeType(AttributeName, SelectedGroup)).ToString())
155 Цикл — for (int32 IdxAttr = 0; IdxAttr < Header->ColumnNames.Num(); ++IdxAttr)
157   Объявляет — const FName& ColumnName = Header->ColumnNames[IdxAttr];
158   Объявляет — FName ToolTip;
160   Объявляет — FString ColumnNameStr = ColumnName.ToString();
161   Объявляет — FString AttrTypeStr;
163   Если (IdxAttr > 0)
165     Записывает в ToolTip значение FName(*FString::Printf(TEXT("Attr: %s\nType: %s"), *ColumnName.ToString(), *AttrTypes[IdxAttr - 1]))
167     Записывает в AttrTypeStr значение AttrTypes[IdxAttr - 1]
169   Иначе
171     Записывает в ToolTip значение FName("")
174   Объявляет — int32 ColumnWidth = 100;
175   Если (ColumnNameStr == "Index")
177     Записывает в ColumnWidth значение 100
179   Иначе
181     Объявляет — int32 ColumnNameStrLen = ColumnNameStr.Len() * 9;
182     Объявляет — int32 AttrTypeWidth = 100;
183     Если (UE::Dataflow::CollectionSpreadSheetHelpers::AttrTypeWidthMap.Contains(AttrTypeStr))
185       Записывает в AttrTypeWidth значение UE::Dataflow::CollectionSpreadSheetHelpers::AttrTypeWidthMap[AttrTypeStr]
187     Записывает в ColumnWidth значение ColumnNameStrLen > AttrTypeWidth ? ColumnNameStrLen : AttrTypeWidth
190   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(ColumnName) .DefaultLabel(FText::FromName(ColumnName)) .DefaultTooltip(FText::FromName(ToolTip)) .ManualWidth(ColumnWidth) // .SortMode(EColumnSizeMode) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center) )
```

<a id="sym-130731"></a>

## SCollectionSpreadSheet::RepopulateListView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 203 · function

```
void SCollectionSpreadSheet::RepopulateListView()
```

AST · строки 203–248

```
205 Вызывает ListItems.Empty()
207 Если (CollectionInfoMap.Num() > 0 && !SelectedOutput.IsNone() && SelectedOutput.ToString() != "" && !SelectedGroup.IsNone() && SelectedGroup.ToString() != "")
211   Если (const SCollectionInfo* CollectionInfo = CollectionInfoMap.Find(SelectedOutput.ToString()))
213     Если (CollectionInfo->Collection.IsValid())
215       Объявляет — const int32 NumElems = CollectionInfo->Collection->NumElements(SelectedGroup);
216       Вызывает ListItems.SetNum(NumElems)
218       Объявляет — constexpr int32 BatchSize = 50;
219       Вызывает ParallelFor(TEXT("ScollectionSpreadSheet_GenerateItems"), NumElems, BatchSize, [this, CollectionPtr = CollectionInfo->Collection](int32 IdxElem) { const TSharedPtr<FCollectionSpreadSheetItem> NewItem = MakeShared<FCollectionSpreadSheetItem>(); NewItem->Values.SetNum(Header->ColumnNames.Num()); for (int32 IdxColumn = 0; IdxColumn < Header->ColumnNames.Num(); ++IdxColumn) { const FName& ColumnName = Header->ColumnNames[IdxColumn]; if (ColumnName == FCollectionSpreadSheetHeader::IndexColumnName) { NewItem->Values[IdxColumn] = FString::FromInt(IdxElem); } else { const FName AttributeName = (ColumnName == FCollectionSpreadSheetHeader::NoColumnName) ? NAME_None : ColumnName; NewItem->Values[IdxColumn] = UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(*CollectionPtr, AttributeName, SelectedGroup, IdxElem); } } ListItems[IdxElem] = NewItem; })
244 Если (ListView)
246   Вызывает ListView->RequestListRefresh()
```

<a id="sym-130732"></a>

## SCollectionSpreadSheet::RepopulateListView::__anon1c5b50630102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 221 · function

```
SCollectionSpreadSheet::RepopulateListView::__anon1c5b50630102(int32 IdxElem)
```

Лямбда AST · строки 221–239

```
220 Захват лямбды — [this, CollectionPtr = CollectionInfo->Collection]
222 Объявляет — const TSharedPtr<FCollectionSpreadSheetItem> NewItem = MakeShared<FCollectionSpreadSheetItem>();
223 Вызывает NewItem->Values.SetNum(Header->ColumnNames.Num())
225 Цикл — for (int32 IdxColumn = 0; IdxColumn < Header->ColumnNames.Num(); ++IdxColumn)
227   Объявляет — const FName& ColumnName = Header->ColumnNames[IdxColumn];
228   Если (ColumnName == FCollectionSpreadSheetHeader::IndexColumnName)
230     Записывает в NewItem->Values[IdxColumn] значение FString::FromInt(IdxElem)
232   Иначе
234     Объявляет — const FName AttributeName = (ColumnName == FCollectionSpreadSheetHeader::NoColumnName) ? NAME_None : ColumnName;
235     Записывает в NewItem->Values[IdxColumn] значение UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(*CollectionPtr, AttributeName, SelectedGroup, IdxElem)
238 Записывает в ListItems[IdxElem] значение NewItem
```

<a id="sym-130733"></a>

## SCollectionSpreadSheet::GenerateRow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 250 · function

```
TSharedRef<ITableRow> SCollectionSpreadSheet::GenerateRow(TSharedPtr<const FCollectionSpreadSheetItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 250–255

```
252 Объявляет — TSharedRef<SCollectionSpreadSheetRow> NewCollectionSpreadSheetRow = SNew(SCollectionSpreadSheetRow, OwnerTable, this->Header, InItem);
254 Возвращает NewCollectionSpreadSheetRow
```

<a id="sym-130734"></a>

## SCollectionSpreadSheetWidget::UpdateTransformOutliner

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 262 · function

```
void SCollectionSpreadSheetWidget::UpdateTransformOutliner()
```

AST · строки 262–277

```
264 Если (CollectionTable)
266   Объявляет — const bool bIsTransformGroupSelected = CollectionTable->GetSelectedGroup() == TEXT("Transform");
267   Если (TransformOutliner && bIsTransformGroupSelected)
269     Объявляет — const FString OutputStr = CollectionTable->GetSelectedOutputStr();
270     Если (const SCollectionInfo* CollectionInfo = CollectionTable->GetCollectionInfoMap().Find(OutputStr))
272       Вызывает TransformOutliner->SetCollection(CollectionInfo->Collection, CollectionTable->GetSelectedOutput())
273       Вызывает TransformOutliner->RegenerateHeader()
```

<a id="sym-130735"></a>

## SCollectionSpreadSheetWidget::UpdateVertexOutliner

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 279 · function

```
void SCollectionSpreadSheetWidget::UpdateVertexOutliner()
```

AST · строки 279–294

```
281 Если (CollectionTable)
283   Объявляет — const bool bIsVerticesGroupSelected = CollectionTable->GetSelectedGroup() == TEXT("Vertices");
284   Если (VerticesOutliner && bIsVerticesGroupSelected)
286     Объявляет — const FString OutputStr = CollectionTable->GetSelectedOutputStr();
287     Если (const SCollectionInfo* CollectionInfo = CollectionTable->GetCollectionInfoMap().Find(OutputStr))
289       Вызывает VerticesOutliner->SetCollection(CollectionInfo->Collection)
290       Вызывает VerticesOutliner->RegenerateHeader()
```

<a id="sym-130736"></a>

## SCollectionSpreadSheetWidget::UpdateFaceOutliner

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 296 · function

```
void SCollectionSpreadSheetWidget::UpdateFaceOutliner()
```

AST · строки 296–311

```
298 Если (CollectionTable)
300   Объявляет — const bool bIsFacesGroupSelected = CollectionTable->GetSelectedGroup() == TEXT("Faces");
301   Если (FacesOutliner && bIsFacesGroupSelected)
303     Объявляет — const FString OutputStr = CollectionTable->GetSelectedOutputStr();
304     Если (const SCollectionInfo* CollectionInfo = CollectionTable->GetCollectionInfoMap().Find(OutputStr))
306       Вызывает FacesOutliner->SetCollection(CollectionInfo->Collection)
307       Вызывает FacesOutliner->RegenerateHeader()
```

<a id="sym-130737"></a>

## SCollectionSpreadSheetWidget::NodeOutputsComboBoxSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 313 · function

```
void SCollectionSpreadSheetWidget::NodeOutputsComboBoxSelectionChanged(FName InSelectedOutput,ESelectInfo::Type InSelectInfo)
```

AST · строки 313–348

```
315 Объявляет — const int32 TotalWork = 400;
316 Объявляет — UE::Dataflow::FScopedProgressNotification ProgressNotification(LOCTEXT("SCollectionSpreadSheetWidget_SelectionChangedProgress", "Updating Collection Spreadsheet"), TotalWork);
318 Вызывает ProgressNotification.SetProgress(0)
319 Если (CollectionTable)
321   Если (CollectionTable->GetSelectedOutput() != InSelectedOutput)
323     Вызывает CollectionTable->SetSelectedOutput(InSelectedOutput)
325     Вызывает NodeOutputsComboBoxLabel->SetText(FText::FromName(CollectionTable->GetSelectedOutput()))
327     Вызывает CollectionGroupsComboBox->RefreshOptions()
328     Вызывает CollectionGroupsComboBox->ClearSelection()
330     Вызывает UpdateCollectionGroups(InSelectedOutput)
332     Если (CollectionGroups.Num() > 0)
334       Вызывает CollectionGroupsComboBox->SetSelectedItem(CollectionGroups[0])
338 Вызывает ProgressNotification.SetProgress(100)
339 Вызывает UpdateTransformOutliner()
341 Вызывает ProgressNotification.SetProgress(200)
342 Вызывает UpdateVertexOutliner()
344 Вызывает ProgressNotification.SetProgress(300)
345 Вызывает UpdateFaceOutliner()
347 Вызывает SetStatusText()
```

<a id="sym-130738"></a>

## SCollectionSpreadSheetWidget::CollectionGroupsComboBoxSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 351 · function

```
void SCollectionSpreadSheetWidget::CollectionGroupsComboBoxSelectionChanged(FName InSelectedGroup,ESelectInfo::Type InSelectInfo)
```

AST · строки 351–385

```
353 Объявляет — const int32 TotalWork = 400;
354 Объявляет — UE::Dataflow::FScopedProgressNotification ProgressNotification(LOCTEXT("SCollectionSpreadSheetWidget_SelectionChangedProgress", "Updating Collection Spreadsheet"), TotalWork);
356 Если (CollectionTable)
358   Если (CollectionTable->GetSelectedGroup() != InSelectedGroup)
360     Вызывает CollectionTable->SetSelectedGroup(InSelectedGroup)
362     Вызывает CollectionGroupsComboBoxLabel->SetText(FText::FromName(CollectionTable->GetSelectedGroup()))
364     Если (!InSelectedGroup.IsNone())
366       Если (const SCollectionInfo* CollectionInfo = CollectionTable->GetCollectionInfoMap().Find(CollectionTable->GetSelectedOutput().ToString()))
368         Объявляет — const int32 NumElems = CollectionInfo->Collection.IsValid() ? CollectionInfo->Collection->NumElements(InSelectedGroup): 0;
369         Вызывает CollectionTable->SetNumItems(NumElems)
375 Вызывает ProgressNotification.SetProgress(100)
376 Вызывает UpdateTransformOutliner()
378 Вызывает ProgressNotification.SetProgress(200)
379 Вызывает UpdateVertexOutliner()
381 Вызывает ProgressNotification.SetProgress(300)
382 Вызывает UpdateFaceOutliner()
384 Вызывает SetStatusText()
```

<a id="sym-130739"></a>

## SCollectionSpreadSheetWidget::GetNoOutputText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 388 · function

```
FText SCollectionSpreadSheetWidget::GetNoOutputText()
```

AST · строки 388–391

```
390 Возвращает FText::FromString("No Output(s)")
```

<a id="sym-130740"></a>

## SCollectionSpreadSheetWidget::GetNoGroupText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 394 · function

```
FText SCollectionSpreadSheetWidget::GetNoGroupText()
```

AST · строки 394–397

```
396 Возвращает FText::FromString("No Group(s)")
```

<a id="sym-130741"></a>

## SCollectionSpreadSheetWidget::GetPinButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 399 · function

```
const FSlateBrush * SCollectionSpreadSheetWidget::GetPinButtonImage() const
```

AST · строки 399–409

```
401 Если (bIsPinnedDown)
403   Возвращает FAppStyle::Get().GetBrush("Icons.Pinned")
405 Иначе
407   Возвращает FAppStyle::Get().GetBrush("Icons.Unpinned")
```

<a id="sym-130742"></a>

## SCollectionSpreadSheetWidget::GetLockButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 411 · function

```
const FSlateBrush * SCollectionSpreadSheetWidget::GetLockButtonImage() const
```

AST · строки 411–421

```
413 Если (bIsRefreshLocked)
415   Возвращает FAppStyle::Get().GetBrush("Icons.Lock")
417 Иначе
419   Возвращает FAppStyle::Get().GetBrush("Icons.Unlock")
```

<a id="sym-130743"></a>

## SCollectionSpreadSheetWidget::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 423 · function

```
void SCollectionSpreadSheetWidget::Construct(const FArguments & InArgs)
```

AST · строки 423–727

```
425 Объявляет — constexpr float CScrollBarWidth = 12.f;
428 Объявляет — TSharedRef<SWidget> OutputSelectionWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Output: ")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(NodeOutputsComboBox, SComboBox<FName>) .ToolTipText(FText::FromString("Select a node output to see the output's data")) .OptionsSource(&NodeOutputs) .OnGenerateWidget(SComboBox<FName>::FOnGenerateWidget::CreateLambda([](FName Output)->TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromName(Output)); })) .OnSelectionChanged(this, &SCollectionSpreadSheetWidget::NodeOutputsComboBoxSelectionChanged) [ SAssignNew(NodeOutputsComboBoxLabel, STextBlock) .Text(GetNoOutputText()) ] ];
456 Объявляет — TSharedRef<SWidget> GroupSelectionWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Group: ")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(CollectionGroupsComboBox, SComboBox<FName>) .ToolTipText(FText::FromString("Select a group see the corresponding data")) .OptionsSource(&CollectionGroups) .OnGenerateWidget(SComboBox<FName>::FOnGenerateWidget::CreateLambda([](FName Group)->TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromName(Group)); })) .OnSelectionChanged(this, &SCollectionSpreadSheetWidget::CollectionGroupsComboBoxSelectionChanged) [ SAssignNew(CollectionGroupsComboBoxLabel, STextBlock) .Text(GetNoGroupText()) ] ];
484 Объявляет — TSharedRef<SWidget> PinButtonWidget = SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(FText::FromString("The button pins down the panel. When it pinned down it doesn't react to node selection change.")) .IsChecked_Lambda([this]()-> ECheckBoxState { if (bIsPinnedDown) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (!NodeNameTextBlock->GetText().IsEmpty()) { bIsPinnedDown = !bIsPinnedDown; OnPinnedDownChangedDelegate.Broadcast(bIsPinnedDown); } }) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SCollectionSpreadSheetWidget::GetPinButtonImage) ];
513 Объявляет — TSharedRef<SWidget> LockButtonWidget = SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(FText::FromString("The button locks the refresh of the values in the panel.")) .IsChecked_Lambda([this]()-> ECheckBoxState { if (bIsRefreshLocked) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (!NodeNameTextBlock->GetText().IsEmpty()) { bIsRefreshLocked = !bIsRefreshLocked; OnRefreshLockedChangedDelegate.Broadcast(bIsRefreshLocked); } }) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SCollectionSpreadSheetWidget::GetLockButtonImage) ];
541 Объявляет — TSharedRef<SWidget> PinAndLockButtonsWidget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0) [ PinButtonWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0) [ LockButtonWidget ];
556 Объявляет — TSharedRef<SWidget> NodeNameWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Node: ")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(EVerticalAlignment::VAlign_Center) [ SAssignNew(NodeNameTextBlock, STextBlock) ];
572 Вызывает SAssignNew(SpreadSheetHorizontalScrollBar, SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(CScrollBarWidth, CScrollBarWidth))
576 Вызывает SAssignNew(CollectionSpreadSheetExternalVerticalScrollBar, SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(CScrollBarWidth, CScrollBarWidth)) .Visibility(this, &SCollectionSpreadSheetWidget::GetCollectionSpreadSheetVisibility)
581 Вызывает SAssignNew(TransformOutlinerExternalVerticalScrollBar, SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(CScrollBarWidth, CScrollBarWidth)) .Visibility(this, &SCollectionSpreadSheetWidget::GetTransformOutlinerVisibility)
586 Вызывает SAssignNew(VerticesOutlinerExternalVerticalScrollBar, SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(CScrollBarWidth, CScrollBarWidth)) .Visibility(this, &SCollectionSpreadSheetWidget::GetVerticesOutlinerVisibility)
591 Вызывает SAssignNew(FacesOutlinerExternalVerticalScrollBar, SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(CScrollBarWidth, CScrollBarWidth)) .Visibility(this, &SCollectionSpreadSheetWidget::GetFacesOutlinerVisibility)
596 Операция — ChildSlot [ SNew(SVerticalBox) // Selection header + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MinWidth(150.0) .Padding(4.0f, 0.0f) [ OutputSelectionWidget ] + SHorizontalBox::Slot() .AutoWidth() .MinWidth(150.0) .Padding(4.0f, 0.0f) [ GroupSelectionWidget ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f) .HAlign(EHorizontalAlignment::HAlign_Center) [ NodeNameWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f) .HAlign(EHorizontalAlignment::HAlign_Right) [ PinAndLockButtonsWidget ] ] // Data section +SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(SpreadSheetHorizontalScrollBar) // All the groups not using a TreeView can use SCollectionSpreadSheet + SScrollBox::Slot() [ SAssignNew(CollectionTable, SCollectionSpreadSheet) .ExternalVerticalScrollBar(CollectionSpreadSheetExternalVerticalScrollBar) .Visibility(this, &SCollectionSpreadSheetWidget::GetCollectionSpreadSheetVisibility) ] // Displaying Transform group with hierarchy + SScrollBox::Slot() .FillSize(1) [ SAssignNew(TransformOutliner, STransformOutliner) .ExternalVerticalScrollBar(TransformOutlinerExternalVerticalScrollBar) .Visibility(this, &SCollectionSpreadSheetWidget::GetTransformOutlinerVisibility) ] // Displaying Vertices group with hierarchy + SScrollBox::Slot() .FillSize(1) [ SAssignNew(VerticesOutliner, SVerticesOutliner) .ExternalVerticalScrollBar(VerticesOutlinerExternalVerticalScrollBar) .Visibility(this, &SCollectionSpreadSheetWidget::GetVerticesOutlinerVisibility) ] // Displaying Faces group with hierarchy + SScrollBox::Slot() .FillSize(1) [ SAssignNew(FacesOutliner, SFacesOutliner) .ExternalVerticalScrollBar(FacesOutlinerExternalVerticalScrollBar) .Visibility(this, &SCollectionSpreadSheetWidget::GetFacesOutlinerVisibility) ] ] + SHorizontalBox::Slot() .AutoWidth() [ CollectionSpreadSheetExternalVerticalScrollBar.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ TransformOutlinerExternalVerticalScrollBar.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ VerticesOutlinerExternalVerticalScrollBar.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ FacesOutlinerExternalVerticalScrollBar.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() [ SpreadSheetHorizontalScrollBar.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 10.0f, 0.0f, 5.0f) [ SAssignNew(StatusTextBlock, STextBlock) ] ] ]
```

<a id="sym-130744"></a>

## SCollectionSpreadSheetWidget::Construct::__anon1c5b50630202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 444 · function

```
TSharedRef<SWidget> SCollectionSpreadSheetWidget::Construct::__anon1c5b50630202(FName Output)
```

Лямбда AST · строки 444–447

```
443 Захват лямбды — []
445 Возвращает SNew(STextBlock) .Text(FText::FromName(Output))
```

<a id="sym-130745"></a>

## SCollectionSpreadSheetWidget::Construct::__anon1c5b50630302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 472 · function

```
TSharedRef<SWidget> SCollectionSpreadSheetWidget::Construct::__anon1c5b50630302(FName Group)
```

Лямбда AST · строки 472–475

```
471 Захват лямбды — []
473 Возвращает SNew(STextBlock) .Text(FText::FromName(Group))
```

<a id="sym-130746"></a>

## SCollectionSpreadSheetWidget::Construct::__anon1c5b50630402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 489 · function

```
ECheckBoxState SCollectionSpreadSheetWidget::Construct::__anon1c5b50630402()
```

Лямбда AST · строки 489–495

```
488 Захват лямбды — [this]
490 Если (bIsPinnedDown)
492   Возвращает ECheckBoxState::Checked
494 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-130747"></a>

## SCollectionSpreadSheetWidget::Construct::__anon1c5b50630502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 497 · function

```
SCollectionSpreadSheetWidget::Construct::__anon1c5b50630502(ECheckBoxState State)
```

Лямбда AST · строки 497–503

```
496 Захват лямбды — [this]
498 Если (!NodeNameTextBlock->GetText().IsEmpty())
500   Записывает в bIsPinnedDown значение !bIsPinnedDown
501   Вызывает OnPinnedDownChangedDelegate.Broadcast(bIsPinnedDown)
```

<a id="sym-130748"></a>

## SCollectionSpreadSheetWidget::Construct::__anon1c5b50630602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 518 · function

```
ECheckBoxState SCollectionSpreadSheetWidget::Construct::__anon1c5b50630602()
```

Лямбда AST · строки 518–524

```
517 Захват лямбды — [this]
519 Если (bIsRefreshLocked)
521   Возвращает ECheckBoxState::Checked
523 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-130749"></a>

## SCollectionSpreadSheetWidget::Construct::__anon1c5b50630702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 526 · function

```
SCollectionSpreadSheetWidget::Construct::__anon1c5b50630702(ECheckBoxState State)
```

Лямбда AST · строки 526–532

```
525 Захват лямбды — [this]
527 Если (!NodeNameTextBlock->GetText().IsEmpty())
529   Записывает в bIsRefreshLocked значение !bIsRefreshLocked
530   Вызывает OnRefreshLockedChangedDelegate.Broadcast(bIsRefreshLocked)
```

<a id="sym-130750"></a>

## SCollectionSpreadSheetWidget::SetData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 729 · function

```
void SCollectionSpreadSheetWidget::SetData(const FString & InNodeName)
```

AST · строки 729–747

```
731 Записывает в NodeName значение InNodeName
733 Вызывает NodeOutputs.Empty()
735 Если (!NodeName.IsEmpty())
737   Если (CollectionTable && CollectionTable->GetCollectionInfoMap().Num() > 0)
739     Перебор — for (auto& Info : CollectionTable->GetCollectionInfoMap())
741       Вызывает NodeOutputs.Add(FName(*Info.Key))
746 Вызывает CollectionGroups.Empty()
```

<a id="sym-130751"></a>

## SCollectionSpreadSheetWidget::RefreshWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 750 · function

```
void SCollectionSpreadSheetWidget::RefreshWidget()
```

AST · строки 750–782

```
752 Вызывает NodeNameTextBlock->SetText(FText::FromString(NodeName))
754 Вызывает NodeOutputsComboBox->RefreshOptions()
755 Вызывает NodeOutputsComboBox->ClearSelection()
757 Если (NodeOutputs.Num() > 0)
759   Вызывает NodeOutputsComboBox->SetSelectedItem(NodeOutputs[0])
761 Иначе
763   Вызывает NodeOutputsComboBoxLabel->SetText(GetNoOutputText())
766 Вызывает CollectionGroupsComboBox->RefreshOptions()
767 Вызывает CollectionGroupsComboBox->ClearSelection()
769 Если (NodeOutputs.Num() > 0)
771   Вызывает UpdateCollectionGroups(NodeOutputs[0])
774 Если (CollectionGroups.Num() > 0)
776   Вызывает CollectionGroupsComboBox->SetSelectedItem(CollectionGroups[0])
778 Иначе
780   Вызывает CollectionGroupsComboBoxLabel->SetText(GetNoGroupText())
```

<a id="sym-130752"></a>

## SCollectionSpreadSheetWidget::SetStatusText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 785 · function

```
void SCollectionSpreadSheetWidget::SetStatusText()
```

AST · строки 785–797

```
787 Если (!NodeName.IsEmpty())
789   Объявляет — FString NumberStr = FString::FormatAsNumber(CollectionTable? CollectionTable->GetNumItems(): 0);
790   Объявляет — FString Str = "Group has " + NumberStr + " elements";
791   Вызывает StatusTextBlock->SetText(FText::FromString(Str))
793 Иначе
795   Вызывает StatusTextBlock->SetText(FText::FromString(" "))
```

<a id="sym-130753"></a>

## SCollectionSpreadSheetWidget::UpdateCollectionGroups

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/CollectionSpreadSheetWidget.cpp, строка 800 · function

```
void SCollectionSpreadSheetWidget::UpdateCollectionGroups(const FName & InOutputName)
```

AST · строки 800–820

```
802 Если (!InOutputName.IsNone())
804   Вызывает CollectionGroups.Empty()
806   Если (CollectionTable)
808     Если (const SCollectionInfo* CollectionInfo = CollectionTable->GetCollectionInfoMap().Find(InOutputName.ToString()))
810       Если (CollectionInfo->Collection.IsValid())
812         Перебор — for (const FName Group : CollectionInfo->Collection->GroupNames())
814           Вызывает CollectionGroups.Add(Group)
```

<a id="sym-130754"></a>

## SDataflowAdvancedPreviewDetailsTab::SDataflowAdvancedPreviewDetailsTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 20 · function

```
SDataflowAdvancedPreviewDetailsTab::SDataflowAdvancedPreviewDetailsTab()
```

AST · строки 20–31

```
22 Записывает в DefaultSettings значение UAssetViewerSettings::Get()
23 Если (DefaultSettings)
25   Записывает в RefreshDelegate значение DefaultSettings->OnAssetViewerSettingsChanged().AddRaw(this, &SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh)
27   Записывает в AddRemoveProfileDelegate значение DefaultSettings->OnAssetViewerProfileAddRemoved().AddLambda([this]() { this->Refresh(); })
29   Записывает в PostUndoDelegate значение DefaultSettings->OnAssetViewerSettingsPostUndo().AddRaw(this, &SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo)
```

<a id="sym-130755"></a>

## SDataflowAdvancedPreviewDetailsTab::SDataflowAdvancedPreviewDetailsTab::__anon21b136a20102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 27 · function

```
SDataflowAdvancedPreviewDetailsTab::SDataflowAdvancedPreviewDetailsTab::__anon21b136a20102()
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — [this]
27 Вызывает this->Refresh()
```

<a id="sym-130756"></a>

## SDataflowAdvancedPreviewDetailsTab::~SDataflowAdvancedPreviewDetailsTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 33 · function

```
SDataflowAdvancedPreviewDetailsTab::~SDataflowAdvancedPreviewDetailsTab()
```

AST · строки 33–43

```
35 Записывает в DefaultSettings значение UAssetViewerSettings::Get()
36 Если (DefaultSettings)
38   Вызывает DefaultSettings->OnAssetViewerSettingsChanged().Remove(RefreshDelegate)
39   Вызывает DefaultSettings->OnAssetViewerProfileAddRemoved().Remove(AddRemoveProfileDelegate)
40   Вызывает DefaultSettings->OnAssetViewerSettingsPostUndo().Remove(PostUndoDelegate)
41   Вызывает DefaultSettings->Save()
```

<a id="sym-130757"></a>

## SDataflowAdvancedPreviewDetailsTab::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 45 · function

```
void SDataflowAdvancedPreviewDetailsTab::Construct(const FArguments & InArgs,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

AST · строки 45–144

```
47 Записывает в PreviewScenePtr значение InPreviewScene
48 Записывает в DefaultSettings значение UAssetViewerSettings::Get()
49 Записывает в ProfileIndexStorage значение InArgs._ProfileIndexStorage
50 Записывает в AdditionalSettings значение InArgs._AdditionalSettings
51 Записывает в DetailCustomizations значение InArgs._DetailCustomizations
52 Записывает в PropertyTypeCustomizations значение InArgs._PropertyTypeCustomizations
53 Записывает в Delegates значение InArgs._Delegates
55 Записывает в ProfileIndex значение ProfileIndexStorage->RetrieveProfileIndex()
56 Записывает в ProfileIndex значение DefaultSettings->Profiles.IsValidIndex(ProfileIndex) ? ProfileIndex : 0
58 Вызывает CreateSettingsView()
60 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SettingsView->AsShared() ] ] +SVerticalBox::Slot() .Padding(2.0f, 1.0f, 2.0f, 1.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("SceneProfileComboBoxToolTip", "Allows for switching between scene environment and lighting profiles.")) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SceneProfileSettingsLabel", "Profile")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) [ SAssignNew(ProfileComboBox, STextComboBox) .OptionsSource(&ProfileNames) .OnSelectionChanged(this, &SDataflowAdvancedPreviewDetailsTab::ComboBoxSelectionChanged) .IsEnabled_Lambda([this]() -> bool { return ProfileNames.Num() > 1; }) ] ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SDataflowAdvancedPreviewDetailsTab::AddProfileButtonClick) .Text(LOCTEXT("AddProfileButton", "Add Profile")) .ToolTipText(LOCTEXT("SceneProfileAddProfile", "Adds a new profile.")) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SDataflowAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick) .Text_Lambda([this]() { if (DefaultSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile) { return LOCTEXT("ResetProfileButton", "Reset Profile"); } return LOCTEXT("RemoveProfileButton", "Remove Profile"); }) .ToolTipText_Lambda([this]() { if (DefaultSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile) { return LOCTEXT("SceneProfileResetProfile", "Resets this engine profile to default settings. Cannot delete engine profiles."); } return LOCTEXT("SceneProfileRemoveProfile", "Removes the currently selected profile."); }) .IsEnabled_Lambda([this]()->bool { return ProfileNames.Num() > 1; }) ] ] ]
142 Вызывает UpdateProfileNames()
143 Вызывает UpdateSettingsView()
```

<a id="sym-130758"></a>

## SDataflowAdvancedPreviewDetailsTab::Construct::__anon21b136a20202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 98 · function

```
bool SDataflowAdvancedPreviewDetailsTab::Construct::__anon21b136a20202()
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [this]
99 Возвращает ProfileNames.Num() > 1
```

<a id="sym-130759"></a>

## SDataflowAdvancedPreviewDetailsTab::Construct::__anon21b136a20302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 119 · function

```
SDataflowAdvancedPreviewDetailsTab::Construct::__anon21b136a20302()
```

Лямбда AST · строки 119–125

```
118 Захват лямбды — [this]
120 Если (DefaultSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile)
122   Возвращает LOCTEXT("ResetProfileButton", "Reset Profile")
124 Возвращает LOCTEXT("RemoveProfileButton", "Remove Profile")
```

<a id="sym-130760"></a>

## SDataflowAdvancedPreviewDetailsTab::Construct::__anon21b136a20402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 127 · function

```
SDataflowAdvancedPreviewDetailsTab::Construct::__anon21b136a20402()
```

Лямбда AST · строки 127–133

```
126 Захват лямбды — [this]
128 Если (DefaultSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile)
130   Возвращает LOCTEXT("SceneProfileResetProfile", "Resets this engine profile to default settings. Cannot delete engine profiles.")
132 Возвращает LOCTEXT("SceneProfileRemoveProfile", "Removes the currently selected profile.")
```

<a id="sym-130761"></a>

## SDataflowAdvancedPreviewDetailsTab::Construct::__anon21b136a20502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 135 · function

```
bool SDataflowAdvancedPreviewDetailsTab::Construct::__anon21b136a20502()
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [this]
136 Возвращает ProfileNames.Num() > 1
```

<a id="sym-130762"></a>

## SDataflowAdvancedPreviewDetailsTab::ComboBoxSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 146 · function

```
void SDataflowAdvancedPreviewDetailsTab::ComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 146–161

```
148 Объявляет — int32 NewSelectionIndex;
150 Если (ProfileNames.Find(NewSelection, NewSelectionIndex))
152   Записывает в ProfileIndex значение NewSelectionIndex
153   Вызывает ProfileIndexStorage->StoreProfileIndex(ProfileIndex)
154   Вызывает UpdateSettingsView()
155   Вызывает check(PreviewScenePtr.IsValid())
156   Если (SelectInfo == ESelectInfo::Type::OnMouseClick)
158     Вызывает PreviewScenePtr.Pin()->SetProfileIndex(ProfileIndex)
```

<a id="sym-130763"></a>

## SDataflowAdvancedPreviewDetailsTab::UpdateSettingsView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 163 · function

```
void SDataflowAdvancedPreviewDetailsTab::UpdateSettingsView()
```

AST · строки 163–174

```
165 Объявляет — TArray<UObject*> Objects;
166 Если (AdditionalSettings)
168   Вызывает Objects.Add(AdditionalSettings)
170 Вызывает Objects.Add(DefaultSettings)
172 Вызывает SettingsView->SetObjects(Objects, true)
```

<a id="sym-130764"></a>

## SDataflowAdvancedPreviewDetailsTab::UpdateProfileNames

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 176 · function

```
void SDataflowAdvancedPreviewDetailsTab::UpdateProfileNames()
```

AST · строки 176–196

```
178 Вызывает checkf(DefaultSettings->Profiles.Num(), TEXT("There should always be at least one profile available"))
179 Вызывает ProfileNames.Empty()
180 Перебор — for (FPreviewSceneProfile& Profile : DefaultSettings->Profiles)
182   Объявляет — FString Suffix = TEXT("");
183   Если (Profile.bSharedProfile)
185     Записывает в Suffix значение TEXT(" (Shared)")
187   Если (Profile.bIsEngineDefaultProfile)
189     Записывает в Suffix значение TEXT(" (Engine Default)")
191   Вызывает ProfileNames.Add(TSharedPtr<FString>(new FString(Profile.ProfileName + Suffix)))
194 Вызывает ProfileComboBox->RefreshOptions()
195 Вызывает ProfileComboBox->SetSelectedItem(ProfileNames[ProfileIndex])
```

<a id="sym-130765"></a>

## SDataflowAdvancedPreviewDetailsTab::AddProfileButtonClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 198 · function

```
FReply SDataflowAdvancedPreviewDetailsTab::AddProfileButtonClick()
```

AST · строки 198–242

```
200 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSceneProfile", "Adding Preview Scene Profile"));
201 Вызывает DefaultSettings->Modify()
204 Записывает в ProfileIndex значение DefaultSettings->Profiles.AddDefaulted()
205 Объявляет — FPreviewSceneProfile& NewProfile = DefaultSettings->Profiles.Last();
208 Объявляет — bool bFoundValidName = false;
209 Объявляет — int32 ProfileAppendNum = FMath::Max(0, DefaultSettings->Profiles.Num() - 1);
210 Объявляет — FString NewProfileName;
211 Цикл с условием — while (!bFoundValidName)
213   Записывает в NewProfileName значение FString::Printf(TEXT("Profile_%i"), ProfileAppendNum)
215   Объявляет — bool bValidName = true;
216   Перебор — for (const FPreviewSceneProfile& Profile : DefaultSettings->Profiles)
218     Если (Profile.ProfileName == NewProfileName)
220       Записывает в bValidName значение false
221       Выходит из ближайшего цикла или switch — break;
225   Если (!bValidName)
227     Операция — ++ProfileAppendNum
230   Записывает в bFoundValidName значение bValidName
233 Записывает в NewProfile.ProfileName значение NewProfileName
234 Вызывает ProfileIndexStorage->StoreProfileIndex(ProfileIndex)
235 Вызывает DefaultSettings->PostEditChange()
238 Вызывает Refresh()
239 Вызывает ProfileComboBox->SetSelectedItem(ProfileNames.Last())
241 Возвращает FReply::Handled()
```

<a id="sym-130766"></a>

## SDataflowAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 244 · function

```
FReply SDataflowAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick()
```

AST · строки 244–277

```
246 Объявляет — const FPreviewSceneProfile& CurrentProfile = DefaultSettings->Profiles[ProfileIndex];
248 Объявляет — const FScopedTransaction Transaction( CurrentProfile.bIsEngineDefaultProfile ? FText::Format(LOCTEXT("ResetSceneProfile", "Reset Preview Scene Profile ({0})"), FText::FromString(CurrentProfile.ProfileName)) : FText::Format(LOCTEXT("RemoveSceneProfile", "Remove Preview Scene Profile ({0})"), FText::FromString(CurrentProfile.ProfileName)) );
253 Вызывает DefaultSettings->Modify()
255 Если (CurrentProfile.bIsEngineDefaultProfile)
257   Объявляет — const FPreviewSceneProfile* DefaultEditorProfile = GetMutableDefault<UDefaultEditorProfiles>()->GetProfile(CurrentProfile.ProfileName);
258   Если (DefaultEditorProfile)
261     Записывает в DefaultSettings->Profiles[ProfileIndex] значение *DefaultEditorProfile
262     Вызывает DefaultSettings->PostEditChange()
263     Возвращает FReply::Handled()
271 Вызывает DefaultSettings->Profiles.RemoveAt(ProfileIndex)
272 Записывает в ProfileIndex значение DefaultSettings->Profiles.IsValidIndex(ProfileIndex - 1 ) ? ProfileIndex - 1 : 0
273 Вызывает ProfileIndexStorage->StoreProfileIndex(ProfileIndex)
274 Вызывает DefaultSettings->PostEditChange()
276 Возвращает FReply::Handled()
```

<a id="sym-130767"></a>

## SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 279 · function

```
void SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh(const FName & InPropertyName)
```

AST · строки 279–292

```
281 Если (!PreviewScenePtr.IsValid())
285   Завершает вызов без значения
288 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, ProfileName) || InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bSharedProfile))
290   Вызывает Refresh()
```

<a id="sym-130768"></a>

## SDataflowAdvancedPreviewDetailsTab::CreateSettingsView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 294 · function

```
void SDataflowAdvancedPreviewDetailsTab::CreateSettingsView()
```

AST · строки 294–324

```
297 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
299 Объявляет — FDetailsViewArgs DetailsViewArgs;
300 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
301 Записывает в DetailsViewArgs.bHideSelectionTip значение true
302 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
303 Записывает в DetailsViewArgs.bShowOptions значение false
304 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
306 Записывает в SettingsView значение EditModule.CreateDetailView(DetailsViewArgs)
308 Перебор — for (const FAdvancedPreviewSceneModule::FDetailCustomizationInfo& DetailCustomizationInfo : DetailCustomizations)
310   Вызывает SettingsView->RegisterInstancedCustomPropertyLayout(DetailCustomizationInfo.Struct, DetailCustomizationInfo.OnGetDetailCustomizationInstance)
313 Перебор — for (const FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo& PropertyTypeCustomizationInfo : PropertyTypeCustomizations)
315   Вызывает SettingsView->RegisterInstancedCustomPropertyTypeLayout(PropertyTypeCustomizationInfo.StructName, PropertyTypeCustomizationInfo.OnGetPropertyTypeCustomizationInstance)
318 Перебор — for (FAdvancedPreviewSceneModule::FDetailDelegates& DetailDelegate : Delegates)
320   Вызывает DetailDelegate.OnPreviewSceneChangedDelegate.AddSP(this, &SDataflowAdvancedPreviewDetailsTab::OnPreviewSceneChanged)
323 Вызывает UpdateSettingsView()
```

<a id="sym-130769"></a>

## SDataflowAdvancedPreviewDetailsTab::Refresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 326 · function

```
void SDataflowAdvancedPreviewDetailsTab::Refresh()
```

AST · строки 326–334

```
328 Объявляет — const int32 StoredIndex = ProfileIndexStorage->RetrieveProfileIndex();
329 Записывает в ProfileIndex значение DefaultSettings->Profiles.IsValidIndex(StoredIndex) ? StoredIndex : 0
330 Вызывает ProfileIndexStorage->StoreProfileIndex(ProfileIndex)
331 Вызывает UpdateProfileNames()
332 Вызывает PreviewScenePtr.Pin()->SetProfileIndex(ProfileIndex)
333 Вызывает UpdateSettingsView()
```

<a id="sym-130770"></a>

## SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 336 · function

```
void SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo()
```

AST · строки 336–340

```
338 Вызывает Refresh()
339 Вызывает PreviewScenePtr.Pin()->UpdateScene(DefaultSettings->Profiles[ProfileIndex])
```

<a id="sym-130771"></a>

## SDataflowAdvancedPreviewDetailsTab::OnPreviewSceneChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.cpp, строка 342 · function

```
void SDataflowAdvancedPreviewDetailsTab::OnPreviewSceneChanged(TSharedRef<FAdvancedPreviewScene> PreviewScene)
```

AST · строки 342–347

```
344 Записывает в PreviewScenePtr значение PreviewScene
345 Вызывает Refresh()
```

<a id="sym-130772"></a>

## SDataflowAdvancedPreviewDetailsTab::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 24 · function

```
SDataflowAdvancedPreviewDetailsTab::SLATE_BEGIN_ARGS(SDataflowAdvancedPreviewDetailsTab)
```

AST · строки 24–27

```
25 Инициализирует — : _ProfileIndexStorage(nullptr), _AdditionalSettings(nullptr)
27 Пустое тело функции.
```

<a id="sym-130773"></a>

## SDataflowAdvancedPreviewDetailsTab::SDataflowAdvancedPreviewDetailsTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 47 · prototype

```
SDataflowAdvancedPreviewDetailsTab::SDataflowAdvancedPreviewDetailsTab()
```

[Разбор связанной реализации](symbols-0131.md#sym-130754)

Комментарий исходника

```
*
```

<a id="sym-130774"></a>

## SDataflowAdvancedPreviewDetailsTab::~SDataflowAdvancedPreviewDetailsTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 48 · prototype

```
SDataflowAdvancedPreviewDetailsTab::~SDataflowAdvancedPreviewDetailsTab()
```

[Разбор связанной реализации](symbols-0131.md#sym-130756)

<a id="sym-130775"></a>

## SDataflowAdvancedPreviewDetailsTab::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 51 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::Construct(const FArguments & InArgs,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-0131.md#sym-130757)

Комментарий исходника

```
SWidget functions
```

<a id="sym-130776"></a>

## SDataflowAdvancedPreviewDetailsTab::Refresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 53 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::Refresh()
```

[Разбор связанной реализации](symbols-0131.md#sym-130769)

<a id="sym-130777"></a>

## SDataflowAdvancedPreviewDetailsTab::CreateSettingsView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 56 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::CreateSettingsView()
```

[Разбор связанной реализации](symbols-0131.md#sym-130768)

<a id="sym-130778"></a>

## SDataflowAdvancedPreviewDetailsTab::ComboBoxSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 57 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::ComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0131.md#sym-130762)

<a id="sym-130779"></a>

## SDataflowAdvancedPreviewDetailsTab::UpdateSettingsView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 58 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::UpdateSettingsView()
```

[Разбор связанной реализации](symbols-0131.md#sym-130763)

<a id="sym-130780"></a>

## SDataflowAdvancedPreviewDetailsTab::UpdateProfileNames

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 59 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::UpdateProfileNames()
```

[Разбор связанной реализации](symbols-0131.md#sym-130764)

<a id="sym-130781"></a>

## SDataflowAdvancedPreviewDetailsTab::AddProfileButtonClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 60 · prototype

```
FReply SDataflowAdvancedPreviewDetailsTab::AddProfileButtonClick()
```

[Разбор связанной реализации](symbols-0131.md#sym-130765)

<a id="sym-130782"></a>

## SDataflowAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 61 · prototype

```
FReply SDataflowAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick()
```

[Разбор связанной реализации](symbols-0131.md#sym-130766)

<a id="sym-130783"></a>

## SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 63 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0131.md#sym-130767)

<a id="sym-130784"></a>

## SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 64 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo()
```

[Разбор связанной реализации](symbols-0131.md#sym-130770)

<a id="sym-130785"></a>

## SDataflowAdvancedPreviewDetailsTab::OnPreviewSceneChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAdvancedPreviewDetailsTab.h, строка 76 · prototype

```
void SDataflowAdvancedPreviewDetailsTab::OnPreviewSceneChanged(TSharedRef<FAdvancedPreviewScene> PreviewScene)
```

[Разбор связанной реализации](symbols-0131.md#sym-130771)

<a id="sym-130786"></a>

## UE::Dataflow::RegisterAnyTypeCustomizations

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 20 · function

```
void UE::Dataflow::RegisterAnyTypeCustomizations(FPropertyEditorModule & PropertyModule)
```

AST · строки 20–28

```
22 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(DataflowNumericTypesName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FNumericAnyTypeCustomization::MakeInstance))
23 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(DataflowBoolTypesName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FBoolAnyTypeCustomization::MakeInstance))
24 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(DataflowStringTypesName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FStringAnyTypeCustomization::MakeInstance))
25 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(DataflowStringConvertibleTypesName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FStringConvertibleAnyTypeCustomization::MakeInstance))
26 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(DataflowVectorTypesName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FVectorAnyTypeCustomization::MakeInstance))
27 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(DataflowTransformTypesName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FTransformAnyTypeCustomization::MakeInstance))
```

<a id="sym-130787"></a>

## UE::Dataflow::UnregisterAnyTypeCustomizations

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 30 · function

```
void UE::Dataflow::UnregisterAnyTypeCustomizations(FPropertyEditorModule & PropertyModule)
```

AST · строки 30–38

```
32 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(DataflowNumericTypesName)
33 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(DataflowBoolTypesName)
34 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(DataflowStringTypesName)
35 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(DataflowStringConvertibleTypesName)
36 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(DataflowVectorTypesName)
37 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(DataflowTransformTypesName)
```

<a id="sym-130788"></a>

## UE::Dataflow::Private::CustomizeHeaderForTypeWithoutCustomization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 45 · function

```
void UE::Dataflow::Private::CustomizeHeaderForTypeWithoutCustomization(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow)
```

AST · строки 45–59

```
47 Объявляет — TSharedPtr<IPropertyHandle> ValuePropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(T, Value));
48 Вызывает check(ValuePropertyHandle)
50 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(StructPropertyHandle->GetPropertyDisplayName()) ] .ValueContent() [ ValuePropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-130789"></a>

## UE::Dataflow::Private::CustomizeHeaderForTypeWithCustomization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 62 · function

```
void UE::Dataflow::Private::CustomizeHeaderForTypeWithCustomization(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 62–76

```
64 Объявляет — TSharedPtr<IPropertyHandle> ValuePropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(T, Value));
65 Вызывает check(ValuePropertyHandle)
67 Объявляет — TSharedRef<TCustomization> MathStructCustomization = MakeShareable(new TCustomization);
68 Вызывает MathStructCustomization->CustomizeHeader(ValuePropertyHandle.ToSharedRef(), HeaderRow, StructCustomizationUtils)
68 Операция — ;
71 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(StructPropertyHandle->GetPropertyDisplayName()) ]
```

<a id="sym-130790"></a>

## UE::Dataflow::FNumericAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 81 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FNumericAnyTypeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FNumericAnyTypeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает MakeShareable(new FNumericAnyTypeCustomization)
```

<a id="sym-130791"></a>

## UE::Dataflow::FNumericAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 86 · function

```
void UE::Dataflow::FNumericAnyTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 86–89

```
88 Вызывает Private::CustomizeHeaderForTypeWithoutCustomization<FDataflowNumericTypes>(StructPropertyHandle, HeaderRow)
```

<a id="sym-130792"></a>

## UE::Dataflow::FBoolAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 93 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FBoolAnyTypeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBoolAnyTypeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает MakeShareable(new FBoolAnyTypeCustomization)
```

<a id="sym-130793"></a>

## UE::Dataflow::FBoolAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 98 · function

```
void UE::Dataflow::FBoolAnyTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 98–101

```
100 Вызывает Private::CustomizeHeaderForTypeWithoutCustomization<FDataflowBoolTypes>(StructPropertyHandle, HeaderRow)
```

<a id="sym-130794"></a>

## UE::Dataflow::FStringAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 105 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FStringAnyTypeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStringAnyTypeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает MakeShareable(new FStringAnyTypeCustomization)
```

<a id="sym-130795"></a>

## UE::Dataflow::FStringAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 110 · function

```
void UE::Dataflow::FStringAnyTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 110–113

```
112 Вызывает Private::CustomizeHeaderForTypeWithoutCustomization<FDataflowStringTypes>(StructPropertyHandle, HeaderRow)
```

<a id="sym-130796"></a>

## UE::Dataflow::FStringConvertibleAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 117 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FStringConvertibleAnyTypeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStringConvertibleAnyTypeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает MakeShareable(new FStringConvertibleAnyTypeCustomization)
```

<a id="sym-130797"></a>

## UE::Dataflow::FStringConvertibleAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 122 · function

```
void UE::Dataflow::FStringConvertibleAnyTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 122–125

```
124 Вызывает Private::CustomizeHeaderForTypeWithoutCustomization<FDataflowStringConvertibleTypes>(StructPropertyHandle, HeaderRow)
```

<a id="sym-130798"></a>

## UE::Dataflow::FVectorAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 129 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FVectorAnyTypeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVectorAnyTypeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает MakeShareable(new FVectorAnyTypeCustomization)
```

<a id="sym-130799"></a>

## UE::Dataflow::FVectorAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 134 · function

```
void UE::Dataflow::FVectorAnyTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 134–137

```
136 Вызывает Private::CustomizeHeaderForTypeWithCustomization<FDataflowVectorTypes, FMathStructCustomization>(StructPropertyHandle, HeaderRow, StructCustomizationUtils)
```

<a id="sym-130800"></a>

## UE::Dataflow::FTransformAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 141 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FTransformAnyTypeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FTransformAnyTypeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает MakeShareable(new FTransformAnyTypeCustomization)
```

<a id="sym-130801"></a>

## UE::Dataflow::FTransformAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.cpp, строка 146 · function

```
void UE::Dataflow::FTransformAnyTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 146–149

```
148 Вызывает Private::CustomizeHeaderForTypeWithoutCustomization<FDataflowTransformTypes>(StructPropertyHandle, HeaderRow)
```

<a id="sym-130802"></a>

## UE::Dataflow::FAnyTypeCustomizationBase::CustomizeChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 21 · function

```
void UE::Dataflow::FAnyTypeCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-130803"></a>

## UE::Dataflow::FNumericAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 32 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FNumericAnyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0131.md#sym-130790)

<a id="sym-130804"></a>

## UE::Dataflow::FNumericAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 36 · prototype

```
void UE::Dataflow::FNumericAnyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130791)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization implementation
```

<a id="sym-130805"></a>

## UE::Dataflow::FBoolAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 46 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FBoolAnyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0131.md#sym-130792)

<a id="sym-130806"></a>

## UE::Dataflow::FBoolAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 50 · prototype

```
void UE::Dataflow::FBoolAnyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130793)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization implementation
```

<a id="sym-130807"></a>

## UE::Dataflow::FStringAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 60 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FStringAnyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0131.md#sym-130794)

<a id="sym-130808"></a>

## UE::Dataflow::FStringAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 64 · prototype

```
void UE::Dataflow::FStringAnyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130795)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization implementation
```

<a id="sym-130809"></a>

## UE::Dataflow::FStringConvertibleAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 74 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FStringConvertibleAnyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0131.md#sym-130796)

<a id="sym-130810"></a>

## UE::Dataflow::FStringConvertibleAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 78 · prototype

```
void UE::Dataflow::FStringConvertibleAnyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130797)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization implementation
```

<a id="sym-130811"></a>

## UE::Dataflow::FVectorAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 88 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FVectorAnyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0131.md#sym-130798)

<a id="sym-130812"></a>

## UE::Dataflow::FVectorAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 92 · prototype

```
void UE::Dataflow::FVectorAnyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130799)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization implementation
```

<a id="sym-130813"></a>

## UE::Dataflow::FTransformAnyTypeCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 102 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FTransformAnyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0131.md#sym-130800)

<a id="sym-130814"></a>

## UE::Dataflow::FTransformAnyTypeCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 106 · prototype

```
void UE::Dataflow::FTransformAnyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130801)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization implementation
```

<a id="sym-130815"></a>

## UE::Dataflow::RegisterAnyTypeCustomizations

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 112 · prototype

```
void UE::Dataflow::RegisterAnyTypeCustomizations(FPropertyEditorModule & PropertyModule)
```

[Разбор связанной реализации](symbols-0131.md#sym-130786)

<a id="sym-130816"></a>

## UE::Dataflow::UnregisterAnyTypeCustomizations

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAnyTypeCustomization.h, строка 113 · prototype

```
void UE::Dataflow::UnregisterAnyTypeCustomizations(FPropertyEditorModule & PropertyModule)
```

[Разбор связанной реализации](symbols-0131.md#sym-130787)

<a id="sym-130817"></a>

## UE::Dataflow::EditAssetUtils::Private::ChangeDataflowAssetWithTransaction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 42 · function

```
void UE::Dataflow::EditAssetUtils::Private::ChangeDataflowAssetWithTransaction(UDataflow * DataflowAsset,const FText & TransactionName,TFunctionRef<EChangeResult (UDataflow &)> InFunction,FName ChangedPropertyName)
```

AST · строки 42–75

```
44 Если (DataflowAsset)
46   Объявляет — FScopedTransaction Transaction(TransactionName);
48   Объявляет — const EChangeResult Result = InFunction(*DataflowAsset);
49   Выбор ветви — switch (Result)
51     Ветка EChangeResult::Cancel
52       Вызывает Transaction.Cancel()
53       Выходит из ближайшего цикла или switch — break;
55     Ветка EChangeResult::Changed
57       Вызывает DataflowAsset->Modify()
58       Если (!ChangedPropertyName.IsNone())
60         Объявляет — FPropertyChangedEvent PropertyChangedEvent(nullptr);
61         Если (UClass* DataflowClass = DataflowAsset->GetClass())
63           Объявляет — FProperty* MemberProperty = DataflowClass->FindPropertyByName(ChangedPropertyName);
64           Вызывает PropertyChangedEvent.SetActiveMemberProperty(MemberProperty)
66         Вызывает DataflowAsset->PostEditChangeProperty(PropertyChangedEvent)
68       Выходит из ближайшего цикла или switch — break;
70     Ветка EChangeResult::None
71     Ветка default
72       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-130818"></a>

## UE::Dataflow::EditAssetUtils::Private::GenerateUniqueObjectName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 78 · function

```
FName UE::Dataflow::EditAssetUtils::Private::GenerateUniqueObjectName(UDataflow * Dataflow,const FName InBaseName)
```

AST · строки 78–119

```
80 Объявляет — FString Left, Right;
81 Объявляет — int32 NameIndex = 1;
84 Объявляет — FName BaseName(InBaseName);
85 Если (BaseName.ToString().Split(TEXT("_"), &Left, &Right, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
87   Если (Right.IsNumeric())
89     Записывает в NameIndex значение FCString::Atoi(*Right)
90     Записывает в BaseName значение FName(Left)
97 Объявляет — FName UniqueName = BaseName;
98 Объявляет — bool bNameWasChanged = false;
99 Тело цикла — do
101   Записывает в bNameWasChanged значение false
102   Если (!::IsUniqueObjectName(UniqueName, Dataflow))
104     Записывает в UniqueName значение ::MakeUniqueObjectName(Dataflow, UDataflowEdNode::StaticClass(), UniqueName)
105     Записывает в bNameWasChanged значение true
108   Перебор — for (TObjectPtr<UDataflowSubGraph> SubGraph: Dataflow->GetSubGraphs())
110     Если (!::IsUniqueObjectName(UniqueName, SubGraph))
112       Записывает в UniqueName значение ::MakeUniqueObjectName(SubGraph, UDataflowEdNode::StaticClass(), UniqueName)
113       Записывает в bNameWasChanged значение true
99 Условие продолжения — (bNameWasChanged)
118 Возвращает UniqueName
```

<a id="sym-130819"></a>

## UE::Dataflow::EditAssetUtils::Private::AddDataflowNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 121 · function

```
TSharedPtr<FDataflowNode> UE::Dataflow::EditAssetUtils::Private::AddDataflowNode(UDataflow * Dataflow,FName NodeName,FName NodeTypeName)
```

AST · строки 121–136

```
123 Если (UE::Dataflow::FNodeFactory* Factory = UE::Dataflow::FNodeFactory::GetInstance())
125   Объявляет — FNewNodeParameters Parameters { .Guid = FGuid::NewGuid(), .Type = NodeTypeName, .Name = GenerateUniqueObjectName(Dataflow, NodeName), .OwningObject = Dataflow, };
133   Возвращает Factory->NewNodeFromRegisteredType(*Dataflow->GetDataflow(), Parameters)
135 Возвращает nullptr
```

<a id="sym-130820"></a>

## UE::Dataflow::EditAssetUtils::Private::CreateDataflowEdNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 138 · function

```
UDataflowEdNode * UE::Dataflow::EditAssetUtils::Private::CreateDataflowEdNode(UEdGraph * EdGraph,TSharedPtr<FDataflowNode> DataflowNode,const FVector2D & Location,UEdGraphPin * FromPin)
```

AST · строки 138–172

```
140 Если (UDataflow* Dataflow = UDataflow::GetDataflowAssetFromEdGraph(EdGraph))
142   Если (UDataflowEdNode* EdNode = NewObject<UDataflowEdNode>(EdGraph, UDataflowEdNode::StaticClass(), DataflowNode->GetName()))
144     Вызывает EdNode->SetFlags(RF_Transactional)
146     Вызывает Dataflow->Modify()
147     Вызывает EdGraph->Modify()
150     Вызывает EdNode->SetDataflowGraph(Dataflow->GetDataflow())
151     Вызывает EdNode->SetDataflowNodeGuid(DataflowNode->GetGuid())
153     Вызывает EdGraph->AddNode(EdNode, /*bUserAction*/true, /*bSelectNewNode*/false)
155     Вызывает EdNode->CreateNewGuid()
156     Вызывает EdNode->PostPlacedNewNode()
157     Вызывает EdNode->AllocateDefaultPins()
159     Если (FromPin)
161       Вызывает FromPin->Modify()
162       Вызывает EdNode->AutowireNewNode(FromPin)
165     Записывает в EdNode->NodePosX значение Location.X
166     Записывает в EdNode->NodePosY значение Location.Y
168     Возвращает EdNode
171 Возвращает nullptr
```

<a id="sym-130821"></a>

## UE::Dataflow::EditAssetUtils::Private::CreateCommentEdNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 174 · function

```
UEdGraphNode_Comment * UE::Dataflow::EditAssetUtils::Private::CreateCommentEdNode(UEdGraph * EdGraph,const FVector2D & Location,const FString & Comment,const FVector2D Size,const FLinearColor & Color,int32 FontSize)
```

AST · строки 174–214

```
176 Если (UDataflow* Dataflow = UDataflow::GetDataflowAssetFromEdGraph(EdGraph))
178   Если (UEdGraphNode_Comment* CommentTemplate = NewObject<UEdGraphNode_Comment>(EdGraph))
180     Вызывает CommentTemplate->SetFlags(RF_Transactional)
182     Вызывает Dataflow->Modify()
183     Вызывает EdGraph->Modify()
185     Записывает в CommentTemplate->bCommentBubbleVisible_InDetailsPanel значение false
186     Записывает в CommentTemplate->bCommentBubbleVisible значение false
187     Записывает в CommentTemplate->bCommentBubblePinned значение false
190     Вызывает CommentTemplate->Rename(NULL, EdGraph, REN_NonTransactional)
191     Вызывает EdGraph->AddNode(CommentTemplate, true, /*bSelectNewNode*/false)
193     Вызывает CommentTemplate->CreateNewGuid()
194     Вызывает CommentTemplate->PostPlacedNewNode()
195     Вызывает CommentTemplate->AllocateDefaultPins()
197     Записывает в CommentTemplate->NodePosX значение Location.X
198     Записывает в CommentTemplate->NodePosY значение Location.Y
199     Записывает в CommentTemplate->NodeWidth значение Size.X
200     Записывает в CommentTemplate->NodeHeight значение Size.Y
201     Вызывает CommentTemplate->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
202     Записывает в CommentTemplate->CommentColor значение Color
203     Записывает в CommentTemplate->FontSize значение FontSize
205     Записывает в CommentTemplate->NodeComment значение Comment
208     Вызывает EdGraph->NotifyGraphChanged()
210     Возвращает CommentTemplate
213 Возвращает nullptr
```

<a id="sym-130822"></a>

## UE::Dataflow::EditAssetUtils::Private::ModifyVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 217 · function

```
bool UE::Dataflow::EditAssetUtils::Private::ModifyVariable(UDataflow & DataflowAsset,FName Variable,TFunctionRef<void (FPropertyBagPropertyDesc & PropertyDesc)> InFunction)
```

AST · строки 217–242

```
219 Объявляет — bool bModified = false;
221 Объявляет — TArray<FPropertyBagPropertyDesc> NewPropertyDescs;
222 Вызывает NewPropertyDescs.Append(DataflowAsset.Variables.GetPropertyBagStruct()->GetPropertyDescs())
223 Перебор — for (FPropertyBagPropertyDesc& PropertyDesc : NewPropertyDescs)
225   Если (PropertyDesc.Name == Variable)
227     Вызывает InFunction(PropertyDesc)
228     Записывает в bModified значение true
232 Если (bModified)
234   Если (const UPropertyBag* NewBagStruct = UPropertyBag::GetOrCreateFromDescs(NewPropertyDescs))
236     Вызывает DataflowAsset.Variables.MigrateToNewBagStruct(NewBagStruct)
237     Вызывает FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, Variable)
238     Возвращает true
241 Возвращает false
```

<a id="sym-130823"></a>

## UE::Dataflow::EditAssetUtils::Private::GenerateUniqueVariableName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 245 · function

```
FName UE::Dataflow::EditAssetUtils::Private::GenerateUniqueVariableName(const UDataflow & DataflowAsset,FName BaseName)
```

AST · строки 245–259

```
247 Объявляет — int32 Counter = 1;
248 Объявляет — FName UniqueName = FInstancedPropertyBag::SanitizePropertyName(BaseName);
249 Объявляет — const FString BasenameStr{ BaseName.ToString() };
250 Цикл с условием — while (true)
252   Если (DataflowAsset.Variables.FindPropertyDescByName(UniqueName) == nullptr)
254     Выходит из ближайшего цикла или switch — break;
256   Записывает в UniqueName значение FName(FString::Format(TEXT("{0}_{1}"), { BasenameStr, FString::FromInt(Counter++)}))
258 Возвращает UniqueName
```

<a id="sym-130824"></a>

## UE::Dataflow::EditAssetUtils::Private::FindPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 261 · function

```
UEdGraphPin * UE::Dataflow::EditAssetUtils::Private::FindPin(const UDataflowEdNode * Node,const EEdGraphPinDirection Direction,const FName Name)
```

AST · строки 261–272

```
263 Перебор — for (UEdGraphPin* Pin : Node->GetAllPins())
265   Если (Pin->PinName == Name && Pin->Direction == Direction)
267     Возвращает Pin
271 Возвращает nullptr
```

<a id="sym-130825"></a>

## UE::Dataflow::EditAssetUtils::Private::RenameSubGraphCallNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 274 · function

```
void UE::Dataflow::EditAssetUtils::Private::RenameSubGraphCallNodes(UDataflow & DataflowAsset,UEdGraph & EdGraph,const FGuid & SubGraphGuid,FName NewSubGraphName)
```

AST · строки 274–295

```
276 Перебор — for (UEdGraphNode* EdNode : EdGraph.Nodes)
278   Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
280     Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
282       Если (FDataflowCallSubGraphNode* CallNode = DataflowNode->AsType<FDataflowCallSubGraphNode>())
284         Если (CallNode->GetSubGraphGuid() == SubGraphGuid)
286           Объявляет — const FName UniqueName = GenerateUniqueObjectName(&DataflowAsset, NewSubGraphName);
287           Вызывает DataflowEdNode->Rename(*UniqueName.ToString(), &EdGraph)
288           Вызывает CallNode->SetName(UniqueName)
289           Вызывает CallNode->RefreshSubGraphName()
```

<a id="sym-130826"></a>

## UE::Dataflow::EditAssetUtils::Private::RenameSubGraphCallNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 297 · function

```
void UE::Dataflow::EditAssetUtils::Private::RenameSubGraphCallNodes(UDataflow & DataflowAsset,const FGuid & SubGraphGuid,FName NewSubGraphName)
```

AST · строки 297–307

```
299 Вызывает RenameSubGraphCallNodes(DataflowAsset, DataflowAsset, SubGraphGuid, NewSubGraphName)
300 Перебор — for (UDataflowSubGraph* SubGraph : DataflowAsset.GetSubGraphs())
302   Если (SubGraph)
304     Вызывает RenameSubGraphCallNodes(DataflowAsset, *SubGraph, SubGraphGuid, NewSubGraphName)
```

<a id="sym-130827"></a>

## UE::Dataflow::EditAssetUtils::Private::RenameVariableCallNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 309 · function

```
void UE::Dataflow::EditAssetUtils::Private::RenameVariableCallNodes(UDataflow & DataflowAsset,UEdGraph & EdGraph,FName VariableName,FName NewVariableName)
```

AST · строки 309–330

```
311 Перебор — for (UEdGraphNode* EdNode : EdGraph.Nodes)
313   Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
315     Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
317       Если (FGetDataflowVariableNode* VariableNode = DataflowNode->AsType<FGetDataflowVariableNode>())
319         Если (VariableNode->GetVariableName() == VariableName)
321           Объявляет — const FName UniqueName = GenerateUniqueObjectName(&DataflowAsset, NewVariableName);
322           Вызывает DataflowEdNode->Rename(*UniqueName.ToString(), &EdGraph)
323           Вызывает VariableNode->SetName(UniqueName)
324           Вызывает VariableNode->SetVariable(&DataflowAsset, NewVariableName)
```

<a id="sym-130828"></a>

## UE::Dataflow::EditAssetUtils::Private::RenameVariableCallNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 332 · function

```
void UE::Dataflow::EditAssetUtils::Private::RenameVariableCallNodes(UDataflow & DataflowAsset,FName VariableName,FName NewVariableName)
```

AST · строки 332–342

```
334 Вызывает RenameVariableCallNodes(DataflowAsset, DataflowAsset, VariableName, NewVariableName)
335 Перебор — for (UDataflowSubGraph* SubGraph : DataflowAsset.GetSubGraphs())
337   Если (SubGraph)
339     Вызывает RenameVariableCallNodes(DataflowAsset, *SubGraph, VariableName, NewVariableName)
```

<a id="sym-130829"></a>

## UE::Dataflow::EditAssetUtils::Private::DeleteNodesNoTransaction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 344 · function

```
void UE::Dataflow::EditAssetUtils::Private::DeleteNodesNoTransaction(UEdGraph * EdGraph,const TArray<UEdGraphNode * > & NodesToDelete)
```

AST · строки 344–371

```
346 Если (EdGraph && NodesToDelete.Num())
348   Перебор — for (UEdGraphNode* EdNode : NodesToDelete)
350     Вызывает EdNode->Modify()
351     Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
353       Если (const TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = DataflowEdNode->GetDataflowGraph())
355         Вызывает EdGraph->RemoveNode(EdNode)
356         Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
358           Вызывает DataflowGraph->RemoveNode(DataflowNode)
362     Иначе
362       Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(EdNode))
364         Вызывает EdGraph->RemoveNode(CommentNode)
368     Вызывает EdNode->Rename()
```

<a id="sym-130830"></a>

## UE::Dataflow::EditAssetUtils::Private::SerializeNodesToPayload

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 378 · function

```
void UE::Dataflow::EditAssetUtils::Private::SerializeNodesToPayload(const TArray<const UEdGraphNode * > & NodesToCopy,TArray<FDataflowNodeData> & OutNodeData,TArray<FDataflowCommentNodeData> & OutCommentNodeData,TArray<FDataflowConnectionData> & OutConnectionData)
```

AST · строки 378–444

```
384 Объявляет — TSet<FGuid> NodeGuids;
385 Объявляет — TArray<const FDataflowInput*> NodeInputsToSave;
387 Перебор — for (const UEdGraphNode* EdNode : NodesToCopy)
389   Если (const UDataflowEdNode* DataflowEdNode = Cast<const UDataflowEdNode>(EdNode))
391     Если (const TSharedPtr<const FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
393       Вызывает NodeGuids.Add(DataflowNode->GetGuid())
394       Вызывает NodeInputsToSave.Append(DataflowNode->GetInputs())
396       Объявляет — FString ContentString;
397       Объявляет — const TUniquePtr<FDataflowNode> DefaultElement;
398       Вызывает DataflowNode->TypedScriptStruct()->ExportText(ContentString, DataflowNode.Get(), DataflowNode.Get(), UDataflow::GetDataflowAssetFromEdGraph(EdNode->GetGraph()), PPF_Copy, nullptr)
400       Объявляет — FDataflowNodeData NodeData { .Type = DataflowNode->GetType().ToString(), .Name = DataflowNode->GetName().ToString(), .Properties = MoveTemp(ContentString), .Position = { (double)EdNode->NodePosX, (double)EdNode->NodePosY }, };
407       Вызывает OutNodeData.Emplace(NodeData)
410   Иначе
410     Если (const UEdGraphNode_Comment* CommentEdNode = Cast<const UEdGraphNode_Comment>(EdNode))
412       Объявляет — FDataflowCommentNodeData CommentNodeData { .Name = CommentEdNode->NodeComment, .Size = { (double)CommentEdNode->NodeWidth, (double)CommentEdNode->NodeHeight }, .Color = CommentEdNode->CommentColor, .Position = { (double)CommentEdNode->NodePosX, (double)CommentEdNode->NodePosY }, .FontSize = CommentEdNode->FontSize, };
420       Вызывает OutCommentNodeData.Emplace(CommentNodeData)
424 Перебор — for (const FDataflowInput* Input : NodeInputsToSave)
426   Если (!Input)
428     Переходит к следующей итерации — continue;
431   Объявляет — const FDataflowOutput* Output = Input->GetConnection();
432   Если (!Output)
434     Переходит к следующей итерации — continue;
437   Если (NodeGuids.Contains(Output->GetOwningNodeGuid()))
439     Объявляет — FDataflowConnectionData DataflowConnectionData;
440     Вызывает DataflowConnectionData.Set(*Output, *Input)
441     Вызывает OutConnectionData.Emplace(DataflowConnectionData)
```

<a id="sym-130831"></a>

## UE::Dataflow::EditAssetUtils::Private::PastePayloadIntoEdGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 453 · function

```
void UE::Dataflow::EditAssetUtils::Private::PastePayloadIntoEdGraph(UEdGraph & TargetEdGraph,const FVector2D & Location,const TArray<FDataflowNodeData> & NodeData,const TArray<FDataflowCommentNodeData> & CommentNodeData,const TArray<FDataflowConnectionData> & ConnectionData,TArray<UEdGraphNode * > & OutPastedNodes)
```

AST · строки 453–574

```
461 Объявляет — UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(&TargetEdGraph);
462 Если (!DataflowAsset)
464   Завершает вызов без значения
467 Объявляет — TMap<FString, UDataflowEdNode*> OriginalNodeNameToEdNode;
469 Объявляет — FVector2D RefLocation { 0, 0 };
470 Если (NodeData.Num())
472   Записывает в RefLocation.X значение NodeData[0].Position.X
473   Записывает в RefLocation.Y значение NodeData[0].Position.Y
475 Иначе
475   Если (CommentNodeData.Num())
477     Записывает в RefLocation.X значение CommentNodeData[0].Position.X
478     Записывает в RefLocation.Y значение CommentNodeData[0].Position.Y
481 Перебор — for (const FDataflowNodeData& Node : NodeData)
483   Объявляет — const FName NodeType(*Node.Type);
484   Объявляет — const FName NodeName(*Node.Name);
485   Объявляет — const FVector2D NodeLocation(Location + (Node.Position - RefLocation));
487   Если (TSharedPtr<FDataflowNode> DataflowNode = AddDataflowNode(DataflowAsset, NodeName, NodeType))
489     Если (!Node.Properties.IsEmpty())
491       Вызывает DataflowNode->TypedScriptStruct()->ImportText(*Node.Properties, DataflowNode.Get(), DataflowAsset, EPropertyPortFlags::PPF_InstanceSubobjects, nullptr, DataflowNode->TypedScriptStruct()->GetName(), true)
495     Если (FGetDataflowVariableNode* VariableNode = DataflowNode->AsType<FGetDataflowVariableNode>())
497       Вызывает VariableNode->TryAddVariableToDataflowAsset(*DataflowAsset)
501     Объявляет — FArchive Ar;
502     Вызывает Ar.SetIsLoading(true)
503     Вызывает DataflowNode->PostSerialize(Ar)
505     Если (UDataflowEdNode* EdNode = CreateDataflowEdNode(&TargetEdGraph, DataflowNode, NodeLocation, /*FromPin*/nullptr))
507       Вызывает OriginalNodeNameToEdNode.Add(Node.Name, EdNode)
508       Вызывает OutPastedNodes.Add(EdNode)
513 Перебор — for (const FDataflowCommentNodeData& Comment : CommentNodeData)
515   Объявляет — const FVector2D CommentNodeLocation(Location + (Comment.Position - RefLocation));
517   Если (UEdGraphNode_Comment* CommentEdNode = CreateCommentEdNode(&TargetEdGraph, CommentNodeLocation, Comment.Name, Comment.Size, Comment.Color, Comment.FontSize))
519     Вызывает OutPastedNodes.Add(CommentEdNode)
523 Перебор — for (const FDataflowConnectionData& Connection : ConnectionData)
525   Объявляет — FString NodeIn, PropertyIn, TypeIn;
526   Вызывает FDataflowConnectionData::GetNodePropertyAndType(Connection.In, NodeIn, PropertyIn, TypeIn)
528   Объявляет — FString NodeOut, PropertyOut, TypeOut;
529   Вызывает FDataflowConnectionData::GetNodePropertyAndType(Connection.Out, NodeOut, PropertyOut, TypeOut)
531   Если (TypeIn == TypeOut)
533     Объявляет — const UDataflowEdNode* EdNodeIn = OriginalNodeNameToEdNode.FindRef(NodeIn);
534     Объявляет — const UDataflowEdNode* EdNodeOut = OriginalNodeNameToEdNode.FindRef(NodeOut);
536     Объявляет — const FGuid GuidIn = EdNodeIn ? EdNodeIn->DataflowNodeGuid : FGuid();
537     Объявляет — const FGuid GuidOut = EdNodeOut ? EdNodeOut->DataflowNodeGuid : FGuid();
539     Объявляет — const FName InputputName = *PropertyIn;
540     Объявляет — const FName OutputputName = *PropertyOut;
542     Если (TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = DataflowAsset->GetDataflow())
544       Если (TSharedPtr<FDataflowNode> DataflowNodeFrom = DataflowGraph->FindBaseNode(GuidOut))
546         Если (TSharedPtr<FDataflowNode> DataflowNodeTo = DataflowGraph->FindBaseNode(GuidIn))
548           Объявляет — FDataflowInput* InputConnection = DataflowNodeTo->FindInput(InputputName);
549           Объявляет — FDataflowOutput* OutputConnection = DataflowNodeFrom->FindOutput(OutputputName);
552           Вызывает DataflowNodeFrom->TrySetConnectionType(OutputConnection, FName(TypeOut))
553           Вызывает DataflowNodeTo->TrySetConnectionType(InputConnection, FName(TypeIn))
556           Объявляет — UEdGraphPin* OutputPin = FindPin(EdNodeOut, EEdGraphPinDirection::EGPD_Output, OutputputName);
557           Объявляет — UEdGraphPin* InputPin = FindPin(EdNodeIn, EEdGraphPinDirection::EGPD_Input, InputputName);
558           Если (OutputPin && InputPin)
560             Вызывает TargetEdGraph.GetSchema()->TryCreateConnection(OutputPin, InputPin)
564           Вызывает DataflowGraph->Connect(OutputConnection, InputConnection)
569   Иначе
571     Вызывает UE_LOGF(LogChaosDataflow, Error, "Failed to reconnect output [%ls] to input [%ls] - incompatible types", *Connection.Out, *Connection.In)
```

<a id="sym-130832"></a>

## UE::Dataflow::FEditAssetUtils::CreateSubGraphWithGuid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 587 · function

```
UDataflowSubGraph * UE::Dataflow::FEditAssetUtils::CreateSubGraphWithGuid(UDataflow & DataflowAsset,FName UniqueName,const FGuid & Guid,bool bIsForEach)
```

AST · строки 587–611

```
589 Объявляет — UDataflowSubGraph* NewSubGraph = NewObject<UDataflowSubGraph>(&DataflowAsset, UniqueName);
590 Вызывает ensure(NewSubGraph->GetFName().IsEqual(UniqueName))
591 Записывает в NewSubGraph->Schema значение UDataflowSchema::StaticClass()
592 Вызывает NewSubGraph->SetFlags(RF_Transactional)
595 Вызывает NewSubGraph->SetSubGraphGuid(Guid)
597 Вызывает DataflowAsset.AddSubGraph(NewSubGraph)
601 Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, NewSubGraph->GetSubGraphGuid(), UE::Dataflow::ESubGraphChangedReason::Pasted)
605 Если (bIsForEach)
607   Вызывает NewSubGraph->SetForEachSubGraph(true)
610 Возвращает NewSubGraph
```

<a id="sym-130833"></a>

## UE::Dataflow::FEditAssetUtils::IsUniqueDataflowSubObjectName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 613 · function

```
bool UE::Dataflow::FEditAssetUtils::IsUniqueDataflowSubObjectName(UDataflow * DataflowAsset,FName SubObjectName)
```

AST · строки 613–616

```
615 Возвращает ::IsUniqueObjectName(SubObjectName, DataflowAsset)
```

<a id="sym-130834"></a>

## UE::Dataflow::FEditAssetUtils::MakeAssetReferenceFilter

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 618 · function

```
TSharedPtr<IAssetReferenceFilter> UE::Dataflow::FEditAssetUtils::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 618–631

```
620 Если (const UDataflow* Dataflow = UDataflow::GetDataflowAssetFromEdGraph(Graph))
622   Если (GEditor)
624     Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
625     Вызывает AssetReferenceFilterContext.AddReferencingAsset(Dataflow)
626     Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
630 Возвращает {}
```

<a id="sym-130835"></a>

## UE::Dataflow::FEditAssetUtils::AddNewNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 638 · function

```
UDataflowEdNode * UE::Dataflow::FEditAssetUtils::AddNewNode(UEdGraph * EdGraph,const FVector2D & Location,const FName NodeName,const FName NodeTypeName,UEdGraphPin * FromPin)
```

AST · строки 638–666

```
640 Объявляет — using namespace EditAssetUtils::Private;
642 Объявляет — const FText TransactionName{ LOCTEXT("AddNewDataflowNode", "Add New Dataflow Node") };
644 Объявляет — UDataflowEdNode* EdNodeToReturn = nullptr;
646 Если (UDataflow* Dataflow = UDataflow::GetDataflowAssetFromEdGraph(EdGraph))
648   Объявляет — auto AddNewNodeInternal = [&Dataflow, &EdGraph, &Location, &NodeName, &NodeTypeName, &FromPin, &EdNodeToReturn] (UDataflow& DataflowAsset) -> EChangeResult { if (TSharedPtr<FDataflowNode> DataflowNode = AddDataflowNode(Dataflow, NodeName, NodeTypeName)) { if (UDataflowEdNode* EdNode = CreateDataflowEdNode(EdGraph, DataflowNode, Location, FromPin)) { EdNodeToReturn = EdNode; return EChangeResult::Changed; } } return EChangeResult::None; };
663   Вызывает ChangeDataflowAssetWithTransaction(Dataflow, TransactionName, AddNewNodeInternal, NAME_None)
665 Возвращает EdNodeToReturn
```

<a id="sym-130836"></a>

## UE::Dataflow::FEditAssetUtils::AddNewNode::__anon1db454e40102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 651 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::AddNewNode::__anon1db454e40102(UDataflow& DataflowAsset)
```

Лямбда AST · строки 651–661

```
649 Захват лямбды — [&Dataflow, &EdGraph, &Location, &NodeName, &NodeTypeName, &FromPin, &EdNodeToReturn]
652 Если (TSharedPtr<FDataflowNode> DataflowNode = AddDataflowNode(Dataflow, NodeName, NodeTypeName))
654   Если (UDataflowEdNode* EdNode = CreateDataflowEdNode(EdGraph, DataflowNode, Location, FromPin))
656     Записывает в EdNodeToReturn значение EdNode
657     Возвращает EChangeResult::Changed
660 Возвращает EChangeResult::None
```

<a id="sym-130837"></a>

## UE::Dataflow::FEditAssetUtils::AddNewComment

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 669 · function

```
UEdGraphNode * UE::Dataflow::FEditAssetUtils::AddNewComment(UEdGraph * EdGraph,const FVector2D & Location,const FVector2D & Size)
```

AST · строки 669–697

```
671 Объявляет — using namespace EditAssetUtils::Private;
673 Объявляет — const FText TransactionName{ LOCTEXT("AddNewDataflowComment", "Add New Dataflow Comment") };
675 Объявляет — UEdGraphNode* EdNodeToReturn = nullptr;
677 Если (UDataflow* Dataflow = UDataflow::GetDataflowAssetFromEdGraph(EdGraph))
679   Объявляет — auto AddNewCommentInternal = [&Dataflow, &EdGraph, &Location, &Size, &EdNodeToReturn] (UDataflow& DataflowAsset) -> EChangeResult { const FString DefaultText = "Comment"; const FLinearColor DefaultColor = FLinearColor::White; const int32 DefaultFontSize = 18; if (UEdGraphNode* EdNode = CreateCommentEdNode(EdGraph, Location, DefaultText, Size, DefaultColor, DefaultFontSize)) { EdNodeToReturn = EdNode; return EChangeResult::Changed; } return EChangeResult::None; };
694   Вызывает ChangeDataflowAssetWithTransaction(Dataflow, TransactionName, AddNewCommentInternal, NAME_None)
696 Возвращает EdNodeToReturn
```

<a id="sym-130838"></a>

## UE::Dataflow::FEditAssetUtils::AddNewComment::__anon1db454e40202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 682 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::AddNewComment::__anon1db454e40202(UDataflow& DataflowAsset)
```

Лямбда AST · строки 682–692

```
680 Захват лямбды — [&Dataflow, &EdGraph, &Location, &Size, &EdNodeToReturn]
683 Объявляет — const FString DefaultText = "Comment";
684 Объявляет — const FLinearColor DefaultColor = FLinearColor::White;
685 Объявляет — const int32 DefaultFontSize = 18;
686 Если (UEdGraphNode* EdNode = CreateCommentEdNode(EdGraph, Location, DefaultText, Size, DefaultColor, DefaultFontSize))
688   Записывает в EdNodeToReturn значение EdNode
689   Возвращает EChangeResult::Changed
691 Возвращает EChangeResult::None
```

<a id="sym-130839"></a>

## UE::Dataflow::FEditAssetUtils::DeleteNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 700 · function

```
void UE::Dataflow::FEditAssetUtils::DeleteNodes(UEdGraph * EdGraph,const TArray<UEdGraphNode * > & NodesToDelete)
```

AST · строки 700–718

```
702 Объявляет — using namespace EditAssetUtils::Private;
704 Объявляет — const FText TransactionName{ LOCTEXT("DeleteDataflowNodes", "Delete Dataflow Nodes") };
706 Если (UDataflow* Dataflow = UDataflow::GetDataflowAssetFromEdGraph(EdGraph))
708   Объявляет — auto DeleteNodesInternal = [&EdGraph, &NodesToDelete] (UDataflow& DataflowAsset) -> EChangeResult { DeleteNodesNoTransaction(EdGraph, NodesToDelete); return EChangeResult::Changed; };
716   Вызывает ChangeDataflowAssetWithTransaction(Dataflow, TransactionName, DeleteNodesInternal, NAME_None)
```

<a id="sym-130840"></a>

## UE::Dataflow::FEditAssetUtils::DeleteNodes::__anon1db454e40302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 711 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::DeleteNodes::__anon1db454e40302(UDataflow& DataflowAsset)
```

Лямбда AST · строки 711–714

```
709 Захват лямбды — [&EdGraph, &NodesToDelete]
712 Вызывает DeleteNodesNoTransaction(EdGraph, NodesToDelete)
713 Возвращает EChangeResult::Changed
```

<a id="sym-130841"></a>

## UE::Dataflow::FEditAssetUtils::DuplicateNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 721 · function

```
void UE::Dataflow::FEditAssetUtils::DuplicateNodes(UEdGraph * EdGraph,const TArray<UEdGraphNode * > & EdNodesToDuplicate,const FVector2D & Location,TArray<UEdGraphNode * > & OutDuplicatedNodes)
```

AST · строки 721–725

```
723 Объявляет — TMap<FGuid, FGuid> NodeGuidMap;
724 Вызывает DuplicateNodes(EdGraph, EdNodesToDuplicate, EdGraph, Location, OutDuplicatedNodes, NodeGuidMap)
```

<a id="sym-130842"></a>

## UE::Dataflow::FEditAssetUtils::DuplicateNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 727 · function

```
void UE::Dataflow::FEditAssetUtils::DuplicateNodes(UEdGraph * SourceEdGraph,const TArray<UEdGraphNode * > & EdNodesToDuplicate,UEdGraph * TargetEdGraph,const FVector2D & Location,TArray<UEdGraphNode * > & OutDuplicatedNodes,TMap<FGuid,FGuid> & OutNodeGuidMap)
```

AST · строки 727–854

```
729 Объявляет — using namespace EditAssetUtils::Private;
731 Объявляет — UDataflow* SourceDataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(SourceEdGraph);
732 Объявляет — UDataflow* TargetDataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(TargetEdGraph);
733 Если (!SourceDataflowAsset || !TargetDataflowAsset)
736   Завершает вызов без значения
739 Если (EdNodesToDuplicate.Num() == 0)
741   Завершает вызов без значения
744 Объявляет — const FText TransactionName = FText::Format(LOCTEXT("DuplicateDataflowNode", "Duplicate {0} Dataflow Nodes"), FText::AsNumber(EdNodesToDuplicate.Num()));
747 Объявляет — const FVector2D RefLocation { (double)EdNodesToDuplicate[0]->NodePosX, (double)EdNodesToDuplicate[0]->NodePosY };
753 Объявляет — auto DuplicateNodesInternal = [&OutNodeGuidMap, &SourceEdGraph, TargetEdGraph, &Location, &RefLocation, &EdNodesToDuplicate, &OutDuplicatedNodes] (UDataflow& TargetDataflowAsset) -> EChangeResult { TMap<FGuid, UDataflowEdNode*> EdNodeMap; TMap<FGuid, FGuid> NodeGuidMap; // copy the nodes and comments first for (UEdGraphNode* EdNodeToDuplicate : EdNodesToDuplicate) { const FVector2D OriginalNodeLocation { (double)EdNodeToDuplicate->NodePosX, (double)EdNodeToDuplicate->NodePosY }; const FVector2D NodeLocation(Location + (OriginalNodeLocation - RefLocation)); if (UDataflowEdNode* DataflowEdNodeToDuplicate = Cast<UDataflowEdNode>(EdNodeToDuplicate)) { if (const TSharedPtr<FDataflowNode> NodeToDuplicate = DataflowEdNodeToDuplicate->GetDataflowNode()) { const FName NodeName = NodeToDuplicate->GetName(); const FName NodeTypeName = NodeToDuplicate->GetType(); if (TSharedPtr<FDataflowNode> DataflowNode = AddDataflowNode(&TargetDataflowAsset, NodeName, NodeTypeName)) { SDataflowEdNode::CopyDataflowNodeSettings(NodeToDuplicate, DataflowNode); if (UDataflowEdNode* EdNode = CreateDataflowEdNode(TargetEdGraph, DataflowNode, NodeLocation, /*FromPin*/nullptr)) { EdNodeMap.Add(DataflowEdNodeToDuplicate->DataflowNodeGuid, EdNode); NodeGuidMap.Add(DataflowEdNodeToDuplicate->DataflowNodeGuid, EdNode->DataflowNodeGuid); OutDuplicatedNodes.Add(EdNode); } } } } else if (const UEdGraphNode_Comment* CommentEdNodeToDuplicate = Cast<const UEdGraphNode_Comment>(EdNodeToDuplicate)) { const FVector2D CommentSize { (double)CommentEdNodeToDuplicate->NodeWidth, (double)CommentEdNodeToDuplicate->NodeHeight }; if (UEdGraphNode_Comment* CommentEdNode = CreateCommentEdNode(TargetEdGraph, NodeLocation, CommentEdNodeToDuplicate->NodeComment, CommentSize, CommentEdNodeToDuplicate->CommentColor, CommentEdNodeToDuplicate->FontSize)) { OutDuplicatedNodes.Add(CommentEdNode); } } } // Recreate connections between duplicated nodes for (const UEdGraphNode* EdNodeToDuplicate : EdNodesToDuplicate) { if (const UDataflowEdNode* DataflowEdNodeToDuplicate = Cast<const UDataflowEdNode>(EdNodeToDuplicate)) { if (const TSharedPtr<const FDataflowNode> DataflowNode = DataflowEdNodeToDuplicate->GetDataflowNode()) { const FGuid DataflowNodeAGuid = DataflowNode->GetGuid(); for (const FDataflowOutput* Output : DataflowNode->GetOutputs()) { for (const FDataflowInput* Connection : Output->Connections) { const FName OutputputName = Connection->GetConnection()->GetName(); // Check if the node on the end of the connection was duplicated const FGuid DataflowNodeBGuid = Connection->GetOwningNode()->GetGuid(); if (NodeGuidMap.Contains(DataflowNodeBGuid)) { const FName InputputName = Connection->GetName(); if (TSharedPtr<FDataflowNode> DuplicatedDataflowNodeA = TargetDataflowAsset.GetDataflow()->FindBaseNode(NodeGuidMap[DataflowNodeAGuid])) { FDataflowOutput* OutputConnection = DuplicatedDataflowNodeA->FindOutput(OutputputName); if (TSharedPtr<FDataflowNode> DuplicatedDataflowNodeB = TargetDataflowAsset.GetDataflow()->FindBaseNode(NodeGuidMap[DataflowNodeBGuid])) { FDataflowInput* InputConnection = DuplicatedDataflowNodeB->FindInput(InputputName); TargetDataflowAsset.GetDataflow()->Connect(OutputConnection, InputConnection); // Connect the UDataflowEdNode FPins as well if (UEdGraphPin* OutputPin = FindPin(EdNodeMap[DataflowNodeAGuid], EEdGraphPinDirection::EGPD_Output, OutputputName)) { if (UEdGraphPin* InputPin = FindPin(EdNodeMap[DataflowNodeBGuid], EEdGraphPinDirection::EGPD_Input, InputputName)) { OutputPin->MakeLinkTo(InputPin); } } } } } } } } } } OutNodeGuidMap = MoveTemp(NodeGuidMap); return EChangeResult::Changed; };
853 Вызывает ChangeDataflowAssetWithTransaction(TargetDataflowAsset, TransactionName, DuplicateNodesInternal, NAME_None)
```

<a id="sym-130843"></a>

## UE::Dataflow::FEditAssetUtils::DuplicateNodes::__anon1db454e40402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 756 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::DuplicateNodes::__anon1db454e40402(UDataflow& TargetDataflowAsset)
```

Лямбда AST · строки 756–851

```
754 Захват лямбды — [&OutNodeGuidMap, &SourceEdGraph, TargetEdGraph, &Location, &RefLocation, &EdNodesToDuplicate, &OutDuplicatedNodes]
757 Объявляет — TMap<FGuid, UDataflowEdNode*> EdNodeMap;
758 Объявляет — TMap<FGuid, FGuid> NodeGuidMap;
761 Перебор — for (UEdGraphNode* EdNodeToDuplicate : EdNodesToDuplicate)
763   Объявляет — const FVector2D OriginalNodeLocation { (double)EdNodeToDuplicate->NodePosX, (double)EdNodeToDuplicate->NodePosY };
768   Объявляет — const FVector2D NodeLocation(Location + (OriginalNodeLocation - RefLocation));
770   Если (UDataflowEdNode* DataflowEdNodeToDuplicate = Cast<UDataflowEdNode>(EdNodeToDuplicate))
772     Если (const TSharedPtr<FDataflowNode> NodeToDuplicate = DataflowEdNodeToDuplicate->GetDataflowNode())
774       Объявляет — const FName NodeName = NodeToDuplicate->GetName();
775       Объявляет — const FName NodeTypeName = NodeToDuplicate->GetType();
777       Если (TSharedPtr<FDataflowNode> DataflowNode = AddDataflowNode(&TargetDataflowAsset, NodeName, NodeTypeName))
779         Вызывает SDataflowEdNode::CopyDataflowNodeSettings(NodeToDuplicate, DataflowNode)
781         Если (UDataflowEdNode* EdNode = CreateDataflowEdNode(TargetEdGraph, DataflowNode, NodeLocation, /*FromPin*/nullptr))
783           Вызывает EdNodeMap.Add(DataflowEdNodeToDuplicate->DataflowNodeGuid, EdNode)
784           Вызывает NodeGuidMap.Add(DataflowEdNodeToDuplicate->DataflowNodeGuid, EdNode->DataflowNodeGuid)
785           Вызывает OutDuplicatedNodes.Add(EdNode)
790   Иначе
790     Если (const UEdGraphNode_Comment* CommentEdNodeToDuplicate = Cast<const UEdGraphNode_Comment>(EdNodeToDuplicate))
792       Объявляет — const FVector2D CommentSize { (double)CommentEdNodeToDuplicate->NodeWidth, (double)CommentEdNodeToDuplicate->NodeHeight };
797       Если (UEdGraphNode_Comment* CommentEdNode = CreateCommentEdNode(TargetEdGraph, NodeLocation, CommentEdNodeToDuplicate->NodeComment, CommentSize, CommentEdNodeToDuplicate->CommentColor, CommentEdNodeToDuplicate->FontSize))
799         Вызывает OutDuplicatedNodes.Add(CommentEdNode)
805 Перебор — for (const UEdGraphNode* EdNodeToDuplicate : EdNodesToDuplicate)
807   Если (const UDataflowEdNode* DataflowEdNodeToDuplicate = Cast<const UDataflowEdNode>(EdNodeToDuplicate))
809     Если (const TSharedPtr<const FDataflowNode> DataflowNode = DataflowEdNodeToDuplicate->GetDataflowNode())
811       Объявляет — const FGuid DataflowNodeAGuid = DataflowNode->GetGuid();
812       Перебор — for (const FDataflowOutput* Output : DataflowNode->GetOutputs())
814         Перебор — for (const FDataflowInput* Connection : Output->Connections)
816           Объявляет — const FName OutputputName = Connection->GetConnection()->GetName();
819           Объявляет — const FGuid DataflowNodeBGuid = Connection->GetOwningNode()->GetGuid();
821           Если (NodeGuidMap.Contains(DataflowNodeBGuid))
823             Объявляет — const FName InputputName = Connection->GetName();
824             Если (TSharedPtr<FDataflowNode> DuplicatedDataflowNodeA = TargetDataflowAsset.GetDataflow()->FindBaseNode(NodeGuidMap[DataflowNodeAGuid]))
826               Объявляет — FDataflowOutput* OutputConnection = DuplicatedDataflowNodeA->FindOutput(OutputputName);
827               Если (TSharedPtr<FDataflowNode> DuplicatedDataflowNodeB = TargetDataflowAsset.GetDataflow()->FindBaseNode(NodeGuidMap[DataflowNodeBGuid]))
829                 Объявляет — FDataflowInput* InputConnection = DuplicatedDataflowNodeB->FindInput(InputputName);
831                 Вызывает TargetDataflowAsset.GetDataflow()->Connect(OutputConnection, InputConnection)
834                 Если (UEdGraphPin* OutputPin = FindPin(EdNodeMap[DataflowNodeAGuid], EEdGraphPinDirection::EGPD_Output, OutputputName))
836                   Если (UEdGraphPin* InputPin = FindPin(EdNodeMap[DataflowNodeBGuid], EEdGraphPinDirection::EGPD_Input, InputputName))
838                     Вызывает OutputPin->MakeLinkTo(InputPin)
849 Записывает в OutNodeGuidMap значение MoveTemp(NodeGuidMap)
850 Возвращает EChangeResult::Changed
```

<a id="sym-130844"></a>

## UE::Dataflow::FEditAssetUtils::CopyNodesToClipboard

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 857 · function

```
void UE::Dataflow::FEditAssetUtils::CopyNodesToClipboard(const TArray<const UEdGraphNode * > & NodesToCopy,int32 & OutNumCopiedNodes)
```

AST · строки 857–959

```
859 Объявляет — using namespace EditAssetUtils::Private;
861 Объявляет — FDataflowCopyPasteContent CopyPasteContent;
864 Вызывает SerializeNodesToPayload(NodesToCopy, CopyPasteContent.NodeData, CopyPasteContent.CommentNodeData, CopyPasteContent.ConnectionData)
867 Объявляет — const UDataflow* SourceDataflowAsset = nullptr;
868 Перебор — for (const UEdGraphNode* EdNode : NodesToCopy)
870   Если (EdNode)
872     Записывает в SourceDataflowAsset значение UDataflow::GetDataflowAssetFromEdGraph(EdNode->GetGraph())
873     Если (SourceDataflowAsset)
875       Выходит из ближайшего цикла или switch — break;
882 Если (SourceDataflowAsset)
884   Объявляет — auto CollectCallSubGraphGuids = [](const TArray<const UEdGraphNode*>& Nodes, TArray<FGuid>& OutGuids) { for (const UEdGraphNode* EdNode : Nodes) { if (const UDataflowEdNode* DataflowEdNode = Cast<const UDataflowEdNode>(EdNode)) { if (TSharedPtr<const FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode()) { if (const FDataflowCallSubGraphNode* CallNode = DataflowNode->AsType<const FDataflowCallSubGraphNode>()) { if (CallNode->GetSubGraphGuid().IsValid()) { OutGuids.Add(CallNode->GetSubGraphGuid()); } } } } } };
904   Объявляет — TSet<FGuid> VisitedSubGraphGuids;
905   Объявляет — TArray<FGuid> PendingGuids;
906   Вызывает CollectCallSubGraphGuids(NodesToCopy, PendingGuids)
908   Цикл с условием — while (PendingGuids.Num())
910     Объявляет — const FGuid SubGraphGuid = PendingGuids.Pop(EAllowShrinking::No);
911     Объявляет — bool bAlreadyVisited = false;
912     Вызывает VisitedSubGraphGuids.Add(SubGraphGuid, &bAlreadyVisited)
913     Если (bAlreadyVisited)
915       Переходит к следующей итерации — continue;
918     Объявляет — const UDataflowSubGraph* SubGraph = SourceDataflowAsset->FindSubGraphByGuid(SubGraphGuid);
919     Если (!SubGraph)
921       Переходит к следующей итерации — continue;
924     Объявляет — FDataflowSubGraphData SubGraphData;
925     Записывает в SubGraphData.SubGraphGuid значение SubGraph->GetSubGraphGuid()
926     Записывает в SubGraphData.Name значение SubGraph->GetFName().ToString()
927     Записывает в SubGraphData.bIsForEach значение SubGraph->IsForEachSubGraph()
929     Объявляет — TArray<const UEdGraphNode*> SubGraphNodes;
930     Вызывает SubGraphNodes.Reserve(SubGraph->Nodes.Num())
931     Перебор — for (const UEdGraphNode* SubGraphEdNode : SubGraph->Nodes)
933       Вызывает SubGraphNodes.Add(SubGraphEdNode)
936     Вызывает SerializeNodesToPayload(SubGraphNodes, SubGraphData.NodeData, SubGraphData.CommentNodeData, SubGraphData.ConnectionData)
939     Вызывает CollectCallSubGraphGuids(SubGraphNodes, PendingGuids)
941     Вызывает CopyPasteContent.SubGraphData.Emplace(MoveTemp(SubGraphData))
946 Если (CopyPasteContent.NodeData.Num() || CopyPasteContent.CommentNodeData.Num() || CopyPasteContent.ConnectionData.Num() || CopyPasteContent.SubGraphData.Num())
951   Объявляет — FString ClipboardContent;
952   Объявляет — const FDataflowCopyPasteContent DefaultContent;
953   Вызывает FDataflowCopyPasteContent::StaticStruct()->ExportText(ClipboardContent, &CopyPasteContent, &DefaultContent, nullptr, PPF_None, nullptr)
955   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardContent)
958 Записывает в OutNumCopiedNodes значение CopyPasteContent.NodeData.Num() + CopyPasteContent.CommentNodeData.Num()
```

<a id="sym-130845"></a>

## UE::Dataflow::FEditAssetUtils::CopyNodesToClipboard::__anon1db454e40502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 885 · function

```
UE::Dataflow::FEditAssetUtils::CopyNodesToClipboard::__anon1db454e40502(const TArray<const UEdGraphNode*>& Nodes, TArray<FGuid>& OutGuids)
```

Лямбда AST · строки 885–902

```
884 Захват лямбды — []
886 Перебор — for (const UEdGraphNode* EdNode : Nodes)
888   Если (const UDataflowEdNode* DataflowEdNode = Cast<const UDataflowEdNode>(EdNode))
890     Если (TSharedPtr<const FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
892       Если (const FDataflowCallSubGraphNode* CallNode = DataflowNode->AsType<const FDataflowCallSubGraphNode>())
894         Если (CallNode->GetSubGraphGuid().IsValid())
896           Вызывает OutGuids.Add(CallNode->GetSubGraphGuid())
```

<a id="sym-130846"></a>

## UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 962 · function

```
void UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard(UEdGraph * EdGraph,const FVector2D & Location,TArray<UEdGraphNode * > & OutPastedNodes)
```

AST · строки 962–1105

```
964 Объявляет — using namespace EditAssetUtils::Private;
966 Объявляет — UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(EdGraph);
967 Если (!DataflowAsset)
970   Завершает вызов без значения
973 Объявляет — FString ClipboardPayload;
974 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardPayload)
976 Если (ClipboardPayload.IsEmpty())
979   Завершает вызов без значения
982 Объявляет — const FDataflowCopyPasteContent DefaultContent;
983 Объявляет — FDataflowCopyPasteContent CopyPasteContent;
984 Вызывает FDataflowCopyPasteContent::StaticStruct()->ImportText(*ClipboardPayload, &CopyPasteContent, nullptr, EPropertyPortFlags::PPF_None, nullptr, FDataflowCopyPasteContent::StaticStruct()->GetName(), true)
986 Объявляет — const int32 TotalNodesToPaste = CopyPasteContent.NodeData.Num() + CopyPasteContent.CommentNodeData.Num();
987 Объявляет — const FText TransactionName = FText::Format(LOCTEXT("PasteDataflowNodes", "Paste {0} Dataflow Nodes"), FText::AsNumber(TotalNodesToPaste));
989 Объявляет — auto PasteNodesInternal = [&EdGraph, &CopyPasteContent, &Location, &OutPastedNodes](UDataflow& DataflowAsset)->EChangeResult { // 1) Recreate any subgraphs from the payload that the destination doesn't already have
			//    (matched by GUID). Two-pass: create-all-then-fill so nested call-subgraph references
			//    resolve regardless of the array order in the payload.
			//
			//    A newly created subgraph is given a *fresh* GUID rather than the original one. This
			//    intentionally breaks the GUID linkage between source and destination so that later
			//    edits in either asset don't silently appear "the same subgraph" on subsequent copy // passes. Any call nodes pasted in this same operation that referenced the original // GUID are remapped to the fresh GUID at the end (see the remap pass below). // // Same-asset paste (e.g. Ctrl+C / Ctrl+V the call node in the same Dataflow asset) // still short-circuits via FindSubGraphByGuid: the existing subgraph is reused with // no recreation and no remap, matching the original behavior. TArray<UDataflowSubGraph*> NewlyCreatedSubGraphs; NewlyCreatedSubGraphs.Reserve(CopyPasteContent.SubGraphData.Num()); TMap<FGuid, FGuid> SubGraphGuidRemap; // original GUID -> fresh GUID for subgraphs we just created for (int32 SubGraphIndex = 0; SubGraphIndex < CopyPasteContent.SubGraphData.Num(); ++SubGraphIndex) { const FDataflowSubGraphData& SubGraphData = CopyPasteContent.SubGraphData[SubGraphIndex]; if (!SubGraphData.SubGraphGuid.IsValid()) { NewlyCreatedSubGraphs.Add(nullptr); continue; } if (DataflowAsset.FindSubGraphByGuid(SubGraphData.SubGraphGuid)) { // destination already has this subgraph (same GUID) - leave it untouched NewlyCreatedSubGraphs.Add(nullptr); continue; } const FGuid FreshGuid = FGuid::NewGuid(); SubGraphGuidRemap.Add(SubGraphData.SubGraphGuid, FreshGuid); const FName UniqueName = GenerateUniqueObjectName(&DataflowAsset, FName(*SubGraphData.Name)); UDataflowSubGraph* NewSubGraph = CreateSubGraphWithGuid(DataflowAsset, UniqueName, FreshGuid, SubGraphData.bIsForEach); NewlyCreatedSubGraphs.Add(NewSubGraph); } for (int32 SubGraphIndex = 0; SubGraphIndex < CopyPasteContent.SubGraphData.Num(); ++SubGraphIndex) { UDataflowSubGraph* NewSubGraph = NewlyCreatedSubGraphs[SubGraphIndex]; if (!NewSubGraph) { continue; } const FDataflowSubGraphData& SubGraphData = CopyPasteContent.SubGraphData[SubGraphIndex]; // Preserve original positions inside subgraphs by aligning Location with the payload's // first-node position (the helper subtracts RefLocation, so the offset cancels out). FVector2D SubGraphRefLocation { 0, 0 }; if (SubGraphData.NodeData.Num()) { SubGraphRefLocation.X = SubGraphData.NodeData[0].Position.X; SubGraphRefLocation.Y = SubGraphData.NodeData[0].Position.Y; } else if (SubGraphData.CommentNodeData.Num()) { SubGraphRefLocation.X = SubGraphData.CommentNodeData[0].Position.X; SubGraphRefLocation.Y = SubGraphData.CommentNodeData[0].Position.Y; } TArray<UEdGraphNode*> IgnoredPastedNodes; PastePayloadIntoEdGraph(*NewSubGraph, SubGraphRefLocation, SubGraphData.NodeData, SubGraphData.CommentNodeData, SubGraphData.ConnectionData, IgnoredPastedNodes); } // 2) Top-level paste into the user-clicked graph. PastePayloadIntoEdGraph(*EdGraph, Location, CopyPasteContent.NodeData, CopyPasteContent.CommentNodeData, CopyPasteContent.ConnectionData, OutPastedNodes); // 3) Remap call-subgraph references in any pasted node (top-level + inside recreated subgraphs) // so they point at the fresh GUIDs assigned in pass 1. Calling SetSubGraphGuid forces the // call node to re-resolve against the destination asset and re-sync its dynamic pin bag. if (SubGraphGuidRemap.Num() > 0) { auto RemapCallNodes = [&SubGraphGuidRemap](TArrayView<UEdGraphNode* const> Nodes) { for (UEdGraphNode* EdNode : Nodes) { if (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode)) { if (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode()) { if (FDataflowCallSubGraphNode* CallNode = DataflowNode->AsType<FDataflowCallSubGraphNode>()) { if (const FGuid* RemappedGuid = SubGraphGuidRemap.Find(CallNode->GetSubGraphGuid())) { CallNode->SetSubGraphGuid(*RemappedGuid); } } } } } }; RemapCallNodes(OutPastedNodes); for (UDataflowSubGraph* NewSubGraph : NewlyCreatedSubGraphs) { if (NewSubGraph) { RemapCallNodes(NewSubGraph->Nodes); } } } return EChangeResult::Changed; };
1104 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, PasteNodesInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
```

<a id="sym-130847"></a>

## UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard::__anon1db454e40602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 991 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard::__anon1db454e40602(UDataflow& DataflowAsset)
```

Лямбда AST · строки 991–1101

```
990 Захват лямбды — [&EdGraph, &CopyPasteContent, &Location, &OutPastedNodes]
1005 Объявляет — TArray<UDataflowSubGraph*> NewlyCreatedSubGraphs;
1006 Вызывает NewlyCreatedSubGraphs.Reserve(CopyPasteContent.SubGraphData.Num())
1008 Объявляет — TMap<FGuid, FGuid> SubGraphGuidRemap;
1010 Цикл — for (int32 SubGraphIndex = 0; SubGraphIndex < CopyPasteContent.SubGraphData.Num(); ++SubGraphIndex)
1012   Объявляет — const FDataflowSubGraphData& SubGraphData = CopyPasteContent.SubGraphData[SubGraphIndex];
1013   Если (!SubGraphData.SubGraphGuid.IsValid())
1015     Вызывает NewlyCreatedSubGraphs.Add(nullptr)
1016     Переходит к следующей итерации — continue;
1019   Если (DataflowAsset.FindSubGraphByGuid(SubGraphData.SubGraphGuid))
1022     Вызывает NewlyCreatedSubGraphs.Add(nullptr)
1023     Переходит к следующей итерации — continue;
1026   Объявляет — const FGuid FreshGuid = FGuid::NewGuid();
1027   Вызывает SubGraphGuidRemap.Add(SubGraphData.SubGraphGuid, FreshGuid)
1029   Объявляет — const FName UniqueName = GenerateUniqueObjectName(&DataflowAsset, FName(*SubGraphData.Name));
1030   Объявляет — UDataflowSubGraph* NewSubGraph = CreateSubGraphWithGuid(DataflowAsset, UniqueName, FreshGuid, SubGraphData.bIsForEach);
1031   Вызывает NewlyCreatedSubGraphs.Add(NewSubGraph)
1034 Цикл — for (int32 SubGraphIndex = 0; SubGraphIndex < CopyPasteContent.SubGraphData.Num(); ++SubGraphIndex)
1036   Объявляет — UDataflowSubGraph* NewSubGraph = NewlyCreatedSubGraphs[SubGraphIndex];
1037   Если (!NewSubGraph)
1039     Переходит к следующей итерации — continue;
1042   Объявляет — const FDataflowSubGraphData& SubGraphData = CopyPasteContent.SubGraphData[SubGraphIndex];
1046   Объявляет — FVector2D SubGraphRefLocation { 0, 0 };
1047   Если (SubGraphData.NodeData.Num())
1049     Записывает в SubGraphRefLocation.X значение SubGraphData.NodeData[0].Position.X
1050     Записывает в SubGraphRefLocation.Y значение SubGraphData.NodeData[0].Position.Y
1052   Иначе
1052     Если (SubGraphData.CommentNodeData.Num())
1054       Записывает в SubGraphRefLocation.X значение SubGraphData.CommentNodeData[0].Position.X
1055       Записывает в SubGraphRefLocation.Y значение SubGraphData.CommentNodeData[0].Position.Y
1058   Объявляет — TArray<UEdGraphNode*> IgnoredPastedNodes;
1059   Вызывает PastePayloadIntoEdGraph(*NewSubGraph, SubGraphRefLocation, SubGraphData.NodeData, SubGraphData.CommentNodeData, SubGraphData.ConnectionData, IgnoredPastedNodes)
1063 Вызывает PastePayloadIntoEdGraph(*EdGraph, Location, CopyPasteContent.NodeData, CopyPasteContent.CommentNodeData, CopyPasteContent.ConnectionData, OutPastedNodes)
1068 Если (SubGraphGuidRemap.Num() > 0)
1070   Объявляет — auto RemapCallNodes = [&SubGraphGuidRemap](TArrayView<UEdGraphNode* const> Nodes) { for (UEdGraphNode* EdNode : Nodes) { if (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode)) { if (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode()) { if (FDataflowCallSubGraphNode* CallNode = DataflowNode->AsType<FDataflowCallSubGraphNode>()) { if (const FGuid* RemappedGuid = SubGraphGuidRemap.Find(CallNode->GetSubGraphGuid())) { CallNode->SetSubGraphGuid(*RemappedGuid); } } } } } };
1090   Вызывает RemapCallNodes(OutPastedNodes)
1091   Перебор — for (UDataflowSubGraph* NewSubGraph : NewlyCreatedSubGraphs)
1093     Если (NewSubGraph)
1095       Вызывает RemapCallNodes(NewSubGraph->Nodes)
1100 Возвращает EChangeResult::Changed
```

<a id="sym-130848"></a>

## UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard::__anon1db454e40602::__anon1db454e40702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1071 · function

```
UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard::__anon1db454e40602::__anon1db454e40702(TArrayView<UEdGraphNode* const> Nodes)
```

Лямбда AST · строки 1071–1088

```
1070 Захват лямбды — [&SubGraphGuidRemap]
1072 Перебор — for (UEdGraphNode* EdNode : Nodes)
1074   Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
1076     Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
1078       Если (FDataflowCallSubGraphNode* CallNode = DataflowNode->AsType<FDataflowCallSubGraphNode>())
1080         Если (const FGuid* RemappedGuid = SubGraphGuidRemap.Find(CallNode->GetSubGraphGuid()))
1082           Вызывает CallNode->SetSubGraphGuid(*RemappedGuid)
```

<a id="sym-130849"></a>

## UE::Dataflow::FEditAssetUtils::AddNewVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1112 · function

```
FName UE::Dataflow::FEditAssetUtils::AddNewVariable(UDataflow * DataflowAsset,FName BaseName)
```

AST · строки 1112–1132

```
1114 Объявляет — using namespace EditAssetUtils::Private;
1116 Объявляет — const FText TransactionName{ LOCTEXT("AddNewDataflowVariable", "Add New Dataflow Variable") };
1118 Объявляет — FName UniqueVariableName;
1120 Объявляет — auto AddNewVariableInternal = [&BaseName, &UniqueVariableName](UDataflow& DataflowAsset) -> EChangeResult { UniqueVariableName = GenerateUniqueVariableName(DataflowAsset, BaseName); DataflowAsset.Variables.AddProperty(UniqueVariableName, EPropertyBagPropertyType::Int32); FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, UniqueVariableName); return EChangeResult::Changed; };
1129 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, AddNewVariableInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
1131 Возвращает UniqueVariableName
```

<a id="sym-130850"></a>

## UE::Dataflow::FEditAssetUtils::AddNewVariable::__anon1db454e40802

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1122 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::AddNewVariable::__anon1db454e40802(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1122–1127

```
1121 Захват лямбды — [&BaseName, &UniqueVariableName]
1123 Записывает в UniqueVariableName значение GenerateUniqueVariableName(DataflowAsset, BaseName)
1124 Вызывает DataflowAsset.Variables.AddProperty(UniqueVariableName, EPropertyBagPropertyType::Int32)
1125 Вызывает FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, UniqueVariableName)
1126 Возвращает EChangeResult::Changed
```

<a id="sym-130851"></a>

## UE::Dataflow::FEditAssetUtils::AddNewVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1134 · function

```
FName UE::Dataflow::FEditAssetUtils::AddNewVariable(UDataflow * DataflowAsset,FName BaseName,const FPropertyBagPropertyDesc & TemplateDesc)
```

AST · строки 1134–1156

```
1136 Объявляет — using namespace EditAssetUtils::Private;
1138 Объявляет — const FText TransactionName{ LOCTEXT("AddNewDataflowVariable", "Add New Dataflow Variable") };
1140 Объявляет — FName UniqueVariableName;
1142 Объявляет — auto AddNewVariableInternal = [&BaseName, &UniqueVariableName, &TemplateDesc](UDataflow& DataflowAsset) -> EChangeResult { UniqueVariableName = GenerateUniqueVariableName(DataflowAsset, BaseName); FPropertyBagPropertyDesc Desc{ TemplateDesc }; Desc.Name = UniqueVariableName; DataflowAsset.Variables.AddProperties({ Desc }); FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, UniqueVariableName); return EChangeResult::Changed; };
1153 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, AddNewVariableInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
1155 Возвращает UniqueVariableName
```

<a id="sym-130852"></a>

## UE::Dataflow::FEditAssetUtils::AddNewVariable::__anon1db454e40902

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1144 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::AddNewVariable::__anon1db454e40902(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1144–1151

```
1143 Захват лямбды — [&BaseName, &UniqueVariableName, &TemplateDesc]
1145 Записывает в UniqueVariableName значение GenerateUniqueVariableName(DataflowAsset, BaseName)
1146 Объявляет — FPropertyBagPropertyDesc Desc{ TemplateDesc };
1147 Записывает в Desc.Name значение UniqueVariableName
1148 Вызывает DataflowAsset.Variables.AddProperties({ Desc })
1149 Вызывает FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, UniqueVariableName)
1150 Возвращает EChangeResult::Changed
```

<a id="sym-130853"></a>

## UE::Dataflow::FEditAssetUtils::DeleteVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1159 · function

```
void UE::Dataflow::FEditAssetUtils::DeleteVariable(UDataflow * DataflowAsset,FName VariableName)
```

AST · строки 1159–1174

```
1161 Объявляет — using namespace EditAssetUtils::Private;
1163 Объявляет — const FText TransactionName{ LOCTEXT("DeleteDataflowVariable", "Delete Dataflow Variable") };
1165 Объявляет — auto DeleteVariableInternal = [&VariableName](UDataflow& DataflowAsset) -> EChangeResult { DataflowAsset.Variables.RemovePropertyByName(VariableName); FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, VariableName); return EChangeResult::Changed; };
1173 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, DeleteVariableInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
```

<a id="sym-130854"></a>

## UE::Dataflow::FEditAssetUtils::DeleteVariable::__anon1db454e40a02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1167 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::DeleteVariable::__anon1db454e40a02(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1167–1171

```
1166 Захват лямбды — [&VariableName]
1168 Вызывает DataflowAsset.Variables.RemovePropertyByName(VariableName)
1169 Вызывает FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, VariableName)
1170 Возвращает EChangeResult::Changed
```

<a id="sym-130855"></a>

## UE::Dataflow::FEditAssetUtils::RenameVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1177 · function

```
void UE::Dataflow::FEditAssetUtils::RenameVariable(UDataflow * DataflowAsset,FName OldVariableName,FName NewVariableName)
```

AST · строки 1177–1201

```
1179 Объявляет — using namespace EditAssetUtils::Private;
1181 Объявляет — const FText TransactionName{ LOCTEXT("RenameDataflowVariable", "Rename Dataflow Variable") };
1183 Объявляет — auto SetVariableNameInternal = [OldVariableName, NewVariableName](UDataflow& DataflowAsset) -> EChangeResult { auto ChangePropertyNameLambda = [NewVariableName](FPropertyBagPropertyDesc& PropertyDesc) { PropertyDesc.Name = NewVariableName; }; if (ModifyVariable(DataflowAsset, OldVariableName, ChangePropertyNameLambda)) { RenameVariableCallNodes(DataflowAsset, OldVariableName, NewVariableName); return EChangeResult::Changed; } return EChangeResult::None; };
1200 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, SetVariableNameInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
```

<a id="sym-130856"></a>

## UE::Dataflow::FEditAssetUtils::RenameVariable::__anon1db454e40b02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1185 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::RenameVariable::__anon1db454e40b02(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1185–1198

```
1184 Захват лямбды — [OldVariableName, NewVariableName]
1186 Объявляет — auto ChangePropertyNameLambda = [NewVariableName](FPropertyBagPropertyDesc& PropertyDesc) { PropertyDesc.Name = NewVariableName; };
1192 Если (ModifyVariable(DataflowAsset, OldVariableName, ChangePropertyNameLambda))
1194   Вызывает RenameVariableCallNodes(DataflowAsset, OldVariableName, NewVariableName)
1195   Возвращает EChangeResult::Changed
1197 Возвращает EChangeResult::None
```

<a id="sym-130857"></a>

## UE::Dataflow::FEditAssetUtils::RenameVariable::__anon1db454e40b02::__anon1db454e40c02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1188 · function

```
UE::Dataflow::FEditAssetUtils::RenameVariable::__anon1db454e40b02::__anon1db454e40c02(FPropertyBagPropertyDesc& PropertyDesc)
```

Лямбда AST · строки 1188–1190

```
1187 Захват лямбды — [NewVariableName]
1189 Записывает в PropertyDesc.Name значение NewVariableName
```

<a id="sym-130858"></a>

## UE::Dataflow::FEditAssetUtils::DuplicateVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1204 · function

```
FName UE::Dataflow::FEditAssetUtils::DuplicateVariable(UDataflow * DataflowAsset,FName VariableName)
```

AST · строки 1204–1233

```
1206 Объявляет — using namespace EditAssetUtils::Private;
1208 Объявляет — const FText TransactionName = FText::Format(LOCTEXT("DuplicateDataflowVariable", "Duplicate Dataflow Variable: {0}"), FText::FromName(VariableName));
1210 Объявляет — FName NewVariableName;
1212 Объявляет — auto DuplicateVariableInternal = [VariableName, &NewVariableName](UDataflow& DataflowAsset) -> EChangeResult { if (const FPropertyBagPropertyDesc* PropertyDescPtr = DataflowAsset.Variables.FindPropertyDescByName(VariableName)) { NewVariableName = GenerateUniqueVariableName(DataflowAsset, VariableName); // make sure the name is unique and the GUID is invalidated to avoid copying it as is FPropertyBagPropertyDesc NewDesc(*PropertyDescPtr); NewDesc.Name = NewVariableName; NewDesc.ID.Invalidate(); DataflowAsset.Variables.AddProperties(MakeConstArrayView(&NewDesc, 1)); FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, NewVariableName); return EChangeResult::Changed; } return EChangeResult::None; };
1230 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, DuplicateVariableInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
1232 Возвращает NewVariableName
```

<a id="sym-130859"></a>

## UE::Dataflow::FEditAssetUtils::DuplicateVariable::__anon1db454e40d02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1214 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::DuplicateVariable::__anon1db454e40d02(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1214–1228

```
1213 Захват лямбды — [VariableName, &NewVariableName]
1215 Если (const FPropertyBagPropertyDesc* PropertyDescPtr = DataflowAsset.Variables.FindPropertyDescByName(VariableName))
1217   Записывает в NewVariableName значение GenerateUniqueVariableName(DataflowAsset, VariableName)
1220   Объявляет — FPropertyBagPropertyDesc NewDesc(*PropertyDescPtr);
1221   Записывает в NewDesc.Name значение NewVariableName
1222   Вызывает NewDesc.ID.Invalidate()
1223   Вызывает DataflowAsset.Variables.AddProperties(MakeConstArrayView(&NewDesc, 1))
1224   Вызывает FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, NewVariableName)
1225   Возвращает EChangeResult::Changed
1227 Возвращает EChangeResult::None
```

<a id="sym-130860"></a>

## UE::Dataflow::FEditAssetUtils::SetVariableType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1237 · function

```
void UE::Dataflow::FEditAssetUtils::SetVariableType(UDataflow * DataflowAsset,FName VariableName,const FEdGraphPinType & PinType)
```

AST · строки 1237–1257

```
1239 Объявляет — using namespace EditAssetUtils::Private;
1241 Объявляет — const FText TransactionName{ LOCTEXT("ChangeDataflowVariableType", "Change Dataflow Variable Type") };
1243 Объявляет — auto SetVariableTypeInternal = [VariableName, &PinType](UDataflow& DataflowAsset) -> EChangeResult { auto ChangePropertyTypeLambda = [VariableName, &PinType](FPropertyBagPropertyDesc& PropertyDesc) { UE::StructUtils::SetPropertyDescFromPin(PropertyDesc, PinType); }; const bool bModified = ModifyVariable(DataflowAsset, VariableName, ChangePropertyTypeLambda); return (bModified) ? EChangeResult::Changed : EChangeResult::None; };
1256 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, SetVariableTypeInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
```

<a id="sym-130861"></a>

## UE::Dataflow::FEditAssetUtils::SetVariableType::__anon1db454e40e02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1245 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::SetVariableType::__anon1db454e40e02(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1245–1254

```
1244 Захват лямбды — [VariableName, &PinType]
1246 Объявляет — auto ChangePropertyTypeLambda = [VariableName, &PinType](FPropertyBagPropertyDesc& PropertyDesc) { UE::StructUtils::SetPropertyDescFromPin(PropertyDesc, PinType); };
1252 Объявляет — const bool bModified = ModifyVariable(DataflowAsset, VariableName, ChangePropertyTypeLambda);
1253 Возвращает (bModified) ? EChangeResult::Changed : EChangeResult::None
```

<a id="sym-130862"></a>

## UE::Dataflow::FEditAssetUtils::SetVariableType::__anon1db454e40e02::__anon1db454e40f02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1248 · function

```
UE::Dataflow::FEditAssetUtils::SetVariableType::__anon1db454e40e02::__anon1db454e40f02(FPropertyBagPropertyDesc& PropertyDesc)
```

Лямбда AST · строки 1248–1250

```
1247 Захват лямбды — [VariableName, &PinType]
1249 Вызывает UE::StructUtils::SetPropertyDescFromPin(PropertyDesc, PinType)
```

<a id="sym-130863"></a>

## UE::Dataflow::FEditAssetUtils::SetVariableValue

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1260 · function

```
void UE::Dataflow::FEditAssetUtils::SetVariableValue(UDataflow * DataflowAsset,FName VariableName,const FInstancedPropertyBag & SourceBag)
```

AST · строки 1260–1286

```
1262 Объявляет — using namespace EditAssetUtils::Private;
1264 Объявляет — const FText TransactionName{ LOCTEXT("ChangeDataflowVariableValue", "Change Dataflow Variable Value") };
1266 Объявляет — auto SetVariableValueInternal = [VariableName, &SourceBag](UDataflow& DataflowAsset) -> EChangeResult { if (const FPropertyBagPropertyDesc* SourceDesc = SourceBag.FindPropertyDescByName(VariableName)) { if (SourceDesc->CachedProperty) { EPropertyBagResult Result = DataflowAsset.Variables.SetValue(VariableName, SourceDesc->CachedProperty, SourceBag.GetValue().GetMemory()); if (Result == EPropertyBagResult::Success) { FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, VariableName); return EChangeResult::Changed; } } } return EChangeResult::None; };
1285 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, SetVariableValueInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
```

<a id="sym-130864"></a>

## UE::Dataflow::FEditAssetUtils::SetVariableValue::__anon1db454e41002

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1268 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::SetVariableValue::__anon1db454e41002(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1268–1282

```
1267 Захват лямбды — [VariableName, &SourceBag]
1269 Если (const FPropertyBagPropertyDesc* SourceDesc = SourceBag.FindPropertyDescByName(VariableName))
1271   Если (SourceDesc->CachedProperty)
1273     Объявляет — EPropertyBagResult Result = DataflowAsset.Variables.SetValue(VariableName, SourceDesc->CachedProperty, SourceBag.GetValue().GetMemory());
1274     Если (Result == EPropertyBagResult::Success)
1276       Вызывает FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, VariableName)
1277       Возвращает EChangeResult::Changed
1281 Возвращает EChangeResult::None
```

<a id="sym-130865"></a>

## UE::Dataflow::FEditAssetUtils::CopyVariableToClipboard

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1289 · function

```
void UE::Dataflow::FEditAssetUtils::CopyVariableToClipboard(UDataflow * DataflowAsset,FName VariableName)
```

AST · строки 1289–1309

```
1291 Объявляет — using namespace EditAssetUtils::Private;
1293 Если (DataflowAsset)
1296   Если (const FPropertyBagPropertyDesc* PropertyDescPtr = DataflowAsset->Variables.FindPropertyDescByName(VariableName))
1298     Объявляет — FString ClipboardPayload;
1300     Вызывает FPropertyBagPropertyDesc::StaticStruct()->ExportText(ClipboardPayload, PropertyDescPtr, PropertyDescPtr, nullptr, 0, nullptr, false)
1302     Если (!ClipboardPayload.IsEmpty())
1304       Записывает в ClipboardPayload значение DataflowVariableClipboardPrefix + ClipboardPayload
1305       Вызывает FPlatformApplicationMisc::ClipboardCopy(ClipboardPayload.GetCharArray().GetData())
```

<a id="sym-130866"></a>

## UE::Dataflow::FEditAssetUtils::PasteVariableFromClipboard

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1312 · function

```
FName UE::Dataflow::FEditAssetUtils::PasteVariableFromClipboard(UDataflow * DataflowAsset)
```

AST · строки 1312–1353

```
1314 Объявляет — using namespace EditAssetUtils::Private;
1316 Объявляет — FString ClipboardPayload;
1317 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardPayload)
1319 Если (!ensure(ClipboardPayload.StartsWith(DataflowVariableClipboardPrefix, ESearchCase::CaseSensitive)))
1321   Возвращает NAME_None
1324 Объявляет — FStringOutputDevice Errors;
1325 Объявляет — const TCHAR* ImportPayload = ClipboardPayload.GetCharArray().GetData() + FCString::Strlen(DataflowVariableClipboardPrefix);
1327 Объявляет — FPropertyBagPropertyDesc PropertyDesc;
1328 Вызывает FPropertyBagPropertyDesc::StaticStruct()->ImportText(ImportPayload, &PropertyDesc, nullptr, PPF_None, &Errors, FPropertyBagPropertyDesc::StaticStruct()->GetName())
1330 Если (Errors.IsEmpty())
1332   Если (DataflowAsset)
1335     Записывает в PropertyDesc.Name значение GenerateUniqueVariableName(*DataflowAsset, PropertyDesc.Name)
1336     Вызывает PropertyDesc.ID.Invalidate()
1338     Объявляет — const FText TransactionName = FText::Format(LOCTEXT("PasteDataflowVariable", "Paste Dataflow Variable: {0}"), FText::FromName(PropertyDesc.Name));
1340     Объявляет — auto PasteVariableInternal = [&PropertyDesc](UDataflow& DataflowAsset) -> EChangeResult { DataflowAsset.Variables.AddProperties(MakeConstArrayView(&PropertyDesc, 1)); FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, PropertyDesc.Name); return EChangeResult::Changed; };
1348     Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, PasteVariableInternal, GET_MEMBER_NAME_CHECKED(UDataflow, Variables))
1349     Возвращает PropertyDesc.Name
1352 Возвращает NAME_None
```

<a id="sym-130867"></a>

## UE::Dataflow::FEditAssetUtils::PasteVariableFromClipboard::__anon1db454e41102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1342 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::PasteVariableFromClipboard::__anon1db454e41102(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1342–1346

```
1341 Захват лямбды — [&PropertyDesc]
1343 Вызывает DataflowAsset.Variables.AddProperties(MakeConstArrayView(&PropertyDesc, 1))
1344 Вызывает FDataflowAssetDelegates::OnVariablesChanged.Broadcast(&DataflowAsset, PropertyDesc.Name)
1345 Возвращает EChangeResult::Changed
```

<a id="sym-130868"></a>

## UE::Dataflow::FEditAssetUtils::AddNewSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1360 · function

```
FName UE::Dataflow::FEditAssetUtils::AddNewSubGraph(UDataflow * DataflowAsset,FName BaseName)
```

AST · строки 1360–1386

```
1362 Объявляет — using namespace EditAssetUtils::Private;
1364 Объявляет — const FText TransactionName{ LOCTEXT("AddNewDataflowSubGraph", "Add New Dataflow SubGraph") };
1366 Объявляет — FName UniqueSubGraphName;
1368 Объявляет — auto AddNewVariableInternal = [&BaseName, &UniqueSubGraphName](UDataflow& DataflowAsset) -> EChangeResult { UniqueSubGraphName = GenerateUniqueObjectName(&DataflowAsset, BaseName); UDataflowSubGraph* NewSubGraph = NewObject<UDataflowSubGraph>(&DataflowAsset, UniqueSubGraphName); ensure(NewSubGraph->GetFName().IsEqual(UniqueSubGraphName)); NewSubGraph->Schema = UDataflowSchema::StaticClass(); NewSubGraph->SetFlags(RF_Transactional); DataflowAsset.AddSubGraph(NewSubGraph); FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, NewSubGraph->GetSubGraphGuid(), UE::Dataflow::ESubGraphChangedReason::Created); return EChangeResult::Changed; };
1383 Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, AddNewVariableInternal, NAME_None)
1385 Возвращает UniqueSubGraphName
```

<a id="sym-130869"></a>

## UE::Dataflow::FEditAssetUtils::AddNewSubGraph::__anon1db454e41202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1370 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::AddNewSubGraph::__anon1db454e41202(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1370–1381

```
1369 Захват лямбды — [&BaseName, &UniqueSubGraphName]
1371 Записывает в UniqueSubGraphName значение GenerateUniqueObjectName(&DataflowAsset, BaseName)
1372 Объявляет — UDataflowSubGraph* NewSubGraph = NewObject<UDataflowSubGraph>(&DataflowAsset, UniqueSubGraphName);
1373 Вызывает ensure(NewSubGraph->GetFName().IsEqual(UniqueSubGraphName))
1374 Записывает в NewSubGraph->Schema значение UDataflowSchema::StaticClass()
1375 Вызывает NewSubGraph->SetFlags(RF_Transactional)
1377 Вызывает DataflowAsset.AddSubGraph(NewSubGraph)
1379 Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, NewSubGraph->GetSubGraphGuid(), UE::Dataflow::ESubGraphChangedReason::Created)
1380 Возвращает EChangeResult::Changed
```

<a id="sym-130870"></a>

## UE::Dataflow::FEditAssetUtils::RenameSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1388 · function

```
void UE::Dataflow::FEditAssetUtils::RenameSubGraph(UDataflow * DataflowAsset,FName OldSubGraphName,FName NewSubGraphName)
```

AST · строки 1388–1415

```
1390 Объявляет — using namespace EditAssetUtils::Private;
1392 Если (DataflowAsset && IsUniqueDataflowSubObjectName(DataflowAsset, NewSubGraphName))
1394   Если (UDataflowSubGraph* SubGraphToRename = DataflowAsset->FindSubGraphByName(OldSubGraphName))
1396     Объявляет — const FText TransactionName{ LOCTEXT("RenameDataflowSubGraph", "Rename a Dataflow SubGraph") };
1398     Объявляет — auto RenameSubGraphInternal = [&SubGraphToRename, &NewSubGraphName](UDataflow& DataflowAsset) -> EChangeResult { if (SubGraphToRename->Rename(*NewSubGraphName.ToString())) { // rename the call nodes using it RenameSubGraphCallNodes(DataflowAsset, SubGraphToRename->GetSubGraphGuid(), NewSubGraphName); FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, SubGraphToRename->GetSubGraphGuid(), UE::Dataflow::ESubGraphChangedReason::Renamed); return EChangeResult::Changed; } return EChangeResult::Cancel; };
1412     Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, RenameSubGraphInternal, NAME_None)
```

<a id="sym-130871"></a>

## UE::Dataflow::FEditAssetUtils::RenameSubGraph::__anon1db454e41302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1400 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::RenameSubGraph::__anon1db454e41302(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1400–1410

```
1399 Захват лямбды — [&SubGraphToRename, &NewSubGraphName]
1401 Если (SubGraphToRename->Rename(*NewSubGraphName.ToString()))
1404   Вызывает RenameSubGraphCallNodes(DataflowAsset, SubGraphToRename->GetSubGraphGuid(), NewSubGraphName)
1406   Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, SubGraphToRename->GetSubGraphGuid(), UE::Dataflow::ESubGraphChangedReason::Renamed)
1407   Возвращает EChangeResult::Changed
1409 Возвращает EChangeResult::Cancel
```

<a id="sym-130872"></a>

## UE::Dataflow::FEditAssetUtils::DeleteSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1417 · function

```
void UE::Dataflow::FEditAssetUtils::DeleteSubGraph(UDataflow * DataflowAsset,FGuid SubGraphGuid)
```

AST · строки 1417–1446

```
1419 Объявляет — using namespace EditAssetUtils::Private;
1421 Если (DataflowAsset)
1423   Если (UDataflowSubGraph* SubGraphToDelete = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
1425     Объявляет — const FText TransactionName{ LOCTEXT("DeleteDataflowSubGraph", "Delete a Dataflow SubGraph") };
1427     Объявляет — auto DeleteSubGraphInternal = [&SubGraphToDelete, SubGraphGuid](UDataflow& DataflowAsset) -> EChangeResult { FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, SubGraphGuid, UE::Dataflow::ESubGraphChangedReason::Deleting); // make a copy so that we don't mofdy the array while iterating through it const TArray<UEdGraphNode*> NodesToDelete = SubGraphToDelete->Nodes; DeleteNodesNoTransaction(SubGraphToDelete, NodesToDelete); // delete the Subgraph DataflowAsset.RemoveSubGraph(SubGraphToDelete); FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, SubGraphGuid, UE::Dataflow::ESubGraphChangedReason::Deleted); return EChangeResult::Changed; };
1443     Вызывает ChangeDataflowAssetWithTransaction(DataflowAsset, TransactionName, DeleteSubGraphInternal, NAME_None)
```

<a id="sym-130873"></a>

## UE::Dataflow::FEditAssetUtils::DeleteSubGraph::__anon1db454e41402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetEditUtils.cpp, строка 1429 · function

```
EChangeResult UE::Dataflow::FEditAssetUtils::DeleteSubGraph::__anon1db454e41402(UDataflow& DataflowAsset)
```

Лямбда AST · строки 1429–1441

```
1428 Захват лямбды — [&SubGraphToDelete, SubGraphGuid]
1430 Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, SubGraphGuid, UE::Dataflow::ESubGraphChangedReason::Deleting)
1433 Объявляет — const TArray<UEdGraphNode*> NodesToDelete = SubGraphToDelete->Nodes;
1434 Вызывает DeleteNodesNoTransaction(SubGraphToDelete, NodesToDelete)
1437 Вызывает DataflowAsset.RemoveSubGraph(SubGraphToDelete)
1439 Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(&DataflowAsset, SubGraphGuid, UE::Dataflow::ESubGraphChangedReason::Deleted)
1440 Возвращает EChangeResult::Changed
```

<a id="sym-130874"></a>

## UDataflowAssetFactory::UDataflowAssetFactory

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetFactory.cpp, строка 12 · function

```
UDataflowAssetFactory::UDataflowAssetFactory()
```

AST · строки 12–15

```
14 Записывает в SupportedClass значение UDataflow::StaticClass()
```

<a id="sym-130875"></a>

## UDataflowAssetFactory::CanCreateNew

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetFactory.cpp, строка 17 · function

```
bool UDataflowAssetFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-130876"></a>

## UDataflowAssetFactory::FactoryCanImport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetFactory.cpp, строка 22 · function

```
bool UDataflowAssetFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-130877"></a>

## UDataflowAssetFactory::FactoryCreateNew

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetFactory.cpp, строка 27 · function

```
UObject * UDataflowAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 27–31

```
30 Возвращает NewObject<UDataflow>(InParent, InClass, InName, Flags)
```

<a id="sym-130878"></a>

## UDataflowAssetFactory::ShouldShowInNewMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetFactory.cpp, строка 33 · function

```
bool UDataflowAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-130879"></a>

## UDataflowAssetFactory::ConfigureProperties

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetFactory.cpp, строка 38 · function

```
bool UDataflowAssetFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-130880"></a>

## FDataflowAssetViewerSettingsCustomization::FDataflowAssetViewerSettingsCustomization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 32 · function

```
FDataflowAssetViewerSettingsCustomization::FDataflowAssetViewerSettingsCustomization(TSharedPtr<FDataflowPreviewProfileController::IProfileIndexStorage> ProfileIndexStorage)
```

AST · строки 32–35

```
32 Инициализирует — : ProfileIndexStorage(ProfileIndexStorage)
34 Пустое тело функции.
```

<a id="sym-130881"></a>

## FDataflowAssetViewerSettingsCustomization::CustomizeDetails

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 37 · function

```
void FDataflowAssetViewerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 37–125

```
39 Записывает в ViewerSettings значение UAssetViewerSettings::Get()
42 Записывает в FileWatcherWidget значение SNew(SSettingsEditorCheckoutNotice) .ConfigFilePath(this, &FDataflowAssetViewerSettingsCustomization::SharedProfileConfigFilePath) .Visibility(this, &FDataflowAssetViewerSettingsCustomization::ShowFileWatcherWidget)
48 Объявляет — TSharedPtr<IPropertyHandle> ProfileHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAssetViewerSettings, Profiles));
49 Вызывает check(ProfileHandle->IsValidHandle())
50 Вызывает ProfileHandle->MarkHiddenByCustomization()
53 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory("Settings", LOCTEXT("AssetViewerSettingsCategory", "Settings"), ECategoryPriority::Important);
55 Вызывает check(ViewerSettings != nullptr)
56 Записывает в ProfileIndex значение 0
57 Если (ProfileIndexStorage)
59   Записывает в ProfileIndex значение ViewerSettings->Profiles.IsValidIndex(ProfileIndexStorage->RetrieveProfileIndex()) ? ProfileIndexStorage->RetrieveProfileIndex() : 0
63 Объявляет — TSharedPtr<IPropertyHandle> ProfilePropertyHandle = ProfileHandle->GetChildHandle(ProfileIndex);
64 Вызывает checkf(ProfileHandle->IsValidHandle(), TEXT("Invalid indexing into profiles child properties"))
65 Объявляет — uint32 PropertyCount = 0;
66 Вызывает ProfilePropertyHandle->GetNumChildren(PropertyCount)
68 Объявляет — TMap<FName, IDetailGroup*> SubcategoryToGroupMap;
70 Объявляет — FName NamePropertyName = GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, ProfileName);
71 Объявляет — FName SharedProfilePropertyName = GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bSharedProfile);
72 Цикл — for (uint32 PropertyIndex = 0; PropertyIndex < PropertyCount; ++PropertyIndex)
74   Объявляет — TSharedPtr<IPropertyHandle> ProfileProperty = ProfilePropertyHandle->GetChildHandle(PropertyIndex);
76   Если (ProfileProperty->GetProperty()->GetFName() == NamePropertyName)
78     Записывает в NameProperty значение ProfileProperty
79     Операция — CategoryBuilder.AddCustomRow(LOCTEXT("PreviewSceneProfileDetails_ProfileNameLabel", "Profile Name")) .NameContent() [ ProfileProperty->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(250.0f) [ // PropertyHandle->CreatePropertyValueWidget() SAssignNew(NameEditTextBox, SEditableTextBox) .IsEnabled_Lambda([this]() { return !ViewerSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile; }) .Text(this, &FDataflowAssetViewerSettingsCustomization::OnGetProfileName) .OnTextChanged(this, &FDataflowAssetViewerSettingsCustomization::OnProfileNameChanged) .OnTextCommitted(this, &FDataflowAssetViewerSettingsCustomization::OnProfileNameCommitted) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
99   Иначе
99     Если (ProfileProperty->GetProperty()->GetFName() == SharedProfilePropertyName)
101       Объявляет — IDetailPropertyRow& Row = CategoryBuilder.AddProperty(ProfileProperty);
102       Вызывает Row.EditCondition(TAttribute<bool>(this, &FDataflowAssetViewerSettingsCustomization::CanSetSharedProfile), nullptr)
104       Операция — CategoryBuilder.AddCustomRow(LOCTEXT("PreviewSceneProfileName_CheckoutRow", "Checkout Default Config")) .Visibility(TAttribute<EVisibility>(this, &FDataflowAssetViewerSettingsCustomization::ShowFileWatcherWidget)) [ FileWatcherWidget->AsShared() ]
111     Иначе
113       Объявляет — FName DefaultCategoryName = ProfileProperty->GetDefaultCategoryName();
115       Объявляет — IDetailGroup*& Group = SubcategoryToGroupMap.FindOrAdd(DefaultCategoryName);
117       Если (!Group)
119         Записывает в Group значение &CategoryBuilder.AddGroup(DefaultCategoryName, ProfileProperty->GetDefaultCategoryText())
122       Вызывает Group->AddPropertyRow(ProfileProperty.ToSharedRef())
```

<a id="sym-130882"></a>

## FDataflowAssetViewerSettingsCustomization::CustomizeDetails::__anonb171c5a90102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 90 · function

```
FDataflowAssetViewerSettingsCustomization::CustomizeDetails::__anonb171c5a90102()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Возвращает !ViewerSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile
```

<a id="sym-130883"></a>

## FDataflowAssetViewerSettingsCustomization::OnGetProfileName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 127 · function

```
FText FDataflowAssetViewerSettingsCustomization::OnGetProfileName() const
```

Возвращает результат FText::FromString с аргументами ViewerSettings->Profiles[ProfileIndex].ProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает FText::FromString(ViewerSettings->Profiles[ProfileIndex].ProfileName)
```

<a id="sym-130884"></a>

## FDataflowAssetViewerSettingsCustomization::OnProfileNameChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 132 · function

```
void FDataflowAssetViewerSettingsCustomization::OnProfileNameChanged(const FText & InNewText)
```

AST · строки 132–143

```
134 Записывает в bValidProfileName значение IsProfileNameValid(InNewText.ToString())
135 Если (!bValidProfileName)
137   Вызывает NameEditTextBox->SetError(LOCTEXT("PreviewSceneProfileName_NotValid", "This name is already in use"))
139 Иначе
141   Вызывает NameEditTextBox->SetError(FText::GetEmpty())
```

<a id="sym-130885"></a>

## FDataflowAssetViewerSettingsCustomization::OnProfileNameCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 145 · function

```
void FDataflowAssetViewerSettingsCustomization::OnProfileNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 145–159

```
147 Если (bValidProfileName && InTextCommit != ETextCommit::OnCleared)
149   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameProfile", "Rename Profile"));
150   Вызывает ViewerSettings->Modify()
152   Записывает в ViewerSettings->Profiles[ProfileIndex].ProfileName значение InNewText.ToString()
153   Объявляет — FPropertyChangedEvent PropertyEvent(NameProperty->GetProperty());
154   Вызывает ViewerSettings->PostEditChangeProperty(PropertyEvent)
157 Записывает в bValidProfileName значение false
158 Вызывает NameEditTextBox->SetError(FText::GetEmpty())
```

<a id="sym-130886"></a>

## FDataflowAssetViewerSettingsCustomization::IsProfileNameValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 161 · function

```
const bool FDataflowAssetViewerSettingsCustomization::IsProfileNameValid(const FString & NewName)
```

AST · строки 161–172

```
163 Цикл — for (int32 CheckProfileIndex = 0; CheckProfileIndex < ViewerSettings->Profiles.Num(); ++CheckProfileIndex)
165   Если (ProfileIndex != CheckProfileIndex && ViewerSettings->Profiles[CheckProfileIndex].ProfileName == NewName)
167     Возвращает false
171 Возвращает true
```

<a id="sym-130887"></a>

## FDataflowAssetViewerSettingsCustomization::CanSetSharedProfile

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 174 · function

```
bool FDataflowAssetViewerSettingsCustomization::CanSetSharedProfile() const
```

AST · строки 174–179

```
176 Объявляет — const bool bIsEngineDefaultProfile = ViewerSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile;
177 Объявляет — const bool bIsConfigWriteable = !FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*SharedProfileConfigFilePath());
178 Возвращает bIsConfigWriteable && !bIsEngineDefaultProfile
```

<a id="sym-130888"></a>

## FDataflowAssetViewerSettingsCustomization::ShowFileWatcherWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 181 · function

```
EVisibility FDataflowAssetViewerSettingsCustomization::ShowFileWatcherWidget() const
```

AST · строки 181–184

```
183 Возвращает CanSetSharedProfile() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-130889"></a>

## FDataflowAssetViewerSettingsCustomization::SharedProfileConfigFilePath

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.cpp, строка 186 · function

```
FString FDataflowAssetViewerSettingsCustomization::SharedProfileConfigFilePath() const
```

AST · строки 186–194

```
188 Если (ViewerSettings != nullptr)
190   Возвращает ViewerSettings->GetDefaultConfigFilename()
193 Возвращает FString()
```

<a id="sym-130890"></a>

## FDataflowAssetViewerSettingsCustomization::FDataflowAssetViewerSettingsCustomization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 28 · prototype

```
FDataflowAssetViewerSettingsCustomization::FDataflowAssetViewerSettingsCustomization(TSharedPtr<FDataflowPreviewProfileController::IProfileIndexStorage> ProfileIndexStorage)
```

[Разбор связанной реализации](symbols-0131.md#sym-130880)

<a id="sym-130891"></a>

## FDataflowAssetViewerSettingsCustomization::CustomizeDetails

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 31 · prototype

```
void FDataflowAssetViewerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0131.md#sym-130881)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-130892"></a>

## FDataflowAssetViewerSettingsCustomization::OnGetProfileName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 37 · prototype

```
FText FDataflowAssetViewerSettingsCustomization::OnGetProfileName() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130883)

Комментарий исходника

```
Callbacks for customized SEditableTextBox
```

<a id="sym-130893"></a>

## FDataflowAssetViewerSettingsCustomization::OnProfileNameChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 38 · prototype

```
void FDataflowAssetViewerSettingsCustomization::OnProfileNameChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0131.md#sym-130884)

<a id="sym-130894"></a>

## FDataflowAssetViewerSettingsCustomization::OnProfileNameCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 39 · prototype

```
void FDataflowAssetViewerSettingsCustomization::OnProfileNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0131.md#sym-130885)

<a id="sym-130895"></a>

## FDataflowAssetViewerSettingsCustomization::IsProfileNameValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 42 · prototype

```
const bool FDataflowAssetViewerSettingsCustomization::IsProfileNameValid(const FString & NewName)
```

[Разбор связанной реализации](symbols-0131.md#sym-130886)

Комментарий исходника

```
Check whether or not the given profile name is valid by cross-referencing it with existing names
```

<a id="sym-130896"></a>

## FDataflowAssetViewerSettingsCustomization::CanSetSharedProfile

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 43 · prototype

```
bool FDataflowAssetViewerSettingsCustomization::CanSetSharedProfile() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130887)

<a id="sym-130897"></a>

## FDataflowAssetViewerSettingsCustomization::ShowFileWatcherWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 44 · prototype

```
EVisibility FDataflowAssetViewerSettingsCustomization::ShowFileWatcherWidget() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130888)

<a id="sym-130898"></a>

## FDataflowAssetViewerSettingsCustomization::SharedProfileConfigFilePath

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowAssetViewerSettingsCustomization.h, строка 45 · prototype

```
FString FDataflowAssetViewerSettingsCustomization::SharedProfileConfigFilePath() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130889)

<a id="sym-130899"></a>

## FDataflowCollectionSpreadSheet::FDataflowCollectionSpreadSheet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.cpp, строка 15 · function

```
FDataflowCollectionSpreadSheet::FDataflowCollectionSpreadSheet(TObjectPtr<UDataflowBaseContent> InContent)
```

AST · строки 15–19

```
16 Инициализирует — : FDataflowNodeView(InContent)
17 Пустое тело функции.
```

<a id="sym-130900"></a>

## FDataflowCollectionSpreadSheet::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.cpp, строка 21 · function

```
void FDataflowCollectionSpreadSheet::SetSupportedOutputTypes()
```

AST · строки 21–26

```
23 Вызывает GetSupportedOutputTypes().Empty()
25 Вызывает GetSupportedOutputTypes().Add("FManagedArrayCollection")
```

<a id="sym-130901"></a>

## FDataflowCollectionSpreadSheet::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.cpp, строка 28 · function

```
void FDataflowCollectionSpreadSheet::UpdateViewData()
```

AST · строки 28–72

```
30 Объявляет — TWeakObjectPtr<UDataflowEdNode> WeakSelectedNode = GetSelectedNode();
31 Объявляет — TWeakObjectPtr<UDataflowBaseContent> WeakEditorContent = GetEditorContent();
33 Вызывает ExecuteOnGameThread(TEXT("DataflowCollectionSpreadSheetRefresh"), [CollectionSpreadSheet = CollectionSpreadSheet, WeakSelectedNode, WeakEditorContent]() { FString NodeName; if (CollectionSpreadSheet && CollectionSpreadSheet->GetCollectionTable()) { CollectionSpreadSheet->GetCollectionTable()->GetCollectionInfoMap().Empty(); if (TStrongObjectPtr<UDataflowEdNode> SelectedEdNode = WeakSelectedNode.Pin()) { if (SelectedEdNode->IsBound()) { if (TSharedPtr<FDataflowNode> DataflowNode = SelectedEdNode->GetDataflowNode()) { TArray<FDataflowOutput*> Outputs = DataflowNode->GetOutputs(); if (TStrongObjectPtr<UDataflowBaseContent> Content = WeakEditorContent.Pin()) { if (TSharedPtr<UE::Dataflow::FEngineContext> Context = Content->GetDataflowContext()) { for (FDataflowOutput* Output : Outputs) { if (Output->GetType() == TEXT("FManagedArrayCollection")) { const FName Name = Output->GetName(); const FManagedArrayCollection DefaultCollection; const FManagedArrayCollection& Value = Output->ReadValue(*Context, DefaultCollection); TSharedPtr<const FManagedArrayCollection> CopiedCollectionPtr = MakeShared<const FManagedArrayCollection>(Value); CollectionSpreadSheet->GetCollectionTable()->GetCollectionInfoMap().Add(Name.ToString(), { CopiedCollectionPtr }); } } } } NodeName = SelectedEdNode->GetName(); } } } CollectionSpreadSheet->SetData(NodeName); CollectionSpreadSheet->RefreshWidget(); } })
```

<a id="sym-130902"></a>

## FDataflowCollectionSpreadSheet::UpdateViewData::__anon985724910102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.cpp, строка 33 · function

```
FDataflowCollectionSpreadSheet::UpdateViewData::__anon985724910102()
```

Лямбда AST · строки 33–71

```
33 Захват лямбды — [CollectionSpreadSheet = CollectionSpreadSheet, WeakSelectedNode, WeakEditorContent]
35 Объявляет — FString NodeName;
36 Если (CollectionSpreadSheet && CollectionSpreadSheet->GetCollectionTable())
38   Вызывает CollectionSpreadSheet->GetCollectionTable()->GetCollectionInfoMap().Empty()
40   Если (TStrongObjectPtr<UDataflowEdNode> SelectedEdNode = WeakSelectedNode.Pin())
42     Если (SelectedEdNode->IsBound())
44       Если (TSharedPtr<FDataflowNode> DataflowNode = SelectedEdNode->GetDataflowNode())
46         Объявляет — TArray<FDataflowOutput*> Outputs = DataflowNode->GetOutputs();
47         Если (TStrongObjectPtr<UDataflowBaseContent> Content = WeakEditorContent.Pin())
49           Если (TSharedPtr<UE::Dataflow::FEngineContext> Context = Content->GetDataflowContext())
51             Перебор — for (FDataflowOutput* Output : Outputs)
53               Если (Output->GetType() == TEXT("FManagedArrayCollection"))
55                 Объявляет — const FName Name = Output->GetName();
56                 Объявляет — const FManagedArrayCollection DefaultCollection;
57                 Объявляет — const FManagedArrayCollection& Value = Output->ReadValue(*Context, DefaultCollection);
58                 Объявляет — TSharedPtr<const FManagedArrayCollection> CopiedCollectionPtr = MakeShared<const FManagedArrayCollection>(Value);
59                 Вызывает CollectionSpreadSheet->GetCollectionTable()->GetCollectionInfoMap().Add(Name.ToString(), { CopiedCollectionPtr })
64         Записывает в NodeName значение SelectedEdNode->GetName()
68   Вызывает CollectionSpreadSheet->SetData(NodeName)
69   Вызывает CollectionSpreadSheet->RefreshWidget()
```

<a id="sym-130903"></a>

## FDataflowCollectionSpreadSheet::SetCollectionSpreadSheet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.cpp, строка 75 · function

```
void FDataflowCollectionSpreadSheet::SetCollectionSpreadSheet(TSharedPtr<SCollectionSpreadSheetWidget> & InCollectionSpreadSheet)
```

AST · строки 75–86

```
77 Вызывает ensure(!CollectionSpreadSheet)
79 Записывает в CollectionSpreadSheet значение InCollectionSpreadSheet
81 Если (CollectionSpreadSheet)
83   Записывает в OnPinnedDownChangedDelegateHandle значение CollectionSpreadSheet->GetOnPinnedDownChangedDelegate().AddRaw(this, &FDataflowCollectionSpreadSheet::OnPinnedDownChanged)
84   Записывает в OnRefreshLockedChangedDelegateHandle значение CollectionSpreadSheet->GetOnRefreshLockedChangedDelegate().AddRaw(this, &FDataflowCollectionSpreadSheet::OnRefreshLockedChanged)
```

<a id="sym-130904"></a>

## FDataflowCollectionSpreadSheet::~FDataflowCollectionSpreadSheet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.cpp, строка 89 · function

```
FDataflowCollectionSpreadSheet::~FDataflowCollectionSpreadSheet()
```

AST · строки 89–96

```
91 Если (CollectionSpreadSheet)
93   Вызывает CollectionSpreadSheet->GetOnPinnedDownChangedDelegate().Remove(OnPinnedDownChangedDelegateHandle)
94   Вызывает CollectionSpreadSheet->GetOnRefreshLockedChangedDelegate().Remove(OnRefreshLockedChangedDelegateHandle)
```

<a id="sym-130905"></a>

## FDataflowCollectionSpreadSheet::FDataflowCollectionSpreadSheet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.h, строка 21 · prototype

```
FDataflowCollectionSpreadSheet::FDataflowCollectionSpreadSheet(TObjectPtr<UDataflowBaseContent> InContent=nullptr)
```

[Разбор связанной реализации](symbols-0131.md#sym-130899)

<a id="sym-130906"></a>

## FDataflowCollectionSpreadSheet::~FDataflowCollectionSpreadSheet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.h, строка 22 · prototype

```
FDataflowCollectionSpreadSheet::~FDataflowCollectionSpreadSheet()
```

[Разбор связанной реализации](symbols-0131.md#sym-130904)

<a id="sym-130907"></a>

## FDataflowCollectionSpreadSheet::SetSupportedOutputTypes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.h, строка 24 · prototype

```
void FDataflowCollectionSpreadSheet::SetSupportedOutputTypes()
```

[Разбор связанной реализации](symbols-0131.md#sym-130900)

<a id="sym-130908"></a>

## FDataflowCollectionSpreadSheet::UpdateViewData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.h, строка 25 · prototype

```
void FDataflowCollectionSpreadSheet::UpdateViewData()
```

[Разбор связанной реализации](symbols-0131.md#sym-130901)

<a id="sym-130909"></a>

## FDataflowCollectionSpreadSheet::ConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.h, строка 26 · function

```
void FDataflowCollectionSpreadSheet::ConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-130910"></a>

## FDataflowCollectionSpreadSheet::SimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.h, строка 27 · function

```
void FDataflowCollectionSpreadSheet::SimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-130911"></a>

## FDataflowCollectionSpreadSheet::SetCollectionSpreadSheet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheet.h, строка 29 · prototype

```
void FDataflowCollectionSpreadSheet::SetCollectionSpreadSheet(TSharedPtr<SCollectionSpreadSheetWidget> & InCollectionSpreadSheet)
```

[Разбор связанной реализации](symbols-0131.md#sym-130903)

<a id="sym-130912"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 15 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const T & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает Value.ToString()
```

<a id="sym-130913"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 21 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const TArray<T> & Array)
```

AST · строки 21–36

```
23 Объявляет — FString Out;
25 Цикл — for (int32 Idx = 0; Idx < Array.Num(); ++Idx)
27   Обновляет Out операцией += с AttributeValueToString(Array[Idx])
29   Если (Idx != Array.Num() - 1)
31     Обновляет Out операцией += с "; "
35 Возвращает Out
```

<a id="sym-130914"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 39 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName,int32 InIdxColumn)
```

AST · строки 39–53

```
41 Объявляет — const TManagedArray<T>* const Array = InCollection.FindAttributeTyped<T>(InAttributeName, InGroupName);
42 Если (Array == nullptr)
44   Возвращает FString("<Unknown Attribute>")
47 Если (InIdxColumn < 0 || Array->Num() <= InIdxColumn)
49   Возвращает FString("<Index out of bounds>")
52 Возвращает AttributeValueToString((*Array)[InIdxColumn])
```

<a id="sym-130915"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 55 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(float Value)
```

Возвращает результат FString::SanitizeFloat с аргументами Value, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FString::SanitizeFloat(Value, 2)
```

<a id="sym-130916"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 60 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(double Value)
```

Возвращает результат FString::SanitizeFloat с аргументами Value, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FString::SanitizeFloat(Value, 2)
```

<a id="sym-130917"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 65 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(uint8 Value)
```

AST · строки 65–68

```
67 Возвращает FString::FromInt((int32)Value)
```

<a id="sym-130918"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 70 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(int32 Value)
```

Возвращает результат FString::FromInt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FString::FromInt(Value)
```

<a id="sym-130919"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 75 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FString & Value)
```

AST · строки 75–78

```
77 Возвращает Value
```

<a id="sym-130920"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 80 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FName & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Value.ToString()
```

<a id="sym-130921"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 85 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FLinearColor & Value)
```

AST · строки 85–88

```
87 Возвращает FString::Printf(TEXT("(R=%.2f G=%.2f B=%.2f A=%.2f)"), Value.R, Value.G, Value.B, Value.A)
```

<a id="sym-130922"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 90 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FVector & Value)
```

AST · строки 90–93

```
92 Возвращает FString::Printf(TEXT("(X=%2.2f Y=%2.2f Z=%2.2f)"), Value.X, Value.Y, Value.Z)
```

<a id="sym-130923"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 95 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(bool Value)
```

AST · строки 95–98

```
97 Возвращает Value ? FString("true") : FString("false")
```

<a id="sym-130924"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 100 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FConstBitReference & Value)
```

AST · строки 100–103

```
102 Возвращает Value ? FString("true") : FString("false")
```

<a id="sym-130925"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 105 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const TSet<int32> & Value)
```

AST · строки 105–121

```
107 Объявляет — TArray<int32> Array = Value.Array();
108 Объявляет — FString Out;
110 Цикл — for (int32 Idx = 0; Idx < Array.Num(); ++Idx)
112   Обновляет Out операцией += с AttributeValueToString(Array[Idx])
114   Если (Idx != Array.Num() - 1)
116     Обновляет Out операцией += с " "
120 Возвращает Out
```

<a id="sym-130926"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 123 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FTransform3f & Value)
```

AST · строки 123–130

```
125 Объявляет — const FVector3f Translation = Value.GetTranslation();
126 Объявляет — const FVector3f Rotation = Value.GetRotation().Euler();
127 Объявляет — const FVector3f Scale = Value.GetScale3D();
129 Возвращает FString::Printf(TEXT("T:(%s) R:(%s) S:(%s)"), *Translation.ToString(), *Rotation.ToString(), *Scale.ToString())
```

<a id="sym-130927"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 132 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FTransform & Value)
```

AST · строки 132–139

```
134 Объявляет — const FVector Translation = Value.GetTranslation();
135 Объявляет — const FVector Rotation = Value.GetRotation().Euler();
136 Объявляет — const FVector Scale = Value.GetScale3D();
138 Возвращает FString::Printf(TEXT("T:(%s) R:(%s) S:(%s)"), *Translation.ToString(), *Rotation.ToString(), *Scale.ToString())
```

<a id="sym-130928"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 141 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FBox & Value)
```

AST · строки 141–146

```
143 Объявляет — FVector Center, Extents;
144 Вызывает Value.GetCenterAndExtents(Center, Extents)
145 Возвращает FString::Printf(TEXT("Center:(%s) Extents:(%s)"), *Center.ToString(), *Extents.ToString())
```

<a id="sym-130929"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 148 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FVector4f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Value.ToString()
```

<a id="sym-130930"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 153 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FVector3f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает Value.ToString()
```

<a id="sym-130931"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 158 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FVector2f & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Value.ToString()
```

<a id="sym-130932"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 163 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FIntVector & Value)
```

AST · строки 163–166

```
165 Возвращает FString::Printf(TEXT("%d %d %d"), Value.X, Value.Y, Value.Z)
```

<a id="sym-130933"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 168 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FIntVector2 & Value)
```

AST · строки 168–171

```
170 Возвращает FString::Printf(TEXT("%d %d"), Value.X, Value.Y)
```

<a id="sym-130934"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 173 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FIntVector4 & Value)
```

AST · строки 173–176

```
175 Возвращает FString::Printf(TEXT("%d %d %d %d"), Value[0], Value[1], Value[2], Value[3])
```

<a id="sym-130935"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 178 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FGuid & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает Value.ToString()
```

<a id="sym-130936"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 183 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FSoftObjectPath & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает Value.ToString()
```

<a id="sym-130937"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 188 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const TObjectPtr<UObject> & Value)
```

AST · строки 188–192

```
190 Объявляет — static const FString NullObjectStr(TEXT("<Null Object>"));
191 Возвращает Value ? Value.GetName() : NullObjectStr
```

<a id="sym-130938"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 194 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const Chaos::FConvexPtr & Value)
```

AST · строки 194–203

```
196 Если (Value)
198   Объявляет — const int32 NumVertices= Value->NumVertices();
199   Объявляет — const int32 NumPlanes = Value->NumPlanes();
200   Возвращает FString::Printf(TEXT("Vertices:(%d), Planes:(%d)"), NumVertices, NumPlanes)
202 Возвращает FString(TEXT("(null)"))
```

<a id="sym-130939"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 205 · function

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName,int32 InIdxColumn)
```

AST · строки 205–346

```
207 Объявляет — const FManagedArrayCollection::EArrayType ArrayType = InCollection.GetAttributeType(InAttributeName, InGroupName);
209 Объявляет — FString ValueAsString;
211 Выбор ветви — switch (ArrayType)
213   Ветка FManagedArrayCollection::EArrayType::FFloatType
214     Записывает в ValueAsString значение AttributeValueToString<float>(InCollection, InAttributeName, InGroupName, InIdxColumn)
215     Выходит из ближайшего цикла или switch — break;
217   Ветка FManagedArrayCollection::EArrayType::FDoubleType
218     Записывает в ValueAsString значение AttributeValueToString<double>(InCollection, InAttributeName, InGroupName, InIdxColumn)
219     Выходит из ближайшего цикла или switch — break;
221   Ветка FManagedArrayCollection::EArrayType::FUInt8Type
222     Записывает в ValueAsString значение AttributeValueToString<uint8>(InCollection, InAttributeName, InGroupName, InIdxColumn)
223     Выходит из ближайшего цикла или switch — break;
225   Ветка FManagedArrayCollection::EArrayType::FInt32Type
226     Записывает в ValueAsString значение AttributeValueToString<int32>(InCollection, InAttributeName, InGroupName, InIdxColumn)
227     Выходит из ближайшего цикла или switch — break;
229   Ветка FManagedArrayCollection::EArrayType::FBoolType
230     Записывает в ValueAsString значение AttributeValueToString<bool>(InCollection, InAttributeName, InGroupName, InIdxColumn)
231     Выходит из ближайшего цикла или switch — break;
233   Ветка FManagedArrayCollection::EArrayType::FStringType
234     Записывает в ValueAsString значение AttributeValueToString<FString>(InCollection, InAttributeName, InGroupName, InIdxColumn)
235     Выходит из ближайшего цикла или switch — break;
237   Ветка FManagedArrayCollection::EArrayType::FNameType
238     Записывает в ValueAsString значение AttributeValueToString<FName>(InCollection, InAttributeName, InGroupName, InIdxColumn)
239     Выходит из ближайшего цикла или switch — break;
241   Ветка FManagedArrayCollection::EArrayType::FSoftObjectPathType
242     Записывает в ValueAsString значение AttributeValueToString<FSoftObjectPath>(InCollection, InAttributeName, InGroupName, InIdxColumn)
243     Выходит из ближайшего цикла или switch — break;
245   Ветка FManagedArrayCollection::EArrayType::FLinearColorType
246     Записывает в ValueAsString значение AttributeValueToString<FLinearColor>(InCollection, InAttributeName, InGroupName, InIdxColumn)
247     Выходит из ближайшего цикла или switch — break;
249   Ветка FManagedArrayCollection::EArrayType::FVectorType
250     Записывает в ValueAsString значение AttributeValueToString<FVector3f>(InCollection, InAttributeName, InGroupName, InIdxColumn)
251     Выходит из ближайшего цикла или switch — break;
253   Ветка FManagedArrayCollection::EArrayType::FVector2DType
254     Записывает в ValueAsString значение AttributeValueToString<FVector2f>(InCollection, InAttributeName, InGroupName, InIdxColumn)
255     Выходит из ближайшего цикла или switch — break;
257   Ветка FManagedArrayCollection::EArrayType::FVector3dType
258     Записывает в ValueAsString значение AttributeValueToString<FVector2f>(InCollection, InAttributeName, InGroupName, InIdxColumn)
259     Выходит из ближайшего цикла или switch — break;
261   Ветка FManagedArrayCollection::EArrayType::FVector4fType
262     Записывает в ValueAsString значение AttributeValueToString<FVector4f>(InCollection, InAttributeName, InGroupName, InIdxColumn)
263     Выходит из ближайшего цикла или switch — break;
265   Ветка FManagedArrayCollection::EArrayType::FIntVectorType
266     Записывает в ValueAsString значение AttributeValueToString<FIntVector>(InCollection, InAttributeName, InGroupName, InIdxColumn)
267     Выходит из ближайшего цикла или switch — break;
269   Ветка FManagedArrayCollection::EArrayType::FIntVector2Type
270     Записывает в ValueAsString значение AttributeValueToString<FIntVector2>(InCollection, InAttributeName, InGroupName, InIdxColumn)
271     Выходит из ближайшего цикла или switch — break;
273   Ветка FManagedArrayCollection::EArrayType::FFVectorArrayType
274     Записывает в ValueAsString значение AttributeValueToString<TArray<FVector3f>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
275     Выходит из ближайшего цикла или switch — break;
277   Ветка FManagedArrayCollection::EArrayType::FIntVector3ArrayType
278     Записывает в ValueAsString значение AttributeValueToString<TArray<FIntVector3>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
279     Выходит из ближайшего цикла или switch — break;
281   Ветка FManagedArrayCollection::EArrayType::FIntVector2ArrayType
282     Записывает в ValueAsString значение AttributeValueToString<TArray<FIntVector2>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
283     Выходит из ближайшего цикла или switch — break;
285   Ветка FManagedArrayCollection::EArrayType::FVector4fArrayType
286     Записывает в ValueAsString значение AttributeValueToString<TArray<FVector4f>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
287     Выходит из ближайшего цикла или switch — break;
289   Ветка FManagedArrayCollection::EArrayType::FTransformType
290     Записывает в ValueAsString значение AttributeValueToString<FTransform>(InCollection, InAttributeName, InGroupName, InIdxColumn)
291     Выходит из ближайшего цикла или switch — break;
293   Ветка FManagedArrayCollection::EArrayType::FVector2DArrayType
294     Записывает в ValueAsString значение AttributeValueToString<TArray<FVector2f>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
295     Выходит из ближайшего цикла или switch — break;
297   Ветка FManagedArrayCollection::EArrayType::FIntArrayType
298     Записывает в ValueAsString значение AttributeValueToString<TSet<int32>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
299     Выходит из ближайшего цикла или switch — break;
301   Ветка FManagedArrayCollection::EArrayType::FInt32ArrayType
302     Записывает в ValueAsString значение AttributeValueToString<TArray<int32>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
303     Выходит из ближайшего цикла или switch — break;
305   Ветка FManagedArrayCollection::EArrayType::FFloatArrayType
306     Записывает в ValueAsString значение AttributeValueToString<TArray<float>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
307     Выходит из ближайшего цикла или switch — break;
309   Ветка FManagedArrayCollection::EArrayType::FBoxType
310     Записывает в ValueAsString значение AttributeValueToString<FBox>(InCollection, InAttributeName, InGroupName, InIdxColumn)
311     Выходит из ближайшего цикла или switch — break;
313   Ветка FManagedArrayCollection::EArrayType::FTransform3fType
314     Записывает в ValueAsString значение AttributeValueToString<FTransform3f>(InCollection, InAttributeName, InGroupName, InIdxColumn)
315     Выходит из ближайшего цикла или switch — break;
317   Ветка FManagedArrayCollection::EArrayType::FIntVector4Type
318     Записывает в ValueAsString значение AttributeValueToString<FIntVector4>(InCollection, InAttributeName, InGroupName, InIdxColumn)
319     Выходит из ближайшего цикла или switch — break;
321   Ветка FManagedArrayCollection::EArrayType::FGuidType
322     Записывает в ValueAsString значение AttributeValueToString<FGuid>(InCollection, InAttributeName, InGroupName, InIdxColumn)
323     Выходит из ближайшего цикла или switch — break;
325   Ветка FManagedArrayCollection::EArrayType::FFConvexRefCountedPtrType
326     Записывает в ValueAsString значение AttributeValueToString<Chaos::FConvexPtr>(InCollection, InAttributeName, InGroupName, InIdxColumn)
327     Выходит из ближайшего цикла или switch — break;
329   Ветка FManagedArrayCollection::EArrayType::FUObjectArrayType
330     Записывает в ValueAsString значение AttributeValueToString<TObjectPtr<UObject>>(InCollection, InAttributeName, InGroupName, InIdxColumn)
331     Выходит из ближайшего цикла или switch — break;
333   Ветка default
335     Записывает в ValueAsString значение "<Unknown Data Type>"
339 Объявляет — constexpr int32 MaxStringLength = 10000;
340 Если (ValueAsString.Len() > MaxStringLength)
342   Вызывает ValueAsString.LeftInline(MaxStringLength)
343   Обновляет ValueAsString операцией += с "..."
345 Возвращает ValueAsString
```

<a id="sym-130940"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::GetColorPerDepth

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 348 · function

```
FColor UE::Dataflow::CollectionSpreadSheetHelpers::GetColorPerDepth(uint32 Depth)
```

AST · строки 348–354

```
350 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
352 Объявляет — const uint32 ColorPerDepthCount = DataflowSettings->TransformLevelColors.LevelColors.Num();
353 Возвращает DataflowSettings->TransformLevelColors.LevelColors[Depth % ColorPerDepthCount].ToFColor(true)
```

<a id="sym-130941"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::UpdateItemColorFromCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 356 · function

```
FSlateColor UE::Dataflow::CollectionSpreadSheetHelpers::UpdateItemColorFromCollection(const TSharedPtr<const FManagedArrayCollection> InCollection,const FName InGroup,const int32 InItemIndex)
```

AST · строки 356–423

```
358 Объявляет — constexpr FLinearColor InvalidColor(0.1f, 0.1f, 0.1f);
360 Объявляет — int32 BoneIndex = InItemIndex;
361 Если (InGroup == FGeometryCollection::VerticesGroup)
363   Если (InCollection->HasAttribute("BoneMap", FGeometryCollection::VerticesGroup))
365     Объявляет — const TManagedArray<int32>& BoneMap = InCollection->GetAttribute<int32>("BoneMap", FGeometryCollection::VerticesGroup);
366     Записывает в BoneIndex значение BoneMap[InItemIndex]
368   Иначе
370     Возвращает InvalidColor
373 Иначе
373   Если (InGroup == FGeometryCollection::FacesGroup)
375     Если (InCollection->HasAttribute("Indices", FGeometryCollection::FacesGroup) && InCollection->HasAttribute("BoneMap", FGeometryCollection::VerticesGroup))
378       Объявляет — const TManagedArray<FIntVector>& Indices = InCollection->GetAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup);
379       Объявляет — const int32 VertexIndex = Indices[InItemIndex][0];
381       Объявляет — const TManagedArray<int32>& BoneMap = InCollection->GetAttribute<int32>("BoneMap", FGeometryCollection::VerticesGroup);
382       Записывает в BoneIndex значение BoneMap[VertexIndex]
384     Иначе
386       Возвращает InvalidColor
390 Если (InCollection->HasAttribute("Level", FGeometryCollection::TransformGroup))
392   Объявляет — const TManagedArray<int32>& Level = InCollection->GetAttribute<int32>("Level", FGeometryCollection::TransformGroup);
393   Возвращает GetColorPerDepth((uint32)Level[BoneIndex])
395 Иначе
395   Если (InCollection->HasAttribute("SimulationType", FGeometryCollection::TransformGroup))
397     Объявляет — const TManagedArray<int32>& SimulationType = InCollection->GetAttribute<int32>("SimulationType", FGeometryCollection::TransformGroup);
398     Выбор ветви — switch (SimulationType[BoneIndex])
400       Ветка FGeometryCollection::ESimulationTypes::FST_None
401         Возвращает FLinearColor::Green
403       Ветка FGeometryCollection::ESimulationTypes::FST_Rigid
405         Объявляет — bool IsVisible = true;
406         Если (InCollection->HasAttribute("Visible", FGeometryCollection::TransformGroup))
408           Записывает в IsVisible значение InCollection->GetAttribute<bool>("Visible", FGeometryCollection::TransformGroup)[BoneIndex]
411         Возвращает IsVisible ? FSlateColor::UseForeground() : InvalidColor
413       Ветка FGeometryCollection::ESimulationTypes::FST_Clustered
414         Возвращает FColor::Cyan
416       Ветка default
417         Вызывает ensureMsgf(false, TEXT("Invalid Geometry Collection simulation type encountered."))
418         Возвращает InvalidColor
422 Возвращает InvalidColor
```

<a id="sym-130942"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::MakeColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.cpp, строка 425 · function

```
TSharedRef<SWidget> UE::Dataflow::CollectionSpreadSheetHelpers::MakeColumnWidget(const TSharedPtr<const FManagedArrayCollection> InCollection,const FName InGroup,const FName InAttr,const int32 InItemIndex,const FSlateColor InItemColor)
```

AST · строки 425–652

```
431 Объявляет — FName AttrType = UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(InCollection->GetAttributeType(InAttr, InGroup));
433 Если (InAttr == "Index")
435   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(InItemIndex)) .ColorAndOpacity(InItemColor) ]
444 Иначе
444   Если (InAttr == "SimulationType")
446     Объявляет — const TArray<FString> SimTypes = { "None", "Rigid", "Clustered" };
447     Объявляет — FString AttrValueStr = SimTypes[InCollection->GetAttribute<int32>("SimulationType", InGroup)[InItemIndex]];
449     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(AttrValueStr)) .ColorAndOpacity(InItemColor) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ]
460 Если (AttrType == "LinearColor")
462   Объявляет — FLinearColor AttrValue = InCollection->GetAttribute<FLinearColor>(InAttr, InGroup)[InItemIndex];
464   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SColorBlock) .Color(AttrValue) .Size(FVector2D(48, 16)) .CornerRadius(2.f) ]
474 Иначе
474   Если (AttrType == "Vector2D")
476     Объявляет — FVector2f AttrValue = InCollection->GetAttribute<FVector2f>(InAttr, InGroup)[InItemIndex];
478     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(1.f, 0.f)) .MinWidth(60) .MaxWidth(60) [ SNew(STextBlock) .Text(FText::AsNumber(AttrValue.X)) .ColorAndOpacity(InItemColor) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() .Padding(FMargin(1.f, 0.f)) .MinWidth(60) .MaxWidth(60) [ SNew(STextBlock) .Text(FText::AsNumber(AttrValue.Y)) .ColorAndOpacity(InItemColor) .Justification(ETextJustify::Right) ]
501   Иначе
501     Если (AttrType == "Vector")
503       Объявляет — FVector3f AttrValue = InCollection->GetAttribute<FVector3f>(InAttr, InGroup)[InItemIndex];
505       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(1.f, 0.f)) .MinWidth(60) .MaxWidth(60) [ SNew(STextBlock) .Text(FText::AsNumber(AttrValue.X)) .ColorAndOpacity(InItemColor) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() .Padding(FMargin(1.f, 0.f)) .MinWidth(60) .MaxWidth(60) [ SNew(STextBlock) .Text(FText::AsNumber(AttrValue.Y)) .ColorAndOpacity(InItemColor) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() .Padding(FMargin(1.f, 0.f)) .MinWidth(60) .MaxWidth(60) [ SNew(STextBlock) .Text(FText::AsNumber(AttrValue.Z)) .ColorAndOpacity(InItemColor) .Justification(ETextJustify::Right) ]
539     Иначе
539       Если (AttrType == "IntVector")
541         Объявляет — FIntVector AttrValue = InCollection->GetAttribute<FIntVector>(InAttr, InGroup)[InItemIndex];
543         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(1.f, 0.f)) .MinWidth(60) .MaxWidth(60) [ SNew(STextBlock) .Text(FText::AsNumber(AttrValue.X)) .ColorAndOpacity(InItemColor) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() .Padding(FMargin(1.f, 0.f)) .MinWidth(60) .MaxWidth(60) [ SNew(STextBlock) .Text(FText::AsNumber(AttrValue.Y)) .ColorAndOpacity(InItemColor) .Justification(ETextJustify::Right) ] + SHorizontalBox::Slot() .Padding(FMargin(1.f, 0.f)) .MinWidth(60) .MaxWidth(60) [ SNew(STextBlock) .Text(FText::AsNumber(AttrValue.Z)) .ColorAndOpacity(InItemColor) .Justification(ETextJustify::Right) ]
577       Иначе
577         Если (AttrType == "Transform3f")
579           Объявляет — constexpr float TextFieldWidth = 50.f;
580           Объявляет — constexpr int32 FractionalDigits = 2;
582           Операция — struct FTextDisplayInfo { FText Text; ETextJustify::Type Justify; float Width = 0.f; }
589           Объявляет — FTransform3f AttrValue = InCollection->GetAttribute<FTransform3f>(InAttr, InGroup)[InItemIndex];
591           Объявляет — const FVector3f Translation = AttrValue.GetTranslation();
592           Объявляет — const FVector3f Rotation = AttrValue.GetRotation().Euler();
593           Объявляет — const FVector3f Scale = AttrValue.GetScale3D();
595           Объявляет — FNumberFormattingOptions FormattingOptions;
596           Вызывает FormattingOptions.SetMinimumFractionalDigits(FractionalDigits)
597           Вызывает FormattingOptions.SetMaximumFractionalDigits(FractionalDigits)
599           Объявляет — const FTextDisplayInfo TextDisplayArr[] = { { FText::FromString(TEXT("T:[")), ETextJustify::Right, 20 }, { FText::AsNumber(Translation.X, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::AsNumber(Translation.Y, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::AsNumber(Translation.Z, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::FromString(TEXT("]")), ETextJustify::Left, 15 }, { FText::FromString(TEXT("R:[")), ETextJustify::Right, 20 }, { FText::AsNumber(Rotation.X, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::AsNumber(Rotation.Y, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::AsNumber(Rotation.Z, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::FromString(TEXT("]")), ETextJustify::Left, 15 }, { FText::FromString(TEXT("S:[")), ETextJustify::Right, 20 }, { FText::AsNumber(Scale.X, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::AsNumber(Scale.Y, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::AsNumber(Scale.Z, &FormattingOptions), ETextJustify::Right, TextFieldWidth }, { FText::FromString(TEXT("]")), ETextJustify::Left, 5 } };
618           Объявляет — constexpr int32 TextArrSize = sizeof(TextDisplayArr) / sizeof(FTextDisplayInfo);
620           Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
622           Цикл — for (int32 Idx = 0; Idx < TextArrSize; ++Idx)
624             Операция — Box->AddSlot() .Padding(FMargin(1.f, 0.f)) .MinWidth(TextDisplayArr[Idx].Width) .MaxWidth(TextDisplayArr[Idx].Width) [ SNew(STextBlock) .Text(TextDisplayArr[Idx].Text) .ColorAndOpacity(InItemColor) .Justification(TextDisplayArr[Idx].Justify) ]
636           Возвращает Box
638         Иначе
640           Объявляет — FString AttrValueStr = UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(*InCollection.Get(), InAttr, InGroup, InItemIndex);
642           Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(AttrValueStr)) .ColorAndOpacity(InItemColor) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ]
```

<a id="sym-130943"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 41 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(float Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130915)

<a id="sym-130944"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 43 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(double Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130916)

<a id="sym-130945"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 45 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(uint8 Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130917)

<a id="sym-130946"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 47 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(int32 Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130918)

<a id="sym-130947"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 49 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FString & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130919)

<a id="sym-130948"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 51 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FName & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130920)

<a id="sym-130949"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 53 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130921)

<a id="sym-130950"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 55 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FVector & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130922)

<a id="sym-130951"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 57 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(bool Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130923)

<a id="sym-130952"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 59 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FConstBitReference & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130924)

<a id="sym-130953"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 61 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const TSet<int32> & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130925)

<a id="sym-130954"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 63 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FTransform3f & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130926)

<a id="sym-130955"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 65 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FTransform & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130927)

<a id="sym-130956"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 67 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FBox & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130928)

<a id="sym-130957"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 69 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FVector4f & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130929)

<a id="sym-130958"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 71 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FVector3f & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130930)

<a id="sym-130959"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 73 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FVector2f & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130931)

<a id="sym-130960"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 75 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FIntVector & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130932)

<a id="sym-130961"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 77 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FIntVector2 & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130933)

<a id="sym-130962"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 79 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FIntVector4 & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130934)

<a id="sym-130963"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 81 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FGuid & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130935)

<a id="sym-130964"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 83 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130936)

<a id="sym-130965"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 85 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const TObjectPtr<UObject> & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130937)

<a id="sym-130966"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 87 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const Chaos::FConvexPtr & Value)
```

[Разбор связанной реализации](symbols-0131.md#sym-130938)

<a id="sym-130967"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 89 · prototype

```
FString UE::Dataflow::CollectionSpreadSheetHelpers::AttributeValueToString(const FManagedArrayCollection & InCollection,const FName & InAttributeName,const FName & InGroupName,int32 InIdxColumn)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0131.md#sym-130914) · [вариант 2](symbols-0131.md#sym-130939)

<a id="sym-130968"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 91 · function

```
FName UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(FManagedArrayCollection::EArrayType ArrayType)
```

AST · строки 91–101

```
93 Выбор ветви — switch (ArrayType)
95   Операция — #define MANAGED_ARRAY_TYPE(a,A) case EManagedArrayType::F##A##Type:\ return FName(#A);
97   Операция — #include "GeometryCollection/ManagedArrayTypeValues.inl"
98   Операция — #undef MANAGED_ARRAY_TYPE
100 Возвращает FName()
```

<a id="sym-130969"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::GetColorPerDepth

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 103 · prototype

```
FColor UE::Dataflow::CollectionSpreadSheetHelpers::GetColorPerDepth(uint32 Depth)
```

[Разбор связанной реализации](symbols-0131.md#sym-130940)

<a id="sym-130970"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::UpdateItemColorFromCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 105 · prototype

```
FSlateColor UE::Dataflow::CollectionSpreadSheetHelpers::UpdateItemColorFromCollection(const TSharedPtr<const FManagedArrayCollection> InCollection,const FName InGroup,const int32 InItemIndex)
```

[Разбор связанной реализации](symbols-0131.md#sym-130941)

<a id="sym-130971"></a>

## UE::Dataflow::CollectionSpreadSheetHelpers::MakeColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowCollectionSpreadSheetHelpers.h, строка 107 · prototype

```
TSharedRef<SWidget> UE::Dataflow::CollectionSpreadSheetHelpers::MakeColumnWidget(const TSharedPtr<const FManagedArrayCollection> InCollection,const FName InGroup,const FName InAttr,const int32 InItemIndex,const FSlateColor InItemColor)
```

[Разбор связанной реализации](symbols-0131.md#sym-130942)

<a id="sym-130972"></a>

## UE::Dataflow::FDataflowColorRampCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowColorRampCustomization.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FDataflowColorRampCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataflowColorRampCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FDataflowColorRampCustomization)
```

<a id="sym-130973"></a>

## UE::Dataflow::FDataflowColorRampCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowColorRampCustomization.cpp, строка 19 · function

```
void UE::Dataflow::FDataflowColorRampCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST с фрагментами · строки 19–46

```
21 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
45 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-130974"></a>

## UE::Dataflow::FDataflowLinearColorRampCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowColorRampCustomization.cpp, строка 48 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FDataflowLinearColorRampCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataflowLinearColorRampCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MakeShareable(new FDataflowLinearColorRampCustomization)
```

<a id="sym-130975"></a>

## UE::Dataflow::FDataflowLinearColorRampCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowColorRampCustomization.cpp, строка 53 · function

```
void UE::Dataflow::FDataflowLinearColorRampCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST с фрагментами · строки 53–81

```
55 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
80 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-130976"></a>

## UE::Conversion::DataflowComponentToDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 25 · function

```
void UE::Conversion::DataflowComponentToDynamicMesh(const UDataflowComponent * DataflowComponent,FDynamicMesh3 & DynamicMesh)
```

AST · строки 25–51

```
27 Объявляет — const FManagedArrayCollection& RenderingCollection = DataflowComponent->GetRenderingCollection();
28 Объявляет — const GeometryCollection::Facades::FRenderingFacade Facade(RenderingCollection);
30 Если (Facade.CanRenderSurface())
32   Объявляет — const int32 NumTriangles = Facade.NumTriangles();
33   Объявляет — const int32 NumVertices = Facade.NumVertices();
35   Объявляет — const TManagedArray<FIntVector>& Indices = Facade.GetIndices();
36   Объявляет — const TManagedArray<FVector3f>& Positions = Facade.GetVertices();
37   Объявляет — const TManagedArray<FVector3f>& Normals = Facade.GetNormals();
38   Объявляет — const TManagedArray<FLinearColor>& Colors = Facade.GetVertexColor();
40   Вызывает DynamicMesh.Clear()
41   Цикл — for(int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
43     Вызывает DynamicMesh.AppendVertex(FVertexInfo(FVector3d(Positions[VertexIndex]), Normals[VertexIndex], FVector3f(Colors[VertexIndex].R, Colors[VertexIndex].G, Colors[VertexIndex].B)))
46   Цикл — for(int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
48     Вызывает DynamicMesh.AppendTriangle(FIndex3i(Indices[TriangleIndex].X, Indices[TriangleIndex].Y, Indices[TriangleIndex].Z))
```

<a id="sym-130977"></a>

## UE::Conversion::DynamicMeshToDataflowComponent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 54 · function

```
void UE::Conversion::DynamicMeshToDataflowComponent(const FDynamicMesh3 & DynamicMesh,UDataflowComponent * DataflowComponent)
```

AST · строки 54–79

```
56 Объявляет — FManagedArrayCollection& RenderingCollection = DataflowComponent->ModifyRenderingCollection();
57 Объявляет — GeometryCollection::Facades::FRenderingFacade Facade(RenderingCollection);
59 Если (Facade.CanRenderSurface())
61   Объявляет — const int32 NumTriangles = Facade.NumTriangles();
62   Объявляет — const int32 NumVertices = Facade.NumVertices();
65   Если ((NumTriangles == DynamicMesh.TriangleCount()) && (NumVertices == DynamicMesh.VertexCount()))
67     Объявляет — TManagedArray<FVector3f>& Positions = Facade.ModifyVertices();
68     Объявляет — TManagedArray<FVector3f>& Normals = Facade.ModifyNormals();
69     Объявляет — TManagedArray<FLinearColor>& Colors = Facade.ModifyVertexColor();
71     Цикл — for(int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
73       Записывает в Positions[VertexIndex] значение FVector3f(DynamicMesh.GetVertex(VertexIndex))
74       Записывает в Normals[VertexIndex] значение DynamicMesh.GetVertexNormal(VertexIndex)
75       Записывает в Colors[VertexIndex] значение DynamicMesh.GetVertexColor(VertexIndex)
```

<a id="sym-130978"></a>

## UDataflowComponentReadOnlyToolTarget::IsValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 87 · function

```
bool UDataflowComponentReadOnlyToolTarget::IsValid() const
```

AST · строки 87–101

```
89 Если (!UPrimitiveComponentToolTarget::IsValid())
91   Возвращает false
93 Объявляет — UDataflowComponent* DataflowComponent = Cast<UDataflowComponent>(Component);
94 Если (DataflowComponent == nullptr)
96   Возвращает false
98 Объявляет — const UDataflow* Dataflow = DataflowComponent->GetDataflow();
100 Возвращает Dataflow != nullptr
```

<a id="sym-130979"></a>

## UDataflowComponentReadOnlyToolTarget::GetNumMaterials

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 103 · function

```
int32 UDataflowComponentReadOnlyToolTarget::GetNumMaterials() const
```

AST · строки 103–106

```
105 Возвращает ensure(IsValid()) ? Component->GetNumMaterials() : 0
```

<a id="sym-130980"></a>

## UDataflowComponentReadOnlyToolTarget::GetMaterial

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 108 · function

```
UMaterialInterface * UDataflowComponentReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 108–111

```
110 Возвращает ensure(IsValid()) ? Component->GetMaterial(MaterialIndex) : nullptr
```

<a id="sym-130981"></a>

## UDataflowComponentReadOnlyToolTarget::GetMaterialSet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 113 · function

```
void UDataflowComponentReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

AST · строки 113–123

```
115 Если (!ensure(IsValid()))
115   Завершает вызов без значения
117 Объявляет — const int32 NumMaterials = Component->GetNumMaterials();
118 Вызывает MaterialSetOut.Materials.SetNum(NumMaterials)
119 Цикл — for (int32 k = 0; k < NumMaterials; ++k)
121   Записывает в MaterialSetOut.Materials[k] значение Component->GetMaterial(k)
```

<a id="sym-130982"></a>

## UDataflowComponentReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 125 · function

```
bool UDataflowComponentReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

AST · строки 125–148

```
128 Объявляет — TArray<UMaterialInterface*> FilteredMaterials = MaterialSet.Materials;
129 Цикл — for (int32 k = 0; k < FilteredMaterials.Num(); ++k)
131   Объявляет — FString AssetPath = FilteredMaterials[k]->GetPathName();
132   Если (AssetPath.StartsWith(TEXT("/MeshModelingToolsetExp/")))
134     Записывает в FilteredMaterials[k] значение UMaterial::GetDefaultMaterial(MD_Surface)
138 Объявляет — UDataflowComponent* DynamicMeshComponent = Cast<UDataflowComponent>(Component);
139 Объявляет — const int32 NumMaterialsGiven = FilteredMaterials.Num();
141 Вызывает DynamicMeshComponent->Modify()
142 Цикл — for (int32 k = 0; k < NumMaterialsGiven; ++k)
144   Вызывает DynamicMeshComponent->SetMaterial(k, FilteredMaterials[k])
147 Возвращает true
```

<a id="sym-130983"></a>

## UDataflowComponentReadOnlyToolTarget::GetMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 150 · function

```
const FMeshDescription * UDataflowComponentReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams)
```

AST · строки 150–164

```
152 Если (ensure(IsValid()) && !DataflowMeshDescription.IsValid())
154   Записывает в DataflowMeshDescription значение MakeUnique<FMeshDescription>()
155   Объявляет — FStaticMeshAttributes Attributes(*DataflowMeshDescription);
156   Вызывает Attributes.Register()
158   Объявляет — const FDynamicMesh3 DynamicMesh = GetDynamicMesh();
160   Объявляет — FDynamicMeshToMeshDescription Converter;
161   Вызывает Converter.Convert(&DynamicMesh, *DataflowMeshDescription, true)
163 Возвращает DataflowMeshDescription.Get()
```

<a id="sym-130984"></a>

## UDataflowComponentReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 166 · function

```
FMeshDescription UDataflowComponentReadOnlyToolTarget::GetEmptyMeshDescription()
```

AST · строки 166–173

```
168 Объявляет — FMeshDescription EmptyMeshDescription;
169 Объявляет — FStaticMeshAttributes MeshAttributes(EmptyMeshDescription);
170 Вызывает MeshAttributes.Register()
172 Возвращает EmptyMeshDescription
```

<a id="sym-130985"></a>

## UDataflowComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 175 · function

```
FDynamicMesh3 UDataflowComponentReadOnlyToolTarget::GetDynamicMesh()
```

AST · строки 175–183

```
177 Объявляет — FDynamicMesh3 DynamicMesh;
178 Если ( const UDataflowComponent* DataflowComponent = Cast<UDataflowComponent>(Component))
180   Вызывает UE::Conversion::DataflowComponentToDynamicMesh(DataflowComponent, DynamicMesh)
182 Возвращает DynamicMesh
```

<a id="sym-130986"></a>

## UDataflowComponentToolTarget::CommitMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 190 · function

```
void UDataflowComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitMeshParams)
```

AST · строки 190–212

```
192 Если (ensure(IsValid()) == false)
192   Завершает вызов без значения
195 Если (!DataflowMeshDescription.IsValid())
197   Записывает в DataflowMeshDescription значение MakeUnique<FMeshDescription>()
198   Объявляет — FStaticMeshAttributes Attributes(*DataflowMeshDescription);
199   Вызывает Attributes.Register()
201 Объявляет — FCommitterParams CommitParams;
202 Записывает в CommitParams.MeshDescriptionOut значение DataflowMeshDescription.Get()
203 Вызывает Committer(CommitParams)
207 Объявляет — FDynamicMesh3 DynamicMesh;
208 Объявляет — FMeshDescriptionToDynamicMesh Converter;
209 Вызывает Converter.Convert(DataflowMeshDescription.Get(), DynamicMesh)
211 Вызывает CommitDynamicMesh(DynamicMesh)
```

<a id="sym-130987"></a>

## UDataflowComponentToolTarget::CommitDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 214 · function

```
void UDataflowComponentToolTarget::CommitDynamicMesh(const FDynamicMesh3 & DynamicMesh,const FDynamicMeshCommitInfo & CommitInfo)
```

AST · строки 214–220

```
216 Если (UDataflowComponent* DataflowComponent = Cast<UDataflowComponent>(Component))
218   Вызывает UE::Conversion::DynamicMeshToDataflowComponent(DynamicMesh, DataflowComponent)
```

<a id="sym-130988"></a>

## UDataflowComponentReadOnlyToolTargetFactory::CanBuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 224 · function

```
bool UDataflowComponentReadOnlyToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 224–237

```
233 Возвращает Cast<UDataflowComponent>(SourceObject) && Cast<UDataflowComponent>(SourceObject)->GetDataflow() && ExactCast<UDataflow>(Cast<UDataflowComponent>(SourceObject)->GetDataflow()) && !ExactCast<UDataflow>(Cast<UDataflowComponent>(SourceObject)->GetDataflow())->GetOutermost()->bIsCookedForEditor && Requirements.AreSatisfiedBy(UDataflowComponentReadOnlyToolTarget::StaticClass())
```

<a id="sym-130989"></a>

## UDataflowComponentReadOnlyToolTargetFactory::BuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 239 · function

```
UToolTarget * UDataflowComponentReadOnlyToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 239–246

```
241 Объявляет — UDataflowComponentReadOnlyToolTarget* Target = NewObject<UDataflowComponentReadOnlyToolTarget>();
242 Вызывает Target->InitializeComponent(Cast<UDataflowComponent>(SourceObject))
243 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target))
245 Возвращает Target
```

<a id="sym-130990"></a>

## UDataflowComponentToolTargetFactory::CanBuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 248 · function

```
bool UDataflowComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 248–261

```
257 Возвращает Cast<UDataflowComponent>(SourceObject) && Cast<UDataflowComponent>(SourceObject)->GetDataflow() && ExactCast<UDataflow>(Cast<UDataflowComponent>(SourceObject)->GetDataflow()) && !ExactCast<UDataflow>(Cast<UDataflowComponent>(SourceObject)->GetDataflow())->GetOutermost()->bIsCookedForEditor && Requirements.AreSatisfiedBy(UDataflowComponentToolTarget::StaticClass())
```

<a id="sym-130991"></a>

## UDataflowComponentToolTargetFactory::BuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.cpp, строка 263 · function

```
UToolTarget * UDataflowComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 263–270

```
265 Объявляет — UDataflowComponentToolTarget* Target = NewObject<UDataflowComponentToolTarget>();
266 Вызывает Target->InitializeComponent(Cast<UDataflowComponent>(SourceObject))
267 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target))
269 Возвращает Target
```

<a id="sym-130992"></a>

## UDataflowComponentReadOnlyToolTarget::IsValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 34 · prototype

```
UE_API bool UDataflowComponentReadOnlyToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130978)

Комментарий исходника

```
UToolTarget implementation
```

<a id="sym-130993"></a>

## UDataflowComponentReadOnlyToolTarget::GetMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 37 · prototype

```
UE_API const FMeshDescription * UDataflowComponentReadOnlyToolTarget::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0131.md#sym-130983)

Комментарий исходника

```
IMeshDescriptionProvider implementation
```

<a id="sym-130994"></a>

## UDataflowComponentReadOnlyToolTarget::GetEmptyMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 38 · prototype

```
UE_API FMeshDescription UDataflowComponentReadOnlyToolTarget::GetEmptyMeshDescription()
```

[Разбор связанной реализации](symbols-0131.md#sym-130984)

<a id="sym-130995"></a>

## UDataflowComponentReadOnlyToolTarget::GetNumMaterials

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 41 · prototype

```
UE_API int32 UDataflowComponentReadOnlyToolTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130979)

Комментарий исходника

```
IMaterialProvider implementation
```

<a id="sym-130996"></a>

## UDataflowComponentReadOnlyToolTarget::GetMaterial

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 42 · prototype

```
UE_API UMaterialInterface * UDataflowComponentReadOnlyToolTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130980)

<a id="sym-130997"></a>

## UDataflowComponentReadOnlyToolTarget::GetMaterialSet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 43 · prototype

```
UE_API void UDataflowComponentReadOnlyToolTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130981)

<a id="sym-130998"></a>

## UDataflowComponentReadOnlyToolTarget::CommitMaterialSetUpdate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 44 · prototype

```
UE_API bool UDataflowComponentReadOnlyToolTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-0131.md#sym-130982)

<a id="sym-130999"></a>

## UDataflowComponentReadOnlyToolTarget::GetDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 47 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UDataflowComponentReadOnlyToolTarget::GetDynamicMesh()
```

[Разбор связанной реализации](symbols-0131.md#sym-130985)

Комментарий исходника

```
IDynamicMeshProvider
```

<a id="sym-131000"></a>

## UDataflowComponentToolTarget::CommitMeshDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 72 · prototype

```
UE_API void UDataflowComponentToolTarget::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0131.md#sym-130986)

Комментарий исходника

```
IMeshDescriptionCommitter implementation
```

