# Записи 1389001–1390000

[По модулям](README.md) · [Предыдущий том](symbols-1389.md) · [Следующий том](symbols-1391.md)

<a id="sym-1389001"></a>

## FAnimInstanceLocatorFragment::FAnimInstanceLocatorFragment

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 27 · function

```
FAnimInstanceLocatorFragment::FAnimInstanceLocatorFragment()
```

AST · строки 27–30

```
28 Инициализирует — : Type(EAnimInstanceLocatorFragmentType::AnimInstance)
29 Пустое тело функции.
```

<a id="sym-1389002"></a>

## FAnimInstanceLocatorFragment::FAnimInstanceLocatorFragment

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 32 · function

```
FAnimInstanceLocatorFragment::FAnimInstanceLocatorFragment(EAnimInstanceLocatorFragmentType InType)
```

AST · строки 32–35

```
33 Инициализирует — : Type(InType)
34 Пустое тело функции.
```

<a id="sym-1389003"></a>

## GetTypeHash

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 39 · function

```
uint32 GetTypeHash(const FAnimInstanceLocatorFragment & A)
```

Возвращает результат GetTypeHash с аргументами A.Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает GetTypeHash(A.Type)
```

<a id="sym-1389004"></a>

## operator ==

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 44 · function

```
bool operator ==(const FAnimInstanceLocatorFragment & A,const FAnimInstanceLocatorFragment & B)
```

Результат определяет оператор == для левого операнда A.Type и правого операнда B.Type.

AST · строки 44–47

```
46 Возвращает A.Type == B.Type
```

<a id="sym-1389005"></a>

## FAnimInstanceLocatorFragment::Resolve

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 49 · prototype

```
UE::UniversalObjectLocator::FResolveResult FAnimInstanceLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358393)

<a id="sym-1389006"></a>

## FAnimInstanceLocatorFragment::Initialize

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 50 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FAnimInstanceLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358394)

<a id="sym-1389007"></a>

## FAnimInstanceLocatorFragment::ToString

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 52 · prototype

```
void FAnimInstanceLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358395)

<a id="sym-1389008"></a>

## FAnimInstanceLocatorFragment::TryParseString

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 53 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FAnimInstanceLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358396)

<a id="sym-1389009"></a>

## FAnimInstanceLocatorFragment::ComputePriority

Source/Runtime/Engine/Public/UniversalObjectLocators/AnimInstanceLocatorFragment.h, строка 55 · prototype

```
uint32 FAnimInstanceLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358392)

<a id="sym-1389010"></a>

## FAssetLocatorFragment::FAssetLocatorFragment

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 19 · prototype

```
FAssetLocatorFragment::FAssetLocatorFragment()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389011"></a>

## FAssetLocatorFragment::FAssetLocatorFragment

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 21 · prototype

```
FAssetLocatorFragment::FAssetLocatorFragment(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358397)

<a id="sym-1389012"></a>

## FAssetLocatorFragment::FAssetLocatorFragment

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 23 · prototype

```
FAssetLocatorFragment::FAssetLocatorFragment(const FTopLevelAssetPath & InPath)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358398)

<a id="sym-1389013"></a>

## GetTypeHash

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 28 · function

```
uint32 GetTypeHash(const FAssetLocatorFragment & A)
```

Возвращает результат GetTypeHash с аргументами A.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetTypeHash(A.Path)
```

<a id="sym-1389014"></a>

## operator ==

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 33 · function

```
bool operator ==(const FAssetLocatorFragment & A,const FAssetLocatorFragment & B)
```

Результат определяет оператор == для левого операнда A.Path и правого операнда B.Path.

AST · строки 33–36

```
35 Возвращает A.Path == B.Path
```

<a id="sym-1389015"></a>

## FAssetLocatorFragment::Resolve

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 40 · prototype

```
UE::UniversalObjectLocator::FResolveResult FAssetLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358399)

<a id="sym-1389016"></a>

## FAssetLocatorFragment::Initialize

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 41 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FAssetLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358400)

<a id="sym-1389017"></a>

## FAssetLocatorFragment::ToString

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 43 · prototype

```
void FAssetLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358401)

<a id="sym-1389018"></a>

## FAssetLocatorFragment::TryParseString

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 44 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FAssetLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358402)

<a id="sym-1389019"></a>

## FAssetLocatorFragment::ComputePriority

Source/Runtime/Engine/Public/UniversalObjectLocators/AssetLocatorFragment.h, строка 46 · prototype

```
uint32 FAssetLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358403)

<a id="sym-1389020"></a>

## UUniversalObjectLocatorScriptingExtensions::MakeUniversalObjectLocator

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorScriptingExtensions.h, строка 25 · prototype

```
FUniversalObjectLocator UUniversalObjectLocatorScriptingExtensions::MakeUniversalObjectLocator(UObject * Object,UObject * Context)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358404)

Комментарий исходника

```
Construct a new universal object locator
```

<a id="sym-1389021"></a>

## UUniversalObjectLocatorScriptingExtensions::UniversalObjectLocatorFromString

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorScriptingExtensions.h, строка 31 · prototype

```
FUniversalObjectLocator UUniversalObjectLocatorScriptingExtensions::UniversalObjectLocatorFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358405)

Комментарий исходника

```
Construct a new universal object locator from a string
```

<a id="sym-1389022"></a>

## UUniversalObjectLocatorScriptingExtensions::IsEmpty

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorScriptingExtensions.h, строка 38 · prototype

```
bool UUniversalObjectLocatorScriptingExtensions::IsEmpty(const FUniversalObjectLocator & Locator)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358406)

Комментарий исходника

```
Check whether the specified locator is empty; not equivalent to Resolve() != None.
An empty locator will never resolve to a valid object.
```

<a id="sym-1389023"></a>

## UUniversalObjectLocatorScriptingExtensions::ToString

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorScriptingExtensions.h, строка 44 · prototype

```
FString UUniversalObjectLocatorScriptingExtensions::ToString(const FUniversalObjectLocator & Locator)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358407)

Комментарий исходника

```
Convert the specified locator to its string representation
```

<a id="sym-1389024"></a>

## UUniversalObjectLocatorScriptingExtensions::SyncFind

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorScriptingExtensions.h, строка 53 · prototype

```
UObject * UUniversalObjectLocatorScriptingExtensions::SyncFind(const FUniversalObjectLocator & Locator,UObject * Context=nullptr)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358408)

Комментарий исходника

```
Attempt to resolve the object locator by finding the object. If it is not currently loaded or created, 

@param Context    (Optional) Context object to use for resolving the object. This should usually be the object that owns or created the locator.
@return The resolve object pointer, or null if it was not found.
```

<a id="sym-1389025"></a>

## UUniversalObjectLocatorScriptingExtensions::SyncLoad

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorScriptingExtensions.h, строка 62 · prototype

```
UObject * UUniversalObjectLocatorScriptingExtensions::SyncLoad(const FUniversalObjectLocator & Locator,UObject * Context=nullptr)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358409)

Комментарий исходника

```
Attempt to resolve the object locator by finding or loading the object.

@param Context    (Optional) Context object to use for resolving the object. This should usually be the object that owns or created the locator.
@return The resolve object pointer, or null if it was not found.
```

<a id="sym-1389026"></a>

## UUniversalObjectLocatorScriptingExtensions::SyncUnload

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorScriptingExtensions.h, строка 71 · prototype

```
void UUniversalObjectLocatorScriptingExtensions::SyncUnload(const FUniversalObjectLocator & Locator,UObject * Context=nullptr)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358410)

Комментарий исходника

```
Attempt to resolve the object locator by unloading the object if possible.

@param Context    (Optional) Context object to use for resolving the object. This should usually be the object that owns or created the locator.
@return The resolve object pointer, or null if it was not found.
```

<a id="sym-1389027"></a>

## UE::UniversalObjectLocator::SpawnActorForLocator

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorUtils.h, строка 16 · prototype

```
AActor * UE::UniversalObjectLocator::SpawnActorForLocator(UWorld * World,TSubclassOf<AActor> ActorClass,FName ActorName,AActor * TemplateActor=nullptr)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358411)

Комментарий исходника

```
Spawns a new actor of the given actor class and name. Optionally you can provide a template actor.
Takes care of any special setup that may be required for the locator case, for example for editor preview actors.
Intended to be called from custom Locator code during a Load operation.
```

<a id="sym-1389028"></a>

## UE::UniversalObjectLocator::DestroyActorForLocator

Source/Runtime/Engine/Public/UniversalObjectLocators/UniversalObjectLocatorUtils.h, строка 20 · prototype

```
void UE::UniversalObjectLocator::DestroyActorForLocator(AActor * Actor)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358412)

Комментарий исходника

```
Destroys an Actor that was created for a locator and is no longer needed.
Intended to be called from custom Locator code during an Unload operation.
```

<a id="sym-1389029"></a>

## FRenderTarget::FRenderTarget

Source/Runtime/Engine/Public/UnrealClient.h, строка 42 · prototype

```
FRenderTarget::FRenderTarget()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358425)

Комментарий исходника

```
Default constructor
```

<a id="sym-1389030"></a>

## FRenderTarget::~FRenderTarget

Source/Runtime/Engine/Public/UnrealClient.h, строка 47 · prototype

```
FRenderTarget::~FRenderTarget()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358426)

Комментарий исходника

```
Destructor
```

<a id="sym-1389031"></a>

## FRenderTarget::GetRenderTargetTexture

Source/Runtime/Engine/Public/UnrealClient.h, строка 53 · prototype

```
const FTextureRHIRef & FRenderTarget::GetRenderTargetTexture() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358427)

Комментарий исходника

```
Accessor for the surface RHI when setting this render target
@return render target surface RHI resource
```

<a id="sym-1389032"></a>

## FRenderTarget::GetRenderTargetUAV

Source/Runtime/Engine/Public/UnrealClient.h, строка 54 · prototype

```
FUnorderedAccessViewRHIRef FRenderTarget::GetRenderTargetUAV() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358429)

<a id="sym-1389033"></a>

## FRenderTarget::GetRenderTargetTexture

Source/Runtime/Engine/Public/UnrealClient.h, строка 59 · prototype

```
FRDGTextureRef FRenderTarget::GetRenderTargetTexture(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358428)

Комментарий исходника

```
Returns a valid RDG texture for this render target.
```

<a id="sym-1389034"></a>

## FRenderTarget::GetShaderResourceTexture

Source/Runtime/Engine/Public/UnrealClient.h, строка 65 · prototype

```
const FTextureRHIRef & FRenderTarget::GetShaderResourceTexture() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358430)

Комментарий исходника

```
Accessor for the surface RHI to use when reading the reading target (may differ from GetRenderTargetTexture() for some implementations like cubemaps)
@return surface RHI resource
```

<a id="sym-1389035"></a>

## FRenderTarget::GetSizeXY

Source/Runtime/Engine/Public/UnrealClient.h, строка 68 · prototype

```
FIntPoint FRenderTarget::GetSizeXY() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389036"></a>

## FRenderTarget::GetDisplayGamma

Source/Runtime/Engine/Public/UnrealClient.h, строка 73 · prototype

```
float FRenderTarget::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358423)

Комментарий исходника

```
@return display gamma expected for rendering to this render target
```

<a id="sym-1389037"></a>

## FRenderTarget::GetEngineDisplayGamma

Source/Runtime/Engine/Public/UnrealClient.h, строка 76 · prototype

```
float FRenderTarget::GetEngineDisplayGamma()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358424)

Комментарий исходника

```
return global Engine default gamma (GetDisplayGamma returns this if not overriden)
```

<a id="sym-1389038"></a>

## FRenderTarget::GetDisplayColorGamut

Source/Runtime/Engine/Public/UnrealClient.h, строка 78 · function

```
EDisplayColorGamut FRenderTarget::GetDisplayColorGamut() const
```

AST · строки 78–78

```
78 Возвращает EDisplayColorGamut::sRGB_D65
```

<a id="sym-1389039"></a>

## FRenderTarget::GetDisplayOutputFormat

Source/Runtime/Engine/Public/UnrealClient.h, строка 79 · function

```
EDisplayOutputFormat FRenderTarget::GetDisplayOutputFormat() const
```

AST · строки 79–79

```
79 Возвращает EDisplayOutputFormat::SDR_sRGB
```

<a id="sym-1389040"></a>

## FRenderTarget::GetSceneHDREnabled

Source/Runtime/Engine/Public/UnrealClient.h, строка 80 · function

```
bool FRenderTarget::GetSceneHDREnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1389041"></a>

## FRenderTarget::GetMinimumLuminanceInNits

Source/Runtime/Engine/Public/UnrealClient.h, строка 81 · function

```
float FRenderTarget::GetMinimumLuminanceInNits() const
```

AST · строки 81–81

```
81 Возвращает 0.f
```

<a id="sym-1389042"></a>

## FRenderTarget::GetMaximumLuminanceInNits

Source/Runtime/Engine/Public/UnrealClient.h, строка 82 · function

```
float FRenderTarget::GetMaximumLuminanceInNits() const
```

AST · строки 82–82

```
82 Возвращает 100.f
```

<a id="sym-1389043"></a>

## FRenderTarget::GetMaximumFullFrameLuminanceInNits

Source/Runtime/Engine/Public/UnrealClient.h, строка 83 · function

```
float FRenderTarget::GetMaximumFullFrameLuminanceInNits() const
```

AST · строки 83–83

```
83 Возвращает 100.f
```

<a id="sym-1389044"></a>

## FRenderTarget::GetHDRPaperWhiteInNits

Source/Runtime/Engine/Public/UnrealClient.h, строка 84 · function

```
float FRenderTarget::GetHDRPaperWhiteInNits() const
```

AST · строки 84–84

```
84 Возвращает 203.f
```

<a id="sym-1389045"></a>

## FRenderTarget::GetLimitingColorSpace

Source/Runtime/Engine/Public/UnrealClient.h, строка 85 · function

```
const UE::Color::FColorSpace & FRenderTarget::GetLimitingColorSpace() const
```

Возвращает результат UE::Color::FColorSpace::GetSRGB без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает UE::Color::FColorSpace::GetSRGB()
```

<a id="sym-1389046"></a>

## FRenderTarget::ProcessToggleFreezeCommand

Source/Runtime/Engine/Public/UnrealClient.h, строка 90 · function

```
void FRenderTarget::ProcessToggleFreezeCommand()
```

Границы Ctags · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1389047"></a>

## FRenderTarget::HasToggleFreezeCommand

Source/Runtime/Engine/Public/UnrealClient.h, строка 95 · function

```
bool FRenderTarget::HasToggleFreezeCommand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-1389048"></a>

## FRenderTarget::ReadPixels

Source/Runtime/Engine/Public/UnrealClient.h, строка 113 · prototype

```
bool FRenderTarget::ReadPixels(TArray<FColor> & OutImageData,FReadSurfaceDataFlags InFlags=FReadSurfaceDataFlags (RCM_UNorm,CubeFace_MAX),FIntRect InSrcRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1359.md#sym-1358414)

Комментарий исходника

```
Reads the render target's displayed pixels into a preallocated color buffer.
@param OutImageData - RGBA8 values will be stored in this buffer
@param InFlags - Additional information about how to to read the surface data (cube face, slice index, etc.)
@param InSrcRect - InSrcRect not specified means the whole rect
@return True if the read succeeded.

This will convert whatever the pixel format is to FColor
Prefer using FImageUtils::GetRenderTargetImage rather than calling this directly.

The default value for InFlags specifies RCM_UNorm which will cause values to be scaled into [0,1] ; use RCM_MinMax to retrieve values without change.

If the RenderTarget surface is float linear, it will converted to SRGB FColor, if InFlags.bLinearToGamma is set (which is on by default).
If the RenderTarget surface is U8, then the SRGB/not state is unchanged, the U8 values are retrieved unchanged in either Linear or SRGB.
Gamma is handled correctly automatically by FImageUtils::GetRenderTargetImage
```

<a id="sym-1389049"></a>

## FRenderTarget::ReadPixelsPtr

Source/Runtime/Engine/Public/UnrealClient.h, строка 125 · prototype

```
bool FRenderTarget::ReadPixelsPtr(FColor * OutImageBytes,FReadSurfaceDataFlags InFlags=FReadSurfaceDataFlags (RCM_UNorm,CubeFace_MAX),FIntRect InSrcRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1359.md#sym-1358416)

Комментарий исходника

```
Reads the render target's displayed pixels into a preallocated color buffer.
@param OutImageBytes - RGBA8 values will be stored in this buffer.  Buffer must be preallocated with the correct size!
@param InFlags - Additional information about how to to read the surface data (cube face, slice index, etc.)
@param InSrcRect - InSrcRect not specified means the whole rect
@return True if the read succeeded.

Ptr variant of this API just does an extra memcpy; prefer the TArray variant.
Prefer using FImageUtils::GetRenderTargetImage rather than calling this directly.
```

<a id="sym-1389050"></a>

## FRenderTarget::ReadFloat16Pixels

Source/Runtime/Engine/Public/UnrealClient.h, строка 134 · prototype

```
bool FRenderTarget::ReadFloat16Pixels(TArray<FFloat16Color> & OutImageData,ECubeFace CubeFace)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358417)

Комментарий исходника

```
Reads the render target's displayed pixels into the given color buffer.
@param OutImageData - RGBA16F values will be stored in this buffer
@param CubeFace - optional cube face for when reading from a cube render target
@return True if the read succeeded.
```

<a id="sym-1389051"></a>

## FRenderTarget::ReadFloat16Pixels

Source/Runtime/Engine/Public/UnrealClient.h, строка 148 · prototype

```
bool FRenderTarget::ReadFloat16Pixels(TArray<FFloat16Color> & OutImageData,FReadSurfaceDataFlags InFlags=FReadSurfaceDataFlags (RCM_UNorm,CubeFace_MAX),FIntRect InSrcRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1359.md#sym-1358418)

Комментарий исходника

```
Reads the render target's displayed pixels into the given color buffer.
@param OutImageData - RGBA16F values will be stored in this buffer
@param InFlags - Additional information about how to to read the surface data (cube face, slice index, etc.)
@param InSrcRect - InSrcRect not specified means the whole rect
@return True if the read succeeded.

The default value for InFlags specifies RCM_UNorm which will cause values to be scaled into [0,1] ; use RCM_MinMax to retrieve values without change.

Unlike other RenderTarget Read functions, this only works if surface is PF_FloatRGBA exactly ; it does not convert.
Prefer using FImageUtils::GetRenderTargetImage rather than calling this directly.
```

<a id="sym-1389052"></a>

## FRenderTarget::ReadLinearColorPixels

Source/Runtime/Engine/Public/UnrealClient.h, строка 162 · prototype

```
bool FRenderTarget::ReadLinearColorPixels(TArray<FLinearColor> & OutImageData,FReadSurfaceDataFlags InFlags=FReadSurfaceDataFlags (RCM_MinMax,CubeFace_MAX),FIntRect InSrcRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1359.md#sym-1358420)

Комментарий исходника

```
Reads the render target's displayed pixels into the given color buffer.
@param OutImageData - Linear color array to store the value
@param InFlags - Additional information about how to to read the surface data (cube face, slice index, etc.)
@param InSrcRect - InSrcRect not specified means the whole rect
@return True if the read succeeded.

The default value for InFlags specifies RCM_UNorm which will cause values to be scaled into [0,1] ; use RCM_MinMax to retrieve values without change.

This will convert whatever the pixel format is to FLinearColor (if supported).
Prefer using FImageUtils::GetRenderTargetImage rather than calling this directly.
```

<a id="sym-1389053"></a>

## FRenderTarget::ReadLinearColorPixelsPtr

Source/Runtime/Engine/Public/UnrealClient.h, строка 174 · prototype

```
bool FRenderTarget::ReadLinearColorPixelsPtr(FLinearColor * OutImageBytes,FReadSurfaceDataFlags InFlags=FReadSurfaceDataFlags (RCM_MinMax,CubeFace_MAX),FIntRect InSrcRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-1359.md#sym-1358422)

Комментарий исходника

```
Reads the render target's displayed pixels into the given color buffer.
@param OutImageBytes - Linear color array will be stored in this buffer.  Buffer must be preallocated with the correct size!
@param InFlags - Additional information about how to to read the surface data (cube face, slice index, etc.)
@param InSrcRect - InSrcRect not specified means the whole rect
@return True if the read succeeded.

Ptr variant of this API just does an extra memcpy; prefer the TArray variant.
Prefer using FImageUtils::GetRenderTargetImage rather than calling this directly.
```

<a id="sym-1389054"></a>

## FRenderTarget::GetGPUMask

Source/Runtime/Engine/Public/UnrealClient.h, строка 179 · function

```
FRHIGPUMask FRenderTarget::GetGPUMask(FRHICommandListImmediate & RHICmdList) const
```

Возвращает результат FRHIGPUMask::GPU0 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает FRHIGPUMask::GPU0()
```

<a id="sym-1389055"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Public/UnrealClient.h, строка 193 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnScreenshotRequestProcessed)
```

Явное объявление · строки 193–193

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScreenshotRequestProcessed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1389056"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/UnrealClient.h, строка 194 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnScreenshotCaptured,int32,int32,const TArray<FColor> &)
```

Явное объявление · строки 194–194

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScreenshotCaptured,int32,int32,const TArray<FColor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1389057"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/UnrealClient.h, строка 195 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnHDRScreenshotCaptured,int32,int32,const TArray<FLinearColor> &)
```

Явное объявление · строки 195–195

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHDRScreenshotCaptured,int32,int32,const TArray<FLinearColor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1389058"></a>

## FScreenshotRequest::RequestScreenshot

Source/Runtime/Engine/Public/UnrealClient.h, строка 207 · prototype

```
void FScreenshotRequest::RequestScreenshot(bool bInShowUI,const bool bInRestrictToGameViewport=false)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358431)

Комментарий исходника

```
Requests a new screenshot.  Screenshot can be read from memory by subscribing
to the ViewPort's OnScreenshotCaptured delegate.

@param bInShowUI				Whether or not to show Slate UI
@param bInRestrictToGameViewport If true then the capture will be restricted to the game viewport, so will not incldue the entire editor in PIE for example
```

<a id="sym-1389059"></a>

## FScreenshotRequest::RequestScreenshot

Source/Runtime/Engine/Public/UnrealClient.h, строка 219 · prototype

```
void FScreenshotRequest::RequestScreenshot(const FString & InFilename,bool bInShowUI,bool bAddFilenameSuffix,bool bHdrScreenshot=false,const FIntRect & InViewRect=FIntRect (),const bool bInRestrictToGameViewport=false)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358432)

Комментарий исходника

```
Requests a new screenshot with a specific filename

@param InFilename			The filename to use
@param bInShowUI				Whether or not to show Slate UI
@param bAddFilenameSuffix	Whether an auto-generated unique suffix should be added to the supplied filename
@param bHdrScreenshot		If true, the screenshot is saved as .exr rather than .png
@param InViewRect			If non-empty, within the viewport extent, and bInShowUI=false, only this view rect will be included in the screenshot
@param bInRestrictToGameViewport If true then the capture will be restricted to the game viewport, so will not incldue the entire editor in PIE for example
```

<a id="sym-1389060"></a>

## FScreenshotRequest::Reset

Source/Runtime/Engine/Public/UnrealClient.h, строка 224 · prototype

```
void FScreenshotRequest::Reset()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358433)

Комментарий исходника

```
Resets a screenshot request
```

<a id="sym-1389061"></a>

## FScreenshotRequest::GetFilename

Source/Runtime/Engine/Public/UnrealClient.h, строка 229 · function

```
const FString & FScreenshotRequest::GetFilename()
```

Границы Ctags · строки 229–229

```
229 Возвращает Filename
```

<a id="sym-1389062"></a>

## FScreenshotRequest::IsScreenshotRequested

Source/Runtime/Engine/Public/UnrealClient.h, строка 234 · function

```
bool FScreenshotRequest::IsScreenshotRequested()
```

AST · строки 234–234

```
234 Возвращает bIsScreenshotRequested
```

<a id="sym-1389063"></a>

## FScreenshotRequest::ShouldShowUI

Source/Runtime/Engine/Public/UnrealClient.h, строка 239 · function

```
bool FScreenshotRequest::ShouldShowUI()
```

AST · строки 239–239

```
239 Возвращает bShowUI
```

<a id="sym-1389064"></a>

## FScreenshotRequest::ShouldRestrictToGameViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 244 · function

```
bool FScreenshotRequest::ShouldRestrictToGameViewport()
```

AST · строки 244–244

```
244 Возвращает bRestrictToGameViewport
```

<a id="sym-1389065"></a>

## FScreenshotRequest::GetViewRect

Source/Runtime/Engine/Public/UnrealClient.h, строка 249 · function

```
FIntRect FScreenshotRequest::GetViewRect()
```

AST · строки 249–249

```
249 Возвращает ViewRect
```

<a id="sym-1389066"></a>

## FScreenshotRequest::CreateViewportScreenShotFilename

Source/Runtime/Engine/Public/UnrealClient.h, строка 254 · prototype

```
void FScreenshotRequest::CreateViewportScreenShotFilename(FString & InOutFilename)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358434)

Комментарий исходника

```
Creates a new screenshot filename from the passed in filename template
```

<a id="sym-1389067"></a>

## FScreenshotRequest::GetHighresScreenshotMaskColorArray

Source/Runtime/Engine/Public/UnrealClient.h, строка 259 · prototype

```
TArray<FColor> * FScreenshotRequest::GetHighresScreenshotMaskColorArray()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358435)

Комментарий исходника

```
Access a temporary color array for storing the pixel colors for the highres screenshot mask
```

<a id="sym-1389068"></a>

## FScreenshotRequest::GetHighresScreenshotMaskExtents

Source/Runtime/Engine/Public/UnrealClient.h, строка 264 · prototype

```
FIntPoint & FScreenshotRequest::GetHighresScreenshotMaskExtents()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358436)

Комментарий исходника

```
Extents of array returned by function above
```

<a id="sym-1389069"></a>

## FScreenshotRequest::OnScreenshotRequestProcessed

Source/Runtime/Engine/Public/UnrealClient.h, строка 266 · function

```
FOnScreenshotRequestProcessed & FScreenshotRequest::OnScreenshotRequestProcessed()
```

Границы Ctags · строки 266–269

```
268 Возвращает ScreenshotProcessedDelegate
```

<a id="sym-1389070"></a>

## FScreenshotRequest::OnScreenshotCaptured

Source/Runtime/Engine/Public/UnrealClient.h, строка 271 · function

```
FOnScreenshotCaptured & FScreenshotRequest::OnScreenshotCaptured()
```

Границы Ctags · строки 271–274

```
273 Возвращает ScreenshotCapturedDelegate
```

<a id="sym-1389071"></a>

## FScreenshotRequest::OnHDRScreenshotCaptured

Source/Runtime/Engine/Public/UnrealClient.h, строка 276 · function

```
FOnHDRScreenshotCaptured & FScreenshotRequest::OnHDRScreenshotCaptured()
```

Границы Ctags · строки 276–279

```
278 Возвращает HDRScreenshotCapturedDelegate
```

<a id="sym-1389072"></a>

## GetMemoryString

Source/Runtime/Engine/Public/UnrealClient.h, строка 296 · prototype

```
FString GetMemoryString(const double Value,const bool bAutoType=true)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358437)

Комментарий исходника

```
@param bAutoType true: automatically choose GB/MB/KB/... false: always use MB for easier comparisons
```

<a id="sym-1389073"></a>

## FStatUnitData::FStatUnitData

Source/Runtime/Engine/Public/UnrealClient.h, строка 347 · function

```
FStatUnitData::FStatUnitData()
```

AST · строки 347–393

```
348 Инициализирует — : RenderThreadTime(0.0f) , RenderThreadTimeCriticalPath(0.0f) , GameThreadTime(0.0f) , GameThreadTimeCriticalPath(0.0f) , GPUFrameTime{ 0.0f } , GPUClockFraction{ 0.0f } , GPUUsageFraction{ 0.0f } , GPUExternalUsageFraction{ 0.0f } , FrameTime(0.0f) , RHITTime(0.0f) , InputLatencyTime(0.0f) , RawRenderThreadTime(0.0f) , RawRenderThreadTimeCriticalPath(0.0f) , RawGameThreadTime(0.0f) , RawGameThreadTimeCriticalPath(0.0f) , RawGPUFrameTime{ 0.0f } , RawGPUClockFraction{ 0.0f } , RawGPUUsageFraction{ 0.0f } , RawGPUExternalUsageFraction{ 0.0f } , RawFrameTime(0.0f) , RawRHITTime(0.0f) , RawInputLatencyTime(0.0f) , LastTime(0.0)
372 Ветка препроцессора — #if !UE_BUILD_SHIPPING
373   Записывает в CurrentIndex значение 0
374   Вызывает RenderThreadTimes.AddZeroed(NumberOfSamples)
375   Вызывает GameThreadTimes.AddZeroed(NumberOfSamples)
376   Перебор — for (auto& GPUFrameTimesArray : GPUFrameTimes)
378     Вызывает GPUFrameTimesArray.AddZeroed(NumberOfSamples)
380   Вызывает FrameTimes.AddZeroed(NumberOfSamples)
381   Вызывает RHITTimes.AddZeroed(NumberOfSamples)
382   Вызывает InputLatencyTimes.AddZeroed(NumberOfSamples)
383   Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
385     Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
386     Вызывает ResolutionFractions[Budget].Reserve(NumberOfSamples)
387     Цикл — for (int32 i = 0; i < NumberOfSamples; i++)
389       Вызывает ResolutionFractions[Budget].Add(-1.0f)
```

<a id="sym-1389074"></a>

## FStatUnitData::DrawStat

Source/Runtime/Engine/Public/UnrealClient.h, строка 396 · prototype

```
int32 FStatUnitData::DrawStat(FViewport * InViewport,FCanvas * InCanvas,int32 InX,int32 InY)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358438)

Комментарий исходника

```
Render function to display the stat
```

<a id="sym-1389075"></a>

## FStatThermalsData::FStatThermalsData

Source/Runtime/Engine/Public/UnrealClient.h, строка 401 · prototype

```
FStatThermalsData::FStatThermalsData()
```

Явное объявление · строки 401–401

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389076"></a>

## FStatThermalsData::DrawStat

Source/Runtime/Engine/Public/UnrealClient.h, строка 404 · prototype

```
int32 FStatThermalsData::DrawStat(FViewport * InViewport,FCanvas * InCanvas,int32 InX,int32 InY)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358446)

Комментарий исходника

```
Render function to display the stat
```

<a id="sym-1389077"></a>

## FStatHitchesData::FStatHitchesData

Source/Runtime/Engine/Public/UnrealClient.h, строка 418 · function

```
FStatHitchesData::FStatHitchesData()
```

AST · строки 418–425

```
419 Инициализирует — : LastTime(0.0) , OverwriteIndex(0) , Count(0)
423 Вызывает Hitches.AddZeroed(NumHitches)
424 Вызывает When.AddZeroed(NumHitches)
```

<a id="sym-1389078"></a>

## FStatHitchesData::DrawStat

Source/Runtime/Engine/Public/UnrealClient.h, строка 428 · prototype

```
int32 FStatHitchesData::DrawStat(FViewport * InViewport,FCanvas * InCanvas,int32 InX,int32 InY)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358447)

Комментарий исходника

```
Render function to display the stat
```

<a id="sym-1389079"></a>

## FViewport::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/UnrealClient.h, строка 441 · prototype

```
FViewport::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnViewportResized,FViewport *,uint32)
```

Явное объявление · строки 441–441

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnViewportResized,FViewport *,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1389080"></a>

## FViewport::FViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 446 · prototype

```
FViewport::FViewport()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358449)

Комментарий исходника

```
Constructor.
```

<a id="sym-1389081"></a>

## FViewport::FViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 449 · prototype

```
FViewport::FViewport(FViewportClient * const InClient)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358448)

<a id="sym-1389082"></a>

## FViewport::~FViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 452 · prototype

```
FViewport::~FViewport()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358450)

Комментарий исходника

```
Destructor
```

<a id="sym-1389083"></a>

## FViewport::GetWindow

Source/Runtime/Engine/Public/UnrealClient.h, строка 455 · prototype

```
void * FViewport::GetWindow()
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389084"></a>

## FViewport::MoveWindow

Source/Runtime/Engine/Public/UnrealClient.h, строка 456 · prototype

```
void FViewport::MoveWindow(int32 NewPosX,int32 NewPosY,int32 NewSizeX,int32 NewSizeY)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389085"></a>

## FViewport::Destroy

Source/Runtime/Engine/Public/UnrealClient.h, строка 458 · prototype

```
void FViewport::Destroy()
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389086"></a>

## FViewport::HasMouseCapture

Source/Runtime/Engine/Public/UnrealClient.h, строка 461 · function

```
bool FViewport::HasMouseCapture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 461–461

```
461 Возвращает false
```

<a id="sym-1389087"></a>

## FViewport::HasFocus

Source/Runtime/Engine/Public/UnrealClient.h, строка 462 · function

```
bool FViewport::HasFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 462–462

```
462 Возвращает true
```

<a id="sym-1389088"></a>

## FViewport::IsForegroundWindow

Source/Runtime/Engine/Public/UnrealClient.h, строка 463 · function

```
bool FViewport::IsForegroundWindow() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 463–463

```
463 Возвращает true
```

<a id="sym-1389089"></a>

## FViewport::CaptureMouse

Source/Runtime/Engine/Public/UnrealClient.h, строка 464 · function

```
void FViewport::CaptureMouse(bool bCapture)
```

AST · строки 464–464

```
464 Пустое тело функции.
```

<a id="sym-1389090"></a>

## FViewport::LockMouseToViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 465 · function

```
void FViewport::LockMouseToViewport(bool bLock)
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-1389091"></a>

## FViewport::ShowCursor

Source/Runtime/Engine/Public/UnrealClient.h, строка 466 · function

```
void FViewport::ShowCursor(bool bVisible)
```

AST · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-1389092"></a>

## FViewport::UpdateMouseCursor

Source/Runtime/Engine/Public/UnrealClient.h, строка 467 · function

```
bool FViewport::UpdateMouseCursor(bool bSetCursor)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 467–467

```
467 Возвращает true
```

<a id="sym-1389093"></a>

## FViewport::ShowSoftwareCursor

Source/Runtime/Engine/Public/UnrealClient.h, строка 469 · function

```
void FViewport::ShowSoftwareCursor(bool bVisible)
```

AST · строки 469–469

```
469 Пустое тело функции.
```

<a id="sym-1389094"></a>

## FViewport::SetSoftwareCursorPosition

Source/Runtime/Engine/Public/UnrealClient.h, строка 470 · function

```
void FViewport::SetSoftwareCursorPosition(FVector2D Position)
```

AST · строки 470–470

```
470 Пустое тело функции.
```

<a id="sym-1389095"></a>

## FViewport::IsSoftwareCursorVisible

Source/Runtime/Engine/Public/UnrealClient.h, строка 471 · function

```
bool FViewport::IsSoftwareCursorVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 471–471

```
471 Возвращает false
```

<a id="sym-1389096"></a>

## FViewport::IsCursorVisible

Source/Runtime/Engine/Public/UnrealClient.h, строка 478 · function

```
bool FViewport::IsCursorVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 478–478

```
478 Возвращает true
```

<a id="sym-1389097"></a>

## FViewport::SetUserFocus

Source/Runtime/Engine/Public/UnrealClient.h, строка 480 · prototype

```
bool FViewport::SetUserFocus(bool bFocus)
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389098"></a>

## FViewport::KeyState

Source/Runtime/Engine/Public/UnrealClient.h, строка 481 · prototype

```
bool FViewport::KeyState(FKey Key) const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389099"></a>

## FViewport::GetMouseX

Source/Runtime/Engine/Public/UnrealClient.h, строка 482 · prototype

```
int32 FViewport::GetMouseX() const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389100"></a>

## FViewport::GetMouseY

Source/Runtime/Engine/Public/UnrealClient.h, строка 483 · prototype

```
int32 FViewport::GetMouseY() const
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389101"></a>

## FViewport::GetMousePos

Source/Runtime/Engine/Public/UnrealClient.h, строка 484 · prototype

```
void FViewport::GetMousePos(FIntPoint & MousePosition,const bool bLocalPosition=true)
```

Явное объявление · строки 484–484

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389102"></a>

## FViewport::GetUnboundedMousePos

Source/Runtime/Engine/Public/UnrealClient.h, строка 485 · function

```
void FViewport::GetUnboundedMousePos(FIntPoint & OutUnboundedMousePosition,const bool bLocalPosition=true)
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-1389103"></a>

## FViewport::GetTabletPressure

Source/Runtime/Engine/Public/UnrealClient.h, строка 486 · function

```
float FViewport::GetTabletPressure()
```

AST · строки 486–486

```
486 Возвращает 0.f
```

<a id="sym-1389104"></a>

## FViewport::IsPenActive

Source/Runtime/Engine/Public/UnrealClient.h, строка 487 · function

```
bool FViewport::IsPenActive()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 487–487

```
487 Возвращает false
```

<a id="sym-1389105"></a>

## FViewport::SetMouse

Source/Runtime/Engine/Public/UnrealClient.h, строка 488 · prototype

```
void FViewport::SetMouse(int32 x,int32 y)
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389106"></a>

## FViewport::IsFullscreen

Source/Runtime/Engine/Public/UnrealClient.h, строка 489 · function

```
bool FViewport::IsFullscreen() const
```

AST · строки 489–489

```
489 Возвращает WindowMode == EWindowMode::Fullscreen || WindowMode == EWindowMode::WindowedFullscreen
```

<a id="sym-1389107"></a>

## FViewport::GetCurrentMonitorIndex

Source/Runtime/Engine/Public/UnrealClient.h, строка 490 · function

```
int32 FViewport::GetCurrentMonitorIndex() const
```

AST · строки 490–490

```
490 Возвращает -1
```

<a id="sym-1389108"></a>

## FViewport::IsExclusiveFullscreenSupported

Source/Runtime/Engine/Public/UnrealClient.h, строка 491 · function

```
bool FViewport::IsExclusiveFullscreenSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 491–491

```
491 Возвращает true
```

<a id="sym-1389109"></a>

## FViewport::IsExclusiveFullscreen

Source/Runtime/Engine/Public/UnrealClient.h, строка 492 · function

```
bool FViewport::IsExclusiveFullscreen() const
```

Результат определяет оператор == для левого операнда WindowMode и правого операнда EWindowMode::Fullscreen.

AST · строки 492–492

```
492 Возвращает WindowMode == EWindowMode::Fullscreen
```

<a id="sym-1389110"></a>

## FViewport::GetWindowMode

Source/Runtime/Engine/Public/UnrealClient.h, строка 493 · function

```
EWindowMode::Type FViewport::GetWindowMode() const
```

AST · строки 493–493

```
493 Возвращает WindowMode
```

<a id="sym-1389111"></a>

## FViewport::ProcessInput

Source/Runtime/Engine/Public/UnrealClient.h, строка 494 · prototype

```
void FViewport::ProcessInput(float DeltaTime)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389112"></a>

## FViewport::VirtualDesktopPixelToViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 503 · prototype

```
FVector2D FViewport::VirtualDesktopPixelToViewport(FIntPoint VirtualDesktopPointPx) const
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389113"></a>

## FViewport::ViewportToVirtualDesktopPixel

Source/Runtime/Engine/Public/UnrealClient.h, строка 512 · prototype

```
FIntPoint FViewport::ViewportToVirtualDesktopPixel(FVector2D ViewportCoordinate) const
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389114"></a>

## FViewport::GetDebugCanvas

Source/Runtime/Engine/Public/UnrealClient.h, строка 517 · function

```
FCanvas * FViewport::GetDebugCanvas()
```

AST · строки 517–517

```
517 Возвращает NULL
```

<a id="sym-1389115"></a>

## FViewport::SetRequiresVsync

Source/Runtime/Engine/Public/UnrealClient.h, строка 522 · function

```
void FViewport::SetRequiresVsync(bool bShouldVsync)
```

AST · строки 522–522

```
522 Пустое тело функции.
```

<a id="sym-1389116"></a>

## FViewport::SetCameraCut

Source/Runtime/Engine/Public/UnrealClient.h, строка 527 · function

```
void FViewport::SetCameraCut(bool bInCameraCut)
```

AST · строки 527–527

```
527 Пустое тело функции.
```

<a id="sym-1389117"></a>

## FViewport::SetPreCaptureMousePosFromSlateCursor

Source/Runtime/Engine/Public/UnrealClient.h, строка 533 · function

```
void FViewport::SetPreCaptureMousePosFromSlateCursor()
```

AST · строки 533–533

```
533 Пустое тело функции.
```

<a id="sym-1389118"></a>

## FViewport::EnqueueBeginRenderFrame

Source/Runtime/Engine/Public/UnrealClient.h, строка 539 · function

```
void FViewport::EnqueueBeginRenderFrame(const bool bShouldPresent)
```

AST · строки 539–539

```
539 Пустое тело функции.
```

<a id="sym-1389119"></a>

## FViewport::EnqueueEndRenderFrame

Source/Runtime/Engine/Public/UnrealClient.h, строка 545 · function

```
void FViewport::EnqueueEndRenderFrame(const bool bLockToVsync,const bool bShouldPresent)
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-1389120"></a>

## FViewport::GetGPUMask

Source/Runtime/Engine/Public/UnrealClient.h, строка 550 · prototype

```
FRHIGPUMask FViewport::GetGPUMask(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358458)

Комментарий исходника

```
Returns the GPU nodes on which to render this viewport.
```

<a id="sym-1389121"></a>

## FViewport::IsKeyboardAvailable

Source/Runtime/Engine/Public/UnrealClient.h, строка 555 · function

```
bool FViewport::IsKeyboardAvailable(int32 ControllerID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–555

```
555 Возвращает true
```

<a id="sym-1389122"></a>

## FViewport::IsMouseAvailable

Source/Runtime/Engine/Public/UnrealClient.h, строка 560 · function

```
bool FViewport::IsMouseAvailable(int32 ControllerID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 560–560

```
560 Возвращает true
```

<a id="sym-1389123"></a>

## FViewport::GetDesiredAspectRatio

Source/Runtime/Engine/Public/UnrealClient.h, строка 566 · function

```
float FViewport::GetDesiredAspectRatio() const
```

AST · строки 566–570

```
568 Объявляет — FIntPoint Size = GetSizeXY();
569 Возвращает (float)Size.X / (float)Size.Y
```

<a id="sym-1389124"></a>

## FViewport::InvalidateDisplay

Source/Runtime/Engine/Public/UnrealClient.h, строка 575 · prototype

```
void FViewport::InvalidateDisplay()
```

Явное объявление · строки 575–575

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389125"></a>

## FViewport::Draw

Source/Runtime/Engine/Public/UnrealClient.h, строка 582 · prototype

```
void FViewport::Draw(bool bShouldPresent=true)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358460)

Комментарий исходника

```
Updates the viewport's displayed pixels with the results of calling ViewportClient->Draw.

@param	bShouldPresent	Whether we want this frame to be presented
```

<a id="sym-1389126"></a>

## FViewport::DeferInvalidateHitProxy

Source/Runtime/Engine/Public/UnrealClient.h, строка 587 · prototype

```
void FViewport::DeferInvalidateHitProxy()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358463)

Комментарий исходника

```
Invalidates the viewport's cached hit proxies at the end of the frame.
```

<a id="sym-1389127"></a>

## FViewport::InvalidateHitProxy

Source/Runtime/Engine/Public/UnrealClient.h, строка 592 · prototype

```
void FViewport::InvalidateHitProxy()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358461)

Комментарий исходника

```
Invalidates cached hit proxies
```

<a id="sym-1389128"></a>

## FViewport::Invalidate

Source/Runtime/Engine/Public/UnrealClient.h, строка 597 · prototype

```
void FViewport::Invalidate()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358462)

Комментарий исходника

```
Invalidates cached hit proxies and the display.
```

<a id="sym-1389129"></a>

## FViewport::GetRawHitProxyData

Source/Runtime/Engine/Public/UnrealClient.h, строка 599 · prototype

```
const TArray<FColor> & FViewport::GetRawHitProxyData(FIntRect InRect)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358464)

<a id="sym-1389130"></a>

## FViewport::GetHitProxyMap

Source/Runtime/Engine/Public/UnrealClient.h, строка 606 · prototype

```
void FViewport::GetHitProxyMap(FIntRect InRect,TArray<HHitProxy * > & OutMap)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358468)

Комментарий исходника

```
Copies the hit proxies from an area of the screen into a buffer.
InRect must be entirely within the viewport's client area.
If the hit proxies are not cached, this will call ViewportClient->Draw with a hit-testing canvas.
```

<a id="sym-1389131"></a>

## FViewport::GetHitProxy

Source/Runtime/Engine/Public/UnrealClient.h, строка 612 · prototype

```
HHitProxy * FViewport::GetHitProxy(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358469)

Комментарий исходника

```
Returns the dominant hit proxy at a given point.  If X,Y are outside the client area of the viewport, returns NULL.
Caution is required as calling Invalidate after this will free the returned HHitProxy.
```

<a id="sym-1389132"></a>

## FViewport::GetActorsAndModelsInHitProxy

Source/Runtime/Engine/Public/UnrealClient.h, строка 619 · prototype

```
void FViewport::GetActorsAndModelsInHitProxy(FIntRect InRect,TSet<AActor * > & OutActors,TSet<UModel * > & OutModels)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358470)

Комментарий исходника

```
Returns all actors and models found in the hit proxy within a specified region.
InRect must be entirely within the viewport's client area.
If the hit proxies are not cached, this will call ViewportClient->Draw with a hit-testing canvas.
```

<a id="sym-1389133"></a>

## FViewport::GetElementHandleAtPoint

Source/Runtime/Engine/Public/UnrealClient.h, строка 624 · prototype

```
FTypedElementHandle FViewport::GetElementHandleAtPoint(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358472)

Комментарий исходника

```
Returns the dominant element handle at a given point.  If X,Y are outside the client area of the viewport, returns an invalid handle.
```

<a id="sym-1389134"></a>

## FViewport::GetElementHandlesInRect

Source/Runtime/Engine/Public/UnrealClient.h, строка 631 · prototype

```
void FViewport::GetElementHandlesInRect(FIntRect InRect,FTypedElementListRef OutElementHandles)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358473)

Комментарий исходника

```
Returns all element handles found within a specified region.
InRect must be entirely within the viewport's client area.
If the hit proxies are not cached, this will call ViewportClient->Draw with a hit-testing canvas.
```

<a id="sym-1389135"></a>

## FViewport::EnumerateHitProxiesInRect

Source/Runtime/Engine/Public/UnrealClient.h, строка 638 · prototype

```
void FViewport::EnumerateHitProxiesInRect(FIntRect InRect,TFunctionRef<bool (HHitProxy *)> InCallback)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358475)

Комментарий исходника

```
Enumerate all valid hit proxies found within a specified region.
InRect must be entirely within the viewport's client area.
If the hit proxies are not cached, this will call ViewportClient->Draw with a hit-testing canvas.
```

<a id="sym-1389136"></a>

## FViewport::GetViewportFrame

Source/Runtime/Engine/Public/UnrealClient.h, строка 646 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewportFrame * FViewport::GetViewportFrame()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 646–649

```
648 Возвращает nullptr
```

<a id="sym-1389137"></a>

## FViewport::CalculateViewExtents

Source/Runtime/Engine/Public/UnrealClient.h, строка 659 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FIntRect FViewport::CalculateViewExtents(float AspectRatio,const FIntRect & ViewRect)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358477)

Комментарий исходника

```
Calculates the view inside the viewport when the aspect ratio is locked.
Used for creating cinematic bars.
@param Aspect [in] ratio to lock to
@param ViewRect [in] unconstrained view rectangle
@return	constrained view rectangle
```

<a id="sym-1389138"></a>

## FViewport::CalculateViewExtents

Source/Runtime/Engine/Public/UnrealClient.h, строка 670 · prototype

```
FIntRect FViewport::CalculateViewExtents(float AspectRatio,float DesiredAspectRatio,const FIntRect & ViewRect,const FIntPoint & DestSize)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358476)

Комментарий исходника

```
Calculates the view inside the viewport when the aspect ratio is locked.
Used for creating cinematic bars.
@param AspectRatio [in] ratio to lock to
@param DesiredAspectRatio [in] the aspect ratio of the viewport
@param ViewRect [in] unconstrained view rectangle
@param DestSize [in] the size of the the viewport
@return constrained view rectangle
```

<a id="sym-1389139"></a>

## FViewport::SetViewportClient

Source/Runtime/Engine/Public/UnrealClient.h, строка 675 · prototype

```
void FViewport::SetViewportClient(const TStrongPtrVariant<FViewportClient> & InViewportClient)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358478)

Комментарий исходника

```
Sets the client this viewport is associated with.  AddAssociation/RemoveAssociation will be called on the new/old clients.  nullptr to clear.
```

<a id="sym-1389140"></a>

## FViewport::SetViewportClient

Source/Runtime/Engine/Public/UnrealClient.h, строка 677 · function

```
UE_REWRITE void FViewport::SetViewportClient(TYPE_OF_NULLPTR InViewportClient)
```

AST · строки 677–680

```
679 Вызывает SetViewportClient(TStrongPtrVariant<FViewportClient>(nullptr))
```

<a id="sym-1389141"></a>

## FViewport::SetViewportClient

Source/Runtime/Engine/Public/UnrealClient.h, строка 685 · function

```
requires (!UE::CUObject<ClientType>)void FViewport::SetViewportClient(ClientType * InViewportClient)
```

AST с фрагментами · строки 685–691

```
687 Вызывает Client.Reset()
688 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ViewportClient = InViewportClient;
690 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1389142"></a>

## FViewport::GetSizeXY

Source/Runtime/Engine/Public/UnrealClient.h, строка 694 · function

```
FIntPoint FViewport::GetSizeXY() const
```

Возвращает результат FIntPoint с аргументами SizeX, SizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает FIntPoint(SizeX, SizeY)
```

<a id="sym-1389143"></a>

## FViewport::GetInitialPositionXY

Source/Runtime/Engine/Public/UnrealClient.h, строка 695 · function

```
FIntPoint FViewport::GetInitialPositionXY() const
```

Возвращает результат FIntPoint с аргументами InitialPositionX, InitialPositionY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–695

```
695 Возвращает FIntPoint(InitialPositionX, InitialPositionY)
```

<a id="sym-1389144"></a>

## FViewport::GetClientPtr

Source/Runtime/Engine/Public/UnrealClient.h, строка 697 · function

```
const TStrongPtrVariant<FViewportClient> & FViewport::GetClientPtr() const
```

Границы Ctags · строки 697–700

```
699 Возвращает Client
```

<a id="sym-1389145"></a>

## FViewport::GetClientChecked

Source/Runtime/Engine/Public/UnrealClient.h, строка 702 · prototype

```
FViewportClient & FViewport::GetClientChecked() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358493)

<a id="sym-1389146"></a>

## FViewport::GetClient

Source/Runtime/Engine/Public/UnrealClient.h, строка 708 · function

```
FViewportClient * FViewport::GetClient() const
```

AST с фрагментами · строки 708–713

```
710 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ViewportClient;
712 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1389147"></a>

## FViewport::SetGameRenderingEnabled

Source/Runtime/Engine/Public/UnrealClient.h, строка 721 · prototype

```
void FViewport::SetGameRenderingEnabled(bool bIsEnabled,int32 PresentAndStopMovieDelay=0)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358494)

Комментарий исходника

```
Globally enables/disables rendering

@param bIsEnabled true if drawing should occur
@param PresentAndStopMovieDelay Number of frames to delay before enabling bPresent in RHIEndDrawingViewport, and before stopping the movie
```

<a id="sym-1389148"></a>

## FViewport::IsGameRenderingEnabled

Source/Runtime/Engine/Public/UnrealClient.h, строка 727 · function

```
bool FViewport::IsGameRenderingEnabled()
```

AST · строки 727–727

```
727 Возвращает bIsGameRenderingEnabled
```

<a id="sym-1389149"></a>

## FViewport::ProcessToggleFreezeCommand

Source/Runtime/Engine/Public/UnrealClient.h, строка 732 · prototype

```
void FViewport::ProcessToggleFreezeCommand()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358495)

Комментарий исходника

```
Handles freezing/unfreezing of rendering
```

<a id="sym-1389150"></a>

## FViewport::HasToggleFreezeCommand

Source/Runtime/Engine/Public/UnrealClient.h, строка 737 · prototype

```
bool FViewport::HasToggleFreezeCommand()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358496)

Комментарий исходника

```
Returns if there is a command to freeze
```

<a id="sym-1389151"></a>

## FViewport::DrawStatsHUD

Source/Runtime/Engine/Public/UnrealClient.h, строка 746 · function

```
int32 FViewport::DrawStatsHUD(FCanvas * InCanvas,const int32 InX,const int32 InY)
```

AST · строки 746–749

```
748 Возвращает InY
```

<a id="sym-1389152"></a>

## FViewport::SetInitialSize

Source/Runtime/Engine/Public/UnrealClient.h, строка 756 · prototype

```
void FViewport::SetInitialSize(FIntPoint InitialSizeXY)
```

Явное объявление · строки 756–756

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389153"></a>

## FViewport::IsPlayInEditorViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 759 · function

```
bool FViewport::IsPlayInEditorViewport() const
```

AST · строки 759–762

```
761 Возвращает bIsPlayInEditorViewport
```

<a id="sym-1389154"></a>

## FViewport::SetPlayInEditorViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 765 · function

```
void FViewport::SetPlayInEditorViewport(bool bInPlayInEditorViewport)
```

Выполняет присваивание bIsPlayInEditorViewport из bInPlayInEditorViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 765–768

```
767 Записывает в bIsPlayInEditorViewport значение bInPlayInEditorViewport
```

<a id="sym-1389155"></a>

## FViewport::IsSlateViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 771 · function

```
bool FViewport::IsSlateViewport() const
```

AST · строки 771–771

```
771 Возвращает bIsSlateViewport
```

<a id="sym-1389156"></a>

## FViewport::IsHDRViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 774 · function

```
bool FViewport::IsHDRViewport() const
```

AST · строки 774–774

```
774 Возвращает bIsHDR
```

<a id="sym-1389157"></a>

## FViewport::SetHDRMode

Source/Runtime/Engine/Public/UnrealClient.h, строка 777 · function

```
void FViewport::SetHDRMode(bool bHDR)
```

Выполняет присваивание bIsHDR из bHDR. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 777–777

```
777 Записывает в bIsHDR значение bHDR
```

<a id="sym-1389158"></a>

## FViewport::TakeHighResScreenShot

Source/Runtime/Engine/Public/UnrealClient.h, строка 785 · prototype

```
bool FViewport::TakeHighResScreenShot()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358451)

Комментарий исходника

```
Trigger a high res screenshot. Returns true if the screenshot can be taken, and false if it can't. The screenshot
can fail if the requested multiplier makes the screen too big for the GPU to cope with
```

<a id="sym-1389159"></a>

## FViewport::IsStereoRenderingAllowed

Source/Runtime/Engine/Public/UnrealClient.h, строка 788 · function

```
bool FViewport::IsStereoRenderingAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 788–788

```
788 Возвращает false
```

<a id="sym-1389160"></a>

## FViewport::GetRenderTargetTextureSizeXY

Source/Runtime/Engine/Public/UnrealClient.h, строка 791 · function

```
FIntPoint FViewport::GetRenderTargetTextureSizeXY() const
```

Возвращает результат GetSizeXY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–791

```
791 Возвращает GetSizeXY()
```

<a id="sym-1389161"></a>

## FViewport::AsSceneViewport

Source/Runtime/Engine/Public/UnrealClient.h, строка 794 · function

```
class:FSceneViewport * FViewport::AsSceneViewport()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 794–794

```
794 Возвращает nullptr
```

<a id="sym-1389162"></a>

## FViewport::Snapshot

Source/Runtime/Engine/Public/UnrealClient.h, строка 796 · prototype

```
TUniquePtr<FViewport> FViewport::Snapshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1389163"></a>

## FViewport::HighResScreenshot

Source/Runtime/Engine/Public/UnrealClient.h, строка 809 · prototype

```
void FViewport::HighResScreenshot()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358456)

Комментарий исходника

```
Take a high-resolution screenshot and save to disk.
```

<a id="sym-1389164"></a>

## FViewport::FHitProxyMap::FHitProxyMap

Source/Runtime/Engine/Public/UnrealClient.h, строка 817 · prototype

```
FViewport::FHitProxyMap::FHitProxyMap()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358484)

Комментарий исходника

```
Constructor
```

<a id="sym-1389165"></a>

## FViewport::FHitProxyMap::~FHitProxyMap

Source/Runtime/Engine/Public/UnrealClient.h, строка 820 · prototype

```
FViewport::FHitProxyMap::~FHitProxyMap()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358485)

Комментарий исходника

```
Destructor
```

<a id="sym-1389166"></a>

## FViewport::FHitProxyMap::Init

Source/Runtime/Engine/Public/UnrealClient.h, строка 823 · prototype

```
void FViewport::FHitProxyMap::Init(FRHICommandListBase & RHICmdList,uint32 NewSizeX,uint32 NewSizeY)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358486)

Комментарий исходника

```
Initializes the hit proxy map with the given dimensions.
```

<a id="sym-1389167"></a>

## FViewport::FHitProxyMap::Init

Source/Runtime/Engine/Public/UnrealClient.h, строка 826 · prototype

```
void FViewport::FHitProxyMap::Init(uint32 NewSizeX,uint32 NewSizeY)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358487)

<a id="sym-1389168"></a>

## FViewport::FHitProxyMap::Release

Source/Runtime/Engine/Public/UnrealClient.h, строка 829 · prototype

```
void FViewport::FHitProxyMap::Release()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358488)

Комментарий исходника

```
Releases the hit proxy resources.
```

<a id="sym-1389169"></a>

## FViewport::FHitProxyMap::Invalidate

Source/Runtime/Engine/Public/UnrealClient.h, строка 832 · prototype

```
void FViewport::FHitProxyMap::Invalidate()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358489)

Комментарий исходника

```
Invalidates the cached hit proxy map.
```

<a id="sym-1389170"></a>

## FViewport::FHitProxyMap::AddHitProxy

Source/Runtime/Engine/Public/UnrealClient.h, строка 835 · prototype

```
void FViewport::FHitProxyMap::AddHitProxy(HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358490)

Комментарий исходника

```
~ Begin FHitProxyConsumer Interface.
```

<a id="sym-1389171"></a>

## FViewport::FHitProxyMap::GetSizeXY

Source/Runtime/Engine/Public/UnrealClient.h, строка 838 · function

```
FIntPoint FViewport::FHitProxyMap::GetSizeXY() const
```

Возвращает результат FIntPoint с аргументами SizeX, SizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–838

```
838 Возвращает FIntPoint(SizeX, SizeY)
```

<a id="sym-1389172"></a>

## FViewport::FHitProxyMap::AddReferencedObjects

Source/Runtime/Engine/Public/UnrealClient.h, строка 841 · prototype

```
void FViewport::FHitProxyMap::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358491)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1389173"></a>

## FViewport::FHitProxyMap::GetReferencerName

Source/Runtime/Engine/Public/UnrealClient.h, строка 842 · prototype

```
FString FViewport::FHitProxyMap::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358492)

<a id="sym-1389174"></a>

## FViewport::FHitProxyMap::GetHitProxyTexture

Source/Runtime/Engine/Public/UnrealClient.h, строка 844 · function

```
const FTextureRHIRef & FViewport::FHitProxyMap::GetHitProxyTexture(void) const
```

Границы Ctags · строки 844–844

```
844 Возвращает RenderTargetTextureRHI
```

<a id="sym-1389175"></a>

## FViewport::FHitProxyMap::GetHitProxyCPUTexture

Source/Runtime/Engine/Public/UnrealClient.h, строка 845 · function

```
const FTextureRHIRef & FViewport::FHitProxyMap::GetHitProxyCPUTexture(void) const
```

Границы Ctags · строки 845–845

```
845 Возвращает HitProxyCPUTexture
```

<a id="sym-1389176"></a>

## FViewport::ReleaseRHI

Source/Runtime/Engine/Public/UnrealClient.h, строка 913 · prototype

```
void FViewport::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358479)

Комментарий исходника

```
~ Begin FRenderResource Interface.
```

<a id="sym-1389177"></a>

## FViewport::InitRHI

Source/Runtime/Engine/Public/UnrealClient.h, строка 914 · prototype

```
void FViewport::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358480)

<a id="sym-1389178"></a>

## IsCtrlDown

Source/Runtime/Engine/Public/UnrealClient.h, строка 918 · prototype

```
bool IsCtrlDown(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358481)

Комментарий исходника

```
Shortcuts for checking the state of both left&right variations of control keys.
```

<a id="sym-1389179"></a>

## IsShiftDown

Source/Runtime/Engine/Public/UnrealClient.h, строка 919 · prototype

```
bool IsShiftDown(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358482)

<a id="sym-1389180"></a>

## IsAltDown

Source/Runtime/Engine/Public/UnrealClient.h, строка 920 · prototype

```
bool IsAltDown(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358483)

<a id="sym-1389181"></a>

## GetViewportScreenShot

Source/Runtime/Engine/Public/UnrealClient.h, строка 922 · prototype

```
bool GetViewportScreenShot(FViewport * Viewport,TArray<FColor> & Bitmap,const FIntRect & ViewRect=FIntRect (),const FReadSurfaceDataFlags & ReadSurfaceFlags=FReadSurfaceDataFlags ())
```

[Разбор связанной реализации](symbols-1359.md#sym-1358497)

<a id="sym-1389182"></a>

## GetViewportScreenShotHDR

Source/Runtime/Engine/Public/UnrealClient.h, строка 923 · prototype

```
bool GetViewportScreenShotHDR(FViewport * Viewport,TArray<FLinearColor> & Bitmap,const FIntRect & ViewRect=FIntRect (),const FReadSurfaceDataFlags & ReadSurfaceFlags=FReadSurfaceDataFlags (RCM_MinMax))
```

[Разбор связанной реализации](symbols-1359.md#sym-1358498)

<a id="sym-1389183"></a>

## GetHighResScreenShotInput

Source/Runtime/Engine/Public/UnrealClient.h, строка 924 · prototype

```
bool GetHighResScreenShotInput(const TCHAR * Cmd,FOutputDevice & Ar,uint32 & OutXRes,uint32 & OutYRes,float & OutResMult,FIntRect & OutCaptureRegion,bool & OutShouldEnableMask,bool & OutDumpBufferVisualizationTargets,bool & OutCaptureHDR,FString & OutFilenameOverride,bool & OutUseDateTimeAsFileName)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358500)

<a id="sym-1389184"></a>

## AddStreamingViewInfo

Source/Runtime/Engine/Public/UnrealClient.h, строка 929 · prototype

```
void AddStreamingViewInfo(UWorld & World,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358459)

Комментарий исходника

```
Informs a world (and the streaming manager) that a view has been rendered within it during the current frame.
Must be called for asset streaming, and any other features that need to know "where is the scene being drawn from?"
```

<a id="sym-1389185"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/UnrealEngine.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEngine,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1389186"></a>

## FLocalPlayerIterator::GetCurrent

Source/Runtime/Engine/Public/UnrealEngine.h, строка 40 · function

```
void FLocalPlayerIterator::GetCurrent()
```

AST · строки 40–45

```
43 Цикл с условием — while( Iter && *Iter == NULL )
44   Операция — ++Iter
```

<a id="sym-1389187"></a>

## FLocalPlayerIterator::FLocalPlayerIterator

Source/Runtime/Engine/Public/UnrealEngine.h, строка 48 · function

```
FLocalPlayerIterator::FLocalPlayerIterator(UEngine * InEngine,class UWorld * InWorld)
```

AST · строки 48–52

```
49 Инициализирует — : Iter(InEngine->GetLocalPlayerIterator(InWorld))
51 Вызывает GetCurrent()
```

<a id="sym-1389188"></a>

## FLocalPlayerIterator::operator ++

Source/Runtime/Engine/Public/UnrealEngine.h, строка 54 · function

```
void FLocalPlayerIterator::operator ++()
```

AST · строки 54–58

```
56 Операция — ++Iter
57 Вызывает GetCurrent()
```

<a id="sym-1389189"></a>

## FLocalPlayerIterator::operator *

Source/Runtime/Engine/Public/UnrealEngine.h, строка 59 · function

```
ULocalPlayer * FLocalPlayerIterator::operator *() const
```

AST · строки 59–62

```
61 Возвращает *Iter
```

<a id="sym-1389190"></a>

## FLocalPlayerIterator::operator ->

Source/Runtime/Engine/Public/UnrealEngine.h, строка 63 · function

```
ULocalPlayer * FLocalPlayerIterator::operator ->() const
```

AST · строки 63–66

```
65 Возвращает *Iter
```

<a id="sym-1389191"></a>

## FLocalPlayerIterator::operator bool

Source/Runtime/Engine/Public/UnrealEngine.h, строка 67 · function

```
FLocalPlayerIterator::operator bool() const
```

Границы Ctags · строки 67–70

```
69 Возвращает (bool)Iter
```

<a id="sym-1389192"></a>

## TBasePlayerControllerIterator::TBasePlayerControllerIterator

Source/Runtime/Engine/Public/UnrealEngine.h, строка 105 · function

```
TBasePlayerControllerIterator::TBasePlayerControllerIterator(class UWorld * InWorld)
```

AST · строки 105–110

```
106 Инициализирует — : Iter(InWorld->GetPlayerControllerIterator())
108 Вызывает check(LocalOnly || InWorld->GetNetMode() != NM_Client)
109 Вызывает AdvanceCurrent()
```

<a id="sym-1389193"></a>

## TBasePlayerControllerIterator::operator ++

Source/Runtime/Engine/Public/UnrealEngine.h, строка 112 · function

```
void TBasePlayerControllerIterator::operator ++()
```

Передаёт управление Next без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Next()
```

<a id="sym-1389194"></a>

## TBasePlayerControllerIterator::operator *

Source/Runtime/Engine/Public/UnrealEngine.h, строка 116 · function

```
T * TBasePlayerControllerIterator::operator *() const
```

AST · строки 116–119

```
118 Возвращает Current
```

<a id="sym-1389195"></a>

## TBasePlayerControllerIterator::operator ->

Source/Runtime/Engine/Public/UnrealEngine.h, строка 120 · function

```
T * TBasePlayerControllerIterator::operator ->() const
```

AST · строки 120–123

```
122 Возвращает Current
```

<a id="sym-1389196"></a>

## TBasePlayerControllerIterator::operator bool

Source/Runtime/Engine/Public/UnrealEngine.h, строка 124 · function

```
TBasePlayerControllerIterator::operator bool() const
```

Границы Ctags · строки 124–127

```
126 Возвращает (Current!=NULL)
```

<a id="sym-1389197"></a>

## TBasePlayerControllerIterator::AdvanceCurrent

Source/Runtime/Engine/Public/UnrealEngine.h, строка 134 · function

```
void TBasePlayerControllerIterator::AdvanceCurrent()
```

AST · строки 134–145

```
137 Записывает в Current значение Iter ? Cast<T>(*Iter) : nullptr
140 Цикл с условием — while(Iter && (!Current || (LocalOnly && !Current->IsLocalController())))
142   Операция — ++Iter
143   Записывает в Current значение Iter ? Cast<T>(*Iter) : nullptr
```

<a id="sym-1389198"></a>

## TBasePlayerControllerIterator::Next

Source/Runtime/Engine/Public/UnrealEngine.h, строка 147 · function

```
void TBasePlayerControllerIterator::Next()
```

AST · строки 147–154

```
150 Операция — ++Iter
153 Вызывает AdvanceCurrent()
```

<a id="sym-1389199"></a>

## FTickStats::operator ()

Source/Runtime/Engine/Public/UnrealEngine.h, строка 190 · function

```
bool FTickStats::operator ()(const FTickStats & A,const FTickStats & B) const
```

AST · строки 190–193

```
192 Возвращает (B.TotalTime < A.TotalTime)
```

<a id="sym-1389200"></a>

## FDetailedTickStats::FDetailedTickStats

Source/Runtime/Engine/Public/UnrealEngine.h, строка 202 · prototype

```
FDetailedTickStats::FDetailedTickStats(int32 InNumClassesToReport,float InTimeBetweenLogDumps,float InMinTimeBetweenLogDumps,float InTimesToReport,const TCHAR * InOperationPerformed)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332096)

Комментарий исходника

```
Constructor, initializing all members.
```

<a id="sym-1389201"></a>

## FDetailedTickStats::~FDetailedTickStats

Source/Runtime/Engine/Public/UnrealEngine.h, строка 205 · prototype

```
FDetailedTickStats::~FDetailedTickStats()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332097)

Комментарий исходника

```
Destructor
```

<a id="sym-1389202"></a>

## FDetailedTickStats::BeginObject

Source/Runtime/Engine/Public/UnrealEngine.h, строка 214 · prototype

```
bool FDetailedTickStats::BeginObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332098)

Комментарий исходника

```
Starts tracking an object and returns whether it's a recursive call or not. If it is recursive
the function will return false and EndObject should not be called on the object.

@param	Object		Object to track
@return	false if object is already tracked and EndObject should NOT be called, true otherwise
```

<a id="sym-1389203"></a>

## FDetailedTickStats::EndObject

Source/Runtime/Engine/Public/UnrealEngine.h, строка 223 · prototype

```
void FDetailedTickStats::EndObject(UObject * Object,float DeltaTime,bool bForSummary)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332099)

Комментарий исходника

```
Finishes tracking the object and updates the time spent.

@param	Object		Object to track
@param	DeltaTime	Time we've been tracking it
@param   bForSummary Object should be used for high level summary
```

<a id="sym-1389204"></a>

## FDetailedTickStats::Reset

Source/Runtime/Engine/Public/UnrealEngine.h, строка 228 · prototype

```
void FDetailedTickStats::Reset()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332100)

Комментарий исходника

```
Reset stats to clean slate.
```

<a id="sym-1389205"></a>

## FDetailedTickStats::DumpStats

Source/Runtime/Engine/Public/UnrealEngine.h, строка 233 · prototype

```
void FDetailedTickStats::DumpStats()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332101)

Комментарий исходника

```
Dump gathered stats informatoin to the log.
```

<a id="sym-1389206"></a>

## FDetailedTickStats::OnPreGarbageCollect

Source/Runtime/Engine/Public/UnrealEngine.h, строка 238 · function

```
void FDetailedTickStats::OnPreGarbageCollect()
```

AST · строки 238–242

```
240 Операция — GCIndex++
241 Вызывает check(ObjectsInFlight.Num() == 0)
```

<a id="sym-1389207"></a>

## FScopedDetailTickStats::FScopedDetailTickStats

Source/Runtime/Engine/Public/UnrealEngine.h, строка 278 · prototype

```
FScopedDetailTickStats::FScopedDetailTickStats(FDetailedTickStats & InDetailedTickStats,UObject * ObjectToTrack)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332102)

Комментарий исходника

```
Constructor, keeping track of object and start time.
```

<a id="sym-1389208"></a>

## FScopedDetailTickStats::~FScopedDetailTickStats

Source/Runtime/Engine/Public/UnrealEngine.h, строка 283 · prototype

```
FScopedDetailTickStats::~FScopedDetailTickStats()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332103)

Комментарий исходника

```
Destructor, calculating delta time and updating global helper.
```

<a id="sym-1389209"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/UnrealEngine.h, строка 304 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSwitchWorldForPIE,bool,UWorld *)
```

Явное объявление · строки 304–304

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSwitchWorldForPIE,bool,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1389210"></a>

## FScopedConditionalWorldSwitcher::FScopedConditionalWorldSwitcher

Source/Runtime/Engine/Public/UnrealEngine.h, строка 315 · prototype

```
FScopedConditionalWorldSwitcher::FScopedConditionalWorldSwitcher(class FViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389214)

Комментарий исходника

```
Use the viewport to figure out what world to set temporarily
```

<a id="sym-1389211"></a>

## FScopedConditionalWorldSwitcher::FScopedConditionalWorldSwitcher

Source/Runtime/Engine/Public/UnrealEngine.h, строка 318 · prototype

```
FScopedConditionalWorldSwitcher::FScopedConditionalWorldSwitcher(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358980)

Комментарий исходника

```
Explicitly set to the specific world
```

<a id="sym-1389212"></a>

## FScopedConditionalWorldSwitcher::~FScopedConditionalWorldSwitcher

Source/Runtime/Engine/Public/UnrealEngine.h, строка 321 · prototype

```
FScopedConditionalWorldSwitcher::~FScopedConditionalWorldSwitcher()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358982)

Комментарий исходника

```
Resets back to initial world
```

<a id="sym-1389213"></a>

## FScopedConditionalWorldSwitcher::ConditionalSwitchWorld

Source/Runtime/Engine/Public/UnrealEngine.h, строка 327 · prototype

```
void FScopedConditionalWorldSwitcher::ConditionalSwitchWorld(class FViewportClient * InViewportClient,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358981)

Комментарий исходника

```
Called by constructors to do actual switch
```

<a id="sym-1389214"></a>

## FScopedConditionalWorldSwitcher::FScopedConditionalWorldSwitcher

Source/Runtime/Engine/Public/UnrealEngine.h, строка 340 · function

```
FScopedConditionalWorldSwitcher::FScopedConditionalWorldSwitcher(class FViewportClient * InViewportClient)
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-1389215"></a>

## FScopedConditionalWorldSwitcher::FScopedConditionalWorldSwitcher

Source/Runtime/Engine/Public/UnrealEngine.h, строка 341 · function

```
FScopedConditionalWorldSwitcher::FScopedConditionalWorldSwitcher(UWorld * InWorld)
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-1389216"></a>

## FScopedConditionalWorldSwitcher::~FScopedConditionalWorldSwitcher

Source/Runtime/Engine/Public/UnrealEngine.h, строка 342 · prototype

```
FScopedConditionalWorldSwitcher::~FScopedConditionalWorldSwitcher()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358982)

<a id="sym-1389217"></a>

## appGetStartupMap

Source/Runtime/Engine/Public/UnrealEngine.h, строка 358 · prototype

```
FString appGetStartupMap(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358978)

Комментарий исходника

```
This function will look at the given command line and see if we have passed in a map to load.
If we have then use that.
If we have not then use the DefaultMap which is stored in the Engine.ini

@see UGameEngine::Init() for this method of getting the correct start up map

@param CommandLine Commandline to use to get startup map (NULL or "" will return default startup map)

@return Name of the startup map without an extension (so can be used as a package name)
```

<a id="sym-1389218"></a>

## CalculateFPSTimings

Source/Runtime/Engine/Public/UnrealEngine.h, строка 361 · prototype

```
void CalculateFPSTimings()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358542)

Комментарий исходника

```
Calculate the average frame time by using the stats system.
```

<a id="sym-1389219"></a>

## GetStatsFont

Source/Runtime/Engine/Public/UnrealEngine.h, строка 365 · prototype

```
UFont * GetStatsFont()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358976)

Комментарий исходника

```
@return The font to use for rendering stats display.
```

<a id="sym-1389220"></a>

## FFrameEndSync::Sync

Source/Runtime/Engine/Public/UnrealEngine.h, строка 379 · prototype

```
void FFrameEndSync::Sync(bool bFullSync=false)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358977)

Комментарий исходника

```
Syncs the game thread based on progress throughout the rendering pipeline
@param bFullSync - when true, blocks the caller until all rendering work is completed,
otherwise only blocks until the N - m frame has completed, where m is driven by various config.
```

<a id="sym-1389221"></a>

## IEngineLoop::Init

Source/Runtime/Engine/Public/UnrealEngine.h, строка 387 · prototype

```
int32 IEngineLoop::Init()
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389222"></a>

## IEngineLoop::Tick

Source/Runtime/Engine/Public/UnrealEngine.h, строка 389 · prototype

```
void IEngineLoop::Tick()
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389223"></a>

## IEngineLoop::ClearPendingCleanupObjects

Source/Runtime/Engine/Public/UnrealEngine.h, строка 392 · prototype

```
void IEngineLoop::ClearPendingCleanupObjects()
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389224"></a>

## FCachedSystemScalabilityCVars::CalculateFieldOfViewDistanceScale

Source/Runtime/Engine/Public/UnrealEngine.h, строка 414 · function

```
float FCachedSystemScalabilityCVars::CalculateFieldOfViewDistanceScale(const float FieldOfView) const
```

AST · строки 414–424

```
416 Если (!FMath::IsNearlyEqual(FieldOfViewMaxAngleScale, FieldOfViewMinAngleScale))
418   Объявляет — float ClampedFoV = FMath::Clamp(FieldOfView, FieldOfViewMinAngle, FieldOfViewMaxAngle);
419   Записывает в ClampedFoV значение (ClampedFoV - FieldOfViewMinAngle) / (FieldOfViewMaxAngle - FieldOfViewMinAngle)
420   Возвращает FMath::Lerp<float>(FieldOfViewMinAngleScale, FieldOfViewMaxAngleScale, ClampedFoV)
423 Возвращает FieldOfViewMaxAngleScale
```

<a id="sym-1389225"></a>

## FCachedSystemScalabilityCVars::FCachedSystemScalabilityCVars

Source/Runtime/Engine/Public/UnrealEngine.h, строка 426 · prototype

```
FCachedSystemScalabilityCVars::FCachedSystemScalabilityCVars()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358544)

<a id="sym-1389226"></a>

## FCachedSystemScalabilityCVars::operator ==

Source/Runtime/Engine/Public/UnrealEngine.h, строка 428 · prototype

```
bool FCachedSystemScalabilityCVars::operator ==(const FCachedSystemScalabilityCVars & Other) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358545)

<a id="sym-1389227"></a>

## AllowHighQualityLightmaps

Source/Runtime/Engine/Public/UnrealEngine.h, строка 443 · prototype

```
bool AllowHighQualityLightmaps(const FStaticFeatureLevel FeatureLevel)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359177)

<a id="sym-1389228"></a>

## GetCachedScalabilityCVars

Source/Runtime/Engine/Public/UnrealEngine.h, строка 445 · prototype

```
const FCachedSystemScalabilityCVars & GetCachedScalabilityCVars()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358543)

<a id="sym-1389229"></a>

## FSystemResolution::SetMonitorIndex

Source/Runtime/Engine/Public/UnrealEngine.h, строка 455 · prototype

```
void FSystemResolution::SetMonitorIndex(int32 MonitorIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359178)

<a id="sym-1389230"></a>

## FSystemResolution::RequestResolutionChange

Source/Runtime/Engine/Public/UnrealEngine.h, строка 460 · prototype

```
void FSystemResolution::RequestResolutionChange(int32 InResX,int32 InResY,EWindowMode::Type InWindowMode)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359179)

Комментарий исходника

```
Helper function for changing system resolution via the r.setres console command
This function will set r.setres, which will trigger a resolution change later on
when the console variable sinks are called
```

<a id="sym-1389231"></a>

## FSystemResolution::ForceRefresh

Source/Runtime/Engine/Public/UnrealEngine.h, строка 462 · prototype

```
void FSystemResolution::ForceRefresh()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359180)

<a id="sym-1389232"></a>

## UpdatePlayInEditorWorldDebugString

Source/Runtime/Engine/Public/UnrealEngine.h, строка 476 · prototype

```
void UpdatePlayInEditorWorldDebugString(const FWorldContext * WorldContext)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358538)

Комментарий исходника

```
Update the debugging aid GPlayInEditorContextString based on the current world context (does nothing in WITH_EDITOR=0 builds)
```

<a id="sym-1389233"></a>

## GetDebugStringForWorld

Source/Runtime/Engine/Public/UnrealEngine.h, строка 479 · prototype

```
FString GetDebugStringForWorld(const UWorld * World)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358537)

Комментарий исходника

```
Returns the Debug string for a given world (Standalone, Listen Server, Client #, etc)
```

<a id="sym-1389234"></a>

## FTemporaryPlayInEditorIDOverride::FTemporaryPlayInEditorIDOverride

Source/Runtime/Engine/Public/UnrealEngine.h, строка 485 · prototype

```
FTemporaryPlayInEditorIDOverride::FTemporaryPlayInEditorIDOverride(int32 NewOverrideID)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358539)

<a id="sym-1389235"></a>

## FTemporaryPlayInEditorIDOverride::~FTemporaryPlayInEditorIDOverride

Source/Runtime/Engine/Public/UnrealEngine.h, строка 486 · prototype

```
FTemporaryPlayInEditorIDOverride::~FTemporaryPlayInEditorIDOverride()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358540)

<a id="sym-1389236"></a>

## FTemporaryPlayInEditorIDOverride::SetID

Source/Runtime/Engine/Public/UnrealEngine.h, строка 491 · prototype

```
void FTemporaryPlayInEditorIDOverride::SetID(int32 NewID)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358541)

<a id="sym-1389237"></a>

## FExportObjectInnerContext::FExportObjectInnerContext

Source/Runtime/Engine/Public/UnrealExporter.h, строка 29 · prototype

```
FExportObjectInnerContext::FExportObjectInnerContext()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359261)

Комментарий исходника

```
Creates the map from objects to their direct inners.
```

<a id="sym-1389238"></a>

## FExportObjectInnerContext::FExportObjectInnerContext

Source/Runtime/Engine/Public/UnrealExporter.h, строка 35 · prototype

```
FExportObjectInnerContext::FExportObjectInnerContext(const TArray<UObject * > & ObjsToIgnore)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359262)

Комментарий исходника

```
Creates the map from objects to their direct inners.
@param	ObjsToIgnore	An array of objects that should NOT be put in the list
```

<a id="sym-1389239"></a>

## FExportObjectInnerContext::FExportObjectInnerContext

Source/Runtime/Engine/Public/UnrealExporter.h, строка 38 · function

```
FExportObjectInnerContext::FExportObjectInnerContext(const bool bIgnoredValue)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1389240"></a>

## FExportObjectInnerContext::~FExportObjectInnerContext

Source/Runtime/Engine/Public/UnrealExporter.h, строка 40 · prototype

```
FExportObjectInnerContext::~FExportObjectInnerContext()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389241"></a>

## FExportObjectInnerContext::GetObjectNumber

Source/Runtime/Engine/Public/UnrealExporter.h, строка 41 · function

```
int32 FExportObjectInnerContext::GetObjectNumber() const
```

AST · строки 41–41

```
41 Возвращает 0
```

<a id="sym-1389242"></a>

## FExportObjectInnerContext::AddObjectToInnerMap

Source/Runtime/Engine/Public/UnrealExporter.h, строка 52 · prototype

```
void FExportObjectInnerContext::AddObjectToInnerMap(UObject * InObject)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359263)

<a id="sym-1389243"></a>

## FExportObjectInnerContext::GetObjectInners

Source/Runtime/Engine/Public/UnrealExporter.h, строка 60 · function

```
const TArray<UObject * > * FExportObjectInnerContext::GetObjectInners(UObject * InObj) const
```

Возвращает результат ObjectToInnerMap.Find с аргументами InObj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает ObjectToInnerMap.Find(InObj)
```

<a id="sym-1389244"></a>

## FExportObjectInnerContext::IsObjectSelected

Source/Runtime/Engine/Public/UnrealExporter.h, строка 68 · prototype

```
bool FExportObjectInnerContext::IsObjectSelected(const UObject * InObj) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359264)

Комментарий исходника

```
Should the given object be considered selected by the current export?
```

<a id="sym-1389245"></a>

## FSelectedActorExportObjectInnerContext::FSelectedActorExportObjectInnerContext

Source/Runtime/Engine/Public/UnrealExporter.h, строка 75 · prototype

```
FSelectedActorExportObjectInnerContext::FSelectedActorExportObjectInnerContext()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359279)

<a id="sym-1389246"></a>

## FSelectedActorExportObjectInnerContext::FSelectedActorExportObjectInnerContext

Source/Runtime/Engine/Public/UnrealExporter.h, строка 76 · prototype

```
FSelectedActorExportObjectInnerContext::FSelectedActorExportObjectInnerContext(const TArray<AActor * > InSelectedActors)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359280)

<a id="sym-1389247"></a>

## FSelectedActorExportObjectInnerContext::IsObjectSelected

Source/Runtime/Engine/Public/UnrealExporter.h, строка 78 · prototype

```
bool FSelectedActorExportObjectInnerContext::IsObjectSelected(const UObject * InObj) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359281)

<a id="sym-1389248"></a>

## FSelectedActorExportObjectInnerContext::GetObjectNumber

Source/Runtime/Engine/Public/UnrealExporter.h, строка 79 · function

```
int32 FSelectedActorExportObjectInnerContext::GetObjectNumber() const
```

Возвращает результат SelectedActors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает SelectedActors.Num()
```

<a id="sym-1389249"></a>

## FSelectedActorExportObjectInnerContext::AddSelectedActor

Source/Runtime/Engine/Public/UnrealExporter.h, строка 82 · prototype

```
void FSelectedActorExportObjectInnerContext::AddSelectedActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359282)

<a id="sym-1389250"></a>

## ExportProperties

Source/Runtime/Engine/Public/UnrealExporter.h, строка 103 · prototype

```
void ExportProperties(const class FExportObjectInnerContext * Context,FOutputDevice & Out,UClass * ObjectClass,uint8 * Object,int32 Indent,UClass * DiffClass,uint8 * Diff,UObject * Parent,uint32 PortFlags=0,UObject * ExportRootScope=NULL)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359274)

Комментарий исходника

```
Exports the property values for the specified object as text to the output device.

@param	Context			Context from which the set of 'inner' objects is extracted.  If NULL, an object iterator will be used.
@param	Out				the output device to send the exported text to
@param	ObjectClass		the class of the object to dump properties for
@param	Object			the address of the object to dump properties for
@param	Indent			number of spaces to prepend to each line of output
@param	DiffClass		the class to use for comparing property values when delta export is desired.
@param	Diff			the address of the object to use for determining whether a property value should be exported.  If the value in Object matches the corresponding
						value in Diff, it is not exported.  Specify NULL to export all properties.
@param	Parent			the UObject corresponding to Object
@param	PortFlags		flags used for modifying the output and/or behavior of the export
@param	ExportRootScope	The scope to create relative paths from, if the PPF_ExportsNotFullyQualified flag is passed in.  If NULL, the package containing the object will be used instead.
```

<a id="sym-1389251"></a>

## DumpComponents

Source/Runtime/Engine/Public/UnrealExporter.h, строка 109 · prototype

```
void DumpComponents(UObject * Object)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359275)

Комментарий исходника

```
Debug spew for components
@param Object object to dump component spew for
```

<a id="sym-1389252"></a>

## DumpComponentsToString

Source/Runtime/Engine/Public/UnrealExporter.h, строка 112 · prototype

```
FString DumpComponentsToString(UObject * Object)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359276)

Комментарий исходника

```
Debug spew for object's components, returned as an FString.
```

<a id="sym-1389253"></a>

## DumpObject

Source/Runtime/Engine/Public/UnrealExporter.h, строка 119 · prototype

```
void DumpObject(const TCHAR * Label,UObject * Object)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359277)

Комментарий исходника

```
Debug spew for an object
@param Label header line for spew
@param Object object to dump component spew for
```

<a id="sym-1389254"></a>

## DumpObjectToString

Source/Runtime/Engine/Public/UnrealExporter.h, строка 122 · prototype

```
FString DumpObjectToString(UObject * Object)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359278)

Комментарий исходника

```
Debug spew for an object, returned as an FString.
```

<a id="sym-1389255"></a>

## FUpdateTextureShaderBase::FUpdateTextureShaderBase

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 24 · function

```
FUpdateTextureShaderBase::FUpdateTextureShaderBase()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1389256"></a>

## FUpdateTextureShaderBase::FUpdateTextureShaderBase

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 25 · function

```
FUpdateTextureShaderBase::FUpdateTextureShaderBase(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 25–28

```
26 Инициализирует — : FGlobalShader(Initializer)
27 Пустое тело функции.
```

<a id="sym-1389257"></a>

## FUpdateTextureShaderBase::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 30 · function

```
void FUpdateTextureShaderBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 30–38

```
32 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
34 Если (FDataDrivenShaderPlatformInfo::GetRequiresBindfulUtilityShaders(Parameters.Platform))
36   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceBindful)
```

<a id="sym-1389258"></a>

## FUpdateTexture2DSubresourceCS::FUpdateTexture2DSubresourceCS

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 45 · function

```
FUpdateTexture2DSubresourceCS::FUpdateTexture2DSubresourceCS()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1389259"></a>

## FUpdateTexture2DSubresourceCS::FUpdateTexture2DSubresourceCS

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 46 · function

```
FUpdateTexture2DSubresourceCS::FUpdateTexture2DSubresourceCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 46–53

```
47 Инициализирует — : FUpdateTextureShaderBase( Initializer )
49 Вызывает SrcPosPitchParameter.Bind(Initializer.ParameterMap, TEXT("TSrcPosPitch"), SPF_Mandatory)
50 Вызывает SrcBuffer.Bind(Initializer.ParameterMap, TEXT("TSrcBuffer"), SPF_Mandatory)
51 Вызывает DestPosSizeParameter.Bind(Initializer.ParameterMap, TEXT("TDestPosSize"), SPF_Mandatory)
52 Вызывает DestTexture.Bind(Initializer.ParameterMap, TEXT("TDestTexture"), SPF_Mandatory)
```

<a id="sym-1389260"></a>

## FUpdateTexture2DSubresourceCS::GetSourceFilename

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 55 · function

```
const TCHAR * FUpdateTexture2DSubresourceCS::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Engine/Private/UpdateTextureShaders.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает TEXT("/Engine/Private/UpdateTextureShaders.usf")
```

<a id="sym-1389261"></a>

## FUpdateTexture2DSubresourceCS::GetFunctionName

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 56 · function

```
const TCHAR * FUpdateTexture2DSubresourceCS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "TUpdateTexture2DSubresourceCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает TEXT("TUpdateTexture2DSubresourceCS")
```

<a id="sym-1389262"></a>

## FUpdateTexture2DSubresourceCS::SetParameters

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 60 · function

```
void FUpdateTexture2DSubresourceCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FUpdateTextureRegion2D & UpdateRegionInBlocks,uint32 SrcElementPitch)
```

AST · строки 60–73

```
62 Объявляет — const uint32 DstPosSize[4] = { UpdateRegionInBlocks.DestX, UpdateRegionInBlocks.DestY, UpdateRegionInBlocks.Width, UpdateRegionInBlocks.Height };
69 Объявляет — FIntVector SrcPosPitch(UpdateRegionInBlocks.SrcX, UpdateRegionInBlocks.SrcY, SrcElementPitch);
71 Вызывает SetShaderValue(BatchedParameters, DestPosSizeParameter, DstPosSize)
72 Вызывает SetShaderValue(BatchedParameters, SrcPosPitchParameter, SrcPosPitch)
```

<a id="sym-1389263"></a>

## FUpdateTexture2DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 75 · prototype

```
FUpdateTexture2DSubresourceCS::LAYOUT_FIELD(FShaderParameter,SrcPosPitchParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389264"></a>

## FUpdateTexture2DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 76 · prototype

```
FUpdateTexture2DSubresourceCS::LAYOUT_FIELD(FShaderResourceParameter,SrcBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389265"></a>

## FUpdateTexture2DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 77 · prototype

```
FUpdateTexture2DSubresourceCS::LAYOUT_FIELD(FShaderParameter,DestPosSizeParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389266"></a>

## FUpdateTexture2DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 78 · prototype

```
FUpdateTexture2DSubresourceCS::LAYOUT_FIELD(FShaderResourceParameter,DestTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389267"></a>

## FUpdateTexture2DSubresourceCS::SelectShader

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 80 · prototype

```
TShaderRef<FUpdateTexture2DSubresourceCS> FUpdateTexture2DSubresourceCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,EUpdateTextureValueType ValueType)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389273)

<a id="sym-1389268"></a>

## FUpdateTexture2DSubresourceCS::SelectShader

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 84 · prototype

```
TShaderRef<FUpdateTexture2DSubresourceCS> FUpdateTexture2DSubresourceCS::SelectShader(FGlobalShaderMap * GlobalShaderMap)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389272)

<a id="sym-1389269"></a>

## TUpdateTexture2DSubresourceCS::TUpdateTexture2DSubresourceCS

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 92 · function

```
TUpdateTexture2DSubresourceCS::TUpdateTexture2DSubresourceCS()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1389270"></a>

## TUpdateTexture2DSubresourceCS::TUpdateTexture2DSubresourceCS

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 93 · function

```
TUpdateTexture2DSubresourceCS::TUpdateTexture2DSubresourceCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 93–95

```
94 Инициализирует — : FUpdateTexture2DSubresourceCS(Initializer)
95 Пустое тело функции.
```

<a id="sym-1389271"></a>

## TUpdateTexture2DSubresourceCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 97 · function

```
void TUpdateTexture2DSubresourceCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 97–109

```
99 Вызывает FUpdateTexture2DSubresourceCS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
101 Объявляет — const TCHAR* Type = nullptr;
102 Выбор ветви — switch (ValueType)
104   Ветка default
104     Вызывает checkNoEntry()
105   Ветка EUpdateTextureValueType::Float
105     Вызывает OutEnvironment.SetDefine(TEXT("COMPONENT_TYPE"), TEXT("float4"))
105     Выходит из ближайшего цикла или switch — break;
106   Ветка EUpdateTextureValueType::Int32
106     Вызывает OutEnvironment.SetDefine(TEXT("COMPONENT_TYPE"), TEXT("int4"))
106     Выходит из ближайшего цикла или switch — break;
107   Ветка EUpdateTextureValueType::Uint32
107     Вызывает OutEnvironment.SetDefine(TEXT("COMPONENT_TYPE"), TEXT("uint4"))
107     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1389272"></a>

## FUpdateTexture2DSubresourceCS::SelectShader

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 113 · function

```
TShaderRef<FUpdateTexture2DSubresourceCS> FUpdateTexture2DSubresourceCS::SelectShader(FGlobalShaderMap * GlobalShaderMap)
```

AST · строки 113–117

```
115 Объявляет — TShaderRef<ShaderType> Shader = GlobalShaderMap->GetShader<ShaderType>();
116 Возвращает Shader
```

<a id="sym-1389273"></a>

## FUpdateTexture2DSubresourceCS::SelectShader

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 119 · function

```
TShaderRef<FUpdateTexture2DSubresourceCS> FUpdateTexture2DSubresourceCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,EUpdateTextureValueType ValueType)
```

AST · строки 119–128

```
121 Выбор ветви — switch (ValueType)
123   Ветка default
123     Вызывает checkNoEntry()
124   Ветка EUpdateTextureValueType::Float
124     Возвращает FUpdateTexture2DSubresourceCS::SelectShader<TUpdateTexture2DSubresourceCS<EUpdateTextureValueType::Float>>(GlobalShaderMap)
125   Ветка EUpdateTextureValueType::Int32
125     Возвращает FUpdateTexture2DSubresourceCS::SelectShader<TUpdateTexture2DSubresourceCS<EUpdateTextureValueType::Int32>>(GlobalShaderMap)
126   Ветка EUpdateTextureValueType::Uint32
126     Возвращает FUpdateTexture2DSubresourceCS::SelectShader<TUpdateTexture2DSubresourceCS<EUpdateTextureValueType::Uint32>>(GlobalShaderMap)
```

<a id="sym-1389274"></a>

## FUpdateTexture3DSubresourceCS::FUpdateTexture3DSubresourceCS

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 134 · function

```
FUpdateTexture3DSubresourceCS::FUpdateTexture3DSubresourceCS()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1389275"></a>

## FUpdateTexture3DSubresourceCS::FUpdateTexture3DSubresourceCS

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 135 · function

```
FUpdateTexture3DSubresourceCS::FUpdateTexture3DSubresourceCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 135–147

```
136 Инициализирует — : FUpdateTextureShaderBase(Initializer)
138 Вызывает SrcPitchParameter.Bind(Initializer.ParameterMap, TEXT("SrcPitch"), SPF_Mandatory)
139 Вызывает SrcDepthPitchParameter.Bind(Initializer.ParameterMap, TEXT("SrcDepthPitch"), SPF_Mandatory)
141 Вызывает SrcBuffer.Bind(Initializer.ParameterMap, TEXT("SrcBuffer"), SPF_Mandatory)
143 Вызывает DestPosParameter.Bind(Initializer.ParameterMap, TEXT("DestPos"), SPF_Mandatory)
144 Вызывает DestSizeParameter.Bind(Initializer.ParameterMap, TEXT("DestSize"), SPF_Mandatory)
146 Вызывает DestTexture3D.Bind(Initializer.ParameterMap, TEXT("DestTexture3D"), SPF_Mandatory)
```

<a id="sym-1389276"></a>

## FUpdateTexture3DSubresourceCS::GetSourceFilename

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 149 · function

```
const TCHAR * FUpdateTexture3DSubresourceCS::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Engine/Private/UpdateTextureShaders.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает TEXT("/Engine/Private/UpdateTextureShaders.usf")
```

<a id="sym-1389277"></a>

## FUpdateTexture3DSubresourceCS::GetFunctionName

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 151 · function

```
const TCHAR * FUpdateTexture3DSubresourceCS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "UpdateTexture3DSubresourceCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает TEXT("UpdateTexture3DSubresourceCS")
```

<a id="sym-1389278"></a>

## FUpdateTexture3DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 153 · prototype

```
FUpdateTexture3DSubresourceCS::LAYOUT_FIELD(FShaderParameter,SrcPitchParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389279"></a>

## FUpdateTexture3DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 154 · prototype

```
FUpdateTexture3DSubresourceCS::LAYOUT_FIELD(FShaderParameter,SrcDepthPitchParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389280"></a>

## FUpdateTexture3DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 155 · prototype

```
FUpdateTexture3DSubresourceCS::LAYOUT_FIELD(FShaderResourceParameter,SrcBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389281"></a>

## FUpdateTexture3DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 157 · prototype

```
FUpdateTexture3DSubresourceCS::LAYOUT_FIELD(FShaderParameter,DestPosParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389282"></a>

## FUpdateTexture3DSubresourceCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 158 · prototype

```
FUpdateTexture3DSubresourceCS::LAYOUT_FIELD(FShaderParameter,DestSizeParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389283"></a>

## TCopyDataCS::TCopyDataCS

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 168 · function

```
TCopyDataCS::TCopyDataCS()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1389284"></a>

## TCopyDataCS::TCopyDataCS

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 169 · function

```
TCopyDataCS::TCopyDataCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 169–174

```
170 Инициализирует — : FUpdateTextureShaderBase(Initializer)
172 Вызывает SrcBuffer.Bind(Initializer.ParameterMap, TEXT("SrcCopyBuffer"), SPF_Mandatory)
173 Вызывает DestBuffer.Bind(Initializer.ParameterMap, TEXT("DestBuffer"), SPF_Mandatory)
```

<a id="sym-1389285"></a>

## TCopyDataCS::GetSourceFilename

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 176 · function

```
const TCHAR * TCopyDataCS::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Engine/Private/UpdateTextureShaders.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает TEXT("/Engine/Private/UpdateTextureShaders.usf")
```

<a id="sym-1389286"></a>

## TCopyDataCS::GetFunctionName

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 178 · function

```
const TCHAR * TCopyDataCS::GetFunctionName()
```

AST · строки 178–186

```
180 Выбор ветви — switch (ElementsPerThread)
182   Ветка 1u
182     Возвращает TEXT("CopyData1CS")
182     Выходит из ближайшего цикла или switch — break;
183   Ветка 2u
183     Возвращает TEXT("CopyData2CS")
183     Выходит из ближайшего цикла или switch — break;
185 Возвращает nullptr
```

<a id="sym-1389287"></a>

## TCopyDataCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 188 · prototype

```
TCopyDataCS::LAYOUT_FIELD(FShaderResourceParameter,SrcBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389288"></a>

## TCopyDataCS::LAYOUT_FIELD

Source/Runtime/Engine/Public/UpdateTextureShaders.h, строка 189 · prototype

```
TCopyDataCS::LAYOUT_FIELD(FShaderResourceParameter,DestBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389289"></a>

## FUserActivityTracking::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/UserActivityTracking.h, строка 11 · prototype

```
FUserActivityTracking::DECLARE_MULTICAST_DELEGATE_OneParam(FOnActivityChanged,const FUserActivity &)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActivityChanged,const FUserActivity &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1389290"></a>

## FUserActivityTracking::SetContextFilter

Source/Runtime/Engine/Public/UserActivityTracking.h, строка 13 · prototype

```
void FUserActivityTracking::SetContextFilter(EUserActivityContext InContext)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359306)

<a id="sym-1389291"></a>

## FUserActivityTracking::SetActivity

Source/Runtime/Engine/Public/UserActivityTracking.h, строка 14 · prototype

```
void FUserActivityTracking::SetActivity(const FUserActivity & InUserActivity)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359307)

<a id="sym-1389292"></a>

## FUserActivityTracking::GetUserActivity

Source/Runtime/Engine/Public/UserActivityTracking.h, строка 15 · function

```
const FUserActivity & FUserActivityTracking::GetUserActivity()
```

Границы Ctags · строки 15–15

```
15 Возвращает UserActivity
```

<a id="sym-1389293"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/Engine/Public/VT/RuntimeVirtualTextureEnum.h, строка 53 · prototype

```
ENUM_RANGE_BY_COUNT(ERuntimeVirtualTextureMaterialType,ERuntimeVirtualTextureMaterialType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1389294"></a>

## VirtualTextureScalability::GetMaxUploadsPerFrame

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 10 · prototype

```
int32 VirtualTextureScalability::GetMaxUploadsPerFrame()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360144)

Комментарий исходника

```
Get max upload rate to virtual textures.
```

<a id="sym-1389295"></a>

## VirtualTextureScalability::GetMaxUploadsPerFrameForStreamingVT

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 12 · prototype

```
int32 VirtualTextureScalability::GetMaxUploadsPerFrameForStreamingVT()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360145)

Комментарий исходника

```
Get max upload rate to streaming virtual textures. May return 0 which means SVTs aren't budgeted separately.
```

<a id="sym-1389296"></a>

## VirtualTextureScalability::GetMaxPagesProducedPerFrame

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 14 · prototype

```
int32 VirtualTextureScalability::GetMaxPagesProducedPerFrame()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360146)

Комментарий исходника

```
Get max produce rate to virtual textures.
```

<a id="sym-1389297"></a>

## VirtualTextureScalability::GetMaxContinuousUpdatesPerFrame

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 16 · prototype

```
int32 VirtualTextureScalability::GetMaxContinuousUpdatesPerFrame()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360147)

Комментарий исходника

```
Get max update rate of already mapped virtual texture pages.
```

<a id="sym-1389298"></a>

## VirtualTextureScalability::GetMaxGatherTimePerFrame

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 18 · prototype

```
float VirtualTextureScalability::GetMaxGatherTimePerFrame()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360148)

Комментарий исходника

```
Get max time in seconds to spend in a single time slice of the gather page requests task.
```

<a id="sym-1389299"></a>

## VirtualTextureScalability::GetMaxSubmitTimePerFrame

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 20 · prototype

```
float VirtualTextureScalability::GetMaxSubmitTimePerFrame()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360149)

Комментарий исходника

```
Get max time in seconds to spend in a single time slice of the submit page requests task.
```

<a id="sym-1389300"></a>

## VirtualTextureScalability::GetMaxAllocatedVTReleasedPerFrame

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 22 · prototype

```
int32 VirtualTextureScalability::GetMaxAllocatedVTReleasedPerFrame()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360150)

Комментарий исходника

```
Get max allocated virtual textures to release per frame.
```

<a id="sym-1389301"></a>

## VirtualTextureScalability::GetVirtualTextureFeedbackFactor

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 24 · prototype

```
uint32 VirtualTextureScalability::GetVirtualTextureFeedbackFactor()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360151)

Комментарий исходника

```
Get the size of the virtual texture feedback tiles.
```

<a id="sym-1389302"></a>

## VirtualTextureScalability::GetPageFreeThreshold

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 26 · prototype

```
uint32 VirtualTextureScalability::GetPageFreeThreshold()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360152)

Комментарий исходника

```
Get the number of frames a page must be unused, before it's considered free
```

<a id="sym-1389303"></a>

## VirtualTextureScalability::GetKeepDirtyPageMappedFrameThreshold

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 28 · prototype

```
uint32 VirtualTextureScalability::GetKeepDirtyPageMappedFrameThreshold()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360153)

Комментарий исходника

```
Get the number of frames a page must be unused, before it is unmapped instead of updated during RVT page invalidation.
```

<a id="sym-1389304"></a>

## VirtualTextureScalability::GetRuntimeVirtualTextureSizeBias

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 30 · prototype

```
int32 VirtualTextureScalability::GetRuntimeVirtualTextureSizeBias()
```

Комментарий исходника

```
Get resolution bias for runtime virtual textures.
```

<a id="sym-1389305"></a>

## VirtualTextureScalability::GetRuntimeVirtualTextureSizeBias

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 32 · prototype

```
int32 VirtualTextureScalability::GetRuntimeVirtualTextureSizeBias(uint32 GroupIndex)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360154)

Комментарий исходника

```
Get resolution bias for runtime virtual textures.
```

<a id="sym-1389306"></a>

## VirtualTextureScalability::IsAnisotropicFilteringEnabled

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 34 · prototype

```
bool VirtualTextureScalability::IsAnisotropicFilteringEnabled()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360155)

Комментарий исходника

```
Is HW Anisotropic filtering enabled for VT
```

<a id="sym-1389307"></a>

## VirtualTextureScalability::GetMaxAnisotropy

Source/Runtime/Engine/Public/VT/VirtualTextureScalability.h, строка 36 · prototype

```
int32 VirtualTextureScalability::GetMaxAnisotropy()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360156)

Комментарий исходника

```
Get maximum anisotropy when virtual texture sampling. This is also clamped per virtual texture according to the tile border size.
```

<a id="sym-1389308"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 8 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FVideoRecordingFinalized,bool,const FString &)
```

Явное объявление · строки 8–8

```
Объявляет многоадресный делегат. Аргументы объявления — (FVideoRecordingFinalized,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1389309"></a>

## FVideoRecordingParameters::FVideoRecordingParameters

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 54 · function

```
FVideoRecordingParameters::FVideoRecordingParameters()
```

AST · строки 54–60

```
55 Инициализирует — : RecordingLengthSeconds(0) , bAutoStart(false) , bAutoContinue(false) , bExportToLibrary(true) , UserId(PLATFORMUSERID_NONE)
60 Пустое тело функции.
```

<a id="sym-1389310"></a>

## FVideoRecordingParameters::FVideoRecordingParameters

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 62 · function

```
FVideoRecordingParameters::FVideoRecordingParameters(uint64 InRecordingLengthSeconds,bool bInAutoStart,bool bInAutoContinue,bool bInExportToLibrary,FPlatformUserId InUserId)
```

AST · строки 62–68

```
63 Инициализирует — : RecordingLengthSeconds(InRecordingLengthSeconds) , bAutoStart(bInAutoStart) , bAutoContinue(bInAutoContinue) , bExportToLibrary(bInExportToLibrary) , UserId(InUserId)
68 Пустое тело функции.
```

<a id="sym-1389311"></a>

## IVideoRecordingSystem::~IVideoRecordingSystem

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 77 · prototype

```
IVideoRecordingSystem::~IVideoRecordingSystem()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389312"></a>

## IVideoRecordingSystem::EnableRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 84 · prototype

```
void IVideoRecordingSystem::EnableRecording(const bool bEnableRecording)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389313"></a>

## IVideoRecordingSystem::IsEnabled

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 87 · prototype

```
bool IVideoRecordingSystem::IsEnabled() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389314"></a>

## IVideoRecordingSystem::NewRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 99 · prototype

```
bool IVideoRecordingSystem::NewRecording(const TCHAR * DestinationFileName,FVideoRecordingParameters Parameters=FVideoRecordingParameters ())
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389315"></a>

## IVideoRecordingSystem::StartRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 102 · prototype

```
void IVideoRecordingSystem::StartRecording()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389316"></a>

## IVideoRecordingSystem::PauseRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 105 · prototype

```
void IVideoRecordingSystem::PauseRecording()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389317"></a>

## IVideoRecordingSystem::GetMinimumRecordingSeconds

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 108 · prototype

```
uint64 IVideoRecordingSystem::GetMinimumRecordingSeconds() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389318"></a>

## IVideoRecordingSystem::GetMaximumRecordingSeconds

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 109 · prototype

```
uint64 IVideoRecordingSystem::GetMaximumRecordingSeconds() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389319"></a>

## IVideoRecordingSystem::GetCurrentRecordingSeconds

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 112 · prototype

```
float IVideoRecordingSystem::GetCurrentRecordingSeconds() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389320"></a>

## IVideoRecordingSystem::FinalizeRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 122 · prototype

```
void IVideoRecordingSystem::FinalizeRecording(const bool bSaveRecording,const FText & Title,const FText & Comment,const bool bStopAutoContinue=true)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389321"></a>

## IVideoRecordingSystem::GetRecordingState

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 125 · prototype

```
EVideoRecordingState IVideoRecordingSystem::GetRecordingState() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389322"></a>

## IVideoRecordingSystem::GetOnVideoRecordingFinalizedDelegate

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 127 · function

```
FVideoRecordingFinalized & IVideoRecordingSystem::GetOnVideoRecordingFinalizedDelegate()
```

Границы Ctags · строки 127–130

```
129 Возвращает OnVideoRecordingFinalized
```

<a id="sym-1389323"></a>

## FGenericVideoRecordingSystem::EnableRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 140 · function

```
void FGenericVideoRecordingSystem::EnableRecording(const bool bEnableRecording)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1389324"></a>

## FGenericVideoRecordingSystem::IsEnabled

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 141 · function

```
bool FGenericVideoRecordingSystem::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-1389325"></a>

## FGenericVideoRecordingSystem::NewRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 142 · function

```
bool FGenericVideoRecordingSystem::NewRecording(const TCHAR * DestinationFileName,FVideoRecordingParameters Parameters=FVideoRecordingParameters ())
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-1389326"></a>

## FGenericVideoRecordingSystem::StartRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 143 · function

```
void FGenericVideoRecordingSystem::StartRecording()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1389327"></a>

## FGenericVideoRecordingSystem::PauseRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 144 · function

```
void FGenericVideoRecordingSystem::PauseRecording()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1389328"></a>

## FGenericVideoRecordingSystem::GetMinimumRecordingSeconds

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 145 · function

```
uint64 FGenericVideoRecordingSystem::GetMinimumRecordingSeconds() const
```

AST · строки 145–145

```
145 Возвращает 0
```

<a id="sym-1389329"></a>

## FGenericVideoRecordingSystem::GetMaximumRecordingSeconds

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 146 · function

```
uint64 FGenericVideoRecordingSystem::GetMaximumRecordingSeconds() const
```

AST · строки 146–146

```
146 Возвращает 0
```

<a id="sym-1389330"></a>

## FGenericVideoRecordingSystem::GetCurrentRecordingSeconds

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 147 · function

```
float FGenericVideoRecordingSystem::GetCurrentRecordingSeconds() const
```

AST · строки 147–147

```
147 Возвращает 0.0f
```

<a id="sym-1389331"></a>

## FGenericVideoRecordingSystem::FinalizeRecording

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 148 · function

```
void FGenericVideoRecordingSystem::FinalizeRecording(const bool bSaveRecording,const FText & Title,const FText & Comment,const bool bStopAutoContinue)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1389332"></a>

## FGenericVideoRecordingSystem::GetRecordingState

Source/Runtime/Engine/Public/VideoRecordingSystem.h, строка 150 · function

```
EVideoRecordingState FGenericVideoRecordingSystem::GetRecordingState() const
```

AST · строки 150–150

```
150 Возвращает EVideoRecordingState::None
```

<a id="sym-1389333"></a>

## FViewportClient::~FViewportClient

Source/Runtime/Engine/Public/ViewportClient.h, строка 31 · prototype

```
FViewportClient::~FViewportClient()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389334"></a>

## FViewportClient::Precache

Source/Runtime/Engine/Public/ViewportClient.h, строка 32 · function

```
void FViewportClient::Precache()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1389335"></a>

## FViewportClient::RedrawRequested

Source/Runtime/Engine/Public/ViewportClient.h, строка 33 · prototype

```
void FViewportClient::RedrawRequested(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358503)

<a id="sym-1389336"></a>

## FViewportClient::RequestInvalidateHitProxy

Source/Runtime/Engine/Public/ViewportClient.h, строка 34 · prototype

```
void FViewportClient::RequestInvalidateHitProxy(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358504)

<a id="sym-1389337"></a>

## FViewportClient::Draw

Source/Runtime/Engine/Public/ViewportClient.h, строка 35 · function

```
void FViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1389338"></a>

## FViewportClient::ProcessScreenShots

Source/Runtime/Engine/Public/ViewportClient.h, строка 36 · function

```
bool FViewportClient::ProcessScreenShots(FViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1389339"></a>

## FViewportClient::GetWorld

Source/Runtime/Engine/Public/ViewportClient.h, строка 37 · function

```
UWorld * FViewportClient::GetWorld() const
```

AST · строки 37–37

```
37 Возвращает NULL
```

<a id="sym-1389340"></a>

## FViewportClient::GetEngineShowFlags

Source/Runtime/Engine/Public/ViewportClient.h, строка 38 · function

```
struct:FEngineShowFlags * FViewportClient::GetEngineShowFlags()
```

AST · строки 38–38

```
38 Возвращает NULL
```

<a id="sym-1389341"></a>

## FViewportClient::InputKey

Source/Runtime/Engine/Public/ViewportClient.h, строка 47 · function

```
bool FViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1389342"></a>

## FViewportClient::InputAxis

Source/Runtime/Engine/Public/ViewportClient.h, строка 56 · function

```
bool FViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1389343"></a>

## FViewportClient::InputChar

Source/Runtime/Engine/Public/ViewportClient.h, строка 67 · function

```
bool FViewportClient::InputChar(FViewport * Viewport,int32 ControllerId,TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1389344"></a>

## FViewportClient::InputTouch

Source/Runtime/Engine/Public/ViewportClient.h, строка 83 · function

```
bool FViewportClient::InputTouch(FViewport * const Viewport,const FInputDeviceId DeviceId,const uint32 Handle,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint32 TouchpadIndex,const uint64 Timestamp)
```

AST · строки 83–94

```
93 Возвращает InputTouch(Viewport, FTouchId(DeviceId, static_cast<ETouchIndex::Type>(Handle)), Type, TouchLocation, Force, Timestamp)
```

<a id="sym-1389345"></a>

## FViewportClient::InputTouch

Source/Runtime/Engine/Public/ViewportClient.h, строка 108 · function

```
bool FViewportClient::InputTouch(FViewport * const Viewport,const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–117

```
116 Возвращает false
```

<a id="sym-1389346"></a>

## FViewportClient::InputGesture

Source/Runtime/Engine/Public/ViewportClient.h, строка 131 · function

```
bool FViewportClient::InputGesture(FViewport * Viewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–141

```
140 Возвращает false
```

<a id="sym-1389347"></a>

## FViewportClient::InputMotion

Source/Runtime/Engine/Public/ViewportClient.h, строка 156 · function

```
bool FViewportClient::InputMotion(FViewport * Viewport,const FInputDeviceId DeviceId,const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,const uint64 Timestamp)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–166

```
165 Возвращает false
```

<a id="sym-1389348"></a>

## FViewportClient::SetIsSimulateInEditorViewport

Source/Runtime/Engine/Public/ViewportClient.h, строка 168 · function

```
void FViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

Границы Ctags · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1389349"></a>

## FViewportClient::MouseEnter

Source/Runtime/Engine/Public/ViewportClient.h, строка 170 · function

```
void FViewportClient::MouseEnter(FViewport * Viewport,int32 x,int32 y)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1389350"></a>

## FViewportClient::MouseLeave

Source/Runtime/Engine/Public/ViewportClient.h, строка 172 · function

```
void FViewportClient::MouseLeave(FViewport * Viewport)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1389351"></a>

## FViewportClient::MouseMove

Source/Runtime/Engine/Public/ViewportClient.h, строка 174 · function

```
void FViewportClient::MouseMove(FViewport * Viewport,int32 X,int32 Y)
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1389352"></a>

## FViewportClient::CapturedMouseMove

Source/Runtime/Engine/Public/ViewportClient.h, строка 183 · function

```
void FViewportClient::CapturedMouseMove(FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1389353"></a>

## FViewportClient::ProcessAccumulatedPointerInput

Source/Runtime/Engine/Public/ViewportClient.h, строка 188 · function

```
void FViewportClient::ProcessAccumulatedPointerInput(FViewport * InViewport)
```

Границы Ctags · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1389354"></a>

## FViewportClient::GetCursor

Source/Runtime/Engine/Public/ViewportClient.h, строка 199 · function

```
EMouseCursor::Type FViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

AST · строки 199–199

```
199 Возвращает EMouseCursor::Default
```

<a id="sym-1389355"></a>

## FViewportClient::MapCursor

Source/Runtime/Engine/Public/ViewportClient.h, строка 206 · prototype

```
TOptional<TSharedRef<SWidget>> FViewportClient::MapCursor(FViewport * Viewport,const FCursorReply & CursorReply)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358505)

Комментарий исходника

```
Called to map a cursor reply to an actual widget to render.

@return	the widget that should be rendered for this cursor, return TOptional<TSharedRef<SWidget>>() if no mapping.
```

<a id="sym-1389356"></a>

## FViewportClient::QueryShowFocus

Source/Runtime/Engine/Public/ViewportClient.h, строка 213 · function

```
TOptional<bool> FViewportClient::QueryShowFocus(const EFocusCause InFocusCause) const
```

AST · строки 213–213

```
213 Возвращает TOptional<bool>()
```

<a id="sym-1389357"></a>

## FViewportClient::LostFocus

Source/Runtime/Engine/Public/ViewportClient.h, строка 215 · function

```
void FViewportClient::LostFocus(FViewport * Viewport)
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1389358"></a>

## FViewportClient::ReceivedFocus

Source/Runtime/Engine/Public/ViewportClient.h, строка 216 · function

```
void FViewportClient::ReceivedFocus(FViewport * Viewport)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1389359"></a>

## FViewportClient::IsFocused

Source/Runtime/Engine/Public/ViewportClient.h, строка 217 · function

```
bool FViewportClient::IsFocused(FViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–217

```
217 Возвращает true
```

<a id="sym-1389360"></a>

## FViewportClient::Activated

Source/Runtime/Engine/Public/ViewportClient.h, строка 219 · function

```
void FViewportClient::Activated(FViewport * Viewport,const FWindowActivateEvent & InActivateEvent)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1389361"></a>

## FViewportClient::Deactivated

Source/Runtime/Engine/Public/ViewportClient.h, строка 220 · function

```
void FViewportClient::Deactivated(FViewport * Viewport,const FWindowActivateEvent & InActivateEvent)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1389362"></a>

## FViewportClient::IsInPermanentCapture

Source/Runtime/Engine/Public/ViewportClient.h, строка 222 · function

```
bool FViewportClient::IsInPermanentCapture()
```

AST · строки 222–226

```
224 Возвращает !GIsEditor && ((GetMouseCaptureMode() == EMouseCaptureMode::CapturePermanently) || (GetMouseCaptureMode() == EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown))
```

<a id="sym-1389363"></a>

## FViewportClient::WindowCloseRequested

Source/Runtime/Engine/Public/ViewportClient.h, строка 237 · function

```
bool FViewportClient::WindowCloseRequested()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 237–237

```
237 Возвращает true
```

<a id="sym-1389364"></a>

## FViewportClient::CloseRequested

Source/Runtime/Engine/Public/ViewportClient.h, строка 239 · function

```
void FViewportClient::CloseRequested(FViewport * Viewport)
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-1389365"></a>

## FViewportClient::RequiresHitProxyStorage

Source/Runtime/Engine/Public/ViewportClient.h, строка 241 · function

```
bool FViewportClient::RequiresHitProxyStorage()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 241–241

```
241 Возвращает true
```

<a id="sym-1389366"></a>

## FViewportClient::RequiresUncapturedAxisInput

Source/Runtime/Engine/Public/ViewportClient.h, строка 247 · function

```
bool FViewportClient::RequiresUncapturedAxisInput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 247–247

```
247 Возвращает false
```

<a id="sym-1389367"></a>

## FViewportClient::RequiresKeyboardInput

Source/Runtime/Engine/Public/ViewportClient.h, строка 253 · function

```
bool FViewportClient::RequiresKeyboardInput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–253

```
253 Возвращает true
```

<a id="sym-1389368"></a>

## FViewportClient::IsOrtho

Source/Runtime/Engine/Public/ViewportClient.h, строка 260 · function

```
bool FViewportClient::IsOrtho() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 260–260

```
260 Возвращает false
```

<a id="sym-1389369"></a>

## FViewportClient::IsInGameView

Source/Runtime/Engine/Public/ViewportClient.h, строка 265 · function

```
bool FViewportClient::IsInGameView() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 265–265

```
265 Возвращает false
```

<a id="sym-1389370"></a>

## FViewportClient::ConditionalSetWorld

Source/Runtime/Engine/Public/ViewportClient.h, строка 272 · function

```
class:UWorld * FViewportClient::ConditionalSetWorld()
```

AST · строки 272–272

```
272 Возвращает NULL
```

<a id="sym-1389371"></a>

## FViewportClient::ConditionalRestoreWorld

Source/Runtime/Engine/Public/ViewportClient.h, строка 279 · function

```
void FViewportClient::ConditionalRestoreWorld(class UWorld * InWorld)
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1389372"></a>

## FViewportClient::OverrideHighResScreenshotCaptureRegion

Source/Runtime/Engine/Public/ViewportClient.h, строка 287 · function

```
bool FViewportClient::OverrideHighResScreenshotCaptureRegion(FIntRect & OutCaptureRegion)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–287

```
287 Возвращает false
```

<a id="sym-1389373"></a>

## FViewportClient::GetStatUnitData

Source/Runtime/Engine/Public/ViewportClient.h, строка 292 · function

```
FStatUnitData * FViewportClient::GetStatUnitData() const
```

AST · строки 292–292

```
292 Возвращает NULL
```

<a id="sym-1389374"></a>

## FViewportClient::GetStatThermalsData

Source/Runtime/Engine/Public/ViewportClient.h, строка 297 · function

```
FStatThermalsData * FViewportClient::GetStatThermalsData() const
```

AST · строки 297–297

```
297 Возвращает NULL
```

<a id="sym-1389375"></a>

## FViewportClient::GetStatHitchesData

Source/Runtime/Engine/Public/ViewportClient.h, строка 302 · function

```
FStatHitchesData * FViewportClient::GetStatHitchesData() const
```

AST · строки 302–302

```
302 Возвращает NULL
```

<a id="sym-1389376"></a>

## FViewportClient::GetEnabledStats

Source/Runtime/Engine/Public/ViewportClient.h, строка 307 · function

```
const TArray<FString> * FViewportClient::GetEnabledStats() const
```

AST · строки 307–307

```
307 Возвращает NULL
```

<a id="sym-1389377"></a>

## FViewportClient::SetEnabledStats

Source/Runtime/Engine/Public/ViewportClient.h, строка 312 · function

```
void FViewportClient::SetEnabledStats(const TArray<FString> & InEnabledStats)
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1389378"></a>

## FViewportClient::IsStatEnabled

Source/Runtime/Engine/Public/ViewportClient.h, строка 317 · function

```
bool FViewportClient::IsStatEnabled(const FString & InName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 317–317

```
317 Возвращает false
```

<a id="sym-1389379"></a>

## FViewportClient::SetShowStats

Source/Runtime/Engine/Public/ViewportClient.h, строка 322 · function

```
void FViewportClient::SetShowStats(bool bWantStats)
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-1389380"></a>

## FViewportClient::IgnoreInput

Source/Runtime/Engine/Public/ViewportClient.h, строка 327 · function

```
bool FViewportClient::IgnoreInput()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 327–327

```
327 Возвращает false
```

<a id="sym-1389381"></a>

## FViewportClient::GetMouseCaptureMode

Source/Runtime/Engine/Public/ViewportClient.h, строка 332 · function

```
EMouseCaptureMode FViewportClient::GetMouseCaptureMode() const
```

AST · строки 332–332

```
332 Возвращает EMouseCaptureMode::CapturePermanently
```

<a id="sym-1389382"></a>

## FViewportClient::CaptureMouseOnLaunch

Source/Runtime/Engine/Public/ViewportClient.h, строка 340 · function

```
bool FViewportClient::CaptureMouseOnLaunch()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 340–340

```
340 Возвращает true
```

<a id="sym-1389383"></a>

## FViewportClient::LockDuringCapture

Source/Runtime/Engine/Public/ViewportClient.h, строка 345 · function

```
bool FViewportClient::LockDuringCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 345–345

```
345 Возвращает true
```

<a id="sym-1389384"></a>

## FViewportClient::ShouldAlwaysLockMouse

Source/Runtime/Engine/Public/ViewportClient.h, строка 350 · function

```
bool FViewportClient::ShouldAlwaysLockMouse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 350–350

```
350 Возвращает false
```

<a id="sym-1389385"></a>

## FViewportClient::HideCursorDuringCapture

Source/Runtime/Engine/Public/ViewportClient.h, строка 355 · function

```
bool FViewportClient::HideCursorDuringCapture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 355–355

```
355 Возвращает false
```

<a id="sym-1389386"></a>

## FViewportClient::OnQueryPopupMethod

Source/Runtime/Engine/Public/ViewportClient.h, строка 360 · prototype

```
FPopupMethodReply FViewportClient::OnQueryPopupMethod() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358506)

Комментарий исходника

```
Should we make new windows for popups or create an overlay in the current window.
```

<a id="sym-1389387"></a>

## FViewportClient::HandleNavigation

Source/Runtime/Engine/Public/ViewportClient.h, строка 365 · function

```
bool FViewportClient::HandleNavigation(const uint32 InUserIndex,TSharedPtr<SWidget> InDestination)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 365–365

```
365 Возвращает false
```

<a id="sym-1389388"></a>

## FViewportClient::ShouldDPIScaleSceneCanvas

Source/Runtime/Engine/Public/ViewportClient.h, строка 370 · function

```
bool FViewportClient::ShouldDPIScaleSceneCanvas() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 370–370

```
370 Возвращает true
```

<a id="sym-1389389"></a>

## FViewportClient::GetDPIScale

Source/Runtime/Engine/Public/ViewportClient.h, строка 375 · function

```
float FViewportClient::GetDPIScale() const
```

AST · строки 375–375

```
375 Возвращает 1.0f
```

<a id="sym-1389390"></a>

## FViewportClient::AddAssociation

Source/Runtime/Engine/Public/ViewportClient.h, строка 382 · function

```
void FViewportClient::AddAssociation(FViewport & InViewport)
```

AST · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-1389391"></a>

## FViewportClient::RemoveAssociation

Source/Runtime/Engine/Public/ViewportClient.h, строка 388 · function

```
void FViewportClient::RemoveAssociation(FViewport & InViewport)
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-1389392"></a>

## FCommonViewportClient::FCommonViewportClient

Source/Runtime/Engine/Public/ViewportClient.h, строка 398 · function

```
FCommonViewportClient::FCommonViewportClient()
```

AST · строки 398–401

```
399 Инициализирует — : CachedDPIScale(1.0f) , bShouldUpdateDPIScale(true)
401 Пустое тело функции.
```

<a id="sym-1389393"></a>

## FCommonViewportClient::RequestUpdateDPIScale

Source/Runtime/Engine/Public/ViewportClient.h, строка 406 · prototype

```
void FCommonViewportClient::RequestUpdateDPIScale()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358508)

Комментарий исходника

```
Tells this viewport to update editor dpi scale when needed
```

<a id="sym-1389394"></a>

## FCommonViewportClient::GetDPIDerivedResolutionFraction

Source/Runtime/Engine/Public/ViewportClient.h, строка 409 · prototype

```
float FCommonViewportClient::GetDPIDerivedResolutionFraction() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358509)

Комментарий исходника

```
@return the current resolution fraction to be used for scene rendering in this client.
```

<a id="sym-1389395"></a>

## FCommonViewportClient::GetDPIScale

Source/Runtime/Engine/Public/ViewportClient.h, строка 414 · prototype

```
float FCommonViewportClient::GetDPIScale() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358501)

Комментарий исходника

```
@return The DPI Scale of this viewport
```

<a id="sym-1389396"></a>

## FCommonViewportClient::DrawHighResScreenshotCaptureRegion

Source/Runtime/Engine/Public/ViewportClient.h, строка 416 · prototype

```
void FCommonViewportClient::DrawHighResScreenshotCaptureRegion(FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358502)

<a id="sym-1389397"></a>

## FCommonViewportClient::UpdateViewportClientWindowDPIScale

Source/Runtime/Engine/Public/ViewportClient.h, строка 420 · function

```
float FCommonViewportClient::UpdateViewportClientWindowDPIScale() const
```

AST · строки 420–420

```
420 Возвращает 1.0
```

<a id="sym-1389398"></a>

## FVirtualShadowMapVisualizationData::FVirtualShadowMapVisualizationData

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 33 · function

```
FVirtualShadowMapVisualizationData::FVirtualShadowMapVisualizationData()
```

AST · строки 33–36

```
34 Инициализирует — : bIsInitialized(false)
35 Пустое тело функции.
```

<a id="sym-1389399"></a>

## FVirtualShadowMapVisualizationData::Initialize

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 39 · prototype

```
void FVirtualShadowMapVisualizationData::Initialize()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360377)

Комментарий исходника

```
Initialize the system.
```

<a id="sym-1389400"></a>

## FVirtualShadowMapVisualizationData::IsInitialized

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 42 · function

```
bool FVirtualShadowMapVisualizationData::IsInitialized() const
```

AST · строки 42–42

```
42 Возвращает bIsInitialized
```

<a id="sym-1389401"></a>

## FVirtualShadowMapVisualizationData::IsActive

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 45 · prototype

```
bool FVirtualShadowMapVisualizationData::IsActive() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360382)

Комментарий исходника

```
Check if visualization is active.
```

<a id="sym-1389402"></a>

## FVirtualShadowMapVisualizationData::Update

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 48 · prototype

```
bool FVirtualShadowMapVisualizationData::Update(const FName & InViewMode)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360383)

Комментарий исходника

```
Update state and check if visualization is active.
```

<a id="sym-1389403"></a>

## FVirtualShadowMapVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 51 · prototype

```
FText FVirtualShadowMapVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360385)

Комментарий исходника

```
Get the display name of a named mode from the available mode map. *
```

<a id="sym-1389404"></a>

## FVirtualShadowMapVisualizationData::GetViewModeIndexForVisualization

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 53 · prototype

```
EViewModeIndex FVirtualShadowMapVisualizationData::GetViewModeIndexForVisualization(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360386)

<a id="sym-1389405"></a>

## FVirtualShadowMapVisualizationData::IsVSMViewMode

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 55 · prototype

```
bool FVirtualShadowMapVisualizationData::IsVSMViewMode(EViewModeIndex ViewModeIndex) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360387)

<a id="sym-1389406"></a>

## FVirtualShadowMapVisualizationData::GetModeID

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 57 · prototype

```
int32 FVirtualShadowMapVisualizationData::GetModeID(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360388)

<a id="sym-1389407"></a>

## FVirtualShadowMapVisualizationData::GetModeMap

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 59 · function

```
const TModeMap & FVirtualShadowMapVisualizationData::GetModeMap() const
```

Границы Ctags · строки 59–62

```
61 Возвращает ModeMap
```

<a id="sym-1389408"></a>

## FVirtualShadowMapVisualizationData::GetActiveModeID

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 64 · function

```
int32 FVirtualShadowMapVisualizationData::GetActiveModeID() const
```

AST · строки 64–67

```
66 Возвращает ActiveVisualizationModeID
```

<a id="sym-1389409"></a>

## FVirtualShadowMapVisualizationData::GetActiveModeName

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 69 · function

```
const FName & FVirtualShadowMapVisualizationData::GetActiveModeName() const
```

Границы Ctags · строки 69–72

```
71 Возвращает ActiveVisualizationModeName
```

<a id="sym-1389410"></a>

## FVirtualShadowMapVisualizationData::GetVisualizeConsoleCommandName

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 75 · function

```
const TCHAR * FVirtualShadowMapVisualizationData::GetVisualizeConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.Shadow.Virtual.Visualize". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает TEXT("r.Shadow.Virtual.Visualize")
```

<a id="sym-1389411"></a>

## FVirtualShadowMapVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 84 · prototype

```
void FVirtualShadowMapVisualizationData::ConfigureConsoleCommand()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360378)

Комментарий исходника

```
Internal helper function for creating the VirtualShadowMap visualization system console commands.
```

<a id="sym-1389412"></a>

## FVirtualShadowMapVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 86 · prototype

```
void FVirtualShadowMapVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,const FModeType ModeType,int32 ModeID,EViewModeIndex ViewModeIndex=VMI_VisualizeVirtualShadowMap)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360384)

<a id="sym-1389413"></a>

## FVirtualShadowMapVisualizationData::SetActiveMode

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 95 · prototype

```
void FVirtualShadowMapVisualizationData::SetActiveMode(int32 ModeID,const FName & ModeName)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360381)

<a id="sym-1389414"></a>

## GetVirtualShadowMapVisualizationData

Source/Runtime/Engine/Public/VirtualShadowMapVisualizationData.h, строка 111 · prototype

```
FVirtualShadowMapVisualizationData & GetVirtualShadowMapVisualizationData()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360389)

<a id="sym-1389415"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 32 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogVisual,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1389416"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 221 · prototype

```
DECLARE_DELEGATE_RetVal(FString,FVisualLogFilenameGetterDelegate)
```

Явное объявление · строки 221–221

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FVisualLogFilenameGetterDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1389417"></a>

## FVisualLogger::CategorizedLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 225 · prototype

```
UE_API void FVisualLogger::CategorizedLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360439)

<a id="sym-1389418"></a>

## FVisualLogger::SegmentLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 226 · prototype

```
UE_API void FVisualLogger::SegmentLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const FColor & Color,const uint16 Thickness,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360440)

<a id="sym-1389419"></a>

## FVisualLogger::LocationLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 227 · prototype

```
UE_API void FVisualLogger::LocationLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Center,uint16 Thickness,const FColor & Color,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360443)

<a id="sym-1389420"></a>

## FVisualLogger::SphereLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 228 · prototype

```
UE_API void FVisualLogger::SphereLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Center,float Radius,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360444)

<a id="sym-1389421"></a>

## FVisualLogger::BoxLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 229 · prototype

```
UE_API void FVisualLogger::BoxLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FBox & Box,const FMatrix & Matrix,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360445)

<a id="sym-1389422"></a>

## FVisualLogger::ConeLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 230 · prototype

```
UE_API void FVisualLogger::ConeLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Origin,const FVector & Direction,const float Length,const float Angle,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360446)

<a id="sym-1389423"></a>

## FVisualLogger::CylinderLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 231 · prototype

```
UE_API void FVisualLogger::CylinderLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const float Radius,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360447)

<a id="sym-1389424"></a>

## FVisualLogger::CapsuleLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 232 · prototype

```
UE_API void FVisualLogger::CapsuleLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Base,float HalfHeight,float Radius,const FQuat & Rotation,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360448)

<a id="sym-1389425"></a>

## FVisualLogger::PulledConvexLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 233 · prototype

```
UE_API void FVisualLogger::PulledConvexLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & ConvexPoints,float MinZ,float MaxZ,const FColor & Color,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360449)

<a id="sym-1389426"></a>

## FVisualLogger::MeshLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 234 · prototype

```
UE_API void FVisualLogger::MeshLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & Vertices,const TArray<int32> & Indices,const FColor & Color,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360450)

<a id="sym-1389427"></a>

## FVisualLogger::ConvexLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 235 · prototype

```
UE_API void FVisualLogger::ConvexLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & Points,const FColor & Color,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360451)

<a id="sym-1389428"></a>

## FVisualLogger::HistogramDataLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 236 · prototype

```
UE_API void FVisualLogger::HistogramDataLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,FName GraphName,FName DataName,const FVector2D & Data,const FColor & Color,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360452)

<a id="sym-1389429"></a>

## FVisualLogger::ArrowLineLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 237 · prototype

```
UE_API void FVisualLogger::ArrowLineLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const FColor & Color,const uint16 Mag,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360441)

<a id="sym-1389430"></a>

## FVisualLogger::DiscLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 238 · prototype

```
UE_API void FVisualLogger::DiscLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Center,const FVector & UpAxis,const float Radius,const FColor & Color,const uint16 Thickness,bool bWireframe,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360442)

<a id="sym-1389431"></a>

## FVisualLogger::CoordinateSystemLogfImpl

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 239 · prototype

```
UE_API void FVisualLogger::CoordinateSystemLogfImpl(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & AxisLoc,const FRotator & AxisRot,const float Scale,const FColor & Color,const uint16 Thickness,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360453)

<a id="sym-1389432"></a>

## FVisualLogger::IsFilteredOut

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 241 · function

```
bool FVisualLogger::IsFilteredOut(const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity)
```

AST · строки 241–246

```
243 Возвращает bUseVerbosityFilterWhenRecording && ((Verbosity & ELogVerbosity::VerbosityMask) > Category.GetCompileTimeVerbosity() || Category.IsSuppressed(Verbosity))
```

<a id="sym-1389433"></a>

## FVisualLogger::CategorizedLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 253 · function

```
void FVisualLogger::CategorizedLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FmtType & Fmt,Types...Args)
```

AST · строки 253–262

```
255 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
256 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::CategorizedLogf");
257 Если (IsFilteredOut(Category, Verbosity))
259   Завершает вызов без значения
261 Вызывает CategorizedLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389434"></a>

## FVisualLogger::CategorizedLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 264 · function

```
void FVisualLogger::CategorizedLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FmtType & Fmt,Types...Args)
```

AST · строки 264–270

```
266 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
267 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::CategorizedLogf");
269 Вызывает CategorizedLogfImpl(LogOwner, CategoryName, Verbosity, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389435"></a>

## FVisualLogger::SegmentLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 274 · function

```
void FVisualLogger::SegmentLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const FColor & Color,const uint16 Thickness,const FmtType & Fmt,Types...Args)
```

AST · строки 274–283

```
276 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
277 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::SegmentLogf");
278 Если (IsFilteredOut(Category, Verbosity))
280   Завершает вызов без значения
282 Вызывает SegmentLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Start, End, Color, Thickness, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389436"></a>

## FVisualLogger::SegmentLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 285 · function

```
void FVisualLogger::SegmentLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const FColor & Color,const uint16 Thickness,const FmtType & Fmt,Types...Args)
```

AST · строки 285–291

```
287 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
288 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::SegmentLogf");
290 Вызывает SegmentLogfImpl(LogOwner, CategoryName, Verbosity, Start, End, Color, Thickness, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389437"></a>

## FVisualLogger::ArrowLineLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 295 · function

```
void FVisualLogger::ArrowLineLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const FColor & Color,const uint16 Mag,const FmtType & Fmt,Types...Args)
```

AST · строки 295–304

```
297 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
298 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::ArrowLineLogf");
299 Если (IsFilteredOut(Category, Verbosity))
301   Завершает вызов без значения
303 Вызывает ArrowLineLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Start, End, Color, Mag, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389438"></a>

## FVisualLogger::ArrowLineLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 306 · function

```
void FVisualLogger::ArrowLineLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const FColor & Color,const uint16 Mag,const FmtType & Fmt,Types...Args)
```

AST · строки 306–312

```
308 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
309 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::ArrowLineLogf");
311 Вызывает ArrowLineLogfImpl(LogOwner, CategoryName, Verbosity, Start, End, Color, Mag, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389439"></a>

## FVisualLogger::DiscLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 316 · function

```
void FVisualLogger::DiscLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & Center,const FVector & UpAxis,const float Radius,const FColor & Color,const uint16 Thickness,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 316–325

```
318 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
319 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::DiscLogf");
320 Если (IsFilteredOut(Category, Verbosity))
322   Завершает вызов без значения
324 Вызывает DiscLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Center, UpAxis, Radius, Color, Thickness, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389440"></a>

## FVisualLogger::DiscLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 327 · function

```
void FVisualLogger::DiscLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Center,const FVector & UpAxis,const float Radius,const FColor & Color,const uint16 Thickness,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 327–333

```
329 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
330 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::DiscLogf");
332 Вызывает DiscLogfImpl(LogOwner, CategoryName, Verbosity, Center, UpAxis, Radius, Color, Thickness, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389441"></a>

## FVisualLogger::LocationLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 337 · function

```
void FVisualLogger::LocationLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & Location,const uint16 Thickness,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 337–346

```
339 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
340 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::LocationLogf");
341 Если (IsFilteredOut(Category, Verbosity))
343   Завершает вызов без значения
345 Вызывает LocationLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Location, Thickness, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389442"></a>

## FVisualLogger::LocationLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 348 · function

```
void FVisualLogger::LocationLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Location,const uint16 Thickness,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 348–354

```
350 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
351 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::LocationLogf");
353 Вызывает LocationLogfImpl(LogOwner, CategoryName, Verbosity, Location, Thickness, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389443"></a>

## FVisualLogger::SphereLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 358 · function

```
void FVisualLogger::SphereLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & Location,float Radius,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 358–367

```
360 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
361 Операция — static_assert(TAnd<TIsValidVariadicFunctionArg<Types>...>::Value, "Invalid argument(s) passed to FVisualLogger::SphereLogf");
362 Если (IsFilteredOut(Category, Verbosity))
364   Завершает вызов без значения
366 Вызывает SphereLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Location, Radius, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389444"></a>

## FVisualLogger::SphereLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 369 · function

```
void FVisualLogger::SphereLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Location,float Radius,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 369–375

```
371 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
372 Операция — static_assert(TAnd<TIsValidVariadicFunctionArg<Types>...>::Value, "Invalid argument(s) passed to FVisualLogger::SphereLogf");
374 Вызывает SphereLogfImpl(LogOwner, CategoryName, Verbosity, Location, Radius, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389445"></a>

## FVisualLogger::BoxLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 379 · function

```
void FVisualLogger::BoxLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FBox & Box,const FMatrix & Matrix,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 379–388

```
381 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
382 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::BoxLogf");
383 Если (IsFilteredOut(Category, Verbosity))
385   Завершает вызов без значения
387 Вызывает BoxLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Box, Matrix, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389446"></a>

## FVisualLogger::BoxLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 390 · function

```
void FVisualLogger::BoxLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FBox & Box,const FMatrix & Matrix,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 390–396

```
392 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
393 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::BoxLogf");
395 Вызывает BoxLogfImpl(LogOwner, CategoryName, Verbosity, Box, Matrix, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389447"></a>

## FVisualLogger::ConeLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 400 · function

```
void FVisualLogger::ConeLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & Origin,const FVector & Direction,const float Length,const float Angle,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 400–409

```
402 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
403 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::ConeLogf");
404 Если (IsFilteredOut(Category, Verbosity))
406   Завершает вызов без значения
408 Вызывает ConeLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Origin, Direction, Length, Angle, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389448"></a>

## FVisualLogger::ConeLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 411 · function

```
void FVisualLogger::ConeLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Origin,const FVector & Direction,const float Length,const float Angle,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 411–417

```
413 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
414 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::ConeLogf");
416 Вызывает ConeLogfImpl(LogOwner, CategoryName, Verbosity, Origin, Direction, Length, Angle, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389449"></a>

## FVisualLogger::CylinderLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 421 · function

```
void FVisualLogger::CylinderLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const float Radius,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 421–430

```
423 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
424 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::CylinderLogf");
425 Если (IsFilteredOut(Category, Verbosity))
427   Завершает вызов без значения
429 Вызывает CylinderLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Start, End, Radius, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389450"></a>

## FVisualLogger::CylinderLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 432 · function

```
void FVisualLogger::CylinderLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const float Radius,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 432–438

```
434 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
435 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::CylinderLogf");
437 Вызывает CylinderLogfImpl(LogOwner, CategoryName, Verbosity, Start, End, Radius, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389451"></a>

## FVisualLogger::CapsuleLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 442 · function

```
void FVisualLogger::CapsuleLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & Base,float HalfHeight,float Radius,const FQuat & Rotation,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 442–451

```
444 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
445 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::CapsuleLogf");
446 Если (IsFilteredOut(Category, Verbosity))
448   Завершает вызов без значения
450 Вызывает CapsuleLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Base, HalfHeight, Radius, Rotation, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389452"></a>

## FVisualLogger::CapsuleLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 453 · function

```
void FVisualLogger::CapsuleLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Base,float HalfHeight,float Radius,const FQuat & Rotation,const FColor & Color,bool bWireframe,const FmtType & Fmt,Types...Args)
```

AST · строки 453–459

```
455 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
456 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::CapsuleLogf");
458 Вызывает CapsuleLogfImpl(LogOwner, CategoryName, Verbosity, Base, HalfHeight, Radius, Rotation, Color, bWireframe, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389453"></a>

## FVisualLogger::PulledConvexLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 463 · function

```
void FVisualLogger::PulledConvexLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const TArray<FVector> & ConvexPoints,float MinZ,float MaxZ,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 463–472

```
465 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
466 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::PulledConvexLogf");
467 Если (IsFilteredOut(Category, Verbosity))
469   Завершает вызов без значения
471 Вызывает PulledConvexLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, ConvexPoints, MinZ, MaxZ, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389454"></a>

## FVisualLogger::PulledConvexLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 474 · function

```
void FVisualLogger::PulledConvexLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & ConvexPoints,float MinZ,float MaxZ,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 474–480

```
476 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
477 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::PulledConvexLogf");
479 Вызывает PulledConvexLogfImpl(LogOwner, CategoryName, Verbosity, ConvexPoints, MinZ, MaxZ, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389455"></a>

## FVisualLogger::MeshLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 484 · function

```
void FVisualLogger::MeshLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const TArray<FVector> & Vertices,const TArray<int32> & Indices,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 484–493

```
486 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
487 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::MeshLogf");
488 Если (IsFilteredOut(Category, Verbosity))
490   Завершает вызов без значения
492 Вызывает MeshLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Vertices, Indices, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389456"></a>

## FVisualLogger::MeshLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 495 · function

```
void FVisualLogger::MeshLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & Vertices,const TArray<int32> & Indices,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 495–501

```
497 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
498 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::MeshLogf");
500 Вызывает MeshLogfImpl(LogOwner, CategoryName, Verbosity, Vertices, Indices, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389457"></a>

## FVisualLogger::ConvexLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 505 · function

```
void FVisualLogger::ConvexLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const TArray<FVector> & Points,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 505–514

```
507 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
508 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::ConvexLogf");
509 Если (IsFilteredOut(Category, Verbosity))
511   Завершает вызов без значения
513 Вызывает ConvexLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, Points, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389458"></a>

## FVisualLogger::ConvexLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 516 · function

```
void FVisualLogger::ConvexLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & Points,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 516–522

```
518 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
519 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::ConvexLogf");
521 Вызывает ConvexLogfImpl(LogOwner, CategoryName, Verbosity, Points, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389459"></a>

## FVisualLogger::HistogramDataLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 526 · function

```
void FVisualLogger::HistogramDataLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,FName GraphName,FName DataName,const FVector2D & Data,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 526–535

```
528 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
529 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::HistogramDataLogf");
530 Если (IsFilteredOut(Category, Verbosity))
532   Завершает вызов без значения
534 Вызывает HistogramDataLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, GraphName, DataName, Data, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389460"></a>

## FVisualLogger::HistogramDataLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 537 · function

```
void FVisualLogger::HistogramDataLogf(const UObject * LogOwner,const FName & CategoryName,ELogVerbosity::Type Verbosity,FName GraphName,FName DataName,const FVector2D & Data,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 537–543

```
539 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
540 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::HistogramDataLogf");
542 Вызывает HistogramDataLogfImpl(LogOwner, CategoryName, Verbosity, GraphName, DataName, Data, Color, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389461"></a>

## FVisualLogger::CoordinateSystemLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 547 · function

```
void FVisualLogger::CoordinateSystemLogf(const UObject * LogOwner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const FVector & AxisLoc,const FRotator & AxisRot,const float Scale,const FColor & Color,const uint16 Thickness,const FmtType & Fmt,Types...Args)
```

AST · строки 547–556

```
549 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
550 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::CoordinateSystemDataLogf");
551 Если (IsFilteredOut(Category, Verbosity))
553   Завершает вызов без значения
555 Вызывает CoordinateSystemLogfImpl(LogOwner, Category.GetCategoryName(), Verbosity, AxisLoc, AxisRot, Scale, Color, Thickness, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389462"></a>

## FVisualLogger::CoordinateSystemLogf

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 558 · function

```
void FVisualLogger::CoordinateSystemLogf(const UObject * LogOwner,const FName & Category,ELogVerbosity::Type Verbosity,const FVector & AxisLoc,const FRotator & AxisRot,const float Scale,const FColor & Color,const uint16 Thickness,const FmtType & Fmt,Types...Args)
```

AST · строки 558–564

```
560 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
561 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FVisualLogger::CoordinateSystemDataLogf");
563 Вызывает CoordinateSystemLogfImpl(LogOwner, Category, Verbosity, AxisLoc, AxisRot, Scale, Color, Thickness, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1389463"></a>

## FVisualLogger::Get

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 567 · prototype

```
UE_API FVisualLogger & FVisualLogger::Get()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360484)

Комментарий исходника

```
static getter
```

<a id="sym-1389464"></a>

## FVisualLogger::FVisualLogger

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 569 · prototype

```
UE_API FVisualLogger::FVisualLogger()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360485)

<a id="sym-1389465"></a>

## FVisualLogger::~FVisualLogger

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 570 · function

```
FVisualLogger::~FVisualLogger()
```

AST · строки 570–572

```
571 Пустое тело функции.
```

<a id="sym-1389466"></a>

## FVisualLogger::IsRecording

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 575 · function

```
bool FVisualLogger::IsRecording()
```

AST · строки 575–578

```
577 Возвращает !!bIsRecording
```

<a id="sym-1389467"></a>

## FVisualLogger::SetIsRecording

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 581 · prototype

```
UE_API void FVisualLogger::SetIsRecording(const bool bInIsRecording)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360488)

Комментарий исходника

```
Starts visual log collecting and recording
```

<a id="sym-1389468"></a>

## FVisualLogger::SetIsRecordingToTrace

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 584 · prototype

```
UE_API void FVisualLogger::SetIsRecordingToTrace(const bool bInIsRecording)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360489)

Комментарий исходника

```
Starts visual log collecting and recording to insights traces (for Rewind Debugger)
```

<a id="sym-1389469"></a>

## FVisualLogger::Redirect

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 587 · prototype

```
UE_API void FVisualLogger::Redirect(const UObject * FromObject,const UObject * ToObject)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360491)

Комментарий исходника

```
Set log owner redirection from one object to another, to combine logs
```

<a id="sym-1389470"></a>

## FVisualLogger::SetGetTimeStampFunc

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 597 · prototype

```
UE_API void FVisualLogger::SetGetTimeStampFunc(TFunction<double (const UObject *)> Function)
```

Комментарий исходника

```
Sets function to call to get a timestamp instead of the default implementation (e.g. using a network synchronized clock instead of the local world time)
```

<a id="sym-1389471"></a>

## FVisualLogger::GetTimeStampForObject

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 600 · prototype

```
UE_API double FVisualLogger::GetTimeStampForObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360457)

Комментарий исходника

```
Returns a current time stamp to associate with a recorded event that occurred on Object (used for ordering events on a timeline)
```

<a id="sym-1389472"></a>

## FVisualLogger::SetUseUniqueNames

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 603 · prototype

```
UE_API void FVisualLogger::SetUseUniqueNames(const bool bEnable)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360490)

Комментарий исходника

```
Configure whether VisLog should be using decorated, unique names
```

<a id="sym-1389473"></a>

## FVisualLogger::Serialize

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 606 · function

```
void FVisualLogger::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 606–606

```
606 Вызывает ensureMsgf(0, TEXT("Regular serialize is forbidden for visual logs"))
```

<a id="sym-1389474"></a>

## FVisualLogger::RedirectInternal

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 609 · prototype

```
UE_API UObject * FVisualLogger::RedirectInternal(const UObject * FromObject,const UObject * ToObject)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360492)

Комментарий исходника

```
Redirect internal implementation, not thread safe
```

<a id="sym-1389475"></a>

## FVisualLogger::FindRedirectionInternal

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 612 · prototype

```
UE_API UObject * FVisualLogger::FindRedirectionInternal(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360493)

Комментарий исходника

```
Find redirects internal implementation, not thread safe
```

<a id="sym-1389476"></a>

## FVisualLogger::CreateObjectNames

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 615 · prototype

```
FObjectNames FVisualLogger::CreateObjectNames(TNotNull<const UObject * > LogOwner)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360494)

Комментарий исходника

```
Populates the struct of names associated to a given object
```

<a id="sym-1389477"></a>

## FVisualLogger::Tick

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 618 · prototype

```
UE_API void FVisualLogger::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360495)

Комментарий исходника

```
Flushes entries recorded in the frame and clean invalid redirects if any.
```

<a id="sym-1389478"></a>

## FVisualLogger::CleanupRedirects

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 621 · prototype

```
UE_API void FVisualLogger::CleanupRedirects()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360496)

Комментарий исходника

```
Cleanup invalid redirects
```

<a id="sym-1389479"></a>

## FVisualLogger::DECLARE_MULTICAST_DELEGATE_SixParams

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 626 · prototype

```
FVisualLogger::DECLARE_MULTICAST_DELEGATE_SixParams(FNavigationDataDump,const UObject *,const FName &,const ELogVerbosity::Type,const FBox &,const UWorld &,FVisualLogEntry &)
```

Явное объявление · строки 626–626

```
Объявляет многоадресный делегат. Аргументы объявления — (FNavigationDataDump,const UObject *,const FName &,const ELogVerbosity::Type,const FBox &,const UWorld &,FVisualLogEntry &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-1389480"></a>

## FVisualLogger::NavigationDataDump

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 632 · prototype

```
UE_API void FVisualLogger::NavigationDataDump(const UObject * LogOwner,const FLogCategoryBase & Category,const ELogVerbosity::Type Verbosity,const FBox & Box)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360482)

Комментарий исходника

```
Navigation data debug snapshot
```

<a id="sym-1389481"></a>

## FVisualLogger::NavigationDataDump

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 633 · prototype

```
UE_API void FVisualLogger::NavigationDataDump(const UObject * LogOwner,const FName & CategoryName,const ELogVerbosity::Type Verbosity,const FBox & Box)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360483)

<a id="sym-1389482"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 636 · prototype

```
UE_API void FVisualLogger::EventLog(const UObject * LogOwner,const FName EventTag1,const FVisualLogEventBase & Event1,const FName EventTag2=NAME_None,const FName EventTag3=NAME_None,const FName EventTag4=NAME_None,const FName EventTag5=NAME_None,const FName EventTag6=NAME_None)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360481)

Комментарий исходника

```
Log events
```

<a id="sym-1389483"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 637 · prototype

```
UE_API void FVisualLogger::EventLog(const UObject * LogOwner,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360479)

<a id="sym-1389484"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 638 · prototype

```
UE_API void FVisualLogger::EventLog(const UObject * LogOwner,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2,const FVisualLogEventBase & Event3)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360478)

<a id="sym-1389485"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 639 · prototype

```
UE_API void FVisualLogger::EventLog(const UObject * LogOwner,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2,const FVisualLogEventBase & Event3,const FVisualLogEventBase & Event4)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360477)

<a id="sym-1389486"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 640 · prototype

```
UE_API void FVisualLogger::EventLog(const UObject * LogOwner,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2,const FVisualLogEventBase & Event3,const FVisualLogEventBase & Event4,const FVisualLogEventBase & Event5)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360476)

<a id="sym-1389487"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 641 · prototype

```
UE_API void FVisualLogger::EventLog(const UObject * LogOwner,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2,const FVisualLogEventBase & Event3,const FVisualLogEventBase & Event4,const FVisualLogEventBase & Event5,const FVisualLogEventBase & Event6)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360475)

<a id="sym-1389488"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 642 · prototype

```
UE_API void FVisualLogger::EventLog(const UObject * LogOwner,const FVisualLogEventBase & Event1,const FName EventTag1=NAME_None,const FName EventTag2=NAME_None,const FName EventTag3=NAME_None,const FName EventTag4=NAME_None,const FName EventTag5=NAME_None,const FName EventTag6=NAME_None)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360480)

<a id="sym-1389489"></a>

## FVisualLogger::TearDown

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 645 · prototype

```
UE_API void FVisualLogger::TearDown()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360497)

Комментарий исходника

```
called on engine shutdown to flush all, etc.
```

<a id="sym-1389490"></a>

## FVisualLogger::Cleanup

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 648 · prototype

```
UE_API void FVisualLogger::Cleanup(UWorld * OldWorld,bool bReleaseMemory=false)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389552)

Комментарий исходника

```
Removes all logged data
```

<a id="sym-1389491"></a>

## FVisualLogger::OnDataReset

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 651 · prototype

```
UE_API void FVisualLogger::OnDataReset()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360498)

Комментарий исходника

```
Use when a visual logger device has discarded all of its data, waiting for new data
```

<a id="sym-1389492"></a>

## FVisualLogger::FindRedirection

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 654 · prototype

```
UE_API UObject * FVisualLogger::FindRedirection(const UObject * Object)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360499)

Комментарий исходника

```
find and return redirection object for given object
```

<a id="sym-1389493"></a>

## FVisualLogger::BlockAllCategories

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 657 · function

```
void FVisualLogger::BlockAllCategories(const bool bInBlock)
```

Выполняет присваивание bBlockedAllCategories из bInBlock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 657–660

```
659 Записывает в bBlockedAllCategories значение bInBlock
```

<a id="sym-1389494"></a>

## FVisualLogger::IsBlockedForAllCategories

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 663 · function

```
bool FVisualLogger::IsBlockedForAllCategories() const
```

AST · строки 663–666

```
665 Возвращает !!bBlockedAllCategories
```

<a id="sym-1389495"></a>

## FVisualLogger::GetCategoryAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 669 · function

```
const TArray<FName> & FVisualLogger::GetCategoryAllowList() const
```

Границы Ctags · строки 669–672

```
671 Возвращает CategoryAllowList
```

<a id="sym-1389496"></a>

## FVisualLogger::IsCategoryAllowed

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 674 · function

```
bool FVisualLogger::IsCategoryAllowed(const FName & Name) const
```

AST · строки 674–677

```
676 Возвращает CategoryAllowList.Find(Name) != INDEX_NONE
```

<a id="sym-1389497"></a>

## FVisualLogger::AddCategoryToAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 679 · function

```
void FVisualLogger::AddCategoryToAllowList(FName Category)
```

Передаёт управление CategoryAllowList.AddUnique с аргументами Category. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает CategoryAllowList.AddUnique(Category)
```

<a id="sym-1389498"></a>

## FVisualLogger::ClearCategoryAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 684 · function

```
void FVisualLogger::ClearCategoryAllowList()
```

Передаёт управление CategoryAllowList.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает CategoryAllowList.Reset()
```

<a id="sym-1389499"></a>

## FVisualLogger::GetUniqueId

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 690 · prototype

```
UE_API int32 FVisualLogger::GetUniqueId(double Timestamp)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360501)

Комментарий исходника

```
Generates and returns Id unique for given timestamp - used to connect different logs between (ex. text log with geometry shape)
```

<a id="sym-1389500"></a>

## FVisualLogger::SetIsRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 693 · prototype

```
UE_API void FVisualLogger::SetIsRecordingToFile(bool InIsRecording)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389537)

Комментарий исходника

```
Starts visual log collecting and recording
```

<a id="sym-1389501"></a>

## FVisualLogger::IsRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 696 · function

```
bool FVisualLogger::IsRecordingToFile() const
```

AST · строки 696–699

```
698 Возвращает !!bIsRecordingToFile
```

<a id="sym-1389502"></a>

## FVisualLogger::DiscardRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 702 · prototype

```
UE_API void FVisualLogger::DiscardRecordingToFile()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360504)

Комментарий исходника

```
disables recording to file and discards all data without saving it to file
```

<a id="sym-1389503"></a>

## FVisualLogger::SetIsRecordingOnServer

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 704 · function

```
void FVisualLogger::SetIsRecordingOnServer(const bool bInIsRecording)
```

Выполняет присваивание bIsRecordingOnServer из bInIsRecording. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 704–707

```
706 Записывает в bIsRecordingOnServer значение bInIsRecording
```

<a id="sym-1389504"></a>

## FVisualLogger::IsRecordingOnServer

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 709 · function

```
bool FVisualLogger::IsRecordingOnServer() const
```

AST · строки 709–712

```
711 Возвращает !!bIsRecordingOnServer
```

<a id="sym-1389505"></a>

## FVisualLogger::AddDevice

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 715 · function

```
void FVisualLogger::AddDevice(FVisualLogDevice * InDevice)
```

Передаёт управление OutputDevices.AddUnique с аргументами InDevice. Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает OutputDevices.AddUnique(InDevice)
```

<a id="sym-1389506"></a>

## FVisualLogger::RemoveDevice

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 721 · function

```
void FVisualLogger::RemoveDevice(FVisualLogDevice * InDevice)
```

Передаёт управление OutputDevices.RemoveSwap с аргументами InDevice. Сам вызов записан как отдельная инструкция.

AST · строки 721–724

```
723 Вызывает OutputDevices.RemoveSwap(InDevice)
```

<a id="sym-1389507"></a>

## FVisualLogger::GetDevices

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 727 · function

```
const TArray<FVisualLogDevice * > & FVisualLogger::GetDevices() const
```

Границы Ctags · строки 727–730

```
729 Возвращает OutputDevices
```

<a id="sym-1389508"></a>

## FVisualLogger::IsCategoryLogged

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 733 · prototype

```
UE_API bool FVisualLogger::IsCategoryLogged(const FLogCategoryBase & Category) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360505)

Комментарий исходника

```
Check if log category can be recorded, verify before using GetEntryToWrite!
```

<a id="sym-1389509"></a>

## FVisualLogger::GetEntryToWrite

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 739 · prototype

```
FVisualLogger::GetEntryToWrite(const UObject * Object,double TimeStamp,ECreateIfNeeded ShouldCreate=ECreateIfNeeded::Create)
```

Комментарий исходника

```
Returns current entry for given TimeStamp or creates another one, but first it serialize previous 
entry as completed to vislog devices. Use VisualLogger::DontCreate to get current entry without serialization
@note this function can return null
```

<a id="sym-1389510"></a>

## FVisualLogger::GetEntryToWrite

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 745 · prototype

```
UE_API FVisualLogEntry * FVisualLogger::GetEntryToWrite(const UObject * LogOwner,const FLogCategoryBase & LogCategory)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360459)

Комментарий исходника

```
Returns  the current (or new) entry for the given object; alternatively nullptr if we aren't allowed to vlog with the given parameters.
@param LogOwner - The UObject (typically an AActor) we are going to write log entries about.  This becomes the row in the Visual Logger timeline.
@param LogCategory - The LogCategory we are logging about.  This function will only return a valid log entry if the visual logging is enabled for the category.
```

<a id="sym-1389511"></a>

## FVisualLogger::ExecuteOnLastEntryForObject

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 754 · prototype

```
UE_API bool FVisualLogger::ExecuteOnLastEntryForObject(const UObject * Object,TFunctionRef<void (FVisualLogEntry &)> Function)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360467)

Комментарий исходника

```
Executes the provided function using the last used entry for given UObject if any.
Method provides validation for thread safe access when adding information to an existing LogEntry.
@param Object The object to find a LogEntry for.
@param Function Function to execute if a valid view can be created.
@return Whether a LogEntry was found and the function was called
```

<a id="sym-1389512"></a>

## FVisualLogger::Flush

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 757 · prototype

```
UE_API void FVisualLogger::Flush()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360472)

Комментарий исходника

```
flush and serialize data if timestamp allows it
```

<a id="sym-1389513"></a>

## FVisualLogger::FlushThreadsEntries

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 760 · prototype

```
UE_API void FVisualLogger::FlushThreadsEntries()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360471)

Комментарий исходника

```
Moves all threads entries into the global entry map
```

<a id="sym-1389514"></a>

## FVisualLogger::SetLogFileNameGetter

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 763 · function

```
void FVisualLogger::SetLogFileNameGetter(const FVisualLogFilenameGetterDelegate & InLogFileNameGetter)
```

Выполняет присваивание LogFileNameGetter из InLogFileNameGetter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 763–766

```
765 Записывает в LogFileNameGetter значение InLogFileNameGetter
```

<a id="sym-1389515"></a>

## FVisualLogger::RegisterExtension

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 769 · function

```
void FVisualLogger::RegisterExtension(FName TagName,FVisualLogExtensionInterface * ExtensionInterface)
```

AST · строки 769–772

```
771 Вызывает check(AllExtensions.Contains(TagName) == false)
771 Вызывает AllExtensions.Add(TagName, ExtensionInterface)
```

<a id="sym-1389516"></a>

## FVisualLogger::UnregisterExtension

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 775 · function

```
void FVisualLogger::UnregisterExtension(FName TagName,FVisualLogExtensionInterface * ExtensionInterface)
```

Передаёт управление AllExtensions.Remove с аргументами TagName. Сам вызов записан как отдельная инструкция.

AST · строки 775–778

```
777 Вызывает AllExtensions.Remove(TagName)
```

<a id="sym-1389517"></a>

## FVisualLogger::GetExtensionForTag

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 781 · function

```
FVisualLogExtensionInterface * FVisualLogger::GetExtensionForTag(const FName TagName) const
```

AST · строки 781–784

```
783 Возвращает AllExtensions.Contains(TagName) ? AllExtensions[TagName] : nullptr
```

<a id="sym-1389518"></a>

## FVisualLogger::GetAllExtensions

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 787 · function

```
const TMap<FName,FVisualLogExtensionInterface * > & FVisualLogger::GetAllExtensions() const
```

Границы Ctags · строки 787–790

```
789 Возвращает AllExtensions
```

<a id="sym-1389519"></a>

## FVisualLogger::CheckVisualLogInputInternal

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 793 · prototype

```
UE_API bool FVisualLogger::CheckVisualLogInputInternal(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,UWorld ** OutWorld,FVisualLogEntry ** OutCurrentEntry)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389535)

Комментарий исходника

```
internal check for each usage of visual logger
```

<a id="sym-1389520"></a>

## FVisualLogger::GetRedirectionMap

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 796 · prototype

```
UE_API FOwnerToChildrenRedirectionMap & FVisualLogger::GetRedirectionMap(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360502)

<a id="sym-1389521"></a>

## FVisualLogger::GetChildToOwnerRedirectionMap

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 798 · function

```
FChildToOwnerRedirectionMap & FVisualLogger::GetChildToOwnerRedirectionMap()
```

Границы Ctags · строки 798–801

```
800 Возвращает ChildToOwnerMap
```

<a id="sym-1389522"></a>

## FVisualLogger::GetObjectToWorldMap

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 804 · function

```
FObjectToWorldMapType & FVisualLogger::GetObjectToWorldMap()
```

Границы Ctags · строки 804–807

```
806 Возвращает ObjectToWorldMap
```

<a id="sym-1389523"></a>

## FVisualLogger::AddClassToAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 809 · prototype

```
UE_API void FVisualLogger::AddClassToAllowList(UClass & InClass)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360460)

<a id="sym-1389524"></a>

## FVisualLogger::IsClassAllowed

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 810 · prototype

```
UE_API bool FVisualLogger::IsClassAllowed(const UClass & InClass) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360461)

<a id="sym-1389525"></a>

## FVisualLogger::AddObjectToAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 812 · prototype

```
UE_API void FVisualLogger::AddObjectToAllowList(const UObject & InObject)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360462)

<a id="sym-1389526"></a>

## FVisualLogger::ClearObjectAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 813 · prototype

```
UE_API void FVisualLogger::ClearObjectAllowList()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360463)

<a id="sym-1389527"></a>

## FVisualLogger::IsObjectAllowed

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 814 · prototype

```
UE_API bool FVisualLogger::IsObjectAllowed(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360464)

<a id="sym-1389528"></a>

## FVisualLogger::FVisualLoggerObjectEntryMap::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 819 · prototype

```
FVisualLogger::FVisualLoggerObjectEntryMap::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(EntriesAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

Комментарий исходника

```
Multithread access detector for map entries (adding/removing to/from the map or modifying an entry)
```

<a id="sym-1389529"></a>

## FVisualLogger::GetThreadCurrentEntryMap

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 824 · prototype

```
UE_API FVisualLoggerObjectEntryMap & FVisualLogger::GetThreadCurrentEntryMap()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360474)

<a id="sym-1389530"></a>

## FVisualLogger::GetLastEntryForObject

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 829 · prototype

```
UE_API FVisualLogEntry * FVisualLogger::GetLastEntryForObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360465)

Комментарий исходника

```
Retrieves last used entry for given UObject
@note this function can return null
```

<a id="sym-1389531"></a>

## FVisualLogger::GetEntryToWriteInternal

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 832 · prototype

```
UE_API FVisualLogEntry * FVisualLogger::GetEntryToWriteInternal(const UObject * Object,double TimeStamp,ECreateIfNeeded ShouldCreate)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360469)

Комментарий исходника

```
Get global entry to write where all logs are combined, not thread safe
```

<a id="sym-1389532"></a>

## FVisualLogger::CalculateEntryAllowLogging

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 835 · prototype

```
UE_API void FVisualLogger::CalculateEntryAllowLogging(FVisualLogEntry * CurrentEntry,const UObject * LogOwner,const UObject * Object) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360470)

Комментарий исходника

```
Figure out all conditions if this entry is allowed to log
```

<a id="sym-1389533"></a>

## FVisualLogger::FlushEntry

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 843 · prototype

```
UE_API void FVisualLogger::FlushEntry(FVisualLogEntry & Entry,const FObjectKey & ObjectKey)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360473)

Комментарий исходника

```
Serializes a single entry and resets it.
Method expects an initialized entry and will ensure otherwise.
```

<a id="sym-1389534"></a>

## FVisualLogger::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 898 · prototype

```
FVisualLogger::UE_MT_DECLARE_RW_ACCESS_DETECTOR(ThreadLocalMapListAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

Комментарий исходника

```
Multithread access detector for the list of thread local FVisualLoggerObjectEntryMap. Each map has its own MT detector for its entries.
```

<a id="sym-1389535"></a>

## FVisualLogger::CheckVisualLogInputInternal

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 918 · function

```
bool FVisualLogger::CheckVisualLogInputInternal(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,UWorld ** OutWorld,FVisualLogEntry ** OutCurrentEntry)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 918–921

```
920 Возвращает false
```

<a id="sym-1389536"></a>

## FVisualLogger::CreateEntryInternal

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 924 · prototype

```
UE_API bool FVisualLogger::CreateEntryInternal(const UObject * Object,FVisualLogEntry & OutEntry,FVisualLogger::FObjectNames & Names)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360456)

Комментарий исходника

```
Creates and sets up a LogEntry intended to be traced synchronously
```

<a id="sym-1389537"></a>

## FVisualLogger::SetIsRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 927 · function

```
void FVisualLogger::SetIsRecordingToFile(bool)
```

AST · строки 927–929

```
928 Пустое тело функции.
```

<a id="sym-1389538"></a>

## FVisualLogger::IsRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 932 · function

```
bool FVisualLogger::IsRecordingToFile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 932–935

```
934 Возвращает false
```

<a id="sym-1389539"></a>

## FVisualLogger::DiscardRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 938 · function

```
void FVisualLogger::DiscardRecordingToFile()
```

AST · строки 938–940

```
939 Пустое тело функции.
```

<a id="sym-1389540"></a>

## FVisualLogger::SetIsRecordingOnServer

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 942 · function

```
void FVisualLogger::SetIsRecordingOnServer(const bool)
```

AST · строки 942–944

```
943 Пустое тело функции.
```

<a id="sym-1389541"></a>

## FVisualLogger::IsRecordingOnServer

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 946 · function

```
bool FVisualLogger::IsRecordingOnServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 946–949

```
948 Возвращает false
```

<a id="sym-1389542"></a>

## FVisualLogger::AddClassToAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 951 · function

```
void FVisualLogger::AddClassToAllowList(UClass &)
```

AST · строки 951–953

```
952 Пустое тело функции.
```

<a id="sym-1389543"></a>

## FVisualLogger::RegisterExtension

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 956 · function

```
void FVisualLogger::RegisterExtension(FName TagName,FVisualLogExtensionInterface *)
```

AST · строки 956–958

```
957 Пустое тело функции.
```

<a id="sym-1389544"></a>

## FVisualLogger::UnregisterExtension

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 961 · function

```
void FVisualLogger::UnregisterExtension(FName TagName,FVisualLogExtensionInterface *)
```

AST · строки 961–963

```
962 Пустое тело функции.
```

<a id="sym-1389545"></a>

## FVisualLogger::GetAllExtensions

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 965 · function

```
const TMap<FName,FVisualLogExtensionInterface * > & FVisualLogger::GetAllExtensions() const
```

Границы Ctags · строки 965–970

```
968 Объявляет — static TMap<FName, FVisualLogExtensionInterface*> EmptyExtensionList;
969 Возвращает EmptyExtensionList
```

<a id="sym-1389546"></a>

## FVisualLogger::IsCategoryLogged

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 972 · function

```
bool FVisualLogger::IsCategoryLogged(const FLogCategoryBase &) const
```

Возвращает результат IsRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–975

```
974 Возвращает IsRecording()
```

<a id="sym-1389547"></a>

## FVisualLogger::IsCategoryAllowed

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 977 · function

```
bool FVisualLogger::IsCategoryAllowed(const FName &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 977–980

```
979 Возвращает true
```

<a id="sym-1389548"></a>

## FVisualLogger::AddCategoryToAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 982 · function

```
void FVisualLogger::AddCategoryToAllowList(FName)
```

AST · строки 982–984

```
983 Пустое тело функции.
```

<a id="sym-1389549"></a>

## FVisualLogger::ClearCategoryAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 986 · function

```
void FVisualLogger::ClearCategoryAllowList()
```

AST · строки 986–988

```
987 Пустое тело функции.
```

<a id="sym-1389550"></a>

## FVisualLogger::BlockAllCategories

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 990 · function

```
void FVisualLogger::BlockAllCategories(const bool)
```

AST · строки 990–992

```
991 Пустое тело функции.
```

<a id="sym-1389551"></a>

## FVisualLogger::GetEntryToWrite

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 994 · function

```
FVisualLogEntry * FVisualLogger::GetEntryToWrite(const UObject *,const FLogCategoryBase &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 994–997

```
996 Возвращает nullptr
```

<a id="sym-1389552"></a>

## FVisualLogger::Cleanup

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 999 · function

```
void FVisualLogger::Cleanup(UWorld *,bool bReleaseMemory=false)
```

AST · строки 999–1001

```
1000 Пустое тело функции.
```

<a id="sym-1389553"></a>

## FVisualLogger::AddDevice

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 1004 · function

```
void FVisualLogger::AddDevice(FVisualLogDevice * InDevice)
```

AST · строки 1004–1006

```
1005 Пустое тело функции.
```

<a id="sym-1389554"></a>

## FVisualLogger::RemoveDevice

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 1009 · function

```
void FVisualLogger::RemoveDevice(FVisualLogDevice *)
```

AST · строки 1009–1011

```
1010 Пустое тело функции.
```

<a id="sym-1389555"></a>

## FVisualLogger::GetDevices

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 1013 · function

```
const TArray<FVisualLogDevice * > & FVisualLogger::GetDevices() const
```

Границы Ctags · строки 1013–1017

```
1015 Объявляет — static TArray<FVisualLogDevice*> EmptyDeviceList;
1016 Возвращает EmptyDeviceList
```

<a id="sym-1389556"></a>

## FVisualLogger::ExecuteOnLastEntryForObject

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 1019 · function

```
bool FVisualLogger::ExecuteOnLastEntryForObject(const UObject *,TFunctionRef<void (FVisualLogEntry &)>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1019–1022

```
1021 Возвращает false
```

<a id="sym-1389557"></a>

## FVisualLogger::SetLogFileNameGetter

Source/Runtime/Engine/Public/VisualLogger/VisualLogger.h, строка 1024 · function

```
void FVisualLogger::SetLogFileNameGetter(const FVisualLogFilenameGetterDelegate & InLogFileNameGetter)
```

AST · строки 1024–1026

```
1025 Пустое тело функции.
```

<a id="sym-1389558"></a>

## IVisualLoggerDebugSnapshotInterface::GrabDebugSnapshot

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerDebugSnapshotInterface.h, строка 23 · function

```
void IVisualLoggerDebugSnapshotInterface::GrabDebugSnapshot(struct FVisualLogEntry * Snapshot) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1389559"></a>

## AVisualLoggerFilterVolume::AVisualLoggerFilterVolume

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerFilterVolume.h, строка 16 · prototype

```
AVisualLoggerFilterVolume::AVisualLoggerFilterVolume(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360532)

<a id="sym-1389560"></a>

## UVisualLoggerSettings::UVisualLoggerSettings

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerSettings.h, строка 18 · prototype

```
UVisualLoggerSettings::UVisualLoggerSettings()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389561"></a>

## UVisualLoggerSettings::SetUseVerbosityFilterWhenRecording

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerSettings.h, строка 30 · prototype

```
UE_API void UVisualLoggerSettings::SetUseVerbosityFilterWhenRecording(bool bEnable)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360546)

<a id="sym-1389562"></a>

## UVisualLoggerSettings::PostInitProperties

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerSettings.h, строка 33 · prototype

```
UE_API void UVisualLoggerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360547)

<a id="sym-1389563"></a>

## UVisualLoggerSettings::PostEditChangeProperty

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerSettings.h, строка 36 · prototype

```
UE_API void UVisualLoggerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360548)

<a id="sym-1389564"></a>

## FVisualLogEventBase::FVisualLogEventBase

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 94 · function

```
FVisualLogEventBase::FVisualLogEventBase(const FString & InName,const FString & InFriendlyDesc,ELogVerbosity::Type InVerbosity)
```

AST · строки 94–97

```
95 Инициализирует — : Name(InName), FriendlyDesc(InFriendlyDesc), Verbosity(InVerbosity)
96 Пустое тело функции.
```

<a id="sym-1389565"></a>

## FVisualLogEvent::FVisualLogEvent

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 110 · prototype

```
FVisualLogEvent::FVisualLogEvent()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389566"></a>

## FVisualLogEvent::FVisualLogEvent

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 111 · prototype

```
FVisualLogEvent::FVisualLogEvent(const FVisualLogEventBase & Event)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389663)

<a id="sym-1389567"></a>

## FVisualLogEvent::operator =

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 112 · prototype

```
FVisualLogEvent & FVisualLogEvent::operator =(const FVisualLogEventBase & Event)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389664)

<a id="sym-1389568"></a>

## operator ==

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 114 · function

```
bool operator ==(const FVisualLogEvent & Left,const FVisualLogEvent & Right)
```

Результат определяет оператор == для левого операнда Left.Name и правого операнда Right.Name.

AST · строки 114–117

```
116 Возвращает Left.Name == Right.Name
```

<a id="sym-1389569"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 130 · prototype

```
FVisualLogLine::FVisualLogLine()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389570"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 131 · prototype

```
FVisualLogLine::FVisualLogLine(FVisualLogLine && Other)
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389571"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 132 · prototype

```
FVisualLogLine::FVisualLogLine(const FVisualLogLine & Other)
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389572"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 133 · prototype

```
FVisualLogLine::FVisualLogLine(const FName & InCategory,ELogVerbosity::Type InVerbosity,const FString & InLine)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389665)

<a id="sym-1389573"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 134 · prototype

```
FVisualLogLine::FVisualLogLine(const FName & InCategory,ELogVerbosity::Type InVerbosity,const FString & InLine,int64 InUserData)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389666)

<a id="sym-1389574"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 135 · prototype

```
FVisualLogLine::FVisualLogLine(const FName & InCategory,ELogVerbosity::Type InVerbosity,const FString & InLine,const FColor & InColor,bool bInMonospace)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389667)

<a id="sym-1389575"></a>

## FVisualLogStatusCategory::FVisualLogStatusCategory

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 145 · prototype

```
FVisualLogStatusCategory::FVisualLogStatusCategory()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389576"></a>

## FVisualLogStatusCategory::FVisualLogStatusCategory

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 146 · function

```
FVisualLogStatusCategory::FVisualLogStatusCategory(const FString & InCategory)
```

AST · строки 146–149

```
147 Инициализирует — : Category(InCategory)
148 Пустое тело функции.
```

<a id="sym-1389577"></a>

## FVisualLogStatusCategory::Add

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 151 · prototype

```
void FVisualLogStatusCategory::Add(const FString & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389668)

<a id="sym-1389578"></a>

## FVisualLogStatusCategory::GetDesc

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 152 · prototype

```
bool FVisualLogStatusCategory::GetDesc(int32 Index,FString & Key,FString & Value) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360560)

<a id="sym-1389579"></a>

## FVisualLogStatusCategory::AddChild

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 153 · prototype

```
void FVisualLogStatusCategory::AddChild(const FVisualLogStatusCategory & Child)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389669)

<a id="sym-1389580"></a>

## FVisualLogShapeElement::FVisualLogShapeElement

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 158 · function

```
FVisualLogShapeElement::FVisualLogShapeElement(FVisualLogShapeElement && Other)
```

AST · строки 158–168

```
159 Инициализирует — : Description(MoveTemp(Other.Description)), Category(Other.Category), Verbosity(Other.Verbosity), Points(MoveTemp(Other.Points)), TransformationMatrix(Other.TransformationMatrix), UniqueId(Other.UniqueId), Type(Other.Type), Thickness(Other.Thickness)
167 Пустое тело функции.
```

<a id="sym-1389581"></a>

## FVisualLogShapeElement::FVisualLogShapeElement

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 170 · prototype

```
FVisualLogShapeElement::FVisualLogShapeElement(const FVisualLogShapeElement & Other)
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389582"></a>

## FVisualLogShapeElement::operator =

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 171 · prototype

```
FVisualLogShapeElement & FVisualLogShapeElement::operator =(const FVisualLogShapeElement & Other)
```

Явное объявление · строки 171–171

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1389583"></a>

## FVisualLogShapeElement::FVisualLogShapeElement

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 173 · prototype

```
FVisualLogShapeElement::FVisualLogShapeElement(EVisualLoggerShapeElement InType=EVisualLoggerShapeElement::Invalid)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360559)

<a id="sym-1389584"></a>

## FVisualLogShapeElement::FVisualLogShapeElement

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 174 · prototype

```
FVisualLogShapeElement::FVisualLogShapeElement(const FString & InDescription,const FColor & InColor,uint16 InThickness,const FName & InCategory)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389670)

<a id="sym-1389585"></a>

## FVisualLogShapeElement::SetColor

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 191 · prototype

```
void FVisualLogShapeElement::SetColor(const FColor & InColor)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389671)

<a id="sym-1389586"></a>

## FVisualLogShapeElement::GetType

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 192 · prototype

```
EVisualLoggerShapeElement FVisualLogShapeElement::GetType() const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389672)

<a id="sym-1389587"></a>

## FVisualLogShapeElement::SetType

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 193 · prototype

```
void FVisualLogShapeElement::SetType(EVisualLoggerShapeElement InType)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389673)

<a id="sym-1389588"></a>

## FVisualLogShapeElement::GetFColor

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 194 · prototype

```
FColor FVisualLogShapeElement::GetFColor() const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389674)

<a id="sym-1389589"></a>

## FVisualLogEntry::FVisualLogEntry

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 237 · prototype

```
FVisualLogEntry::FVisualLogEntry()
```

Явное объявление · строки 237–237

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389590"></a>

## FVisualLogEntry::ShouldLog

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 239 · function

```
bool FVisualLogEntry::ShouldLog(const ECreateIfNeeded ShouldCreate) const
```

AST · строки 239–244

```
243 Возвращает bIsAllowedToLog && ShouldCreate == ECreateIfNeeded::Create
```

<a id="sym-1389591"></a>

## FVisualLogEntry::ShouldFlush

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 246 · function

```
bool FVisualLogEntry::ShouldFlush(double InTimeStamp) const
```

AST · строки 246–250

```
249 Возвращает bIsInitialized && InTimeStamp > TimeStamp
```

<a id="sym-1389592"></a>

## FVisualLogEntry::InitializeEntry

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 252 · prototype

```
void FVisualLogEntry::InitializeEntry(const double InTimeStamp)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360561)

<a id="sym-1389593"></a>

## FVisualLogEntry::Reset

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 253 · prototype

```
void FVisualLogEntry::Reset()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360562)

<a id="sym-1389594"></a>

## FVisualLogEntry::SetPassedObjectAllowList

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 254 · prototype

```
void FVisualLogEntry::SetPassedObjectAllowList(const bool bPassed)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360563)

<a id="sym-1389595"></a>

## FVisualLogEntry::UpdateAllowedToLog

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 255 · prototype

```
void FVisualLogEntry::UpdateAllowedToLog()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360564)

<a id="sym-1389596"></a>

## FVisualLogEntry::AddText

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 257 · prototype

```
void FVisualLogEntry::AddText(const FString & TextLine,const FName & CategoryName,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360568)

<a id="sym-1389597"></a>

## FVisualLogEntry::AddPath

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 259 · prototype

```
void FVisualLogEntry::AddPath(const TArray<FVector> & Points,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),uint16 Thickness=0)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360570)

Комментарий исходника

```
path
```

<a id="sym-1389598"></a>

## FVisualLogEntry::AddLocation

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 261 · prototype

```
void FVisualLogEntry::AddLocation(const FVector & Point,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),uint16 Thickness=0)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360571)

Комментарий исходника

```
location
```

<a id="sym-1389599"></a>

## FVisualLogEntry::AddSphere

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 263 · prototype

```
void FVisualLogEntry::AddSphere(const FVector & Center,float Radius,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),bool bInUseWires=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360572)

Комментарий исходника

```
sphere
```

<a id="sym-1389600"></a>

## FVisualLogEntry::AddSegment

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 265 · prototype

```
void FVisualLogEntry::AddSegment(const FVector & Start,const FVector & End,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),uint16 Thickness=0)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360573)

Комментарий исходника

```
segment
```

<a id="sym-1389601"></a>

## FVisualLogEntry::AddBox

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 267 · prototype

```
void FVisualLogEntry::AddBox(const FBox & Box,const FMatrix & Matrix,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),uint16 Thickness=0,bool bInUseWires=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360576)

Комментарий исходника

```
box
```

<a id="sym-1389602"></a>

## FVisualLogEntry::AddCone

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 269 · prototype

```
void FVisualLogEntry::AddCone(const FVector & Origin,const FVector & Direction,float Length,float AngleWidth,float AngleHeight,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),uint16 Thickness=0,bool bInUseWires=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360578)

Комментарий исходника

```
cone
```

<a id="sym-1389603"></a>

## FVisualLogEntry::AddCylinder

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 271 · prototype

```
void FVisualLogEntry::AddCylinder(const FVector & Start,const FVector & End,float Radius,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),uint16 Thickness=0,bool bInUseWires=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360579)

Комментарий исходника

```
cylinder
```

<a id="sym-1389604"></a>

## FVisualLogEntry::AddCapsule

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 273 · prototype

```
void FVisualLogEntry::AddCapsule(const FVector & Base,float HalfHeight,float Radius,const FQuat & Rotation,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),bool bInUseWires=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360580)

Комментарий исходника

```
capsule
```

<a id="sym-1389605"></a>

## FVisualLogEntry::AddElement

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 275 · prototype

```
void FVisualLogEntry::AddElement(const FVisualLogShapeElement & Element)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360569)

Комментарий исходника

```
custom element
```

<a id="sym-1389606"></a>

## FVisualLogEntry::AddPulledConvex

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 277 · prototype

```
void FVisualLogEntry::AddPulledConvex(const TArray<FVector> & ConvexPoints,FVector::FReal MinZ,FVector::FReal MaxZ,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""))
```

[Разбор связанной реализации](symbols-1361.md#sym-1360581)

Комментарий исходника

```
NavArea or vertically pulled convex shape
```

<a id="sym-1389607"></a>

## FVisualLogEntry::AddMesh

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 279 · prototype

```
void FVisualLogEntry::AddMesh(const TArray<FVector> & Vertices,const TArray<int32> & Indices,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""))
```

[Разбор связанной реализации](symbols-1361.md#sym-1360582)

Комментарий исходника

```
3d Mesh
```

<a id="sym-1389608"></a>

## FVisualLogEntry::AddConvexElement

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 281 · prototype

```
void FVisualLogEntry::AddConvexElement(const TArray<FVector> & Points,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""))
```

[Разбор связанной реализации](symbols-1361.md#sym-1360583)

Комментарий исходника

```
2d convex
```

<a id="sym-1389609"></a>

## FVisualLogEntry::AddHistogramData

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 283 · prototype

```
void FVisualLogEntry::AddHistogramData(const FVector2D & DataSample,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FName & GraphName,const FName & DataName)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360584)

Комментарий исходника

```
histogram sample
```

<a id="sym-1389610"></a>

## FVisualLogEntry::AddArrow

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 285 · prototype

```
void FVisualLogEntry::AddArrow(const FVector & Start,const FVector & End,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White,const FString & Description=TEXT (""),const uint16 Mag=0)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360574)

Комментарий исходника

```
arrow
```

<a id="sym-1389611"></a>

## FVisualLogEntry::AddBoxes

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 287 · prototype

```
void FVisualLogEntry::AddBoxes(const TArray<FBox> & Boxes,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color=FColor::White)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360577)

Комментарий исходника

```
boxes
```

<a id="sym-1389612"></a>

## FVisualLogEntry::AddCircle

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 289 · prototype

```
void FVisualLogEntry::AddCircle(const FVector & Center,const FVector & UpAxis,const float Radius,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description=TEXT (""),uint16 Thickness=0,bool bInUseWires=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360575)

Комментарий исходника

```
circle
```

<a id="sym-1389613"></a>

## FVisualLogEntry::AddCoordinateSystem

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 291 · prototype

```
void FVisualLogEntry::AddCoordinateSystem(const FVector & AxisLoc,const FRotator & AxisRot,const float Scale,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description=TEXT (""),uint16 Thickness=0)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360585)

Комментарий исходника

```
coordinate system
```

<a id="sym-1389614"></a>

## FVisualLogEntry::AddDataBlock

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 294 · prototype

```
FVisualLogDataBlock & FVisualLogEntry::AddDataBlock(const FString & TagName,const TArray<uint8> & BlobDataArray,const FName & CategoryName,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360586)

Комментарий исходника

```
Custom data block
```

<a id="sym-1389615"></a>

## FVisualLogEntry::AddEvent

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 296 · prototype

```
int32 FVisualLogEntry::AddEvent(const FVisualLogEventBase & Event)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360565)

Комментарий исходника

```
Event
```

<a id="sym-1389616"></a>

## FVisualLogEntry::FindStatusIndex

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 298 · prototype

```
int32 FVisualLogEntry::FindStatusIndex(const FString & CategoryName)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389675)

Комментарий исходника

```
find index of status category
```

<a id="sym-1389617"></a>

## FVisualLogEntry::MoveTo

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 301 · prototype

```
void FVisualLogEntry::MoveTo(FVisualLogEntry & Other)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360567)

Комментарий исходника

```
Moves all content to provided entry and reseting our content.
```

<a id="sym-1389618"></a>

## FVisualLogDevice::FVisualLogEntryItem::FVisualLogEntryItem

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 312 · function

```
FVisualLogDevice::FVisualLogEntryItem::FVisualLogEntryItem()
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1389619"></a>

## FVisualLogDevice::FVisualLogEntryItem::FVisualLogEntryItem

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 313 · function

```
FVisualLogDevice::FVisualLogEntryItem::FVisualLogEntryItem(const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

AST · строки 313–318

```
314 Инициализирует — : OwnerName(InOwnerName) , OwnerDisplayName(InOwnerDisplayName) , OwnerClassName(InOwnerClassName) , Entry(InLogEntry)
318 Пустое тело функции.
```

<a id="sym-1389620"></a>

## FVisualLogDevice::~FVisualLogDevice

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 326 · prototype

```
FVisualLogDevice::~FVisualLogDevice()
```

Явное объявление · строки 326–326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389621"></a>

## FVisualLogDevice::Serialize

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 327 · prototype

```
void FVisualLogDevice::Serialize(const UObject * LogOwner,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389622"></a>

## FVisualLogDevice::Cleanup

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 328 · function

```
void FVisualLogDevice::Cleanup(bool bReleaseMemory=false)
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-1389623"></a>

## FVisualLogDevice::StartRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 329 · function

```
void FVisualLogDevice::StartRecordingToFile(double TimeStamp)
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-1389624"></a>

## FVisualLogDevice::StopRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 330 · function

```
void FVisualLogDevice::StopRecordingToFile(double TimeStamp)
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-1389625"></a>

## FVisualLogDevice::DiscardRecordingToFile

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 331 · function

```
void FVisualLogDevice::DiscardRecordingToFile()
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-1389626"></a>

## FVisualLogDevice::SetFileName

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 332 · function

```
void FVisualLogDevice::SetFileName(const FString & InFileName)
```

AST · строки 332–332

```
332 Пустое тело функции.
```

<a id="sym-1389627"></a>

## FVisualLogDevice::GetRecordedLogs

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 333 · function

```
void FVisualLogDevice::GetRecordedLogs(TArray<FVisualLogEntryItem> & OutLogs) const
```

AST · строки 333–333

```
333 Пустое тело функции.
```

<a id="sym-1389628"></a>

## FVisualLogDevice::HasFlags

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 334 · function

```
bool FVisualLogDevice::HasFlags(int32 InFlags) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 334–334

```
334 Возвращает false
```

<a id="sym-1389629"></a>

## FVisualLogDevice::GetSessionGUID

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 335 · function

```
FGuid FVisualLogDevice::GetSessionGUID() const
```

AST · строки 335–335

```
335 Возвращает SessionGUID
```

<a id="sym-1389630"></a>

## FVisualLogDevice::GetShortSessionID

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 336 · function

```
uint32 FVisualLogDevice::GetShortSessionID() const
```

Возвращает результат индексирования SessionGUID значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа SessionGUID.

AST · строки 336–336

```
336 Возвращает SessionGUID[0]
```

<a id="sym-1389631"></a>

## FVisualLoggerHelpers::Serialize

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 344 · prototype

```
FArchive & FVisualLoggerHelpers::Serialize(FArchive & Ar,TArray<FVisualLogDevice::FVisualLogEntryItem> & RecordedLogs)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360599)

<a id="sym-1389632"></a>

## FVisualLoggerCategoryVerbosityPair::FVisualLoggerCategoryVerbosityPair

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 351 · function

```
FVisualLoggerCategoryVerbosityPair::FVisualLoggerCategoryVerbosityPair(FName Category,ELogVerbosity::Type InVerbosity)
```

AST · строки 351–351

```
351 Инициализирует — : CategoryName(Category), Verbosity(InVerbosity)
351 Пустое тело функции.
```

<a id="sym-1389633"></a>

## operator ==

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 356 · function

```
bool operator ==(const FVisualLoggerCategoryVerbosityPair & A,const FVisualLoggerCategoryVerbosityPair & B)
```

AST · строки 356–360

```
358 Возвращает A.CategoryName == B.CategoryName && A.Verbosity == B.Verbosity
```

<a id="sym-1389634"></a>

## FVisualLoggerHelpers::GetCategories

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 365 · prototype

```
void FVisualLoggerHelpers::GetCategories(const FVisualLogEntry & RecordedLogs,TArray<FVisualLoggerCategoryVerbosityPair> & OutCategories)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360600)

<a id="sym-1389635"></a>

## FVisualLoggerHelpers::GetHistogramCategories

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 366 · prototype

```
void FVisualLoggerHelpers::GetHistogramCategories(const FVisualLogEntry & RecordedLogs,TMap<FString,TArray<FString>> & OutCategories)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360601)

<a id="sym-1389636"></a>

## IVisualLoggerEditorInterface::GetRowClassName

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 371 · prototype

```
const FName & IVisualLoggerEditorInterface::GetRowClassName(FName RowName) const
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389637"></a>

## IVisualLoggerEditorInterface::GetSelectedItemIndex

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 372 · prototype

```
int32 IVisualLoggerEditorInterface::GetSelectedItemIndex(FName RowName) const
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389638"></a>

## IVisualLoggerEditorInterface::GetRowItems

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 373 · prototype

```
const TArray<FVisualLogDevice::FVisualLogEntryItem> & IVisualLoggerEditorInterface::GetRowItems(FName RowName)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389639"></a>

## IVisualLoggerEditorInterface::GetSelectedItem

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 374 · prototype

```
const FVisualLogDevice::FVisualLogEntryItem & IVisualLoggerEditorInterface::GetSelectedItem(FName RowName) const
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389640"></a>

## IVisualLoggerEditorInterface::GetSelectedRows

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 376 · prototype

```
const TArray<FName> & IVisualLoggerEditorInterface::GetSelectedRows() const
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389641"></a>

## IVisualLoggerEditorInterface::IsRowVisible

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 377 · prototype

```
bool IVisualLoggerEditorInterface::IsRowVisible(FName RowName) const
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389642"></a>

## IVisualLoggerEditorInterface::IsItemVisible

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 378 · prototype

```
bool IVisualLoggerEditorInterface::IsItemVisible(FName RowName,int32 ItemIndex) const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389643"></a>

## IVisualLoggerEditorInterface::GetWorld

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 379 · prototype

```
UWorld * IVisualLoggerEditorInterface::GetWorld() const
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389644"></a>

## IVisualLoggerEditorInterface::GetHelperActor

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 380 · prototype

```
AActor * IVisualLoggerEditorInterface::GetHelperActor(UWorld * InWorld=nullptr) const
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389645"></a>

## IVisualLoggerEditorInterface::MatchCategoryFilters

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 382 · prototype

```
bool IVisualLoggerEditorInterface::MatchCategoryFilters(const FString & String,ELogVerbosity::Type Verbosity=ELogVerbosity::All)
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389646"></a>

## FVisualLogExtensionInterface::~FVisualLogExtensionInterface

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 388 · prototype

```
FVisualLogExtensionInterface::~FVisualLogExtensionInterface()
```

Явное объявление · строки 388–388

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389647"></a>

## FVisualLogExtensionInterface::ResetData

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 390 · prototype

```
void FVisualLogExtensionInterface::ResetData(IVisualLoggerEditorInterface * EdInterface)
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389648"></a>

## FVisualLogExtensionInterface::DrawData

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 391 · prototype

```
void FVisualLogExtensionInterface::DrawData(IVisualLoggerEditorInterface * EdInterface,UCanvas * Canvas)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389649"></a>

## FVisualLogExtensionInterface::OnItemsSelectionChanged

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 393 · function

```
void FVisualLogExtensionInterface::OnItemsSelectionChanged(IVisualLoggerEditorInterface * EdInterface)
```

Границы Ctags · строки 393–393

```
393 Пустое тело функции.
```

<a id="sym-1389650"></a>

## FVisualLogExtensionInterface::OnLogLineSelectionChanged

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 394 · function

```
void FVisualLogExtensionInterface::OnLogLineSelectionChanged(IVisualLoggerEditorInterface * EdInterface,TSharedPtr<FLogEntryItem> SelectedItem,int64 UserData)
```

Границы Ctags · строки 394–394

```
394 Пустое тело функции.
```

<a id="sym-1389651"></a>

## FVisualLogExtensionInterface::OnScrubPositionChanged

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 395 · function

```
void FVisualLogExtensionInterface::OnScrubPositionChanged(IVisualLoggerEditorInterface * EdInterface,double NewScrubPosition,bool bScrubbing)
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-1389652"></a>

## operator <<

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 398 · prototype

```
FArchive & operator <<(FArchive & Ar,FVisualLogDevice::FVisualLogEntryItem & FrameCacheItem)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360595)

<a id="sym-1389653"></a>

## FVisualLoggerHelpers::Serialize

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 404 · prototype

```
FArchive & FVisualLoggerHelpers::Serialize(FArchive & Ar,FName & Name)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360596)

<a id="sym-1389654"></a>

## FVisualLoggerHelpers::GenerateTemporaryFilename

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 407 · prototype

```
FString FVisualLoggerHelpers::GenerateTemporaryFilename(const FString & FileExt)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360597)

<a id="sym-1389655"></a>

## FVisualLoggerHelpers::GenerateFilename

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 408 · prototype

```
FString FVisualLoggerHelpers::GenerateFilename(const FString & TempFileName,const FString & Prefix,double StartRecordingTime,double EndTimeStamp)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360598)

<a id="sym-1389656"></a>

## operator <<

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 413 · prototype

```
FArchive & operator <<(FArchive & Ar,FVisualLogDataBlock & Data)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360587)

<a id="sym-1389657"></a>

## operator <<

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 414 · prototype

```
FArchive & operator <<(FArchive & Ar,FVisualLogHistogramSample & Sample)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360588)

<a id="sym-1389658"></a>

## operator <<

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 415 · prototype

```
FArchive & operator <<(FArchive & Ar,FVisualLogShapeElement & Element)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360590)

<a id="sym-1389659"></a>

## operator <<

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 416 · prototype

```
FArchive & operator <<(FArchive & Ar,FVisualLogEvent & Event)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360591)

<a id="sym-1389660"></a>

## operator <<

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 417 · prototype

```
FArchive & operator <<(FArchive & Ar,FVisualLogLine & LogLine)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360592)

<a id="sym-1389661"></a>

## operator <<

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 418 · prototype

```
FArchive & operator <<(FArchive & Ar,FVisualLogStatusCategory & Status)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360593)

<a id="sym-1389662"></a>

## operator <<

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 419 · prototype

```
FArchive & operator <<(FArchive & Ar,FVisualLogEntry & LogEntry)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360594)

<a id="sym-1389663"></a>

## FVisualLogEvent::FVisualLogEvent

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 424 · function

```
FVisualLogEvent::FVisualLogEvent(const FVisualLogEventBase & Event)
```

AST · строки 424–429

```
425 Инициализирует — : Name(Event.Name) , UserFriendlyDesc(Event.FriendlyDesc) , Verbosity(Event.Verbosity)
428 Пустое тело функции.
```

<a id="sym-1389664"></a>

## FVisualLogEvent::operator =

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 432 · function

```
FVisualLogEvent & FVisualLogEvent::operator =(const FVisualLogEventBase & Event)
```

Границы Ctags · строки 432–438

```
434 Записывает в Name значение Event.Name
435 Записывает в UserFriendlyDesc значение Event.FriendlyDesc
436 Записывает в Verbosity значение Event.Verbosity
437 Возвращает *this
```

<a id="sym-1389665"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 441 · function

```
FVisualLogLine::FVisualLogLine(const FName & InCategory,ELogVerbosity::Type InVerbosity,const FString & InLine)
```

AST · строки 441–447

```
442 Инициализирует — : Line(InLine) , Category(InCategory) , Verbosity(InVerbosity)
445 Пустое тело функции.
```

<a id="sym-1389666"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 450 · function

```
FVisualLogLine::FVisualLogLine(const FName & InCategory,ELogVerbosity::Type InVerbosity,const FString & InLine,int64 InUserData)
```

AST · строки 450–457

```
451 Инициализирует — : Line(InLine) , Category(InCategory) , Verbosity(InVerbosity) , UserData(InUserData)
455 Пустое тело функции.
```

<a id="sym-1389667"></a>

## FVisualLogLine::FVisualLogLine

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 460 · function

```
FVisualLogLine::FVisualLogLine(const FName & InCategory,ELogVerbosity::Type InVerbosity,const FString & InLine,const FColor & InColor,bool bInMonospace)
```

AST · строки 460–468

```
461 Инициализирует — : Line(InLine) , Category(InCategory) , Verbosity(InVerbosity) , Color(InColor) , bMonospace(bInMonospace)
466 Пустое тело функции.
```

<a id="sym-1389668"></a>

## FVisualLogStatusCategory::Add

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 471 · function

```
void FVisualLogStatusCategory::Add(const FString & Key,const FString & Value)
```

AST · строки 471–474

```
473 Вызывает Data.Add(FString(Key).AppendChar(TEXT('|')) + Value)
```

<a id="sym-1389669"></a>

## FVisualLogStatusCategory::AddChild

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 477 · function

```
void FVisualLogStatusCategory::AddChild(const FVisualLogStatusCategory & Child)
```

Передаёт управление Children.Add с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает Children.Add(Child)
```

<a id="sym-1389670"></a>

## FVisualLogShapeElement::FVisualLogShapeElement

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 483 · function

```
FVisualLogShapeElement::FVisualLogShapeElement(const FString & InDescription,const FColor & InColor,uint16 InThickness,const FName & InCategory)
```

AST · строки 483–489

```
484 Инициализирует — : Description(InDescription) , Category(InCategory) , Thickness(InThickness)
488 Вызывает SetColor(InColor)
```

<a id="sym-1389671"></a>

## FVisualLogShapeElement::SetColor

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 492 · function

```
void FVisualLogShapeElement::SetColor(const FColor & InColor)
```

AST · строки 492–495

```
494 Записывает в Color значение (uint8)(((InColor.DWColor() >> 30) << 6) | (((InColor.DWColor() & 0x00ff0000) >> 22) << 4) | (((InColor.DWColor() & 0x0000ff00) >> 14) << 2) | ((InColor.DWColor() & 0x000000ff) >> 6))
```

<a id="sym-1389672"></a>

## FVisualLogShapeElement::GetType

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 498 · function

```
EVisualLoggerShapeElement FVisualLogShapeElement::GetType() const
```

AST · строки 498–501

```
500 Возвращает Type
```

<a id="sym-1389673"></a>

## FVisualLogShapeElement::SetType

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 504 · function

```
void FVisualLogShapeElement::SetType(EVisualLoggerShapeElement InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 504–507

```
506 Записывает в Type значение InType
```

<a id="sym-1389674"></a>

## FVisualLogShapeElement::GetFColor

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 510 · function

```
FColor FVisualLogShapeElement::GetFColor() const
```

AST · строки 510–515

```
512 Объявляет — FColor RetColor(((Color & 0xc0) << 24) | ((Color & 0x30) << 18) | ((Color & 0x0c) << 12) | ((Color & 0x03) << 6));
513 Записывает в RetColor.A значение (RetColor.A * 255) / 192
514 Возвращает RetColor
```

<a id="sym-1389675"></a>

## FVisualLogEntry::FindStatusIndex

Source/Runtime/Engine/Public/VisualLogger/VisualLoggerTypes.h, строка 518 · function

```
int32 FVisualLogEntry::FindStatusIndex(const FString & CategoryName)
```

AST · строки 518–529

```
520 Цикл — for (int32 TestCategoryIndex = 0; TestCategoryIndex < Status.Num(); TestCategoryIndex++)
522   Если (Status[TestCategoryIndex].Category == CategoryName)
524     Возвращает TestCategoryIndex
528 Возвращает INDEX_NONE
```

<a id="sym-1389676"></a>

## FVolumetricCloudSceneProxy::FVolumetricCloudSceneProxy

Source/Runtime/Engine/Public/VolumetricCloudProxy.h, строка 25 · prototype

```
FVolumetricCloudSceneProxy::FVolumetricCloudSceneProxy(const UVolumetricCloudComponent * InComponent)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360685)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1389677"></a>

## FVolumetricCloudSceneProxy::~FVolumetricCloudSceneProxy

Source/Runtime/Engine/Public/VolumetricCloudProxy.h, строка 26 · prototype

```
FVolumetricCloudSceneProxy::~FVolumetricCloudSceneProxy()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360686)

<a id="sym-1389678"></a>

## FVolumetricCloudSceneProxy::GetCloudVolumeMaterial

Source/Runtime/Engine/Public/VolumetricCloudProxy.h, строка 28 · function

```
UMaterialInterface * FVolumetricCloudSceneProxy::GetCloudVolumeMaterial() const
```

AST · строки 28–28

```
28 Возвращает CloudVolumeMaterial
```

<a id="sym-1389679"></a>

## FWeightedRandomSampler::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 31 · prototype

```
FWeightedRandomSampler::DECLARE_TYPE_LAYOUT(FWeightedRandomSampler,Abstract)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1389680"></a>

## FWeightedRandomSampler::FWeightedRandomSampler

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 33 · prototype

```
FWeightedRandomSampler::FWeightedRandomSampler()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360689)

<a id="sym-1389681"></a>

## FWeightedRandomSampler::~FWeightedRandomSampler

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 34 · prototype

```
FWeightedRandomSampler::~FWeightedRandomSampler()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360690)

<a id="sym-1389682"></a>

## FWeightedRandomSampler::GetEntryIndex

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 40 · function

```
int32 FWeightedRandomSampler::GetEntryIndex(float R0,float R1) const
```

AST · строки 40–48

```
42 Если (Prob.Num() > 0)
44   Объявляет — int32 Idx = FMath::Clamp((int32)(R0 * float(Prob.Num())), 0, Prob.Num() - 1);
45   Возвращает R1 < Prob[Idx] ? Idx : Alias[Idx]
47 Возвращает INDEX_NONE
```

<a id="sym-1389683"></a>

## FWeightedRandomSampler::GetTotalWeight

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 50 · function

```
float FWeightedRandomSampler::GetTotalWeight() const
```

AST · строки 50–50

```
50 Возвращает TotalWeight
```

<a id="sym-1389684"></a>

## FWeightedRandomSampler::Initialize

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 52 · prototype

```
void FWeightedRandomSampler::Initialize()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360691)

<a id="sym-1389685"></a>

## FWeightedRandomSampler::Serialize

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 54 · prototype

```
void FWeightedRandomSampler::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360692)

<a id="sym-1389686"></a>

## FWeightedRandomSampler::GetNumEntries

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 56 · function

```
int32 FWeightedRandomSampler::GetNumEntries() const
```

Возвращает результат Prob.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает Prob.Num()
```

<a id="sym-1389687"></a>

## FWeightedRandomSampler::GetProb

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 58 · function

```
TArrayView<const float> FWeightedRandomSampler::GetProb() const
```

AST · строки 58–58

```
58 Возвращает Prob
```

<a id="sym-1389688"></a>

## FWeightedRandomSampler::GetAlias

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 59 · function

```
TArrayView<const int32> FWeightedRandomSampler::GetAlias() const
```

AST · строки 59–59

```
59 Возвращает Alias
```

<a id="sym-1389689"></a>

## FWeightedRandomSampler::GetWeights

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 64 · prototype

```
float FWeightedRandomSampler::GetWeights(TArray<float> & OutWeights)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389690"></a>

## FWeightedRandomSampler::LAYOUT_FIELD

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 66 · prototype

```
FWeightedRandomSampler::LAYOUT_FIELD(TMemoryImageArray<float>,Prob)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389691"></a>

## FWeightedRandomSampler::LAYOUT_FIELD

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 67 · prototype

```
FWeightedRandomSampler::LAYOUT_FIELD(TMemoryImageArray<int32>,Alias)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389692"></a>

## FWeightedRandomSampler::LAYOUT_FIELD

Source/Runtime/Engine/Public/WeightedRandomSampler.h, строка 68 · prototype

```
FWeightedRandomSampler::LAYOUT_FIELD(float,TotalWeight)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1389693"></a>

## FTraceHandle::FTraceHandle

Source/Runtime/Engine/Public/WorldCollision.h, строка 36 · function

```
FTraceHandle::FTraceHandle()
```

AST · строки 36–36

```
36 Инициализирует — : _Handle(0)
36 Пустое тело функции.
```

<a id="sym-1389694"></a>

## FTraceHandle::FTraceHandle

Source/Runtime/Engine/Public/WorldCollision.h, строка 37 · function

```
FTraceHandle::FTraceHandle(uint32 InFrameNumber,uint32 InIndex,bool bInTransactional=false)
```

AST · строки 37–42

```
39 Записывает в _Data.FrameNumber значение InFrameNumber
40 Записывает в _Data.Index значение InIndex
41 Записывает в bTransactional значение bInTransactional
```

<a id="sym-1389695"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldCollision.h, строка 44 · function

```
uint32 GetTypeHash(const FTraceHandle & Handle)
```

Возвращает результат GetTypeHash с аргументами Handle._Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetTypeHash(Handle._Handle)
```

<a id="sym-1389696"></a>

## FTraceHandle::operator ==

Source/Runtime/Engine/Public/WorldCollision.h, строка 49 · function

```
bool FTraceHandle::operator ==(FTraceHandle const & Other) const
```

Результат определяет оператор == для левого операнда Other._Handle и правого операнда _Handle.

AST · строки 49–52

```
51 Возвращает Other._Handle == _Handle
```

<a id="sym-1389697"></a>

## FTraceHandle::operator !=

Source/Runtime/Engine/Public/WorldCollision.h, строка 54 · function

```
bool FTraceHandle::operator !=(FTraceHandle const & Other) const
```

Результат определяет оператор != для левого операнда Other._Handle и правого операнда _Handle.

AST · строки 54–57

```
56 Возвращает Other._Handle != _Handle
```

<a id="sym-1389698"></a>

## FTraceHandle::IsValid

Source/Runtime/Engine/Public/WorldCollision.h, строка 59 · function

```
bool FTraceHandle::IsValid() const
```

Результат определяет оператор != для левого операнда _Handle и правого операнда 0.

AST · строки 59–62

```
61 Возвращает _Handle != 0
```

<a id="sym-1389699"></a>

## FTraceHandle::Invalidate

Source/Runtime/Engine/Public/WorldCollision.h, строка 64 · function

```
void FTraceHandle::Invalidate()
```

Выполняет присваивание _Handle из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в _Handle значение 0
```

<a id="sym-1389700"></a>

## FTraceHandle::IsTransactional

Source/Runtime/Engine/Public/WorldCollision.h, строка 69 · function

```
bool FTraceHandle::IsTransactional() const
```

AST · строки 69–72

```
71 Возвращает bTransactional
```

<a id="sym-1389701"></a>

## FCollisionParameters::FCollisionParameters

Source/Runtime/Engine/Public/WorldCollision.h, строка 91 · function

```
FCollisionParameters::FCollisionParameters()
```

AST · строки 91–94

```
92 Инициализирует — : CollisionQueryParam(NAME_None, TStatId())
93 Пустое тело функции.
```

<a id="sym-1389702"></a>

## FBaseTraceDatum::FBaseTraceDatum

Source/Runtime/Engine/Public/WorldCollision.h, строка 120 · function

```
FBaseTraceDatum::FBaseTraceDatum()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1389703"></a>

## FBaseTraceDatum::Set

Source/Runtime/Engine/Public/WorldCollision.h, строка 123 · prototype

```
void FBaseTraceDatum::Set(UWorld * World,const FCollisionShape & InCollisionShape,const FCollisionQueryParams & Param,const struct FCollisionResponseParams & InResponseParam,const struct FCollisionObjectQueryParams & InObjectQueryParam,ECollisionChannel Channel,uint32 InUserData,int32 FrameCounter)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319614)

Комментарий исходника

```
Set functions for each Shape type
```

<a id="sym-1389704"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldCollision.h, строка 137 · prototype

```
DECLARE_DELEGATE_TwoParams(FTraceDelegate,const FTraceHandle &,FTraceDatum &)
```

Явное объявление · строки 137–137

```
Объявляет одноадресный делегат. Аргументы объявления — (FTraceDelegate,const FTraceHandle &,FTraceDatum &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1389705"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldCollision.h, строка 145 · prototype

```
DECLARE_DELEGATE_TwoParams(FOverlapDelegate,const FTraceHandle &,FOverlapDatum &)
```

Явное объявление · строки 145–145

```
Объявляет одноадресный делегат. Аргументы объявления — (FOverlapDelegate,const FTraceHandle &,FOverlapDatum &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1389706"></a>

## FTraceDatum::FTraceDatum

Source/Runtime/Engine/Public/WorldCollision.h, строка 183 · prototype

```
FTraceDatum::FTraceDatum()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319615)

<a id="sym-1389707"></a>

## FTraceDatum::FTraceDatum

Source/Runtime/Engine/Public/WorldCollision.h, строка 186 · prototype

```
FTraceDatum::FTraceDatum(UWorld * World,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Param,const struct FCollisionResponseParams & InResponseParam,const struct FCollisionObjectQueryParams & InObjectQueryParam,ECollisionChannel Channel,uint32 InUserData,EAsyncTraceType InTraceType,const FVector & InStart,const FVector & InEnd,const FQuat & InRot,const FTraceDelegate * InDelegate,int32 FrameCounter)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319616)

Комментарий исходника

```
Set Trace Datum for each shape type *
```

<a id="sym-1389708"></a>

## FOverlapDatum::FOverlapDatum

Source/Runtime/Engine/Public/WorldCollision.h, строка 211 · prototype

```
FOverlapDatum::FOverlapDatum()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319617)

<a id="sym-1389709"></a>

## FOverlapDatum::FOverlapDatum

Source/Runtime/Engine/Public/WorldCollision.h, строка 213 · prototype

```
FOverlapDatum::FOverlapDatum(UWorld * World,const FCollisionShape & CollisionShape,const FCollisionQueryParams & Param,const struct FCollisionResponseParams & InResponseParam,const struct FCollisionObjectQueryParams & InObjectQueryParam,ECollisionChannel Channel,uint32 InUserData,const FVector & InPos,const FQuat & InRot,const FOverlapDelegate * InDelegate,int32 FrameCounter)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319618)

<a id="sym-1389710"></a>

## AsyncTraceData::AsyncTraceData

Source/Runtime/Engine/Public/WorldCollision.h, строка 283 · prototype

```
AsyncTraceData::AsyncTraceData()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319653)

<a id="sym-1389711"></a>

## AsyncTraceData::~AsyncTraceData

Source/Runtime/Engine/Public/WorldCollision.h, строка 284 · prototype

```
AsyncTraceData::~AsyncTraceData()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319654)

<a id="sym-1389712"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/WorldCollision.h, строка 289 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCollision,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1389713"></a>

## FWorldCookPackageSplitter::DEFINE_COOKPACKAGE_SPLITTER

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 17 · prototype

```
FWorldCookPackageSplitter::DEFINE_COOKPACKAGE_SPLITTER(FWorldCookPackageSplitter,UWorld)
```

[Одноимённые определения макроса](macros.md#macro-398)

<a id="sym-1389714"></a>

## FWorldCookPackageSplitter::~FWorldCookPackageSplitter

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 20 · prototype

```
FWorldCookPackageSplitter::~FWorldCookPackageSplitter()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361202)

<a id="sym-1389715"></a>

## FWorldCookPackageSplitter::ISubSplitter::~ISubSplitter

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 24 · prototype

```
FWorldCookPackageSplitter::ISubSplitter::~ISubSplitter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389716"></a>

## FWorldCookPackageSplitter::ISubSplitter::GetGenerateList

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 25 · prototype

```
TArray<ICookPackageSplitter::FGeneratedPackage> FWorldCookPackageSplitter::ISubSplitter::GetGenerateList(const UPackage * OwnerPackage)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389717"></a>

## FWorldCookPackageSplitter::ISubSplitter::RequiresEmptyPackageBeforePopulate

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 26 · prototype

```
TOptional<bool> FWorldCookPackageSplitter::ISubSplitter::RequiresEmptyPackageBeforePopulate(const UPackage * Package)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389718"></a>

## FWorldCookPackageSplitter::ISubSplitter::PopulateGeneratedPackage

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 27 · prototype

```
bool FWorldCookPackageSplitter::ISubSplitter::PopulateGeneratedPackage(ICookPackageSplitter::FPopulateContext & PopulateContext)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389719"></a>

## FWorldCookPackageSplitter::ISubSplitter::PopulateGeneratorPackage

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 28 · prototype

```
bool FWorldCookPackageSplitter::ISubSplitter::PopulateGeneratorPackage(ICookPackageSplitter::FPopulateContext & PopulateContext)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389720"></a>

## FWorldCookPackageSplitter::ISubSplitter::SkipSaveGeneratorPackage

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 33 · prototype

```
TOptional<bool> FWorldCookPackageSplitter::ISubSplitter::SkipSaveGeneratorPackage(const UPackage * OwnerPackage)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389721"></a>

## FWorldCookPackageSplitter::ISubSplitter::Teardown

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 34 · prototype

```
void FWorldCookPackageSplitter::ISubSplitter::Teardown(ICookPackageSplitter::ETeardown Status)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1389722"></a>

## FWorldCookPackageSplitter::RegisterCookPackageSubSplitterFactory

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 44 · prototype

```
UE_API void FWorldCookPackageSplitter::RegisterCookPackageSubSplitterFactory(UClass * Class,FSubSplitterFactory Factory)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 417](symbols-1363.md#sym-1362862)

<a id="sym-1389723"></a>

## FWorldCookPackageSplitter::UnregisterCookPackageSubSplitterFactory

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 45 · prototype

```
UE_API void FWorldCookPackageSplitter::UnregisterCookPackageSubSplitterFactory(UClass * Class)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361204)

<a id="sym-1389724"></a>

## FWorldCookPackageSplitter::ForEachRegisteredCookPackageSubSplitterFactories

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 51 · function

```
bool FWorldCookPackageSplitter::ForEachRegisteredCookPackageSubSplitterFactories(FuncType Func)
```

AST · строки 51–62

```
53 Объявляет — TOverrideVoidReturnInvoker Invoker(true, Func);
54 Перебор — for (const TPair<UClass*, FSubSplitterFactory>& RegisteredCookPackageSubSplitterFactory : RegisteredCookPackageSubSplitterFactories)
56   Если (!Invoker(RegisteredCookPackageSubSplitterFactory.Value))
58     Возвращает false
61 Возвращает true
```

<a id="sym-1389725"></a>

## FWorldCookPackageSplitter::AddReferencedObjects

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 65 · prototype

```
void FWorldCookPackageSplitter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361206)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-1389726"></a>

## FWorldCookPackageSplitter::GetReferencerName

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 66 · prototype

```
FString FWorldCookPackageSplitter::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361207)

<a id="sym-1389727"></a>

## FWorldCookPackageSplitter::ShouldSplit

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 70 · prototype

```
bool FWorldCookPackageSplitter::ShouldSplit(UObject * SplitData)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361208)

Комментарий исходника

```
~ Begin of ICookPackageSplitter
```

<a id="sym-1389728"></a>

## FWorldCookPackageSplitter::GetSplitterDebugName

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 71 · function

```
FString FWorldCookPackageSplitter::GetSplitterDebugName()
```

Возвращает результат TEXT с аргументами "FWorldCookPackageSplitter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает TEXT("FWorldCookPackageSplitter")
```

<a id="sym-1389729"></a>

## FWorldCookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 73 · prototype

```
bool FWorldCookPackageSplitter::UseInternalReferenceToAvoidGarbageCollect()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361210)

<a id="sym-1389730"></a>

## FWorldCookPackageSplitter::DoesGeneratedRequireGenerator

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 74 · prototype

```
EGeneratedRequiresGenerator FWorldCookPackageSplitter::DoesGeneratedRequireGenerator()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361211)

<a id="sym-1389731"></a>

## FWorldCookPackageSplitter::RequiresGeneratorPackageDestructBeforeResplit

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 75 · prototype

```
bool FWorldCookPackageSplitter::RequiresGeneratorPackageDestructBeforeResplit()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361212)

<a id="sym-1389732"></a>

## FWorldCookPackageSplitter::RequiresEmptyPackageBeforePopulate

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 76 · prototype

```
bool FWorldCookPackageSplitter::RequiresEmptyPackageBeforePopulate(const UPackage * Package)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361213)

<a id="sym-1389733"></a>

## FWorldCookPackageSplitter::ReportGenerationManifest

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 77 · prototype

```
ICookPackageSplitter::FGenerationManifest FWorldCookPackageSplitter::ReportGenerationManifest(const UPackage * OwnerPackage,const UObject * OwnerObject)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361215)

<a id="sym-1389734"></a>

## FWorldCookPackageSplitter::PopulateGeneratedPackage

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 79 · prototype

```
bool FWorldCookPackageSplitter::PopulateGeneratedPackage(FPopulateContext & PopulateContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361218)

<a id="sym-1389735"></a>

## FWorldCookPackageSplitter::PopulateGeneratorPackage

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 80 · prototype

```
bool FWorldCookPackageSplitter::PopulateGeneratorPackage(FPopulateContext & PopulateContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361219)

<a id="sym-1389736"></a>

## FWorldCookPackageSplitter::OnOwnerReloaded

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 81 · prototype

```
void FWorldCookPackageSplitter::OnOwnerReloaded(UPackage * OwnerPackage,UObject * OwnerObject)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361221)

<a id="sym-1389737"></a>

## FWorldCookPackageSplitter::Teardown

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 82 · prototype

```
void FWorldCookPackageSplitter::Teardown(ETeardown Status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1389738"></a>

## FWorldCookPackageSplitter::ForEachCookPackageSubSplitters

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 89 · function

```
bool FWorldCookPackageSplitter::ForEachCookPackageSubSplitters(FuncType Func)
```

AST · строки 89–100

```
91 Объявляет — TOverrideVoidReturnInvoker Invoker(true, Func);
92 Перебор — for (const TPair<const FWorldCookPackageSplitter::FSubSplitterFactory*, ISubSplitter*>& CookPackageSubSplitterPair : CookPackageSubSplitters)
94   Если (!Invoker(CookPackageSubSplitterPair.Value))
96     Возвращает false
99 Возвращает true
```

<a id="sym-1389739"></a>

## FWorldCookPackageSplitter::OnWorldCleanup

Source/Runtime/Engine/Public/WorldCookPackageSplitter.h, строка 102 · prototype

```
void FWorldCookPackageSplitter::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361205)

<a id="sym-1389740"></a>

## FWorldGridPreviewer::FWorldGridPreviewer

Source/Runtime/Engine/Public/WorldGridPreviewer.h, строка 18 · prototype

```
FWorldGridPreviewer::FWorldGridPreviewer()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361224)

<a id="sym-1389741"></a>

## FWorldGridPreviewer::FWorldGridPreviewer

Source/Runtime/Engine/Public/WorldGridPreviewer.h, строка 19 · prototype

```
FWorldGridPreviewer::FWorldGridPreviewer(UWorld * InWorld,bool bInIs2D)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361225)

<a id="sym-1389742"></a>

## FWorldGridPreviewer::~FWorldGridPreviewer

Source/Runtime/Engine/Public/WorldGridPreviewer.h, строка 20 · prototype

```
FWorldGridPreviewer::~FWorldGridPreviewer()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361226)

<a id="sym-1389743"></a>

## FWorldGridPreviewer::AddReferencedObjects

Source/Runtime/Engine/Public/WorldGridPreviewer.h, строка 23 · prototype

```
void FWorldGridPreviewer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361227)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-1389744"></a>

## FWorldGridPreviewer::GetReferencerName

Source/Runtime/Engine/Public/WorldGridPreviewer.h, строка 24 · function

```
FString FWorldGridPreviewer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FWorldGridPreviewer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("FWorldGridPreviewer")
```

<a id="sym-1389745"></a>

## FWorldGridPreviewer::Update

Source/Runtime/Engine/Public/WorldGridPreviewer.h, строка 27 · prototype

```
void FWorldGridPreviewer::Update()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361228)

<a id="sym-1389746"></a>

## FDeletedObjectPlaceholderAnnotation::FDeletedObjectPlaceholderAnnotation

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 23 · prototype

```
FDeletedObjectPlaceholderAnnotation::FDeletedObjectPlaceholderAnnotation(const UDeletedObjectPlaceholder * InDeletedObjectPlaceholder=nullptr,const FString & InActorDescContainerName=FString ())
```

[Разбор связанной реализации](symbols-1362.md#sym-1361229)

<a id="sym-1389747"></a>

## FDeletedObjectPlaceholderAnnotation::IsDefault

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 24 · function

```
bool FDeletedObjectPlaceholderAnnotation::IsDefault() const
```

AST · строки 24–24

```
24 Возвращает DeletedObjectPlaceholder.IsExplicitlyNull() && ActorDescContainerName.IsEmpty()
```

<a id="sym-1389748"></a>

## FDeletedObjectPlaceholderAnnotation::IsValid

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 25 · function

```
bool FDeletedObjectPlaceholderAnnotation::IsValid() const
```

AST · строки 25–25

```
25 Возвращает DeletedObjectPlaceholder.IsValid() && !ActorDescContainerName.IsEmpty()
```

<a id="sym-1389749"></a>

## FDeletedObjectPlaceholderAnnotation::GetDeletedObjectPlaceholder

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 26 · function

```
const UDeletedObjectPlaceholder * FDeletedObjectPlaceholderAnnotation::GetDeletedObjectPlaceholder() const
```

Возвращает результат DeletedObjectPlaceholder.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает DeletedObjectPlaceholder.Get()
```

<a id="sym-1389750"></a>

## FDeletedObjectPlaceholderAnnotation::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 27 · prototype

```
UActorDescContainer * FDeletedObjectPlaceholderAnnotation::GetActorDescContainer() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361230)

<a id="sym-1389751"></a>

## UActorDescContainer::Initialize

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 54 · prototype

```
void UActorDescContainer::Initialize(const FInitializeParams & InitParams)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361232)

<a id="sym-1389752"></a>

## UActorDescContainer::Uninitialize

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 55 · prototype

```
void UActorDescContainer::Uninitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361233)

<a id="sym-1389753"></a>

## UActorDescContainer::IsInitialized

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 57 · function

```
bool UActorDescContainer::IsInitialized() const
```

AST · строки 57–57

```
57 Возвращает bContainerInitialized
```

<a id="sym-1389754"></a>

## UActorDescContainer::OnObjectPreSave

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 59 · prototype

```
void UActorDescContainer::OnObjectPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361251)

<a id="sym-1389755"></a>

## UActorDescContainer::OnObjectsReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 60 · prototype

```
void UActorDescContainer::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewObjectMap)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361253)

<a id="sym-1389756"></a>

## UActorDescContainer::OnPackageDeleted

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 61 · prototype

```
void UActorDescContainer::OnPackageDeleted(UPackage * Package)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361254)

<a id="sym-1389757"></a>

## UActorDescContainer::OnEditorActorReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 62 · prototype

```
void UActorDescContainer::OnEditorActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361255)

<a id="sym-1389758"></a>

## UActorDescContainer::OnClassDescriptorUpdated

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 63 · prototype

```
void UActorDescContainer::OnClassDescriptorUpdated(const FWorldPartitionActorDesc * InClassDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361256)

<a id="sym-1389759"></a>

## UActorDescContainer::GetContainerName

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 65 · function

```
FString UActorDescContainer::GetContainerName() const
```

Возвращает результат ContainerPackageName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает ContainerPackageName.ToString()
```

<a id="sym-1389760"></a>

## UActorDescContainer::GetContainerPackage

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 66 · function

```
FName UActorDescContainer::GetContainerPackage() const
```

AST · строки 66–66

```
66 Возвращает ContainerPackageName
```

<a id="sym-1389761"></a>

## UActorDescContainer::SetContainerPackage

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 67 · function

```
void UActorDescContainer::SetContainerPackage(const FName & InContainerPackageName)
```

Выполняет присваивание ContainerPackageName из InContainerPackageName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в ContainerPackageName значение InContainerPackageName
```

<a id="sym-1389762"></a>

## UActorDescContainer::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 69 · function

```
const UExternalDataLayerAsset * UActorDescContainer::GetExternalDataLayerAsset() const
```

AST · строки 69–69

```
69 Возвращает ExternalDataLayerAsset
```

<a id="sym-1389763"></a>

## UActorDescContainer::HasExternalContent

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 70 · prototype

```
bool UActorDescContainer::HasExternalContent() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361237)

<a id="sym-1389764"></a>

## UActorDescContainer::GetContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 72 · function

```
FGuid UActorDescContainer::GetContentBundleGuid() const
```

AST · строки 72–72

```
72 Возвращает ContentBundleGuid
```

<a id="sym-1389765"></a>

## UActorDescContainer::GetExternalActorPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 74 · prototype

```
FString UActorDescContainer::GetExternalActorPath() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361235)

<a id="sym-1389766"></a>

## UActorDescContainer::GetExternalObjectPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 75 · prototype

```
FString UActorDescContainer::GetExternalObjectPath() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361236)

<a id="sym-1389767"></a>

## UActorDescContainer::RemoveActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 78 · prototype

```
bool UActorDescContainer::RemoveActor(const FGuid & ActorGuid)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361259)

Комментарий исходника

```
Removes an actor desc without the need to load a package
```

<a id="sym-1389768"></a>

## UActorDescContainer::IsActorDescHandled

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 80 · prototype

```
bool UActorDescContainer::IsActorDescHandled(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361241)

<a id="sym-1389769"></a>

## UActorDescContainer::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 82 · prototype

```
UActorDescContainer::DECLARE_EVENT_OneParam(UActorDescContainer,FActorDescAddedEvent,FWorldPartitionActorDesc *)
```

Явное объявление · строки 82–82

```
Объявляет событие. Аргументы объявления — (UActorDescContainer,FActorDescAddedEvent,FWorldPartitionActorDesc *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389770"></a>

## UActorDescContainer::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 85 · prototype

```
UActorDescContainer::DECLARE_EVENT_OneParam(UActorDescContainer,FActorDescRemovedEvent,FWorldPartitionActorDesc *)
```

Явное объявление · строки 85–85

```
Объявляет событие. Аргументы объявления — (UActorDescContainer,FActorDescRemovedEvent,FWorldPartitionActorDesc *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389771"></a>

## UActorDescContainer::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 89 · prototype

```
UActorDescContainer::DECLARE_EVENT_OneParam(UActorDescContainer,FActorDescUpdatingEvent,FWorldPartitionActorDesc *)
```

Явное объявление · строки 89–89

```
Объявляет событие. Аргументы объявления — (UActorDescContainer,FActorDescUpdatingEvent,FWorldPartitionActorDesc *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389772"></a>

## UActorDescContainer::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 93 · prototype

```
UActorDescContainer::DECLARE_EVENT_OneParam(UActorDescContainer,FOnActorDescUpdatingEvent,FWorldPartitionActorDesc *)
```

Явное объявление · строки 93–93

```
Объявляет событие. Аргументы объявления — (UActorDescContainer,FOnActorDescUpdatingEvent,FWorldPartitionActorDesc *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389773"></a>

## UActorDescContainer::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 97 · prototype

```
UActorDescContainer::DECLARE_EVENT_OneParam(UActorDescContainer,FActorDescUpdatedEvent,FWorldPartitionActorDesc *)
```

Явное объявление · строки 97–97

```
Объявляет событие. Аргументы объявления — (UActorDescContainer,FActorDescUpdatedEvent,FWorldPartitionActorDesc *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389774"></a>

## UActorDescContainer::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 102 · prototype

```
UActorDescContainer::DECLARE_EVENT_OneParam(UActorDescContainer,FOnObjectsReplacedEvent,FOnObjectsReplacedEventType)
```

Явное объявление · строки 102–102

```
Объявляет событие. Аргументы объявления — (UActorDescContainer,FOnObjectsReplacedEvent,FOnObjectsReplacedEventType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389775"></a>

## UActorDescContainer::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 106 · prototype

```
UActorDescContainer::DECLARE_EVENT_TwoParams(UActorDescContainer,FOnEditorActorReplaced,AActor *,AActor *)
```

Явное объявление · строки 106–106

```
Объявляет событие. Аргументы объявления — (UActorDescContainer,FOnEditorActorReplaced,AActor *,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1389776"></a>

## UActorDescContainer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 109 · prototype

```
UActorDescContainer::DECLARE_MULTICAST_DELEGATE_OneParam(FActorDescContainerInitializeDelegate,UActorDescContainer *)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorDescContainerInitializeDelegate,UActorDescContainer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1389777"></a>

## UActorDescContainer::HasInvalidActors

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 112 · function

```
bool UActorDescContainer::HasInvalidActors() const
```

AST · строки 112–112

```
112 Возвращает InvalidActors.Num() > 0
```

<a id="sym-1389778"></a>

## UActorDescContainer::GetInvalidActors

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 113 · function

```
const TArray<FAssetData> & UActorDescContainer::GetInvalidActors() const
```

Границы Ctags · строки 113–113

```
113 Возвращает InvalidActors
```

<a id="sym-1389779"></a>

## UActorDescContainer::ClearInvalidActors

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 114 · function

```
void UActorDescContainer::ClearInvalidActors()
```

Передаёт управление InvalidActors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает InvalidActors.Empty()
```

<a id="sym-1389780"></a>

## UActorDescContainer::RegisterActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 116 · prototype

```
void UActorDescContainer::RegisterActorDescriptor(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361242)

<a id="sym-1389781"></a>

## UActorDescContainer::UnregisterActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 117 · prototype

```
void UActorDescContainer::UnregisterActorDescriptor(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361243)

<a id="sym-1389782"></a>

## UActorDescContainer::OnActorDescAdded

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 119 · prototype

```
void UActorDescContainer::OnActorDescAdded(FWorldPartitionActorDesc * NewActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361263)

<a id="sym-1389783"></a>

## UActorDescContainer::OnActorDescRemoved

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 120 · prototype

```
void UActorDescContainer::OnActorDescRemoved(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361264)

<a id="sym-1389784"></a>

## UActorDescContainer::OnActorDescPreUpdate

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 121 · prototype

```
void UActorDescContainer::OnActorDescPreUpdate(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361265)

<a id="sym-1389785"></a>

## UActorDescContainer::OnActorDescUpdating

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 122 · prototype

```
void UActorDescContainer::OnActorDescUpdating(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361266)

<a id="sym-1389786"></a>

## UActorDescContainer::OnActorDescUpdated

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 123 · prototype

```
void UActorDescContainer::OnActorDescUpdated(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361267)

<a id="sym-1389787"></a>

## UActorDescContainer::ShouldHandleActorEvent

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 125 · prototype

```
bool UActorDescContainer::ShouldHandleActorEvent(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361245)

<a id="sym-1389788"></a>

## UActorDescContainer::GetActorDescByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 127 · prototype

```
const FWorldPartitionActorDesc * UActorDescContainer::GetActorDescByPath(const FString & ActorPath) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361246)

<a id="sym-1389789"></a>

## UActorDescContainer::GetActorDescByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 128 · prototype

```
const FWorldPartitionActorDesc * UActorDescContainer::GetActorDescByPath(const FSoftObjectPath & ActorPath) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361247)

<a id="sym-1389790"></a>

## UActorDescContainer::GetActorDescByName

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 129 · prototype

```
const FWorldPartitionActorDesc * UActorDescContainer::GetActorDescByName(FName ActorName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361248)

<a id="sym-1389791"></a>

## UActorDescContainer::ForEachChildActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 139 · prototype

```
void UActorDescContainer::ForEachChildActorDesc(const FGuid & InActorGuid,TFunctionRef<void (const FGuid &)> InFunc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361270)

<a id="sym-1389792"></a>

## UActorDescContainer::BeginDestroy

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 145 · prototype

```
void UActorDescContainer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361234)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1389793"></a>

## UActorDescContainer::ShouldRegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 148 · prototype

```
bool UActorDescContainer::ShouldRegisterDelegates() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361260)

<a id="sym-1389794"></a>

## UActorDescContainer::ShouldHandleActorEvent

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 150 · prototype

```
bool UActorDescContainer::ShouldHandleActorEvent(const AActor * Actor,bool bInUseLoadedPath) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361244)

<a id="sym-1389795"></a>

## UActorDescContainer::IsActorDescHandled

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 151 · prototype

```
bool UActorDescContainer::IsActorDescHandled(const AActor * InActor,bool bInUseLoadedPath) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361238)

<a id="sym-1389796"></a>

## UActorDescContainer::ReassignActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 154 · prototype

```
void UActorDescContainer::ReassignActorDesc(TUniquePtr<FWorldPartitionActorDesc> & DescToUpdate,TFunctionRef<void (TUniquePtr<FWorldPartitionActorDesc> & ActorDesc)> UpdateAction)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361239)

Комментарий исходника

```
Updater for the ActorDesc which allows UpdateAction to change the pointer
```

<a id="sym-1389797"></a>

## UActorDescContainer::UpdateActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 157 · prototype

```
void UActorDescContainer::UpdateActorDesc(FWorldPartitionActorDesc * DescToUpdate,TFunctionRef<void (FWorldPartitionActorDesc * ActorDesc)> UpdateAction)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361240)

Комментарий исходника

```
Updater for the ActorDesc which only allows updating the contents of the descriptor
```

<a id="sym-1389798"></a>

## UActorDescContainer::GetWorld

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 161 · function

```
UWorld * UActorDescContainer::GetWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 161–161

```
161 Возвращает nullptr
```

<a id="sym-1389799"></a>

## UActorDescContainer::ShouldHandleDeletedObjectPlaceholderEvent

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 163 · prototype

```
bool UActorDescContainer::ShouldHandleDeletedObjectPlaceholderEvent(const UDeletedObjectPlaceholder * InDeletedObjectPlaceholder) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361249)

<a id="sym-1389800"></a>

## UActorDescContainer::OnDeletedObjectPlaceholderCreated

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 164 · prototype

```
void UActorDescContainer::OnDeletedObjectPlaceholderCreated(const UDeletedObjectPlaceholder * InDeletedObjectPlaceholder)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361250)

<a id="sym-1389801"></a>

## UActorDescContainer::RegisterEditorDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 166 · prototype

```
void UActorDescContainer::RegisterEditorDelegates()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361261)

<a id="sym-1389802"></a>

## UActorDescContainer::UnregisterEditorDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 167 · prototype

```
void UActorDescContainer::UnregisterEditorDelegates()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361262)

<a id="sym-1389803"></a>

## UActorDescContainer::AddChildActorToParentMap

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 171 · prototype

```
void UActorDescContainer::AddChildActorToParentMap(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361268)

<a id="sym-1389804"></a>

## UActorDescContainer::RemoveChildActorFromParentMap

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 172 · prototype

```
void UActorDescContainer::RemoveChildActorFromParentMap(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361269)

<a id="sym-1389805"></a>

## UActorDescContainer::PropagateActorToWorldUpdate

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainer.h, строка 174 · prototype

```
void UActorDescContainer::PropagateActorToWorldUpdate(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361272)

<a id="sym-1389806"></a>

## TActorDescContainerCollection::TActorDescContainerCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 19 · prototype

```
TActorDescContainerCollection::TActorDescContainerCollection()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389807"></a>

## TActorDescContainerCollection::TActorDescContainerCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 22 · prototype

```
TActorDescContainerCollection::TActorDescContainerCollection(std::initializer_list<U> ActorDescContainerArray)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389850)

<a id="sym-1389808"></a>

## TActorDescContainerCollection::TActorDescContainerCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 25 · prototype

```
TActorDescContainerCollection::TActorDescContainerCollection(const TArray<U> & ActorDescContainers)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389852)

<a id="sym-1389809"></a>

## TActorDescContainerCollection::~TActorDescContainerCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 27 · prototype

```
TActorDescContainerCollection::~TActorDescContainerCollection()
```

[Разбор связанной реализации](symbols-1390.md#sym-1389854)

<a id="sym-1389810"></a>

## TActorDescContainerCollection::AddContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 29 · prototype

```
void TActorDescContainerCollection::AddContainer(ActorDescContPtrType Container)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389855)

<a id="sym-1389811"></a>

## TActorDescContainerCollection::RemoveContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 30 · prototype

```
bool TActorDescContainerCollection::RemoveContainer(ActorDescContPtrType Container)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389856)

<a id="sym-1389812"></a>

## TActorDescContainerCollection::Contains

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 31 · prototype

```
bool TActorDescContainerCollection::Contains(const FName & ContainerPackageName) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389858)

<a id="sym-1389813"></a>

## TActorDescContainerCollection::FindContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 32 · prototype

```
ActorDescContPtrType TActorDescContainerCollection::FindContainer(const FName & ContainerPackageName) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389859)

<a id="sym-1389814"></a>

## TActorDescContainerCollection::Append

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 35 · prototype

```
void TActorDescContainerCollection::Append(const TActorDescContainerCollection<U> & OtherCollection)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389857)

<a id="sym-1389815"></a>

## TActorDescContainerCollection::Empty

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 37 · prototype

```
void TActorDescContainerCollection::Empty()
```

[Разбор связанной реализации](symbols-1390.md#sym-1389861)

<a id="sym-1389816"></a>

## TActorDescContainerCollection::IsEmpty

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 38 · function

```
bool TActorDescContainerCollection::IsEmpty() const
```

Возвращает результат ActorDescContainerCollection.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает ActorDescContainerCollection.IsEmpty()
```

<a id="sym-1389817"></a>

## TActorDescContainerCollection::GetActorDescContainerCount

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 39 · function

```
uint32 TActorDescContainerCollection::GetActorDescContainerCount() const
```

Возвращает результат ActorDescContainerCollection.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ActorDescContainerCollection.Num()
```

<a id="sym-1389818"></a>

## TActorDescContainerCollection::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 41 · prototype

```
FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDesc(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389867)

<a id="sym-1389819"></a>

## TActorDescContainerCollection::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 42 · prototype

```
const FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDesc(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389865)

<a id="sym-1389820"></a>

## TActorDescContainerCollection::GetActorDescChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 44 · prototype

```
FWorldPartitionActorDesc & TActorDescContainerCollection::GetActorDescChecked(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389869)

<a id="sym-1389821"></a>

## TActorDescContainerCollection::GetActorDescChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 45 · prototype

```
const FWorldPartitionActorDesc & TActorDescContainerCollection::GetActorDescChecked(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389868)

<a id="sym-1389822"></a>

## TActorDescContainerCollection::GetActorDescByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 47 · prototype

```
const FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDescByPath(const FString & ActorPath) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389870)

<a id="sym-1389823"></a>

## TActorDescContainerCollection::GetActorDescByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 48 · prototype

```
const FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDescByPath(const FSoftObjectPath & ActorPath) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389872)

<a id="sym-1389824"></a>

## TActorDescContainerCollection::GetActorDescByName

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 49 · prototype

```
const FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDescByName(FName ActorName) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389874)

<a id="sym-1389825"></a>

## TActorDescContainerCollection::RemoveActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 51 · prototype

```
bool TActorDescContainerCollection::RemoveActor(const FGuid & ActorGuid)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389876)

<a id="sym-1389826"></a>

## TActorDescContainerCollection::OnPackageDeleted

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 54 · prototype

```
void TActorDescContainerCollection::OnPackageDeleted(UPackage * Package)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389878)

<a id="sym-1389827"></a>

## TActorDescContainerCollection::IsActorDescHandled

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 57 · prototype

```
bool TActorDescContainerCollection::IsActorDescHandled(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389880)

<a id="sym-1389828"></a>

## TActorDescContainerCollection::LoadAllActors

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 60 · prototype

```
void TActorDescContainerCollection::LoadAllActors(TArray<FWorldPartitionReference> & OutReferences)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389882)

<a id="sym-1389829"></a>

## TActorDescContainerCollection::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 63 · prototype

```
TActorDescContainerCollection::DECLARE_EVENT_OneParam(UWorldPartition,FActorDescAddedEvent,FWorldPartitionActorDesc *)
```

Явное объявление · строки 63–63

```
Объявляет событие. Аргументы объявления — (UWorldPartition,FActorDescAddedEvent,FWorldPartitionActorDesc *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389830"></a>

## TActorDescContainerCollection::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 66 · prototype

```
TActorDescContainerCollection::DECLARE_EVENT_OneParam(UWorldPartition,FActorDescRemovedEvent,FWorldPartitionActorDesc *)
```

Явное объявление · строки 66–66

```
Объявляет событие. Аргументы объявления — (UWorldPartition,FActorDescRemovedEvent,FWorldPartitionActorDesc *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389831"></a>

## TActorDescContainerCollection::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 69 · prototype

```
ActorDescContPtrType TActorDescContainerCollection::GetActorDescContainer(const FGuid & ActorGuid) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389884)

<a id="sym-1389832"></a>

## TActorDescContainerCollection::FindHandlingContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 71 · prototype

```
ActorDescContPtrType TActorDescContainerCollection::FindHandlingContainer(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389886)

<a id="sym-1389833"></a>

## TActorDescContainerCollection::ForEachActorDescContainerBreakable

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 73 · prototype

```
void TActorDescContainerCollection::ForEachActorDescContainerBreakable(TFunctionRef<bool (ActorDescContPtrType)> Func)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389889)

<a id="sym-1389834"></a>

## TActorDescContainerCollection::ForEachActorDescContainerBreakable

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 74 · prototype

```
void TActorDescContainerCollection::ForEachActorDescContainerBreakable(TFunctionRef<bool (ActorDescContPtrType)> Func) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389888)

<a id="sym-1389835"></a>

## TActorDescContainerCollection::ForEachActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 76 · prototype

```
void TActorDescContainerCollection::ForEachActorDescContainer(TFunctionRef<void (ActorDescContPtrType)> Func)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389891)

<a id="sym-1389836"></a>

## TActorDescContainerCollection::ForEachActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 77 · prototype

```
void TActorDescContainerCollection::ForEachActorDescContainer(TFunctionRef<void (ActorDescContPtrType)> Func) const
```

[Разбор связанной реализации](symbols-1390.md#sym-1389890)

<a id="sym-1389837"></a>

## TActorDescContainerCollection::OnCollectionChanged

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 80 · function

```
void TActorDescContainerCollection::OnCollectionChanged()
```

Границы Ctags · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1389838"></a>

## TActorDescContainerCollection::RegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 85 · prototype

```
void TActorDescContainerCollection::RegisterDelegates(ActorDescContPtrType Container)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389863)

<a id="sym-1389839"></a>

## TActorDescContainerCollection::UnregisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 86 · prototype

```
void TActorDescContainerCollection::UnregisterDelegates(ActorDescContPtrType Container)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389864)

<a id="sym-1389840"></a>

## TActorDescContainerCollection::OnActorDescAdded

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 88 · prototype

```
void TActorDescContainerCollection::OnActorDescAdded(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389892)

<a id="sym-1389841"></a>

## TActorDescContainerCollection::OnActorDescRemoved

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 89 · prototype

```
void TActorDescContainerCollection::OnActorDescRemoved(FWorldPartitionActorDesc * ActorDesc)
```

[Разбор связанной реализации](symbols-1390.md#sym-1389893)

<a id="sym-1389842"></a>

## TActorDescContainerCollection::TBaseIterator::TBaseIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 108 · function

```
TActorDescContainerCollection::TBaseIterator::TBaseIterator(T * Collection)
```

AST · строки 108–115

```
109 Инициализирует — : ContainerIterator(Collection->ActorDescContainerCollection)
111 Если (ContainerIterator)
113   Записывает в ActorsIterator значение MakeUnique<ActDescIteratorType>(*ContainerIterator)
```

<a id="sym-1389843"></a>

## TActorDescContainerCollection::TBaseIterator::operator ++

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 120 · function

```
void TActorDescContainerCollection::TBaseIterator::operator ++()
```

AST · строки 120–128

```
122 Операция — ++(*ActorsIterator)
124 Если (!*ActorsIterator)
126   Вызывает AdvanceToRelevantActorInNextContainer()
```

<a id="sym-1389844"></a>

## TActorDescContainerCollection::TBaseIterator::operator *

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 135 · function

```
ReturnType TActorDescContainerCollection::TBaseIterator::operator *() const
```

AST · строки 135–138

```
137 Возвращает StaticCast<ReturnType>(**ActorsIterator)
```

<a id="sym-1389845"></a>

## TActorDescContainerCollection::TBaseIterator::operator ->

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 145 · function

```
ReturnType TActorDescContainerCollection::TBaseIterator::operator ->() const
```

AST · строки 145–148

```
147 Возвращает StaticCast<ReturnType>(**ActorsIterator)
```

<a id="sym-1389846"></a>

## TActorDescContainerCollection::TBaseIterator::operator bool

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 155 · function

```
TActorDescContainerCollection::TBaseIterator::operator bool() const
```

Границы Ctags · строки 155–158

```
157 Возвращает ActorsIterator ? (bool)*ActorsIterator : false
```

<a id="sym-1389847"></a>

## TActorDescContainerCollection::TBaseIterator::AdvanceToRelevantActorInNextContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 161 · function

```
void TActorDescContainerCollection::TBaseIterator::AdvanceToRelevantActorInNextContainer()
```

AST · строки 161–171

```
163 Цикл с условием — while (!(*ActorsIterator) && ContainerIterator)
165   Операция — ++ContainerIterator
166   Если (ContainerIterator)
168     Записывает в ActorsIterator значение MakeUnique<ActDescIteratorType>(*ContainerIterator)
```

<a id="sym-1389848"></a>

## TActorDescContainerCollection::TIterator::TIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 184 · function

```
TActorDescContainerCollection::TIterator::TIterator(T * Collection)
```

AST · строки 184–186

```
185 Инициализирует — : BaseType(Collection)
186 Пустое тело функции.
```

<a id="sym-1389849"></a>

## TActorDescContainerCollection::TConstIterator::TConstIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 196 · function

```
TActorDescContainerCollection::TConstIterator::TConstIterator(T * Collection)
```

AST · строки 196–198

```
197 Инициализирует — : BaseType(Collection)
198 Пустое тело функции.
```

<a id="sym-1389850"></a>

## TActorDescContainerCollection::TActorDescContainerCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 207 · function

```
TActorDescContainerCollection::TActorDescContainerCollection(std::initializer_list<U> ActorDescContainerArray)
```

AST · строки 207–214

```
208 Инициализирует — : ActorDescContainerCollection(ActorDescContainerArray)
210 Вызывает ForEachActorDescContainer([this](ActorDescContPtrType ActorDescContainer) { RegisterDelegates(ActorDescContainer); })
```

<a id="sym-1389851"></a>

## TActorDescContainerCollection::TActorDescContainerCollection::__anon204cf2590102

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 211 · function

```
TActorDescContainerCollection::TActorDescContainerCollection::__anon204cf2590102(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this]
212 Вызывает RegisterDelegates(ActorDescContainer)
```

<a id="sym-1389852"></a>

## TActorDescContainerCollection::TActorDescContainerCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 218 · function

```
TActorDescContainerCollection::TActorDescContainerCollection(const TArray<U> & ActorDescContainers)
```

AST · строки 218–225

```
219 Инициализирует — : ActorDescContainerCollection(ActorDescContainers)
221 Вызывает ForEachActorDescContainer([this](ActorDescContPtrType ActorDescContainer) { RegisterDelegates(ActorDescContainer); })
```

<a id="sym-1389853"></a>

## TActorDescContainerCollection::TActorDescContainerCollection::__anon204cf2590202

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 222 · function

```
TActorDescContainerCollection::TActorDescContainerCollection::__anon204cf2590202(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [this]
223 Вызывает RegisterDelegates(ActorDescContainer)
```

<a id="sym-1389854"></a>

## TActorDescContainerCollection::~TActorDescContainerCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 228 · function

```
TActorDescContainerCollection::~TActorDescContainerCollection()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает Empty()
```

<a id="sym-1389855"></a>

## TActorDescContainerCollection::AddContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 234 · function

```
void TActorDescContainerCollection::AddContainer(ActorDescContPtrType Container)
```

AST · строки 234–239

```
236 Вызывает ActorDescContainerCollection.Add(Container)
237 Вызывает RegisterDelegates(Container)
238 Вызывает OnCollectionChanged()
```

<a id="sym-1389856"></a>

## TActorDescContainerCollection::RemoveContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 242 · function

```
bool TActorDescContainerCollection::RemoveContainer(ActorDescContPtrType Container)
```

AST · строки 242–251

```
244 Если (ActorDescContainerCollection.RemoveSwap(Container) > 0)
246   Вызывает UnregisterDelegates(Container)
247   Вызывает OnCollectionChanged()
248   Возвращает true
250 Возвращает false
```

<a id="sym-1389857"></a>

## TActorDescContainerCollection::Append

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 255 · function

```
void TActorDescContainerCollection::Append(const TActorDescContainerCollection<U> & OtherCollection)
```

AST · строки 255–270

```
257 Если (OtherCollection.IsEmpty())
259   Завершает вызов без значения
262 Вызывает ActorDescContainerCollection.Append(OtherCollection.ActorDescContainerCollection)
263 Объявляет — int32 AppendedContainerIndex = ActorDescContainerCollection.Num() - OtherCollection.ActorDescContainerCollection.Num();
264 Цикл — for (; AppendedContainerIndex < ActorDescContainerCollection.Num(); ++AppendedContainerIndex)
266   Вызывает RegisterDelegates(ActorDescContainerCollection[AppendedContainerIndex])
269 Вызывает OnCollectionChanged()
```

<a id="sym-1389858"></a>

## TActorDescContainerCollection::Contains

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 273 · function

```
bool TActorDescContainerCollection::Contains(const FName & ContainerPackageName) const
```

AST · строки 273–276

```
275 Возвращает FindContainer(ContainerPackageName) != nullptr
```

<a id="sym-1389859"></a>

## TActorDescContainerCollection::FindContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 279 · function

```
ActorDescContPtrType TActorDescContainerCollection::FindContainer(const FName & ContainerPackageName) const
```

AST · строки 279–283

```
281 Объявляет — auto ContainerPtr = ActorDescContainerCollection.FindByPredicate([&ContainerPackageName](ActorDescContPtrType ActorDescContainer) { return ActorDescContainer->GetContainerPackage() == ContainerPackageName; });
282 Возвращает ContainerPtr != nullptr ? *ContainerPtr : nullptr
```

<a id="sym-1389860"></a>

## TActorDescContainerCollection::FindContainer::__anon204cf2590302

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 281 · function

```
TActorDescContainerCollection::FindContainer::__anon204cf2590302(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — [&ContainerPackageName]
281 Возвращает ActorDescContainer->GetContainerPackage() == ContainerPackageName
```

<a id="sym-1389861"></a>

## TActorDescContainerCollection::Empty

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 286 · function

```
void TActorDescContainerCollection::Empty()
```

AST · строки 286–295

```
288 Вызывает ForEachActorDescContainer([this](ActorDescContPtrType ActorDescContainer) { UnregisterDelegates(ActorDescContainer); })
293 Вызывает ActorDescContainerCollection.Empty()
294 Вызывает OnCollectionChanged()
```

<a id="sym-1389862"></a>

## TActorDescContainerCollection::Empty::__anon204cf2590402

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 289 · function

```
TActorDescContainerCollection::Empty::__anon204cf2590402(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [this]
290 Вызывает UnregisterDelegates(ActorDescContainer)
```

<a id="sym-1389863"></a>

## TActorDescContainerCollection::RegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 298 · function

```
void TActorDescContainerCollection::RegisterDelegates(ActorDescContPtrType Container)
```

AST · строки 298–302

```
300 Вызывает ConstCast(Container)->OnActorDescAddedEvent.AddRaw(this, &TActorDescContainerCollection<ActorDescContPtrType>::OnActorDescAdded)
301 Вызывает ConstCast(Container)->OnActorDescRemovedEvent.AddRaw(this, &TActorDescContainerCollection::OnActorDescRemoved)
```

<a id="sym-1389864"></a>

## TActorDescContainerCollection::UnregisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 305 · function

```
void TActorDescContainerCollection::UnregisterDelegates(ActorDescContPtrType Container)
```

AST · строки 305–309

```
307 Вызывает ConstCast(Container)->OnActorDescAddedEvent.RemoveAll(this)
308 Вызывает ConstCast(Container)->OnActorDescRemovedEvent.RemoveAll(this)
```

<a id="sym-1389865"></a>

## TActorDescContainerCollection::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 312 · function

```
const FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDesc(const FGuid & Guid) const
```

AST · строки 312–322

```
314 Объявляет — const FWorldPartitionActorDesc* ActorDesc = nullptr;
315 Вызывает ForEachActorDescContainerBreakable([&Guid, &ActorDesc](ActorDescContPtrType ActorDescContainer) { ActorDesc = ActorDescContainer->GetActorDesc(Guid); return ActorDesc == nullptr; })
321 Возвращает ActorDesc
```

<a id="sym-1389866"></a>

## TActorDescContainerCollection::GetActorDesc::__anon204cf2590502

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 316 · function

```
TActorDescContainerCollection::GetActorDesc::__anon204cf2590502(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 316–319

```
315 Захват лямбды — [&Guid, &ActorDesc]
317 Записывает в ActorDesc значение ActorDescContainer->GetActorDesc(Guid)
318 Возвращает ActorDesc == nullptr
```

<a id="sym-1389867"></a>

## TActorDescContainerCollection::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 325 · function

```
FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDesc(const FGuid & Guid)
```

AST · строки 325–328

```
327 Возвращает const_cast<FWorldPartitionActorDesc*>(const_cast<const TActorDescContainerCollection*>(this)->GetActorDesc(Guid))
```

<a id="sym-1389868"></a>

## TActorDescContainerCollection::GetActorDescChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 331 · function

```
const FWorldPartitionActorDesc & TActorDescContainerCollection::GetActorDescChecked(const FGuid & Guid) const
```

Границы Ctags · строки 331–338

```
333 Объявляет — const FWorldPartitionActorDesc* ActorDesc = GetActorDesc(Guid);
334 Вызывает check(ActorDesc != nullptr)
336 Объявляет — static FWorldPartitionActorDesc EmptyDescriptor;
337 Возвращает ActorDesc != nullptr ? *ActorDesc : EmptyDescriptor
```

<a id="sym-1389869"></a>

## TActorDescContainerCollection::GetActorDescChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 341 · function

```
FWorldPartitionActorDesc & TActorDescContainerCollection::GetActorDescChecked(const FGuid & Guid)
```

Границы Ctags · строки 341–344

```
343 Возвращает const_cast<FWorldPartitionActorDesc&>(const_cast<const TActorDescContainerCollection*>(this)->GetActorDescChecked(Guid))
```

<a id="sym-1389870"></a>

## TActorDescContainerCollection::GetActorDescByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 347 · function

```
const FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDescByPath(const FString & ActorPath) const
```

AST · строки 347–357

```
349 Объявляет — const FWorldPartitionActorDesc* ActorDesc = nullptr;
350 Вызывает ForEachActorDescContainerBreakable([&ActorPath, &ActorDesc](ActorDescContPtrType ActorDescContainer) { ActorDesc = ActorDescContainer->GetActorDescByPath(ActorPath); return ActorDesc == nullptr; })
356 Возвращает ActorDesc
```

<a id="sym-1389871"></a>

## TActorDescContainerCollection::GetActorDescByPath::__anon204cf2590602

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 351 · function

```
TActorDescContainerCollection::GetActorDescByPath::__anon204cf2590602(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 351–354

```
350 Захват лямбды — [&ActorPath, &ActorDesc]
352 Записывает в ActorDesc значение ActorDescContainer->GetActorDescByPath(ActorPath)
353 Возвращает ActorDesc == nullptr
```

<a id="sym-1389872"></a>

## TActorDescContainerCollection::GetActorDescByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 360 · function

```
const FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDescByPath(const FSoftObjectPath & ActorPath) const
```

AST · строки 360–370

```
362 Объявляет — const FWorldPartitionActorDesc* ActorDesc = nullptr;
363 Вызывает ForEachActorDescContainerBreakable([&ActorPath, &ActorDesc](ActorDescContPtrType ActorDescContainer) { ActorDesc = ActorDescContainer->GetActorDescByPath(ActorPath); return ActorDesc == nullptr; })
369 Возвращает ActorDesc
```

<a id="sym-1389873"></a>

## TActorDescContainerCollection::GetActorDescByPath::__anon204cf2590702

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 364 · function

```
TActorDescContainerCollection::GetActorDescByPath::__anon204cf2590702(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 364–367

```
363 Захват лямбды — [&ActorPath, &ActorDesc]
365 Записывает в ActorDesc значение ActorDescContainer->GetActorDescByPath(ActorPath)
366 Возвращает ActorDesc == nullptr
```

<a id="sym-1389874"></a>

## TActorDescContainerCollection::GetActorDescByName

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 373 · function

```
const FWorldPartitionActorDesc * TActorDescContainerCollection::GetActorDescByName(FName ActorName) const
```

AST · строки 373–383

```
375 Объявляет — const FWorldPartitionActorDesc* ActorDesc = nullptr;
376 Вызывает ForEachActorDescContainerBreakable([&ActorName, &ActorDesc](ActorDescContPtrType ActorDescContainer) { ActorDesc = ActorDescContainer->GetActorDescByName(ActorName); return ActorDesc == nullptr; })
382 Возвращает ActorDesc
```

<a id="sym-1389875"></a>

## TActorDescContainerCollection::GetActorDescByName::__anon204cf2590802

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 377 · function

```
TActorDescContainerCollection::GetActorDescByName::__anon204cf2590802(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [&ActorName, &ActorDesc]
378 Записывает в ActorDesc значение ActorDescContainer->GetActorDescByName(ActorName)
379 Возвращает ActorDesc == nullptr
```

<a id="sym-1389876"></a>

## TActorDescContainerCollection::RemoveActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 386 · function

```
bool TActorDescContainerCollection::RemoveActor(const FGuid & ActorGuid)
```

AST · строки 386–397

```
389 Объявляет — bool bRemoved = false;
390 Вызывает ForEachActorDescContainerBreakable([&ActorGuid, &bRemoved](ActorDescContPtrType ActorDescContainer) { bRemoved = ActorDescContainer->RemoveActor(ActorGuid); return !bRemoved; })
396 Возвращает bRemoved
```

<a id="sym-1389877"></a>

## TActorDescContainerCollection::RemoveActor::__anon204cf2590902

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 391 · function

```
TActorDescContainerCollection::RemoveActor::__anon204cf2590902(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 391–394

```
390 Захват лямбды — [&ActorGuid, &bRemoved]
392 Записывает в bRemoved значение ActorDescContainer->RemoveActor(ActorGuid)
393 Возвращает !bRemoved
```

<a id="sym-1389878"></a>

## TActorDescContainerCollection::OnPackageDeleted

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 400 · function

```
void TActorDescContainerCollection::OnPackageDeleted(UPackage * Package)
```

AST · строки 400–407

```
403 Вызывает ForEachActorDescContainer([Package](ActorDescContPtrType ActorDescContainer) { ActorDescContainer->OnPackageDeleted(Package); })
```

<a id="sym-1389879"></a>

## TActorDescContainerCollection::OnPackageDeleted::__anon204cf2590a02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 404 · function

```
TActorDescContainerCollection::OnPackageDeleted::__anon204cf2590a02(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — [Package]
405 Вызывает ActorDescContainer->OnPackageDeleted(Package)
```

<a id="sym-1389880"></a>

## TActorDescContainerCollection::IsActorDescHandled

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 410 · function

```
bool TActorDescContainerCollection::IsActorDescHandled(const AActor * Actor) const
```

AST · строки 410–421

```
413 Объявляет — bool bIsHandled = false;
414 Вызывает ForEachActorDescContainerBreakable([Actor, &bIsHandled](ActorDescContPtrType ActorDescContainer) { bIsHandled = ActorDescContainer->IsActorDescHandled(Actor); return !bIsHandled; })
420 Возвращает bIsHandled
```

<a id="sym-1389881"></a>

## TActorDescContainerCollection::IsActorDescHandled::__anon204cf2590b02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 415 · function

```
TActorDescContainerCollection::IsActorDescHandled::__anon204cf2590b02(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 415–418

```
414 Захват лямбды — [Actor, &bIsHandled]
416 Записывает в bIsHandled значение ActorDescContainer->IsActorDescHandled(Actor)
417 Возвращает !bIsHandled
```

<a id="sym-1389882"></a>

## TActorDescContainerCollection::LoadAllActors

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 424 · function

```
void TActorDescContainerCollection::LoadAllActors(TArray<FWorldPartitionReference> & OutReferences)
```

AST · строки 424–431

```
427 Вызывает ForEachActorDescContainer([&OutReferences](ActorDescContPtrType ActorDescContainer) { ActorDescContainer->LoadAllActors(OutReferences); })
```

<a id="sym-1389883"></a>

## TActorDescContainerCollection::LoadAllActors::__anon204cf2590c02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 428 · function

```
TActorDescContainerCollection::LoadAllActors::__anon204cf2590c02(ActorDescContPtrType ActorDescContainer)
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [&OutReferences]
429 Вызывает ActorDescContainer->LoadAllActors(OutReferences)
```

<a id="sym-1389884"></a>

## TActorDescContainerCollection::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 434 · function

```
ActorDescContPtrType TActorDescContainerCollection::GetActorDescContainer(const FGuid & ActorGuid) const
```

AST · строки 434–447

```
436 Объявляет — ActorDescContPtrType ActorDescContainer = nullptr;
437 Вызывает ForEachActorDescContainerBreakable([&ActorGuid, &ActorDescContainer](ActorDescContPtrType InActorDescContainer) { if (InActorDescContainer->GetActorDesc(ActorGuid) != nullptr) { ActorDescContainer = InActorDescContainer; } return ActorDescContainer == nullptr; })
446 Возвращает ActorDescContainer
```

<a id="sym-1389885"></a>

## TActorDescContainerCollection::GetActorDescContainer::__anon204cf2590d02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 438 · function

```
TActorDescContainerCollection::GetActorDescContainer::__anon204cf2590d02(ActorDescContPtrType InActorDescContainer)
```

Лямбда AST · строки 438–444

```
437 Захват лямбды — [&ActorGuid, &ActorDescContainer]
439 Если (InActorDescContainer->GetActorDesc(ActorGuid) != nullptr)
441   Записывает в ActorDescContainer значение InActorDescContainer
443 Возвращает ActorDescContainer == nullptr
```

<a id="sym-1389886"></a>

## TActorDescContainerCollection::FindHandlingContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 450 · function

```
ActorDescContPtrType TActorDescContainerCollection::FindHandlingContainer(const AActor * Actor) const
```

AST · строки 450–470

```
453 Если (ActorDescContPtrType ActorDescContainer = GetActorDescContainer(Actor->GetActorGuid()))
455   Возвращает ActorDescContainer
459 Объявляет — ActorDescContPtrType ActorDescContainer = nullptr;
460 Вызывает ForEachActorDescContainerBreakable([&ActorDescContainer, &Actor](ActorDescContPtrType InActorDescContainer) { if (InActorDescContainer->IsActorDescHandled(Actor)) { ActorDescContainer = InActorDescContainer; } return ActorDescContainer == nullptr; })
469 Возвращает ActorDescContainer
```

<a id="sym-1389887"></a>

## TActorDescContainerCollection::FindHandlingContainer::__anon204cf2590e02

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 461 · function

```
TActorDescContainerCollection::FindHandlingContainer::__anon204cf2590e02(ActorDescContPtrType InActorDescContainer)
```

Лямбда AST · строки 461–467

```
460 Захват лямбды — [&ActorDescContainer, &Actor]
462 Если (InActorDescContainer->IsActorDescHandled(Actor))
464   Записывает в ActorDescContainer значение InActorDescContainer
466 Возвращает ActorDescContainer == nullptr
```

<a id="sym-1389888"></a>

## TActorDescContainerCollection::ForEachActorDescContainerBreakable

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 473 · function

```
void TActorDescContainerCollection::ForEachActorDescContainerBreakable(TFunctionRef<bool (ActorDescContPtrType)> Func) const
```

AST · строки 473–482

```
475 Перебор — for (ActorDescContPtrType ActorDescContainer : ActorDescContainerCollection)
477   Если (!Func(ActorDescContainer))
479     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1389889"></a>

## TActorDescContainerCollection::ForEachActorDescContainerBreakable

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 485 · function

```
void TActorDescContainerCollection::ForEachActorDescContainerBreakable(TFunctionRef<bool (ActorDescContPtrType)> Func)
```

AST · строки 485–488

```
487 Вызывает const_cast<const TActorDescContainerCollection*>(this)->ForEachActorDescContainerBreakable(Func)
```

<a id="sym-1389890"></a>

## TActorDescContainerCollection::ForEachActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 491 · function

```
void TActorDescContainerCollection::ForEachActorDescContainer(TFunctionRef<void (ActorDescContPtrType)> Func) const
```

AST · строки 491–497

```
493 Перебор — for (ActorDescContPtrType ActorDescContainer : ActorDescContainerCollection)
495   Вызывает Func(ActorDescContainer)
```

<a id="sym-1389891"></a>

## TActorDescContainerCollection::ForEachActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 500 · function

```
void TActorDescContainerCollection::ForEachActorDescContainer(TFunctionRef<void (ActorDescContPtrType)> Func)
```

AST · строки 500–503

```
502 Вызывает const_cast<const TActorDescContainerCollection*>(this)->ForEachActorDescContainer(Func)
```

<a id="sym-1389892"></a>

## TActorDescContainerCollection::OnActorDescAdded

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 506 · function

```
void TActorDescContainerCollection::OnActorDescAdded(FWorldPartitionActorDesc * ActorDesc)
```

Передаёт управление OnActorDescAddedEvent.Broadcast с аргументами ActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает OnActorDescAddedEvent.Broadcast(ActorDesc)
```

<a id="sym-1389893"></a>

## TActorDescContainerCollection::OnActorDescRemoved

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerCollection.h, строка 512 · function

```
void TActorDescContainerCollection::OnActorDescRemoved(FWorldPartitionActorDesc * ActorDesc)
```

Передаёт управление OnActorDescRemovedEvent.Broadcast с аргументами ActorDesc. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает OnActorDescRemovedEvent.Broadcast(ActorDesc)
```

<a id="sym-1389894"></a>

## FActorDescContainerInitParams::FActorDescContainerInitParams

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInitParams.h, строка 16 · function

```
FActorDescContainerInitParams::FActorDescContainerInitParams(FName InPackageName)
```

AST · строки 16–19

```
17 Инициализирует — : PackageName(InPackageName) , ContainerName(InPackageName.ToString())
19 Пустое тело функции.
```

<a id="sym-1389895"></a>

## FActorDescContainerInitParams::FActorDescContainerInitParams

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInitParams.h, строка 21 · function

```
FActorDescContainerInitParams::FActorDescContainerInitParams(const FString & InContainerName,FName InPackageName)
```

AST · строки 21–24

```
22 Инициализирует — : PackageName(InPackageName) , ContainerName(InContainerName)
24 Пустое тело функции.
```

<a id="sym-1389896"></a>

## UActorDescContainerInstance::UActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 27 · function

```
UActorDescContainerInstance::UActorDescContainerInstance()
```

Границы Ctags · строки 27–33

```
33 Пустое тело функции.
```

<a id="sym-1389897"></a>

## UActorDescContainerInstance::FInitializeParams::FInitializeParams

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 42 · function

```
UActorDescContainerInstance::FInitializeParams::FInitializeParams(FName InContainerPackageName,bool bInCreateContainerInstanceHierarchy=false)
```

AST · строки 42–45

```
43 Инициализирует — : ContainerPackageName(InContainerPackageName) , bCreateContainerInstanceHierarchy(bInCreateContainerInstanceHierarchy)
45 Пустое тело функции.
```

<a id="sym-1389898"></a>

## UActorDescContainerInstance::FInitializeParams::SetParent

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 47 · function

```
FInitializeParams & UActorDescContainerInstance::FInitializeParams::SetParent(const UActorDescContainerInstance * InParentContainerInstance,const FGuid & InContainerActorGuid)
```

Границы Ctags · строки 47–53

```
49 Вызывает check(InContainerActorGuid.IsValid())
50 Записывает в ParentContainerInstance значение InParentContainerInstance
51 Записывает в ContainerActorGuid значение InContainerActorGuid
52 Возвращает *this
```

<a id="sym-1389899"></a>

## UActorDescContainerInstance::FInitializeParams::SetTransform

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 55 · function

```
FInitializeParams & UActorDescContainerInstance::FInitializeParams::SetTransform(const FTransform & InTransform)
```

Границы Ctags · строки 55–59

```
57 Записывает в Transform значение InTransform
58 Возвращает *this
```

<a id="sym-1389900"></a>

## UActorDescContainerInstance::FInitializeParams::SetShouldRegisterEditorDeletages

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 61 · function

```
FInitializeParams & UActorDescContainerInstance::FInitializeParams::SetShouldRegisterEditorDeletages(bool bInShouldRegisterEditorDeletages)
```

Границы Ctags · строки 61–65

```
63 Записывает в bShouldRegisterEditorDeletages значение bInShouldRegisterEditorDeletages
64 Возвращает *this
```

<a id="sym-1389901"></a>

## UActorDescContainerInstance::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 93 · prototype

```
UActorDescContainerInstance::DECLARE_MULTICAST_DELEGATE_OneParam(FActorDescContainerInstanceInitializeDelegate,UActorDescContainerInstance *)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorDescContainerInstanceInitializeDelegate,UActorDescContainerInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1389902"></a>

## UActorDescContainerInstance::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 96 · prototype

```
UActorDescContainerInstance::DECLARE_EVENT_OneParam(UActorDescContainerInstance,FActorDescInstanceAddedEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 96–96

```
Объявляет событие. Аргументы объявления — (UActorDescContainerInstance,FActorDescInstanceAddedEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389903"></a>

## UActorDescContainerInstance::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 99 · prototype

```
UActorDescContainerInstance::DECLARE_EVENT_OneParam(UActorDescContainerInstance,FActorDescInstanceRemovedEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 99–99

```
Объявляет событие. Аргументы объявления — (UActorDescContainerInstance,FActorDescInstanceRemovedEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389904"></a>

## UActorDescContainerInstance::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 102 · prototype

```
UActorDescContainerInstance::DECLARE_EVENT_OneParam(UActorDescContainerInstance,FActorDescInstanceUpdatingEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 102–102

```
Объявляет событие. Аргументы объявления — (UActorDescContainerInstance,FActorDescInstanceUpdatingEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389905"></a>

## UActorDescContainerInstance::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 105 · prototype

```
UActorDescContainerInstance::DECLARE_EVENT_OneParam(UActorDescContainerInstance,FActorDescInstanceUpdatedEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 105–105

```
Объявляет событие. Аргументы объявления — (UActorDescContainerInstance,FActorDescInstanceUpdatedEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389906"></a>

## UActorDescContainerInstance::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 108 · prototype

```
UActorDescContainerInstance::DECLARE_EVENT_OneParam(UActorDescContainerInstance,FActorReplacedEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 108–108

```
Объявляет событие. Аргументы объявления — (UActorDescContainerInstance,FActorReplacedEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389907"></a>

## UActorDescContainerInstance::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 111 · prototype

```
UActorDescContainerInstance::DECLARE_MULTICAST_DELEGATE_TwoParams(FActorDescInstanceAddedToContainerEvent,UActorDescContainerInstance *,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorDescInstanceAddedToContainerEvent,UActorDescContainerInstance *,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1389908"></a>

## UActorDescContainerInstance::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 115 · prototype

```
UActorDescContainerInstance::DECLARE_MULTICAST_DELEGATE_TwoParams(FActorDescInstanceRemovedFromContainerEvent,UActorDescContainerInstance *,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorDescInstanceRemovedFromContainerEvent,UActorDescContainerInstance *,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1389909"></a>

## UActorDescContainerInstance::Initialize

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 119 · prototype

```
void UActorDescContainerInstance::Initialize(const FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361280)

<a id="sym-1389910"></a>

## UActorDescContainerInstance::IsInitialized

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 120 · function

```
bool UActorDescContainerInstance::IsInitialized() const
```

AST · строки 120–120

```
120 Возвращает bIsInitialized
```

<a id="sym-1389911"></a>

## UActorDescContainerInstance::Uninitialize

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 121 · prototype

```
void UActorDescContainerInstance::Uninitialize()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361283)

<a id="sym-1389912"></a>

## UActorDescContainerInstance::GetTopWorldPartition

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 123 · prototype

```
UWorldPartition * UActorDescContainerInstance::GetTopWorldPartition() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361309)

<a id="sym-1389913"></a>

## UActorDescContainerInstance::GetOuterWorldPartition

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 124 · prototype

```
UWorldPartition * UActorDescContainerInstance::GetOuterWorldPartition() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361310)

<a id="sym-1389914"></a>

## UActorDescContainerInstance::GetTransform

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 125 · prototype

```
const FTransform & UActorDescContainerInstance::GetTransform() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361308)

<a id="sym-1389915"></a>

## UActorDescContainerInstance::GetInstancingContext

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 126 · prototype

```
const FLinkerInstancingContext * UActorDescContainerInstance::GetInstancingContext() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361307)

<a id="sym-1389916"></a>

## UActorDescContainerInstance::GetContainerID

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 127 · function

```
const FActorContainerID & UActorDescContainerInstance::GetContainerID() const
```

Границы Ctags · строки 127–127

```
127 Возвращает ContainerID
```

<a id="sym-1389917"></a>

## UActorDescContainerInstance::GetContainerActorGuid

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 128 · function

```
FGuid UActorDescContainerInstance::GetContainerActorGuid() const
```

AST · строки 128–128

```
128 Возвращает ContainerActorGuid
```

<a id="sym-1389918"></a>

## UActorDescContainerInstance::GetContainerPackageNameFromWorld

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 130 · prototype

```
FName UActorDescContainerInstance::GetContainerPackageNameFromWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361275)

<a id="sym-1389919"></a>

## UActorDescContainerInstance::GetContainerPackage

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 131 · prototype

```
FName UActorDescContainerInstance::GetContainerPackage() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361297)

<a id="sym-1389920"></a>

## UActorDescContainerInstance::GetContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 132 · prototype

```
FGuid UActorDescContainerInstance::GetContentBundleGuid() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361298)

<a id="sym-1389921"></a>

## UActorDescContainerInstance::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 133 · prototype

```
const UExternalDataLayerAsset * UActorDescContainerInstance::GetExternalDataLayerAsset() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361299)

<a id="sym-1389922"></a>

## UActorDescContainerInstance::HasExternalContent

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 134 · prototype

```
bool UActorDescContainerInstance::HasExternalContent() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361300)

<a id="sym-1389923"></a>

## UActorDescContainerInstance::GetExternalActorPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 135 · prototype

```
FString UActorDescContainerInstance::GetExternalActorPath() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361301)

<a id="sym-1389924"></a>

## UActorDescContainerInstance::GetExternalObjectPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 136 · prototype

```
FString UActorDescContainerInstance::GetExternalObjectPath() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361302)

<a id="sym-1389925"></a>

## UActorDescContainerInstance::GetPropertyOverridesForActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 138 · function

```
void UActorDescContainerInstance::GetPropertyOverridesForActor(const FActorContainerID & InContainerID,const FGuid & InActorGuid,TArray<FWorldPartitionRuntimeCellPropertyOverride> & OutPropertyOverrides) const
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1389926"></a>

## UActorDescContainerInstance::GetActorDescInstancePtr

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 140 · prototype

```
TUniquePtr<FWorldPartitionActorDescInstance> * UActorDescContainerInstance::GetActorDescInstancePtr(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361287)

<a id="sym-1389927"></a>

## UActorDescContainerInstance::GetActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 141 · prototype

```
FWorldPartitionActorDescInstance * UActorDescContainerInstance::GetActorDescInstance(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361288)

<a id="sym-1389928"></a>

## UActorDescContainerInstance::GetActorDescInstanceChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 142 · prototype

```
FWorldPartitionActorDescInstance & UActorDescContainerInstance::GetActorDescInstanceChecked(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361289)

<a id="sym-1389929"></a>

## UActorDescContainerInstance::GetActorDescInstanceByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 144 · prototype

```
const FWorldPartitionActorDescInstance * UActorDescContainerInstance::GetActorDescInstanceByPath(const FString & ActorPath) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361290)

<a id="sym-1389930"></a>

## UActorDescContainerInstance::GetActorDescInstanceByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 145 · prototype

```
const FWorldPartitionActorDescInstance * UActorDescContainerInstance::GetActorDescInstanceByPath(const FSoftObjectPath & ActorPath) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361291)

<a id="sym-1389931"></a>

## UActorDescContainerInstance::GetActorDescInstanceByName

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 146 · prototype

```
const FWorldPartitionActorDescInstance * UActorDescContainerInstance::GetActorDescInstanceByName(FName ActorName) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361292)

<a id="sym-1389932"></a>

## UActorDescContainerInstance::IsActorDescHandled

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 148 · prototype

```
bool UActorDescContainerInstance::IsActorDescHandled(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361293)

<a id="sym-1389933"></a>

## UActorDescContainerInstance::GetContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 150 · function

```
const UActorDescContainer * UActorDescContainerInstance::GetContainer() const
```

AST · строки 150–150

```
150 Возвращает Container
```

<a id="sym-1389934"></a>

## UActorDescContainerInstance::GetContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 151 · function

```
UActorDescContainer * UActorDescContainerInstance::GetContainer()
```

AST · строки 151–151

```
151 Возвращает Container
```

<a id="sym-1389935"></a>

## UActorDescContainerInstance::GetActorDescInstanceCount

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 152 · function

```
uint32 UActorDescContainerInstance::GetActorDescInstanceCount() const
```

Возвращает результат ActorDescList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает ActorDescList.Num()
```

<a id="sym-1389936"></a>

## UActorDescContainerInstance::IsEmpty

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 153 · function

```
bool UActorDescContainerInstance::IsEmpty() const
```

Возвращает результат ActorDescList.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает ActorDescList.IsEmpty()
```

<a id="sym-1389937"></a>

## UActorDescContainerInstance::LoadAllActors

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 155 · prototype

```
void UActorDescContainerInstance::LoadAllActors(TArray<FWorldPartitionReference> & OutReferences)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361311)

<a id="sym-1389938"></a>

## UActorDescContainerInstance::GetChildContainerInstances

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 157 · function

```
const TMap<FGuid,TObjectPtr<UActorDescContainerInstance>> & UActorDescContainerInstance::GetChildContainerInstances() const
```

Границы Ctags · строки 157–157

```
157 Возвращает ChildContainerInstances
```

<a id="sym-1389939"></a>

## UActorDescContainerInstance::GetParentContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 159 · function

```
const UActorDescContainerInstance * UActorDescContainerInstance::GetParentContainerInstance() const
```

Возвращает результат ParentContainerInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает ParentContainerInstance.Get()
```

<a id="sym-1389940"></a>

## UActorDescContainerInstance::RegisterContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 161 · prototype

```
void UActorDescContainerInstance::RegisterContainer(const FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361276)

<a id="sym-1389941"></a>

## UActorDescContainerInstance::UnregisterContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 162 · prototype

```
void UActorDescContainerInstance::UnregisterContainer()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361278)

<a id="sym-1389942"></a>

## UActorDescContainerInstance::SetContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 163 · function

```
void UActorDescContainerInstance::SetContainer(UActorDescContainer * InContainer)
```

Выполняет присваивание Container из InContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в Container значение InContainer
```

<a id="sym-1389943"></a>

## UActorDescContainerInstance::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 165 · prototype

```
FWorldPartitionActorDesc * UActorDescContainerInstance::GetActorDesc(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361294)

<a id="sym-1389944"></a>

## UActorDescContainerInstance::GetActorDescChecked

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 166 · prototype

```
FWorldPartitionActorDesc * UActorDescContainerInstance::GetActorDescChecked(const FGuid & InActorGuid) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361295)

<a id="sym-1389945"></a>

## UActorDescContainerInstance::CreateActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 168 · function

```
FWorldPartitionActorDescInstance UActorDescContainerInstance::CreateActorDescInstance(FWorldPartitionActorDesc * InActorDesc)
```

Возвращает результат FWorldPartitionActorDescInstance с аргументами this, InActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает FWorldPartitionActorDescInstance(this, InActorDesc)
```

<a id="sym-1389946"></a>

## UActorDescContainerInstance::OnContainerReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 170 · prototype

```
void UActorDescContainerInstance::OnContainerReplaced(UActorDescContainer * InOldContainer,UActorDescContainer * InNewContainer)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361279)

<a id="sym-1389947"></a>

## UActorDescContainerInstance::SetContainerPackage

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 171 · prototype

```
void UActorDescContainerInstance::SetContainerPackage(FName InContainerPackageName)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361296)

<a id="sym-1389948"></a>

## UActorDescContainerInstance::RegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 173 · prototype

```
void UActorDescContainerInstance::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361285)

<a id="sym-1389949"></a>

## UActorDescContainerInstance::UnregisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 174 · prototype

```
void UActorDescContainerInstance::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-1362.md#sym-1361286)

<a id="sym-1389950"></a>

## UActorDescContainerInstance::ShouldRegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 175 · prototype

```
bool UActorDescContainerInstance::ShouldRegisterDelegates() const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361284)

<a id="sym-1389951"></a>

## UActorDescContainerInstance::AddActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 177 · prototype

```
FWorldPartitionActorDescInstance * UActorDescContainerInstance::AddActor(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361303)

<a id="sym-1389952"></a>

## UActorDescContainerInstance::RemoveActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 178 · prototype

```
void UActorDescContainerInstance::RemoveActor(const FGuid & InActorGuid)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361305)

<a id="sym-1389953"></a>

## UActorDescContainerInstance::AddActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 180 · prototype

```
FWorldPartitionActorDescInstance * UActorDescContainerInstance::AddActorDescInstance(FWorldPartitionActorDescInstance && InActorDescInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361304)

<a id="sym-1389954"></a>

## UActorDescContainerInstance::RemoveActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 181 · prototype

```
void UActorDescContainerInstance::RemoveActorDescInstance(TUniquePtr<FWorldPartitionActorDescInstance> * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361306)

<a id="sym-1389955"></a>

## UActorDescContainerInstance::OnActorDescAdded

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 183 · prototype

```
void UActorDescContainerInstance::OnActorDescAdded(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361314)

<a id="sym-1389956"></a>

## UActorDescContainerInstance::OnActorDescRemoved

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 184 · prototype

```
void UActorDescContainerInstance::OnActorDescRemoved(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361315)

<a id="sym-1389957"></a>

## UActorDescContainerInstance::OnActorDescPreUpdate

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 185 · prototype

```
void UActorDescContainerInstance::OnActorDescPreUpdate(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361316)

<a id="sym-1389958"></a>

## UActorDescContainerInstance::OnActorDescUpdating

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 186 · prototype

```
void UActorDescContainerInstance::OnActorDescUpdating(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361317)

<a id="sym-1389959"></a>

## UActorDescContainerInstance::OnActorDescUpdated

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 187 · prototype

```
void UActorDescContainerInstance::OnActorDescUpdated(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361318)

<a id="sym-1389960"></a>

## UActorDescContainerInstance::OnObjectsReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 189 · prototype

```
void UActorDescContainerInstance::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewObjectMap)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361312)

<a id="sym-1389961"></a>

## UActorDescContainerInstance::OnEditorActorReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 190 · prototype

```
void UActorDescContainerInstance::OnEditorActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361313)

<a id="sym-1389962"></a>

## UActorDescContainerInstance::OnRegisterChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 192 · prototype

```
void UActorDescContainerInstance::OnRegisterChildContainerInstance(const FGuid & InActorGuid,UActorDescContainerInstance * InChildContainerInstance)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361281)

<a id="sym-1389963"></a>

## UActorDescContainerInstance::OnUnregisterChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstance.h, строка 193 · prototype

```
void UActorDescContainerInstance::OnUnregisterChildContainerInstance(const FGuid & InActorGuid)
```

[Разбор связанной реализации](symbols-1362.md#sym-1361282)

<a id="sym-1389964"></a>

## TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 20 · prototype

```
TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1389965"></a>

## TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 23 · prototype

```
TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection(std::initializer_list<U> ActorDescContainerInstanceArray)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390008)

<a id="sym-1389966"></a>

## TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 26 · prototype

```
TActorDescContainerInstanceCollection::TActorDescContainerInstanceCollection(const TArray<U> & ActorDescContainerInstances)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390010)

<a id="sym-1389967"></a>

## TActorDescContainerInstanceCollection::~TActorDescContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 28 · prototype

```
TActorDescContainerInstanceCollection::~TActorDescContainerInstanceCollection()
```

[Разбор связанной реализации](symbols-1391.md#sym-1390012)

<a id="sym-1389968"></a>

## TActorDescContainerInstanceCollection::AddContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 30 · prototype

```
void TActorDescContainerInstanceCollection::AddContainer(ActorDescContPtrType Container)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390013)

<a id="sym-1389969"></a>

## TActorDescContainerInstanceCollection::RemoveContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 31 · prototype

```
bool TActorDescContainerInstanceCollection::RemoveContainer(ActorDescContPtrType Container)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390014)

<a id="sym-1389970"></a>

## TActorDescContainerInstanceCollection::Contains

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 32 · prototype

```
bool TActorDescContainerInstanceCollection::Contains(const FName & ContainerPackageName) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390016)

<a id="sym-1389971"></a>

## TActorDescContainerInstanceCollection::FindContainer

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 33 · prototype

```
ActorDescContPtrType TActorDescContainerInstanceCollection::FindContainer(const FName & ContainerPackageName) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390017)

<a id="sym-1389972"></a>

## TActorDescContainerInstanceCollection::Append

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 36 · prototype

```
void TActorDescContainerInstanceCollection::Append(const TActorDescContainerInstanceCollection<U> & OtherCollection)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390015)

<a id="sym-1389973"></a>

## TActorDescContainerInstanceCollection::Empty

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 38 · prototype

```
void TActorDescContainerInstanceCollection::Empty()
```

[Разбор связанной реализации](symbols-1391.md#sym-1390019)

<a id="sym-1389974"></a>

## TActorDescContainerInstanceCollection::IsEmpty

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 39 · function

```
bool TActorDescContainerInstanceCollection::IsEmpty() const
```

Возвращает результат ActorDescContainerInstanceCollection.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ActorDescContainerInstanceCollection.IsEmpty()
```

<a id="sym-1389975"></a>

## TActorDescContainerInstanceCollection::GetActorDescContainerCount

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 40 · function

```
uint32 TActorDescContainerInstanceCollection::GetActorDescContainerCount() const
```

Возвращает результат ActorDescContainerInstanceCollection.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает ActorDescContainerInstanceCollection.Num()
```

<a id="sym-1389976"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 42 · prototype

```
FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstance(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390025)

<a id="sym-1389977"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 43 · prototype

```
const FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstance(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390023)

<a id="sym-1389978"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 45 · prototype

```
const FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstanceByPath(const FString & ActorPath) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390026)

<a id="sym-1389979"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByPath

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 46 · prototype

```
const FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstanceByPath(const FSoftObjectPath & ActorPath) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390028)

<a id="sym-1389980"></a>

## TActorDescContainerInstanceCollection::GetActorDescInstanceByName

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 47 · prototype

```
const FWorldPartitionActorDescInstance * TActorDescContainerInstanceCollection::GetActorDescInstanceByName(FName ActorName) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390030)

<a id="sym-1389981"></a>

## TActorDescContainerInstanceCollection::GetActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 49 · prototype

```
ActorDescContPtrType TActorDescContainerInstanceCollection::GetActorDescContainerInstance(const FGuid & ActorGuid) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390032)

<a id="sym-1389982"></a>

## TActorDescContainerInstanceCollection::FindHandlingContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 50 · prototype

```
ActorDescContPtrType TActorDescContainerInstanceCollection::FindHandlingContainerInstance(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390034)

<a id="sym-1389983"></a>

## TActorDescContainerInstanceCollection::RemoveActor

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 52 · prototype

```
bool TActorDescContainerInstanceCollection::RemoveActor(const FGuid & ActorGuid)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390036)

<a id="sym-1389984"></a>

## TActorDescContainerInstanceCollection::OnPackageDeleted

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 55 · prototype

```
void TActorDescContainerInstanceCollection::OnPackageDeleted(UPackage * Package)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390038)

<a id="sym-1389985"></a>

## TActorDescContainerInstanceCollection::LoadAllActors

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 58 · prototype

```
void TActorDescContainerInstanceCollection::LoadAllActors(TArray<FWorldPartitionReference> & OutReferences)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390040)

<a id="sym-1389986"></a>

## TActorDescContainerInstanceCollection::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 61 · prototype

```
TActorDescContainerInstanceCollection::DECLARE_EVENT_OneParam(UWorldPartition,FActorDescInstanceAddedEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 61–61

```
Объявляет событие. Аргументы объявления — (UWorldPartition,FActorDescInstanceAddedEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389987"></a>

## TActorDescContainerInstanceCollection::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 64 · prototype

```
TActorDescContainerInstanceCollection::DECLARE_EVENT_OneParam(UWorldPartition,FActorDescInstanceRemovedEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 64–64

```
Объявляет событие. Аргументы объявления — (UWorldPartition,FActorDescInstanceRemovedEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389988"></a>

## TActorDescContainerInstanceCollection::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 67 · prototype

```
TActorDescContainerInstanceCollection::DECLARE_EVENT_OneParam(UWorldPartition,FActorReplacedEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 67–67

```
Объявляет событие. Аргументы объявления — (UWorldPartition,FActorReplacedEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1389989"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 70 · prototype

```
void TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable(TFunctionRef<bool (ActorDescContPtrType)> Func,bool bRecursive=false)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390044)

<a id="sym-1389990"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 71 · prototype

```
void TActorDescContainerInstanceCollection::ForEachActorDescContainerInstanceBreakable(TFunctionRef<bool (ActorDescContPtrType)> Func,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390042)

<a id="sym-1389991"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 73 · prototype

```
void TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance(TFunctionRef<void (ActorDescContPtrType)> Func,bool bRecursive=false)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390047)

<a id="sym-1389992"></a>

## TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 74 · prototype

```
void TActorDescContainerInstanceCollection::ForEachActorDescContainerInstance(TFunctionRef<void (ActorDescContPtrType)> Func,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1391.md#sym-1390045)

<a id="sym-1389993"></a>

## TActorDescContainerInstanceCollection::OnCollectionChanged

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 77 · function

```
void TActorDescContainerInstanceCollection::OnCollectionChanged()
```

Границы Ctags · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1389994"></a>

## TActorDescContainerInstanceCollection::ShouldRegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 78 · function

```
bool TActorDescContainerInstanceCollection::ShouldRegisterDelegates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-1389995"></a>

## TActorDescContainerInstanceCollection::RegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 83 · prototype

```
void TActorDescContainerInstanceCollection::RegisterDelegates(ActorDescContPtrType Container)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390021)

<a id="sym-1389996"></a>

## TActorDescContainerInstanceCollection::UnregisterDelegates

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 84 · prototype

```
void TActorDescContainerInstanceCollection::UnregisterDelegates(ActorDescContPtrType Container)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390022)

<a id="sym-1389997"></a>

## TActorDescContainerInstanceCollection::OnActorDescInstanceAdded

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 86 · prototype

```
void TActorDescContainerInstanceCollection::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390048)

<a id="sym-1389998"></a>

## TActorDescContainerInstanceCollection::OnActorDescInstanceRemoved

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 87 · prototype

```
void TActorDescContainerInstanceCollection::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390049)

<a id="sym-1389999"></a>

## TActorDescContainerInstanceCollection::OnActorReplaced

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 88 · prototype

```
void TActorDescContainerInstanceCollection::OnActorReplaced(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1391.md#sym-1390050)

<a id="sym-1390000"></a>

## TActorDescContainerInstanceCollection::TBaseIterator::TBaseIterator

Source/Runtime/Engine/Public/WorldPartition/ActorDescContainerInstanceCollection.h, строка 107 · function

```
TActorDescContainerInstanceCollection::TBaseIterator::TBaseIterator(T * Collection)
```

AST · строки 107–119

```
108 Инициализирует — : ContainerIterator(Collection->ActorDescContainerInstanceCollection)
110 Если (ContainerIterator)
112   Записывает в ActorsIterator значение MakeUnique<ActDescIteratorType>(*ContainerIterator)
114   Если (!*ActorsIterator)
116     Вызывает AdvanceToRelevantActorInNextContainer()
```

