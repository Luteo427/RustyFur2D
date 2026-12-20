# Записи 1463001–1464000

[По модулям](README.md) · [Предыдущий том](symbols-1463.md) · [Следующий том](symbols-1465.md)

<a id="sym-1463001"></a>

## FMediaTextureResource::ClearTexture

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 173 · prototype

```
void FMediaTextureResource::ClearTexture(FRHICommandListImmediate & RHICmdList,const FLinearColor & ClearColor,bool SrgbOutput)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462968)

Комментарий исходника

```
Clear the texture using the given clear color.

@param ClearColor The clear color to use.
@param SrgbOutput Whether the output texture is in sRGB color space.
```

<a id="sym-1463002"></a>

## FMediaTextureResource::ConvertSample

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 183 · prototype

```
void FMediaTextureResource::ConvertSample(FRHICommandListImmediate & RHICmdList,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,const FLinearColor & ClearColor,uint8 InTargetNumMips)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462971)

Комментарий исходника

```
Render the given texture sample by converting it on the GPU.

@param Sample The texture sample to convert.
@param ClearColor The clear color to use for the output texture.
@param Number of mips
@see CopySample
```

<a id="sym-1463003"></a>

## FMediaTextureResource::ConvertTextureToOutput

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 185 · prototype

```
void FMediaTextureResource::ConvertTextureToOutput(FRHICommandListImmediate & RHICmdList,FRHITexture * InputTexture,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462973)

<a id="sym-1463004"></a>

## FMediaTextureResource::CopySample

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 196 · prototype

```
void FMediaTextureResource::CopySample(FRHICommandListImmediate & RHICmdList,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,const FLinearColor & ClearColor,uint8 InTargetNumMips,const FGuid & TextureGUID)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462974)

Комментарий исходника

```
Render the given texture sample by using it as or copying it to the render target.

@param Sample The texture sample to copy.
@param ClearColor The clear color to use for the output texture.
@param SrgbOutput Whether the output texture is in sRGB color space.
@param Number of mips
@see ConvertSample
```

<a id="sym-1463005"></a>

## FMediaTextureResource::UpdateResourceSize

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 199 · prototype

```
void FMediaTextureResource::UpdateResourceSize()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462976)

Комментарий исходника

```
Calculates the current resource size and notifies the owner texture.
```

<a id="sym-1463006"></a>

## FMediaTextureResource::UpdateTextureReference

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 206 · prototype

```
void FMediaTextureResource::UpdateTextureReference(FRHICommandListImmediate & RHICmdList,FRHITexture * NewTexture)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462977)

Комментарий исходника

```
Set the owner's texture reference to the given texture.

@param NewTexture The texture to set.
```

<a id="sym-1463007"></a>

## FMediaTextureResource::CreateIntermediateRenderTarget

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 217 · prototype

```
void FMediaTextureResource::CreateIntermediateRenderTarget(FRHICommandListImmediate & RHICmdList,const FIntPoint & InDim,EPixelFormat InPixelFormat,bool bInSRGB,const FLinearColor & InClearColor,uint8 InNumMips,bool bNeedsUAVSupport,ETextureCreateFlags InExtraCreateFlags=ETextureCreateFlags::None)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462978)

Комментарий исходника

```
Create/update intermediate render target as needed. If no color conversion is needed, the RT will be used as the output.

InExtraCreateFlags - additional ETextureCreateFlags OR'd into the create flags before
the FRHITextureCreateDesc is constructed. Lets a caller request extra capabilities on
the intermediate target (e.g. TexCreate_ReservedResource for sparse residency) without
affecting samples that don't opt in. Default of None preserves existing behavior for
all current callers.
```

<a id="sym-1463008"></a>

## FMediaTextureResource::CacheNextAvailableSampleTime

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 224 · prototype

```
void FMediaTextureResource::CacheNextAvailableSampleTime(const TSharedPtr<FMediaTextureSampleSource,ESPMode::ThreadSafe> & InSampleQueue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462979)

Комментарий исходника

```
Caches next available sample from queue in MediaTexture owner to keep single consumer access

@param InSampleQueue SampleQueue to query sample information from
```

<a id="sym-1463009"></a>

## FMediaTextureResource::SetupSampler

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 227 · prototype

```
void FMediaTextureResource::SetupSampler()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462962)

Комментарий исходника

```
Setup sampler state from owner's settings as needed
```

<a id="sym-1463010"></a>

## FMediaTextureResource::CopyFromExternalTexture

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 230 · prototype

```
void FMediaTextureResource::CopyFromExternalTexture(FRHICommandListImmediate & RHICmdList,const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,const FGuid & TextureGUID)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462975)

Комментарий исходника

```
Copy to local buffer from external texture
```

<a id="sym-1463011"></a>

## FMediaTextureResource::RequiresConversion

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 232 · prototype

```
bool FMediaTextureResource::RequiresConversion(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample,uint8 InTargetNumMips) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462970)

<a id="sym-1463012"></a>

## FMediaTextureResource::RequiresConversion

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 233 · prototype

```
bool FMediaTextureResource::RequiresConversion(const FTextureRHIRef & SampleTexture,const FIntPoint & OutputDim,uint8 InTargetNumMips) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462969)

<a id="sym-1463013"></a>

## FMediaTextureResource::GetColorSpaceConversionMatrixForSample

Source/Runtime/MediaAssets/Private/Misc/MediaTextureResource.h, строка 236 · prototype

```
void FMediaTextureResource::GetColorSpaceConversionMatrixForSample(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> Sample,FMatrix44f & ColorSpaceMtx)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462972)

Комментарий исходника

```
Compute CS conversion martix based on sample's data
```

<a id="sym-1463014"></a>

## FMediaPlaylistTest::RunTest

Source/Runtime/MediaAssets/Private/Tests/MediaPlaylistTest.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMediaPlaylistTest,"System.Media.Assets.Playlist",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FMediaPlaylistTest::RunTest(const FString & Parameters)
```

AST · строки 15–112

```
17 Объявляет — auto Playlist = NewObject<UMediaPlaylist>();
18 Объявляет — int32 Index;
22 Вызывает TestEqual(TEXT("A new play list must be empty"), Playlist->Num(), 0)
24 Записывает в Index значение INDEX_NONE
25 Вызывает TestNull(TEXT("GetNext(INDEX_NONE) on a new play list must return nullptr"), Playlist->GetNext(Index))
26 Вызывает TestEqual(TEXT("GetNext(INDEX_NONE) on a new play list must yield INDEX_NONE"), Index, INDEX_NONE)
27 Вызывает TestNull(TEXT("GetPrevious(INDEX_NONE) on a new play list must return nullptr"), Playlist->GetPrevious(Index))
28 Вызывает TestEqual(TEXT("GetPrevious(INDEX_NONE) on a new play list must yield INDEX_NONE"), Index, INDEX_NONE)
30 Записывает в Index значение 0
31 Вызывает TestNull(TEXT("GetNext(0) on a new play list must return nullptr"), Playlist->GetNext(Index))
32 Вызывает TestEqual(TEXT("GetNext(0) on a new play list must yield INDEX_NONE"), Index, INDEX_NONE)
33 Вызывает TestNull(TEXT("GetPrevious(0) on a new play list must return nullptr"), Playlist->GetPrevious(Index))
34 Вызывает TestEqual(TEXT("GetPrevious(0) on a new play list must yield INDEX_NONE"), Index, INDEX_NONE)
36 Записывает в Index значение 1
37 Вызывает TestNull(TEXT("GetNext(1) on a new play list must return nullptr"), Playlist->GetNext(Index))
38 Вызывает TestEqual(TEXT("GetNext(1) on a new play list must yield INDEX_NONE"), Index, INDEX_NONE)
39 Вызывает TestNull(TEXT("GetPrevious(1) on a new play list must return nullptr"), Playlist->GetPrevious(Index))
40 Вызывает TestEqual(TEXT("GetPrevious(1) on a new play list must yield INDEX_NONE"), Index, INDEX_NONE)
42 Вызывает TestNull(TEXT("GetRandom() on a new play list must return nullptr"), Playlist->GetRandom(Index))
43 Вызывает TestEqual(TEXT("GetRandom() on a new play list must yield INDEX_NONE"), Index, INDEX_NONE)
47 Объявляет — UMediaSource* MediaSource1 = NewObject<UFileMediaSource>();
49 Вызывает Playlist->Add(MediaSource1)
50 Вызывает TestEqual(TEXT("A play list with one entry and must have length 1"), Playlist->Num(), 1)
52 Записывает в Index значение INDEX_NONE
53 Вызывает TestNotNull(TEXT("GetNext(INDEX_NONE) on a play list with one entry must return the first item"), Playlist->GetNext(Index))
54 Вызывает TestEqual(TEXT("GetNext(INDEX_NONE) on a play list with one entry must yield 0"), Index, 0)
56 Записывает в Index значение INDEX_NONE
57 Вызывает TestNotNull(TEXT("GetPrevious(INDEX_NONE) on a play list with one entry must return the first item"), Playlist->GetPrevious(Index))
58 Вызывает TestEqual(TEXT("GetPrevious(INDEX_NONE) on a play list with one entry must yield 0"), Index, 0)
60 Записывает в Index значение 0
61 Вызывает TestNotNull(TEXT("GetNext(0) on a play list with one entry must return the first item"), Playlist->GetNext(Index))
62 Вызывает TestEqual(TEXT("GetNext(0) on a play list with one entry must yield 0"), Index, 0)
64 Записывает в Index значение 0
65 Вызывает TestNotNull(TEXT("GetPrevious(0) on a play list with one entry must return the first item"), Playlist->GetPrevious(Index))
66 Вызывает TestEqual(TEXT("GetPrevious(0) on a play list with one entry must yield 0"), Index, 0)
68 Записывает в Index значение 1
69 Вызывает TestNotNull(TEXT("GetNext(1) on a play list with one entry must return the first item"), Playlist->GetNext(Index))
70 Вызывает TestEqual(TEXT("GetNext(1) on a play list with one entry must yield 0"), Index, 0)
72 Записывает в Index значение 1
73 Вызывает TestNotNull(TEXT("GetPrevious(1) on a play list with one entry must return the first item"), Playlist->GetPrevious(Index))
74 Вызывает TestEqual(TEXT("GetPrevious(1) on a play list with one entry must yield 0"), Index, 0)
78 Объявляет — UMediaSource* MediaSource2 = NewObject<UFileMediaSource>();
80 Вызывает Playlist->Add(MediaSource2)
81 Вызывает TestEqual(TEXT("A play list with two entries and must have length 2"), Playlist->Num(), 2)
83 Записывает в Index значение INDEX_NONE
84 Вызывает TestEqual(TEXT("GetNext(INDEX_NONE) on a play list with two entries must return the first item"), Playlist->GetNext(Index), MediaSource1)
85 Вызывает TestEqual(TEXT("GetNext(INDEX_NONE) on a play list with two entries must yield 0"), Index, 0)
87 Записывает в Index значение INDEX_NONE
88 Вызывает TestEqual(TEXT("GetPrevious(INDEX_NONE) on a play list with two entries must return the second item"), Playlist->GetPrevious(Index), MediaSource2)
89 Вызывает TestEqual(TEXT("GetPrevious(INDEX_NONE) on a play list with two entries must yield 1"), Index, 1)
91 Записывает в Index значение 0
92 Вызывает TestEqual(TEXT("GetNext(0) on a play list with two entries must return the second item"), Playlist->GetNext(Index), MediaSource2)
93 Вызывает TestEqual(TEXT("GetNext(0) on a play list with two entries must yield 1"), Index, 1)
95 Записывает в Index значение 0
96 Вызывает TestEqual(TEXT("GetPrevious(0) on a play list with two entries must return the first item"), Playlist->GetPrevious(Index), MediaSource2)
97 Вызывает TestEqual(TEXT("GetPrevious(0) on a play list with two entries must yield 1"), Index, 1)
99 Записывает в Index значение 1
100 Вызывает TestEqual(TEXT("GetNext(1) on a play list with two entries must return the first item"), Playlist->GetNext(Index), MediaSource1)
101 Вызывает TestEqual(TEXT("GetNext(1) on a play list with two entries must yield 0"), Index, 0)
103 Записывает в Index значение 1
104 Вызывает TestEqual(TEXT("GetPrevious(1) on a play list with two entries must return the first item"), Playlist->GetPrevious(Index), MediaSource1)
105 Вызывает TestEqual(TEXT("GetPrevious(1) on a play list with two entries must yield 0"), Index, 0)
107 Вызывает TestNotNull(TEXT("GetRandom() on a play list with two entries and must not return nullptr"), Playlist->GetRandom(Index))
108 Вызывает TestNotEqual(TEXT("GetRandom() on a play list with two entries and must not yield INDEX_NONE"), Index, (int32)INDEX_NONE)
111 Возвращает true
```

<a id="sym-1463015"></a>

## FMediaSourcePathValidationTest::RunTest

Source/Runtime/MediaAssets/Private/Tests/MediaSourcePathValidationTest.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMediaSourcePathValidationTest,"System.Media.Assets.PathValidation",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool FMediaSourcePathValidationTest::RunTest(const FString & Parameters)
```

AST · строки 14–74

```
16 Объявляет — using namespace UE::MediaAssets;
19 Вызывает TestFalse(TEXT("Empty path is not UNC"), IsUNCPath(FStringView()))
20 Вызывает TestFalse(TEXT("Single backslash is not UNC"), IsUNCPath(TEXTVIEW("\\foo")))
21 Вызывает TestFalse(TEXT("Single forward slash is not UNC"), IsUNCPath(TEXTVIEW("/foo")))
22 Вызывает TestFalse(TEXT("Drive-letter path is not UNC"), IsUNCPath(TEXTVIEW("C:\\foo")))
23 Вызывает TestFalse(TEXT("Relative dot path is not UNC"), IsUNCPath(TEXTVIEW("./content/foo")))
26 Вызывает TestTrue(TEXT("Backslash UNC is detected"), IsUNCPath(TEXTVIEW("\\\\server\\share")))
27 Вызывает TestTrue(TEXT("Forward-slash UNC is detected"), IsUNCPath(TEXTVIEW("//server/share")))
30 Вызывает TestTrue(TEXT("Win32 file namespace UNC is detected"), IsUNCPath(TEXTVIEW("\\\\?\\UNC\\server\\share")))
32 Вызывает TestTrue(TEXT("Win32 device namespace UNC is detected"), IsUNCPath(TEXTVIEW("\\\\.\\UNC\\server\\share")))
34 Вызывает TestTrue(TEXT("Lowercase 'unc' segment in namespace UNC is detected"), IsUNCPath(TEXTVIEW("\\\\?\\unc\\server\\share")))
38 Вызывает TestFalse(TEXT("Long-path local form is not UNC"), IsUNCPath(TEXTVIEW("\\\\?\\C:\\path")))
40 Вызывает TestFalse(TEXT("Device path (COM1) is not UNC"), IsUNCPath(TEXTVIEW("\\\\.\\COM1")))
44 Вызывает TestTrue(TEXT("file:// + backslash UNC is detected"), IsUNCPath(TEXTVIEW("file://\\\\server\\share")))
46 Вызывает TestTrue(TEXT("FILE:// + backslash UNC (mixed case) is detected"), IsUNCPath(TEXTVIEW("FILE://\\\\server\\share")))
48 Вызывает TestTrue(TEXT("file:// + forward UNC is detected"), IsUNCPath(TEXTVIEW("file:////server/share")))
50 Вызывает TestFalse(TEXT("file:// + drive-letter path is not UNC"), IsUNCPath(TEXTVIEW("file:///C:/foo")))
52 Вызывает TestFalse(TEXT("file:// alone is not UNC"), IsUNCPath(TEXTVIEW("file://")))
56 Вызывает TestTrue(TEXT("Empty path is allowed"), IsSourcePathAllowed(FStringView()))
57 Вызывает TestTrue(TEXT("Drive-letter path is allowed"), IsSourcePathAllowed(TEXTVIEW("C:\\foo")))
59 Вызывает TestTrue(TEXT("Relative path is allowed"), IsSourcePathAllowed(TEXTVIEW("./content/sequence.exr")))
65 Объявляет — const bool bExpectUNCAllowed = AreNetworkPathsAllowed();
66 Вызывает TestEqual(TEXT("UNC path allowance matches AreNetworkPathsAllowed()"), IsSourcePathAllowed(TEXTVIEW("\\\\server\\share")), bExpectUNCAllowed)
68 Вызывает TestEqual(TEXT("Namespace UNC allowance matches AreNetworkPathsAllowed()"), IsSourcePathAllowed(TEXTVIEW("\\\\?\\UNC\\server\\share")), bExpectUNCAllowed)
70 Вызывает TestEqual(TEXT("file:// + UNC allowance matches AreNetworkPathsAllowed()"), IsSourcePathAllowed(TEXTVIEW("file://\\\\server\\share")), bExpectUNCAllowed)
73 Возвращает true
```

<a id="sym-1463016"></a>

## UBaseMediaSource::PreSave

Source/Runtime/MediaAssets/Public/BaseMediaSource.h, строка 50 · prototype

```
void UBaseMediaSource::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462619)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1463017"></a>

## UBaseMediaSource::GetAssetRegistryTags

Source/Runtime/MediaAssets/Public/BaseMediaSource.h, строка 51 · prototype

```
void UBaseMediaSource::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462618)

<a id="sym-1463018"></a>

## UBaseMediaSource::GetAssetRegistryTags

Source/Runtime/MediaAssets/Public/BaseMediaSource.h, строка 53 · prototype

```
void UBaseMediaSource::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462617)

<a id="sym-1463019"></a>

## UBaseMediaSource::Serialize

Source/Runtime/MediaAssets/Public/BaseMediaSource.h, строка 54 · prototype

```
void UBaseMediaSource::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462620)

<a id="sym-1463020"></a>

## UBaseMediaSource::GetDesiredPlayerName

Source/Runtime/MediaAssets/Public/BaseMediaSource.h, строка 60 · prototype

```
FName UBaseMediaSource::GetDesiredPlayerName() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462621)

<a id="sym-1463021"></a>

## FMediaSourceColorSettings::FMediaSourceColorSettings

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 48 · function

```
GENERATED_USTRUCT_BODY () FMediaSourceColorSettings::FMediaSourceColorSettings()
```

AST · строки 48–57

```
49 Инициализирует — : EncodingOverride(EMediaSourceEncoding::MSE_None) , ColorSpaceOverride(ETextureColorSpace::TCS_None) , RedChromaticityCoordinate(FVector2D::ZeroVector) , GreenChromaticityCoordinate(FVector2D::ZeroVector) , BlueChromaticityCoordinate(FVector2D::ZeroVector) , WhiteChromaticityCoordinate(FVector2D::ZeroVector) , ChromaticAdaptationMethod(static_cast<ETextureChromaticAdaptationMethod>(UE::Color::DEFAULT_CHROMATIC_ADAPTATION_METHOD)) , ReferenceWhiteOverride(EMediaReferenceWhite::MRW_None)
57 Пустое тело функции.
```

<a id="sym-1463022"></a>

## FMediaSourceColorSettings::UpdateColorSpaceChromaticities

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 94 · prototype

```
void FMediaSourceColorSettings::UpdateColorSpaceChromaticities()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462906)

Комментарий исходника

```
Update the chromaticity coordinates member variables based on the color space choice (unless custom).
```

<a id="sym-1463023"></a>

## FNativeMediaSourceColorSettings::FNativeMediaSourceColorSettings

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 102 · prototype

```
FNativeMediaSourceColorSettings::FNativeMediaSourceColorSettings()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462907)

Комментарий исходника

```
Constructor
```

<a id="sym-1463024"></a>

## FNativeMediaSourceColorSettings::~FNativeMediaSourceColorSettings

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 105 · prototype

```
FNativeMediaSourceColorSettings::~FNativeMediaSourceColorSettings()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462908)

Комментарий исходника

```
Destructor
```

<a id="sym-1463025"></a>

## FNativeMediaSourceColorSettings::FNativeMediaSourceColorSettings

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 108 · prototype

```
FNativeMediaSourceColorSettings::FNativeMediaSourceColorSettings(const FNativeMediaSourceColorSettings & Other)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462909)

Комментарий исходника

```
Copy constructor
```

<a id="sym-1463026"></a>

## FNativeMediaSourceColorSettings::operator =

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 111 · prototype

```
FNativeMediaSourceColorSettings & FNativeMediaSourceColorSettings::operator =(const FNativeMediaSourceColorSettings & Other)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462910)

Комментарий исходника

```
Assignment operator
```

<a id="sym-1463027"></a>

## FNativeMediaSourceColorSettings::Update

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 114 · prototype

```
void FNativeMediaSourceColorSettings::Update(const FMediaSourceColorSettings & InSettings)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462911)

Комментарий исходника

```
Updates the native settings from user-controlled settings.
```

<a id="sym-1463028"></a>

## FNativeMediaSourceColorSettings::HasEncodingOverride

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 117 · function

```
bool FNativeMediaSourceColorSettings::HasEncodingOverride() const
```

Результат определяет оператор != для левого операнда EncodingOverride и правого операнда UE::Color::EEncoding::None.

AST · строки 117–117

```
117 Возвращает EncodingOverride != UE::Color::EEncoding::None
```

<a id="sym-1463029"></a>

## FNativeMediaSourceColorSettings::GetEncodingOverride

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 120 · function

```
UE::Color::EEncoding FNativeMediaSourceColorSettings::GetEncodingOverride() const
```

AST · строки 120–120

```
120 Возвращает EncodingOverride
```

<a id="sym-1463030"></a>

## FNativeMediaSourceColorSettings::SetEncodingOverride

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 123 · function

```
void FNativeMediaSourceColorSettings::SetEncodingOverride(UE::Color::EEncoding InEncodingOverride)
```

Выполняет присваивание EncodingOverride из InEncodingOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в EncodingOverride значение InEncodingOverride
```

<a id="sym-1463031"></a>

## FNativeMediaSourceColorSettings::GetReferenceWhiteOverride

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 126 · function

```
UE::Color::EReferenceWhite FNativeMediaSourceColorSettings::GetReferenceWhiteOverride() const
```

AST · строки 126–126

```
126 Возвращает ReferenceWhiteOverride
```

<a id="sym-1463032"></a>

## FNativeMediaSourceColorSettings::SetReferenceWhiteOverride

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 129 · function

```
void FNativeMediaSourceColorSettings::SetReferenceWhiteOverride(UE::Color::EReferenceWhite InReferenceWhiteOverride)
```

Выполняет присваивание ReferenceWhiteOverride из InReferenceWhiteOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в ReferenceWhiteOverride значение InReferenceWhiteOverride
```

<a id="sym-1463033"></a>

## FNativeMediaSourceColorSettings::HasColorSpaceOverride

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 132 · prototype

```
bool FNativeMediaSourceColorSettings::HasColorSpaceOverride() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462912)

Комментарий исходника

```
Has color space override.
```

<a id="sym-1463034"></a>

## FNativeMediaSourceColorSettings::GetColorSpaceOverride

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 135 · prototype

```
const UE::Color::FColorSpace & FNativeMediaSourceColorSettings::GetColorSpaceOverride(const UE::Color::FColorSpace & InDefaultColorSpace) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462913)

Комментарий исходника

```
Color space override getter.
```

<a id="sym-1463035"></a>

## FNativeMediaSourceColorSettings::SetColorSpaceOverride

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 138 · prototype

```
void FNativeMediaSourceColorSettings::SetColorSpaceOverride(const UE::Color::FColorSpace & InColorSpaceOverride)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462914)

Комментарий исходника

```
Color space override setter.
```

<a id="sym-1463036"></a>

## FNativeMediaSourceColorSettings::GetChromaticAdaptationMethod

Source/Runtime/MediaAssets/Public/BaseMediaSourceColorSettings.h, строка 141 · function

```
UE::Color::EChromaticAdaptationMethod FNativeMediaSourceColorSettings::GetChromaticAdaptationMethod() const
```

AST · строки 141–141

```
141 Возвращает ChromaticAdaptationMethod
```

<a id="sym-1463037"></a>

## UFileMediaSource::GetFilePath

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 49 · function

```
const FString & UFileMediaSource::GetFilePath() const
```

Границы Ctags · строки 49–52

```
51 Возвращает FilePath
```

<a id="sym-1463038"></a>

## UFileMediaSource::GetFullPath

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 60 · prototype

```
FString UFileMediaSource::GetFullPath() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462622)

Комментарий исходника

```
Get the full path to the file.

@return The full file path.
@return GetFilePath
```

<a id="sym-1463039"></a>

## UFileMediaSource::SetFilePath

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 72 · prototype

```
void UFileMediaSource::SetFilePath(const FString & Path)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462623)

Комментарий исходника

```
Set the path to the media file that this source represents.

Automatically converts full paths to media sources that reside in the
Engine's or project's /Content/Movies directory into relative paths.

@param Path The path to set.
@see FilePath, GetFilePath
```

<a id="sym-1463040"></a>

## UFileMediaSource::PostEditChangeProperty

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 75 · prototype

```
void UFileMediaSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462624)

<a id="sym-1463041"></a>

## UFileMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 82 · prototype

```
bool UFileMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462627)

<a id="sym-1463042"></a>

## UFileMediaSource::HasMediaOption

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 83 · prototype

```
bool UFileMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462628)

<a id="sym-1463043"></a>

## UFileMediaSource::GetUrl

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 89 · prototype

```
FString UFileMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462629)

<a id="sym-1463044"></a>

## UFileMediaSource::Validate

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 90 · prototype

```
bool UFileMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462630)

<a id="sym-1463045"></a>

## UFileMediaSource::GetDetailsPanelInfoElements

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 93 · prototype

```
void UFileMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462631)

<a id="sym-1463046"></a>

## UFileMediaSource::ResolveFullPath

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 101 · prototype

```
void UFileMediaSource::ResolveFullPath() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462626)

<a id="sym-1463047"></a>

## UFileMediaSource::ClearResolvedFullPath

Source/Runtime/MediaAssets/Public/FileMediaSource.h, строка 102 · prototype

```
void UFileMediaSource::ClearResolvedFullPath() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462625)

<a id="sym-1463048"></a>

## IMediaAssetsModule::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 20 · prototype

```
IMediaAssetsModule::DECLARE_DELEGATE_RetVal_TwoParams(UMediaPlayer *,FOnGetPlayerFromObject,UObject *,UObject * &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (UMediaPlayer *,FOnGetPlayerFromObject,UObject *,UObject * &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1463049"></a>

## IMediaAssetsModule::DECLARE_DELEGATE_RetVal

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 22 · prototype

```
IMediaAssetsModule::DECLARE_DELEGATE_RetVal(UObject *,FOnCreateMediaSourceRenderer)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (UObject *,FOnCreateMediaSourceRenderer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1463050"></a>

## IMediaAssetsModule::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 24 · prototype

```
IMediaAssetsModule::DECLARE_MULTICAST_DELEGATE_ThreeParams(FMediaStateChangedDelegate,const TArray<FString> &,uint8,bool)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FMediaStateChangedDelegate,const TArray<FString> &,uint8,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1463051"></a>

## IMediaAssetsModule::RegisterGetPlayerFromObject

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 32 · prototype

```
int32 IMediaAssetsModule::RegisterGetPlayerFromObject(const FOnGetPlayerFromObject & Delegate)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463052"></a>

## IMediaAssetsModule::UnregisterGetPlayerFromObject

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 39 · prototype

```
void IMediaAssetsModule::UnregisterGetPlayerFromObject(int32 DelegateID)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463053"></a>

## IMediaAssetsModule::GetPlayerFromObject

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 51 · prototype

```
UMediaPlayer * IMediaAssetsModule::GetPlayerFromObject(UObject * Object,UObject * & PlayerProxy)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463054"></a>

## IMediaAssetsModule::RegisterCreateMediaSourceRenderer

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 56 · prototype

```
void IMediaAssetsModule::RegisterCreateMediaSourceRenderer(const FOnCreateMediaSourceRenderer & Delegate)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463055"></a>

## IMediaAssetsModule::UnregisterCreateMediaSourceRenderer

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 61 · prototype

```
void IMediaAssetsModule::UnregisterCreateMediaSourceRenderer()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463056"></a>

## IMediaAssetsModule::RegisterOnMediaStateChangedEvent

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 64 · prototype

```
FDelegateHandle IMediaAssetsModule::RegisterOnMediaStateChangedEvent(FMediaStateChangedDelegate::FDelegate InStateChangedDelegate)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463057"></a>

## IMediaAssetsModule::UnregisterOnMediaStateChangedEvent

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 67 · prototype

```
void IMediaAssetsModule::UnregisterOnMediaStateChangedEvent(FDelegateHandle InHandle)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463058"></a>

## IMediaAssetsModule::BroadcastOnMediaStateChangedEvent

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 70 · prototype

```
void IMediaAssetsModule::BroadcastOnMediaStateChangedEvent(const TArray<FString> & InActorsPathNames,uint8 EnumState,bool bRemoteBroadcast=false)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463059"></a>

## IMediaAssetsModule::CreateMediaSourceRenderer

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 75 · prototype

```
UObject * IMediaAssetsModule::CreateMediaSourceRenderer()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463060"></a>

## IMediaAssetsModule::~IMediaAssetsModule

Source/Runtime/MediaAssets/Public/IMediaAssetsModule.h, строка 78 · prototype

```
IMediaAssetsModule::~IMediaAssetsModule()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463061"></a>

## UMediaComponent::UMediaComponent

Source/Runtime/MediaAssets/Public/MediaComponent.h, строка 18 · prototype

```
UMediaComponent::UMediaComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462632)

<a id="sym-1463062"></a>

## UMediaComponent::GetMediaPlayer

Source/Runtime/MediaAssets/Public/MediaComponent.h, строка 22 · prototype

```
UMediaPlayer * UMediaComponent::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462633)

Комментарий исходника

```
Get the media player that this component owns
```

<a id="sym-1463063"></a>

## UMediaComponent::GetMediaTexture

Source/Runtime/MediaAssets/Public/MediaComponent.h, строка 26 · prototype

```
UMediaTexture * UMediaComponent::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462634)

Комментарий исходника

```
Get the media texture that this component owns, bound to its media player.
```

<a id="sym-1463064"></a>

## UMediaComponent::OnRegister

Source/Runtime/MediaAssets/Public/MediaComponent.h, строка 30 · prototype

```
void UMediaComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462635)

<a id="sym-1463065"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 39 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnMediaPlayerMediaEvent)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMediaPlayerMediaEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1463066"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 42 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMediaPlayerMediaOpened,FString,OpenedUrl)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMediaPlayerMediaOpened,FString,OpenedUrl). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1463067"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 45 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMediaPlayerMediaOpenFailed,FString,FailedUrl)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMediaPlayerMediaOpenFailed,FString,FailedUrl). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1463068"></a>

## UMediaTimeStampInfo::UMediaTimeStampInfo

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 101 · function

```
UMediaTimeStampInfo::UMediaTimeStampInfo()
```

AST · строки 101–101

```
101 Инициализирует — : Time(FTimespan::Zero()), SequenceIndex(0)
101 Пустое тело функции.
```

<a id="sym-1463069"></a>

## FMediaPlayerProxy::IMPL_AUDIOPROXY_CLASS

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 144 · prototype

```
FMediaPlayerProxy::IMPL_AUDIOPROXY_CLASS(FMediaPlayerProxy)
```

[Одноимённые определения макроса](macros.md#macro-684)

<a id="sym-1463070"></a>

## FMediaPlayerProxy::FMediaPlayerProxy

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 146 · prototype

```
FMediaPlayerProxy::FMediaPlayerProxy(UMediaPlayer * Player)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462744)

<a id="sym-1463071"></a>

## FMediaPlayerProxy::FMediaPlayerProxy

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 148 · prototype

```
FMediaPlayerProxy::FMediaPlayerProxy(const FMediaPlayerProxy & Other)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462745)

<a id="sym-1463072"></a>

## FMediaPlayerProxy::~FMediaPlayerProxy

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 150 · prototype

```
FMediaPlayerProxy::~FMediaPlayerProxy()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462746)

<a id="sym-1463073"></a>

## FMediaPlayerProxy::GetPlayerFacade

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 152 · function

```
TSharedPtr<FMediaPlayerFacade,ESPMode::ThreadSafe> FMediaPlayerProxy::GetPlayerFacade() const
```

AST · строки 152–155

```
154 Возвращает (PlayerFacade.Pin())
```

<a id="sym-1463074"></a>

## GetTypeHash

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 157 · function

```
uint32 GetTypeHash(const FMediaPlayerProxy & InProxy)
```

AST · строки 157–160

```
159 Возвращает InProxy.TypeHash
```

<a id="sym-1463075"></a>

## UMediaPlayer::CanPause

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 190 · prototype

```
bool UMediaPlayer::CanPause() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462637)

Комментарий исходника

```
Check whether media playback can be paused right now.

Playback can be paused if the media supports pausing and if it is currently playing.

@return true if pausing playback can be paused, false otherwise.
@see CanPlay, Pause
```

<a id="sym-1463076"></a>

## UMediaPlayer::CanPlaySource

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 203 · prototype

```
bool UMediaPlayer::CanPlaySource(UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462638)

Комментарий исходника

```
Check whether the specified media source can be played by this player.

If a desired player name is set for this player, it will only check
whether that particular player type can play the specified source.

@param MediaSource The media source to check.
@return true if the media source can be opened, false otherwise.
@see CanPlayUrl, SetDesiredPlayerName
```

<a id="sym-1463077"></a>

## UMediaPlayer::CanPlayUrl

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 215 · prototype

```
bool UMediaPlayer::CanPlayUrl(const FString & Url)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462639)

Комментарий исходника

```
Check whether the specified URL can be played by this player.

If a desired player name is set for this player, it will only check
whether that particular player type can play the specified URL.

@param Url The URL to check.
@see CanPlaySource, SetDesiredPlayerName
```

<a id="sym-1463078"></a>

## UMediaPlayer::Close

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 223 · prototype

```
void UMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462642)

Комментарий исходника

```
Close the currently open media, if any.

@see OnMediaClosed, OpenPlaylist, OpenPlaylistIndex, OpenSource, OpenUrl, Pause, Play
```

<a id="sym-1463079"></a>

## UMediaPlayer::GetAudioTrackChannels

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 234 · prototype

```
int32 UMediaPlayer::GetAudioTrackChannels(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462644)

Комментарий исходника

```
Get the number of channels in the specified audio track.

@param TrackIndex Index of the audio track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@return Number of channels.
@see GetAudioTrackSampleRate, GetAudioTrackType
```

<a id="sym-1463080"></a>

## UMediaPlayer::GetAudioTrackSampleRate

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 245 · prototype

```
int32 UMediaPlayer::GetAudioTrackSampleRate(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462645)

Комментарий исходника

```
Get the sample rate of the specified audio track.

@param TrackIndex Index of the audio track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@return Samples per second.
@see GetAudioTrackChannels, GetAudioTrackType
```

<a id="sym-1463081"></a>

## UMediaPlayer::GetAudioTrackType

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 256 · prototype

```
FString UMediaPlayer::GetAudioTrackType(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462646)

Комментарий исходника

```
Get the type of the specified audio track format.

@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@return Audio format type string.
@see GetAudioTrackSampleRate, GetAudioTrackSampleRate
```

<a id="sym-1463082"></a>

## UMediaPlayer::GetDesiredPlayerName

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 265 · prototype

```
FName UMediaPlayer::GetDesiredPlayerName() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462647)

Комментарий исходника

```
Get the name of the current desired native player.

@return The name of the desired player, or NAME_None if not set.
@see SetDesiredPlayerName
```

<a id="sym-1463083"></a>

## UMediaPlayer::GetDuration

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 274 · prototype

```
FTimespan UMediaPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462648)

Комментарий исходника

```
Get the media's duration.

@return A time span representing the duration.
@see GetTime, Seek
```

<a id="sym-1463084"></a>

## UMediaPlayer::GetHorizontalFieldOfView

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 283 · prototype

```
float UMediaPlayer::GetHorizontalFieldOfView() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462649)

Комментарий исходника

```
Get the current horizontal field of view (only for 360 videos).

@return Horizontal field of view (in Euler degrees).
@see GetVerticalFieldOfView, GetViewRotation, SetHorizontalFieldOfView
```

<a id="sym-1463085"></a>

## UMediaPlayer::GetMediaName

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 292 · prototype

```
FText UMediaPlayer::GetMediaName() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462650)

Комментарий исходника

```
Get the human readable name of the currently loaded media source.

@return Media source name, or empty text if no media is opened
@see GetPlayerName, GetUrl
```

<a id="sym-1463086"></a>

## UMediaPlayer::GetNumTracks

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 302 · prototype

```
int32 UMediaPlayer::GetNumTracks(EMediaPlayerTrack TrackType) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462651)

Комментарий исходника

```
Get the number of tracks of the given type.

@param TrackType The type of media tracks.
@return Number of tracks.
@see GetNumTrackFormats, GetSelectedTrack, SelectTrack
```

<a id="sym-1463087"></a>

## UMediaPlayer::GetNumTrackFormats

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 313 · prototype

```
int32 UMediaPlayer::GetNumTrackFormats(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462652)

Комментарий исходника

```
Get the number of formats of the specified track.

@param TrackType The type of media tracks.
@param TrackIndex The index of the track.
@return Number of formats.
@see GetNumTracks, GetSelectedTrack, SelectTrack
```

<a id="sym-1463088"></a>

## UMediaPlayer::GetPlayerName

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 322 · prototype

```
FName UMediaPlayer::GetPlayerName() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462657)

Комментарий исходника

```
Get the name of the current native media player.

@return Player name, or NAME_None if not available.
@see GetMediaName
```

<a id="sym-1463089"></a>

## UMediaPlayer::GetPlaylist

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 334 · function

```
UMediaPlaylist * UMediaPlayer::GetPlaylist() const
```

AST · строки 334–338

```
336 Вызывает EnsurePlaylist()
337 Возвращает Playlist
```

<a id="sym-1463090"></a>

## UMediaPlayer::GetPlaylistIndex

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 347 · function

```
int32 UMediaPlayer::GetPlaylistIndex() const
```

AST · строки 347–350

```
349 Возвращает PlaylistIndex
```

<a id="sym-1463091"></a>

## UMediaPlayer::GetRate

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 359 · prototype

```
float UMediaPlayer::GetRate() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462658)

Комментарий исходника

```
Get the media's current playback rate.

@return The playback rate.
@see SetRate, SupportsRate
```

<a id="sym-1463092"></a>

## UMediaPlayer::GetSelectedTrack

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 369 · prototype

```
int32 UMediaPlayer::GetSelectedTrack(EMediaPlayerTrack TrackType) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462659)

Комментарий исходника

```
Get the index of the currently selected track of the given type.

@param TrackType The type of track to get.
@return The index of the selected track, or INDEX_NONE if no track is active.
@see GetNumTracks, GetTrackFormat, SelectTrack
```

<a id="sym-1463093"></a>

## UMediaPlayer::GetSupportedRates

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 379 · prototype

```
void UMediaPlayer::GetSupportedRates(TArray<FFloatRange> & OutRates,bool Unthinned) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462660)

Комментарий исходника

```
Get the supported playback rates.

@param Unthinned Whether the rates are for unthinned playback.
@param OutRates Will contain the the ranges of supported rates.
@see SetRate, SupportsRate
```

<a id="sym-1463094"></a>

## UMediaPlayer::GetTime

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 388 · prototype

```
FTimespan UMediaPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462661)

Комментарий исходника

```
Get the media's current playback time.

@return Playback time.
@see GetDuration, Seek
```

<a id="sym-1463095"></a>

## UMediaPlayer::GetDisplayTime

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 397 · prototype

```
FTimespan UMediaPlayer::GetDisplayTime() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462662)

Комментарий исходника

```
Get the media's current playback time as appropriate for display.

@return Playback time.
@see GetDuration, Seek
```

<a id="sym-1463096"></a>

## UMediaPlayer::GetTimeStamp

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 406 · prototype

```
UMediaTimeStampInfo * UMediaPlayer::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462663)

Комментарий исходника

```
Get the media's current playback timestamp.

@return Playback timestamp.
@see GetDuration, Seek
```

<a id="sym-1463097"></a>

## UMediaPlayer::GetDisplayTimeStamp

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 415 · prototype

```
UMediaTimeStampInfo * UMediaPlayer::GetDisplayTimeStamp() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462664)

Комментарий исходника

```
Get the media's current playback timestamp as appropriate for display.

@return Playback timestamp.
@see GetDuration, Seek
```

<a id="sym-1463098"></a>

## UMediaPlayer::GetVideoTimecode

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 428 · prototype

```
TOptional<FTimecode> UMediaPlayer::GetVideoTimecode() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462665)

Комментарий исходника

```
Get the timecode from the video track, if one is available.
If available, the returned value will be the timecode of the sample most recently
sent into the video sink.

@return Most recently delivered video timecode from the video track.

@note Even if timecode is available, the value returned reflects the timecode
      that most recently delivered to the video sink. During a seek operation
      the timecode will be unset.
```

<a id="sym-1463099"></a>

## UMediaPlayer::GetTrackDuration

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 438 · prototype

```
TOptional<FTimespan> UMediaPlayer::GetTrackDuration(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462669)

Комментарий исходника

```
Gets the duration of a specific track, if available.
Availability depends on the media format and player implementation.
If unset only the overall media duration can be used.

@return An optional time span representing the duration.
@see GetDuration
```

<a id="sym-1463100"></a>

## UMediaPlayer::GetTrackDisplayName

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 449 · prototype

```
FText UMediaPlayer::GetTrackDisplayName(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462666)

Комментарий исходника

```
Get the human readable name of the specified track.

@param TrackType The type of track.
@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@return Display name.
@see GetNumTracks, GetTrackLanguage
```

<a id="sym-1463101"></a>

## UMediaPlayer::GetTrackFormat

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 460 · prototype

```
int32 UMediaPlayer::GetTrackFormat(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462667)

Комментарий исходника

```
Get the index of the active format of the specified track type.

@param TrackType The type of track.
@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@return The index of the selected format.
@see GetNumTrackFormats, GetSelectedTrack, SetTrackFormat
```

<a id="sym-1463102"></a>

## UMediaPlayer::GetTrackLanguage

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 471 · prototype

```
FString UMediaPlayer::GetTrackLanguage(EMediaPlayerTrack TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462668)

Комментарий исходника

```
Get the language tag of the specified track.

@param TrackType The type of track.
@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@return Language tag, i.e. "en-US" for English, or "und" for undefined.
@see GetNumTracks, GetTrackDisplayName
```

<a id="sym-1463103"></a>

## UMediaPlayer::GetUrl

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 480 · prototype

```
const FString & UMediaPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462670)

Комментарий исходника

```
Get the URL of the currently loaded media, if any.

@return Media URL, or empty string if no media was loaded.
@see OpenUrl
```

<a id="sym-1463104"></a>

## UMediaPlayer::GetVerticalFieldOfView

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 489 · prototype

```
float UMediaPlayer::GetVerticalFieldOfView() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462671)

Комментарий исходника

```
Get the current vertical field of view (only for 360 videos).

@return Vertical field of view (in Euler degrees), or 0.0 if not available.
@see GetHorizontalFieldOfView, GetViewRotation, SetVerticalFieldOfView
```

<a id="sym-1463105"></a>

## UMediaPlayer::GetVideoTrackAspectRatio

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 500 · prototype

```
float UMediaPlayer::GetVideoTrackAspectRatio(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462672)

Комментарий исходника

```
Get the aspect ratio of the specified video track.

@param TrackIndex Index of the video track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@return Aspect ratio.
@see GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType
```

<a id="sym-1463106"></a>

## UMediaPlayer::GetVideoTrackDimensions

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 511 · prototype

```
FIntPoint UMediaPlayer::GetVideoTrackDimensions(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462673)

Комментарий исходника

```
Get the current dimensions of the specified video track.

@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@return Video dimensions (in pixels).
@see GetVideoTrackAspectRatio, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType
```

<a id="sym-1463107"></a>

## UMediaPlayer::GetVideoTrackFrameRate

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 522 · prototype

```
float UMediaPlayer::GetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462674)

Комментарий исходника

```
Get the frame rate of the specified video track.

@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@return Frame rate (in frames per second).
@see GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRates, GetVideoTrackType, SetVideoTrackFrameRate
```

<a id="sym-1463108"></a>

## UMediaPlayer::GetVideoTrackFrameRates

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 533 · prototype

```
FFloatRange UMediaPlayer::GetVideoTrackFrameRates(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462675)

Комментарий исходника

```
Get the supported range of frame rates of the specified video track.

@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@return Frame rate range (in frames per second).
@see GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackType
```

<a id="sym-1463109"></a>

## UMediaPlayer::GetVideoTrackType

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 544 · prototype

```
FString UMediaPlayer::GetVideoTrackType(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462676)

Комментарий исходника

```
Get the type of the specified video track format.

@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@return Video format type string.
@see GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates
```

<a id="sym-1463110"></a>

## UMediaPlayer::GetViewRotation

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 553 · prototype

```
FRotator UMediaPlayer::GetViewRotation() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462677)

Комментарий исходника

```
Get the current view rotation (only for 360 videos).

@return View rotation, or zero rotator if not available.
@see GetHorizontalFieldOfView, GetVerticalFieldOfView, SetViewRotation
```

<a id="sym-1463111"></a>

## UMediaPlayer::GetTimeDelay

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 562 · prototype

```
FTimespan UMediaPlayer::GetTimeDelay() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462678)

Комментарий исходника

```
Delay of the player's time.

@return Delay added to the player's time used to manually sync multiple sources.
@see SetTimeDelay
```

<a id="sym-1463112"></a>

## UMediaPlayer::HasError

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 575 · prototype

```
bool UMediaPlayer::HasError() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462679)

Комментарий исходника

```
Check whether the player is in an error state.

When the player is in an error state, no further operations are possible.
The current media must be closed, and a new media source must be opened
before the player can be used again. Errors are usually caused by faulty
media files or interrupted network connections.

@see IsReady
```

<a id="sym-1463113"></a>

## UMediaPlayer::IsBuffering

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 584 · prototype

```
bool UMediaPlayer::IsBuffering() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462680)

Комментарий исходника

```
Check whether playback is buffering data.

@return true if looping, false otherwise.
@see IsConnecting, IsLooping, IsPaused, IsPlaying, IsPreparing, IsReady
```

<a id="sym-1463114"></a>

## UMediaPlayer::IsConnecting

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 593 · prototype

```
bool UMediaPlayer::IsConnecting() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462681)

Комментарий исходника

```
Check whether the player is currently connecting to a media source.

@return true if connecting, false otherwise.
@see IsBuffering, IsLooping, IsPaused, IsPlaying, IsPreparing, IsReady
```

<a id="sym-1463115"></a>

## UMediaPlayer::IsLooping

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 602 · prototype

```
bool UMediaPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462682)

Комментарий исходника

```
Check whether playback is looping.

@return true if looping, false otherwise.
@see IsBuffering, IsConnecting, IsPaused, IsPlaying, IsPreparing, IsReady, SetLooping
```

<a id="sym-1463116"></a>

## UMediaPlayer::IsPaused

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 611 · prototype

```
bool UMediaPlayer::IsPaused() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462683)

Комментарий исходника

```
Check whether playback is currently paused.

@return true if playback is paused, false otherwise.
@see CanPause, IsBuffering, IsConnecting, IsLooping, IsPaused, IsPlaying, IsPreparing, IsReady, Pause
```

<a id="sym-1463117"></a>

## UMediaPlayer::IsPlaying

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 620 · prototype

```
bool UMediaPlayer::IsPlaying() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462684)

Комментарий исходника

```
Check whether playback has started.

@return true if playback has started, false otherwise.
@see CanPlay, IsBuffering, IsConnecting, IsLooping, IsPaused, IsPlaying, IsPreparing, IsReady, Play
```

<a id="sym-1463118"></a>

## UMediaPlayer::IsPreparing

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 629 · prototype

```
bool UMediaPlayer::IsPreparing() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462685)

Комментарий исходника

```
Check whether the media is currently opening or buffering.

@return true if playback is being prepared, false otherwise.
@see CanPlay, IsBuffering, IsConnecting, IsLooping, IsPaused, IsPlaying, IsReady, Play
```

<a id="sym-1463119"></a>

## UMediaPlayer::IsClosed

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 637 · prototype

```
bool UMediaPlayer::IsClosed() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462686)

Комментарий исходника

```
Whether media is currently closed.

@return true if media is closed, false otherwise.
```

<a id="sym-1463120"></a>

## UMediaPlayer::IsReady

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 649 · prototype

```
bool UMediaPlayer::IsReady() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462687)

Комментарий исходника

```
Check whether media is ready for playback.

A player is ready for playback if it has a media source opened that
finished preparing and is not in an error state.

@return true if media is ready, false otherwise.
@see HasError, IsBuffering, IsConnecting, IsLooping, IsPaused, IsPlaying, IsPreparing
```

<a id="sym-1463121"></a>

## UMediaPlayer::Next

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 661 · prototype

```
bool UMediaPlayer::Next()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462688)

Комментарий исходника

```
Open the next item in the current play list.

The player will start playing the new media source if it was playing
something previously, otherwise it will only open the media source.

@return true on success, false otherwise.
@see Close, OpenUrl, OpenSource, Play, Previous, SetPlaylist
```

<a id="sym-1463122"></a>

## UMediaPlayer::OpenFile

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 676 · prototype

```
bool UMediaPlayer::OpenFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462689)

Комментарий исходника

```
Opens the specified media file path.

A return value of true indicates that the player will attempt to open
the media, but it may fail to do so later for other reasons, i.e. if
a connection to the media server timed out. Use the OnMediaOpened and
OnMediaOpenFailed delegates to detect if and when the media is ready!

@param FilePath The file path to open.
@return true if the file path will be opened, false otherwise.
@see GetUrl, Close, OpenPlaylist, OpenPlaylistIndex, OpenSource, OpenUrl, Reopen
```

<a id="sym-1463123"></a>

## UMediaPlayer::OpenPlaylist

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 686 · function

```
bool UMediaPlayer::OpenPlaylist(UMediaPlaylist * InPlaylist)
```

Возвращает результат OpenPlaylistIndex с аргументами InPlaylist, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает OpenPlaylistIndex(InPlaylist, 0)
```

<a id="sym-1463124"></a>

## UMediaPlayer::OpenPlaylistIndex

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 700 · prototype

```
bool UMediaPlayer::OpenPlaylistIndex(UMediaPlaylist * InPlaylist,int32 Index)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462690)

Комментарий исходника

```
Open a particular media source in the specified play list.

@param InPlaylist The play list to open.
@param Index The index of the source to open.
@return true if the source will be opened, false otherwise.
@see Close, OpenFile, OpenPlaylist, OpenSource, OpenUrl, Reopen
```

<a id="sym-1463125"></a>

## UMediaPlayer::OpenSource

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 715 · prototype

```
bool UMediaPlayer::OpenSource(UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462693)

Комментарий исходника

```
Open the specified media source.

A return value of true indicates that the player will attempt to open
the media, but it may fail to do so later for other reasons, i.e. if
a connection to the media server timed out. Use the OnMediaOpened and
OnMediaOpenFailed delegates to detect if and when the media is ready!

@param MediaSource The media source to open.
@return true if the source will be opened, false otherwise.
@see Close, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenUrl, Reopen
```

<a id="sym-1463126"></a>

## UMediaPlayer::OpenSourceWithOptions

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 731 · prototype

```
bool UMediaPlayer::OpenSourceWithOptions(UMediaSource * MediaSource,const FMediaPlayerOptions & Options)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462692)

Комментарий исходника

```
Open the specified media source with supplied options applied.

A return value of true indicates that the player will attempt to open
the media, but it may fail to do so later for other reasons, i.e. if
a connection to the media server timed out. Use the OnMediaOpened and
OnMediaOpenFailed delegates to detect if and when the media is ready!

@param MediaSource The media source to open.
@param Options The media player options to apply.
@return true if the source will be opened, false otherwise.
@see Close, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenUrl, Reopen
```

<a id="sym-1463127"></a>

## UMediaPlayer::OpenSourceLatent

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 744 · prototype

```
void UMediaPlayer::OpenSourceLatent(const UObject * WorldContextObject,struct FLatentActionInfo LatentInfo,UMediaSource * MediaSource,const FMediaPlayerOptions & Options,bool & bSuccess)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462743)

Комментарий исходника

```
Open the specified media source with options using a latent action.

A result of true indicates that the player successfully completed all requested operations.

@param MediaSource The media source to open.
@param Options The media player options to apply.
@param bSuccess  All requested operations have completed successfully.
@see Close, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenUrl, Reopen
```

<a id="sym-1463128"></a>

## UMediaPlayer::OpenUrl

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 759 · prototype

```
bool UMediaPlayer::OpenUrl(const FString & Url)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462694)

Комментарий исходника

```
Opens the specified media URL.

A return value of true indicates that the player will attempt to open
the media, but it may fail to do so later for other reasons, i.e. if
a connection to the media server timed out. Use the OnMediaOpened and
OnMediaOpenFailed delegates to detect if and when the media is ready!

@param Url The URL to open.
@return true if the URL will be opened, false otherwise.
@see GetUrl, Close, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenSource, Reopen
```

<a id="sym-1463129"></a>

## UMediaPlayer::Pause

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 770 · prototype

```
bool UMediaPlayer::Pause()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462695)

Комментарий исходника

```
Pauses media playback.

This is the same as setting the playback rate to 0.0.

@return true if playback is being paused, false otherwise.
@see CanPause, Close, Next, Play, Previous, Rewind, Seek
```

<a id="sym-1463130"></a>

## UMediaPlayer::Play

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 781 · prototype

```
bool UMediaPlayer::Play()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462696)

Комментарий исходника

```
Starts media playback.

This is the same as setting the playback rate to 1.0.

@return true if playback is starting, false otherwise.
@see CanPlay, GetRate, Next, Pause, Previous, SetRate
```

<a id="sym-1463131"></a>

## UMediaPlayer::PlayAndSeek

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 787 · prototype

```
void UMediaPlayer::PlayAndSeek()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462697)

Комментарий исходника

```
Starts playback from the media opened event, but can be used elsewhere.
```

<a id="sym-1463132"></a>

## UMediaPlayer::Previous

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 799 · prototype

```
bool UMediaPlayer::Previous()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462698)

Комментарий исходника

```
Open the previous item in the current play list.

The player will start playing the new media source if it was playing
something previously, otherwise it will only open the media source.

@return true on success, false otherwise.
@see Close, Next, OpenUrl, OpenSource, Play, SetPlaylist
```

<a id="sym-1463133"></a>

## UMediaPlayer::Reopen

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 808 · prototype

```
bool UMediaPlayer::Reopen()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462699)

Комментарий исходника

```
Reopens the currently opened media or play list.

@return true if the media will be opened, false otherwise.
@see Close, Open, OpenFile, OpenPlaylist, OpenPlaylistIndex, OpenSource, OpenUrl
```

<a id="sym-1463134"></a>

## UMediaPlayer::Rewind

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 819 · prototype

```
bool UMediaPlayer::Rewind()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462700)

Комментарий исходника

```
Rewinds the media to the beginning.

This is the same as seeking to zero time.

@return true if rewinding, false otherwise.
@see GetTime, Seek
```

<a id="sym-1463135"></a>

## UMediaPlayer::Seek

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 829 · prototype

```
bool UMediaPlayer::Seek(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462701)

Комментарий исходника

```
Seeks to the specified playback time.

@param Time The playback time to set.
@return true on success, false otherwise.
@see GetTime, Rewind
```

<a id="sym-1463136"></a>

## UMediaPlayer::Scrub

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 848 · prototype

```
bool UMediaPlayer::Scrub(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462702)

Комментарий исходника

```
Seeks to the specified playback time as soon as possible.

If the player is currently seeking, the new seek request will be queued
and executed as soon as the current one is completed. It will guarantee that
at least one sample of the previous seek makes it to the sample queue.
if new seek requests are performed in rapid succession (as in scrubbing),
the requests are aggregated and only the most recent request will be performed.
As a result, OnSeekCompleted event is only sent for the request that got performed.

If the player is not currently seeking, Seek will be called immediately.

@param Time The playback time to set.
@return true on success, false otherwise.
@see Seek
```

<a id="sym-1463137"></a>

## UMediaPlayer::SelectTrack

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 863 · prototype

```
bool UMediaPlayer::SelectTrack(EMediaPlayerTrack TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462703)

Комментарий исходника

```
Select the active track of the given type.

The selected track will use its currently active format. Active formats will
be remembered on a per track basis. The first available format is active by
default. To switch the track format, use SetTrackFormat instead.

@param TrackType The type of track to select.
@param TrackIndex The index of the track to select, or INDEX_NONE to deselect.
@return true if the track was selected, false otherwise.
@see GetNumTracks, GetSelectedTrack, SetTrackFormat
```

<a id="sym-1463138"></a>

## UMediaPlayer::SetBlockOnTime

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 874 · prototype

```
void UMediaPlayer::SetBlockOnTime(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462704)

Комментарий исходника

```
Set the time on which to block.

If set, this player will block in TickInput or TickFetch until the video sample
for the specified time are actually available.

@param Time The time to block on, or FTimespan::MinValue to disable.
```

<a id="sym-1463139"></a>

## UMediaPlayer::SetBlockOnTimeRange

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 884 · prototype

```
void UMediaPlayer::SetBlockOnTimeRange(const TRange<FTimespan> & TimeRange)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462705)

Комментарий исходника

```
Set the time range on which to block.

If set, this player will block in TickInput or TickFetch until the video sample
for the specified time are actually available.

@param TimeRange The time range to block on, or empty range to disable.
```

<a id="sym-1463140"></a>

## UMediaPlayer::SetDesiredPlayerName

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 893 · prototype

```
void UMediaPlayer::SetDesiredPlayerName(FName PlayerName)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462706)

Комментарий исходника

```
Set the name of the desired native player.

@param PlayerName The name of the player to set.
@see GetDesiredPlayerName
```

<a id="sym-1463141"></a>

## UMediaPlayer::SetLooping

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 903 · prototype

```
bool UMediaPlayer::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462707)

Комментарий исходника

```
Enables or disables playback looping.

@param Looping Whether playback should be looped.
@return true on success, false otherwise.
@see IsLooping
```

<a id="sym-1463142"></a>

## UMediaPlayer::SetMediaOptions

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 911 · prototype

```
void UMediaPlayer::SetMediaOptions(const UMediaSource * Options)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462708)

Комментарий исходника

```
Sets the media options used by the player.

@param Options Options to pass to the player.
```

<a id="sym-1463143"></a>

## UMediaPlayer::SetRate

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 921 · prototype

```
bool UMediaPlayer::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462709)

Комментарий исходника

```
Changes the media's playback rate.

@param Rate The playback rate to set.
@return true on success, false otherwise.
@see GetRate, SupportsRate
```

<a id="sym-1463144"></a>

## UMediaPlayer::SetNativeVolume

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 935 · prototype

```
bool UMediaPlayer::SetNativeVolume(float Volume)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462710)

Комментарий исходника

```
Set the volume on the native player if not mixing with Sound Wave asset.

The SetNativeVolume can be used to change the audio output volume at runtime. Note that
not all media player plug-ins may support native audio output on all platforms.

@param Volume The volume to set.
@return true on success, false otherwise.
@see NativeAudioOut
```

<a id="sym-1463145"></a>

## UMediaPlayer::SetTrackFormat

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 951 · prototype

```
bool UMediaPlayer::SetTrackFormat(EMediaPlayerTrack TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462711)

Комментарий исходника

```
Set the format on the specified track.

Selecting the format will not switch to the specified track. To switch
tracks, use SelectTrack instead. If the track is already selected, the
format change will be applied immediately.

@param TrackType The type of track to update.
@param TrackIndex The index of the track to update.
@param FormatIndex The index of the format to select (must be valid).
@return true if the track was selected, false otherwise.
@see GetNumTrackFormats, GetNumTracks, GetTrackFormat, SelectTrack
```

<a id="sym-1463146"></a>

## UMediaPlayer::SetVideoTrackFrameRate

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 963 · prototype

```
bool UMediaPlayer::SetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex,float FrameRate)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462712)

Комментарий исходника

```
Set the frame rate of the specified video track.

@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@param FrameRate The frame rate to set (must be in range of format's supported frame rates).
@return true on success, false otherwise.
@see GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType
```

<a id="sym-1463147"></a>

## UMediaPlayer::SetViewField

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 975 · prototype

```
bool UMediaPlayer::SetViewField(float Horizontal,float Vertical,bool Absolute)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462713)

Комментарий исходника

```
Set the field of view (only for 360 videos).

@param Horizontal Horizontal field of view (in Euler degrees).
@param Vertical Vertical field of view (in Euler degrees).
@param Whether the field of view change should be absolute (true) or relative (false).
@return true on success, false otherwise.
@see GetHorizontalFieldOfView, GetVerticalFieldOfView, SetViewRotation
```

<a id="sym-1463148"></a>

## UMediaPlayer::SetViewRotation

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 986 · prototype

```
bool UMediaPlayer::SetViewRotation(const FRotator & Rotation,bool Absolute)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462714)

Комментарий исходника

```
Set the view's rotation (only for 360 videos).

@param Rotation The desired view rotation.
@param Whether the rotation change should be absolute (true) or relative (false).
@return true on success, false otherwise.
@see GetViewRotation, SetViewField
```

<a id="sym-1463149"></a>

## UMediaPlayer::SetTimeDelay

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 998 · prototype

```
void UMediaPlayer::SetTimeDelay(FTimespan TimeDelay)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462715)

Комментарий исходника

```
Delay of the player's time.

This setting can be used to manually sync multiple sources.
Set to 1 seconds, if you would like that Player to play 1 second behind its current time.
If the value is too big, it is possible that the player would not hold that frame for that long.
@return true on success, false otherwise.
@see GetTimeDelay
```

<a id="sym-1463150"></a>

## UMediaPlayer::SupportsRate

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1008 · prototype

```
bool UMediaPlayer::SupportsRate(float Rate,bool Unthinned) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462716)

Комментарий исходника

```
Check whether the specified playback rate is supported.

@param Rate The playback rate to check.
@param Unthinned Whether no frames should be dropped at the given rate.
@see SupportsScrubbing, SupportsSeeking
```

<a id="sym-1463151"></a>

## UMediaPlayer::SupportsScrubbing

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1017 · prototype

```
bool UMediaPlayer::SupportsScrubbing() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462717)

Комментарий исходника

```
Check whether the currently loaded media supports scrubbing.

@return true if scrubbing is supported, false otherwise.
@see SupportsRate, SupportsSeeking
```

<a id="sym-1463152"></a>

## UMediaPlayer::SupportsSeeking

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1026 · prototype

```
bool UMediaPlayer::SupportsSeeking() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462718)

Комментарий исходника

```
Check whether the currently loaded media can jump to a certain position.

@return true if seeking is supported, false otherwise.
@see SupportsRate, SupportsScrubbing
```

<a id="sym-1463153"></a>

## UMediaPlayer::SupportsPlaybackTimeRange

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1130 · prototype

```
bool UMediaPlayer::SupportsPlaybackTimeRange() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462719)

Комментарий исходника

```
Check whether the player supports playing back of range within the media.

@return true if playing back a range is supported, false otherwise.
@see GetPlaybackTimeRange, SetPlaybackTimeRange
```

<a id="sym-1463154"></a>

## UMediaPlayer::GetPlaybackTimeRange

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1156 · prototype

```
TRange<FTimespan> UMediaPlayer::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462720)

Комментарий исходника

```
Returns the current playback range of the media.
If playing back a range is not supported, the range returned will be equal
to [ 0, GetDuration() ).
The media may have an implicit default range provided by the container format
or other means without having called SetPlaybackTimeRange().
The media may have internal time values not starting at 0, which are
conveyed by the range.
Since the range may be only a portion of the media, the duration of the
returned range may be less than the media overall duration returned by
GetDuration().
For live video streams the range may change dynamically as new content
becomes available and old content falls off the timeline.

@param InRangeToGet The type of range to get.
                    `Absolute` returns the media's smallest and largest timeline values.
                      Unless continuously changing in a Live stream this is usually the
                      same as [ 0, GetDuration() ]. The base time does not have to be
                      zero though.
                    `Current` returns the currently set range, which is a subset of the
                      absolute range.
@return The playback range as queried for.
@see SupportsPlaybackTimeRange, SetPlaybackTimeRange, GetDuration
```

<a id="sym-1463155"></a>

## UMediaPlayer::GetPlaybackTimeRange

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1164 · prototype

```
FFloatInterval UMediaPlayer::GetPlaybackTimeRange(EMediaTimeRangeBPType InRangeToGet)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462722)

Комментарий исходника

```
Blueprint accessible version of GetPlaybackTimeRange.
This returns the range truncated into a blueprint usable float interval and should not
be used for live streams as 32 bit floats can not store wallclock times with enough precision.
```

<a id="sym-1463156"></a>

## UMediaPlayer::SetPlaybackTimeRange

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1179 · prototype

```
bool UMediaPlayer::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462721)

Комментарий исходника

```
Sets a new media playback range.
Has an effect only if SupportsPlaybackTimeRange() returns true and the media supports it.
A live stream cannot be constrained to a range.
The range will be clamped if necessary to be within the media's absolute time range.
Changing the time range may trigger an implicit Seek() depending on where the current
playback position is located with regard to the new range.
Unless prevented by the media a playback range can be cleared by passing an empty range.

@param InTimeRange The new playback range to set.
@return true if successful, false otherwise.
@see SupportsPlaybackTimeRange, GetPlaybackTimeRange
```

<a id="sym-1463157"></a>

## UMediaPlayer::SetPlaybackTimeRange

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1187 · prototype

```
bool UMediaPlayer::SetPlaybackTimeRange(FFloatInterval InTimeRange)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462723)

Комментарий исходника

```
Blueprint accessible version of SetPlaybackTimeRange().
The range is set through a blueprint usable float interval which may not have enough
precision to represent the range accurately.
```

<a id="sym-1463158"></a>

## UMediaPlayer::CleanUpBeforeDestroy

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1194 · prototype

```
void UMediaPlayer::CleanUpBeforeDestroy()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462643)

Комментарий исходника

```
Clean up before this object is destroyed. Normally you would not need to call this,
but if you want to clean up resources before garbage collection (e.g. you are in the editor)
then this could be helpful.
```

<a id="sym-1463159"></a>

## UMediaPlayer::GetGuid

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1201 · function

```
const FGuid & UMediaPlayer::GetGuid()
```

Границы Ctags · строки 1201–1204

```
1203 Возвращает PlayerGuid
```

<a id="sym-1463160"></a>

## UMediaPlayer::GetMediaInfo

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1215 · prototype

```
FVariant UMediaPlayer::GetMediaInfo(FName InfoName) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462653)

Комментарий исходника

```
Get information about the media that is playing.
Not all formats support all information.
Some possible common information is in this file,
look for MediaInfoNameSourceNumMips for example.

@param	InfoName		Name of the information we want.
@returns					Requested information, or empty if not available.
```

<a id="sym-1463161"></a>

## UMediaPlayer::GetMediaInfo

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1228 · function

```
bool UMediaPlayer::GetMediaInfo(T & Result,FName InfoName) const
```

AST · строки 1228–1238

```
1230 Объявляет — FVariant Variant = GetMediaInfo(InfoName);
1231 Если (Variant.GetType() == TVariantTraits<T>::GetType())
1233   Записывает в Result значение Variant.GetValue<T>()
1234   Возвращает true
1237 Возвращает false
```

<a id="sym-1463162"></a>

## UMediaPlayer::GetMediaMetadata

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1246 · prototype

```
TSharedPtr<TMap<FString,TArray<TUniquePtr<IMediaMetadataItem>>>,ESPMode::ThreadSafe> UMediaPlayer::GetMediaMetadata() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462654)

Комментарий исходника

```
Get meta data contained in the current stream

@return Map with arrays of IMediaMetaDataItem entries describing any metadata found in the current stream
@note Listen to EMediaEvent::MetadataChanged to catch updates to this data
```

<a id="sym-1463163"></a>

## UMediaPlayer::GetMediaMetadataItems

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1254 · prototype

```
TMap<FString,FMediaMetadataItemsBPT> UMediaPlayer::GetMediaMetadataItems() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462655)

Комментарий исходника

```
This is the blueprint accessible version of the GetMediaMetadata.
@return Map with arrays of FMediaMetaDataItem entries describing any metadata found in the current stream
@note Listen to EMediaEvent::MetadataChanged to catch updates to this data
```

<a id="sym-1463164"></a>

## UMediaPlayer::GetPlayerFacade

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1261 · prototype

```
TSharedRef<FMediaPlayerFacade,ESPMode::ThreadSafe> UMediaPlayer::GetPlayerFacade() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462656)

Комментарий исходника

```
Get the media player facade that manages low-level media players

@return The media player facade.
```

<a id="sym-1463165"></a>

## UMediaPlayer::RegisterWithMediaModule

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1267 · prototype

```
void UMediaPlayer::RegisterWithMediaModule()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462730)

Комментарий исходника

```
Register player with media module to be ticked
```

<a id="sym-1463166"></a>

## UMediaPlayer::UnregisterWithMediaModule

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1272 · prototype

```
void UMediaPlayer::UnregisterWithMediaModule()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462731)

Комментарий исходника

```
When the player goes out of scope, make sure to clean up the clock sink
```

<a id="sym-1463167"></a>

## UMediaPlayer::GetPlaylistRef

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1280 · function

```
UMediaPlaylist & UMediaPlayer::GetPlaylistRef() const
```

Границы Ctags · строки 1280–1284

```
1282 Вызывает EnsurePlaylist()
1283 Возвращает *Playlist
```

<a id="sym-1463168"></a>

## UMediaPlayer::DECLARE_EVENT_OneParam

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1291 · function

```
UMediaPlayer::DECLARE_EVENT_OneParam(UMediaPlayer,FOnMediaEvent,EMediaEvent)
```

Границы Ctags · строки 1291–1295

```
1294 Возвращает MediaEvent
```

<a id="sym-1463169"></a>

## UMediaPlayer::PausePIE

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1303 · prototype

```
void UMediaPlayer::PausePIE()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462724)

Комментарий исходника

```
Called when PIE has been paused.

@see ResumePIE
```

<a id="sym-1463170"></a>

## UMediaPlayer::ResumePIE

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1310 · prototype

```
void UMediaPlayer::ResumePIE()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462725)

Комментарий исходника

```
Called when PIE has been resumed.

@see PausePIE
```

<a id="sym-1463171"></a>

## UMediaPlayer::BeginDestroy

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1317 · prototype

```
void UMediaPlayer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462726)

<a id="sym-1463172"></a>

## UMediaPlayer::GetDesc

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1319 · prototype

```
FString UMediaPlayer::GetDesc()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462727)

<a id="sym-1463173"></a>

## UMediaPlayer::PostDuplicate

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1320 · prototype

```
void UMediaPlayer::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462728)

<a id="sym-1463174"></a>

## UMediaPlayer::PostInitProperties

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1321 · prototype

```
void UMediaPlayer::PostInitProperties()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462729)

<a id="sym-1463175"></a>

## UMediaPlayer::PostLoad

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1322 · prototype

```
void UMediaPlayer::PostLoad()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462732)

<a id="sym-1463176"></a>

## UMediaPlayer::PostEditChangeProperty

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1325 · prototype

```
void UMediaPlayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462733)

<a id="sym-1463177"></a>

## UMediaPlayer::CreateProxyData

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1412 · prototype

```
TSharedPtr<Audio::IProxyData> UMediaPlayer::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462734)

<a id="sym-1463178"></a>

## UMediaPlayer::CanBeInCluster

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1498 · function

```
bool UMediaPlayer::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1498–1498

```
1498 Возвращает false
```

<a id="sym-1463179"></a>

## UMediaPlayer::HandlePlayerMediaEvent

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1501 · prototype

```
void UMediaPlayer::HandlePlayerMediaEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462735)

Комментарий исходника

```
Callback for when a media event occurred in the player.
```

<a id="sym-1463180"></a>

## UMediaPlayer::SetPlaylistInternal

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1504 · prototype

```
void UMediaPlayer::SetPlaylistInternal(UMediaPlaylist * InPlaylist) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462641)

Комментарий исходника

```
Sets the playlist and properly handles cases when this MediaPlayer object is in disregard for GC set
```

<a id="sym-1463181"></a>

## UMediaPlayer::OpenSourceInternal

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1507 · prototype

```
bool UMediaPlayer::OpenSourceInternal(UMediaSource * MediaSource,const FMediaPlayerOptions * Options)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462691)

Комментарий исходника

```
Open media source with the given options.
```

<a id="sym-1463182"></a>

## UMediaPlayer::EnsurePlaylist

Source/Runtime/MediaAssets/Public/MediaPlayer.h, строка 1510 · prototype

```
void UMediaPlayer::EnsurePlaylist() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462640)

Комментарий исходника

```
Ensure internal playlist is created
```

<a id="sym-1463183"></a>

## IMediaPlayerProxyInterface::GetProxyRate

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 35 · prototype

```
float IMediaPlayerProxyInterface::GetProxyRate() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463184"></a>

## IMediaPlayerProxyInterface::SetProxyRate

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 43 · prototype

```
bool IMediaPlayerProxyInterface::SetProxyRate(float Rate)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463185"></a>

## IMediaPlayerProxyInterface::IsExternalControlAllowed

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 50 · prototype

```
bool IMediaPlayerProxyInterface::IsExternalControlAllowed()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463186"></a>

## IMediaPlayerProxyInterface::GetCacheSettings

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 55 · prototype

```
const FMediaSourceCacheSettings & IMediaPlayerProxyInterface::GetCacheSettings() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463187"></a>

## IMediaPlayerProxyInterface::ProxyGetMediaSourceFromIndex

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 60 · prototype

```
UMediaSource * IMediaPlayerProxyInterface::ProxyGetMediaSourceFromIndex(int32 Index) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463188"></a>

## IMediaPlayerProxyInterface::ProxyGetMediaTexture

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 65 · prototype

```
UMediaTexture * IMediaPlayerProxyInterface::ProxyGetMediaTexture(int32 LayerIndex,int32 TextureIndex)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463189"></a>

## IMediaPlayerProxyInterface::ProxyReleaseMediaTexture

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 70 · prototype

```
void IMediaPlayerProxyInterface::ProxyReleaseMediaTexture(int32 LayerIndex,int32 TextureIndex)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463190"></a>

## IMediaPlayerProxyInterface::ProxySetAspectRatio

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 82 · prototype

```
bool IMediaPlayerProxyInterface::ProxySetAspectRatio(UMediaPlayer * InMediaPlayer)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463191"></a>

## IMediaPlayerProxyInterface::ProxySetTextureBlend

Source/Runtime/MediaAssets/Public/MediaPlayerProxyInterface.h, строка 87 · prototype

```
void IMediaPlayerProxyInterface::ProxySetTextureBlend(int32 LayerIndex,int32 TextureIndex,float Blend)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463192"></a>

## UMediaPlaylist::Add

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 39 · prototype

```
bool UMediaPlaylist::Add(UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462747)

Комментарий исходника

```
Add a media source to the play list.

@param MediaSource The media source to append.
@return true if the media source was added, false otherwise.
@see AddFile, AddUrl, Insert, RemoveAll, Remove, Replace
```

<a id="sym-1463193"></a>

## UMediaPlaylist::AddFile

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 49 · prototype

```
bool UMediaPlaylist::AddFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462748)

Комментарий исходника

```
Add a media file path to the play list.

@param FilePath The file path to add.
@return true if the file was added, false otherwise.
@see Add, AddUrl, Insert, RemoveAll, Remove, Replace
```

<a id="sym-1463194"></a>

## UMediaPlaylist::AddUrl

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 59 · prototype

```
bool UMediaPlaylist::AddUrl(const FString & Url)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462749)

Комментарий исходника

```
Add a media URL to the play list.

@param Url The URL to add.
@return true if the URL was added, false otherwise.
@see Add, AddFile, Insert, RemoveAll, Remove, Replace
```

<a id="sym-1463195"></a>

## UMediaPlaylist::Get

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 69 · prototype

```
UMediaSource * UMediaPlaylist::Get(int32 Index)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462750)

Комментарий исходника

```
Get the media source at the specified index.

@param Index The index of the media source to get.
@return The media source, or nullptr if the index doesn't exist.
@see GetNext, GetRandom
```

<a id="sym-1463196"></a>

## UMediaPlaylist::GetNext

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 79 · prototype

```
UMediaSource * UMediaPlaylist::GetNext(int32 & InOutIndex)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462751)

Комментарий исходника

```
Get the next media source in the play list.

@param InOutIndex Index of the current media source (will contain the new index).
@return The media source after the current one, or nullptr if the list is empty.
@see , GetPrevious, GetRandom
```

<a id="sym-1463197"></a>

## UMediaPlaylist::GetPrevious

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 89 · prototype

```
UMediaSource * UMediaPlaylist::GetPrevious(int32 & InOutIndex)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462752)

Комментарий исходника

```
Get the previous media source in the play list.

@param InOutIndex Index of the current media source (will contain the new index).
@return The media source before the current one, or nullptr if the list is empty.
@see , GetNext, GetRandom
```

<a id="sym-1463198"></a>

## UMediaPlaylist::GetRandom

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 99 · prototype

```
UMediaSource * UMediaPlaylist::GetRandom(int32 & OutIndex)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462753)

Комментарий исходника

```
Get a random media source in the play list.

@param OutIndex Will contain the index of the returned media source.
@return The random media source, or nullptr if the list is empty.
@see Get, GetNext, GetPrevious
```

<a id="sym-1463199"></a>

## UMediaPlaylist::Insert

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 109 · prototype

```
void UMediaPlaylist::Insert(UMediaSource * MediaSource,int32 Index)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462754)

Комментарий исходника

```
Insert a media source into the play list at the given position.

@param MediaSource The media source to insert.
@param Index The index to insert into.
@see Add, Remove, RemoveAll, Replace
```

<a id="sym-1463200"></a>

## UMediaPlaylist::Num

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 117 · function

```
int32 UMediaPlaylist::Num()
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает Items.Num()
```

<a id="sym-1463201"></a>

## UMediaPlaylist::Remove

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 130 · prototype

```
bool UMediaPlaylist::Remove(UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462755)

Комментарий исходника

```
Remove all occurrences of the given media source in the play list.

@param MediaSource The media source to remove.
@return true if the media source was removed, false otherwise.
@see Add, Insert, Remove, Replace
```

<a id="sym-1463202"></a>

## UMediaPlaylist::RemoveAt

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 140 · prototype

```
bool UMediaPlaylist::RemoveAt(int32 Index)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462756)

Комментарий исходника

```
Remove the media source at the specified position.

@param Index The index of the media source to remove.
@return true if the media source was removed, false otherwise.
@see Add, Insert, RemoveAll, Replace
```

<a id="sym-1463203"></a>

## UMediaPlaylist::Replace

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 151 · prototype

```
bool UMediaPlaylist::Replace(int32 Index,UMediaSource * Replacement)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462757)

Комментарий исходника

```
Replace the media source at the specified position.

@param Index The index of the media source to replace.
@param Replacement The replacement media source.
@return true if the media source was replaced, false otherwise.
@see Add, Insert, RemoveAll, RemoveAt
```

<a id="sym-1463204"></a>

## UMediaPlaylist::CanBeInCluster

Source/Runtime/MediaAssets/Public/MediaPlaylist.h, строка 159 · function

```
bool UMediaPlaylist::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–159

```
159 Возвращает false
```

<a id="sym-1463205"></a>

## FMediaSoundComponentSpectralData::GENERATED_USTRUCT_BODY

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 60 · prototype

```
FMediaSoundComponentSpectralData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1463206"></a>

## FMediaSoundGenerator::FMediaSoundGenerator

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 97 · prototype

```
FMediaSoundGenerator::FMediaSoundGenerator(FSoundGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462761)

<a id="sym-1463207"></a>

## FMediaSoundGenerator::~FMediaSoundGenerator

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 99 · prototype

```
FMediaSoundGenerator::~FMediaSoundGenerator()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462762)

<a id="sym-1463208"></a>

## FMediaSoundGenerator::OnEndGenerate

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 101 · prototype

```
void FMediaSoundGenerator::OnEndGenerate()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462763)

<a id="sym-1463209"></a>

## FMediaSoundGenerator::OnGenerateAudio

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 103 · prototype

```
int32 FMediaSoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462790)

<a id="sym-1463210"></a>

## FMediaSoundGenerator::SetCachedData

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 105 · prototype

```
void FMediaSoundGenerator::SetCachedData(float InCachedRate,const FTimespan & InCachedTime)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462764)

<a id="sym-1463211"></a>

## FMediaSoundGenerator::SetLastPlaySampleTime

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 106 · prototype

```
void FMediaSoundGenerator::SetLastPlaySampleTime(const FTimespan & InLastPlaySampleTime)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462765)

<a id="sym-1463212"></a>

## FMediaSoundGenerator::SetEnableSpectralAnalysis

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 108 · prototype

```
void FMediaSoundGenerator::SetEnableSpectralAnalysis(bool bInSpectralAnlaysisEnabled)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462766)

<a id="sym-1463213"></a>

## FMediaSoundGenerator::SetEnableEnvelopeFollowing

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 109 · prototype

```
void FMediaSoundGenerator::SetEnableEnvelopeFollowing(bool bInEnvelopeFollowingEnabled)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462767)

<a id="sym-1463214"></a>

## FMediaSoundGenerator::SetSpectrumAnalyzerSettings

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 111 · prototype

```
void FMediaSoundGenerator::SetSpectrumAnalyzerSettings(Audio::FSpectrumAnalyzerSettings::EFFTSize InFFTSize,const TArray<float> & InFrequenciesToAnalyze)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462768)

<a id="sym-1463215"></a>

## FMediaSoundGenerator::SetEnvelopeFollowingSettings

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 112 · prototype

```
void FMediaSoundGenerator::SetEnvelopeFollowingSettings(int32 InAttackTimeMsec,int32 InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462769)

<a id="sym-1463216"></a>

## FMediaSoundGenerator::SetSampleQueue

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 114 · prototype

```
void FMediaSoundGenerator::SetSampleQueue(TSharedPtr<FMediaAudioSampleQueue,ESPMode::ThreadSafe> & InSampleQueue)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462770)

<a id="sym-1463217"></a>

## FMediaSoundGenerator::GetSpectralData

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 116 · prototype

```
TArray<FMediaSoundComponentSpectralData> FMediaSoundGenerator::GetSpectralData() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462771)

<a id="sym-1463218"></a>

## FMediaSoundGenerator::GetNormalizedSpectralData

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 117 · prototype

```
TArray<FMediaSoundComponentSpectralData> FMediaSoundGenerator::GetNormalizedSpectralData() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462772)

<a id="sym-1463219"></a>

## FMediaSoundGenerator::GetCurrentEnvelopeValue

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 118 · function

```
float FMediaSoundGenerator::GetCurrentEnvelopeValue() const
```

AST · строки 118–118

```
118 Возвращает CurrentEnvelopeValue
```

<a id="sym-1463220"></a>

## FMediaSoundGenerator::GetLastPlayTime

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 120 · function

```
FTimespan FMediaSoundGenerator::GetLastPlayTime() const
```

Возвращает результат LastPlaySampleTime.Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает LastPlaySampleTime.Load()
```

<a id="sym-1463221"></a>

## UMediaSoundComponent::UMediaSoundComponent

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 193 · prototype

```
UMediaSoundComponent::UMediaSoundComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462773)

Комментарий исходника

```
Create and initialize a new instance.

@param ObjectInitializer Initialization parameters.
```

<a id="sym-1463222"></a>

## UMediaSoundComponent::~UMediaSoundComponent

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 196 · prototype

```
UMediaSoundComponent::~UMediaSoundComponent()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462774)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1463223"></a>

## UMediaSoundComponent::BP_GetAttenuationSettingsToApply

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 207 · prototype

```
bool UMediaSoundComponent::BP_GetAttenuationSettingsToApply(FSoundAttenuationSettings & OutAttenuationSettings)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462775)

Комментарий исходника

```
Get the attenuation settings based on the current component settings.

@param OutAttenuationSettings Will contain the attenuation settings, if available.
@return true if attenuation settings were returned, false if attenuation is disabled.
```

<a id="sym-1463224"></a>

## UMediaSoundComponent::GetMediaPlayer

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 216 · prototype

```
UMediaPlayer * UMediaSoundComponent::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462776)

Комментарий исходника

```
Get the media player that provides the audio samples.

@return The component's media player, or nullptr if not set.
@see SetMediaPlayer
```

<a id="sym-1463225"></a>

## UMediaSoundComponent::GetSoundClass

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 218 · function

```
USoundClass * UMediaSoundComponent::GetSoundClass()
```

AST · строки 218–239

```
220 Если (SoundClass)
222   Возвращает SoundClass
225 Если (const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>())
227   Если (USoundClass* DefaultSoundClass = AudioSettings->GetDefaultMediaSoundClass())
229     Возвращает DefaultSoundClass
232   Если (USoundClass* DefaultSoundClass = AudioSettings->GetDefaultSoundClass())
234     Возвращает DefaultSoundClass
238 Возвращает nullptr
```

<a id="sym-1463226"></a>

## UMediaSoundComponent::SetMediaPlayer

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 248 · prototype

```
void UMediaSoundComponent::SetMediaPlayer(UMediaPlayer * NewMediaPlayer)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462777)

Комментарий исходника

```
Set the media player that provides the audio samples.

@param NewMediaPlayer The player to set.
@see GetMediaPlayer
```

<a id="sym-1463227"></a>

## UMediaSoundComponent::SetEnableSpectralAnalysis

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 252 · prototype

```
void UMediaSoundComponent::SetEnableSpectralAnalysis(bool bInSpectralAnalysisEnabled)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462791)

Комментарий исходника

```
Turns on spectral analysis of the audio generated in the media sound component.
```

<a id="sym-1463228"></a>

## UMediaSoundComponent::SetSpectralAnalysisSettings

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 256 · prototype

```
void UMediaSoundComponent::SetSpectralAnalysisSettings(TArray<float> InFrequenciesToAnalyze,EMediaSoundComponentFFTSize InFFTSize=EMediaSoundComponentFFTSize::Medium_512)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462792)

Комментарий исходника

```
Sets the settings to use for spectral analysis.
```

<a id="sym-1463229"></a>

## UMediaSoundComponent::GetSpectralData

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 260 · prototype

```
TArray<FMediaSoundComponentSpectralData> UMediaSoundComponent::GetSpectralData()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462793)

Комментарий исходника

```
Retrieves the spectral data if spectral analysis is enabled.
```

<a id="sym-1463230"></a>

## UMediaSoundComponent::GetNormalizedSpectralData

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 264 · prototype

```
TArray<FMediaSoundComponentSpectralData> UMediaSoundComponent::GetNormalizedSpectralData()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462794)

Комментарий исходника

```
Retrieves and normalizes the spectral data if spectral analysis is enabled.
```

<a id="sym-1463231"></a>

## UMediaSoundComponent::SetEnableEnvelopeFollowing

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 268 · prototype

```
void UMediaSoundComponent::SetEnableEnvelopeFollowing(bool bInEnvelopeFollowing)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462795)

Комментарий исходника

```
Turns on amplitude envelope following the audio in the media sound component.
```

<a id="sym-1463232"></a>

## UMediaSoundComponent::SetEnvelopeFollowingsettings

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 272 · prototype

```
void UMediaSoundComponent::SetEnvelopeFollowingsettings(int32 AttackTimeMsec,int32 ReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462796)

Комментарий исходника

```
Sets the envelope attack and release times (in ms).
```

<a id="sym-1463233"></a>

## UMediaSoundComponent::GetEnvelopeValue

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 276 · prototype

```
float UMediaSoundComponent::GetEnvelopeValue() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462797)

Комментарий исходника

```
Retrieves the current amplitude envelope.
```

<a id="sym-1463234"></a>

## UMediaSoundComponent::AddClockSink

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 281 · prototype

```
void UMediaSoundComponent::AddClockSink()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462798)

Комментарий исходника

```
Adds a clock sink so this can be ticked without the world.
```

<a id="sym-1463235"></a>

## UMediaSoundComponent::RemoveClockSink

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 284 · prototype

```
void UMediaSoundComponent::RemoveClockSink()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462799)

Комментарий исходника

```
Removes the clock sink.
```

<a id="sym-1463236"></a>

## UMediaSoundComponent::UpdatePlayer

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 286 · prototype

```
void UMediaSoundComponent::UpdatePlayer()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462779)

<a id="sym-1463237"></a>

## UMediaSoundComponent::SetDefaultMediaPlayer

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 295 · prototype

```
void UMediaSoundComponent::SetDefaultMediaPlayer(UMediaPlayer * NewMediaPlayer)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462778)

Комментарий исходника

```
Set the component's default media player property.

@param NewMediaPlayer The player to set.
@see SetMediaPlayer
```

<a id="sym-1463238"></a>

## UMediaSoundComponent::CollectAttenuationShapesForVisualization

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 302 · prototype

```
void UMediaSoundComponent::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,FBaseAttenuationSettings::AttenuationShapeDetails> & ShapeDetailsMap) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462780)

<a id="sym-1463239"></a>

## UMediaSoundComponent::OnRegister

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 308 · prototype

```
void UMediaSoundComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462781)

<a id="sym-1463240"></a>

## UMediaSoundComponent::OnUnregister

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 309 · prototype

```
void UMediaSoundComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462782)

<a id="sym-1463241"></a>

## UMediaSoundComponent::TickComponent

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 310 · prototype

```
void UMediaSoundComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462783)

<a id="sym-1463242"></a>

## UMediaSoundComponent::Activate

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 316 · prototype

```
void UMediaSoundComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462784)

<a id="sym-1463243"></a>

## UMediaSoundComponent::Deactivate

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 317 · prototype

```
void UMediaSoundComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462785)

<a id="sym-1463244"></a>

## UMediaSoundComponent::PostLoad

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 322 · prototype

```
void UMediaSoundComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462786)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1463245"></a>

## UMediaSoundComponent::PostEditChangeProperty

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 325 · prototype

```
void UMediaSoundComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462787)

<a id="sym-1463246"></a>

## UMediaSoundComponent::GetSelectedAttenuationSettings

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 335 · prototype

```
const FSoundAttenuationSettings * UMediaSoundComponent::GetSelectedAttenuationSettings() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462800)

Комментарий исходника

```
Get the attenuation settings based on the current component settings.

@return Attenuation settings, or nullptr if attenuation is disabled.
```

<a id="sym-1463247"></a>

## UMediaSoundComponent::Init

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 341 · prototype

```
bool UMediaSoundComponent::Init(int32 & SampleRate)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462788)

<a id="sym-1463248"></a>

## UMediaSoundComponent::CreateSoundGenerator

Source/Runtime/MediaAssets/Public/MediaSoundComponent.h, строка 343 · prototype

```
ISoundGeneratorPtr UMediaSoundComponent::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462789)

<a id="sym-1463249"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(UMediaSource *,FMediaSourceSpawnDelegate,const FString &,UObject *)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (UMediaSource *,FMediaSourceSpawnDelegate,const FString &,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1463250"></a>

## UMediaSource::GetUrl

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 57 · prototype

```
FString UMediaSource::GetUrl() const
```

Явное объявление · строки 57–57

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1463251"></a>

## UMediaSource::Validate

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 65 · prototype

```
bool UMediaSource::Validate() const
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1463252"></a>

## UMediaSource::GenerateThumbnail

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 72 · prototype

```
void UMediaSource::GenerateThumbnail()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462801)

Комментарий исходника

```
Starts the process to generate a thumbnail.
```

<a id="sym-1463253"></a>

## UMediaSource::GetThumbnail

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 77 · function

```
UTexture * UMediaSource::GetThumbnail() const
```

AST · строки 77–77

```
77 Возвращает ThumbnailImage
```

<a id="sym-1463254"></a>

## UMediaSource::SetThumbnail

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 82 · function

```
void UMediaSource::SetThumbnail(UTexture * InTexture)
```

Выполняет присваивание ThumbnailImage из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в ThumbnailImage значение InTexture
```

<a id="sym-1463255"></a>

## UMediaSource::GetDescriptionString

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 85 · function

```
FString UMediaSource::GetDescriptionString() const
```

Возвращает результат GetUrl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает GetUrl()
```

<a id="sym-1463256"></a>

## UMediaSource::GetDetailsPanelInfoElements

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 93 · prototype

```
void UMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462802)

Комментарий исходника

```
Gets a list of text containing the media source's configuration and description for UI purposes
@param OutInfoElements A list of elements, where an element is constructed from a group, a label, and a value
```

<a id="sym-1463257"></a>

## UMediaSource::RegisterSpawnFromFileExtension

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 104 · prototype

```
void UMediaSource::RegisterSpawnFromFileExtension(const FString & Extension,FMediaSourceSpawnDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462803)

Комментарий исходника

```
Call this to register a callback when someone calls SpawnMediaSourceForString.
This lets you spawn a media source if the file extension matches what you want.

@param Extension		File extension to match. This is case insensitive.
@param InDelegate	This will get called if the Url passed into GetMediaSourceForUrl
					matches Extension.
```

<a id="sym-1463258"></a>

## UMediaSource::UnregisterSpawnFromFileExtension

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 111 · prototype

```
void UMediaSource::UnregisterSpawnFromFileExtension(const FString & Extension)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462804)

Комментарий исходника

```
Call this to unregister a callback set with RegisterSpawnFromFileExtension.

@param Extension		File extension that the callack was registered with.
```

<a id="sym-1463259"></a>

## UMediaSource::SpawnMediaSourceForString

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 120 · prototype

```
UMediaSource * UMediaSource::SpawnMediaSourceForString(const FString & MediaPath,UObject * Outer)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462805)

Комментарий исходника

```
Call this to try and create a media source appropriate for the media.

@param MediaPath		Can be a file location or a Url.
@param Outer			Outer to use for this object.
@return				Media source or nullptr if none are appropriate.
```

<a id="sym-1463260"></a>

## UMediaSource::BeginDestroy

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 124 · prototype

```
void UMediaSource::BeginDestroy()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462807)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1463261"></a>

## UMediaSource::GetDesiredPlayerName

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 128 · prototype

```
FName UMediaSource::GetDesiredPlayerName() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462808)

<a id="sym-1463262"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 129 · prototype

```
bool UMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462809)

<a id="sym-1463263"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 130 · prototype

```
double UMediaSource::GetMediaOption(const FName & Key,double DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462810)

<a id="sym-1463264"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 131 · prototype

```
int64 UMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462811)

<a id="sym-1463265"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 132 · prototype

```
FString UMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462812)

<a id="sym-1463266"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 133 · prototype

```
FText UMediaSource::GetMediaOption(const FName & Key,const FText & DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462813)

<a id="sym-1463267"></a>

## UMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 134 · prototype

```
TSharedPtr<FDataContainer,ESPMode::ThreadSafe> UMediaSource::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1463268"></a>

## UMediaSource::HasMediaOption

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 135 · prototype

```
bool UMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462815)

<a id="sym-1463269"></a>

## UMediaSource::ToUObject

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 136 · prototype

```
const UObject * UMediaSource::ToUObject() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462816)

<a id="sym-1463270"></a>

## UMediaSource::SetMediaOptionBool

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 140 · prototype

```
void UMediaSource::SetMediaOptionBool(const FName & Key,bool Value)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462817)

Комментарий исходника

```
Set a boolean parameter to pass to the player.
```

<a id="sym-1463271"></a>

## UMediaSource::SetMediaOptionFloat

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 143 · prototype

```
void UMediaSource::SetMediaOptionFloat(const FName & Key,float Value)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462818)

Комментарий исходника

```
Set a float parameter to pass to the player.
```

<a id="sym-1463272"></a>

## UMediaSource::SetMediaOptionDouble

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 145 · prototype

```
void UMediaSource::SetMediaOptionDouble(const FName & Key,double Value)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462819)

Комментарий исходника

```
Set a double parameter to pass to the player.
```

<a id="sym-1463273"></a>

## UMediaSource::SetMediaOptionInt64

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 148 · prototype

```
void UMediaSource::SetMediaOptionInt64(const FName & Key,int64 Value)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462820)

Комментарий исходника

```
Set an integer64 parameter to pass to the player.
```

<a id="sym-1463274"></a>

## UMediaSource::SetMediaOptionString

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 151 · prototype

```
void UMediaSource::SetMediaOptionString(const FName & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462821)

Комментарий исходника

```
Set a string parameter to pass to the player.
```

<a id="sym-1463275"></a>

## UMediaSource::GetMediaOptionDefault

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 161 · prototype

```
const FVariant * UMediaSource::GetMediaOptionDefault(const FName & Key) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462822)

Комментарий исходника

```
Get the media option specified by the Key as a Variant.
Returns nullptr if the Key does not exist.
```

<a id="sym-1463276"></a>

## UMediaSource::SetMediaOption

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 166 · prototype

```
void UMediaSource::SetMediaOption(const FName & Key,FVariant & Value)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462823)

Комментарий исходника

```
Sets the media option specified by Key to the supplied Variant.
```

<a id="sym-1463277"></a>

## UMediaSource::GetSpawnFromFileExtensionDelegates

Source/Runtime/MediaAssets/Public/MediaSource.h, строка 171 · prototype

```
TMap<FString,FMediaSourceSpawnDelegate> & UMediaSource::GetSpawnFromFileExtensionDelegates()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462806)

Комментарий исходника

```
Get a mapping of file extensions to spawn delegates.
```

<a id="sym-1463278"></a>

## FMediaSourceCacheSettings::GENERATED_USTRUCT_BODY

Source/Runtime/MediaAssets/Public/MediaSourceOptions.h, строка 23 · prototype

```
FMediaSourceCacheSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1463279"></a>

## FMediaSourceCacheSettings::operator ==

Source/Runtime/MediaAssets/Public/MediaSourceOptions.h, строка 41 · function

```
bool FMediaSourceCacheSettings::operator ==(const FMediaSourceCacheSettings & Other) const
```

AST · строки 41–44

```
43 Возвращает (Other.bOverride == bOverride) && FMath::IsNearlyEqual(Other.TimeToLookAhead, TimeToLookAhead)
```

<a id="sym-1463280"></a>

## FMediaSourceCacheSettings::operator !=

Source/Runtime/MediaAssets/Public/MediaSourceOptions.h, строка 46 · function

```
bool FMediaSourceCacheSettings::operator !=(const FMediaSourceCacheSettings & Other) const
```

AST · строки 46–49

```
48 Возвращает !(*this == Other)
```

<a id="sym-1463281"></a>

## IMediaSourceRendererInterface::Open

Source/Runtime/MediaAssets/Public/MediaSourceRendererInterface.h, строка 33 · prototype

```
UMediaTexture * IMediaSourceRendererInterface::Open(UMediaSource * InMediaSource)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463282"></a>

## UMediaTexture::GetAspectRatio

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 106 · prototype

```
float UMediaTexture::GetAspectRatio() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462829)

Комментарий исходника

```
Gets the current aspect ratio of the texture.

@return Texture aspect ratio.
@see GetHeight, GetWidth
```

<a id="sym-1463283"></a>

## UMediaTexture::GetHeight

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 115 · prototype

```
int32 UMediaTexture::GetHeight() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462830)

Комментарий исходника

```
Gets the current height of the texture.

@return Texture height (in pixels).
@see GetAspectRatio, GetWidth
```

<a id="sym-1463284"></a>

## UMediaTexture::GetWidth

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 124 · prototype

```
int32 UMediaTexture::GetWidth() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462832)

Комментарий исходника

```
Gets the current width of the texture.

@return Texture width (in pixels).
@see GetAspectRatio, GetHeight
```

<a id="sym-1463285"></a>

## UMediaTexture::GetTextureNumMips

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 132 · prototype

```
int32 UMediaTexture::GetTextureNumMips() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462833)

Комментарий исходника

```
Gets the current numbe of mips of the texture.

@return Number of mips.
```

<a id="sym-1463286"></a>

## UMediaTexture::GetMediaPlayer

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 141 · prototype

```
UMediaPlayer * UMediaTexture::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462831)

Комментарий исходника

```
Get the media player that provides the video samples.

@return The texture's media player, or nullptr if not set.
@see SetMediaPlayer
```

<a id="sym-1463287"></a>

## UMediaTexture::SetMediaPlayer

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 150 · prototype

```
void UMediaTexture::SetMediaPlayer(UMediaPlayer * NewMediaPlayer)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462834)

Комментарий исходника

```
Set the media player that provides the video samples.

@param NewMediaPlayer The player to set.
@see GetMediaPlayer
```

<a id="sym-1463288"></a>

## UMediaTexture::SetMediaPlayer

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 160 · prototype

```
void UMediaTexture::SetMediaPlayer(UMediaPlayer * NewMediaPlayer,TSharedPtr<FMediaTextureSampleQueue> InSampleQueue)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462835)

Комментарий исходника

```
Set the media player that provides the video samples and optionally the sample queue
that receives them. If no sample queue is provided, the media texture creates a new one internally.

@param NewMediaPlayer The player to set.
@param InSampleQueue Provide an optional sample queue to use instead of creating a new one.
@see GetMediaPlayer
```

<a id="sym-1463289"></a>

## UMediaTexture::UpdateResource

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 168 · function

```
void UMediaTexture::UpdateResource()
```

Передаёт управление UpdateResourceWithParams с аргументами EUpdateResourceFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает UpdateResourceWithParams(EUpdateResourceFlags::None)
```

<a id="sym-1463290"></a>

## UMediaTexture::CacheNextAvailableSampleTime

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 174 · prototype

```
void UMediaTexture::CacheNextAvailableSampleTime(FTimespan InNextSampleTime)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462836)

Комментарий исходника

```
Caches the next available sample time from the queue when last rendering was made
@see GetNextSampleTime
```

<a id="sym-1463291"></a>

## UMediaTexture::GetNextSampleTime

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 182 · prototype

```
FTimespan UMediaTexture::GetNextSampleTime() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462858)

Комментарий исходника

```
Gets the next sample Time. Only valid if GetAvailableSampleCount is greater than 0
@note This value is cached when last render command was executed to keep single consumer requirements.
@return FTimespan of the next sample or FTimespan::MinValue if no sample was available in the queue.
@see GetAvailableSampleCount, CacheNextAvailableSampleTime
```

<a id="sym-1463292"></a>

## UMediaTexture::GetAvailableSampleCount

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 188 · prototype

```
int32 UMediaTexture::GetAvailableSampleCount() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462859)

Комментарий исходника

```
Gets the number of samples that are available
@return The number of samples in the queue
```

<a id="sym-1463293"></a>

## UMediaTexture::SetDefaultMediaPlayer

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 198 · prototype

```
void UMediaTexture::SetDefaultMediaPlayer(UMediaPlayer * NewMediaPlayer)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462837)

Комментарий исходника

```
Set the texture's default media player property.

@param NewMediaPlayer The player to set.
@see SetMediaPlayer
```

<a id="sym-1463294"></a>

## UMediaTexture::GetCurrentAspectRatio

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 206 · prototype

```
float UMediaTexture::GetCurrentAspectRatio() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462860)

Комментарий исходника

```
Get current aspect ratio of presented frame.
@return Aspect ratio of current frame
```

<a id="sym-1463295"></a>

## UMediaTexture::GetCurrentOrientation

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 212 · prototype

```
MediaTextureOrientation UMediaTexture::GetCurrentOrientation() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462861)

Комментарий исходника

```
Get current orientation of presented frame.
@return Orientation of current frame
```

<a id="sym-1463296"></a>

## UMediaTexture::GetMipMapBias

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 218 · prototype

```
float UMediaTexture::GetMipMapBias() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462862)

Комментарий исходника

```
Get the texture's mip-map bias, clamped to a legal range.
@return Mip-map bias value
```

<a id="sym-1463297"></a>

## UMediaTexture::SetMipMapBias

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 226 · prototype

```
void UMediaTexture::SetMipMapBias(float InMipMapBias)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462863)

Комментарий исходника

```
Set texture's mip-map bias, for use by the texture resource sampler.
Note: UpdateResource() should be called afterwards and the material should be notified.

@param InMipMapBias Bias value.
```

<a id="sym-1463298"></a>

## UMediaTexture::SetColorSpaceOverride

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 231 · function

```
void UMediaTexture::SetColorSpaceOverride(UE::Color::EColorSpace InColorspaceOverride)
```

Выполняет присваивание ColorspaceOverride из InColorspaceOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–234

```
233 Записывает в ColorspaceOverride значение InColorspaceOverride
```

<a id="sym-1463299"></a>

## UMediaTexture::JustInTimeRender

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 237 · prototype

```
void UMediaTexture::JustInTimeRender()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462855)

Комментарий исходника

```
Renders this media texture. Only has an effect if its RenderMode is ERenderMode::JustInTime
```

<a id="sym-1463300"></a>

## UMediaTexture::SetRenderMode

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 240 · function

```
void UMediaTexture::SetRenderMode(ERenderMode InRenderMode)
```

Выполняет присваивание RenderMode из InRenderMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–243

```
242 Записывает в RenderMode значение InRenderMode
```

<a id="sym-1463301"></a>

## UMediaTexture::GetRenderMode

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 246 · function

```
ERenderMode UMediaTexture::GetRenderMode()
```

AST · строки 246–249

```
248 Возвращает RenderMode
```

<a id="sym-1463302"></a>

## UMediaTexture::BeginDestroy

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 255 · prototype

```
void UMediaTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462845)

<a id="sym-1463303"></a>

## UMediaTexture::CreateResource

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 256 · prototype

```
FTextureResource * UMediaTexture::CreateResource()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462838)

<a id="sym-1463304"></a>

## UMediaTexture::GetMaterialType

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 257 · prototype

```
EMaterialValueType UMediaTexture::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462839)

<a id="sym-1463305"></a>

## UMediaTexture::GetSurfaceWidth

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 258 · prototype

```
float UMediaTexture::GetSurfaceWidth() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462840)

<a id="sym-1463306"></a>

## UMediaTexture::GetSurfaceHeight

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 259 · prototype

```
float UMediaTexture::GetSurfaceHeight() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462841)

<a id="sym-1463307"></a>

## UMediaTexture::GetSurfaceDepth

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 260 · function

```
float UMediaTexture::GetSurfaceDepth() const
```

AST · строки 260–260

```
260 Возвращает 0
```

<a id="sym-1463308"></a>

## UMediaTexture::GetSurfaceArraySize

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 261 · function

```
uint32 UMediaTexture::GetSurfaceArraySize() const
```

AST · строки 261–261

```
261 Возвращает 0
```

<a id="sym-1463309"></a>

## UMediaTexture::GetExternalTextureGuid

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 262 · prototype

```
FGuid UMediaTexture::GetExternalTextureGuid() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462842)

<a id="sym-1463310"></a>

## UMediaTexture::SetRenderedExternalTextureGuid

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 263 · prototype

```
void UMediaTexture::SetRenderedExternalTextureGuid(const FGuid & InNewGuid)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462843)

<a id="sym-1463311"></a>

## UMediaTexture::GetTextureClass

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 264 · function

```
ETextureClass UMediaTexture::GetTextureClass() const
```

AST · строки 264–264

```
264 Возвращает ETextureClass::Other2DNoSource
```

<a id="sym-1463312"></a>

## UMediaTexture::CalcTextureMemorySizeEnum

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 265 · prototype

```
uint32 UMediaTexture::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462844)

<a id="sym-1463313"></a>

## UMediaTexture::HasRuntimeVariableSRGB

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 266 · function

```
bool UMediaTexture::HasRuntimeVariableSRGB() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 266–266

```
266 Возвращает true
```

<a id="sym-1463314"></a>

## UMediaTexture::GetDesc

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 272 · prototype

```
FString UMediaTexture::GetDesc()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462847)

<a id="sym-1463315"></a>

## UMediaTexture::GetResourceSizeEx

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 273 · prototype

```
void UMediaTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462848)

<a id="sym-1463316"></a>

## UMediaTexture::PostInitProperties

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 274 · prototype

```
void UMediaTexture::PostInitProperties()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462849)

<a id="sym-1463317"></a>

## UMediaTexture::PostLoad

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 275 · prototype

```
void UMediaTexture::PostLoad()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462850)

<a id="sym-1463318"></a>

## UMediaTexture::IsPostLoadThreadSafe

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 276 · prototype

```
bool UMediaTexture::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462851)

<a id="sym-1463319"></a>

## UMediaTexture::PostEditChangeProperty

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 279 · prototype

```
void UMediaTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462852)

<a id="sym-1463320"></a>

## UMediaTexture::TickResource

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 289 · prototype

```
void UMediaTexture::TickResource(FTimespan Timecode)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462853)

Комментарий исходника

```
Tick the texture resource.

@param Timecode The current timecode.
```

<a id="sym-1463321"></a>

## UMediaTexture::UpdatePlayerAndQueue

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 295 · prototype

```
void UMediaTexture::UpdatePlayerAndQueue(TSharedPtr<FMediaTextureSampleQueue> InSampleQueue=nullptr)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462857)

Комментарий исходника

```
Update the video sample queue, if necessary.
@param InSampleQueue Optional sample queue to use.
```

<a id="sym-1463322"></a>

## UMediaTexture::UpdateSampleInfo

Source/Runtime/MediaAssets/Public/MediaTexture.h, строка 298 · prototype

```
void UMediaTexture::UpdateSampleInfo(const TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462856)

Комментарий исходника

```
Update sample info
```

<a id="sym-1463323"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMediaTextureTrackerObjectsChanged,TObjectPtr<UMediaTexture>,const FMediaTextureTrackerObjectPtr &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMediaTextureTrackerObjectsChanged,TObjectPtr<UMediaTexture>,const FMediaTextureTrackerObjectPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1463324"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 40 · prototype

```
ENUM_CLASS_FLAGS(EMediaTextureTargetViewResolution)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1463325"></a>

## FMediaTextureTracker::Get

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 75 · prototype

```
FMediaTextureTracker & FMediaTextureTracker::Get()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462864)

Комментарий исходника

```
Access engine from here.

@return Engine.
```

<a id="sym-1463326"></a>

## FMediaTextureTracker::~FMediaTextureTracker

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 77 · prototype

```
FMediaTextureTracker::~FMediaTextureTracker()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463327"></a>

## FMediaTextureTracker::RegisterTexture

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 85 · prototype

```
void FMediaTextureTracker::RegisterTexture(TSharedPtr<FMediaTextureTrackerObject,ESPMode::ThreadSafe> & InInfo,TObjectPtr<UMediaTexture> InTexture)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462865)

Комментарий исходника

```
Each object should call this for each media texture that the object has.

@param InInfo Object that has the texture.
@param InTexture Texture to register.
```

<a id="sym-1463328"></a>

## FMediaTextureTracker::UnregisterTexture

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 95 · prototype

```
void FMediaTextureTracker::UnregisterTexture(TSharedPtr<FMediaTextureTrackerObject,ESPMode::ThreadSafe> & InInfo,TObjectPtr<UMediaTexture> InTexture)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462867)

Комментарий исходника

```
Each object should call this for each media texture that the object has.

@param InInfo Object that has the texture.
@param InTexture Texture to unregister. May be null if the caller has lost the
       pointer (e.g. the texture was garbage-collected before the owner was destroyed);
       in that case the tracker scans for InInfo across all registered textures.
```

<a id="sym-1463329"></a>

## FMediaTextureTracker::GetObjects

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 103 · prototype

```
const TArray<TWeakPtr<FMediaTextureTrackerObject,ESPMode::ThreadSafe>> * FMediaTextureTracker::GetObjects(TObjectPtr<UMediaTexture> InTexture) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462868)

Комментарий исходника

```
Get which objects are usnig a specific media texture.

@param InTexture Media texture to check.
@return Nullptr if nothing found, or a pointer to an array of objects.
```

<a id="sym-1463330"></a>

## FMediaTextureTracker::GetTextures

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 110 · function

```
const TArray<TWeakObjectPtr<UMediaTexture>> & FMediaTextureTracker::GetTextures()
```

Границы Ctags · строки 110–114

```
112 Вызывает check(IsInGameThread())
113 Возвращает MediaTextures
```

<a id="sym-1463331"></a>

## FMediaTextureTracker::OnObjectRegistered

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 117 · function

```
FOnMediaTextureTrackerObjectsChanged & FMediaTextureTracker::OnObjectRegistered()
```

Границы Ctags · строки 117–121

```
119 Вызывает check(IsInGameThread())
120 Возвращает ObjectRegisteredDelegate
```

<a id="sym-1463332"></a>

## FMediaTextureTracker::OnObjectUnregistered

Source/Runtime/MediaAssets/Public/MediaTextureTracker.h, строка 124 · function

```
FOnMediaTextureTrackerObjectsChanged & FMediaTextureTracker::OnObjectUnregistered()
```

Границы Ctags · строки 124–128

```
126 Вызывает check(IsInGameThread())
127 Возвращает ObjectUnregisteredDelegate
```

<a id="sym-1463333"></a>

## FMediaCaptureDevice::GENERATED_USTRUCT_BODY

Source/Runtime/MediaAssets/Public/Misc/MediaBlueprintFunctionLibrary.h, строка 98 · prototype

```
FMediaCaptureDevice::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1463334"></a>

## FMediaCaptureDevice::FMediaCaptureDevice

Source/Runtime/MediaAssets/Public/Misc/MediaBlueprintFunctionLibrary.h, строка 109 · function

```
FMediaCaptureDevice::FMediaCaptureDevice()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1463335"></a>

## FMediaCaptureDevice::FMediaCaptureDevice

Source/Runtime/MediaAssets/Public/Misc/MediaBlueprintFunctionLibrary.h, строка 112 · function

```
FMediaCaptureDevice::FMediaCaptureDevice(const FText & InDisplayName,const FString & InUrl)
```

AST · строки 112–115

```
113 Инициализирует — : DisplayName(InDisplayName) , Url(InUrl)
115 Пустое тело функции.
```

<a id="sym-1463336"></a>

## UMediaBlueprintFunctionLibrary::EnumerateAudioCaptureDevices

Source/Runtime/MediaAssets/Public/Misc/MediaBlueprintFunctionLibrary.h, строка 140 · prototype

```
void UMediaBlueprintFunctionLibrary::EnumerateAudioCaptureDevices(TArray<FMediaCaptureDevice> & OutDevices,int32 Filter=-1)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462935)

Комментарий исходника

```
Enumerate available audio capture devices.

To filter for a specific subset of devices, use the MakeBitmask node
with EMediaAudioCaptureDeviceFilter as the Bitmask Enum.

@param OutDevices Will contain the available capture devices.
@param Filter The types of capture devices to return (-1 = all).
```

<a id="sym-1463337"></a>

## UMediaBlueprintFunctionLibrary::EnumerateVideoCaptureDevices

Source/Runtime/MediaAssets/Public/Misc/MediaBlueprintFunctionLibrary.h, строка 152 · prototype

```
void UMediaBlueprintFunctionLibrary::EnumerateVideoCaptureDevices(TArray<FMediaCaptureDevice> & OutDevices,int32 Filter=-1)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462936)

Комментарий исходника

```
Enumerate available audio capture devices.

To filter for a specific subset of devices, use the MakeBitmask node
with EMediaVideoCaptureDeviceFilter as the Bitmask Enum.

@param OutDevices Will contain the available capture devices.
@param Filter The types of capture devices to return (-1 = all).
```

<a id="sym-1463338"></a>

## UMediaBlueprintFunctionLibrary::EnumerateWebcamCaptureDevices

Source/Runtime/MediaAssets/Public/Misc/MediaBlueprintFunctionLibrary.h, строка 164 · prototype

```
void UMediaBlueprintFunctionLibrary::EnumerateWebcamCaptureDevices(TArray<FMediaCaptureDevice> & OutDevices,int32 Filter=-1)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462937)

Комментарий исходника

```
Enumerate available audio capture devices.

To filter for a specific subset of devices, use the MakeBitmask node
with EMediaWebcamCaptureDeviceFilter as the Bitmask Enum.

@param OutDevices Will contain the available capture devices.
@param Filter The types of capture devices to return (-1 = all).
```

<a id="sym-1463339"></a>

## UPlatformMediaSource::PreSave

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 50 · prototype

```
void UPlatformMediaSource::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462883)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1463340"></a>

## UPlatformMediaSource::Serialize

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 51 · prototype

```
void UPlatformMediaSource::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462885)

<a id="sym-1463341"></a>

## UPlatformMediaSource::GetUrl

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 55 · prototype

```
FString UPlatformMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462884)

<a id="sym-1463342"></a>

## UPlatformMediaSource::Validate

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 56 · prototype

```
bool UPlatformMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462886)

<a id="sym-1463343"></a>

## UPlatformMediaSource::GetDescriptionString

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 59 · prototype

```
FString UPlatformMediaSource::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462887)

<a id="sym-1463344"></a>

## UPlatformMediaSource::GetDetailsPanelInfoElements

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 60 · prototype

```
void UPlatformMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462888)

<a id="sym-1463345"></a>

## UPlatformMediaSource::GetDesiredPlayerName

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 67 · prototype

```
FName UPlatformMediaSource::GetDesiredPlayerName() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462890)

<a id="sym-1463346"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 68 · prototype

```
bool UPlatformMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462891)

<a id="sym-1463347"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 69 · prototype

```
double UPlatformMediaSource::GetMediaOption(const FName & Key,double DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462892)

<a id="sym-1463348"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 70 · prototype

```
int64 UPlatformMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462893)

<a id="sym-1463349"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 71 · prototype

```
FString UPlatformMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462894)

<a id="sym-1463350"></a>

## UPlatformMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 72 · prototype

```
FText UPlatformMediaSource::GetMediaOption(const FName & Key,const FText & DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462895)

<a id="sym-1463351"></a>

## UPlatformMediaSource::HasMediaOption

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 73 · prototype

```
bool UPlatformMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462896)

<a id="sym-1463352"></a>

## UPlatformMediaSource::GetMediaSource

Source/Runtime/MediaAssets/Public/PlatformMediaSource.h, строка 82 · prototype

```
UMediaSource * UPlatformMediaSource::GetMediaSource() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462889)

Комментарий исходника

```
Get the media source for the running target platform.

@return The media source, or nullptr if not set.
```

<a id="sym-1463353"></a>

## UStreamMediaSource::GetUrl

Source/Runtime/MediaAssets/Public/StreamMediaSource.h, строка 31 · prototype

```
FString UStreamMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462897)

<a id="sym-1463354"></a>

## UStreamMediaSource::Validate

Source/Runtime/MediaAssets/Public/StreamMediaSource.h, строка 32 · prototype

```
bool UStreamMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462898)

<a id="sym-1463355"></a>

## UStreamMediaSource::PostEditChangeProperty

Source/Runtime/MediaAssets/Public/StreamMediaSource.h, строка 35 · prototype

```
void UStreamMediaSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1463.md#sym-1462899)

<a id="sym-1463356"></a>

## UTimeSynchronizableMediaSource::UTimeSynchronizableMediaSource

Source/Runtime/MediaAssets/Public/TimeSynchronizableMediaSource.h, строка 36 · prototype

```
UTimeSynchronizableMediaSource::UTimeSynchronizableMediaSource()
```

[Разбор связанной реализации](symbols-1463.md#sym-1462900)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1463357"></a>

## UTimeSynchronizableMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/TimeSynchronizableMediaSource.h, строка 66 · prototype

```
bool UTimeSynchronizableMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462901)

<a id="sym-1463358"></a>

## UTimeSynchronizableMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/TimeSynchronizableMediaSource.h, строка 67 · prototype

```
int64 UTimeSynchronizableMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462902)

<a id="sym-1463359"></a>

## UTimeSynchronizableMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/TimeSynchronizableMediaSource.h, строка 68 · prototype

```
double UTimeSynchronizableMediaSource::GetMediaOption(const FName & Key,double DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462903)

<a id="sym-1463360"></a>

## UTimeSynchronizableMediaSource::GetMediaOption

Source/Runtime/MediaAssets/Public/TimeSynchronizableMediaSource.h, строка 69 · prototype

```
FString UTimeSynchronizableMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462904)

<a id="sym-1463361"></a>

## UTimeSynchronizableMediaSource::HasMediaOption

Source/Runtime/MediaAssets/Public/TimeSynchronizableMediaSource.h, строка 70 · prototype

```
bool UTimeSynchronizableMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-1463.md#sym-1462905)

<a id="sym-1463362"></a>

## UTimeSynchronizableMediaSource::SupportsFormatAutoDetection

Source/Runtime/MediaAssets/Public/TimeSynchronizableMediaSource.h, строка 72 · function

```
bool UTimeSynchronizableMediaSource::SupportsFormatAutoDetection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-1463363"></a>

## DECLARE_LOG_CATEGORY_CLASS

Source/Runtime/MediaUtils/Private/AppMediaTimeSource.cpp, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogMediaTimeSource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-1463364"></a>

## FAppMediaTimeSource::GetTimecode

Source/Runtime/MediaUtils/Private/AppMediaTimeSource.cpp, строка 15 · function

```
FTimespan FAppMediaTimeSource::GetTimecode()
```

AST · строки 15–23

```
17 Объявляет — const double CurrentTime = FApp::GetGameTime();
18 Объявляет — const FTimespan Timecode = FTimespan::FromSeconds(CurrentTime);
20 Вызывает UE_LOGF(LogMediaTimeSource, VeryVerbose, "AppMediaTimeSource: Time %.10f, Delta %.10f, Timecode %ls", CurrentTime, FApp::GetDeltaTime(), *Timecode.ToString(TEXT("%h:%m:%s.%t")))
22 Возвращает Timecode
```

<a id="sym-1463365"></a>

## FLinearEase::FLinearEase

Source/Runtime/MediaUtils/Private/LinearEase.h, строка 11 · function

```
FLinearEase::FLinearEase()
```

AST · строки 11–19

```
12 Инициализирует — : StartValue(0.0f) , CurrentValue(0.0f) , DeltaValue(0.0f) , SampleRate(44100.0f) , DurationTicks(0) , DefaultDurationTicks(0) , CurrentTick(0)
19 Пустое тело функции.
```

<a id="sym-1463366"></a>

## FLinearEase::~FLinearEase

Source/Runtime/MediaUtils/Private/LinearEase.h, строка 21 · prototype

```
FLinearEase::~FLinearEase()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463367"></a>

## FLinearEase::IsDone

Source/Runtime/MediaUtils/Private/LinearEase.h, строка 23 · function

```
bool FLinearEase::IsDone() const
```

Результат определяет оператор >= для левого операнда CurrentTick и правого операнда DurationTicks.

AST · строки 23–26

```
25 Возвращает CurrentTick >= DurationTicks
```

<a id="sym-1463368"></a>

## FLinearEase::Init

Source/Runtime/MediaUtils/Private/LinearEase.h, строка 28 · function

```
void FLinearEase::Init(float InSampleRate)
```

Выполняет присваивание SampleRate из InSampleRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в SampleRate значение InSampleRate
```

<a id="sym-1463369"></a>

## FLinearEase::SetValueRange

Source/Runtime/MediaUtils/Private/LinearEase.h, строка 33 · function

```
void FLinearEase::SetValueRange(const float Start,const float End,const float InTimeSec)
```

AST · строки 33–38

```
35 Записывает в StartValue значение Start
36 Записывает в CurrentValue значение Start
37 Вызывает SetValue(End, InTimeSec)
```

<a id="sym-1463370"></a>

## FLinearEase::GetValue

Source/Runtime/MediaUtils/Private/LinearEase.h, строка 40 · function

```
float FLinearEase::GetValue()
```

AST · строки 40–51

```
42 Если (IsDone())
44   Возвращает CurrentValue
47 Записывает в CurrentValue значение DeltaValue * (float)CurrentTick / DurationTicks + StartValue
49 Операция — ++CurrentTick
50 Возвращает CurrentValue
```

<a id="sym-1463371"></a>

## FLinearEase::SetValueInterrupt

Source/Runtime/MediaUtils/Private/LinearEase.h, строка 55 · function

```
void FLinearEase::SetValueInterrupt(const float InValue)
```

AST · строки 55–68

```
57 Если (IsDone())
59   Записывает в CurrentValue значение InValue
61 Иначе
63   Записывает в DurationTicks значение DurationTicks - CurrentTick
64   Записывает в CurrentTick значение 0
65   Записывает в DeltaValue значение InValue - CurrentValue
66   Записывает в StartValue значение CurrentValue
```

<a id="sym-1463372"></a>

## FLinearEase::SetValue

Source/Runtime/MediaUtils/Private/LinearEase.h, строка 70 · function

```
void FLinearEase::SetValue(const float InValue,float InTimeSec=0.0f)
```

AST · строки 70–84

```
72 Записывает в DurationTicks значение (int32)(SampleRate * InTimeSec)
73 Записывает в CurrentTick значение 0
75 Если (DurationTicks == 0)
77   Записывает в CurrentValue значение InValue
79 Иначе
81   Записывает в DeltaValue значение InValue - CurrentValue
82   Записывает в StartValue значение CurrentValue
```

<a id="sym-1463373"></a>

## MediaAudioResampler::Downmix

Source/Runtime/MediaUtils/Private/MediaAudioResampler.cpp, строка 268 · function

```
bool MediaAudioResampler::Downmix(const float * Src,const uint32 SrcChannels,uint32 SrcFrames,float * Dest,const uint32 DestChannels)
```

AST · строки 268–302

```
271 Если ((SrcChannels == 0) || (SrcChannels > 8) || (DestChannels == 0) || (DestChannels > 8))
273   Возвращает false
276 Объявляет — const float* DownmixMatrix = DownmixMatrices[DestChannels - 1][SrcChannels - 1];
278 Если (DownmixMatrix == nullptr)
280   Возвращает false
284 Цикл с условием — while (SrcFrames-- > 0)
286   Объявляет — const float* Coeff = DownmixMatrix;
288   Цикл — for (uint32 DestIndex = 0; DestIndex < DestChannels; ++Dest, ++DestIndex)
290     Записывает в *Dest значение 0.0f
292     Цикл — for (uint32 SrcIndex = 0; SrcIndex < SrcChannels; ++Coeff, ++SrcIndex)
294       Обновляет *Dest операцией += с Src[SrcIndex] * *Coeff
298   Обновляет Src операцией += с SrcChannels
301 Возвращает true
```

<a id="sym-1463374"></a>

## FMediaAudioResampler::FMediaAudioResampler

Source/Runtime/MediaUtils/Private/MediaAudioResampler.cpp, строка 309 · function

```
FMediaAudioResampler::FMediaAudioResampler()
```

AST · строки 309–320

```
310 Инициализирует — : FrameAlpha(0.0f) , FrameIndex(MIN_int32) , LastFrameIndex(MIN_int32) , LastRate(0.0f) , InputDuration(FTimespan::Zero()) , InputFrames(0) , InputSampleRate(0) , InputTime(FTimespan::Zero()) , OutputChannels(0) , OutputSampleRate(0)
320 Пустое тело функции.
```

<a id="sym-1463375"></a>

## FMediaAudioResampler::Flush

Source/Runtime/MediaUtils/Private/MediaAudioResampler.cpp, строка 326 · function

```
void FMediaAudioResampler::Flush()
```

AST · строки 326–334

```
328 Вызывает ClearInput()
330 Записывает в FrameAlpha значение 0.0f
331 Записывает в FrameIndex значение MIN_int32
332 Записывает в LastFrameIndex значение MIN_int32
333 Записывает в LastRate значение 0.0f
```

<a id="sym-1463376"></a>

## FMediaAudioResampler::Generate

Source/Runtime/MediaUtils/Private/MediaAudioResampler.cpp, строка 337 · function

```
uint32 FMediaAudioResampler::Generate(float * Output,FMediaTimeStamp & OutTime,const uint32 FramesRequested,float Rate,FTimespan Time,FMediaAudioSampleSource & SampleSource,uint32 & JumpFrame)
```

AST · строки 337–489

```
339 Записывает в JumpFrame значение MAX_uint32
340 Если ((FramesRequested == 0) || (Output == nullptr) || (OutputSampleRate == 0))
342   Возвращает 0
345 Объявляет — uint32 FramesGenerated = 0;
347 Цикл с условием — while (FramesGenerated < FramesRequested)
350   Если (LastFrameIndex == MIN_int32)
352     Объявляет — double RateDirection = Rate > 0 ? 1 : -1;
353     Объявляет — TRange<FTimespan> ContiguousRange = TRange<FTimespan>::Inclusive( InputTime.Time + InputDuration * 0.5 * RateDirection, InputTime.Time + InputDuration * 1.5 * RateDirection);
357     Объявляет — FMediaTimeStamp PreviousInputTime = InputTime;
358     Объявляет — FTimespan PreviousInputDuration = InputDuration;
361     Объявляет — TSharedPtr<IMediaAudioSample, ESPMode::ThreadSafe> NextSample;
362     Вызывает SampleSource.Dequeue(NextSample)
364     Если (!SetInput(NextSample))
367       Записывает в InputTime значение PreviousInputTime
368       Записывает в InputDuration значение PreviousInputDuration
369       Выходит из ближайшего цикла или switch — break;
373     Объявляет — bool bIsContiguous = ContiguousRange.Contains(InputTime.Time);
374     Если (!bIsContiguous)
376       Записывает в JumpFrame значение FramesGenerated
378     Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "[AUDIO DEQUEUE] PlayerTime: %ls, SampleTime: %ls, Contiguous: %d, Frames: %d", *Time.ToString(), *InputTime.Time.ToString(), bIsContiguous, NextSample->GetFrames())
382   Если (FrameIndex >= 0 && FrameIndex >= InputFrames)
384     Записывает в LastFrameIndex значение MIN_int32
385     Обновляет FrameIndex операцией -= с InputFrames
386     Переходит к следующей итерации — continue;
390   Объявляет — const float InputOffset = (FrameIndex + FrameAlpha) / InputFrames;
391   Вызывает OutTime.SetTimeAndIndexValue(InputTime.Time + InputOffset * InputDuration, InputTime.GetIndexValue())
394   Если ((Rate * LastRate) < 0.0f)
396     Вызывает Algo::Reverse(Input)
398     Записывает в FrameIndex значение InputFrames - FrameIndex - 1
399     Записывает в FrameAlpha значение 1.0f - FrameAlpha
400     Записывает в LastRate значение Rate
404   Если (FrameIndex != LastFrameIndex)
406     Объявляет — const float* InputFrameBuffer = Input.GetData();
408     Если (FrameIndex == INDEX_NONE)
410       Если (!ensure((uint32)(Input.Num()) >= OutputChannels))
412         Вызывает ClearInput()
413         Выходит из ближайшего цикла или switch — break;
417       Цикл — for (uint32 Channel = 0; Channel < OutputChannels; ++Channel)
419         Записывает в NextFrame[Channel] значение InputFrameBuffer[Channel]
422     Иначе
422       Если (FrameIndex == InputFrames - 1)
424         Если (!ensure(Input.Num() >= ((FrameIndex * OutputChannels) + OutputChannels)))
426           Вызывает ClearInput()
427           Выходит из ближайшего цикла или switch — break;
431         Обновляет InputFrameBuffer операцией += с FrameIndex * OutputChannels
433         Цикл — for (uint32 Channel = 0; Channel < OutputChannels; ++Channel)
435           Записывает в CurrentFrame[Channel] значение InputFrameBuffer[Channel]
438         Записывает в LastFrameIndex значение MIN_int32
439         Записывает в FrameIndex значение INDEX_NONE
441         Переходит к следующей итерации — continue;
443       Иначе
445         Если (!ensure(Input.Num() >= ((FrameIndex * OutputChannels) + OutputChannels + OutputChannels)))
447           Вызывает ClearInput()
448           Выходит из ближайшего цикла или switch — break;
452         Обновляет InputFrameBuffer операцией += с FrameIndex * OutputChannels
454         Цикл — for (uint32 Channel = 0; Channel < OutputChannels; ++Channel)
456           Записывает в CurrentFrame[Channel] значение InputFrameBuffer[Channel]
459         Обновляет InputFrameBuffer операцией += с OutputChannels
461         Цикл — for (uint32 Channel = 0; Channel < OutputChannels; ++Channel)
463           Записывает в NextFrame[Channel] значение InputFrameBuffer[Channel]
467     Записывает в LastFrameIndex значение FrameIndex
471   Цикл — for (uint32 OutputIndex = 0; OutputIndex < OutputChannels; ++OutputIndex, ++Output)
473     Записывает в *Output значение FMath::Lerp(CurrentFrame[OutputIndex], NextFrame[OutputIndex], FrameAlpha)
476   Операция — ++FramesGenerated
479   Обновляет FrameAlpha операцией += с (FMath::Abs(Rate) * InputSampleRate) / (float)OutputSampleRate
480   Объявляет — const int32 FrameAlphaRounded = (int32)FrameAlpha;
481   Обновляет FrameAlpha операцией -= с (float)FrameAlphaRounded
482   Обновляет FrameIndex операцией += с FrameAlphaRounded
484   Вызывает check(FrameAlpha >= 0.0)
485   Вызывает check(FrameAlpha < 1.0f)
488 Возвращает FramesGenerated
```

<a id="sym-1463377"></a>

## FMediaAudioResampler::Initialize

Source/Runtime/MediaUtils/Private/MediaAudioResampler.cpp, строка 492 · function

```
void FMediaAudioResampler::Initialize(const uint32 InOutputChannels,const uint32 InOutputSampleRate)
```

AST · строки 492–499

```
494 Вызывает check((InOutputChannels == 1) || (InOutputChannels == 2) || (InOutputChannels == 8))
496 Записывает в FrameAlpha значение 0.0f
497 Записывает в OutputChannels значение InOutputChannels
498 Записывает в OutputSampleRate значение InOutputSampleRate
```

<a id="sym-1463378"></a>

## FMediaAudioResampler::SetInput

Source/Runtime/MediaUtils/Private/MediaAudioResampler.cpp, строка 502 · function

```
bool FMediaAudioResampler::SetInput(const TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 502–624

```
504 Вызывает ClearInput()
507 Если (!Sample.IsValid())
509   Возвращает false
512 Объявляет — const uint8* Buffer = (const uint8*)Sample->GetBuffer();
513 Объявляет — const uint32 NumChannels = Sample->GetChannels();
514 Объявляет — const uint32 NumFrames = Sample->GetFrames();
515 Объявляет — const uint32 SampleRate = Sample->GetSampleRate();
517 Если ((Buffer == nullptr) || (NumChannels == 0) || (NumFrames == 0) || (SampleRate == 0))
519   Возвращает false
523 Объявляет — const uint32 NumSamples = NumFrames * NumChannels;
525 Если (Sample->GetFormat() == EMediaAudioSampleFormat::Float)
527   Если (NumChannels == OutputChannels)
530     Вызывает Input.Append((float*)Buffer, NumSamples)
532   Иначе
535     Вызывает Input.AddUninitialized(NumFrames * OutputChannels)
537     Если (!MediaAudioResampler::Downmix((float*)Buffer, NumChannels, NumFrames, Input.GetData(), OutputChannels))
539       Вызывает Input.Reset()
543 Иначе
546   Объявляет — TArray<float> FloatSamples;
548   Вызывает FloatSamples.AddUninitialized(NumSamples)
550   Объявляет — float* FloatData = FloatSamples.GetData();
551   Объявляет — const float* FloatDataEnd = FloatData + NumSamples;
553   Выбор ветви — switch (Sample->GetFormat())
555     Ветка EMediaAudioSampleFormat::Double
556       Цикл с условием — while (FloatData < FloatDataEnd)
558         Записывает в *FloatData++ значение (float)*(const double*)Buffer
559         Обновляет Buffer операцией += с sizeof(double)
561       Выходит из ближайшего цикла или switch — break;
563     Ветка EMediaAudioSampleFormat::Int16
565       Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView((const int16*)Buffer, NumSamples), MakeArrayView(FloatData, NumSamples))
566       Выходит из ближайшего цикла или switch — break;
569     Ветка EMediaAudioSampleFormat::Int32
570       Цикл с условием — while (FloatData < FloatDataEnd)
572         Записывает в *FloatData++ значение (float)*(const int32*)Buffer / 2147483648.0f
573         Обновляет Buffer операцией += с sizeof(int32)
575       Выходит из ближайшего цикла или switch — break;
577     Ветка EMediaAudioSampleFormat::Int8
578       Цикл с условием — while (FloatData < FloatDataEnd)
580         Записывает в *FloatData++ значение (float)*(const int8*)Buffer / 128.0f
581         Обновляет Buffer операцией += с sizeof(int8)
583       Выходит из ближайшего цикла или switch — break;
585     Ветка default
586       Возвращает false
589   Если (NumChannels == OutputChannels)
592     Вызывает Input.Append(FloatSamples)
594   Иначе
597     Вызывает Input.AddDefaulted(NumFrames * OutputChannels)
599     Если (!MediaAudioResampler::Downmix(FloatSamples.GetData(), NumChannels, NumFrames, Input.GetData(), OutputChannels))
601       Вызывает Input.Reset()
607 Если (FrameIndex == MIN_int32)
609   Записывает в FrameIndex значение 0
611 Иначе
611   Если (InputSampleRate > 0)
613     Обновляет FrameAlpha операцией *= с (float)InputSampleRate / (float)SampleRate
614     Записывает в FrameIndex значение (int32)FrameAlpha
615     Обновляет FrameAlpha операцией -= с (float)FrameIndex
618 Записывает в InputDuration значение Sample->GetDuration()
619 Записывает в InputFrames значение NumFrames
620 Записывает в InputSampleRate значение SampleRate
621 Записывает в InputTime значение Sample->GetTime()
623 Возвращает true
```

<a id="sym-1463379"></a>

## FMediaAudioResampler::ClearInput

Source/Runtime/MediaUtils/Private/MediaAudioResampler.cpp, строка 630 · function

```
void FMediaAudioResampler::ClearInput()
```

AST · строки 630–640

```
632 Вызывает Input.Reset()
634 Записывает в InputDuration значение FTimespan::Zero()
635 Записывает в InputFrames значение 0
636 Записывает в InputSampleRate значение 0
637 Записывает в InputTime значение FMediaTimeStamp(FTimespan::Zero())
639 Записывает в LastRate значение 0.0f
```

<a id="sym-1463380"></a>

## MediaCaptureSupport::EnumerateAudioCaptureDevices

Source/Runtime/MediaUtils/Private/MediaCaptureSupport.cpp, строка 11 · function

```
void MediaCaptureSupport::EnumerateAudioCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

AST · строки 11–26

```
13 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
15 Если (MediaModule == nullptr)
17   Завершает вызов без значения
20 Объявляет — const TArray<IMediaCaptureSupport*>& CaptureSupports = MediaModule->GetCaptureSupports();
22 Перебор — for (const auto& CaptureSupport : CaptureSupports)
24   Вызывает CaptureSupport->EnumerateAudioCaptureDevices(OutDeviceInfos)
```

<a id="sym-1463381"></a>

## MediaCaptureSupport::EnumerateVideoCaptureDevices

Source/Runtime/MediaUtils/Private/MediaCaptureSupport.cpp, строка 29 · function

```
void MediaCaptureSupport::EnumerateVideoCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

AST · строки 29–44

```
31 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
33 Если (MediaModule == nullptr)
35   Завершает вызов без значения
38 Объявляет — const TArray<IMediaCaptureSupport*>& CaptureSupports = MediaModule->GetCaptureSupports();
40 Перебор — for (const auto& CaptureSupport : CaptureSupports)
42   Вызывает CaptureSupport->EnumerateVideoCaptureDevices(OutDeviceInfos)
```

<a id="sym-1463382"></a>

## MediaUtils::EventToString

Source/Runtime/MediaUtils/Private/MediaHelpers.cpp, строка 12 · function

```
FString MediaUtils::EventToString(EMediaEvent Event)
```

AST · строки 12–41

```
14 Выбор ветви — switch (Event)
16   Ветка EMediaEvent::MediaBuffering
16     Возвращает TEXT("MediaBuffering")
17   Ветка EMediaEvent::MediaBufferingComplete
17     Возвращает TEXT("MediaBufferingComplete")
18   Ветка EMediaEvent::MediaClosed
18     Возвращает TEXT("MediaClosed")
19   Ветка EMediaEvent::MediaConnecting
19     Возвращает TEXT("MediaConnecting")
20   Ветка EMediaEvent::MediaOpened
20     Возвращает TEXT("MediaOpened")
21   Ветка EMediaEvent::MediaOpenFailed
21     Возвращает TEXT("MediaOpenFailed")
22   Ветка EMediaEvent::PlaybackEndReached
22     Возвращает TEXT("PlaybackEndReached")
23   Ветка EMediaEvent::PlaybackResumed
23     Возвращает TEXT("PlaybackResumed")
24   Ветка EMediaEvent::PlaybackSuspended
24     Возвращает TEXT("PlaybackSuspended")
25   Ветка EMediaEvent::SeekCompleted
25     Возвращает TEXT("SeekCompleted")
26   Ветка EMediaEvent::TracksChanged
26     Возвращает TEXT("TracksChanged")
27   Ветка EMediaEvent::MetadataChanged
27     Возвращает TEXT("MetadataChanged")
29   Ветка EMediaEvent::Internal_PurgeVideoSamplesHint
29     Возвращает TEXT("Internal: PurgeVideoSamplesHint")
30   Ветка EMediaEvent::Internal_VideoSamplesAvailable
30     Возвращает TEXT("Internal: VideoSamplesAvailable")
31   Ветка EMediaEvent::Internal_VideoSamplesUnavailable
31     Возвращает TEXT("Internal: VideoSamplesUnavailable")
32   Ветка EMediaEvent::Internal_AudioSamplesAvailable
32     Возвращает TEXT("Internal: AudioSamplesAvailable")
33   Ветка EMediaEvent::Internal_AudioSamplesUnavailable
33     Возвращает TEXT("Internal: AudioSamplesUnavailable")
34   Ветка EMediaEvent::Internal_RequestVideoSampleRefresh
34     Возвращает TEXT("Internal: RequestVideoSampleRefresh")
40 Возвращает TEXT("Unknown")
```

<a id="sym-1463383"></a>

## MediaUtils::StateToString

Source/Runtime/MediaUtils/Private/MediaHelpers.cpp, строка 44 · function

```
FString MediaUtils::StateToString(EMediaState State)
```

AST · строки 44–59

```
46 Выбор ветви — switch (State)
48   Ветка EMediaState::Closed
48     Возвращает TEXT("Closed")
49   Ветка EMediaState::Error
49     Возвращает TEXT("Error")
50   Ветка EMediaState::Paused
50     Возвращает TEXT("Paused")
51   Ветка EMediaState::Playing
51     Возвращает TEXT("Playing")
52   Ветка EMediaState::Preparing
52     Возвращает TEXT("Preparing")
53   Ветка EMediaState::Stopped
53     Возвращает TEXT("Stopped")
58 Возвращает TEXT("Unknown")
```

<a id="sym-1463384"></a>

## MediaUtils::TrackTypeToString

Source/Runtime/MediaUtils/Private/MediaHelpers.cpp, строка 62 · function

```
FString MediaUtils::TrackTypeToString(EMediaTrackType TrackType)
```

AST · строки 62–78

```
64 Выбор ветви — switch (TrackType)
66   Ветка EMediaTrackType::Audio
66     Возвращает TEXT("Audio")
67   Ветка EMediaTrackType::Caption
67     Возвращает TEXT("Caption")
68   Ветка EMediaTrackType::Metadata
68     Возвращает TEXT("Metadata")
69   Ветка EMediaTrackType::Script
69     Возвращает TEXT("Script")
70   Ветка EMediaTrackType::Subtitle
70     Возвращает TEXT("Subtitle")
71   Ветка EMediaTrackType::Text
71     Возвращает TEXT("Text")
72   Ветка EMediaTrackType::Video
72     Возвращает TEXT("Video")
77 Возвращает TEXT("Unknown")
```

<a id="sym-1463385"></a>

## WrappedModulo

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 129 · function

```
FTimespan WrappedModulo(FTimespan Time,FTimespan Duration)
```

AST · строки 129–132

```
131 Возвращает Duration > FTimespan::Zero() ? (Time >= FTimespan::Zero() ? (Time % Duration) : (Duration + (Time % Duration))) : Time
```

<a id="sym-1463386"></a>

## IsDurationValidAndFinite

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 134 · function

```
bool IsDurationValidAndFinite(FTimespan Duration)
```

AST · строки 134–137

```
136 Возвращает (Duration != FTimespan::Zero() && Duration.GetTicks() != TNumericLimits<int64>::Max())
```

<a id="sym-1463387"></a>

## FMediaPlayerFacade::FMediaPlayerFacade

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 142 · function

```
FMediaPlayerFacade::FMediaPlayerFacade(TWeakObjectPtr<UMediaPlayer> InMediaPlayer)
```

AST · строки 142–160

```
143 Инициализирует — : TimeDelay(FTimespan::Zero()) , BlockOnRange(this) , Cache(new FMediaSampleCache) , LastRate(0.0f) , CurrentRate(0.0f) , bHaveActiveAudio(false) , VideoSampleAvailability(-1) , AudioSampleAvailability(-1) , bAreEventsSafeForAnyThread(false) , MediaPlayer(InMediaPlayer)
154 Записывает в BlockOnRangeDisabled значение false
156 Записывает в MediaModule значение FModuleManager::LoadModulePtr<IMediaModule>("Media")
157 Записывает в bDidRecentPlayerHaveError значение false
159 Вызывает ResetTracks()
```

<a id="sym-1463388"></a>

## FMediaPlayerFacade::~FMediaPlayerFacade

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 163 · function

```
FMediaPlayerFacade::~FMediaPlayerFacade()
```

AST · строки 163–182

```
165 Объявляет — FMediaSampleSinkEventData Data;
166 Записывает в Data.Detached.MediaPlayer значение MediaPlayer.Get()
167 Вызывает SendSinkEvent(EMediaSampleSinkEvent::Detached, Data)
169 Если (Player.IsValid())
172   Объявляет — FScopeLock Lock(&CriticalSection);
173   Вызывает Player->Close()
175   Вызывает NotifyLifetimeManagerDelegate_PlayerClosed()
177   Вызывает DestroyPlayer()
180 Операция — delete Cache
181 Записывает в Cache значение nullptr
```

<a id="sym-1463389"></a>

## FMediaPlayerFacade::AddAudioSampleSink

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 188 · function

```
void FMediaPlayerFacade::AddAudioSampleSink(const TSharedRef<FMediaAudioSampleSink,ESPMode::ThreadSafe> & SampleSink)
```

AST · строки 188–193

```
190 Объявляет — FScopeLock Lock(&CriticalSection);
191 Вызывает AudioSampleSinks.Add(SampleSink)
192 Записывает в PrimaryAudioSink значение AudioSampleSinks.GetPrimaryAudioSink()
```

<a id="sym-1463390"></a>

## FMediaPlayerFacade::AddCaptionSampleSink

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 196 · function

```
void FMediaPlayerFacade::AddCaptionSampleSink(const TSharedRef<FMediaOverlaySampleSink,ESPMode::ThreadSafe> & SampleSink)
```

Передаёт управление CaptionSampleSinks.Add с аргументами SampleSink. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает CaptionSampleSinks.Add(SampleSink)
```

<a id="sym-1463391"></a>

## FMediaPlayerFacade::AddMetadataSampleSink

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 202 · function

```
void FMediaPlayerFacade::AddMetadataSampleSink(const TSharedRef<FMediaBinarySampleSink,ESPMode::ThreadSafe> & SampleSink)
```

AST · строки 202–206

```
204 Объявляет — FScopeLock Lock(&CriticalSection);
205 Вызывает MetadataSampleSinks.Add(SampleSink)
```

<a id="sym-1463392"></a>

## FMediaPlayerFacade::AddSubtitleSampleSink

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 209 · function

```
void FMediaPlayerFacade::AddSubtitleSampleSink(const TSharedRef<FMediaOverlaySampleSink,ESPMode::ThreadSafe> & SampleSink)
```

Передаёт управление SubtitleSampleSinks.Add с аргументами SampleSink. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает SubtitleSampleSinks.Add(SampleSink)
```

<a id="sym-1463393"></a>

## FMediaPlayerFacade::AddVideoSampleSink

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 215 · function

```
void FMediaPlayerFacade::AddVideoSampleSink(const TSharedRef<FMediaTextureSampleSink,ESPMode::ThreadSafe> & SampleSink)
```

Передаёт управление VideoSampleSinks.Add с аргументами SampleSink. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает VideoSampleSinks.Add(SampleSink)
```

<a id="sym-1463394"></a>

## FMediaPlayerFacade::CanPause

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 221 · function

```
bool FMediaPlayerFacade::CanPause() const
```

AST · строки 221–229

```
223 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
224 Если (!CurrentPlayer.IsValid())
226   Возвращает false
228 Возвращает CurrentPlayer->GetControls().CanControl(EMediaControl::Pause)
```

<a id="sym-1463395"></a>

## FMediaPlayerFacade::CanPlayUrl

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 232 · function

```
bool FMediaPlayerFacade::CanPlayUrl(const FString & Url,const IMediaOptions * Options)
```

AST · строки 232–251

```
234 Если (MediaModule == nullptr)
236   Возвращает false
239 Объявляет — const FString RunningPlatformName(FPlatformProperties::IniPlatformName());
240 Объявляет — const TArray<IMediaPlayerFactory*>& PlayerFactories = MediaModule->GetPlayerFactories();
242 Перебор — for (IMediaPlayerFactory* Factory : PlayerFactories)
244   Если (Factory->SupportsPlatform(RunningPlatformName) && Factory->CanPlayUrl(Url, Options))
246     Возвращает true
250 Возвращает false
```

<a id="sym-1463396"></a>

## FMediaPlayerFacade::CanResume

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 254 · function

```
bool FMediaPlayerFacade::CanResume() const
```

AST · строки 254–262

```
256 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
257 Если (!CurrentPlayer.IsValid())
259   Возвращает false
261 Возвращает CurrentPlayer->GetControls().CanControl(EMediaControl::Resume)
```

<a id="sym-1463397"></a>

## FMediaPlayerFacade::CanScrub

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 265 · function

```
bool FMediaPlayerFacade::CanScrub() const
```

AST · строки 265–273

```
267 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
268 Если (!CurrentPlayer.IsValid())
270   Возвращает false
272 Возвращает CurrentPlayer->GetControls().CanControl(EMediaControl::Scrub)
```

<a id="sym-1463398"></a>

## FMediaPlayerFacade::CanSeek

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 276 · function

```
bool FMediaPlayerFacade::CanSeek() const
```

AST · строки 276–284

```
278 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
279 Если (!CurrentPlayer.IsValid())
281   Возвращает false
283 Возвращает CurrentPlayer->GetControls().CanControl(EMediaControl::Seek)
```

<a id="sym-1463399"></a>

## FMediaPlayerFacade::SupportsPlaybackTimeRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 287 · function

```
bool FMediaPlayerFacade::SupportsPlaybackTimeRange() const
```

AST · строки 287–291

```
289 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
290 Возвращает CurrentPlayer.IsValid() ? CurrentPlayer->GetControls().CanControl(EMediaControl::PlaybackRange) : false
```

<a id="sym-1463400"></a>

## FMediaPlayerFacade::Close

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 294 · function

```
void FMediaPlayerFacade::Close()
```

AST · строки 294–317

```
296 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaUtils_FacadeClose)
298 Если (CurrentUrl.IsEmpty())
300   Завершает вызов без значения
303 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
304 Если (CurrentPlayer.IsValid())
307   Объявляет — FScopeLock Lock(&CriticalSection);
308   Вызывает CurrentPlayer->Close()
310   Вызывает NotifyLifetimeManagerDelegate_PlayerClosed()
313 Вызывает Flush()
314 Вызывает ReInit()
315 Вызывает BlockOnRange.Reset()
316 Записывает в bDidRecentPlayerHaveError значение false
```

<a id="sym-1463401"></a>

## FMediaPlayerFacade::GetAudioTrackChannels

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 320 · function

```
uint32 FMediaPlayerFacade::GetAudioTrackChannels(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 320–324

```
322 Объявляет — FMediaAudioTrackFormat Format;
323 Возвращает GetAudioTrackFormat(TrackIndex, FormatIndex, Format) ? Format.NumChannels : 0
```

<a id="sym-1463402"></a>

## FMediaPlayerFacade::GetAudioTrackSampleRate

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 327 · function

```
uint32 FMediaPlayerFacade::GetAudioTrackSampleRate(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 327–331

```
329 Объявляет — FMediaAudioTrackFormat Format;
330 Возвращает GetAudioTrackFormat(TrackIndex, FormatIndex, Format) ? Format.SampleRate : 0
```

<a id="sym-1463403"></a>

## FMediaPlayerFacade::GetAudioTrackType

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 334 · function

```
FString FMediaPlayerFacade::GetAudioTrackType(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 334–338

```
336 Объявляет — FMediaAudioTrackFormat Format;
337 Возвращает GetAudioTrackFormat(TrackIndex, FormatIndex, Format) ? Format.TypeName : FString()
```

<a id="sym-1463404"></a>

## FMediaPlayerFacade::GetDuration

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 341 · function

```
FTimespan FMediaPlayerFacade::GetDuration() const
```

AST · строки 341–349

```
343 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
344 Если (!CurrentPlayer.IsValid())
346   Возвращает FTimespan::Zero()
348 Возвращает CurrentPlayer->GetControls().GetDuration()
```

<a id="sym-1463405"></a>

## FMediaPlayerFacade::GetGuid

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 352 · function

```
const FGuid & FMediaPlayerFacade::GetGuid()
```

Границы Ctags · строки 352–355

```
354 Возвращает PlayerGuid
```

<a id="sym-1463406"></a>

## FMediaPlayerFacade::GetInfo

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 358 · function

```
FString FMediaPlayerFacade::GetInfo() const
```

AST · строки 358–366

```
360 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
361 Если (!CurrentPlayer.IsValid())
363   Возвращает FString()
365 Возвращает CurrentPlayer->GetInfo()
```

<a id="sym-1463407"></a>

## FMediaPlayerFacade::GetMediaInfo

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 369 · function

```
FVariant FMediaPlayerFacade::GetMediaInfo(FName InfoName) const
```

AST · строки 369–377

```
371 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
372 Если (!CurrentPlayer.IsValid())
374   Возвращает FVariant()
376 Возвращает CurrentPlayer->GetMediaInfo(InfoName)
```

<a id="sym-1463408"></a>

## FMediaPlayerFacade::GetMediaName

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 380 · function

```
FText FMediaPlayerFacade::GetMediaName() const
```

AST · строки 380–388

```
382 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
383 Если (!CurrentPlayer.IsValid())
385   Возвращает FText::GetEmpty()
387 Возвращает CurrentPlayer->GetMediaName()
```

<a id="sym-1463409"></a>

## FMediaPlayerFacade::GetMediaMetadata

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 391 · function

```
TSharedPtr<TMap<FString,TArray<TUniquePtr<IMediaMetadataItem>>>,ESPMode::ThreadSafe> FMediaPlayerFacade::GetMediaMetadata() const
```

AST · строки 391–399

```
393 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
394 Если (!CurrentPlayer.IsValid())
396   Возвращает nullptr
398 Возвращает CurrentPlayer->GetMediaMetadata()
```

<a id="sym-1463410"></a>

## FMediaPlayerFacade::GetNumTracks

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 402 · function

```
int32 FMediaPlayerFacade::GetNumTracks(EMediaTrackType TrackType) const
```

AST · строки 402–410

```
404 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
405 Если (!CurrentPlayer.IsValid())
407   Возвращает 0
409 Возвращает CurrentPlayer->GetTracks().GetNumTracks(TrackType)
```

<a id="sym-1463411"></a>

## FMediaPlayerFacade::GetNumTrackFormats

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 413 · function

```
int32 FMediaPlayerFacade::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 413–421

```
415 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
416 Если (!CurrentPlayer.IsValid())
418   Возвращает 0
420 Возвращает CurrentPlayer->GetTracks().GetNumTrackFormats(TrackType, TrackIndex)
```

<a id="sym-1463412"></a>

## FMediaPlayerFacade::GetPlayerName

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 424 · function

```
FName FMediaPlayerFacade::GetPlayerName() const
```

AST · строки 424–432

```
426 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
427 Если (!CurrentPlayer.IsValid())
429   Возвращает NAME_None
431 Возвращает MediaModule->GetPlayerFactory(CurrentPlayer->GetPlayerPluginGUID())->GetPlayerName()
```

<a id="sym-1463413"></a>

## FMediaPlayerFacade::GetRate

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 435 · function

```
float FMediaPlayerFacade::GetRate() const
```

AST · строки 435–443

```
437 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
438 Если (!CurrentPlayer.IsValid())
440   Возвращает 0.0f
442 Возвращает CurrentPlayer->GetControls().GetRate()
```

<a id="sym-1463414"></a>

## FMediaPlayerFacade::GetStats

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 446 · function

```
FString FMediaPlayerFacade::GetStats() const
```

AST · строки 446–454

```
448 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
449 Если (!CurrentPlayer.IsValid())
451   Возвращает FString()
453 Возвращает CurrentPlayer->GetStats()
```

<a id="sym-1463415"></a>

## FMediaPlayerFacade::GetSupportedRates

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 457 · function

```
TRangeSet<float> FMediaPlayerFacade::GetSupportedRates(bool Unthinned) const
```

AST · строки 457–467

```
459 Объявляет — const EMediaRateThinning Thinning = Unthinned ? EMediaRateThinning::Unthinned : EMediaRateThinning::Thinned;
461 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
462 Если (!CurrentPlayer.IsValid())
464   Возвращает TRangeSet<float>()
466 Возвращает CurrentPlayer->GetControls().GetSupportedRates(Thinning)
```

<a id="sym-1463416"></a>

## FMediaPlayerFacade::HaveVideoPlayback

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 470 · function

```
bool FMediaPlayerFacade::HaveVideoPlayback() const
```

AST · строки 470–473

```
472 Возвращает VideoSampleSinks.Num() && (GetSelectedTrack(EMediaTrackType::Video) != INDEX_NONE)
```

<a id="sym-1463417"></a>

## FMediaPlayerFacade::HaveAudioPlayback

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 476 · function

```
bool FMediaPlayerFacade::HaveAudioPlayback() const
```

AST · строки 476–479

```
478 Возвращает PrimaryAudioSink.IsValid() && (GetSelectedTrack(EMediaTrackType::Audio) != INDEX_NONE)
```

<a id="sym-1463418"></a>

## FMediaPlayerFacade::GetTime

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 482 · function

```
FTimespan FMediaPlayerFacade::GetTime() const
```

AST · строки 482–510

```
484 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
486 Если (!CurrentPlayer.IsValid())
488   Возвращает FTimespan::Zero()
491 Объявляет — FTimespan Result;
493 Если (CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
496   Объявляет — FMediaTimeStamp TimeStamp = GetTimeStamp();
497   Возвращает TimeStamp.IsValid() ? TimeStamp.Time : FTimespan::Zero()
499 Иначе
502   Записывает в Result значение CurrentPlayer->GetControls().GetTime() - TimeDelay
503   Если (Result.GetTicks() < 0)
505     Записывает в Result значение FTimespan::Zero()
509 Возвращает Result
```

<a id="sym-1463419"></a>

## FMediaPlayerFacade::GetTimeStamp

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 513 · function

```
FMediaTimeStamp FMediaPlayerFacade::GetTimeStamp() const
```

Возвращает результат GetTimeStampInternal с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает GetTimeStampInternal(false)
```

<a id="sym-1463420"></a>

## FMediaPlayerFacade::GetDisplayTimeStamp

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 519 · function

```
FMediaTimeStamp FMediaPlayerFacade::GetDisplayTimeStamp() const
```

Возвращает результат GetTimeStampInternal с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает GetTimeStampInternal(true)
```

<a id="sym-1463421"></a>

## FMediaPlayerFacade::GetVideoTimecode

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 524 · function

```
TOptional<FTimecode> FMediaPlayerFacade::GetVideoTimecode() const
```

AST · строки 524–528

```
526 Объявляет — FScopeLock Lock(&TimeValueLock);
527 Возвращает MostRecentlyDeliveredVideoFrameTimecode
```

<a id="sym-1463422"></a>

## FMediaPlayerFacade::GetLastProcessedVideoSampleTimeRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 530 · function

```
TRange<FMediaTimeStamp> FMediaPlayerFacade::GetLastProcessedVideoSampleTimeRange() const
```

AST · строки 530–534

```
532 Объявляет — FScopeLock Lock(&TimeValueLock);
533 Возвращает LastVideoSampleProcessedTimeRange
```

<a id="sym-1463423"></a>

## FMediaPlayerFacade::GetTimeStampInternal

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 536 · function

```
FMediaTimeStamp FMediaPlayerFacade::GetTimeStampInternal(bool bForDisplay) const
```

AST · строки 536–581

```
538 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
539 Если (!CurrentPlayer.IsValid())
541   Возвращает FMediaTimeStamp()
544 Если (!CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
547   Возвращает FMediaTimeStamp(GetTime())
550 Объявляет — FScopeLock Lock(&TimeValueLock);
552 Если (bForDisplay && IsSeeking())
554   Возвращает SeekTargetTime
559 Объявляет — bool bHaveVideoSamples = VideoSampleAvailability != 0;
561 Если (HaveVideoPlayback() && bHaveVideoSamples)
566   Возвращает bForDisplay ? CurrentFrameVideoDisplayTimeStamp : CurrentFrameVideoTimeStamp
568 Иначе
568   Если (HaveAudioPlayback())
575     Возвращает CurrentFrameAudioTimeStamp
580 Возвращает FMediaTimeStamp()
```

<a id="sym-1463424"></a>

## FMediaPlayerFacade::GetTrackDisplayName

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 584 · function

```
FText FMediaPlayerFacade::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 584–592

```
586 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
587 Если (!CurrentPlayer.IsValid())
589   Возвращает FText::GetEmpty()
591 Возвращает CurrentPlayer->GetTracks().GetTrackDisplayName((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1463425"></a>

## FMediaPlayerFacade::GetTrackFormat

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 595 · function

```
int32 FMediaPlayerFacade::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 595–603

```
597 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
598 Если (!CurrentPlayer.IsValid())
600   Возвращает INDEX_NONE
602 Возвращает CurrentPlayer->GetTracks().GetTrackFormat((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1463426"></a>

## FMediaPlayerFacade::GetTrackLanguage

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 606 · function

```
FString FMediaPlayerFacade::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 606–614

```
608 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
609 Если (!CurrentPlayer.IsValid())
611   Возвращает FString()
613 Возвращает CurrentPlayer->GetTracks().GetTrackLanguage((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1463427"></a>

## FMediaPlayerFacade::GetTrackDuration

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 616 · function

```
TOptional<FTimespan> FMediaPlayerFacade::GetTrackDuration(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 616–624

```
618 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
619 Если (!CurrentPlayer.IsValid())
621   Возвращает TOptional<FTimespan>()
623 Возвращает CurrentPlayer->GetTracks().GetTrackDuration((EMediaTrackType)TrackType, TrackIndex)
```

<a id="sym-1463428"></a>

## FMediaPlayerFacade::GetVideoTrackAspectRatio

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 627 · function

```
float FMediaPlayerFacade::GetVideoTrackAspectRatio(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 627–631

```
629 Объявляет — FMediaVideoTrackFormat Format;
630 Возвращает (GetVideoTrackFormat(TrackIndex, FormatIndex, Format) && (Format.Dim.Y != 0)) ? ((float)(Format.Dim.X) / (float)Format.Dim.Y) : 0.0f
```

<a id="sym-1463429"></a>

## FMediaPlayerFacade::GetVideoTrackDimensions

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 634 · function

```
FIntPoint FMediaPlayerFacade::GetVideoTrackDimensions(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 634–638

```
636 Объявляет — FMediaVideoTrackFormat Format;
637 Возвращает GetVideoTrackFormat(TrackIndex, FormatIndex, Format) ? Format.Dim : FIntPoint::ZeroValue
```

<a id="sym-1463430"></a>

## FMediaPlayerFacade::GetVideoTrackFrameRate

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 641 · function

```
float FMediaPlayerFacade::GetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 641–645

```
643 Объявляет — FMediaVideoTrackFormat Format;
644 Возвращает GetVideoTrackFormat(TrackIndex, FormatIndex, Format) ? Format.FrameRate : 0.0f
```

<a id="sym-1463431"></a>

## FMediaPlayerFacade::GetVideoTrackFrameRates

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 648 · function

```
TRange<float> FMediaPlayerFacade::GetVideoTrackFrameRates(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 648–652

```
650 Объявляет — FMediaVideoTrackFormat Format;
651 Возвращает GetVideoTrackFormat(TrackIndex, FormatIndex, Format) ? Format.FrameRates : TRange<float>::Empty()
```

<a id="sym-1463432"></a>

## FMediaPlayerFacade::GetVideoTrackType

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 655 · function

```
FString FMediaPlayerFacade::GetVideoTrackType(int32 TrackIndex,int32 FormatIndex) const
```

AST · строки 655–659

```
657 Объявляет — FMediaVideoTrackFormat Format;
658 Возвращает GetVideoTrackFormat(TrackIndex, FormatIndex, Format) ? Format.TypeName : FString()
```

<a id="sym-1463433"></a>

## FMediaPlayerFacade::GetViewField

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 662 · function

```
bool FMediaPlayerFacade::GetViewField(float & OutHorizontal,float & OutVertical) const
```

AST · строки 662–670

```
664 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
665 Если (!CurrentPlayer.IsValid())
667   Возвращает false
669 Возвращает CurrentPlayer->GetView().GetViewField(OutHorizontal, OutVertical)
```

<a id="sym-1463434"></a>

## FMediaPlayerFacade::GetViewOrientation

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 673 · function

```
bool FMediaPlayerFacade::GetViewOrientation(FQuat & OutOrientation) const
```

AST · строки 673–681

```
675 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
676 Если (!CurrentPlayer.IsValid())
678   Возвращает false
680 Возвращает CurrentPlayer->GetView().GetViewOrientation(OutOrientation)
```

<a id="sym-1463435"></a>

## FMediaPlayerFacade::HasError

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 684 · function

```
bool FMediaPlayerFacade::HasError() const
```

AST · строки 684–692

```
686 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
687 Если (!CurrentPlayer.IsValid())
689   Возвращает bDidRecentPlayerHaveError
691 Возвращает (CurrentPlayer->GetControls().GetState() == EMediaState::Error)
```

<a id="sym-1463436"></a>

## FMediaPlayerFacade::IsBuffering

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 695 · function

```
bool FMediaPlayerFacade::IsBuffering() const
```

AST · строки 695–703

```
697 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
698 Если (!CurrentPlayer.IsValid())
700   Возвращает false
702 Возвращает EnumHasAnyFlags(CurrentPlayer->GetControls().GetStatus(), EMediaStatus::Buffering)
```

<a id="sym-1463437"></a>

## FMediaPlayerFacade::IsConnecting

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 706 · function

```
bool FMediaPlayerFacade::IsConnecting() const
```

AST · строки 706–714

```
708 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
709 Если (!CurrentPlayer.IsValid())
711   Возвращает false
713 Возвращает EnumHasAnyFlags(CurrentPlayer->GetControls().GetStatus(), EMediaStatus::Connecting)
```

<a id="sym-1463438"></a>

## FMediaPlayerFacade::IsLooping

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 717 · function

```
bool FMediaPlayerFacade::IsLooping() const
```

AST · строки 717–725

```
719 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
720 Если (!CurrentPlayer.IsValid())
722   Возвращает false
724 Возвращает CurrentPlayer->GetControls().IsLooping()
```

<a id="sym-1463439"></a>

## FMediaPlayerFacade::IsPaused

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 728 · function

```
bool FMediaPlayerFacade::IsPaused() const
```

AST · строки 728–736

```
730 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
731 Если (!CurrentPlayer.IsValid())
733   Возвращает false
735 Возвращает (CurrentPlayer->GetControls().GetState() == EMediaState::Paused)
```

<a id="sym-1463440"></a>

## FMediaPlayerFacade::IsPlaying

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 739 · function

```
bool FMediaPlayerFacade::IsPlaying() const
```

AST · строки 739–747

```
741 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
742 Если (!CurrentPlayer.IsValid())
744   Возвращает false
746 Возвращает (CurrentPlayer->GetControls().GetState() == EMediaState::Playing)
```

<a id="sym-1463441"></a>

## FMediaPlayerFacade::IsPreparing

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 750 · function

```
bool FMediaPlayerFacade::IsPreparing() const
```

AST · строки 750–758

```
752 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
753 Если (!CurrentPlayer.IsValid())
755   Возвращает false
757 Возвращает (CurrentPlayer->GetControls().GetState() == EMediaState::Preparing)
```

<a id="sym-1463442"></a>

## FMediaPlayerFacade::IsClosed

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 760 · function

```
bool FMediaPlayerFacade::IsClosed() const
```

AST · строки 760–768

```
762 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
763 Если (!CurrentPlayer.IsValid())
765   Возвращает false
767 Возвращает (CurrentPlayer->GetControls().GetState() == EMediaState::Closed)
```

<a id="sym-1463443"></a>

## FMediaPlayerFacade::IsReady

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 770 · function

```
bool FMediaPlayerFacade::IsReady() const
```

AST · строки 770–782

```
772 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
773 Если (!CurrentPlayer.IsValid())
775   Возвращает false
778 Объявляет — EMediaState State = CurrentPlayer->GetControls().GetState();
779 Возвращает ((State != EMediaState::Closed) && (State != EMediaState::Error) && (State != EMediaState::Preparing))
```

<a id="sym-1463444"></a>

## FMediaPlayerLifecycleManagerDelegateOpenRequest::FMediaPlayerLifecycleManagerDelegateOpenRequest

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 789 · function

```
FMediaPlayerLifecycleManagerDelegateOpenRequest::FMediaPlayerLifecycleManagerDelegateOpenRequest(const FString & InUrl,const IMediaOptions * InOptions,const FMediaPlayerOptions * InPlayerOptions,IMediaPlayerFactory * InPlayerFactory,TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> InReusedPlayer,bool bInWillCreatePlayer,uint32 InWillUseNewResources)
```

AST · строки 789–802

```
790 Инициализирует — : Url(InUrl) , Options(InOptions) , OptionsObject(InOptions ? InOptions->ToUObject() : nullptr) , PlayerFactory(InPlayerFactory) , ReusedPlayer(InReusedPlayer) , bWillCreatePlayer(bInWillCreatePlayer) , NewResources(InWillUseNewResources)
798 Если (InPlayerOptions)
800   Записывает в PlayerOptions значение *InPlayerOptions
```

<a id="sym-1463445"></a>

## FMediaPlayerLifecycleManagerDelegateOpenRequest::GetUrl

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 804 · function

```
const FString & FMediaPlayerLifecycleManagerDelegateOpenRequest::GetUrl() const
```

Границы Ctags · строки 804–807

```
806 Возвращает Url
```

<a id="sym-1463446"></a>

## FMediaPlayerLifecycleManagerDelegateOpenRequest::GetOptions

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 809 · function

```
const IMediaOptions * FMediaPlayerLifecycleManagerDelegateOpenRequest::GetOptions() const
```

AST · строки 809–812

```
811 Возвращает OptionsObject.IsStale() ? nullptr : Options
```

<a id="sym-1463447"></a>

## FMediaPlayerLifecycleManagerDelegateOpenRequest::GetPlayerOptions

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 814 · function

```
const FMediaPlayerOptions * FMediaPlayerLifecycleManagerDelegateOpenRequest::GetPlayerOptions() const
```

AST · строки 814–817

```
816 Возвращает PlayerOptions.IsSet() ? &PlayerOptions.GetValue() : nullptr
```

<a id="sym-1463448"></a>

## FMediaPlayerLifecycleManagerDelegateOpenRequest::GetPlayerFactory

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 819 · function

```
IMediaPlayerFactory * FMediaPlayerLifecycleManagerDelegateOpenRequest::GetPlayerFactory() const
```

AST · строки 819–822

```
821 Возвращает PlayerFactory
```

<a id="sym-1463449"></a>

## FMediaPlayerLifecycleManagerDelegateOpenRequest::WillCreateNewPlayer

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 824 · function

```
bool FMediaPlayerLifecycleManagerDelegateOpenRequest::WillCreateNewPlayer() const
```

AST · строки 824–827

```
826 Возвращает bWillCreatePlayer
```

<a id="sym-1463450"></a>

## FMediaPlayerLifecycleManagerDelegateOpenRequest::WillUseNewResources

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 829 · function

```
bool FMediaPlayerLifecycleManagerDelegateOpenRequest::WillUseNewResources(uint32 ResourceFlags) const
```

AST · строки 829–832

```
831 Возвращает !!(NewResources & ResourceFlags)
```

<a id="sym-1463451"></a>

## FMediaPlayerLifecycleManagerDelegateOpenRequest::GetReusedPlayer

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 834 · function

```
const TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> & FMediaPlayerLifecycleManagerDelegateOpenRequest::GetReusedPlayer() const
```

Границы Ctags · строки 834–837

```
836 Возвращает ReusedPlayer
```

<a id="sym-1463452"></a>

## FMediaPlayerLifecycleManagerDelegateControl::FMediaPlayerLifecycleManagerDelegateControl

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 853 · function

```
FMediaPlayerLifecycleManagerDelegateControl::FMediaPlayerLifecycleManagerDelegateControl(TWeakPtr<FMediaPlayerFacade,ESPMode::ThreadSafe> InFacade)
```

AST · строки 853–853

```
853 Инициализирует — : Facade(InFacade), InstanceID(~0), SubmittedRequest(false)
853 Пустое тело функции.
```

<a id="sym-1463453"></a>

## FMediaPlayerLifecycleManagerDelegateControl::~FMediaPlayerLifecycleManagerDelegateControl

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 855 · function

```
FMediaPlayerLifecycleManagerDelegateControl::~FMediaPlayerLifecycleManagerDelegateControl()
```

AST · строки 855–864

```
857 Если (!SubmittedRequest)
859   Если (TSharedPtr<FMediaPlayerFacade, ESPMode::ThreadSafe> PinnedFacade = Facade.Pin())
861     Вызывает PinnedFacade->ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
```

<a id="sym-1463454"></a>

## FMediaPlayerLifecycleManagerDelegateControl::SubmitOpenRequest

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 866 · function

```
bool FMediaPlayerLifecycleManagerDelegateControl::SubmitOpenRequest(IMediaPlayerLifecycleManagerDelegate::IOpenRequestRef && OpenRequest)
```

AST · строки 866–880

```
868 Если (TSharedPtr<FMediaPlayerFacade, ESPMode::ThreadSafe> PinnedFacade = Facade.Pin())
870   Объявляет — const FMediaPlayerLifecycleManagerDelegateOpenRequest* OR = static_cast<const FMediaPlayerLifecycleManagerDelegateOpenRequest*>(OpenRequest.Get());
871   Если (PinnedFacade->ContinueOpen(AsShared(), OR->GetUrl(), OR->GetOptions(), OR->GetPlayerOptions(), OR->GetPlayerFactory(), OR->GetReusedPlayer(), OR->WillCreateNewPlayer(), InstanceID))
873     Записывает в SubmittedRequest значение true
877   Возвращает true
879 Возвращает false
```

<a id="sym-1463455"></a>

## FMediaPlayerLifecycleManagerDelegateControl::GetFacade

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 882 · function

```
TSharedPtr<FMediaPlayerFacade,ESPMode::ThreadSafe> FMediaPlayerLifecycleManagerDelegateControl::GetFacade() const
```

Возвращает результат Facade.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–885

```
884 Возвращает Facade.Pin()
```

<a id="sym-1463456"></a>

## FMediaPlayerLifecycleManagerDelegateControl::GetMediaPlayerInstanceID

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 887 · function

```
uint64 FMediaPlayerLifecycleManagerDelegateControl::GetMediaPlayerInstanceID() const
```

AST · строки 887–890

```
889 Возвращает InstanceID
```

<a id="sym-1463457"></a>

## FMediaPlayerLifecycleManagerDelegateControl::SetInstanceID

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 892 · function

```
void FMediaPlayerLifecycleManagerDelegateControl::SetInstanceID(uint64 InInstanceID)
```

Выполняет присваивание InstanceID из InInstanceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 892–895

```
894 Записывает в InstanceID значение InInstanceID
```

<a id="sym-1463458"></a>

## FMediaPlayerLifecycleManagerDelegateControl::Reset

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 897 · function

```
void FMediaPlayerLifecycleManagerDelegateControl::Reset()
```

Выполняет присваивание SubmittedRequest из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 897–900

```
899 Записывает в SubmittedRequest значение true
```

<a id="sym-1463459"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerOpen

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 910 · function

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerOpen(IMediaPlayerLifecycleManagerDelegate::IControlRef & NewLifecycleManagerDelegateControl,const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions,IMediaPlayerFactory * PlayerFactory,bool bWillCreatePlayer,uint32 WillUseNewResources,uint64 NewPlayerInstanceID)
```

AST · строки 910–934

```
912 Вызывает check(IsInGameThread() || IsInSlateThread())
914 Если (IMediaPlayerLifecycleManagerDelegate* Delegate = MediaModule->GetPlayerLifecycleManagerDelegate())
916   Записывает в NewLifecycleManagerDelegateControl значение MakeShared<FMediaPlayerLifecycleManagerDelegateControl, ESPMode::ThreadSafe>(AsShared())
917   Если (NewLifecycleManagerDelegateControl.IsValid())
920     Вызывает static_cast<FMediaPlayerLifecycleManagerDelegateControl*>(NewLifecycleManagerDelegateControl.Get())->SetInstanceID(NewPlayerInstanceID)
922     Объявляет — IMediaPlayerLifecycleManagerDelegate::IOpenRequestRef OpenRequest(new FMediaPlayerLifecycleManagerDelegateOpenRequest(Url, Options, PlayerOptions, PlayerFactory, !bWillCreatePlayer ? Player : TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe>(), bWillCreatePlayer, WillUseNewResources));
923     Если (OpenRequest.IsValid())
925       Если (Delegate->OnMediaPlayerOpen(NewLifecycleManagerDelegateControl, OpenRequest))
927         Возвращает true
930     Вызывает static_cast<FMediaPlayerLifecycleManagerDelegateControl*>(NewLifecycleManagerDelegateControl.Get())->Reset()
933 Возвращает false
```

<a id="sym-1463460"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerCreated

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 936 · function

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerCreated()
```

AST · строки 936–950

```
938 Вызывает check(IsInGameThread() || IsInSlateThread())
939 Вызывает check(Player.IsValid())
941 Если (LifecycleManagerDelegateControl.IsValid())
943   Если (IMediaPlayerLifecycleManagerDelegate* Delegate = MediaModule->GetPlayerLifecycleManagerDelegate())
945     Вызывает Delegate->OnMediaPlayerCreated(LifecycleManagerDelegateControl)
946     Возвращает true
949 Возвращает false
```

<a id="sym-1463461"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerCreateFailed

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 952 · function

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerCreateFailed()
```

AST · строки 952–965

```
954 Вызывает check(IsInGameThread() || IsInSlateThread())
956 Если (LifecycleManagerDelegateControl.IsValid())
958   Если (IMediaPlayerLifecycleManagerDelegate* Delegate = MediaModule->GetPlayerLifecycleManagerDelegate())
960     Вызывает Delegate->OnMediaPlayerCreateFailed(LifecycleManagerDelegateControl)
961     Возвращает true
964 Возвращает false
```

<a id="sym-1463462"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerClosed

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 967 · function

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerClosed()
```

AST · строки 967–980

```
969 Вызывает check(IsInGameThread() || IsInSlateThread())
971 Если (LifecycleManagerDelegateControl.IsValid())
973   Если (IMediaPlayerLifecycleManagerDelegate* Delegate = MediaModule->GetPlayerLifecycleManagerDelegate())
975     Вызывает Delegate->OnMediaPlayerClosed(LifecycleManagerDelegateControl)
976     Возвращает true
979 Возвращает false
```

<a id="sym-1463463"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerDestroyed

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 982 · function

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerDestroyed()
```

AST · строки 982–995

```
984 Вызывает check(IsInGameThread() || IsInSlateThread())
986 Если (LifecycleManagerDelegateControl.IsValid())
988   Если (IMediaPlayerLifecycleManagerDelegate* Delegate = MediaModule->GetPlayerLifecycleManagerDelegate())
990     Вызывает Delegate->OnMediaPlayerDestroyed(LifecycleManagerDelegateControl)
991     Возвращает true
994 Возвращает false
```

<a id="sym-1463464"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerResourcesReleased

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 997 · function

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerResourcesReleased(uint32 ResourceFlags)
```

AST · строки 997–1010

```
999 Вызывает check(IsInGameThread() || IsInSlateThread())
1001 Если (LifecycleManagerDelegateControl.IsValid())
1003   Если (IMediaPlayerLifecycleManagerDelegate* Delegate = MediaModule->GetPlayerLifecycleManagerDelegate())
1005     Вызывает Delegate->OnMediaPlayerResourcesReleased(LifecycleManagerDelegateControl, ResourceFlags)
1006     Возвращает true
1009 Возвращает false
```

<a id="sym-1463465"></a>

## FMediaPlayerFacade::DestroyPlayer

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1014 · function

```
void FMediaPlayerFacade::DestroyPlayer()
```

AST · строки 1014–1029

```
1016 Объявляет — FScopeLock Lock(&CriticalSection);
1018 Если (!Player.IsValid())
1020   Завершает вызов без значения
1023 Вызывает Player.Reset()
1024 Вызывает NotifyLifetimeManagerDelegate_PlayerDestroyed()
1025 Если (!PlayerUsesResourceReleaseNotification)
1027   Вызывает NotifyLifetimeManagerDelegate_PlayerResourcesReleased(IMediaPlayerLifecycleManagerDelegate::ResourceFlags_All)
```

<a id="sym-1463466"></a>

## FMediaPlayerFacade::Open

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1031 · function

```
bool FMediaPlayerFacade::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions)
```

AST · строки 1031–1085

```
1033 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaUtils_FacadeOpen)
1035 Вызывает ActivePlayerOptions.Reset()
1037 Если (IsRunningDedicatedServer())
1039   Возвращает false
1042 Вызывает Close()
1044 Если (Url.IsEmpty())
1046   Возвращает false
1049 Вызывает check(MediaModule)
1052 Объявляет — IMediaPlayerFactory* PlayerFactory = GetPlayerFactoryForUrl(Url, Options);
1053 Если (PlayerFactory == nullptr)
1055   Возвращает false
1058 Операция — IMediaPlayerFactory* OldFactory(Player.IsValid() ? MediaModule->GetPlayerFactory(Player->GetPlayerPluginGUID()) : nullptr)
1060 Объявляет — bool bWillCreatePlayer = (!Player.IsValid() || PlayerFactory != OldFactory);
1061 Объявляет — uint64 NewPlayerInstanceID;
1062 Объявляет — uint32 WillUseNewResources;
1064 Если (bWillCreatePlayer)
1066   Записывает в NewPlayerInstanceID значение MediaModule->CreateMediaPlayerInstanceID()
1067   Записывает в WillUseNewResources значение IMediaPlayerLifecycleManagerDelegate::ResourceFlags_All
1069 Иначе
1071   Вызывает check(Player.IsValid())
1072   Записывает в NewPlayerInstanceID значение PlayerInstanceID
1073   Записывает в WillUseNewResources значение Player->GetNewResourcesOnOpen()
1076 Объявляет — IMediaPlayerLifecycleManagerDelegate::IControlRef NewLifecycleManagerDelegateControl;
1077 Если (FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerOpen(NewLifecycleManagerDelegateControl, Url, Options, PlayerOptions, PlayerFactory, bWillCreatePlayer, WillUseNewResources, NewPlayerInstanceID))
1080   Возвращает true
1084 Возвращает ContinueOpen(NewLifecycleManagerDelegateControl, Url, Options, PlayerOptions, PlayerFactory, Player, bWillCreatePlayer, NewPlayerInstanceID)
```

<a id="sym-1463467"></a>

## FMediaPlayerFacade::ContinueOpen

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1087 · function

```
bool FMediaPlayerFacade::ContinueOpen(IMediaPlayerLifecycleManagerDelegate::IControlRef NewLifecycleManagerDelegateControl,const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions,IMediaPlayerFactory * PlayerFactory,TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> ReusedPlayer,bool bCreateNewPlayer,uint64 NewPlayerInstanceID)
```

AST · строки 1087–1212

```
1090 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> NewPlayer(bCreateNewPlayer ? PlayerFactory->CreatePlayer(*this) : ReusedPlayer);
1094 Если (NewPlayer != Player)
1096   Вызывает DestroyPlayer()
1098   Операция — class FAsyncResourceReleaseNotification : public IMediaPlayer::IAsyncResourceReleaseNotification { public: FAsyncResourceReleaseNotification(IMediaPlayerLifecycleManagerDelegate::IControlRef InDelegateControl) : DelegateControl(InDelegateControl) {} virtual void Signal(uint32 ResourceFlags) override { TFunction<void()> NotifyTask = [TargetDelegateControl = DelegateControl, ResourceFlags]() { // Get MediaModule & check if it is already unloaded... IMediaModule* TargetMediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media"); if (TargetMediaModule) { // Delegate still there? if (IMediaPlayerLifecycleManagerDelegate* Delegate = TargetMediaModule->GetPlayerLifecycleManagerDelegate()) { // Notify it! Delegate->OnMediaPlayerResourcesReleased(TargetDelegateControl, ResourceFlags); } } }; Async(EAsyncExecution::TaskGraphMainThread, NotifyTask); }; IMediaModule* MediaModule; IMediaPlayerLifecycleManagerDelegate::IControlRef DelegateControl; }
1126   Объявляет — FScopeLock Lock(&CriticalSection);
1127   Записывает в Player значение NewPlayer
1128   Записывает в PlayerInstanceID значение NewPlayerInstanceID
1129   Записывает в LifecycleManagerDelegateControl значение NewLifecycleManagerDelegateControl
1130   Записывает в PlayerUsesResourceReleaseNotification значение LifecycleManagerDelegateControl.IsValid() ? Player->SetAsyncResourceReleaseNotification(TSharedRef<IMediaPlayer::IAsyncResourceReleaseNotification, ESPMode::ThreadSafe>(new FAsyncResourceReleaseNotification(LifecycleManagerDelegateControl))) : false
1132 Иначе
1134   Записывает в LifecycleManagerDelegateControl значение NewLifecycleManagerDelegateControl
1137 Объявляет — bool bIsRequestInvalid = (Player == nullptr);
1139 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1140   Записывает в bIsRequestInvalid значение bIsRequestInvalid || UE::MediaUtils::Private::CVarTestForcePlayerCreateFailed.GetValueOnAnyThread()
1143 Если (bIsRequestInvalid)
1145   Вызывает NotifyLifetimeManagerDelegate_PlayerCreateFailed()
1147   Вызывает MediaModule->GetTicker().RemoveTickable(AsShared())
1148   Возвращает false
1153 Вызывает MediaModule->GetTicker().AddTickable(AsShared())
1156 Вызывает Player->SetGuid(PlayerGuid)
1158 Записывает в CurrentUrl значение Url
1160 Если (PlayerOptions)
1162   Записывает в ActivePlayerOptions значение *PlayerOptions
1166 Если (!Player->Open(Url, Options, PlayerOptions))
1168   Вызывает NotifyLifetimeManagerDelegate_PlayerCreateFailed()
1169   Вызывает CurrentUrl.Empty()
1170   Вызывает ActivePlayerOptions.Reset()
1172   Возвращает false
1175 Ветка препроцессора — #if WITH_EDITOR
1177   Если (Player->ShouldAutoRecordSourceOpenedEvent())
1179     Вызывает Player->RecordSourceOpenedEvent()
1184 Объявляет — FScopeLock Lock(&TimeValueLock);
1186 Записывает в BlockOnRangeDisabled значение false
1187 Вызывает BlockOnRange.OnFlush()
1188 Записывает в LastVideoSampleProcessedTimeRange значение TRange<FMediaTimeStamp>::Empty()
1189 Вызывает LastAudioSampleProcessedTime.Invalidate()
1190 Вызывает CurrentFrameVideoTimeStamp.Invalidate()
1191 Вызывает CurrentFrameVideoDisplayTimeStamp.Invalidate()
1192 Вызывает CurrentFrameAudioTimeStamp.Invalidate()
1194 Вызывает NextEstVideoTimeAtFrameStart.Invalidate()
1195 Вызывает SeekTargetTime.Invalidate()
1196 Вызывает NextSeekTime.Reset()
1197 Вызывает NextSequenceIndex.Reset()
1198 Если (Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
1200   Записывает в NextSequenceIndex значение 0
1204 Вызывает ResetTracks()
1206 Если (bCreateNewPlayer)
1208   Вызывает NotifyLifetimeManagerDelegate_PlayerCreated()
1211 Возвращает true
```

<a id="sym-1463468"></a>

## FMediaPlayerFacade::ContinueOpen::FAsyncResourceReleaseNotification::FAsyncResourceReleaseNotification

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1101 · function

```
FMediaPlayerFacade::ContinueOpen::FAsyncResourceReleaseNotification::FAsyncResourceReleaseNotification(IMediaPlayerLifecycleManagerDelegate::IControlRef InDelegateControl)
```

AST · строки 1101–1101

```
1101 Инициализирует — : DelegateControl(InDelegateControl)
1101 Пустое тело функции.
```

<a id="sym-1463469"></a>

## FMediaPlayerFacade::ContinueOpen::FAsyncResourceReleaseNotification::Signal

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1103 · function

```
void FMediaPlayerFacade::ContinueOpen::FAsyncResourceReleaseNotification::Signal(uint32 ResourceFlags)
```

AST · строки 1103–1120

```
1105 Объявляет — TFunction<void()> NotifyTask = [TargetDelegateControl = DelegateControl, ResourceFlags]() { // Get MediaModule & check if it is already unloaded... IMediaModule* TargetMediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media"); if (TargetMediaModule) { // Delegate still there? if (IMediaPlayerLifecycleManagerDelegate* Delegate = TargetMediaModule->GetPlayerLifecycleManagerDelegate()) { // Notify it! Delegate->OnMediaPlayerResourcesReleased(TargetDelegateControl, ResourceFlags); } } };
1119 Вызывает Async(EAsyncExecution::TaskGraphMainThread, NotifyTask)
```

<a id="sym-1463470"></a>

## FMediaPlayerFacade::ContinueOpen::FAsyncResourceReleaseNotification::Signal::__anonc344efd40102

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1106 · function

```
FMediaPlayerFacade::ContinueOpen::FAsyncResourceReleaseNotification::Signal::__anonc344efd40102()
```

Лямбда AST · строки 1106–1118

```
1105 Захват лямбды — [TargetDelegateControl = DelegateControl, ResourceFlags]
1108 Объявляет — IMediaModule* TargetMediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
1109 Если (TargetMediaModule)
1112   Если (IMediaPlayerLifecycleManagerDelegate* Delegate = TargetMediaModule->GetPlayerLifecycleManagerDelegate())
1115     Вызывает Delegate->OnMediaPlayerResourcesReleased(TargetDelegateControl, ResourceFlags)
```

<a id="sym-1463471"></a>

## FMediaPlayerFacade::QueryCacheState

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1215 · function

```
void FMediaPlayerFacade::QueryCacheState(EMediaTrackType TrackType,EMediaCacheState State,TRangeSet<FTimespan> & OutTimeRanges) const
```

AST · строки 1215–1240

```
1217 Если (!Player.IsValid())
1219   Завершает вызов без значения
1222 Если (State == EMediaCacheState::Cached)
1224   Если (TrackType == EMediaTrackType::Audio)
1226     Вызывает Cache->GetCachedAudioSampleRanges(OutTimeRanges)
1228   Иначе
1228     Если (TrackType == EMediaTrackType::Video)
1230       Вызывает Cache->GetCachedVideoSampleRanges(OutTimeRanges)
1233 Иначе
1235   Если (TrackType == EMediaTrackType::Video)
1237     Вызывает Player->GetCache().QueryCacheState(State, OutTimeRanges)
```

<a id="sym-1463472"></a>

## FMediaPlayerFacade::Seek

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1243 · function

```
bool FMediaPlayerFacade::Seek(const FTimespan & InTime)
```

AST · строки 1243–1317

```
1245 Вызывает TimeValueLock.Lock()
1246 Вызывает NextSeekTime.Reset()
1247 Вызывает TimeValueLock.Unlock()
1249 Объявляет — auto CurrentPlayer = Player;
1251 Если (!CurrentPlayer.IsValid())
1253   Возвращает false
1256 Объявляет — FTimespan Duration = CurrentPlayer->GetControls().GetDuration();
1258 Объявляет — FTimespan Time;
1259 Если (IsDurationValidAndFinite(Duration))
1261   Объявляет — const TRange<FTimespan> ActiveRange = GetActivePlaybackRange();
1263   Если (CurrentPlayer->GetControls().IsLooping())
1265     Объявляет — const FTimespan ActiveRangeDuration = ActiveRange.GetUpperBoundValue() - ActiveRange.GetLowerBoundValue();
1266     Записывает в Time значение WrappedModulo(InTime - ActiveRange.GetLowerBoundValue(), ActiveRangeDuration) + ActiveRange.GetLowerBoundValue()
1268   Иначе
1270     Записывает в Time значение FTimespan(FMath::Clamp(InTime.GetTicks(), ActiveRange.GetLowerBoundValue().GetTicks(), ActiveRange.GetUpperBoundValue().GetTicks()))
1273 Иначе
1275   Записывает в Time значение InTime
1278 Объявляет — FMediaSeekParams SeekParams;
1280 Объявляет — TOptional<int32> SequenceIndexNow = NextSequenceIndex;
1281 Если (CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
1283   Записывает в SeekParams.NewSequenceIndex значение NextSequenceIndex = NextSequenceIndex.Get(0) + 1
1286 Если (!CurrentPlayer->GetControls().Seek(Time, SeekParams))
1289   Записывает в NextSequenceIndex значение SequenceIndexNow
1290   Возвращает false
1294 Объявляет — FScopeLock Lock(&CriticalSection);
1296 Если (CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
1300   Вызывает PrepareSampleQueueForSequenceIndex()
1301   Вызывает Flush(CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::PlayerUsesInternalFlushOnSeek), true)
1303 Иначе
1306   Если (CurrentPlayer->FlushOnSeekStarted())
1308     Вызывает Flush(CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::PlayerUsesInternalFlushOnSeek), false)
1313 Вызывает TimeValueLock.Lock()
1314 Записывает в SeekTargetTime значение FMediaTimeStamp(Time, NextSequenceIndex.Get(0), 0)
1315 Вызывает TimeValueLock.Unlock()
1316 Возвращает true
```

<a id="sym-1463473"></a>

## FMediaPlayerFacade::IsSeeking

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1319 · function

```
bool FMediaPlayerFacade::IsSeeking() const
```

AST · строки 1319–1323

```
1321 Объявляет — FScopeLock Lock(&TimeValueLock);
1322 Возвращает SeekTargetTime.IsValid()
```

<a id="sym-1463474"></a>

## FMediaPlayerFacade::GetSeekTarget

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1325 · function

```
FMediaTimeStamp FMediaPlayerFacade::GetSeekTarget() const
```

AST · строки 1325–1329

```
1327 Объявляет — FScopeLock Lock(&TimeValueLock);
1328 Возвращает SeekTargetTime
```

<a id="sym-1463475"></a>

## FMediaPlayerFacade::SetNextSeek

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1331 · function

```
void FMediaPlayerFacade::SetNextSeek(const FTimespan & InTime)
```

AST · строки 1331–1335

```
1333 Объявляет — FScopeLock Lock(&TimeValueLock);
1334 Записывает в NextSeekTime значение InTime
```

<a id="sym-1463476"></a>

## FMediaPlayerFacade::SetBlockOnTime

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1337 · function

```
void FMediaPlayerFacade::SetBlockOnTime(const FTimespan & Time)
```

AST · строки 1337–1357

```
1339 Ветка препроцессора — #if !MEDIAPLAYERFACADE_DISABLE_BLOCKING
1340   Если (!Player.IsValid() || !Player->GetControls().CanControl(EMediaControl::BlockOnFetch))
1342     Завершает вызов без значения
1345   Если (Time == FTimespan::MinValue())
1347     Вызывает BlockOnRange.SetRange(TRange<FTimespan>::Empty())
1348     Вызывает Player->GetControls().SetBlockingPlaybackHint(false)
1350   Иначе
1352     Объявляет — TRange<FTimespan> Range = TRange<FTimespan>::Inclusive(Time, Time);
1353     Вызывает BlockOnRange.SetRange(Range)
1354     Вызывает Player->GetControls().SetBlockingPlaybackHint(true)
```

<a id="sym-1463477"></a>

## FMediaPlayerFacade::SetBlockOnTimeRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1360 · function

```
void FMediaPlayerFacade::SetBlockOnTimeRange(const TRange<FTimespan> & TimeRange)
```

AST · строки 1360–1365

```
1362 Ветка препроцессора — #if !MEDIAPLAYERFACADE_DISABLE_BLOCKING
1363   Вызывает BlockOnRange.SetRange(TimeRange)
```

<a id="sym-1463478"></a>

## FMediaPlayerFacade::FBlockOnRange::OnFlush

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1368 · function

```
void FMediaPlayerFacade::FBlockOnRange::OnFlush()
```

Границы Ctags · строки 1368–1374

```
1370 Записывает в LastProcessedTimeRange значение TRange<FTimespan>::Empty()
1371 Записывает в OnBlockSequenceIndex значение 0
1372 Записывает в OnBlockLoopIndexOffset значение 0
1373 Записывает в RangeIsDirty значение true
```

<a id="sym-1463479"></a>

## FMediaPlayerFacade::FBlockOnRange::OnSeek

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1377 · function

```
void FMediaPlayerFacade::FBlockOnRange::OnSeek(int32 PrimaryIndex)
```

Границы Ctags · строки 1377–1383

```
1379 Записывает в LastProcessedTimeRange значение TRange<FTimespan>::Empty()
1380 Записывает в OnBlockSequenceIndex значение PrimaryIndex
1381 Записывает в OnBlockLoopIndexOffset значение 0
1382 Записывает в RangeIsDirty значение true
```

<a id="sym-1463480"></a>

## FMediaPlayerFacade::FBlockOnRange::SetRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1386 · function

```
void FMediaPlayerFacade::FBlockOnRange::SetRange(const TRange<FTimespan> & NewRange)
```

Границы Ctags · строки 1386–1400

```
1388 Если (CurrentTimeRange != NewRange)
1390   Если (NewRange.HasLowerBound() && NewRange.HasUpperBound() && NewRange.GetLowerBoundValue().GetTicks() <= NewRange.GetUpperBoundValue().GetTicks())
1392     Записывает в CurrentTimeRange значение NewRange
1393     Записывает в RangeIsDirty значение true
1395   Иначе
1397     Вызывает Reset()
```

<a id="sym-1463481"></a>

## FMediaPlayerFacade::FBlockOnRange::IsSet

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1403 · function

```
bool FMediaPlayerFacade::FBlockOnRange::IsSet() const
```

Границы Ctags · строки 1403–1412

```
1405 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Facade->Player);
1407 Если (!RangeIsDirty)
1409   Возвращает !BlockOnRange.IsEmpty()
1411 Возвращает !CurrentTimeRange.IsEmpty() && CurrentPlayer.IsValid() && CurrentPlayer->GetControls().CanControl(EMediaControl::BlockOnFetch)
```

<a id="sym-1463482"></a>

## FMediaPlayerFacade::FBlockOnRange::GetRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1415 · function

```
const TRange<FMediaTimeStamp> & FMediaPlayerFacade::FBlockOnRange::GetRange() const
```

Границы Ctags · строки 1415–1540

```
1417 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Facade->Player);
1419 Если (!RangeIsDirty || !CurrentPlayer.IsValid())
1421   Возвращает BlockOnRange
1425 Если (CurrentTimeRange.IsEmpty() || !CurrentPlayer->GetControls().CanControl(EMediaControl::BlockOnFetch) || CurrentTimeRange.GetLowerBoundValue().GetTicks() > CurrentTimeRange.GetUpperBoundValue().GetTicks() || CurrentPlayer->GetControls().GetDuration().GetTicks() <= 0)
1429   Записывает в LastProcessedTimeRange значение TRange<FTimespan>::Empty()
1430   Записывает в BlockOnRange значение TRange<FMediaTimeStamp>::Empty()
1431   Вызывает CurrentPlayer->GetControls().SetBlockingPlaybackHint(false)
1432   Возвращает BlockOnRange
1435 Объявляет — EMediaState PlayerState = CurrentPlayer->GetControls().GetState();
1436 Если (PlayerState != EMediaState::Paused && PlayerState != EMediaState::Playing)
1440   Объявляет — static auto EmptyRange(TRange<FMediaTimeStamp>::Empty());
1441   Возвращает EmptyRange
1444 Объявляет — const int64 StartTicks = CurrentTimeRange.GetLowerBoundValue().GetTicks();
1445 Объявляет — const int64 EndExclusiveTicks = CurrentTimeRange.GetUpperBoundValue().GetTicks();
1446 Объявляет — const int64 DurationTicks = CurrentPlayer->GetControls().GetDuration().GetTicks();
1458 Если (!CurrentPlayer->GetControls().IsLooping())
1460   Объявляет — FTimespan Start(CurrentTimeRange.GetLowerBoundValue());
1461   Объявляет — FTimespan End(CurrentTimeRange.GetUpperBoundValue());
1462   Объявляет — const int32 LoopIdx = LastProcessedTimeRange.IsEmpty() ? 0 : LastProcessedTimeRange.GetLowerBoundValue().GetTicks() / DurationTicks;
1463   Записывает в BlockOnRange значение TRange<FMediaTimeStamp>(FMediaTimeStamp(Start, OnBlockSequenceIndex, OnBlockLoopIndexOffset + LoopIdx), FMediaTimeStamp(End, OnBlockSequenceIndex, OnBlockLoopIndexOffset + LoopIdx))
1465 Иначе
1473   Если (!IsDurationValidAndFinite(CurrentPlayer->GetControls().GetDuration()))
1476     Записывает в BlockOnRange значение TRange<FMediaTimeStamp>::Empty()
1477     Вызывает CurrentPlayer->GetControls().SetBlockingPlaybackHint(false)
1478     Возвращает BlockOnRange
1481   Объявляет — FMediaTimeStamp t0, t1;
1482   Вызывает t0.SetTime(FTimespan(StartTicks % DurationTicks)).SetSequenceIndex(OnBlockSequenceIndex).SetLoopIndex(StartTicks / DurationTicks)
1483   Вызывает t1.SetTime(FTimespan(EndExclusiveTicks% DurationTicks)).SetSequenceIndex(OnBlockSequenceIndex).SetLoopIndex(EndExclusiveTicks / DurationTicks)
1484   Объявляет — const bool bReverse = (Facade->GetUnpausedRate() < 0.0f);
1486   Если (LastProcessedTimeRange.IsEmpty())
1494     Записывает в OnBlockLoopIndexOffset значение !bReverse ? -t0.GetLoopIndex() : -t1.GetLoopIndex()
1496   Иначе
1505     Если (!bReverse)
1507       Если (LastProcessedTimeRange.GetLowerBoundValue() > CurrentTimeRange.GetLowerBoundValue())
1510         Объявляет — const int32 LastRangeLoopIdx = LastProcessedTimeRange.GetLowerBoundValue().GetTicks() / DurationTicks;
1511         Обновляет OnBlockLoopIndexOffset операцией += с LastRangeLoopIdx + 1
1514     Иначе
1516       Если (LastProcessedTimeRange.GetLowerBoundValue() < CurrentTimeRange.GetLowerBoundValue())
1519         Объявляет — const int32 ThisRangeLoopIdx = t0.GetLoopIndex();
1520         Обновляет OnBlockLoopIndexOffset операцией -= с ThisRangeLoopIdx + 1
1526   Вызывает t0.AdjustLoopIndex(OnBlockLoopIndexOffset)
1527   Вызывает t1.AdjustLoopIndex(OnBlockLoopIndexOffset)
1528   Записывает в BlockOnRange значение TRange<FMediaTimeStamp>(t0, t1)
1529   Вызывает check(!BlockOnRange.IsEmpty())
1536 Вызывает CurrentPlayer->GetControls().SetBlockingPlaybackHint(!BlockOnRange.IsEmpty())
1537 Записывает в LastProcessedTimeRange значение CurrentTimeRange
1538 Записывает в RangeIsDirty значение false
1539 Возвращает BlockOnRange
```

<a id="sym-1463483"></a>

## FMediaPlayerFacade::SetCacheWindow

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1543 · function

```
void FMediaPlayerFacade::SetCacheWindow(FTimespan Ahead,FTimespan Behind)
```

Передаёт управление Cache->SetCacheWindow с аргументами Ahead, Behind. Сам вызов записан как отдельная инструкция.

AST · строки 1543–1546

```
1545 Вызывает Cache->SetCacheWindow(Ahead, Behind)
```

<a id="sym-1463484"></a>

## FMediaPlayerFacade::SetGuid

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1549 · function

```
void FMediaPlayerFacade::SetGuid(FGuid & Guid)
```

Выполняет присваивание PlayerGuid из Guid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1549–1552

```
1551 Записывает в PlayerGuid значение Guid
```

<a id="sym-1463485"></a>

## FMediaPlayerFacade::SetLooping

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1555 · function

```
bool FMediaPlayerFacade::SetLooping(bool Looping)
```

AST · строки 1555–1558

```
1557 Возвращает Player.IsValid() && Player->GetControls().SetLooping(Looping)
```

<a id="sym-1463486"></a>

## FMediaPlayerFacade::SetMediaOptions

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1561 · function

```
void FMediaPlayerFacade::SetMediaOptions(const IMediaOptions * Options)
```

AST · строки 1561–1563

```
1562 Пустое тело функции.
```

<a id="sym-1463487"></a>

## FMediaPlayerFacade::SetRate

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1566 · function

```
bool FMediaPlayerFacade::SetRate(float Rate)
```

AST · строки 1566–1630

```
1569 Объявляет — FScopeLock Lock(&CriticalSection);
1571 Если (!Player.IsValid())
1573   Возвращает false
1577 Объявляет — bool bRateOk = true;
1578 Если (Rate != 0.0f && !(Player->GetControls().GetSupportedRates(EMediaRateThinning::Thinned).Contains(Rate) || Player->GetControls().GetSupportedRates(EMediaRateThinning::Unthinned).Contains(Rate)))
1582   Записывает в Rate значение 0.0f
1583   Записывает в bRateOk значение false
1587 Если (!Player->GetControls().SetRate(Rate))
1589   Возвращает false
1594 Если (CurrentRate == Rate)
1597   Возвращает bRateOk
1601 Объявляет — FMediaSampleSinkEventData Data;
1602 Записывает в Data.PlaybackRateChanged.PlaybackRate значение Rate
1603 Вызывает SendSinkEvent(EMediaSampleSinkEvent::PlaybackRateChanged, Data)
1605 Если ((LastRate * Rate) < 0.0f)
1608   Вызывает Flush(Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2), false)
1610 Иначе
1612   Если (Rate == 0.0f)
1615     Если (TSharedPtr<FMediaAudioSampleSink, ESPMode::ThreadSafe> AudioSink = PrimaryAudioSink.Pin())
1617       Вызывает AudioSink->InvalidateAudioTime()
1623 Если (Rate != 0.0)
1625   Записывает в LastRate значение Rate
1627 Записывает в CurrentRate значение Rate
1629 Возвращает bRateOk
```

<a id="sym-1463488"></a>

## FMediaPlayerFacade::SetNativeVolume

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1633 · function

```
bool FMediaPlayerFacade::SetNativeVolume(float Volume)
```

AST · строки 1633–1636

```
1635 Возвращает Player.IsValid() ? Player->SetNativeVolume(Volume) : false
```

<a id="sym-1463489"></a>

## FMediaPlayerFacade::SetTrackFormat

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1639 · function

```
bool FMediaPlayerFacade::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST · строки 1639–1642

```
1641 Возвращает Player.IsValid() ? Player->GetTracks().SetTrackFormat((EMediaTrackType)TrackType, TrackIndex, FormatIndex) : false
```

<a id="sym-1463490"></a>

## FMediaPlayerFacade::SetVideoTrackFrameRate

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1645 · function

```
bool FMediaPlayerFacade::SetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex,float FrameRate)
```

AST · строки 1645–1648

```
1647 Возвращает Player.IsValid() ? Player->GetTracks().SetVideoTrackFrameRate(TrackIndex, FormatIndex, FrameRate) : false
```

<a id="sym-1463491"></a>

## FMediaPlayerFacade::SetViewField

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1651 · function

```
bool FMediaPlayerFacade::SetViewField(float Horizontal,float Vertical,bool Absolute)
```

AST · строки 1651–1654

```
1653 Возвращает Player.IsValid() && Player->GetView().SetViewField(Horizontal, Vertical, Absolute)
```

<a id="sym-1463492"></a>

## FMediaPlayerFacade::SetViewOrientation

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1657 · function

```
bool FMediaPlayerFacade::SetViewOrientation(const FQuat & Orientation,bool Absolute)
```

AST · строки 1657–1660

```
1659 Возвращает Player.IsValid() && Player->GetView().SetViewOrientation(Orientation, Absolute)
```

<a id="sym-1463493"></a>

## FMediaPlayerFacade::SupportsRate

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1663 · function

```
bool FMediaPlayerFacade::SupportsRate(float Rate,bool Unthinned) const
```

AST · строки 1663–1667

```
1665 Объявляет — EMediaRateThinning Thinning = Unthinned ? EMediaRateThinning::Unthinned : EMediaRateThinning::Thinned;
1666 Возвращает Player.IsValid() && Player->GetControls().GetSupportedRates(Thinning).Contains(Rate)
```

<a id="sym-1463494"></a>

## FMediaPlayerFacade::GetPlaybackTimeRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1669 · function

```
TRange<FTimespan> FMediaPlayerFacade::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet) const
```

AST · строки 1669–1673

```
1671 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
1672 Возвращает CurrentPlayer.IsValid() ? CurrentPlayer->GetControls().GetPlaybackTimeRange(InRangeToGet) : TRange<FTimespan>()
```

<a id="sym-1463495"></a>

## FMediaPlayerFacade::SetPlaybackTimeRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1675 · function

```
bool FMediaPlayerFacade::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

AST · строки 1675–1679

```
1677 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
1678 Возвращает CurrentPlayer.IsValid() ? CurrentPlayer->GetControls().SetPlaybackTimeRange(InTimeRange) : false
```

<a id="sym-1463496"></a>

## FMediaPlayerFacade::SetLastAudioRenderedSampleTime

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1682 · function

```
void FMediaPlayerFacade::SetLastAudioRenderedSampleTime(FTimespan SampleTime)
```

AST · строки 1682–1687

```
1684 Объявляет — FScopeLock Lock(&TimeValueLock);
1685 Записывает в LastAudioRenderedSampleTime.TimeStamp значение FMediaTimeStamp(SampleTime)
1686 Записывает в LastAudioRenderedSampleTime.SampledAtTime значение FPlatformTime::Seconds()
```

<a id="sym-1463497"></a>

## FMediaPlayerFacade::GetLastAudioRenderedSampleTime

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1689 · function

```
FTimespan FMediaPlayerFacade::GetLastAudioRenderedSampleTime() const
```

AST · строки 1689–1693

```
1691 Объявляет — FScopeLock Lock(&TimeValueLock);
1692 Возвращает LastAudioRenderedSampleTime.TimeStamp.Time
```

<a id="sym-1463498"></a>

## FMediaPlayerFacade::SetAreEventsSafeForAnyThread

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1695 · function

```
void FMediaPlayerFacade::SetAreEventsSafeForAnyThread(bool bInAreEventsSafeForAnyThread)
```

Выполняет присваивание bAreEventsSafeForAnyThread из bInAreEventsSafeForAnyThread. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1695–1698

```
1697 Записывает в bAreEventsSafeForAnyThread значение bInAreEventsSafeForAnyThread
```

<a id="sym-1463499"></a>

## FMediaPlayerFacade::BlockOnFetch

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1703 · function

```
bool FMediaPlayerFacade::BlockOnFetch() const
```

AST · строки 1703–1773

```
1705 Вызывает check(Player.IsValid())
1707 Объявляет — const TRange<FMediaTimeStamp> BR(GetAdjustedBlockOnRange());
1709 Если (BR.IsEmpty() || !Player->GetControls().CanControl(EMediaControl::BlockOnFetch) || BlockOnRangeDisabled || bHaveActiveAudio)
1711   Возвращает false
1714 Если (Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
1724   Если (!IsPreparing())
1727     Если (!Player->GetControls().IsLooping())
1731       Если (BR.GetUpperBoundValue().GetTime() < FTimespan::Zero() || Player->GetControls().GetDuration() <= BR.GetLowerBoundValue().GetTime())
1733         Возвращает false
1739   Возвращает true
1741 Иначе
1747   Если (IsPreparing())
1749     Возвращает true
1752   Если (!IsPlaying())
1755     Возвращает false
1758   Если (CurrentRate < 0.0f)
1760     Возвращает false
1763   Объявляет — const bool VideoReady = (VideoSampleSinks.Num() == 0) || (BR.GetUpperBoundValue().Time < NextVideoSampleTime);
1765   Если (VideoReady)
1767     Возвращает false
1770   Возвращает true
```

<a id="sym-1463500"></a>

## FMediaPlayerFacade::Flush

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1776 · function

```
void FMediaPlayerFacade::Flush(bool bExcludePlayer,bool bOnSeek)
```

AST · строки 1776–1834

```
1778 Вызывает UE_LOGF(LogMediaUtils, Verbose, "PlayerFacade: Flushing sinks")
1780 Объявляет — FScopeLock Lock(&CriticalSection);
1782 Объявляет — auto RawMediaPlayer = MediaPlayer.Get();
1783 Вызывает AudioSampleSinks.Flush(RawMediaPlayer)
1784 Вызывает CaptionSampleSinks.Flush(RawMediaPlayer)
1785 Вызывает MetadataSampleSinks.Flush(RawMediaPlayer)
1786 Вызывает SubtitleSampleSinks.Flush(RawMediaPlayer)
1787 Вызывает VideoSampleSinks.Flush(RawMediaPlayer)
1788 Вызывает MostRecentlyDeliveredVideoFrameTimecode.Reset()
1790 Если (Player.IsValid() && !bExcludePlayer)
1792   Вызывает Player->GetSamples().FlushSamples()
1795 Вызывает LastAudioRenderedSampleTime.Invalidate()
1796 Если (bOnSeek)
1798   Вызывает BlockOnRange.OnSeek(NextSequenceIndex.Get(0))
1800 Иначе
1802   Вызывает BlockOnRange.OnFlush()
1805 Если (Player.IsValid() && Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
1809   Если (bOnSeek)
1811     Записывает в LastVideoSampleProcessedTimeRange значение TRange<FMediaTimeStamp>::Empty()
1813   Иначе
1815     Если (!bExcludePlayer && !LastVideoSampleProcessedTimeRange.IsEmpty())
1818       Объявляет — int32 LoopIdxS = LastVideoSampleProcessedTimeRange.GetLowerBoundValue().GetLoopIndex();
1819       Объявляет — int32 LoopIdxE = LastVideoSampleProcessedTimeRange.GetUpperBoundValue().GetLoopIndex();
1820       Вызывает LastVideoSampleProcessedTimeRange.SetLowerBoundValue(FMediaTimeStamp(LastVideoSampleProcessedTimeRange.GetLowerBoundValue().Time, 0, 0))
1821       Вызывает LastVideoSampleProcessedTimeRange.SetUpperBoundValue(FMediaTimeStamp(LastVideoSampleProcessedTimeRange.GetUpperBoundValue().Time, 0, LoopIdxE - LoopIdxS))
1826   Вызывает NextEstVideoTimeAtFrameStart.Invalidate()
1828   Вызывает TimeValueLock.Lock()
1829   Вызывает SeekTargetTime.Invalidate()
1830   Вызывает TimeValueLock.Unlock()
1833 Записывает в NextVideoSampleTime значение FTimespan::MinValue()
```

<a id="sym-1463501"></a>

## FMediaPlayerFacade::SendSinkEvent

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1837 · function

```
void FMediaPlayerFacade::SendSinkEvent(EMediaSampleSinkEvent Event,const FMediaSampleSinkEventData & Data)
```

AST · строки 1837–1849

```
1840 Объявляет — FScopeLock Lock(&CriticalSection);
1842 Вызывает AudioSampleSinks.ReceiveEvent(Event, Data)
1843 Вызывает MetadataSampleSinks.ReceiveEvent(Event, Data)
1846 Вызывает CaptionSampleSinks.ReceiveEvent(Event, Data)
1847 Вызывает SubtitleSampleSinks.ReceiveEvent(Event, Data)
1848 Вызывает VideoSampleSinks.ReceiveEvent(Event, Data)
```

<a id="sym-1463502"></a>

## FMediaPlayerFacade::GetAudioTrackFormat

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1852 · function

```
bool FMediaPlayerFacade::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST · строки 1852–1865

```
1854 Если (TrackIndex == INDEX_NONE)
1856   Записывает в TrackIndex значение GetSelectedTrack(EMediaTrackType::Audio)
1859 Если (FormatIndex == INDEX_NONE)
1861   Записывает в FormatIndex значение GetTrackFormat(EMediaTrackType::Audio, TrackIndex)
1864 Возвращает (Player.IsValid() && Player->GetTracks().GetAudioTrackFormat(TrackIndex, FormatIndex, OutFormat))
```

<a id="sym-1463503"></a>

## FMediaPlayerFacade::GetPlayerFactoryForUrl

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1868 · function

```
IMediaPlayerFactory * FMediaPlayerFacade::GetPlayerFactoryForUrl(const FString & Url,const IMediaOptions * Options) const
```

AST · строки 1868–1979

```
1870 Объявляет — FName PlayerName;
1872 Если (DesiredPlayerName != NAME_None)
1874   Записывает в PlayerName значение DesiredPlayerName
1876 Иначе
1876   Если (Options != nullptr)
1878     Записывает в PlayerName значение Options->GetDesiredPlayerName()
1880   Иначе
1882     Записывает в PlayerName значение NAME_None
1885 Если (MediaModule == nullptr)
1887   Вызывает UE_LOGF(LogMediaUtils, Error, "Failed to load Media module")
1888   Возвращает nullptr
1894 Если (Player.IsValid())
1896   Объявляет — IMediaPlayerFactory* CurrentFactory = MediaModule->GetPlayerFactory(Player->GetPlayerPluginGUID());
1897   Если (PlayerName == CurrentFactory->GetPlayerName())
1899     Возвращает CurrentFactory
1906 Если (PlayerName != NAME_None)
1908   Объявляет — IMediaPlayerFactory* Factory = MediaModule->GetPlayerFactory(PlayerName);
1910   Если (Factory == nullptr)
1912     Вызывает UE_LOGF(LogMediaUtils, Error, "Could not find desired player %ls for %ls", *PlayerName.ToString(), *Url)
1915   Возвращает Factory
1921 Объявляет — const TArray<IMediaPlayerFactory*>& PlayerFactories = MediaModule->GetPlayerFactories();
1922 Если (PlayerFactories.Num() == 0)
1924   Вызывает UE_LOGF(LogMediaUtils, Error, "Cannot play %ls: no media player plug-ins are installed and enabled in this project", *Url)
1925   Возвращает nullptr
1927 Операция — struct FCandidate { FName Name; IMediaPlayerFactory* Factory = nullptr; int32 ConfidenceScore = 0; }
1933 Объявляет — TArray<FCandidate> Candidates;
1934 Объявляет — const FString RunningPlatformName(FPlatformProperties::IniPlatformName());
1935 Перебор — for(IMediaPlayerFactory* Factory : PlayerFactories)
1937   Если (Factory->SupportsPlatform(RunningPlatformName))
1939     Объявляет — int32 ConfidenceScore = Factory->GetPlayabilityConfidenceScore(Url, Options, nullptr, nullptr);
1940     Если (ConfidenceScore > 0)
1942       Объявляет — FCandidate& Candidate = Candidates.Emplace_GetRef();
1943       Записывает в Candidate.Name значение Factory->GetPlayerName()
1944       Записывает в Candidate.Factory значение Factory
1945       Записывает в Candidate.ConfidenceScore значение ConfidenceScore
1949 Вызывает Candidates.Sort([](const FCandidate& c1, const FCandidate& c2) { // If both factories are equally confident, sort alphabetically by name. if (c1.ConfidenceScore == c2.ConfidenceScore) { return c1.Name.ToString() < c2.Name.ToString(); } // Sort by descending confidence score. return c1.ConfidenceScore > c2.ConfidenceScore; })
1959 Если (Candidates.Num())
1961   Возвращает Candidates[0].Factory
1966 Вызывает UE_LOGF(LogMediaUtils, Error, "Cannot play %ls, because none of the enabled media player plug-ins support it:", *Url)
1967 Перебор — for (IMediaPlayerFactory* Factory : PlayerFactories)
1969   Если (Factory->SupportsPlatform(RunningPlatformName))
1971     Вызывает UE_LOGF(LogMediaUtils, Log, "| %ls (URI scheme or file extension not supported)", *Factory->GetPlayerName().ToString())
1973   Иначе
1975     Вызывает UE_LOGF(LogMediaUtils, Log, "| %ls (only available on %ls, but not on %ls)", *Factory->GetPlayerName().ToString(), *FString::Join(Factory->GetSupportedPlatforms(), TEXT(", ")), *RunningPlatformName)
1978 Возвращает nullptr
```

<a id="sym-1463504"></a>

## FMediaPlayerFacade::GetPlayerFactoryForUrl::__anonc344efd40202

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1950 · function

```
FMediaPlayerFacade::GetPlayerFactoryForUrl::__anonc344efd40202(const FCandidate& c1, const FCandidate& c2)
```

Лямбда AST · строки 1950–1958

```
1949 Захват лямбды — []
1952 Если (c1.ConfidenceScore == c2.ConfidenceScore)
1954   Возвращает c1.Name.ToString() < c2.Name.ToString()
1957 Возвращает c1.ConfidenceScore > c2.ConfidenceScore
```

<a id="sym-1463505"></a>

## FMediaPlayerFacade::GetVideoTrackFormat

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1982 · function

```
bool FMediaPlayerFacade::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 1982–1995

```
1984 Если (TrackIndex == INDEX_NONE)
1986   Записывает в TrackIndex значение GetSelectedTrack(EMediaTrackType::Video)
1989 Если (FormatIndex == INDEX_NONE)
1991   Записывает в FormatIndex значение GetTrackFormat(EMediaTrackType::Video, TrackIndex)
1994 Возвращает (Player.IsValid() && Player->GetTracks().GetVideoTrackFormat(TrackIndex, FormatIndex, OutFormat))
```

<a id="sym-1463506"></a>

## FMediaPlayerFacade::ProcessEvent

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 1998 · function

```
void FMediaPlayerFacade::ProcessEvent(EMediaEvent Event,bool bIsBroadcastAllowed)
```

AST · строки 1998–2085

```
2000 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaUtils_FacadeProcessEvent)
2002 Если ((Event == EMediaEvent::MediaOpened) || (Event == EMediaEvent::MediaOpenFailed))
2004   Если (Event == EMediaEvent::MediaOpenFailed)
2006     Вызывает CurrentUrl.Empty()
2009   Объявляет — const FString MediaInfo = Player.IsValid() ? Player->GetInfo() : TEXT("");
2011   Если (MediaInfo.IsEmpty())
2013     Вызывает UE_LOGF(LogMediaUtils, Verbose, "PlayerFacade: Media Info: n/a")
2015   Иначе
2017     Вызывает UE_LOGF(LogMediaUtils, Verbose, "PlayerFacade: Media Info:\n%ls", *MediaInfo)
2020 Иначе
2020   Если (Event == EMediaEvent::TracksChanged)
2022     Вызывает SelectDefaultTracks()
2023     Если (Player.IsValid())
2026       Вызывает UpdateTrackSelectionWithPlayer()
2027       Если (!Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
2030         Вызывает Flush()
2034   Иначе
2034     Если (Event == EMediaEvent::SeekCompleted)
2037       Если (Player.IsValid() && !Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
2040         Если (Player->FlushOnSeekCompleted())
2042           Вызывает Flush(Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::PlayerUsesInternalFlushOnSeek), true)
2046     Иначе
2046       Если (Event == EMediaEvent::MediaClosed)
2049         Если (CurrentUrl.IsEmpty())
2052           Объявляет — FMediaSampleSinkEventData Data;
2053           Вызывает SendSinkEvent(EMediaSampleSinkEvent::MediaClosed, Data)
2056           Если (Player.IsValid() && Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::AllowShutdownOnClose))
2058             Записывает в bDidRecentPlayerHaveError значение HasError()
2059             Вызывает DestroyPlayer()
2063           Вызывает MediaModule->GetTicker().RemoveTickable(AsShared())
2066       Иначе
2066         Если (Event == EMediaEvent::PlaybackEndReached)
2068           Если (Player.IsValid() && !Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
2071             Вызывает Flush()
2073           Объявляет — FMediaSampleSinkEventData Data;
2074           Вызывает SendSinkEvent(EMediaSampleSinkEvent::PlaybackEndReached, Data)
2077 Если (bIsBroadcastAllowed)
2079   Вызывает MediaEvent.Broadcast(Event)
2081 Иначе
2083   Вызывает QueuedEventBroadcasts.Enqueue(Event)
```

<a id="sym-1463507"></a>

## FMediaPlayerFacade::ResetTracks

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2088 · function

```
void FMediaPlayerFacade::ResetTracks()
```

AST · строки 2088–2095

```
2090 Цикл — for (int32 Idx = 0; Idx < (int32)EMediaTrackType::Num; ++Idx)
2092   Записывает в TrackSelection.UserSelection[Idx] значение -1
2093   Записывает в TrackSelection.PlayerSelection[Idx] значение -1
```

<a id="sym-1463508"></a>

## FMediaPlayerFacade::SelectDefaultTracks

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2098 · function

```
void FMediaPlayerFacade::SelectDefaultTracks()
```

AST · строки 2098–2145

```
2101 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
2102 Если (CurrentPlayer.IsValid() && CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::PlayerSelectsDefaultTracks))
2104   Вызывает ResetTracks()
2108   Объявляет — IMediaTracks& Tracks = CurrentPlayer->GetTracks();
2109   Цикл — for(int32 Idx=0; Idx<(int32)EMediaTrackType::Num; ++Idx)
2111     Записывает в TrackSelection.UserSelection[Idx] значение Tracks.GetSelectedTrack((EMediaTrackType)Idx)
2114   Если (ActivePlayerOptions.IsSet())
2116     Если (ActivePlayerOptions.GetValue().TrackSelection == EMediaPlayerOptionTrackSelectMode::UseTrackOptionIndices)
2118       Объявляет — FMediaPlayerTrackOptions TrackOptions;
2119       Записывает в TrackOptions значение ActivePlayerOptions.GetValue().Tracks
2120       Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Audio] значение TrackOptions.Audio
2121       Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Caption] значение TrackOptions.Caption
2122       Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Metadata] значение TrackOptions.Metadata
2123       Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Subtitle] значение TrackOptions.Subtitle
2124       Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Video] значение TrackOptions.Video
2128 Иначе
2130   Объявляет — FMediaPlayerTrackOptions TrackOptions;
2131   Если (ActivePlayerOptions.IsSet())
2133     Если (ActivePlayerOptions.GetValue().TrackSelection == EMediaPlayerOptionTrackSelectMode::UseTrackOptionIndices)
2135       Записывает в TrackOptions значение ActivePlayerOptions.GetValue().Tracks
2139   Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Audio] значение TrackOptions.Audio
2140   Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Caption] значение TrackOptions.Caption
2141   Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Metadata] значение TrackOptions.Metadata
2142   Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Subtitle] значение TrackOptions.Subtitle
2143   Записывает в TrackSelection.UserSelection[(int32)EMediaTrackType::Video] значение TrackOptions.Video
```

<a id="sym-1463509"></a>

## FMediaPlayerFacade::SelectTrack

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2148 · function

```
bool FMediaPlayerFacade::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

AST · строки 2148–2162

```
2150 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
2151 Если (CurrentPlayer.IsValid())
2153   Объявляет — IMediaTracks& Tracks = CurrentPlayer->GetTracks();
2155   Если (Tracks.GetNumTracks(TrackType) > TrackIndex)
2157     Записывает в TrackSelection.UserSelection[(int32)TrackType] значение TrackIndex
2158     Возвращает true
2161 Возвращает false
```

<a id="sym-1463510"></a>

## FMediaPlayerFacade::GetSelectedTrack

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2165 · function

```
int32 FMediaPlayerFacade::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST · строки 2165–2168

```
2167 Возвращает TrackSelection.UserSelection[(int32)TrackType]
```

<a id="sym-1463511"></a>

## FMediaPlayerFacade::UpdateTrackSelectionWithPlayer

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2171 · function

```
void FMediaPlayerFacade::UpdateTrackSelectionWithPlayer()
```

AST · строки 2171–2226

```
2173 Вызывает check(Player.IsValid())
2175 Объявляет — bool bChanges = false;
2177 Объявляет — IMediaTracks& Tracks = Player->GetTracks();
2178 Цикл — for (int32 Idx = 0; Idx < (int32)EMediaTrackType::Num; ++Idx)
2181   Если (TrackSelection.PlayerSelection[Idx] != TrackSelection.UserSelection[Idx])
2184     Объявляет — int32 UserSelection = TrackSelection.UserSelection[Idx];
2187     Если (UserSelection != -1)
2189       Если ((Idx == (int)EMediaTrackType::Audio && !PrimaryAudioSink.IsValid()) || (Idx == (int)EMediaTrackType::Video && VideoSampleSinks.IsEmpty()) || (Idx == (int)EMediaTrackType::Caption && CaptionSampleSinks.IsEmpty()) || (Idx == (int)EMediaTrackType::Subtitle && SubtitleSampleSinks.IsEmpty()) || (Idx == (int)EMediaTrackType::Metadata && MetadataSampleSinks.IsEmpty()))
2195         Записывает в UserSelection значение -1
2200     Если (TrackSelection.PlayerSelection[Idx] != UserSelection)
2203       Если (Tracks.SelectTrack((EMediaTrackType)Idx, UserSelection))
2206         Записывает в TrackSelection.PlayerSelection[Idx] значение UserSelection
2208         Записывает в bChanges значение true
2210       Иначе
2213         Записывает в TrackSelection.UserSelection[Idx] значение TrackSelection.PlayerSelection[Idx]
2219 Если (bChanges)
2221   Если (!Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::IsTrackSwitchSeamless))
2223     Вызывает Flush()
```

<a id="sym-1463512"></a>

## FMediaPlayerFacade::GetUnpausedRate

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2229 · function

```
float FMediaPlayerFacade::GetUnpausedRate() const
```

AST · строки 2229–2232

```
2231 Возвращает (CurrentRate == 0.0f) ? LastRate : CurrentRate
```

<a id="sym-1463513"></a>

## FMediaPlayerFacade::TickInput

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2238 · function

```
void FMediaPlayerFacade::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 2238–2377

```
2240 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaUtils_FacadeTickInput)
2242 Если (Player.IsValid())
2244   Вызывает UpdateTrackSelectionWithPlayer()
2245   Вызывает MonitorAudioEnablement()
2247   Вызывает Player->TickInput(DeltaTime, Timecode)
2249   Объявляет — bool bIsBroadcastAllowed = bAreEventsSafeForAnyThread || IsInGameThread();
2250   Если (Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
2258     Объявляет — EMediaEvent Event;
2259     Если (bIsBroadcastAllowed)
2261       Цикл с условием — while(QueuedEventBroadcasts.Dequeue(Event))
2263         Вызывает MediaEvent.Broadcast(Event)
2266     Цикл с условием — while(QueuedEvents.Dequeue(Event))
2268       Вызывает ProcessEvent(Event, bIsBroadcastAllowed)
2272     Если (!Player.IsValid())
2275       Завершает вызов без значения
2281     Вызывает PreSampleProcessingTimeHandling()
2283     Объявляет — TRange<FMediaTimeStamp> TimeRange;
2284     Если (!GetCurrentPlaybackTimeRange(TimeRange, CurrentRate, DeltaTime, false))
2286       Завершает вызов без значения
2289     Вызывает SET_FLOAT_STAT(STAT_MediaUtils_FacadeTime, TimeRange.GetLowerBoundValue().Time.GetTotalSeconds())
2294     Объявляет — IMediaSamples& Samples = Player->GetSamples();
2296     Объявляет — double BlockingStart = FPlatformTime::Seconds();
2297     Цикл с условием — while(1)
2299       Вызывает ProcessCaptionSamples(Samples, TimeRange)
2300       Вызывает ProcessSubtitleSamples(Samples, TimeRange)
2302       Если (ProcessVideoSamples(Samples, TimeRange))
2305         Выходит из ближайшего цикла или switch — break;
2309       Если (!BlockOnFetch())
2312         Выходит из ближайшего цикла или switch — break;
2316       Вызывает Player->TickInput(FTimespan::Zero(), FTimespan::MinValue())
2319       Вызывает UpdateSeekStatus()
2322       Объявляет — bool bEventCancelsBlock = false;
2323       Цикл с условием — while(QueuedEvents.Dequeue(Event))
2325         Если (Event == EMediaEvent::MediaClosed || Event == EMediaEvent::MediaOpenFailed)
2327           Записывает в bEventCancelsBlock значение true
2329         Вызывает ProcessEvent(Event, bIsBroadcastAllowed)
2333       Если (!Player.IsValid() || bEventCancelsBlock)
2336         Вызывает UE_LOGF(LogMediaUtils, Warning, "Blocking media playback closed or failed. Disabling it for this playback session.")
2337         Записывает в BlockOnRangeDisabled значение true
2338         Выходит из ближайшего цикла или switch — break;
2342       Если ((FPlatformTime::Seconds() - BlockingStart) > static_cast<double>(UE::MediaUtils::Private::GBlockOnFetchTimeout))
2344         Объявляет — FString Url;
2345         Ветка препроцессора — #if !UE_BUILD_SHIPPING
2346           Записывает в Url значение Player->GetUrl()
2348         Вызывает UE_LOGF(LogMediaUtils, Error, "Blocking media playback timed out on range [%ls (seq:%d, loop:%d), %ls (seq:%d, loop:%d)]. Disabling it for this playback session. URL:%ls", *TimeRange.GetLowerBoundValue().Time.ToString(TEXT("%h:%m:%s.%t")), TimeRange.GetLowerBoundValue().GetSequenceIndex(), TimeRange.GetLowerBoundValue().GetLoopIndex(), *TimeRange.GetUpperBoundValue().Time.ToString(TEXT("%h:%m:%s.%t")), TimeRange.GetUpperBoundValue().GetSequenceIndex(), TimeRange.GetUpperBoundValue().GetLoopIndex(), *Url)
2352         Записывает в BlockOnRangeDisabled значение true
2353         Выходит из ближайшего цикла или switch — break;
2356       Вызывает FPlatformProcess::Sleep(0.0f)
2359     Вызывает SET_DWORD_STAT(STAT_MediaUtils_FacadeNumVideoSamples, Samples.NumVideoSamples())
2364     Вызывает PostSampleProcessingTimeHandling(DeltaTime)
2366     Если (bHaveActiveAudio)
2369       Объявляет — FScopeLock Lock(&TimeValueLock);
2370       Записывает в CurrentFrameAudioTimeStamp значение LastAudioSampleProcessedTime.TimeStamp
2375   Записывает в PrimaryAudioSink значение AudioSampleSinks.GetPrimaryAudioSink()
```

<a id="sym-1463514"></a>

## FMediaPlayerFacade::TickFetch

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2380 · function

```
void FMediaPlayerFacade::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 2380–2487

```
2382 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaUtils_FacadeTickFetch)
2384 Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer(Player);
2385 Если (!CurrentPlayer.IsValid())
2388   Объявляет — EMediaEvent Event;
2389   Объявляет — bool bIsBroadcastAllowed = bAreEventsSafeForAnyThread || IsInGameThread();
2390   Если (bIsBroadcastAllowed)
2392     Цикл с условием — while(QueuedEventBroadcasts.Dequeue(Event))
2394       Вызывает MediaEvent.Broadcast(Event)
2399   Цикл с условием — while(QueuedEvents.Dequeue(Event))
2401     Вызывает ProcessEvent(Event, bIsBroadcastAllowed)
2403   Завершает вызов без значения
2406 Если (!CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
2413   Вызывает CurrentPlayer->TickFetch(DeltaTime, Timecode)
2417   Объявляет — EMediaEvent Event;
2418   Цикл с условием — while(QueuedEvents.Dequeue(Event))
2420     Вызывает ProcessEvent(Event, true)
2424   Объявляет — TRange<FTimespan> TimeRange;
2426   Объявляет — const FTimespan CurrentTime = GetTime();
2428   Вызывает SET_FLOAT_STAT(STAT_MediaUtils_FacadeTime, CurrentTime.GetTotalSeconds())
2431   Объявляет — float Rate = GetUnpausedRate();
2433   Если (Rate > 0.0f)
2435     Записывает в TimeRange значение TRange<FTimespan>::AtMost(CurrentTime)
2437   Иначе
2437     Если (Rate < 0.0f)
2439       Записывает в TimeRange значение TRange<FTimespan>::AtLeast(CurrentTime)
2441     Иначе
2443       Записывает в TimeRange значение TRange<FTimespan>(CurrentTime)
2447   Объявляет — IMediaSamples& Samples = CurrentPlayer->GetSamples();
2449   Объявляет — const double BlockOnFetchTimeout = static_cast<double>(UE::MediaUtils::Private::GBlockOnFetchTimeout);
2450   Объявляет — bool Blocked = false;
2451   Объявляет — FDateTime BlockedTime;
2453   Цикл с условием — while(true)
2455     Вызывает ProcessCaptionSamplesV1(Samples, TimeRange)
2456     Вызывает ProcessSubtitleSamplesV1(Samples, TimeRange)
2457     Вызывает ProcessVideoSamplesV1(Samples, TimeRange)
2459     Если (!BlockOnFetch())
2461       Выходит из ближайшего цикла или switch — break;
2464     Если (Blocked)
2466       Если ((FDateTime::UtcNow() - BlockedTime) >= FTimespan::FromSeconds(BlockOnFetchTimeout))
2468         Вызывает UE_LOGF(LogMediaUtils, Verbose, "PlayerFacade: Aborted block on fetch %ls after %i seconds", *BlockOnRange.GetRange().GetLowerBoundValue().Time.ToString(TEXT("%h:%m:%s.%t")), static_cast<int32>(BlockOnFetchTimeout) )
2473         Выходит из ближайшего цикла или switch — break;
2476     Иначе
2478       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Blocking on fetch %ls", *BlockOnRange.GetRange().GetLowerBoundValue().Time.ToString(TEXT("%h:%m:%s.%t")))
2480       Записывает в Blocked значение true
2481       Записывает в BlockedTime значение FDateTime::UtcNow()
2484     Вызывает FPlatformProcess::Sleep(0.0f)
```

<a id="sym-1463515"></a>

## FMediaPlayerFacade::TickOutput

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2490 · function

```
void FMediaPlayerFacade::TickOutput(FTimespan DeltaTime,FTimespan)
```

AST · строки 2490–2502

```
2492 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaUtils_FacadeTickOutput)
2494 Если (!Player.IsValid())
2496   Завершает вызов без значения
2499 Вызывает Cache->Tick(DeltaTime, CurrentRate, GetTime())
2501 Вызывает ExecuteNextSeek()
```

<a id="sym-1463516"></a>

## FMediaPlayerFacade::TickTickable

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2508 · function

```
void FMediaPlayerFacade::TickTickable()
```

AST · строки 2508–2568

```
2510 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaUtils_FacadeTickTickable)
2512 Объявляет — FScopeLock Lock(&CriticalSection);
2514 Если (!Player.IsValid())
2516   Завершает вызов без значения
2519 Объявляет — float Rate = GetUnpausedRate();
2520 Если (Rate == 0.0f)
2522   Завершает вызов без значения
2526 Объявляет — FScopeLock Lock1(&TimeValueLock);
2527 Вызывает Player->SetLastAudioRenderedSampleTime(LastAudioRenderedSampleTime.TimeStamp.Time)
2530 Вызывает Player->TickAudio()
2535 Объявляет — IMediaSamples& Samples = Player->GetSamples();
2537 Если (Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
2539   Вызывает ProcessAudioSamples(Samples, TRange<FMediaTimeStamp>())
2541   Объявляет — const FMediaTimeStamp Time = GetTimeStamp();
2542   Объявляет — auto TimeRange = TRange<FMediaTimeStamp>::Inclusive(FMediaTimeStamp(FTimespan::MinValue(), 0, 0), Time + MediaPlayerFacade::MetadataPreroll);
2543   Вызывает ProcessMetadataSamples(Samples, TimeRange)
2545 Иначе
2547   Объявляет — TRange<FTimespan> AudioTimeRange;
2548   Объявляет — TRange<FTimespan> MetadataTimeRange;
2550   Объявляет — const FTimespan Time = GetTime();
2552   Если (Rate >= 0.0f)
2554     Записывает в AudioTimeRange значение TRange<FTimespan>::Inclusive(FTimespan::MinValue(), Time + MediaPlayerFacade::AudioPreroll)
2555     Записывает в MetadataTimeRange значение TRange<FTimespan>::Inclusive(FTimespan::MinValue(), Time + MediaPlayerFacade::MetadataPreroll)
2557   Иначе
2559     Записывает в AudioTimeRange значение TRange<FTimespan>::Inclusive(Time - MediaPlayerFacade::AudioPreroll, FTimespan::MaxValue())
2560     Записывает в MetadataTimeRange значение TRange<FTimespan>::Inclusive(Time - MediaPlayerFacade::MetadataPreroll, FTimespan::MaxValue())
2563   Вызывает ProcessAudioSamplesV1(Samples, AudioTimeRange)
2564   Вызывает ProcessMetadataSamplesV1(Samples, MetadataTimeRange)
2567 Вызывает SET_DWORD_STAT(STAT_MediaUtils_FacadeNumAudioSamples, Samples.NumAudioSamples())
```

<a id="sym-1463517"></a>

## FMediaPlayerFacade::PrepareSampleQueueForSequenceIndex

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2571 · function

```
void FMediaPlayerFacade::PrepareSampleQueueForSequenceIndex()
```

AST · строки 2571–2581

```
2573 Объявляет — FScopeLock Lock(&CriticalSection);
2574 Если (!Player.IsValid() || !NextSequenceIndex.IsSet())
2576   Завершает вызов без значения
2578 Объявляет — int32 MinSeqIdx = NextSequenceIndex.GetValue();
2579 Объявляет — IMediaSamples& Samples = Player->GetSamples();
2580 Вызывает Samples.SetMinExpectedNextSequenceIndex(NextSequenceIndex)
```

<a id="sym-1463518"></a>

## FMediaPlayerFacade::UpdateSeekStatus

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2584 · function

```
void FMediaPlayerFacade::UpdateSeekStatus(const FMediaTimeStamp * pCheckTimeStamp)
```

AST · строки 2584–2635

```
2586 Вызывает check(Player.IsValid())
2588 Объявляет — FScopeLock Lock(&CriticalSection);
2590 Если (HaveVideoPlayback())
2592   Если (IsSeeking())
2595     Объявляет — FMediaTimeStamp VideoTimeStamp;
2596     Если (pCheckTimeStamp)
2598       Записывает в VideoTimeStamp значение *pCheckTimeStamp
2600     Иначе
2602       Вызывает Player->GetSamples().PeekVideoSampleTime(VideoTimeStamp)
2605     Если (VideoTimeStamp.IsValid() && VideoTimeStamp.GetSequenceIndex() >= NextSequenceIndex.Get(0))
2607       Объявляет — bool bRunningNonAudioClock = bHaveActiveAudio && !BlockOnRange.IsSet();
2608       Если (bRunningNonAudioClock)
2610         Записывает в NextEstVideoTimeAtFrameStart значение FMediaTimeStampSample(VideoTimeStamp, FPlatformTime::Seconds())
2612       Объявляет — FScopeLock LockLT(&TimeValueLock);
2613       Записывает в CurrentFrameVideoDisplayTimeStamp значение SeekTargetTime
2614       Вызывает SeekTargetTime.Invalidate()
2618 Иначе
2620   Объявляет — FScopeLock LockLT(&TimeValueLock);
2621   Если (bHaveActiveAudio)
2623     Если (CurrentFrameAudioTimeStamp >= SeekTargetTime)
2625       Вызывает SeekTargetTime.Invalidate()
2628   Иначе
2632     Вызывает SeekTargetTime.Invalidate()
```

<a id="sym-1463519"></a>

## FMediaPlayerFacade::ExecuteNextSeek

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2637 · function

```
void FMediaPlayerFacade::ExecuteNextSeek()
```

AST · строки 2637–2652

```
2639 Вызывает TimeValueLock.Lock()
2640 Объявляет — auto nst = NextSeekTime;
2641 Вызывает TimeValueLock.Unlock()
2643 Если (nst.IsSet() && !IsSeeking())
2645   Вызывает UE_LOGF(LogMediaUtils, Verbose, "PlayerFacade: Internal Seek at %ls.", *nst.GetValue().ToString(TEXT("%h:%m:%s.%t")))
2647   Если (!Seek(nst.GetValue()))
2649     Вызывает UE_LOGF(LogMediaUtils, Error, "PlayerFacade: Failed Internal Seek at %ls.", *nst.GetValue().ToString(TEXT("%h:%m:%s.%t")))
```

<a id="sym-1463520"></a>

## FMediaPlayerFacade::MonitorAudioEnablement

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2654 · function

```
void FMediaPlayerFacade::MonitorAudioEnablement()
```

AST · строки 2654–2665

```
2658 Объявляет — bool bHadActiveAudio = bHaveActiveAudio;
2659 Записывает в bHaveActiveAudio значение HaveAudioPlayback()
2660 Если (bHadActiveAudio && !bHaveActiveAudio)
2663   Вызывает NextEstVideoTimeAtFrameStart.Invalidate()
```

<a id="sym-1463521"></a>

## FMediaPlayerFacade::PreSampleProcessingTimeHandling

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2668 · function

```
void FMediaPlayerFacade::PreSampleProcessingTimeHandling()
```

AST · строки 2668–2736

```
2670 Вызывает check(Player.IsValid())
2672 Объявляет — FScopeLock Lock(&CriticalSection);
2674 Вызывает PrepareSampleQueueForSequenceIndex()
2676 Вызывает UpdateSeekStatus()
2679 Если (!IsSeeking())
2682   Если (!bHaveActiveAudio && !BlockOnRange.IsSet())
2685     Если (!NextEstVideoTimeAtFrameStart.IsValid())
2688       Объявляет — FMediaTimeStamp VideoTimeStamp;
2689       Если (Player->GetSamples().PeekVideoSampleTime(VideoTimeStamp))
2691         Записывает в NextEstVideoTimeAtFrameStart значение FMediaTimeStampSample(VideoTimeStamp, FPlatformTime::Seconds())
2694     Иначе
2697       Если (CurrentRate > 0.0f)
2700         Объявляет — FMediaTimeStamp VideoTimeStamp;
2701         Если (Player->GetSamples().PeekVideoSampleTime(VideoTimeStamp))
2706           Если (VideoTimeStamp.GetIndexValue() == NextEstVideoTimeAtFrameStart.TimeStamp.GetIndexValue())
2708             Объявляет — FTimespan Delta = VideoTimeStamp.Time - NextEstVideoTimeAtFrameStart.TimeStamp.Time;
2709             Если (GetUnpausedRate() < 0.0f)
2711               Записывает в Delta значение -Delta
2716             Объявляет — FTimespan DeltaLimit;
2717             Если (!LastVideoSampleProcessedTimeRange.IsEmpty())
2719               Записывает в DeltaLimit значение LastVideoSampleProcessedTimeRange.Size<FMediaTimeStamp>().Time * 2
2721             Иначе
2723               Записывает в DeltaLimit значение FTimespan::FromSeconds(0.100)
2726             Если (Delta >= DeltaLimit)
2728               Записывает в NextEstVideoTimeAtFrameStart значение FMediaTimeStampSample(VideoTimeStamp, FPlatformTime::Seconds())
```

<a id="sym-1463522"></a>

## FMediaPlayerFacade::PostSampleProcessingTimeHandling

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2739 · function

```
void FMediaPlayerFacade::PostSampleProcessingTimeHandling(FTimespan DeltaTime)
```

AST · строки 2739–2819

```
2741 Вызывает check(Player.IsValid())
2743 Объявляет — float Rate = CurrentRate;
2746 Если (!bHaveActiveAudio)
2749   Если (!BlockOnRange.IsSet())
2753     Если (NextEstVideoTimeAtFrameStart.IsValid())
2755       Если (Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UseRealtimeWithVideoOnly))
2757         Объявляет — double NewBaseTime = FPlatformTime::Seconds();
2758         Обновляет NextEstVideoTimeAtFrameStart.TimeStamp.Time операцией += с FMath::TruncToInt64((NewBaseTime - NextEstVideoTimeAtFrameStart.SampledAtTime) * Rate)
2759         Записывает в NextEstVideoTimeAtFrameStart.SampledAtTime значение NewBaseTime
2761       Иначе
2763         Обновляет NextEstVideoTimeAtFrameStart.TimeStamp.Time операцией += с DeltaTime * Rate
2768       Объявляет — FTimespan Duration = Player->GetControls().GetDuration();
2769       Объявляет — const TRange<FTimespan> ActiveRange = GetActivePlaybackRange();
2770       Объявляет — const FTimespan ActiveRangeStart = ActiveRange.GetLowerBoundValue();
2771       Объявляет — const FTimespan ActiveRangeEnd = ActiveRange.GetUpperBoundValue();
2773       Если (Player->GetControls().IsLooping())
2775         Если (IsDurationValidAndFinite(Duration))
2777           Объявляет — const FTimespan ActiveRangeDuration = ActiveRange.GetUpperBoundValue() - ActiveRange.GetLowerBoundValue();
2778           Если (Rate >= 0.0f)
2780             Цикл с условием — while(NextEstVideoTimeAtFrameStart.TimeStamp.Time >= ActiveRangeEnd)
2782               Обновляет NextEstVideoTimeAtFrameStart.TimeStamp.Time операцией -= с ActiveRangeDuration
2783               Вызывает NextEstVideoTimeAtFrameStart.TimeStamp.AdjustLoopIndex(1)
2786           Иначе
2788             Цикл с условием — while(NextEstVideoTimeAtFrameStart.TimeStamp.Time < ActiveRangeStart)
2790               Обновляет NextEstVideoTimeAtFrameStart.TimeStamp.Time операцией += с ActiveRangeDuration
2791               Вызывает NextEstVideoTimeAtFrameStart.TimeStamp.AdjustLoopIndex(-1)
2796       Иначе
2798         Если (Rate >= 0.0f)
2800           Если (IsDurationValidAndFinite(Duration))
2802             Если (NextEstVideoTimeAtFrameStart.TimeStamp.Time >= ActiveRangeEnd)
2804               Записывает в NextEstVideoTimeAtFrameStart.TimeStamp.Time значение ActiveRangeEnd - FTimespan(1)
2808         Иначе
2810           Если (NextEstVideoTimeAtFrameStart.TimeStamp.Time < ActiveRangeStart)
2812             Записывает в NextEstVideoTimeAtFrameStart.TimeStamp.Time значение ActiveRangeStart
```

<a id="sym-1463523"></a>

## FMediaPlayerFacade::GetActivePlaybackRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2822 · function

```
TRange<FTimespan> FMediaPlayerFacade::GetActivePlaybackRange() const
```

AST · строки 2822–2842

```
2824 Объявляет — TRange<FTimespan> Rng(FTimespan::Zero(), FTimespan::Zero());
2825 Если (Player)
2827   Если (SupportsPlaybackTimeRange())
2829     Записывает в Rng значение GetPlaybackTimeRange(EMediaTimeRangeType::Current)
2831   Иначе
2833     Объявляет — FTimespan Duration = Player->GetControls().GetDuration();
2834     Если (Duration <= FTimespan::Zero())
2836       Записывает в Duration значение FTimespan::MaxValue()
2838     Вызывает Rng.SetUpperBound(Duration)
2841 Возвращает Rng
```

<a id="sym-1463524"></a>

## FMediaPlayerFacade::GetCurrentPlaybackTimeRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 2844 · function

```
bool FMediaPlayerFacade::GetCurrentPlaybackTimeRange(TRange<FMediaTimeStamp> & TimeRange,float Rate,FTimespan DeltaTime,bool bPurgeSampleRelated) const
```

AST · строки 2844–3015

```
2850 Вызывает check(Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
2852 Объявляет — TSharedPtr<FMediaAudioSampleSink, ESPMode::ThreadSafe> AudioSink = PrimaryAudioSink.Pin();
2854 Если (bHaveActiveAudio && AudioSink.IsValid())
2860   Объявляет — FMediaTimeStampSample AudioTime = AudioSink->GetAudioTime();
2861   Если (!AudioTime.IsValid())
2863     Если (!bPurgeSampleRelated)
2866       Если (Rate == 0.0f && !IsSeeking())
2869         Если (LastVideoSampleProcessedTimeRange.IsEmpty())
2872           Объявляет — FMediaTimeStamp TimeStamp;
2873           Если (Player->GetSamples().PeekVideoSampleTime(TimeStamp))
2875             Записывает в TimeRange значение TRange<FMediaTimeStamp>(TimeStamp, TimeStamp + DeltaTime)
2876             Возвращает !TimeRange.IsEmpty()
2883     Возвращает false
2886   Объявляет — FMediaTimeStamp EstAudioTimeAtFrameStart;
2888   Объявляет — double Now = FPlatformTime::Seconds();
2890   Если (!bPurgeSampleRelated)
2895     Вызывает check(IsInGameThread() || IsInSlateThread())
2897     Объявляет — double AgeOfFrameStart = Now - MediaModule->GetFrameStartTime();
2898     Объявляет — double AgeOfAudioTime = Now - AudioTime.SampledAtTime;
2900     Если (AgeOfFrameStart >= 0.0 && AgeOfFrameStart <= kMaxTimeSinceFrameStart && AgeOfAudioTime >= 0.0 && AgeOfAudioTime <= kMaxTimeSinceAudioTimeSampling)
2904       Записывает в EstAudioTimeAtFrameStart значение AudioTime.TimeStamp + FTimespan::FromSeconds((MediaModule->GetFrameStartTime() - AudioTime.SampledAtTime) * Rate)
2906     Иначе
2909       Записывает в EstAudioTimeAtFrameStart значение AudioTime.TimeStamp
2912   Иначе
2916     Записывает в EstAudioTimeAtFrameStart значение AudioTime.TimeStamp + FTimespan::FromSeconds((Now - AudioTime.SampledAtTime) * Rate)
2920   Если (Rate == 0.0f)
2923     Если (LastVideoSampleProcessedTimeRange.IsEmpty())
2926       Записывает в Rate значение (LastRate == 0.0f) ? 1.0f : LastRate
2930   Записывает в TimeRange значение TRange<FMediaTimeStamp>(EstAudioTimeAtFrameStart, EstAudioTimeAtFrameStart + DeltaTime * FGenericPlatformMath::Abs(Rate))
2932 Иначе
2937   Если (!BlockOnRange.IsSet())
2944     Если (!NextEstVideoTimeAtFrameStart.IsValid())
2947       Возвращает false
2949     Иначе
2954       Если (Rate == 0.0f)
2957         Если (LastVideoSampleProcessedTimeRange.IsEmpty())
2960           Записывает в Rate значение (LastRate == 0.0f) ? 1.0f : LastRate
2964       Записывает в TimeRange значение TRange<FMediaTimeStamp>(NextEstVideoTimeAtFrameStart.TimeStamp, NextEstVideoTimeAtFrameStart.TimeStamp + DeltaTime * FGenericPlatformMath::Abs(Rate))
2967   Иначе
2973     Записывает в TimeRange значение GetAdjustedBlockOnRange()
2977 Если (TimeRange.IsEmpty())
2979   Возвращает false
2982 Объявляет — const FTimespan Duration = Player->GetControls().GetDuration();
2983 Объявляет — TRange<FTimespan> ActiveRange = GetActivePlaybackRange();
2986 Если (IsDurationValidAndFinite(Duration))
2988   Объявляет — const FTimespan ActiveRangeDuration = ActiveRange.GetUpperBoundValue() - ActiveRange.GetLowerBoundValue();
2991   Если (Player->GetControls().IsLooping())
2993     Объявляет — FTimespan WrappedStart = WrappedModulo(TimeRange.GetLowerBoundValue().Time - ActiveRange.GetLowerBoundValue(), ActiveRangeDuration) + ActiveRange.GetLowerBoundValue();
2994     Объявляет — FTimespan WrappedEnd = WrappedModulo(TimeRange.GetUpperBoundValue().Time - ActiveRange.GetLowerBoundValue(), ActiveRangeDuration) + ActiveRange.GetLowerBoundValue();
2995     Если (WrappedStart > WrappedEnd)
2997       Если (WrappedStart != TimeRange.GetLowerBoundValue().Time)
2999         Вызывает TimeRange.SetLowerBoundValue(FMediaTimeStamp(WrappedStart, TimeRange.GetLowerBoundValue().GetSequenceIndex(), TimeRange.GetLowerBoundValue().GetLoopIndex() -1))
3001       Если (WrappedEnd != TimeRange.GetUpperBoundValue().Time)
3003         Вызывает TimeRange.SetUpperBoundValue(FMediaTimeStamp(WrappedEnd, TimeRange.GetUpperBoundValue().GetSequenceIndex(), TimeRange.GetUpperBoundValue().GetLoopIndex() + 1))
3007   Иначе
3009     Вызывает TimeRange.SetLowerBoundValue(FMediaTimeStamp(FMath::Clamp(TimeRange.GetLowerBoundValue().Time, ActiveRange.GetLowerBoundValue(), ActiveRange.GetUpperBoundValue()), TimeRange.GetLowerBoundValue().GetSequenceIndex(), TimeRange.GetLowerBoundValue().GetLoopIndex()))
3010     Вызывает TimeRange.SetUpperBoundValue(FMediaTimeStamp(FMath::Clamp(TimeRange.GetUpperBoundValue().Time, ActiveRange.GetLowerBoundValue(), ActiveRange.GetUpperBoundValue()), TimeRange.GetUpperBoundValue().GetSequenceIndex(), TimeRange.GetUpperBoundValue().GetLoopIndex()))
3014 Возвращает !TimeRange.IsEmpty()
```

<a id="sym-1463525"></a>

## FMediaPlayerFacade::GetAdjustedBlockOnRange

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3018 · function

```
TRange<FMediaTimeStamp> FMediaPlayerFacade::GetAdjustedBlockOnRange() const
```

AST · строки 3018–3022

```
3020 Объявляет — TRange<FMediaTimeStamp> TimeRange = BlockOnRange.GetRange();
3021 Возвращает TimeRange
```

<a id="sym-1463526"></a>

## FMediaPlayerFacade::ProcessAudioSamples

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3028 · function

```
void FMediaPlayerFacade::ProcessAudioSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

AST · строки 3028–3096

```
3030 Объявляет — TSharedPtr<IMediaAudioSample, ESPMode::ThreadSafe> Sample;
3032 Вызывает check(Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
3036 Вызывает check(TimeRange.GetLowerBound().IsOpen() && TimeRange.GetUpperBound().IsOpen())
3041 Если (TSharedPtr< FMediaAudioSampleSink, ESPMode::ThreadSafe> PinnedPrimaryAudioSink = PrimaryAudioSink.Pin())
3043   Цикл с условием — while(PinnedPrimaryAudioSink->CanAcceptSamples(1))
3045     Если (!Samples.FetchAudio(TimeRange, Sample))
3047       Выходит из ближайшего цикла или switch — break;
3049     Иначе
3049       Если (!Sample.IsValid())
3051         Переходит к следующей итерации — continue;
3055     Объявляет — FScopeLock Lock(&TimeValueLock);
3056     Записывает в LastAudioSampleProcessedTime.TimeStamp значение FMediaTimeStamp(Sample->GetTime())
3057     Записывает в LastAudioSampleProcessedTime.SampledAtTime значение FPlatformTime::Seconds()
3060     Вызывает PinnedPrimaryAudioSink->Enqueue(Sample.ToSharedRef())
3063 Иначе
3066   Если (HaveVideoPlayback())
3068     Объявляет — TRange<FMediaTimeStamp> TempRange;
3072     Объявляет — bool bReverse = (CurrentRate < 0.0f);
3073     Объявляет — FScopeLock Lock(&TimeValueLock);
3074     Если (!bReverse)
3076       Вызывает TempRange.SetUpperBound(CurrentFrameVideoTimeStamp)
3078     Иначе
3080       Вызывает TempRange.SetLowerBound(CurrentFrameVideoTimeStamp)
3084     Цикл с условием — while(Samples.FetchAudio(TempRange, Sample))
3088   Иначе
3091     Цикл с условием — while(Samples.FetchAudio(TimeRange, Sample))
```

<a id="sym-1463527"></a>

## FMediaPlayerFacade::IsVideoSampleStillGood

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3099 · function

```
bool FMediaPlayerFacade::IsVideoSampleStillGood(const TRange<FMediaTimeStamp> & LastSampleTimeRange,const TRange<FMediaTimeStamp> & TimeRange,bool bReverse) const
```

AST · строки 3099–3215

```
3102 Если (!TimeRange.IsEmpty() && !IsSeeking() && !LastSampleTimeRange.IsEmpty())
3107   Вызывает check(LastSampleTimeRange.GetLowerBoundValue().GetIndexValue() == LastSampleTimeRange.GetUpperBoundValue().GetIndexValue())
3112   Если (TimeRange.GetLowerBoundValue().GetSequenceIndex() != TimeRange.GetUpperBoundValue().GetSequenceIndex())
3114     Возвращает false
3117   Объявляет — FTimespan Duration = Player->GetControls().GetDuration();
3119   Объявляет — TRange<FMediaTimeStamp> TimeRange0;
3120   Объявляет — const int32 LoopIndex0 = TimeRange.GetLowerBoundValue().GetLoopIndex();
3121   Объявляет — const int32 LoopIndex1 = TimeRange.GetUpperBoundValue().GetLoopIndex();
3122   Объявляет — int32 RefLoopIndex = LoopIndex0;
3124   Если (LoopIndex0 != LoopIndex1)
3127     Вызывает check(Player->GetControls().IsLooping())
3128     Вызывает check(IsDurationValidAndFinite(Duration))
3131     Объявляет — int32 LoopIdxDiff = LoopIndex1 - LoopIndex0;
3133     Вызывает check(LoopIdxDiff > 0)
3135     Объявляет — double DurationD = Duration.GetTotalSeconds();
3137     Если (!bReverse)
3139       Записывает в TimeRange0 значение TRange<FMediaTimeStamp>(FMediaTimeStamp(TimeRange.GetLowerBoundValue().Time, 0), FMediaTimeStamp(TimeRange.GetUpperBoundValue().Time + FTimespan::FromSeconds(LoopIdxDiff * DurationD), 0))
3141     Иначе
3143       Записывает в TimeRange0 значение TRange<FMediaTimeStamp>(FMediaTimeStamp(TimeRange.GetLowerBoundValue().Time - FTimespan::FromSeconds(LoopIdxDiff * DurationD), 0), FMediaTimeStamp(TimeRange.GetUpperBoundValue().Time, 0))
3144       Записывает в RefLoopIndex значение LoopIndex1
3147   Иначе
3150     Записывает в TimeRange0 значение TRange<FMediaTimeStamp>(FMediaTimeStamp(TimeRange.GetLowerBoundValue().Time, 0, 0), FMediaTimeStamp(TimeRange.GetUpperBoundValue().Time, 0, 0))
3153     Если (!Player->GetControls().IsLooping())
3156       Если (IsDurationValidAndFinite(Duration))
3158         Объявляет — const TRange<FTimespan> ActiveRange = GetActivePlaybackRange();
3159         Записывает в TimeRange0 значение TRange<FMediaTimeStamp>::Intersection(TimeRange0, TRange<FMediaTimeStamp>(FMediaTimeStamp(ActiveRange.GetLowerBoundValue(), 0), FMediaTimeStamp(ActiveRange.GetUpperBoundValue(), 0)))
3166   Объявляет — const int32 LastSampleLoopDiff = LastSampleTimeRange.GetLowerBoundValue().GetLoopIndex() - RefLoopIndex;
3167   Объявляет — FTimespan TimeOffset = IsDurationValidAndFinite(Duration) ? Duration * LastSampleLoopDiff : FTimespan::Zero();
3168   Объявляет — TRange<FMediaTimeStamp> LastSampleTimeRange0(FMediaTimeStamp(LastSampleTimeRange.GetLowerBoundValue().Time + TimeOffset, 0, 0), FMediaTimeStamp(LastSampleTimeRange.GetUpperBoundValue().Time + TimeOffset, 0, 0));
3175   Если (!bReverse ? TimeRange0.GetUpperBoundValue() <= LastSampleTimeRange0.GetLowerBoundValue() : TimeRange0.GetLowerBoundValue() >= LastSampleTimeRange0.GetUpperBoundValue())
3179     Возвращает true
3183   Если (LastSampleTimeRange0.Overlaps(TimeRange0))
3189     Объявляет — TRange<FMediaTimeStamp> NextSampleTimeRange = !bReverse ? TRange<FMediaTimeStamp>(LastSampleTimeRange0.GetUpperBoundValue(), LastSampleTimeRange0.GetUpperBoundValue() + LastSampleTimeRange0.Size<FMediaTimeStamp>().Time) : TRange<FMediaTimeStamp>(LastSampleTimeRange0.GetLowerBoundValue() - LastSampleTimeRange0.Size<FMediaTimeStamp>().Time, LastSampleTimeRange0.GetLowerBoundValue());
3203     Объявляет — int64 LastSampleCoverage = TRange<FMediaTimeStamp>::Intersection(TimeRange0, LastSampleTimeRange0).Size<FMediaTimeStamp>().Time.GetTicks();
3204     Объявляет — int64 NextSampleCoverage = TRange<FMediaTimeStamp>::Intersection(TimeRange0, NextSampleTimeRange).Size<FMediaTimeStamp>().Time.GetTicks();
3207     Если (LastSampleCoverage >= NextSampleCoverage)
3210       Возвращает true
3214 Возвращает false
```

<a id="sym-1463528"></a>

## FMediaPlayerFacade::ProcessVideoSamples

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3218 · function

```
bool FMediaPlayerFacade::ProcessVideoSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

AST · строки 3218–3345

```
3220 Если (!Player.IsValid())
3223   Возвращает true
3227 Вызывает check(Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
3229 Вызывает check(TimeRange.GetLowerBound().IsClosed() && TimeRange.GetUpperBound().IsClosed())
3231 Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
3233 Если (!Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::AlwaysPullNewestVideoFrame))
3238   Объявляет — const bool bReverse = (GetUnpausedRate() < 0.0f);
3240   Если (IsVideoSampleStillGood(LastVideoSampleProcessedTimeRange, TimeRange, bReverse))
3243     Возвращает true
3246   Выбор ветви — switch(Samples.FetchBestVideoSampleForTimeRange(TimeRange, Sample, bReverse, BlockOnRange.IsSet()))
3248     Ветка IMediaSamples::EFetchBestSampleResult::Ok
3250       Выходит из ближайшего цикла или switch — break;
3253     Ветка IMediaSamples::EFetchBestSampleResult::NoSample
3255       Выходит из ближайшего цикла или switch — break;
3258     Ветка IMediaSamples::EFetchBestSampleResult::PurgedToEmpty
3263       Если (!HaveAudioPlayback())
3265         Вызывает NextEstVideoTimeAtFrameStart.Invalidate()
3267       Выходит из ближайшего цикла или switch — break;
3270     Ветка IMediaSamples::EFetchBestSampleResult::NotSupported
3280       Объявляет — TRange<FMediaTimeStamp> TempRange = bReverse ? TRange<FMediaTimeStamp>::AtLeast(TimeRange.GetUpperBoundValue()) : TRange<FMediaTimeStamp>::AtMost(TimeRange.GetUpperBoundValue());
3281       Цикл с условием — while(Samples.FetchVideo(TempRange, Sample))
3283       Если (Sample.IsValid() && ((!bReverse && ((Sample->GetTime() + Sample->GetDuration()) > TimeRange.GetLowerBoundValue())) || (bReverse && ((Sample->GetTime() - Sample->GetDuration()) < TimeRange.GetLowerBoundValue()))))
3289       Иначе
3291         Вызывает Sample.Reset()
3293       Выходит из ближайшего цикла или switch — break;
3297 Иначе
3302   Объявляет — TRange<FMediaTimeStamp> TempRange;
3303   Цикл с условием — while(Samples.FetchVideo(TempRange, Sample))
3308 Если (Sample.IsValid())
3312   Объявляет — FMediaTimeStamp SampleTime = Sample->GetTime();
3313   Объявляет — TRange<FMediaTimeStamp> SampleTimeRange(SampleTime, SampleTime + Sample->GetDuration());
3315   Ветка препроцессора — #if !NO_LOGGING
3316     Если (VideoSampleSinks.IsEmpty())
3318       Вызывает UE_LOGF(LogMediaUtils, Verbose, "PlayerFacade: No Video Sample Sinks available, Dropping Sample %ls Sequence %d Loop %d", *SampleTime.GetTime().ToString(TEXT("%h:%m:%s.%t")), SampleTime.GetSequenceIndex(), SampleTime.GetLoopIndex())
3321     Иначе
3323       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Enqueuing Sample %ls Sequence %d Loop %d", *SampleTime.GetTime().ToString(TEXT("%h:%m:%s.%t")), SampleTime.GetSequenceIndex(), SampleTime.GetLoopIndex())
3331   Объявляет — bool bOk = VideoSampleSinks.Enqueue(Sample.ToSharedRef());
3332   Вызывает check(bOk)
3335   Объявляет — FScopeLock Lock(&TimeValueLock);
3336   Записывает в CurrentFrameVideoDisplayTimeStamp значение CurrentFrameVideoTimeStamp = SampleTimeRange.GetLowerBoundValue()
3337   Записывает в LastVideoSampleProcessedTimeRange значение SampleTimeRange
3338   Записывает в MostRecentlyDeliveredVideoFrameTimecode значение Sample->GetTimecode()
3341   Вызывает UpdateSeekStatus(&CurrentFrameVideoTimeStamp)
3342   Возвращает true
3344 Возвращает false
```

<a id="sym-1463529"></a>

## FMediaPlayerFacade::ProcessCaptionSamples

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3348 · function

```
void FMediaPlayerFacade::ProcessCaptionSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

AST · строки 3348–3375

```
3350 Вызывает check(Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
3352 Объявляет — TSharedPtr<IMediaOverlaySample, ESPMode::ThreadSafe> Sample;
3355 Если (IsSeeking())
3359   Объявляет — FScopeLock Lock(&TimeValueLock);
3360   Объявляет — auto DiscardRange = TRange<FMediaTimeStamp>(FMediaTimeStamp(0), FMediaTimeStamp((CurrentRate >= 0.0f) ? FTimespan::Zero() : FTimespan::MaxValue(), SeekTargetTime.GetSequenceIndex(), SeekTargetTime.GetLoopIndex()));
3361   Вызывает Samples.DiscardCaptionSamples(DiscardRange, GetUnpausedRate() < 0.0f)
3363 Иначе
3365   Цикл с условием — while(Samples.FetchCaption(TimeRange, Sample))
3367     Если (Sample.IsValid() && !CaptionSampleSinks.Enqueue(Sample.ToSharedRef()))
3369       Ветка препроцессора — #if MEDIAPLAYERFACADE_TRACE_SINKOVERFLOWS
3370         Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Caption sample sink overflow")
```

<a id="sym-1463530"></a>

## FMediaPlayerFacade::ProcessSubtitleSamples

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3378 · function

```
void FMediaPlayerFacade::ProcessSubtitleSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

AST · строки 3378–3412

```
3380 Вызывает check(Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
3382 Объявляет — TSharedPtr<IMediaOverlaySample, ESPMode::ThreadSafe> Sample;
3385 Если (IsSeeking())
3389   Объявляет — FScopeLock Lock(&TimeValueLock);
3390   Объявляет — auto DiscardRange = TRange<FMediaTimeStamp>(FMediaTimeStamp(0), FMediaTimeStamp((CurrentRate >= 0.0f) ? FTimespan::Zero() : FTimespan::MaxValue(), SeekTargetTime.GetSequenceIndex(), SeekTargetTime.GetLoopIndex()));
3391   Вызывает Samples.DiscardSubtitleSamples(DiscardRange, GetUnpausedRate() < 0.0f)
3393 Иначе
3395   Объявляет — const bool bReverse = CurrentRate < 0.0f;
3396   Объявляет — TRange<FMediaTimeStamp> TempRange = bReverse ? TRange<FMediaTimeStamp>::AtLeast(TimeRange.GetUpperBoundValue()) : TRange<FMediaTimeStamp>::AtMost(TimeRange.GetUpperBoundValue());
3397   Цикл с условием — while(Samples.FetchSubtitle(TempRange, Sample))
3399   Если (Sample.IsValid() && ((!bReverse && ((Sample->GetTime() + Sample->GetDuration()) > TimeRange.GetLowerBoundValue())) || (bReverse && ((Sample->GetTime() - Sample->GetDuration()) < TimeRange.GetLowerBoundValue()))))
3404     Если (Sample.IsValid() && !SubtitleSampleSinks.Enqueue(Sample.ToSharedRef()))
3406       Ветка препроцессора — #if MEDIAPLAYERFACADE_TRACE_SINKOVERFLOWS
3407         Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Subtitle sample sink overflow")
```

<a id="sym-1463531"></a>

## FMediaPlayerFacade::ProcessMetadataSamples

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3415 · function

```
void FMediaPlayerFacade::ProcessMetadataSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

AST · строки 3415–3442

```
3417 Вызывает check(Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
3419 Объявляет — TSharedPtr<IMediaBinarySample, ESPMode::ThreadSafe> Sample;
3422 Если (IsSeeking())
3426   Объявляет — FScopeLock Lock(&TimeValueLock);
3427   Объявляет — auto DiscardRange = TRange<FMediaTimeStamp>(FMediaTimeStamp(0), FMediaTimeStamp((CurrentRate >= 0.0f) ? FTimespan::Zero() : FTimespan::MaxValue(), SeekTargetTime.GetSequenceIndex(), SeekTargetTime.GetLoopIndex()));
3428   Вызывает Samples.DiscardMetadataSamples(DiscardRange, GetUnpausedRate() < 0.0f)
3430 Иначе
3432   Цикл с условием — while(Samples.FetchMetadata(TimeRange, Sample))
3434     Если (Sample.IsValid() && !MetadataSampleSinks.Enqueue(Sample.ToSharedRef()))
3436       Ветка препроцессора — #if MEDIAPLAYERFACADE_TRACE_SINKOVERFLOWS
3437         Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Metadata sample sink overflow")
```

<a id="sym-1463532"></a>

## FMediaPlayerFacade::ProcessAudioSamplesV1

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3445 · function

```
void FMediaPlayerFacade::ProcessAudioSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

AST · строки 3445–3469

```
3447 Объявляет — TSharedPtr<IMediaAudioSample, ESPMode::ThreadSafe> Sample;
3449 Цикл с условием — while(Samples.FetchAudio(TimeRange, Sample))
3451   Если (!Sample.IsValid())
3453     Переходит к следующей итерации — continue;
3456   Если (!AudioSampleSinks.Enqueue(Sample.ToSharedRef()))
3458     Ветка препроцессора — #if MEDIAPLAYERFACADE_TRACE_SINKOVERFLOWS
3459       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Audio sample sink overflow")
3462   Иначе
3464     Объявляет — FScopeLock Lock(&TimeValueLock);
3465     Записывает в LastAudioSampleProcessedTime.TimeStamp значение Sample->GetTime()
3466     Записывает в LastAudioSampleProcessedTime.SampledAtTime значение FPlatformTime::Seconds()
```

<a id="sym-1463533"></a>

## FMediaPlayerFacade::ProcessVideoSamplesV1

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3472 · function

```
void FMediaPlayerFacade::ProcessVideoSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

AST · строки 3472–3508

```
3475 Вызывает check(!Player->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
3477 Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
3479 Цикл с условием — while(Samples.FetchVideo(TimeRange, Sample))
3481   Если (!Sample.IsValid())
3483     Переходит к следующей итерации — continue;
3487   Объявляет — FScopeLock Lock(&TimeValueLock);
3488   Записывает в CurrentFrameVideoDisplayTimeStamp значение CurrentFrameVideoTimeStamp = Sample->GetTime()
3491   Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Fetched video sample %ls", *Sample->GetTime().Time.ToString(TEXT("%h:%m:%s.%t")))
3493   Если (VideoSampleSinks.Enqueue(Sample.ToSharedRef()))
3495     Если (CurrentRate >= 0.0f)
3497       Записывает в NextVideoSampleTime значение Sample->GetTime().Time + Sample->GetDuration()
3498       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Next video sample time %ls", *NextVideoSampleTime.ToString(TEXT("%h:%m:%s.%t")))
3501   Иначе
3503     Ветка препроцессора — #if MEDIAPLAYERFACADE_TRACE_SINKOVERFLOWS
3504       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Video sample sink overflow")
```

<a id="sym-1463534"></a>

## FMediaPlayerFacade::ProcessCaptionSamplesV1

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3510 · function

```
void FMediaPlayerFacade::ProcessCaptionSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

AST · строки 3510–3523

```
3512 Объявляет — TSharedPtr<IMediaOverlaySample, ESPMode::ThreadSafe> Sample;
3514 Цикл с условием — while(Samples.FetchCaption(TimeRange, Sample))
3516   Если (Sample.IsValid() && !CaptionSampleSinks.Enqueue(Sample.ToSharedRef()))
3518     Ветка препроцессора — #if MEDIAPLAYERFACADE_TRACE_SINKOVERFLOWS
3519       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Caption sample sink overflow")
```

<a id="sym-1463535"></a>

## FMediaPlayerFacade::ProcessSubtitleSamplesV1

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3526 · function

```
void FMediaPlayerFacade::ProcessSubtitleSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

AST · строки 3526–3542

```
3528 Объявляет — TSharedPtr<IMediaOverlaySample, ESPMode::ThreadSafe> Sample;
3530 Цикл с условием — while(Samples.FetchSubtitle(TimeRange, Sample))
3532   Если (Sample.IsValid() && !SubtitleSampleSinks.Enqueue(Sample.ToSharedRef()))
3534     Объявляет — FString Caption = Sample->GetText().ToString();
3537     Ветка препроцессора — #if MEDIAPLAYERFACADE_TRACE_SINKOVERFLOWS
3538       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Subtitle sample sink overflow")
```

<a id="sym-1463536"></a>

## FMediaPlayerFacade::ProcessMetadataSamplesV1

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3545 · function

```
void FMediaPlayerFacade::ProcessMetadataSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

AST · строки 3545–3558

```
3547 Объявляет — TSharedPtr<IMediaBinarySample, ESPMode::ThreadSafe> Sample;
3549 Цикл с условием — while(Samples.FetchMetadata(TimeRange, Sample))
3551   Если (Sample.IsValid() && !MetadataSampleSinks.Enqueue(Sample.ToSharedRef()))
3553     Ветка препроцессора — #if MEDIAPLAYERFACADE_TRACE_SINKOVERFLOWS
3554       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Metadata sample sink overflow")
```

<a id="sym-1463537"></a>

## FMediaPlayerFacade::ReceiveMediaEvent

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3564 · function

```
void FMediaPlayerFacade::ReceiveMediaEvent(EMediaEvent Event)
```

AST · строки 3564–3701

```
3566 Если (Event >= EMediaEvent::Internal_Start)
3568   Выбор ветви — switch (Event)
3570     Ветка EMediaEvent::Internal_PurgeVideoSamplesHint
3584       Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> CurrentPlayer = Player;
3586       Если (!CurrentPlayer.IsValid())
3588         Завершает вызов без значения
3592       Вызывает check(CurrentPlayer->GetPlayerFeatureFlag(IMediaPlayer::EFeatureFlag::UsePlaybackTimingV2))
3595       Если (BlockOnRange.IsSet())
3598         Завершает вызов без значения
3601       Объявляет — const float Rate = CurrentRate;
3602       Если (Rate == 0.0f)
3604         Завершает вызов без значения
3615       Объявляет — TRange<FMediaTimeStamp> TimeRange;
3616       Если (!GetCurrentPlaybackTimeRange(TimeRange, Rate, FTimespan::FromMilliseconds(kOutdatedSamplePurgeRange), true))
3618         Завершает вызов без значения
3621       Объявляет — bool bReverse = (Rate < 0.0f);
3622       Объявляет — const float RateFactor = (Rate != 0.0f) ? (1.0f / Rate) : 1.0f;
3625       Объявляет — uint32 NumPurged = 0;
3626       Если (CurrentPlayer->GetSamples().NumVideoSamples() >= kMinFramesInVideoQueueToPurge)
3628         Записывает в NumPurged значение CurrentPlayer->GetSamples().PurgeOutdatedVideoSamples(TimeRange.GetLowerBoundValue(), bReverse, FTimespan::FromSeconds(kOutdatedVideoSamplesTolerance * RateFactor))
3630       Вызывает SET_DWORD_STAT(STAT_MediaUtils_FacadeNumPurgedVideoSamples, NumPurged)
3631       Вызывает INC_DWORD_STAT_BY(STAT_MediaUtils_FacadeTotalPurgedVideoSamples, NumPurged)
3636       Записывает в NumPurged значение 0
3637       Если (CurrentPlayer->GetSamples().NumCaptionSamples() >= kMinFramesInCaptionQueueToPurge)
3639         Записывает в NumPurged значение CurrentPlayer->GetSamples().PurgeOutdatedCaptionSamples(TimeRange.GetLowerBoundValue(), bReverse, FTimespan::FromSeconds(kOutdatedSubtitleSamplesTolerance * RateFactor))
3641       Вызывает SET_DWORD_STAT(STAT_MediaUtils_FacadeNumPurgedSubtitleSamples, NumPurged)
3642       Вызывает INC_DWORD_STAT_BY(STAT_MediaUtils_FacadeTotalPurgedSubtitleSamples, NumPurged)
3645       Записывает в NumPurged значение 0
3646       Если (CurrentPlayer->GetSamples().NumSubtitleSamples() >= kMinFramesInSubtitleQueueToPurge)
3648         Записывает в NumPurged значение CurrentPlayer->GetSamples().PurgeOutdatedSubtitleSamples(TimeRange.GetLowerBoundValue(), bReverse, FTimespan::FromSeconds(kOutdatedSubtitleSamplesTolerance * RateFactor))
3650       Вызывает SET_DWORD_STAT(STAT_MediaUtils_FacadeNumPurgedCaptionSamples, NumPurged)
3651       Вызывает INC_DWORD_STAT_BY(STAT_MediaUtils_FacadeTotalPurgedCaptionSamples, NumPurged)
3652       Выходит из ближайшего цикла или switch — break;
3655     Ветка EMediaEvent::Internal_VideoSamplesAvailable
3657       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Video samples ARE available")
3658       Записывает в VideoSampleAvailability значение 1
3659       Выходит из ближайшего цикла или switch — break;
3661     Ветка EMediaEvent::Internal_VideoSamplesUnavailable
3663       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Video samples are NOT available")
3664       Записывает в VideoSampleAvailability значение 0
3665       Выходит из ближайшего цикла или switch — break;
3667     Ветка EMediaEvent::Internal_AudioSamplesAvailable
3669       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Audio samples ARE available")
3670       Записывает в AudioSampleAvailability значение 1
3671       Выходит из ближайшего цикла или switch — break;
3673     Ветка EMediaEvent::Internal_AudioSamplesUnavailable
3675       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Audio samples are NOT available")
3676       Записывает в AudioSampleAvailability значение 0
3677       Выходит из ближайшего цикла или switch — break;
3680     Ветка EMediaEvent::Internal_RequestVideoSampleRefresh
3683       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade [%ls]: Request video sample refresh", *PlayerGuid.ToString())
3684       Объявляет — FScopeLock Lock(&TimeValueLock);
3685       Записывает в LastVideoSampleProcessedTimeRange значение TRange<FMediaTimeStamp>::Empty()
3686       Выходит из ближайшего цикла или switch — break;
3689     Ветка default
3691       Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Received media event %ls", *MediaUtils::EventToString(Event))
3692       Выходит из ближайшего цикла или switch — break;
3696 Иначе
3698   Вызывает UE_LOGF(LogMediaUtils, VeryVerbose, "PlayerFacade: Received media event %ls", *MediaUtils::EventToString(Event))
3699   Вызывает QueuedEvents.Enqueue(Event)
```

<a id="sym-1463538"></a>

## FMediaPlayerFacade::ReInit

Source/Runtime/MediaUtils/Private/MediaPlayerFacade.cpp, строка 3703 · function

```
void FMediaPlayerFacade::ReInit()
```

AST · строки 3703–3733

```
3707 Объявляет — FScopeLock lock(&CriticalSection);
3708 Вызывает BlockOnRange.Reset()
3709 Записывает в BlockOnRangeDisabled значение false
3710 Вызывает CurrentUrl.Empty()
3711 Записывает в LastRate значение 0.0f
3712 Записывает в CurrentRate значение 0.0f
3713 Записывает в bHaveActiveAudio значение false
3714 Записывает в VideoSampleAvailability значение -1
3715 Записывает в AudioSampleAvailability значение -1
3716 Записывает в NextVideoSampleTime значение FTimespan::Zero()
3720 Объявляет — FScopeLock lock(&TimeValueLock);
3721 Вызывает LastAudioRenderedSampleTime.Invalidate()
3722 Вызывает LastAudioSampleProcessedTime.Invalidate()
3723 Записывает в LastVideoSampleProcessedTimeRange значение TRange<FMediaTimeStamp>::Empty()
3724 Вызывает CurrentFrameAudioTimeStamp.Invalidate()
3725 Вызывает CurrentFrameVideoTimeStamp.Invalidate()
3726 Вызывает CurrentFrameVideoDisplayTimeStamp.Invalidate()
3727 Вызывает NextEstVideoTimeAtFrameStart.Invalidate()
3728 Вызывает MostRecentlyDeliveredVideoFrameTimecode.Reset()
3729 Вызывает SeekTargetTime.Invalidate()
3730 Вызывает NextSeekTime.Reset()
3731 Вызывает NextSequenceIndex.Reset()
```

<a id="sym-1463539"></a>

## FMediaRecorderClockSink::FMediaRecorderClockSink

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 34 · function

```
FMediaRecorderClockSink::FMediaRecorderClockSink(FMediaRecorder & InOwner)
```

AST · строки 34–36

```
35 Инициализирует — : Owner(InOwner)
36 Пустое тело функции.
```

<a id="sym-1463540"></a>

## FMediaRecorderClockSink::~FMediaRecorderClockSink

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 38 · function

```
FMediaRecorderClockSink::~FMediaRecorderClockSink()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1463541"></a>

## FMediaRecorderClockSink::TickOutput

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 42 · function

```
void FMediaRecorderClockSink::TickOutput(FTimespan DeltaTime,FTimespan Timecode)
```

Передаёт управление Owner.TickRecording без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Owner.TickRecording()
```

<a id="sym-1463542"></a>

## FMediaImagePixelData::FMediaImagePixelData

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 59 · function

```
FMediaImagePixelData::FMediaImagePixelData(TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & InSample,const FIntPoint & InSize,EImagePixelType InPixelType,ERGBFormat InPixelLayout,uint8 InBitDepth,uint8 InNumChannels)
```

AST · строки 59–68

```
65 Инициализирует — : FImagePixelData(InSize, InPixelType, InPixelLayout, InBitDepth, InNumChannels, nullptr) , Sample(InSample)
67 Пустое тело функции.
```

<a id="sym-1463543"></a>

## FMediaImagePixelData::Move

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 72 · function

```
TUniquePtr<FImagePixelData> FMediaImagePixelData::Move()
```

AST · строки 72–75

```
74 Возвращает MakeUnique<FMediaImagePixelData>(MoveTemp(*this))
```

<a id="sym-1463544"></a>

## FMediaImagePixelData::Copy

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 77 · function

```
TUniquePtr<FImagePixelData> FMediaImagePixelData::Copy() const
```

AST · строки 77–80

```
79 Возвращает MakeUnique<FMediaImagePixelData>(*this)
```

<a id="sym-1463545"></a>

## FMediaImagePixelData::RetrieveData

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 82 · function

```
void FMediaImagePixelData::RetrieveData(const void * & OutDataPtr,int64 & OutSizeBytes) const
```

AST · строки 82–86

```
84 Записывает в OutDataPtr значение Sample->GetBuffer()
85 Записывает в OutSizeBytes значение int64(Sample->GetStride()) * int64(Sample->GetDim().Y)
```

<a id="sym-1463546"></a>

## MediaRecorderHelpers::CreatePixelData

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 96 · function

```
TUniquePtr<TImagePixelData<TColorType>> MediaRecorderHelpers::CreatePixelData(TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> InSample,const FIntPoint InSize,int32 InNumChannels)
```

AST · строки 96–117

```
98 Объявляет — const int64 NumberOfTexel = InSize.Y * InSize.X;
99 Объявляет — TUniquePtr<TImagePixelData<TColorType>> PixelData = MakeUnique<TImagePixelData<TColorType>>(InSize);
100 Вызывает PixelData->Pixels.Reset(NumberOfTexel)
102 Объявляет — const void* Buffer = InSample->GetBuffer();
103 Объявляет — const uint64 Stride = InSample->GetStride();
104 Если (NumberOfTexel == (Stride *InSize.Y) / InNumChannels)
106   Вызывает PixelData->Pixels.Append(reinterpret_cast<const TColorType*>(Buffer), NumberOfTexel)
108 Иначе
110   Цикл — for (int64 IndexY = 0; IndexY < InSize.Y; ++IndexY)
112     Вызывает PixelData->Pixels.Append(reinterpret_cast<const TColorType*>(reinterpret_cast<const uint8*>(Buffer) + (Stride*IndexY)), InSize.X)
116 Возвращает MoveTemp(PixelData)
```

<a id="sym-1463547"></a>

## FMediaRecorder::FMediaRecorder

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 123 · function

```
FMediaRecorder::FMediaRecorder()
```

AST · строки 123–131

```
124 Инициализирует — : bRecording(false) , bUnsupportedWarningShowed(false) , FrameCount(0) , NumerationStyle(EMediaRecorderNumerationStyle::AppendSampleTime) , bSetAlpha(false) , CompressionQuality(0) , ImageWriteQueue(nullptr)
131 Пустое тело функции.
```

<a id="sym-1463548"></a>

## FMediaRecorder::StartRecording

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 134 · function

```
void FMediaRecorder::StartRecording(const FMediaRecorderData & InRecoderData)
```

AST · строки 134–163

```
136 Если (bRecording)
138   Вызывает StopRecording()
141 Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
143 Если (MediaModule == nullptr)
145   Завершает вызов без значения
148 Записывает в BaseFilename значение InRecoderData.BaseFilename
149 Записывает в NumerationStyle значение InRecoderData.NumerationStyle
150 Записывает в TargetImageFormat значение InRecoderData.TargetImageFormat
151 Записывает в bSetAlpha значение InRecoderData.bResetAlpha
152 Записывает в CompressionQuality значение InRecoderData.CompressionQuality
154 Записывает в SampleQueue значение MakeShared<FMediaTextureSampleQueue, ESPMode::ThreadSafe>()
155 Вызывает InRecoderData.PlayerFacade->AddVideoSampleSink(SampleQueue.ToSharedRef())
157 Записывает в ClockSink значение MakeShared<FMediaRecorderClockSink, ESPMode::ThreadSafe>(*this)
158 Вызывает MediaModule->GetClock().AddSink(ClockSink.ToSharedRef())
160 Записывает в ImageWriteQueue значение &FModuleManager::LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue()
162 Записывает в bRecording значение true
```

<a id="sym-1463549"></a>

## FMediaRecorder::StopRecording

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 166 · function

```
void FMediaRecorder::StopRecording()
```

AST · строки 166–177

```
168 Если (bRecording && ImageWriteQueue)
170   Записывает в CompletedFence значение ImageWriteQueue->CreateFence()
172 Записывает в bRecording значение false
174 Записывает в ImageWriteQueue значение nullptr
175 Вызывает ClockSink.Reset()
176 Вызывает SampleQueue.Reset()
```

<a id="sym-1463550"></a>

## FMediaRecorder::WaitPendingTasks

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 180 · function

```
bool FMediaRecorder::WaitPendingTasks(const FTimespan & InDuration)
```

AST · строки 180–189

```
182 Объявляет — bool bResult = true;
183 Если (CompletedFence.IsValid())
185   Записывает в bResult значение CompletedFence.WaitFor(InDuration)
187 Записывает в CompletedFence значение TFuture<void>()
188 Возвращает bResult
```

<a id="sym-1463551"></a>

## FMediaRecorder::TickRecording

Source/Runtime/MediaUtils/Private/MediaRecorder.cpp, строка 192 · function

```
void FMediaRecorder::TickRecording()
```

AST с фрагментами · строки 192–303

```
194 Если (!bRecording)
196   Завершает вызов без значения
199 Вызывает check(SampleQueue.IsValid())
201 Если (ImageWriteQueue == nullptr)
203   Цикл с условием — while (SampleQueue->Pop())
203     Операция — ;
204   Вызывает StopRecording()
206 Иначе
208   Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
210   Цикл с условием — while (SampleQueue->Dequeue(Sample) && Sample.IsValid())
212     Объявляет — const void* SampleBuffer = Sample->GetBuffer();
214     Если (SampleBuffer == nullptr)
216       Переходит к следующей итерации — continue;
219     Если (Sample->GetDim().GetMin() == 0)
221       Переходит к следующей итерации — continue;
224     Если (Sample->GetFormat() != EMediaTextureSampleFormat::CharBGRA && Sample->GetFormat() != EMediaTextureSampleFormat::FloatRGBA)
226       Если (!bUnsupportedWarningShowed)
228         Вызывает UE_LOGF(LogMediaUtils, Warning, "Media Source type cannot be recorded by Sequence Recorder. Texture Sample Format '%ls' is not supported by Media Recorder.", MediaTextureSampleFormat::EnumToString(Sample->GetFormat()))
229         Записывает в bUnsupportedWarningShowed значение true
231       Переходит к следующей итерации — continue;
234     Объявляет — TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>();
238     Объявляет — const FIntPoint Size = Sample->GetDim();
239     Объявляет — EImagePixelType PixelType = EImagePixelType::Color;
240     Объявляет — ERGBFormat PixelLayout = ERGBFormat::BGRA;
241     Объявляет — uint8 BitDepth = 8;
242     Объявляет — uint8 NumChannels = 4;
244     Если (Sample->GetFormat() == EMediaTextureSampleFormat::FloatRGBA)
246       Записывает в PixelType значение EImagePixelType::Float16
247       Записывает в PixelLayout значение ERGBFormat::RGBAF
248       Записывает в BitDepth значение 16
252     Объявляет — bool bUseFMediaImagePixelData = bSetAlpha || (Sample->GetStride() != Size.X * NumChannels * (BitDepth/8));
254     Если (bUseFMediaImagePixelData)
256       Объявляет — const int32 NumberOfTexel = Size.Y * Size.X;
257       Если (Sample->GetFormat() == EMediaTextureSampleFormat::FloatRGBA)
259         Записывает в ImageTask->PixelData значение MediaRecorderHelpers::CreatePixelData<FFloat16Color>(Sample, Size, NumChannels)
261       Иначе
263         Вызывает check(Sample->GetFormat() == EMediaTextureSampleFormat::CharBGRA)
264         Записывает в ImageTask->PixelData значение MediaRecorderHelpers::CreatePixelData<FColor>(Sample, Size, NumChannels)
267     Иначе
270       Записывает в ImageTask->PixelData значение MakeUnique<FMediaImagePixelData>(Sample, Size, PixelType, PixelLayout, BitDepth, NumChannels)
273     Если (bSetAlpha)
275       Вызывает check(bUseFMediaImagePixelData)
277       Вызывает ImageTask->AddPreProcessorToSetAlphaOpaque()
281     Если (Sample->GetFormat() == EMediaTextureSampleFormat::CharBGRA)
284       Вызывает ImageTask->PixelData->SetSRGB( Sample->IsOutputSrgb() )
287     Записывает в ImageTask->Format значение TargetImageFormat
288     Записывает в ImageTask->CompressionQuality значение CompressionQuality
289     Записывает в ImageTask->bOverwriteFile значение true
290     Если (NumerationStyle == EMediaRecorderNumerationStyle::AppendFrameNumber)
292       Записывает в ImageTask->Filename значение FString::Printf(TEXT("%s_%08d"), *BaseFilename, FrameCount)
294     Иначе
296       Записывает в ImageTask->Filename значение FString::Printf(TEXT("%s_%.16" INT64_FMT), *BaseFilename, Sample->GetTime().Time.GetTicks())
299     Вызывает ImageWriteQueue->Enqueue(MoveTemp(ImageTask), false)
300     Операция — ++FrameCount
```

<a id="sym-1463552"></a>

## FMediaSampleCache::FMediaSampleCache

Source/Runtime/MediaUtils/Private/MediaSampleCache.cpp, строка 20 · function

```
FMediaSampleCache::FMediaSampleCache()
```

AST · строки 20–23

```
21 Инициализирует — : CacheAhead(FTimespan::Zero()) , CacheBehind(FTimespan::Zero())
23 Пустое тело функции.
```

<a id="sym-1463553"></a>

## FMediaSampleCache::Empty

Source/Runtime/MediaUtils/Private/MediaSampleCache.cpp, строка 29 · function

```
void FMediaSampleCache::Empty()
```

AST · строки 29–37

```
31 Объявляет — FScopeLock Lock(&CriticalSection);
33 Вызывает AudioSamples.Empty()
34 Вызывает MetadataSamples.Empty()
35 Вызывает OverlaySamples.Empty()
36 Вызывает VideoSamples.Empty()
```

<a id="sym-1463554"></a>

## FMediaSampleCache::GetAudioSample

Source/Runtime/MediaUtils/Private/MediaSampleCache.cpp, строка 40 · function

```
TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> FMediaSampleCache::GetAudioSample(FTimespan)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–68

```
42 Возвращает nullptr
```

<a id="sym-1463555"></a>

## FMediaSampleCache::GetCachedAudioSampleRanges

Source/Runtime/MediaUtils/Private/MediaSampleCache.cpp, строка 71 · function

```
void FMediaSampleCache::GetCachedAudioSampleRanges(TRangeSet<FTimespan> & OutTimeRanges) const
```

AST · строки 71–80

```
73 Объявляет — FScopeLock Lock(&CriticalSection);
75 Перебор — for (const TSharedPtr<IMediaAudioSample, ESPMode::ThreadSafe>& Sample : AudioSamples)
77   Объявляет — const FTimespan SampleTime = Sample->GetTime().Time;
78   Вызывает OutTimeRanges.Add(TRange<FTimespan>(SampleTime, SampleTime + Sample->GetDuration()))
```

<a id="sym-1463556"></a>

## FMediaSampleCache::GetCachedVideoSampleRanges

Source/Runtime/MediaUtils/Private/MediaSampleCache.cpp, строка 83 · function

```
void FMediaSampleCache::GetCachedVideoSampleRanges(TRangeSet<FTimespan> & OutTimeRanges) const
```

AST · строки 83–92

```
85 Объявляет — FScopeLock Lock(&CriticalSection);
87 Перебор — for (const TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe>& Sample : VideoSamples)
89   Объявляет — const FTimespan SampleTime = Sample->GetTime().Time;
90   Вызывает OutTimeRanges.Add(TRange<FTimespan>(SampleTime, SampleTime + Sample->GetDuration()))
```

<a id="sym-1463557"></a>

## FMediaSampleCache::GetOverlaySamples

Source/Runtime/MediaUtils/Private/MediaSampleCache.cpp, строка 95 · function

```
void FMediaSampleCache::GetOverlaySamples(FTimespan Time,TArray<TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe>> &)
```

AST · строки 95–111

```
96 Пустое тело функции.
```

<a id="sym-1463558"></a>

## FMediaSampleCache::GetVideoSample

Source/Runtime/MediaUtils/Private/MediaSampleCache.cpp, строка 114 · function

```
TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> FMediaSampleCache::GetVideoSample(FTimespan,bool)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 114–168

```
116 Возвращает nullptr
```

<a id="sym-1463559"></a>

## FMediaSampleCache::Tick

Source/Runtime/MediaUtils/Private/MediaSampleCache.cpp, строка 171 · function

```
void FMediaSampleCache::Tick(FTimespan,float,FTimespan)
```

AST · строки 171–259

```
172 Пустое тело функции.
```

<a id="sym-1463560"></a>

## FetchSample

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 14 · function

```
bool FetchSample(TMediaSampleQueue<SampleType,SinkType> & SampleQueue,TRange<FTimespan> TimeRange,TSharedPtr<SampleType,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 14–34

```
16 Объявляет — TSharedPtr<SampleType, ESPMode::ThreadSafe> Sample;
18 Если (!SampleQueue.Peek(Sample))
20   Возвращает false
23 Объявляет — const FTimespan SampleTime = Sample->GetTime().Time;
25 Если (!TimeRange.Overlaps(TRange<FTimespan>(SampleTime, SampleTime + Sample->GetDuration())))
27   Возвращает false
30 Записывает в OutSample значение Sample
31 Вызывает SampleQueue.Pop()
33 Возвращает true
```

<a id="sym-1463561"></a>

## FetchSample

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 38 · function

```
bool FetchSample(TMediaSampleQueue<SampleType,SinkType> & SampleQueue,TRange<FMediaTimeStamp> TimeRange,TSharedPtr<SampleType,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 38–58

```
40 Объявляет — TSharedPtr<SampleType, ESPMode::ThreadSafe> Sample;
42 Если (!SampleQueue.Peek(Sample))
44   Возвращает false
47 Объявляет — const FMediaTimeStamp SampleTime = Sample->GetTime();
49 Если (!TimeRange.Overlaps(TRange<FMediaTimeStamp>(SampleTime, SampleTime + Sample->GetDuration())))
51   Возвращает false
54 Записывает в OutSample значение Sample
55 Вызывает SampleQueue.Pop()
57 Возвращает true
```

<a id="sym-1463562"></a>

## FMediaSamples::FMediaSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 63 · function

```
FMediaSamples::FMediaSamples(uint32 InMaxNumberOfQueuedAudioSamples,uint32 InMaxNumberOfQueuedVideoSamples,uint32 InMaxNumberOfQueuedCaptionSamples,uint32 InMaxNumberOfQueuedSubtitlesSamples,uint32 InMaxNumberOfQueuedMetaDataSamples)
```

AST · строки 63–70

```
64 Инициализирует — : AudioSampleQueue(InMaxNumberOfQueuedAudioSamples) , CaptionSampleQueue(InMaxNumberOfQueuedCaptionSamples) , MetadataSampleQueue(InMaxNumberOfQueuedMetaDataSamples) , SubtitleSampleQueue(InMaxNumberOfQueuedSubtitlesSamples) , VideoSampleQueue(InMaxNumberOfQueuedVideoSamples)
69 Пустое тело функции.
```

<a id="sym-1463563"></a>

## FMediaSamples::~FMediaSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 72 · prototype

```
FMediaSamples::~FMediaSamples()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463564"></a>

## FMediaSamples::FetchAudio

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 74 · function

```
bool FMediaSamples::FetchAudio(TRange<FTimespan> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами AudioSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FetchSample(AudioSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463565"></a>

## FMediaSamples::FetchCaption

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 80 · function

```
bool FMediaSamples::FetchCaption(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами CaptionSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FetchSample(CaptionSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463566"></a>

## FMediaSamples::FetchMetadata

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 86 · function

```
bool FMediaSamples::FetchMetadata(TRange<FTimespan> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами MetadataSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FetchSample(MetadataSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463567"></a>

## FMediaSamples::FetchSubtitle

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 92 · function

```
bool FMediaSamples::FetchSubtitle(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами SubtitleSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FetchSample(SubtitleSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463568"></a>

## FMediaSamples::FetchVideo

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 98 · function

```
bool FMediaSamples::FetchVideo(TRange<FTimespan> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами VideoSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FetchSample(VideoSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463569"></a>

## FMediaSamples::FetchAudio

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 103 · function

```
bool FMediaSamples::FetchAudio(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами AudioSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FetchSample(AudioSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463570"></a>

## FMediaSamples::FetchCaption

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 108 · function

```
bool FMediaSamples::FetchCaption(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами CaptionSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FetchSample(CaptionSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463571"></a>

## FMediaSamples::FetchSubtitle

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 113 · function

```
bool FMediaSamples::FetchSubtitle(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами SubtitleSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает FetchSample(SubtitleSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463572"></a>

## FMediaSamples::FetchMetadata

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 118 · function

```
bool FMediaSamples::FetchMetadata(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами MetadataSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FetchSample(MetadataSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463573"></a>

## FMediaSamples::FetchVideo

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 123 · function

```
bool FMediaSamples::FetchVideo(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат FetchSample с аргументами VideoSampleQueue, TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FetchSample(VideoSampleQueue, TimeRange, OutSample)
```

<a id="sym-1463574"></a>

## FMediaSamples::FlushSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 128 · function

```
void FMediaSamples::FlushSamples()
```

AST · строки 128–138

```
131 Вызывает check(IsInGameThread() || IsInSlateThread())
133 Вызывает AudioSampleQueue.RequestFlush()
134 Вызывает MetadataSampleQueue.RequestFlush()
135 Вызывает CaptionSampleQueue.RequestFlush()
136 Вызывает SubtitleSampleQueue.RequestFlush()
137 Вызывает VideoSampleQueue.RequestFlush()
```

<a id="sym-1463575"></a>

## FMediaSamples::SetMinExpectedNextSequenceIndex

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 140 · function

```
void FMediaSamples::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

AST · строки 140–159

```
142 Если (!InNextSequenceIndex.IsSet())
144   Вызывает NextMinSequenceIndex.Reset()
145   Завершает вызов без значения
147 Если (NextMinSequenceIndex == InNextSequenceIndex)
149   Завершает вызов без значения
151 Записывает в NextMinSequenceIndex значение InNextSequenceIndex
152 Объявляет — int32 nsi = InNextSequenceIndex.GetValue();
154 Вызывает AudioSampleQueue.PurgeUntilSequenceIndex(nsi)
155 Вызывает MetadataSampleQueue.PurgeUntilSequenceIndex(nsi)
156 Вызывает CaptionSampleQueue.PurgeUntilSequenceIndex(nsi)
157 Вызывает SubtitleSampleQueue.PurgeUntilSequenceIndex(nsi)
158 Вызывает VideoSampleQueue.PurgeUntilSequenceIndex(nsi)
```

<a id="sym-1463576"></a>

## FMediaSamples::AddAudio

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 161 · function

```
void FMediaSamples::AddAudio(const TSharedRef<IMediaAudioSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 161–167

```
163 Если (Sample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
165   Вызывает AudioSampleQueue.Enqueue(Sample)
```

<a id="sym-1463577"></a>

## FMediaSamples::AddCaption

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 169 · function

```
void FMediaSamples::AddCaption(const TSharedRef<IMediaOverlaySample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 169–175

```
171 Если (Sample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
173   Вызывает CaptionSampleQueue.Enqueue(Sample)
```

<a id="sym-1463578"></a>

## FMediaSamples::AddMetadata

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 177 · function

```
void FMediaSamples::AddMetadata(const TSharedRef<IMediaBinarySample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 177–183

```
179 Если (Sample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
181   Вызывает MetadataSampleQueue.Enqueue(Sample)
```

<a id="sym-1463579"></a>

## FMediaSamples::AddSubtitle

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 185 · function

```
void FMediaSamples::AddSubtitle(const TSharedRef<IMediaOverlaySample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 185–191

```
187 Если (Sample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
189   Вызывает SubtitleSampleQueue.Enqueue(Sample)
```

<a id="sym-1463580"></a>

## FMediaSamples::AddVideo

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 193 · function

```
void FMediaSamples::AddVideo(const TSharedRef<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 193–199

```
195 Если (Sample->GetTime().GetSequenceIndex() >= NextMinSequenceIndex.Get(0))
197   Вызывает VideoSampleQueue.Enqueue(Sample)
```

<a id="sym-1463581"></a>

## FMediaSamples::FetchBestVideoSampleForTimeRange

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 206 · function

```
FMediaSamples::EFetchBestSampleResult FMediaSamples::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bReverse,bool bConsistentResult)
```

AST · строки 206–212

```
208 Объявляет — EMediaSampleQueueFetchResult FetchRes = VideoSampleQueue.FetchBestSampleForTimeRange(TimeRange, OutSample, bReverse, bConsistentResult);
209 Объявляет — EFetchBestSampleResult Ret = FetchRes == EMediaSampleQueueFetchResult::Found ? EFetchBestSampleResult::Ok : FetchRes == EMediaSampleQueueFetchResult::None ? EFetchBestSampleResult::NoSample : EFetchBestSampleResult::PurgedToEmpty;
211 Возвращает Ret
```

<a id="sym-1463582"></a>

## FMediaSamples::PurgeOutdatedVideoSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 217 · function

```
uint32 FMediaSamples::PurgeOutdatedVideoSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

Возвращает результат VideoSampleQueue.PurgeOutdatedSamples с аргументами ReferenceTime, bReversed, MaxAge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает VideoSampleQueue.PurgeOutdatedSamples(ReferenceTime, bReversed, MaxAge)
```

<a id="sym-1463583"></a>

## FMediaSamples::PurgeOutdatedSubtitleSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 225 · function

```
uint32 FMediaSamples::PurgeOutdatedSubtitleSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

Возвращает результат SubtitleSampleQueue.PurgeOutdatedSamples с аргументами ReferenceTime, bReversed, MaxAge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает SubtitleSampleQueue.PurgeOutdatedSamples(ReferenceTime, bReversed, MaxAge)
```

<a id="sym-1463584"></a>

## FMediaSamples::PurgeOutdatedCaptionSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 233 · function

```
uint32 FMediaSamples::PurgeOutdatedCaptionSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

Возвращает результат CaptionSampleQueue.PurgeOutdatedSamples с аргументами ReferenceTime, bReversed, MaxAge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает CaptionSampleQueue.PurgeOutdatedSamples(ReferenceTime, bReversed, MaxAge)
```

<a id="sym-1463585"></a>

## FMediaSamples::PurgeOutdatedMetadataSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 241 · function

```
uint32 FMediaSamples::PurgeOutdatedMetadataSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

Возвращает результат MetadataSampleQueue.PurgeOutdatedSamples с аргументами ReferenceTime, bReversed, MaxAge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает MetadataSampleQueue.PurgeOutdatedSamples(ReferenceTime, bReversed, MaxAge)
```

<a id="sym-1463586"></a>

## FMediaSamples::CanReceiveVideoSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 249 · function

```
bool FMediaSamples::CanReceiveVideoSamples(uint32 Num) const
```

Возвращает результат VideoSampleQueue.CanAcceptSamples с аргументами Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает VideoSampleQueue.CanAcceptSamples(Num)
```

<a id="sym-1463587"></a>

## FMediaSamples::CanReceiveAudioSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 257 · function

```
bool FMediaSamples::CanReceiveAudioSamples(uint32 Num) const
```

Возвращает результат AudioSampleQueue.CanAcceptSamples с аргументами Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает AudioSampleQueue.CanAcceptSamples(Num)
```

<a id="sym-1463588"></a>

## FMediaSamples::CanReceiveSubtitleSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 265 · function

```
bool FMediaSamples::CanReceiveSubtitleSamples(uint32 Num) const
```

Возвращает результат SubtitleSampleQueue.CanAcceptSamples с аргументами Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает SubtitleSampleQueue.CanAcceptSamples(Num)
```

<a id="sym-1463589"></a>

## FMediaSamples::CanReceiveCaptionSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 273 · function

```
bool FMediaSamples::CanReceiveCaptionSamples(uint32 Num) const
```

Возвращает результат CaptionSampleQueue.CanAcceptSamples с аргументами Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает CaptionSampleQueue.CanAcceptSamples(Num)
```

<a id="sym-1463590"></a>

## FMediaSamples::CanReceiveMetadataSamples

Source/Runtime/MediaUtils/Private/MediaSamples.cpp, строка 281 · function

```
bool FMediaSamples::CanReceiveMetadataSamples(uint32 Num) const
```

Возвращает результат MetadataSampleQueue.CanAcceptSamples с аргументами Num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает MetadataSampleQueue.CanAcceptSamples(Num)
```

<a id="sym-1463591"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/MediaUtils/Private/MediaUtilsModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1463592"></a>

## FMediaUtilsModule::StartupModule

Source/Runtime/MediaUtils/Private/MediaUtilsModule.cpp, строка 22 · function

```
void FMediaUtilsModule::StartupModule()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1463593"></a>

## FMediaUtilsModule::ShutdownModule

Source/Runtime/MediaUtils/Private/MediaUtilsModule.cpp, строка 23 · function

```
void FMediaUtilsModule::ShutdownModule()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1463594"></a>

## FMediaUtilsModule::SupportsDynamicReloading

Source/Runtime/MediaUtils/Private/MediaUtilsModule.cpp, строка 25 · function

```
bool FMediaUtilsModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-1463595"></a>

## IMPLEMENT_MODULE

Source/Runtime/MediaUtils/Private/MediaUtilsModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FMediaUtilsModule,MediaUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1463596"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/MediaUtils/Private/MediaUtilsPrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-1463597"></a>

## FAppMediaTimeSource::~FAppMediaTimeSource

Source/Runtime/MediaUtils/Public/AppMediaTimeSource.h, строка 18 · prototype

```
FAppMediaTimeSource::~FAppMediaTimeSource()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463598"></a>

## FAppMediaTimeSource::GetTimecode

Source/Runtime/MediaUtils/Public/AppMediaTimeSource.h, строка 24 · prototype

```
FTimespan FAppMediaTimeSource::GetTimecode()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463364)

<a id="sym-1463599"></a>

## IMediaPlayerLifecycleManagerDelegate::IOpenRequest::~IOpenRequest

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 88 · prototype

```
IMediaPlayerLifecycleManagerDelegate::IOpenRequest::~IOpenRequest()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463600"></a>

## IMediaPlayerLifecycleManagerDelegate::IOpenRequest::GetUrl

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 90 · prototype

```
const FString & IMediaPlayerLifecycleManagerDelegate::IOpenRequest::GetUrl() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463601"></a>

## IMediaPlayerLifecycleManagerDelegate::IOpenRequest::GetOptions

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 91 · prototype

```
const IMediaOptions * IMediaPlayerLifecycleManagerDelegate::IOpenRequest::GetOptions() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463602"></a>

## IMediaPlayerLifecycleManagerDelegate::IOpenRequest::GetPlayerOptions

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 92 · prototype

```
const FMediaPlayerOptions * IMediaPlayerLifecycleManagerDelegate::IOpenRequest::GetPlayerOptions() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463603"></a>

## IMediaPlayerLifecycleManagerDelegate::IOpenRequest::GetPlayerFactory

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 93 · prototype

```
IMediaPlayerFactory * IMediaPlayerLifecycleManagerDelegate::IOpenRequest::GetPlayerFactory() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463604"></a>

## IMediaPlayerLifecycleManagerDelegate::IOpenRequest::WillCreateNewPlayer

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 94 · prototype

```
bool IMediaPlayerLifecycleManagerDelegate::IOpenRequest::WillCreateNewPlayer() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463605"></a>

## IMediaPlayerLifecycleManagerDelegate::IOpenRequest::WillUseNewResources

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 95 · prototype

```
bool IMediaPlayerLifecycleManagerDelegate::IOpenRequest::WillUseNewResources(uint32 ResourceFlags) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463606"></a>

## IMediaPlayerLifecycleManagerDelegate::IControl::~IControl

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 103 · prototype

```
IMediaPlayerLifecycleManagerDelegate::IControl::~IControl()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463607"></a>

## IMediaPlayerLifecycleManagerDelegate::IControl::SubmitOpenRequest

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 105 · prototype

```
bool IMediaPlayerLifecycleManagerDelegate::IControl::SubmitOpenRequest(IOpenRequestRef && OpenRequest)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463608"></a>

## IMediaPlayerLifecycleManagerDelegate::IControl::GetFacade

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 107 · prototype

```
TSharedPtr<FMediaPlayerFacade,ESPMode::ThreadSafe> IMediaPlayerLifecycleManagerDelegate::IControl::GetFacade() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463609"></a>

## IMediaPlayerLifecycleManagerDelegate::IControl::GetMediaPlayerInstanceID

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 108 · prototype

```
uint64 IMediaPlayerLifecycleManagerDelegate::IControl::GetMediaPlayerInstanceID() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463610"></a>

## IMediaPlayerLifecycleManagerDelegate::~IMediaPlayerLifecycleManagerDelegate

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 112 · prototype

```
IMediaPlayerLifecycleManagerDelegate::~IMediaPlayerLifecycleManagerDelegate()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463611"></a>

## IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerOpen

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 114 · prototype

```
bool IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerOpen(IControlRef Control,IOpenRequestRef OpenRequest)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463612"></a>

## IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerCreated

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 115 · prototype

```
void IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerCreated(IControlRef Control)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463613"></a>

## IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerCreateFailed

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 116 · prototype

```
void IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerCreateFailed(IControlRef Control)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463614"></a>

## IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerClosed

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 117 · prototype

```
void IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerClosed(IControlRef Control)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463615"></a>

## IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerDestroyed

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 118 · prototype

```
void IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerDestroyed(IControlRef Control)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463616"></a>

## IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerResourcesReleased

Source/Runtime/MediaUtils/Public/IMediaPlayerLifecycleManager.h, строка 119 · prototype

```
void IMediaPlayerLifecycleManagerDelegate::OnMediaPlayerResourcesReleased(IControlRef Control,uint32 ResourceFlags)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463617"></a>

## FMediaAudioResampler::FMediaAudioResampler

Source/Runtime/MediaUtils/Public/MediaAudioResampler.h, строка 24 · prototype

```
FMediaAudioResampler::FMediaAudioResampler()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463374)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1463618"></a>

## FMediaAudioResampler::Flush

Source/Runtime/MediaUtils/Public/MediaAudioResampler.h, строка 29 · prototype

```
void FMediaAudioResampler::Flush()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463375)

Комментарий исходника

```
Flush the resampler.
```

<a id="sym-1463619"></a>

## FMediaAudioResampler::Generate

Source/Runtime/MediaUtils/Public/MediaAudioResampler.h, строка 43 · prototype

```
uint32 FMediaAudioResampler::Generate(float * Output,FMediaTimeStamp & OutTime,const uint32 FramesRequested,float Rate,FTimespan Time,FMediaAudioSampleSource & SampleSource,uint32 & JumpFrame)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463376)

Комментарий исходника

```
Generate the next frame of audio.

@param Output The output sample buffer (will be incremented by the number of sample values written).
@param OutTime The time of the first output frame that was returned.
@param FramesRequested The maximum number of frames to get.
@param Rate The current play rate.
@param Time The current play time.
@param SampleSource The object that provides more audio samples if needed.
@param JumpFrame Frame that a jump in time occured on.
@return The actual number of frames returned.
```

<a id="sym-1463620"></a>

## FMediaAudioResampler::Initialize

Source/Runtime/MediaUtils/Public/MediaAudioResampler.h, строка 51 · prototype

```
void FMediaAudioResampler::Initialize(const uint32 InOutputChannels,const uint32 InOutputSampleRate)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463377)

Комментарий исходника

```
Initialize the resampler.

@param InOutputSampleRate Desired output sample rate.
@see SetAudioSamples
```

<a id="sym-1463621"></a>

## FMediaAudioResampler::ClearInput

Source/Runtime/MediaUtils/Public/MediaAudioResampler.h, строка 60 · prototype

```
void FMediaAudioResampler::ClearInput()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463379)

Комментарий исходника

```
Clear the input samples.

@see SetInput
```

<a id="sym-1463622"></a>

## FMediaAudioResampler::SetInput

Source/Runtime/MediaUtils/Public/MediaAudioResampler.h, строка 69 · prototype

```
bool FMediaAudioResampler::SetInput(const TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463378)

Комментарий исходника

```
Set the audio sample to be resampled.

@param Sample The input audio sample.
@return true on success, false otherwise.
@see ClearInput
```

<a id="sym-1463623"></a>

## MediaCaptureSupport::EnumerateAudioCaptureDevices

Source/Runtime/MediaUtils/Public/MediaCaptureSupport.h, строка 19 · prototype

```
void MediaCaptureSupport::EnumerateAudioCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463380)

Комментарий исходника

```
Enumerate available audio capture devices.

@param OutDeviceInfos Will contain information about the devices.
@see EnumerateVideoCaptureDevices
```

<a id="sym-1463624"></a>

## MediaCaptureSupport::EnumerateVideoCaptureDevices

Source/Runtime/MediaUtils/Public/MediaCaptureSupport.h, строка 27 · prototype

```
void MediaCaptureSupport::EnumerateVideoCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463381)

Комментарий исходника

```
Enumerate available video capture devices.

@param OutDeviceInfos Will contain information about the devices.
@see EnumerateAudioCaptureDevices
```

<a id="sym-1463625"></a>

## FMediaDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MediaUtils/Public/MediaDelegates.h, строка 22 · prototype

```
FMediaDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSampleDiscardedDelegate,const UMediaTexture *,TSharedMediaTextureSample)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSampleDiscardedDelegate,const UMediaTexture *,TSharedMediaTextureSample). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1463626"></a>

## FMediaDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/MediaUtils/Public/MediaDelegates.h, строка 23 · prototype

```
FMediaDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPreSampleRenderDelegate,const UMediaTexture *,bool,TSharedMediaTextureSample)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreSampleRenderDelegate,const UMediaTexture *,bool,TSharedMediaTextureSample). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1463627"></a>

## FMediaDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MediaUtils/Public/MediaDelegates.h, строка 24 · prototype

```
FMediaDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnSampleRenderedDelegate,const FTextureResource *,TSharedMediaTextureSample)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1463628"></a>

## FMediaDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/MediaUtils/Public/MediaDelegates.h, строка 25 · prototype

```
FMediaDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnMediaTextureResourceReleasedDelegate,FRHITexture *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1463629"></a>

## MediaUtils::EventToString

Source/Runtime/MediaUtils/Public/MediaHelpers.h, строка 21 · prototype

```
FString MediaUtils::EventToString(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463382)

Комментарий исходника

```
Convert a media event to a human readable string.

@param Event The event.
@return The corresponding string.
@see StateToString, TrackTypeToString
```

<a id="sym-1463630"></a>

## MediaUtils::StateToString

Source/Runtime/MediaUtils/Public/MediaHelpers.h, строка 30 · prototype

```
FString MediaUtils::StateToString(EMediaState State)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463383)

Комментарий исходника

```
Convert a media state to a human readable string.

@param State The state.
@return The corresponding string.
@see EventToString, TrackTypeToString
```

<a id="sym-1463631"></a>

## MediaUtils::TrackTypeToString

Source/Runtime/MediaUtils/Public/MediaHelpers.h, строка 39 · prototype

```
FString MediaUtils::TrackTypeToString(EMediaTrackType TrackType)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463384)

Комментарий исходника

```
Convert a media track type to a human readable string.

@param TrackType The track type.
@return The corresponding string.
@see EventToString, StateToString
```

<a id="sym-1463632"></a>

## IMediaPoolable::InitializePoolable

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 27 · function

```
void IMediaPoolable::InitializePoolable()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1463633"></a>

## IMediaPoolable::ShutdownPoolable

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 37 · function

```
void IMediaPoolable::ShutdownPoolable()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1463634"></a>

## IMediaPoolable::IsReadyForReuse

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 42 · function

```
bool IMediaPoolable::IsReadyForReuse()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-1463635"></a>

## IMediaPoolable::~IMediaPoolable

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 50 · prototype

```
IMediaPoolable::~IMediaPoolable()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463636"></a>

## TMediaPoolDefaultObjectAllocator::Alloc

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 57 · function

```
ObjectType * TMediaPoolDefaultObjectAllocator::Alloc()
```

AST · строки 57–57

```
57 Возвращает new ObjectType
```

<a id="sym-1463637"></a>

## TMediaObjectPool::TStorage::TStorage

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 77 · function

```
TMediaObjectPool::TStorage::TStorage(ObjectAllocator * InObjectAllocatorInstance)
```

AST · строки 77–79

```
78 Инициализирует — : ObjectAllocatorInstance(InObjectAllocatorInstance)
79 Пустое тело функции.
```

<a id="sym-1463638"></a>

## TMediaObjectPool::TStorage::~TStorage

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 82 · function

```
TMediaObjectPool::TStorage::~TStorage()
```

AST · строки 82–91

```
84 Вызывает Reserve(0)
85 Объявляет — ObjectType* Object;
86 Цикл с условием — while (WaitReadyForReuse.Dequeue(Object))
88   Вызывает Object->ShutdownPoolable()
89   Операция — delete Object
```

<a id="sym-1463639"></a>

## TMediaObjectPool::TStorage::Acquire

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 99 · function

```
ObjectType * TMediaObjectPool::TStorage::Acquire(bool bAlloc=true)
```

AST · строки 99–147

```
101 Объявляет — ObjectType* Result = nullptr;
103 Объявляет — FScopeLock Lock(&CriticalSection);
105 Если (Pool.Num() > 0)
107   Записывает в Result значение Pool.Pop(EAllowShrinking::No)
109 Иначе
113   Объявляет — ObjectType* PeekObject;
114   Цикл с условием — while (WaitReadyForReuse.Peek(PeekObject))
116     Если (!PeekObject->IsReadyForReuse())
118       Выходит из ближайшего цикла или switch — break;
121     Вызывает WaitReadyForReuse.Pop()
122     Вызывает PeekObject->ShutdownPoolable()
123     Если (!Result)
125       Записывает в Result значение PeekObject
127     Иначе
129       Вызывает Pool.Add(PeekObject)
135 Если (Result == nullptr && bAlloc)
137   Записывает в Result значение ObjectAllocatorInstance->Alloc()
139 Иначе
141   Возвращает Result
144 Вызывает Result->InitializePoolable()
146 Возвращает Result
```

<a id="sym-1463640"></a>

## TMediaObjectPool::TStorage::Num

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 150 · function

```
int32 TMediaObjectPool::TStorage::Num() const
```

AST · строки 150–154

```
152 Объявляет — FScopeLock Lock(&CriticalSection);
153 Возвращает Pool.Num()
```

<a id="sym-1463641"></a>

## TMediaObjectPool::TStorage::Release

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 157 · function

```
void TMediaObjectPool::TStorage::Release(ObjectType * Object)
```

AST · строки 157–175

```
159 Если (Object == nullptr)
161   Завершает вызов без значения
164 Объявляет — FScopeLock Lock(&CriticalSection);
166 Если (Object->IsReadyForReuse())
168   Вызывает Object->ShutdownPoolable()
169   Вызывает Pool.Push(Object)
171 Иначе
173   Вызывает WaitReadyForReuse.Enqueue(Object)
```

<a id="sym-1463642"></a>

## TMediaObjectPool::TStorage::Reserve

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 178 · function

```
void TMediaObjectPool::TStorage::Reserve(uint32 NumObjects)
```

AST · строки 178–191

```
180 Объявляет — FScopeLock Lock(&CriticalSection);
182 Цикл с условием — while (NumObjects < (uint32)Pool.Num())
184   Операция — delete Pool.Pop(EAllowShrinking::No)
187 Цикл с условием — while (NumObjects > (uint32)Pool.Num())
189   Вызывает Pool.Push(ObjectAllocatorInstance->Alloc())
```

<a id="sym-1463643"></a>

## TMediaObjectPool::TStorage::Tick

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 194 · function

```
void TMediaObjectPool::TStorage::Tick()
```

AST · строки 194–216

```
196 Если (WaitReadyForReuse.IsEmpty())
199   Завершает вызов без значения
202 Объявляет — FScopeLock Lock(&CriticalSection);
204 Объявляет — ObjectType* Object;
205 Цикл с условием — while (WaitReadyForReuse.Peek(Object))
207   Если (!Object->IsReadyForReuse())
209     Выходит из ближайшего цикла или switch — break;
212   Вызывает Object->ShutdownPoolable()
213   Вызывает Pool.Push(Object)
214   Вызывает WaitReadyForReuse.Pop()
```

<a id="sym-1463644"></a>

## TMediaObjectPool::TDeleter::TDeleter

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 240 · function

```
TMediaObjectPool::TDeleter::TDeleter(const TSharedRef<TStorage,ESPMode::ThreadSafe> & InStorage)
```

AST · строки 240–242

```
241 Инициализирует — : StoragePtr(InStorage)
242 Пустое тело функции.
```

<a id="sym-1463645"></a>

## TMediaObjectPool::TDeleter::operator ()

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 245 · function

```
void TMediaObjectPool::TDeleter::operator ()(ObjectType * ObjectToDelete)
```

AST · строки 245–257

```
247 Объявляет — TSharedPtr<TStorage, ESPMode::ThreadSafe> PinnedStorage = StoragePtr.Pin();
249 Если (PinnedStorage.IsValid())
251   Вызывает PinnedStorage->Release(ObjectToDelete)
253 Иначе
255   Операция — delete ObjectToDelete
```

<a id="sym-1463646"></a>

## TMediaObjectPool::TMediaObjectPool

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 268 · function

```
TMediaObjectPool::TMediaObjectPool(ObjectAllocator * ObjectAllocatorInstance=nullptr)
```

AST · строки 268–270

```
269 Инициализирует — : Storage(MakeShareable(new TStorage(ObjectAllocatorInstance)))
270 Пустое тело функции.
```

<a id="sym-1463647"></a>

## TMediaObjectPool::TMediaObjectPool

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 277 · function

```
TMediaObjectPool::TMediaObjectPool(uint32 NumReserve)
```

AST · строки 277–281

```
278 Инициализирует — : Storage(MakeShareable(new TStorage(nullptr)))
280 Вызывает Storage->Reserve(NumReserve)
```

<a id="sym-1463648"></a>

## TMediaObjectPool::Acquire

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 296 · function

```
ObjectType * TMediaObjectPool::Acquire(bool bAlloc=true)
```

Возвращает результат Storage->Acquire с аргументами bAlloc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает Storage->Acquire(bAlloc)
```

<a id="sym-1463649"></a>

## TMediaObjectPool::AcquireShared

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 310 · function

```
TSharedRef<ObjectType,ESPMode::ThreadSafe> TMediaObjectPool::AcquireShared()
```

AST · строки 310–315

```
312 Объявляет — ObjectType* Object = Acquire(true);
313 Вызывает check(Object != nullptr)
314 Возвращает MakeShareable(Object, TDeleter(Storage))
```

<a id="sym-1463650"></a>

## TMediaObjectPool::AcquireShared

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 327 · function

```
TSharedPtr<ObjectType,ESPMode::ThreadSafe> TMediaObjectPool::AcquireShared(bool bAlloc)
```

AST · строки 327–337

```
329 Объявляет — ObjectType* Object = Acquire(bAlloc);
330 Если (!Object && !bAlloc)
332   Возвращает nullptr
334 Вызывает check(Object != nullptr)
336 Возвращает MakeShareable(Object, TDeleter(Storage))
```

<a id="sym-1463651"></a>

## TMediaObjectPool::Num

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 344 · function

```
int32 TMediaObjectPool::Num() const
```

Возвращает результат Storage->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает Storage->Num()
```

<a id="sym-1463652"></a>

## TMediaObjectPool::ToShared

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 356 · function

```
TSharedRef<ObjectType,ESPMode::ThreadSafe> TMediaObjectPool::ToShared(ObjectType * Object)
```

AST · строки 356–359

```
358 Возвращает MakeShareable(Object, TDeleter(Storage))
```

<a id="sym-1463653"></a>

## TMediaObjectPool::Release

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 370 · function

```
void TMediaObjectPool::Release(ObjectType * Object)
```

Передаёт управление Storage->Release с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает Storage->Release(Object)
```

<a id="sym-1463654"></a>

## TMediaObjectPool::Reset

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 381 · function

```
void TMediaObjectPool::Reset(uint32 NumObjects=0)
```

Передаёт управление Storage->Reserve с аргументами NumObjects. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает Storage->Reserve(NumObjects)
```

<a id="sym-1463655"></a>

## TMediaObjectPool::Tick

Source/Runtime/MediaUtils/Public/MediaObjectPool.h, строка 389 · function

```
void TMediaObjectPool::Tick()
```

Передаёт управление Storage->Tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает Storage->Tick()
```

<a id="sym-1463656"></a>

## FMediaPlayerFacade::FMediaPlayerFacade

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 85 · prototype

```
FMediaPlayerFacade::FMediaPlayerFacade(TWeakObjectPtr<UMediaPlayer> InMediaPlayer)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463387)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1463657"></a>

## FMediaPlayerFacade::~FMediaPlayerFacade

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 88 · prototype

```
FMediaPlayerFacade::~FMediaPlayerFacade()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463388)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1463658"></a>

## FMediaPlayerFacade::AddAudioSampleSink

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 98 · prototype

```
void FMediaPlayerFacade::AddAudioSampleSink(const TSharedRef<FMediaAudioSampleSink,ESPMode::ThreadSafe> & SampleSink)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463389)

Комментарий исходника

```
Add the given audio sample sink to this player.

@param SampleSink The sink to receive audio samples.
@see  AddCaptionSampleSink, AddMetadataSampleSink, AddSubtitleSampleSink, AddVideoSampleSink
```

<a id="sym-1463659"></a>

## FMediaPlayerFacade::AddCaptionSampleSink

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 106 · prototype

```
void FMediaPlayerFacade::AddCaptionSampleSink(const TSharedRef<FMediaOverlaySampleSink,ESPMode::ThreadSafe> & SampleSink)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463390)

Комментарий исходника

```
Add the given audio sample sink to this player.

@param SampleSink The sink to receive caption samples.
@see AddAudioSampleSink, AddMetadataSampleSink, AddSubtitleSampleSink, AddVideoSampleSink
```

<a id="sym-1463660"></a>

## FMediaPlayerFacade::AddMetadataSampleSink

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 114 · prototype

```
void FMediaPlayerFacade::AddMetadataSampleSink(const TSharedRef<FMediaBinarySampleSink,ESPMode::ThreadSafe> & SampleSink)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463391)

Комментарий исходника

```
Add the given audio sample sink to this player.

@param SampleSink The sink to receive metadata samples.
@see AddAudioSampleSink, AddCaptionSampleSink, AddSubtitleSampleSink, AddVideoSampleSink
```

<a id="sym-1463661"></a>

## FMediaPlayerFacade::AddSubtitleSampleSink

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 122 · prototype

```
void FMediaPlayerFacade::AddSubtitleSampleSink(const TSharedRef<FMediaOverlaySampleSink,ESPMode::ThreadSafe> & SampleSink)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463392)

Комментарий исходника

```
Add the given audio sample sink to this player.

@param SampleSink The sink to receive subtitle samples.
@see AddAudioSampleSink, AddCaptionSampleSink, AddMetadataSampleSink, AddVideoSampleSink
```

<a id="sym-1463662"></a>

## FMediaPlayerFacade::AddVideoSampleSink

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 130 · prototype

```
void FMediaPlayerFacade::AddVideoSampleSink(const TSharedRef<FMediaTextureSampleSink,ESPMode::ThreadSafe> & SampleSink)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463393)

Комментарий исходника

```
Add the given audio sample sink to this player.

@param SampleSink The sink to receive video samples.
@see AddAudioSampleSink, AddCaptionSampleSink, AddMetadataSampleSink, AddSubtitleSampleSink
```

<a id="sym-1463663"></a>

## FMediaPlayerFacade::CanPause

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 141 · prototype

```
bool FMediaPlayerFacade::CanPause() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463394)

Комментарий исходника

```
Whether playback can be paused.

Playback can be paused if the media supports pausing
and if it is currently playing.

@return true if pausing is allowed, false otherwise.
@see CanResume, CanScrub, CanSeek, Pause
```

<a id="sym-1463664"></a>

## FMediaPlayerFacade::CanPlayUrl

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 153 · prototype

```
bool FMediaPlayerFacade::CanPlayUrl(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463395)

Комментарий исходника

```
Whether the specified URL can be played by this player.

If a desired player name is set for this player, it will only check
whether that particular player type can play the specified URL.

@param Url The URL to check.
@param Options Optional media parameters.
@see CanPlaySource, SetDesiredPlayerName
```

<a id="sym-1463665"></a>

## FMediaPlayerFacade::CanResume

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 164 · prototype

```
bool FMediaPlayerFacade::CanResume() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463396)

Комментарий исходника

```
Whether playback can be resumed.

Playback can be resumed if media is loaded and
if it is not already playing.

@return true if resuming is allowed, false otherwise.
@see CanPause, CanScrub, CanSeek, SetRate
```

<a id="sym-1463666"></a>

## FMediaPlayerFacade::CanScrub

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 172 · prototype

```
bool FMediaPlayerFacade::CanScrub() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463397)

Комментарий исходника

```
Whether playback can be scrubbed.

@return true if scrubbing is allowed, false otherwise.
@see CanPause, CanResume, CanSeek, Seek
```

<a id="sym-1463667"></a>

## FMediaPlayerFacade::CanSeek

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 180 · prototype

```
bool FMediaPlayerFacade::CanSeek() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463398)

Комментарий исходника

```
Whether playback can jump to a position.

@return true if seeking is allowed, false otherwise.
@see CanPause, CanResume, CanScrub, Seek
```

<a id="sym-1463668"></a>

## FMediaPlayerFacade::SupportsPlaybackTimeRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 188 · prototype

```
bool FMediaPlayerFacade::SupportsPlaybackTimeRange() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463399)

Комментарий исходника

```
Check whether the player supports playing back of range within the media.

@return true if playing back a range is supported, false otherwise.
@see GetPlaybackTimeRange, SetPlaybackTimeRange
```

<a id="sym-1463669"></a>

## FMediaPlayerFacade::Close

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 193 · prototype

```
void FMediaPlayerFacade::Close()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463400)

Комментарий исходника

```
Close the currently open media, if any.
```

<a id="sym-1463670"></a>

## FMediaPlayerFacade::GetAudioTrackChannels

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 203 · prototype

```
uint32 FMediaPlayerFacade::GetAudioTrackChannels(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463401)

Комментарий исходника

```
Get the number of channels in the specified audio track.

@param TrackIndex Index of the audio track.
@param FormatIndex Index of the track format.
@return Number of channels.
@see GetAudioTrackSampleRate, GetAudioTrackType
```

<a id="sym-1463671"></a>

## FMediaPlayerFacade::GetAudioTrackSampleRate

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 213 · prototype

```
uint32 FMediaPlayerFacade::GetAudioTrackSampleRate(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463402)

Комментарий исходника

```
Get the sample rate of the specified audio track.

@param TrackIndex Index of the audio track.
@param FormatIndex Index of the track format.
@return Samples per second.
@see GetAudioTrackChannels, GetAudioTrackType
```

<a id="sym-1463672"></a>

## FMediaPlayerFacade::GetAudioTrackType

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 223 · prototype

```
FString FMediaPlayerFacade::GetAudioTrackType(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463403)

Комментарий исходника

```
Get the type of the specified audio track format.

@param TrackIndex The index of the track.
@param FormatIndex Index of the track format.
@return Audio format type string.
@see GetAudioTrackSampleRate, GetAudioTrackSampleRate
```

<a id="sym-1463673"></a>

## FMediaPlayerFacade::GetDuration

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 231 · prototype

```
FTimespan FMediaPlayerFacade::GetDuration() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463404)

Комментарий исходника

```
Get the media's duration.

@return A time span representing the duration.
@see GetTime, Seek
```

<a id="sym-1463674"></a>

## FMediaPlayerFacade::GetGuid

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 239 · prototype

```
const FGuid & FMediaPlayerFacade::GetGuid()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463405)

Комментарий исходника

```
Get the player's globally unique identifier.

@return The Guid.
@see SetGuid
```

<a id="sym-1463675"></a>

## FMediaPlayerFacade::GetInfo

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 247 · prototype

```
FString FMediaPlayerFacade::GetInfo() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463406)

Комментарий исходника

```
Get debug information about the player and currently opened media.

@return Information string.
@see GetStats
```

<a id="sym-1463676"></a>

## FMediaPlayerFacade::GetMediaInfo

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 256 · prototype

```
FVariant FMediaPlayerFacade::GetMediaInfo(FName InfoName) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463407)

Комментарий исходника

```
Get information about the media that is playing.

@param	InfoName		Name of the information we want.
@returns					Requested information, or empty if not available.
@see						UMediaPlayer::GetMediaInfo.
```

<a id="sym-1463677"></a>

## FMediaPlayerFacade::GetMediaName

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 264 · prototype

```
FText FMediaPlayerFacade::GetMediaName() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463408)

Комментарий исходника

```
Get the human readable name of the currently loaded media source.

@return Media source name, or empty text if no media is opened
@see GetPlayerName, GetUrl
```

<a id="sym-1463678"></a>

## FMediaPlayerFacade::GetMediaMetadata

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 272 · prototype

```
TSharedPtr<TMap<FString,TArray<TUniquePtr<IMediaMetadataItem>>>,ESPMode::ThreadSafe> FMediaPlayerFacade::GetMediaMetadata() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463409)

Комментарий исходника

```
Get meta data contained in the current stream

@return Map with arrays of IMediaMetaDataItem entries describing any metadata found in the current stream
@note Listen to EMediaEvent::MetadataChanged to catch updates to this data
```

<a id="sym-1463679"></a>

## FMediaPlayerFacade::GetNumTracks

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 281 · prototype

```
int32 FMediaPlayerFacade::GetNumTracks(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463410)

Комментарий исходника

```
Get the number of tracks of the given type.

@param TrackType The type of media tracks.
@return Number of tracks.
@see GetSelectedTrack, SelectTrack
```

<a id="sym-1463680"></a>

## FMediaPlayerFacade::GetNumTrackFormats

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 291 · prototype

```
int32 FMediaPlayerFacade::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463411)

Комментарий исходника

```
Get the number of formats of the specified track.

@param TrackType The type of media tracks.
@param TrackIndex The index of the track.
@return Number of formats.
@see GetNumTracks, GetSelectedTrack, SelectTrack
```

<a id="sym-1463681"></a>

## FMediaPlayerFacade::GetPlayer

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 298 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FMediaPlayerFacade::GetPlayer() const
```

AST · строки 298–301

```
300 Возвращает Player
```

<a id="sym-1463682"></a>

## FMediaPlayerFacade::GetPlayerName

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 309 · prototype

```
FName FMediaPlayerFacade::GetPlayerName() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463412)

Комментарий исходника

```
Get the name of the current native media player.

@return Player name, or NAME_None if not available.
@see GetMediaName
```

<a id="sym-1463683"></a>

## FMediaPlayerFacade::GetRate

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 317 · prototype

```
float FMediaPlayerFacade::GetRate() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463413)

Комментарий исходника

```
Get the media's current playback rate.

@return The playback rate.
@see SetRate, SupportsRate
```

<a id="sym-1463684"></a>

## FMediaPlayerFacade::GetSelectedTrack

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 326 · prototype

```
int32 FMediaPlayerFacade::GetSelectedTrack(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463510)

Комментарий исходника

```
Get the index of the currently selected track of the given type.

@param TrackType The type of track to get.
@return The index of the selected track, or INDEX_NONE if no track is active.
@see GetNumTracks, SelectTrack
```

<a id="sym-1463685"></a>

## FMediaPlayerFacade::GetStats

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 334 · prototype

```
FString FMediaPlayerFacade::GetStats() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463414)

Комментарий исходника

```
Get playback statistics information.

@return Information string.
@see GetInfo
```

<a id="sym-1463686"></a>

## FMediaPlayerFacade::GetSupportedRates

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 343 · prototype

```
TRangeSet<float> FMediaPlayerFacade::GetSupportedRates(bool Unthinned=true) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463415)

Комментарий исходника

```
Get the supported playback rates.

@param Unthinned Whether the rates are for unthinned playback (default = true).
@return The ranges of supported rates.
@see SetRate, SupportsRate
```

<a id="sym-1463687"></a>

## FMediaPlayerFacade::GetPlaybackTimeRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 369 · prototype

```
TRange<FTimespan> FMediaPlayerFacade::GetPlaybackTimeRange(EMediaTimeRangeType InRangeToGet) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463494)

Комментарий исходника

```
Returns the current playback range of the media.
If playing back a range is not supported, the range returned will be equal
to [ 0, GetDuration() ).
The media may have an implicit default range provided by the container format
or other means without having called SetPlaybackTimeRange().
The media may have internal time values not starting at 0, which are
conveyed by the range.
Since the range may be only a portion of the media, the duration of the
returned range may be less than the media overall duration returned by
GetDuration().
For live video streams the range may change dynamically as new content
becomes available and old content falls off the timeline.

@param InRangeToGet The type of range to get.
                    `Absolute` returns the media's smallest and largest timeline values.
                      Unless continuously changing in a Live stream this is usually the
                      same as [ 0, GetDuration() ]. The base time does not have to be
                      zero though.
                    `Current` returns the currently set range, which is a subset of the
                      absolute range.
@return The playback range as queried for or an empty range if there is no open player.
@see SupportsPlaybackTimeRange, SetPlaybackTimeRange, GetDuration
```

<a id="sym-1463688"></a>

## FMediaPlayerFacade::GetTime

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 377 · prototype

```
FTimespan FMediaPlayerFacade::GetTime() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463418)

Комментарий исходника

```
Get the media's current playback time.

@return Playback time.
@see GetDuration, Seek
```

<a id="sym-1463689"></a>

## FMediaPlayerFacade::GetTimeStamp

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 384 · prototype

```
FMediaTimeStamp FMediaPlayerFacade::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463419)

Комментарий исходника

```
Get the media's current playback time stamp.

@return Playback time stamp.
```

<a id="sym-1463690"></a>

## FMediaPlayerFacade::GetDisplayTimeStamp

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 394 · prototype

```
FMediaTimeStamp FMediaPlayerFacade::GetDisplayTimeStamp() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463420)

Комментарий исходника

```
Get the media's current playback time stamp in a "display" version

@return Playback time stamp.

@note The timestamp returned here will reflect a user-logic oriented version.
      (e.g. during seeks this will return the seek target rather than the last valid frame still displayed)
```

<a id="sym-1463691"></a>

## FMediaPlayerFacade::GetVideoTimecode

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 407 · prototype

```
TOptional<FTimecode> FMediaPlayerFacade::GetVideoTimecode() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463421)

Комментарий исходника

```
Get the timecode from the video track, if one is available.
If available, the returned value will be the timecode of the sample most recently
sent into the video sink.

@return Most recently delivered video timecode from the video track.

@note Even if timecode is available, the value returned reflects the timecode
      that most recently delivered to the video sink. During a seek operation
      the timecode will be unset.
```

<a id="sym-1463692"></a>

## FMediaPlayerFacade::GetLastProcessedVideoSampleTimeRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 412 · prototype

```
TRange<FMediaTimeStamp> FMediaPlayerFacade::GetLastProcessedVideoSampleTimeRange() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463422)

Комментарий исходника

```
Returns the last video sample time range that has been enqueued in the video sink.
```

<a id="sym-1463693"></a>

## FMediaPlayerFacade::GetTrackDisplayName

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 422 · prototype

```
FText FMediaPlayerFacade::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463424)

Комментарий исходника

```
Get the human readable name of the specified track.

@param TrackType The type of track.
@param TrackIndex The index of the track.
@return Display name.
@see GetNumTracks, GetTrackLanguage
```

<a id="sym-1463694"></a>

## FMediaPlayerFacade::GetTrackFormat

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 432 · prototype

```
int32 FMediaPlayerFacade::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463425)

Комментарий исходника

```
Get the index of the active format of the specified track.

@param TrackType The type of track.
@param TrackIndex The index of the track.
@return The index of the selected format.
@see GetNumTrackFormats, GetSelectedTrack, SetTrackFormat
```

<a id="sym-1463695"></a>

## FMediaPlayerFacade::GetTrackLanguage

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 442 · prototype

```
FString FMediaPlayerFacade::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463426)

Комментарий исходника

```
Get the language tag of the specified track.

@param TrackType The type of track.
@param TrackIndex The index of the track.
@return Language tag, i.e. "en-US" for English, or "und" for undefined.
@see GetNumTracks, GetTrackDisplayName
```

<a id="sym-1463696"></a>

## FMediaPlayerFacade::GetTrackDuration

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 452 · prototype

```
TOptional<FTimespan> FMediaPlayerFacade::GetTrackDuration(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463427)

Комментарий исходника

```
Gets the duration of a specific track, if available.
Availability depends on the media format and player implementation.
If unset only the overall media duration can be used.

@return An optional time span representing the duration.
@see GetDuration
```

<a id="sym-1463697"></a>

## FMediaPlayerFacade::GetUrl

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 459 · function

```
const FString & FMediaPlayerFacade::GetUrl() const
```

Границы Ctags · строки 459–462

```
461 Возвращает CurrentUrl
```

<a id="sym-1463698"></a>

## FMediaPlayerFacade::GetVideoTrackAspectRatio

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 472 · prototype

```
float FMediaPlayerFacade::GetVideoTrackAspectRatio(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463428)

Комментарий исходника

```
Get the aspect ratio of the specified video track.

@param TrackIndex The index of the track.
@param FormatIndex Index of the track format.
@return Aspect ratio.
@see GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType
```

<a id="sym-1463699"></a>

## FMediaPlayerFacade::GetVideoTrackDimensions

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 482 · prototype

```
FIntPoint FMediaPlayerFacade::GetVideoTrackDimensions(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463429)

Комментарий исходника

```
Get the width and height of the specified video track.

@param TrackIndex The index of the track.
@param FormatIndex Index of the track format.
@return Video dimensions.
@see GetVideoTrackAspectRatio, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType
```

<a id="sym-1463700"></a>

## FMediaPlayerFacade::GetVideoTrackFrameRate

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 492 · prototype

```
float FMediaPlayerFacade::GetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463430)

Комментарий исходника

```
Get frame rate of the specified video track.

@param TrackIndex The index of the track.
@param FormatIndex Index of the track format.
@return Video frame rate.
@see GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRates, GetVideoTrackType
```

<a id="sym-1463701"></a>

## FMediaPlayerFacade::GetVideoTrackFrameRates

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 502 · prototype

```
TRange<float> FMediaPlayerFacade::GetVideoTrackFrameRates(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463431)

Комментарий исходника

```
Get the supported range of frame rates of the specified video track.

@param TrackIndex The index of the track.
@param FormatIndex Index of the track format.
@return Frame rate range (in frames per second).
@see GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackType
```

<a id="sym-1463702"></a>

## FMediaPlayerFacade::GetVideoTrackType

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 512 · prototype

```
FString FMediaPlayerFacade::GetVideoTrackType(int32 TrackIndex,int32 FormatIndex) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463432)

Комментарий исходника

```
Get the type of the specified video track format.

@param TrackIndex The index of the track.
@param FormatIndex Index of the track format.
@return Video format type string.
@see GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates
```

<a id="sym-1463703"></a>

## FMediaPlayerFacade::GetViewField

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 522 · prototype

```
bool FMediaPlayerFacade::GetViewField(float & OutHorizontal,float & OutVertical) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463433)

Комментарий исходника

```
Get the field of view.

@param OutHorizontal Will contain the horizontal field of view.
@param OutVertical Will contain the vertical field of view.
@return true on success, false if feature is not available or if field of view has never been set.
@see GetViewOrientation, SetViewField
```

<a id="sym-1463704"></a>

## FMediaPlayerFacade::GetViewOrientation

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 531 · prototype

```
bool FMediaPlayerFacade::GetViewOrientation(FQuat & OutOrientation) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463434)

Комментарий исходника

```
Get the view's orientation.

@param OutOrientation Will contain the view orientation.
@return true on success, false if feature is not available or if orientation has never been set.
@see GetViewField, SetViewOrientation
```

<a id="sym-1463705"></a>

## FMediaPlayerFacade::HasError

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 538 · prototype

```
bool FMediaPlayerFacade::HasError() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463435)

Комментарий исходника

```
Check whether the player is in an error state.

@see IsReady
```

<a id="sym-1463706"></a>

## FMediaPlayerFacade::IsBuffering

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 546 · prototype

```
bool FMediaPlayerFacade::IsBuffering() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463436)

Комментарий исходника

```
Whether the player is currently buffering data.

@return true if buffering, false otherwise.
@see GetState, IsConnecting, IsLooping
```

<a id="sym-1463707"></a>

## FMediaPlayerFacade::IsConnecting

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 554 · prototype

```
bool FMediaPlayerFacade::IsConnecting() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463437)

Комментарий исходника

```
Whether the player is currently connecting to a media source.

@return true if connecting, false otherwise.
@see GetState, IsBuffering, IsLooping
```

<a id="sym-1463708"></a>

## FMediaPlayerFacade::IsLooping

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 562 · prototype

```
bool FMediaPlayerFacade::IsLooping() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463438)

Комментарий исходника

```
Whether playback is looping.

@return true if looping, false otherwise.
@see GetState, IsBuffering, IsConnecting, SetLooping
```

<a id="sym-1463709"></a>

## FMediaPlayerFacade::IsPaused

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 570 · prototype

```
bool FMediaPlayerFacade::IsPaused() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463439)

Комментарий исходника

```
Whether playback is currently paused.

@return true if playback is paused, false otherwise.
@see CanPause, IsPlaying, IsReady, Pause
```

<a id="sym-1463710"></a>

## FMediaPlayerFacade::IsPlaying

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 578 · prototype

```
bool FMediaPlayerFacade::IsPlaying() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463440)

Комментарий исходника

```
Whether playback is in progress.

@return true if playback has started, false otherwise.
@see CanPlay, IsPaused, IsReady, Play
```

<a id="sym-1463711"></a>

## FMediaPlayerFacade::IsPreparing

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 586 · prototype

```
bool FMediaPlayerFacade::IsPreparing() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463441)

Комментарий исходника

```
Whether the media is currently opening or buffering.

@return true if playback is being prepared, false otherwise.
@see CanPlay, IsPaused, IsReady, Play
```

<a id="sym-1463712"></a>

## FMediaPlayerFacade::IsClosed

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 593 · prototype

```
bool FMediaPlayerFacade::IsClosed() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463442)

Комментарий исходника

```
Whether media is currently closed.

@return true if media is closed, false otherwise.
```

<a id="sym-1463713"></a>

## FMediaPlayerFacade::IsReady

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 604 · prototype

```
bool FMediaPlayerFacade::IsReady() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463443)

Комментарий исходника

```
Whether media is ready for playback.

A player is ready for playback if it has a media source opened that
finished preparing and is not in an error state.

@return true if media is ready, false otherwise.
@see HasError, IsPaused, IsPlaying, Stop
```

<a id="sym-1463714"></a>

## FMediaPlayerFacade::Open

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 614 · prototype

```
bool FMediaPlayerFacade::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions=nullptr)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463466)

Комментарий исходника

```
Open a media source from a URL with optional parameters.

@param Url The URL of the media to open (file name or web address).
@param Options Optional media parameters.
@param PlayerOptions Optional player parameters.
@return true if the media is being opened, false otherwise.
```

<a id="sym-1463715"></a>

## FMediaPlayerFacade::QueryCacheState

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 622 · prototype

```
void FMediaPlayerFacade::QueryCacheState(EMediaTrackType TrackType,EMediaCacheState State,TRangeSet<FTimespan> & OutTimeRanges) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463471)

Комментарий исходника

```
Query the time ranges of cached media samples for the specified caching state.

@param State The sample state we're interested in.
@param OutTimeRanges Will contain the set of matching sample time ranges.
```

<a id="sym-1463716"></a>

## FMediaPlayerFacade::Seek

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 631 · prototype

```
bool FMediaPlayerFacade::Seek(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463472)

Комментарий исходника

```
Seeks to the specified playback time.

@param Time The playback time to set.
@return true on success, false otherwise.
@see GetTime, Rewind
```

<a id="sym-1463717"></a>

## FMediaPlayerFacade::IsSeeking

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 637 · prototype

```
bool FMediaPlayerFacade::IsSeeking() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463473)

Комментарий исходника

```
A seek has been requested, waiting to receive samples.
@see Seek
```

<a id="sym-1463718"></a>

## FMediaPlayerFacade::GetSeekTarget

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 643 · prototype

```
FMediaTimeStamp FMediaPlayerFacade::GetSeekTarget() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463474)

Комментарий исходника

```
If valid, returns the current seek request.
@see Seek, IsSeeking
```

<a id="sym-1463719"></a>

## FMediaPlayerFacade::SetNextSeek

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 649 · prototype

```
void FMediaPlayerFacade::SetNextSeek(const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463475)

Комментарий исходника

```
Set seek to be done after current seek is completed.
@remark This value is reset if Seek is called directly.
```

<a id="sym-1463720"></a>

## FMediaPlayerFacade::SelectTrack

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 663 · prototype

```
bool FMediaPlayerFacade::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463509)

Комментарий исходника

```
Select the active track of the given type.

The selected track will use its currently active format. Active formats will
be remembered on a per track basis. The first available format is active by
default. To switch the track format, use SetTrackFormat instead.

@param TrackType The type of track to select.
@param TrackIndex The index of the track to select, or INDEX_NONE to deselect.
@return true if the track was selected, false otherwise.
@see GetNumTracks, GetSelectedTrack, SetTrackFormat
```

<a id="sym-1463721"></a>

## FMediaPlayerFacade::SetBlockOnTime

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 675 · prototype

```
void FMediaPlayerFacade::SetBlockOnTime(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463476)

Комментарий исходника

```
Set the time on which to block.

If set, this player will block in TickFetch until the video sample
for the specified time are actually available.

@param Time The time to block on, or FTimespan::MinValue to disable.
@see TickFetch
@note Deprecated: Use SetBlockOnTimeRange instead
```

<a id="sym-1463722"></a>

## FMediaPlayerFacade::SetBlockOnTimeRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 685 · prototype

```
void FMediaPlayerFacade::SetBlockOnTimeRange(const TRange<FTimespan> & TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463477)

Комментарий исходника

```
Set the time range on which to block.

If set, this player will block in TickFetch until the video sample
for the specified time are actually available.

@param TimeRange The time range to block on, use empty range to disable
```

<a id="sym-1463723"></a>

## FMediaPlayerFacade::SetCacheWindow

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 693 · prototype

```
void FMediaPlayerFacade::SetCacheWindow(FTimespan Ahead,FTimespan Behind)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463483)

Комментарий исходника

```
Set sample caching options.

@param Ahead Duration of samples to cache ahead of the play head.
@param Behind Duration of samples to cache behind the play head.
```

<a id="sym-1463724"></a>

## FMediaPlayerFacade::SetGuid

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 701 · prototype

```
void FMediaPlayerFacade::SetGuid(FGuid & Guid)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463484)

Комментарий исходника

```
Set the player's globally unique identifier.

@param Guid The GUID to set.
@see GetGuid
```

<a id="sym-1463725"></a>

## FMediaPlayerFacade::SetLooping

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 710 · prototype

```
bool FMediaPlayerFacade::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463485)

Комментарий исходника

```
Enables or disables playback looping.

@param Looping Whether playback should be looped.
@return true on success, false otherwise.
@see IsLooping
```

<a id="sym-1463726"></a>

## FMediaPlayerFacade::SetMediaOptions

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 715 · prototype

```
void FMediaPlayerFacade::SetMediaOptions(const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463486)

Комментарий исходника

```
Changes media ooptions on the player.
```

<a id="sym-1463727"></a>

## FMediaPlayerFacade::SetRate

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 724 · prototype

```
bool FMediaPlayerFacade::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463487)

Комментарий исходника

```
Changes the media's playback rate.

@param Rate The playback rate to set.
@return true on success, false otherwise.
@see GetRate, SupportsRate
```

<a id="sym-1463728"></a>

## FMediaPlayerFacade::SetPlaybackTimeRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 739 · prototype

```
bool FMediaPlayerFacade::SetPlaybackTimeRange(const TRange<FTimespan> & InTimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463495)

Комментарий исходника

```
Sets a new media playback range.
Has an effect only if SupportsPlaybackTimeRange() returns true and the media supports it.
A live stream cannot be constrained to a range.
The range will be clamped if necessary to be within the media's absolute time range.
Changing the time range may trigger an implicit Seek() depending on where the current
playback position is located with regard to the new range.
Unless prevented by the media a playback range can be cleared by passing an empty range.

@param InTimeRange The new playback range to set.
@return true if successful, false otherwise.
@see SupportsPlaybackTimeRange, GetPlaybackTimeRange
```

<a id="sym-1463729"></a>

## FMediaPlayerFacade::SetNativeVolume

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 748 · prototype

```
bool FMediaPlayerFacade::SetNativeVolume(float Volume)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463488)

Комментарий исходника

```
Changes the media's native volume.

@param Rate The volume to set.
@return true on success, false otherwise.
@see NativeAudioOut
```

<a id="sym-1463730"></a>

## FMediaPlayerFacade::SetTrackFormat

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 763 · prototype

```
bool FMediaPlayerFacade::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463489)

Комментарий исходника

```
Set the format on the specified track.

Selecting the format will not switch to the specified track. To switch
tracks, use SelectTrack instead. If the track is already selected, the
format change will be applied immediately.

@param TrackType The type of track to update.
@param TrackIndex The index of the track to update.
@param FormatIndex The index of the format to select (must be valid).
@return true if the track was selected, false otherwise.
@see GetNumTrackFormats, GetNumTracks, GetTrackFormat, SelectTrack
```

<a id="sym-1463731"></a>

## FMediaPlayerFacade::SetVideoTrackFrameRate

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 774 · prototype

```
bool FMediaPlayerFacade::SetVideoTrackFrameRate(int32 TrackIndex,int32 FormatIndex,float FrameRate)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463490)

Комментарий исходника

```
Set the frame rate of the specified video track.

@param TrackIndex The index of the track, or INDEX_NONE for the selected one.
@param FormatIndex Index of the track format, or INDEX_NONE for the selected one.
@param FrameRate The frame rate to set (must be in range of format's supported frame rates).
@return true on success, false otherwise.
@see GetVideoTrackAspectRatio, GetVideoTrackDimensions, GetVideoTrackFrameRate, GetVideoTrackFrameRates, GetVideoTrackType
```

<a id="sym-1463732"></a>

## FMediaPlayerFacade::SetViewField

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 785 · prototype

```
bool FMediaPlayerFacade::SetViewField(float Horizontal,float Vertical,bool Absolute)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463491)

Комментарий исходника

```
Set the field of view.

@param Horizontal Horizontal field of view (in Euler degrees).
@param Vertical Vertical field of view (in Euler degrees).
@param Whether the field of view change should be absolute (true) or relative (false).
@return true on success, false otherwise.
@see GetViewField, SetViewOrientation
```

<a id="sym-1463733"></a>

## FMediaPlayerFacade::SetViewOrientation

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 795 · prototype

```
bool FMediaPlayerFacade::SetViewOrientation(const FQuat & Orientation,bool Absolute)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463492)

Комментарий исходника

```
Set the view's orientation.

@param Orientation Quaternion representing the orientation.
@param Whether the orientation change should be absolute (true) or relative (false).
@return true on success, false otherwise.
@see GetViewOrientation, SetViewField
```

<a id="sym-1463734"></a>

## FMediaPlayerFacade::SupportsRate

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 804 · prototype

```
bool FMediaPlayerFacade::SupportsRate(float Rate,bool Unthinned) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463493)

Комментарий исходника

```
Whether the specified playback rate is supported.

@param Rate The playback rate to check.
@param Unthinned Whether no frames should be dropped at the given rate.
@see CanScrub, CanSeek
```

<a id="sym-1463735"></a>

## FMediaPlayerFacade::SetLastAudioRenderedSampleTime

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 812 · prototype

```
void FMediaPlayerFacade::SetLastAudioRenderedSampleTime(FTimespan SampleTime)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463496)

Комментарий исходника

```
Record last audio sample played to track audio sync (for automated tests)

@param SampleTime Time of media sample currently being played
@return true if playback is being prepared, false otherwise.
```

<a id="sym-1463736"></a>

## FMediaPlayerFacade::GetLastAudioRenderedSampleTime

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 819 · prototype

```
FTimespan FMediaPlayerFacade::GetLastAudioRenderedSampleTime() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463497)

Комментарий исходника

```
Get time of last audio sample played

@return Time of last audio sample played.
```

<a id="sym-1463737"></a>

## FMediaPlayerFacade::SetAreEventsSafeForAnyThread

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 826 · prototype

```
void FMediaPlayerFacade::SetAreEventsSafeForAnyThread(bool bInAreEventsSafeForAnyThread)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463498)

Комментарий исходника

```
Sets whether the player can broadcast events when running on a thread other than the game thread.

@param bInAreEventsSafeForAnyThread If true then allow broadcast when not on the game thread.
```

<a id="sym-1463738"></a>

## FMediaPlayerFacade::DECLARE_EVENT_OneParam

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 831 · function

```
FMediaPlayerFacade::DECLARE_EVENT_OneParam(FMediaPlayerFacade,FOnMediaEvent,EMediaEvent)
```

Границы Ctags · строки 831–835

```
834 Возвращает MediaEvent
```

<a id="sym-1463739"></a>

## FMediaPlayerFacade::TickFetch

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 841 · prototype

```
void FMediaPlayerFacade::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463514)

<a id="sym-1463740"></a>

## FMediaPlayerFacade::TickInput

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 842 · prototype

```
void FMediaPlayerFacade::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463513)

<a id="sym-1463741"></a>

## FMediaPlayerFacade::TickOutput

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 843 · prototype

```
void FMediaPlayerFacade::TickOutput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463515)

<a id="sym-1463742"></a>

## FMediaPlayerFacade::TickTickable

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 849 · prototype

```
void FMediaPlayerFacade::TickTickable()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463516)

<a id="sym-1463743"></a>

## FMediaPlayerFacade::BlockOnFetch

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 858 · prototype

```
bool FMediaPlayerFacade::BlockOnFetch() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463499)

Комментарий исходника

```
Whether sample fetching should block.

@return true if sample fetching should block, false otherwise.
```

<a id="sym-1463744"></a>

## FMediaPlayerFacade::Flush

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 861 · prototype

```
void FMediaPlayerFacade::Flush(bool bExcludePlayer=false,bool bOnSeek=false)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463500)

Комментарий исходника

```
Flush all media sample sinks & player plugin.
```

<a id="sym-1463745"></a>

## FMediaPlayerFacade::GetTimeStampInternal

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 864 · prototype

```
FMediaTimeStamp FMediaPlayerFacade::GetTimeStampInternal(bool bForDisplay) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463423)

Комментарий исходника

```
Internal function to retrieve the current timestamp
```

<a id="sym-1463746"></a>

## FMediaPlayerFacade::GetAudioTrackFormat

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 875 · prototype

```
bool FMediaPlayerFacade::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463502)

Комментарий исходника

```
Get details about the specified audio track format.

@param TrackIndex The index of the audio track.
@param FormatIndex The index of the track's format.
@param OutFormat Will contain the format details.
@return true on success, false otherwise.
@see GetVideoTrackFormat
```

<a id="sym-1463747"></a>

## FMediaPlayerFacade::GetPlayerFactoryForUrl

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 884 · prototype

```
IMediaPlayerFactory * FMediaPlayerFacade::GetPlayerFactoryForUrl(const FString & Url,const IMediaOptions * Options) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463503)

Комментарий исходника

```
Get a player that can play the specified media URL.

@param Url The URL to play.
@param Options The media options for the URL.
@return The player if found, or nullptr otherwise.
```

<a id="sym-1463748"></a>

## FMediaPlayerFacade::GetVideoTrackFormat

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 895 · prototype

```
bool FMediaPlayerFacade::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463505)

Комментарий исходника

```
Get details about the specified audio track format.

@param TrackIndex The index of the audio track.
@param FormatIndex The index of the track's format.
@param OutFormat Will contain the format details.
@return true on success, false otherwise.
@see GetVideoTrackFormat
```

<a id="sym-1463749"></a>

## FMediaPlayerFacade::ProcessEvent

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 903 · prototype

```
void FMediaPlayerFacade::ProcessEvent(EMediaEvent Event,bool bIsBroadcastAllowed)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463506)

Комментарий исходника

```
Process the given media event.

@param Event The event to process.
@param bIsBroadcastAllowed If true then we can broadcast events, if false then they will sent when possible.
```

<a id="sym-1463750"></a>

## FMediaPlayerFacade::ResetTracks

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 913 · prototype

```
void FMediaPlayerFacade::ResetTracks()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463507)

Комментарий исходника

```
Reset all tracks.
```

<a id="sym-1463751"></a>

## FMediaPlayerFacade::UpdateTrackSelectionWithPlayer

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 916 · prototype

```
void FMediaPlayerFacade::UpdateTrackSelectionWithPlayer()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463511)

Комментарий исходника

```
Setup track selection with player.
```

<a id="sym-1463752"></a>

## FMediaPlayerFacade::SelectDefaultTracks

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 919 · prototype

```
void FMediaPlayerFacade::SelectDefaultTracks()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463508)

Комментарий исходника

```
Select the default media tracks.
```

<a id="sym-1463753"></a>

## FMediaPlayerFacade::HaveAudioPlayback

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 922 · prototype

```
bool FMediaPlayerFacade::HaveAudioPlayback() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463417)

<a id="sym-1463754"></a>

## FMediaPlayerFacade::HaveVideoPlayback

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 923 · prototype

```
bool FMediaPlayerFacade::HaveVideoPlayback() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463416)

<a id="sym-1463755"></a>

## FMediaPlayerFacade::GetUnpausedRate

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 924 · prototype

```
float FMediaPlayerFacade::GetUnpausedRate() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463512)

<a id="sym-1463756"></a>

## FMediaPlayerFacade::ReceiveMediaEvent

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 931 · prototype

```
void FMediaPlayerFacade::ReceiveMediaEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463537)

<a id="sym-1463757"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerOpen

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 937 · prototype

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerOpen(IMediaPlayerLifecycleManagerDelegate::IControlRef & NewLifecycleManagerDelegateControl,const FString & InUrl,const IMediaOptions * Options,const FMediaPlayerOptions * InPlayerOptions,IMediaPlayerFactory * PlayerFactory,bool bWillCreatePlayer,uint32 WillUseNewResources,uint64 NewPlayerInstanceID)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463459)

Комментарий исходника

```
Internal
```

<a id="sym-1463758"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerCreated

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 938 · prototype

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerCreated()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463460)

<a id="sym-1463759"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerCreateFailed

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 939 · prototype

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerCreateFailed()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463461)

<a id="sym-1463760"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerClosed

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 940 · prototype

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerClosed()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463462)

<a id="sym-1463761"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerDestroyed

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 941 · prototype

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerDestroyed()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463463)

<a id="sym-1463762"></a>

## FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerResourcesReleased

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 942 · prototype

```
bool FMediaPlayerFacade::NotifyLifetimeManagerDelegate_PlayerResourcesReleased(uint32 ResourceFlags)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463464)

<a id="sym-1463763"></a>

## FMediaPlayerFacade::ProcessAudioSamples

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 944 · prototype

```
void FMediaPlayerFacade::ProcessAudioSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463526)

<a id="sym-1463764"></a>

## FMediaPlayerFacade::ProcessVideoSamples

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 945 · prototype

```
bool FMediaPlayerFacade::ProcessVideoSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463528)

<a id="sym-1463765"></a>

## FMediaPlayerFacade::ProcessCaptionSamples

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 946 · prototype

```
void FMediaPlayerFacade::ProcessCaptionSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463529)

<a id="sym-1463766"></a>

## FMediaPlayerFacade::ProcessSubtitleSamples

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 947 · prototype

```
void FMediaPlayerFacade::ProcessSubtitleSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463530)

<a id="sym-1463767"></a>

## FMediaPlayerFacade::ProcessMetadataSamples

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 948 · prototype

```
void FMediaPlayerFacade::ProcessMetadataSamples(IMediaSamples & Samples,const TRange<FMediaTimeStamp> & TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463531)

<a id="sym-1463768"></a>

## FMediaPlayerFacade::ProcessAudioSamplesV1

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 950 · prototype

```
void FMediaPlayerFacade::ProcessAudioSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463532)

<a id="sym-1463769"></a>

## FMediaPlayerFacade::ProcessVideoSamplesV1

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 951 · prototype

```
void FMediaPlayerFacade::ProcessVideoSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463533)

<a id="sym-1463770"></a>

## FMediaPlayerFacade::ProcessSubtitleSamplesV1

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 952 · prototype

```
void FMediaPlayerFacade::ProcessSubtitleSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463535)

<a id="sym-1463771"></a>

## FMediaPlayerFacade::ProcessCaptionSamplesV1

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 953 · prototype

```
void FMediaPlayerFacade::ProcessCaptionSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463534)

<a id="sym-1463772"></a>

## FMediaPlayerFacade::ProcessMetadataSamplesV1

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 954 · prototype

```
void FMediaPlayerFacade::ProcessMetadataSamplesV1(IMediaSamples & Samples,TRange<FTimespan> TimeRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463536)

<a id="sym-1463773"></a>

## FMediaPlayerFacade::IsVideoSampleStillGood

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 956 · prototype

```
bool FMediaPlayerFacade::IsVideoSampleStillGood(const TRange<FMediaTimeStamp> & LastSampleTimeRange,const TRange<FMediaTimeStamp> & TimeRange,bool bReverse) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463527)

<a id="sym-1463774"></a>

## FMediaPlayerFacade::MonitorAudioEnablement

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 957 · prototype

```
void FMediaPlayerFacade::MonitorAudioEnablement()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463520)

<a id="sym-1463775"></a>

## FMediaPlayerFacade::UpdateSeekStatus

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 958 · prototype

```
void FMediaPlayerFacade::UpdateSeekStatus(const FMediaTimeStamp * pCheckTimeStamp=nullptr)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463518)

<a id="sym-1463776"></a>

## FMediaPlayerFacade::ExecuteNextSeek

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 959 · prototype

```
void FMediaPlayerFacade::ExecuteNextSeek()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463519)

<a id="sym-1463777"></a>

## FMediaPlayerFacade::PrepareSampleQueueForSequenceIndex

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 960 · prototype

```
void FMediaPlayerFacade::PrepareSampleQueueForSequenceIndex()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463517)

<a id="sym-1463778"></a>

## FMediaPlayerFacade::PreSampleProcessingTimeHandling

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 961 · prototype

```
void FMediaPlayerFacade::PreSampleProcessingTimeHandling()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463521)

<a id="sym-1463779"></a>

## FMediaPlayerFacade::GetCurrentPlaybackTimeRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 962 · prototype

```
bool FMediaPlayerFacade::GetCurrentPlaybackTimeRange(TRange<FMediaTimeStamp> & TimeRange,float Rate,FTimespan DeltaTime,bool bPurgeSampleRelated) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463524)

<a id="sym-1463780"></a>

## FMediaPlayerFacade::PostSampleProcessingTimeHandling

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 963 · prototype

```
void FMediaPlayerFacade::PostSampleProcessingTimeHandling(FTimespan DeltaTime)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463522)

<a id="sym-1463781"></a>

## FMediaPlayerFacade::DestroyPlayer

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 965 · prototype

```
void FMediaPlayerFacade::DestroyPlayer()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463465)

<a id="sym-1463782"></a>

## FMediaPlayerFacade::ContinueOpen

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 967 · prototype

```
bool FMediaPlayerFacade::ContinueOpen(IMediaPlayerLifecycleManagerDelegate::IControlRef NewLifecycleManagerDelegateControl,const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions,IMediaPlayerFactory * PlayerFactory,TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> ReusedPlayer,bool bCreateNewPlayer,uint64 NewPlayerInstanceID)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463467)

<a id="sym-1463783"></a>

## FMediaPlayerFacade::SendSinkEvent

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 969 · prototype

```
void FMediaPlayerFacade::SendSinkEvent(EMediaSampleSinkEvent Event,const FMediaSampleSinkEventData & Data)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463501)

<a id="sym-1463784"></a>

## FMediaPlayerFacade::GetAdjustedBlockOnRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 988 · prototype

```
TRange<FMediaTimeStamp> FMediaPlayerFacade::GetAdjustedBlockOnRange() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463525)

<a id="sym-1463785"></a>

## FMediaPlayerFacade::GetActivePlaybackRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 990 · prototype

```
TRange<FTimespan> FMediaPlayerFacade::GetActivePlaybackRange() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463523)

<a id="sym-1463786"></a>

## FMediaPlayerFacade::ReInit

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 991 · prototype

```
void FMediaPlayerFacade::ReInit()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463538)

<a id="sym-1463787"></a>

## FMediaPlayerFacade::FBlockOnRange::FBlockOnRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 996 · function

```
FMediaPlayerFacade::FBlockOnRange::FBlockOnRange(FMediaPlayerFacade * InFacade)
```

AST · строки 996–996

```
996 Инициализирует — : Facade(InFacade)
996 Вызывает Reset()
```

<a id="sym-1463788"></a>

## FMediaPlayerFacade::FBlockOnRange::SetRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 998 · prototype

```
void FMediaPlayerFacade::FBlockOnRange::SetRange(const TRange<FTimespan> & NewRange)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463480)

<a id="sym-1463789"></a>

## FMediaPlayerFacade::FBlockOnRange::GetRange

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 1000 · prototype

```
const TRange<FMediaTimeStamp> & FMediaPlayerFacade::FBlockOnRange::GetRange() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463482)

<a id="sym-1463790"></a>

## FMediaPlayerFacade::FBlockOnRange::IsSet

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 1001 · prototype

```
bool FMediaPlayerFacade::FBlockOnRange::IsSet() const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463481)

<a id="sym-1463791"></a>

## FMediaPlayerFacade::FBlockOnRange::OnFlush

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 1003 · prototype

```
void FMediaPlayerFacade::FBlockOnRange::OnFlush()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463478)

<a id="sym-1463792"></a>

## FMediaPlayerFacade::FBlockOnRange::OnSeek

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 1004 · prototype

```
void FMediaPlayerFacade::FBlockOnRange::OnSeek(int32 PrimaryIndex)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463479)

<a id="sym-1463793"></a>

## FMediaPlayerFacade::FBlockOnRange::Reset

Source/Runtime/MediaUtils/Public/MediaPlayerFacade.h, строка 1006 · function

```
void FMediaPlayerFacade::FBlockOnRange::Reset()
```

AST · строки 1006–1014

```
1008 Записывает в BlockOnRange значение TRange<FMediaTimeStamp>::Empty()
1009 Записывает в CurrentTimeRange значение TRange<FTimespan>::Empty()
1010 Записывает в LastProcessedTimeRange значение TRange<FTimespan>::Empty()
1011 Записывает в RangeIsDirty значение false
1012 Записывает в OnBlockSequenceIndex значение 0
1013 Записывает в OnBlockLoopIndexOffset значение 0
```

<a id="sym-1463794"></a>

## FMediaPlayerTrackOptions::FMediaPlayerTrackOptions

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 49 · function

```
FMediaPlayerTrackOptions::FMediaPlayerTrackOptions()
```

AST · строки 49–58

```
49 Инициализирует — : Audio(0), Caption(-1), Metadata(-1), Script(-1), Subtitle(-1), Text(-1), Video(0)
57 Пустое тело функции.
```

<a id="sym-1463795"></a>

## FMediaPlayerTrackOptions::operator !=

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 61 · function

```
bool FMediaPlayerTrackOptions::operator !=(const FMediaPlayerTrackOptions & Other) const
```

AST · строки 61–70

```
63 Возвращает (Audio != Other.Audio || Caption != Other.Caption || Metadata != Other.Metadata || Script != Other.Script || Subtitle != Other.Subtitle || Text != Other.Text || Video != Other.Video)
```

<a id="sym-1463796"></a>

## FMediaPlayerInitialTrackLanguageSelection::FMediaPlayerInitialTrackLanguageSelection

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 100 · function

```
FMediaPlayerInitialTrackLanguageSelection::FMediaPlayerInitialTrackLanguageSelection()
```

AST · строки 100–101

```
101 Пустое тело функции.
```

<a id="sym-1463797"></a>

## FMediaPlayerInitialTrackLanguageSelection::operator !=

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 103 · function

```
bool FMediaPlayerInitialTrackLanguageSelection::operator !=(const FMediaPlayerInitialTrackLanguageSelection & Other) const
```

AST · строки 103–104

```
104 Возвращает Video != Other.Video || Audio != Other.Audio || Subtitle != Other.Subtitle || Caption != Other.Caption
```

<a id="sym-1463798"></a>

## FMediaPlayerOptions::FMediaPlayerOptions

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 128 · function

```
FMediaPlayerOptions::FMediaPlayerOptions()
```

AST · строки 128–135

```
128 Инициализирует — : TrackSelection(EMediaPlayerOptionTrackSelectMode::UseTrackOptionIndices), SeekTime(0), SeekTimeType(EMediaPlayerOptionSeekTimeType::RelativeToStartTime), PlayOnOpen(EMediaPlayerOptionBooleanOverride::UseMediaPlayerSetting), Loop(EMediaPlayerOptionBooleanOverride::UseMediaPlayerSetting)
134 Пустое тело функции.
```

<a id="sym-1463799"></a>

## FMediaPlayerOptions::SetAllAsOptional

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 137 · function

```
void FMediaPlayerOptions::SetAllAsOptional()
```

AST · строки 137–144

```
139 Записывает в SeekTime значение FTimespan::MinValue()
140 Записывает в TrackSelection значение EMediaPlayerOptionTrackSelectMode::UseMediaPlayerDefaults
141 Записывает в SeekTimeType значение EMediaPlayerOptionSeekTimeType::Ignored
142 Записывает в PlayOnOpen значение EMediaPlayerOptionBooleanOverride::UseMediaPlayerSetting
143 Записывает в Loop значение EMediaPlayerOptionBooleanOverride::UseMediaPlayerSetting
```

<a id="sym-1463800"></a>

## FMediaPlayerOptions::operator !=

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 147 · function

```
bool FMediaPlayerOptions::operator !=(const FMediaPlayerOptions & Other) const
```

AST · строки 147–156

```
149 Возвращает (Tracks != Other.Tracks || TracksByLanguage != Other.TracksByLanguage || TrackSelection != Other.TrackSelection || SeekTime != Other.SeekTime || SeekTimeType != Other.SeekTimeType || PlayOnOpen != Other.PlayOnOpen || Loop != Other.Loop)
```

<a id="sym-1463801"></a>

## MediaPlayerOptionValues::Environment

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 193 · function

```
const FName & MediaPlayerOptionValues::Environment()
```

Границы Ctags · строки 193–194

```
194 Объявляет — static FName OptName("Environment");
194 Возвращает OptName
```

<a id="sym-1463802"></a>

## MediaPlayerOptionValues::Environment_Sequencer

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 195 · function

```
const FName & MediaPlayerOptionValues::Environment_Sequencer()
```

Границы Ctags · строки 195–196

```
196 Объявляет — static FName OptName("Sequencer");
196 Возвращает OptName
```

<a id="sym-1463803"></a>

## MediaPlayerOptionValues::Environment_Preview

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 197 · function

```
const FName & MediaPlayerOptionValues::Environment_Preview()
```

Границы Ctags · строки 197–198

```
198 Объявляет — static FName OptName("Preview");
198 Возвращает OptName
```

<a id="sym-1463804"></a>

## MediaPlayerOptionValues::ImgMediaSmartCacheEnabled

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 200 · function

```
const FName & MediaPlayerOptionValues::ImgMediaSmartCacheEnabled()
```

Границы Ctags · строки 200–201

```
201 Объявляет — static FName OptName("ImgMediaSmartCacheEnabled");
201 Возвращает OptName
```

<a id="sym-1463805"></a>

## MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 202 · function

```
const FName & MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead()
```

Границы Ctags · строки 202–203

```
203 Объявляет — static FName OptName("ImgMediaSmartCacheTimeToLookAhead");
203 Возвращает OptName
```

<a id="sym-1463806"></a>

## MediaPlayerOptionValues::ViewMediaTexture

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 209 · function

```
const FName & MediaPlayerOptionValues::ViewMediaTexture()
```

Границы Ctags · строки 209–210

```
210 Объявляет — static FName OptName("ViewMediaTexture");
210 Возвращает OptName
```

<a id="sym-1463807"></a>

## MediaPlayerOptionValues::ParseTimecodeInfo

Source/Runtime/MediaUtils/Public/MediaPlayerOptions.h, строка 215 · function

```
const FName & MediaPlayerOptionValues::ParseTimecodeInfo()
```

Границы Ctags · строки 215–216

```
216 Объявляет — static FName OptName("ParseTimecodeInfo");
216 Возвращает OptName
```

<a id="sym-1463808"></a>

## FMediaRecorder::FMediaRecorder

Source/Runtime/MediaUtils/Public/MediaRecorder.h, строка 28 · prototype

```
FMediaRecorder::FMediaRecorder()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463547)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1463809"></a>

## FMediaRecorder::FMediaRecorderData::FMediaRecorderData

Source/Runtime/MediaUtils/Public/MediaRecorder.h, строка 57 · function

```
FMediaRecorder::FMediaRecorderData::FMediaRecorderData(const TSharedRef<FMediaPlayerFacade,ESPMode::ThreadSafe> & InPlayerFacade,const FString & InBaseFilename)
```

AST · строки 57–65

```
58 Инициализирует — : PlayerFacade(InPlayerFacade) , BaseFilename(InBaseFilename) , NumerationStyle(EMediaRecorderNumerationStyle::AppendSampleTime) , TargetImageFormat(EImageFormat::EXR) , bResetAlpha(false) , CompressionQuality(0)
64 Пустое тело функции.
```

<a id="sym-1463810"></a>

## FMediaRecorder::StartRecording

Source/Runtime/MediaUtils/Public/MediaRecorder.h, строка 73 · prototype

```
void FMediaRecorder::StartRecording(const FMediaRecorderData & InRecoderData)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463548)

Комментарий исходника

```
Start recording samples from a given media player.
```

<a id="sym-1463811"></a>

## FMediaRecorder::StopRecording

Source/Runtime/MediaUtils/Public/MediaRecorder.h, строка 78 · prototype

```
void FMediaRecorder::StopRecording()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463549)

Комментарий исходника

```
Stop recording media samples.
```

<a id="sym-1463812"></a>

## FMediaRecorder::IsRecording

Source/Runtime/MediaUtils/Public/MediaRecorder.h, строка 83 · function

```
bool FMediaRecorder::IsRecording() const
```

AST · строки 83–83

```
83 Возвращает bRecording
```

<a id="sym-1463813"></a>

## FMediaRecorder::WaitPendingTasks

Source/Runtime/MediaUtils/Public/MediaRecorder.h, строка 88 · prototype

```
bool FMediaRecorder::WaitPendingTasks(const FTimespan & InDuration)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463550)

Комментарий исходника

```
Blocking call that will wait for all frames to be recorded before returning.
```

<a id="sym-1463814"></a>

## FMediaRecorder::TickRecording

Source/Runtime/MediaUtils/Public/MediaRecorder.h, строка 97 · prototype

```
void FMediaRecorder::TickRecording()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463551)

Комментарий исходника

```
Tick the recorder.

@param Timecode The current timecode.
```

<a id="sym-1463815"></a>

## FMediaSampleCache::TSampleKeyFuncs::GetSetKey

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 37 · function

```
FTimespan FMediaSampleCache::TSampleKeyFuncs::GetSetKey(const TSharedPtr<SampleType,ESPMode::ThreadSafe> & Element)
```

AST · строки 37–40

```
39 Возвращает Element->GetTime().Time
```

<a id="sym-1463816"></a>

## FMediaSampleCache::TSampleKeyFuncs::Matches

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 42 · function

```
bool FMediaSampleCache::TSampleKeyFuncs::Matches(FTimespan A,FTimespan B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 42–45

```
44 Возвращает A == B
```

<a id="sym-1463817"></a>

## FMediaSampleCache::TSampleKeyFuncs::GetKeyHash

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 47 · function

```
uint32 FMediaSampleCache::TSampleKeyFuncs::GetKeyHash(FTimespan Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetTypeHash(Key)
```

<a id="sym-1463818"></a>

## FMediaSampleCache::FMediaSampleCache

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 60 · prototype

```
FMediaSampleCache::FMediaSampleCache()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463552)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1463819"></a>

## FMediaSampleCache::Empty

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 69 · prototype

```
void FMediaSampleCache::Empty()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463553)

Комментарий исходника

```
Empty the cache.

@see Update
```

<a id="sym-1463820"></a>

## FMediaSampleCache::GetAudioSample

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 80 · prototype

```
TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> FMediaSampleCache::GetAudioSample(FTimespan Time)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463554)

Комментарий исходника

```
Get the audio sample for the specified play time.

This method returns the sample that contains the specified time code.

@param Time The time to get the sample for (in the player's clock).
@return The sample, or nullptr if no sample available.
@see GetAudioSamples, GetCachedVideoSampleRanges, GetOverlaySamples
```

<a id="sym-1463821"></a>

## FMediaSampleCache::GetCachedAudioSampleRanges

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 88 · prototype

```
void FMediaSampleCache::GetCachedAudioSampleRanges(TRangeSet<FTimespan> & OutTimeRanges) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463555)

Комментарий исходника

```
Get the time ranges of audio samples currently in the cache.

@param OutTimeRanges Will contain the set of cached sample time ranges.
@see GetAudioSample, GetCachedVideoSampleRanges
```

<a id="sym-1463822"></a>

## FMediaSampleCache::GetCachedVideoSampleRanges

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 96 · prototype

```
void FMediaSampleCache::GetCachedVideoSampleRanges(TRangeSet<FTimespan> & OutTimeRanges) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463556)

Комментарий исходника

```
Get the time ranges of video samples currently in the cache.

@param OutTimeRanges Will contain the set of cached sample time ranges.
@see GetCachedAudioSampleRanges, GetVideoSample
```

<a id="sym-1463823"></a>

## FMediaSampleCache::GetOverlaySamples

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 105 · prototype

```
void FMediaSampleCache::GetOverlaySamples(FTimespan Time,TArray<TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe>> & OutSamples)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463557)

Комментарий исходника

```
Get the text overlay samples for the specified time.

@param Time The time to get the sample for (in the player's clock).
@param OutSamples Will contain the overlay samples.
@see GetAudioSample, GetVideoSample
```

<a id="sym-1463824"></a>

## FMediaSampleCache::GetVideoSample

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 119 · prototype

```
TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> FMediaSampleCache::GetVideoSample(FTimespan Time,bool Forward)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463558)

Комментарий исходника

```
Get the video sample for the specified play time.

This method will return the closest match for the given time code. If the current play
rate is positive, the closest sample with an equal or older time is returned. If the
current rate is negative, the closest sample with an equal or newer time is returned.

@param Time The time to get the sample for (in the player's clock).
@param Forward Whether the play direction is forward (true) or backward (false).
@return The sample, or nullptr if no sample available.
@see GetAudioSample, GetCachedVideoSampleRanges, GetOverlaySamples
```

<a id="sym-1463825"></a>

## FMediaSampleCache::SetCacheWindow

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 127 · function

```
void FMediaSampleCache::SetCacheWindow(FTimespan Ahead,FTimespan Behind)
```

AST · строки 127–131

```
129 Записывает в CacheAhead значение Ahead
130 Записывает в CacheBehind значение Behind
```

<a id="sym-1463826"></a>

## FMediaSampleCache::Tick

Source/Runtime/MediaUtils/Public/MediaSampleCache.h, строка 144 · prototype

```
void FMediaSampleCache::Tick(FTimespan DeltaTime,float Rate,FTimespan Time)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463559)

Комментарий исходника

```
Tick the cache.

This method fetches any unconsumed media samples from the player
and removes expired samples from the cache.

@param DeltaTime Time since the last tick.
@param Rate The current play rate.
@param Time The current play time.
@see Initialize, Shutdown
```

<a id="sym-1463827"></a>

## TMediaSampleQueue::TMediaSampleQueue

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 42 · function

```
TMediaSampleQueue::TMediaSampleQueue(int32 InMaxSamplesInQueue=-1)
```

AST · строки 42–44

```
43 Инициализирует — : MaxSamplesInQueue(InMaxSamplesInQueue)
44 Пустое тело функции.
```

<a id="sym-1463828"></a>

## TMediaSampleQueue::~TMediaSampleQueue

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 47 · prototype

```
TMediaSampleQueue::~TMediaSampleQueue()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463829"></a>

## TMediaSampleQueue::Num

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 61 · function

```
int32 TMediaSampleQueue::Num() const
```

Возвращает результат Samples.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Samples.Num()
```

<a id="sym-1463830"></a>

## TMediaSampleQueue::GetNumDroppedSamples

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 74 · function

```
uint32 TMediaSampleQueue::GetNumDroppedSamples(bool bInClearToZero)
```

AST · строки 74–82

```
76 Объявляет — uint32 n = NumDroppedSamples;
77 Если (bInClearToZero)
79   Записывает в NumDroppedSamples значение 0
81 Возвращает n
```

<a id="sym-1463831"></a>

## TMediaSampleQueue::Dequeue

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 88 · function

```
bool TMediaSampleQueue::Dequeue(TSharedPtr<SampleType,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 88–109

```
90 Объявляет — FScopeLock Lock(&CriticalSection);
92 Если (Samples.Num() == 0)
94   Возвращает false
97 Объявляет — TSharedPtr<SampleType, ESPMode::ThreadSafe> Sample(Samples[0]);
99 Если (!Sample.IsValid())
101   Возвращает false
104 Вызывает Samples.RemoveAt(0)
106 Записывает в OutSample значение Sample
108 Возвращает true
```

<a id="sym-1463832"></a>

## TMediaSampleQueue::Peek

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 111 · function

```
bool TMediaSampleQueue::Peek(TSharedPtr<SampleType,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 111–130

```
113 Объявляет — FScopeLock Lock(&CriticalSection);
115 Если (Samples.Num() == 0)
117   Возвращает false
120 Объявляет — TSharedPtr<SampleType, ESPMode::ThreadSafe> Sample(Samples[0]);
122 Если (!Sample.IsValid())
124   Возвращает false
127 Записывает в OutSample значение Sample
129 Возвращает true
```

<a id="sym-1463833"></a>

## TMediaSampleQueue::GetSampleTimes

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 132 · function

```
void TMediaSampleQueue::GetSampleTimes(TArray<TRange<FMediaTimeStamp>> & OutSampleTimeRanges)
```

AST · строки 132–142

```
134 Объявляет — FScopeLock Lock(&CriticalSection);
135 Цикл — for(int32 i=0,iMax=Samples.Num(); i<iMax; ++i)
137   Если (Samples[i].IsValid())
139     Вызывает OutSampleTimeRanges.Emplace(TRange<FMediaTimeStamp>(Samples[i]->GetTime(), Samples[i]->GetTime() + Samples[i]->GetDuration()))
```

<a id="sym-1463834"></a>

## TMediaSampleQueue::Pop

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 144 · function

```
bool TMediaSampleQueue::Pop()
```

AST · строки 144–161

```
146 Объявляет — FScopeLock Lock(&CriticalSection);
148 Если (Samples.Num() == 0)
150   Возвращает false
153 Если (!Samples[0].IsValid())
155   Возвращает false
158 Вызывает Samples.RemoveAt(0)
160 Возвращает true
```

<a id="sym-1463835"></a>

## TMediaSampleQueue::Discard

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 163 · function

```
bool TMediaSampleQueue::Discard(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

AST · строки 163–185

```
166 Вызывает check(TimeRange.HasLowerBound() && TimeRange.HasUpperBound())
168 Объявляет — FScopeLock Lock(&CriticalSection);
170 Объявляет — int32 FirstPossibleIndex, LastPossibleIndex, NumOldSamplesAtBegin;
171 Вызывает FindRangeInQueue(TimeRange, bReverse, FirstPossibleIndex, LastPossibleIndex, NumOldSamplesAtBegin)
174 Если (FirstPossibleIndex >= 0)
176   Вызывает check(LastPossibleIndex >= 0)
179   Объявляет — const int32 NumToRemove = LastPossibleIndex - FirstPossibleIndex + 1;
180   Вызывает Samples.RemoveAt(FirstPossibleIndex, NumToRemove)
181   Обновляет NumDroppedSamples операцией += с (uint32)NumToRemove
182   Возвращает true
184 Возвращает false
```

<a id="sym-1463836"></a>

## TMediaSampleQueue::FetchBestSampleForTimeRange

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 187 · function

```
EMediaSampleQueueFetchResult TMediaSampleQueue::FetchBestSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<SampleType,ESPMode::ThreadSafe> & OutSample,bool bReverse,bool bConsistentResult)
```

AST · строки 187–298

```
195 Вызывает check(TimeRange.HasLowerBound() && TimeRange.HasUpperBound())
197 Вызывает OutSample.Reset()
199 Объявляет — FScopeLock Lock(&CriticalSection);
201 Объявляет — int32 FirstPossibleIndex, LastPossibleIndex, NumOldSamplesAtBegin;
202 Вызывает FindRangeInQueue(TimeRange, bReverse, FirstPossibleIndex, LastPossibleIndex, NumOldSamplesAtBegin)
205 Если (FirstPossibleIndex >= 0)
207   Если (!bConsistentResult)
213     Если (FirstPossibleIndex != LastPossibleIndex)
217       Объявляет — FMediaTimeStamp BestDuration(FTimespan::Zero(), -1);
218       Объявляет — int32 BestIndex = FirstPossibleIndex;
219       Цикл — for (int32 Idx = FirstPossibleIndex; Idx <= LastPossibleIndex; ++Idx)
221         Объявляет — const TSharedPtr<SampleType, ESPMode::ThreadSafe>& Sample = Samples[Idx];
224         Объявляет — TRange<FMediaTimeStamp> SampleTimeRange = TRange<FMediaTimeStamp>(Sample->GetTime(), Sample->GetTime() + Sample->GetDuration());
226         Если (TimeRange.Overlaps(SampleTimeRange))
229           Объявляет — TRange<FMediaTimeStamp> SampleInRangeRange(TRange<FMediaTimeStamp>::Intersection(SampleTimeRange, TimeRange));
231           Объявляет — FMediaTimeStamp SampleDuration(SampleInRangeRange.Size<FMediaTimeStamp>());
232           Если (SampleDuration >= BestDuration)
234             Записывает в BestDuration значение SampleDuration
235             Записывает в BestIndex значение Idx
240       Вызывает check(BestIndex >= NumOldSamplesAtBegin)
243       Записывает в OutSample значение Samples[BestIndex]
244       Объявляет — int32 NumToRemove = BestIndex - FirstPossibleIndex + 1;
245       Вызывает Samples.RemoveAt(FirstPossibleIndex, NumToRemove)
246       Обновляет NumDroppedSamples операцией += с NumToRemove > 1 ? (uint32)(NumToRemove - 1) : 0
248     Иначе
251       Записывает в OutSample значение Samples[FirstPossibleIndex]
252       Вызывает Samples.RemoveAt(FirstPossibleIndex)
255   Иначе
262     Цикл — for (int32 Idx = FirstPossibleIndex; Idx <= LastPossibleIndex; ++Idx)
264       Объявляет — const TSharedPtr<SampleType, ESPMode::ThreadSafe>& Sample = Samples[Idx];
266       Объявляет — TRange<FMediaTimeStamp> SampleTimeRange = TRange<FMediaTimeStamp>(Sample->GetTime(), Sample->GetTime() + Sample->GetDuration());
268       Вызывает check(TimeRange.Overlaps(SampleTimeRange))
269       Объявляет — TRange<FMediaTimeStamp> SampleInRangeRange(TRange<FMediaTimeStamp>::Intersection(SampleTimeRange, TimeRange));
271       Объявляет — FMediaTimeStamp SampleDuration(SampleInRangeRange.Size<FMediaTimeStamp>());
274       Если (!bReverse ? (SampleDuration.Time >= Sample->GetDuration() || (TimeRange.GetUpperBoundValue() - (Sample->GetTime() + Sample->GetDuration())) < SampleDuration) : (SampleDuration.Time >= Sample->GetDuration() || (Sample->GetTime() - TimeRange.GetLowerBoundValue()) < SampleDuration))
278         Записывает в OutSample значение Sample
279         Объявляет — int32 NumToRemove = Idx - FirstPossibleIndex + 1;
280         Вызывает Samples.RemoveAt(FirstPossibleIndex, NumToRemove)
281         Обновляет NumDroppedSamples операцией += с NumToRemove > 1 ? (uint32)(NumToRemove - 1) : 0
282         Выходит из ближайшего цикла или switch — break;
289 Если (NumOldSamplesAtBegin != 0)
292   Вызывает Samples.RemoveAt(0, NumOldSamplesAtBegin)
293   Обновляет NumDroppedSamples операцией += с (uint32)NumOldSamplesAtBegin
297 Возвращает OutSample.IsValid() ? EMediaSampleQueueFetchResult::Found : (NumOldSamplesAtBegin && Samples.IsEmpty() ? EMediaSampleQueueFetchResult::PurgedToEmpty : EMediaSampleQueueFetchResult::None)
```

<a id="sym-1463837"></a>

## TMediaSampleQueue::PurgeOutdatedSamples

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 301 · function

```
uint32 TMediaSampleQueue::PurgeOutdatedSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

AST · строки 301–346

```
303 Объявляет — FScopeLock Lock(&CriticalSection);
305 Объявляет — int32 Num = Samples.Num();
306 Если (Num > 0)
309   Объявляет — int32 Idx;
310   Если (!bReversed)
312     Цикл — for (Idx = Num - 1; Idx >= 0; --Idx)
314       Если (Samples[Idx]->GetTime() < ReferenceTime)
316         Выходит из ближайшего цикла или switch — break;
320   Иначе
322     Цикл — for (Idx = Num - 1; Idx >= 0; --Idx)
324       Если (Samples[Idx]->GetTime() > ReferenceTime)
326         Выходит из ближайшего цикла или switch — break;
331   Объявляет — FTimespan Age = FTimespan::Zero();
332   Цикл — for (; Idx >= 0; --Idx)
334     Объявляет — auto Duration = Samples[Idx]->GetDuration();
335     Обновляет Age операцией += с Duration
336     Если (Age > MaxAge)
339       Вызывает Samples.RemoveAt(0, Idx + 1)
340       Обновляет NumDroppedSamples операцией += с (uint32)(Idx + 1)
341       Возвращает Idx + 1
345 Возвращает 0
```

<a id="sym-1463838"></a>

## TMediaSampleQueue::PurgeUntilSequenceIndex

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 348 · function

```
void TMediaSampleQueue::PurgeUntilSequenceIndex(int32 InUntilIndex)
```

AST · строки 348–356

```
350 Объявляет — FScopeLock Lock(&CriticalSection);
351 Цикл с условием — while(Samples.Num() && Samples[0]->GetTime().GetSequenceIndex() < InUntilIndex)
353   Вызывает Samples.RemoveAt(0)
354   Операция — ++NumDroppedSamples
```

<a id="sym-1463839"></a>

## TMediaSampleQueue::Enqueue

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 362 · function

```
bool TMediaSampleQueue::Enqueue(const TSharedRef<SampleType,ESPMode::ThreadSafe> & Sample)
```

AST · строки 362–373

```
364 Объявляет — FScopeLock Lock(&CriticalSection);
366 Если ((MaxSamplesInQueue > 0) && (Samples.Num() >= MaxSamplesInQueue))
368   Возвращает false
371 Вызывает Samples.Push(Sample)
372 Возвращает true
```

<a id="sym-1463840"></a>

## TMediaSampleQueue::RequestFlush

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 375 · function

```
void TMediaSampleQueue::RequestFlush()
```

AST · строки 375–380

```
377 Объявляет — FScopeLock Lock(&CriticalSection);
378 Вызывает Samples.Empty()
379 Операция — ++FlushCount
```

<a id="sym-1463841"></a>

## TMediaSampleQueue::GetFlushCount

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 382 · function

```
uint32 TMediaSampleQueue::GetFlushCount() const
```

AST · строки 382–386

```
384 Объявляет — FScopeLock Lock(&CriticalSection);
385 Возвращает FlushCount
```

<a id="sym-1463842"></a>

## TMediaSampleQueue::CanAcceptSamples

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 388 · function

```
bool TMediaSampleQueue::CanAcceptSamples(int32 NumSamples) const
```

AST · строки 388–391

```
390 Возвращает (MaxSamplesInQueue < 0) || ((Samples.Num() + NumSamples) <= MaxSamplesInQueue)
```

<a id="sym-1463843"></a>

## TMediaSampleQueue::FindRangeInQueue

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 394 · function

```
void TMediaSampleQueue::FindRangeInQueue(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse,int32 & FirstPossibleIndex,int32 & LastPossibleIndex,int32 & NumOldSamplesAtBegin)
```

AST · строки 394–443

```
396 Записывает в FirstPossibleIndex значение -1
397 Записывает в LastPossibleIndex значение -1
398 Записывает в NumOldSamplesAtBegin значение 0
400 Объявляет — int32 Num = Samples.Num();
401 Если (Num > 0)
403   Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
405     Объявляет — const TSharedPtr<SampleType, ESPMode::ThreadSafe>& Sample = Samples[Idx];
406     Объявляет — TRange<FMediaTimeStamp> SampleTimeRange = TRange<FMediaTimeStamp>(Sample->GetTime(), Sample->GetTime() + Sample->GetDuration());
408     Если (TimeRange.Overlaps(SampleTimeRange))
411       Если (FirstPossibleIndex < 0)
413         Записывает в FirstPossibleIndex значение Idx
415       Записывает в LastPossibleIndex значение Idx
417     Иначе
419       Если (!bReverse ? (SampleTimeRange.GetLowerBoundValue() >= TimeRange.GetUpperBoundValue()) : (SampleTimeRange.GetUpperBoundValue() <= TimeRange.GetLowerBoundValue()))
424         Выходит из ближайшего цикла или switch — break;
429       Если (FirstPossibleIndex < 0)
432         Операция — ++NumOldSamplesAtBegin
434       Иначе
437         Записывает в LastPossibleIndex значение Idx
```

<a id="sym-1463844"></a>

## FMediaAudioSampleQueue::FMediaAudioSampleQueue

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 457 · function

```
FMediaAudioSampleQueue::FMediaAudioSampleQueue(uint32 MaxSamplesInQueue=-1)
```

AST · строки 457–459

```
458 Инициализирует — : TMediaSampleQueue<class IMediaAudioSample, class FMediaAudioSampleSink>(MaxSamplesInQueue)
459 Пустое тело функции.
```

<a id="sym-1463845"></a>

## FMediaAudioSampleQueue::SetAudioTime

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 461 · function

```
void FMediaAudioSampleQueue::SetAudioTime(const FMediaTimeStampSample & InAudioTime)
```

AST · строки 461–465

```
463 Объявляет — FScopeLock Lock(&CriticalSection);
464 Записывает в AudioTime значение InAudioTime
```

<a id="sym-1463846"></a>

## FMediaAudioSampleQueue::SetAudioTimeIfEqualFlushCount

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 467 · function

```
void FMediaAudioSampleQueue::SetAudioTimeIfEqualFlushCount(const FMediaTimeStampSample & InAudioTime,uint32 InFlushCount)
```

AST · строки 467–474

```
469 Объявляет — FScopeLock Lock(&CriticalSection);
470 Если (InFlushCount == FlushCount)
472   Записывает в AudioTime значение InAudioTime
```

<a id="sym-1463847"></a>

## FMediaAudioSampleQueue::GetAudioTime

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 476 · function

```
FMediaTimeStampSample FMediaAudioSampleQueue::GetAudioTime() const
```

AST · строки 476–480

```
478 Объявляет — FScopeLock Lock(&CriticalSection);
479 Возвращает AudioTime
```

<a id="sym-1463848"></a>

## FMediaAudioSampleQueue::InvalidateAudioTime

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 482 · function

```
void FMediaAudioSampleQueue::InvalidateAudioTime()
```

AST · строки 482–486

```
484 Объявляет — FScopeLock Lock(&CriticalSection);
485 Вызывает AudioTime.Invalidate()
```

<a id="sym-1463849"></a>

## FMediaAudioSampleQueue::RequestFlush

Source/Runtime/MediaUtils/Public/MediaSampleQueue.h, строка 488 · function

```
void FMediaAudioSampleQueue::RequestFlush()
```

AST · строки 488–493

```
490 Объявляет — FScopeLock Lock(&CriticalSection);
491 Вызывает TMediaSampleQueue<class IMediaAudioSample, class FMediaAudioSampleSink>::RequestFlush()
492 Вызывает AudioTime.Invalidate()
```

<a id="sym-1463850"></a>

## TMediaSampleSink::Enqueue

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 84 · prototype

```
bool TMediaSampleSink::Enqueue(const TSharedRef<SampleType,ESPMode::ThreadSafe> & Sample)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463851"></a>

## TMediaSampleSink::Num

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 92 · prototype

```
int32 TMediaSampleSink::Num() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463852"></a>

## TMediaSampleSink::CanAcceptSamples

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 101 · function

```
bool TMediaSampleSink::CanAcceptSamples(int32 NumSamples) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–104

```
103 Возвращает true
```

<a id="sym-1463853"></a>

## TMediaSampleSink::RequestFlush

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 112 · prototype

```
void TMediaSampleSink::RequestFlush()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463854"></a>

## TMediaSampleSink::GetFlushCount

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 118 · prototype

```
uint32 TMediaSampleSink::GetFlushCount() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463855"></a>

## TMediaSampleSink::ReceiveEvent

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 123 · function

```
void TMediaSampleSink::ReceiveEvent(EMediaSampleSinkEvent Event,const FMediaSampleSinkEventData & Data)
```

Передаёт управление MediaSampleSinkEvent.Broadcast с аргументами Event, Data. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает MediaSampleSinkEvent.Broadcast(Event, Data)
```

<a id="sym-1463856"></a>

## TMediaSampleSink::DECLARE_EVENT_TwoParams

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 131 · function

```
TMediaSampleSink::DECLARE_EVENT_TwoParams(TMediaSampleSink<SampleType>,FOnMediaSampleSinkEvent,EMediaSampleSinkEvent,const FMediaSampleSinkEventData &)
```

Границы Ctags · строки 131–135

```
134 Возвращает MediaSampleSinkEvent
```

<a id="sym-1463857"></a>

## TMediaSampleSink::~TMediaSampleSink

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 140 · prototype

```
TMediaSampleSink::~TMediaSampleSink()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463858"></a>

## FMediaAudioSampleSink::GetAudioTime

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 154 · prototype

```
FMediaTimeStampSample FMediaAudioSampleSink::GetAudioTime() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463859"></a>

## FMediaAudioSampleSink::InvalidateAudioTime

Source/Runtime/MediaUtils/Public/MediaSampleSink.h, строка 155 · prototype

```
void FMediaAudioSampleSink::InvalidateAudioTime()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463860"></a>

## TMediaSampleSinks::Add

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 28 · function

```
void TMediaSampleSinks::Add(const TSharedRef<SinkType,ESPMode::ThreadSafe> & SampleSink,UMediaPlayer * Player=nullptr)
```

AST · строки 28–38

```
30 Если (Sinks.Find(SampleSink) != INDEX_NONE)
32   Завершает вызов без значения
34 Вызывает Sinks.Add(SampleSink)
35 Объявляет — FMediaSampleSinkEventData Data;
36 Записывает в Data.Attached значение { Player }
37 Вызывает SampleSink->ReceiveEvent(EMediaSampleSinkEvent::Attached, Data)
```

<a id="sym-1463861"></a>

## TMediaSampleSinks::Enqueue

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 50 · function

```
bool TMediaSampleSinks::Enqueue(const TSharedRef<SampleType,ESPMode::ThreadSafe> & Sample)
```

AST · строки 50–78

```
52 Объявляет — bool Overflowed = false;
54 Цикл — for (int32 SinkIndex = Sinks.Num() - 1; SinkIndex >= 0; --SinkIndex)
56   Объявляет — TSharedPtr<SinkType, ESPMode::ThreadSafe> Sink = Sinks[SinkIndex].Pin();
58   Если (Sink.IsValid())
60     Если (!Sink->CanAcceptSamples(1))
62       Записывает в Overflowed значение true
64     Иначе
66       Вызывает Sink->Enqueue(Sample)
67       Объявляет — FMediaSampleSinkEventData Data;
68       Вызывает Sink->ReceiveEvent(EMediaSampleSinkEvent::SampleDataUpdate, Data)
71   Иначе
73     Вызывает Sinks.RemoveAt(SinkIndex)
77 Возвращает !Overflowed
```

<a id="sym-1463862"></a>

## TMediaSampleSinks::Flush

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 87 · function

```
void TMediaSampleSinks::Flush(UMediaPlayer * MediaPlayer)
```

AST · строки 87–106

```
89 Цикл — for (int32 SinkIndex = Sinks.Num() - 1; SinkIndex >= 0; --SinkIndex)
91   Объявляет — TSharedPtr<SinkType, ESPMode::ThreadSafe> Sink = Sinks[SinkIndex].Pin();
93   Если (Sink.IsValid())
95     Вызывает Sink->RequestFlush()
97     Объявляет — FMediaSampleSinkEventData Data;
98     Записывает в Data.FlushWasRequested значение { MediaPlayer }
99     Вызывает Sink->ReceiveEvent(EMediaSampleSinkEvent::FlushWasRequested, Data)
101   Иначе
103     Вызывает Sinks.RemoveAt(SinkIndex)
```

<a id="sym-1463863"></a>

## TMediaSampleSinks::Num

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 114 · function

```
int32 TMediaSampleSinks::Num() const
```

Возвращает результат Sinks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Sinks.Num()
```

<a id="sym-1463864"></a>

## TMediaSampleSinks::IsEmpty

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 124 · function

```
bool TMediaSampleSinks::IsEmpty() const
```

Возвращает результат Sinks.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Sinks.IsEmpty()
```

<a id="sym-1463865"></a>

## TMediaSampleSinks::Remove

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 135 · function

```
void TMediaSampleSinks::Remove(const TSharedRef<SinkType,ESPMode::ThreadSafe> & SampleSink,UMediaPlayer * Player=nullptr)
```

AST · строки 135–143

```
137 Если (Sinks.RemoveSingle(SampleSink))
139   Объявляет — FMediaSampleSinkEventData Data;
140   Записывает в Data.Detached значение { Player }
141   Вызывает SampleSink->ReceiveEvent(EMediaSampleSinkEvent::Detached, Data)
```

<a id="sym-1463866"></a>

## TMediaSampleSinks::Cleanup

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 148 · function

```
void TMediaSampleSinks::Cleanup()
```

AST · строки 148–157

```
150 Цикл — for (int32 SinkIndex = Sinks.Num() - 1; SinkIndex >= 0; --SinkIndex)
152   Если (!Sinks[SinkIndex].IsValid())
154     Вызывает Sinks.RemoveAt(SinkIndex)
```

<a id="sym-1463867"></a>

## TMediaSampleSinks::ReceiveEvent

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 162 · function

```
void TMediaSampleSinks::ReceiveEvent(EMediaSampleSinkEvent Event,const FMediaSampleSinkEventData & Data)
```

AST · строки 162–177

```
164 Цикл — for (int32 SinkIndex = Sinks.Num() - 1; SinkIndex >= 0; --SinkIndex)
166   Объявляет — TSharedPtr<SinkType, ESPMode::ThreadSafe> Sink = Sinks[SinkIndex].Pin();
168   Если (Sink.IsValid())
170     Вызывает Sink->ReceiveEvent(Event, Data)
172   Иначе
174     Вызывает Sinks.RemoveAt(SinkIndex)
```

<a id="sym-1463868"></a>

## FMediaAudioSampleSinks::GetPrimaryAudioSink

Source/Runtime/MediaUtils/Public/MediaSampleSinks.h, строка 193 · function

```
TSharedPtr<FMediaAudioSampleSink,ESPMode::ThreadSafe> FMediaAudioSampleSinks::GetPrimaryAudioSink()
```

AST · строки 193–201

```
195 Вызывает Cleanup()
196 Если (Sinks.Num() == 0)
198   Возвращает TSharedPtr<FMediaAudioSampleSink, ESPMode::ThreadSafe>()
200 Возвращает Sinks[0].Pin()
```

<a id="sym-1463869"></a>

## TMediaSampleSource::Dequeue

Source/Runtime/MediaUtils/Public/MediaSampleSource.h, строка 30 · prototype

```
bool TMediaSampleSource::Dequeue(TSharedPtr<SampleType,ESPMode::ThreadSafe> & OutSample)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463870"></a>

## TMediaSampleSource::Peek

Source/Runtime/MediaUtils/Public/MediaSampleSource.h, строка 39 · prototype

```
bool TMediaSampleSource::Peek(TSharedPtr<SampleType,ESPMode::ThreadSafe> & OutSample)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463871"></a>

## TMediaSampleSource::GetSampleTimes

Source/Runtime/MediaUtils/Public/MediaSampleSource.h, строка 45 · prototype

```
void TMediaSampleSource::GetSampleTimes(TArray<TRange<FMediaTimeStamp>> & OutSampleTimeRanges)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463872"></a>

## TMediaSampleSource::Pop

Source/Runtime/MediaUtils/Public/MediaSampleSource.h, строка 53 · prototype

```
bool TMediaSampleSource::Pop()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1463873"></a>

## TMediaSampleSource::~TMediaSampleSource

Source/Runtime/MediaUtils/Public/MediaSampleSource.h, строка 58 · prototype

```
TMediaSampleSource::~TMediaSampleSource()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1463874"></a>

## FMediaSamples::FMediaSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 33 · prototype

```
FMediaSamples::FMediaSamples(uint32 InMaxNumberOfQueuedAudioSamples=MaxNumberOfQueuedAudioSamples,uint32 InMaxNumberOfQueuedVideoSamples=MaxNumberOfQueuedVideoSamples,uint32 InMaxNumberOfQueuedCaptionSamples=MaxNumberOfQueuedCaptionSamples,uint32 InMaxNumberOfQueuedSubtitlesSamples=MaxNumberOfQueuedSubtitlesSamples,uint32 InMaxNumberOfQueuedMetaDataSamples=MaxNumberOfQueuedMetaDataSamples)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463562)

<a id="sym-1463875"></a>

## FMediaSamples::~FMediaSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 39 · prototype

```
FMediaSamples::~FMediaSamples()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463563)

<a id="sym-1463876"></a>

## FMediaSamples::AddAudio

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 47 · prototype

```
void FMediaSamples::AddAudio(const TSharedRef<IMediaAudioSample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463576)

Комментарий исходника

```
Add the given audio sample to the cache.

@param Sample The sample to add.
@see AddCaption, AddMetadata, AddSubtitle, AddVideo, NumAudio
```

<a id="sym-1463877"></a>

## FMediaSamples::AddCaption

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 55 · prototype

```
void FMediaSamples::AddCaption(const TSharedRef<IMediaOverlaySample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463577)

Комментарий исходника

```
Add the given caption sample to the cache.

@param Sample The sample to add.
@see AddAudio, AddMetadata, AddSubtitle, AddVideo, NumCaption
```

<a id="sym-1463878"></a>

## FMediaSamples::AddMetadata

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 63 · prototype

```
void FMediaSamples::AddMetadata(const TSharedRef<IMediaBinarySample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463578)

Комментарий исходника

```
Add the given audio sample to the cache.

@param Sample The sample to add.
@see AddAudio, AddCaption, AddSubtitle, AddVideo, NumMetadata
```

<a id="sym-1463879"></a>

## FMediaSamples::AddSubtitle

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 71 · prototype

```
void FMediaSamples::AddSubtitle(const TSharedRef<IMediaOverlaySample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463579)

Комментарий исходника

```
Add the given subtitle sample to the cache.

@param Sample The sample to add.
@see AddAudio, AddCaption, AddMetadata, AddVideo, NumSubtitle
```

<a id="sym-1463880"></a>

## FMediaSamples::AddVideo

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 79 · prototype

```
void FMediaSamples::AddVideo(const TSharedRef<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463580)

Комментарий исходника

```
Add the given audio sample to the cache.

@param Sample The sample to add.
@see AddAudio, AddCaption, AddMetadata, AddSubtitle, NumVideo
```

<a id="sym-1463881"></a>

## FMediaSamples::NumAudioSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 86 · function

```
int32 FMediaSamples::NumAudioSamples() const
```

Возвращает результат AudioSampleQueue.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает AudioSampleQueue.Num()
```

<a id="sym-1463882"></a>

## FMediaSamples::NumCaptionSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 97 · function

```
int32 FMediaSamples::NumCaptionSamples() const
```

Возвращает результат CaptionSampleQueue.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает CaptionSampleQueue.Num()
```

<a id="sym-1463883"></a>

## FMediaSamples::NumMetadataSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 108 · function

```
int32 FMediaSamples::NumMetadataSamples() const
```

Возвращает результат MetadataSampleQueue.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает MetadataSampleQueue.Num()
```

<a id="sym-1463884"></a>

## FMediaSamples::NumSubtitleSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 119 · function

```
int32 FMediaSamples::NumSubtitleSamples() const
```

Возвращает результат SubtitleSampleQueue.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает SubtitleSampleQueue.Num()
```

<a id="sym-1463885"></a>

## FMediaSamples::NumVideoSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 130 · function

```
int32 FMediaSamples::NumVideoSamples() const
```

Возвращает результат VideoSampleQueue.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает VideoSampleQueue.Num()
```

<a id="sym-1463886"></a>

## FMediaSamples::FetchAudio

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 139 · prototype

```
bool FMediaSamples::FetchAudio(TRange<FTimespan> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463564)

<a id="sym-1463887"></a>

## FMediaSamples::FetchCaption

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 140 · prototype

```
bool FMediaSamples::FetchCaption(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463565)

<a id="sym-1463888"></a>

## FMediaSamples::FetchMetadata

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 141 · prototype

```
bool FMediaSamples::FetchMetadata(TRange<FTimespan> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463566)

<a id="sym-1463889"></a>

## FMediaSamples::FetchSubtitle

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 142 · prototype

```
bool FMediaSamples::FetchSubtitle(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463567)

<a id="sym-1463890"></a>

## FMediaSamples::FetchVideo

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 143 · prototype

```
bool FMediaSamples::FetchVideo(TRange<FTimespan> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463568)

<a id="sym-1463891"></a>

## FMediaSamples::FlushSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 144 · prototype

```
void FMediaSamples::FlushSamples()
```

[Разбор связанной реализации](symbols-1464.md#sym-1463574)

<a id="sym-1463892"></a>

## FMediaSamples::FetchAudio

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 146 · prototype

```
bool FMediaSamples::FetchAudio(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463569)

<a id="sym-1463893"></a>

## FMediaSamples::FetchCaption

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 147 · prototype

```
bool FMediaSamples::FetchCaption(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463570)

<a id="sym-1463894"></a>

## FMediaSamples::FetchMetadata

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 148 · prototype

```
bool FMediaSamples::FetchMetadata(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463572)

<a id="sym-1463895"></a>

## FMediaSamples::FetchSubtitle

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 149 · prototype

```
bool FMediaSamples::FetchSubtitle(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463571)

<a id="sym-1463896"></a>

## FMediaSamples::FetchVideo

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 150 · prototype

```
bool FMediaSamples::FetchVideo(TRange<FMediaTimeStamp> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463573)

<a id="sym-1463897"></a>

## FMediaSamples::FetchBestVideoSampleForTimeRange

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 152 · prototype

```
EFetchBestSampleResult FMediaSamples::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bReverse,bool bConsistentResult)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463581)

<a id="sym-1463898"></a>

## FMediaSamples::SetMinExpectedNextSequenceIndex

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 154 · prototype

```
void FMediaSamples::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463575)

<a id="sym-1463899"></a>

## FMediaSamples::PeekVideoSampleTime

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 161 · function

```
bool FMediaSamples::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp)
```

AST · строки 161–170

```
163 Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> Sample;
164 Если (!VideoSampleQueue.Peek(Sample))
166   Возвращает false
168 Записывает в TimeStamp значение Sample->GetTime()
169 Возвращает true
```

<a id="sym-1463900"></a>

## FMediaSamples::PeekVideoSampleTimeRanges

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 172 · function

```
bool FMediaSamples::PeekVideoSampleTimeRanges(TArray<TRange<FMediaTimeStamp>> & TimeRange)
```

AST · строки 172–176

```
174 Вызывает VideoSampleQueue.GetSampleTimes(TimeRange)
175 Возвращает TimeRange.Num() > 0
```

<a id="sym-1463901"></a>

## FMediaSamples::PeekAudioSampleTimeRanges

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 177 · function

```
bool FMediaSamples::PeekAudioSampleTimeRanges(TArray<TRange<FMediaTimeStamp>> & TimeRange)
```

AST · строки 177–181

```
179 Вызывает AudioSampleQueue.GetSampleTimes(TimeRange)
180 Возвращает TimeRange.Num() > 0
```

<a id="sym-1463902"></a>

## FMediaSamples::DiscardVideoSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 183 · function

```
bool FMediaSamples::DiscardVideoSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат VideoSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает VideoSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-1463903"></a>

## FMediaSamples::DiscardAudioSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 188 · function

```
bool FMediaSamples::DiscardAudioSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат AudioSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает AudioSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-1463904"></a>

## FMediaSamples::DiscardCaptionSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 193 · function

```
bool FMediaSamples::DiscardCaptionSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат CaptionSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает CaptionSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-1463905"></a>

## FMediaSamples::DiscardSubtitleSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 198 · function

```
bool FMediaSamples::DiscardSubtitleSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат SubtitleSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает SubtitleSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-1463906"></a>

## FMediaSamples::DiscardMetadataSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 203 · function

```
bool FMediaSamples::DiscardMetadataSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

Возвращает результат MetadataSampleQueue.Discard с аргументами TimeRange, bReverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает MetadataSampleQueue.Discard(TimeRange, bReverse)
```

<a id="sym-1463907"></a>

## FMediaSamples::GetNumDroppedVideoSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 208 · function

```
uint32 FMediaSamples::GetNumDroppedVideoSamples(bool bInClearToZero)
```

Возвращает результат VideoSampleQueue.GetNumDroppedSamples с аргументами bInClearToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает VideoSampleQueue.GetNumDroppedSamples(bInClearToZero)
```

<a id="sym-1463908"></a>

## FMediaSamples::GetNumDroppedAudioSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 213 · function

```
uint32 FMediaSamples::GetNumDroppedAudioSamples(bool bInClearToZero)
```

Возвращает результат AudioSampleQueue.GetNumDroppedSamples с аргументами bInClearToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает AudioSampleQueue.GetNumDroppedSamples(bInClearToZero)
```

<a id="sym-1463909"></a>

## FMediaSamples::GetNumDroppedSubtitleSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 218 · function

```
uint32 FMediaSamples::GetNumDroppedSubtitleSamples(bool bInClearToZero)
```

Возвращает результат SubtitleSampleQueue.GetNumDroppedSamples с аргументами bInClearToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает SubtitleSampleQueue.GetNumDroppedSamples(bInClearToZero)
```

<a id="sym-1463910"></a>

## FMediaSamples::GetNumDroppedCaptionSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 223 · function

```
uint32 FMediaSamples::GetNumDroppedCaptionSamples(bool bInClearToZero)
```

Возвращает результат CaptionSampleQueue.GetNumDroppedSamples с аргументами bInClearToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает CaptionSampleQueue.GetNumDroppedSamples(bInClearToZero)
```

<a id="sym-1463911"></a>

## FMediaSamples::GetNumDroppedMetadataSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 228 · function

```
uint32 FMediaSamples::GetNumDroppedMetadataSamples(bool bInClearToZero)
```

Возвращает результат MetadataSampleQueue.GetNumDroppedSamples с аргументами bInClearToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает MetadataSampleQueue.GetNumDroppedSamples(bInClearToZero)
```

<a id="sym-1463912"></a>

## FMediaSamples::PurgeOutdatedVideoSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 234 · prototype

```
uint32 FMediaSamples::PurgeOutdatedVideoSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463582)

<a id="sym-1463913"></a>

## FMediaSamples::PurgeOutdatedSubtitleSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 235 · prototype

```
uint32 FMediaSamples::PurgeOutdatedSubtitleSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463583)

<a id="sym-1463914"></a>

## FMediaSamples::PurgeOutdatedCaptionSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 236 · prototype

```
uint32 FMediaSamples::PurgeOutdatedCaptionSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463584)

<a id="sym-1463915"></a>

## FMediaSamples::PurgeOutdatedMetadataSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 237 · prototype

```
uint32 FMediaSamples::PurgeOutdatedMetadataSamples(const FMediaTimeStamp & ReferenceTime,bool bReversed,FTimespan MaxAge)
```

[Разбор связанной реализации](symbols-1464.md#sym-1463585)

<a id="sym-1463916"></a>

## FMediaSamples::CanReceiveVideoSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 239 · prototype

```
bool FMediaSamples::CanReceiveVideoSamples(uint32 Num) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463586)

<a id="sym-1463917"></a>

## FMediaSamples::CanReceiveAudioSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 240 · prototype

```
bool FMediaSamples::CanReceiveAudioSamples(uint32 Num) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463587)

<a id="sym-1463918"></a>

## FMediaSamples::CanReceiveSubtitleSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 241 · prototype

```
bool FMediaSamples::CanReceiveSubtitleSamples(uint32 Num) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463588)

<a id="sym-1463919"></a>

## FMediaSamples::CanReceiveCaptionSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 242 · prototype

```
bool FMediaSamples::CanReceiveCaptionSamples(uint32 Num) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463589)

<a id="sym-1463920"></a>

## FMediaSamples::CanReceiveMetadataSamples

Source/Runtime/MediaUtils/Public/MediaSamples.h, строка 243 · prototype

```
bool FMediaSamples::CanReceiveMetadataSamples(uint32 Num) const
```

[Разбор связанной реализации](symbols-1464.md#sym-1463590)

<a id="sym-1463921"></a>

## DynamicMeshToMeshDescriptionConversionHelper::SetAttributesFromOverlay

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 23 · function

```
void DynamicMeshToMeshDescriptionConversionHelper::SetAttributesFromOverlay(const FDynamicMesh3 * MeshInArg,const FMeshDescription & MeshOutArg,TVertexInstanceAttributesRef<OutAttributeType> & InstanceAttrib,const TDynamicMeshVectorOverlay<float,VecLen,InAttributeType> * Overlay,OutAttributeType DefaultValue,int AttribIndex=0)
```

AST · строки 23–73

```
27 Если (!ensureMsgf(AttribIndex >= 0 && AttribIndex < InstanceAttrib.GetNumChannels(), TEXT("Failed to set attributes from overlay; invalid AttribIndex %d"), AttribIndex))
29   Завершает вызов без значения
31 Перебор — for (const FTriangleID TriangleID : MeshOutArg.Triangles().GetElementIDs())
33   Объявляет — TArrayView<const FVertexInstanceID> InstanceTri = MeshOutArg.GetTriangleVertexInstances(TriangleID);
34   Объявляет — auto ValidTargetElement = [NumAttribElements = InstanceAttrib.GetNumElements()](const FVertexInstanceID ID) -> bool { int32 IDValue = ID.GetValue(); return ensureMsgf(IDValue >= 0 && IDValue < NumAttribElements, TEXT("Failed to set attributes from overlay; invalid target vertex instance %d in mesh with %d instances"), IDValue, NumAttribElements); };
39   Если (!ValidTargetElement(InstanceTri[0]) || !ValidTargetElement(InstanceTri[1]) || !ValidTargetElement(InstanceTri[2]))
41     Переходит к следующей итерации — continue;
44   Объявляет — auto SetDefaults = [&InstanceAttrib, &InstanceTri, AttribIndex, &DefaultValue]() { InstanceAttrib.Set(InstanceTri[0], AttribIndex, DefaultValue); InstanceAttrib.Set(InstanceTri[1], AttribIndex, DefaultValue); InstanceAttrib.Set(InstanceTri[2], AttribIndex, DefaultValue); };
51   Объявляет — int32 MeshInTriIdx = TriangleID.GetValue();
53   Если (Overlay->IsSetTriangle(MeshInTriIdx) && ensureMsgf(MeshInArg->IsTriangle(MeshInTriIdx), TEXT("Failed to set attributes from overlay; invalid TriIdx %d not found in mesh with %d Tri IDs and %d Tri Count"), MeshInTriIdx, MeshInArg->MaxTriangleID(), MeshInArg->TriangleCount()))
56     Объявляет — FIndex3i OverlayEls = Overlay->GetTriangle(MeshInTriIdx);
57     Если (!ensureMsgf(Overlay->IsElement(OverlayEls.A) && Overlay->IsElement(OverlayEls.B) && Overlay->IsElement(OverlayEls.C), TEXT("Failed to set attributes from overlay; invalid overlay triangle w/ indices (%d, %d, %d) on overlay with %d element IDs"), OverlayEls.A, OverlayEls.B, OverlayEls.C, Overlay->MaxElementID()))
59       Вызывает SetDefaults()
61     Иначе
63       Вызывает InstanceAttrib.Set(InstanceTri[0], AttribIndex, OutAttributeType(Overlay->GetElement(OverlayEls.A)))
64       Вызывает InstanceAttrib.Set(InstanceTri[1], AttribIndex, OutAttributeType(Overlay->GetElement(OverlayEls.B)))
65       Вызывает InstanceAttrib.Set(InstanceTri[2], AttribIndex, OutAttributeType(Overlay->GetElement(OverlayEls.C)))
68   Иначе
70     Вызывает SetDefaults()
```

<a id="sym-1463922"></a>

## DynamicMeshToMeshDescriptionConversionHelper::SetAttributesFromOverlay::__anon0bf6a83b0102

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 35 · function

```
bool DynamicMeshToMeshDescriptionConversionHelper::SetAttributesFromOverlay::__anon0bf6a83b0102(const FVertexInstanceID ID)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [NumAttribElements = InstanceAttrib.GetNumElements()]
36 Объявляет — int32 IDValue = ID.GetValue();
37 Возвращает ensureMsgf(IDValue >= 0 && IDValue < NumAttribElements, TEXT("Failed to set attributes from overlay; invalid target vertex instance %d in mesh with %d instances"), IDValue, NumAttribElements)
```

<a id="sym-1463923"></a>

## DynamicMeshToMeshDescriptionConversionHelper::SetAttributesFromOverlay::__anon0bf6a83b0202

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 45 · function

```
DynamicMeshToMeshDescriptionConversionHelper::SetAttributesFromOverlay::__anon0bf6a83b0202()
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — [&InstanceAttrib, &InstanceTri, AttribIndex, &DefaultValue]
46 Вызывает InstanceAttrib.Set(InstanceTri[0], AttribIndex, DefaultValue)
47 Вызывает InstanceAttrib.Set(InstanceTri[1], AttribIndex, DefaultValue)
48 Вызывает InstanceAttrib.Set(InstanceTri[2], AttribIndex, DefaultValue)
```

<a id="sym-1463924"></a>

## DynamicMeshToMeshDescriptionConversionHelper::ConvertVertices

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 75 · function

```
void DynamicMeshToMeshDescriptionConversionHelper::ConvertVertices(const FDynamicMesh3 & InMesh,FMeshDescriptionBuilder & InBuilder,const bool bReconstructNonManifoldMesh,TArray<FVertexID> & OutVertexMappings)
```

AST · строки 75–143

```
82 Вызывает OutVertexMappings.SetNum(InMesh.MaxVertexID())
84 Объявляет — FNonManifoldMappingSupport ManifoldMapping(InMesh);
85 Если (bReconstructNonManifoldMesh && ManifoldMapping.IsNonManifoldVertexInSource())
89   Объявляет — int32 MaxOriginalVertexID = 0;
90   Объявляет — int32 NumNewVertices = 0;
91   Перебор — for (const int VertID : InMesh.VertexIndicesItr())
93     Объявляет — int32 OriginalVertID = ManifoldMapping.GetOriginalNonManifoldVertexID(VertID);
94     Если (OriginalVertID != INDEX_NONE)
96       Записывает в MaxOriginalVertexID значение FMath::Max(MaxOriginalVertexID, OriginalVertID)
98     Иначе
100       Операция — NumNewVertices++
104   Объявляет — int32 NewVertexID = MaxOriginalVertexID + 1;
106   Вызывает InBuilder.ReserveNewVertices(NewVertexID + NumNewVertices)
107   Объявляет — TSet<int32> DefinedVertexIDs;
109   Перебор — for (int VertID : InMesh.VertexIndicesItr())
111     Объявляет — const FVector3d Position = InMesh.GetVertex(VertID);
112     Объявляет — int32 OriginalVertID = ManifoldMapping.GetOriginalNonManifoldVertexID(VertID);
113     Если (OriginalVertID != INDEX_NONE)
116       Если (!DefinedVertexIDs.Contains(OriginalVertID))
118         Записывает в OutVertexMappings[VertID] значение InBuilder.AppendVertexWithId(OriginalVertID, Position)
119         Вызывает DefinedVertexIDs.Add(OriginalVertID)
121       Иначе
123         Записывает в OutVertexMappings[VertID] значение FVertexID{OriginalVertID}
126     Иначе
128       Записывает в OutVertexMappings[VertID] значение InBuilder.AppendVertexWithId(NewVertexID++, Position)
132 Иначе
135   Вызывает InBuilder.ReserveNewVertices(InMesh.VertexCount())
138   Перебор — for (int VertID : InMesh.VertexIndicesItr())
140     Записывает в OutVertexMappings[VertID] значение InBuilder.AppendVertex(InMesh.GetVertex(VertID))
```

<a id="sym-1463925"></a>

## DynamicMeshToMeshDescriptionConversionHelper::ValidateMaterialID

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 145 · function

```
void DynamicMeshToMeshDescriptionConversionHelper::ValidateMaterialID(int32 & MaterialID,int32 MaxValidMaterialID)
```

AST · строки 145–151

```
147 Если (MaxValidMaterialID > INDEX_NONE && (MaterialID < 0 || MaterialID > MaxValidMaterialID))
149   Записывает в MaterialID значение 0
```

<a id="sym-1463926"></a>

## FDynamicMeshToMeshDescription::Update

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 155 · function

```
void FDynamicMeshToMeshDescription::Update(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,bool bUpdateNormals,bool bUpdateTangents,bool bUpdateUVs)
```

AST · строки 155–176

```
157 Объявляет — FMeshDescriptionBuilder Builder;
158 Вызывает Builder.SetMeshDescription(&MeshOut)
160 Вызывает check(MeshIn->IsCompactV())
165 Вызывает check(bUpdateUVs == false)
168 Объявляет — int32 NumVertices = MeshOut.Vertices().Num();
169 Вызывает check(NumVertices <= MeshIn->VertexCount())
170 Цикл — for (int32 VertID = 0; VertID < NumVertices; ++VertID)
172   Вызывает Builder.SetPosition(FVertexID(VertID), (FVector)MeshIn->GetVertex(VertID))
175 Вызывает UpdateAttributes(MeshIn, MeshOut, bUpdateNormals, bUpdateTangents, bUpdateUVs)
```

<a id="sym-1463927"></a>

## FDynamicMeshToMeshDescription::UpdateAttributes

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 180 · function

```
void FDynamicMeshToMeshDescription::UpdateAttributes(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,bool bUpdateNormals,bool bUpdateTangents,bool bUpdateUVs)
```

AST с фрагментами · строки 180–328

```
182 Вызывает check(MeshIn->IsCompactV())
185 Объявляет — FStaticMeshAttributes Attributes(MeshOut);
188 Если (bUpdateNormals)
190   Объявляет — TVertexInstanceAttributesRef<FVector3f> InstanceAttrib = Attributes.GetVertexInstanceNormals();
191   Объявляет — bool bIsValidDst = InstanceAttrib.IsValid();
192   Вызывает ensureMsgf(bIsValidDst, TEXT("Trying to update normals on a MeshDescription that has no normal attributes"))
193   Если (bIsValidDst)
195     Объявляет — const FDynamicMeshNormalOverlay* Overlay = MeshIn->HasAttributes() ? MeshIn->Attributes()->PrimaryNormals() : nullptr;
196     Если (Overlay)
198       Вызывает check(MeshIn->TriangleCount() == MeshOut.Triangles().Num())
199       Вызывает DynamicMeshToMeshDescriptionConversionHelper::SetAttributesFromOverlay(MeshIn, MeshOut, InstanceAttrib, Overlay, FVector3f::ZeroVector)
201     Иначе
203       Вызывает check(MeshIn->VertexCount() == MeshOut.Vertices().Num())
204       Перебор — for (int VertID : MeshIn->VertexIndicesItr())
206         Объявляет — FVector3f Normal = MeshIn->GetVertexNormal(VertID);
207         Перебор — for (FVertexInstanceID InstanceID : MeshOut.GetVertexVertexInstanceIDs(FVertexID(VertID)))
209           Вызывает InstanceAttrib.Set(InstanceID, Normal)
216 Если (bUpdateTangents)
218   Вызывает UpdateTangents(MeshIn, MeshOut)
222 Если (bUpdateUVs)
224   Объявляет — TVertexInstanceAttributesRef<FVector2f> InstanceAttrib = Attributes.GetVertexInstanceUVs();
225   Вызывает ensureMsgf(InstanceAttrib.IsValid(), TEXT("Trying to update UVs on a MeshDescription that has no texture coordinate attributes"))
226   Если (InstanceAttrib.IsValid())
228     Если (MeshIn->HasAttributes())
230       Вызывает MeshOut.SuspendUVIndexing()
232       Вызывает check(MeshIn->TriangleCount() == MeshOut.Triangles().Num())
233       Объявляет — int32 NumLayers = MeshIn->Attributes()->NumUVLayers();
234       Вызывает MeshOut.SetNumUVChannels(NumLayers)
235       Вызывает InstanceAttrib.SetNumChannels(NumLayers)
237       Цикл — for (int UVLayerIndex = 0; UVLayerIndex < NumLayers; UVLayerIndex++)
239         Объявляет — const FDynamicMeshUVOverlay* UVOverlay = MeshIn->Attributes()->GetUVLayer(UVLayerIndex);
241         Вызывает DynamicMeshToMeshDescriptionConversionHelper::SetAttributesFromOverlay(MeshIn, MeshOut, InstanceAttrib, UVOverlay, FVector2f::ZeroVector, UVLayerIndex)
244         Объявляет — FUVArray& UVArray = MeshOut.UVs(UVLayerIndex);
245         Вызывает UVArray.Reset()
246         Вызывает UVArray.Reserve(UVOverlay->ElementCount())
249         Объявляет — int32 MaxID = UVOverlay->MaxElementID();
250         Объявляет — TArray<FUVID> ElIDToUVIDMap;
251         Вызывает ElIDToUVIDMap.AddUninitialized(MaxID)
252         Цикл — for (int32 ElID = 0; ElID < MaxID; ++ElID)
254           Если (!UVOverlay->IsElement(ElID))
256             Переходит к следующей итерации — continue;
259           Объявляет — FVector2f UVValue = UVOverlay->GetElement(ElID);
260           Объявляет — FUVID UVID = UVArray.Add();
261           Записывает в ElIDToUVIDMap[ElID] значение UVID
262           Записывает в UVArray.GetAttributes().GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate)[UVID] значение UVValue
265         Перебор — for (const FTriangleID TriangleID : MeshOut.Triangles().GetElementIDs())
267           Объявляет — int TriID = TriangleID.GetValue();
268           Объявляет — TArray<FUVID, TFixedAllocator<3>> MDTri;
269           Если (UVOverlay->IsSetTriangle(TriID))
271             Объявляет — FIndex3i ElIDs = UVOverlay->GetTriangle(TriID);
272             Вызывает MDTri.Add(ElIDToUVIDMap[ElIDs[0]])
273             Вызывает MDTri.Add(ElIDToUVIDMap[ElIDs[1]])
274             Вызывает MDTri.Add(ElIDToUVIDMap[ElIDs[2]])
276           Иначе
278             Цикл — for (int j = 0; j < 3; ++j)
280               Объявляет — FUVID UVID = UVArray.Add();
281               Записывает в UVArray.GetAttributes().GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate)[UVID] значение FVector2f::ZeroVector
282               Вызывает MDTri.Add(UVID)
285           Вызывает MeshOut.SetTriangleUVIndices(TriangleID, MDTri, UVLayerIndex)
289       Вызывает MeshOut.ResumeUVIndexing()
291       Ветка препроцессора — #if 0
294         Цикл — for (int UVLayerIndex = 0; UVLayerIndex < NumLayers; UVLayerIndex++)
296           Перебор — for (const FTriangleID TriangleID : MeshOut.Triangles().GetElementIDs())
298             Объявляет — TArrayView<const FVertexInstanceID> TriWedges = MeshOut.GetTriangleVertexInstances(TriangleID);
299             Объявляет — TArrayView<FUVID> UVTri = MeshOut.GetTriangleUVIndices(TriangleID, UVLayerIndex);
301             Цикл — for (int32 i = 0; i < 3; ++i)
304               Объявляет — FVector2f SharedUV = MeshOut.UVs(UVLayerIndex).GetAttributes().GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate)[UVTri[i]];
305               Объявляет — FVector2f WedgeUV = InstanceAttrib.Get(TriWedges[i], UVLayerIndex);
306               Вызывает check(SharedUV == WedgeUV)
313     Иначе
316       Вызывает check(MeshIn->VertexCount() == MeshOut.Vertices().Num())
317       Перебор — for (int VertID : MeshIn->VertexIndicesItr())
319         Объявляет — FVector2f UV = MeshIn->GetVertexUV(VertID);
320         Перебор — for (FVertexInstanceID InstanceID : MeshOut.GetVertexVertexInstanceIDs(FVertexID(VertID)))
322           Вызывает InstanceAttrib.Set(InstanceID, UV)
```

<a id="sym-1463928"></a>

## FDynamicMeshToMeshDescription::UpdateTangents

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 331 · function

```
void FDynamicMeshToMeshDescription::UpdateTangents(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,const FMeshTangentsd * Tangents)
```

AST · строки 331–365

```
333 Если (!ensureMsgf(MeshIn->TriangleCount() == MeshOut.Triangles().Num(), TEXT("Trying to update MeshDescription Tangents from Mesh that does not have same triangle count")))
333   Завершает вызов без значения
334 Если (!ensureMsgf(MeshIn->IsCompactT(), TEXT("Trying to update MeshDescription Tangents from a non-compact DynamicMesh")))
334   Завершает вызов без значения
335 Если (!ensureMsgf(MeshIn->HasAttributes(), TEXT("Trying to update MeshDescription Tangents from a DynamicMesh that has no Normals attribute")))
335   Завершает вызов без значения
337 Объявляет — FStaticMeshAttributes Attributes(MeshOut);
339 Объявляет — const FDynamicMeshNormalOverlay* Normals = MeshIn->Attributes()->PrimaryNormals();
340 Объявляет — TVertexInstanceAttributesRef<FVector3f> TangentAttrib = Attributes.GetVertexInstanceTangents();
341 Объявляет — TVertexInstanceAttributesRef<float> BinormalSignAttrib = Attributes.GetVertexInstanceBinormalSigns();
343 Если (!ensureMsgf(TangentAttrib.IsValid(), TEXT("Trying to update Tangents on a MeshDescription that has no Tangent Vertex Instance attribute")))
343   Завершает вызов без значения
344 Если (!ensureMsgf(BinormalSignAttrib.IsValid(), TEXT("Trying to update Tangents on a MeshDescription that has no BinormalSign Vertex Instance attribute")))
344   Завершает вызов без значения
346 Если (TangentAttrib.IsValid() && BinormalSignAttrib.IsValid())
348   Объявляет — int32 NumTriangles = MeshIn->TriangleCount();
349   Цикл — for (int32 k = 0; k < NumTriangles; ++k)
351     Объявляет — FVector3f TriNormals[3];
352     Вызывает Normals->GetTriElements(k, TriNormals[0], TriNormals[1], TriNormals[2])
354     Объявляет — TArrayView<const FVertexInstanceID> TriInstances = MeshOut.GetTriangleVertexInstances(FTriangleID(k));
355     Цикл — for (int j = 0; j < 3; ++j)
357       Объявляет — FVector3d Tangent, Bitangent;
358       Вызывает Tangents->GetPerTriangleTangent(k, j, Tangent, Bitangent)
359       Объявляет — float BitangentSign = (float)VectorUtil::BitangentSign((FVector3d)TriNormals[j], Tangent, Bitangent);
360       Вызывает TangentAttrib.Set(TriInstances[j], (FVector3f)Tangent)
361       Вызывает BinormalSignAttrib.Set(TriInstances[j], BitangentSign)
```

<a id="sym-1463929"></a>

## FDynamicMeshToMeshDescription::UpdateTangents

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 367 · function

```
void FDynamicMeshToMeshDescription::UpdateTangents(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

AST · строки 367–422

```
369 Если (!ensureMsgf(MeshIn->IsCompactT(), TEXT("Trying to update MeshDescription Tangents from a non-compact DynamicMesh")))
369   Завершает вызов без значения
370 Если (!ensureMsgf(MeshIn->TriangleCount() == MeshOut.Triangles().Num(), TEXT("Trying to update MeshDescription Tangents from Mesh that does not have same triangle count")))
370   Завершает вызов без значения
371 Если (!ensureMsgf(MeshIn->HasAttributes(), TEXT("Trying to update MeshDescription Tangents from a DynamicMesh that has no attributes, e.g. normals")))
371   Завершает вызов без значения
374 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = MeshIn->Attributes()->PrimaryNormals();
375 Объявляет — const FDynamicMeshNormalOverlay* TangentOverlay = MeshIn->Attributes()->PrimaryTangents();
376 Объявляет — const FDynamicMeshNormalOverlay* BiTangentOverlay = MeshIn->Attributes()->PrimaryBiTangents();
378 Объявляет — const bool bHasValidSrc = NormalOverlay && TangentOverlay && BiTangentOverlay;
379 Вызывает ensureMsgf(bHasValidSrc, TEXT("Trying to update MeshDescription Tangents from a DynamicMesh that does not have all three tangent space attributes"))
380 Если (!bHasValidSrc)
382   Завершает вызов без значения
386 Объявляет — FStaticMeshAttributes Attributes(MeshOut);
387 Объявляет — const TVertexInstanceAttributesRef<FVector3f> TangentAttrib = Attributes.GetVertexInstanceTangents();
388 Объявляет — const TVertexInstanceAttributesRef<float> BiTangentSignAttrib = Attributes.GetVertexInstanceBinormalSigns();
390 Если (!ensureMsgf(TangentAttrib.IsValid(), TEXT("Trying to update Tangents on a MeshDescription that has no Tangent Vertex Instance attribute")))
390   Завершает вызов без значения
391 Если (!ensureMsgf(BiTangentSignAttrib.IsValid(), TEXT("Trying to update Tangents on a MeshDescription that has no BinormalSign Vertex Instance attribute")))
391   Завершает вызов без значения
393 Объявляет — const int32 NumTriangles = MeshIn->TriangleCount();
394 Цикл — for (int32 t = 0; t < NumTriangles; ++t)
396   Объявляет — const bool bTriHasTangentSpace = NormalOverlay->IsSetTriangle(t) && TangentOverlay->IsSetTriangle(t) && BiTangentOverlay->IsSetTriangle(t);
398   Если (!bTriHasTangentSpace)
398     Переходит к следующей итерации — continue;
401   Объявляет — FVector3f TriNormals[3];
402   Вызывает NormalOverlay->GetTriElements(t, TriNormals[0], TriNormals[1], TriNormals[2])
405   Объявляет — FVector3f TriTangents[3];
406   Вызывает TangentOverlay->GetTriElements(t, TriTangents[0], TriTangents[1], TriTangents[2])
409   Объявляет — FVector3f TriBiTangents[3];
410   Вызывает BiTangentOverlay->GetTriElements(t, TriBiTangents[0], TriBiTangents[1], TriBiTangents[2])
413   Объявляет — TArrayView<const FVertexInstanceID> TriInstances = MeshOut.GetTriangleVertexInstances(FTriangleID(t));
414   Цикл — for (int32 i = 0; i < 3; ++i)
416     Объявляет — const float BiTangentSign = VectorUtil::BitangentSign(TriNormals[i], TriTangents[i], TriBiTangents[i]);
418     Вызывает TangentAttrib.Set(TriInstances[i], TriTangents[i])
419     Вызывает BiTangentSignAttrib.Set(TriInstances[i], BiTangentSign)
```

<a id="sym-1463930"></a>

## FDynamicMeshToMeshDescription::UpdateVertexColors

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 425 · function

```
void FDynamicMeshToMeshDescription::UpdateVertexColors(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

AST · строки 425–461

```
428 Объявляет — FStaticMeshAttributes Attributes(MeshOut);
429 Объявляет — TVertexInstanceAttributesRef<FVector4f> InstanceColorsAttrib = Attributes.GetVertexInstanceColors();
431 Если (!ensureMsgf(MeshIn->IsCompactT(), TEXT("Trying to update MeshDescription Colors from a non-compact DynamicMesh")))
431   Завершает вызов без значения
432 Если (!ensureMsgf(MeshIn->TriangleCount() == MeshOut.Triangles().Num(), TEXT("Trying to update MeshDescription Colors from Mesh that does not have same triangle count")))
432   Завершает вызов без значения
433 Если (!ensureMsgf(MeshIn->HasAttributes() && MeshIn->Attributes()->HasPrimaryColors(), TEXT("Trying to update MeshDescription Colors from a DynamicMesh that has no attribute set at all or has no color data in its attribute set")))
433   Завершает вызов без значения
434 Если (!ensureMsgf(InstanceColorsAttrib.IsValid(), TEXT("Trying to update colors on a MeshDescription that has no color attributes")))
434   Завершает вызов без значения
436 Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = MeshIn->Attributes()->PrimaryColors();
438 Объявляет — const int32 NumTriangles = MeshIn->TriangleCount();
439 Цикл — for (int32 t = 0; t < NumTriangles; ++t)
441   Если (!ColorOverlay->IsSetTriangle(t))
443     Переходит к следующей итерации — continue;
446   Объявляет — FVector4f TriColors[3];
447   Вызывает ColorOverlay->GetTriElements(t, TriColors[0], TriColors[1], TriColors[2])
449   Вызывает ApplyVertexColorTransform(TriColors[0])
450   Вызывает ApplyVertexColorTransform(TriColors[1])
451   Вызывает ApplyVertexColorTransform(TriColors[2])
453   Объявляет — TArrayView<const FVertexInstanceID> InstanceIDs = MeshOut.GetTriangleVertexInstances(FTriangleID(t));
454   Цикл — for (int32 i = 0; i < 3; ++i)
456     Объявляет — FVector4f InstanceColor4(TriColors[i].X, TriColors[i].Y, TriColors[i].Z, TriColors[i].W);
457     Вызывает InstanceColorsAttrib.Set(InstanceIDs[i], 0, InstanceColor4)
```

<a id="sym-1463931"></a>

## FDynamicMeshToMeshDescription::Convert

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 466 · function

```
void FDynamicMeshToMeshDescription::Convert(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,bool bCopyTangents)
```

AST · строки 466–477

```
468 Если (MeshIn->HasAttributes())
471   Вызывает Convert_NoSharedInstances(MeshIn, MeshOut, bCopyTangents)
473 Иначе
475   Вызывает Convert_NoAttributes(MeshIn, MeshOut)
```

<a id="sym-1463932"></a>

## FDynamicMeshToMeshDescription::SetMaterialIDMapFromInverseMap

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 480 · function

```
void FDynamicMeshToMeshDescription::SetMaterialIDMapFromInverseMap(TArrayView<const int32> PolygroupIDToMaterialIDMap)
```

AST · строки 480–500

```
482 Объявляет — int32 MaxMatID = -1;
483 Перебор — for (int32 MatID : PolygroupIDToMaterialIDMap)
485   Записывает в MaxMatID значение FMath::Max(MaxMatID, MatID)
487 Вызывает MaterialIDToPolygroupIDMap.SetNumUninitialized(MaxMatID + 1)
488 Цикл — for (int32 Idx = 0; Idx < MaterialIDToPolygroupIDMap.Num(); ++Idx)
490   Записывает в MaterialIDToPolygroupIDMap[Idx] значение Idx
492 Цикл — for (int32 PolyGroupIdx = 0; PolyGroupIdx < PolygroupIDToMaterialIDMap.Num(); ++PolyGroupIdx)
494   Объявляет — int32 MatID = PolygroupIDToMaterialIDMap[PolyGroupIdx];
495   Если (MaterialIDToPolygroupIDMap.IsValidIndex(MatID))
497     Записывает в MaterialIDToPolygroupIDMap[MatID] значение PolyGroupIdx
```

<a id="sym-1463933"></a>

## FDynamicMeshToMeshDescription::HaveMatchingElementCounts

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 503 · function

```
bool FDynamicMeshToMeshDescription::HaveMatchingElementCounts(const FDynamicMesh3 * DynamicMesh,const FMeshDescription * MeshDescription,bool bVerticesOnly,bool bAttributesOnly)
```

AST · строки 503–516

```
505 Объявляет — bool bVerticesMatch = DynamicMesh->IsCompactV() && DynamicMesh->VertexCount() == MeshDescription->Vertices().Num();
506 Объявляет — bool bTrianglesMatch = DynamicMesh->IsCompactT() && DynamicMesh->TriangleCount() == MeshDescription->Triangles().Num();
507 Если (bVerticesOnly || (bAttributesOnly && !DynamicMesh->HasAttributes()))
509   Возвращает bVerticesMatch
511 Иначе
511   Если (bAttributesOnly && DynamicMesh->HasAttributes())
513     Возвращает bTrianglesMatch
515 Возвращает bVerticesMatch && bTrianglesMatch
```

<a id="sym-1463934"></a>

## FDynamicMeshToMeshDescription::HaveMatchingElementCounts

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 519 · function

```
bool FDynamicMeshToMeshDescription::HaveMatchingElementCounts(const FDynamicMesh3 * DynamicMesh,const FMeshDescription * MeshDescription)
```

AST · строки 519–523

```
521 Объявляет — bool bUpdateAttributes = ConversionOptions.bUpdateNormals || ConversionOptions.bUpdateUVs;
522 Возвращает HaveMatchingElementCounts(DynamicMesh, MeshDescription, !bUpdateAttributes, !ConversionOptions.bUpdatePositions)
```

<a id="sym-1463935"></a>

## FDynamicMeshToMeshDescription::UpdateUsingConversionOptions

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 526 · function

```
void FDynamicMeshToMeshDescription::UpdateUsingConversionOptions(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

AST · строки 526–550

```
529 Если (HaveMatchingElementCounts(MeshIn, &MeshOut))
531   Если (ConversionOptions.bUpdatePositions)
533     Вызывает Update(MeshIn, MeshOut, ConversionOptions.bUpdateNormals, ConversionOptions.bUpdateTangents, ConversionOptions.bUpdateUVs)
535   Иначе
535     Если (ConversionOptions.bUpdateNormals || ConversionOptions.bUpdateTangents || ConversionOptions.bUpdateUVs)
537       Вызывает UpdateAttributes(MeshIn, MeshOut, ConversionOptions.bUpdateNormals, ConversionOptions.bUpdateTangents, ConversionOptions.bUpdateUVs)
540   Если (ConversionOptions.bUpdateVtxColors)
542     Вызывает UpdateVertexColors(MeshIn, MeshOut)
545 Иначе
548   Вызывает Convert(MeshIn, MeshOut)
```

<a id="sym-1463936"></a>

## FDynamicMeshToMeshDescription::Convert_NoAttributes

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 553 · function

```
void FDynamicMeshToMeshDescription::Convert_NoAttributes(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

AST · строки 553–623

```
555 Вызывает MeshOut.Empty()
557 Объявляет — FMeshDescriptionBuilder Builder;
558 Вызывает Builder.SetMeshDescription(&MeshOut)
560 Вызывает Builder.SuspendMeshDescriptionIndexing()
561 Объявляет — constexpr int32 UVLayerIndex = 0;
562 Вызывает Builder.SetNumUVLayers(1)
563 Вызывает Builder.ReserveNewUVs(MeshIn->VertexCount(), UVLayerIndex)
565 Объявляет — bool bCopyGroupToPolyGroup = false;
566 Если (ConversionOptions.bSetPolyGroups && MeshIn->HasTriangleGroups())
568   Вызывает Builder.EnablePolyGroups()
569   Записывает в bCopyGroupToPolyGroup значение true
574 Объявляет — TArray<FVertexID> MapV;
575 Вызывает DynamicMeshToMeshDescriptionConversionHelper::ConvertVertices(*MeshIn, Builder, ConversionOptions.bConvertBackToNonManifold, MapV)
577 Объявляет — FPolygonGroupID AllGroupID = Builder.AppendPolygonGroup();
580 Объявляет — TMap<FIndex3i, FVertexInstanceID> InstanceList;
581 Объявляет — TMap<int32, FUVID> InstanceUVIDMap;
582 Перебор — for (int TriID : MeshIn->TriangleIndicesItr())
584   Объявляет — FIndex3i Triangle = MeshIn->GetTriangle(TriID);
585   Объявляет — FIndex3i UVTriangle(-1, -1, -1);
586   Объявляет — FIndex3i NormalTriangle = Triangle;
587   Объявляет — FVertexInstanceID InstanceTri[3];
588   Объявляет — FUVID UVIDs[3];
589   Цикл — for (int j = 0; j < 3; ++j)
591     Объявляет — FIndex3i InstanceElem(Triangle[j], UVTriangle[j], NormalTriangle[j]);
592     Если (InstanceList.Contains(InstanceElem) == false)
594       Объявляет — FVertexInstanceID NewInstanceID = Builder.AppendInstance(MapV[Triangle[j]]);
595       Вызывает InstanceList.Add(InstanceElem, NewInstanceID)
597       Объявляет — FVector Normal = MeshIn->HasVertexNormals() ? FVector(MeshIn->GetVertexNormal(Triangle[j])) : FVector::UpVector;
598       Вызывает Builder.SetInstanceNormal(NewInstanceID, Normal)
601       Объявляет — FVector2D UV = MeshIn->HasVertexUVs() ? FVector2D(MeshIn->GetVertexUV(Triangle[j])) : FVector2D::ZeroVector;
602       Объявляет — FUVID UVID = Builder.AppendUV(UV, UVLayerIndex);
605       Вызывает InstanceUVIDMap.Add(NewInstanceID.GetValue(), UVID)
607     Записывает в InstanceTri[j] значение InstanceList[InstanceElem]
608     Записывает в UVIDs[j] значение InstanceUVIDMap[InstanceTri[j].GetValue()]
611   Объявляет — FTriangleID NewTriangleID = Builder.AppendTriangle(InstanceTri[0], InstanceTri[1], InstanceTri[2], AllGroupID);
614   Вызывает Builder.AppendUVTriangle(NewTriangleID, UVIDs[0], UVIDs[1], UVIDs[2], UVLayerIndex)
616   Если (bCopyGroupToPolyGroup)
618     Вызывает Builder.SetPolyGroupID(NewTriangleID, MeshIn->GetTriangleGroup(TriID))
622 Вызывает Builder.ResumeMeshDescriptionIndexing()
```

<a id="sym-1463937"></a>

## FDynamicMeshToMeshDescription::Convert_SharedInstances

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 631 · function

```
void FDynamicMeshToMeshDescription::Convert_SharedInstances(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut)
```

AST · строки 631–797

```
633 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = MeshIn->HasAttributes() ? MeshIn->Attributes()->PrimaryNormals() : nullptr;
635 Вызывает MeshOut.Empty()
637 Объявляет — FMeshDescriptionBuilder Builder;
638 Вызывает Builder.SetMeshDescription(&MeshOut)
640 Объявляет — bool bCopyGroupToPolyGroup = false;
641 Если (ConversionOptions.bSetPolyGroups && MeshIn->HasTriangleGroups())
643   Вызывает Builder.EnablePolyGroups()
644   Записывает в bCopyGroupToPolyGroup значение true
648 Объявляет — TArray<FVertexID> MapV;
648 Вызывает MapV.SetNum(MeshIn->MaxVertexID())
649 Перебор — for (int VertID : MeshIn->VertexIndicesItr())
651   Записывает в MapV[VertID] значение Builder.AppendVertex((FVector)MeshIn->GetVertex(VertID))
655 Объявляет — FPolygonGroupID ZeroPolygonGroupID = Builder.AppendPolygonGroup();
658 Объявляет — const FDynamicMeshMaterialAttribute* MaterialIDAttrib = (MeshIn->HasAttributes() && MeshIn->Attributes()->HasMaterialID()) ? MeshIn->Attributes()->GetMaterialID() : nullptr;
663 Объявляет — int32 MaxPolygonGroupID = 0;
664 Если (MaterialIDAttrib)
666   Перебор — for (int TriID : MeshIn->TriangleIndicesItr())
668     Объявляет — int32 MaterialID;
669     Вызывает MaterialIDAttrib->GetValue(TriID, &MaterialID)
670     Если (MaterialIDToPolygroupIDMap.IsValidIndex(MaterialID))
672       Записывает в MaterialID значение MaterialIDToPolygroupIDMap[MaterialID]
674     Вызывает DynamicMeshToMeshDescriptionConversionHelper::ValidateMaterialID(MaterialID, ConversionOptions.MaxValidMaterialID)
675     Записывает в MaxPolygonGroupID значение FMath::Max(MaterialID, MaxPolygonGroupID)
677   Если (MaxPolygonGroupID == 0)
679     Записывает в MaterialIDAttrib значение nullptr
681   Иначе
683     Цикл — for (int k = 0; k < MaxPolygonGroupID; ++k)
685       Вызывает Builder.AppendPolygonGroup()
692 Операция — struct Tri { FVertexInstanceID V[3]; Tri() : V{ INDEX_NONE,INDEX_NONE,INDEX_NONE } {} }
699 Объявляет — TArray<Tri> TriVertInstances;
700 Вызывает TriVertInstances.SetNum(MeshIn->MaxTriangleID())
701 Объявляет — TArray<int32> KnownInstanceIDs;
702 Объявляет — int NumUVLayers = MeshIn->HasAttributes() ? MeshIn->Attributes()->NumUVLayers() : 0;
703 Вызывает Builder.SetNumUVLayers(NumUVLayers)
704 Объявляет — int KIItemLen = 1 + (NormalOverlay ? 1 : 0) + NumUVLayers;
705 Перебор — for (int VertID : MeshIn->VertexIndicesItr())
707   Вызывает KnownInstanceIDs.Reset()
708   Перебор — for (int TriID : MeshIn->VtxTrianglesItr(VertID))
710     Объявляет — FIndex3i Tri = MeshIn->GetTriangle(TriID);
711     Объявляет — int SubIdx = IndexUtil::FindTriIndex(VertID, Tri);
713     Объявляет — int32 FoundInstance = INDEX_NONE;
714     Цикл — for (int KIItemIdx = 0; KIItemIdx < KnownInstanceIDs.Num(); KIItemIdx += KIItemLen)
716       Объявляет — int KIItemInternalIdx = KIItemIdx;
718       Если (NormalOverlay && KnownInstanceIDs[KIItemInternalIdx++] != NormalOverlay->GetTriangle(TriID)[SubIdx])
720         Переходит к следующей итерации — continue;
723       Объявляет — bool FoundInUVs = true;
724       Цикл — for (int UVLayerIndex = 0; UVLayerIndex < NumUVLayers; UVLayerIndex++)
726         Объявляет — const FDynamicMeshUVOverlay* Overlay = MeshIn->Attributes()->GetUVLayer(UVLayerIndex);
727         Если (KnownInstanceIDs[KIItemInternalIdx++] != Overlay->GetTriangle(TriID)[SubIdx])
729           Записывает в FoundInUVs значение false
730           Выходит из ближайшего цикла или switch — break;
733       Если (!FoundInUVs)
735         Переходит к следующей итерации — continue;
738       Записывает в FoundInstance значение KnownInstanceIDs[KIItemInternalIdx++]
739       Вызывает check(KIItemInternalIdx == KIItemIdx + KIItemLen)
740       Выходит из ближайшего цикла или switch — break;
742     Если (FoundInstance == INDEX_NONE)
744       Объявляет — FVertexInstanceID NewInstanceID = Builder.AppendInstance(MapV[VertID]);
745       Если (NormalOverlay)
747         Объявляет — int ElID = NormalOverlay->GetTriangle(TriID)[SubIdx];
748         Вызывает KnownInstanceIDs.Add(int32(ElID))
749         Объявляет — FVector3f ElementNormal = ElID != -1 ? NormalOverlay->GetElement(ElID) : FVector3f::UnitZ();
750         Вызывает Builder.SetInstanceNormal(NewInstanceID, (FVector)ElementNormal)
752       Иначе
754         Вызывает Builder.SetInstanceNormal(NewInstanceID, FVector::UpVector)
756       Цикл — for (int UVLayerIndex = 0; UVLayerIndex < NumUVLayers; UVLayerIndex++)
758         Объявляет — const FDynamicMeshUVOverlay* Overlay = MeshIn->Attributes()->GetUVLayer(UVLayerIndex);
759         Объявляет — int ElID = Overlay->GetTriangle(TriID)[SubIdx];
760         Вызывает KnownInstanceIDs.Add(int32(ElID))
762         Объявляет — FVector2f ElementUV = ElID != -1 ? Overlay->GetElement(ElID) : FVector2f::Zero();
763         Вызывает Builder.SetInstanceUV(NewInstanceID, (FVector2D)ElementUV, UVLayerIndex)
765       Записывает в FoundInstance значение NewInstanceID.GetValue()
766       Вызывает KnownInstanceIDs.Add(FoundInstance)
768     Записывает в TriVertInstances[TriID].V[SubIdx] значение FVertexInstanceID(FoundInstance)
773 Перебор — for (int TriID : MeshIn->TriangleIndicesItr())
776   Объявляет — FPolygonGroupID UsePolygonGroupID = ZeroPolygonGroupID;
777   Если (MaterialIDAttrib)
779     Объявляет — int32 MaterialID;
780     Вызывает MaterialIDAttrib->GetValue(TriID, &MaterialID)
781     Если (MaterialIDToPolygroupIDMap.IsValidIndex(MaterialID))
783       Записывает в MaterialID значение MaterialIDToPolygroupIDMap[MaterialID]
785     Записывает в MaterialID значение FMath::Max(0, MaterialID)
786     Вызывает DynamicMeshToMeshDescriptionConversionHelper::ValidateMaterialID(MaterialID, ConversionOptions.MaxValidMaterialID)
787     Записывает в UsePolygonGroupID значение FPolygonGroupID(MaterialID)
790   Объявляет — FTriangleID NewTriangleID = Builder.AppendTriangle(TriVertInstances[TriID].V[0], TriVertInstances[TriID].V[1], TriVertInstances[TriID].V[2], UsePolygonGroupID);
792   Если (bCopyGroupToPolyGroup)
794     Вызывает Builder.SetPolyGroupID(NewTriangleID, MeshIn->GetTriangleGroup(TriID))
```

<a id="sym-1463938"></a>

## FDynamicMeshToMeshDescription::Convert_SharedInstances::Tri::Tri

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 696 · function

```
FDynamicMeshToMeshDescription::Convert_SharedInstances::Tri::Tri()
```

AST · строки 696–697

```
696 Инициализирует — : V{ INDEX_NONE,INDEX_NONE,INDEX_NONE }
697 Пустое тело функции.
```

<a id="sym-1463939"></a>

## FDynamicMeshToMeshDescription::Convert_NoSharedInstances

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 802 · function

```
void FDynamicMeshToMeshDescription::Convert_NoSharedInstances(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,bool bCopyTangents)
```

AST · строки 802–1251

```
805 Объявляет — const bool bHasAttributes = MeshIn->HasAttributes();
808 Объявляет — const FDynamicMeshMaterialAttribute* MaterialIDAttrib = (bHasAttributes && MeshIn->Attributes()->HasMaterialID()) ? MeshIn->Attributes()->GetMaterialID() : nullptr;
811 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = bHasAttributes ? MeshIn->Attributes()->PrimaryNormals() : nullptr;
812 Объявляет — const FDynamicMeshNormalOverlay* TangentOverlay = bHasAttributes ? MeshIn->Attributes()->PrimaryTangents() : nullptr;
813 Объявляет — const FDynamicMeshNormalOverlay* BiTangentOverlay = bHasAttributes ? MeshIn->Attributes()->PrimaryBiTangents() : nullptr;
814 Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = bHasAttributes ? MeshIn->Attributes()->PrimaryColors() : nullptr;
816 Объявляет — const int32 NumUVLayers = bHasAttributes ? MeshIn->Attributes()->NumUVLayers() : 0;
818 Объявляет — const bool bHasBones = bHasAttributes && MeshIn->Attributes()->HasBones();
819 Объявляет — const FDynamicMeshBoneNameAttribute* BoneNames = bHasBones ? MeshIn->Attributes()->GetBoneNames() : nullptr;
820 Объявляет — const FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = bHasBones ? MeshIn->Attributes()->GetBoneParentIndices() : nullptr;
821 Объявляет — const FDynamicMeshBonePoseAttribute* BonePoses = bHasBones ? MeshIn->Attributes()->GetBonePoses() : nullptr;
822 Объявляет — const FDynamicMeshBoneColorAttribute* BoneColors = bHasBones ? MeshIn->Attributes()->GetBoneColors() : nullptr;
824 Объявляет — const bool bHasSkinWeightsAttributes = bHasAttributes && !MeshIn->Attributes()->GetSkinWeightsAttributes().IsEmpty();
825 Объявляет — const bool bHasMorphTargetAttributes = bHasAttributes && !MeshIn->Attributes()->GetMorphTargetAttributes().IsEmpty();
828 Объявляет — TArray<const FDynamicMeshUVOverlay*> UVLayers;
829 Цикл — for (int32 k = 0; k < NumUVLayers; ++k)
831   Вызывает UVLayers.Add(MeshIn->Attributes()->GetUVLayer(k))
835 Вызывает MeshOut.Empty()
837 Объявляет — FMeshDescriptionBuilder Builder;
838 Вызывает Builder.SetMeshDescription(&MeshOut)
841 Если (ConversionOptions.bSetHardEdgesFromNormalSeams && NormalOverlay)
843   Объявляет — FStaticMeshAttributes MeshOutAttributes(MeshOut);
844   Вызывает MeshOutAttributes.Register()
847 Объявляет — bool bCopyGroupToPolyGroup = false;
848 Если (ConversionOptions.bSetPolyGroups && MeshIn->HasTriangleGroups())
850   Вызывает Builder.EnablePolyGroups()
851   Записывает в bCopyGroupToPolyGroup значение true
855 Если (bHasBones || bHasSkinWeightsAttributes)
857   Объявляет — FSkeletalMeshAttributes MeshOutAttributes(MeshOut);
858   Вызывает MeshOutAttributes.Register()
859   Вызывает MeshOutAttributes.RegisterColorAttribute()
863   Вызывает MeshOutAttributes.UnregisterImportPointIndexAttribute()
866 Если (bHasBones)
868   Объявляет — FSkeletalMeshAttributes MeshOutAttributes(MeshOut);
869   Вызывает checkSlow(MeshOutAttributes.HasBones())
873   Объявляет — const int32 NumBones = MeshIn->Attributes()->GetNumBones();
875   Вызывает MeshOutAttributes.BoneAttributes()
876   Вызывает MeshOutAttributes.ReserveNewBones(NumBones)
878   Цикл — for (int Idx = 0; Idx < NumBones; ++Idx)
880     Объявляет — const FBoneID BoneID = MeshOutAttributes.CreateBone();
881     Вызывает MeshOutAttributes.GetBoneNames().Set(BoneID, BoneNames->GetValue(Idx))
882     Вызывает MeshOutAttributes.GetBoneParentIndices().Set(BoneID, BoneParentIndices->GetValue(Idx))
883     Вызывает MeshOutAttributes.GetBonePoses().Set(BoneID, BonePoses->GetValue(Idx))
884     Вызывает MeshOutAttributes.GetBoneColors().Set(BoneID, BoneColors->GetValue(Idx))
888 Объявляет — TMap<FName, FSkinWeightsVertexAttributesRef> VertexBoneWeightsMap;
889 Если (bHasSkinWeightsAttributes)
891   Объявляет — FSkeletalMeshAttributes MeshOutAttributes(MeshOut);
893   Перебор — for (const FName Name : MeshOutAttributes.GetSkinWeightProfileNames())
895     Вызывает MeshOutAttributes.UnregisterSkinWeightAttribute(Name)
898   Перебор — for (const TTuple<FName, TUniquePtr<FDynamicMeshVertexSkinWeightsAttribute>>& AttributeInfo: MeshIn->Attributes()->GetSkinWeightsAttributes())
900     Объявляет — FName ProfileName = AttributeInfo.Key;
902     Вызывает MeshOutAttributes.RegisterSkinWeightAttribute(ProfileName)
903     Вызывает VertexBoneWeightsMap.Add(ProfileName, MeshOutAttributes.GetVertexSkinWeights(ProfileName))
907 Объявляет — TMap<FName, TVertexAttributesRef<FVector3f>> MorphTargetsMap;
908 Если (bHasMorphTargetAttributes)
910   Объявляет — FSkeletalMeshAttributes MeshOutAttributes(MeshOut);
912   Перебор — for (const FName Name : MeshOutAttributes.GetMorphTargetNames())
914     Вызывает MeshOutAttributes.UnregisterMorphTargetAttribute(Name)
917   Перебор — for (const TTuple<FName, TUniquePtr<FDynamicMeshMorphTargetAttribute>>& AttributeInfo: MeshIn->Attributes()->GetMorphTargetAttributes())
919     Объявляет — FName MorphTargetName = AttributeInfo.Key;
921     Вызывает MeshOutAttributes.RegisterMorphTargetAttribute(MorphTargetName, false)
922     Вызывает MorphTargetsMap.Add(MorphTargetName, MeshOutAttributes.GetVertexMorphPositionDelta(MorphTargetName))
927 Объявляет — bool bCopyInstanceColors = (ColorOverlay != nullptr);
930 Вызывает Builder.SuspendMeshDescriptionIndexing()
934 Объявляет — TArray<FVertexID> MapV;
935 Вызывает DynamicMeshToMeshDescriptionConversionHelper::ConvertVertices(*MeshIn, Builder, ConversionOptions.bConvertBackToNonManifold, MapV)
938 Вызывает Builder.SetNumUVLayers(NumUVLayers)
940 Объявляет — TArray<TArray<FUVID>> MapUVArray;
940 Вызывает MapUVArray.SetNum(NumUVLayers)
941 Объявляет — TArray<FUVID> UnsetUVIDs;
941 Вызывает UnsetUVIDs.Init(INDEX_NONE, NumUVLayers)
942 Цикл — for (int32 k = 0; k < NumUVLayers; ++k)
944   Объявляет — const FDynamicMeshUVOverlay* UVOverlay = UVLayers[k];
945   Объявляет — TArray<FUVID>& MapUV = MapUVArray[k];
947   Вызывает MapUV.SetNum(UVOverlay->MaxElementID())
948   Вызывает Builder.ReserveNewUVs(UVOverlay->ElementCount(), k)
950   Перебор — for (int32 ElementID : UVOverlay->ElementIndicesItr())
952     Объявляет — const FVector2D UVvalue = (FVector2D)UVOverlay->GetElement(ElementID);
953     Записывает в MapUV[ElementID] значение Builder.AppendUV(UVvalue, k)
958 Объявляет — FPolygonGroupID ZeroPolygonGroupID = Builder.AppendPolygonGroup();
964 Объявляет — const bool bCopyFullTangentSpace = bCopyTangents && (NormalOverlay != nullptr && TangentOverlay != nullptr && BiTangentOverlay != nullptr);
966 Объявляет — TFunction<void(int TriID, FVertexInstanceID TriVertInstances[3])> TangetSpaceInstanceSetter;
967 Если (bCopyFullTangentSpace)
969   Записывает в TangetSpaceInstanceSetter значение [NormalOverlay, TangentOverlay, BiTangentOverlay, &Builder](int TriID, FVertexInstanceID TriVertInstances[3]) { FIndex3i NormalTri = NormalOverlay->GetTriangle(TriID); FIndex3i TangentTri = TangentOverlay->GetTriangle(TriID); FIndex3i BiTangentTri = BiTangentOverlay->GetTriangle(TriID); for (int32 j = 0; j < 3; ++j) { const FVertexInstanceID CornerInstanceID = TriVertInstances[j]; const FVector3f TriVertNormal = (NormalOverlay->IsElement(NormalTri[j])) ? NormalOverlay->GetElement(NormalTri[j]) : FVector3f(FVector::UpVector); const FVector3f TriVertTangent = (TangentOverlay->IsElement(TangentTri[j])) ? TangentOverlay->GetElement(TangentTri[j]) : FVector3f(FVector::ForwardVector); const FVector3f TriVertBiTangent = (BiTangentOverlay->IsElement(BiTangentTri[j])) ? BiTangentOverlay->GetElement(BiTangentTri[j]) : FVector3f(FVector::RightVector); // infer sign float BiTangentSign = VectorUtil::BitangentSign(TriVertNormal, TriVertTangent, TriVertBiTangent); // set the tangent space Builder.SetInstanceTangentSpace(CornerInstanceID, (FVector)TriVertNormal, (FVector)TriVertTangent, BiTangentSign); } }
992 Иначе
992   Если (NormalOverlay != nullptr)
994     Записывает в TangetSpaceInstanceSetter значение [NormalOverlay, &Builder](int TriID, FVertexInstanceID TriVertInstances[3]) { FIndex3i NormalTri = NormalOverlay->GetTriangle(TriID); for (int32 j = 0; j < 3; ++j) { FVertexInstanceID CornerInstanceID = TriVertInstances[j]; FVector TriVertNormal = (NormalOverlay->IsElement(NormalTri[j])) ? (FVector)NormalOverlay->GetElement(NormalTri[j]) : FVector::UpVector; Builder.SetInstanceNormal(CornerInstanceID, TriVertNormal); } }
1005   Иначе
1007     Записывает в TangetSpaceInstanceSetter значение [](int TriID, FVertexInstanceID TriVertInstances[3]){ return;}
1009 Объявляет — TFunction<void(int TriID, FVertexInstanceID TriVertInstances[3])> ColorInstanceSetter;
1010 Если (bCopyInstanceColors)
1012   Записывает в ColorInstanceSetter значение [this, ColorOverlay, &Builder](int TriID, FVertexInstanceID TriVertInstances[3]) { FIndex3i ColorTri = ColorOverlay->GetTriangle(TriID); for (int32 j = 0; j < 3; ++j) { FVector4f DstColor(1,1,1,1); const FVertexInstanceID CornerInstanceID = TriVertInstances[j]; if (ColorOverlay->IsElement(ColorTri[j])) { FVector4f TriVertColor4 = ColorOverlay->GetElement(ColorTri[j]); ApplyVertexColorTransform(TriVertColor4); DstColor = FVector4f(TriVertColor4.X, TriVertColor4.Y, TriVertColor4.Z, TriVertColor4.W); } Builder.SetInstanceColor(CornerInstanceID, DstColor); } }
1029 Иначе
1031   Записывает в ColorInstanceSetter значение [](int TriID, FVertexInstanceID TriVertInstances[3]) { return; }
1035 Объявляет — int32 MaxPolygonGroupID = 0;
1036 Если (MaterialIDAttrib)
1038   Перебор — for (int TriID : MeshIn->TriangleIndicesItr())
1040     Объявляет — int32 MaterialID;
1041     Вызывает MaterialIDAttrib->GetValue(TriID, &MaterialID)
1042     Если (MaterialIDToPolygroupIDMap.IsValidIndex(MaterialID))
1044       Записывает в MaterialID значение MaterialIDToPolygroupIDMap[MaterialID]
1046     Вызывает DynamicMeshToMeshDescriptionConversionHelper::ValidateMaterialID(MaterialID, ConversionOptions.MaxValidMaterialID)
1047     Записывает в MaxPolygonGroupID значение FMath::Max(MaterialID, MaxPolygonGroupID)
1049   Если (MaxPolygonGroupID == 0)
1051     Записывает в MaterialIDAttrib значение nullptr
1053   Иначе
1055     Цикл — for (int k = 0; k < MaxPolygonGroupID; ++k)
1057       Вызывает Builder.AppendPolygonGroup()
1064 Объявляет — TArray<FIndex3i> UVTris;
1065 Вызывает UVTris.SetNum(NumUVLayers)
1067 Объявляет — TArray<FTriangleID> IndexToTriangleIDMap;
1068 Вызывает IndexToTriangleIDMap.SetNum(MeshIn->MaxTriangleID())
1070 Перебор — for (int TriID : MeshIn->TriangleIndicesItr())
1072   Объявляет — FIndex3i Triangle = MeshIn->GetTriangle(TriID);
1075   Объявляет — FVertexInstanceID TriVertInstances[3];
1076   Цикл — for (int32 j = 0; j < 3; ++j)
1078     Объявляет — const FVertexID TriVertex = MapV[Triangle[j]];
1079     Записывает в TriVertInstances[j] значение Builder.AppendInstance(TriVertex)
1084   Объявляет — FPolygonGroupID UsePolygonGroupID = ZeroPolygonGroupID;
1085   Если (MaterialIDAttrib)
1087     Объявляет — int32 MaterialID;
1088     Вызывает MaterialIDAttrib->GetValue(TriID, &MaterialID)
1089     Если (MaterialIDToPolygroupIDMap.IsValidIndex(MaterialID))
1091       Записывает в MaterialID значение MaterialIDToPolygroupIDMap[MaterialID]
1093     Записывает в MaterialID значение FMath::Max(0, MaterialID)
1094     Вызывает DynamicMeshToMeshDescriptionConversionHelper::ValidateMaterialID(MaterialID, ConversionOptions.MaxValidMaterialID)
1095     Записывает в UsePolygonGroupID значение FPolygonGroupID(MaterialID)
1099   Объявляет — FTriangleID NewTriangleID = Builder.AppendTriangle(TriVertInstances[0], TriVertInstances[1], TriVertInstances[2], UsePolygonGroupID);
1100   Записывает в IndexToTriangleIDMap[TriID] значение NewTriangleID
1103   Цикл — for (int32 k = 0; k < NumUVLayers; ++k)
1105     Объявляет — FUVID UVIDs[3] = {FUVID(-1), FUVID(-1), FUVID(-1)};
1108     Если (!UVLayers[k]->IsSetTriangle(TriID))
1110       Если (UnsetUVIDs[k].GetValue() == INDEX_NONE)
1112         Записывает в UnsetUVIDs[k] значение Builder.AppendUV(FVector2D::ZeroVector, k)
1114       Цикл — for (int32 j = 0; j < 3; ++j)
1116         Записывает в UVIDs[j] значение UnsetUVIDs[k]
1119     Иначе
1121       Объявляет — const TArray<FUVID>& MapUV = MapUVArray[k];
1124       Объявляет — FIndex3i UVTri = UVLayers[k]->GetTriangle(TriID);
1127       Цикл — for (int32 j = 0; j < 3; ++j)
1129         Записывает в UVIDs[j] значение MapUV[ UVTri[j] ]
1134     Вызывает Builder.AppendUVTriangle(NewTriangleID, UVIDs[0], UVIDs[1], UVIDs[2], k)
1142   Вызывает TangetSpaceInstanceSetter(TriID, TriVertInstances)
1146   Вызывает ColorInstanceSetter(TriID, TriVertInstances)
1149   Если (bCopyGroupToPolyGroup)
1151     Вызывает Builder.SetPolyGroupID(NewTriangleID, MeshIn->GetTriangleGroup(TriID))
1156 Вызывает ConvertPolygroupLayers(MeshIn, MeshOut, IndexToTriangleIDMap)
1159 Вызывает ConvertWeightLayers(MeshIn, MeshOut, MapV)
1162 Вызывает ConvertTriangleAttributes(MeshIn, MeshOut, IndexToTriangleIDMap)
1165 Если (ConversionOptions.bSetHardEdgesFromNormalSeams && NormalOverlay)
1167   Объявляет — FStaticMeshAttributes MeshOutAttributes(MeshOut);
1168   Объявляет — TEdgeAttributesRef<bool> EdgeHardness = MeshOutAttributes.GetEdgeHardnesses();
1171   Объявляет — TArray<bool> MeshSeamEdges;
1172   Вызывает MeshSeamEdges.SetNumZeroed(MeshIn->MaxEdgeID())
1173   Вызывает ParallelFor(MeshIn->MaxEdgeID(), [&MeshIn, &NormalOverlay, &MeshSeamEdges](int32 EID) { if (MeshIn->IsEdge(EID)) { MeshSeamEdges[EID] = NormalOverlay->IsSeamEdge(EID); } })
1183   Цикл — for (int32 EID = 0; EID < MeshSeamEdges.Num(); ++EID)
1185     Если (MeshSeamEdges[EID])
1187       Объявляет — int32 MeshInTID = MeshIn->GetEdgeT(EID).A;
1188       Объявляет — int32 EdgeTriSubIdx = MeshIn->GetTriEdges(MeshInTID).IndexOf(EID);
1189       Если (!ensure(EdgeTriSubIdx != IndexConstants::InvalidID))
1191         Переходит к следующей итерации — continue;
1194       Объявляет — FTriangleID MeshOutTID = IndexToTriangleIDMap[MeshInTID];
1195       Объявляет — TArrayView<FEdgeID> OutTriEdges = MeshOut.GetTriangleEdges(MeshOutTID);
1196       Если (!ensure(OutTriEdges.IsValidIndex(EdgeTriSubIdx)))
1198         Переходит к следующей итерации — continue;
1200       Записывает в EdgeHardness[OutTriEdges[EdgeTriSubIdx]] значение true
1207 Если (bHasSkinWeightsAttributes)
1209   Перебор — for (const TTuple<FName, TUniquePtr<FDynamicMeshVertexSkinWeightsAttribute>>& AttributeInfo: MeshIn->Attributes()->GetSkinWeightsAttributes())
1211     Объявляет — FName ProfileName = AttributeInfo.Key;
1213     Объявляет — FSkinWeightsVertexAttributesRef& VertexBoneWeights = VertexBoneWeightsMap[ProfileName];
1215     Объявляет — const FDynamicMeshVertexSkinWeightsAttribute *MeshSkinWeights = AttributeInfo.Value.Get();
1216     Цикл — for (int32 VertexIndex = 0; VertexIndex < MapV.Num(); VertexIndex++)
1218       Если (const FVertexID VertexID = MapV[VertexIndex]; VertexID != INDEX_NONE)
1220         Объявляет — UE::AnimationCore::FBoneWeights BW;
1221         Вызывает MeshSkinWeights->GetValue(VertexIndex, BW)
1222         Вызывает VertexBoneWeights.Set(VertexID, BW)
1228 Если (bHasMorphTargetAttributes)
1230   Перебор — for (const TTuple<FName, TUniquePtr<FDynamicMeshMorphTargetAttribute>>& AttributeInfo: MeshIn->Attributes()->GetMorphTargetAttributes())
1232     Объявляет — FName ProfileName = AttributeInfo.Key;
1234     Объявляет — TVertexAttributesRef<FVector3f>& MeshDescMorphTarget = MorphTargetsMap[ProfileName];
1236     Объявляет — const FDynamicMeshMorphTargetAttribute* DynaMeshMorphTarget = AttributeInfo.Value.Get();
1238     Цикл — for (int32 VertexIndex = 0; VertexIndex < MapV.Num(); VertexIndex++)
1240       Если (const FVertexID VertexID = MapV[VertexIndex]; VertexID != INDEX_NONE)
1242         Объявляет — FVector3f Offset;
1243         Вызывает DynaMeshMorphTarget->GetValue(VertexIndex, Offset)
1244         Вызывает MeshDescMorphTarget.Set(VertexID, Offset)
1250 Вызывает Builder.ResumeMeshDescriptionIndexing()
```

<a id="sym-1463940"></a>

## FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0302

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 970 · function

```
FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0302(int TriID, FVertexInstanceID TriVertInstances[3])
```

Лямбда AST · строки 970–990

```
969 Захват лямбды — [NormalOverlay, TangentOverlay, BiTangentOverlay, &Builder]
971 Объявляет — FIndex3i NormalTri = NormalOverlay->GetTriangle(TriID);
972 Объявляет — FIndex3i TangentTri = TangentOverlay->GetTriangle(TriID);
973 Объявляет — FIndex3i BiTangentTri = BiTangentOverlay->GetTriangle(TriID);
975 Цикл — for (int32 j = 0; j < 3; ++j)
977   Объявляет — const FVertexInstanceID CornerInstanceID = TriVertInstances[j];
979   Объявляет — const FVector3f TriVertNormal = (NormalOverlay->IsElement(NormalTri[j])) ? NormalOverlay->GetElement(NormalTri[j]) : FVector3f(FVector::UpVector);
980   Объявляет — const FVector3f TriVertTangent = (TangentOverlay->IsElement(TangentTri[j])) ? TangentOverlay->GetElement(TangentTri[j]) : FVector3f(FVector::ForwardVector);
981   Объявляет — const FVector3f TriVertBiTangent = (BiTangentOverlay->IsElement(BiTangentTri[j])) ? BiTangentOverlay->GetElement(BiTangentTri[j]) : FVector3f(FVector::RightVector);
984   Объявляет — float BiTangentSign = VectorUtil::BitangentSign(TriVertNormal, TriVertTangent, TriVertBiTangent);
987   Вызывает Builder.SetInstanceTangentSpace(CornerInstanceID, (FVector)TriVertNormal, (FVector)TriVertTangent, BiTangentSign)
```

<a id="sym-1463941"></a>

## FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0402

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 995 · function

```
FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0402(int TriID, FVertexInstanceID TriVertInstances[3])
```

Лямбда AST · строки 995–1003

```
994 Захват лямбды — [NormalOverlay, &Builder]
996 Объявляет — FIndex3i NormalTri = NormalOverlay->GetTriangle(TriID);
997 Цикл — for (int32 j = 0; j < 3; ++j)
999   Объявляет — FVertexInstanceID CornerInstanceID = TriVertInstances[j];
1000   Объявляет — FVector TriVertNormal = (NormalOverlay->IsElement(NormalTri[j])) ? (FVector)NormalOverlay->GetElement(NormalTri[j]) : FVector::UpVector;
1001   Вызывает Builder.SetInstanceNormal(CornerInstanceID, TriVertNormal)
```

<a id="sym-1463942"></a>

## FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0502

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1007 · function

```
FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0502(int TriID, FVertexInstanceID TriVertInstances[3])
```

Лямбда AST · строки 1007–1007

```
1007 Захват лямбды — []
1007 Завершает вызов без значения
```

<a id="sym-1463943"></a>

## FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0602

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1013 · function

```
FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0602(int TriID, FVertexInstanceID TriVertInstances[3])
```

Лямбда AST · строки 1013–1027

```
1012 Захват лямбды — [this, ColorOverlay, &Builder]
1014 Объявляет — FIndex3i ColorTri = ColorOverlay->GetTriangle(TriID);
1015 Цикл — for (int32 j = 0; j < 3; ++j)
1017   Объявляет — FVector4f DstColor(1,1,1,1);
1018   Объявляет — const FVertexInstanceID CornerInstanceID = TriVertInstances[j];
1019   Если (ColorOverlay->IsElement(ColorTri[j]))
1021     Объявляет — FVector4f TriVertColor4 = ColorOverlay->GetElement(ColorTri[j]);
1022     Вызывает ApplyVertexColorTransform(TriVertColor4)
1023     Записывает в DstColor значение FVector4f(TriVertColor4.X, TriVertColor4.Y, TriVertColor4.Z, TriVertColor4.W)
1025   Вызывает Builder.SetInstanceColor(CornerInstanceID, DstColor)
```

<a id="sym-1463944"></a>

## FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0702

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1031 · function

```
FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0702(int TriID, FVertexInstanceID TriVertInstances[3])
```

Лямбда AST · строки 1031–1031

```
1031 Захват лямбды — []
1031 Завершает вызов без значения
```

<a id="sym-1463945"></a>

## FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0802

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1174 · function

```
FDynamicMeshToMeshDescription::Convert_NoSharedInstances::__anon0bf6a83b0802(int32 EID)
```

Лямбда AST · строки 1174–1179

```
1173 Захват лямбды — [&MeshIn, &NormalOverlay, &MeshSeamEdges]
1175 Если (MeshIn->IsEdge(EID))
1177   Записывает в MeshSeamEdges[EID] значение NormalOverlay->IsSeamEdge(EID)
```

<a id="sym-1463946"></a>

## FDynamicMeshToMeshDescription::ConvertPolygroupLayers

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1254 · function

```
void FDynamicMeshToMeshDescription::ConvertPolygroupLayers(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,const TArray<FTriangleID> & IndexToTriangleIDMap)
```

AST · строки 1254–1324

```
1256 Объявляет — TAttributesSet<FTriangleID>& TriAttribsSet = MeshOut.TriangleAttributes();
1258 Объявляет — TSet<FName> SourceLayerNames;
1259 Объявляет — const int32 NumPolygroupLayers = MeshIn->Attributes() ? MeshIn->Attributes()->NumPolygroupLayers() : 0;
1260 Цикл — for (int32 li = 0; li < NumPolygroupLayers; ++li)
1262   Объявляет — const FName LayerName = MeshIn->Attributes()->GetPolygroupLayer(li)->GetName();
1263   Если (LayerName != NAME_None)
1265     Вызывает SourceLayerNames.Add(LayerName)
1271 Объявляет — const TAttributesSet<FTriangleID>& ConstTriAttribsSet = TriAttribsSet;
1272 Объявляет — TArray<FName> AttributesToUnregister;
1273 Вызывает ConstTriAttribsSet.ForEachByType<int32>([&AttributesToUnregister, &SourceLayerNames](const FName AttributeName, TTriangleAttributesConstRef<int32>) { if (!FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName) && !SourceLayerNames.Contains(AttributeName)) { AttributesToUnregister.Add(AttributeName); } })
1280 Перебор — for (const FName AttributeName : AttributesToUnregister)
1282   Вызывает TriAttribsSet.UnregisterAttribute(AttributeName)
1286 Объявляет — TSet<FName> UniqueNames;
1287 Объявляет — int32 UniqueIDGenerator = 0;
1288 Цикл — for (int32 li = 0; li < NumPolygroupLayers; ++li)
1290   Объявляет — const FDynamicMeshPolygroupAttribute* Polygroups = MeshIn->Attributes()->GetPolygroupLayer(li);
1291   Объявляет — FName LayerName = Polygroups->GetName();
1292   Цикл с условием — while (LayerName == NAME_None || UniqueNames.Contains(LayerName))
1294     Объявляет — FString BaseName = (Polygroups->GetName() == NAME_None) ? TEXT("Groups") : LayerName.ToString();
1295     Записывает в LayerName значение FName( FString::Printf(TEXT("%s_%d"), *BaseName, UniqueIDGenerator++) )
1297   Вызывает UniqueNames.Add(LayerName)
1300   Объявляет — TTriangleAttributesRef<int32> Attribute;
1301   Если (TriAttribsSet.HasAttribute(LayerName))
1303     Записывает в Attribute значение TriAttribsSet.GetAttributesRef<int32>(LayerName)
1305   Иначе
1307     Вызывает TriAttribsSet.RegisterAttribute<int32>(LayerName, 1, 0, EMeshAttributeFlags::AutoGenerated)
1308     Записывает в Attribute значение TriAttribsSet.GetAttributesRef<int32>(LayerName)
1310   Если (ensure(Attribute.IsValid()))
1312     Перебор — for (int32 tid : MeshIn->TriangleIndicesItr())
1314       Объявляет — FTriangleID TriangleID = IndexToTriangleIDMap[tid];
1315       Объявляет — int32 GroupID = Polygroups->GetValue(tid);
1316       Вызывает Attribute.Set(TriangleID, GroupID)
1319   Иначе
1321     Вызывает UE_LOGF(LogTemp, Warning, "FDynamicMeshToMeshDescription::ConvertPolygroupLayers - could not create attribute named %ls", *LayerName.ToString())
```

<a id="sym-1463947"></a>

## FDynamicMeshToMeshDescription::ConvertPolygroupLayers::__anon0bf6a83b0902

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1274 · function

```
FDynamicMeshToMeshDescription::ConvertPolygroupLayers::__anon0bf6a83b0902(const FName AttributeName, TTriangleAttributesConstRef<int32>)
```

Лямбда AST · строки 1274–1279

```
1273 Захват лямбды — [&AttributesToUnregister, &SourceLayerNames]
1275 Если (!FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName) && !SourceLayerNames.Contains(AttributeName))
1277   Вызывает AttributesToUnregister.Add(AttributeName)
```

<a id="sym-1463948"></a>

## FDynamicMeshToMeshDescription::ConvertWeightLayers

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1327 · function

```
void FDynamicMeshToMeshDescription::ConvertWeightLayers(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,const TArray<FVertexID> & IndexToVertexIDMap)
```

AST · строки 1327–1398

```
1329 Объявляет — TAttributesSet<FVertexID>& VertexAttribsSet = MeshOut.VertexAttributes();
1331 Объявляет — TSet<FName> SourceLayerNames;
1332 Объявляет — const int32 NumWeightLayers = MeshIn->Attributes() ? MeshIn->Attributes()->NumWeightLayers() : 0;
1333 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumWeightLayers; ++LayerIndex)
1335   Объявляет — const FName LayerName = MeshIn->Attributes()->GetWeightLayer(LayerIndex)->GetName();
1336   Если (LayerName != NAME_None)
1338     Вызывает SourceLayerNames.Add(LayerName)
1344 Объявляет — const TAttributesSet<FVertexID>& ConstVertexAttribsSet = VertexAttribsSet;
1345 Объявляет — TArray<FName> AttributesToUnregister;
1346 Вызывает ConstVertexAttribsSet.ForEachByType<float>([&AttributesToUnregister, &SourceLayerNames](const FName AttributeName, TVertexAttributesConstRef<float>) { if (!FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName) && !SourceLayerNames.Contains(AttributeName)) { AttributesToUnregister.Add(AttributeName); } })
1353 Перебор — for (const FName AttributeName : AttributesToUnregister)
1355   Вызывает VertexAttribsSet.UnregisterAttribute(AttributeName)
1359 Объявляет — TSet<FName> UniqueNames;
1360 Объявляет — int32 UniqueIDGenerator = 0;
1361 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumWeightLayers; ++LayerIndex)
1363   Объявляет — const FDynamicMeshWeightAttribute* Weights = MeshIn->Attributes()->GetWeightLayer(LayerIndex);
1364   Объявляет — FName LayerName = Weights->GetName();
1365   Цикл с условием — while (LayerName == NAME_None || UniqueNames.Contains(LayerName))
1367     Объявляет — FString BaseName = (Weights->GetName() == NAME_None) ? TEXT("Weights") : LayerName.ToString();
1368     Записывает в LayerName значение FName( FString::Printf(TEXT("%s_%d"), *BaseName, UniqueIDGenerator++) )
1370   Вызывает UniqueNames.Add(LayerName)
1373   Объявляет — TVertexAttributesRef<float> Attribute;
1374   Если (VertexAttribsSet.HasAttribute(LayerName))
1376     Записывает в Attribute значение VertexAttribsSet.GetAttributesRef<float>(LayerName)
1378   Иначе
1380     Вызывает VertexAttribsSet.RegisterAttribute<float>(LayerName, 1, 0, EMeshAttributeFlags::AutoGenerated)
1381     Записывает в Attribute значение VertexAttribsSet.GetAttributesRef<float>(LayerName)
1383   Если (ensure(Attribute.IsValid()))
1385     Перебор — for (int32 InVertexID : MeshIn->VertexIndicesItr())
1387       Объявляет — FVertexID OutVertexID = IndexToVertexIDMap[InVertexID];
1388       Объявляет — float Value;
1389       Вызывает Weights->GetValue(InVertexID, &Value)
1390       Вызывает Attribute.Set(OutVertexID, Value)
1393   Иначе
1395     Вызывает UE_LOGF(LogTemp, Warning, "FDynamicMeshToMeshDescription::ConvertWeightLayers - could not create attribute named %ls", *LayerName.ToString())
```

<a id="sym-1463949"></a>

## FDynamicMeshToMeshDescription::ConvertWeightLayers::__anon0bf6a83b0a02

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1347 · function

```
FDynamicMeshToMeshDescription::ConvertWeightLayers::__anon0bf6a83b0a02(const FName AttributeName, TVertexAttributesConstRef<float>)
```

Лямбда AST · строки 1347–1352

```
1346 Захват лямбды — [&AttributesToUnregister, &SourceLayerNames]
1348 Если (!FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName) && !SourceLayerNames.Contains(AttributeName))
1350   Вызывает AttributesToUnregister.Add(AttributeName)
```

<a id="sym-1463950"></a>

## DynamicMeshToMeshDescriptionConversionHelper::GetTriangleAttribute

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1403 · function

```
TTriangleAttributesRef<AttributeType> DynamicMeshToMeshDescriptionConversionHelper::GetTriangleAttribute(TAttributesSet<FTriangleID> & TriAttribsSet,const FName AttrName,const AttributeType Default)
```

AST · строки 1403–1426

```
1405 Объявляет — TTriangleAttributesRef<AttributeType> InvalidAttribute;
1407 Если (TriAttribsSet.HasAttributeOfType<AttributeType>(AttrName))
1409   Объявляет — TTriangleAttributesRef<AttributeType> ExistingAttribute = TriAttribsSet.GetAttributesRef<AttributeType>(AttrName);
1410   Если (ExistingAttribute.GetNumChannels() == 1)
1412     Возвращает ExistingAttribute
1415 Иначе
1415   Если (TriAttribsSet.HasAttribute(AttrName))
1417     Возвращает InvalidAttribute
1419   Иначе
1421     Вызывает TriAttribsSet.RegisterAttribute<AttributeType>(AttrName, 1, Default, EMeshAttributeFlags::AutoGenerated)
1422     Возвращает TriAttribsSet.GetAttributesRef<AttributeType>(AttrName)
1425 Возвращает InvalidAttribute
```

<a id="sym-1463951"></a>

## FDynamicMeshToMeshDescription::ConvertTriangleAttributes

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1429 · function

```
void FDynamicMeshToMeshDescription::ConvertTriangleAttributes(const FDynamicMesh3 * MeshIn,FMeshDescription & MeshOut,const TArray<FTriangleID> & IndexToTriangleIDMap)
```

AST · строки 1429–1489

```
1431 Объявляет — using namespace DynamicMeshToMeshDescriptionConversionHelper;
1433 Объявляет — TAttributesSet<FTriangleID>& MeshDescAttributes = MeshOut.TriangleAttributes();
1435 Объявляет — TSet<FName> SourceLayerNames;
1436 Объявляет — const FDynamicMeshAttributeSet* DynaMeshAttributes = MeshIn->Attributes();
1437 Если (DynaMeshAttributes)
1439   Перебор — for (const auto& [AttrName, TriangleLabelAttr] : DynaMeshAttributes->GetTriangleLabelAttributes())
1441     Если (TriangleLabelAttr.IsValid())
1443       Вызывает SourceLayerNames.Add(AttrName)
1450 Объявляет — const TAttributesSet<FTriangleID>& ConstMeshDescAttributes = MeshDescAttributes;
1451 Объявляет — TArray<FName> AttributesToUnregister;
1452 Вызывает ConstMeshDescAttributes.ForEachByType<FName>([&AttributesToUnregister, &SourceLayerNames](const FName AttributeName, TTriangleAttributesConstRef<FName>) { if (!FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName) && !SourceLayerNames.Contains(AttributeName)) { AttributesToUnregister.Add(AttributeName); } })
1459 Перебор — for (const FName AttributeName : AttributesToUnregister)
1461   Вызывает MeshDescAttributes.UnregisterAttribute(AttributeName)
1465 Если (!DynaMeshAttributes)
1467   Завершает вызов без значения
1470 Перебор — for (const auto&[AttrName, TriangleLabelAttr]: DynaMeshAttributes->GetTriangleLabelAttributes())
1472   Если (TriangleLabelAttr.IsValid())
1474     Объявляет — TTriangleAttributesRef<FName> Attribute = GetTriangleAttribute<FName>(MeshDescAttributes, AttrName, NAME_None);
1475     Если (ensure(Attribute.IsValid()))
1477       Перебор — for (int32 tid : MeshIn->TriangleIndicesItr())
1479         Объявляет — const FTriangleID TriangleID = IndexToTriangleIDMap[tid];
1480         Вызывает Attribute.Set(TriangleID, TriangleLabelAttr->GetValue(tid))
1483     Иначе
1485       Вызывает UE_LOGF(LogTemp, Warning, "FDynamicMeshToMeshDescription::ConvertTriangleAttributes - could not create attribute named %ls", *AttrName.ToString())
```

<a id="sym-1463952"></a>

## FDynamicMeshToMeshDescription::ConvertTriangleAttributes::__anon0bf6a83b0b02

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1453 · function

```
FDynamicMeshToMeshDescription::ConvertTriangleAttributes::__anon0bf6a83b0b02(const FName AttributeName, TTriangleAttributesConstRef<FName>)
```

Лямбда AST · строки 1453–1458

```
1452 Захват лямбды — [&AttributesToUnregister, &SourceLayerNames]
1454 Если (!FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName) && !SourceLayerNames.Contains(AttributeName))
1456   Вызывает AttributesToUnregister.Add(AttributeName)
```

<a id="sym-1463953"></a>

## FDynamicMeshToMeshDescription::ApplyVertexColorTransform

Source/Runtime/MeshConversion/Private/DynamicMeshToMeshDescription.cpp, строка 1491 · function

```
void FDynamicMeshToMeshDescription::ApplyVertexColorTransform(FVector4f & Color) const
```

AST · строки 1491–1509

```
1505 Если (ConversionOptions.bTransformVtxColorsSRGBToLinear)
1507   Вызывает LinearColors::SRGBToLinear(Color)
```

<a id="sym-1463954"></a>

## FMeshConversionModule::StartupModule

Source/Runtime/MeshConversion/Private/MeshConversionModule.cpp, строка 7 · function

```
void FMeshConversionModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-1463955"></a>

## FMeshConversionModule::ShutdownModule

Source/Runtime/MeshConversion/Private/MeshConversionModule.cpp, строка 12 · function

```
void FMeshConversionModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-1463956"></a>

## FMeshDescriptionBuilder::SetMeshDescription

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 22 · function

```
void FMeshDescriptionBuilder::SetMeshDescription(FMeshDescription * Description)
```

AST · строки 22–43

```
24 Объявляет — FStaticMeshAttributes Attributes(*Description);
27 Если (!Attributes.GetVertexInstanceUVs().IsValid())
29   Вызывает Description->VertexInstanceAttributes().RegisterAttribute<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate, 1, FVector2f::ZeroVector, EMeshAttributeFlags::Lerpable | EMeshAttributeFlags::Mandatory)
34 Записывает в this->MeshDescription значение Description
35 Записывает в this->VertexPositions значение Attributes.GetVertexPositions()
36 Записывает в this->InstanceUVs значение Attributes.GetVertexInstanceUVs()
37 Записывает в this->InstanceNormals значение Attributes.GetVertexInstanceNormals()
38 Записывает в this->InstanceTangents значение Attributes.GetVertexInstanceTangents()
39 Записывает в this->InstanceBiTangentSign значение Attributes.GetVertexInstanceBinormalSigns()
40 Записывает в this->InstanceColors значение Attributes.GetVertexInstanceColors()
41 Записывает в this->GroupMaterialSlotNames значение Attributes.GetPolygonGroupMaterialSlotNames()
```

<a id="sym-1463957"></a>

## FMeshDescriptionBuilder::EnablePolyGroups

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 46 · function

```
void FMeshDescriptionBuilder::EnablePolyGroups()
```

AST · строки 46–58

```
48 Записывает в PolyGroups значение MeshDescription->PolygonAttributes().GetAttributesRef<int>(ExtendedMeshAttribute::PolyTriGroups)
50 Если (PolyGroups.IsValid() == false)
52   Вызывает MeshDescription->PolygonAttributes().RegisterAttribute<int>( ExtendedMeshAttribute::PolyTriGroups, 1, 0, EMeshAttributeFlags::AutoGenerated)
54   Записывает в PolyGroups значение MeshDescription->PolygonAttributes().GetAttributesRef<int>(ExtendedMeshAttribute::PolyTriGroups)
56   Вызывает check(PolyGroups.IsValid())
```

<a id="sym-1463958"></a>

## FMeshDescriptionBuilder::ReserveNewVertices

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 63 · function

```
void FMeshDescriptionBuilder::ReserveNewVertices(int32 Count)
```

Передаёт управление MeshDescription->ReserveNewVertices с аргументами Count. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает MeshDescription->ReserveNewVertices(Count)
```

<a id="sym-1463959"></a>

## FMeshDescriptionBuilder::AppendVertex

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 71 · function

```
FVertexID FMeshDescriptionBuilder::AppendVertex(const FVector & Position)
```

AST · строки 71–76

```
73 Объявляет — FVertexID VertexID = MeshDescription->CreateVertex();
74 Вызывает VertexPositions.Set(VertexID, FVector3f(Position))
75 Возвращает VertexID
```

<a id="sym-1463960"></a>

## FMeshDescriptionBuilder::AppendVertexWithId

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 78 · function

```
FVertexID FMeshDescriptionBuilder::AppendVertexWithId(int32 NewVertexID,const FVector & Position)
```

AST · строки 78–84

```
80 Объявляет — FVertexID VertexID{NewVertexID};
81 Вызывает MeshDescription->CreateVertexWithID(VertexID)
82 Вызывает VertexPositions.Set(VertexID, FVector3f(Position))
83 Возвращает VertexID
```

<a id="sym-1463961"></a>

## FMeshDescriptionBuilder::AppendPolygonGroup

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 87 · function

```
FPolygonGroupID FMeshDescriptionBuilder::AppendPolygonGroup(FName MaterialSlotName)
```

AST · строки 87–92

```
89 Объявляет — FPolygonGroupID NewPolygonGroupID = MeshDescription->CreatePolygonGroup();
90 Вызывает GroupMaterialSlotNames.Set(NewPolygonGroupID, MaterialSlotName)
91 Возвращает NewPolygonGroupID
```

<a id="sym-1463962"></a>

## FMeshDescriptionBuilder::AppendTriangle

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 96 · function

```
FTriangleID FMeshDescriptionBuilder::AppendTriangle(const FVertexID & Vertex0,const FVertexID & Vertex1,const FVertexID & Vertex2,const FPolygonGroupID & PolygonGroup)
```

AST · строки 96–106

```
99 Объявляет — FVertexInstanceID TriVertexInstances[3];
100 Записывает в TriVertexInstances[0] значение MeshDescription->CreateVertexInstance(Vertex0)
101 Записывает в TriVertexInstances[1] значение MeshDescription->CreateVertexInstance(Vertex1)
102 Записывает в TriVertexInstances[2] значение MeshDescription->CreateVertexInstance(Vertex2)
105 Возвращает AppendTriangle(TriVertexInstances[0], TriVertexInstances[1], TriVertexInstances[2], PolygonGroup)
```

<a id="sym-1463963"></a>

## FMeshDescriptionBuilder::AppendInstance

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 109 · function

```
FVertexInstanceID FMeshDescriptionBuilder::AppendInstance(const FVertexID & VertexID)
```

Возвращает результат MeshDescription->CreateVertexInstance с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает MeshDescription->CreateVertexInstance(VertexID)
```

<a id="sym-1463964"></a>

## FMeshDescriptionBuilder::ReserveNewUVs

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 114 · function

```
void FMeshDescriptionBuilder::ReserveNewUVs(int32 Count,int UVLayerIndex)
```

AST с фрагментами · строки 114–121

```
118 Вызывает check(MeshDescription->GetNumUVElementChannels() > UVLayerIndex )
120 Вызывает MeshDescription->ReserveNewUVs(Count, UVLayerIndex)
```

<a id="sym-1463965"></a>

## FMeshDescriptionBuilder::AppendUV

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 123 · function

```
FUVID FMeshDescriptionBuilder::AppendUV(const FVector2D & UVvalue,int32 UVLayerIndex)
```

AST · строки 123–129

```
125 Объявляет — TUVAttributesRef<FVector2f> UVCoordinates = UVCoordinateLayers[UVLayerIndex];
126 Объявляет — FUVID UVID = MeshDescription->CreateUV(UVLayerIndex);
127 Записывает в UVCoordinates[UVID] значение FVector2f(UVvalue)
128 Возвращает UVID
```

<a id="sym-1463966"></a>

## FMeshDescriptionBuilder::AppendUVTriangle

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 131 · function

```
void FMeshDescriptionBuilder::AppendUVTriangle(const FTriangleID & TriangleID,const FUVID UVvertexID0,const FUVID UVvertexID1,const FUVID UVvertexID2,int32 UVLayerIndex)
```

AST · строки 131–152

```
134 Вызывает TempUVBuffer.SetNum(3, EAllowShrinking::No)
135 Записывает в TempUVBuffer[0] значение UVvertexID0
136 Записывает в TempUVBuffer[1] значение UVvertexID1
137 Записывает в TempUVBuffer[2] значение UVvertexID2
138 Вызывает MeshDescription->SetTriangleUVIndices(TriangleID, TempUVBuffer, UVLayerIndex)
140 Объявляет — TUVAttributesRef<FVector2f> UVCoordinates = UVCoordinateLayers[UVLayerIndex];
144 Объявляет — TArrayView<const FVertexInstanceID> TriVertInstances = MeshDescription->GetTriangleVertexInstances(TriangleID);
145 Цикл — for (int32 j = 0; j < 3; ++j)
147   Объявляет — const FVertexInstanceID CornerInstanceID = TriVertInstances[j];
148   Объявляет — const FVector2f& UVvalue = UVCoordinates[TempUVBuffer[j]];
150   Вызывает SetInstanceUV(CornerInstanceID, FVector2D(UVvalue), UVLayerIndex)
```

<a id="sym-1463967"></a>

## FMeshDescriptionBuilder::SetPosition

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 154 · function

```
void FMeshDescriptionBuilder::SetPosition(const FVertexID & VertexID,const FVector & NewPosition)
```

AST · строки 154–157

```
156 Вызывает VertexPositions.Set(VertexID, 0, FVector3f(NewPosition))
```

<a id="sym-1463968"></a>

## FMeshDescriptionBuilder::GetPosition

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 159 · function

```
FVector FMeshDescriptionBuilder::GetPosition(const FVertexID & VertexID)
```

AST · строки 159–162

```
161 Возвращает FVector(VertexPositions.Get(VertexID, 0))
```

<a id="sym-1463969"></a>

## FMeshDescriptionBuilder::GetPosition

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 164 · function

```
FVector FMeshDescriptionBuilder::GetPosition(const FVertexInstanceID & InstanceID)
```

AST · строки 164–167

```
166 Возвращает FVector(VertexPositions.Get(MeshDescription->GetVertexInstanceVertex(InstanceID), 0))
```

<a id="sym-1463970"></a>

## FMeshDescriptionBuilder::SetInstanceNormal

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 171 · function

```
void FMeshDescriptionBuilder::SetInstanceNormal(const FVertexInstanceID & InstanceID,const FVector & Normal)
```

AST · строки 171–177

```
173 Если (InstanceNormals.IsValid())
175   Вызывает InstanceNormals.Set(InstanceID, FVector3f(Normal))
```

<a id="sym-1463971"></a>

## FMeshDescriptionBuilder::SetInstanceTangentSpace

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 179 · function

```
void FMeshDescriptionBuilder::SetInstanceTangentSpace(const FVertexInstanceID & InstanceID,const FVector & Normal,const FVector & Tangent,float Sign)
```

AST · строки 179–194

```
182 Вызывает SetInstanceNormal(InstanceID, Normal)
184 Если (InstanceTangents.IsValid())
186   Вызывает InstanceTangents.Set(InstanceID, FVector3f(Tangent))
188 Если (InstanceBiTangentSign.IsValid())
190   Вызывает InstanceBiTangentSign.Set(InstanceID, Sign)
```

<a id="sym-1463972"></a>

## FMeshDescriptionBuilder::SetInstanceUV

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 197 · function

```
void FMeshDescriptionBuilder::SetInstanceUV(const FVertexInstanceID & InstanceID,const FVector2D & InstanceUV,int32 UVLayerIndex)
```

AST · строки 197–203

```
199 Если (InstanceUVs.IsValid() && ensure(UVLayerIndex < InstanceUVs.GetNumChannels()))
201   Вызывает InstanceUVs.Set(InstanceID, UVLayerIndex, FVector2f(InstanceUV))
```

<a id="sym-1463973"></a>

## FMeshDescriptionBuilder::SetNumUVLayers

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 206 · function

```
void FMeshDescriptionBuilder::SetNumUVLayers(int32 NumUVLayers)
```

AST · строки 206–224

```
208 Объявляет — bool bValidInstanceUVs = InstanceUVs.IsValid();
209 Если (bValidInstanceUVs)
212   Вызывает InstanceUVs.SetNumChannels(NumUVLayers)
216 Вызывает MeshDescription->SetNumUVChannels(NumUVLayers)
219 Вызывает UVCoordinateLayers.SetNum(NumUVLayers)
220 Цикл — for (int i = 0; i < NumUVLayers; ++i)
222   Записывает в UVCoordinateLayers[i] значение MeshDescription->UVAttributes(i).GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate)
```

<a id="sym-1463974"></a>

## FMeshDescriptionBuilder::SetInstanceColor

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 227 · function

```
void FMeshDescriptionBuilder::SetInstanceColor(const FVertexInstanceID & InstanceID,const FVector4f & Color)
```

AST · строки 227–233

```
229 Если (InstanceColors.IsValid())
231   Вызывает InstanceColors.Set(InstanceID, Color)
```

<a id="sym-1463975"></a>

## FMeshDescriptionBuilder::AppendTriangle

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 236 · function

```
FTriangleID FMeshDescriptionBuilder::AppendTriangle(const FVertexID * Triangle,const FPolygonGroupID & PolygonGroup)
```

AST · строки 236–244

```
238 Объявляет — FVertexInstanceID TriVertexInstances[3];
239 Записывает в TriVertexInstances[0] значение MeshDescription->CreateVertexInstance(Triangle[0])
240 Записывает в TriVertexInstances[1] значение MeshDescription->CreateVertexInstance(Triangle[1])
241 Записывает в TriVertexInstances[2] значение MeshDescription->CreateVertexInstance(Triangle[2])
243 Возвращает AppendTriangle(TriVertexInstances[0], TriVertexInstances[1], TriVertexInstances[2], PolygonGroup)
```

<a id="sym-1463976"></a>

## FMeshDescriptionBuilder::AppendPolygon

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 247 · function

```
FPolygonID FMeshDescriptionBuilder::AppendPolygon(const TArray<FVertexID> & Vertices,const FPolygonGroupID & PolygonGroup)
```

AST · строки 247–262

```
249 Объявляет — int NumVertices = Vertices.Num();
250 Объявляет — TArray<FVertexInstanceID> Polygon;
251 Вызывает Polygon.Reserve(NumVertices)
252 Цикл — for (int j = 0; j < NumVertices; ++j)
254   Объявляет — FVertexInstanceID VertexInstance = MeshDescription->CreateVertexInstance(Vertices[j]);
255   Вызывает Polygon.Add(VertexInstance)
259 Объявляет — const FPolygonID NewPolygonID = MeshDescription->CreatePolygon(PolygonGroup, Polygon);
261 Возвращает NewPolygonID
```

<a id="sym-1463977"></a>

## FMeshDescriptionBuilder::AppendTriangle

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 267 · function

```
FTriangleID FMeshDescriptionBuilder::AppendTriangle(const FVertexInstanceID & Instance0,const FVertexInstanceID & Instance1,const FVertexInstanceID & Instance2,const FPolygonGroupID & PolygonGroup)
```

AST · строки 267–277

```
269 Объявляет — TArray<FVertexInstanceID> CornerInstanceIDs;
270 Вызывает CornerInstanceIDs.Add(Instance0)
271 Вызывает CornerInstanceIDs.Add(Instance1)
272 Вызывает CornerInstanceIDs.Add(Instance2)
274 Объявляет — const FTriangleID NewTriangleID = MeshDescription->CreateTriangle(PolygonGroup, CornerInstanceIDs);
276 Возвращает NewTriangleID
```

<a id="sym-1463978"></a>

## FMeshDescriptionBuilder::SetPolyGroupID

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 283 · function

```
void FMeshDescriptionBuilder::SetPolyGroupID(const FTriangleID & TriangleID,int GroupID)
```

AST · строки 283–287

```
285 Объявляет — FPolygonID PolygonID = MeshDescription->GetTrianglePolygon(TriangleID);
286 Вызывает PolyGroups.Set(PolygonID, 0, GroupID)
```

<a id="sym-1463979"></a>

## FMeshDescriptionBuilder::Translate

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 297 · function

```
void FMeshDescriptionBuilder::Translate(const FVector & Translation)
```

AST · строки 297–305

```
299 Перебор — for (FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
301   Объявляет — FVector3f Position = VertexPositions.Get(VertexID);
302   Обновляет Position операцией += с FVector3f(Translation)
303   Вызывает VertexPositions.Set(VertexID, Position)
```

<a id="sym-1463980"></a>

## FMeshDescriptionBuilder::SetAllEdgesHardness

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 310 · function

```
void FMeshDescriptionBuilder::SetAllEdgesHardness(bool bHard)
```

AST · строки 310–318

```
312 Объявляет — TEdgeAttributesRef<bool> EdgeHardness = MeshDescription->EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard);
314 Перебор — for (FEdgeID EdgeID : MeshDescription->Edges().GetElementIDs())
316   Вызывает EdgeHardness.Set(EdgeID, 0, bHard)
```

<a id="sym-1463981"></a>

## FMeshDescriptionBuilder::ComputeBoundingBox

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 323 · function

```
FBox FMeshDescriptionBuilder::ComputeBoundingBox() const
```

AST · строки 323–331

```
325 Объявляет — FAxisAlignedBox3f bounds = FAxisAlignedBox3f::Empty();
326 Перебор — for ( FVertexID VertexID : MeshDescription->Vertices().GetElementIDs() )
328   Вызывает bounds.Contain((FVector3f)VertexPositions.Get(VertexID))
330 Возвращает (FBox)bounds
```

<a id="sym-1463982"></a>

## FMeshDescriptionBuilder::SuspendMeshDescriptionIndexing

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 336 · function

```
void FMeshDescriptionBuilder::SuspendMeshDescriptionIndexing()
```

AST · строки 336–343

```
338 Вызывает MeshDescription->SuspendVertexInstanceIndexing()
339 Вызывает MeshDescription->SuspendEdgeIndexing()
340 Вызывает MeshDescription->SuspendPolygonIndexing()
341 Вызывает MeshDescription->SuspendPolygonGroupIndexing()
342 Вызывает MeshDescription->SuspendUVIndexing()
```

<a id="sym-1463983"></a>

## FMeshDescriptionBuilder::ResumeMeshDescriptionIndexing

Source/Runtime/MeshConversion/Private/MeshDescriptionBuilder.cpp, строка 347 · function

```
void FMeshDescriptionBuilder::ResumeMeshDescriptionIndexing()
```

AST · строки 347–354

```
349 Вызывает MeshDescription->ResumeVertexInstanceIndexing()
350 Вызывает MeshDescription->ResumeEdgeIndexing()
351 Вызывает MeshDescription->ResumePolygonIndexing()
352 Вызывает MeshDescription->ResumePolygonGroupIndexing()
353 Вызывает MeshDescription->ResumeUVIndexing()
```

<a id="sym-1463984"></a>

## FVertexUV::operator ==

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 25 · function

```
bool FVertexUV::operator ==(const FVertexUV & o) const
```

AST · строки 25–28

```
27 Возвращает vid == o.vid && x == o.x && y == o.y
```

<a id="sym-1463985"></a>

## GetTypeHash

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 30 · function

```
uint32 GetTypeHash(const FVertexUV & Vector)
```

AST · строки 30–34

```
33 Возвращает FCrc::MemCrc32(&Vector, sizeof(Vector))
```

<a id="sym-1463986"></a>

## FUVWelder::FUVWelder

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 43 · function

```
FUVWelder::FUVWelder()
```

AST · строки 43–45

```
43 Инициализирует — : UVOverlay(nullptr)
44 Пустое тело функции.
```

<a id="sym-1463987"></a>

## FUVWelder::FUVWelder

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 47 · function

```
FUVWelder::FUVWelder(FDynamicMeshUVOverlay * UVOverlayIn)
```

AST · строки 47–51

```
49 Вызывает check(UVOverlayIn)
50 Записывает в UVOverlay значение UVOverlayIn
```

<a id="sym-1463988"></a>

## FUVWelder::FindOrAddUnique

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 53 · function

```
int FUVWelder::FindOrAddUnique(const FVector2f & UV,int VertexID)
```

AST · строки 53–66

```
55 Объявляет — FVertexUV VertUV = { VertexID, UV.X, UV.Y };
57 Объявляет — const int32* FoundIndex = UniqueVertexUVs.Find(VertUV);
58 Если (FoundIndex != nullptr)
60   Возвращает *FoundIndex
63 Объявляет — int32 NewIndex = UVOverlay->AppendElement(FVector2f(UV));
64 Вызывает UniqueVertexUVs.Add(VertUV, NewIndex)
65 Возвращает NewIndex
```

<a id="sym-1463989"></a>

## FVertexNormal::operator ==

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 78 · function

```
bool FVertexNormal::operator ==(const FVertexNormal & o) const
```

AST · строки 78–81

```
80 Возвращает vid == o.vid && x == o.x && y == o.y && z == o.z
```

<a id="sym-1463990"></a>

## GetTypeHash

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 83 · function

```
uint32 GetTypeHash(const FVertexNormal & Vector)
```

AST · строки 83–87

```
86 Возвращает FCrc::MemCrc32(&Vector, sizeof(Vector))
```

<a id="sym-1463991"></a>

## FNormalWelder::FNormalWelder

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 96 · function

```
FNormalWelder::FNormalWelder()
```

AST · строки 96–98

```
96 Инициализирует — : NormalOverlay(nullptr)
97 Пустое тело функции.
```

<a id="sym-1463992"></a>

## FNormalWelder::FNormalWelder

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 100 · function

```
FNormalWelder::FNormalWelder(FDynamicMeshNormalOverlay * NormalOverlayIn)
```

AST · строки 100–104

```
102 Вызывает check(NormalOverlayIn)
103 Записывает в NormalOverlay значение NormalOverlayIn
```

<a id="sym-1463993"></a>

## FNormalWelder::FindOrAddUnique

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 106 · function

```
int FNormalWelder::FindOrAddUnique(const FVector3f & Normal,int VertexID)
```

AST · строки 106–119

```
108 Объявляет — FVertexNormal VertNormal = { VertexID, Normal.X, Normal.Y, Normal.Z };
110 Объявляет — const int32* FoundIndex = UniqueVertexNormals.Find(VertNormal);
111 Если (FoundIndex != nullptr)
113   Возвращает *FoundIndex
116 Объявляет — int32 NewIndex = NormalOverlay->AppendElement( &Normal.X );
117 Вызывает UniqueVertexNormals.Add(VertNormal, NewIndex)
118 Возвращает NewIndex
```

<a id="sym-1463994"></a>

## FVertexColor::operator ==

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 126 · function

```
bool FVertexColor::operator ==(const FVertexColor & o) const
```

AST · строки 126–129

```
128 Возвращает vid == o.vid && Color == o.Color
```

<a id="sym-1463995"></a>

## GetTypeHash

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 131 · function

```
uint32 GetTypeHash(const FVertexColor & Vector)
```

AST · строки 131–134

```
133 Возвращает FCrc::MemCrc32(&Vector, sizeof(Vector))
```

<a id="sym-1463996"></a>

## FColorWelder::FColorWelder

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 142 · function

```
FColorWelder::FColorWelder()
```

AST · строки 142–144

```
142 Инициализирует — : ColorOverlay(nullptr)
143 Пустое тело функции.
```

<a id="sym-1463997"></a>

## FColorWelder::FColorWelder

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 146 · function

```
FColorWelder::FColorWelder(FDynamicMeshColorOverlay * ColorOverlayIn)
```

AST · строки 146–150

```
148 Вызывает check(ColorOverlayIn)
149 Записывает в ColorOverlay значение ColorOverlayIn
```

<a id="sym-1463998"></a>

## FColorWelder::FindOrAddUnique

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 151 · function

```
int FColorWelder::FindOrAddUnique(const FVector4f & Color,int VertexID)
```

AST · строки 151–164

```
153 Объявляет — FVertexColor VertColor = { VertexID, Color };
155 Объявляет — const int32* FoundIndex = UniqueVertexColors.Find(VertColor);
156 Если (FoundIndex != nullptr)
158   Возвращает *FoundIndex
161 Объявляет — int32 NewIndex = ColorOverlay->AppendElement(&Color.X);
162 Вызывает UniqueVertexColors.Add(VertColor, NewIndex)
163 Возвращает NewIndex
```

<a id="sym-1463999"></a>

## FMeshDescriptionToDynamicMesh::Convert

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 186 · function

```
void FMeshDescriptionToDynamicMesh::Convert(const FMeshDescription * MeshIn,FDynamicMesh3 & MeshOut,bool bCopyTangents)
```

AST · строки 186–1053

```
188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshDescriptionToDynamicMesh)
190 Вызывает TriIDMap.Reset()
191 Вызывает VertIDMap.Reset()
192 Вызывает MeshOut.Clear()
194 Если (!ensure(MeshIn != nullptr))
196   Завершает вызов без значения
200 Вызывает VertIDMap.SetNumUninitialized(MeshIn->Vertices().Num())
203 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshIn->GetVertexPositions();
206 Перебор — for (const FVertexID VertexID : MeshIn->Vertices().GetElementIDs())
208   Объявляет — const FVector3f Position = VertexPositions.Get(VertexID);
209   Объявляет — int NewVertIdx = MeshOut.AppendVertex( (FVector3d)Position);
210   Записывает в VertIDMap[NewVertIdx] значение VertexID
215 Объявляет — FSkeletalMeshConstAttributes Attributes(*MeshIn);
216 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> InstanceUVs = Attributes.GetVertexInstanceUVs();
217 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> InstanceNormals = Attributes.GetVertexInstanceNormals();
218 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> InstanceTangents = Attributes.GetVertexInstanceTangents();
219 Объявляет — TVertexInstanceAttributesConstRef<float> InstanceBiTangentSign = Attributes.GetVertexInstanceBinormalSigns();
221 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> InstanceColors = Attributes.GetVertexInstanceColors();
224 Объявляет — TPolygonAttributesConstRef<int> PolyGroups = MeshIn->PolygonAttributes().GetAttributesRef<int>(ExtendedMeshAttribute::PolyTriGroups);
226 Если (bEnableOutputGroups)
228   Вызывает MeshOut.EnableTriangleGroups(0)
232 Объявляет — TArray<int32> CompactedPolygonGroupMap;
233 Если (bUseCompactedPolygonGroupIDValues && MeshIn->PolygonGroups().Num() != MeshIn->PolygonGroups().GetArraySize())
235   Объявляет — const FPolygonGroupArray& PolygonGroups = MeshIn->PolygonGroups();
236   Вызывает CompactedPolygonGroupMap.Init(INDEX_NONE, PolygonGroups.GetArraySize())
237   Объявляет — int32 SectionIndex = 0;
238   Перебор — for (FPolygonGroupID GroupID : PolygonGroups.GetElementIDs())
240     Записывает в CompactedPolygonGroupMap[GroupID.GetValue()] значение SectionIndex
241     Операция — ++SectionIndex
244 Объявляет — auto MapPolygonGroupID = [&CompactedPolygonGroupMap](FPolygonGroupID GroupID) -> int32 { return CompactedPolygonGroupMap.IsEmpty() ? GroupID.GetValue() : CompactedPolygonGroupMap[GroupID.GetValue()]; };
249 Записывает в bCopyTangents значение bCopyTangents && InstanceTangents.IsValid() && InstanceBiTangentSign.IsValid()
252 Объявляет — int NumVertices = MeshIn->Vertices().Num();
253 Объявляет — int NumPolygons = MeshIn->Polygons().Num();
254 Объявляет — int NumVtxInstances = MeshIn->VertexInstances().Num();
255 Если (bPrintDebugMessages)
257   Вызывает UE_LOGF(LogTemp, Warning, "FMeshDescriptionToDynamicMesh: MeshDescription verts %d polys %d instances %d", NumVertices, NumPolygons, NumVtxInstances)
260 Объявляет — FDateTime Time_AfterVertices = FDateTime::Now();
264 Операция — struct FTriData { FPolygonID PolygonID; int32 PolygonGroupID; FVertexInstanceID TriInstances[3]; }
270 Объявляет — TArray<FTriData> AddedTriangles;
271 Вызывает AddedTriangles.SetNum(MeshIn->Triangles().Num())
274 Вызывает TriIDMap.AddUninitialized(MeshIn->Triangles().Num())
276 Объявляет — bool bSrcIsManifold = true;
281 Перебор — for (const FTriangleID TriangleID : MeshIn->Triangles().GetElementIDs())
286   Объявляет — FPolygonID PolygonID = MeshIn->GetTrianglePolygon(TriangleID);
287   Объявляет — int32 MappedPolygonGroupID = MapPolygonGroupID(MeshIn->GetTrianglePolygonGroup(TriangleID));
289   Объявляет — int GroupID = 0;
290   Выбор ветви — switch (GroupMode)
292     Ветка EPrimaryGroupMode::SetToPolyGroup
293       Если (PolyGroups.IsValid())
295         Записывает в GroupID значение PolyGroups.Get(PolygonID, 0)
297       Выходит из ближайшего цикла или switch — break;
298     Ветка EPrimaryGroupMode::SetToPolygonID
299       Записывает в GroupID значение PolygonID.GetValue() + 1
300       Выходит из ближайшего цикла или switch — break;
301     Ветка EPrimaryGroupMode::SetToPolygonGroupID
302       Записывает в GroupID значение MappedPolygonGroupID + 1
303       Выходит из ближайшего цикла или switch — break;
304     Ветка EPrimaryGroupMode::SetToZero
305       Выходит из ближайшего цикла или switch — break;
308   Объявляет — FTriData TriData;
309   Записывает в TriData.PolygonID значение PolygonID
310   Записывает в TriData.PolygonGroupID значение MappedPolygonGroupID
314   Объявляет — TArrayView<const FVertexInstanceID> InstanceTri = MeshIn->GetTriangleVertexInstances(TriangleID);
315   Записывает в TriData.TriInstances[0] значение InstanceTri[0]
316   Записывает в TriData.TriInstances[1] значение InstanceTri[1]
317   Записывает в TriData.TriInstances[2] значение InstanceTri[2]
322   Объявляет — TArrayView<const FVertexID> TriangleVertexIDs = MeshIn->GetTriangleVertices(TriangleID);
325   Вызывает checkSlow(TriangleVertexIDs.Num() == 3)
327   Объявляет — FIndex3i VertexIDs;
328   Записывает в VertexIDs[0] значение TriangleVertexIDs[0].GetValue()
329   Записывает в VertexIDs[1] значение TriangleVertexIDs[1].GetValue()
330   Записывает в VertexIDs[2] значение TriangleVertexIDs[2].GetValue()
332   Объявляет — int NewTriangleID = MeshOut.AppendTriangle(VertexIDs, GroupID);
337   Если (NewTriangleID == FDynamicMesh3::DuplicateTriangleID || NewTriangleID == FDynamicMesh3::InvalidID)
339     Переходит к следующей итерации — continue;
344   Если (NewTriangleID == FDynamicMesh3::NonManifoldID)
346     Записывает в bSrcIsManifold значение false
348     Объявляет — int e0 = MeshOut.FindEdge(VertexIDs[0], VertexIDs[1]);
349     Объявляет — int e1 = MeshOut.FindEdge(VertexIDs[1], VertexIDs[2]);
350     Объявляет — int e2 = MeshOut.FindEdge(VertexIDs[2], VertexIDs[0]);
353     Объявляет — bool bDuplicate[3] = { false, false, false };
354     Если (e0 != FDynamicMesh3::InvalidID && MeshOut.IsBoundaryEdge(e0) == false)
356       Записывает в bDuplicate[0] значение true
357       Записывает в bDuplicate[1] значение true
359     Если (e1 != FDynamicMesh3::InvalidID && MeshOut.IsBoundaryEdge(e1) == false)
361       Записывает в bDuplicate[1] значение true
362       Записывает в bDuplicate[2] значение true
364     Если (e2 != FDynamicMesh3::InvalidID && MeshOut.IsBoundaryEdge(e2) == false)
366       Записывает в bDuplicate[2] значение true
367       Записывает в bDuplicate[0] значение true
369     Цикл — for (int32 i = 0; i < 3; ++i)
371       Если (bDuplicate[i])
373         Объявляет — const FVertexID& TriangleVertID = TriangleVertexIDs[i];
374         Объявляет — const FVector3f Position = VertexPositions[TriangleVertID];
375         Объявляет — const int32 NewVertIdx = MeshOut.AppendVertex( (FVector3d)Position );
376         Записывает в VertexIDs[i] значение NewVertIdx
377         Вызывает VertIDMap.SetNumUninitialized(NewVertIdx + 1)
378         Записывает в VertIDMap[NewVertIdx] значение TriangleVertID
383     Записывает в NewTriangleID значение MeshOut.AppendTriangle(VertexIDs, GroupID)
384     Вызывает checkSlow(NewTriangleID != FDynamicMesh3::NonManifoldID)
387   Вызывает checkSlow(NewTriangleID >= 0)
388   Записывает в AddedTriangles[NewTriangleID] значение TriData
390   Записывает в TriIDMap[NewTriangleID] значение TriangleID
394 Объявляет — int32 MaxTriID = MeshOut.MaxTriangleID();
396 Вызывает TriIDMap.SetNum(MaxTriID)
400 Объявляет — FDateTime Time_AfterTriangles = FDateTime::Now();
408 Объявляет — const int32 NumUVElementChannels = MeshIn->GetNumUVElementChannels();
411 Объявляет — const int NumUVLayers = InstanceUVs.IsValid() ? InstanceUVs.GetNumChannels() : 0;
418 Объявляет — bool bUseSharedUVs = (NumUVLayers == NumUVElementChannels);
419 Если (bUseSharedUVs)
421   Цикл — for (int UVLayerIndex = 0; UVLayerIndex < NumUVLayers; ++UVLayerIndex)
423     Объявляет — const int32 NumSharedUVs = MeshIn->UVs(UVLayerIndex).GetArraySize();
424     Записывает в bUseSharedUVs значение bUseSharedUVs && (NumSharedUVs != 0)
428 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = nullptr;
429 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
430 Объявляет — FDynamicMeshNormalOverlay* TangentOverlay = nullptr;
431 Объявляет — FDynamicMeshNormalOverlay* BiTangentOverlay = nullptr;
432 Объявляет — FDynamicMeshMaterialAttribute* MaterialIDAttrib = nullptr;
433 Объявляет — FDynamicMeshBoneNameAttribute* BoneNameAttrib = nullptr;
434 Объявляет — FDynamicMeshBoneParentIndexAttribute* BoneParentIndexAttrib = nullptr;
435 Объявляет — FDynamicMeshBonePoseAttribute* BonePoseAttrib = nullptr;
436 Объявляет — FDynamicMeshBoneColorAttribute* BoneColorAttrib = nullptr;
438 Объявляет — TArray<FSkinWeightsAttribCopyInfo> SkinWeightAttribs;
439 Объявляет — TArray<FMorphTargetAttribCopyInfo> MorphTargetAttribs;
440 Объявляет — TArray<FTriangleLabelAttribCopyInfo> TriangleLabelAttributes;
442 Если (!bDisableAttributes)
444   Вызывает MeshOut.EnableAttributes()
448   Объявляет — int32 NumRequiredNormalLayers = (bCopyTangents) ? 3 : 1;
449   Если (MeshOut.Attributes()->NumNormalLayers() < NumRequiredNormalLayers)
452     Вызывает MeshOut.Attributes()->SetNumNormalLayers(NumRequiredNormalLayers)
454   Цикл — for (int32 i = 0; i < NumRequiredNormalLayers; ++i)
456     Вызывает MeshOut.Attributes()->GetNormalLayer(i)->InitializeTriangles(MeshOut.MaxTriangleID())
459   Записывает в NormalOverlay значение MeshOut.Attributes()->PrimaryNormals()
460   Если (bCopyTangents)
462     Записывает в TangentOverlay значение MeshOut.Attributes()->PrimaryTangents()
463     Записывает в BiTangentOverlay значение MeshOut.Attributes()->PrimaryBiTangents()
467   Вызывает MeshOut.Attributes()->SetNumUVLayers(NumUVLayers)
469   Цикл — for (int32 i = 1; i < NumUVLayers; ++i)
471     Вызывает MeshOut.Attributes()->GetUVLayer(i)->InitializeTriangles(MeshOut.MaxTriangleID())
474   Если (InstanceColors.IsValid())
476     Вызывает MeshOut.Attributes()->EnablePrimaryColors()
477     Записывает в ColorOverlay значение MeshOut.Attributes()->PrimaryColors()
482   Вызывает MeshOut.Attributes()->EnableMaterialID()
483   Записывает в MaterialIDAttrib значение MeshOut.Attributes()->GetMaterialID()
486   Вызывает MeshIn->VertexAttributes().ForEach([&](const FName InAttributeName, auto InAttributesRef) { if (FSkeletalMeshAttributes::IsSkinWeightAttribute(InAttributeName)) { const FName ProfileName = FSkeletalMeshAttributes::GetProfileNameFromAttribute(InAttributeName); FDynamicMeshVertexSkinWeightsAttribute *VertexSkinWeightsAttrib = new FDynamicMeshVertexSkinWeightsAttribute(&MeshOut); SkinWeightAttribs.Add({ Attributes.GetVertexSkinWeightsFromAttributeName(InAttributeName), VertexSkinWeightsAttrib }); MeshOut.Attributes()->AttachSkinWeightsAttribute(ProfileName, VertexSkinWeightsAttrib); } })
503   Вызывает MeshIn->VertexAttributes().ForEach([&](const FName InAttributeName, auto InAttributesRef) { if (FSkeletalMeshAttributes::IsMorphTargetAttribute(InAttributeName)) { const FName MorphTargetName = FSkeletalMeshAttributes::GetMorphTargetNameFromAttribute(InAttributeName); FDynamicMeshMorphTargetAttribute *MorphTargetAttribute = new FDynamicMeshMorphTargetAttribute(&MeshOut); MorphTargetAttribs.Add({ Attributes.GetVertexMorphPositionDelta(MorphTargetName), MorphTargetAttribute }); MeshOut.Attributes()->AttachMorphTargetAttribute(MorphTargetName, MorphTargetAttribute); } })
519   Если (Attributes.HasBones())
521     Вызывает MeshOut.Attributes()->EnableBones(Attributes.GetNumBones())
522     Если (Attributes.HasBoneNameAttribute())
524       Записывает в BoneNameAttrib значение MeshOut.Attributes()->GetBoneNames()
527     Если (Attributes.HasBoneParentIndexAttribute())
529       Записывает в BoneParentIndexAttrib значение MeshOut.Attributes()->GetBoneParentIndices()
532     Если (Attributes.HasBonePoseAttribute())
534       Записывает в BonePoseAttrib значение MeshOut.Attributes()->GetBonePoses()
537     Если (Attributes.HasBoneColorAttribute())
539       Записывает в BoneColorAttrib значение MeshOut.Attributes()->GetBoneColors()
544   Объявляет — const TAttributesSet<FTriangleID>& TriAttribsSet = MeshIn->TriangleAttributes();
545   Вызывает TriAttribsSet.ForEach([&TriAttribsSet, &TriangleLabelAttributes, &MeshOut](const FName AttributeName, auto AttributesRef) { if (FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName)) return; if (TriAttribsSet.template HasAttributeOfType<FName>(AttributeName)) { FDynamicMeshTriangleLabelAttribute* NewTriangleLabelAttrib = new FDynamicMeshTriangleLabelAttribute(&MeshOut); MeshOut.Attributes()->AttachTriangleLabelAttribute(AttributeName, NewTriangleLabelAttrib); TriangleLabelAttributes.Add({TriAttribsSet.GetAttributesRef<FName>(AttributeName), NewTriangleLabelAttrib}); } })
560 Объявляет — const TAttributesSet<FTriangleID>& TriAttribsSet = MeshIn->TriangleAttributes();
561 Объявляет — TArray<TTriangleAttributesConstRef<int32>> PolygroupAttribs;
562 Объявляет — TArray<FName> PolygroupAttribNames;
563 Вызывает TriAttribsSet.ForEach([&](const FName AttributeName, auto AttributesRef) { if (FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName)) return; if (TriAttribsSet.template HasAttributeOfType<int32>(AttributeName)) { PolygroupAttribs.Add(TriAttribsSet.GetAttributesRef<int32>(AttributeName)); PolygroupAttribNames.Add(AttributeName); } })
576 Объявляет — const TAttributesSet<FVertexID>& VertAttribsSet = MeshIn->VertexAttributes();
577 Объявляет — TArray<TVertexAttributesConstRef<float>> WeightAttribs;
578 Объявляет — TArray<FName> WeightAttribNames;
579 Вызывает VertAttribsSet.ForEach([&](const FName AttributeName, auto AttributesRef) { if (FSkeletalMeshAttributes::IsReservedAttributeName(AttributeName)) return; if (FSkeletalMeshAttributes::IsSkinWeightAttribute(AttributeName)) return; if (VertAttribsSet.template HasAttributeOfType<float>(AttributeName)) { WeightAttribs.Add(VertAttribsSet.GetAttributesRef<float>(AttributeName)); WeightAttribNames.Add(AttributeName); } })
592 Если (!bDisableAttributes)
594   Объявляет — bool bFoundNonDefaultVertexInstanceColor = false;
597   Объявляет — TArray<UE::Tasks::FTask> Pending;
599   Если (PolygroupAttribs.Num() > 0)
601     Вызывает MeshOut.Attributes()->SetNumPolygroupLayers(PolygroupAttribs.Num())
604   Вызывает MeshOut.Attributes()->SetNumWeightLayers(WeightAttribs.Num())
606   Цикл — for (int UVLayerIndex = 0; UVLayerIndex < NumUVLayers; UVLayerIndex++)
608     Объявляет — UE::Tasks::FTask UVTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&, UVLayerIndex, bUseSharedUVs]() // must copy UVLayerIndex here! { // the overlay to fill. FDynamicMeshUVOverlay* UVOverlay = MeshOut.Attributes()->GetUVLayer(UVLayerIndex); if (UVOverlay == nullptr) return; if (!bUseSharedUVs) // have to rely on welding the per-instance uvs { FUVWelder UVWelder; UVWelder.UVOverlay = UVOverlay; for (int32 TriangleID : MeshOut.TriangleIndicesItr()) { FIndex3i Tri = MeshOut.GetTriangle(TriangleID); const FTriData& TriData = AddedTriangles[TriangleID]; FIndex3i TriUV; for (int j = 0; j < 3; ++j) { FVector2f UV = InstanceUVs.Get(TriData.TriInstances[j], UVLayerIndex); TriUV[j] = UVWelder.FindOrAddUnique(UV, Tri[j]); } UVOverlay->SetTriangle(TriangleID, TriUV); } } else { // copy uv "vertex buffer" const FUVArray& UVs = MeshIn->UVs(UVLayerIndex); TUVAttributesRef<const FVector2f> UVCoordinates = UVs.GetAttributes().GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate); // map to translate UVIds from FUVID::int32() to DynamicOverlay Index. TArray<int32> UVIndexMap; { // pre-compute max UVID in the mesh description int32 MaxUVElID = -1; for (FUVID UVID : UVs.GetElementIDs()) { MaxUVElID = FMath::Max(MaxUVElID, UVID.GetValue()); } UVIndexMap.AddUninitialized(MaxUVElID+1); } for (FUVID UVID : UVs.GetElementIDs()) { const FVector2f UVvalue = UVCoordinates[UVID]; int32 NewIndex = UVOverlay->AppendElement(FVector2f(UVvalue)); UVIndexMap[UVID.GetValue()] = NewIndex; } // copy uv "index buffer" FUVID InvalidUVID(INDEX_NONE); TArray<int32> TrisMissingUVs; TMap<FIndex2i, int> SplitUVMapping; // mapping from (ParentVID, OrigElID) -> SplitElID, for UV ElIDs that need to be split to multiple vertices for (int32 TriID : MeshOut.TriangleIndicesItr()) { FTriangleID TriangleID = TriIDMap[TriID]; // NB: the mesh description lacks a const method variant of this function, hence the const_cast. // Don't change the UVIndices values!
						TArrayView<FUVID> UVIndices = const_cast<FMeshDescription*>(MeshIn)->GetTriangleUVIndices(TriangleID, UVLayerIndex);

						if (UVIndices[0] == InvalidUVID || UVIndices[1] == InvalidUVID || UVIndices[2] == InvalidUVID)
						{
							// keep track of the tris that don't have UVs in the mesh description shared UV channel. TrisMissingUVs.Add(TriID); continue; } // translate to Overlay indicies FIndex3i TriUV( UVIndexMap[UVIndices[0].GetValue()], UVIndexMap[UVIndices[1].GetValue()], UVIndexMap[UVIndices[2].GetValue()] ); ///-- We have to do some clean-up on the shared UVs that come from MeshDecription --/// // This clean up should go away if MeshDescription can solve these problems during import from the source fbx files { // Helper to split UVs out on a triangle while keeping UVs with the same source ID and parent vertex the same element in the overlay auto SplitVertexUV = [&SplitUVMapping, &UVCoordinates, &UVIndices, &UVOverlay](int ParentVID, FIndex3i& TriUV, int Idx) { FIndex2i SplitUVID(ParentVID, TriUV[Idx]); int* FoundUVEl = SplitUVMapping.Find(SplitUVID); if (FoundUVEl) { TriUV[Idx] = *FoundUVEl; } else { const FVector2f UVvalue = UVCoordinates[UVIndices[Idx]]; int NewUVEl = UVOverlay->AppendElement(FVector2f(UVvalue)); TriUV[Idx] = NewUVEl; SplitUVMapping.Add(SplitUVID, NewUVEl); } }; // MeshDescription can attach multiple vertices to the same UV element. DynamicMesh does not. // if we have already used this element for a different mesh vertex, split it. const FIndex3i ParentTriangle = MeshOut.GetTriangle(TriID); for (int i = 0; i < 3; ++i) { int32 ParentVID = UVOverlay->GetParentVertex(TriUV[i]); if (ParentVID != FDynamicMesh3::InvalidID && ParentVID != ParentTriangle[i]) { SplitVertexUV(ParentTriangle[i], TriUV, i); } } // MeshDescription allows for degenerate UV tris. Dynamic Mesh does not. // if the UV tri is degenerate we split the degenerate UV edge by adding a new UV // in its place, or if it is totally degenerate we add 2 new UVs if (TriUV[0] == TriUV[1] && TriUV[0] == TriUV[2]) { const FVector2f UVvalue = UVCoordinates[UVIndices[1]]; SplitVertexUV(ParentTriangle[1], TriUV, 1); SplitVertexUV(ParentTriangle[2], TriUV, 2); } else { int SplitWhich = -1; if (TriUV[0] == TriUV[1]) { SplitWhich = 1; } else if (TriUV[0] == TriUV[2] || TriUV[1] == TriUV[2]) { SplitWhich = 2; } if (SplitWhich > -1) { SplitVertexUV(ParentTriangle[SplitWhich], TriUV, SplitWhich); } } } // set the triangle in the overlay UVOverlay->SetTriangle(TriID, TriUV); } // If some of the mesh description triangles were missing shared UVs, // use the per-vertex UVs on the mesh description and weld these. // NB: This can happen when multiple meshes with different UV layer count are "combined" during import // NB: these mesh description per-vertex UVs always exist, but may default to zero // we may want to revisit this in the future and not set UVs in the Overlay for these triangles, // but currently some of our tools (e.g. inspector) assume the every mesh triangle has an overlay triangle. if (TrisMissingUVs.Num() != 0) { FUVWelder UVWelder; UVWelder.UVOverlay = UVOverlay; for (int32 TriangleID : TrisMissingUVs) { const FIndex3i Tri = MeshOut.GetTriangle(TriangleID); const FTriData& TriData = AddedTriangles[TriangleID]; FIndex3i TriUV; for (int j = 0; j < 3; ++j) { const FVector2f UV = InstanceUVs.Get(TriData.TriInstances[j], UVLayerIndex); TriUV[j] = UVWelder.FindOrAddUnique(UV, Tri[j]); } UVOverlay->SetTriangle(TriangleID, TriUV); } } } });
772     Вызывает Pending.Add(MoveTemp(UVTask))
776   Если (NormalOverlay != nullptr)
778     Объявляет — UE::Tasks::FTask NormalTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&]() { FNormalWelder NormalWelder; NormalWelder.NormalOverlay = NormalOverlay; for (int32 TriangleID : MeshOut.TriangleIndicesItr()) { const FIndex3i Tri = MeshOut.GetTriangle(TriangleID); const FTriData& TriData = AddedTriangles[TriangleID]; FIndex3i TriNormals; for (int j = 0; j < 3; ++j) { const FVector3f Normal = InstanceNormals.Get(TriData.TriInstances[j]); TriNormals[j] = NormalWelder.FindOrAddUnique(Normal, Tri[j]); } NormalOverlay->SetTriangle(TriangleID, TriNormals); } });
795     Вызывает Pending.Add(MoveTemp(NormalTask))
799   Если (TangentOverlay != nullptr)
801     Объявляет — auto TangentTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&]() { FNormalWelder TangentWelder; TangentWelder.NormalOverlay = TangentOverlay; for (int32 TriangleID : MeshOut.TriangleIndicesItr()) { const FIndex3i Tri = MeshOut.GetTriangle(TriangleID); const FTriData& TriData = AddedTriangles[TriangleID]; FIndex3i TriVector; for (int j = 0; j < 3; ++j) { const FVector3f Vector = InstanceTangents.Get(TriData.TriInstances[j]); TriVector[j] = TangentWelder.FindOrAddUnique(Vector, Tri[j]); } TangentOverlay->SetTriangle(TriangleID, TriVector); } });
818     Вызывает Pending.Add(MoveTemp(TangentTask))
821   Если (BiTangentOverlay != nullptr)
823     Объявляет — auto BiTangentTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&]() { FNormalWelder BiTangentWelder; BiTangentWelder.NormalOverlay = BiTangentOverlay; for (int32 TriangleID : MeshOut.TriangleIndicesItr()) { const FIndex3i Tri = MeshOut.GetTriangle(TriangleID); const FTriData& TriData = AddedTriangles[TriangleID]; FIndex3i TriVector; for (int j = 0; j < 3; ++j) { // compute the bi tangent. const FVertexInstanceID VertexInstanceID = TriData.TriInstances[j]; const FVector3f NormalVector = InstanceNormals.Get(VertexInstanceID); const FVector3f TangentVector = InstanceTangents.Get(VertexInstanceID); const float BiSign = InstanceBiTangentSign.Get(VertexInstanceID); FVector3f BiTangentVector = BiSign * FVector3f::CrossProduct(NormalVector, TangentVector); BiTangentVector.Normalize(); TriVector[j] = BiTangentWelder.FindOrAddUnique(BiTangentVector, Tri[j]); } BiTangentOverlay->SetTriangle(TriangleID, TriVector); } });
848     Вызывает Pending.Add(MoveTemp(BiTangentTask))
851   Если (ColorOverlay != nullptr)
853     Объявляет — auto ColorTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&]() { const FVector4f DefaultColor4 = InstanceColors.GetDefaultValue(); FColorWelder ColorWelder(ColorOverlay); for (int32 TriangleID : MeshOut.TriangleIndicesItr()) { const FIndex3i Tri = MeshOut.GetTriangle(TriangleID); const FTriData& TriData = AddedTriangles[TriangleID]; FIndex3i TriVector; for (int j = 0; j < 3; ++j) { FVector4f InstanceColor4 = InstanceColors.Get(TriData.TriInstances[j], 0); ApplyVertexColorTransform(InstanceColor4); const FVector4f OverlayColor(InstanceColor4.X, InstanceColor4.Y, InstanceColor4.Z, InstanceColor4.W); TriVector[j] = ColorWelder.FindOrAddUnique(OverlayColor, Tri[j]); // need to detect if the vertex instance color actually held any real data.. bFoundNonDefaultVertexInstanceColor |= (InstanceColor4 != DefaultColor4); } ColorOverlay->SetTriangle(TriangleID, TriVector); } });
877     Вызывает Pending.Add(MoveTemp(ColorTask))
880   Если (MaterialIDAttrib != nullptr)
882     Объявляет — auto MaterialTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&]() { for (int32 TriangleID : MeshOut.TriangleIndicesItr()) { const FTriData& TriData = AddedTriangles[TriangleID]; int32 MaterialIndex = TriData.PolygonGroupID; if (PolygonGroupToMaterialIndexMap.IsValidIndex(TriData.PolygonGroupID)) { MaterialIndex = PolygonGroupToMaterialIndexMap[TriData.PolygonGroupID]; } MaterialIDAttrib->SetValue(TriangleID, &MaterialIndex); } });
895     Вызывает Pending.Add(MoveTemp(MaterialTask))
898   Перебор — for (const FSkinWeightsAttribCopyInfo& SkinWeightAttribInfo: SkinWeightAttribs)
900     Объявляет — auto SkinWeightsTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&, SkinWeightAttribInfo]() -> void { for (int32 VertexID: MeshOut.VertexIndicesItr()) { SkinWeightAttribInfo.DynaMeshAttribRef->SetValue(VertexID, SkinWeightAttribInfo.MeshDescAttribRef.Get(VertIDMap[VertexID])); } });
908     Вызывает Pending.Add(MoveTemp(SkinWeightsTask))
911   Перебор — for (const FMorphTargetAttribCopyInfo& MorphTargetAttribInfo : MorphTargetAttribs)
913     Объявляет — auto MorphTargetTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&, MorphTargetAttribInfo]() -> void { for (int32 VertexID: MeshOut.VertexIndicesItr()) { const FVector3f& V = MorphTargetAttribInfo.MeshDescAttribRef.Get(VertIDMap[VertexID]); MorphTargetAttribInfo.DynaMeshAttribRef->SetValue(VertexID, V); } });
921     Вызывает Pending.Add(MoveTemp(MorphTargetTask))
924   Если (BoneNameAttrib != nullptr)
926     Объявляет — auto BonesTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&]() -> void { const int NumBones = Attributes.GetNumBones(); for (int32 BoneID = 0; BoneID < NumBones; ++BoneID) { BoneNameAttrib->SetValue(BoneID, Attributes.GetBoneNames().Get(BoneID)); if (BoneParentIndexAttrib) { BoneParentIndexAttrib->SetValue(BoneID, Attributes.GetBoneParentIndices().Get(BoneID)); } if (BonePoseAttrib) { BonePoseAttrib->SetValue(BoneID, Attributes.GetBonePoses().Get(BoneID)); } if (BoneColorAttrib) { BoneColorAttrib->SetValue(BoneID, Attributes.GetBoneColors().Get(BoneID)); } } });
950     Вызывает Pending.Add(MoveTemp(BonesTask))
954   Цикл — for (int32 GroupLayerIdx = 0; GroupLayerIdx < PolygroupAttribs.Num(); GroupLayerIdx++)
956     Объявляет — auto PolygroupTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&,Index=GroupLayerIdx]() { TTriangleAttributesConstRef<int32> InputGroupSet = PolygroupAttribs[Index]; FDynamicMeshPolygroupAttribute* OutputGroupSet = MeshOut.Attributes()->GetPolygroupLayer(Index); if (ensure(OutputGroupSet)) { OutputGroupSet->SetName(PolygroupAttribNames[Index]); for (int32 tid : MeshOut.TriangleIndicesItr()) { FTriangleID SourceTriangleID = TriIDMap[tid]; int32 GroupID = InputGroupSet.Get(SourceTriangleID); OutputGroupSet->SetValue(tid, &GroupID); } } });
971     Вызывает Pending.Add(MoveTemp(PolygroupTask))
975   Перебор — for (const FTriangleLabelAttribCopyInfo& TriLabelAttrInfo: TriangleLabelAttributes)
977     Объявляет — auto TriangleLabelTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&, TriLabelAttrInfo]() { if (ensure(TriLabelAttrInfo.DynaMeshAttribRef)) { for (int32 tid : MeshOut.TriangleIndicesItr()) { FTriangleID SourceTriangleID = TriIDMap[tid]; TriLabelAttrInfo.DynaMeshAttribRef->SetValue(tid, TriLabelAttrInfo.MeshDescAttribRef.Get(SourceTriangleID)); } } });
988     Вызывает Pending.Add(MoveTemp(TriangleLabelTask))
992   Цикл — for (int32 WeightLayerIdx = 0; WeightLayerIdx < WeightAttribs.Num(); WeightLayerIdx++)
994     Объявляет — auto WeightTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, &WeightAttribs, &WeightAttribNames, &MeshOut, WeightLayerIdx]() { TVertexAttributesConstRef<float> InputWeights = WeightAttribs[WeightLayerIdx]; FDynamicMeshWeightAttribute* OutputWeights = MeshOut.Attributes()->GetWeightLayer(WeightLayerIdx); if (ensure(OutputWeights)) { OutputWeights->SetName(WeightAttribNames[WeightLayerIdx]); for (int32 vid : MeshOut.VertexIndicesItr()) { FVertexID SourceVertexID = VertIDMap[vid]; float Value = InputWeights.Get(SourceVertexID); OutputWeights->SetValue(vid, &Value); } } });
1009     Вызывает Pending.Add(MoveTemp(WeightTask))
1013   Вызывает UE::Tasks::Wait(Pending)
1016   Если (!bSrcIsManifold && bVIDsFromNonManifoldMeshDescriptionAttr)
1018     Объявляет — TArray<int32> TmpVIDMap;
1019     Вызывает TmpVIDMap.SetNumUninitialized(VertIDMap.Num())
1020     Цикл — for (int32 i = 0, I = VertIDMap.Num(); i < I; ++i)
1022       Записывает в TmpVIDMap[i] значение VertIDMap[i].GetValue()
1024     Вызывает FNonManifoldMappingSupport::AttachNonManifoldVertexMappingData(TmpVIDMap, MeshOut)
1028   Если (!bFoundNonDefaultVertexInstanceColor)
1030     Вызывает MeshOut.Attributes()->DisablePrimaryColors()
1035 Если (!bCalculateMaps)
1037   Вызывает TriIDMap.Empty()
1038   Вызывает VertIDMap.Empty()
1041 Объявляет — FDateTime Time_AfterAttribs = FDateTime::Now();
1043 Если (bPrintDebugMessages)
1045   Вызывает UE_LOGF(LogTemp, Warning, "FMeshDescriptionToDynamicMesh:  Conversion Timing: Triangles %fs   Attributbes %fs", (Time_AfterTriangles - Time_AfterVertices).GetTotalSeconds(), (Time_AfterAttribs - Time_AfterTriangles).GetTotalSeconds())
1048   Объявляет — int NumUVs = (MeshOut.HasAttributes() && NumUVLayers > 0) ? MeshOut.Attributes()->PrimaryUV()->MaxElementID() : 0;
1049   Объявляет — int NumNormals = (NormalOverlay != nullptr) ? NormalOverlay->MaxElementID() : 0;
1050   Вызывает UE_LOGF(LogTemp, Warning, "FMeshDescriptionToDynamicMesh:  FDynamicMesh verts %d triangles %d (primary) uvs %d normals %d", MeshOut.MaxVertexID(), MeshOut.MaxTriangleID(), NumUVs, NumNormals)
```

<a id="sym-1464000"></a>

## FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0102

Source/Runtime/MeshConversion/Private/MeshDescriptionToDynamicMesh.cpp, строка 245 · function

```
int32 FMeshDescriptionToDynamicMesh::Convert::__anon05dc941b0102(FPolygonGroupID GroupID)
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [&CompactedPolygonGroupMap]
246 Возвращает CompactedPolygonGroupMap.IsEmpty() ? GroupID.GetValue() : CompactedPolygonGroupMap[GroupID.GetValue()]
```

