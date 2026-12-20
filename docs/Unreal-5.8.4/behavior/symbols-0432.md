# Записи 431001–432000

[По модулям](README.md) · [Предыдущий том](symbols-0431.md) · [Следующий том](symbols-0433.md)

<a id="sym-431001"></a>

## FAndroidMediaPlayer::GetTrackDisplayName

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 100 · prototype

```
FText FAndroidMediaPlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0431.md#sym-430946)

<a id="sym-431002"></a>

## FAndroidMediaPlayer::GetTrackFormat

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 101 · prototype

```
int32 FAndroidMediaPlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0431.md#sym-430947)

<a id="sym-431003"></a>

## FAndroidMediaPlayer::GetTrackLanguage

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 102 · prototype

```
FString FAndroidMediaPlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0431.md#sym-430948)

<a id="sym-431004"></a>

## FAndroidMediaPlayer::GetTrackName

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 103 · prototype

```
FString FAndroidMediaPlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0431.md#sym-430949)

<a id="sym-431005"></a>

## FAndroidMediaPlayer::GetVideoTrackFormat

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 104 · prototype

```
bool FAndroidMediaPlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0431.md#sym-430950)

<a id="sym-431006"></a>

## FAndroidMediaPlayer::SelectTrack

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 105 · prototype

```
bool FAndroidMediaPlayer::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0431.md#sym-430951)

<a id="sym-431007"></a>

## FAndroidMediaPlayer::SetTrackFormat

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 106 · prototype

```
bool FAndroidMediaPlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0431.md#sym-430952)

<a id="sym-431008"></a>

## FAndroidMediaPlayer::HandleApplicationHasEnteredForeground

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 111 · prototype

```
void FAndroidMediaPlayer::HandleApplicationHasEnteredForeground()
```

[Разбор связанной реализации](symbols-0431.md#sym-430966)

Комментарий исходника

```
Callback for when the application resumed in the foreground.
```

<a id="sym-431009"></a>

## FAndroidMediaPlayer::HandleApplicationWillEnterBackground

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaPlayer.h, строка 114 · prototype

```
void FAndroidMediaPlayer::HandleApplicationWillEnterBackground()
```

[Разбор связанной реализации](symbols-0431.md#sym-430965)

Комментарий исходника

```
Callback for when the application is being paused in the background.
```

<a id="sym-431010"></a>

## FAndroidMediaTextureSample::FAndroidMediaTextureSample

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 36 · function

```
FAndroidMediaTextureSample::FAndroidMediaTextureSample()
```

AST · строки 36–45

```
37 Инициализирует — : Buffer(nullptr) , BufferSize(0) , ExternalTexture(false) , Dim(FIntPoint::ZeroValue) , Duration(FTimespan::Zero()) , Time(FTimespan::Zero()) , ScaleRotation(FLinearColor(1.0f, 0.0f, 0.0f, 1.0f)) , Offset(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
45 Пустое тело функции.
```

<a id="sym-431011"></a>

## FAndroidMediaTextureSample::~FAndroidMediaTextureSample

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 48 · function

```
FAndroidMediaTextureSample::~FAndroidMediaTextureSample()
```

AST · строки 48–56

```
50 Если (BufferSize > 0)
52   Вызывает FMemory::Free(Buffer)
55 Вызывает MediaFrameData.CleanUp()
```

<a id="sym-431012"></a>

## FAndroidMediaTextureSample::GetMutableBuffer

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 65 · function

```
void * FAndroidMediaTextureSample::GetMutableBuffer()
```

AST · строки 65–68

```
67 Возвращает Buffer
```

<a id="sym-431013"></a>

## FAndroidMediaTextureSample::Initialize

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 77 · function

```
bool FAndroidMediaTextureSample::Initialize(const FIntPoint & InDim,FTimespan InDuration)
```

AST · строки 77–90

```
79 Если (InDim.GetMin() <= 0)
81   Возвращает false
84 Записывает в Dim значение InDim
85 Записывает в Duration значение InDuration
86 Записывает в Time значение FTimespan::Zero()
87 Записывает в ExternalTexture значение false
89 Возвращает true
```

<a id="sym-431014"></a>

## FAndroidMediaTextureSample::InitializeExternalTexture

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 95 · function

```
void FAndroidMediaTextureSample::InitializeExternalTexture(FTimespan InTime)
```

AST · строки 95–99

```
97 Записывает в Time значение InTime
98 Записывает в ExternalTexture значение true
```

<a id="sym-431015"></a>

## FAndroidMediaTextureSample::InitializeBuffer

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 109 · function

```
void FAndroidMediaTextureSample::InitializeBuffer(void * InBuffer,FTimespan InTime,bool Copy)
```

AST · строки 109–143

```
111 Записывает в Time значение InTime
113 Если (Copy)
115   Объявляет — const SIZE_T RequiredBufferSize = Dim.X * Dim.Y * sizeof(int32);
117   Если (BufferSize < RequiredBufferSize)
119     Если (BufferSize == 0)
121       Записывает в Buffer значение FMemory::Malloc(RequiredBufferSize)
123     Иначе
125       Записывает в Buffer значение FMemory::Realloc(Buffer, RequiredBufferSize)
128     Записывает в BufferSize значение RequiredBufferSize
131   Вызывает FMemory::Memcpy(Buffer, InBuffer, RequiredBufferSize)
133 Иначе
135   Если (BufferSize > 0)
137     Вызывает FMemory::Free(Buffer)
138     Записывает в BufferSize значение 0
141   Записывает в Buffer значение InBuffer
```

<a id="sym-431016"></a>

## FAndroidMediaTextureSample::InitializeTexture

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 154 · function

```
FRHITexture * FAndroidMediaTextureSample::InitializeTexture(FRHICommandListBase & RHICmdList,FTimespan InTime)
```

AST · строки 154–175

```
156 Вызывает check(IsInRenderingThread() || IsInRHIThread())
158 Записывает в Time значение InTime
160 Если (Texture.IsValid() && (Texture->GetSizeXY() == Dim))
162   Возвращает Texture
165 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DummyTexture2D")) .SetExtent(Dim) .SetFormat(PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::SRGB | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
172 Записывает в Texture значение RHICmdList.CreateTexture(Desc)
174 Возвращает Texture
```

<a id="sym-431017"></a>

## FAndroidMediaTextureSample::InitializeMediaFrameData

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 185 · function

```
void FAndroidMediaTextureSample::InitializeMediaFrameData(jobject InFrameData,FTimespan InTime)
```

AST · строки 185–190

```
187 Вызывает MediaFrameData.CleanUp()
188 Вызывает MediaFrameData.Set(InFrameData)
189 Записывает в Time значение InTime
```

<a id="sym-431018"></a>

## FAndroidMediaTextureSample::SetScaleRotationOffset

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 198 · function

```
void FAndroidMediaTextureSample::SetScaleRotationOffset(FVector4 & InScaleRotation,FVector4 & InOffset)
```

AST · строки 198–202

```
200 Записывает в ScaleRotation значение FLinearColor(InScaleRotation.X, InScaleRotation.Y, InScaleRotation.Z, InScaleRotation.W)
201 Записывает в Offset значение FLinearColor(InOffset.X, InOffset.Y, InOffset.Z, InOffset.W)
```

<a id="sym-431019"></a>

## FAndroidMediaTextureSample::GetBuffer

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 208 · function

```
const void * FAndroidMediaTextureSample::GetBuffer()
```

AST · строки 208–211

```
210 Возвращает Buffer
```

<a id="sym-431020"></a>

## FAndroidMediaTextureSample::GetDim

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 213 · function

```
FIntPoint FAndroidMediaTextureSample::GetDim() const
```

AST · строки 213–216

```
215 Возвращает Dim
```

<a id="sym-431021"></a>

## FAndroidMediaTextureSample::GetDuration

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 218 · function

```
FTimespan FAndroidMediaTextureSample::GetDuration() const
```

AST · строки 218–221

```
220 Возвращает Duration
```

<a id="sym-431022"></a>

## FAndroidMediaTextureSample::GetFormat

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 223 · function

```
EMediaTextureSampleFormat FAndroidMediaTextureSample::GetFormat() const
```

AST · строки 223–226

```
225 Возвращает EMediaTextureSampleFormat::CharBGRA
```

<a id="sym-431023"></a>

## FAndroidMediaTextureSample::GetOutputDim

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 228 · function

```
FIntPoint FAndroidMediaTextureSample::GetOutputDim() const
```

AST · строки 228–231

```
230 Возвращает Dim
```

<a id="sym-431024"></a>

## FAndroidMediaTextureSample::GetStride

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 233 · function

```
uint32 FAndroidMediaTextureSample::GetStride() const
```

AST · строки 233–236

```
235 Возвращает Dim.X * sizeof(int32)
```

<a id="sym-431025"></a>

## FAndroidMediaTextureSample::GetTexture

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 240 · function

```
FRHITexture * FAndroidMediaTextureSample::GetTexture() const
```

Возвращает результат Texture.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает Texture.GetReference()
```

<a id="sym-431026"></a>

## FAndroidMediaTextureSample::GetTime

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 247 · function

```
FMediaTimeStamp FAndroidMediaTextureSample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-431027"></a>

## FAndroidMediaTextureSample::IsExternalImage

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 252 · function

```
bool FAndroidMediaTextureSample::IsExternalImage() const
```

AST · строки 252–255

```
254 Возвращает ExternalTexture
```

<a id="sym-431028"></a>

## FAndroidMediaTextureSample::UpdateTimeDuration

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 257 · function

```
void FAndroidMediaTextureSample::UpdateTimeDuration(FTimespan InTime,FTimespan InDuration)
```

AST · строки 257–261

```
259 Записывает в Time значение InTime
260 Записывает в Duration значение InDuration
```

<a id="sym-431029"></a>

## FAndroidMediaTextureSample::IsCacheable

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 263 · function

```
bool FAndroidMediaTextureSample::IsCacheable() const
```

AST · строки 263–270

```
265 Ветка препроцессора — #if WITH_ENGINE
266   Возвращает true
267   Ветка препроцессора — #else
268     Возвращает (BufferSize > 0)
```

<a id="sym-431030"></a>

## FAndroidMediaTextureSample::IsOutputSrgb

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 272 · function

```
bool FAndroidMediaTextureSample::IsOutputSrgb() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 272–275

```
274 Возвращает true
```

<a id="sym-431031"></a>

## FAndroidMediaTextureSample::GetScaleRotation

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 277 · function

```
FLinearColor FAndroidMediaTextureSample::GetScaleRotation() const
```

AST · строки 277–280

```
279 Возвращает ScaleRotation
```

<a id="sym-431032"></a>

## FAndroidMediaTextureSample::GetOffset

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 282 · function

```
FLinearColor FAndroidMediaTextureSample::GetOffset() const
```

AST · строки 282–285

```
284 Возвращает Offset
```

<a id="sym-431033"></a>

## FAndroidMediaTextureSample::GetMediaTextureSampleConverter

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 287 · function

```
IMediaTextureSampleConverter * FAndroidMediaTextureSample::GetMediaTextureSampleConverter()
```

AST · строки 287–295

```
289 Если (MediaFrameData)
291   Возвращает this
294 Возвращает nullptr
```

<a id="sym-431034"></a>

## FAndroidMediaTextureSample::IsReadyForReuse

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 298 · function

```
bool FAndroidMediaTextureSample::IsReadyForReuse()
```

AST · строки 298–305

```
300 Если (MediaFrameData)
302   Возвращает MediaFrameData.IsReadyToClean()
304 Возвращает true
```

<a id="sym-431035"></a>

## FAndroidMediaTextureSample::ShutdownPoolable

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 307 · function

```
void FAndroidMediaTextureSample::ShutdownPoolable()
```

AST · строки 307–320

```
312 Если (BufferSize > 0)
314   Вызывает FMemory::Free(Buffer)
315   Записывает в BufferSize значение 0
316   Записывает в Buffer значение nullptr
319 Вызывает MediaFrameData.CleanUp()
```

<a id="sym-431036"></a>

## FAndroidMediaTextureSample::Convert

Plugins/Media/AndroidMedia/Source/AndroidMedia/Private/Player/AndroidMediaTextureSample.h, строка 325 · function

```
bool FAndroidMediaTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 325–340

```
327 Если (!MediaFrameData)
329   Возвращает false
332 Если (FAndroidMisc::ShouldUseVulkan())
334   Возвращает MediaFrameData.ExtractToTextureVulkan(RHICmdList, InDstTexture, this)
336 Иначе
338   Возвращает MediaFrameData.ExtractToTextureOES(RHICmdList, InDstTexture, this)
```

<a id="sym-431037"></a>

## IAndroidMediaModule::CreatePlayer

Plugins/Media/AndroidMedia/Source/AndroidMedia/Public/IAndroidMediaModule.h, строка 26 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IAndroidMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-431038"></a>

## IAndroidMediaModule::~IAndroidMediaModule

Plugins/Media/AndroidMedia/Source/AndroidMedia/Public/IAndroidMediaModule.h, строка 31 · prototype

```
IAndroidMediaModule::~IAndroidMediaModule()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431039"></a>

## UAndroidFileMediaSourceFactory::UAndroidFileMediaSourceFactory

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/Private/AndroidFileMediaSourceFactory.cpp, строка 12 · function

```
UAndroidFileMediaSourceFactory::UAndroidFileMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–22

```
13 Инициализирует — : Super(ObjectInitializer)
15 Вызывает Formats.Add(TEXT("3gpp;3GPP Multimedia File"))
16 Вызывает Formats.Add(TEXT("aac;MPEG-2 Advanced Audio Coding File"))
17 Вызывает Formats.Add(TEXT("mp4;MPEG-4 Movie"))
18 Вызывает Formats.Add(TEXT("webm;WEBM Movie"))
20 Записывает в SupportedClass значение UFileMediaSource::StaticClass()
21 Записывает в bEditorImport значение true
```

<a id="sym-431040"></a>

## UAndroidFileMediaSourceFactory::FactoryCanImport

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/Private/AndroidFileMediaSourceFactory.cpp, строка 28 · function

```
bool UAndroidFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-431041"></a>

## UAndroidFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/Private/AndroidFileMediaSourceFactory.cpp, строка 34 · function

```
UObject * UAndroidFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 34–40

```
36 Объявляет — UFileMediaSource* MediaSource = NewObject<UFileMediaSource>(InParent, InClass, InName, Flags);
37 Вызывает MediaSource->SetFilePath(CurrentFilename)
39 Возвращает MediaSource
```

<a id="sym-431042"></a>

## UAndroidFileMediaSourceFactory::FactoryCanImport

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/Private/AndroidFileMediaSourceFactory.h, строка 21 · prototype

```
bool UAndroidFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0432.md#sym-431040)

<a id="sym-431043"></a>

## UAndroidFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/Private/AndroidFileMediaSourceFactory.h, строка 22 · prototype

```
UObject * UAndroidFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0432.md#sym-431041)

<a id="sym-431044"></a>

## FAndroidMediaEditorModule::StartupModule

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/Private/AndroidMediaEditorModule.cpp, строка 16 · function

```
void FAndroidMediaEditorModule::StartupModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-431045"></a>

## FAndroidMediaEditorModule::ShutdownModule

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/Private/AndroidMediaEditorModule.cpp, строка 17 · function

```
void FAndroidMediaEditorModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-431046"></a>

## IMPLEMENT_MODULE

Plugins/Media/AndroidMedia/Source/AndroidMediaEditor/Private/AndroidMediaEditorModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FAndroidMediaEditorModule,AndroidMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-431047"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogAndroidMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-431048"></a>

## FAndroidMediaFactoryModule::CanPlayUrl

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 31 · function

```
bool FAndroidMediaFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 31–34

```
33 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-431049"></a>

## FAndroidMediaFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 36 · function

```
int32 FAndroidMediaFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 36–79

```
38 Объявляет — FString Scheme;
39 Объявляет — FString Location;
42 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
44   Если (OutErrors != nullptr)
46     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
49   Возвращает 0
52 Если (!SupportedUriSchemes.Contains(Scheme))
54   Если (OutErrors != nullptr)
56     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
59   Возвращает 0
63 Если (Scheme == TEXT("file"))
65   Объявляет — const FString Extension = FPaths::GetExtension(Location, false);
67   Если (!SupportedFileExtensions.Contains(Extension))
69     Если (OutErrors != nullptr)
71       Вызывает OutErrors->Add(FText::Format(LOCTEXT("ExtensionNotSupported", "The file extension '{0}' is not supported"), FText::FromString(Extension)))
74     Возвращает 0
78 Возвращает 80
```

<a id="sym-431050"></a>

## FAndroidMediaFactoryModule::CreatePlayer

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 81 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FAndroidMediaFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 81–85

```
83 Объявляет — auto AndroidMediaModule = FModuleManager::LoadModulePtr<IAndroidMediaModule>("AndroidMedia");
84 Возвращает (AndroidMediaModule != nullptr) ? AndroidMediaModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-431051"></a>

## FAndroidMediaFactoryModule::GetDisplayName

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 87 · function

```
FText FAndroidMediaFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "Android Media". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает LOCTEXT("MediaPlayerDisplayName", "Android Media")
```

<a id="sym-431052"></a>

## FAndroidMediaFactoryModule::GetPlayerName

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 92 · function

```
FName FAndroidMediaFactoryModule::GetPlayerName() const
```

AST · строки 92–96

```
94 Объявляет — static FName PlayerName(TEXT("AndroidMedia"));
95 Возвращает PlayerName
```

<a id="sym-431053"></a>

## FAndroidMediaFactoryModule::GetPlayerPluginGUID

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 98 · function

```
FGuid FAndroidMediaFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 98–102

```
100 Объявляет — static FGuid PlayerPluginGUID(0x894a9ab3, 0xb44d4373, 0x87a7dd0c, 0x9cbd9613);
101 Возвращает PlayerPluginGUID
```

<a id="sym-431054"></a>

## FAndroidMediaFactoryModule::GetSupportedPlatforms

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 104 · function

```
const TArray<FString> & FAndroidMediaFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 104–107

```
106 Возвращает SupportedPlatforms
```

<a id="sym-431055"></a>

## FAndroidMediaFactoryModule::SupportsFeature

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 109 · function

```
bool FAndroidMediaFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 109–114

```
111 Возвращает ((Feature == EMediaFeature::AudioTracks) || (Feature == EMediaFeature::VideoSamples) || (Feature == EMediaFeature::VideoTracks))
```

<a id="sym-431056"></a>

## FAndroidMediaFactoryModule::StartupModule

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 120 · function

```
void FAndroidMediaFactoryModule::StartupModule()
```

AST · строки 120–149

```
123 Вызывает SupportedFileExtensions.Add(TEXT("3gpp"))
124 Вызывает SupportedFileExtensions.Add(TEXT("aac"))
125 Вызывает SupportedFileExtensions.Add(TEXT("mp4"))
126 Вызывает SupportedFileExtensions.Add(TEXT("m3u8"))
127 Вызывает SupportedFileExtensions.Add(TEXT("webm"))
130 Вызывает SupportedPlatforms.Add(TEXT("Android"))
133 Вызывает SupportedUriSchemes.Add(TEXT("file"))
134 Вызывает SupportedUriSchemes.Add(TEXT("http"))
135 Вызывает SupportedUriSchemes.Add(TEXT("httpd"))
136 Вызывает SupportedUriSchemes.Add(TEXT("https"))
137 Вызывает SupportedUriSchemes.Add(TEXT("mms"))
138 Вызывает SupportedUriSchemes.Add(TEXT("rtsp"))
139 Вызывает SupportedUriSchemes.Add(TEXT("rtspt"))
140 Вызывает SupportedUriSchemes.Add(TEXT("rtspu"))
143 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
145 Если (MediaModule != nullptr)
147   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-431057"></a>

## FAndroidMediaFactoryModule::ShutdownModule

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 151 · function

```
void FAndroidMediaFactoryModule::ShutdownModule()
```

AST · строки 151–160

```
154 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
156 Если (MediaModule != nullptr)
158   Вызывает MediaModule->UnregisterPlayerFactory(*this)
```

<a id="sym-431058"></a>

## IMPLEMENT_MODULE

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryModule.cpp, строка 177 · prototype

```
IMPLEMENT_MODULE(FAndroidMediaFactoryModule,AndroidMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-431059"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaFactoryPrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAndroidMediaFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the AndroidMediaFactory module.
```

<a id="sym-431060"></a>

## UAndroidMediaSettings::UAndroidMediaSettings

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Private/AndroidMediaSettings.cpp, строка 11 · function

```
UAndroidMediaSettings::UAndroidMediaSettings()
```

AST · строки 11–13

```
12 Инициализирует — : CacheableVideoSampleBuffers(false)
13 Пустое тело функции.
```

<a id="sym-431061"></a>

## UAndroidMediaSettings::UAndroidMediaSettings

Plugins/Media/AndroidMedia/Source/AndroidMediaFactory/Public/AndroidMediaSettings.h, строка 45 · prototype

```
UE_API UAndroidMediaSettings::UAndroidMediaSettings()
```

[Разбор связанной реализации](symbols-0432.md#sym-431060)

Комментарий исходника

```
Default constructor.
```

<a id="sym-431062"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/AppleProResDecoderElectraModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogProResElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-431063"></a>

## FAppleProResElectraDecoderModule::StartupModule

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/AppleProResDecoderElectraModule.cpp, строка 14 · function

```
void FAppleProResElectraDecoderModule::StartupModule()
```

Передаёт управление FElectraMediaProResDecoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FElectraMediaProResDecoder::Startup()
```

<a id="sym-431064"></a>

## FAppleProResElectraDecoderModule::ShutdownModule

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/AppleProResDecoderElectraModule.cpp, строка 19 · function

```
void FAppleProResElectraDecoderModule::ShutdownModule()
```

Передаёт управление FElectraMediaProResDecoder::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FElectraMediaProResDecoder::Shutdown()
```

<a id="sym-431065"></a>

## FAppleProResElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/AppleProResDecoderElectraModule.cpp, строка 24 · function

```
bool FAppleProResElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-431066"></a>

## IMPLEMENT_MODULE

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/AppleProResDecoderElectraModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FAppleProResElectraDecoderModule,AppleProResDecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-431067"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/AppleProResDecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogProResElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-431068"></a>

## FElectraMediaProResDecoder::Startup

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/ElectraMediaProResDecoder.h, строка 9 · prototype

```
void FElectraMediaProResDecoder::Startup()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431154) · [вариант 2](symbols-0432.md#sym-431242)

Употребления имени в той же области · [строка 16](symbols-0432.md#sym-431063)

<a id="sym-431069"></a>

## FElectraMediaProResDecoder::Shutdown

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/ElectraMediaProResDecoder.h, строка 10 · prototype

```
void FElectraMediaProResDecoder::Shutdown()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431155) · [вариант 2](symbols-0432.md#sym-431243)

Употребления имени в той же области · [строка 21](symbols-0432.md#sym-431064)

<a id="sym-431070"></a>

## FVideoDecoderOutputProResElectra::~FVideoDecoderOutputProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 47 · function

```
FVideoDecoderOutputProResElectra::~FVideoDecoderOutputProResElectra()
```

Передаёт управление ReleaseOutputBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает ReleaseOutputBuffer()
```

<a id="sym-431071"></a>

## FVideoDecoderOutputProResElectra::GetPTS

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 52 · function

```
FTimespan FVideoDecoderOutputProResElectra::GetPTS() const
```

AST · строки 52–53

```
53 Возвращает PTS
```

<a id="sym-431072"></a>

## FVideoDecoderOutputProResElectra::GetUserValue

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 54 · function

```
uint64 FVideoDecoderOutputProResElectra::GetUserValue() const
```

AST · строки 54–55

```
55 Возвращает UserValue
```

<a id="sym-431073"></a>

## FVideoDecoderOutputProResElectra::GetOutputType

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 57 · function

```
EOutputType FVideoDecoderOutputProResElectra::GetOutputType() const
```

AST · строки 57–58

```
58 Возвращает EOutputType::Output
```

<a id="sym-431074"></a>

## FVideoDecoderOutputProResElectra::GetWidth

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 59 · function

```
int32 FVideoDecoderOutputProResElectra::GetWidth() const
```

AST · строки 59–60

```
60 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-431075"></a>

## FVideoDecoderOutputProResElectra::GetHeight

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 61 · function

```
int32 FVideoDecoderOutputProResElectra::GetHeight() const
```

AST · строки 61–62

```
62 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-431076"></a>

## FVideoDecoderOutputProResElectra::GetDecodedWidth

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 63 · function

```
int32 FVideoDecoderOutputProResElectra::GetDecodedWidth() const
```

AST · строки 63–64

```
64 Возвращает Width
```

<a id="sym-431077"></a>

## FVideoDecoderOutputProResElectra::GetDecodedHeight

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 65 · function

```
int32 FVideoDecoderOutputProResElectra::GetDecodedHeight() const
```

AST · строки 65–66

```
66 Возвращает Height
```

<a id="sym-431078"></a>

## FVideoDecoderOutputProResElectra::GetCropValues

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 67 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputProResElectra::GetCropValues() const
```

AST · строки 67–68

```
68 Возвращает Crop
```

<a id="sym-431079"></a>

## FVideoDecoderOutputProResElectra::GetAspectRatioW

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 69 · function

```
int32 FVideoDecoderOutputProResElectra::GetAspectRatioW() const
```

AST · строки 69–70

```
70 Возвращает AspectW
```

<a id="sym-431080"></a>

## FVideoDecoderOutputProResElectra::GetAspectRatioH

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 71 · function

```
int32 FVideoDecoderOutputProResElectra::GetAspectRatioH() const
```

AST · строки 71–72

```
72 Возвращает AspectH
```

<a id="sym-431081"></a>

## FVideoDecoderOutputProResElectra::GetFrameRateNumerator

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 73 · function

```
int32 FVideoDecoderOutputProResElectra::GetFrameRateNumerator() const
```

AST · строки 73–74

```
74 Возвращает FrameRateN
```

<a id="sym-431082"></a>

## FVideoDecoderOutputProResElectra::GetFrameRateDenominator

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 75 · function

```
int32 FVideoDecoderOutputProResElectra::GetFrameRateDenominator() const
```

AST · строки 75–76

```
76 Возвращает FrameRateD
```

<a id="sym-431083"></a>

## FVideoDecoderOutputProResElectra::GetNumberOfBits

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 77 · function

```
int32 FVideoDecoderOutputProResElectra::GetNumberOfBits() const
```

AST · строки 77–78

```
78 Возвращает NumBits
```

<a id="sym-431084"></a>

## FVideoDecoderOutputProResElectra::GetExtraValues

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 79 · function

```
void FVideoDecoderOutputProResElectra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–80

```
80 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-431085"></a>

## FVideoDecoderOutputProResElectra::GetPlatformOutputHandle

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 81 · function

```
void * FVideoDecoderOutputProResElectra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 81–88

```
83 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
85   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputProResElectra*>(this))
87 Возвращает nullptr
```

<a id="sym-431086"></a>

## FVideoDecoderOutputProResElectra::CopyPlatformImage

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 89 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputProResElectra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 89–90

```
90 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-431087"></a>

## FVideoDecoderOutputProResElectra::GetCodec4CC

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 93 · function

```
uint32 FVideoDecoderOutputProResElectra::GetCodec4CC() const
```

AST · строки 93–96

```
95 Возвращает Codec4CC
```

<a id="sym-431088"></a>

## FVideoDecoderOutputProResElectra::GetNumberOfBuffers

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 97 · function

```
int32 FVideoDecoderOutputProResElectra::GetNumberOfBuffers() const
```

AST · строки 97–100

```
99 Возвращает 1
```

<a id="sym-431089"></a>

## FVideoDecoderOutputProResElectra::GetBufferDataByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 101 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputProResElectra::GetBufferDataByIndex(int32 InBufferIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–104

```
103 Возвращает nullptr
```

<a id="sym-431090"></a>

## FVideoDecoderOutputProResElectra::GetBufferTextureByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 105 · function

```
void * FVideoDecoderOutputProResElectra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 105–108

```
107 Возвращает InBufferIndex == 0 ? ImageBuffer : nullptr
```

<a id="sym-431091"></a>

## FVideoDecoderOutputProResElectra::GetBufferTextureSyncByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 109 · function

```
bool FVideoDecoderOutputProResElectra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–112

```
111 Возвращает false
```

<a id="sym-431092"></a>

## FVideoDecoderOutputProResElectra::GetBufferFormatByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 113 · function

```
EPixelFormat FVideoDecoderOutputProResElectra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 113–116

```
115 Возвращает PixelFormat
```

<a id="sym-431093"></a>

## FVideoDecoderOutputProResElectra::GetBufferEncodingByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 117 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputProResElectra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 117–120

```
119 Возвращает PixelEncoding
```

<a id="sym-431094"></a>

## FVideoDecoderOutputProResElectra::GetBufferPitchByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 121 · function

```
int32 FVideoDecoderOutputProResElectra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 121–124

```
123 Возвращает Pitch
```

<a id="sym-431095"></a>

## FVideoDecoderOutputProResElectra::ReleaseOutputBuffer

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 127 · function

```
void FVideoDecoderOutputProResElectra::ReleaseOutputBuffer()
```

AST · строки 127–134

```
129 Если (ImageBuffer)
131   Вызывает CFRelease(ImageBuffer)
132   Записывает в ImageBuffer значение nullptr
```

<a id="sym-431096"></a>

## FVideoDecoderProResElectra::GetConfigurationOptions

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 164 · function

```
void FVideoDecoderProResElectra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 164–168

```
166 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
167 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
```

<a id="sym-431097"></a>

## FVideoDecoderProResElectra::FVideoDecoderProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 171 · prototype

```
FVideoDecoderProResElectra::FVideoDecoderProResElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431156) · [вариант 2](symbols-0432.md#sym-431244)

<a id="sym-431098"></a>

## FVideoDecoderProResElectra::~FVideoDecoderProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 172 · prototype

```
FVideoDecoderProResElectra::~FVideoDecoderProResElectra()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431157) · [вариант 2](symbols-0432.md#sym-431245)

<a id="sym-431099"></a>

## FVideoDecoderProResElectra::GetType

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 174 · function

```
IElectraDecoder::EType FVideoDecoderProResElectra::GetType() const
```

AST · строки 174–175

```
175 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-431100"></a>

## FVideoDecoderProResElectra::GetFeatures

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 177 · prototype

```
void FVideoDecoderProResElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431159) · [вариант 2](symbols-0432.md#sym-431246)

Употребления имени в той же области · [строка 194](symbols-0432.md#sym-431110) · [строка 222](symbols-0432.md#sym-431220)

<a id="sym-431101"></a>

## FVideoDecoderProResElectra::GetError

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 179 · prototype

```
FError FVideoDecoderProResElectra::GetError() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431160) · [вариант 2](symbols-0432.md#sym-431247)

<a id="sym-431102"></a>

## FVideoDecoderProResElectra::Close

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 181 · prototype

```
void FVideoDecoderProResElectra::Close()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431161) · [вариант 2](symbols-0432.md#sym-431249)

Употребления имени в той же области · [строка 668](symbols-0432.md#sym-431157) · [строка 549](symbols-0432.md#sym-431245)

<a id="sym-431103"></a>

## FVideoDecoderProResElectra::IsCompatibleWith

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 182 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderProResElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431164) · [вариант 2](symbols-0432.md#sym-431250)

<a id="sym-431104"></a>

## FVideoDecoderProResElectra::ResetToCleanStart

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 183 · prototype

```
bool FVideoDecoderProResElectra::ResetToCleanStart()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431162) · [вариант 2](symbols-0432.md#sym-431251)

Употребления имени в той же области · [строка 700](symbols-0432.md#sym-431161) · [строка 572](symbols-0432.md#sym-431249) · [строка 949](symbols-0432.md#sym-431256)

<a id="sym-431105"></a>

## FVideoDecoderProResElectra::DecodeAccessUnit

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 185 · prototype

```
EDecoderError FVideoDecoderProResElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431167) · [вариант 2](symbols-0432.md#sym-431254)

<a id="sym-431106"></a>

## FVideoDecoderProResElectra::SendEndOfData

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 186 · prototype

```
EDecoderError FVideoDecoderProResElectra::SendEndOfData()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431169) · [вариант 2](symbols-0432.md#sym-431255)

<a id="sym-431107"></a>

## FVideoDecoderProResElectra::Flush

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 187 · prototype

```
EDecoderError FVideoDecoderProResElectra::Flush()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431170) · [вариант 2](symbols-0432.md#sym-431256)

<a id="sym-431108"></a>

## FVideoDecoderProResElectra::HaveOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 188 · prototype

```
EOutputStatus FVideoDecoderProResElectra::HaveOutput()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431171) · [вариант 2](symbols-0432.md#sym-431257)

<a id="sym-431109"></a>

## FVideoDecoderProResElectra::GetOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 189 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderProResElectra::GetOutput()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431172) · [вариант 2](symbols-0432.md#sym-431258)

<a id="sym-431110"></a>

## FVideoDecoderProResElectra::CreateBitstreamProcessor

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 191 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderProResElectra::CreateBitstreamProcessor()
```

AST · строки 191–196

```
193 Объявляет — TMap<FString, FVariant> DecoderFeatures;
194 Вызывает GetFeatures(DecoderFeatures)
195 Возвращает FElectraDecoderBitstreamProcessorGenericVideo::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-431111"></a>

## FVideoDecoderProResElectra::Suspend

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 198 · prototype

```
void FVideoDecoderProResElectra::Suspend()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431173) · [вариант 2](symbols-0432.md#sym-431221)

<a id="sym-431112"></a>

## FVideoDecoderProResElectra::Resume

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 199 · prototype

```
void FVideoDecoderProResElectra::Resume()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431174) · [вариант 2](symbols-0432.md#sym-431222)

<a id="sym-431113"></a>

## FVideoDecoderProResElectra::Make4CC

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 202 · function

```
uint32 FVideoDecoderProResElectra::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 202–205

```
204 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-431114"></a>

## FVideoDecoderProResElectra::FProResHeader::Reset

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 245 · function

```
void FVideoDecoderProResElectra::FProResHeader::Reset()
```

AST · строки 245–260

```
247 Записывает в FrameSizeInBytes значение 0
248 Записывает в FrameType значение 0
249 Записывает в HeaderSize значение 0
250 Записывает в Version значение 0
251 Записывает в CreatorID значение 0
252 Записывает в FrameWidth значение 0
253 Записывает в FrameHeight значение 0
254 Записывает в FrameFlags значение 0
255 Записывает в Reserved1 значение 0
256 Записывает в ColorPrimaries значение 0
257 Записывает в ColorTransferFunction значение 0
258 Записывает в ColorMatrix значение 0
259 Записывает в SourcePixFormat значение 0
```

<a id="sym-431115"></a>

## FVideoDecoderProResElectra::FProResHeader::GetChromaType

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 261 · function

```
EChromaType FVideoDecoderProResElectra::FProResHeader::GetChromaType() const
```

AST · строки 261–269

```
263 Выбор ветви — switch(FrameFlags >> 6)
265   Ветка 2
265     Возвращает EChromaType::Chroma422
266   Ветка 3
266     Возвращает EChromaType::Chroma444
267   Ветка default
267     Возвращает EChromaType::Unknown
```

<a id="sym-431116"></a>

## FVideoDecoderProResElectra::FProResHeader::GetStructureType

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 270 · function

```
EStructureType FVideoDecoderProResElectra::FProResHeader::GetStructureType() const
```

AST · строки 270–279

```
272 Выбор ветви — switch((FrameFlags >> 2) & 3)
274   Ветка 0
274     Возвращает EStructureType::Progressive
275   Ветка 1
275     Возвращает EStructureType::TopFieldFirst
276   Ветка 2
276     Возвращает EStructureType::BottomFieldFirst
277   Ветка default
277     Возвращает EStructureType::Unknown
```

<a id="sym-431117"></a>

## FVideoDecoderProResElectra::FProResHeader::GetSourcePixFormat

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 280 · function

```
ESourcePixFormat FVideoDecoderProResElectra::FProResHeader::GetSourcePixFormat() const
```

AST · строки 280–299

```
282 Выбор ветви — switch(SourcePixFormat >> 4)
284   Ветка 0
284     Возвращает ESourcePixFormat::Unknown
285   Ветка 1
285     Возвращает ESourcePixFormat::Twovuy
286   Ветка 2
286     Возвращает ESourcePixFormat::v210
287   Ветка 3
287     Возвращает ESourcePixFormat::v216
288   Ветка 4
288     Возвращает ESourcePixFormat::r408
289   Ветка 5
289     Возвращает ESourcePixFormat::v408
290   Ветка 6
290     Возвращает ESourcePixFormat::r4fl
291   Ветка 7
291     Возвращает ESourcePixFormat::RGB
292   Ветка 8
292     Возвращает ESourcePixFormat::BGRA
293   Ветка 9
293     Возвращает ESourcePixFormat::n302
294   Ветка 10
294     Возвращает ESourcePixFormat::b64a
295   Ветка 11
295     Возвращает ESourcePixFormat::R10k
296   Ветка 12
296     Возвращает ESourcePixFormat::l302
297   Ветка default
297     Возвращает ESourcePixFormat::Invalid
```

<a id="sym-431118"></a>

## FVideoDecoderProResElectra::FProResHeader::GetSourceAlphaDepth

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 300 · function

```
ESourceAlpha FVideoDecoderProResElectra::FProResHeader::GetSourceAlphaDepth() const
```

AST · строки 300–308

```
302 Выбор ветви — switch(SourcePixFormat & 15)
304   Ветка 1
304     Возвращает ESourceAlpha::A8
305   Ветка 2
305     Возвращает ESourceAlpha::A16
306   Ветка default
306     Возвращает ESourceAlpha::None
```

<a id="sym-431119"></a>

## FVideoDecoderProResElectra::FDecoderHandle::FDecoderHandle

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 328 · prototype

```
FVideoDecoderProResElectra::FDecoderHandle::FDecoderHandle()
```

Явное объявление · строки 328–328

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431120"></a>

## FVideoDecoderProResElectra::FDecoderHandle::~FDecoderHandle

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 330 · function

```
FVideoDecoderProResElectra::FDecoderHandle::~FDecoderHandle()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает Close()
```

<a id="sym-431121"></a>

## FVideoDecoderProResElectra::FDecoderHandle::Close

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 335 · function

```
void FVideoDecoderProResElectra::FDecoderHandle::Close()
```

AST · строки 335–351

```
337 Если (DecompressionSession)
341   Вызывает VTDecompressionSessionWaitForAsynchronousFrames(DecompressionSession)
342   Вызывает VTDecompressionSessionInvalidate(DecompressionSession)
343   Вызывает CFRelease(DecompressionSession)
344   Записывает в DecompressionSession значение nullptr
346 Если (FormatDescription)
348   Вызывает CFRelease(FormatDescription)
349   Записывает в FormatDescription значение nullptr
```

<a id="sym-431122"></a>

## FVideoDecoderProResElectra::FDecoderHandle::Drain

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 353 · function

```
void FVideoDecoderProResElectra::FDecoderHandle::Drain()
```

AST · строки 353–360

```
355 Если (DecompressionSession)
358   Вызывает VTDecompressionSessionWaitForAsynchronousFrames(DecompressionSession)
```

<a id="sym-431123"></a>

## FVideoDecoderProResElectra::FDecoderHandle::IsCompatibleWith

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 362 · function

```
bool FVideoDecoderProResElectra::FDecoderHandle::IsCompatibleWith(CMFormatDescriptionRef NewFormatDescription)
```

AST · строки 362–370

```
364 Если (DecompressionSession)
366   Объявляет — Boolean bIsCompatible = VTDecompressionSessionCanAcceptFormatDescription(DecompressionSession, NewFormatDescription);
367   Возвращает bIsCompatible
369 Возвращает false
```

<a id="sym-431124"></a>

## FVideoDecoderProResElectra::FDecodedImage::FDecodedImage

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 383 · prototype

```
FVideoDecoderProResElectra::FDecodedImage::FDecodedImage()
```

Явное объявление · строки 383–383

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431125"></a>

## FVideoDecoderProResElectra::FDecodedImage::FDecodedImage

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 385 · function

```
FVideoDecoderProResElectra::FDecodedImage::FDecodedImage(const FDecodedImage & rhs)
```

AST · строки 385–388

```
385 Инициализирует — : ImageBufferRef(nullptr)
387 Вызывает InternalCopy(rhs)
```

<a id="sym-431126"></a>

## FVideoDecoderProResElectra::FDecodedImage::operator =

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 390 · function

```
FDecodedImage & FVideoDecoderProResElectra::FDecodedImage::operator =(const FDecodedImage & rhs)
```

Границы Ctags · строки 390–397

```
392 Если (this != &rhs)
394   Вызывает InternalCopy(rhs)
396 Возвращает *this
```

<a id="sym-431127"></a>

## FVideoDecoderProResElectra::FDecodedImage::operator <

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 399 · function

```
bool FVideoDecoderProResElectra::FDecodedImage::operator <(const FDecodedImage & rhs) const
```

Результат определяет оператор < для левого операнда SourceInfo->AccessUnit.PTS и правого операнда rhs.SourceInfo->AccessUnit.PTS.

AST · строки 399–402

```
401 Возвращает SourceInfo->AccessUnit.PTS < rhs.SourceInfo->AccessUnit.PTS
```

<a id="sym-431128"></a>

## FVideoDecoderProResElectra::FDecodedImage::SetImageBufferRef

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 404 · function

```
void FVideoDecoderProResElectra::FDecodedImage::SetImageBufferRef(CVImageBufferRef InImageBufferRef)
```

AST · строки 404–416

```
406 Если (ImageBufferRef)
408   Вызывает CFRelease(ImageBufferRef)
409   Записывает в ImageBufferRef значение nullptr
411 Если (InImageBufferRef)
413   Вызывает CFRetain(InImageBufferRef)
414   Записывает в ImageBufferRef значение InImageBufferRef
```

<a id="sym-431129"></a>

## FVideoDecoderProResElectra::FDecodedImage::ReleaseImageBufferRef

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 418 · function

```
CVImageBufferRef FVideoDecoderProResElectra::FDecodedImage::ReleaseImageBufferRef()
```

AST · строки 418–423

```
420 Объявляет — CVImageBufferRef ref = ImageBufferRef;
421 Записывает в ImageBufferRef значение nullptr
422 Возвращает ref
```

<a id="sym-431130"></a>

## FVideoDecoderProResElectra::FDecodedImage::~FDecodedImage

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 425 · function

```
FVideoDecoderProResElectra::FDecodedImage::~FDecodedImage()
```

AST · строки 425–431

```
427 Если (ImageBufferRef)
429   Вызывает CFRelease(ImageBufferRef)
```

<a id="sym-431131"></a>

## FVideoDecoderProResElectra::FDecodedImage::InternalCopy

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 434 · function

```
void FVideoDecoderProResElectra::FDecodedImage::InternalCopy(const FDecodedImage & rhs)
```

AST · строки 434–438

```
436 Записывает в SourceInfo значение rhs.SourceInfo
437 Вызывает SetImageBufferRef(rhs.ImageBufferRef)
```

<a id="sym-431132"></a>

## FVideoDecoderProResElectra::DecodeCallback

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 448 · prototype

```
void FVideoDecoderProResElectra::DecodeCallback(void * pSrcRef,OSStatus status,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

[Разбор связанной реализации](symbols-0432.md#sym-431180)

<a id="sym-431133"></a>

## FVideoDecoderProResElectra::_DecodeCallback

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 449 · function

```
void FVideoDecoderProResElectra::_DecodeCallback(void * pUser,void * pSrcRef,OSStatus status,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

AST · строки 449–450

```
450 Вызывает static_cast<FVideoDecoderProResElectra*>(pUser)->DecodeCallback(pSrcRef, status, infoFlags, imageBuffer, presentationTimeStamp, presentationDuration)
```

<a id="sym-431134"></a>

## FVideoDecoderProResElectra::PostError

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 452 · prototype

```
bool FVideoDecoderProResElectra::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0432.md#sym-431175)

<a id="sym-431135"></a>

## FVideoDecoderProResElectra::ParseHeader

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 454 · prototype

```
bool FVideoDecoderProResElectra::ParseHeader(const void * InData,int32 InNumData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431165) · [вариант 2](symbols-0432.md#sym-431252)

<a id="sym-431136"></a>

## FVideoDecoderProResElectra::ConfigureOutputForInputFormat

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 455 · prototype

```
bool FVideoDecoderProResElectra::ConfigureOutputForInputFormat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431166) · [вариант 2](symbols-0432.md#sym-431253)

<a id="sym-431137"></a>

## FVideoDecoderProResElectra::CreateFormatDescriptionFromOptions

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 456 · prototype

```
bool FVideoDecoderProResElectra::CreateFormatDescriptionFromOptions(CMFormatDescriptionRef & OutFormatDescription,const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0432.md#sym-431158)

<a id="sym-431138"></a>

## FVideoDecoderProResElectra::InternalDecoderCreate

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 458 · prototype

```
bool FVideoDecoderProResElectra::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0432.md#sym-431176)

<a id="sym-431139"></a>

## FVideoDecoderProResElectra::InternalDecoderDestroy

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 459 · prototype

```
void FVideoDecoderProResElectra::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0432.md#sym-431177)

<a id="sym-431140"></a>

## FVideoDecoderProResElectra::InternalFlushAllInputAndOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 460 · prototype

```
void FVideoDecoderProResElectra::InternalFlushAllInputAndOutput()
```

[Разбор связанной реализации](symbols-0432.md#sym-431163)

<a id="sym-431141"></a>

## FVideoDecoderProResElectra::CheckForAvailableOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 462 · prototype

```
bool FVideoDecoderProResElectra::CheckForAvailableOutput()
```

[Разбор связанной реализации](symbols-0432.md#sym-431178)

<a id="sym-431142"></a>

## FVideoDecoderProResElectra::ConvertDecoderOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 469 · prototype

```
EConvertResult FVideoDecoderProResElectra::ConvertDecoderOutput()
```

[Разбор связанной реализации](symbols-0432.md#sym-431179)

<a id="sym-431143"></a>

## FProResVideoDecoderElectraFactory::Make4CC

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 508 · function

```
uint32 FProResVideoDecoderElectraFactory::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 508–511

```
510 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-431144"></a>

## FProResVideoDecoderElectraFactory::~FProResVideoDecoderElectraFactory

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 513 · function

```
FProResVideoDecoderElectraFactory::~FProResVideoDecoderElectraFactory()
```

AST · строки 513–514

```
514 Пустое тело функции.
```

<a id="sym-431145"></a>

## FProResVideoDecoderElectraFactory::GetListOfFactories

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 516 · function

```
void FProResVideoDecoderElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 516–519

```
518 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-431146"></a>

## FProResVideoDecoderElectraFactory::GetConfigurationOptions

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 521 · function

```
void FProResVideoDecoderElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderProResElectra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает FVideoDecoderProResElectra::GetConfigurationOptions(OutOptions)
```

<a id="sym-431147"></a>

## FProResVideoDecoderElectraFactory::SupportsDecoding

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 526 · function

```
int32 FProResVideoDecoderElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 526–596

```
528 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
530   Возвращает 0
532 Объявляет — FString Name;
533 Объявляет — bool bIsSupported = true;
534 Выбор ветви — switch(InCodecFormat.FourCC)
536   Ветка Make4CC('a','p','c','h')
538     Записывает в Name значение TEXT("Apple ProRes 422 High Quality")
539     Выходит из ближайшего цикла или switch — break;
541   Ветка Make4CC('a','p','c','n')
543     Записывает в Name значение TEXT("Apple ProRes 422 Standard Definition")
544     Выходит из ближайшего цикла или switch — break;
546   Ветка Make4CC('a','p','c','s')
548     Записывает в Name значение TEXT("Apple ProRes 422 LT")
549     Выходит из ближайшего цикла или switch — break;
551   Ветка Make4CC('a','p','c','o')
553     Записывает в Name значение TEXT("Apple ProRes 422 Proxy")
554     Выходит из ближайшего цикла или switch — break;
556   Ветка Make4CC('a','p','4','h')
558     Записывает в Name значение TEXT("Apple ProRes 4444")
559     Выходит из ближайшего цикла или switch — break;
561   Ветка Make4CC('a','p','4','x')
563     Записывает в Name значение TEXT("Apple ProRes 4444 XQ")
564     Выходит из ближайшего цикла или switch — break;
566   Ветка Make4CC('a','p','r','n')
568     Записывает в Name значение TEXT("Apple ProRes RAW")
569     Выходит из ближайшего цикла или switch — break;
571   Ветка Make4CC('a','p','r','h')
573     Записывает в Name значение TEXT("Apple ProRes RAW HQ")
574     Выходит из ближайшего цикла или switch — break;
576   Ветка default
578     Записывает в bIsSupported значение false
579     Выходит из ближайшего цикла или switch — break;
582 Если (bIsSupported)
584   Если (InCodecFormat.HumanReadableFormatInfo.IsEmpty())
586     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, FVariant(Name))
588   Иначе
590     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, InCodecFormat.HumanReadableFormatInfo)
592   Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::IsEveryFrameKeyframe, FVariant(true))
593   Возвращает 1
595 Возвращает 0
```

<a id="sym-431148"></a>

## FProResVideoDecoderElectraFactory::CreateDecoder

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 598 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FProResVideoDecoderElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 598–601

```
600 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderProResElectra, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-431149"></a>

## FProResVideoDecoderElectraFactory::GetProviderInformation

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 604 · function

```
const IProviderInformation & FProResVideoDecoderElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 604–605

```
605 Возвращает *this
```

<a id="sym-431150"></a>

## FProResVideoDecoderElectraFactory::GetName

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 606 · function

```
FString FProResVideoDecoderElectraFactory::GetName() const
```

AST · строки 606–607

```
607 Возвращает FString(TEXT("Video Toolbox"))
```

<a id="sym-431151"></a>

## FProResVideoDecoderElectraFactory::GetVersion

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 608 · function

```
FString FProResVideoDecoderElectraFactory::GetVersion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–609

```
609 Возвращает FString()
```

<a id="sym-431152"></a>

## FProResVideoDecoderElectraFactory::GetImplementation

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 610 · function

```
FString FProResVideoDecoderElectraFactory::GetImplementation() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–611

```
611 Возвращает FString()
```

<a id="sym-431153"></a>

## FProResVideoDecoderElectraFactory::GetVendor

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 612 · function

```
FString FProResVideoDecoderElectraFactory::GetVendor() const
```

AST · строки 612–613

```
613 Возвращает (FString(TEXT("Apple")))
```

<a id="sym-431154"></a>

## FElectraMediaProResDecoder::Startup

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 625 · function

```
void FElectraMediaProResDecoder::Startup()
```

AST · строки 625–637

```
627 Вызывает VTRegisterProfessionalVideoWorkflowVideoDecoders()
630 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
633 Вызывает check(!FProResVideoDecoderElectraFactory::Self.IsValid())
634 Записывает в FProResVideoDecoderElectraFactory::Self значение MakeShared<FProResVideoDecoderElectraFactory, ESPMode::ThreadSafe>()
636 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FProResVideoDecoderElectraFactory::Self.Get())
```

<a id="sym-431155"></a>

## FElectraMediaProResDecoder::Shutdown

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 639 · function

```
void FElectraMediaProResDecoder::Shutdown()
```

AST · строки 639–643

```
641 Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FProResVideoDecoderElectraFactory::Self.Get())
642 Вызывает FProResVideoDecoderElectraFactory::Self.Reset()
```

<a id="sym-431156"></a>

## FVideoDecoderProResElectra::FVideoDecoderProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 649 · function

```
FVideoDecoderProResElectra::FVideoDecoderProResElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 649–661

```
650 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
653 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(InitialCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
654 Записывает в AspectW значение (int32) vid.AspectRatioW
655 Записывает в AspectH значение (int32) vid.AspectRatioH
656 Записывает в DisplayWidth значение (int32) vid.Width
657 Записывает в DisplayHeight значение (int32) vid.Height
659 Записывает в DecodedWidth значение DisplayWidth
660 Записывает в DecodedHeight значение DisplayHeight
```

<a id="sym-431157"></a>

## FVideoDecoderProResElectra::~FVideoDecoderProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 663 · function

```
FVideoDecoderProResElectra::~FVideoDecoderProResElectra()
```

AST · строки 663–669

```
666 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
668 Вызывает Close()
```

<a id="sym-431158"></a>

## FVideoDecoderProResElectra::CreateFormatDescriptionFromOptions

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 671 · function

```
bool FVideoDecoderProResElectra::CreateFormatDescriptionFromOptions(CMFormatDescriptionRef & OutFormatDescription,const TMap<FString,FVariant> & InOptions)
```

AST · строки 671–685

```
673 Объявляет — CFDictionaryRef NoExtras = nullptr;
674 Объявляет — OSStatus Result = CMVideoFormatDescriptionCreate(kCFAllocatorDefault, SourceVideoCodec, DecodedWidth, DecodedHeight, NoExtras, &OutFormatDescription);
675 Если (Result == 0)
677   Возвращает true
679 Если (OutFormatDescription)
681   Вызывает CFRelease(OutFormatDescription)
682   Записывает в OutFormatDescription значение nullptr
684 Возвращает PostError(Result, TEXT("Failed to create video format description"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
```

<a id="sym-431159"></a>

## FVideoDecoderProResElectra::GetFeatures

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 688 · function

```
void FVideoDecoderProResElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-431160"></a>

## FVideoDecoderProResElectra::GetError

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 693 · function

```
IElectraDecoder::FError FVideoDecoderProResElectra::GetError() const
```

AST · строки 693–696

```
695 Возвращает LastError
```

<a id="sym-431161"></a>

## FVideoDecoderProResElectra::Close

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 698 · function

```
void FVideoDecoderProResElectra::Close()
```

AST · строки 698–703

```
700 Вызывает ResetToCleanStart()
702 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-431162"></a>

## FVideoDecoderProResElectra::ResetToCleanStart

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 705 · function

```
bool FVideoDecoderProResElectra::ResetToCleanStart()
```

AST · строки 705–711

```
707 Вызывает InternalDecoderDestroy()
708 Вызывает InternalFlushAllInputAndOutput()
709 Записывает в DecodeState значение EDecodeState::Decoding
710 Возвращает !LastError.IsSet()
```

<a id="sym-431163"></a>

## FVideoDecoderProResElectra::InternalFlushAllInputAndOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 713 · function

```
void FVideoDecoderProResElectra::InternalFlushAllInputAndOutput()
```

AST · строки 713–724

```
715 Вызывает InDecoderInputLock.Lock()
716 Вызывает InDecoderInput.Empty()
717 Вызывает InDecoderInputLock.Unlock()
719 Вызывает ReadyImageMutex.Lock()
720 Вызывает ReadyImages.Empty()
721 Вызывает ReadyImageMutex.Unlock()
723 Вызывает CurrentOutput.Reset()
```

<a id="sym-431164"></a>

## FVideoDecoderProResElectra::IsCompatibleWith

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 727 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderProResElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 727–735

```
730 Если (!Decoder.IsValid() || !Decoder->DecompressionSession || !Decoder->FormatDescription)
732   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
734 Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-431165"></a>

## FVideoDecoderProResElectra::ParseHeader

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 737 · function

```
bool FVideoDecoderProResElectra::ParseHeader(const void * InData,int32 InNumData)
```

AST · строки 737–767

```
739 Если (InNumData < 36)
741   Возвращает false
743 Вызывает CurrentHeader.Reset()
744 Объявляет — MP4Utilities::FMP4AtomReader Reader(MakeConstArrayView<const uint8>(reinterpret_cast<const uint8*>(InData), InNumData));
745 Вызывает Reader.Read(CurrentHeader.FrameSizeInBytes)
746 Вызывает Reader.Read(CurrentHeader.FrameType)
747 Если (CurrentHeader.FrameType != MP4Utilities::MakeBoxAtom('i','c','p','f'))
749   Возвращает false
751 Вызывает Reader.Read(CurrentHeader.HeaderSize)
752 Если (CurrentHeader.HeaderSize < 28)
754   Возвращает false
756 Вызывает Reader.Read(CurrentHeader.Version)
757 Вызывает Reader.Read(CurrentHeader.CreatorID)
758 Вызывает Reader.Read(CurrentHeader.FrameWidth)
759 Вызывает Reader.Read(CurrentHeader.FrameHeight)
760 Вызывает Reader.Read(CurrentHeader.FrameFlags)
761 Вызывает Reader.Read(CurrentHeader.Reserved1)
762 Вызывает Reader.Read(CurrentHeader.ColorPrimaries)
763 Вызывает Reader.Read(CurrentHeader.ColorTransferFunction)
764 Вызывает Reader.Read(CurrentHeader.ColorMatrix)
765 Вызывает Reader.Read(CurrentHeader.SourcePixFormat)
766 Возвращает true
```

<a id="sym-431166"></a>

## FVideoDecoderProResElectra::ConfigureOutputForInputFormat

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 769 · function

```
bool FVideoDecoderProResElectra::ConfigureOutputForInputFormat()
```

AST · строки 769–825

```
772 Записывает в OutputPixelFormats значение { kCVPixelFormatType_4444AYpCbCr16, kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange, kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange, kCVPixelFormatType_420YpCbCr10BiPlanarFullRange }
779 Выбор ветви — switch(InitialCodecFormat.FourCC)
781   Ветка default
782   Ветка Make4CC('a','p','c','h')
784     Записывает в SourceVideoCodec значение kCMVideoCodecType_AppleProRes422HQ
785     Выходит из ближайшего цикла или switch — break;
787   Ветка Make4CC('a','p','c','n')
789     Записывает в SourceVideoCodec значение kCMVideoCodecType_AppleProRes422
790     Выходит из ближайшего цикла или switch — break;
792   Ветка Make4CC('a','p','c','s')
794     Записывает в SourceVideoCodec значение kCMVideoCodecType_AppleProRes422LT
795     Выходит из ближайшего цикла или switch — break;
797   Ветка Make4CC('a','p','c','o')
799     Записывает в SourceVideoCodec значение kCMVideoCodecType_AppleProRes422Proxy
800     Выходит из ближайшего цикла или switch — break;
802   Ветка Make4CC('a','p','4','h')
804     Записывает в SourceVideoCodec значение kCMVideoCodecType_AppleProRes4444
805     Выходит из ближайшего цикла или switch — break;
807   Ветка Make4CC('a','p','4','x')
809     Записывает в SourceVideoCodec значение kCMVideoCodecType_AppleProRes4444XQ
810     Выходит из ближайшего цикла или switch — break;
812   Ветка Make4CC('a','p','r','n')
814     Записывает в SourceVideoCodec значение kCMVideoCodecType_AppleProResRAW
815     Выходит из ближайшего цикла или switch — break;
817   Ветка Make4CC('a','p','r','h')
819     Записывает в SourceVideoCodec значение kCMVideoCodecType_AppleProResRAWHQ
820     Выходит из ближайшего цикла или switch — break;
824 Возвращает true
```

<a id="sym-431167"></a>

## FVideoDecoderProResElectra::DecodeAccessUnit

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 828 · function

```
IElectraDecoder::EDecoderError FVideoDecoderProResElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 828–964

```
831 Если (LastError.IsSet())
833   Возвращает IElectraDecoder::EDecoderError::Error
837 Если (DecodeState == EDecodeState::Draining)
839   Возвращает IElectraDecoder::EDecoderError::EndOfData
844 Если (CurrentOutput.IsValid())
846   Возвращает IElectraDecoder::EDecoderError::NoBuffer
850 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
853 Если (bNewDecoderRequired)
855   Вызывает InternalDecoderDestroy()
859 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
861   Если (!Decoder.IsValid())
863     Если (!ParseHeader(InInputAccessUnit.Data, (int32) InInputAccessUnit.DataSize))
865       Вызывает PostError(0, TEXT("Failed to parse the ProRes header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
866       Возвращает IElectraDecoder::EDecoderError::Error
869     Если (DecodedWidth != CurrentHeader.FrameWidth || DecodedHeight != CurrentHeader.FrameHeight)
871       Записывает в DecodedWidth значение CurrentHeader.FrameWidth
872       Записывает в DecodedHeight значение CurrentHeader.FrameHeight
875     Если (!ConfigureOutputForInputFormat())
877       Вызывает PostError(0, TEXT("Failed to configure the ProRes output for the current input format"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
878       Возвращает IElectraDecoder::EDecoderError::Error
883   Если (!Decoder.IsValid() && !InternalDecoderCreate(InAdditionalOptions))
885     Возвращает IElectraDecoder::EDecoderError::Error
888   Объявляет — CMBlockBufferRef AUDataBlock = nullptr;
889   Объявляет — SIZE_T AUDataSize = (SIZE_T ) InInputAccessUnit.DataSize;
890   Объявляет — OSStatus Result = CMBlockBufferCreateWithMemoryBlock(nullptr, nullptr, AUDataSize, nullptr, nullptr, 0, AUDataSize, kCMBlockBufferAssureMemoryNowFlag, &AUDataBlock);
891   Если (Result != kCMBlockBufferNoErr)
893     Вызывает PostError(Result, TEXT("Failed to create decoder input memory block"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
894     Возвращает IElectraDecoder::EDecoderError::Error
896   Записывает в Result значение CMBlockBufferReplaceDataBytes(InInputAccessUnit.Data, AUDataBlock, 0, InInputAccessUnit.DataSize)
897   Если (Result != kCMBlockBufferNoErr)
899     Вызывает CFRelease(AUDataBlock)
900     Вызывает PostError(Result, TEXT("Failed to setup decoder input memory block"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
901     Возвращает IElectraDecoder::EDecoderError::Error
905   Объявляет — CMSampleTimingInfo TimingInfo;
906   Объявляет — const int64_t HNS_PER_S = 10000000;
907   Записывает в TimingInfo.decodeTimeStamp значение CMTimeMake(InInputAccessUnit.DTS.GetTicks(), HNS_PER_S)
908   Записывает в TimingInfo.presentationTimeStamp значение CMTimeMake(InInputAccessUnit.PTS.GetTicks(), HNS_PER_S)
909   Записывает в TimingInfo.duration значение CMTimeMake(InInputAccessUnit.Duration.GetTicks(), HNS_PER_S)
911   Объявляет — CMSampleBufferRef SampleBufferRef = nullptr;
912   Записывает в Result значение CMSampleBufferCreate(kCFAllocatorDefault, AUDataBlock, true, nullptr, nullptr, Decoder->FormatDescription, 1, 1, &TimingInfo, 0, nullptr, &SampleBufferRef)
914   Вызывает CFRelease(AUDataBlock)
915   Если (Result)
917     Вызывает PostError(Result, TEXT("Failed to create video sample buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
918     Возвращает IElectraDecoder::EDecoderError::Error
922   Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> In(new FDecoderInput);
923   Записывает в In->AdditionalOptions значение InAdditionalOptions
924   Записывает в In->AccessUnit значение InInputAccessUnit
927   Записывает в In->AccessUnit.Data значение nullptr
928   Записывает в In->AccessUnit.DataSize значение 0
929   Вызывает InDecoderInputLock.Lock()
930   Вызывает InDecoderInput.Emplace(In)
931   Вызывает InDecoderInput.Sort([](const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e2) { return e1->AccessUnit.PTS < e2->AccessUnit.PTS; })
935   Вызывает InDecoderInputLock.Unlock()
938   Объявляет — VTDecodeFrameFlags DecodeFlags = kVTDecodeFrame_EnableAsynchronousDecompression | kVTDecodeFrame_EnableTemporalProcessing;
939   Если ((InInputAccessUnit.Flags & (/*EElectraDecoderFlags::DoNotOutput |*/ EElectraDecoderFlags::IsReplaySample | EElectraDecoderFlags::IsLastReplaySample)) != EElectraDecoderFlags::None)
941     Обновляет DecodeFlags операцией |= с kVTDecodeFrame_DoNotOutputFrame
943   Объявляет — VTDecodeInfoFlags InfoFlags = 0;
944   Записывает в Result значение VTDecompressionSessionDecodeFrame(Decoder->DecompressionSession, SampleBufferRef, DecodeFlags, In.Get(), &InfoFlags)
945   Вызывает CFRelease(SampleBufferRef)
946   Если (Result)
948     Вызывает InDecoderInputLock.Lock()
949     Вызывает InDecoderInput.Remove(In)
950     Вызывает InDecoderInputLock.Unlock()
952     Если (Result == kVTInvalidSessionErr)
954       Вызывает InternalFlushAllInputAndOutput()
955       Записывает в bNewDecoderRequired значение true
956       Возвращает IElectraDecoder::EDecoderError::LostDecoder
959     Вызывает PostError(Result, TEXT("Failed to decode video sample buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
960     Возвращает IElectraDecoder::EDecoderError::Error
963 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-431168"></a>

## FVideoDecoderProResElectra::DecodeAccessUnit::__anon5b8d5cd50102

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 932 · function

```
FVideoDecoderProResElectra::DecodeAccessUnit::__anon5b8d5cd50102(const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& e2)
```

Лямбда AST · строки 932–934

```
931 Захват лямбды — []
933 Возвращает e1->AccessUnit.PTS < e2->AccessUnit.PTS
```

<a id="sym-431169"></a>

## FVideoDecoderProResElectra::SendEndOfData

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 966 · function

```
IElectraDecoder::EDecoderError FVideoDecoderProResElectra::SendEndOfData()
```

AST · строки 966–988

```
969 Если (LastError.IsSet())
971   Возвращает IElectraDecoder::EDecoderError::Error
975 Если (DecodeState == EDecodeState::Draining)
977   Возвращает IElectraDecoder::EDecoderError::EndOfData
981 Если (Decoder.IsValid())
983   Записывает в DecodeState значение EDecodeState::Draining
985   Вызывает Decoder->Drain()
987 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-431170"></a>

## FVideoDecoderProResElectra::Flush

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 990 · function

```
IElectraDecoder::EDecoderError FVideoDecoderProResElectra::Flush()
```

AST · строки 990–1001

```
993 Если (LastError.IsSet())
995   Возвращает IElectraDecoder::EDecoderError::Error
997 Вызывает InternalDecoderDestroy()
998 Вызывает InternalFlushAllInputAndOutput()
999 Записывает в DecodeState значение EDecodeState::Decoding
1000 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-431171"></a>

## FVideoDecoderProResElectra::HaveOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1003 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderProResElectra::HaveOutput()
```

AST · строки 1003–1048

```
1006 Если (LastError.IsSet())
1008   Возвращает IElectraDecoder::EOutputStatus::Error
1011 Если (CurrentOutput.IsValid())
1013   Возвращает IElectraDecoder::EOutputStatus::Available
1016 Если (bNewDecoderRequired || !Decoder.IsValid())
1018   Возвращает IElectraDecoder::EOutputStatus::NeedInput
1022 Если (CheckForAvailableOutput())
1024   Объявляет — EConvertResult CnvRes = ConvertDecoderOutput();
1025   Если (CnvRes == EConvertResult::Success)
1027     Возвращает IElectraDecoder::EOutputStatus::Available
1029   Иначе
1029     Если (CnvRes == EConvertResult::GotEOS)
1032       Записывает в DecodeState значение EDecodeState::Decoding
1033       Вызывает InternalFlushAllInputAndOutput()
1037       Записывает в bNewDecoderRequired значение true
1038       Возвращает IElectraDecoder::EOutputStatus::EndOfData
1040     Иначе
1042       Возвращает IElectraDecoder::EOutputStatus::Error
1047 Возвращает DecodeState == EDecodeState::Draining ? IElectraDecoder::EOutputStatus::TryAgainLater : IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-431172"></a>

## FVideoDecoderProResElectra::GetOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1050 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderProResElectra::GetOutput()
```

AST · строки 1050–1055

```
1052 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
1053 Вызывает CurrentOutput.Reset()
1054 Возвращает Out
```

<a id="sym-431173"></a>

## FVideoDecoderProResElectra::Suspend

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1057 · function

```
void FVideoDecoderProResElectra::Suspend()
```

AST · строки 1057–1059

```
1058 Пустое тело функции.
```

<a id="sym-431174"></a>

## FVideoDecoderProResElectra::Resume

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1061 · function

```
void FVideoDecoderProResElectra::Resume()
```

AST · строки 1061–1063

```
1062 Пустое тело функции.
```

<a id="sym-431175"></a>

## FVideoDecoderProResElectra::PostError

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1065 · function

```
bool FVideoDecoderProResElectra::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

AST · строки 1065–1071

```
1067 Записывает в LastError.Code значение Code
1068 Записывает в LastError.SdkCode значение ApiReturnValue
1069 Записывает в LastError.Message значение MoveTemp(Message)
1070 Возвращает false
```

<a id="sym-431176"></a>

## FVideoDecoderProResElectra::InternalDecoderCreate

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1073 · function

```
bool FVideoDecoderProResElectra::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 1073–1132

```
1075 Объявляет — CMFormatDescriptionRef NewFormatDescr = nullptr;
1076 Если (!CreateFormatDescriptionFromOptions(NewFormatDescr, InAdditionalOptions))
1078   Возвращает false
1081 Записывает в Decoder значение MakeShared<FDecoderHandle, ESPMode::ThreadSafe>()
1081 Операция — ;
1082 Записывает в Decoder->FormatDescription значение NewFormatDescr
1084 Объявляет — VTDecompressionOutputCallbackRecord CallbackRecord;
1085 Записывает в CallbackRecord.decompressionOutputCallback значение _DecodeCallback
1086 Записывает в CallbackRecord.decompressionOutputRefCon значение this
1089 Объявляет — CFMutableDictionaryRef OutputImageFormat = CFDictionaryCreateMutable(nullptr, 3, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
1092 Объявляет — CFNumberRef* PixelFormatList = new CFNumberRef[OutputPixelFormats.Num()];
1093 Цикл — for(int32 i=0; i<OutputPixelFormats.Num(); ++i)
1095   Записывает в PixelFormatList[i] значение CFNumberCreate(kCFAllocatorDefault, kCFNumberSInt32Type, &OutputPixelFormats[i])
1097 Объявляет — CFArrayRef PixelFormatArray = CFArrayCreate(kCFAllocatorDefault, (const void**)PixelFormatList, OutputPixelFormats.Num(), &kCFTypeArrayCallBacks);
1098 Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferPixelFormatTypeKey, PixelFormatArray)
1100 Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferMetalCompatibilityKey, kCFBooleanTrue)
1101 Ветка препроцессора — #if 0 /// PLATFORM_IOS || PLATFORM_TVOS
1102   Вызывает CFDictionarySetValue(OutputImageFormat, kCVPixelBufferOpenGLESCompatibilityKey, kCFBooleanFalse)
1104 Вызывает CFRelease(PixelFormatArray)
1105 Цикл — for(int32 i=0; i<OutputPixelFormats.Num(); ++i)
1107   Вызывает CFRelease(PixelFormatList[i])
1109 Операция — delete [] PixelFormatList
1110 Записывает в PixelFormatList значение nullptr
1112 Ветка препроцессора — #if 1
1114   Объявляет — OSStatus Result = VTDecompressionSessionCreate(kCFAllocatorDefault, Decoder->FormatDescription, nullptr, OutputImageFormat, &CallbackRecord, &Decoder->DecompressionSession);
1115   Ветка препроцессора — #else
1117     Объявляет — CFMutableDictionaryRef SessionConfiguration = CFDictionaryCreateMutable(nullptr, 1, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
1118     Объявляет — OSStatus Result = VTDecompressionSessionCreate(kCFAllocatorDefault, Decoder->FormatDescription, SessionConfiguration, OutputImageFormat, &CallbackRecord, &Decoder->DecompressionSession);
1119     Вызывает CFRelease(SessionConfiguration)
1122 Вызывает CFRelease(OutputImageFormat)
1123 Если (Result != 0)
1125   Вызывает PostError(Result, TEXT("VTDecompressionSessionCreate() failed to create video decoder"), ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
1126   Возвращает false
1129 Вызывает InternalFlushAllInputAndOutput()
1130 Записывает в bNewDecoderRequired значение false
1131 Возвращает true
```

<a id="sym-431177"></a>

## FVideoDecoderProResElectra::InternalDecoderDestroy

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1134 · function

```
void FVideoDecoderProResElectra::InternalDecoderDestroy()
```

AST · строки 1134–1142

```
1136 Если (Decoder.IsValid())
1138   Вызывает Decoder->Close()
1139   Вызывает Decoder.Reset()
1141 Вызывает InternalFlushAllInputAndOutput()
```

<a id="sym-431178"></a>

## FVideoDecoderProResElectra::CheckForAvailableOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1144 · function

```
bool FVideoDecoderProResElectra::CheckForAvailableOutput()
```

AST · строки 1144–1155

```
1147 Если (!Decoder.IsValid())
1149   Возвращает false
1152 Объявляет — FScopeLock lock(&ReadyImageMutex);
1153 Объявляет — bool bHaveEnough = ReadyImages.Num() >= kNumReorderFrames || DecodeState == EDecodeState::Draining;
1154 Возвращает bHaveEnough
```

<a id="sym-431179"></a>

## FVideoDecoderProResElectra::ConvertDecoderOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1157 · function

```
FVideoDecoderProResElectra::EConvertResult FVideoDecoderProResElectra::ConvertDecoderOutput()
```

AST · строки 1157–1233

```
1159 Объявляет — FScopeLock lock(&ReadyImageMutex);
1160 Если (!ReadyImages.Num())
1162   Возвращает DecodeState == EDecodeState::Draining ? EConvertResult::GotEOS : EConvertResult::Success
1164 Объявляет — FDecodedImage NextImage(ReadyImages[0]);
1165 Вызывает ReadyImages.RemoveAt(0)
1166 Вызывает lock.Unlock()
1168 Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> In = NextImage.SourceInfo;
1170 Объявляет — TSharedPtr<FVideoDecoderOutputProResElectra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputProResElectra>();
1171 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
1172 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
1174 Записывает в NewOutput->Width значение DecodedWidth
1175 Записывает в NewOutput->Height значение DecodedHeight
1176 Записывает в NewOutput->Pitch значение NewOutput->Width
1177 Записывает в NewOutput->Crop.Right значение DecodedWidth - DisplayWidth
1178 Записывает в NewOutput->Crop.Bottom значение DecodedHeight - DisplayHeight
1179 Если (AspectW && AspectH)
1181   Записывает в NewOutput->AspectW значение AspectW
1182   Записывает в NewOutput->AspectH значение AspectH
1185 Записывает в NewOutput->ImageBuffer значение NextImage.ReleaseImageBufferRef()
1186 Объявляет — int pixelFormat = CVPixelBufferGetPixelFormatType(NewOutput->ImageBuffer);
1188 Записывает в NewOutput->Codec4CC значение InitialCodecFormat.FourCC
1190 Выбор ветви — switch(pixelFormat)
1192   Ветка kCVPixelFormatType_4444AYpCbCr16
1194     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_A16B16G16R16
1195     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::YCbCr_Alpha
1196     Выходит из ближайшего цикла или switch — break;
1198   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
1199   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
1201     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_NV12
1202     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
1203     Выходит из ближайшего цикла или switch — break;
1205   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
1206   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarFullRange
1208     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_P010
1209     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
1210     Выходит из ближайшего цикла или switch — break;
1212   Ветка default
1214     Вызывает check(!"Unexpected output format!")
1215     Записывает в NewOutput->PixelFormat значение EPixelFormat::PF_Unknown
1216     Записывает в NewOutput->PixelEncoding значение EElectraTextureSamplePixelEncoding::Native
1220 Записывает в NewOutput->NumBits значение ElectraVideoDecoderFormatTypesApple::GetNumComponentBitsForPixelFormat(pixelFormat)
1221 Если (NewOutput->NumBits < 0)
1223   Вызывает PostError(0, TEXT("Unrecognized CVPixelBuffer format (number of bits)"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1224   Возвращает EConvertResult::Failure
1227 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("apple")))
1228 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("prores")))
1229 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec_4cc"), FVariant(InitialCodecFormat.FourCC))
1231 Записывает в CurrentOutput значение MoveTemp(NewOutput)
1232 Возвращает EConvertResult::Success
```

<a id="sym-431180"></a>

## FVideoDecoderProResElectra::DecodeCallback

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Mac/ElectraMediaProResDecoder.cpp, строка 1247 · function

```
void FVideoDecoderProResElectra::DecodeCallback(void * pSrcRef,OSStatus Result,VTDecodeInfoFlags infoFlags,CVImageBufferRef imageBuffer,CMTime presentationTimeStamp,CMTime presentationDuration)
```

AST · строки 1247–1289

```
1250 Объявляет — TSharedPtr<FDecoderInput, ESPMode::ThreadSafe> MatchingInput;
1251 Вызывает InDecoderInputLock.Lock()
1252 Объявляет — int32 NumCurrentDecodeInputs = InDecoderInput.Num();
1253 Цикл — for(int32 i=0; i<NumCurrentDecodeInputs; ++i)
1255   Если (InDecoderInput[i].Get() == pSrcRef)
1257     Записывает в MatchingInput значение InDecoderInput[i]
1258     Вызывает InDecoderInput.RemoveSingle(MatchingInput)
1259     Выходит из ближайшего цикла или switch — break;
1262 Вызывает InDecoderInputLock.Unlock()
1264 Если (!MatchingInput.IsValid())
1266   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
1267   Завершает вызов без значения
1270 Если (Result == 0)
1272   Если (imageBuffer != nullptr && (infoFlags & kVTDecodeInfo_FrameDropped) == 0 && MatchingInput.IsValid())
1274     Объявляет — FDecodedImage NextImage;
1275     Записывает в NextImage.SourceInfo значение MatchingInput
1276     Вызывает NextImage.SetImageBufferRef(imageBuffer)
1278     Вызывает ReadyImageMutex.Lock()
1279     Вызывает ReadyImages.Add(NextImage)
1280     Вызывает ReadyImages.Sort()
1281     Вызывает ReadyImageMutex.Unlock()
1284 Иначе
1286   Объявляет — FString Msg = FString::Printf(TEXT("Failed to decode video: DecodeCallback() returned Result 0x%x; flags 0x%x"), Result, infoFlags);
1287   Вызывает PostError(Result, Msg, ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
```

<a id="sym-431181"></a>

## FVideoDecoderOutputProResElectra::~FVideoDecoderOutputProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 38 · function

```
FVideoDecoderOutputProResElectra::~FVideoDecoderOutputProResElectra()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-431182"></a>

## FVideoDecoderOutputProResElectra::GetPTS

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 42 · function

```
FTimespan FVideoDecoderOutputProResElectra::GetPTS() const
```

AST · строки 42–45

```
44 Возвращает PTS
```

<a id="sym-431183"></a>

## FVideoDecoderOutputProResElectra::GetUserValue

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 46 · function

```
uint64 FVideoDecoderOutputProResElectra::GetUserValue() const
```

AST · строки 46–49

```
48 Возвращает UserValue
```

<a id="sym-431184"></a>

## FVideoDecoderOutputProResElectra::GetOutputType

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 51 · function

```
EOutputType FVideoDecoderOutputProResElectra::GetOutputType() const
```

AST · строки 51–54

```
53 Возвращает EOutputType::Output
```

<a id="sym-431185"></a>

## FVideoDecoderOutputProResElectra::GetWidth

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 56 · function

```
int32 FVideoDecoderOutputProResElectra::GetWidth() const
```

AST · строки 56–59

```
58 Возвращает ImageWidth
```

<a id="sym-431186"></a>

## FVideoDecoderOutputProResElectra::GetHeight

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 60 · function

```
int32 FVideoDecoderOutputProResElectra::GetHeight() const
```

AST · строки 60–63

```
62 Возвращает ImageHeight
```

<a id="sym-431187"></a>

## FVideoDecoderOutputProResElectra::GetDecodedWidth

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 64 · function

```
int32 FVideoDecoderOutputProResElectra::GetDecodedWidth() const
```

AST · строки 64–67

```
66 Возвращает Width
```

<a id="sym-431188"></a>

## FVideoDecoderOutputProResElectra::GetDecodedHeight

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 68 · function

```
int32 FVideoDecoderOutputProResElectra::GetDecodedHeight() const
```

AST · строки 68–71

```
70 Возвращает Height
```

<a id="sym-431189"></a>

## FVideoDecoderOutputProResElectra::GetCropValues

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 72 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputProResElectra::GetCropValues() const
```

AST · строки 72–75

```
74 Возвращает Crop
```

<a id="sym-431190"></a>

## FVideoDecoderOutputProResElectra::GetAspectRatioW

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 76 · function

```
int32 FVideoDecoderOutputProResElectra::GetAspectRatioW() const
```

AST · строки 76–79

```
78 Возвращает AspectW
```

<a id="sym-431191"></a>

## FVideoDecoderOutputProResElectra::GetAspectRatioH

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 80 · function

```
int32 FVideoDecoderOutputProResElectra::GetAspectRatioH() const
```

AST · строки 80–83

```
82 Возвращает AspectH
```

<a id="sym-431192"></a>

## FVideoDecoderOutputProResElectra::GetFrameRateNumerator

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 84 · function

```
int32 FVideoDecoderOutputProResElectra::GetFrameRateNumerator() const
```

AST · строки 84–87

```
86 Возвращает FrameRateN
```

<a id="sym-431193"></a>

## FVideoDecoderOutputProResElectra::GetFrameRateDenominator

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 88 · function

```
int32 FVideoDecoderOutputProResElectra::GetFrameRateDenominator() const
```

AST · строки 88–91

```
90 Возвращает FrameRateD
```

<a id="sym-431194"></a>

## FVideoDecoderOutputProResElectra::GetNumberOfBits

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 92 · function

```
int32 FVideoDecoderOutputProResElectra::GetNumberOfBits() const
```

AST · строки 92–95

```
94 Возвращает NumBits
```

<a id="sym-431195"></a>

## FVideoDecoderOutputProResElectra::GetExtraValues

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 96 · function

```
void FVideoDecoderOutputProResElectra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-431196"></a>

## FVideoDecoderOutputProResElectra::GetPlatformOutputHandle

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 100 · function

```
void * FVideoDecoderOutputProResElectra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 100–107

```
102 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
104   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputProResElectra*>(this))
106 Возвращает nullptr
```

<a id="sym-431197"></a>

## FVideoDecoderOutputProResElectra::CopyPlatformImage

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 108 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputProResElectra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 108–111

```
110 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-431198"></a>

## FVideoDecoderOutputProResElectra::GetCodec4CC

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 114 · function

```
uint32 FVideoDecoderOutputProResElectra::GetCodec4CC() const
```

AST · строки 114–117

```
116 Возвращает Codec4CC
```

<a id="sym-431199"></a>

## FVideoDecoderOutputProResElectra::GetNumberOfBuffers

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 118 · function

```
int32 FVideoDecoderOutputProResElectra::GetNumberOfBuffers() const
```

AST · строки 118–121

```
120 Возвращает 1
```

<a id="sym-431200"></a>

## FVideoDecoderOutputProResElectra::GetBufferDataByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 122 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputProResElectra::GetBufferDataByIndex(int32 InBufferIndex) const
```

AST · строки 122–125

```
124 Возвращает InBufferIndex == 0 ? Buffer : nullptr
```

<a id="sym-431201"></a>

## FVideoDecoderOutputProResElectra::GetBufferTextureByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 126 · function

```
void * FVideoDecoderOutputProResElectra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 126–135

```
128 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
129   Если (InBufferIndex == 0)
131     Возвращает GPUBuffer.Resource.GetReference()
134 Возвращает nullptr
```

<a id="sym-431202"></a>

## FVideoDecoderOutputProResElectra::GetBufferTextureSyncByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 136 · function

```
bool FVideoDecoderOutputProResElectra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

AST · строки 136–146

```
138 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
139   Если (InBufferIndex == 0)
141     Записывает в SyncObject значение { GPUBuffer.Fence.GetReference(), GPUBuffer.FenceValue }
142     Возвращает true
145 Возвращает false
```

<a id="sym-431203"></a>

## FVideoDecoderOutputProResElectra::GetBufferFormatByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 147 · function

```
EPixelFormat FVideoDecoderOutputProResElectra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 147–150

```
149 Возвращает BufferFormat
```

<a id="sym-431204"></a>

## FVideoDecoderOutputProResElectra::GetBufferEncodingByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 151 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputProResElectra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 151–154

```
153 Возвращает BufferEncoding
```

<a id="sym-431205"></a>

## FVideoDecoderOutputProResElectra::GetBufferPitchByIndex

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 155 · function

```
int32 FVideoDecoderOutputProResElectra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 155–158

```
157 Возвращает Pitch
```

<a id="sym-431206"></a>

## FVideoDecoderProResElectra::GetConfigurationOptions

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 191 · function

```
void FVideoDecoderProResElectra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 191–195

```
193 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
194 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
```

<a id="sym-431207"></a>

## FVideoDecoderProResElectra::FVideoDecoderProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 197 · prototype

```
FVideoDecoderProResElectra::FVideoDecoderProResElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431156) · [вариант 2](symbols-0432.md#sym-431244)

<a id="sym-431208"></a>

## FVideoDecoderProResElectra::~FVideoDecoderProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 198 · prototype

```
FVideoDecoderProResElectra::~FVideoDecoderProResElectra()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431157) · [вариант 2](symbols-0432.md#sym-431245)

<a id="sym-431209"></a>

## FVideoDecoderProResElectra::GetType

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 200 · function

```
IElectraDecoder::EType FVideoDecoderProResElectra::GetType() const
```

AST · строки 200–203

```
202 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-431210"></a>

## FVideoDecoderProResElectra::GetFeatures

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 205 · prototype

```
void FVideoDecoderProResElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431159) · [вариант 2](symbols-0432.md#sym-431246)

Употребления имени в той же области · [строка 194](symbols-0432.md#sym-431110) · [строка 222](symbols-0432.md#sym-431220)

<a id="sym-431211"></a>

## FVideoDecoderProResElectra::GetError

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 207 · prototype

```
FError FVideoDecoderProResElectra::GetError() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431160) · [вариант 2](symbols-0432.md#sym-431247)

<a id="sym-431212"></a>

## FVideoDecoderProResElectra::Close

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 209 · prototype

```
void FVideoDecoderProResElectra::Close()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431161) · [вариант 2](symbols-0432.md#sym-431249)

Употребления имени в той же области · [строка 668](symbols-0432.md#sym-431157) · [строка 549](symbols-0432.md#sym-431245)

<a id="sym-431213"></a>

## FVideoDecoderProResElectra::IsCompatibleWith

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 210 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderProResElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431164) · [вариант 2](symbols-0432.md#sym-431250)

<a id="sym-431214"></a>

## FVideoDecoderProResElectra::ResetToCleanStart

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 211 · prototype

```
bool FVideoDecoderProResElectra::ResetToCleanStart()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431162) · [вариант 2](symbols-0432.md#sym-431251)

Употребления имени в той же области · [строка 700](symbols-0432.md#sym-431161) · [строка 572](symbols-0432.md#sym-431249) · [строка 949](symbols-0432.md#sym-431256)

<a id="sym-431215"></a>

## FVideoDecoderProResElectra::DecodeAccessUnit

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 213 · prototype

```
EDecoderError FVideoDecoderProResElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431167) · [вариант 2](symbols-0432.md#sym-431254)

<a id="sym-431216"></a>

## FVideoDecoderProResElectra::SendEndOfData

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 214 · prototype

```
EDecoderError FVideoDecoderProResElectra::SendEndOfData()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431169) · [вариант 2](symbols-0432.md#sym-431255)

<a id="sym-431217"></a>

## FVideoDecoderProResElectra::Flush

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 215 · prototype

```
EDecoderError FVideoDecoderProResElectra::Flush()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431170) · [вариант 2](symbols-0432.md#sym-431256)

<a id="sym-431218"></a>

## FVideoDecoderProResElectra::HaveOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 216 · prototype

```
EOutputStatus FVideoDecoderProResElectra::HaveOutput()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431171) · [вариант 2](symbols-0432.md#sym-431257)

<a id="sym-431219"></a>

## FVideoDecoderProResElectra::GetOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 217 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderProResElectra::GetOutput()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431172) · [вариант 2](symbols-0432.md#sym-431258)

<a id="sym-431220"></a>

## FVideoDecoderProResElectra::CreateBitstreamProcessor

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 219 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderProResElectra::CreateBitstreamProcessor()
```

AST · строки 219–224

```
221 Объявляет — TMap<FString, FVariant> DecoderFeatures;
222 Вызывает GetFeatures(DecoderFeatures)
223 Возвращает FElectraDecoderBitstreamProcessorGenericVideo::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-431221"></a>

## FVideoDecoderProResElectra::Suspend

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 226 · function

```
void FVideoDecoderProResElectra::Suspend()
```

AST · строки 226–227

```
227 Пустое тело функции.
```

<a id="sym-431222"></a>

## FVideoDecoderProResElectra::Resume

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 228 · function

```
void FVideoDecoderProResElectra::Resume()
```

AST · строки 228–229

```
229 Пустое тело функции.
```

<a id="sym-431223"></a>

## FVideoDecoderProResElectra::FProResHeader::Reset

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 270 · function

```
void FVideoDecoderProResElectra::FProResHeader::Reset()
```

AST · строки 270–285

```
272 Записывает в FrameSizeInBytes значение 0
273 Записывает в FrameType значение 0
274 Записывает в HeaderSize значение 0
275 Записывает в Version значение 0
276 Записывает в CreatorID значение 0
277 Записывает в FrameWidth значение 0
278 Записывает в FrameHeight значение 0
279 Записывает в FrameFlags значение 0
280 Записывает в Reserved1 значение 0
281 Записывает в ColorPrimaries значение 0
282 Записывает в ColorTransferFunction значение 0
283 Записывает в ColorMatrix значение 0
284 Записывает в SourcePixFormat значение 0
```

<a id="sym-431224"></a>

## FVideoDecoderProResElectra::FProResHeader::GetChromaType

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 286 · function

```
EChromaType FVideoDecoderProResElectra::FProResHeader::GetChromaType() const
```

AST · строки 286–294

```
288 Выбор ветви — switch(FrameFlags >> 6)
290   Ветка 2
290     Возвращает EChromaType::Chroma422
291   Ветка 3
291     Возвращает EChromaType::Chroma444
292   Ветка default
292     Возвращает EChromaType::Unknown
```

<a id="sym-431225"></a>

## FVideoDecoderProResElectra::FProResHeader::GetStructureType

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 295 · function

```
EStructureType FVideoDecoderProResElectra::FProResHeader::GetStructureType() const
```

AST · строки 295–304

```
297 Выбор ветви — switch((FrameFlags >> 2) & 3)
299   Ветка 0
299     Возвращает EStructureType::Progressive
300   Ветка 1
300     Возвращает EStructureType::TopFieldFirst
301   Ветка 2
301     Возвращает EStructureType::BottomFieldFirst
302   Ветка default
302     Возвращает EStructureType::Unknown
```

<a id="sym-431226"></a>

## FVideoDecoderProResElectra::FProResHeader::GetSourcePixFormat

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 305 · function

```
ESourcePixFormat FVideoDecoderProResElectra::FProResHeader::GetSourcePixFormat() const
```

AST · строки 305–324

```
307 Выбор ветви — switch(SourcePixFormat >> 4)
309   Ветка 0
309     Возвращает ESourcePixFormat::Unknown
310   Ветка 1
310     Возвращает ESourcePixFormat::Twovuy
311   Ветка 2
311     Возвращает ESourcePixFormat::v210
312   Ветка 3
312     Возвращает ESourcePixFormat::v216
313   Ветка 4
313     Возвращает ESourcePixFormat::r408
314   Ветка 5
314     Возвращает ESourcePixFormat::v408
315   Ветка 6
315     Возвращает ESourcePixFormat::r4fl
316   Ветка 7
316     Возвращает ESourcePixFormat::RGB
317   Ветка 8
317     Возвращает ESourcePixFormat::BGRA
318   Ветка 9
318     Возвращает ESourcePixFormat::n302
319   Ветка 10
319     Возвращает ESourcePixFormat::b64a
320   Ветка 11
320     Возвращает ESourcePixFormat::R10k
321   Ветка 12
321     Возвращает ESourcePixFormat::l302
322   Ветка default
322     Возвращает ESourcePixFormat::Invalid
```

<a id="sym-431227"></a>

## FVideoDecoderProResElectra::FProResHeader::GetSourceAlphaDepth

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 325 · function

```
ESourceAlpha FVideoDecoderProResElectra::FProResHeader::GetSourceAlphaDepth() const
```

AST · строки 325–333

```
327 Выбор ветви — switch(SourcePixFormat & 15)
329   Ветка 1
329     Возвращает ESourceAlpha::A8
330   Ветка 2
330     Возвращает ESourceAlpha::A16
331   Ветка default
331     Возвращает ESourceAlpha::None
```

<a id="sym-431228"></a>

## FVideoDecoderProResElectra::PostError

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 350 · prototype

```
bool FVideoDecoderProResElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0432.md#sym-431248)

<a id="sym-431229"></a>

## FVideoDecoderProResElectra::ParseHeader

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 351 · prototype

```
bool FVideoDecoderProResElectra::ParseHeader(const void * InData,int32 InNumData)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431165) · [вариант 2](symbols-0432.md#sym-431252)

<a id="sym-431230"></a>

## FVideoDecoderProResElectra::ConfigureOutputForInputFormat

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 352 · prototype

```
bool FVideoDecoderProResElectra::ConfigureOutputForInputFormat()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0432.md#sym-431166) · [вариант 2](symbols-0432.md#sym-431253)

<a id="sym-431231"></a>

## FProResVideoDecoderElectraFactory::Make4CC

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 390 · function

```
uint32 FProResVideoDecoderElectraFactory::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 390–393

```
392 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-431232"></a>

## FProResVideoDecoderElectraFactory::~FProResVideoDecoderElectraFactory

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 395 · function

```
FProResVideoDecoderElectraFactory::~FProResVideoDecoderElectraFactory()
```

AST · строки 395–396

```
396 Пустое тело функции.
```

<a id="sym-431233"></a>

## FProResVideoDecoderElectraFactory::GetListOfFactories

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 398 · function

```
void FProResVideoDecoderElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 398–401

```
400 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-431234"></a>

## FProResVideoDecoderElectraFactory::GetConfigurationOptions

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 403 · function

```
void FProResVideoDecoderElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderProResElectra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает FVideoDecoderProResElectra::GetConfigurationOptions(OutOptions)
```

<a id="sym-431235"></a>

## FProResVideoDecoderElectraFactory::SupportsDecoding

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 408 · function

```
int32 FProResVideoDecoderElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 408–478

```
410 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
412   Возвращает 0
414 Объявляет — FString Name;
415 Объявляет — bool bIsSupported = true;
416 Выбор ветви — switch(InCodecFormat.FourCC)
418   Ветка Make4CC('a','p','c','h')
420     Записывает в Name значение TEXT("Apple ProRes 422 High Quality")
421     Выходит из ближайшего цикла или switch — break;
423   Ветка Make4CC('a','p','c','n')
425     Записывает в Name значение TEXT("Apple ProRes 422 Standard Definition")
426     Выходит из ближайшего цикла или switch — break;
428   Ветка Make4CC('a','p','c','s')
430     Записывает в Name значение TEXT("Apple ProRes 422 LT")
431     Выходит из ближайшего цикла или switch — break;
433   Ветка Make4CC('a','p','c','o')
435     Записывает в Name значение TEXT("Apple ProRes 422 Proxy")
436     Выходит из ближайшего цикла или switch — break;
438   Ветка Make4CC('a','p','4','h')
440     Записывает в Name значение TEXT("Apple ProRes 4444")
441     Выходит из ближайшего цикла или switch — break;
443   Ветка Make4CC('a','p','4','x')
445     Записывает в Name значение TEXT("Apple ProRes 4444 XQ")
446     Выходит из ближайшего цикла или switch — break;
448   Ветка Make4CC('a','p','r','n')
450     Записывает в Name значение TEXT("Apple ProRes RAW")
451     Выходит из ближайшего цикла или switch — break;
453   Ветка Make4CC('a','p','r','h')
455     Записывает в Name значение TEXT("Apple ProRes RAW HQ")
456     Выходит из ближайшего цикла или switch — break;
458   Ветка default
460     Записывает в bIsSupported значение false
461     Выходит из ближайшего цикла или switch — break;
464 Если (bIsSupported)
466   Если (InCodecFormat.HumanReadableFormatInfo.IsEmpty())
468     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, FVariant(Name))
470   Иначе
472     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, InCodecFormat.HumanReadableFormatInfo)
474   Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::IsEveryFrameKeyframe, FVariant(true))
475   Возвращает 1
477 Возвращает 0
```

<a id="sym-431236"></a>

## FProResVideoDecoderElectraFactory::CreateDecoder

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 480 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FProResVideoDecoderElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 480–483

```
482 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderProResElectra, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-431237"></a>

## FProResVideoDecoderElectraFactory::GetProviderInformation

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 486 · function

```
const IProviderInformation & FProResVideoDecoderElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 486–487

```
487 Возвращает *this
```

<a id="sym-431238"></a>

## FProResVideoDecoderElectraFactory::GetName

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 488 · function

```
FString FProResVideoDecoderElectraFactory::GetName() const
```

AST · строки 488–489

```
489 Возвращает FString(TEXT("ProResLib"))
```

<a id="sym-431239"></a>

## FProResVideoDecoderElectraFactory::GetVersion

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 490 · function

```
FString FProResVideoDecoderElectraFactory::GetVersion() const
```

AST · строки 490–491

```
491 Возвращает (FString())
```

<a id="sym-431240"></a>

## FProResVideoDecoderElectraFactory::GetImplementation

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 492 · function

```
FString FProResVideoDecoderElectraFactory::GetImplementation() const
```

AST · строки 492–493

```
493 Возвращает (FString())
```

<a id="sym-431241"></a>

## FProResVideoDecoderElectraFactory::GetVendor

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 494 · function

```
FString FProResVideoDecoderElectraFactory::GetVendor() const
```

AST · строки 494–495

```
495 Возвращает (FString(TEXT("Apple")))
```

<a id="sym-431242"></a>

## FElectraMediaProResDecoder::Startup

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 505 · function

```
void FElectraMediaProResDecoder::Startup()
```

AST · строки 505–515

```
508 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
511 Вызывает check(!FProResVideoDecoderElectraFactory::Self.IsValid())
512 Записывает в FProResVideoDecoderElectraFactory::Self значение MakeShared<FProResVideoDecoderElectraFactory, ESPMode::ThreadSafe>()
514 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FProResVideoDecoderElectraFactory::Self.Get())
```

<a id="sym-431243"></a>

## FElectraMediaProResDecoder::Shutdown

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 517 · function

```
void FElectraMediaProResDecoder::Shutdown()
```

AST · строки 517–521

```
519 Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FProResVideoDecoderElectraFactory::Self.Get())
520 Вызывает FProResVideoDecoderElectraFactory::Self.Reset()
```

<a id="sym-431244"></a>

## FVideoDecoderProResElectra::FVideoDecoderProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 527 · function

```
FVideoDecoderProResElectra::FVideoDecoderProResElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 527–542

```
528 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
531 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(InitialCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
532 Записывает в AspectW значение (int32) vid.AspectRatioW
533 Записывает в AspectH значение (int32) vid.AspectRatioH
534 Записывает в DisplayWidth значение (int32) vid.Width
535 Записывает в DisplayHeight значение (int32) vid.Height
537 Записывает в DecodedWidth значение DisplayWidth
538 Записывает в DecodedHeight значение DisplayHeight
540 Записывает в MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), 5)
541 Обновляет MaxOutputBuffers операцией += с kElectraDecoderPipelineExtraFrames
```

<a id="sym-431245"></a>

## FVideoDecoderProResElectra::~FVideoDecoderProResElectra

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 544 · function

```
FVideoDecoderProResElectra::~FVideoDecoderProResElectra()
```

AST · строки 544–550

```
547 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
549 Вызывает Close()
```

<a id="sym-431246"></a>

## FVideoDecoderProResElectra::GetFeatures

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 552 · function

```
void FVideoDecoderProResElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 552–555

```
554 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-431247"></a>

## FVideoDecoderProResElectra::GetError

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 557 · function

```
IElectraDecoder::FError FVideoDecoderProResElectra::GetError() const
```

AST · строки 557–560

```
559 Возвращает LastError
```

<a id="sym-431248"></a>

## FVideoDecoderProResElectra::PostError

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 562 · function

```
bool FVideoDecoderProResElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 562–568

```
564 Записывает в LastError.Code значение Code
565 Записывает в LastError.SdkCode значение ApiReturnValue
566 Записывает в LastError.Message значение MoveTemp(Message)
567 Возвращает false
```

<a id="sym-431249"></a>

## FVideoDecoderProResElectra::Close

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 570 · function

```
void FVideoDecoderProResElectra::Close()
```

AST · строки 570–580

```
572 Вызывает ResetToCleanStart()
573 Если (Decoder)
575   Вызывает PRCloseDecoder(Decoder)
576   Записывает в Decoder значение nullptr
579 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-431250"></a>

## FVideoDecoderProResElectra::IsCompatibleWith

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 582 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderProResElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 582–585

```
584 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-431251"></a>

## FVideoDecoderProResElectra::ResetToCleanStart

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 587 · function

```
bool FVideoDecoderProResElectra::ResetToCleanStart()
```

AST · строки 587–592

```
589 Записывает в bFlushPending значение false
590 Вызывает CurrentOutput.Reset()
591 Возвращает true
```

<a id="sym-431252"></a>

## FVideoDecoderProResElectra::ParseHeader

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 594 · function

```
bool FVideoDecoderProResElectra::ParseHeader(const void * InData,int32 InNumData)
```

AST · строки 594–624

```
596 Если (InNumData < 36)
598   Возвращает false
600 Вызывает CurrentHeader.Reset()
601 Объявляет — MP4Utilities::FMP4AtomReader Reader(MakeConstArrayView<const uint8>(reinterpret_cast<const uint8*>(InData), InNumData));
602 Вызывает Reader.Read(CurrentHeader.FrameSizeInBytes)
603 Вызывает Reader.Read(CurrentHeader.FrameType)
604 Если (CurrentHeader.FrameType != MP4Utilities::MakeBoxAtom('i','c','p','f'))
606   Возвращает false
608 Вызывает Reader.Read(CurrentHeader.HeaderSize)
609 Если (CurrentHeader.HeaderSize < 28)
611   Возвращает false
613 Вызывает Reader.Read(CurrentHeader.Version)
614 Вызывает Reader.Read(CurrentHeader.CreatorID)
615 Вызывает Reader.Read(CurrentHeader.FrameWidth)
616 Вызывает Reader.Read(CurrentHeader.FrameHeight)
617 Вызывает Reader.Read(CurrentHeader.FrameFlags)
618 Вызывает Reader.Read(CurrentHeader.Reserved1)
619 Вызывает Reader.Read(CurrentHeader.ColorPrimaries)
620 Вызывает Reader.Read(CurrentHeader.ColorTransferFunction)
621 Вызывает Reader.Read(CurrentHeader.ColorMatrix)
622 Вызывает Reader.Read(CurrentHeader.SourcePixFormat)
623 Возвращает true
```

<a id="sym-431253"></a>

## FVideoDecoderProResElectra::ConfigureOutputForInputFormat

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 626 · function

```
bool FVideoDecoderProResElectra::ConfigureOutputForInputFormat()
```

AST · строки 626–681

```
628 Выбор ветви — switch(CurrentHeader.GetSourcePixFormat())
630   Ветка FProResHeader::ESourcePixFormat::Twovuy
632     Записывает в OutputPixelFormat значение kPRFormat_2vuy
633     Выходит из ближайшего цикла или switch — break;
635   Ветка FProResHeader::ESourcePixFormat::v210
637     Записывает в OutputPixelFormat значение kPRFormat_v210
638     Выходит из ближайшего цикла или switch — break;
640   Ветка FProResHeader::ESourcePixFormat::v216
642     Записывает в OutputPixelFormat значение kPRFormat_v216
643     Выходит из ближайшего цикла или switch — break;
645   Ветка FProResHeader::ESourcePixFormat::r4fl
647     Записывает в OutputPixelFormat значение kPRFormat_r4fl
648     Выходит из ближайшего цикла или switch — break;
650   Ветка FProResHeader::ESourcePixFormat::b64a
652     Записывает в OutputPixelFormat значение kPRFormat_b64a
653     Выходит из ближайшего цикла или switch — break;
655   Ветка FProResHeader::ESourcePixFormat::R10k
657     Записывает в OutputPixelFormat значение kPRFormat_R10k
658     Выходит из ближайшего цикла или switch — break;
660   Ветка FProResHeader::ESourcePixFormat::r408
661   Ветка FProResHeader::ESourcePixFormat::v408
662   Ветка FProResHeader::ESourcePixFormat::RGB
663   Ветка FProResHeader::ESourcePixFormat::BGRA
664   Ветка FProResHeader::ESourcePixFormat::n302
665   Ветка FProResHeader::ESourcePixFormat::l302
666   Ветка default
668     Записывает в OutputPixelFormat значение kPRFormat_y416
669     Выходит из ближайшего цикла или switch — break;
676 Записывает в OutDownscaleMode значение kPRFullSize
677 Записывает в OutputDiscardAlpha значение false
678 Записывает в OutputBufferBytesPerRow значение PRBytesPerRowNeededInPixelBuffer(DecodedWidth, OutputPixelFormat, OutDownscaleMode)
679 Записывает в BufferAllocationSize значение OutputBufferBytesPerRow * DecodedHeight
680 Возвращает true
```

<a id="sym-431254"></a>

## FVideoDecoderProResElectra::DecodeAccessUnit

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 684 · function

```
IElectraDecoder::EDecoderError FVideoDecoderProResElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 684–924

```
687 Если (LastError.IsSet())
689   Возвращает IElectraDecoder::EDecoderError::Error
693 Если (bFlushPending)
695   Возвращает IElectraDecoder::EDecoderError::EndOfData
700 Если (CurrentOutput.IsValid())
702   Возвращает IElectraDecoder::EDecoderError::NoBuffer
705 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
707   Если (D3D12ResourcePool.IsValid() && !D3D12ResourcePool->BufferAvailable())
709     Возвращает IElectraDecoder::EDecoderError::NoBuffer
714 Если (!Decoder)
716   Записывает в Decoder значение PROpenDecoder(0, nullptr)
717   Если (!Decoder)
719     Вызывает PostError(0, TEXT("PROpenDecoder() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
720     Возвращает IElectraDecoder::EDecoderError::Error
725 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
727   Если (!ParseHeader(InInputAccessUnit.Data, (int32) InInputAccessUnit.DataSize))
729     Вызывает PostError(0, TEXT("Failed to parse the ProRes header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
730     Возвращает IElectraDecoder::EDecoderError::Error
733   Если (DecodedWidth != CurrentHeader.FrameWidth || DecodedHeight != CurrentHeader.FrameHeight)
735     Записывает в DecodedWidth значение CurrentHeader.FrameWidth
736     Записывает в DecodedHeight значение CurrentHeader.FrameHeight
739   Если (!ConfigureOutputForInputFormat())
741     Вызывает PostError(0, TEXT("Failed to configure the ProRes output for the current input format"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
742     Возвращает IElectraDecoder::EDecoderError::Error
745   Объявляет — void* PlatformDevice = nullptr;
746   Объявляет — int32 PlatformDeviceVersion = 0;
747   Объявляет — bool bUseGPUBuffers = false;
748   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
749     Вызывает FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&PlatformDevice, &PlatformDeviceVersion)
750     Записывает в bUseGPUBuffers значение (PlatformDevice && PlatformDeviceVersion >= 12000)
753   Объявляет — TSharedPtr<FVideoDecoderOutputProResElectra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputProResElectra>();
754   Записывает в NewOutput->PTS значение InInputAccessUnit.PTS
755   Записывает в NewOutput->UserValue значение InInputAccessUnit.UserValue
757   Записывает в NewOutput->Width значение DecodedWidth
758   Записывает в NewOutput->Height значение DecodedHeight
759   Записывает в NewOutput->Pitch значение DecodedWidth
760   Записывает в NewOutput->Crop.Right значение DecodedWidth - DisplayWidth
761   Записывает в NewOutput->Crop.Bottom значение DecodedHeight - DisplayHeight
762   Если (AspectW && AspectH)
764     Записывает в NewOutput->AspectW значение AspectW
765     Записывает в NewOutput->AspectH значение AspectH
768   Записывает в NewOutput->ImageWidth значение DecodedWidth - NewOutput->Crop.Left - NewOutput->Crop.Right
769   Записывает в NewOutput->ImageHeight значение DecodedHeight - NewOutput->Crop.Top - NewOutput->Crop.Bottom
771   Записывает в NewOutput->Codec4CC значение InitialCodecFormat.FourCC
772   Записывает в NewOutput->PixelFormat значение static_cast<int32>(OutputPixelFormat)
773   Выбор ветви — switch(OutputPixelFormat)
775     Ветка kPRFormat_2vuy
777       Записывает в NewOutput->NumBits значение 8
778       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_B8G8R8A8
779       Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::CbY0CrY1
780       Обновляет NewOutput->Width операцией /= с 2
781       Обновляет NewOutput->Pitch операцией *= с 2
782       Выходит из ближайшего цикла или switch — break;
784     Ветка kPRFormat_y416
786       Записывает в NewOutput->NumBits значение 16
787       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A16B16G16R16
788       Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::YCbCr_Alpha
789       Обновляет NewOutput->Pitch операцией *= с 8
790       Выходит из ближайшего цикла или switch — break;
792     Ветка kPRFormat_r4fl
794       Записывает в NewOutput->NumBits значение 32
795       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A32B32G32R32F
796       Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::YCbCr_Alpha
797       Обновляет NewOutput->Pitch операцией *= с 16
798       Выходит из ближайшего цикла или switch — break;
800     Ветка kPRFormat_v210
802       Записывает в NewOutput->NumBits значение 10
803       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A2B10G10R10
804       Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::CbY0CrY1
805       Записывает в NewOutput->Width значение 4 * ((NewOutput->Width + 5) / 6)
806       Записывает в NewOutput->Pitch значение NewOutput->Width * 4
807       Выходит из ближайшего цикла или switch — break;
809     Ветка kPRFormat_v216
811       Записывает в NewOutput->NumBits значение 16
812       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A16B16G16R16
813       Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::CbY0CrY1
814       Обновляет NewOutput->Width операцией /= с 2
815       Обновляет NewOutput->Pitch операцией *= с 4
816       Выходит из ближайшего цикла или switch — break;
818     Ветка kPRFormat_b64a
820       Записывает в NewOutput->NumBits значение 16
821       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A16B16G16R16
822       Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::ARGB_BigEndian
823       Обновляет NewOutput->Pitch операцией *= с 8
824       Выходит из ближайшего цикла или switch — break;
826     Ветка kPRFormat_R10k
827     Ветка kPRFormat_r210
828     Ветка default
830       Записывает в NewOutput->NumBits значение 0
831       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_Unknown
832       Выходит из ближайшего цикла или switch — break;
836   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("prores")))
837   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec_4cc"), FVariant(InitialCodecFormat.FourCC))
839   Объявляет — PRPixelBuffer pb;
840   Вызывает FMemory::Memzero(pb)
841   Записывает в pb.format значение OutputPixelFormat
842   Записывает в pb.width значение DecodedWidth
843   Записывает в pb.height значение DecodedHeight
845   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
846     Если (bUseGPUBuffers)
851       Объявляет — TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice));
852       Объявляет — HRESULT Result;
853       Объявляет — FString ResultMsg;
856       Если (!D3D12ResourcePool)
859         Записывает в D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers, NewOutput->Width, NewOutput->Height, NewOutput->Pitch / NewOutput->Width)
863       Объявляет — uint32 BufferPitch;
864       Вызывает D3D12ResourcePool->AllocateOutputDataAsBuffer(Result, ResultMsg, NewOutput->GPUBuffer, BufferPitch)
865       Если (NewOutput->GPUBuffer.Resource)
868         Записывает в NewOutput->Pitch значение BufferPitch
870         Объявляет — void* BufferAddr;
871         Записывает в Result значение NewOutput->GPUBuffer.Resource->Map(0, nullptr, &BufferAddr)
872         Если (SUCCEEDED(Result))
874           Вызывает check((uint32)OutputBufferBytesPerRow <= BufferPitch)
875           Записывает в pb.baseAddr значение (unsigned char*)BufferAddr
876           Записывает в pb.rowBytes значение BufferPitch
878         Иначе
880           Вызывает PostError((int32)Result, TEXT("Failed to map DX12 texture buffer"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
881           Возвращает IElectraDecoder::EDecoderError::Error
884       Иначе
886         Вызывает PostError((int32)Result, FString::Printf(TEXT("Failed to allocate DX12 texture buffer (%s)"), *ResultMsg), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
887         Возвращает IElectraDecoder::EDecoderError::Error
890     Фрагмент с неоднозначным синтаксисом — else
893   Записывает в NewOutput->Buffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
894   Вызывает NewOutput->Buffer->AddUninitialized(BufferAllocationSize)
896   Записывает в pb.baseAddr значение NewOutput->Buffer->GetData()
897   Записывает в pb.rowBytes значение OutputBufferBytesPerRow
900   Объявляет — int NumBytesDecoded = PRDecodeFrame(Decoder, InInputAccessUnit.Data, static_cast<int>(InInputAccessUnit.DataSize), &pb, OutDownscaleMode, OutputDiscardAlpha);
902   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
903     Если (bUseGPUBuffers)
906       Вызывает NewOutput->GPUBuffer.Resource->Unmap(0, nullptr)
908       Если (NumBytesDecoded >= 0)
910         Вызывает NewOutput->GPUBuffer.Fence->Signal(NewOutput->GPUBuffer.FenceValue)
915   Если (NumBytesDecoded < 0)
917     Вызывает PostError(NumBytesDecoded, TEXT("PRDecodeFrame() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
918     Возвращает IElectraDecoder::EDecoderError::Error
921   Записывает в CurrentOutput значение MoveTemp(NewOutput)
923 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-431255"></a>

## FVideoDecoderProResElectra::SendEndOfData

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 926 · function

```
IElectraDecoder::EDecoderError FVideoDecoderProResElectra::SendEndOfData()
```

AST · строки 926–940

```
929 Если (LastError.IsSet())
931   Возвращает IElectraDecoder::EDecoderError::Error
934 Если (bFlushPending)
936   Возвращает IElectraDecoder::EDecoderError::EndOfData
938 Записывает в bFlushPending значение true
939 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-431256"></a>

## FVideoDecoderProResElectra::Flush

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 942 · function

```
IElectraDecoder::EDecoderError FVideoDecoderProResElectra::Flush()
```

AST · строки 942–951

```
945 Если (LastError.IsSet())
947   Возвращает IElectraDecoder::EDecoderError::Error
949 Вызывает ResetToCleanStart()
950 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-431257"></a>

## FVideoDecoderProResElectra::HaveOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 953 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderProResElectra::HaveOutput()
```

AST · строки 953–972

```
956 Если (LastError.IsSet())
958   Возвращает IElectraDecoder::EOutputStatus::Error
961 Если (CurrentOutput.IsValid())
963   Возвращает IElectraDecoder::EOutputStatus::Available
966 Если (bFlushPending)
968   Записывает в bFlushPending значение false
969   Возвращает IElectraDecoder::EOutputStatus::EndOfData
971 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-431258"></a>

## FVideoDecoderProResElectra::GetOutput

Plugins/Media/AppleProResDecoderElectra/Source/AppleProResDecoderElectra/Private/ProResDecoder/Windows/ElectraMediaProResDecoder.cpp, строка 974 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderProResElectra::GetOutput()
```

AST · строки 974–979

```
976 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
977 Вызывает CurrentOutput.Reset()
978 Возвращает Out
```

<a id="sym-431259"></a>

## AppleProRes::GetFrameHeaderColorPrimaries

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 11 · function

```
int32_t AppleProRes::GetFrameHeaderColorPrimaries(EAppleProResEncoderColorPrimaries InColorPrimary)
```

AST · строки 11–26

```
13 Выбор ветви — switch (InColorPrimary)
15   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_525_60HZ
16     Возвращает kProResFormatDescriptionColorPrimaries_SMPTE_C
17   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_625_50HZ
18     Возвращает kProResFormatDescriptionColorPrimaries_EBU_3213
19   Ветка EAppleProResEncoderColorPrimaries::CD_HDREC709
20     Возвращает kProResFormatDescriptionColorPrimaries_ITU_R_709_2
21   Ветка default
22     Вызывает check(false)
25 Возвращает 0
```

<a id="sym-431260"></a>

## AppleProRes::GetColorPrimaries

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 28 · function

```
ProResFormatDescriptionColorPrimaries AppleProRes::GetColorPrimaries(EAppleProResEncoderColorPrimaries InColorPrimary)
```

AST · строки 28–43

```
30 Выбор ветви — switch (InColorPrimary)
32   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_525_60HZ
33     Возвращает kProResFormatDescriptionColorPrimaries_SMPTE_C
34   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_625_50HZ
35     Возвращает kProResFormatDescriptionColorPrimaries_EBU_3213
36   Ветка EAppleProResEncoderColorPrimaries::CD_HDREC709
37     Возвращает kProResFormatDescriptionColorPrimaries_ITU_R_709_2
38   Ветка default
39     Вызывает check(false)
42 Возвращает kProResFormatDescriptionColorPrimaries_SMPTE_C
```

<a id="sym-431261"></a>

## AppleProRes::GetTransferFunction

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 45 · function

```
ProResFormatDescriptionTransferFunction AppleProRes::GetTransferFunction(EAppleProResEncoderColorPrimaries InColorPrimary)
```

AST · строки 45–58

```
47 Выбор ветви — switch (InColorPrimary)
49   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_525_60HZ
50   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_625_50HZ
51   Ветка EAppleProResEncoderColorPrimaries::CD_HDREC709
52     Возвращает kProResFormatDescriptionTransferFunction_ITU_R_709_2
53   Ветка default
54     Вызывает check(false)
57 Возвращает kProResFormatDescriptionTransferFunction_ITU_R_709_2
```

<a id="sym-431262"></a>

## AppleProRes::GetFrameHeaderTransferCharacteristic

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 60 · function

```
int32_t AppleProRes::GetFrameHeaderTransferCharacteristic(EAppleProResEncoderColorPrimaries InColorPrimary)
```

AST · строки 60–73

```
62 Выбор ветви — switch (InColorPrimary)
64   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_525_60HZ
65   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_625_50HZ
66   Ветка EAppleProResEncoderColorPrimaries::CD_HDREC709
67     Возвращает kPRTransferCharacteristic_ITU_R_709
68   Ветка default
69     Вызывает check(false)
72 Возвращает 0
```

<a id="sym-431263"></a>

## AppleProRes::GetYCbCrMatrix

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 75 · function

```
ProResFormatDescriptionYCbCrMatrix AppleProRes::GetYCbCrMatrix(EAppleProResEncoderColorPrimaries InColorPrimary)
```

AST · строки 75–89

```
77 Выбор ветви — switch (InColorPrimary)
79   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_525_60HZ
80   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_625_50HZ
81     Возвращает kProResFormatDescriptionYCbCrMatrix_ITU_R_601_4
82   Ветка EAppleProResEncoderColorPrimaries::CD_HDREC709
83     Возвращает kProResFormatDescriptionYCbCrMatrix_ITU_R_709_2
84   Ветка default
85     Вызывает check(false)
88 Возвращает kProResFormatDescriptionYCbCrMatrix_ITU_R_601_4
```

<a id="sym-431264"></a>

## AppleProRes::GetFrameHeaderMatrixCoefficients

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 91 · function

```
int32_t AppleProRes::GetFrameHeaderMatrixCoefficients(EAppleProResEncoderColorPrimaries InColorPrimary)
```

AST · строки 91–105

```
93 Выбор ветви — switch (InColorPrimary)
95   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_525_60HZ
96   Ветка EAppleProResEncoderColorPrimaries::CD_SDREC601_625_50HZ
97     Возвращает kPRMatrixCoefficients_ITU_R_601
98   Ветка EAppleProResEncoderColorPrimaries::CD_HDREC709
99     Возвращает kPRMatrixCoefficients_ITU_R_709
100   Ветка default
101     Вызывает check(false)
104 Возвращает 0
```

<a id="sym-431265"></a>

## AppleProRes::GetInterlaceMode

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 107 · function

```
PRInterlaceMode AppleProRes::GetInterlaceMode(EAppleProResEncoderScanMode InScanMode)
```

AST · строки 107–122

```
109 Выбор ветви — switch (InScanMode)
111   Ветка EAppleProResEncoderScanMode::IM_PROGRESSIVE_SCAN
112     Возвращает kPRProgressiveScan
113   Ветка EAppleProResEncoderScanMode::IM_INTERLACED_TOP_FIELD_FIRST
114     Возвращает kPRInterlacedTopFieldFirst
115   Ветка EAppleProResEncoderScanMode::IM_INTERLATED_BOTTOM_FIRST_FIRST
116     Возвращает kPRInterlacedBottomFieldFirst
117   Ветка default
118     Вызывает check(false)
121 Возвращает kPRProgressiveScan
```

<a id="sym-431266"></a>

## AppleProRes::GetFieldCount

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 124 · function

```
uint32_t AppleProRes::GetFieldCount(EAppleProResEncoderScanMode InScanMode)
```

AST · строки 124–138

```
126 Выбор ветви — switch (InScanMode)
128   Ветка EAppleProResEncoderScanMode::IM_PROGRESSIVE_SCAN
129     Возвращает 1
130   Ветка EAppleProResEncoderScanMode::IM_INTERLACED_TOP_FIELD_FIRST
131   Ветка EAppleProResEncoderScanMode::IM_INTERLATED_BOTTOM_FIRST_FIRST
132     Возвращает 2
133   Ветка default
134     Вызывает check(false)
137 Возвращает 0
```

<a id="sym-431267"></a>

## AppleProRes::GetBitDepth

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 140 · function

```
uint32_t AppleProRes::GetBitDepth(EAppleProResEncoderCodec InEncodingFormat,bool bWriteAlpha)
```

AST · строки 140–149

```
142 Выбор ветви — switch (InEncodingFormat)
144   Ветка EAppleProResEncoderCodec::ProRes_4444
145     Возвращает bWriteAlpha ? 32 : 24
146   Ветка default
147     Возвращает 24
```

<a id="sym-431268"></a>

## AppleProRes::GetCodecType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 151 · function

```
PRCodecType AppleProRes::GetCodecType(EAppleProResEncoderCodec InEncodingFormat)
```

AST · строки 151–172

```
153 Выбор ветви — switch (InEncodingFormat)
155   Ветка EAppleProResEncoderCodec::ProRes_422HQ
156     Возвращает kPRType422HQ
157   Ветка EAppleProResEncoderCodec::ProRes_422
158     Возвращает kPRType422
159   Ветка EAppleProResEncoderCodec::ProRes_422LT
160     Возвращает kPRType422LT
161   Ветка EAppleProResEncoderCodec::ProRes_422Proxy
162     Возвращает kPRType422Proxy
163   Ветка EAppleProResEncoderCodec::ProRes_4444
164     Возвращает kPRType4444
165   Ветка EAppleProResEncoderCodec::ProRes_4444XQ
166     Возвращает kPRType4444XQ
167   Ветка default
168     Вызывает check(false)
171 Возвращает kPRType422HQ
```

<a id="sym-431269"></a>

## AppleProRes::GetFieldDetail

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 174 · function

```
ProResFormatDescriptionFieldDetail AppleProRes::GetFieldDetail(EAppleProResEncoderScanMode InScanMode)
```

AST · строки 174–189

```
176 Выбор ветви — switch (InScanMode)
178   Ветка EAppleProResEncoderScanMode::IM_PROGRESSIVE_SCAN
179     Возвращает kProResFormatDescriptionFieldDetail_Unknown
180   Ветка EAppleProResEncoderScanMode::IM_INTERLACED_TOP_FIELD_FIRST
181     Возвращает kProResFormatDescriptionFieldDetail_SpatialFirstLineEarly
182   Ветка EAppleProResEncoderScanMode::IM_INTERLATED_BOTTOM_FIRST_FIRST
183     Возвращает kProResFormatDescriptionFieldDetail_SpatialFirstLineLate
184   Ветка default
185     Вызывает check(false)
188 Возвращает kProResFormatDescriptionFieldDetail_Unknown
```

<a id="sym-431270"></a>

## AppleProRes::ConvertPixelDataToRGBA4444

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 191 · function

```
bool AppleProRes::ConvertPixelDataToRGBA4444(const FImagePixelData * InPixelData,bool bWriteAlpha,TArray<uint8> & OutDestinationBuffer)
```

AST · строки 191–256

```
193 Выбор ветви — switch (InPixelData->GetType())
195   Ветка EImagePixelType::Color
198     Объявляет — int64 SizeInBytes;
199     Объявляет — const void* OutRawData = nullptr;
200     Вызывает InPixelData->GetRawData(OutRawData, SizeInBytes)
201     Объявляет — int64 NumPixels = InPixelData->GetSize().X * InPixelData->GetSize().Y;
203     Объявляет — uint8* SourceBuffer = (uint8*)OutRawData;
204     Объявляет — uint8* DestinationBuffer = (uint8*)OutDestinationBuffer.GetData();
205     Объявляет — const uint8 AlphaMultiplier = bWriteAlpha ? 1 : 0;
208     Цикл — for (int64 Index = 0; Index < NumPixels; Index++)
210       Записывает в DestinationBuffer[0] значение SourceBuffer[3] * AlphaMultiplier
211       Записывает в DestinationBuffer[2] значение SourceBuffer[2]
212       Записывает в DestinationBuffer[4] значение SourceBuffer[1]
213       Записывает в DestinationBuffer[6] значение SourceBuffer[0]
214       Обновляет DestinationBuffer операцией += с 8
215       Обновляет SourceBuffer операцией += с 4
218     Возвращает true
219   Ветка EImagePixelType::Float16
222     Объявляет — int64 SizeInBytes;
223     Объявляет — const void* OutRawData = nullptr;
224     Вызывает InPixelData->GetRawData(OutRawData, SizeInBytes)
225     Объявляет — int64 NumPixels = InPixelData->GetSize().X * InPixelData->GetSize().Y;
227     Объявляет — const FFloat16Color* ColorData = (FFloat16Color*)(OutRawData);
229     Объявляет — uint8* DestinationBuffer = (uint8*)OutDestinationBuffer.GetData();
230     Объявляет — const uint8 AlphaMultiplier = bWriteAlpha ? 1 : 0;
233     Цикл — for (int64 Index = 0; Index < NumPixels; Index++)
235       Объявляет — uint16 A = FMath::Clamp((int32)((ColorData[Index].A) * AlphaMultiplier * 65535), 0, 65535);
236       Объявляет — uint16 R = FMath::Clamp((int32)(ColorData[Index].R * 65535), 0, 65535);
237       Объявляет — uint16 G = FMath::Clamp((int32)(ColorData[Index].G * 65535), 0, 65535);
238       Объявляет — uint16 B = FMath::Clamp((int32)(ColorData[Index].B * 65535), 0, 65535);
240       Записывает в DestinationBuffer[0] значение A >> 8
241       Записывает в DestinationBuffer[1] значение A & 0x00FF
242       Записывает в DestinationBuffer[2] значение R >> 8
243       Записывает в DestinationBuffer[3] значение R & 0x00FF
244       Записывает в DestinationBuffer[4] значение G >> 8
245       Записывает в DestinationBuffer[5] значение G & 0x00FF
246       Записывает в DestinationBuffer[6] значение B >> 8
247       Записывает в DestinationBuffer[7] значение B & 0x00FF
248       Обновляет DestinationBuffer операцией += с 8
251     Возвращает true
254 Возвращает false
```

<a id="sym-431271"></a>

## FAppleProResEncoder::FAppleProResEncoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 259 · function

```
FAppleProResEncoder::FAppleProResEncoder(const FAppleProResEncoderOptions & InOptions)
```

AST · строки 259–270

```
260 Инициализирует — : Options(InOptions) , bInitialized(false) , bFinalized(false) , VideoFormatDescription(NULL) , AudioFormatDescription(NULL) , TimecodeFormatDescription(NULL) , FileWriter(NULL) , Encoder(NULL)
268 Пустое тело функции.
```

<a id="sym-431272"></a>

## FAppleProResEncoder::~FAppleProResEncoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 272 · function

```
FAppleProResEncoder::~FAppleProResEncoder()
```

Передаёт управление Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–276

```
275 Вызывает Finalize()
```

<a id="sym-431273"></a>

## FAppleProResEncoder::Initialize

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 278 · function

```
bool FAppleProResEncoder::Initialize()
```

AST с фрагментами · строки 278–430

```
281 Если (!UE::AppleProResMedia::LoadProResToolbox())
283   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to initialize ProRes Encoder.")
284   Возвращает false
288 Записывает в Encoder значение PROpenEncoder(FMath::Max(Options.MaxNumberOfEncodingThreads, 0), /*ThreadStartupCallback*/ nullptr)
289 Если (!Encoder)
291   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to initialize ProRes Encoder.")
292   Возвращает false
295 Операция — ON_SCOPE_EXIT { // Clear any allocated resources if initialization failed. if (!bInitialized) { ReleaseAndClearResources(); } }
305 Если (IFileManager::Get().FileExists(*Options.OutputFilename))
307   Вызывает UE_LOGF(LogAppleProResMedia, Display, "Deleting existing file \"%ls\" (%lld bytes) before initializing new one.", *Options.OutputFilename, IFileManager::Get().FileSize(*Options.OutputFilename))
308   Вызывает IFileManager::Get().Delete(*Options.OutputFilename)
312 Объявляет — PRStatus Status = ProResFileWriterCreate(TCHAR_TO_ANSI(*Options.OutputFilename), /*Out*/ &FileWriter);
313 Если (Status != 0)
315   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to create file writer at path: \"%ls\".", *Options.OutputFilename)
316   Возвращает false
320 Объявляет — PRTimeScale ProResTimescale = Options.FrameRate.Numerator;
322 Записывает в CurrentVideoTime.value значение Options.FrameNumberOffset * Options.FrameRate.Denominator
323 Записывает в CurrentVideoTime.timescale значение Options.FrameRate.Numerator
324 Записывает в CurrentVideoTime.flags значение kPRTimeFlags_Valid
325 Записывает в CurrentVideoTime.epoch значение 0
328 Записывает в Status значение ProResFileWriterSetMovieTimescale(FileWriter, ProResTimescale)
329 Если (Status != 0)
331   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to set Movie Timescale")
332   Возвращает false
337 Записывает в Status значение ProResFileWriterAddTrack(FileWriter, kPRMediaType_Video, &VideoTrackId)
338 Если (Status != 0)
340   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to add video track to file writer at path: \"%ls\".", *Options.OutputFilename)
341   Возвращает false
343 Записывает в Status значение ProResFileWriterSetTrackMediaTimescale(FileWriter, VideoTrackId, ProResTimescale)
344 Если (Status != 0)
346   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to set video track timescale to file writer at path: \"%ls\".", *Options.OutputFilename)
347   Возвращает false
353 Если (Options.bIncludeAudio)
355   Записывает в Status значение ProResFileWriterAddTrack(FileWriter, kPRMediaType_Audio, &AudioTrackId)
356   Если (Status != 0)
358     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to add audio track to file writer at path: \"%ls\".", *Options.OutputFilename)
359     Возвращает false
363   Если (!ensureMsgf(Options.AudioSampleRate > 0, TEXT("AudioSampleRate must be greater than zero!")))
365     Возвращает false
368   Объявляет — PRTimeScale ProResAudioTimescale = Options.AudioSampleRate;
369   Записывает в Status значение ProResFileWriterSetTrackMediaTimescale(FileWriter, AudioTrackId, ProResAudioTimescale)
370   Если (Status != 0)
372     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to set audio track timescale to file writer at path: \"%ls\".", *Options.OutputFilename)
373     Возвращает false
380 Записывает в Status значение ProResFileWriterAddTrack(FileWriter, kPRMediaType_Timecode, &TimecodeTrackId)
381 Если (Status != 0)
383   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to add timecode track to file writer at path: \"%ls\".", *Options.OutputFilename)
384   Возвращает false
386 Записывает в Status значение ProResFileWriterSetTrackMediaTimescale(FileWriter, TimecodeTrackId, ProResTimescale)
387 Если (Status != 0)
389   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to set timecode track timescale to file writer at path: \"%ls\".", *Options.OutputFilename)
390   Возвращает false
396 Объявляет — bool bSuccess = InitializeVideoTrack();
397 Если (!bSuccess)
399   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to initialize video track with specified settings for file writer at path: \"%ls\".", *Options.OutputFilename)
400   Возвращает false
403 Записывает в bSuccess значение InitializeTimecodeTrack()
404 Если (!bSuccess)
406   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to initialize timecode track with specified settings for file writer at path: \"%ls\".", *Options.OutputFilename)
407   Возвращает false
410 Если (Options.bIncludeAudio)
412   Записывает в bSuccess значение InitializeAudioTrack()
413   Если (!bSuccess)
415     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to initialize audio track with specified settings for file writer at path: \"%ls\".", *Options.OutputFilename)
416     Возвращает false
421 Записывает в Status значение ProResFileWriterBeginSession(FileWriter, CurrentVideoTime)
422 Если (Status != 0)
424   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to begin session with file writer at path: \"%ls\".", *Options.OutputFilename)
425   Возвращает false
428 Записывает в bInitialized значение true
429 Возвращает true
```

<a id="sym-431274"></a>

## FAppleProResEncoder::InitializeVideoTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 434 · function

```
bool FAppleProResEncoder::InitializeVideoTrack()
```

AST · строки 434–483

```
437 Вызывает PRGetCompressedFrameSize(AppleProRes::GetCodecType(Options.Codec), Options.bWriteAlpha, Options.Width, Options.Height, &MaxCompressedFrameSize, &TargetCompressedFrameSize)
440 Объявляет — const int32 MaxChunkSize = 4 * 1024 * 1024;
441 Объявляет — const int32 MaxFrameCount = FMath::Max(MaxChunkSize / TargetCompressedFrameSize, 1);
443 Объявляет — PRStatus Status = ProResFileWriterSetTrackPreferredChunkSize(FileWriter, VideoTrackId, MaxFrameCount * TargetCompressedFrameSize);
444 Если (Status != 0)
446   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to set preferred chunk size for video track for file writer at path: \"%ls\".", *Options.OutputFilename)
447   Возвращает false
450 Объявляет — const ProResFormatDescriptionColorPrimaries ColorPrimaries = AppleProRes::GetColorPrimaries(Options.ColorPrimaries);
451 Объявляет — const ProResFormatDescriptionTransferFunction TransferFunction = AppleProRes::GetTransferFunction(Options.ColorPrimaries);
452 Объявляет — const ProResFormatDescriptionYCbCrMatrix Matrix = AppleProRes::GetYCbCrMatrix(Options.ColorPrimaries);
454 Объявляет — const uint32 PixelAspectRatio = 1;
455 Объявляет — PRVideoDimensions Dimensions;
456 Записывает в Dimensions.width значение Options.Width
457 Записывает в Dimensions.height значение Options.Height
460 Записывает в Status значение ProResVideoFormatDescriptionCreate( AppleProRes::GetCodecType(Options.Codec), Dimensions, AppleProRes::GetBitDepth(Options.Codec, Options.bWriteAlpha), AppleProRes::GetFieldCount(Options.ScanMode), AppleProRes::GetFieldDetail(Options.ScanMode), ColorPrimaries, TransferFunction, Matrix, PixelAspectRatio, PixelAspectRatio, nullptr, false, 0.0f, &VideoFormatDescription)
476 Если (Status != 0)
478   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to create a VideoFormatDescription from settings for file writer at path: \"%ls\".", *Options.OutputFilename)
479   Возвращает false
482 Возвращает true
```

<a id="sym-431275"></a>

## FAppleProResEncoder::InitializeTimecodeTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 485 · function

```
bool FAppleProResEncoder::InitializeTimecodeTrack()
```

AST · строки 485–511

```
487 Объявляет — PRTime FrameDuration;
488 Записывает в FrameDuration.value значение Options.FrameRate.Denominator
489 Записывает в FrameDuration.timescale значение Options.FrameRate.Numerator
490 Записывает в FrameDuration.flags значение kPRTimeFlags_Valid
491 Записывает в FrameDuration.epoch значение 0
493 Объявляет — const FFrameRate TwentyNineNineSeven = FFrameRate(30000, 1001);
495 Объявляет — uint32_t FrameQuanta = FMath::CeilToInt((float)Options.FrameRate.Numerator / (float)Options.FrameRate.Denominator);
496 Объявляет — PRStatus Status = ProResTimecodeFormatDescriptionCreate( FrameDuration, FrameQuanta, (Options.bDropFrameTimecode && (Options.FrameRate == TwentyNineNineSeven)) ? kProResTimecodeFlag_DropFrame : 0, nullptr, 0, 0, &TimecodeFormatDescription);
504 Если (Status != 0)
506   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to create a TimecodeFormatDescription from settings for file writer at path: \"%ls\".", *Options.OutputFilename)
507   Возвращает false
510 Возвращает true
```

<a id="sym-431276"></a>

## FAppleProResEncoder::InitializeAudioTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 513 · function

```
bool FAppleProResEncoder::InitializeAudioTrack()
```

AST · строки 513–551

```
515 Объявляет — AudioStreamBasicDescription AudioSettings = {};
516 Записывает в AudioSettings.mSampleRate значение Options.AudioSampleRate
517 Записывает в AudioSettings.mFormatID значение kAudioFormatLinearPCM
518 Записывает в AudioSettings.mFormatFlags значение kAudioFormatFlagIsSignedInteger | kAudioFormatFlagIsPacked
521 Записывает в AudioSamplesPerFrame значение FMath::FloorToInt(Options.AudioSampleRate * Options.FrameRate.AsInterval())
525 Записывает в AudioSettings.mBytesPerPacket значение Options.AudioChannelCount * sizeof(int16)
526 Записывает в AudioSettings.mFramesPerPacket значение 1
527 Записывает в AudioSettings.mBytesPerFrame значение Options.AudioChannelCount * sizeof(int16)
528 Записывает в AudioSettings.mChannelsPerFrame значение Options.AudioChannelCount
529 Записывает в AudioSettings.mBitsPerChannel значение sizeof(int16)*8
530 Записывает в AudioSettings.mReserved значение 0
532 Записывает в CurrentAudioTime.value значение Options.FrameNumberOffset * Options.FrameRate.Denominator
533 Записывает в CurrentAudioTime.timescale значение Options.AudioSampleRate
534 Записывает в CurrentAudioTime.flags значение kPRTimeFlags_Valid
535 Записывает в CurrentAudioTime.epoch значение 0
538 Объявляет — PRStatus Status = ProResAudioFormatDescriptionCreate( &AudioSettings, 0, NULL, &AudioFormatDescription);
544 Если (Status != 0)
546   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to create a AudioFormatDescription from settings for file writer at path: \"%ls\".", *Options.OutputFilename)
547   Возвращает false
550 Возвращает true
```

<a id="sym-431277"></a>

## FAppleProResEncoder::Finalize

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 553 · function

```
void FAppleProResEncoder::Finalize()
```

AST · строки 553–608

```
555 Если (bFinalized || !bInitialized)
557   Завершает вызов без значения
560 Если (FileWriter)
562   Объявляет — PRStatus Status = ProResFileWriterMarkEndOfDataForTrack(FileWriter, VideoTrackId);
563   Если (Status != 0)
565     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to Mark End of Data for Video Track for file writer at path: \"%ls\".", *Options.OutputFilename)
568   Записывает в Status значение ProResFileWriterMarkEndOfDataForTrack(FileWriter, TimecodeTrackId)
569   Если (Status != 0)
571     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to Mark End of Data for Timecode Track for file writer at path: \"%ls\".", *Options.OutputFilename)
574   Если (Options.bIncludeAudio)
576     Записывает в Status значение ProResFileWriterMarkEndOfDataForTrack(FileWriter, AudioTrackId)
577     Если (Status != 0)
579       Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to Mark End of Data for Audio Track for file writer at path: \"%ls\".", *Options.OutputFilename)
584   Обновляет CurrentVideoTime.value операцией += с Options.FrameRate.Denominator
585   Записывает в Status значение ProResFileWriterEndSession(FileWriter, CurrentVideoTime)
586   Если (Status != 0)
588     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to End Writer Session for file writer at path: \"%ls\".", *Options.OutputFilename)
591   Записывает в Status значение ProResFileWriterFinish(FileWriter)
592   Если (Status != 0)
594     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to Finish Writer Session for file writer at path: \"%ls\".", *Options.OutputFilename)
597   Записывает в Status значение ProResFileWriterInvalidate(FileWriter)
598   Если (Status != 0)
600     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to Invalidate Writer for file writer at path: \"%ls\".", *Options.OutputFilename)
605 Вызывает ReleaseAndClearResources()
607 Записывает в bFinalized значение true
```

<a id="sym-431278"></a>

## FAppleProResEncoder::ReleaseAndClearResources

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 610 · function

```
void FAppleProResEncoder::ReleaseAndClearResources()
```

AST · строки 610–624

```
612 Вызывает PRReleaseAndClear(&VideoFormatDescription)
613 Вызывает PRReleaseAndClear(&AudioFormatDescription)
614 Вызывает PRReleaseAndClear(&TimecodeFormatDescription)
615 Вызывает PRReleaseAndClear(&FileWriter)
617 Если (Encoder)
619   Вызывает PRCloseEncoder(Encoder)
620   Записывает в Encoder значение nullptr
623 Записывает в bInitialized значение false
```

<a id="sym-431279"></a>

## FAppleProResEncoder::WriteFrame

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 626 · function

```
bool FAppleProResEncoder::WriteFrame(const FImagePixelData * InPixelData)
```

AST · строки 626–753

```
628 Вызывает check(InPixelData)
630 Если (!ensureMsgf(bInitialized && !bFinalized, TEXT("WriteFrame should not be called if not initialized or after finalize! Initialized: %d Finalized: %d"), bInitialized, bFinalized))
632   Возвращает false
636 Объявляет — const bool bResolutionMatches = (Options.Width == InPixelData->GetSize().X) && (Options.Height == InPixelData->GetSize().Y);
637 Если (!ensureMsgf(bResolutionMatches, TEXT("Frames cannot be provided in a different resolution than the encoder was initialized with.")))
639   Возвращает false
642 Объявляет — FDateTime StartTime = FDateTime::Now();
644 Объявляет — TArray<uint8> IntermediateFrameBuffer;
645 Вызывает IntermediateFrameBuffer.AddZeroed(Options.Width * Options.Height * 8)
647 Если (!ensureMsgf(AppleProRes::ConvertPixelDataToRGBA4444(InPixelData, Options.bWriteAlpha, IntermediateFrameBuffer), TEXT("Unsupported FImagePixelData format. Not writing frame!")))
649   Возвращает false
653 Объявляет — TArray<uint8> OutputFrameBuffer;
654 Вызывает OutputFrameBuffer.AddUninitialized(Options.Width * Options.Height * 4)
657 Объявляет — PRSampleTimingInfo SampleTimingInfo;
658 Записывает в SampleTimingInfo.duration.value значение Options.FrameRate.Denominator
659 Записывает в SampleTimingInfo.duration.timescale значение Options.FrameRate.Numerator
660 Записывает в SampleTimingInfo.duration.flags значение kPRTimeFlags_Valid
661 Записывает в SampleTimingInfo.duration.epoch значение 0
662 Записывает в SampleTimingInfo.timeStamp значение CurrentVideoTime
664 Обновляет CurrentVideoTime.value операцией += с Options.FrameRate.Denominator
667 Объявляет — PREncodingParams EncodingParams;
668 Записывает в EncodingParams.interlaceMode значение AppleProRes::GetInterlaceMode(Options.ScanMode)
669 Записывает в EncodingParams.preserveAlpha значение Options.bWriteAlpha
670 Записывает в EncodingParams.proResType значение AppleProRes::GetCodecType(Options.Codec)
673 Объявляет — PRSourceFrame SourceFrame;
674 Записывает в SourceFrame.baseAddr значение (void*)IntermediateFrameBuffer.GetData()
676 Записывает в SourceFrame.format значение kPRFormat_b64a
677 Записывает в SourceFrame.width значение Options.Width
678 Записывает в SourceFrame.height значение Options.Height
679 Записывает в SourceFrame.rowBytes значение Options.Width * 8
682 Объявляет — int ActualCompressedFrameSize = 0;
683 Объявляет — bool bAllOpaqueAlpha = false;
686 Объявляет — int ReturnValue = PREncodeFrame(Encoder, &EncodingParams, &SourceFrame, OutputFrameBuffer.GetData(), MaxCompressedFrameSize, &ActualCompressedFrameSize, &bAllOpaqueAlpha);
687 Если (ReturnValue != 0)
689   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to encode frame for Video Track for file writer at path: \"%ls\".", *Options.OutputFilename)
690   Возвращает false
693 Объявляет — size_t SampleSize = ActualCompressedFrameSize;
695 Ветка препроцессора — #if PLATFORM_MAC
697   Объявляет — PRStatus Status = ProResFileWriterAddEncoderSampleBufferToTrack( FileWriter, VideoTrackId, Encoder, SampleTimingInfo.timeStamp);
702   Ветка препроцессора — #else
704     Объявляет — PRStatus Status = ProResFileWriterAddSampleBufferToTrack( FileWriter, VideoTrackId, OutputFrameBuffer.GetData(), ActualCompressedFrameSize, /*Deallocator*/ nullptr, VideoFormatDescription, /*NumSamples*/ 1, /*NumTimingInfos*/ 1, &SampleTimingInfo, /*NumSampleSizes*/ 1, &SampleSize);
718 Если (Status != 0)
720   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to add sample to Video Track for file writer at path: \"%ls\".", *Options.OutputFilename)
721   Возвращает false
724 Объявляет — const FAppleProResEncoder::FTimecodePayload* TimecodePayload = InPixelData->GetPayload<FAppleProResEncoder::FTimecodePayload>();
725 Если (TimecodePayload)
727   Объявляет — uint32 Timecode;
728   Записывает в Timecode значение _byteswap_ulong(TimecodePayload->ReferenceFrameNumber)
730   Записывает в SampleSize значение sizeof(Timecode)
731   Записывает в Status значение ProResFileWriterAddSampleBufferToTrack( FileWriter, TimecodeTrackId, &Timecode, sizeof(Timecode), nullptr, TimecodeFormatDescription, 1, 1, &SampleTimingInfo, 1, &SampleSize)
744   Если (Status != 0)
746     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to add sample to Timecode Track for file writer at path: \"%ls\".", *Options.OutputFilename)
747     Возвращает false
751 Объявляет — FDateTime EndTime = FDateTime::Now();
752 Возвращает true
```

<a id="sym-431280"></a>

## FAppleProResEncoder::WriteAudioSample

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 755 · function

```
bool FAppleProResEncoder::WriteAudioSample(const TArrayView<int16> & InAudioSamples)
```

AST · строки 755–813

```
758 Если (!Options.bIncludeAudio)
760   Возвращает true
763 Если (!ensureMsgf(bInitialized && !bFinalized, TEXT("WriteAudioSample should not be called if not initialized or after finalize! Initialized: %d Finalized: %d"), bInitialized, bFinalized))
765   Возвращает false
768 Если (!ensureMsgf(Options.AudioChannelCount != 0, TEXT("AudioChannelCount can't be zero.")))
770   Возвращает false
773 Если (!ensureMsgf(AudioSamplesPerFrame != 0, TEXT("AudioSamplesPerFrame can't be zero.")))
775   Возвращает false
778 Объявляет — int32 SampleCountPerChannel = InAudioSamples.Num() / Options.AudioChannelCount;
779 Объявляет — int32 NumFramesOfData = SampleCountPerChannel / AudioSamplesPerFrame;
781 Объявляет — int16* SourceDataPtr = (int16*)InAudioSamples.GetData();
782 Цикл — for (int32 SampleIdx = 0; SampleIdx < NumFramesOfData; SampleIdx++)
785   Объявляет — const size_t BufferSize = AudioSamplesPerFrame * Options.AudioChannelCount * sizeof(int16);
786   Объявляет — int32 NumSamplesInBuffer = AudioSamplesPerFrame;
787   Объявляет — PRStatus Status = ProResFileWriterAddAudioSampleBufferToTrack( FileWriter, AudioTrackId, (void*)SourceDataPtr, BufferSize, /*Deallocator*/ nullptr, AudioFormatDescription, NumSamplesInBuffer, CurrentAudioTime );
799   Обновляет SourceDataPtr операцией += с AudioSamplesPerFrame * Options.AudioChannelCount
802   Обновляет CurrentAudioTime.value операцией += с AudioSamplesPerFrame
804   Если (Status != 0)
806     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to add sample to Audio Track for file writer at path: \"%ls\".", *Options.OutputFilename)
807     Возвращает false
812 Возвращает true
```

<a id="sym-431281"></a>

## FAppleProResEncoder::GetOptions

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoder/AppleProResEncoder.cpp, строка 815 · function

```
const FAppleProResEncoderOptions & FAppleProResEncoder::GetOptions() const
```

Границы Ctags · строки 815–818

```
817 Возвращает Options
```

<a id="sym-431282"></a>

## UAppleProResEncoderProtocol::UAppleProResEncoderProtocol

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 12 · function

```
UAppleProResEncoderProtocol::UAppleProResEncoderProtocol(const FObjectInitializer & InObjInit)
```

AST · строки 12–28

```
13 Инициализирует — : Super(InObjInit) , EncodingFormat(EAppleProResEncoderFormats::F_4444) , ColorDescription(EAppleProResEncoderColorDescription::CD_HDREC709) , ScanType(EAppleProResEncoderScanType::IM_PROGRESSIVE_SCAN) , NumberOfEncodingThreads(1) , bEmbedTimecodeTrack(false) , FileWriter(nullptr) , VideoTrackID(1) , TimecodeTrackID(2) , FormatDescription(nullptr) , TimecodeFormatDescription(nullptr) , Encoder(nullptr) , MaxCompressedFrameSize(1) , TargetCompressedFrameSize(1)
27 Пустое тело функции.
```

<a id="sym-431283"></a>

## UAppleProResEncoderProtocol::SetupImpl

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 30 · function

```
bool UAppleProResEncoderProtocol::SetupImpl()
```

AST · строки 30–35

```
32 Вызывает ParseCommandLine()
34 Возвращает Super::SetupImpl()
```

<a id="sym-431284"></a>

## UAppleProResEncoderProtocol::GetFramePayload

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 42 · function

```
FFramePayloadPtr UAppleProResEncoderProtocol::GetFramePayload(const FFrameMetrics & InFrameMetrics)
```

AST · строки 42–47

```
44 Объявляет — TSharedRef<FVideoFrameData, ESPMode::ThreadSafe> FrameData = MakeShareable(new FVideoFrameData);
45 Записывает в FrameData->Metrics значение InFrameMetrics
46 Возвращает FrameData
```

<a id="sym-431285"></a>

## UAppleProResEncoderProtocol::ParseCommandLine

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 49 · function

```
void UAppleProResEncoderProtocol::ParseCommandLine()
```

AST · строки 49–86

```
51 Объявляет — int32 DecodedValue;
52 Если (FParse::Value(FCommandLine::Get(), TEXT("-EncodingFormat="), DecodedValue))
54   Записывает в DecodedValue значение StaticEnum<EAppleProResEncoderFormats>()->GetIndexByValue(DecodedValue)
55   Если (DecodedValue != INDEX_NONE)
57     Записывает в EncodingFormat значение static_cast<EAppleProResEncoderFormats>(DecodedValue)
60 Если (FParse::Value(FCommandLine::Get(), TEXT("-ColorDescription="), DecodedValue))
62   Записывает в DecodedValue значение StaticEnum<EAppleProResEncoderColorDescription>()->GetIndexByValue(DecodedValue)
63   Если (DecodedValue != INDEX_NONE)
65     Записывает в ColorDescription значение static_cast<EAppleProResEncoderColorDescription>(DecodedValue)
68 Если (FParse::Value(FCommandLine::Get(), TEXT("-ScanType="), DecodedValue))
70   Записывает в DecodedValue значение StaticEnum<EAppleProResEncoderScanType>()->GetIndexByValue(DecodedValue)
71   Если (DecodedValue != INDEX_NONE)
73     Записывает в ScanType значение static_cast<EAppleProResEncoderScanType>(DecodedValue)
77 Объявляет — FString BoolValue;
78 Если (FParse::Value(FCommandLine::Get(), TEXT("-EmbedTimecodeTrack="), BoolValue))
80   Записывает в bEmbedTimecodeTrack значение BoolValue.ToBool()
82 Если (FParse::Value(FCommandLine::Get(), TEXT("-DropFrameTimecode="), BoolValue))
84   Записывает в bDropFrameTimecode значение BoolValue.ToBool()
```

<a id="sym-431286"></a>

## UAppleProResEncoderProtocol::CreateProResFile

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 88 · function

```
bool UAppleProResEncoderProtocol::CreateProResFile(const FString & InFilename)
```

AST с фрагментами · строки 88–231

```
90 Вызывает check(FileWriter == nullptr)
92 Если (CaptureHost == nullptr)
94   Возвращает false
98 Если (!UE::AppleProResMedia::LoadProResToolbox())
100   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to initialize ProRes Encoder.")
101   Возвращает false
104 Объявляет — const auto Filename = StringCast<ANSICHAR>(*FPaths::ConvertRelativePathToFull(InFilename));
106 Записывает в Encoder значение PROpenEncoder(NumberOfEncodingThreads, nullptr)
108 Объявляет — PRStatus status = 0;
109 Записывает в status значение ProResFileWriterCreate(Filename.Get(), &FileWriter)
111 Операция — ON_SCOPE_EXIT { // Clear any allocated resources if initialization failed. if (status != 0) { ReleaseAndClearResources(); } }
120 Если (status != 0)
122   Возвращает false
126 Записывает в FrameRate значение CaptureHost->GetCaptureFrameRate()
128 Объявляет — PRTimeScale TimeScale = FrameRate.Numerator;
129 Вызывает ProResFileWriterSetMovieTimescale(FileWriter, TimeScale)
131 Вызывает ProResFileWriterAddTrack(FileWriter, kPRMediaType_Video, &VideoTrackID)
132 Вызывает ProResFileWriterSetTrackMediaTimescale(FileWriter, VideoTrackID, TimeScale)
134 Если (bEmbedTimecodeTrack)
136   Вызывает ProResFileWriterAddTrack(FileWriter, kPRMediaType_Timecode, &TimecodeTrackID)
137   Вызывает ProResFileWriterSetTrackMediaTimescale(FileWriter, TimecodeTrackID, TimeScale)
140 Записывает в CurrentTime.value значение 0
141 Записывает в CurrentTime.timescale значение FrameRate.Numerator
142 Записывает в CurrentTime.flags значение kPRTimeFlags_Valid
143 Записывает в CurrentTime.epoch значение 0
145 Если (CaptureHost->GetSettings().bUseRelativeFrameNumbers == false)
147   Обновляет CurrentTime.value операцией += с CaptureHost->GetFrameNumberOffset() * FrameRate.Denominator
150 Вызывает ProResFileWriterBeginSession(FileWriter, CurrentTime)
152 Записывает в Dimensions.width значение CaptureHost->GetSettings().Resolution.ResX
153 Записывает в Dimensions.height значение CaptureHost->GetSettings().Resolution.ResY
158 Объявляет — int32 BufferSize = Dimensions.width * Dimensions.height;
159 Вызывает IntermediateFrameBuffer.AddZeroed(BufferSize * 8)
160 Вызывает OutputFrameBuffer.AddUninitialized(BufferSize * 4)
163 Вызывает PRGetCompressedFrameSize(GetSelectedCodecType(), true, Dimensions.width, Dimensions.height, &MaxCompressedFrameSize, &TargetCompressedFrameSize)
165 Объявляет — const int32 MaxChunkSize = 4 * 1024 * 1024;
166 Объявляет — const int32 MaxFrameCount = FMath::Max(MaxChunkSize / TargetCompressedFrameSize, 1);
168 Вызывает ProResFileWriterSetTrackPreferredChunkSize(FileWriter, VideoTrackID, MaxFrameCount * TargetCompressedFrameSize)
170 Объявляет — const ProResFormatDescriptionColorPrimaries ColorPrimaries = GetColorPrimaries();
171 Объявляет — const ProResFormatDescriptionTransferFunction TransferFunction = GetTransferFunction();
172 Объявляет — const ProResFormatDescriptionYCbCrMatrix Matrix = GetYCbCrMatrix();
174 Записывает в status значение ProResVideoFormatDescriptionCreate( GetSelectedVideoCodecType(), Dimensions, GetBitDepth(), GetFieldCount(), GetFieldDetail(), ColorPrimaries, TransferFunction, Matrix, GetPixelAspectRatioHorizontalSpacing(), GetPixelAspectRatioVerticalSpacing(), nullptr, false, 0.0f, &FormatDescription)
190 Если (status != 0)
192   Возвращает false
196 Объявляет — int32_t Primaries = GetFrameHeaderColorPrimaries();
197 Объявляет — int32_t Characteristic = GetFrameHeaderTransferCharacteristic();
198 Объявляет — int32_t MatrixCoefficients = GetFrameHeaderMatrixCoefficients();
199 Вызывает PRSetEncoderProperty(Encoder, kPRPropertyID_FrameHeaderColorPrimaries, sizeof(int32_t), &Primaries)
200 Вызывает PRSetEncoderProperty(Encoder, kPRPropertyID_FrameHeaderTransferCharacteristic, sizeof(int32_t), &Characteristic)
201 Вызывает PRSetEncoderProperty(Encoder, kPRPropertyID_FrameHeaderMatrixCoefficients, sizeof(int32_t), &MatrixCoefficients)
204 Если (bEmbedTimecodeTrack)
206   Объявляет — PRTime FrameDuration;
207   Записывает в FrameDuration.value значение FrameRate.Denominator
208   Записывает в FrameDuration.timescale значение FrameRate.Numerator
209   Записывает в FrameDuration.flags значение kPRTimeFlags_Valid
210   Записывает в FrameDuration.epoch значение 0
212   Объявляет — const FFrameRate TwentyNineNineSeven = FFrameRate(30000, 1001);
214   Объявляет — uint32_t FrameQuanta = FMath::CeilToInt((float)FrameRate.Numerator / (float)FrameRate.Denominator);
215   Записывает в status значение ProResTimecodeFormatDescriptionCreate( FrameDuration, FrameQuanta, (bDropFrameTimecode && (FrameRate == TwentyNineNineSeven)) ? kProResTimecodeFlag_DropFrame : 0, nullptr, 0, 0, &TimecodeFormatDescription)
224   Если (status != 0)
226     Возвращает false
230 Возвращает true
```

<a id="sym-431287"></a>

## UAppleProResEncoderProtocol::ProcessFrame

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 233 · function

```
void UAppleProResEncoderProtocol::ProcessFrame(FCapturedFrameData InFrame)
```

AST · строки 233–345

```
236 Если (FileWriter == nullptr)
238   Если (!CreateProResFile(GenerateFilenameImpl(FFrameMetrics(), TEXT(".mov"))))
240     Завершает вызов без значения
244 Объявляет — FIntPoint ImageSize = FIntPoint(Dimensions.width, Dimensions.height);
246 Объявляет — FVideoFrameData* Payload = InFrame.GetPayload<FVideoFrameData>();
247 Объявляет — int32 FrameNumber = Payload->Metrics.FrameNumber;
249 Если (CaptureHost->GetSettings().bUseRelativeFrameNumbers == false)
251   Обновляет FrameNumber операцией += с CaptureHost->GetFrameNumberOffset()
254 Записывает в CurrentTime.value значение FrameNumber * FrameRate.Denominator
256 Объявляет — PRSampleTimingInfo SampleTimingInfo;
257 Записывает в SampleTimingInfo.duration.value значение FrameRate.Denominator
258 Записывает в SampleTimingInfo.duration.timescale значение FrameRate.Numerator
259 Записывает в SampleTimingInfo.duration.flags значение kPRTimeFlags_Valid
260 Записывает в SampleTimingInfo.duration.epoch значение 0
261 Записывает в SampleTimingInfo.timeStamp значение CurrentTime
263 Объявляет — PREncodingParams EncodingParams;
264 Объявляет — PRSourceFrame SourceFrame;
266 Записывает в EncodingParams.interlaceMode значение GetInterlaceMode()
267 Записывает в EncodingParams.preserveAlpha значение true
268 Записывает в EncodingParams.proResType значение GetSelectedCodecType()
270 Объявляет — FDateTime StartTime = FDateTime::Now();
273 Объявляет — int32 Stride = GetStride();
275 Вызывает ConvertFColorToRGBA4444(InFrame.ColorBuffer)
277 Объявляет — FDateTime ConvertionTime = FDateTime::Now();
279 Записывает в SourceFrame.baseAddr значение (void*)IntermediateFrameBuffer.GetData()
281 Записывает в SourceFrame.format значение GetPixelFormat()
282 Записывает в SourceFrame.width значение ImageSize.X
283 Записывает в SourceFrame.height значение ImageSize.Y
284 Записывает в SourceFrame.rowBytes значение Stride
286 Объявляет — int ActualCompressedFrameSize = 0;
287 Объявляет — bool bAllOpaqueAlpha = false;
289 Объявляет — int ReturnValue = PREncodeFrame(Encoder, &EncodingParams, &SourceFrame, OutputFrameBuffer.GetData(), MaxCompressedFrameSize, &ActualCompressedFrameSize, &bAllOpaqueAlpha);
291 Если (ReturnValue == 0)
293   Объявляет — size_t sampleSize = ActualCompressedFrameSize;
295   Объявляет — PRStatus Status = ProResFileWriterAddSampleBufferToTrack( FileWriter, VideoTrackID, OutputFrameBuffer.GetData(), ActualCompressedFrameSize, nullptr, FormatDescription, 1, 1, &SampleTimingInfo, 1, &sampleSize);
308   Если (bEmbedTimecodeTrack)
310     Объявляет — uint32 Timecode;
311     Записывает в Timecode значение _byteswap_ulong(FrameNumber)
313     Записывает в sampleSize значение sizeof(Timecode)
314     Записывает в Status значение ProResFileWriterAddSampleBufferToTrack( FileWriter, TimecodeTrackID, &Timecode, sizeof(Timecode), nullptr, TimecodeFormatDescription, 1, 1, &SampleTimingInfo, 1, &sampleSize)
328   Объявляет — FDateTime EndTime = FDateTime::Now();
329   Объявляет — FTimespan ConversionDeltaTime = ConvertionTime - StartTime;
330   Объявляет — FTimespan CodecDeltaTime = EndTime - ConvertionTime;
331   Объявляет — FTimespan TotalDeltaTime = EndTime - StartTime;
333   Вызывает UE_LOGF(LogAppleProResMedia, Verbose, "Processing Frame:%dx%d Frame:%d Conversion:%fms Codec:%fms Total:%fms", InFrame.BufferSize.X, InFrame.BufferSize.Y, FrameNumber, ConversionDeltaTime.GetTotalMilliseconds(), CodecDeltaTime.GetTotalMilliseconds(), TotalDeltaTime.GetTotalMilliseconds())
341 Иначе
343   Вызывает UE_LOGF(LogAppleProResMedia, Error, "Unable to encode Frame:%lld", CurrentTime.value)
```

<a id="sym-431288"></a>

## UAppleProResEncoderProtocol::FinalizeImpl

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 347 · function

```
void UAppleProResEncoderProtocol::FinalizeImpl()
```

AST · строки 347–363

```
349 Вызывает Super::FinalizeImpl()
350 Если (FileWriter)
352   Объявляет — PRStatus status = ProResFileWriterMarkEndOfDataForTrack(FileWriter, VideoTrackID);
353   Если (bEmbedTimecodeTrack)
355     Записывает в status значение ProResFileWriterMarkEndOfDataForTrack(FileWriter, TimecodeTrackID)
357   Обновляет CurrentTime.value операцией += с FrameRate.Denominator
358   Записывает в status значение ProResFileWriterEndSession(FileWriter, CurrentTime)
359   Записывает в status значение ProResFileWriterFinish(FileWriter)
362 Вызывает ReleaseAndClearResources()
```

<a id="sym-431289"></a>

## UAppleProResEncoderProtocol::CanWriteToFileImpl

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 365 · function

```
bool UAppleProResEncoderProtocol::CanWriteToFileImpl(const TCHAR * InFilename,bool bInOverwriteExisting) const
```

AST · строки 365–376

```
367 Если (!bInOverwriteExisting)
369   Возвращает IFileManager::Get().FileSize(InFilename) == -1
373 Вызывает IFileManager::Get().Delete(InFilename)
375 Возвращает true
```

<a id="sym-431290"></a>

## UAppleProResEncoderProtocol::GetSelectedCodecType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 378 · function

```
PRCodecType UAppleProResEncoderProtocol::GetSelectedCodecType() const
```

AST · строки 378–397

```
380 Выбор ветви — switch (EncodingFormat)
382   Ветка EAppleProResEncoderFormats::F_422HQ
383     Возвращает kPRType422HQ
384   Ветка EAppleProResEncoderFormats::F_422
385     Возвращает kPRType422
386   Ветка EAppleProResEncoderFormats::F_422LT
387     Возвращает kPRType422LT
388   Ветка EAppleProResEncoderFormats::F_422Proxy
389     Возвращает kPRType422Proxy
390   Ветка EAppleProResEncoderFormats::F_4444
391     Возвращает kPRType4444
392   Ветка EAppleProResEncoderFormats::F_4444XQ
393     Возвращает kPRType4444XQ
395 Вызывает ensureMsgf(false, TEXT("Invalid encoding format."))
396 Возвращает kPRType422HQ
```

<a id="sym-431291"></a>

## UAppleProResEncoderProtocol::GetSelectedVideoCodecType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 399 · function

```
PRVideoCodecType UAppleProResEncoderProtocol::GetSelectedVideoCodecType() const
```

AST · строки 399–418

```
401 Выбор ветви — switch (EncodingFormat)
403   Ветка EAppleProResEncoderFormats::F_422HQ
404     Возвращает kPRVideoCodecType_AppleProRes422HQ
405   Ветка EAppleProResEncoderFormats::F_422
406     Возвращает kPRVideoCodecType_AppleProRes422
407   Ветка EAppleProResEncoderFormats::F_422LT
408     Возвращает kPRVideoCodecType_AppleProRes422LT
409   Ветка EAppleProResEncoderFormats::F_422Proxy
410     Возвращает kPRVideoCodecType_AppleProRes422Proxy
411   Ветка EAppleProResEncoderFormats::F_4444
412     Возвращает kPRVideoCodecType_AppleProRes4444
413   Ветка EAppleProResEncoderFormats::F_4444XQ
414     Возвращает kPRVideoCodecType_AppleProRes4444XQ
416 Вызывает ensureMsgf(false, TEXT("Invalid encoding format."))
417 Возвращает kPRVideoCodecType_AppleProRes4444XQ
```

<a id="sym-431292"></a>

## UAppleProResEncoderProtocol::GetColorPrimaries

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 420 · function

```
ProResFormatDescriptionColorPrimaries UAppleProResEncoderProtocol::GetColorPrimaries() const
```

AST · строки 420–433

```
422 Выбор ветви — switch (ColorDescription)
424   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_525_60HZ
425     Возвращает kProResFormatDescriptionColorPrimaries_SMPTE_C
426   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_625_50HZ
427     Возвращает kProResFormatDescriptionColorPrimaries_EBU_3213
428   Ветка EAppleProResEncoderColorDescription::CD_HDREC709
429     Возвращает kProResFormatDescriptionColorPrimaries_ITU_R_709_2
431 Вызывает ensureMsgf(false, TEXT("Invalid color description."))
432 Возвращает kProResFormatDescriptionColorPrimaries_SMPTE_C
```

<a id="sym-431293"></a>

## UAppleProResEncoderProtocol::GetFrameHeaderColorPrimaries

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 435 · function

```
int32_t UAppleProResEncoderProtocol::GetFrameHeaderColorPrimaries() const
```

AST · строки 435–448

```
437 Выбор ветви — switch (ColorDescription)
439   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_525_60HZ
440     Возвращает kPRColorPrimaries_SMPTE_C
441   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_625_50HZ
442     Возвращает kPRColorPrimaries_EBU_3213
443   Ветка EAppleProResEncoderColorDescription::CD_HDREC709
444     Возвращает kPRColorPrimaries_ITU_R_709
446 Вызывает ensureMsgf(false, TEXT("Invalid color description."))
447 Возвращает kPRColorPrimaries_Unspecified
```

<a id="sym-431294"></a>

## UAppleProResEncoderProtocol::GetTransferFunction

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 450 · function

```
ProResFormatDescriptionTransferFunction UAppleProResEncoderProtocol::GetTransferFunction() const
```

AST · строки 450–461

```
452 Выбор ветви — switch (ColorDescription)
454   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_525_60HZ
455   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_625_50HZ
456   Ветка EAppleProResEncoderColorDescription::CD_HDREC709
457     Возвращает kProResFormatDescriptionTransferFunction_ITU_R_709_2
459 Вызывает ensureMsgf(false, TEXT("Invalid color description."))
460 Возвращает kProResFormatDescriptionTransferFunction_ITU_R_709_2
```

<a id="sym-431295"></a>

## UAppleProResEncoderProtocol::GetFrameHeaderTransferCharacteristic

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 463 · function

```
int32_t UAppleProResEncoderProtocol::GetFrameHeaderTransferCharacteristic() const
```

AST · строки 463–474

```
465 Выбор ветви — switch (ColorDescription)
467   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_525_60HZ
468   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_625_50HZ
469   Ветка EAppleProResEncoderColorDescription::CD_HDREC709
470     Возвращает kPRTransferCharacteristic_ITU_R_709
472 Вызывает ensureMsgf(false, TEXT("Invalid color description."))
473 Возвращает kPRTransferCharacteristic_Unspecified
```

<a id="sym-431296"></a>

## UAppleProResEncoderProtocol::GetYCbCrMatrix

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 476 · function

```
ProResFormatDescriptionYCbCrMatrix UAppleProResEncoderProtocol::GetYCbCrMatrix() const
```

AST · строки 476–488

```
478 Выбор ветви — switch (ColorDescription)
480   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_525_60HZ
481   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_625_50HZ
482     Возвращает kProResFormatDescriptionYCbCrMatrix_ITU_R_601_4
483   Ветка EAppleProResEncoderColorDescription::CD_HDREC709
484     Возвращает kProResFormatDescriptionYCbCrMatrix_ITU_R_709_2
486 Вызывает ensureMsgf(false, TEXT("Invalid color description."))
487 Возвращает kProResFormatDescriptionYCbCrMatrix_ITU_R_709_2
```

<a id="sym-431297"></a>

## UAppleProResEncoderProtocol::GetFrameHeaderMatrixCoefficients

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 490 · function

```
int32_t UAppleProResEncoderProtocol::GetFrameHeaderMatrixCoefficients() const
```

AST · строки 490–502

```
492 Выбор ветви — switch (ColorDescription)
494   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_525_60HZ
495   Ветка EAppleProResEncoderColorDescription::CD_SDREC601_625_50HZ
496     Возвращает kPRMatrixCoefficients_ITU_R_601
497   Ветка EAppleProResEncoderColorDescription::CD_HDREC709
498     Возвращает kPRMatrixCoefficients_ITU_R_709
500 Вызывает ensureMsgf(false, TEXT("Invalid color description."))
501 Возвращает kPRMatrixCoefficients_Unspecified
```

<a id="sym-431298"></a>

## UAppleProResEncoderProtocol::GetInterlaceMode

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 504 · function

```
PRInterlaceMode UAppleProResEncoderProtocol::GetInterlaceMode() const
```

AST · строки 504–517

```
506 Выбор ветви — switch (ScanType)
508   Ветка EAppleProResEncoderScanType::IM_PROGRESSIVE_SCAN
509     Возвращает kPRProgressiveScan
510   Ветка EAppleProResEncoderScanType::IM_INTERLACED_TOP_FIELD_FIRST
511     Возвращает kPRInterlacedTopFieldFirst
512   Ветка EAppleProResEncoderScanType::IM_INTERLATED_BOTTOM_FIRST_FIRST
513     Возвращает kPRInterlacedBottomFieldFirst
515 Вызывает ensureMsgf(false, TEXT("Invalid scan type."))
516 Возвращает kPRProgressiveScan
```

<a id="sym-431299"></a>

## UAppleProResEncoderProtocol::GetPixelFormat

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 519 · function

```
PRPixelFormat UAppleProResEncoderProtocol::GetPixelFormat() const
```

AST · строки 519–522

```
521 Возвращает kPRFormat_b64a
```

<a id="sym-431300"></a>

## UAppleProResEncoderProtocol::GetPixelAspectRatioHorizontalSpacing

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 524 · function

```
uint32 UAppleProResEncoderProtocol::GetPixelAspectRatioHorizontalSpacing() const
```

AST · строки 524–527

```
526 Возвращает 1
```

<a id="sym-431301"></a>

## UAppleProResEncoderProtocol::GetPixelAspectRatioVerticalSpacing

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 529 · function

```
uint32 UAppleProResEncoderProtocol::GetPixelAspectRatioVerticalSpacing() const
```

AST · строки 529–532

```
531 Возвращает 1
```

<a id="sym-431302"></a>

## UAppleProResEncoderProtocol::GetBitDepth

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 534 · function

```
uint32_t UAppleProResEncoderProtocol::GetBitDepth() const
```

AST · строки 534–543

```
536 Выбор ветви — switch (EncodingFormat)
538   Ветка EAppleProResEncoderFormats::F_4444
539     Возвращает HasAlpha() ? 32 : 24
540   Ветка default
541     Возвращает 24
```

<a id="sym-431303"></a>

## UAppleProResEncoderProtocol::GetFieldCount

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 545 · function

```
uint32_t UAppleProResEncoderProtocol::GetFieldCount() const
```

AST · строки 545–557

```
547 Выбор ветви — switch (ScanType)
549   Ветка EAppleProResEncoderScanType::IM_PROGRESSIVE_SCAN
550     Возвращает 1
551   Ветка EAppleProResEncoderScanType::IM_INTERLACED_TOP_FIELD_FIRST
552   Ветка EAppleProResEncoderScanType::IM_INTERLATED_BOTTOM_FIRST_FIRST
553     Возвращает 2
555 Вызывает ensureMsgf(false, TEXT("Invalid scan type."))
556 Возвращает 1
```

<a id="sym-431304"></a>

## UAppleProResEncoderProtocol::GetStride

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 559 · function

```
uint32 UAppleProResEncoderProtocol::GetStride() const
```

AST · строки 559–562

```
561 Возвращает Dimensions.width * 8
```

<a id="sym-431305"></a>

## UAppleProResEncoderProtocol::GetFieldDetail

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 564 · function

```
ProResFormatDescriptionFieldDetail UAppleProResEncoderProtocol::GetFieldDetail() const
```

AST · строки 564–577

```
566 Выбор ветви — switch (ScanType)
568   Ветка EAppleProResEncoderScanType::IM_PROGRESSIVE_SCAN
569     Возвращает kProResFormatDescriptionFieldDetail_Unknown
570   Ветка EAppleProResEncoderScanType::IM_INTERLACED_TOP_FIELD_FIRST
571     Возвращает kProResFormatDescriptionFieldDetail_SpatialFirstLineEarly
572   Ветка EAppleProResEncoderScanType::IM_INTERLATED_BOTTOM_FIRST_FIRST
573     Возвращает kProResFormatDescriptionFieldDetail_SpatialFirstLineLate
575 Вызывает ensureMsgf(false, TEXT("Invalid scan type."))
576 Возвращает kProResFormatDescriptionFieldDetail_Unknown
```

<a id="sym-431306"></a>

## UAppleProResEncoderProtocol::HasAlpha

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 579 · function

```
bool UAppleProResEncoderProtocol::HasAlpha() const
```

AST · строки 579–583

```
581 Объявляет — static const auto CVarPropagateAlpha = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.PropagateAlpha"));
582 Возвращает CVarPropagateAlpha->GetBool()
```

<a id="sym-431307"></a>

## UAppleProResEncoderProtocol::ConvertFColorToRGBA4444

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 585 · function

```
void UAppleProResEncoderProtocol::ConvertFColorToRGBA4444(const TArray<FColor> & InColorbuffer)
```

AST · строки 585–602

```
587 Объявляет — int32 Size = InColorbuffer.Num();
588 Объявляет — uint8* SourceBuffer = (uint8*)InColorbuffer.GetData();
589 Объявляет — uint8* DestinationBuffer = (uint8*)IntermediateFrameBuffer.GetData();
591 Объявляет — const uint8 AlphaMultiplier = HasAlpha() ? 1 : 0;
593 Цикл — for (int32 i = 0; i < Size; i++)
595   Записывает в DestinationBuffer[0] значение 255 - SourceBuffer[3] * AlphaMultiplier
596   Записывает в DestinationBuffer[2] значение SourceBuffer[2]
597   Записывает в DestinationBuffer[4] значение SourceBuffer[1]
598   Записывает в DestinationBuffer[6] значение SourceBuffer[0]
599   Обновляет DestinationBuffer операцией += с 8
600   Обновляет SourceBuffer операцией += с 4
```

<a id="sym-431308"></a>

## UAppleProResEncoderProtocol::ReleaseAndClearResources

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.cpp, строка 604 · function

```
void UAppleProResEncoderProtocol::ReleaseAndClearResources()
```

AST · строки 604–615

```
606 Вызывает PRReleaseAndClear(&FormatDescription)
607 Вызывает PRReleaseAndClear(&TimecodeFormatDescription)
608 Вызывает PRReleaseAndClear(&FileWriter)
610 Если (Encoder)
612   Вызывает PRCloseEncoder(Encoder)
613   Записывает в Encoder значение nullptr
```

<a id="sym-431309"></a>

## UAppleProResEncoderProtocol::UAppleProResEncoderProtocol

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 56 · prototype

```
UE_API UAppleProResEncoderProtocol::UAppleProResEncoderProtocol(const FObjectInitializer & InObjInit)
```

[Разбор связанной реализации](symbols-0432.md#sym-431282)

<a id="sym-431310"></a>

## UAppleProResEncoderProtocol::SetupImpl

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 59 · prototype

```
UE_API bool UAppleProResEncoderProtocol::SetupImpl()
```

[Разбор связанной реализации](symbols-0432.md#sym-431283)

<a id="sym-431311"></a>

## UAppleProResEncoderProtocol::FinalizeImpl

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 60 · prototype

```
UE_API void UAppleProResEncoderProtocol::FinalizeImpl()
```

[Разбор связанной реализации](symbols-0432.md#sym-431288)

<a id="sym-431312"></a>

## UAppleProResEncoderProtocol::GetFramePayload

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 61 · prototype

```
UE_API FFramePayloadPtr UAppleProResEncoderProtocol::GetFramePayload(const FFrameMetrics & InFrameMetrics)
```

[Разбор связанной реализации](symbols-0432.md#sym-431284)

<a id="sym-431313"></a>

## UAppleProResEncoderProtocol::ProcessFrame

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 62 · prototype

```
UE_API void UAppleProResEncoderProtocol::ProcessFrame(FCapturedFrameData InFrame)
```

[Разбор связанной реализации](symbols-0432.md#sym-431287)

<a id="sym-431314"></a>

## UAppleProResEncoderProtocol::CanWriteToFileImpl

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 63 · prototype

```
UE_API bool UAppleProResEncoderProtocol::CanWriteToFileImpl(const TCHAR * InFilename,bool bInOverwriteExisting) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431289)

<a id="sym-431315"></a>

## UAppleProResEncoderProtocol::ParseCommandLine

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 88 · prototype

```
UE_API void UAppleProResEncoderProtocol::ParseCommandLine()
```

[Разбор связанной реализации](symbols-0432.md#sym-431285)

<a id="sym-431316"></a>

## UAppleProResEncoderProtocol::CreateProResFile

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 89 · prototype

```
UE_API bool UAppleProResEncoderProtocol::CreateProResFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0432.md#sym-431286)

<a id="sym-431317"></a>

## UAppleProResEncoderProtocol::ConvertFColorToRGBA4444

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 90 · prototype

```
UE_API void UAppleProResEncoderProtocol::ConvertFColorToRGBA4444(const TArray<FColor> & InColorbuffer)
```

[Разбор связанной реализации](symbols-0432.md#sym-431307)

<a id="sym-431318"></a>

## UAppleProResEncoderProtocol::GetSelectedCodecType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 92 · prototype

```
UE_API PRCodecType UAppleProResEncoderProtocol::GetSelectedCodecType() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431290)

<a id="sym-431319"></a>

## UAppleProResEncoderProtocol::GetSelectedVideoCodecType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 93 · prototype

```
UE_API PRVideoCodecType UAppleProResEncoderProtocol::GetSelectedVideoCodecType() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431291)

<a id="sym-431320"></a>

## UAppleProResEncoderProtocol::GetColorPrimaries

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 94 · prototype

```
UE_API ProResFormatDescriptionColorPrimaries UAppleProResEncoderProtocol::GetColorPrimaries() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431292)

<a id="sym-431321"></a>

## UAppleProResEncoderProtocol::GetTransferFunction

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 95 · prototype

```
UE_API ProResFormatDescriptionTransferFunction UAppleProResEncoderProtocol::GetTransferFunction() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431294)

<a id="sym-431322"></a>

## UAppleProResEncoderProtocol::GetYCbCrMatrix

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 96 · prototype

```
UE_API ProResFormatDescriptionYCbCrMatrix UAppleProResEncoderProtocol::GetYCbCrMatrix() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431296)

<a id="sym-431323"></a>

## UAppleProResEncoderProtocol::GetFrameHeaderColorPrimaries

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 97 · prototype

```
UE_API int32_t UAppleProResEncoderProtocol::GetFrameHeaderColorPrimaries() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431293)

<a id="sym-431324"></a>

## UAppleProResEncoderProtocol::GetFrameHeaderTransferCharacteristic

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 98 · prototype

```
UE_API int32_t UAppleProResEncoderProtocol::GetFrameHeaderTransferCharacteristic() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431295)

<a id="sym-431325"></a>

## UAppleProResEncoderProtocol::GetFrameHeaderMatrixCoefficients

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 99 · prototype

```
UE_API int32_t UAppleProResEncoderProtocol::GetFrameHeaderMatrixCoefficients() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431297)

<a id="sym-431326"></a>

## UAppleProResEncoderProtocol::GetInterlaceMode

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 100 · prototype

```
UE_API PRInterlaceMode UAppleProResEncoderProtocol::GetInterlaceMode() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431298)

<a id="sym-431327"></a>

## UAppleProResEncoderProtocol::GetPixelFormat

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 101 · prototype

```
UE_API PRPixelFormat UAppleProResEncoderProtocol::GetPixelFormat() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431299)

<a id="sym-431328"></a>

## UAppleProResEncoderProtocol::GetPixelAspectRatioHorizontalSpacing

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 102 · prototype

```
UE_API uint32 UAppleProResEncoderProtocol::GetPixelAspectRatioHorizontalSpacing() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431300)

<a id="sym-431329"></a>

## UAppleProResEncoderProtocol::GetPixelAspectRatioVerticalSpacing

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 103 · prototype

```
UE_API uint32 UAppleProResEncoderProtocol::GetPixelAspectRatioVerticalSpacing() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431301)

<a id="sym-431330"></a>

## UAppleProResEncoderProtocol::GetStride

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 104 · prototype

```
UE_API uint32 UAppleProResEncoderProtocol::GetStride() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431304)

<a id="sym-431331"></a>

## UAppleProResEncoderProtocol::GetBitDepth

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 105 · prototype

```
UE_API uint32_t UAppleProResEncoderProtocol::GetBitDepth() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431302)

<a id="sym-431332"></a>

## UAppleProResEncoderProtocol::GetFieldCount

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 106 · prototype

```
UE_API uint32_t UAppleProResEncoderProtocol::GetFieldCount() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431303)

<a id="sym-431333"></a>

## UAppleProResEncoderProtocol::GetFieldDetail

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 107 · prototype

```
UE_API ProResFormatDescriptionFieldDetail UAppleProResEncoderProtocol::GetFieldDetail() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431305)

<a id="sym-431334"></a>

## UAppleProResEncoderProtocol::HasAlpha

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 108 · prototype

```
UE_API bool UAppleProResEncoderProtocol::HasAlpha() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431306)

<a id="sym-431335"></a>

## UAppleProResEncoderProtocol::ReleaseAndClearResources

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResEncoderProtocol.h, строка 109 · prototype

```
UE_API void UAppleProResEncoderProtocol::ReleaseAndClearResources()
```

[Разбор связанной реализации](symbols-0432.md#sym-431308)

<a id="sym-431336"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaModule.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogAppleProResMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-431337"></a>

## FAppleProResMediaModule::LoadProResToolbox

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaModule.cpp, строка 37 · function

```
bool FAppleProResMediaModule::LoadProResToolbox()
```

AST · строки 37–76

```
39 Ветка препроцессора — #if PLATFORM_WINDOWS
40   Если (ProResToolboxLibHandle)
42     Возвращает true
45   Объявляет — const FString ProResDllName = TEXT("ProResToolbox.dll");
49   Объявляет — TSharedPtr<IPlugin> ThisPlugin = IPluginManager::Get().FindPlugin(TEXT("AppleProResMedia"));
50   Если (!ThisPlugin)
52     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to find the plugin folder for \"%ls\". Plug-in will not be fully functional.", *ProResDllName)
53     Возвращает false
56   Объявляет — const FString ProResDllPath = FPaths::Combine(ThisPlugin->GetBaseDir(), TEXT("Binaries"), TEXT("ThirdParty"), TEXT("Win64"));
57   Объявляет — const FString ProResDllFullPath = FPaths::Combine(ProResDllPath, ProResDllName);
59   Если (!FPaths::FileExists(ProResDllFullPath))
61     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to find required library \"%ls\". Plug-in will not be fully functional.", *ProResDllFullPath)
62     Возвращает false
65   Вызывает FPlatformProcess::PushDllDirectory(*ProResDllPath)
66   Записывает в ProResToolboxLibHandle значение FPlatformProcess::GetDllHandle(*ProResDllFullPath)
67   Вызывает FPlatformProcess::PopDllDirectory(*ProResDllPath)
69   Если (ProResToolboxLibHandle == nullptr)
71     Вызывает UE_LOGF(LogAppleProResMedia, Error, "Failed to load required library \"%ls\". Plug-in will not be fully functional.", *ProResDllFullPath)
72     Возвращает false
75 Возвращает true
```

<a id="sym-431338"></a>

## FAppleProResMediaModule::StartupModule

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaModule.cpp, строка 78 · function

```
void FAppleProResMediaModule::StartupModule()
```

AST · строки 78–106

```
80 Ветка препроцессора — #if PLATFORM_WINDOWS
81   Если (IWmfMediaModule* Module = IWmfMediaModule::Get())
83     Если (Module->IsInitialized())
85       Вызывает Module->GetCodecManager()->AddCodec(MakeUnique<WmfMediaCodecGenerator<WmfMediaAppleProResDecoder>>(true))
90 Ветка препроцессора — #if WITH_EDITOR
92   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
94   Если (SettingsModule != nullptr)
96     Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "AppleProResMedia", LOCTEXT("AppleProResMediaSettingsName", "Apple ProRes Media"), LOCTEXT("AppleProResMediaSettingsDescription", "Configure the Apple ProRes Media plug-in."), GetMutableDefault<UAppleProResMediaSettings>() )
105 Вызывает FName::AddNameToDisplayStringExemption(TEXT("ProRes"))
```

<a id="sym-431339"></a>

## FAppleProResMediaModule::ShutdownModule

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaModule.cpp, строка 108 · function

```
void FAppleProResMediaModule::ShutdownModule()
```

AST · строки 108–125

```
110 Ветка препроцессора — #if WITH_EDITOR
112   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
114   Если (SettingsModule != nullptr)
116     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "AppleProResMedia")
120 Если (ProResToolboxLibHandle != nullptr)
122   Вызывает FPlatformProcess::FreeDllHandle(ProResToolboxLibHandle)
123   Записывает в ProResToolboxLibHandle значение nullptr
```

<a id="sym-431340"></a>

## FAppleProResMediaModule::SupportsDynamicReloading

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaModule.cpp, строка 128 · function

```
bool FAppleProResMediaModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–131

```
130 Возвращает false
```

<a id="sym-431341"></a>

## UE::AppleProResMedia::LoadProResToolbox

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaModule.cpp, строка 140 · function

```
bool UE::AppleProResMedia::LoadProResToolbox()
```

Границы Ctags · строки 140–151

```
142 Ветка препроцессора — #if PLATFORM_WINDOWS
143   Если (FAppleProResMediaModule* AppleProResMediaModule = FModuleManager::GetModulePtr<FAppleProResMediaModule>("AppleProResMedia"))
145     Возвращает AppleProResMediaModule->LoadProResToolbox()
147   Возвращает false
148   Ветка препроцессора — #else
149     Возвращает true
```

<a id="sym-431342"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAppleProResMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-431343"></a>

## UE::AppleProResMedia::LoadProResToolbox

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaModule.h, строка 20 · prototype

```
bool UE::AppleProResMedia::LoadProResToolbox()
```

[Разбор связанной реализации](symbols-0432.md#sym-431341)

Комментарий исходника

```
ProResToolbox is delay loaded but needs to be manually loaded because of search path limitations.
@return true if the library was loaded, false otherwise.
```

<a id="sym-431344"></a>

## UAppleProResMediaSettings::UAppleProResMediaSettings

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaSettings.cpp, строка 5 · function

```
UAppleProResMediaSettings::UAppleProResMediaSettings()
```

AST · строки 5–8

```
6 Инициализирует — : NumberOfCPUDecodingThreads(0)
7 Пустое тело функции.
```

<a id="sym-431345"></a>

## UAppleProResMediaSettings::UAppleProResMediaSettings

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/AppleProResMediaSettings.h, строка 23 · prototype

```
UAppleProResMediaSettings::UAppleProResMediaSettings()
```

[Разбор связанной реализации](symbols-0432.md#sym-431344)

Комментарий исходника

```
Default constructor.
```

<a id="sym-431346"></a>

## PREncoder::PREncoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 26 · function

```
PREncoder::PREncoder()
```

AST · строки 26–32

```
28 Записывает в sessionProperties значение CFDictionaryCreateMutable(kCFAllocatorDefault, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks)
```

<a id="sym-431347"></a>

## PREncoder::~PREncoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 34 · function

```
PREncoder::~PREncoder()
```

AST · строки 34–38

```
36 Вызывает CFRelease(sessionProperties)
37 Записывает в sessionProperties значение NULL
```

<a id="sym-431348"></a>

## PREncoder::pixelBufferReleaseCallback

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 40 · function

```
void PREncoder::pixelBufferReleaseCallback(void * releaseRefCon,const void * baseAddress)
```

AST с фрагментами · строки 40–43

```
42 Операция — delete [] (uint8*)baseAddress
```

<a id="sym-431349"></a>

## OpaqueProResFileWriter::OpaqueProResFileWriter

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 50 · function

```
OpaqueProResFileWriter::OpaqueProResFileWriter(const char * destUTF8Path)
```

AST с фрагментами · строки 50–58

```
52 Объявляет — auto pool = [[NSAutoreleasePool alloc] init]; innerRef = [[AVAssetWriter alloc] initWithURL:[NSURL fileURLWithPath:[NSString stringWithUTF8String:destUTF8Path] isDirectory:NO] fileType:AVFileTypeQuickTimeMovie error:nil]; [pool release];
```

<a id="sym-431350"></a>

## OpaqueProResFileWriter::~OpaqueProResFileWriter

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 60 · function

```
OpaqueProResFileWriter::~OpaqueProResFileWriter()
```

AST с фрагментами · строки 60–64

```
62 Фрагмент с неоднозначным синтаксисом — [innerRef release]
62 Операция — ;
63 Записывает в innerRef значение nil
```

<a id="sym-431351"></a>

## opaqueFormatDescription::opaqueFormatDescription

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 71 · function

```
opaqueFormatDescription::opaqueFormatDescription(CMFormatDescriptionRef ref)
```

AST · строки 71–73

```
71 Инициализирует — : innerRef(ref)
72 Пустое тело функции.
```

<a id="sym-431352"></a>

## opaqueFormatDescription::~opaqueFormatDescription

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 75 · function

```
opaqueFormatDescription::~opaqueFormatDescription()
```

AST · строки 75–82

```
77 Если (innerRef)
79   Вызывает CFRelease(innerRef)
80   Записывает в innerRef значение NULL
```

<a id="sym-431353"></a>

## GetAVMediaTypeFromPRMediaType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 85 · function

```
AVMediaType GetAVMediaTypeFromPRMediaType(PRMediaType mediaType)
```

AST с фрагментами · строки 85–97

```
87 Выбор ветви — switch (mediaType)
88   Ветка kPRMediaType_Video
89     Возвращает AVMediaTypeVideo
90   Ветка kPRMediaType_Audio
91     Возвращает AVMediaTypeAudio
92   Ветка kPRMediaType_Timecode
93     Возвращает AVMediaTypeTimecode
94   Ветка default
95     Возвращает @"InvalidMediaType"
```

<a id="sym-431354"></a>

## CMTimeFromPRTime

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 99 · function

```
CMTime CMTimeFromPRTime(PRTime time)
```

Возвращает результат CMTimeMakeWithEpoch с аргументами time.value, time.timescale, time.epoch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает CMTimeMakeWithEpoch(time.value, time.timescale, time.epoch)
```

<a id="sym-431355"></a>

## CMSampleTimingInfoFromPRSampleTimingInfo

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 104 · function

```
CMSampleTimingInfo CMSampleTimingInfoFromPRSampleTimingInfo(PRSampleTimingInfo info)
```

AST · строки 104–111

```
106 Возвращает CMSampleTimingInfo{ CMTimeFromPRTime(info.duration), CMTimeFromPRTime(info.timeStamp), kCMTimeInvalid }
```

<a id="sym-431356"></a>

## PRGetCompressedFrameSize

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 116 · function

```
void PRGetCompressedFrameSize(PRCodecType proResType,bool preserveAlpha,int frameWidth,int frameHeight,int * maxCompressedFrameSize,int * targetCompressedFrameSize)
```

AST · строки 116–166

```
124 Объявляет — auto encoderSpecification = CFDictionaryCreateMutable(kCFAllocatorDefault, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
128 Вызывает CFDictionaryAddValue(encoderSpecification, kVTVideoEncoderSpecification_EnableHardwareAcceleratedVideoEncoder, kCFBooleanTrue)
131 Объявляет — VTCompressionSessionRef session;
132 Объявляет — auto status = VTCompressionSessionCreate(kCFAllocatorDefault, /* allocator */ frameWidth, /* width */ frameHeight, /* height */ proResType, /* codecType */ // gonna trust PRCodecType and CMVideoCodecType are using the same 4 char code encoderSpecification, /* encoderSpecification */ NULL, /* sourceImageBufferAttributes */ NULL, /* compressedDataAllocator */ NULL, /* outputCallback */ NULL, /* outputCallbackRefCon */ &session);
142 Вызывает VTSessionSetProperty(session, kVTCompressionPropertyKey_PreserveAlphaChannel, preserveAlpha ? kCFBooleanTrue : kCFBooleanFalse)
145 Записывает в *maxCompressedFrameSize значение frameWidth * frameHeight * 4
146 Записывает в *targetCompressedFrameSize значение frameWidth * frameHeight * 4
147 Если (status == noErr && session)
150   Объявляет — CFNumberRef bytesPerFrame;
151   Записывает в status значение VTSessionCopyProperty(session, kVTCompressionPropertyKey_EstimatedAverageBytesPerFrame, kCFAllocatorDefault, &bytesPerFrame)
152   Если (status == noErr)
154     Вызывает CFNumberGetValue(bytesPerFrame, kCFNumberIntType, targetCompressedFrameSize)
155     Вызывает CFRelease(bytesPerFrame)
157   Иначе
159     Записывает в *targetCompressedFrameSize значение frameWidth * frameHeight * 4
162   Вызывает VTCompressionSessionInvalidate(session)
163   Вызывает CFRelease(session)
165 Вызывает CFRelease(encoderSpecification)
```

<a id="sym-431357"></a>

## PROpenEncoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 169 · function

```
PREncoderRef PROpenEncoder(int numThreads,void (* threadStartupCallback)())
```

AST · строки 169–173

```
172 Возвращает new PREncoder()
```

<a id="sym-431358"></a>

## PREncodeFrame

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 175 · function

```
int PREncodeFrame(PREncoderRef encoder,const PREncodingParams * encodingParams,const PRSourceFrame * sourceFrame,void * destinationPtr,int destinationSize,int * compressedFrameSize,bool * allOpaqueAlpha)
```

AST с фрагментами · строки 175–333

```
183 Объявляет — int status = 0;
184 Если (!encoder->session)
186   Объявляет — auto encoderSpecification = CFDictionaryCreateMutable(kCFAllocatorDefault, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
190   Вызывает CFDictionaryAddValue(encoderSpecification, kVTVideoEncoderSpecification_EnableHardwareAcceleratedVideoEncoder, kCFBooleanTrue)
194   Записывает в status значение VTCompressionSessionCreate(kCFAllocatorDefault, /* allocator */ sourceFrame->width, /* width */ sourceFrame->height, /* height */ encodingParams->proResType, /* codecType */ // gonna trust PRCodecType and CMVideoCodecType are using the same 4 char code encoderSpecification, /* encoderSpecification */ NULL, /* sourceImageBufferAttributes */ NULL, /* compressedDataAllocator */ NULL, /* outputCallback */ NULL, /* outputCallbackRefCon */ &encoder->session)
206   Если (encodingParams->interlaceMode == kPRProgressiveScan)
208     Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_ProgressiveScan, kCFBooleanTrue)
212   Иначе
214     Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_ProgressiveScan, kCFBooleanFalse)
217     Объявляет — int value = 2;
218     Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_FieldCount, CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &value))
221     Если (encodingParams->interlaceMode == kPRInterlacedTopFieldFirst)
223       Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_FieldDetail, kCMFormatDescriptionFieldDetail_TemporalTopFirst)
227     Иначе
227       Если (encodingParams->interlaceMode == kPRInterlacedTopFieldFirst)
229         Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_FieldDetail, kCMFormatDescriptionFieldDetail_TemporalBottomFirst)
234   Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_PreserveAlphaChannel, encodingParams->preserveAlpha ? kCFBooleanTrue : kCFBooleanFalse)
238   Если (!CFDictionaryContainsKey(encoder->sessionProperties, kVTCompressionPropertyKey_ColorPrimaries))
240     Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_ColorPrimaries, kCMFormatDescriptionColorPrimaries_ITU_R_709_2)
244   Если (!CFDictionaryContainsKey(encoder->sessionProperties, kVTCompressionPropertyKey_TransferFunction))
246     Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_TransferFunction, kCMFormatDescriptionTransferFunction_ITU_R_709_2)
250   Если (!CFDictionaryContainsKey(encoder->sessionProperties, kVTCompressionPropertyKey_YCbCrMatrix))
252     Вызывает CFDictionaryAddValue(encoder->sessionProperties, kVTCompressionPropertyKey_YCbCrMatrix, kCMFormatDescriptionYCbCrMatrix_ITU_R_709_2)
256   Вызывает VTSessionSetProperties(encoder->session, encoder->sessionProperties)
259 Если (status == noErr && encoder->session)
261   Объявляет — CVPixelBufferRef pixelBuffer;
263   Объявляет — void* copiedFrameData = new uint8[sourceFrame->rowBytes * sourceFrame->height];
264   Вызывает memcpy(copiedFrameData, sourceFrame->baseAddr, sourceFrame->rowBytes * sourceFrame->height)
265   Записывает в status значение CVPixelBufferCreateWithBytes(kCFAllocatorDefault, sourceFrame->width, sourceFrame->height, sourceFrame->format, // gonna trust PRPixelFormat and CVPixelFormatType are using the same 4 char code copiedFrameData, sourceFrame->rowBytes, PREncoder::pixelBufferReleaseCallback, copiedFrameData, NULL, &pixelBuffer)
276   Если (status == kCVReturnSuccess)
278     Если (encoder->sampleBufferOut)
280       Вызывает NSLog(@"Will overwrite encoder->sampleBufferOut! You should call ProResFileWriterAddEncoderSampleBufferToTrack before encoding the next frame!")
281       Вызывает CFRelease(encoder->sampleBufferOut)
283     Записывает в encoder->sampleBufferOut значение NULL
284     Объявляет — VTEncodeInfoFlags flags;
285     Записывает в status значение VTCompressionSessionEncodeFrameWithOutputHandler(encoder->session, pixelBuffer, kCMTimeZero, // the actual timing will be passed in during AddSampleBufferToTrack kCMTimeInvalid, NULL, &flags, ^(OSStatus encodeStatus, VTEncodeInfoFlags infoFlags, CMSampleBufferRef sampleBuffer) { if (encodeStatus == noErr && sampleBuffer) { // store sampleBuffer in sampleBufferOut to be written later CFRetain(sampleBuffer); encoder->sampleBufferOut = sampleBuffer; } })
299     Если (status == noErr && !(flags & kVTEncodeInfo_FrameDropped))
301       Если (flags & kVTEncodeInfo_Asynchronous)
304         Объявляет — float Timer = 0;
305         Тело цикла — do
306           Если ((encoder->sampleBufferOut && CMSampleBufferDataIsReady(encoder->sampleBufferOut)) || Timer > 1.0f)
307             Выходит из ближайшего цикла или switch — break;
308           Обновляет Timer операцией += с 0.001f
309           Вызывает usleep(1000)
305         Условие продолжения — (true)
313       Если (!encoder->sampleBufferOut || !CMSampleBufferDataIsReady(encoder->sampleBufferOut) || CMSampleBufferGetTotalSampleSize(encoder->sampleBufferOut) <= 0)
315         Вызывает NSLog(@"VTCompressionSessionEncodeFrame failed")
316         Возвращает 1
318       Записывает в *compressedFrameSize значение CMSampleBufferGetTotalSampleSize(encoder->sampleBufferOut)
319       Записывает в *allOpaqueAlpha значение false
327   Если (pixelBuffer)
329     Вызывает CFRelease(pixelBuffer)
332 Возвращает status
```

<a id="sym-431359"></a>

## PRCloseEncoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 336 · function

```
void PRCloseEncoder(PREncoderRef encoder)
```

AST · строки 336–350

```
338 Если (encoder->sampleBufferOut)
340   Вызывает CFRelease(encoder->sampleBufferOut)
341   Записывает в encoder->sampleBufferOut значение NULL
343 Если (encoder->session)
345   Вызывает VTCompressionSessionInvalidate(encoder->session)
346   Вызывает CFRelease(encoder->session)
347   Записывает в encoder->session значение NULL
349 Операция — delete encoder
```

<a id="sym-431360"></a>

## PRRelease

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 352 · function

```
PR_EXPORT void PRRelease(PRTypeRef type)
```

AST с фрагментами · строки 352–366

```
354 Если (ProResFormatDescriptionRef descriptionRef = static_cast<ProResFormatDescriptionRef>(type))
356   Операция — delete descriptionRef
358 Иначе
358   Если (const OpaqueProResFileWriter* writerRef = static_cast<const OpaqueProResFileWriter*>(type))
360     Операция — delete writerRef
362   Иначе
364     Вызывает NSLog(@"Unimplemented PRRelease for this type %@", CFCopyDescription(type))
```

<a id="sym-431361"></a>

## PRSetEncoderProperty

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 385 · function

```
int PRSetEncoderProperty(PREncoderRef encoder,PRPropertyID propID,unsigned int propValueSize,const void * propValueAddress)
```

AST с фрагментами · строки 385–506

```
391 Объявляет — int propEnum = *(const int*)propValueAddress;
392 Объявляет — CFStringRef key;
393 Объявляет — CFTypeRef value = NULL;
394 Объявляет — bool bNeedRelease = false;
395 Выбор ветви — switch (propID)
397   Ветка kPRPropertyID_FrameHeaderFrameRate
398     Записывает в key значение kVTCompressionPropertyKey_ExpectedFrameRate
399     Записывает в value значение CFNumberCreate(kCFAllocatorDefault, kCFNumberFloat32Type, &kFrameRateFromPRFrameRateEnum[propEnum])
400     Записывает в bNeedRelease значение true
401     Выходит из ближайшего цикла или switch — break;
402   Ветка kPRPropertyID_FrameHeaderAspectRatio
404     Записывает в key значение kVTCompressionPropertyKey_PixelAspectRatio
405     Объявляет — CFMutableDictionaryRef valueDict = CFDictionaryCreateMutable(kCFAllocatorDefault, 2, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
409     Объявляет — int width = -1;
410     Объявляет — int height = -1;
411     Выбор ветви — switch (propEnum)
412       Ветка kPRAspectRatio_Unspecified
413       Ветка kPRAspectRatio_SquarePixel
414       Ветка default
415         Записывает в width значение 1
416         Записывает в height значение 1
417         Выходит из ближайшего цикла или switch — break;
418       Ветка kPRAspectRatio_16x9
419         Записывает в width значение 16
420         Записывает в height значение 9
421         Выходит из ближайшего цикла или switch — break;
422       Ветка kPRAspectRatio_4x3
423         Записывает в width значение 4
424         Записывает в height значение 3
425         Выходит из ближайшего цикла или switch — break;
427     Объявляет — CFNumberRef widthRef = CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &width);
428     Вызывает CFDictionaryAddValue(valueDict, kCMFormatDescriptionKey_PixelAspectRatioHorizontalSpacing, widthRef)
429     Вызывает CFRelease(widthRef)
430     Объявляет — CFNumberRef heightRef = CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &height);
431     Вызывает CFDictionaryAddValue(valueDict, kCMFormatDescriptionKey_PixelAspectRatioVerticalSpacing, heightRef)
432     Вызывает CFRelease(heightRef)
434     Записывает в value значение valueDict
435     Записывает в bNeedRelease значение true
437     Выходит из ближайшего цикла или switch — break;
439   Ветка kPRPropertyID_FrameHeaderColorPrimaries
440     Записывает в key значение kVTCompressionPropertyKey_ColorPrimaries
441     Выбор ветви — switch (propEnum)
443       Ветка kPRColorPrimaries_ITU_R_709
444       Ветка kPRColorPrimaries_Unspecified
445       Ветка default
446         Записывает в value значение kCMFormatDescriptionColorPrimaries_ITU_R_709_2
447         Выходит из ближайшего цикла или switch — break;
448       Ветка kPRColorPrimaries_EBU_3213
449         Записывает в value значение kCMFormatDescriptionColorPrimaries_EBU_3213
450         Выходит из ближайшего цикла или switch — break;
451       Ветка kPRColorPrimaries_SMPTE_C
452         Записывает в value значение kCMFormatDescriptionColorPrimaries_SMPTE_C
453         Выходит из ближайшего цикла или switch — break;
454       Ветка kPRColorPrimaries_ITU_R_2020
455         Записывает в value значение kCMFormatDescriptionColorPrimaries_ITU_R_2020
456         Выходит из ближайшего цикла или switch — break;
457       Ветка kPRColorPrimaries_DCI_P3
458         Записывает в value значение kCMFormatDescriptionColorPrimaries_DCI_P3
459         Выходит из ближайшего цикла или switch — break;
460       Ветка kPRColorPrimaries_P3_D65
461         Записывает в value значение kCMFormatDescriptionColorPrimaries_P3_D65
462         Выходит из ближайшего цикла или switch — break;
464     Выходит из ближайшего цикла или switch — break;
465   Ветка kPRPropertyID_FrameHeaderTransferCharacteristic
466     Записывает в key значение kVTCompressionPropertyKey_TransferFunction
467     Выбор ветви — switch (propEnum)
469       Ветка kPRTransferCharacteristic_ITU_R_709
470       Ветка kPRTransferCharacteristic_Unspecified
471       Ветка default
472         Записывает в value значение kCMFormatDescriptionTransferFunction_ITU_R_709_2
473         Выходит из ближайшего цикла или switch — break;
474       Ветка kPRTransferCharacteristic_ST_2084
475         Записывает в value значение kCMFormatDescriptionTransferFunction_SMPTE_ST_2084_PQ
476         Выходит из ближайшего цикла или switch — break;
477       Ветка kPRTransferCharacteristic_HLG
478         Записывает в value значение kCMFormatDescriptionTransferFunction_ITU_R_2100_HLG
479         Выходит из ближайшего цикла или switch — break;
481     Выходит из ближайшего цикла или switch — break;
482   Ветка kPRPropertyID_FrameHeaderMatrixCoefficients
483     Записывает в key значение kVTCompressionPropertyKey_YCbCrMatrix
484     Выбор ветви — switch (propEnum)
486       Ветка kPRMatrixCoefficients_ITU_R_709
487       Ветка kPRMatrixCoefficients_Unspecified
488       Ветка default
489         Записывает в value значение kCMFormatDescriptionYCbCrMatrix_ITU_R_709_2
490         Выходит из ближайшего цикла или switch — break;
491       Ветка kPRMatrixCoefficients_ITU_R_2020
492         Записывает в value значение kCMFormatDescriptionYCbCrMatrix_ITU_R_2020
493         Выходит из ближайшего цикла или switch — break;
494       Ветка kPRMatrixCoefficients_ITU_R_601
495         Записывает в value значение kCMFormatDescriptionYCbCrMatrix_ITU_R_601_4
496         Выходит из ближайшего цикла или switch — break;
498     Выходит из ближайшего цикла или switch — break;
499   Ветка default
500     Вызывает NSLog(@"Unsupported property!")
501     Возвращает -2195
503 Вызывает CFDictionaryAddValue(encoder->sessionProperties, key, value)
505 Возвращает noErr
```

<a id="sym-431362"></a>

## ProResFileWriterCreate

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 510 · function

```
PR_EXPORT PRStatus ProResFileWriterCreate(const char * destUTF8Path,ProResFileWriterRef * newAssetWriterOut)
```

AST · строки 510–516

```
514 Записывает в *newAssetWriterOut значение new OpaqueProResFileWriter(destUTF8Path)
515 Возвращает !(*newAssetWriterOut && (*newAssetWriterOut)->innerRef.error == nil)
```

<a id="sym-431363"></a>

## ProResFileWriterInvalidate

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 518 · function

```
PR_EXPORT PRStatus ProResFileWriterInvalidate(ProResFileWriterRef writer)
```

AST · строки 518–523

```
522 Возвращает noErr
```

<a id="sym-431364"></a>

## ProResFileWriterSetMovieTimescale

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 525 · function

```
PR_EXPORT PRStatus ProResFileWriterSetMovieTimescale(ProResFileWriterRef writer,PRTimeScale timescale)
```

AST · строки 525–531

```
529 Записывает в writer->innerRef.movieTimeScale значение timescale
530 Возвращает writer->innerRef.error != NULL
```

<a id="sym-431365"></a>

## ProResFileWriterSetTrackMediaTimescale

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 533 · function

```
PR_EXPORT PRStatus ProResFileWriterSetTrackMediaTimescale(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,PRTimeScale timescale)
```

AST с фрагментами · строки 533–546

```
538 Объявляет — AVAssetWriterInput* writerInput = [writer->innerRef.inputs objectAtIndex:writerTrackID];
541 Если (writerInput.mediaType != AVMediaTypeAudio)
543   Записывает в writerInput.mediaTimeScale значение timescale
545 Возвращает writer->innerRef.error != NULL
```

<a id="sym-431366"></a>

## ProResFileWriterSetTrackPreferredChunkSize

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 548 · function

```
PR_EXPORT PRStatus ProResFileWriterSetTrackPreferredChunkSize(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,int32_t preferredChunkSize)
```

Результат определяет оператор != для левого операнда writer->innerRef.error и правого операнда NULL.

AST · строки 548–556

```
555 Возвращает writer->innerRef.error != NULL
```

<a id="sym-431367"></a>

## ProResFileWriterAddTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 558 · function

```
PR_EXPORT PRStatus ProResFileWriterAddTrack(ProResFileWriterRef writer,PRMediaType mediaType,PRPersistentTrackID * writerTrackIDOut)
```

AST с фрагментами · строки 558–570

```
563 Объявляет — auto input = [[AVAssetWriterInput alloc] initWithMediaType:GetAVMediaTypeFromPRMediaType(mediaType)
564 Операция — outputSettings:nil];
565 Записывает в input.expectsMediaDataInRealTime значение true
566 Фрагмент с неоднозначным синтаксисом — [writer->innerRef addInput:input]
566 Операция — ;
567 Операция — *writerTrackIDOut
569 Возвращает writer->innerRef.error != NULL
```

<a id="sym-431368"></a>

## ProResFileWriterBeginSession

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 572 · function

```
PR_EXPORT PRStatus ProResFileWriterBeginSession(ProResFileWriterRef writer,PRTime sessionStartTime)
```

AST с фрагментами · строки 572–579

```
576 Фрагмент с неоднозначным синтаксисом — [writer->innerRef startWriting]; [writer->innerRef startSessionAtSourceTime:CMTimeFromPRTime(sessionStartTime)]
577 Операция — ;
578 Возвращает writer->innerRef.error != NULL
```

<a id="sym-431369"></a>

## ProResFileWriterAddSampleBufferToTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 581 · function

```
PR_EXPORT PRStatus ProResFileWriterAddSampleBufferToTrack(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,void * dataBuffer,size_t dataBufferLength,const PRSampleBufferDeallocator * deallocator,ProResFormatDescriptionRef formatDescription,int64_t numSamples,int64_t numSampleTimingEntries,const PRSampleTimingInfo * sampleTimingArray,int64_t numSampleSizeEntries,const size_t * sampleSizeArray)
```

AST с фрагментами · строки 581–644

```
594 Объявляет — AVAssetWriterInput* writerInput = [writer->innerRef.inputs objectAtIndex:writerTrackID]; if ([writerInput.mediaType isEqualToString:AVMediaTypeVideo]) { NSLog(@"Unimplemented on Mac, use ProResFileWriterAddEncoderSampleBufferToTrack() instead."); return 1; }
600 Объявляет — else if ([writerInput.mediaType isEqualToString:AVMediaTypeTimecode]) { CMBlockBufferRef blockBufferRef; int status = CMBlockBufferCreateWithMemoryBlock(kCFAllocatorDefault, NULL, sizeof(int32_t), kCFAllocatorDefault, NULL, 0, sizeof(int32_t), kCMBlockBufferAssureMemoryNowFlag, &blockBufferRef); if (status == kCMBlockBufferNoErr && blockBufferRef) { status = CMBlockBufferReplaceDataBytes(dataBuffer, blockBufferRef, 0, sizeof(int32_t)); CMSampleTimingInfo sampleTimingArrayCM[numSampleTimingEntries]; for (int i = 0; i < numSampleTimingEntries; i++) { sampleTimingArrayCM[i] = CMSampleTimingInfoFromPRSampleTimingInfo(sampleTimingArray[i]); } CMSampleBufferRef sampleBufferRef; status = CMSampleBufferCreateReady(kCFAllocatorDefault, blockBufferRef, formatDescription->innerRef, numSamples, numSampleTimingEntries, sampleTimingArrayCM, numSampleSizeEntries, sampleSizeArray, &sampleBufferRef); if (status == noErr && sampleBufferRef) { [writerInput appendSampleBuffer:sampleBufferRef]; CFRelease(sampleBufferRef); } CFRelease(blockBufferRef); } } else { NSLog(@"Unsupported media type!");
641 Возвращает 1
```

<a id="sym-431370"></a>

## ProResFileWriterAddEncoderSampleBufferToTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 646 · function

```
PR_EXPORT PRStatus ProResFileWriterAddEncoderSampleBufferToTrack(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,PREncoderRef encoder,PRTime timestamp)
```

AST с фрагментами · строки 646–672

```
652 Объявляет — AVAssetWriterInput* writerInput = [writer->innerRef.inputs objectAtIndex:writerTrackID]; if ([writerInput.mediaType isEqualToString:AVMediaTypeVideo]) { if (encoder->sampleBufferOut && CMSampleBufferDataIsReady(encoder->sampleBufferOut)) { CMSampleBufferSetOutputPresentationTimeStamp(encoder->sampleBufferOut, CMTimeFromPRTime(timestamp)); [writerInput appendSampleBuffer:encoder->sampleBufferOut]; CFRelease(encoder->sampleBufferOut); encoder->sampleBufferOut = NULL; } else { NSLog(@"encoder->sampleBufferOut not ready!"); } }
667 Операция — else { NSLog(@"Unsupported media type!")
```

<a id="sym-431371"></a>

## ProResFileWriterAddAudioSampleBufferToTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 674 · function

```
PR_EXPORT PRStatus ProResFileWriterAddAudioSampleBufferToTrack(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,void * dataBuffer,size_t dataBufferLength,const PRSampleBufferDeallocator * deallocator,ProResFormatDescriptionRef formatDescription,int64_t numSamples,PRTime timeStamp)
```

AST с фрагментами · строки 674–713

```
684 Объявляет — CMBlockBufferRef blockBufferRef;
685 Объявляет — int status = CMBlockBufferCreateWithMemoryBlock(kCFAllocatorDefault, dataBuffer, dataBufferLength, kCFAllocatorNull, NULL, 0, dataBufferLength, 0, &blockBufferRef);
694 Если (status == noErr && blockBufferRef)
696   Объявляет — CMSampleBufferRef sampleBufferRef;
697   Записывает в status значение CMAudioSampleBufferCreateReadyWithPacketDescriptions(kCFAllocatorDefault, blockBufferRef, formatDescription->innerRef, numSamples, CMTimeFromPRTime(timeStamp), NULL, &sampleBufferRef)
704   Если (status == noErr && sampleBufferRef)
706     Объявляет — AVAssetWriterInput* writerInput = [writer->innerRef.inputs objectAtIndex:writerTrackID]; [writerInput appendSampleBuffer:sampleBufferRef]; CFRelease(sampleBufferRef);
710   Вызывает CFRelease(blockBufferRef)
712 Возвращает status
```

<a id="sym-431372"></a>

## ProResFileWriterMarkEndOfDataForTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 715 · function

```
PR_EXPORT PRStatus ProResFileWriterMarkEndOfDataForTrack(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

AST с фрагментами · строки 715–722

```
719 Объявляет — AVAssetWriterInput* writerInput = [writer->innerRef.inputs objectAtIndex:writerTrackID]; [writerInput markAsFinished];
721 Возвращает writer->innerRef.error != NULL
```

<a id="sym-431373"></a>

## ProResFileWriterEndSession

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 724 · function

```
PR_EXPORT PRStatus ProResFileWriterEndSession(ProResFileWriterRef writer,PRTime sessionEndTime)
```

AST с фрагментами · строки 724–730

```
728 Фрагмент с неоднозначным синтаксисом — [writer->innerRef endSessionAtSourceTime:CMTimeFromPRTime(sessionEndTime)]
728 Операция — ;
729 Возвращает writer->innerRef.error != NULL
```

<a id="sym-431374"></a>

## ProResFileWriterFinish

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 732 · function

```
PR_EXPORT PRStatus ProResFileWriterFinish(ProResFileWriterRef writer)
```

AST с фрагментами · строки 732–737

```
735 Фрагмент с неоднозначным синтаксисом — [writer->innerRef finishWritingWithCompletionHandler:^{}]
735 Операция — ;
736 Возвращает writer->innerRef.error != NULL
```

<a id="sym-431375"></a>

## ProResTimecodeFormatDescriptionCreate

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 741 · function

```
PR_EXPORT PRStatus ProResTimecodeFormatDescriptionCreate(PRTime frameDuration,uint32_t frameQuanta,uint32_t tcFlags,const char * sourceReferenceName,size_t sourceReferenceNameSize,int16_t languageCode,ProResTimecodeFormatDescriptionRef * outDesc)
```

AST · строки 741–763

```
750 Объявляет — CMFormatDescriptionRef ref;
751 Объявляет — int status = CMTimeCodeFormatDescriptionCreate(kCFAllocatorDefault, kCMTimeCodeFormatType_TimeCode32, CMTimeFromPRTime(frameDuration), frameQuanta, tcFlags, NULL, &ref);
758 Если (status == noErr)
760   Записывает в *outDesc значение new opaqueFormatDescription(ref)
760   Операция — ;
762 Возвращает status
```

<a id="sym-431376"></a>

## ProResVideoFormatDescriptionCreate

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 765 · function

```
PR_EXPORT PRStatus ProResVideoFormatDescriptionCreate(PRVideoCodecType codecType,PRVideoDimensions dimensions,int32_t depth,uint32_t fieldCount,ProResFormatDescriptionFieldDetail fieldDetail,ProResFormatDescriptionColorPrimaries colorPrimaries,ProResFormatDescriptionTransferFunction transferFunction,ProResFormatDescriptionYCbCrMatrix matrix,uint32_t paspHorizontalSpacing,uint32_t paspVerticalSpacing,const PRCleanApertureDataRational * clapData,bool hasGammaLevel,double gammaLevel,ProResVideoFormatDescriptionRef * outDesc)
```

AST · строки 765–783

```
782 Возвращает noErr
```

<a id="sym-431377"></a>

## ProResAudioFormatDescriptionCreate

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Mac/ProResLibMac.cpp, строка 785 · function

```
PR_EXPORT PRStatus ProResAudioFormatDescriptionCreate(const AudioStreamBasicDescription * asbd,size_t layoutSize,const AudioChannelLayout * layout,ProResAudioFormatDescriptionRef * outDesc)
```

AST · строки 785–805

```
791 Объявляет — CMAudioFormatDescriptionRef ref;
792 Объявляет — int status = CMAudioFormatDescriptionCreate(kCFAllocatorDefault, asbd, layoutSize, layout, 0, NULL, NULL, &ref);
800 Если (status == noErr)
802   Записывает в *outDesc значение new opaqueFormatDescription(ref)
804 Возвращает status
```

<a id="sym-431378"></a>

## UMovieGraphAppleProResNode::UMovieGraphAppleProResNode

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 19 · function

```
UMovieGraphAppleProResNode::UMovieGraphAppleProResNode()
```

AST · строки 19–24

```
20 Инициализирует — : Quality(EAppleProResEncoderCodec::ProRes_422LT) , bIncludeAudio(true)
22 Пустое тело функции.
```

<a id="sym-431379"></a>

## UMovieGraphAppleProResNode::GetNodeTitle

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 27 · function

```
FText UMovieGraphAppleProResNode::GetNodeTitle(const bool bGetDescriptive) const
```

AST · строки 27–31

```
29 Объявляет — static const FText AppleProResNodeName = NSLOCTEXT("MovieGraphNodes", "NodeName_AppleProRes", "Apple ProRes Movie");
30 Возвращает AppleProResNodeName
```

<a id="sym-431380"></a>

## UMovieGraphAppleProResNode::GetMenuCategory

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 33 · function

```
FText UMovieGraphAppleProResNode::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "AppleProResNode_Category", "Output Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает NSLOCTEXT("MovieGraphNodes", "AppleProResNode_Category", "Output Type")
```

<a id="sym-431381"></a>

## UMovieGraphAppleProResNode::GetKeywords

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 38 · function

```
FText UMovieGraphAppleProResNode::GetKeywords() const
```

AST · строки 38–42

```
40 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraphNodes", "AppleProResGraphNode_Keywords", "apple pro res prores mov movie video");
41 Возвращает Keywords
```

<a id="sym-431382"></a>

## UMovieGraphAppleProResNode::GetNodeTitleColor

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 44 · function

```
FLinearColor UMovieGraphAppleProResNode::GetNodeTitleColor() const
```

AST · строки 44–48

```
46 Объявляет — static const FLinearColor AppleProResNodeColor = FLinearColor(0.047f, 0.654f, 0.537f);
47 Возвращает AppleProResNodeColor
```

<a id="sym-431383"></a>

## UMovieGraphAppleProResNode::GetIconAndTint

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 50 · function

```
FSlateIcon UMovieGraphAppleProResNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 50–56

```
52 Объявляет — static const FSlateIcon AppleProResIcon = FSlateIcon(FName("MovieRenderPipelineStyle"), "MovieRenderPipeline.Graph.Icon.RenderMovieFile");
54 Записывает в OutColor значение FLinearColor::White
55 Возвращает AppleProResIcon
```

<a id="sym-431384"></a>

## UMovieGraphAppleProResNode::GetBasicConfigShortDisplayName

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 58 · function

```
FText UMovieGraphAppleProResNode::GetBasicConfigShortDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "BasicConfigShortName_PRORES", "PRORES". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает NSLOCTEXT("MovieGraphNodes", "BasicConfigShortName_PRORES", "PRORES")
```

<a id="sym-431385"></a>

## UMovieGraphAppleProResNode::Initialize_GameThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 64 · function

```
TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphAppleProResNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

AST · строки 64–100

```
66 Объявляет — bool bIncludeCDOs = true;
67 Объявляет — constexpr bool bExactMatch = true;
68 Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSetting = InInitializationContext.EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
71 Записывает в bIncludeCDOs значение false
72 Объявляет — const UMovieGraphAppleProResNode* EvaluatedNode = Cast<UMovieGraphAppleProResNode>( InInitializationContext.EvaluatedConfig->GetSettingForBranch(GetClass(), FName(InInitializationContext.PassData->Key.RootBranchName), bIncludeCDOs, bExactMatch));
74 Вызывает checkf(EvaluatedNode, TEXT("Apple ProRes node could not be found in the graph in branch [%s]."), *InInitializationContext.PassData->Key.RootBranchName.ToString())
76 Объявляет — const FFrameRate SourceFrameRate = InInitializationContext.Pipeline->GetDataSourceInstance()->GetDisplayRate();
77 Объявляет — const FFrameRate EffectiveFrameRate = UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputSetting, SourceFrameRate);
79 Объявляет — FAppleProResEncoderOptions Options;
80 Записывает в Options.OutputFilename значение InInitializationContext.FileName
81 Записывает в Options.Width значение InInitializationContext.Resolution.X
82 Записывает в Options.Height значение InInitializationContext.Resolution.Y
83 Записывает в Options.FrameRate значение EffectiveFrameRate
84 Записывает в Options.Codec значение EvaluatedNode->Quality
85 Записывает в Options.ColorPrimaries значение EAppleProResEncoderColorPrimaries::CD_HDREC709
86 Записывает в Options.ScanMode значение EAppleProResEncoderScanMode::IM_PROGRESSIVE_SCAN
87 Записывает в Options.bWriteAlpha значение true
88 Записывает в Options.bDropFrameTimecode значение OutputSetting->bDropFrameTimecode
89 Записывает в Options.bIncludeAudio значение EvaluatedNode->bIncludeAudio
93 Объявляет — TUniquePtr<FProResWriter> NewWriter = MakeUnique<FProResWriter>();
94 Записывает в NewWriter->Writer значение MakeUnique<FAppleProResEncoder>(Options)
95 Записывает в NewWriter->bSkipColorConversions значение (EvaluatedNode->bOverride_OCIOConfiguration && EvaluatedNode->OCIOConfiguration.bIsEnabled && InInitializationContext.bAllowOCIO)
97 Записывает в CachedPipeline значение InInitializationContext.Pipeline
99 Возвращает NewWriter
```

<a id="sym-431386"></a>

## UMovieGraphAppleProResNode::Initialize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 102 · function

```
bool UMovieGraphAppleProResNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 102–112

```
104 Объявляет — const FProResWriter* CodecWriter = static_cast<FProResWriter*>(InWriter);
105 Если (!CodecWriter->Writer->Initialize())
107   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to initialize Apple ProRes writer.")
108   Возвращает false
111 Возвращает true
```

<a id="sym-431387"></a>

## UMovieGraphAppleProResNode::WriteFrame_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 114 · function

```
void UMovieGraphAppleProResNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

AST · строки 114–196

```
116 Объявляет — FProResWriter* CodecWriter = static_cast<FProResWriter*>(InWriter);
119 Если (!CodecWriter->Writer)
121   Завершает вызов без значения
124 Объявляет — bool bIncludeCDOs = false;
125 Объявляет — constexpr bool bExactMatch = true;
126 Объявляет — const UMovieGraphAppleProResNode* EvaluatedNode = Cast<UMovieGraphAppleProResNode>( InEvaluatedConfig->GetSettingForBranch(GetClass(), FName(InBranchName), bIncludeCDOs, bExactMatch));
128 Вызывает checkf(EvaluatedNode, TEXT("Apple ProRes node could not be found in the graph in branch [%s]."), *InBranchName)
130 Записывает в bIncludeCDOs значение true
131 Объявляет — const UMovieGraphGlobalOutputSettingNode* OutputSettingNode = InEvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
134 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* GraphPayload = InPixelData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
137 Объявляет — const TSharedPtr<FAppleProResEncoder::FTimecodePayload, ESPMode::ThreadSafe> ProResPayload = MakeShared<FAppleProResEncoder::FTimecodePayload, ESPMode::ThreadSafe>();
139 Если (OutputSettingNode->bOverride_CustomTimecodeStart)
141   Объявляет — const int32 CustomTimecodeStartFrame = OutputSettingNode->CustomTimecodeStart.ToFrameNumber(CodecWriter->Writer->GetOptions().FrameRate).Value;
142   Объявляет — const FMovieGraphTimeStepData& TimeData = GraphPayload->TraversalContext.Time;
145   Записывает в ProResPayload->ReferenceFrameNumber значение TimeData.OutputFrameNumber + CustomTimecodeStartFrame
147 Иначе
150   Записывает в ProResPayload->ReferenceFrameNumber значение GraphPayload->TraversalContext.Time.RootFrameNumber.Value
153 Объявляет — TArray<FPixelPreProcessor> PixelPreProcessors;
156 Ветка препроцессора — #if WITH_OCIO
157   Если (FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor(GraphPayload, CachedPipeline.Get(), InEvaluatedConfig, EvaluatedNode->OCIOConfiguration, EvaluatedNode->OCIOContext, PixelPreProcessors))
159     Вызывает PixelPreProcessors.Pop()(InPixelData)
164 Объявляет — constexpr int32 TargetBitDepth = 16;
165 Объявляет — const bool bConvertToSrgb = !CodecWriter->bSkipColorConversions;
166 Объявляет — const TUniquePtr<FImagePixelData> QuantizedPixelData = UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(InPixelData, TargetBitDepth, ProResPayload, bConvertToSrgb);
169 Перебор — for (const FMovieGraphPassData& CompositePass : InCompositePasses)
173   Выбор ветви — switch (QuantizedPixelData->GetType())
175     Ветка EImagePixelType::Color
176       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(CompositePass.Value->MoveImageDataToNew()))
177       Выходит из ближайшего цикла или switch — break;
178     Ветка EImagePixelType::Float16
179       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(CompositePass.Value->MoveImageDataToNew()))
180       Выходит из ближайшего цикла или switch — break;
181     Ветка EImagePixelType::Float32
182       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(CompositePass.Value->MoveImageDataToNew()))
183       Выходит из ближайшего цикла или switch — break;
188 Объявляет — FImagePixelData* PixelData = QuantizedPixelData.Get();
189 Перебор — for (const FPixelPreProcessor& PreProcessor : PixelPreProcessors)
192   Вызывает PreProcessor(PixelData)
195 Вызывает CodecWriter->Writer->WriteFrame(PixelData)
```

<a id="sym-431388"></a>

## UMovieGraphAppleProResNode::BeginFinalize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 198 · function

```
void UMovieGraphAppleProResNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 198–234

```
200 Если (!CachedPipeline.IsValid())
202   Завершает вызов без значения
205 Объявляет — const MoviePipeline::FAudioState& AudioData = CachedPipeline->GetAudioRendererInstance()->GetAudioState();
206 Объявляет — FProResWriter* CodecWriter = static_cast<FProResWriter*>(InWriter);
209 Если (!CodecWriter->Writer)
211   Завершает вызов без значения
214 Если (!CodecWriter->Writer->IsInitialized())
216   Завершает вызов без значения
221 Если (!FApp::CanEverRenderAudio())
223   Завершает вызов без значения
226 Вызывает MovieRenderGraph::Audio::WriteShotAudioSamples( AudioData, CodecWriter->LightweightSourceData, CodecWriter->Writer->GetOptions().FrameRate, [&](TArrayView<int16> InSamples) { CodecWriter->Writer->WriteAudioSample(InSamples); })
```

<a id="sym-431389"></a>

## UMovieGraphAppleProResNode::BeginFinalize_EncodeThread::__anon059aeabd0102

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 231 · function

```
UMovieGraphAppleProResNode::BeginFinalize_EncodeThread::__anon059aeabd0102(TArrayView<int16> InSamples)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [&]
232 Вызывает CodecWriter->Writer->WriteAudioSample(InSamples)
```

<a id="sym-431390"></a>

## UMovieGraphAppleProResNode::Finalize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 237 · function

```
void UMovieGraphAppleProResNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 237–242

```
240 Объявляет — const FProResWriter* CodecWriter = static_cast<FProResWriter*>(InWriter);
241 Вызывает CodecWriter->Writer->Finalize()
```

<a id="sym-431391"></a>

## UMovieGraphAppleProResNode::GetFilenameExtension

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 244 · function

```
const TCHAR * UMovieGraphAppleProResNode::GetFilenameExtension() const
```

Возвращает результат TEXT с аргументами "mov". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает TEXT("mov")
```

<a id="sym-431392"></a>

## UMovieGraphAppleProResNode::IsAudioSupported

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 249 · function

```
bool UMovieGraphAppleProResNode::IsAudioSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–252

```
251 Возвращает true
```

<a id="sym-431393"></a>

## UMovieGraphAppleProResNode::UpdateTelemetry

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 254 · function

```
void UMovieGraphAppleProResNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 254–258

```
256 Записывает в InTelemetry->bUsesProRes значение true
257 Обновляет InTelemetry->bMovieEncodesAudio операцией |= с bIncludeAudio
```

<a id="sym-431394"></a>

## UMovieGraphAppleProResNode::InjectNodesPostEvaluation

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.cpp, строка 260 · function

```
void UMovieGraphAppleProResNode::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

AST · строки 260–280

```
262 Если (bEnableBurnIn)
264   Объявляет — UMovieGraphOutputBurnInNode* BurnInNode = NewObject<UMovieGraphOutputBurnInNode>(InEvaluatedConfig);
265   Записывает в BurnInNode->bOverride_OutputName значение true
266   Записывает в BurnInNode->bOverride_FileNameFormat значение true
267   Записывает в BurnInNode->bOverride_OutputRestriction значение true
268   Записывает в BurnInNode->bOverride_LayerNameFormat значение true
269   Записывает в BurnInNode->bOverride_BurnInClass значение true
270   Записывает в BurnInNode->bOverride_bCompositeOntoFinalImage значение true
271   Записывает в BurnInNode->OutputName значение TEXT("ProRes")
272   Записывает в BurnInNode->FileNameFormat значение BurnInFileNameFormat
273   Записывает в BurnInNode->OutputRestriction значение FSoftClassPath(GetClass())
274   Записывает в BurnInNode->LayerNameFormat значение TEXT("")
275   Записывает в BurnInNode->BurnInClass значение BurnInClass
276   Записывает в BurnInNode->bCompositeOntoFinalImage значение bCompositeOntoFinalImage
278   Вызывает OutInjectedNodes.Add(BurnInNode)
```

<a id="sym-431395"></a>

## UMovieGraphAppleProResNode::UMovieGraphAppleProResNode

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 18 · prototype

```
UMovieGraphAppleProResNode::UMovieGraphAppleProResNode()
```

[Разбор связанной реализации](symbols-0432.md#sym-431378)

<a id="sym-431396"></a>

## UMovieGraphAppleProResNode::GetNodeTitle

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 21 · prototype

```
FText UMovieGraphAppleProResNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431379)

<a id="sym-431397"></a>

## UMovieGraphAppleProResNode::GetMenuCategory

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 22 · prototype

```
FText UMovieGraphAppleProResNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431380)

<a id="sym-431398"></a>

## UMovieGraphAppleProResNode::GetKeywords

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 23 · prototype

```
FText UMovieGraphAppleProResNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431381)

<a id="sym-431399"></a>

## UMovieGraphAppleProResNode::GetNodeTitleColor

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 24 · prototype

```
FLinearColor UMovieGraphAppleProResNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431382)

<a id="sym-431400"></a>

## UMovieGraphAppleProResNode::GetIconAndTint

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 25 · prototype

```
FSlateIcon UMovieGraphAppleProResNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431383)

<a id="sym-431401"></a>

## UMovieGraphAppleProResNode::GetBasicConfigShortDisplayName

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 26 · prototype

```
FText UMovieGraphAppleProResNode::GetBasicConfigShortDisplayName() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431384)

<a id="sym-431402"></a>

## UMovieGraphAppleProResNode::Initialize_GameThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 31 · prototype

```
TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphAppleProResNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

[Разбор связанной реализации](symbols-0432.md#sym-431385)

Комментарий исходника

```
UMovieGraphVideoOutputNode Interface
```

<a id="sym-431403"></a>

## UMovieGraphAppleProResNode::Initialize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 32 · prototype

```
bool UMovieGraphAppleProResNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0432.md#sym-431386)

<a id="sym-431404"></a>

## UMovieGraphAppleProResNode::WriteFrame_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 33 · prototype

```
void UMovieGraphAppleProResNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

[Разбор связанной реализации](symbols-0432.md#sym-431387)

<a id="sym-431405"></a>

## UMovieGraphAppleProResNode::BeginFinalize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 34 · prototype

```
void UMovieGraphAppleProResNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0432.md#sym-431388)

<a id="sym-431406"></a>

## UMovieGraphAppleProResNode::Finalize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 35 · prototype

```
void UMovieGraphAppleProResNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0432.md#sym-431390)

<a id="sym-431407"></a>

## UMovieGraphAppleProResNode::GetFilenameExtension

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 36 · prototype

```
const TCHAR * UMovieGraphAppleProResNode::GetFilenameExtension() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431391)

<a id="sym-431408"></a>

## UMovieGraphAppleProResNode::IsAudioSupported

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 37 · prototype

```
bool UMovieGraphAppleProResNode::IsAudioSupported() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431392)

<a id="sym-431409"></a>

## UMovieGraphAppleProResNode::UpdateTelemetry

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 41 · prototype

```
void UMovieGraphAppleProResNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431393)

Комментарий исходника

```
UMovieGraphSettingNode Interface
```

<a id="sym-431410"></a>

## UMovieGraphAppleProResNode::InjectNodesPostEvaluation

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MovieGraphAppleProResNode.h, строка 45 · prototype

```
void UMovieGraphAppleProResNode::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0432.md#sym-431394)

Комментарий исходника

```
IMovieGraphEvaluationNodeInjector Interface
```

<a id="sym-431411"></a>

## UMoviePipelineAppleProResOutput::Initialize_GameThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.cpp, строка 18 · function

```
TUniquePtr<MovieRenderPipeline::IVideoCodecWriter> UMoviePipelineAppleProResOutput::Initialize_GameThread(const FString & InFileName,FIntPoint InResolution,EImagePixelType InPixelType,ERGBFormat InPixelFormat,uint8 InBitDepth,uint8 InNumChannels)
```

AST · строки 18–45

```
20 Объявляет — const UMoviePipelineOutputSetting* OutputSettings = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineOutputSetting>();
21 Если (!OutputSettings)
23   Возвращает nullptr
26 Объявляет — FAppleProResEncoderOptions Options;
27 Записывает в Options.OutputFilename значение InFileName
28 Записывает в Options.Width значение InResolution.X
29 Записывает в Options.Height значение InResolution.Y
30 Записывает в Options.FrameRate значение GetPipeline()->GetPipelinePrimaryConfig()->GetEffectiveFrameRate(GetPipeline()->GetTargetSequence())
31 Записывает в Options.MaxNumberOfEncodingThreads значение bOverrideMaximumEncodingThreads ? MaxNumberOfEncodingThreads : 0
32 Записывает в Options.Codec значение Codec
33 Записывает в Options.ColorPrimaries значение EAppleProResEncoderColorPrimaries::CD_HDREC709
34 Записывает в Options.ScanMode значение EAppleProResEncoderScanMode::IM_PROGRESSIVE_SCAN
35 Записывает в Options.bWriteAlpha значение true
36 Записывает в Options.bIncludeAudio значение bIncludeAudio
38 Объявляет — TUniquePtr<FAppleProResEncoder> Encoder = MakeUnique<FAppleProResEncoder>(Options);
40 Объявляет — TUniquePtr<FProResWriter> OutWriter = MakeUnique<FProResWriter>();
41 Записывает в OutWriter->Writer значение MoveTemp(Encoder)
42 Записывает в OutWriter->FileName значение InFileName
44 Возвращает OutWriter
```

<a id="sym-431412"></a>

## UMoviePipelineAppleProResOutput::Initialize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.cpp, строка 47 · function

```
bool UMoviePipelineAppleProResOutput::Initialize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 47–57

```
49 Объявляет — FProResWriter* CodecWriter = static_cast<FProResWriter*>(InWriter);
50 Если (!CodecWriter->Writer->Initialize())
52   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to initialize Apple Pro Res Writer.")
53   Возвращает false
56 Возвращает true
```

<a id="sym-431413"></a>

## UMoviePipelineAppleProResOutput::WriteFrame_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.cpp, строка 59 · function

```
void UMoviePipelineAppleProResOutput::WriteFrame_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<MoviePipeline::FCompositePassInfo> && InCompositePasses)
```

AST · строки 59–104

```
61 Объявляет — FProResWriter* CodecWriter = static_cast<FProResWriter*>(InWriter);
62 Объявляет — FImagePixelDataPayload* PipelinePayload = InPixelData->GetPayload<FImagePixelDataPayload>();
65 Объявляет — TSharedPtr<FAppleProResEncoder::FTimecodePayload, ESPMode::ThreadSafe> ProResPayload = MakeShared<FAppleProResEncoder::FTimecodePayload, ESPMode::ThreadSafe>();
68 Записывает в ProResPayload->ReferenceFrameNumber значение PipelinePayload->SampleState.OutputState.SourceFrameNumber
71 Объявляет — const bool bConvertTosRGB = InWriter->bConvertToSrgb;
72 Объявляет — constexpr int32 TargetBitDepth = 16;
73 Объявляет — const TUniquePtr<FImagePixelData> QuantizedPixelData = UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(InPixelData, TargetBitDepth, ProResPayload, bConvertTosRGB);
76 Объявляет — TArray<FPixelPreProcessor> PixelPreProcessors;
77 Перебор — for (const MoviePipeline::FCompositePassInfo& CompositePass : InCompositePasses)
81   Выбор ветви — switch (QuantizedPixelData->GetType())
83     Ветка EImagePixelType::Color
84       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(CompositePass.PixelData->MoveImageDataToNew()))
85       Выходит из ближайшего цикла или switch — break;
86     Ветка EImagePixelType::Float16
87       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(CompositePass.PixelData->MoveImageDataToNew()))
88       Выходит из ближайшего цикла или switch — break;
89     Ветка EImagePixelType::Float32
90       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(CompositePass.PixelData->MoveImageDataToNew()))
91       Выходит из ближайшего цикла или switch — break;
96 Объявляет — FImagePixelData* PixelData = QuantizedPixelData.Get();
97 Перебор — for (const FPixelPreProcessor& PreProcessor : PixelPreProcessors)
100   Вызывает PreProcessor(PixelData)
103 Вызывает CodecWriter->Writer->WriteFrame(QuantizedPixelData.Get())
```

<a id="sym-431414"></a>

## UMoviePipelineAppleProResOutput::BeginFinalize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.cpp, строка 106 · function

```
void UMoviePipelineAppleProResOutput::BeginFinalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 106–156

```
108 Объявляет — const MoviePipeline::FAudioState& AudioData = GetPipeline()->GetAudioState();
109 Объявляет — FProResWriter* CodecWriter = static_cast<FProResWriter*>(InWriter);
112 Если (!CodecWriter->Writer)
114   Завершает вызов без значения
117 Если (!CodecWriter->Writer->IsInitialized())
119   Завершает вызов без значения
124 Если (!FApp::CanEverRenderAudio())
126   Завершает вызов без значения
129 Перебор — for (const TPair<int32, MovieRenderPipeline::IVideoCodecWriter::FLightweightSourceData>& SourceData : CodecWriter->LightweightSourceData)
131   Если (!AudioData.FinishedSegments.IsValidIndex(SourceData.Key))
133     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Invalid shot index was requested for audio data, skipping audio writes.")
134     Переходит к следующей итерации — continue;
138   Объявляет — const MoviePipeline::FAudioState::FAudioSegment& AudioSegment = AudioData.FinishedSegments[SourceData.Key];
143   Объявляет — const int32 NumFrames = SourceData.Value.SubmittedFrameCount;
147   Объявляет — const int32 SamplesPerFrame = AudioSegment.SampleRate * CodecWriter->Writer->GetOptions().FrameRate.AsInterval();
148   Объявляет — int32 ExpectedSampleCount = NumFrames * SamplesPerFrame * AudioSegment.NumChannels;
150   Записывает в ExpectedSampleCount значение FMath::Min(ExpectedSampleCount, AudioSegment.SegmentData.Num())
151   Объявляет — Audio::TSampleBuffer<int16> SampleBuffer = Audio::TSampleBuffer<int16>(AudioSegment.SegmentData.GetData(), ExpectedSampleCount, AudioSegment.NumChannels, AudioSegment.SampleRate);
153   Объявляет — const TArrayView<int16> SampleData = SampleBuffer.GetArrayView();
154   Вызывает CodecWriter->Writer->WriteAudioSample(SampleData)
```

<a id="sym-431415"></a>

## UMoviePipelineAppleProResOutput::Finalize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.cpp, строка 158 · function

```
void UMoviePipelineAppleProResOutput::Finalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 158–163

```
161 Объявляет — FProResWriter* CodecWriter = static_cast<FProResWriter*>(InWriter);
162 Вызывает CodecWriter->Writer->Finalize()
```

<a id="sym-431416"></a>

## UMoviePipelineAppleProResOutput::GetDisplayText

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.cpp, строка 166 · function

```
FText UMoviePipelineAppleProResOutput::GetDisplayText() const
```

AST · строки 166–182

```
169 Если (HasAnyFlags(RF_ArchetypeObject))
171   Возвращает NSLOCTEXT("MovieRenderPipeline", "AppleProRes_DisplayNameVariedBits", "Apple ProRes [10-12bit]")
174 Если (Codec == EAppleProResEncoderCodec::ProRes_4444XQ || Codec == EAppleProResEncoderCodec::ProRes_4444)
176   Возвращает NSLOCTEXT("MovieRenderPipeline", "AppleProRes_DisplayName12Bit", "Apple ProRes [12bit]")
178 Иначе
180   Возвращает NSLOCTEXT("MovieRenderPipeline", "AppleProRes_DisplayName10Bit", "Apple ProRes [10bit]")
```

<a id="sym-431417"></a>

## UMoviePipelineAppleProResOutput::UpdateTelemetry

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.cpp, строка 185 · function

```
void UMoviePipelineAppleProResOutput::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 185–189

```
187 Записывает в InTelemetry->bUsesProRes значение true
188 Обновляет InTelemetry->bMovieEncodesAudio операцией |= с bIncludeAudio
```

<a id="sym-431418"></a>

## UMoviePipelineAppleProResOutput::UMoviePipelineAppleProResOutput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 17 · function

```
UMoviePipelineAppleProResOutput::UMoviePipelineAppleProResOutput()
```

AST · строки 17–25

```
18 Инициализирует — : UMoviePipelineVideoOutputBase() , Codec(EAppleProResEncoderCodec::ProRes_4444XQ) , bDropFrameTimecode(false) , bIncludeAudio(true) , bOverrideMaximumEncodingThreads(false) , MaxNumberOfEncodingThreads(0)
24 Пустое тело функции.
```

<a id="sym-431419"></a>

## UMoviePipelineAppleProResOutput::Initialize_GameThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 29 · prototype

```
TUniquePtr<MovieRenderPipeline::IVideoCodecWriter> UMoviePipelineAppleProResOutput::Initialize_GameThread(const FString & InFileName,FIntPoint InResolution,EImagePixelType InPixelType,ERGBFormat InPixelFormat,uint8 InBitDepth,uint8 InNumChannels)
```

[Разбор связанной реализации](symbols-0432.md#sym-431411)

Комментарий исходника

```
UMoviePipelineVideoOutputBase Interface
```

<a id="sym-431420"></a>

## UMoviePipelineAppleProResOutput::Initialize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 30 · prototype

```
bool UMoviePipelineAppleProResOutput::Initialize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0432.md#sym-431412)

<a id="sym-431421"></a>

## UMoviePipelineAppleProResOutput::WriteFrame_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 31 · prototype

```
void UMoviePipelineAppleProResOutput::WriteFrame_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<MoviePipeline::FCompositePassInfo> && InCompositePasses)
```

[Разбор связанной реализации](symbols-0432.md#sym-431413)

<a id="sym-431422"></a>

## UMoviePipelineAppleProResOutput::BeginFinalize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 32 · prototype

```
void UMoviePipelineAppleProResOutput::BeginFinalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0432.md#sym-431414)

<a id="sym-431423"></a>

## UMoviePipelineAppleProResOutput::Finalize_EncodeThread

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 33 · prototype

```
void UMoviePipelineAppleProResOutput::Finalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0432.md#sym-431415)

<a id="sym-431424"></a>

## UMoviePipelineAppleProResOutput::GetFilenameExtension

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 34 · function

```
const TCHAR * UMoviePipelineAppleProResOutput::GetFilenameExtension() const
```

Возвращает результат TEXT с аргументами "mov". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("mov")
```

<a id="sym-431425"></a>

## UMoviePipelineAppleProResOutput::IsAudioSupported

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 35 · function

```
bool UMoviePipelineAppleProResOutput::IsAudioSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-431426"></a>

## UMoviePipelineAppleProResOutput::GetDisplayText

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 40 · prototype

```
FText UMoviePipelineAppleProResOutput::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431416)

<a id="sym-431427"></a>

## UMoviePipelineAppleProResOutput::UpdateTelemetry

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/MoviePipelineAppleProResOutput.h, строка 45 · prototype

```
void UMoviePipelineAppleProResOutput::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431417)

Комментарий исходника

```
UMoviePipelineSetting Interface
```

<a id="sym-431428"></a>

## ProResFileWriterAddEncoderSampleBufferToTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/ProResToolboxExtension.h, строка 10 · prototype

```
PR_EXPORT PRStatus ProResFileWriterAddEncoderSampleBufferToTrack(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,PREncoderRef encoder,PRTime timestamp)
```

[Разбор связанной реализации](symbols-0432.md#sym-431370)

Комментарий исходника

```
Implementated on Mac, to reuse internal CMSampleBuffer between PREncoder and ProResFileWriter
```

<a id="sym-431429"></a>

## WmfMediaAppleProResDecoder::IsSupported

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 22 · function

```
bool WmfMediaAppleProResDecoder::IsSupported(const GUID & InGuid)
```

AST · строки 22–30

```
24 Возвращает ((InGuid == DecoderGUID_AppleProRes_422_Proxy) || (InGuid == DecoderGUID_AppleProRes_422_LT) || (InGuid == DecoderGUID_AppleProRes_422) || (InGuid == DecoderGUID_AppleProRes_422_HQ) || (InGuid == DecoderGUID_AppleProRes_4444) || (InGuid == DecoderGUID_AppleProRes_4444_XQ))
```

<a id="sym-431430"></a>

## WmfMediaAppleProResDecoder::SetOutputFormat

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 32 · function

```
bool WmfMediaAppleProResDecoder::SetOutputFormat(const GUID & InGuid,GUID & OutVideoFormat)
```

AST · строки 32–48

```
34 Если ((InGuid == DecoderGUID_AppleProRes_422_Proxy) || (InGuid == DecoderGUID_AppleProRes_422_LT) || (InGuid == DecoderGUID_AppleProRes_422) || (InGuid == DecoderGUID_AppleProRes_422_HQ) || (InGuid == DecoderGUID_AppleProRes_4444) || (InGuid == DecoderGUID_AppleProRes_4444_XQ))
41   Записывает в OutVideoFormat значение MFVideoFormat_ARGB32
42   Возвращает true
44 Иначе
46   Возвращает false
```

<a id="sym-431431"></a>

## WmfMediaAppleProResDecoder::WmfMediaAppleProResDecoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 50 · function

```
WmfMediaAppleProResDecoder::WmfMediaAppleProResDecoder()
```

AST · строки 50–54

```
51 Инициализирует — : WmfMediaDecoder(), Decoder(nullptr)
53 Пустое тело функции.
```

<a id="sym-431432"></a>

## WmfMediaAppleProResDecoder::~WmfMediaAppleProResDecoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 57 · function

```
WmfMediaAppleProResDecoder::~WmfMediaAppleProResDecoder()
```

AST · строки 57–63

```
59 Если (Decoder)
61   Вызывает PRCloseDecoder(Decoder)
```

<a id="sym-431433"></a>

## WmfMediaAppleProResDecoder::QueryInterface

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 68 · function

```
HRESULT WmfMediaAppleProResDecoder::QueryInterface(REFIID riid,void ** ppv)
```

AST · строки 68–77

```
70 Объявляет — static const QITAB qit[] = { QITABENT(WmfMediaAppleProResDecoder, IMFTransform), { 0 } };
76 Возвращает QISearch(this, qit, riid, ppv)
```

<a id="sym-431434"></a>

## WmfMediaAppleProResDecoder::GetOutputAvailableType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 81 · function

```
HRESULT WmfMediaAppleProResDecoder::GetOutputAvailableType(DWORD dwOutputStreamID,DWORD dwTypeIndex,IMFMediaType ** ppType)
```

AST · строки 81–166

```
83 Если (ppType == NULL)
85   Возвращает E_INVALIDARG
88 Если (dwOutputStreamID != 0)
90   Возвращает MF_E_INVALIDSTREAMNUMBER
93 Если (dwTypeIndex != 0)
95   Возвращает MF_E_NO_MORE_TYPES
98 Объявляет — FScopeLock Lock(&CriticalSection);
100 Объявляет — HRESULT hr = S_OK;
102 Объявляет — TComPtr<IMFMediaType> TempOutputType;
104 Если (InputType == NULL)
106   Записывает в hr значение MF_E_TRANSFORM_TYPE_NOT_SET
109 Если (SUCCEEDED(hr))
111   Записывает в hr значение MFCreateMediaType(&TempOutputType)
114 Если (SUCCEEDED(hr))
116   Записывает в hr значение TempOutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video)
119 Если (SUCCEEDED(hr))
121   Вызывает TempOutputType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_Y416)
124 Если (SUCCEEDED(hr))
126   Записывает в hr значение TempOutputType->SetUINT32(MF_MT_FIXED_SIZE_SAMPLES, TRUE)
129 Если (SUCCEEDED(hr))
131   Записывает в hr значение TempOutputType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)
134 Если (SUCCEEDED(hr))
136   Записывает в hr значение TempOutputType->SetUINT32(MF_MT_SAMPLE_SIZE, OutputImageSize)
139 Если (SUCCEEDED(hr))
141   Записывает в hr значение MFSetAttributeSize(TempOutputType, MF_MT_FRAME_SIZE, ImageWidthInPixels, ImageHeightInPixels)
144 Если (SUCCEEDED(hr))
146   Записывает в hr значение MFSetAttributeRatio(TempOutputType, MF_MT_FRAME_RATE, FrameRate.Numerator, FrameRate.Denominator)
149 Если (SUCCEEDED(hr))
151   Записывает в hr значение TempOutputType->SetUINT32(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive)
154 Если (SUCCEEDED(hr))
156   Записывает в hr значение MFSetAttributeRatio(TempOutputType, MF_MT_PIXEL_ASPECT_RATIO, 1, 1)
159 Если (SUCCEEDED(hr))
161   Записывает в *ppType значение TempOutputType
162   Вызывает (*ppType)->AddRef()
165 Возвращает hr
```

<a id="sym-431435"></a>

## WmfMediaAppleProResDecoder::ProcessMessage

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 169 · function

```
HRESULT WmfMediaAppleProResDecoder::ProcessMessage(MFT_MESSAGE_TYPE eMessage,ULONG_PTR ulParam)
```

AST · строки 169–191

```
171 Объявляет — FScopeLock Lock(&CriticalSection);
173 Объявляет — HRESULT hr = S_OK;
175 Выбор ветви — switch (eMessage)
177   Ветка MFT_MESSAGE_COMMAND_FLUSH
178     Записывает в hr значение OnFlush()
179     Выходит из ближайшего цикла или switch — break;
181   Ветка MFT_MESSAGE_COMMAND_DRAIN
182   Ветка MFT_MESSAGE_NOTIFY_BEGIN_STREAMING
183     Записывает в hr значение OnDiscontinuity()
184     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Выходит из ближайшего цикла или switch — break;
190 Возвращает hr
```

<a id="sym-431436"></a>

## WmfMediaAppleProResDecoder::ProcessOutput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 194 · function

```
HRESULT WmfMediaAppleProResDecoder::ProcessOutput(DWORD dwFlags,DWORD cOutputBufferCount,MFT_OUTPUT_DATA_BUFFER * pOutputSamples,DWORD * pdwStatus)
```

AST · строки 194–248

```
196 Если (dwFlags != 0)
198   Возвращает E_INVALIDARG
201 Если (pOutputSamples == NULL || pdwStatus == NULL)
203   Возвращает E_POINTER
206 Если (cOutputBufferCount != 1)
208   Возвращает E_INVALIDARG
211 Если (OutputQueue.IsEmpty())
213   Возвращает MF_E_TRANSFORM_NEED_MORE_INPUT
216 Объявляет — FScopeLock Lock(&CriticalSection);
218 Объявляет — HRESULT hr = S_OK;
220 Если (SUCCEEDED(hr))
222   Объявляет — TComPtr<IMFSample> Sample;
224   Вызывает MFCreateSample(&Sample)
226   Записывает в pOutputSamples[0].pSample значение Sample.Get()
227   Вызывает Sample->AddRef()
230   Если (!MediaBuffer.IsValid())
232     Вызывает MFCreateMemoryBuffer(OutputImageSize, &MediaBuffer)
233     Вызывает MediaBuffer->SetCurrentLength(OutputImageSize)
236   Вызывает Sample->AddBuffer(MediaBuffer)
239 Если (SUCCEEDED(hr))
241   Записывает в hr значение InternalProcessOutput(pOutputSamples[0].pSample)
244 Записывает в pOutputSamples[0].dwStatus значение 0
245 Записывает в *pdwStatus значение 0
247 Возвращает hr
```

<a id="sym-431437"></a>

## WmfMediaAppleProResDecoder::IsExternalBufferSupported

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 250 · function

```
bool WmfMediaAppleProResDecoder::IsExternalBufferSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–253

```
252 Возвращает true
```

<a id="sym-431438"></a>

## WmfMediaAppleProResDecoder::InternalProcessOutput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 255 · function

```
HRESULT WmfMediaAppleProResDecoder::InternalProcessOutput(IMFSample * InSample)
```

AST · строки 255–295

```
257 Если (OutputQueue.IsEmpty())
259   Возвращает MF_E_TRANSFORM_NEED_MORE_INPUT
262 Объявляет — DataBuffer OuputDataBuffer;
263 Вызывает OutputQueue.Dequeue(OuputDataBuffer)
265 Объявляет — LONGLONG TimeStamp = OuputDataBuffer.TimeStamp;
267 Вызывает check(bIsExternalBufferEnabled)
270 Объявляет — TArray<uint8>* pExternalBuffer = AllocateExternalBuffer(TimeStamp, OuputDataBuffer.Color.Num());
271 Если (pExternalBuffer == nullptr)
273   Возвращает 0
277 Вызывает pExternalBuffer->SetNum(OuputDataBuffer.Color.Num())
278 Вызывает FMemory::Memcpy(pExternalBuffer->GetData(), OuputDataBuffer.Color.GetData(), OuputDataBuffer.Color.Num())
280 Вызывает InputQueue.Enqueue(MoveTemp(OuputDataBuffer))
282 Объявляет — HRESULT hr = InSample->SetUINT32(MFSampleExtension_CleanPoint, TRUE);
284 Если (SUCCEEDED(hr))
286   Записывает в hr значение InSample->SetSampleTime(TimeStamp)
289 Если (SUCCEEDED(hr))
291   Записывает в hr значение InSample->SetSampleDuration(SampleDuration)
294 Возвращает hr
```

<a id="sym-431439"></a>

## WmfMediaAppleProResDecoder::OnCheckInputType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 298 · function

```
HRESULT WmfMediaAppleProResDecoder::OnCheckInputType(IMFMediaType * InMediaType)
```

AST · строки 298–355

```
300 Объявляет — HRESULT hr = S_OK;
302 Если (InputType)
304   Объявляет — DWORD dwFlags = 0;
305   Если (S_OK == InputType->IsEqual(InMediaType, &dwFlags))
307     Возвращает S_OK
309   Иначе
311     Возвращает MF_E_INVALIDTYPE
315 Объявляет — GUID majortype = { 0 };
316 Объявляет — GUID subtype = { 0 };
317 Объявляет — UINT32 width = 0, height = 0;
318 Объявляет — MFRatio fps = { 0 };
320 Записывает в hr значение InMediaType->GetMajorType(&majortype)
322 Если (SUCCEEDED(hr))
324   Если (majortype != MFMediaType_Video)
326     Записывает в hr значение MF_E_INVALIDTYPE
330 Если (SUCCEEDED(hr))
332   Записывает в hr значение InMediaType->GetGUID(MF_MT_SUBTYPE, &subtype)
335 Если (SUCCEEDED(hr))
337   Если (!IsSupported(subtype))
339     Записывает в hr значение MF_E_INVALIDTYPE
344 Если (SUCCEEDED(hr))
346   Записывает в hr значение MFGetAttributeSize(InMediaType, MF_MT_FRAME_SIZE, &width, &height)
349 Если (SUCCEEDED(hr))
351   Записывает в hr значение MFGetAttributeRatio(InMediaType, MF_MT_FRAME_RATE, (UINT32*)&fps.Numerator, (UINT32*)&fps.Denominator)
354 Возвращает hr
```

<a id="sym-431440"></a>

## WmfMediaAppleProResDecoder::OnSetInputType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 358 · function

```
HRESULT WmfMediaAppleProResDecoder::OnSetInputType(IMFMediaType * InMediaType)
```

AST · строки 358–388

```
360 Объявляет — HRESULT hr = S_OK;
362 Записывает в hr значение MFGetAttributeSize(InMediaType, MF_MT_FRAME_SIZE, &ImageWidthInPixels, &ImageHeightInPixels)
364 Если (SUCCEEDED(hr))
366   Записывает в hr значение MFGetAttributeRatio(InMediaType, MF_MT_FRAME_RATE, (UINT32*)&FrameRate.Numerator, (UINT32*)&FrameRate.Denominator)
369 Если (SUCCEEDED(hr))
371   Записывает в hr значение MFFrameRateToAverageTimePerFrame( FrameRate.Numerator, FrameRate.Denominator, &SampleDuration )
378 Если (SUCCEEDED(hr))
380   Записывает в InputImageSize значение ImageWidthInPixels * ImageHeightInPixels * 8
381   Записывает в OutputImageSize значение ImageWidthInPixels * ImageHeightInPixels * 8
383   Записывает в InputType значение InMediaType
384   Вызывает InputType->AddRef()
387 Возвращает hr
```

<a id="sym-431441"></a>

## WmfMediaAppleProResDecoder::HasPendingOutput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 392 · function

```
bool WmfMediaAppleProResDecoder::HasPendingOutput() const
```

AST · строки 392–395

```
394 Возвращает !InputQueue.IsEmpty()
```

<a id="sym-431442"></a>

## WmfMediaAppleProResDecoder::InternalProcessInput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.cpp, строка 398 · function

```
HRESULT WmfMediaAppleProResDecoder::InternalProcessInput(LONGLONG InTimeStamp,BYTE * InData,DWORD InDataSize)
```

AST с фрагментами · строки 398–436

```
400 Вызывает check(InData)
402 Объявляет — DataBuffer InputDataBuffer;
404 Если (!InputQueue.IsEmpty())
406   Вызывает InputQueue.Dequeue(InputDataBuffer)
408 Иначе
410   Вызывает InputDataBuffer.Color.AddUninitialized(InputImageSize)
413 Если (Decoder == nullptr)
415   Записывает в Decoder значение PROpenDecoder(GetDefault<UAppleProResMediaSettings>()->NumberOfCPUDecodingThreads, nullptr)
418 Если (Decoder)
420   Объявляет — PRPixelBuffer DestinationBuffer;
421   Записывает в DestinationBuffer.baseAddr значение InputDataBuffer.Color.GetData()
422   Записывает в DestinationBuffer.format значение kPRFormat_y416
423   Записывает в DestinationBuffer.width значение ImageWidthInPixels
424   Записывает в DestinationBuffer.height значение ImageHeightInPixels
425   Записывает в DestinationBuffer.rowBytes значение ImageWidthInPixels * 8
427   Объявляет — int DecodedBytes = PRDecodeFrame(Decoder, InData, InDataSize, &DestinationBuffer, kPRFullSize, false);
429   Если (DecodedBytes >= 0)
431     Записывает в InputDataBuffer.TimeStamp значение InTimeStamp
432     Вызывает OutputQueue.Enqueue(MoveTemp(InputDataBuffer))
435 Возвращает S_OK
```

<a id="sym-431443"></a>

## WmfMediaAppleProResDecoder::WmfMediaAppleProResDecoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 19 · prototype

```
WmfMediaAppleProResDecoder::WmfMediaAppleProResDecoder()
```

[Разбор связанной реализации](symbols-0432.md#sym-431431)

<a id="sym-431444"></a>

## WmfMediaAppleProResDecoder::~WmfMediaAppleProResDecoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 20 · prototype

```
WmfMediaAppleProResDecoder::~WmfMediaAppleProResDecoder()
```

[Разбор связанной реализации](symbols-0432.md#sym-431432)

<a id="sym-431445"></a>

## WmfMediaAppleProResDecoder::QueryInterface

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 22 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaAppleProResDecoder::QueryInterface(REFIID iid,void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-431446"></a>

## WmfMediaAppleProResDecoder::GetOutputAvailableType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 23 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaAppleProResDecoder::GetOutputAvailableType(DWORD dwOutputStreamID,DWORD dwTypeIndex,IMFMediaType ** ppType)
```

Реализация для этой записи пока не установлена.

<a id="sym-431447"></a>

## WmfMediaAppleProResDecoder::ProcessMessage

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 24 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaAppleProResDecoder::ProcessMessage(MFT_MESSAGE_TYPE eMessage,ULONG_PTR ulParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-431448"></a>

## WmfMediaAppleProResDecoder::ProcessOutput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 25 · prototype

```
HRESULT STDMETHODCALLTYPE WmfMediaAppleProResDecoder::ProcessOutput(DWORD dwFlags,DWORD cOutputBufferCount,MFT_OUTPUT_DATA_BUFFER * pOutputSamples,DWORD * pdwStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-431449"></a>

## WmfMediaAppleProResDecoder::IsExternalBufferSupported

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 27 · prototype

```
bool WmfMediaAppleProResDecoder::IsExternalBufferSupported() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431437)

<a id="sym-431450"></a>

## WmfMediaAppleProResDecoder::IsSupported

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 31 · prototype

```
bool WmfMediaAppleProResDecoder::IsSupported(const GUID & InGuid)
```

[Разбор связанной реализации](symbols-0432.md#sym-431429)

<a id="sym-431451"></a>

## WmfMediaAppleProResDecoder::SetOutputFormat

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 32 · prototype

```
bool WmfMediaAppleProResDecoder::SetOutputFormat(const GUID & InGuid,GUID & OutVideoFormat)
```

[Разбор связанной реализации](symbols-0432.md#sym-431430)

<a id="sym-431452"></a>

## WmfMediaAppleProResDecoder::InternalProcessOutput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 36 · prototype

```
HRESULT WmfMediaAppleProResDecoder::InternalProcessOutput(IMFSample * InSample)
```

[Разбор связанной реализации](symbols-0432.md#sym-431438)

<a id="sym-431453"></a>

## WmfMediaAppleProResDecoder::InternalProcessInput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 37 · prototype

```
HRESULT WmfMediaAppleProResDecoder::InternalProcessInput(LONGLONG InTimeStamp,BYTE * InData,DWORD InDataSize)
```

[Разбор связанной реализации](symbols-0432.md#sym-431442)

<a id="sym-431454"></a>

## WmfMediaAppleProResDecoder::OnCheckInputType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 38 · prototype

```
HRESULT WmfMediaAppleProResDecoder::OnCheckInputType(IMFMediaType * InMediaType)
```

[Разбор связанной реализации](symbols-0432.md#sym-431439)

<a id="sym-431455"></a>

## WmfMediaAppleProResDecoder::OnSetInputType

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 39 · prototype

```
HRESULT WmfMediaAppleProResDecoder::OnSetInputType(IMFMediaType * InMediaType)
```

[Разбор связанной реализации](symbols-0432.md#sym-431440)

<a id="sym-431456"></a>

## WmfMediaAppleProResDecoder::HasPendingOutput

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Private/Windows/WmfMediaAppleProResDecoder.h, строка 41 · prototype

```
bool WmfMediaAppleProResDecoder::HasPendingOutput() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431441)

<a id="sym-431457"></a>

## FAppleProResEncoderOptions::FAppleProResEncoderOptions

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 63 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAppleProResEncoderOptions::FAppleProResEncoderOptions()
```

AST · строки 63–79

```
64 Инициализирует — : OutputFilename() , Width(0) , Height(0) , FrameRate(30, 1) , Codec(EAppleProResEncoderCodec::ProRes_422) , ColorPrimaries(EAppleProResEncoderColorPrimaries::CD_HDREC709) , bConvertToSrgb(true) , ScanMode(EAppleProResEncoderScanMode::IM_PROGRESSIVE_SCAN) , MaxNumberOfEncodingThreads(0) , bWriteAlpha(false) , bDropFrameTimecode(false) , FrameNumberOffset(0) , bIncludeAudio(true) , AudioSampleRate(48000) , AudioChannelCount(2)
79 Пустое тело функции.
```

<a id="sym-431458"></a>

## FAppleProResEncoderOptions::FAppleProResEncoderOptions

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 81 · prototype

```
FAppleProResEncoderOptions::FAppleProResEncoderOptions(FAppleProResEncoderOptions &)
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431459"></a>

## FAppleProResEncoderOptions::~FAppleProResEncoderOptions

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 82 · prototype

```
FAppleProResEncoderOptions::~FAppleProResEncoderOptions()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431460"></a>

## FAppleProResEncoderOptions::FAppleProResEncoderOptions

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 83 · prototype

```
FAppleProResEncoderOptions::FAppleProResEncoderOptions(const FAppleProResEncoderOptions &)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431461"></a>

## FAppleProResEncoderOptions::FAppleProResEncoderOptions

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 84 · prototype

```
FAppleProResEncoderOptions::FAppleProResEncoderOptions(FAppleProResEncoderOptions &&)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431462"></a>

## FAppleProResEncoderOptions::operator =

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 85 · prototype

```
FAppleProResEncoderOptions & FAppleProResEncoderOptions::operator =(const FAppleProResEncoderOptions &)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-431463"></a>

## FAppleProResEncoderOptions::operator =

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 86 · prototype

```
FAppleProResEncoderOptions & FAppleProResEncoderOptions::operator =(FAppleProResEncoderOptions &&)
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-431464"></a>

## FAppleProResEncoder::FAppleProResEncoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 145 · prototype

```
UE_API FAppleProResEncoder::FAppleProResEncoder(const FAppleProResEncoderOptions & InOptions)
```

[Разбор связанной реализации](symbols-0432.md#sym-431271)

<a id="sym-431465"></a>

## FAppleProResEncoder::~FAppleProResEncoder

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 146 · prototype

```
UE_API FAppleProResEncoder::~FAppleProResEncoder()
```

[Разбор связанной реализации](symbols-0432.md#sym-431272)

<a id="sym-431466"></a>

## FAppleProResEncoder::Initialize

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 149 · prototype

```
UE_API bool FAppleProResEncoder::Initialize()
```

[Разбор связанной реализации](symbols-0432.md#sym-431273)

Комментарий исходника

```
Call to initialize the Sink Writer. This must be done before attempting to write data to it.
```

<a id="sym-431467"></a>

## FAppleProResEncoder::Finalize

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 152 · prototype

```
UE_API void FAppleProResEncoder::Finalize()
```

[Разбор связанной реализации](symbols-0432.md#sym-431277)

Комментарий исходника

```
Finalize the video file and finish writing it to disk. Called by the destructor if not automatically called.
```

<a id="sym-431468"></a>

## FAppleProResEncoder::WriteFrame

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 155 · prototype

```
UE_API bool FAppleProResEncoder::WriteFrame(const FImagePixelData * InPixelData)
```

[Разбор связанной реализации](symbols-0432.md#sym-431279)

Комментарий исходника

```
Appends a new frame onto the output file.
```

<a id="sym-431469"></a>

## FAppleProResEncoder::WriteAudioSample

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 158 · prototype

```
UE_API bool FAppleProResEncoder::WriteAudioSample(const TArrayView<int16> & InAudioSamples)
```

[Разбор связанной реализации](symbols-0432.md#sym-431280)

Комментарий исходника

```
Appends a new audio sample onto the audio stream.
```

<a id="sym-431470"></a>

## FAppleProResEncoder::GetOptions

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 161 · prototype

```
UE_API const FAppleProResEncoderOptions & FAppleProResEncoder::GetOptions() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431281)

Комментарий исходника

```
Gets the options that the encoder was initialized with.
```

<a id="sym-431471"></a>

## FAppleProResEncoder::IsInitialized

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 163 · function

```
bool FAppleProResEncoder::IsInitialized() const
```

AST · строки 163–163

```
163 Возвращает bInitialized
```

<a id="sym-431472"></a>

## FAppleProResEncoder::InitializeVideoTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 166 · prototype

```
UE_API bool FAppleProResEncoder::InitializeVideoTrack()
```

[Разбор связанной реализации](symbols-0432.md#sym-431274)

<a id="sym-431473"></a>

## FAppleProResEncoder::InitializeTimecodeTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 167 · prototype

```
UE_API bool FAppleProResEncoder::InitializeTimecodeTrack()
```

[Разбор связанной реализации](symbols-0432.md#sym-431275)

<a id="sym-431474"></a>

## FAppleProResEncoder::InitializeAudioTrack

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 168 · prototype

```
UE_API bool FAppleProResEncoder::InitializeAudioTrack()
```

[Разбор связанной реализации](symbols-0432.md#sym-431276)

<a id="sym-431475"></a>

## FAppleProResEncoder::ReleaseAndClearResources

Plugins/Media/AppleProResMedia/Source/AppleProResMedia/Public/AppleProResEncoder/AppleProResEncoder.h, строка 169 · prototype

```
UE_API void FAppleProResEncoder::ReleaseAndClearResources()
```

[Разбор связанной реализации](symbols-0432.md#sym-431278)

<a id="sym-431476"></a>

## ProResFileReaderCreate

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 69 · prototype

```
PR_EXPORT PRStatus ProResFileReaderCreate(const char * utf8Path,ProResFileReaderRef * fileReaderOut)
```

Комментарий исходника

```
!
@function	ProResFileReaderCreate
@abstract	Given a valid utf8Path to a QuickTime file whose video format is ProRes, returns a retained ProResFileReaderRef.
The client must release the ProResFileReaderRef object when done.
```

<a id="sym-431477"></a>

## ProResFileReaderGetDuration

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 73 · prototype

```
PR_EXPORT PRTime ProResFileReaderGetDuration(ProResFileReaderRef fileReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431478"></a>

## ProResFileReaderGetTimescale

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 76 · prototype

```
PR_EXPORT PRTimeScale ProResFileReaderGetTimescale(ProResFileReaderRef fileReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431479"></a>

## ProResFileReaderGetMovieMatrix

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 79 · prototype

```
PR_EXPORT PRMatrix ProResFileReaderGetMovieMatrix(ProResFileReaderRef fileReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431480"></a>

## ProResFileReaderGetCreationTime

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 86 · prototype

```
PR_EXPORT uint64_t ProResFileReaderGetCreationTime(ProResFileReaderRef fileReader)
```

Комментарий исходника

```
!
@function	ProResFileReaderGetCreationTime
@abstract	The creation time stored in the media header subtracted by the seconds since January 1, 1904.
```

<a id="sym-431481"></a>

## ProResFileReaderGetPreferredRate

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 89 · prototype

```
PR_EXPORT float ProResFileReaderGetPreferredRate(ProResFileReaderRef fileReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431482"></a>

## ProResFileReaderGetPreferredVolume

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 92 · prototype

```
PR_EXPORT float ProResFileReaderGetPreferredVolume(ProResFileReaderRef fileReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431483"></a>

## ProResFileReaderCopyQuickTimeMetadataReader

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 101 · prototype

```
PR_EXPORT PRStatus ProResFileReaderCopyQuickTimeMetadataReader(ProResFileReaderRef fileReader,ProResMetadataReaderRef * qtMetadataReaderOut)
```

Комментарий исходника

```
!
@function   ProResFileReaderCopyQuickTimeMetadataReader
@abstract	Provides a retained ProResMetadataReader that represents the movie's 'mdta' atom.
If no metadata atom exists, returns kProResBaseObjectError_ValueNotAvailable.
@discussion The client must release the metadata reader when finished.
```

<a id="sym-431484"></a>

## ProResFileReaderCopyQuickTimeUserDataReader

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 111 · prototype

```
PR_EXPORT PRStatus ProResFileReaderCopyQuickTimeUserDataReader(ProResFileReaderRef fileReader,ProResMetadataReaderRef * qtUserDataReaderOut)
```

Комментарий исходника

```
!
@function   ProResFileReaderCopyQuickTimeUserDataReader
@abstract	Provides a retained ProResMetadataReader that represents the movie's 'udta' atom.
If no user data atom exists, returns kProResBaseObjectError_ValueNotAvailable.
@discussion The client must release the metadata reader when finished.
```

<a id="sym-431485"></a>

## ProResFileReaderGetTrackCount

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 119 · prototype

```
PR_EXPORT PRStatus ProResFileReaderGetTrackCount(ProResFileReaderRef fileReader,PRIndex * trackCountOut)
```

Комментарий исходника

```
!
@function	ProResFileReaderGetTrackCount
@abstract	Returns the number of tracks available.
```

<a id="sym-431486"></a>

## ProResFileReaderCopyTrackByIndex

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 130 · prototype

```
PR_EXPORT PRStatus ProResFileReaderCopyTrackByIndex(ProResFileReaderRef fileReader,PRIndex trackIndex,ProResTrackReaderRef * retainedTrackOut,PRMediaType * mediaTypeOut,PRPersistentTrackID * persistentTrackIDOut)
```

Комментарий исходника

```
!
@function	ProResFileReaderCopyTrackByIndex
@abstract	Given a zero-based track index, returns a retained ProResTrackReaderRef, mediaType, and ID for the track.
@discussion	A ProResTrackReaderRef object can be obtained for the specified track. The client must release
the object when done. Can also return the media type and persistent track ID number for the track.
Will return an error if the track index is out of bounds.
```

<a id="sym-431487"></a>

## ProResFileReaderCopyTrackByID

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 144 · prototype

```
PR_EXPORT PRStatus ProResFileReaderCopyTrackByID(ProResFileReaderRef fileReader,PRPersistentTrackID persistentTrackID,ProResTrackReaderRef * retainedTrackOut,PRMediaType * mediaTypeOut)
```

Комментарий исходника

```
!
@function	ProResFileReaderCopyTrackByID
@abstract	Given a persistent track ID, returns a retained ProResTrackReaderRef, and mediaType for the track.
@discussion	A ProResTrackReaderRef object can be obtained for the specified track. The client must release
the object when done. Can also return the media type for the track.
Will return an error if the track ID is unknown.
```

<a id="sym-431488"></a>

## ProResFileReaderCopyTrackByType

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 160 · prototype

```
PR_EXPORT PRStatus ProResFileReaderCopyTrackByType(ProResFileReaderRef fileReader,PRIndex trackIndex,PRMediaType mediaType,ProResTrackReaderRef * retainedTrackOut,PRPersistentTrackID * persistentTrackIDOut)
```

Комментарий исходника

```
!
@function	ProResFileReaderCopyTrackByType
@abstract	Given a media type and zero-based index, returns a retained ProResTrackReader and/or trackID for the
indexed track of the given type. In other words, if there are three video tracks and five total tracks,
trackIndexes of 0, 1, 2 are valid for kPRMediaType_Video and will return the first, second, and third
video tracks, respectively, regardless of whether they're interspersed with other non-video tracks.
@discussion	A ProResTrackReaderRef object can be obtained for the specified track. The client must release
the object when done. Can also return the media type for the track.
Will return an error if a track of the given type and index is not present.
```

<a id="sym-431489"></a>

## ProResTrackReaderCopyQuickTimeMetadataReader

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 173 · prototype

```
PR_EXPORT PRStatus ProResTrackReaderCopyQuickTimeMetadataReader(ProResTrackReaderRef trackReader,ProResMetadataReaderRef * qtMetadataReaderOut)
```

Комментарий исходника

```
!
@function   ProResTrackReaderCopyQuickTimeMetadataReader
@abstract	Provides a retained ProResMetadataReader that represents the 'mdta' atom in the track.
If no metadata atom exists, returns kProResBaseObjectError_ValueNotAvailable.
@discussion The client must release the metadata reader when finished.
```

<a id="sym-431490"></a>

## ProResTrackReaderCopyQuickTimeUserDataReader

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 183 · prototype

```
PR_EXPORT PRStatus ProResTrackReaderCopyQuickTimeUserDataReader(ProResTrackReaderRef trackReader,ProResMetadataReaderRef * qtUserDataReaderOut)
```

Комментарий исходника

```
!
@function   ProResTrackReaderCopyQuickTimeUserDataReader
@abstract	Provides a retained ProResMetadataReader that represents the 'udta' atom in the track.
If no user data atom exists, returns kProResBaseObjectError_ValueNotAvailable.
@discussion The client must release the metadata reader when finished.
```

<a id="sym-431491"></a>

## ProResTrackReaderCopyFormatDescription

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 192 · prototype

```
PR_EXPORT ProResFormatDescriptionRef ProResTrackReaderCopyFormatDescription(ProResTrackReaderRef trackReader)
```

Комментарий исходника

```
!
@function   ProResTrackReaderCopyFormatDescription
@result     The format description for the track.
@discussion	The client must release the format description when done.
```

<a id="sym-431492"></a>

## ProResTrackReaderGetTimescale

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 195 · prototype

```
PR_EXPORT PRTimeScale ProResTrackReaderGetTimescale(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431493"></a>

## ProResTrackReaderGetUneditedDuration

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 202 · prototype

```
PR_EXPORT PRTime ProResTrackReaderGetUneditedDuration(ProResTrackReaderRef trackReader)
```

Комментарий исходника

```
!
@function   ProResTrackReaderGetUneditedDuration
@result     The duration of the track, sans edits.
```

<a id="sym-431494"></a>

## ProResTrackReaderGetUneditedNumDataBytes

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 209 · prototype

```
PR_EXPORT int64_t ProResTrackReaderGetUneditedNumDataBytes(ProResTrackReaderRef trackReader)
```

Комментарий исходника

```
!
@function   ProResTrackReaderGetUneditedNumDataBytes
@result     The total number of sample bytes of the track, sans edits.
```

<a id="sym-431495"></a>

## ProResTrackReaderGetUneditedSampleCount

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 216 · prototype

```
PR_EXPORT int32_t ProResTrackReaderGetUneditedSampleCount(ProResTrackReaderRef trackReader)
```

Комментарий исходника

```
!
@function   ProResTrackReaderGetUneditedSampleCount
@result     The total number of samples in the track, sans edits.
```

<a id="sym-431496"></a>

## ProResTrackReaderIsTrackEnabled

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 223 · prototype

```
PR_EXPORT bool ProResTrackReaderIsTrackEnabled(ProResTrackReaderRef trackReader)
```

Комментарий исходника

```
!
@function   ProResTrackReaderIsTrackEnabled
@result     Indicates whether the track is enabled in the file.
```

<a id="sym-431497"></a>

## ProResTrackReaderGetLayer

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 230 · prototype

```
PR_EXPORT int16_t ProResTrackReaderGetLayer(ProResTrackReaderRef trackReader)
```

Комментарий исходника

```
!
@function   ProResTrackReaderGetLayer
@result     The visual layer of the track.
```

<a id="sym-431498"></a>

## ProResTrackReaderGetAlternateGroupID

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 238 · prototype

```
PR_EXPORT int16_t ProResTrackReaderGetAlternateGroupID(ProResTrackReaderRef trackReader)
```

Комментарий исходника

```
!
@function   ProResTrackReaderGetAlternateGroupID
@result     The ID of the alternate track group to which this track belongs.
A value of zero indicates the track is not a member of any alternate group.
```

<a id="sym-431499"></a>

## ProResTrackReaderTimecodeMustBeShown

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 245 · prototype

```
PR_EXPORT bool ProResTrackReaderTimecodeMustBeShown(ProResTrackReaderRef trackReader)
```

Комментарий исходника

```
!
@function   ProResTrackReaderTimecodeMustBeShown
@result     Indicates whether timecode is set to be displayed.
```

<a id="sym-431500"></a>

## ProResTrackReaderGetVolume

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 248 · prototype

```
PR_EXPORT float ProResTrackReaderGetVolume(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431501"></a>

## ProResTrackReaderGetDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 251 · prototype

```
PR_EXPORT PRSize ProResTrackReaderGetDimensions(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431502"></a>

## ProResTrackReaderHasCleanApertureDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 254 · prototype

```
PR_EXPORT bool ProResTrackReaderHasCleanApertureDimensions(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431503"></a>

## ProResTrackReaderGetCleanApertureDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 256 · prototype

```
PR_EXPORT PRSize ProResTrackReaderGetCleanApertureDimensions(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431504"></a>

## ProResTrackReaderHasProductionApertureDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 259 · prototype

```
PR_EXPORT bool ProResTrackReaderHasProductionApertureDimensions(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431505"></a>

## ProResTrackReaderGetProductionApertureDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 261 · prototype

```
PR_EXPORT PRSize ProResTrackReaderGetProductionApertureDimensions(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431506"></a>

## ProResTrackReaderHasEncodedPixelsDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 264 · prototype

```
PR_EXPORT bool ProResTrackReaderHasEncodedPixelsDimensions(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431507"></a>

## ProResTrackReaderGetEncodedPixelsDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 266 · prototype

```
PR_EXPORT PRSize ProResTrackReaderGetEncodedPixelsDimensions(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431508"></a>

## ProResTrackReaderGetMatrix

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 269 · prototype

```
PR_EXPORT PRMatrix ProResTrackReaderGetMatrix(ProResTrackReaderRef trackReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-431509"></a>

## ProResTrackReaderGetTrackInfo

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 281 · prototype

```
PR_EXPORT PRStatus ProResTrackReaderGetTrackInfo(ProResTrackReaderRef trackReader,PRPersistentTrackID * persistentTrackIDOut,PRMediaType * mediaTypeOut)
```

Комментарий исходника

```
!
@function	ProResTrackReaderGetTrackInfo
@abstract	Returns information about a media track.
@discussion	Track ID is used to uniquely identify the track within a ProResFileReader.

@param trackReader			The track reader.
@param persistentTrackIDOut	Return param for ID of the track.
@param mediaTypeOut			Return param for mediaType of the track.
```

<a id="sym-431510"></a>

## ProResTrackReaderCreateEditCursorAtTrackTime

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 308 · prototype

```
PR_EXPORT PRStatus ProResTrackReaderCreateEditCursorAtTrackTime(ProResTrackReaderRef trackReader,PRTime trackTime,ProResEditCursorRef * newCursorOut)
```

Комментарий исходника

```
!
@function	 ProResTrackReaderCreateEditCursorAtTrackTime
@abstract	 Creates a cursor object pointing to the edit segment at a given track time.
@discussion  The new cursor should point to the last edit segment with trackStart less than or equal to
trackTime, or, if there are no such edit segments, the first edit segment.
If there are no edit segments at all, it shall return kPREditCursorNoEditsErr.
The caller can detect the "beforeStart" and "afterEnd" cases by examining the edit segment
the returned cursor is positioned at:

if (trackTime < editSegment.trackStart)
beforeStart = true;
else if (trackTime >= (editSegment.trackStart + editSegment.trackDuration))
afterEnd = true;

Callers can use trackTimes kPRTimePositiveInfinity and kPRTimeNegativeInfinity to create cursors
at the first and last edit segments respectively.
@param	newCursorOut
Points to a ProResEditCursor to receive the new cursor.
The client is responsible for releasing the cursor by calling PRRelease when
it is done with it.
@result      Returns noErr in case of success.  Returns kPREditCursorNoEditsErr if there are no edit segments.
```

<a id="sym-431511"></a>

## ProResEditCursorCopy

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 324 · prototype

```
PR_EXPORT PRStatus ProResEditCursorCopy(ProResEditCursorRef cursor,ProResEditCursorRef * newCursorOut)
```

Комментарий исходника

```
!
@function	ProResEditCursorCopy
@abstract	Creates a cursor object identical to an existing cursor object.
@discussion Further manipulation of the new cursor shall not have any effect on the original cursor.
@param      cursor
The cursor to copy.
@param      newCursorOut
Points to a ProResEditCursor to receive the new cursor.
The client is responsible for releasing the new cursor by calling PRRelease when
it is done with it.
```

<a id="sym-431512"></a>

## ProResEditCursorStep

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 339 · prototype

```
PR_EXPORT PRStatus ProResEditCursorStep(ProResEditCursorRef cursor,int32_t stepCount)
```

Комментарий исходника

```
!
@function	ProResEditCursorStep
@abstract	Moves the cursor a given number of edit segments.
@discussion If the request would advance the cursor past the last edit segment or before the first edit seegment,
the cursor shall be set to point to that limiting edit segment and the method shall
return kPREditCursorHitEndErr.
@param      stepCount
The number of edit segments to move.
If positive, step forward this many edit segments.
If negative, step backward (-stepCount) edit segments.
```

<a id="sym-431513"></a>

## ProResEditCursorGetEditSegment

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 349 · prototype

```
PR_EXPORT PRStatus ProResEditCursorGetEditSegment(ProResEditCursorRef cursor,PRTimeMapping * editSegmentOut)
```

Комментарий исходника

```
!
@function	ProResEditCursorGetEditSegment
@abstract	Retrieves the edit segment pointed at by the cursor.
@discussion The end track time of one edit segment must exactly match the start track time of the next one;
there must not be gaps between edit segments on the track timeline.
```

<a id="sym-431514"></a>

## ProResTrackReaderCreateSampleCursorAtTimeStamp

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 372 · prototype

```
PR_EXPORT PRStatus ProResTrackReaderCreateSampleCursorAtTimeStamp(ProResTrackReaderRef trackReader,PRTime timeStamp,ProResSampleCursorRef * newCursorOut,bool * beforeStartOut,bool * afterEndOut)
```

Комментарий исходника

```
!
@function	ProResTrackReaderCreateSampleCursorAtTimeStamp
@abstract	Creates a cursor object pointing to the sample at a given timeStamp.
@discussion The new cursor should point to the last sample with time less than or equal to
timeStamp, or, if there are no such samples, the first sample.
@param  newCursorOut
Points to a ProResSampleCursor to receive the new cursor.
The client is responsible for releasing the cursor by calling PRRelease when
it is done with it.
@param  beforeStartOut
Points to a bool that will be set to true if timeStamp is before the
first sample, false otherwise.
The client should pass NULL if it is not interested in this information.
@param  afterEndOut
Points to a bool that will be set to true if timeStamp is after the
last sample, false otherwise.
The client should pass NULL if it is not interested in this information.
@result     Returns 0 in case of success.
```

<a id="sym-431515"></a>

## ProResTrackReaderCreateCursorAtFirstSample

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 388 · prototype

```
PR_EXPORT PRStatus ProResTrackReaderCreateCursorAtFirstSample(ProResTrackReaderRef trackReader,ProResSampleCursorRef * newCursorOut)
```

Комментарий исходника

```
!
@function	ProResTrackReaderCreateCursorAtFirstSample
@abstract	Creates a cursor object pointing to the first sample.
@param	newCursorOut
Points to a ProResSampleCursor to receive the new cursor.
The client is responsible for releasing the cursor by calling PRRelease when
it is done with it.
@result     Returns 0 in case of success.
```

<a id="sym-431516"></a>

## ProResTrackReaderCreateCursorAtLastSample

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 402 · prototype

```
PR_EXPORT PRStatus ProResTrackReaderCreateCursorAtLastSample(ProResTrackReaderRef trackReader,ProResSampleCursorRef * newCursorOut)
```

Комментарий исходника

```
!
@function	ProResTrackReaderCreateCursorAtLastSample
@abstract   Creates a cursor object pointing to the last sample.
@param	newCursorOut
Points to a ProResSampleCursor to receive the new cursor.
The client is responsible for releasing the cursor by calling PRRelease when
it is done with it.
@result
Returns 0 in case of success.
```

<a id="sym-431517"></a>

## ProResSampleCursorCopy

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 417 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorCopy(ProResSampleCursorRef cursor,ProResSampleCursorRef * newCursorOut)
```

Комментарий исходника

```
!
@function	ProResSampleCursorCopy
@abstract	Creates a cursor object identical to an existing cursor object.
@discussion Further manipulation of the new cursor shall not have any effect on the original cursor.
@param	cursor
The cursor to copy.
@param	newCursorOut
Points to a ProResSampleCursor to receive the new cursor.
The client is responsible for releasing the new cursor by calling PRRelease when
it is done with it.
```

<a id="sym-431518"></a>

## ProResSampleCursorStepAndReportStepsTaken

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 434 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorStepAndReportStepsTaken(ProResSampleCursorRef cursor,int64_t stepCount,int64_t * stepsTakenOut)
```

Комментарий исходника

```
!
@function	ProResSampleCursorStepAndReportStepsTaken
@abstract	Moves the cursor a given number of samples.
@discussion If the request would advance the cursor past the last sample or before the first sample,
the cursor shall be set to point to that limiting sample and, if stepsTakenOut is not NULL,
stepsTakenOut shall be set to the number of samples the cursor was able to move.
@param	stepCount
The number of samples to move.
If positive, step forward this many samples.
If negative, step backward (-stepCount) samples.
@param stepsTakenOut
A pointer to an int32_t to receive the count of steps taken. May be NULL.
```

<a id="sym-431519"></a>

## ProResSampleCursorStepByTime

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 448 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorStepByTime(ProResSampleCursorRef cursor,PRTime deltaTime)
```

Комментарий исходника

```
!
@function	ProResSampleCursorStepByTime
@abstract	Moves the cursor by a given deltaTime.
@discussion If the request would advance the cursor past the end of the last sample or before the first sample,
the cursor shall be set to point to that limiting sample and the method shall
return kProResSampleCursorHitEndErr.
@param	deltaTime
The cursor is moved to the sample at the current sample's time + deltaTime.
```

<a id="sym-431520"></a>

## ProResSampleCursorCompare

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 459 · prototype

```
PR_EXPORT PRComparisonResult ProResSampleCursorCompare(ProResSampleCursorRef cursor1,ProResSampleCursorRef cursor2)
```

Комментарий исходника

```
!
@function	ProResSampleCursorCompare
@abstract	Compares the relative positions of two cursor objects.
@discussion The two cursors must have been created by the same ProResTrackReader.
@result     kPRCompareLessThan, kPRCompareEqualTo or kPRCompareGreaterThan, depending whether
cursor1 points at a sample before, the same as, or after the sample pointed to by cursor2.
```

<a id="sym-431521"></a>

## ProResSampleCursorGetTimeStamp

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 467 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorGetTimeStamp(ProResSampleCursorRef cursor,PRTime * timeStampOut)
```

Комментарий исходника

```
!
@function	ProResSampleCursorGetTimeStamp
@abstract	Retrieves the time of the sample pointed at by the cursor.
```

<a id="sym-431522"></a>

## ProResSampleCursorGetDuration

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 475 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorGetDuration(ProResSampleCursorRef cursor,PRTime * durationOut)
```

Комментарий исходника

```
!
@function	ProResSampleCursorGetDuration
@abstract	Retrieves the duration of the sample pointed at by the cursor.
```

<a id="sym-431523"></a>

## ProResSampleCursorGetSampleLocation

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 489 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorGetSampleLocation(ProResSampleCursorRef cursor,int64_t * sampleOffsetOut,size_t * sampleSizeOut)
```

Комментарий исходника

```
!
@function	ProResSampleCursorGetSampleLocation
@abstract	Returns the location of the sample indicated by the cursor.
@param cursor
Indicates the sample in question.
@param sampleOffsetOut
Returns the starting file offset of the sample.  Pass NULL if you do not want this information.
@param sampleSizeOut
Returns the size of the sample.  Pass NULL if you do not want this information.
```

<a id="sym-431524"></a>

## ProResSampleCursorGetChunkDetails

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 514 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorGetChunkDetails(ProResSampleCursorRef cursor,int64_t * chunkOffsetOut,size_t * chunkSizeOut,int64_t * sampleCountOut,int64_t * sampleIndexOut,bool * allSameSizeOut,bool * allSameDurationOut)
```

Комментарий исходника

```
!
@function	ProResSampleCursorGetChunkDetails
@abstract	Returns information about the chunk holding the sample indicated by the cursor.
@param cursor
Indicates the sample in question.
@param chunkOffsetOut
Returns the offset of the sample's chunk within the file. May be NULL.
@param chunkSizeOut
Returns the byte length of the chunk. May be NULL. Will return 0 if there is no chunk associated with the sample.
@param sampleCountOut
Returns the number of samples in the chunk. May be NULL. Will return 0 if there is no chunk associated with the sample.
@param sampleIndexOut
Returns the offset in samples of cursor within the chunk. You could step back this many samples to position
the cursor at the start of the chunk. Subtract from *sampleCountOut to obtain number of samples to the end
of the chunk. May be NULL.
@param allSameSizeOut
Returns true if all samples in the chunk have same byte length. May be NULL.
@param allSameDurationOut
Returns true if all samples in the chunk have same duration. May be NULL.
```

<a id="sym-431525"></a>

## ProResSampleCursorCopyFormatDescription

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 533 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorCopyFormatDescription(ProResSampleCursorRef cursor,ProResFormatDescriptionRef * formatDescriptionOut)
```

Комментарий исходника

```
!
@function	ProResSampleCursorCopyFormatDescription
@abstract	Returns the format description for the sample indicated by the cursor.
@param cursor
Indicates the sample in question.
@param formatDescriptionOut
Points to a ProResFormatDescription to receive the format description.
This method retains the ProResFormatDescription on behalf of the client; the client should call PRRelease 
when it is done with the ProResFormatDescription.
```

<a id="sym-431526"></a>

## ProResSampleCursorReadSample

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 547 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorReadSample(ProResSampleCursorRef cursor,void * dataBuffer,size_t dataBufferLength)
```

Комментарий исходника

```
!
@function	ProResSampleCursorReadSample
@abstract	Reads a single sample indicated by the cursor.
@param cursor
Indicates the sample in question.
@param dataBuffer
Sample data will be copied into the dataBuffer provided it is allocated memory the size of a single sample.
@param dataBufferLength
dataBufferLength equal to the third parameter of the call to ProResSampleCursorGetSampleLocation() - sampleSizeOut.
```

<a id="sym-431527"></a>

## ProResSampleCursorReadChunk

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileReader.h, строка 562 · prototype

```
PR_EXPORT PRStatus ProResSampleCursorReadChunk(ProResSampleCursorRef cursor,void * dataBuffer,size_t dataBufferLength)
```

Комментарий исходника

```
!
@function	ProResSampleCursorReadChunk
@abstract	Reads the chunk indicated by the cursor.
@param cursor
Indicates the sample in question.
@param dataBuffer
Chunk data will be copied into the dataBuffer provided it is allocated memory the size of the chunk.
@param dataBufferLength
dataBufferLength equal to the third parameter of the call to ProResSampleCursorGetChunkDetails() - chunkSizeOut.
```

<a id="sym-431528"></a>

## ProResFileWriterGetTypeID

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 18 · prototype

```
PRTypeID ProResFileWriterGetTypeID(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-431529"></a>

## ProResFileWriterCreate

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 47 · prototype

```
PR_EXPORT PRStatus ProResFileWriterCreate(const char * destUTF8Path,ProResFileWriterRef * newAssetWriterOut)
```

Комментарий исходника

```
!
@function	ProResFileWriterCreateWithPath
@abstract	Creates a ProResFileWriter that writes to the provided path.
@discussion
Call ProResFileWriterAddTrack* to add tracks.
Call ProResFileWriterBeginSession (optional) to mark the timestamp corresponding to the beginning of the movie.
Call ProResFileWriterAddSampleBufferToTrack
Call ProResFileWriterIsTrackQueueAboveHighWaterLevel to determine if your sources should be throttled back.
Call ProResFileWriterEndSession (optional) to mark the timestamp corresponding to the end of the movie.
Call ProResFileWriterFinish to finish writing the movie file.
When you are done, call ProResFileWriterInvalidate to tear down the object
and PRRelease to release your retain on it.
```

<a id="sym-431530"></a>

## ProResFileWriterInvalidate

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 56 · prototype

```
PR_EXPORT PRStatus ProResFileWriterInvalidate(ProResFileWriterRef writer)
```

Комментарий исходника

```
!
@function	 ProResFileWriterInvalidate
@abstract	 Shuts down a file writer.
@discussion The file writer will do no more work after being invalidated.
```

<a id="sym-431531"></a>

## ProResFileWriterSetMovieTimescale

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 64 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetMovieTimescale(ProResFileWriterRef writer,PRTimeScale timescale)
```

Комментарий исходника

```
!
@function   ProResFileWriterSetMovieTimescale
@abstract	 Set a track's movie timescale.
@discussion This property may only be set before the header is written.
```

<a id="sym-431532"></a>

## ProResFileWriterGetMovieTimescale

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 68 · prototype

```
PR_EXPORT PRTimeScale ProResFileWriterGetMovieTimescale(ProResFileWriterRef writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-431533"></a>

## ProResFileWriterSetTrackMediaTimescale

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 78 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackMediaTimescale(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,PRTimeScale timescale)
```

Комментарий исходника

```
!
@function   ProResFileWriterSetTrackMediaTimescale
@abstract	 Set a track's media timescale.
@discussion
Note that sound tracks must match the audio sample rate.
This property may only be set before any samples are written for this track.
```

<a id="sym-431534"></a>

## ProResFileWriterGetTrackMediaTimescale

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 83 · prototype

```
PR_EXPORT PRTimeScale ProResFileWriterGetTrackMediaTimescale(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

Реализация для этой записи пока не установлена.

<a id="sym-431535"></a>

## ProResFileWriterSetTrackPreferredChunkSize

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 103 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackPreferredChunkSize(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,int32_t preferredChunkSize)
```

Комментарий исходника

```
!
@function	ProResFileWriterSetTrackPreferredChunkSize
@abstract	Set the preferred size for each chunk of sample data for a given track.
@discussion We recommend limiting the size of a video chunk to be smaller than 4 MiB for HD and 2 MiB for SD.

The PRGetCompressedFrameSize() call in ProResEncoder.h can be used to obtain the target compressed 
frame size in bytes for a given codec type and frame dimensions. For example, this call returns
917,504 bytes for ProRes 422 HQ at 1920x1080. At 29.97 fps, a 0.5-second chunk would then be 
15 frames * 917,504 bytes = 13.8 MB. Since this is larger than 4 MiB, a more appropriate chunk size 
would be floor(4*2^20 / 917504) = 4 frames per chunk.

Audio should be written in chunks of 0.5 second duration or longer.

Both the preferred chunk size and the preferred chunk duration are active at once.
A chunk ends after either limit is reached or crossed.
```

<a id="sym-431536"></a>

## ProResFileWriterGetTrackPreferredChunkSize

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 108 · prototype

```
PR_EXPORT int32_t ProResFileWriterGetTrackPreferredChunkSize(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

Реализация для этой записи пока не установлена.

<a id="sym-431537"></a>

## ProResFileWriterSetTrackPreferredChunkDuration

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 124 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackPreferredChunkDuration(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,PRTime preferredChunkDuration)
```

Комментарий исходника

```
!
@function	ProResFileWriterSetTrackPreferredChunkDuration
@abstract	Set the preferred duration for each chunk of sample data for a given track.
@discussion A chunk contains one or more samples. The total duration of the samples is no greater than
this preferred chunk duration, or the duration of a single sample if the sample's duration
is greater than this preferred chunk duration.
Both the preferred chunk size and the preferred chunk duration are active at once.
A chunk ends after either limit is reached or crossed.

By default, video tracks are set to ~0.5 seconds - PRTimeMake(501, 1000); all others are set
to one second - PRTimeMake(1, 1).
```

<a id="sym-431538"></a>

## ProResFileWriterGetTrackPreferredChunkDuration

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 129 · prototype

```
PR_EXPORT PRTime ProResFileWriterGetTrackPreferredChunkDuration(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

Реализация для этой записи пока не установлена.

<a id="sym-431539"></a>

## ProResFileWriterAddTrack

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 141 · prototype

```
PR_EXPORT PRStatus ProResFileWriterAddTrack(ProResFileWriterRef writer,PRMediaType mediaType,PRPersistentTrackID * writerTrackIDOut)
```

Комментарий исходника

```
!
@function	ProResFileWriterAddTrack
@abstract	Configures the file writer to add an additional track.
@discussion
Returns a PRPersistentTrackID that should be used to identify the track in subsequent calls.
By default, track visual properties such as width and height are derived from
the first added sample.
```

<a id="sym-431540"></a>

## ProResFileWriterSetTrackPreferredChunkAlignment

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 152 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackPreferredChunkAlignment(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,int32_t preferredChunkAlignment)
```

Комментарий исходника

```
!
@function   ProResFileWriterSetTrackPreferredChunkAlignment
@abstract	The preferred boundary for chunk alignment in bytes.
By default, this is set to 4096 bytes for video tracks and 512 bytes for audio tracks.
All other tracks are set to 0 bytes.
```

<a id="sym-431541"></a>

## ProResFileWriterGetTrackPreferredChunkAlignment

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 157 · prototype

```
PR_EXPORT int32_t ProResFileWriterGetTrackPreferredChunkAlignment(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

Реализация для этой записи пока не установлена.

<a id="sym-431542"></a>

## ProResFileWriterSetTrackDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 166 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackDimensions(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,PRSize dimensions)
```

Комментарий исходника

```
!
@function   ProResFileWriterSetTrackDimensions
@abstract	Identifies the track dimensions of a track header.
@discussion This property can only be set before the header is written.
```

<a id="sym-431543"></a>

## ProResFileWriterGetTrackDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 171 · prototype

```
PR_EXPORT PRStatus ProResFileWriterGetTrackDimensions(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,PRSize * trackDimensionsOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-431544"></a>

## ProResFileWriterSetTrackInterleavingAdvance

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 182 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackInterleavingAdvance(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,PRTime interleavingAdvance)
```

Комментарий исходника

```
!
@function   ProResFileWriterSetTrackInterleavingAdvance
@abstract	An additional duration that this track should be written ahead of other tracks, when interleaving.
@discussion By default, this is 1.0 seconds for audio tracks and zero for other tracks.
This property may only be set before any samples are written.
```

<a id="sym-431545"></a>

## ProResFileWriterGetTrackInterleavingAdvance

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 187 · prototype

```
PR_EXPORT PRTime ProResFileWriterGetTrackInterleavingAdvance(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

Реализация для этой записи пока не установлена.

<a id="sym-431546"></a>

## ProResFileWriterSetTrackShouldInterleave

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 196 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackShouldInterleave(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,bool interleaveTrack)
```

Комментарий исходника

```
!
@function   ProResFileWriterSetTrackShouldInterleave
@abstract	Specifies whether the track should be interleaved.
@discussion This is true by default for all tracks except timecode tracks.
```

<a id="sym-431547"></a>

## ProResFileWriterGetTrackShouldInterleave

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 201 · prototype

```
PR_EXPORT bool ProResFileWriterGetTrackShouldInterleave(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

Реализация для этой записи пока не установлена.

<a id="sym-431548"></a>

## ProResFileWriterSetTrackReferences

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 212 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackReferences(ProResFileWriterRef writer,PRPersistentTrackID * trackIDs,PRIndex numTrackIDs)
```

Комментарий исходника

```
!
@function	ProResFileWriterSetTrackReferences
@abstract	Specify a video trackID to reference a timecode trackID.
@discussion	Each array alternates referencing PRPersistentTrackIDs and referenced PRPersistentTrackIDs.
For example, an array [A,B,C,D] indicates that track A references track B and track C references track D.
If there are no track references, trackIDs may be NULL.
```

<a id="sym-431549"></a>

## ProResFileWriterGetTrackReferences

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 223 · prototype

```
PR_EXPORT PRStatus ProResFileWriterGetTrackReferences(ProResFileWriterRef writer,PRPersistentTrackID * trackIDsOut,PRIndex * numTrackIDsOut)
```

Комментарий исходника

```
!
@function	ProResFileWriterGetTrackReferences
@discussion	First call ProResFileWriterGetTrackReferences(writer, NULL, &numTrackIDs), then use numTrackIDs for
trackIDs = malloc(numTrackIDs * sizeof(PRPersistentTrackID), then call
ProResFileWriterGetTrackReferences(writer, trackIDs, NULL) a second time to get the trackIDs array.
```

<a id="sym-431550"></a>

## ProResFileWriterCopyQuickTimeMetadataWriter

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 232 · prototype

```
PR_EXPORT PRStatus ProResFileWriterCopyQuickTimeMetadataWriter(ProResFileWriterRef writer,ProResMetadataWriterRef * qtMetadataWriterOut)
```

Комментарий исходника

```
!
@function   ProResFileWriterCopyQuickTimeMetadataWriter
@abstract	Metadata writer for adding QuickTime metadata using ProResMetadataWriterRef's routines.
@discussion	Metadata items added to the writer will be written to the resulting QuickTime movie at the movie level.
```

<a id="sym-431551"></a>

## ProResFileWriterCopyQuickTimeUserDataWriter

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 240 · prototype

```
PR_EXPORT PRStatus ProResFileWriterCopyQuickTimeUserDataWriter(ProResFileWriterRef writer,ProResMetadataWriterRef * qtUserDataWriterOut)
```

Комментарий исходника

```
!
@function   ProResFileWriterCopyQuickTimeUserDataWriter
@abstract	Metadata writer for adding QuickTime User Data using ProResMetadataWriterRef's routines.
@discussion	Metadata items added to the writer will be written to the resulting QuickTime movie at the movie level.
```

<a id="sym-431552"></a>

## ProResFileWriterCopyTrackQuickTimeMetadataWriter

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 249 · prototype

```
PR_EXPORT PRStatus ProResFileWriterCopyTrackQuickTimeMetadataWriter(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,ProResMetadataWriterRef * qtMetadataWriterOut)
```

Комментарий исходника

```
!
@function   ProResFileWriterCopyTrackQuickTimeMetadataWriter
@abstract	Metadata writer for adding QuickTime metadata to a particular track using ProResMetadataWriterRef's
routines.
@discussion	Metadata items added to the writer will be written to the resulting QuickTime movie at the track level.
```

<a id="sym-431553"></a>

## ProResFileWriterCopyTrackQuickTimeUserDataWriter

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 259 · prototype

```
PR_EXPORT PRStatus ProResFileWriterCopyTrackQuickTimeUserDataWriter(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,ProResMetadataWriterRef * qtUserDataWriterOut)
```

Комментарий исходника

```
!
@function   ProResFileWriterCopyTrackQuickTimeUserDataWriter
@abstract	Metadata writer for adding QuickTime User Data to a particular track using ProResMetadataWriterRef's
routines.
@discussion	Metadata items added to the writer will be written to the resulting QuickTime movie at the track level.
```

<a id="sym-431554"></a>

## ProResFileWriterBeginSession

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 286 · prototype

```
PR_EXPORT PRStatus ProResFileWriterBeginSession(ProResFileWriterRef writer,PRTime sessionStartTime)
```

Комментарий исходника

```
!
@function	ProResFileWriterBeginSession
@abstract	Begins a sample-adding session.
@discussion
Sequences of samples added via ProResFileWriterAddSampleBufferToTrack are considered
to fall within "sample-adding sessions".  You may call ProResFileWriterBeginSession
to begin one of these sessions.

Each session has a start time which defines the mapping from the timeline of source 
samples onto the file's timeline. The first session begins at movie time 0,
so a sample added with timestamp T will be played at movie time (T-sessionStartTime).
Samples with timestamps before sessionStartTime will still be added to the media but will
be edited out of the movie. If the earliest sample buffer in a track is later than
sessionStartTime, an empty edit will be inserted to preserve synchronization between
tracks.

It is mandatory to call ProResFileWriterBeginSession;
if ProResFileWriterAddSampleBufferToTrack is called without a prior call to
ProResFileWriterBeginSession, it will be an error.

It is an error to call ProResFileWriterBeginSession twice in a row without calling
ProResFileWriterEndSession in between.
```

<a id="sym-431555"></a>

## ProResFileWriterAddSampleBufferToTrack

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 345 · prototype

```
PR_EXPORT PRStatus ProResFileWriterAddSampleBufferToTrack(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,void * dataBuffer,size_t dataBufferLength,const PRSampleBufferDeallocator * deallocator,ProResFormatDescriptionRef formatDescription,int64_t numSamples,int64_t numSampleTimingEntries,const PRSampleTimingInfo * sampleTimingArray,int64_t numSampleSizeEntries,const size_t * sampleSizeArray)
```

Комментарий исходника

```
!
@function	ProResFileWriterAddSampleBufferToTrack
@abstract	Appends one or many samples to a track.
@discussion
The file writer may retain the sample data and write data at a later time
in order to improve chunking or interleaving.
If one track gets too far ahead of the others, the file writer may flush that
track's samples to the output file regardless of the interleaving period.

Where applicable, sample descriptions are saved based on sample buffer format descriptions.

Samples will be stored in the order that they are provided to
ProResFileWriterAddSampleBufferToTrack.

Calls to add sample buffers must be preceded by a call to ProResFileWriterBeginSession().
```

<a id="sym-431556"></a>

## ProResFileWriterAddAudioSampleBufferToTrack

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 392 · prototype

```
PR_EXPORT PRStatus ProResFileWriterAddAudioSampleBufferToTrack(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID,void * dataBuffer,size_t dataBufferLength,const PRSampleBufferDeallocator * deallocator,ProResFormatDescriptionRef formatDescription,int64_t numSamples,PRTime timeStamp)
```

Комментарий исходника

```
!
@function	ProResFileWriterAddAudioSampleBufferToTrack
@abstract	Appends one or many audio samples to a track.
@discussion
The file writer may retain the sample data and write data at a later time
in order to improve chunking or interleaving.
If one track gets too far ahead of the others, the file writer may flush that
track's samples to the output file regardless of the interleaving period.

Where applicable, sample descriptions are saved based on sample buffer format descriptions.

Samples will be stored in the order that they are provided to
ProResFileWriterAddAudioSampleBufferToTrack.
```

<a id="sym-431557"></a>

## ProResFileWriterIsTrackQueueAboveHighWaterLevel

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 424 · prototype

```
PR_EXPORT bool ProResFileWriterIsTrackQueueAboveHighWaterLevel(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

Комментарий исходника

```
!
@function   ProResFileWriterIsTrackQueueAboveHighWaterLevel
@abstract   A client may use this call to govern sample buffer creation (ie, if the queue is greater
than the high water level, stop until the queue is below a low water level).
High water level is set to ~ 2 seconds of data.

This is generally used in conjunction with ProResFileWriterTrackQueueNowBelowLowWaterLevelCallback.

@discussion It's OK if the client doesn't pay attention to water levels; it just means interleaving isn't guaranteed.
Note that this method's return value may change from true to false asynchronously as I/O catches up.
```

<a id="sym-431558"></a>

## ProResFileWriterMarkEndOfDataForTrack

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 433 · prototype

```
PR_EXPORT PRStatus ProResFileWriterMarkEndOfDataForTrack(ProResFileWriterRef writer,PRPersistentTrackID writerTrackID)
```

Комментарий исходника

```
! 
@function	ProResFileWriterMarkEndOfDataForTrack
@abstract   Can't add more sample buffers to a track after calling this.
@discussion Once called, writer will no longer wait for this track in interleaving loop.
```

<a id="sym-431559"></a>

## ProResFileWriterEndSession

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 463 · prototype

```
PR_EXPORT PRStatus ProResFileWriterEndSession(ProResFileWriterRef writer,PRTime sessionEndTime)
```

Комментарий исходника

```
!
@function	ProResFileWriterEndSession
@abstract	Concludes a sample-adding session.
@discussion
You may call ProResFileWriterEndSession to complete a session you began by
calling ProResFileWriterBeginSession.

The sessionEndTime defines the moment on the timeline of source samples at which
the session ends.

Each sessionStartTime...sessionEndTime pair corresponds to a period of movie time 
into which the session's samples are inserted. Samples with later timestamps will 
be still be added to the media but will be edited out of the movie.

So if the first session has duration D1 = sessionEndTime - sessionStartTime,
it will be inserted into the movie at movie time 0 through D1; the second session
would be inserted into the movie at movie time D1 through D1+D2, etc.

It is legal to have a session with no samples; this will cause creation of an
empty edit of the prescribed duration.

It is an error to call ProResFileWriterEndSession without a matching prior call to
ProResFileWriterBeginSession.
Following a call to ProResFileWriterEndSession, it is an error to call
ProResFileWriterAddSampleBufferToTrack without first calling ProResFileWriterBeginSession.
```

<a id="sym-431560"></a>

## ProResFileWriterFinish

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 474 · prototype

```
PR_EXPORT PRStatus ProResFileWriterFinish(ProResFileWriterRef writer)
```

Комментарий исходника

```
!
@function	 ProResFileWriterFinish
@abstract	 Finishes writing.
@discussion  After calling ProResFileWriterFinish, watch for ProResFileWriterCompletedCallback 
and ProResFileWriterFailedCallback to know when the writing is done. Only one will be dispatched.
If this function returns an error, no callback will be invoked.
```

<a id="sym-431561"></a>

## ProResFileWriterSetWriterFailedCallback

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 486 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetWriterFailedCallback(ProResFileWriterRef fileWriter,ProResFileWriterFailedCallback callback,const void * refcon)
```

Комментарий исходника

```
!
@function	ProResFileWriterSetWriterFailedCallback
@abstract	This callback will be invoked if an error occurs during the file writing process.
```

<a id="sym-431562"></a>

## ProResFileWriterSetWriterCompletedCallback

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 499 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetWriterCompletedCallback(ProResFileWriterRef fileWriter,ProResFileWriterCompletedCallback callback,const void * refcon)
```

Комментарий исходника

```
!
@function	ProResFileWriterSetWriterCompletedCallback
@abstract	This callback will be invoked if the file writing completed successfully.
```

<a id="sym-431563"></a>

## ProResFileWriterSetTrackQueueNowBelowLowWaterLevelCallback

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 523 · prototype

```
PR_EXPORT PRStatus ProResFileWriterSetTrackQueueNowBelowLowWaterLevelCallback(ProResFileWriterRef fileWriter,ProResFileWriterTrackQueueNowBelowLowWaterLevelCallback callback,const void * refcon)
```

Комментарий исходника

```
!
@function	ProResFileWriterSetTrackQueueNowBelowLowWaterLevelCallback
@abstract	This callback will be invoked if any of the file writer's tracks fall below the low water level. 
High water level for each track's sample buffer queue is ~ 2 seconds; low water is ~ 1 second.
@discussion A common way to use this when adding sample buffers from other threads:
- Create a semaphore - ProResSemaphoreCreate(0, 1) and use it as the refcon for the callback.
- After each call to add a video sample to ProResFileWriterAddSampleBufferToTrack(), call
ProResFileWriterIsTrackQueueAboveHighWaterLevel() on the video track. If the video track is above 
the high water level, check to see if all audio tracks are also above the high water level.
- If all tracks are above high water, use the semaphore to wait - ProResSemaphoreWaitRelative(semaphore, 120 * 1000 * 1000).
- When this callback is invoked, signal the semaphore - ProResSemaphoreSignal(semaphore) - in order
to wake up and continue adding samples.
- Destroy the semaphore when writing has finished - ProResSemaphoreDestroy(semaphore)
```

<a id="sym-431564"></a>

## ProResSemaphoreCreate

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 530 · prototype

```
PR_EXPORT ProResSemaphoreRef ProResSemaphoreCreate(int32_t initialValue,int32_t maxValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-431565"></a>

## ProResSemaphoreDestroy

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 531 · prototype

```
PR_EXPORT PRStatus ProResSemaphoreDestroy(ProResSemaphoreRef inSemaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-431566"></a>

## ProResSemaphoreSignal

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 532 · prototype

```
PR_EXPORT PRStatus ProResSemaphoreSignal(ProResSemaphoreRef inSemaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-431567"></a>

## ProResSemaphoreWaitRelative

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFileWriter.h, строка 533 · prototype

```
PR_EXPORT PRStatus ProResSemaphoreWaitRelative(ProResSemaphoreRef inSemaphore,int64_t timeoutInNanoseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-431568"></a>

## ProResFormatDescriptionGetMediaType

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 40 · prototype

```
PR_EXPORT PRMediaType ProResFormatDescriptionGetMediaType(ProResFormatDescriptionRef desc)
```

Комментарий исходника

```
!
@function	ProResFormatDescriptionGetMediaType
@abstract	Returns the media type of a ProResFormatDescription.
@discussion	For example, returns kPRMediaType_Audio for a description of an audio stream.
@result		The media type of the ProResFormatDescription.
```

<a id="sym-431569"></a>

## ProResFormatDescriptionGetMediaSubType

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 52 · prototype

```
PR_EXPORT uint32_t ProResFormatDescriptionGetMediaSubType(ProResFormatDescriptionRef desc)
```

Комментарий исходника

```
!
@function	ProResFormatDescriptionGetMediaSubType
@abstract	Returns the media subtype of a ProResFormatDescription.
@discussion	The media subtype is defined in a media-specific way.
For audio streams, the media subtype is the asbd.mFormatID.
For video streams, the media subtype is the video codec type.
If a particular type of media stream does not have subtypes, this API may return 0.
@result		The media subtype of the ProResFormatDescription.
```

<a id="sym-431570"></a>

## ProResAudioFormatDescriptionCreate

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 68 · prototype

```
PR_EXPORT PRStatus ProResAudioFormatDescriptionCreate(const AudioStreamBasicDescription * asbd,size_t layoutSize,const AudioChannelLayout * layout,ProResAudioFormatDescriptionRef * outDesc)
```

Комментарий исходника

```
!
@function	ProResAudioFormatDescriptionCreate
@abstract	Creates a format description for an audio media stream.
@discussion	The ASBD is required; the channel layout is optional. The caller owns the
returned ProResFormatDescription, and must release it when done with it. The ASBD and
channel layout are copied. The caller can deallocate them or re-use them after making this call.
```

<a id="sym-431571"></a>

## ProResAudioFormatDescriptionGetStreamBasicDescription

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 81 · prototype

```
PR_EXPORT const AudioStreamBasicDescription * ProResAudioFormatDescriptionGetStreamBasicDescription(ProResAudioFormatDescriptionRef desc)
```

Комментарий исходника

```
!
@function	ProResAudioFormatDescriptionGetStreamBasicDescription
@abstract	Returns a read-only pointer to the AudioStreamBasicDescription inside an audio ProResFormatDescription.
@discussion	See ProResTypes.h for the definition of AudioStreamBasicDescription.
This API is specific to audio format descriptions, and will return NULL if
used with a non-audio format descriptions.
```

<a id="sym-431572"></a>

## ProResAudioFormatDescriptionGetChannelLayout

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 94 · prototype

```
PR_EXPORT const AudioChannelLayout * ProResAudioFormatDescriptionGetChannelLayout(ProResAudioFormatDescriptionRef desc,size_t * layoutSize)
```

Комментарий исходника

```
!
@function	ProResAudioFormatDescriptionGetChannelLayout
@abstract	Returns a read-only pointer to (and size of) the AudioChannelLayout inside an audio ProResFormatDescription.
@discussion	See ProResTypes.h for the definition of AudioChannelLayout.
AudioChannelLayouts are optional; this API will return NULL if
one does not exist. This API is specific to audio format
descriptions, and will return NULL if called with a non-audio
format description.
@result		A read-only pointer to the AudioChannelLayout inside the audio format description.
```

<a id="sym-431573"></a>

## ProResVideoFormatDescriptionGetFormatName

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 116 · prototype

```
PR_EXPORT const char * ProResVideoFormatDescriptionGetFormatName(ProResVideoFormatDescriptionRef desc,size_t * formatNameSizeOut)
```

Комментарий исходника

```
!
@function	 ProResVideoFormatDescriptionGetFormatName
@abstract	 Returns a pointer to a NULL-terminated string of size formatNameSizeOut (formatNameSizeOut does not include the NULL character).
```

<a id="sym-431574"></a>

## ProResVideoFormatDescriptionGetDepth

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 120 · prototype

```
PR_EXPORT int32_t ProResVideoFormatDescriptionGetDepth(ProResVideoFormatDescriptionRef desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-431575"></a>

## ProResVideoFormatDescriptionGetDimensions

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 128 · prototype

```
PR_EXPORT PRVideoDimensions ProResVideoFormatDescriptionGetDimensions(ProResVideoFormatDescriptionRef desc)
```

Комментарий исходника

```
!
@function	ProResVideoFormatDescriptionGetDimensions
@abstract	Returns the dimensions (in encoded pixels)
@discussion	This does not take into account pixel aspect ratio or clean aperture tags.
```

<a id="sym-431576"></a>

## ProResVideoFormatDescriptionGetCleanAperture

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 137 · prototype

```
PR_EXPORT PRRect ProResVideoFormatDescriptionGetCleanAperture(ProResVideoFormatDescriptionRef videoDesc,bool originIsAtTopLeft)
```

Комментарий исходника

```
!
@function	ProResVideoFormatDescriptionGetCleanAperture
@abstract	Returns the clean aperture.
@discussion The clean aperture is a rectangle that defines the portion of the encoded pixel dimensions
that represents image data valid for display.
```

<a id="sym-431577"></a>

## ProResVideoFormatDescriptionGetCleanApertureData

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 166 · prototype

```
PR_EXPORT PRStatus ProResVideoFormatDescriptionGetCleanApertureData(ProResVideoFormatDescriptionRef desc,PRCleanApertureDataRational * dataOut)
```

Комментарий исходника

```
!
@function	ProResVideoFormatDescriptionGetCleanApertureData
@abstract	Returns the raw clean aperture rational data (if available).
```

<a id="sym-431578"></a>

## ProResVideoFormatDescriptionGetFieldCount

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 175 · prototype

```
PR_EXPORT uint32_t ProResVideoFormatDescriptionGetFieldCount(ProResVideoFormatDescriptionRef desc)
```

Комментарий исходника

```
@function	ProResVideoFormatDescriptionGetFieldCount
@abstract	For progressive material, fieldCount = 1; interlaced material, fieldCount = 2;
```

<a id="sym-431579"></a>

## ProResVideoFormatDescriptionGetFieldDetail

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 188 · prototype

```
PR_EXPORT ProResFormatDescriptionFieldDetail ProResVideoFormatDescriptionGetFieldDetail(ProResVideoFormatDescriptionRef desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-431580"></a>

## ProResVideoFormatDescriptionGetPixelAspectRatio

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 191 · prototype

```
PR_EXPORT PRStatus ProResVideoFormatDescriptionGetPixelAspectRatio(ProResVideoFormatDescriptionRef desc,uint32_t * horizontalSpacingOut,uint32_t * verticalSpacingOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-431581"></a>

## ProResVideoFormatDescriptionGetColorPrimaries

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 204 · prototype

```
PR_EXPORT PRStatus ProResVideoFormatDescriptionGetColorPrimaries(ProResVideoFormatDescriptionRef desc,ProResFormatDescriptionColorPrimaries * colorPrimariesOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-431582"></a>

## ProResVideoFormatDescriptionGetTransferFunction

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 215 · prototype

```
PR_EXPORT PRStatus ProResVideoFormatDescriptionGetTransferFunction(ProResVideoFormatDescriptionRef desc,ProResFormatDescriptionTransferFunction * transferFunctionOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-431583"></a>

## ProResVideoFormatDescriptionGetYCbCrMatrix

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 230 · prototype

```
PR_EXPORT PRStatus ProResVideoFormatDescriptionGetYCbCrMatrix(ProResVideoFormatDescriptionRef desc,ProResFormatDescriptionYCbCrMatrix * matrixOut)
```

Комментарий исходника

```
!
@function	ProResVideoFormatDescriptionGetYCbCrMatrix
@abstract	Describes the color matrix for YCbCr->RGB
```

<a id="sym-431584"></a>

## ProResVideoFormatDescriptionGetGammaLevel

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 239 · prototype

```
PR_EXPORT PRStatus ProResVideoFormatDescriptionGetGammaLevel(ProResVideoFormatDescriptionRef desc,double * gammaLevelOut)
```

Комментарий исходника

```
!
@function	ProResVideoFormatDescriptionGetGammaLevel
@abstract	Used in absence of (or ignorance of) a valid ProResFormatDescriptionTransferFunction returned
by ProResVideoFormatDescriptionGetTransferFunction
```

<a id="sym-431585"></a>

## ProResVideoFormatDescriptionCreate

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 249 · prototype

```
PR_EXPORT PRStatus ProResVideoFormatDescriptionCreate(PRVideoCodecType codecType,PRVideoDimensions dimensions,int32_t depth,uint32_t fieldCount,ProResFormatDescriptionFieldDetail fieldDetail,ProResFormatDescriptionColorPrimaries colorPrimaries,ProResFormatDescriptionTransferFunction transferFunction,ProResFormatDescriptionYCbCrMatrix matrix,uint32_t paspHorizontalSpacing,uint32_t paspVerticalSpacing,const PRCleanApertureDataRational * clapData,bool hasGammaLevel,double gammaLevel,ProResVideoFormatDescriptionRef * outDesc)
```

Комментарий исходника

```
!
@function	ProResVideoFormatDescriptionCreate
@abstract	Creates a format description for a video media stream.
@discussion	The caller owns the returned ProResFormatDescription, and must release it when done with it.
All input parameters are copied. The caller can deallocate them or re-use them after making this call.
```

<a id="sym-431586"></a>

## ProResTimecodeFormatDescriptionGetFrameDuration

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 338 · prototype

```
PR_EXPORT PRTime ProResTimecodeFormatDescriptionGetFrameDuration(ProResTimecodeFormatDescriptionRef desc)
```

Комментарий исходника

```
!
@function	ProResTimecodeFormatDescriptionGetFrameDuration
@abstract	Returns the duration of each frame (eg. 100/2997)
```

<a id="sym-431587"></a>

## ProResTimecodeFormatDescriptionGetFrameQuanta

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 345 · prototype

```
PR_EXPORT uint32_t ProResTimecodeFormatDescriptionGetFrameQuanta(ProResTimecodeFormatDescriptionRef desc)
```

Комментарий исходника

```
!
@function	ProResTimecodeFormatDescriptionGetFrameQuanta
@abstract	Returns the frames/sec for timecode (eg. 30) OR frames/tick for counter mode
```

<a id="sym-431588"></a>

## ProResTimecodeFormatDescriptionGetTimecodeFlags

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 352 · prototype

```
PR_EXPORT uint32_t ProResTimecodeFormatDescriptionGetTimecodeFlags(ProResTimecodeFormatDescriptionRef desc)
```

Комментарий исходника

```
!
@function	ProResTimecodeFormatDescriptionGetTimecodeFlags
@abstract	Returns the flags for kProResTimecodeFlag_*
```

<a id="sym-431589"></a>

## ProResTimecodeFormatDescriptionGetSourceReferenceName

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 361 · prototype

```
PR_EXPORT const char * ProResTimecodeFormatDescriptionGetSourceReferenceName(ProResTimecodeFormatDescriptionRef desc,size_t * sourceReferenceNameSizeOut,int16_t * languageCodeOut)
```

Комментарий исходника

```
!
@function	ProResTimecodeFormatDescriptionGetSourceReferenceName
@abstract	Returns a pointer to a NULL-terminated string of size sourceReferenceNameSizeOut
(sourceReferenceNameSizeOut does not include the NULL character).
This string corresponds to the 'name' entry in the timecode description's user data atom.
```

<a id="sym-431590"></a>

## ProResTimecodeFormatDescriptionCreate

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResFormatDescription.h, строка 372 · prototype

```
PR_EXPORT PRStatus ProResTimecodeFormatDescriptionCreate(PRTime frameDuration,uint32_t frameQuanta,uint32_t tcFlags,const char * sourceReferenceName,size_t sourceReferenceNameSize,int16_t languageCode,ProResTimecodeFormatDescriptionRef * outDesc)
```

Комментарий исходника

```
!
@function	ProResTimecodeFormatDescriptionCreate
@abstract	Creates a format description for a timecode media.
@discussion	The caller owns the returned ProResFormatDescription, and must release it when done with it. All input parameters
are copied (the extensions are deep-copied).  The caller can deallocate them or re-use them after making this call.
```

<a id="sym-431591"></a>

## ProResMetadataReaderGetFormat

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataReader.h, строка 75 · prototype

```
PR_EXPORT ProResMetadataFormat ProResMetadataReaderGetFormat(ProResMetadataReaderRef metadataReader)
```

Комментарий исходника

```
!
@function			ProResMetadataReaderGetFormat
@abstract			Returns the format of the data represented by the metadata reader (e.g., QuickTime metadata
vs. QuickTime user data).
```

<a id="sym-431592"></a>

## ProResMetadataReaderCopyValue

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataReader.h, строка 145 · prototype

```
PR_EXPORT PRStatus ProResMetadataReaderCopyValue(ProResMetadataReaderRef reader,const ProResMetadataKeyFormat keyFormat,const uint8_t * key,ProResMetadataDataType * valueDataTypeOut,void * valueBuffer,PRIndex * valueSizeOut)
```

Комментарий исходника

```
!
@function			ProResMetadataReaderCopyValue
@abstract			Copy the value of an item with the given key.
@discussion		This is the simple high level API that can be used to retrieve the value
with the given key.

Common usage sample (doesn't cover all cases; only for illustrative purposes):

status = ProResMetadataReaderCopyValue(reader,
kProResMetadataKeyFormatLong,
key,
&valueDataType,
NULL,
&valueSize);
if (valueDataType == kProResQuickTimeMetadataTypeBinary) {
uint8_t *data = malloc(valueSize);
status = ProResMetadataReaderCopyValue(reader,
kProResMetadataKeyFormatLong,
key,
NULL,
data,
NULL);
}
else if (valueDataType == kProResQuickTimeMetadataTypeSignedIntegerBE
&& valueSize == 4) {
int32_t number;
status = ProResMetadataReaderCopyValue(reader,
kProResMetadataKeyFormatLong,
key,
NULL,
&number,
NULL);
}
else if (valueDataType == kProResQuickTimeMetadataTypeUTF16BE) {
valueSize += 2; // add 2 bytes for NULL character padding, otherwise
// ProResMetadataReaderCopyValue will return
// kProResMetadataReaderError_InsufficientValueBufferSize
uint8_t *utf16str = malloc(valueSize);
status = ProResMetadataReaderCopyValue(reader,
kProResMetadataKeyFormatLong,
key,
NULL,
&utf16str,
NULL);
}
else if (valueDataType == kProResQuickTimeMetadataTypeUTF8 ||
valueDataType == kProResQuickTimeMetadataTypeMacEncodedText) {
valueSize += 1; // add 1 byte for NULL character padding, otherwise
// ProResMetadataReaderCopyValue will return
// kProResMetadataReaderError_InsufficientValueBufferSize
uint8_t *string = malloc(valueSize);
status = ProResMetadataReaderCopyValue(reader,
kProResMetadataKeyFormatLong,
key,
NULL,
&string,
NULL);
}
}

@param	reader				 The metadata reader.
@param keyFormat			 The format of key.
@param	key					 The key. If the keyFormat is kProResMetadataKeyFormatLong, the C string
must be NULL terminated.
@param	valueDataTypeOut	 The data type of the value. Can be NULL.
@param	valueBuffer			 Copies the value to this pointer. Can be NULL.
@param	valueSizeOut		 The size in bytes that valueBuffer's data must be. Can be NULL.
```

<a id="sym-431593"></a>

## ProResMetadataReaderCopyLocale

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataReader.h, строка 160 · prototype

```
PR_EXPORT PRStatus ProResMetadataReaderCopyLocale(ProResMetadataReaderRef reader,const uint8_t * key,uint16_t * countryIndicatorOut,uint16_t * languageIndicatorOut)
```

Комментарий исходника

```
!
@function		ProResMetadataReaderCopyLocale
@abstract		Copy the locale information of an item with the given key.
This is only applicable to QuickTime metadata, _not_ user data.
@discussion		If status != 0, this information is unavailable or not applicable.
@param			countryIndicatorOut	 The country indicator, e.g., 0 (default), GB, CA, FR, DE.
@param			languageIndicatorOut The language indicator, e.g. 0 (default), eng, fra, deu.
```

<a id="sym-431594"></a>

## ProResMetadataReaderCopyLanguageCode

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataReader.h, строка 171 · prototype

```
PR_EXPORT PRStatus ProResMetadataReaderCopyLanguageCode(ProResMetadataReaderRef reader,const uint8_t * key,uint16_t * languageCode)
```

Комментарий исходника

```
!
@function		ProResMetadataReaderCopyLanguageCode
@abstract		Copy the language code of an item with the given key.
This is only applicable to QuickTime user data, _not_ metadata.
@discussion		If status != 0, this information is unavailable or not applicable.
```

<a id="sym-431595"></a>

## ProResMetadataReaderHasKey

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataReader.h, строка 198 · prototype

```
PR_EXPORT bool ProResMetadataReaderHasKey(ProResMetadataReaderRef reader,const ProResMetadataKeyFormat keyFormat,const uint8_t * key)
```

Комментарий исходника

```
!
@function			ProResMetadataReaderHasKey
@abstract			Returns a bool value that indicates whether the given key
is currently in the container.

Common usage:

uint32_t key = kProResUserDataShortKey_CreationDate;
bool hasKey = ProResMetadataReaderHasKey(reader,
kProResMetadataKeyFormatShort,
(const uint8_t *)&key);

- or -

bool hasKey = ProResMetadataReaderHasKey(reader,
kProResMetadataKeyFormatLong,
(const uint8_t *)kProResQuickTimeMetadataKey_Author);

@param	reader		The metadata reader.
@param keyFormat	The format of key.
@param	key			The key. If the keyFormat is kProResMetadataKeyFormatLong, the C string
must be NULL terminated.
```

<a id="sym-431596"></a>

## ProResMetadataReaderGetKeyCount

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataReader.h, строка 208 · prototype

```
PR_EXPORT PRIndex ProResMetadataReaderGetKeyCount(ProResMetadataReaderRef reader)
```

Комментарий исходника

```
!
@function			ProResMetadataReaderGetKeyCount
@abstract			Returns the total number of all keys in the container.

@param	reader		The metadata reader.
```

<a id="sym-431597"></a>

## ProResMetadataReaderCopyKeyAtIndex

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataReader.h, строка 250 · prototype

```
PR_EXPORT PRStatus ProResMetadataReaderCopyKeyAtIndex(ProResMetadataReaderRef reader,PRIndex keyIndex,ProResMetadataKeyFormat * keyFormatOut,uint8_t * keyBuffer,PRIndex * keySizeOut)
```

Комментарий исходника

```
!
@function			ProResMetadataReaderCopyKeyAtIndex
@abstract			Returns the key at the given key index.

Common usage:

PRIndex keyCount = ProResMetadataReaderGetKeyCount(metadataReader);
for (PRIndex ii = 0; ii < keyCount && status == 0; ii++) {
ProResMetadataKeyFormat keyFormat;
PRIndex keySize;
status = ProResMetadataReaderCopyKeyAtIndex(metadataReader,
ii,
&keyFormat,
NULL,
&keySize);
if (status == 0) {
if (keyFormat == kProResMetadataKeyFormatLong)
keySize += 1; // add a byte for the NULL character
uint8_t *key = malloc(keySize);
status = ProResMetadataReaderCopyKeyAtIndex(metadataReader,
ii,
NULL,
key,
NULL);
if (status == 0) {
// use ProResMetadatareaderCopyValue sample code above.
}
}
}

@param	reader		 The metadata reader.
@param	keyIndex	 The position of the key in the key list.
@param keyFormatOut keyOut's format (short or long). Can be NULL.
@param	keyBuffer	 Copies the key to this pointer. Can be NULL.
@param keySizeOut	 The size in bytes that keyBuffer's data must be. Can be NULL.
If the keyFormat is kProResMetadataKeyFormatShort, this will be 4.
If the keyFormat is kProResMetadataKeyFormatLong, this will be the
equivalent of calling strlen(key); the keySize does not reflect
the trailing NULL character of the C string (see above).
```

<a id="sym-431598"></a>

## ProResMetadataWriterGetFormat

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataWriter.h, строка 63 · prototype

```
PR_EXPORT ProResMetadataFormat ProResMetadataWriterGetFormat(ProResMetadataWriterRef writer)
```

Комментарий исходника

```
!
@function			ProResMetadataWriterGetFormat
@abstract			Returns the format of the data represented by the metadata writer (e.g.,
QuickTime metadata vs. QuickTime user data).
```

<a id="sym-431599"></a>

## ProResMetadataWriterAddItem

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataWriter.h, строка 112 · prototype

```
PR_EXPORT PRStatus ProResMetadataWriterAddItem(ProResMetadataWriterRef writer,const ProResMetadataKeyFormat keyFormat,const uint8_t * key,ProResMetadataDataType valueDataType,void * valueBuffer,PRIndex valueSize,uint16_t * countryIndicator,uint16_t * languageIndicator,uint16_t * languageCode)
```

Комментарий исходника

```
!
@function			ProResMetadataWriterAddItem
@abstract			Adds a new item to the metadata container.

Common usage:

ProResMetadataDataType valueDataType = kProResQuickTimeMetadataType32BitSignedInteger;
int32_t value = 1984;
PRIndex valueSize = sizeof(int32_t);

status = ProResMetadataWriterAddItem(writer,
kProResMetadataKeyFormatLong, 
(const uint8_t *)kProResQuickTimeMetadataKey_Author,
kProResQuickTimeMetadataType32BitSignedInteger, 
&value, 
valueSize);

- or -

uint32_t key = kProResUserDataShortKey_Description;
ProResMetadataDataType valueDataType = kProResQuickTimeUserDataTypeUTF8;
const char* value = "foo";
PRIndex valueSize = 3;

status = ProResMetadataWriterAddItem(writer, 
kProResMetadataKeyFormatShort,
(const uint8_t *)&key, 
valueDataType, 
value, 
valueSize);

@param	writer		The metadata writer.
@param keyFormat	The format of key.
@param	key			The key. If the keyFormat is kProResMetadataKeyFormatLong, the C string
must be NULL terminated.
@param	value		The data type of the value. Cannot be NULL.
@param	valueBuffer	"valueSize" bytes are copied from the valueBuffer pointer. Cannot be NULL.
valueBuffer may be freed after call.
@param	valueSize	The size in bytes to copy from valueBuffer. Cannot be NULL.
Do not add padding for C strings.
@param countryIndicator  The country indicator, e.g., 0 (default), GB, CA, FR, DE. Can be NULL.
Only applies to QuickTime metadata.
@param languageIndicator The language indicator, e.g. 0 (default), eng, fra, deu. Can be NULL.
Only applies to QuickTime metadata.
@param languageCode	  The language code, e.g. 0 (English), 1 (French), 32768 (Unspecified). Can be NULL.
Only applies to QuickTime user data.
```

<a id="sym-431600"></a>

## ProResMetadataWriterHasKey

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResMetadataWriter.h, строка 145 · prototype

```
PR_EXPORT bool ProResMetadataWriterHasKey(ProResMetadataWriterRef writer,const ProResMetadataKeyFormat keyFormat,const uint8_t * key)
```

Комментарий исходника

```
!
@function			ProResMetadataWriterHasKey
@abstract			Returns a bool value that indicates whether the given key
is currently in the container.

Common usage:

uint32_t key = kProResUserDataShortKey_CreationDate;
bool hasKey = ProResMetadataWriterHasKey(writer,
kProResMetadataKeyFormatShort,
(const uint8_t *)&key);

- or -

bool hasKey = ProResMetadataWriterHasKey(writer,
kProResMetadataKeyFormatLong,
(const uint8_t *)kProResQuickTimeMetadataKey_Author);

@param	writer		The metadata writer.
@param keyFormat	The format of key.
@param	key			The key. If the keyFormat is kProResMetadataKeyFormatLong, the C string
must be NULL terminated.
```

<a id="sym-431601"></a>

## PRTimeMake

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTime.h, строка 183 · prototype

```
PR_EXPORT PRTime PRTimeMake(int64_t value,int32_t timescale)
```

Реализация для этой записи пока не установлена.

<a id="sym-431602"></a>

## PRTimeConvertScale

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTime.h, строка 221 · prototype

```
PR_EXPORT PRTime PRTimeConvertScale(PRTime time,int32_t newTimescale,PRTimeRoundingMethod method)
```

Реализация для этой записи пока не установлена.

<a id="sym-431603"></a>

## PRTimeAdd

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTime.h, строка 264 · prototype

```
PR_EXPORT PRTime PRTimeAdd(PRTime addend1,PRTime addend2)
```

Реализация для этой записи пока не установлена.

<a id="sym-431604"></a>

## PRTimeSubtract

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTime.h, строка 308 · prototype

```
PR_EXPORT PRTime PRTimeSubtract(PRTime minuend,PRTime subtrahend)
```

Реализация для этой записи пока не установлена.

<a id="sym-431605"></a>

## PRTimeCompare

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTime.h, строка 337 · prototype

```
PR_EXPORT int32_t PRTimeCompare(PRTime time1,PRTime time2)
```

Реализация для этой записи пока не установлена.

<a id="sym-431606"></a>

## PRTimeGetSeconds

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTime.h, строка 363 · prototype

```
PR_EXPORT double PRTimeGetSeconds(PRTime time)
```

Реализация для этой записи пока не установлена.

<a id="sym-431607"></a>

## PRRetain

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTypes.h, строка 52 · prototype

```
PR_EXPORT PRTypeRef PRRetain(PRTypeRef type)
```

Комментарий исходника

```
!
@function	 PRRetain
@abstract	 Retains a PRType object.
@param      type	The PRType object to retain. This value must not be NULL.
@result     The input value, type.
@discussion You should retain a PRType object when you receive it from elsewhere (that is, you did not create or copy it)
and you want it to persist. If you retain a PRType object you are responsible for releasing it.
```

<a id="sym-431608"></a>

## PRGetRetainCount

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTypes.h, строка 62 · prototype

```
PR_EXPORT PRIndex PRGetRetainCount(PRTypeRef type)
```

Комментарий исходника

```
!
@function	 PRGetRetainCount
@abstract	 Returns the reference count of a PRType object.
@param      type	The PRType object to examine.
@result     A number representing the reference count of type.
@discussion You increment the reference count using the PRRetain function, and decrement the reference count using the
PRRelease function. This function may useful for debugging memory leaks. You normally do not use this function otherwise.
```

<a id="sym-431609"></a>

## PRRelease

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTypes.h, строка 72 · prototype

```
PR_EXPORT void PRRelease(PRTypeRef type)
```

Комментарий исходника

```
!
@function	 PRRelease
@abstract	 Releases a PRType object.
@param      type	A PRType object to release. This value must not be NULL.
@discussion If the retain count of type becomes zero the memory allocated to the object is deallocated and the object is 
destroyed. If you create, copy, or explicitly retain (see the PRRetain function) a PRType object, you are 
responsible for releasing it when you no longer need it.
```

<a id="sym-431610"></a>

## PRRectMake

Plugins/Media/AppleProResMedia/Source/ThirdParty/ProResToolbox/include/ProResTypes.h, строка 144 · prototype

```
PR_EXPORT PRRect PRRectMake(PRFloat x,PRFloat y,PRFloat width,PRFloat height)
```

Реализация для этой записи пока не установлена.

<a id="sym-431611"></a>

## UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::FLinearTimecodeAudioCaptureCustomTimeStepImplementation

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 19 · function

```
UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::FLinearTimecodeAudioCaptureCustomTimeStepImplementation(UAudioCaptureTimecodeProvider * InOwner)
```

AST · строки 19–25

```
20 Инициализирует — : bWarnedAboutTheInvalidAudioChannel(false) , bFrameRateReach0Counter(0) , Owner(InOwner) , bStopRequested(false)
24 Пустое тело функции.
```

<a id="sym-431612"></a>

## UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::~FLinearTimecodeAudioCaptureCustomTimeStepImplementation

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 27 · function

```
UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::~FLinearTimecodeAudioCaptureCustomTimeStepImplementation()
```

AST · строки 27–32

```
29 Записывает в bStopRequested значение true
30 Вызывает AudioCapture.StopStream()
31 Вызывает AudioCapture.CloseStream()
```

<a id="sym-431613"></a>

## UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::Init

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 34 · function

```
bool UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::Init()
```

AST · строки 34–74

```
38 Объявляет — const int32 NumberCaptureFrames = 64;
40 Объявляет — Audio::FOnAudioCaptureFunction OnCapture = [this](const void* AudioData, int32 NumFrames, int32 NumChannels, int32 SampleRate, double StreamTime, bool bOverFlow) { OnAudioCapture((const float*)AudioData, NumFrames, NumChannels, StreamTime, bOverFlow); };
45 Объявляет — Audio::FAudioCaptureDeviceParams Params = Audio::FAudioCaptureDeviceParams();
47 Если (!AudioCapture.OpenAudioCaptureStream(Params, MoveTemp(OnCapture), NumberCaptureFrames))
49   Вызывает UE_LOGF(LogAudioCaptureTimecodeProvider, Error, "Can't open the default capture stream for %ls.", *Owner->GetName())
50   Возвращает false
55 Объявляет — constexpr int32 MinFps = 20;
56 Объявляет — constexpr int32 MaxFps = 34;
57 Объявляет — constexpr int32 NumLtcBits = 80;
58 Объявляет — constexpr int32 NumLtcHalfBits = NumLtcBits * 2;
59 Записывает в TimecodeDecoder.MinSamplesPerEdge значение AudioCapture.GetSampleRate() / (MaxFps * NumLtcHalfBits)
60 Записывает в TimecodeDecoder.MaxSamplesPerEdge значение AudioCapture.GetSampleRate() / (MinFps * NumLtcBits)
63 Вызывает check(AudioCapture.IsStreamOpen())
64 Вызывает check(!AudioCapture.IsCapturing())
66 Если (!AudioCapture.StartStream())
68   Вызывает AudioCapture.CloseStream()
69   Вызывает UE_LOGF(LogAudioCaptureTimecodeProvider, Error, "Can't start the default capture stream for %ls.", *Owner->GetName())
70   Возвращает false
73 Возвращает true
```

<a id="sym-431614"></a>

## UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::Init::__anon04a38d2f0102

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 41 · function

```
UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::Init::__anon04a38d2f0102(const void* AudioData, int32 NumFrames, int32 NumChannels, int32 SampleRate, double StreamTime, bool bOverFlow)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this]
42 Вызывает OnAudioCapture((const float*)AudioData, NumFrames, NumChannels, StreamTime, bOverFlow)
```

<a id="sym-431615"></a>

## UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::OnAudioCapture

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 76 · function

```
void UAudioCaptureTimecodeProvider::FLinearTimecodeAudioCaptureCustomTimeStepImplementation::OnAudioCapture(const float * AudioData,int32 NumFrames,int32 NumChannels,double StreamTime,bool bOverflow)
```

AST · строки 76–129

```
78 Вызывает check(Owner)
80 Если (bStopRequested)
82   Завершает вызов без значения
85 Объявляет — int32 AudioChannelIndex = FMath::Clamp(Owner->AudioChannel-1, 0, NumChannels-1);
86 Если (!bWarnedAboutTheInvalidAudioChannel && AudioChannelIndex != Owner->AudioChannel-1)
88   Записывает в bWarnedAboutTheInvalidAudioChannel значение true
89   Вызывает UE_LOGF(LogAudioCaptureTimecodeProvider, Warning, "The AudioChannel provided is invalid for %ls. The number of channels available is %d.", *Owner->GetName(), NumChannels)
93 Обновляет AudioData операцией += с AudioChannelIndex
95 Объявляет — int32 NumSamples = NumChannels * NumFrames;
96 Объявляет — const float* End = AudioData + NumSamples;
98 Цикл — for (const float* Begin = AudioData; Begin != End; Begin += NumChannels)
100   Если (TimecodeDecoder.Sample(*Begin, CurrentDecodingTimecode))
102     Если (bStopRequested)
104       Завершает вызов без значения
108     Объявляет — FScopeLock Lock(&CriticalSection);
109     Записывает в Timecode значение CurrentDecodingTimecode
112     Если (Owner->bDetectFrameRate)
114       Если (Timecode.Timecode.Frames == 0)
116         Операция — ++bFrameRateReach0Counter
117         Если (bFrameRateReach0Counter > 1)
119           Записывает в Owner->SynchronizationState значение ETimecodeProviderSynchronizationState::Synchronized
123     Иначе
125       Записывает в Owner->SynchronizationState значение ETimecodeProviderSynchronizationState::Synchronized
```

<a id="sym-431616"></a>

## UAudioCaptureTimecodeProvider::UAudioCaptureTimecodeProvider

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 162 · function

```
UAudioCaptureTimecodeProvider::UAudioCaptureTimecodeProvider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 162–168

```
163 Инициализирует — : Super(ObjectInitializer) , AudioChannel(1) , Implementation(nullptr) , SynchronizationState(ETimecodeProviderSynchronizationState::Closed)
167 Пустое тело функции.
```

<a id="sym-431617"></a>

## UAudioCaptureTimecodeProvider::FetchTimecode

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 172 · function

```
bool UAudioCaptureTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

AST · строки 172–176

```
174 Записывает в OutFrameTime значение FQualifiedFrameTime(GetTimecodeInternal(), GetFrameRateInternal())
175 Возвращает true
```

<a id="sym-431618"></a>

## UAudioCaptureTimecodeProvider::GetTimecodeInternal

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 178 · function

```
FTimecode UAudioCaptureTimecodeProvider::GetTimecodeInternal() const
```

AST · строки 178–199

```
180 Объявляет — FTimecode Result;
182 Если (Implementation)
184   Объявляет — FScopeLock Lock(&Implementation->CriticalSection);
185   Записывает в Result значение Implementation->Timecode.Timecode
189 Если (bDetectFrameRate)
191   Записывает в Result.bDropFrameFormat значение bAssumeDropFrameFormat
193 Иначе
195   Записывает в Result.bDropFrameFormat значение FTimecode::IsDropFormatTimecodeSupported(GetFrameRateInternal())
198 Возвращает Result
```

<a id="sym-431619"></a>

## UAudioCaptureTimecodeProvider::GetFrameRateInternal

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 201 · function

```
FFrameRate UAudioCaptureTimecodeProvider::GetFrameRateInternal() const
```

AST · строки 201–238

```
203 Объявляет — FFrameRate Result = FrameRate;
204 Если (bDetectFrameRate)
206   Объявляет — int32 DetectedFrameRate = 30;
207   Если (Implementation)
209     Объявляет — FScopeLock Lock(&Implementation->CriticalSection);
210     Записывает в DetectedFrameRate значение Implementation->Timecode.FrameRate
213   Если (bAssumeDropFrameFormat)
215     Если (DetectedFrameRate == 24 || DetectedFrameRate == 23)
217       Записывает в Result значение FFrameRate(24000, 1001)
219     Иначе
219       Если (DetectedFrameRate == 30 || DetectedFrameRate == 29)
221         Записывает в Result значение FFrameRate(30000, 1001)
223       Иначе
223         Если (DetectedFrameRate == 60 || DetectedFrameRate == 59)
225           Записывает в Result значение FFrameRate(60000, 1001)
227         Иначе
229           Записывает в Result значение FFrameRate(DetectedFrameRate, 1)
232   Иначе
234     Записывает в Result значение FFrameRate(DetectedFrameRate, 1)
237 Возвращает Result
```

<a id="sym-431620"></a>

## UAudioCaptureTimecodeProvider::Initialize

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 240 · function

```
bool UAudioCaptureTimecodeProvider::Initialize(class UEngine * InEngine)
```

AST · строки 240–263

```
242 Если (IsRunningCommandlet() && !FParse::Param(FCommandLine::Get(), TEXT("useaudiocapturetimecode")))
244   Вызывает UE_LOGF(LogAudioCaptureTimecodeProvider, Display, "Audio Capture Timecode Provided initilization was skipped because UE is running in a commandlet. Use -useaudiocapturetimecode to force the initialization.")
245   Возвращает false
248 Если (!ensure(Implementation == nullptr))
250   Операция — delete Implementation
253 Записывает в Implementation значение new FLinearTimecodeAudioCaptureCustomTimeStepImplementation(this)
254 Объявляет — bool bInitialized = Implementation->Init();
255 Если (!bInitialized)
257   Записывает в SynchronizationState значение ETimecodeProviderSynchronizationState::Error
258   Операция — delete Implementation
259   Записывает в Implementation значение nullptr
261 Записывает в SynchronizationState значение ETimecodeProviderSynchronizationState::Synchronizing
262 Возвращает bInitialized
```

<a id="sym-431621"></a>

## UAudioCaptureTimecodeProvider::Shutdown

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 265 · function

```
void UAudioCaptureTimecodeProvider::Shutdown(class UEngine * InEngine)
```

AST · строки 265–273

```
267 Если (Implementation)
269   Записывает в SynchronizationState значение ETimecodeProviderSynchronizationState::Closed
270   Операция — delete Implementation
271   Записывает в Implementation значение nullptr
```

<a id="sym-431622"></a>

## UAudioCaptureTimecodeProvider::BeginDestroy

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProvider.cpp, строка 275 · function

```
void UAudioCaptureTimecodeProvider::BeginDestroy()
```

AST · строки 275–279

```
277 Операция — delete Implementation
278 Вызывает Super::BeginDestroy()
```

<a id="sym-431623"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Private/AudioCaptureTimecodeProviderModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioCaptureTimecodeProvider)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-431624"></a>

## UAudioCaptureTimecodeProvider::FetchTimecode

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Public/AudioCaptureTimecodeProvider.h, строка 46 · prototype

```
bool UAudioCaptureTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

[Разбор связанной реализации](symbols-0432.md#sym-431617)

Комментарий исходника

```
~ UTimecodeProvider interface
```

<a id="sym-431625"></a>

## UAudioCaptureTimecodeProvider::GetSynchronizationState

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Public/AudioCaptureTimecodeProvider.h, строка 47 · function

```
ETimecodeProviderSynchronizationState UAudioCaptureTimecodeProvider::GetSynchronizationState() const
```

AST · строки 47–47

```
47 Возвращает SynchronizationState
```

<a id="sym-431626"></a>

## UAudioCaptureTimecodeProvider::Initialize

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Public/AudioCaptureTimecodeProvider.h, строка 48 · prototype

```
bool UAudioCaptureTimecodeProvider::Initialize(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0432.md#sym-431620)

<a id="sym-431627"></a>

## UAudioCaptureTimecodeProvider::Shutdown

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Public/AudioCaptureTimecodeProvider.h, строка 49 · prototype

```
void UAudioCaptureTimecodeProvider::Shutdown(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0432.md#sym-431621)

<a id="sym-431628"></a>

## UAudioCaptureTimecodeProvider::BeginDestroy

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Public/AudioCaptureTimecodeProvider.h, строка 52 · prototype

```
void UAudioCaptureTimecodeProvider::BeginDestroy()
```

[Разбор связанной реализации](symbols-0432.md#sym-431622)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-431629"></a>

## UAudioCaptureTimecodeProvider::GetTimecodeInternal

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Public/AudioCaptureTimecodeProvider.h, строка 55 · prototype

```
FTimecode UAudioCaptureTimecodeProvider::GetTimecodeInternal() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431618)

<a id="sym-431630"></a>

## UAudioCaptureTimecodeProvider::GetFrameRateInternal

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Public/AudioCaptureTimecodeProvider.h, строка 56 · prototype

```
FFrameRate UAudioCaptureTimecodeProvider::GetFrameRateInternal() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431619)

<a id="sym-431631"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AudioCaptureTimecodeProvider/Source/AudioCaptureTimecodeProvider/Public/AudioCaptureTimecodeProviderModule.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioCaptureTimecodeProvider,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-431632"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogAvfMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-431633"></a>

## FAvfMediaModule::FAvfMediaModule

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaModule.cpp, строка 25 · function

```
FAvfMediaModule::FAvfMediaModule()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-431634"></a>

## FAvfMediaModule::CreatePlayer

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaModule.cpp, строка 31 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FAvfMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 31–34

```
33 Возвращает MakeShared<FAvfMediaPlayer, ESPMode::ThreadSafe>(EventSink)
```

<a id="sym-431635"></a>

## FAvfMediaModule::StartupModule

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaModule.cpp, строка 40 · function

```
void FAvfMediaModule::StartupModule()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-431636"></a>

## FAvfMediaModule::ShutdownModule

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaModule.cpp, строка 41 · function

```
void FAvfMediaModule::ShutdownModule()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-431637"></a>

## IMPLEMENT_MODULE

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FAvfMediaModule,AvfMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-431638"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaPrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvfMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the AvfMedia module.
```

<a id="sym-431639"></a>

## FAvfMediaTextureSample::~FAvfMediaTextureSample

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 6 · function

```
FAvfMediaTextureSample::~FAvfMediaTextureSample()
```

Передаёт управление UnlockAndReleasePixelBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает UnlockAndReleasePixelBuffer()
```

<a id="sym-431640"></a>

## FAvfMediaTextureSample::Initialize

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 13 · function

```
bool FAvfMediaTextureSample::Initialize(TRefCountPtr<FRHITexture> & InTexture,const FIntPoint & InDim,const FIntPoint & InOutputDim,FTimespan InTime,FTimespan InDuration,CVPixelBufferRef InPixelBuffer)
```

AST · строки 13–44

```
21 Если (!InTexture.IsValid())
23   Возвращает false
26 Записывает в Dim значение InDim
27 Записывает в Duration значение InDuration
28 Записывает в OutputDim значение InOutputDim
29 Записывает в Texture значение InTexture
30 Записывает в Time значение InTime
32 Вызывает UnlockAndReleasePixelBuffer()
34 Если (InPixelBuffer)
36   Если (CVPixelBufferLockBaseAddress(InPixelBuffer, kCVPixelBufferLock_ReadOnly) == kCVReturnSuccess)
38     Вызывает CFRetain(InPixelBuffer)
39     Записывает в LockedPixelBuffer значение InPixelBuffer
43 Возвращает true
```

<a id="sym-431641"></a>

## FAvfMediaTextureSample::Initialize

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 48 · function

```
bool FAvfMediaTextureSample::Initialize(uint8 * InBuffer,const FIntPoint & InDim,const FIntPoint & InOutputDim,uint32 InStride,FTimespan InTime,FTimespan InDuration)
```

AST · строки 48–78

```
56 Если (InBuffer == nullptr)
58   Возвращает false
61 Объявляет — const int32 BufferSize = InDim.X * InDim.Y * 4;
63 Если (BufferSize == 0)
65   Возвращает false
68 Вызывает Buffer.Reset(BufferSize)
69 Вызывает Buffer.Append((uint8*)InBuffer, BufferSize)
71 Записывает в Dim значение InDim
72 Записывает в Duration значение InDuration
73 Записывает в OutputDim значение InOutputDim
74 Записывает в Stride значение InStride
75 Записывает в Time значение InTime
77 Возвращает true
```

<a id="sym-431642"></a>

## FAvfMediaTextureSample::GetBuffer

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 83 · function

```
const void * FAvfMediaTextureSample::GetBuffer()
```

AST · строки 83–86

```
85 Возвращает LockedPixelBuffer ? CVPixelBufferGetBaseAddress(LockedPixelBuffer) : nullptr
```

<a id="sym-431643"></a>

## FAvfMediaTextureSample::GetDim

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 88 · function

```
FIntPoint FAvfMediaTextureSample::GetDim() const
```

AST · строки 88–91

```
90 Возвращает Dim
```

<a id="sym-431644"></a>

## FAvfMediaTextureSample::GetDuration

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 93 · function

```
FTimespan FAvfMediaTextureSample::GetDuration() const
```

AST · строки 93–96

```
95 Возвращает Duration
```

<a id="sym-431645"></a>

## FAvfMediaTextureSample::GetFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 98 · function

```
EMediaTextureSampleFormat FAvfMediaTextureSample::GetFormat() const
```

AST · строки 98–101

```
100 Возвращает EMediaTextureSampleFormat::CharBGRA
```

<a id="sym-431646"></a>

## FAvfMediaTextureSample::GetOutputDim

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 103 · function

```
FIntPoint FAvfMediaTextureSample::GetOutputDim() const
```

AST · строки 103–106

```
105 Возвращает OutputDim
```

<a id="sym-431647"></a>

## FAvfMediaTextureSample::GetStride

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 108 · function

```
uint32 FAvfMediaTextureSample::GetStride() const
```

AST · строки 108–111

```
110 Возвращает LockedPixelBuffer ? CVPixelBufferGetBytesPerRow(LockedPixelBuffer) : Dim.X * 4
```

<a id="sym-431648"></a>

## FAvfMediaTextureSample::GetTexture

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 113 · function

```
FRHITexture * FAvfMediaTextureSample::GetTexture() const
```

AST · строки 113–116

```
115 Возвращает Texture
```

<a id="sym-431649"></a>

## FAvfMediaTextureSample::GetTime

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 118 · function

```
FMediaTimeStamp FAvfMediaTextureSample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-431650"></a>

## FAvfMediaTextureSample::IsCacheable

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 123 · function

```
bool FAvfMediaTextureSample::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–126

```
125 Возвращает true
```

<a id="sym-431651"></a>

## FAvfMediaTextureSample::IsOutputSrgb

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 128 · function

```
bool FAvfMediaTextureSample::IsOutputSrgb() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–137

```
136 Возвращает false
```

<a id="sym-431652"></a>

## FAvfMediaTextureSample::ShutdownPoolable

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 139 · function

```
void FAvfMediaTextureSample::ShutdownPoolable()
```

Передаёт управление UnlockAndReleasePixelBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает UnlockAndReleasePixelBuffer()
```

<a id="sym-431653"></a>

## FAvfMediaTextureSample::Reset

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 144 · function

```
void FAvfMediaTextureSample::Reset()
```

AST · строки 144–148

```
146 Вызывает UnlockAndReleasePixelBuffer()
147 Записывает в Texture значение nullptr
```

<a id="sym-431654"></a>

## FAvfMediaTextureSample::UnlockAndReleasePixelBuffer

Plugins/Media/AvfMedia/Source/AvfMedia/Private/AvfMediaTextureSample.cpp, строка 150 · function

```
void FAvfMediaTextureSample::UnlockAndReleasePixelBuffer()
```

AST · строки 150–158

```
152 Если (LockedPixelBuffer)
154   Вызывает CVPixelBufferUnlockBaseAddress(LockedPixelBuffer, kCVPixelBufferLock_ReadOnly)
155   Вызывает CFRelease(LockedPixelBuffer)
156   Записывает в LockedPixelBuffer значение nullptr
```

<a id="sym-431655"></a>

## FAvfMediaOverlaySample::FAvfMediaOverlaySample

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaOverlaySample.h, строка 19 · function

```
FAvfMediaOverlaySample::FAvfMediaOverlaySample()
```

AST · строки 19–21

```
20 Инициализирует — : Time(FTimespan::Zero())
21 Пустое тело функции.
```

<a id="sym-431656"></a>

## FAvfMediaOverlaySample::~FAvfMediaOverlaySample

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaOverlaySample.h, строка 24 · prototype

```
FAvfMediaOverlaySample::~FAvfMediaOverlaySample()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431657"></a>

## FAvfMediaOverlaySample::Initialize

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaOverlaySample.h, строка 35 · function

```
bool FAvfMediaOverlaySample::Initialize(const FString & InString,FTimespan InTime)
```

AST · строки 35–41

```
37 Записывает в Text значение FText::FromString(InString)
38 Записывает в Time значение InTime
40 Возвращает true
```

<a id="sym-431658"></a>

## FAvfMediaOverlaySample::GetDuration

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaOverlaySample.h, строка 47 · function

```
FTimespan FAvfMediaOverlaySample::GetDuration() const
```

Возвращает результат FTimespan::MaxValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FTimespan::MaxValue()
```

<a id="sym-431659"></a>

## FAvfMediaOverlaySample::GetPosition

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaOverlaySample.h, строка 52 · function

```
TOptional<FVector2D> FAvfMediaOverlaySample::GetPosition() const
```

AST · строки 52–55

```
54 Возвращает TOptional<FVector2D>()
```

<a id="sym-431660"></a>

## FAvfMediaOverlaySample::GetText

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaOverlaySample.h, строка 57 · function

```
FText FAvfMediaOverlaySample::GetText() const
```

AST · строки 57–60

```
59 Возвращает Text
```

<a id="sym-431661"></a>

## FAvfMediaOverlaySample::GetTime

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaOverlaySample.h, строка 62 · function

```
FMediaTimeStamp FAvfMediaOverlaySample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-431662"></a>

## FAvfMediaOverlaySample::GetType

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaOverlaySample.h, строка 67 · function

```
EMediaOverlaySampleType FAvfMediaOverlaySample::GetType() const
```

AST · строки 67–70

```
69 Возвращает EMediaOverlaySampleType::Caption
```

<a id="sym-431663"></a>

## FAvfMediaPlayer::FAvfMediaPlayer

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 43 · prototype

```
FAvfMediaPlayer::FAvfMediaPlayer(IMediaEventSink & InEventSink)
```

Комментарий исходника

```
Create and initialize a new instance.

@param InEventSink The object that receives media events from this player.
```

<a id="sym-431664"></a>

## FAvfMediaPlayer::~FAvfMediaPlayer

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 46 · prototype

```
FAvfMediaPlayer::~FAvfMediaPlayer()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-431665"></a>

## FAvfMediaPlayer::OnEndReached

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 51 · prototype

```
void FAvfMediaPlayer::OnEndReached()
```

Комментарий исходника

```
Called by the delegate when the playback reaches the end.
```

<a id="sym-431666"></a>

## FAvfMediaPlayer::OnStatusNotification

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 54 · prototype

```
void FAvfMediaPlayer::OnStatusNotification()
```

Комментарий исходника

```
Called by the delegate whenever the player item status changes.
```

<a id="sym-431667"></a>

## FAvfMediaPlayer::Close

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 60 · prototype

```
void FAvfMediaPlayer::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-431668"></a>

## FAvfMediaPlayer::GetCache

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 61 · prototype

```
IMediaCache & FAvfMediaPlayer::GetCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-431669"></a>

## FAvfMediaPlayer::GetControls

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 62 · prototype

```
IMediaControls & FAvfMediaPlayer::GetControls()
```

Реализация для этой записи пока не установлена.

<a id="sym-431670"></a>

## FAvfMediaPlayer::GetInfo

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 63 · prototype

```
FString FAvfMediaPlayer::GetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431671"></a>

## FAvfMediaPlayer::GetPlayerPluginGUID

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 64 · prototype

```
FGuid FAvfMediaPlayer::GetPlayerPluginGUID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431672"></a>

## FAvfMediaPlayer::GetSamples

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 65 · prototype

```
IMediaSamples & FAvfMediaPlayer::GetSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-431673"></a>

## FAvfMediaPlayer::GetStats

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 66 · prototype

```
FString FAvfMediaPlayer::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431674"></a>

## FAvfMediaPlayer::GetTracks

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 67 · prototype

```
IMediaTracks & FAvfMediaPlayer::GetTracks()
```

Реализация для этой записи пока не установлена.

<a id="sym-431675"></a>

## FAvfMediaPlayer::GetUrl

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 68 · prototype

```
FString FAvfMediaPlayer::GetUrl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431676"></a>

## FAvfMediaPlayer::GetView

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 69 · prototype

```
IMediaView & FAvfMediaPlayer::GetView()
```

Реализация для этой записи пока не установлена.

<a id="sym-431677"></a>

## FAvfMediaPlayer::Open

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 70 · prototype

```
bool FAvfMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-431678"></a>

## FAvfMediaPlayer::Open

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 71 · prototype

```
bool FAvfMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-431679"></a>

## FAvfMediaPlayer::TickAudio

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 72 · prototype

```
void FAvfMediaPlayer::TickAudio()
```

Реализация для этой записи пока не установлена.

<a id="sym-431680"></a>

## FAvfMediaPlayer::TickFetch

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 73 · prototype

```
void FAvfMediaPlayer::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

Реализация для этой записи пока не установлена.

<a id="sym-431681"></a>

## FAvfMediaPlayer::TickInput

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 74 · prototype

```
void FAvfMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

Реализация для этой записи пока не установлена.

<a id="sym-431682"></a>

## FAvfMediaPlayer::CanControl

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 80 · prototype

```
bool FAvfMediaPlayer::CanControl(EMediaControl Control) const
```

Реализация для этой записи пока не установлена.

<a id="sym-431683"></a>

## FAvfMediaPlayer::GetDuration

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 81 · prototype

```
FTimespan FAvfMediaPlayer::GetDuration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431684"></a>

## FAvfMediaPlayer::GetRate

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 82 · prototype

```
float FAvfMediaPlayer::GetRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431685"></a>

## FAvfMediaPlayer::GetState

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 83 · prototype

```
EMediaState FAvfMediaPlayer::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431686"></a>

## FAvfMediaPlayer::GetStatus

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 84 · prototype

```
EMediaStatus FAvfMediaPlayer::GetStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431687"></a>

## FAvfMediaPlayer::GetSupportedRates

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 85 · prototype

```
TRangeSet<float> FAvfMediaPlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

Реализация для этой записи пока не установлена.

<a id="sym-431688"></a>

## FAvfMediaPlayer::GetTime

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 86 · prototype

```
FTimespan FAvfMediaPlayer::GetTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431689"></a>

## FAvfMediaPlayer::IsLooping

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 87 · prototype

```
bool FAvfMediaPlayer::IsLooping() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431690"></a>

## FAvfMediaPlayer::Seek

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 88 · prototype

```
bool FAvfMediaPlayer::Seek(const FTimespan & Time)
```

Реализация для этой записи пока не установлена.

<a id="sym-431691"></a>

## FAvfMediaPlayer::SetLooping

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 89 · prototype

```
bool FAvfMediaPlayer::SetLooping(bool Looping)
```

Реализация для этой записи пока не установлена.

<a id="sym-431692"></a>

## FAvfMediaPlayer::SetRate

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 90 · prototype

```
bool FAvfMediaPlayer::SetRate(float Rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-431693"></a>

## FAvfMediaPlayer::SetNativeVolume

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 92 · prototype

```
bool FAvfMediaPlayer::SetNativeVolume(float Volume)
```

Реализация для этой записи пока не установлена.

<a id="sym-431694"></a>

## FAvfMediaPlayer::HandleApplicationHasEnteredForeground

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 97 · prototype

```
void FAvfMediaPlayer::HandleApplicationHasEnteredForeground()
```

Комментарий исходника

```
Callback for when the application is resumed in the foreground
```

<a id="sym-431695"></a>

## FAvfMediaPlayer::HandleApplicationWillEnterBackground

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 100 · prototype

```
void FAvfMediaPlayer::HandleApplicationWillEnterBackground()
```

Комментарий исходника

```
Callback for when the applicaiton is being paused in the background
```

<a id="sym-431696"></a>

## FAvfMediaPlayer::HandleApplicationActivate

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 103 · prototype

```
void FAvfMediaPlayer::HandleApplicationActivate()
```

Комментарий исходника

```
Callback for when the application is moved from the inactive to active state
```

<a id="sym-431697"></a>

## FAvfMediaPlayer::HandleApplicationDeactivate

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 106 · prototype

```
void FAvfMediaPlayer::HandleApplicationDeactivate()
```

Комментарий исходника

```
Callback for when the application is moved from the active to inactive state
```

<a id="sym-431698"></a>

## FAvfMediaPlayer::HandleAudioRouteChanged

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 111 · prototype

```
void FAvfMediaPlayer::HandleAudioRouteChanged(bool InDeviceAvailable)
```

Комментарий исходника

```
Callback for when the audio device is changed 
@param InDeviceAvailable - true if the device is available
```

<a id="sym-431699"></a>

## FAvfMediaPlayer::ClearTimeSync

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 114 · prototype

```
void FAvfMediaPlayer::ClearTimeSync()
```

Комментарий исходника

```
Clears the Time Sync flag
```

<a id="sym-431700"></a>

## FAvfMediaPlayer::GetAudioTimeSync

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 117 · prototype

```
FTimespan FAvfMediaPlayer::GetAudioTimeSync() const
```

Комментарий исходника

```
Returns the consumed buffer type sync Points
```

<a id="sym-431701"></a>

## FAvfMediaPlayer::GetVideoTimeSync

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaPlayer.h, строка 118 · prototype

```
FTimespan FAvfMediaPlayer::GetVideoTimeSync() const
```

Реализация для этой записи пока не установлена.

<a id="sym-431702"></a>

## AudioTrackTapContextData::AudioTrackTapContextData

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 91 · function

```
AudioTrackTapContextData::AudioTrackTapContextData(FMediaSamples & InSampleQueue,FAvfMediaAudioSamplePool * InAudioSamplePool,AudioStreamBasicDescription const & InDestinationFormat,volatile bool & bInBindMuted)
```

AST · строки 91–98

```
92 Инициализирует — : SampleQueue(InSampleQueue) , AudioSamplePool(InAudioSamplePool) , bActive(false) , bMuted(bInBindMuted)
97 Вызывает FMemory::Memcpy(&DestinationFormat, &InDestinationFormat, sizeof(AudioStreamBasicDescription))
```

<a id="sym-431703"></a>

## AudioTrackTapInit

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 101 · function

```
void AudioTrackTapInit(MTAudioProcessingTapRef __nonnull TapRef,void * __nullable Userdata,void * __nullable * __nonnull TapStorageOut)
```

AST · строки 101–105

```
104 Записывает в *TapStorageOut значение Userdata
```

<a id="sym-431704"></a>

## AudioTrackTapPrepare

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 107 · function

```
void AudioTrackTapPrepare(MTAudioProcessingTapRef __nonnull TapRef,CMItemCount MaxFrames,const AudioStreamBasicDescription * __nonnull ProcessingFormat)
```

AST · строки 107–115

```
109 Объявляет — AudioTrackTapContextData* ContextData = (AudioTrackTapContextData*)MTAudioProcessingTapGetStorage(TapRef);
110 Если (ContextData)
112   Вызывает FMemory::Memcpy(&ContextData->ProcessingFormat,ProcessingFormat,sizeof(AudioStreamBasicDescription))
113   Записывает в ContextData->bActive значение true
```

<a id="sym-431705"></a>

## AudioTrackTapProcess

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 117 · function

```
void AudioTrackTapProcess(MTAudioProcessingTapRef __nonnull TapRef,CMItemCount NumberFrames,MTAudioProcessingTapFlags Flags,AudioBufferList * __nonnull BufferListInOut,CMItemCount * __nonnull NumberFramesOut,MTAudioProcessingTapFlags * __nonnull FlagsOut)
```

AST · строки 117–228

```
124 Объявляет — CMTimeRange TimeRange;
125 Объявляет — OSStatus Status = MTAudioProcessingTapGetSourceAudio(TapRef, NumberFrames, BufferListInOut, FlagsOut, &TimeRange, NumberFramesOut);
128 Вызывает check((Flags & kMTAudioProcessingTapFlag_EndOfStream) == 0)
130 Если (Status == noErr)
132   Объявляет — AudioTrackTapContextData* Ctx = (AudioTrackTapContextData*) MTAudioProcessingTapGetStorage(TapRef);
137   Вызывает check(Ctx)
139   Если (Ctx->bActive && !Ctx->bMuted)
142     Объявляет — uint32 BufferSize = (NumberFrames * ((Ctx->DestinationFormat.mBitsPerChannel / 8))) * Ctx->DestinationFormat.mChannelsPerFrame;
145     Объявляет — FTimespan StartTime(0);
146     Объявляет — FTimespan Duration(((int64)NumberFrames * ETimespan::TicksPerSecond) / (int64)Ctx->DestinationFormat.mSampleRate);
149     Если ((TimeRange.start.flags & kCMTimeFlags_Valid) == kCMTimeFlags_Valid)
151       Записывает в StartTime значение (TimeRange.start.value * ETimespan::TicksPerSecond) / TimeRange.start.timescale
155     Если ((TimeRange.duration.flags & kCMTimeFlags_Valid) == kCMTimeFlags_Valid)
157       Записывает в Duration значение (TimeRange.duration.value * ETimespan::TicksPerSecond) / TimeRange.duration.timescale
161     Если (Duration.GetTicks() > 0)
164       Объявляет — const TSharedRef<FAvfMediaAudioSample, ESPMode::ThreadSafe> AudioSample = Ctx->AudioSamplePool->AcquireShared();
165       Если (AudioSample->Initialize(BufferSize, NumberFrames, Ctx->DestinationFormat.mChannelsPerFrame, Ctx->DestinationFormat.mSampleRate, StartTime, Duration))
172         Если ((Ctx->ProcessingFormat.mFormatFlags & kAudioFormatFlagIsFloat) != 0)
174           Объявляет — float* DestBuffer = (float*)AudioSample->GetMutableBuffer();
175           Объявляет — const uint32 BufferCount = BufferListInOut->mNumberBuffers;
178           Вызывает check(BufferCount == Ctx->DestinationFormat.mChannelsPerFrame)
181           Цикл — for(uint32 b = 0; b < BufferCount;++b)
183             Объявляет — AudioBuffer& Buffer = BufferListInOut->mBuffers[b];
186             Вызывает check(Buffer.mNumberChannels == 1)
189             Вызывает check(Buffer.mDataByteSize == NumberFrames * (Ctx->DestinationFormat.mBitsPerChannel / 8))
191             Объявляет — float* SrcBuffer = (float*)Buffer.mData;
194             Цикл — for(uint32 f = 0;f < NumberFrames;++f)
196               Объявляет — uint32 idx = b + (f * BufferCount);
197               Записывает в DestBuffer[idx] значение SrcBuffer[f]
202             Вызывает FMemory::Memset(Buffer.mData, 0, Buffer.mDataByteSize)
205         Иначе
210           Вызывает check(false)
213         Вызывает Ctx->SampleQueue.AddAudio(AudioSample)
217   Иначе
220     Объявляет — const uint32 BufferCount = BufferListInOut->mNumberBuffers;
221     Цикл — for(uint32 b = 0;b < BufferCount;++b)
223       Объявляет — AudioBuffer& Buffer = BufferListInOut->mBuffers[b];
224       Вызывает FMemory::Memset(Buffer.mData, 0, Buffer.mDataByteSize)
```

<a id="sym-431706"></a>

## AudioTrackTapUnPrepare

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 230 · function

```
void AudioTrackTapUnPrepare(MTAudioProcessingTapRef __nonnull TapRef)
```

AST · строки 230–233

```
231 Пустое тело функции.
```

<a id="sym-431707"></a>

## AudioTrackTapFinalize

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 235 · function

```
void AudioTrackTapFinalize(MTAudioProcessingTapRef __nonnull TapRef)
```

AST · строки 235–243

```
237 Объявляет — AudioTrackTapContextData* Context = (AudioTrackTapContextData*)MTAudioProcessingTapGetStorage(TapRef);
238 Если (Context)
240   Операция — delete Context
241   Записывает в Context значение nullptr
```

<a id="sym-431708"></a>

## AudioTrackTapShutdownCurrentAudioTrackProcessing

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 245 · function

```
void AudioTrackTapShutdownCurrentAudioTrackProcessing(AVPlayerItem * PlayerItem)
```

AST · строки 245–265

```
247 Операция — SCOPED_AUTORELEASE_POOL
249 Вызывает check(PlayerItem)
251 Если (PlayerItem.audioMix != nil)
253   Объявляет — MTAudioProcessingTapRef TapNodeRef = ((AVMutableAudioMixInputParameters*)PlayerItem.audioMix.inputParameters[0]).audioTapProcessor;
255   Записывает в PlayerItem.audioMix значение nil
257   Если (TapNodeRef)
259     Объявляет — AudioTrackTapContextData* Ctx = (AudioTrackTapContextData*) MTAudioProcessingTapGetStorage(TapNodeRef);
260     Вызывает check(Ctx)
262     Записывает в Ctx->bActive значение false
```

<a id="sym-431709"></a>

## AudioTrackTapInitializeForAudioTrack

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 267 · function

```
void AudioTrackTapInitializeForAudioTrack(FMediaSamples & InSampleQueue,FAvfMediaAudioSamplePool * InAudioSamplePool,AudioStreamBasicDescription const & InDestinationFormat,AVPlayerItem * PlayerItem,AVAssetTrack * AssetTrack,volatile bool & bInBindMuted)
```

AST с фрагментами · строки 267–307

```
269 Операция — SCOPED_AUTORELEASE_POOL
271 Вызывает check(InAudioSamplePool)
272 Вызывает check(PlayerItem)
274 Вызывает AudioTrackTapShutdownCurrentAudioTrackProcessing(PlayerItem)
276 Если (AssetTrack != nil)
278   Объявляет — MTAudioProcessingTapCallbacks Callbacks;
280   Записывает в Callbacks.version значение kMTAudioProcessingTapCallbacksVersion_0
281   Записывает в Callbacks.clientInfo значение new AudioTrackTapContextData(InSampleQueue, InAudioSamplePool, InDestinationFormat, bInBindMuted)
282   Записывает в Callbacks.init значение AudioTrackTapInit
283   Записывает в Callbacks.prepare значение AudioTrackTapPrepare
284   Записывает в Callbacks.process значение AudioTrackTapProcess
285   Записывает в Callbacks.unprepare значение AudioTrackTapUnPrepare
286   Записывает в Callbacks.finalize значение AudioTrackTapFinalize
288   Объявляет — MTAudioProcessingTapRef TapNodeRef = nullptr;
290   Объявляет — OSStatus ErrorState = MTAudioProcessingTapCreate(kCFAllocatorDefault, &Callbacks, kMTAudioProcessingTapCreationFlag_PreEffects, &TapNodeRef);
292   Если (ErrorState == noErr && TapNodeRef != nullptr)
294     Объявляет — AVMutableAudioMixInputParameters* InputParams = [AVMutableAudioMixInputParameters audioMixInputParametersWithTrack:AssetTrack]; InputParams.audioTapProcessor = TapNodeRef;
297     Записывает в InputParams.trackID значение AssetTrack.trackID
299     Объявляет — AVMutableAudioMix* AudioMix = [AVMutableAudioMix audioMix]; AudioMix.inputParameters = @[InputParams]; PlayerItem.audioMix = AudioMix;
304     Вызывает CFRelease(TapNodeRef)
```

<a id="sym-431710"></a>

## FAvfMediaTracks::FAvfMediaTracks

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 315 · function

```
FAvfMediaTracks::FAvfMediaTracks(FMediaSamples & InSamples)
```

AST · строки 315–324

```
316 Инициализирует — : AudioSamplePool(new FAvfMediaAudioSamplePool) , PlayerItem(nullptr) , Samples(InSamples) , SelectedAudioTrack(INDEX_NONE) , SelectedCaptionTrack(INDEX_NONE) , SelectedVideoTrack(INDEX_NONE)
323 Записывает в VideoSampler значение MakeShared<FAvfMediaVideoSampler, ESPMode::ThreadSafe>(Samples)
```

<a id="sym-431711"></a>

## FAvfMediaTracks::~FAvfMediaTracks

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 327 · function

```
FAvfMediaTracks::~FAvfMediaTracks()
```

AST · строки 327–333

```
329 Вызывает Reset()
331 Операция — delete AudioSamplePool
332 Записывает в AudioSamplePool значение nullptr
```

<a id="sym-431712"></a>

## FAvfMediaTracks::AppendStats

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 339 · function

```
void FAvfMediaTracks::AppendStats(FString & OutStats) const
```

AST с фрагментами · строки 339–378

```
341 Объявляет — FScopeLock Lock(&CriticalSection);
344 Обновляет OutStats операцией += с TEXT("Audio Tracks\n")
346 Если (AudioTracks.Num() == 0)
348   Обновляет OutStats операцией += с TEXT("    none\n")
350 Иначе
352   Цикл — for (uint32 TrackIndex = 0; TrackIndex < AudioTracks.Num(); TrackIndex++)
354     Объявляет — const FTrack& Track = AudioTracks[TrackIndex];
356     Обновляет OutStats операцией += с FString::Printf(TEXT("    %s\n"), *GetTrackDisplayName(EMediaTrackType::Audio, TrackIndex).ToString())
357     Обновляет OutStats операцией += с FString::Printf(TEXT("        Not implemented yet"))
362 Обновляет OutStats операцией += с TEXT("Video Tracks\n")
364 Если (VideoTracks.Num() == 0)
366   Обновляет OutStats операцией += с TEXT("    none\n")
368 Иначе
370   Цикл — for (uint32 TrackIndex = 0; TrackIndex < VideoTracks.Num(); TrackIndex++)
372     Объявляет — const FTrack& Track = VideoTracks[TrackIndex];
374     Обновляет OutStats операцией += с FString::Printf(TEXT("    %s\n"), *GetTrackDisplayName(EMediaTrackType::Video, TrackIndex).ToString())
375     Обновляет OutStats операцией += с FString::Printf(TEXT("        BitRate: %i\n"), int([Track.AssetTrack estimatedDataRate]))
```

<a id="sym-431713"></a>

## FAvfMediaTracks::Initialize

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 381 · function

```
void FAvfMediaTracks::Initialize(AVPlayerItem * InPlayerItem,FString & OutInfo)
```

AST с фрагментами · строки 381–547

```
383 Вызывает Reset()
385 Объявляет — FScopeLock Lock(&CriticalSection);
387 Обновляет PlayerItem операцией = [InPlayerItem retain]; // initialize tracks с NSArray* PlayerTracks = PlayerItem.tracks
391 Объявляет — NSError* Error = nil;
393 Объявляет — int32 StreamIndex = 0;
395 Фрагмент с неоднозначным синтаксисом — for (AVPlayerItemTrack* PlayerTrack in PlayerItem.tracks) { // create track FTrack* Track = nullptr; AVAssetTrack* AssetTrack = PlayerTrack.assetTrack; NSString* MediaType = AssetTrack.mediaType; OutInfo += FString::Printf(TEXT("Stream %i\n"), StreamIndex); OutInfo += FString::Printf(TEXT("    Type: %s\n"), *AvfMedia::MediaTypeToString(MediaType)); if ([MediaType isEqualToString:AVMediaTypeAudio]) { int32 TrackIndex = AudioTracks.AddDefaulted(); Track = &AudioTracks[TrackIndex]; Track->Name = FString::Printf(TEXT("Audio Track %i"), TrackIndex); Track->Output = [PlayerTrack retain]; Track->Loaded = true; CMFormatDescriptionRef DescRef = (CMFormatDescriptionRef)[AssetTrack.formatDescriptions objectAtIndex:0]; const AudioStreamBasicDescription* Desc = CMAudioFormatDescriptionGetStreamBasicDescription(DescRef); if (Desc) { OutInfo += FString::Printf(TEXT("    Channels: %u\n"), Desc->mChannelsPerFrame); OutInfo += FString::Printf(TEXT("    Sample Rate: %g Hz\n"), Desc->mSampleRate); if (Desc->mBitsPerChannel > 0) { OutInfo += FString::Printf(TEXT("    Bits Per Channel: %u\n"), Desc->mBitsPerChannel); } else { OutInfo += FString::Printf(TEXT("    Bits Per Channel: n/a\n")); } } else { OutInfo += TEXT("    failed to get audio track information\n"); } } else if (([MediaType isEqualToString:AVMediaTypeClosedCaption]) || ([MediaType isEqualToString:AVMediaTypeSubtitle]) || ([MediaType isEqualToString:AVMediaTypeText])) { FAVPlayerItemLegibleOutputPushDelegate* Delegate = [[FAVPlayerItemLegibleOutputPushDelegate alloc] initWithMediaTracks:this]; AVPlayerItemLegibleOutput* Output = [AVPlayerItemLegibleOutput new]; check(Output); // We don't want AVPlayer to render the frame, just decode it for us
			Output.suppressesPlayerRendering = YES;
			
			[Output setDelegate:Delegate queue:dispatch_get_global_queue(QOS_CLASS_DEFAULT, 0)];

			int32 TrackIndex = CaptionTracks.AddDefaulted();
			Track = &CaptionTracks[TrackIndex];

			Track->Name = FString::Printf(TEXT("Caption Track %i"), TrackIndex);
			Track->Output = Output;
			Track->Loaded = true;
		}
		else if ([MediaType isEqualToString:AVMediaTypeTimecode])
		{
			// not implemented yet - not sure they should be as these are SMTPE editing timecodes for iMovie/Final Cut/etc. not playback timecodes. They only make sense in editable Quicktime Movies (.mov).
			OutInfo += FString::Printf(TEXT("    Type: Timecode (UNSUPPORTED)\n"));
		}
		else if ([MediaType isEqualToString:AVMediaTypeVideo])
		{
			NSMutableDictionary* OutputSettings = [NSMutableDictionary dictionary];
			CMFormatDescriptionRef DescRef = (CMFormatDescriptionRef)[AssetTrack.formatDescriptions objectAtIndex:0];
			CMVideoCodecType CodecType = CMFormatDescriptionGetMediaSubType(DescRef);
			
			// Select decode pixel format - BGRA32 is the fallback - Any more pixel formats added here need to be handled correctly in FAvfMediaVideoSampler
			int32 DecodePixelBufferFormat = kCVPixelFormatType_32BGRA;
	
			if(!AVFMediaForceDecodeBGRA)
			{
				if(kCMVideoCodecType_H264 == CodecType)
				{
					DecodePixelBufferFormat = kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange;
					
					CFDictionaryRef FormatExtensions = CMFormatDescriptionGetExtensions(DescRef);
					if(FormatExtensions)
					{
						CFBooleanRef bFullRange = (CFBooleanRef)CFDictionaryGetValue(FormatExtensions, kCMFormatDescriptionExtension_FullRangeVideo);
						if(bFullRange && (bool)CFBooleanGetValue(bFullRange))
						{
							DecodePixelBufferFormat = kCVPixelFormatType_420YpCbCr8BiPlanarFullRange;
						}
					}
				}
			}
			
			[OutputSettings setObject : [NSNumber numberWithInt :  DecodePixelBufferFormat] forKey : (NSString*)kCVPixelBufferPixelFormatTypeKey];
			
#if WITH_ENGINE
			
			[OutputSettings setObject:[NSNumber numberWithBool:YES] forKey:(NSString*)kCVPixelBufferMetalCompatibilityKey];
			
#endif //WITH_ENGINE

			// Use unaligned rows
			[OutputSettings setObject:[NSNumber numberWithInteger:1] forKey:(NSString*)kCVPixelBufferBytesPerRowAlignmentKey];
		
			// Then create the video output object from which we will grab frames as CVPixelBuffer's AVPlayerItemVideoOutput* Output = [[AVPlayerItemVideoOutput alloc] initWithPixelBufferAttributes:OutputSettings]; check(Output); // We don't want AVPlayer to render the frame, just decode it for us
			Output.suppressesPlayerRendering = YES;

			int32 TrackIndex = VideoTracks.AddDefaulted();
			Track = &VideoTracks[TrackIndex];

			Track->Name = FString::Printf(TEXT("Video Track %i"), TrackIndex);
			Track->Output = Output;
			Track->Loaded = true;
			Track->bFullRangeVideo = DecodePixelBufferFormat != kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange;
			
			// NominalFrameRate can be zero (e.g HLS streams) - try again using min frame duration, otherwise it's unknown - possibly variable - use a default Track->FrameRate = AssetTrack.nominalFrameRate; if(Track->FrameRate <= 0.f) { CMTime frameDuration = AssetTrack.minFrameDuration; if((frameDuration.flags & kCMTimeFlags_Valid) != 0) { Track->FrameRate = (float)frameDuration.timescale / (float)frameDuration.value; } else { Track->FrameRate = 24.f; } } CGSize NaturalFrameSize = AssetTrack.naturalSize; Track->FrameSize = FIntPoint((int32)NaturalFrameSize.width, (int32)NaturalFrameSize.height); OutInfo += FString::Printf(TEXT("    Codec: %s\n"), *AvfMedia::CodecTypeToString(CodecType)); OutInfo += FString::Printf(TEXT("    Dimensions: %i x %i\n"), (int32)NaturalFrameSize.width, (int32)NaturalFrameSize.height); OutInfo += FString::Printf(TEXT("    Frame Rate: %g fps\n"), AssetTrack.nominalFrameRate); OutInfo += FString::Printf(TEXT("    BitRate: %i\n"), (int32)AssetTrack.estimatedDataRate); } OutInfo += TEXT("\n"); PlayerTrack.enabled = NO; if (Track != nullptr) { Track->AssetTrack = AssetTrack; Track->DisplayName = FText::FromString(Track->Name); Track->StreamIndex = StreamIndex; } ++StreamIndex; }
```

<a id="sym-431714"></a>

## FAvfMediaTracks::ProcessCaptions

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 549 · function

```
void FAvfMediaTracks::ProcessCaptions(AVPlayerItemLegibleOutput * Output,NSArray<NSAttributedString * > * Strings,NSArray * NativeSamples,CMTime ItemTime)
```

AST с фрагментами · строки 549–598

```
551 Если (SelectedCaptionTrack != INDEX_NONE)
553   Завершает вызов без значения
556 Объявляет — FScopeLock Lock(&CriticalSection);
558 Объявляет — NSDictionary* DocumentAttributes = @{NSDocumentTypeDocumentAttribute:NSPlainTextDocumentType};
559 Объявляет — FTimespan DisplayTime = FTimespan::FromSeconds(CMTimeGetSeconds(ItemTime));
561 Объявляет — FString OutputString;
562 Объявляет — bool bFirst = true;
564 Фрагмент с неоднозначным синтаксисом — for (NSAttributedString* String in Strings) { if (!String) { continue; } // strip attributes from the string (we don't care for them) NSRange Range = NSMakeRange(0, String.length); NSData* Data = [String dataFromRange:Range documentAttributes:DocumentAttributes error:NULL]; NSString* Result = [[NSString alloc] initWithData:Data encoding:NSUTF8StringEncoding]; // append the string if (!bFirst) { OutputString += TEXT("\n"); } bFirst = false; OutputString += FString(Result); } if (OutputString.IsEmpty()) { return; } // create & add sample to queue auto OverlaySample = MakeShared<FAvfMediaOverlaySample, ESPMode::ThreadSafe>(); if (OverlaySample->Initialize(OutputString, DisplayTime)) { Samples.AddCaption(OverlaySample); }
```

<a id="sym-431715"></a>

## FAvfMediaTracks::ProcessVideo

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 601 · function

```
void FAvfMediaTracks::ProcessVideo()
```

AST · строки 601–619

```
603 Объявляет — struct FVideoSamplerTickParams { TWeakPtr<FAvfMediaVideoSampler, ESPMode::ThreadSafe> VideoSamplerPtr; } Params = { VideoSampler };
609 Вызывает ENQUEUE_RENDER_COMMAND(AvfMediaVideoSamplerTick)( [Params](FRHICommandListImmediate& RHICmdList) { auto PinnedVideoSampler = Params.VideoSamplerPtr.Pin(); if (PinnedVideoSampler.IsValid()) { PinnedVideoSampler->Tick(); } })
```

<a id="sym-431716"></a>

## FAvfMediaTracks::ProcessVideo::__anoncb091d990102

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 611 · function

```
FAvfMediaTracks::ProcessVideo::__anoncb091d990102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 611–618

```
610 Захват лямбды — [Params]
612 Объявляет — auto PinnedVideoSampler = Params.VideoSamplerPtr.Pin();
614 Если (PinnedVideoSampler.IsValid())
616   Вызывает PinnedVideoSampler->Tick()
```

<a id="sym-431717"></a>

## FAvfMediaTracks::Reset

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 622 · function

```
void FAvfMediaTracks::Reset()
```

AST с фрагментами · строки 622–685

```
624 Объявляет — FScopeLock Lock(&CriticalSection);
627 Объявляет — struct FResetOutputParams { TWeakPtr<FAvfMediaVideoSampler, ESPMode::ThreadSafe> VideoSamplerPtr; } Params = { VideoSampler };
633 Вызывает ENQUEUE_RENDER_COMMAND(AvfMediaVideoSamplerResetOutput)( [Params](FRHICommandListImmediate& RHICmdList) { auto PinnedVideoSampler = Params.VideoSamplerPtr.Pin(); if (PinnedVideoSampler.IsValid()) { PinnedVideoSampler->SetOutput(nil, 0.0f); PinnedVideoSampler->Reset(); } })
646 Записывает в SelectedAudioTrack значение INDEX_NONE
647 Записывает в SelectedCaptionTrack значение INDEX_NONE
648 Записывает в SelectedVideoTrack значение INDEX_NONE
650 Перебор — for (FTrack& Track : AudioTracks)
652   Фрагмент с неоднозначным синтаксисом — [Track.Output release]
652   Операция — ;
655 Перебор — for (FTrack& Track : CaptionTracks)
657   Объявляет — AVPlayerItemLegibleOutput* Output = (AVPlayerItemLegibleOutput*)Track.Output;
659   Фрагмент с неоднозначным синтаксисом — [Output.delegate release]; [Track.Output release]
660   Операция — ;
663 Перебор — for (FTrack& Track : VideoTracks)
665   Фрагмент с неоднозначным синтаксисом — [Track.Output release]
665   Операция — ;
668 Вызывает AudioTracks.Empty()
669 Вызывает CaptionTracks.Empty()
670 Вызывает VideoTracks.Empty()
672 Если (PlayerItem != nil)
674   Ветка препроцессора — #if AUDIO_PLAYBACK_VIA_ENGINE
675     Вызывает AudioTrackTapShutdownCurrentAudioTrackProcessing(PlayerItem)
677   Фрагмент с неоднозначным синтаксисом — [PlayerItem release]
677   Операция — ;
680 Записывает в PlayerItem значение nil
682 Ветка препроцессора — #if AUDIO_PLAYBACK_VIA_ENGINE
683   Записывает в bMuted значение false
```

<a id="sym-431718"></a>

## FAvfMediaTracks::Reset::__anoncb091d990202

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 635 · function

```
FAvfMediaTracks::Reset::__anoncb091d990202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 635–643

```
634 Захват лямбды — [Params]
636 Объявляет — auto PinnedVideoSampler = Params.VideoSamplerPtr.Pin();
638 Если (PinnedVideoSampler.IsValid())
640   Вызывает PinnedVideoSampler->SetOutput(nil, 0.0f)
641   Вызывает PinnedVideoSampler->Reset()
```

<a id="sym-431719"></a>

## FAvfMediaTracks::ApplyMuteState

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 688 · function

```
void FAvfMediaTracks::ApplyMuteState(bool bMute)
```

Выполняет присваивание bMuted из bMute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 688–691

```
690 Записывает в bMuted значение bMute
```

<a id="sym-431720"></a>

## FAvfMediaTracks::GetAudioTrackFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 697 · function

```
bool FAvfMediaTracks::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST с фрагментами · строки 697–716

```
699 Если ((FormatIndex != 0) || !AudioTracks.IsValidIndex(TrackIndex))
701   Возвращает false
704 Объявляет — const FTrack& Track = AudioTracks[TrackIndex];
705 Вызывает checkf(Track.AssetTrack.formatDescriptions.count == 1, TEXT("Can't handle non-uniform audio streams!"))
707 Объявляет — CMFormatDescriptionRef DescRef = (CMFormatDescriptionRef)[AudioTracks[TrackIndex].AssetTrack.formatDescriptions objectAtIndex : 0];
708 Объявляет — AudioStreamBasicDescription const* Desc = CMAudioFormatDescriptionGetStreamBasicDescription(DescRef);
710 Записывает в OutFormat.BitsPerSample значение 32
711 Записывает в OutFormat.NumChannels значение (Desc != nullptr) ? Desc->mChannelsPerFrame : 0
712 Записывает в OutFormat.SampleRate значение (Desc != nullptr) ? Desc->mSampleRate : 0
713 Записывает в OutFormat.TypeName значение TEXT("PCM")
715 Возвращает true
```

<a id="sym-431721"></a>

## FAvfMediaTracks::GetNumTracks

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 719 · function

```
int32 FAvfMediaTracks::GetNumTracks(EMediaTrackType TrackType) const
```

AST · строки 719–735

```
721 Выбор ветви — switch (TrackType)
723   Ветка EMediaTrackType::Audio
724     Возвращает AudioTracks.Num()
726   Ветка EMediaTrackType::Caption
727     Возвращает CaptionTracks.Num()
729   Ветка EMediaTrackType::Video
730     Возвращает VideoTracks.Num()
732   Ветка default
733     Возвращает 0
```

<a id="sym-431722"></a>

## FAvfMediaTracks::GetNumTrackFormats

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 738 · function

```
int32 FAvfMediaTracks::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 738–741

```
740 Возвращает ((TrackIndex >= 0) && (TrackIndex < GetNumTracks(TrackType))) ? 1 : 0
```

<a id="sym-431723"></a>

## FAvfMediaTracks::GetSelectedTrack

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 744 · function

```
int32 FAvfMediaTracks::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST · строки 744–760

```
746 Выбор ветви — switch (TrackType)
748   Ветка EMediaTrackType::Audio
749     Возвращает SelectedAudioTrack
751   Ветка EMediaTrackType::Caption
752     Возвращает SelectedCaptionTrack
754   Ветка EMediaTrackType::Video
755     Возвращает SelectedVideoTrack
757   Ветка default
758     Возвращает INDEX_NONE
```

<a id="sym-431724"></a>

## FAvfMediaTracks::GetTrackDisplayName

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 763 · function

```
FText FAvfMediaTracks::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 763–793

```
765 Выбор ветви — switch (TrackType)
767   Ветка EMediaTrackType::Audio
768     Если (AudioTracks.IsValidIndex(TrackIndex))
770       Возвращает AudioTracks[TrackIndex].DisplayName
772     Выходит из ближайшего цикла или switch — break;
774   Ветка EMediaTrackType::Caption
775     Если (CaptionTracks.IsValidIndex(TrackIndex))
777       Возвращает CaptionTracks[TrackIndex].DisplayName
779     Выходит из ближайшего цикла или switch — break;
781   Ветка EMediaTrackType::Video
782     Если (VideoTracks.IsValidIndex(TrackIndex))
784       Возвращает VideoTracks[TrackIndex].DisplayName
786     Выходит из ближайшего цикла или switch — break;
788   Ветка default
789     Выходит из ближайшего цикла или switch — break;
792 Возвращает FText::GetEmpty()
```

<a id="sym-431725"></a>

## FAvfMediaTracks::GetTrackFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 796 · function

```
int32 FAvfMediaTracks::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 796–799

```
798 Возвращает (GetSelectedTrack(TrackType) != INDEX_NONE) ? 0 : INDEX_NONE
```

<a id="sym-431726"></a>

## FAvfMediaTracks::GetTrackLanguage

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 802 · function

```
FString FAvfMediaTracks::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 802–827

```
804 Если (TrackType == EMediaTrackType::Audio)
806   Если (AudioTracks.IsValidIndex(TrackIndex))
808     Возвращает FString(AudioTracks[TrackIndex].AssetTrack.languageCode)
811 Иначе
811   Если (TrackType == EMediaTrackType::Caption)
813     Если (CaptionTracks.IsValidIndex(TrackIndex))
815       Возвращает FString(CaptionTracks[TrackIndex].AssetTrack.languageCode)
818   Иначе
818     Если (TrackType == EMediaTrackType::Video)
820       Если (VideoTracks.IsValidIndex(TrackIndex))
822         Возвращает FString(VideoTracks[TrackIndex].AssetTrack.languageCode)
826 Возвращает FString()
```

<a id="sym-431727"></a>

## FAvfMediaTracks::GetTrackName

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 830 · function

```
FString FAvfMediaTracks::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 830–860

```
832 Выбор ветви — switch (TrackType)
834   Ветка EMediaTrackType::Audio
835     Если (AudioTracks.IsValidIndex(TrackIndex))
837       Возвращает AudioTracks[TrackIndex].Name
839     Выходит из ближайшего цикла или switch — break;
841   Ветка EMediaTrackType::Caption
842     Если (CaptionTracks.IsValidIndex(TrackIndex))
844       Возвращает CaptionTracks[TrackIndex].Name
846     Выходит из ближайшего цикла или switch — break;
848   Ветка EMediaTrackType::Video
849     Если (VideoTracks.IsValidIndex(TrackIndex))
851       Возвращает VideoTracks[TrackIndex].Name
853     Выходит из ближайшего цикла или switch — break;
855   Ветка default
856     Выходит из ближайшего цикла или switch — break;
859 Возвращает FString()
```

<a id="sym-431728"></a>

## FAvfMediaTracks::GetVideoTrackFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 862 · function

```
bool FAvfMediaTracks::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 862–877

```
864 Если ((FormatIndex != 0) || !VideoTracks.IsValidIndex(TrackIndex))
866   Возвращает false
869 Объявляет — const FTrack& Track = VideoTracks[TrackIndex];
871 Записывает в OutFormat.Dim значение Track.FrameSize
872 Записывает в OutFormat.FrameRate значение Track.FrameRate
873 Записывает в OutFormat.FrameRates значение TRange<float>(OutFormat.FrameRate)
874 Записывает в OutFormat.TypeName значение TEXT("BGRA")
876 Возвращает true
```

<a id="sym-431729"></a>

## FAvfMediaTracks::SelectTrack

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 879 · function

```
bool FAvfMediaTracks::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

AST с фрагментами · строки 879–1064

```
881 Объявляет — FScopeLock Lock(&CriticalSection);
883 Выбор ветви — switch (TrackType)
885   Ветка EMediaTrackType::Audio
886     Если (TrackIndex != SelectedAudioTrack)
888       Вызывает UE_LOGF(LogAvfMedia, Verbose, "Selecting audio track %i instead of %i (%i tracks).", TrackIndex, SelectedAudioTrack, AudioTracks.Num())
891       Если (SelectedAudioTrack != INDEX_NONE)
893         Вызывает UE_LOGF(LogAvfMedia, VeryVerbose, "Disabling audio track %i", SelectedAudioTrack)
895         Объявляет — AVPlayerItemTrack* PlayerTrack = (AVPlayerItemTrack*)AudioTracks[SelectedAudioTrack].Output;
896         Вызывает check(PlayerTrack)
897         Записывает в PlayerTrack.enabled значение NO
899         Ветка препроцессора — #if AUDIO_PLAYBACK_VIA_ENGINE
900           Вызывает AudioTrackTapShutdownCurrentAudioTrackProcessing(PlayerItem)
903         Записывает в SelectedAudioTrack значение INDEX_NONE
907       Если (TrackIndex != INDEX_NONE)
909         Если (!AudioTracks.IsValidIndex(TrackIndex))
911           Возвращает false
914         Вызывает UE_LOGF(LogAvfMedia, VeryVerbose, "Enabling audio track %i", TrackIndex)
917       Записывает в SelectedAudioTrack значение TrackIndex
920       Если (SelectedAudioTrack != INDEX_NONE)
922         Объявляет — const FTrack& SelectedTrack = AudioTracks[SelectedAudioTrack];
923         Записывает в PlayerItem.tracks[SelectedTrack.StreamIndex].enabled значение YES
925         Ветка препроцессора — #if AUDIO_PLAYBACK_VIA_ENGINE
926           Объявляет — CMFormatDescriptionRef DescRef = (CMFormatDescriptionRef)[SelectedTrack.AssetTrack.formatDescriptions objectAtIndex : 0];
927           Объявляет — AudioStreamBasicDescription const* ASBD = CMAudioFormatDescriptionGetStreamBasicDescription(DescRef);
929           Записывает в TargetDesc.mSampleRate значение ASBD->mSampleRate
930           Записывает в TargetDesc.mFormatID значение kAudioFormatLinearPCM
931           Записывает в TargetDesc.mFormatFlags значение kAudioFormatFlagIsFloat | kAudioFormatFlagsNativeEndian | kAudioFormatFlagIsPacked
932           Записывает в TargetDesc.mFramesPerPacket значение 1
933           Записывает в TargetDesc.mBytesPerFrame значение ASBD->mChannelsPerFrame * sizeof(float)
934           Записывает в TargetDesc.mBytesPerPacket значение TargetDesc.mBytesPerFrame * TargetDesc.mFramesPerPacket
935           Записывает в TargetDesc.mChannelsPerFrame значение ASBD->mChannelsPerFrame
936           Записывает в TargetDesc.mBitsPerChannel значение 32
937           Записывает в TargetDesc.mReserved значение 0
939           Вызывает AudioTrackTapInitializeForAudioTrack(Samples, AudioSamplePool, TargetDesc, PlayerItem, SelectedTrack.AssetTrack, bMuted)
942         Объявляет — AVPlayerItemTrack* PlayerTrack = (AVPlayerItemTrack*)SelectedTrack.Output;
943         Вызывает check(PlayerTrack)
945         Записывает в PlayerTrack.enabled значение YES
948     Выходит из ближайшего цикла или switch — break;
950   Ветка EMediaTrackType::Caption
951     Если (TrackIndex != SelectedCaptionTrack)
953       Вызывает UE_LOGF(LogAvfMedia, Verbose, "Selecting caption track %i instead of %i (%i tracks).", TrackIndex, SelectedCaptionTrack, CaptionTracks.Num())
956       Если (SelectedCaptionTrack != INDEX_NONE)
958         Вызывает UE_LOGF(LogAvfMedia, VeryVerbose, "Disabling caption track %i", SelectedCaptionTrack)
960         Объявляет — const FTrack& Track = CaptionTracks[SelectedCaptionTrack];
962         Фрагмент с неоднозначным синтаксисом — [PlayerItem removeOutput :
962         Операция — (AVPlayerItemOutput*)Track.Output
963         Записывает в PlayerItem.tracks[Track.StreamIndex].enabled значение NO
965         Записывает в SelectedCaptionTrack значение INDEX_NONE
969       Если (TrackIndex != INDEX_NONE)
971         Если (!CaptionTracks.IsValidIndex(TrackIndex))
973           Возвращает false
976         Вызывает UE_LOGF(LogAvfMedia, VeryVerbose, "Enabling caption track %i", TrackIndex)
978         Объявляет — const FTrack& SelectedTrack = CaptionTracks[TrackIndex];
979         Записывает в PlayerItem.tracks[SelectedTrack.StreamIndex].enabled значение YES
982       Записывает в SelectedCaptionTrack значение TrackIndex
985       Если (SelectedCaptionTrack != INDEX_NONE)
987         Фрагмент с неоднозначным синтаксисом — [PlayerItem addOutput:(AVPlayerItemOutput*)CaptionTracks[SelectedCaptionTrack].Output]
987         Операция — ;
990     Выходит из ближайшего цикла или switch — break;
992   Ветка EMediaTrackType::Video
993     Если (TrackIndex != SelectedVideoTrack)
995       Вызывает UE_LOGF(LogAvfMedia, Verbose, "Selecting video track %i instead of %i (%i tracks)", TrackIndex, SelectedVideoTrack, VideoTracks.Num())
998       Если (SelectedVideoTrack != INDEX_NONE)
1000         Вызывает UE_LOGF(LogAvfMedia, VeryVerbose, "Disabling video track %i", SelectedVideoTrack)
1002         Объявляет — const FTrack& Track = VideoTracks[SelectedVideoTrack];
1004         Фрагмент с неоднозначным синтаксисом — [PlayerItem removeOutput :
1004         Операция — (AVPlayerItemOutput*)Track.Output
1005         Записывает в PlayerItem.tracks[Track.StreamIndex].enabled значение NO
1007         Записывает в SelectedVideoTrack значение INDEX_NONE
1011       Если (TrackIndex != INDEX_NONE)
1013         Если (!VideoTracks.IsValidIndex(TrackIndex))
1015           Возвращает false
1018         Вызывает UE_LOGF(LogAvfMedia, VeryVerbose, "Enabling video track %i", TrackIndex)
1020         Объявляет — const FTrack& SelectedTrack = VideoTracks[TrackIndex];
1021         Записывает в PlayerItem.tracks[SelectedTrack.StreamIndex].enabled значение YES
1024       Записывает в SelectedVideoTrack значение TrackIndex
1027       Если (SelectedVideoTrack != INDEX_NONE)
1029         Фрагмент с неоднозначным синтаксисом — [PlayerItem addOutput :
1029         Операция — (AVPlayerItemOutput*)VideoTracks[SelectedVideoTrack].Output
1031         Объявляет — struct FSetOutputParams { AVPlayerItemVideoOutput* Output; TWeakPtr<FAvfMediaVideoSampler, ESPMode::ThreadSafe> VideoSamplerPtr; float FrameRate; bool bFullRange; } Params = { (AVPlayerItemVideoOutput*)VideoTracks[SelectedVideoTrack].Output, VideoSampler, VideoTracks[TrackIndex].FrameRate, VideoTracks[TrackIndex].bFullRangeVideo };
1045         Вызывает ENQUEUE_RENDER_COMMAND(AvfMediaVideoSamplerSetOutput)( [Params](FRHICommandListImmediate& RHICmdList) { auto PinnedVideoSampler = Params.VideoSamplerPtr.Pin(); if (PinnedVideoSampler.IsValid()) { PinnedVideoSampler->SetOutput(Params.Output, Params.FrameRate, Params.bFullRange); } })
1057     Выходит из ближайшего цикла или switch — break;
1059   Ветка default
1060     Возвращает false
1063 Возвращает true
```

<a id="sym-431730"></a>

## FAvfMediaTracks::SelectTrack::__anoncb091d990302

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 1047 · function

```
FAvfMediaTracks::SelectTrack::__anoncb091d990302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1047–1054

```
1046 Захват лямбды — [Params]
1048 Объявляет — auto PinnedVideoSampler = Params.VideoSamplerPtr.Pin();
1050 Если (PinnedVideoSampler.IsValid())
1052   Вызывает PinnedVideoSampler->SetOutput(Params.Output, Params.FrameRate, Params.bFullRange)
```

<a id="sym-431731"></a>

## FAvfMediaTracks::SetTrackFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.cpp, строка 1067 · function

```
bool FAvfMediaTracks::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST · строки 1067–1090

```
1069 Если (FormatIndex != 0)
1071   Возвращает false
1074 Объявляет — FScopeLock Lock(&CriticalSection);
1076 Выбор ветви — switch (TrackType)
1078   Ветка EMediaTrackType::Audio
1079     Возвращает AudioTracks.IsValidIndex(TrackIndex)
1081   Ветка EMediaTrackType::Caption
1082     Возвращает CaptionTracks.IsValidIndex(TrackIndex)
1084   Ветка EMediaTrackType::Video
1085     Возвращает VideoTracks.IsValidIndex(TrackIndex)
1087   Ветка default
1088     Возвращает false
```

<a id="sym-431732"></a>

## FAvfMediaTracks::FTrack::FTrack

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 43 · function

```
FAvfMediaTracks::FTrack::FTrack()
```

AST · строки 43–48

```
44 Инициализирует — : Loaded(false) , FrameSize(0, 0) , FrameRate(0.f) , bFullRangeVideo(false)
48 Пустое тело функции.
```

<a id="sym-431733"></a>

## FAvfMediaTracks::FAvfMediaTracks

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 66 · prototype

```
FAvfMediaTracks::FAvfMediaTracks(FMediaSamples & InSamples)
```

[Разбор связанной реализации](symbols-0432.md#sym-431710)

Комментарий исходника

```
Default constructor.
```

<a id="sym-431734"></a>

## FAvfMediaTracks::~FAvfMediaTracks

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 69 · prototype

```
FAvfMediaTracks::~FAvfMediaTracks()
```

[Разбор связанной реализации](symbols-0432.md#sym-431711)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-431735"></a>

## FAvfMediaTracks::AppendStats

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 78 · prototype

```
void FAvfMediaTracks::AppendStats(FString & OutStats) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431712)

Комментарий исходника

```
Append track statistics information to the given string.

@param OutStats The string to append the statistics to.
```

<a id="sym-431736"></a>

## FAvfMediaTracks::Initialize

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 86 · prototype

```
void FAvfMediaTracks::Initialize(AVPlayerItem * InPlayerItem,FString & OutInfo)
```

[Разбор связанной реализации](symbols-0432.md#sym-431713)

Комментарий исходника

```
Initialize the track collection.

@param PlayerItem The player item containing the track information.
@param OutInfo Will contain information about the available media tracks.
```

<a id="sym-431737"></a>

## FAvfMediaTracks::ProcessCaptions

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 99 · prototype

```
void FAvfMediaTracks::ProcessCaptions(AVPlayerItemLegibleOutput * Output,NSArray<NSAttributedString * > * Strings,NSArray * NativeSamples,CMTime ItemTime)
```

[Разбор связанной реализации](symbols-0432.md#sym-431714)

Комментарий исходника

```
Process caption frames.

Called by the caption track delegate to provide the attributed strings
for each timecode to the caption sink.

@param Output The caption track output that generated the strings.
@param Strings The attributed caption strings.
@param ItemTime The display time for the strings.
@see ProcessAudio, ProcessVideo
```

<a id="sym-431738"></a>

## FAvfMediaTracks::ProcessVideo

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 106 · prototype

```
void FAvfMediaTracks::ProcessVideo()
```

[Разбор связанной реализации](symbols-0432.md#sym-431715)

Комментарий исходника

```
Process video frames.

@see ProcessAudio, ProcessCaptions
```

<a id="sym-431739"></a>

## FAvfMediaTracks::Reset

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 109 · prototype

```
void FAvfMediaTracks::Reset()
```

[Разбор связанной реализации](symbols-0432.md#sym-431717)

Комментарий исходника

```
Reset the stream collection.
```

<a id="sym-431740"></a>

## FAvfMediaTracks::ApplyMuteState

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 117 · prototype

```
void FAvfMediaTracks::ApplyMuteState(bool bMute)
```

[Разбор связанной реализации](symbols-0432.md#sym-431719)

Комментарий исходника

```
Allow independant audio mute when producing audio buffers for play back through the engine
Muting will stop sending audio buffers to the media audio sink
e.g. Gives the option to have fast mute on reverse otherwise we can get a few bad buffers
```

<a id="sym-431741"></a>

## FAvfMediaTracks::GetAudioTrackFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 124 · prototype

```
bool FAvfMediaTracks::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431720)

<a id="sym-431742"></a>

## FAvfMediaTracks::GetNumTracks

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 125 · prototype

```
int32 FAvfMediaTracks::GetNumTracks(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431721)

<a id="sym-431743"></a>

## FAvfMediaTracks::GetNumTrackFormats

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 126 · prototype

```
int32 FAvfMediaTracks::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431722)

<a id="sym-431744"></a>

## FAvfMediaTracks::GetSelectedTrack

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 127 · prototype

```
int32 FAvfMediaTracks::GetSelectedTrack(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431723)

<a id="sym-431745"></a>

## FAvfMediaTracks::GetTrackDisplayName

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 128 · prototype

```
FText FAvfMediaTracks::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431724)

<a id="sym-431746"></a>

## FAvfMediaTracks::GetTrackFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 129 · prototype

```
int32 FAvfMediaTracks::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431725)

<a id="sym-431747"></a>

## FAvfMediaTracks::GetTrackLanguage

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 130 · prototype

```
FString FAvfMediaTracks::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431726)

<a id="sym-431748"></a>

## FAvfMediaTracks::GetTrackName

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 131 · prototype

```
FString FAvfMediaTracks::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431727)

<a id="sym-431749"></a>

## FAvfMediaTracks::GetVideoTrackFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 132 · prototype

```
bool FAvfMediaTracks::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431728)

<a id="sym-431750"></a>

## FAvfMediaTracks::SelectTrack

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 133 · prototype

```
bool FAvfMediaTracks::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0432.md#sym-431729)

<a id="sym-431751"></a>

## FAvfMediaTracks::SetTrackFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaTracks.h, строка 134 · prototype

```
bool FAvfMediaTracks::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0432.md#sym-431731)

<a id="sym-431752"></a>

## FAvfTexture2DResourceMem::FAvfTexture2DResourceMem

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 34 · function

```
FAvfTexture2DResourceMem::FAvfTexture2DResourceMem(CVImageBufferRef InImageBuffer)
```

AST · строки 34–39

```
35 Инициализирует — : ImageBuffer(InImageBuffer)
37 Вызывает check(ImageBuffer)
38 Вызывает CFRetain(ImageBuffer)
```

<a id="sym-431753"></a>

## FAvfTexture2DResourceMem::GetResourceBulkData

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 44 · function

```
const void * FAvfTexture2DResourceMem::GetResourceBulkData() const
```

AST · строки 44–48

```
46 Вызывает CVPixelBufferLockBaseAddress(ImageBuffer, kCVPixelBufferLock_ReadOnly)
47 Возвращает CVPixelBufferGetBaseAddress(ImageBuffer)
```

<a id="sym-431754"></a>

## FAvfTexture2DResourceMem::GetResourceBulkDataSize

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 53 · function

```
uint32 FAvfTexture2DResourceMem::GetResourceBulkDataSize() const
```

AST · строки 53–60

```
55 Объявляет — int32 Pitch = CVPixelBufferGetBytesPerRow(ImageBuffer);
56 Объявляет — int32 Height = CVPixelBufferGetHeight(ImageBuffer);
57 Объявляет — uint32 Size = (Pitch * Height);
59 Возвращает Size
```

<a id="sym-431755"></a>

## FAvfTexture2DResourceMem::Discard

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 65 · function

```
void FAvfTexture2DResourceMem::Discard()
```

AST · строки 65–69

```
67 Вызывает CVPixelBufferUnlockBaseAddress(ImageBuffer, kCVPixelBufferLock_ReadOnly)
68 Операция — delete this
```

<a id="sym-431756"></a>

## FAvfTexture2DResourceMem::~FAvfTexture2DResourceMem

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 71 · function

```
FAvfTexture2DResourceMem::~FAvfTexture2DResourceMem()
```

AST · строки 71–75

```
73 Вызывает CFRelease(ImageBuffer)
74 Записывает в ImageBuffer значение nullptr
```

<a id="sym-431757"></a>

## FAvfMediaVideoSampler::FAvfMediaVideoSampler

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 84 · function

```
FAvfMediaVideoSampler::FAvfMediaVideoSampler(FMediaSamples & InSamples)
```

AST · строки 84–93

```
85 Инициализирует — : Output(nil) , Samples(InSamples) , VideoSamplePool(new FAvfMediaTextureSamplePool) , FrameDuration(0.0f) , ColorTransform(nullptr) #if WITH_ENGINE , MetalTextureCache(nullptr)
93 Пустое тело функции.
```

<a id="sym-431758"></a>

## FAvfMediaVideoSampler::~FAvfMediaVideoSampler

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 96 · function

```
FAvfMediaVideoSampler::~FAvfMediaVideoSampler()
```

AST с фрагментами · строки 96–110

```
98 Фрагмент с неоднозначным синтаксисом — [Output release]
98 Операция — ;
100 Операция — delete VideoSamplePool
101 Записывает в VideoSamplePool значение nullptr
103 Ветка препроцессора — #if WITH_ENGINE
104   Если (MetalTextureCache)
106     Вызывает CFRelease(MetalTextureCache)
107     Записывает в MetalTextureCache значение nullptr
```

<a id="sym-431759"></a>

## FAvfMediaVideoSampler::SetOutput

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 116 · function

```
void FAvfMediaVideoSampler::SetOutput(AVPlayerItemVideoOutput * InOutput,float InFrameRate,bool bFullRange)
```

AST с фрагментами · строки 116–136

```
118 Вызывает check(IsInRenderingThread())
120 Объявляет — FScopeLock Lock(&CriticalSection);
122 Фрагмент с неоднозначным синтаксисом — [InOutput retain]; [Output release]
123 Операция — ;
124 Записывает в Output значение InOutput
126 Записывает в FrameDuration значение 1.f / InFrameRate
128 Если (bFullRange)
130   Записывает в ColorTransform значение &MediaShaders::YuvToRgbRec709Scaled
132 Иначе
134   Записывает в ColorTransform значение &MediaShaders::YuvToRgbRec709Unscaled
```

<a id="sym-431760"></a>

## FAvfMediaVideoSampler::Reset

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 138 · function

```
void FAvfMediaVideoSampler::Reset()
```

AST · строки 138–142

```
140 Объявляет — auto VideoSample = VideoSamplePool->AcquireShared();
141 Вызывает VideoSample->Reset()
```

<a id="sym-431761"></a>

## FAvfMediaVideoSampler::Tick

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 144 · function

```
void FAvfMediaVideoSampler::Tick()
```

AST с фрагментами · строки 144–173

```
146 Вызывает check(IsInRenderingThread())
148 Объявляет — FScopeLock Lock(&CriticalSection);
150 Если (Output == nil)
152   Завершает вызов без значения
155 Объявляет — CMTime OutputItemTime = [Output itemTimeForHostTime:CACurrentMediaTime()]; if (![Output hasNewPixelBufferForItemTime : OutputItemTime]) { return; }
162 Объявляет — CVPixelBufferRef Frame = [Output copyPixelBufferForItemTime:OutputItemTime itemTimeForDisplay:nullptr];
164 Если (!Frame)
166   Завершает вызов без значения
169 Объявляет — const FTimespan SampleDuration = FTimespan::FromSeconds(FrameDuration);
170 Объявляет — const FTimespan SampleTime = FTimespan::FromSeconds(CMTimeGetSeconds(OutputItemTime));
172 Вызывает ProcessFrame(Frame, SampleTime, SampleDuration)
```

<a id="sym-431762"></a>

## FAvfMediaVideoSampler::ProcessFrame

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 175 · function

```
void FAvfMediaVideoSampler::ProcessFrame(CVPixelBufferRef Frame,FTimespan SampleTime,FTimespan SampleDuration)
```

AST с фрагментами · строки 175–320

```
177 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
179 Объявляет — const int32 FrameHeight = CVPixelBufferGetHeight(Frame);
180 Объявляет — const int32 FrameWidth = CVPixelBufferGetWidth(Frame);
181 Объявляет — const int32 FrameStride = CVPixelBufferGetBytesPerRow(Frame);
183 Объявляет — const FIntPoint Dim = FIntPoint(FrameStride / 4, FrameHeight);
184 Объявляет — const FIntPoint OutputDim = FIntPoint(FrameWidth, FrameHeight);
186 Объявляет — auto VideoSample = VideoSamplePool->AcquireShared();
188 Ветка препроцессора — #if WITH_ENGINE
189   Объявляет — TRefCountPtr<FRHITexture> ShaderResource;
192   Вызывает check(IsMetalPlatform(GMaxRHIShaderPlatform))
194   Если (!MetalTextureCache)
196     Объявляет — id<MTLDevice> Device = (__bridge id<MTLDevice>)GetIMetalDynamicRHI()->RHIGetDevice();
197     Вызывает check(Device)
199     Объявляет — CVReturn Return = CVMetalTextureCacheCreate(kCFAllocatorDefault, nullptr, Device, nullptr, &MetalTextureCache);
200     Вызывает check(Return == kCVReturnSuccess)
202   Вызывает check(MetalTextureCache)
204   Если (CVPixelBufferIsPlanar(Frame))
207     Вызывает check(CVPixelBufferGetPlaneCount(Frame) == 2)
209     Объявляет — int32 YWidth = CVPixelBufferGetWidthOfPlane(Frame, 0);
210     Объявляет — int32 YHeight = CVPixelBufferGetHeightOfPlane(Frame, 0);
212     Объявляет — CVMetalTextureRef YTextureRef = nullptr;
213     Объявляет — CVReturn Result = CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, Frame, nullptr, MTLPixelFormatR8Unorm, YWidth, YHeight, 0, &YTextureRef);
214     Вызывает check(Result == kCVReturnSuccess)
215     Вызывает check(YTextureRef)
217     Объявляет — int32 UVWidth = CVPixelBufferGetWidthOfPlane(Frame, 1);
218     Объявляет — int32 UVHeight = CVPixelBufferGetHeightOfPlane(Frame, 1);
220     Объявляет — CVMetalTextureRef UVTextureRef = nullptr;
221     Записывает в Result значение CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, Frame, nullptr, MTLPixelFormatRG8Unorm, UVWidth, UVHeight, 1, &UVTextureRef)
222     Вызывает check(Result == kCVReturnSuccess)
223     Вызывает check(UVTextureRef)
226     Объявляет — IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI();
228     Объявляет — TRefCountPtr<FRHITexture> YTex = MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_G8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, YTextureRef);
229     Объявляет — TRefCountPtr<FRHITexture> UVTex = MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_R8G8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, UVTextureRef);
231     Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("Info"), YWidth, YHeight, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::SRGB);
235     Записывает в ShaderResource значение RHICmdList.CreateTexture(Desc)
240     Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
241     Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
242     Объявляет — TShaderMapRef<FYCbCrConvertPS> PixelShader(ShaderMap);
244     Объявляет — FRHIRenderPassInfo RPInfo(ShaderResource, ERenderTargetActions::Load_Store);
245     Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("AvfMediaSampler"))
247     Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
248     Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
250     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
251     Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
252     Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
254     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
255     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
256     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
257     Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
259     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
261     Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, YTex, UVTex, *ColorTransform, MediaShaders::YUVOffset8bits, true)
263     Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
264     Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
265     Вызывает RHICmdList.SetViewport(0, 0, 0.0f, YWidth, YHeight, 1.0f)
267     Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
269     Вызывает RHICmdList.EndRenderPass()
270     Вызывает RHICmdList.Transition(FRHITransitionInfo(ShaderResource, ERHIAccess::RTV, ERHIAccess::SRVMask))
273     Вызывает CFRelease(YTextureRef)
274     Вызывает CFRelease(UVTextureRef)
276   Иначе
278     Объявляет — int32 Width = CVPixelBufferGetWidth(Frame);
279     Объявляет — int32 Height = CVPixelBufferGetHeight(Frame);
281     Объявляет — CVMetalTextureRef TextureRef = nullptr;
282     Объявляет — CVReturn Result = CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, Frame, nullptr, MTLPixelFormatBGRA8Unorm_sRGB, Width, Height, 0, &TextureRef);
283     Вызывает check(Result == kCVReturnSuccess)
284     Вызывает check(TextureRef)
286     Объявляет — IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI();
288     Записывает в ShaderResource значение MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_B8G8R8A8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, TextureRef)
290     Вызывает CFRelease(TextureRef)
294   Если (ShaderResource.IsValid())
296     Если (VideoSample->Initialize(ShaderResource, Dim, OutputDim, SampleTime, SampleDuration, Frame))
298       Вызывает ProcessOutputSample(VideoSample)
302   Ветка препроцессора — #else //WITH_ENGINE
304     Если (CVPixelBufferLockBaseAddress(Frame, kCVPixelBufferLock_ReadOnly) == kCVReturnSuccess)
306       Объявляет — uint8* VideoData = (uint8*)CVPixelBufferGetBaseAddress(Frame);
308       Если (VideoSample->Initialize(VideoData, Dim, OutputDim, FrameStride, SampleTime, SampleDuration))
310         Вызывает ProcessOutputSample(VideoSample)
314       Вызывает CVPixelBufferUnlockBaseAddress(Frame, kCVPixelBufferLock_ReadOnly)
319 Вызывает CVPixelBufferRelease(Frame)
```

<a id="sym-431763"></a>

## FAvfMediaVideoSampler::ProcessOutputSample

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.cpp, строка 322 · function

```
void FAvfMediaVideoSampler::ProcessOutputSample(const TSharedRef<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

Передаёт управление Samples.AddVideo с аргументами Sample. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает Samples.AddVideo(Sample)
```

<a id="sym-431764"></a>

## FAvfMediaVideoSampler::FAvfMediaVideoSampler

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.h, строка 28 · prototype

```
FAvfMediaVideoSampler::FAvfMediaVideoSampler(FMediaSamples & InSamples)
```

[Разбор связанной реализации](symbols-0432.md#sym-431757)

Комментарий исходника

```
Default constructor.
```

<a id="sym-431765"></a>

## FAvfMediaVideoSampler::~FAvfMediaVideoSampler

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.h, строка 31 · prototype

```
FAvfMediaVideoSampler::~FAvfMediaVideoSampler()
```

[Разбор связанной реализации](symbols-0432.md#sym-431758)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-431766"></a>

## FAvfMediaVideoSampler::SetOutput

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.h, строка 42 · prototype

```
void FAvfMediaVideoSampler::SetOutput(AVPlayerItemVideoOutput * Output,float InFrameRate,bool bFullRange=false)
```

[Разбор связанной реализации](symbols-0432.md#sym-431759)

Комментарий исходника

```
Set the video output object to be sampled.

This method must be called on the render thread.

@param Output The output object.
```

<a id="sym-431767"></a>

## FAvfMediaVideoSampler::Tick

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.h, строка 45 · prototype

```
void FAvfMediaVideoSampler::Tick()
```

[Разбор связанной реализации](symbols-0432.md#sym-431761)

Комментарий исходника

```
Tick the video sampler (on the render thread).
```

<a id="sym-431768"></a>

## FAvfMediaVideoSampler::ProcessFrame

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.h, строка 47 · prototype

```
void FAvfMediaVideoSampler::ProcessFrame(CVPixelBufferRef Frame,FTimespan SampleTime,FTimespan SampleDuration)
```

[Разбор связанной реализации](symbols-0432.md#sym-431762)

<a id="sym-431769"></a>

## FAvfMediaVideoSampler::Reset

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.h, строка 49 · prototype

```
void FAvfMediaVideoSampler::Reset()
```

[Разбор связанной реализации](symbols-0432.md#sym-431760)

<a id="sym-431770"></a>

## FAvfMediaVideoSampler::ProcessOutputSample

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Player/AvfMediaVideoSampler.h, строка 53 · prototype

```
void FAvfMediaVideoSampler::ProcessOutputSample(const TSharedRef<IMediaTextureSample,ESPMode::ThreadSafe> & Sample)
```

[Разбор связанной реализации](symbols-0432.md#sym-431763)

<a id="sym-431771"></a>

## AvfMedia::CodecTypeToString

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Shared/AvfMediaUtils.cpp, строка 12 · function

```
FString AvfMedia::CodecTypeToString(CMVideoCodecType CodecType)
```

AST · строки 12–47

```
14 Если (CodecType == kCMVideoCodecType_422YpCbCr8)
14   Возвращает TEXT("422YpCbCr8")
15 Если (CodecType == kCMVideoCodecType_Animation)
15   Возвращает TEXT("Animation")
16 Если (CodecType == kCMVideoCodecType_Cinepak)
16   Возвращает TEXT("Cinepak")
17 Если (CodecType == kCMVideoCodecType_JPEG)
17   Возвращает TEXT("JPEG")
18 Если (CodecType == kCMVideoCodecType_JPEG_OpenDML)
18   Возвращает TEXT("JPEG OpenDML")
19 Если (CodecType == kCMVideoCodecType_SorensonVideo)
19   Возвращает TEXT("Sorenson Video")
20 Если (CodecType == kCMVideoCodecType_SorensonVideo3)
20   Возвращает TEXT("Sorenson Video 3")
21 Если (CodecType == kCMVideoCodecType_H263)
21   Возвращает TEXT("H263")
22 Если (CodecType == kCMVideoCodecType_H264)
22   Возвращает TEXT("H264")
23 Если (CodecType == kCMVideoCodecType_HEVC)
23   Возвращает TEXT("HEVC")
24 Если (CodecType == kCMVideoCodecType_MPEG4Video)
24   Возвращает TEXT("MPEG4 Video")
25 Если (CodecType == kCMVideoCodecType_MPEG2Video)
25   Возвращает TEXT("MPEG2 Video")
26 Если (CodecType == kCMVideoCodecType_MPEG1Video)
26   Возвращает TEXT("MPEG1 Video")
28 Если (CodecType == kCMVideoCodecType_DVCNTSC)
28   Возвращает TEXT("DVC NTSC")
29 Если (CodecType == kCMVideoCodecType_DVCPAL)
29   Возвращает TEXT("DVC PAL")
30 Если (CodecType == kCMVideoCodecType_DVCProPAL)
30   Возвращает TEXT("DVCPro PAL")
31 Если (CodecType == kCMVideoCodecType_DVCPro50NTSC)
31   Возвращает TEXT("DVCPro50 NTSC")
32 Если (CodecType == kCMVideoCodecType_DVCPro50PAL)
32   Возвращает TEXT("DVCPro50 PAL")
33 Если (CodecType == kCMVideoCodecType_DVCPROHD720p60)
33   Возвращает TEXT("DVCPRO HD 720p 60")
34 Если (CodecType == kCMVideoCodecType_DVCPROHD720p50)
34   Возвращает TEXT("DVCPRO HD 720p 50")
35 Если (CodecType == kCMVideoCodecType_DVCPROHD1080i60)
35   Возвращает TEXT("DVCPRO HD 1080i 60")
36 Если (CodecType == kCMVideoCodecType_DVCPROHD1080i50)
36   Возвращает TEXT("DVCPRO HD 1080i 50")
37 Если (CodecType == kCMVideoCodecType_DVCPROHD1080p30)
37   Возвращает TEXT("DVCPRO HD 1080p 30")
38 Если (CodecType == kCMVideoCodecType_DVCPROHD1080p25)
38   Возвращает TEXT("DVCPRO HD 1080p 25")
40 Если (CodecType == kCMVideoCodecType_AppleProRes4444)
40   Возвращает TEXT("Apple ProRes 4444")
41 Если (CodecType == kCMVideoCodecType_AppleProRes422HQ)
41   Возвращает TEXT("Apple ProRes 422 HQ")
42 Если (CodecType == kCMVideoCodecType_AppleProRes422)
42   Возвращает TEXT("Apple ProRes 422")
43 Если (CodecType == kCMVideoCodecType_AppleProRes422LT)
43   Возвращает TEXT("Apple ProRes 422 LT")
44 Если (CodecType == kCMVideoCodecType_AppleProRes422Proxy)
44   Возвращает TEXT("Apple ProRes 422 Proxy")
46 Возвращает TEXT("Unknown")
```

<a id="sym-431772"></a>

## AvfMedia::MediaTypeToString

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Shared/AvfMediaUtils.cpp, строка 50 · function

```
FString AvfMedia::MediaTypeToString(NSString * MediaType)
```

AST с фрагментами · строки 50–83

```
52 Фрагмент с неоднозначным синтаксисом — if ([MediaType isEqualToString : AVMediaTypeAudio]) { return TEXT("Audio"); } if ([MediaType isEqualToString : AVMediaTypeClosedCaption]) { return TEXT("Closed Caption"); } if ([MediaType isEqualToString : AVMediaTypeSubtitle]) { return TEXT("Subtitle"); } if ([MediaType isEqualToString : AVMediaTypeText]) { return TEXT("Text"); } if ([MediaType isEqualToString : AVMediaTypeTimecode]) { return TEXT("Timecode (unsupported)"); } if ([MediaType isEqualToString : AVMediaTypeVideo]) { return TEXT("Video"); } return TEXT("Unknown");
```

<a id="sym-431773"></a>

## AvfMedia::ConvertToIOSPath

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Shared/AvfMediaUtils.cpp, строка 87 · function

```
FString AvfMedia::ConvertToIOSPath(const FString & Filename,bool bForWrite)
```

AST с фрагментами · строки 87–133

```
89 Объявляет — FString Result = Filename;
91 Если (Result.Contains(TEXT("/OnDemandResources/")))
93   Возвращает Result
96 Вызывает Result.ReplaceInline(TEXT("../"), TEXT(""))
97 Вызывает Result.ReplaceInline(TEXT(".."), TEXT(""))
98 Вызывает Result.ReplaceInline(FPlatformProcess::BaseDir(), TEXT(""))
100 Если (bForWrite)
102   Ветка препроцессора — #if FILESHARING_ENABLED
103     Объявляет — static FString WritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
104     Ветка препроцессора — #else
105       Объявляет — static FString WritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
107   Возвращает WritePathBase + Result
109 Иначе
112   Объявляет — FString Value;
115   Объявляет — static bool bHasHostIP = FParse::Value(FCommandLine::Get(), TEXT("filehostip"), Value) || FParse::Value(FCommandLine::Get(), TEXT("streaminghostip"), Value);
116   Объявляет — static bool bIsIterative = FParse::Value(FCommandLine::Get(), TEXT("iterative"), Value);
118   Если (bHasHostIP)
120     Объявляет — static FString ReadPathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
121     Возвращает ReadPathBase + Result
124   Если (bIsIterative)
126     Объявляет — static FString ReadPathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
127     Возвращает ReadPathBase + Result.ToLower()
130   Объявляет — static FString ReadPathBase = FString([[NSBundle mainBundle] bundlePath]) + TEXT("/cookeddata/");
131   Возвращает ReadPathBase + Result.ToLower()
```

<a id="sym-431774"></a>

## AvfMedia::CodecTypeToString

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Shared/AvfMediaUtils.h, строка 22 · prototype

```
FString AvfMedia::CodecTypeToString(CMVideoCodecType CodecType)
```

[Разбор связанной реализации](symbols-0432.md#sym-431771)

Комментарий исходника

```
Convert the given codec type to a human readable string.

@param CodecType The codec type to convert.
@return The codec type's strings representation.
```

<a id="sym-431775"></a>

## AvfMedia::MediaTypeToString

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Shared/AvfMediaUtils.h, строка 30 · prototype

```
FString AvfMedia::MediaTypeToString(NSString * MediaType)
```

[Разбор связанной реализации](symbols-0432.md#sym-431772)

Комментарий исходника

```
Convert the given media type to a human readable string.

@param MediaType The media type to convert.
@return The media type's strings representation.
```

<a id="sym-431776"></a>

## AvfMedia::ConvertToIOSPath

Plugins/Media/AvfMedia/Source/AvfMedia/Private/Shared/AvfMediaUtils.h, строка 40 · prototype

```
FString AvfMedia::ConvertToIOSPath(const FString & Filename,bool bForWrite)
```

[Разбор связанной реализации](symbols-0432.md#sym-431773)

Комментарий исходника

```
Convert the given file name to an iOS compatible file path.

@param Filename The file name to convert.
@param bForWrite
@return The iOS path.
```

<a id="sym-431777"></a>

## FAvfMediaAudioSample::FAvfMediaAudioSample

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 22 · function

```
FAvfMediaAudioSample::FAvfMediaAudioSample()
```

AST · строки 22–29

```
23 Инициализирует — : Channels(0) , Duration(0) , Frames(0) , SampleRate(0) , Time(FTimespan::Zero()) , Format(EMediaAudioSampleFormat::Undefined)
29 Пустое тело функции.
```

<a id="sym-431778"></a>

## FAvfMediaAudioSample::~FAvfMediaAudioSample

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 32 · prototype

```
FAvfMediaAudioSample::~FAvfMediaAudioSample()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431779"></a>

## FAvfMediaAudioSample::GetMutableBuffer

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 41 · function

```
uint8 * FAvfMediaAudioSample::GetMutableBuffer()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Buffer.GetData()
```

<a id="sym-431780"></a>

## FAvfMediaAudioSample::Initialize

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 56 · function

```
bool FAvfMediaAudioSample::Initialize(uint32 InBufferSize,uint32 InFrames,uint32 InChannels,uint32 InSampleRate,FTimespan InTime,FTimespan InDuration,EMediaAudioSampleFormat InFormat=EMediaAudioSampleFormat::Float)
```

AST · строки 56–81

```
65 Если (InBufferSize == 0)
67   Возвращает false
70 Вызывает Buffer.Reset(InBufferSize)
71 Вызывает Buffer.AddUninitialized(InBufferSize)
73 Записывает в Channels значение InChannels
74 Записывает в Frames значение InFrames
75 Записывает в SampleRate значение InSampleRate
76 Записывает в Time значение InTime
77 Записывает в Duration значение InDuration
78 Записывает в Format значение InFormat
80 Возвращает true
```

<a id="sym-431781"></a>

## FAvfMediaAudioSample::GetBuffer

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 87 · function

```
const void * FAvfMediaAudioSample::GetBuffer()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Buffer.GetData()
```

<a id="sym-431782"></a>

## FAvfMediaAudioSample::GetChannels

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 92 · function

```
uint32 FAvfMediaAudioSample::GetChannels() const
```

AST · строки 92–95

```
94 Возвращает Channels
```

<a id="sym-431783"></a>

## FAvfMediaAudioSample::GetDuration

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 97 · function

```
FTimespan FAvfMediaAudioSample::GetDuration() const
```

AST · строки 97–100

```
99 Возвращает Duration
```

<a id="sym-431784"></a>

## FAvfMediaAudioSample::GetFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 102 · function

```
EMediaAudioSampleFormat FAvfMediaAudioSample::GetFormat() const
```

AST · строки 102–105

```
104 Возвращает Format
```

<a id="sym-431785"></a>

## FAvfMediaAudioSample::GetFrames

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 107 · function

```
uint32 FAvfMediaAudioSample::GetFrames() const
```

AST · строки 107–110

```
109 Возвращает Frames
```

<a id="sym-431786"></a>

## FAvfMediaAudioSample::GetSampleRate

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 112 · function

```
uint32 FAvfMediaAudioSample::GetSampleRate() const
```

AST · строки 112–115

```
114 Возвращает SampleRate
```

<a id="sym-431787"></a>

## FAvfMediaAudioSample::GetTime

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaAudioSample.h, строка 117 · function

```
FMediaTimeStamp FAvfMediaAudioSample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-431788"></a>

## FAvfMediaTextureSample::~FAvfMediaTextureSample

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 41 · prototype

```
FAvfMediaTextureSample::~FAvfMediaTextureSample()
```

[Разбор связанной реализации](symbols-0432.md#sym-431639)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-431789"></a>

## FAvfMediaTextureSample::Initialize

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 58 · prototype

```
bool FAvfMediaTextureSample::Initialize(TRefCountPtr<FRHITexture> & InTexture,const FIntPoint & InDim,const FIntPoint & InOutputDim,FTimespan InTime,FTimespan InDuration,CVPixelBufferRef InPixelBuffer=nullptr)
```

[Разбор связанной реализации](symbols-0432.md#sym-431640)

Комментарий исходника

```
Initialize the texture sample with a texture resource.

@param InTexture The texture resource containing the video frame.
@param InDim The sample buffer's width and height (in pixels).
@param InOutputDim The sample's output width and height (in pixels).
@param InTime The sample time (in the player's local clock).
@param InDuration The duration for which the sample is valid.
@param InPixelBuffer Optional CVPixelBuffer to retain for CPU access via GetBuffer().
@return true on success, false otherwise.
```

<a id="sym-431790"></a>

## FAvfMediaTextureSample::GetBuffer

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 93 · prototype

```
const void * FAvfMediaTextureSample::GetBuffer()
```

[Разбор связанной реализации](symbols-0432.md#sym-431642)

<a id="sym-431791"></a>

## FAvfMediaTextureSample::GetDim

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 94 · prototype

```
FIntPoint FAvfMediaTextureSample::GetDim() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431643)

<a id="sym-431792"></a>

## FAvfMediaTextureSample::GetDuration

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 95 · prototype

```
FTimespan FAvfMediaTextureSample::GetDuration() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431644)

<a id="sym-431793"></a>

## FAvfMediaTextureSample::GetFormat

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 96 · prototype

```
EMediaTextureSampleFormat FAvfMediaTextureSample::GetFormat() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431645)

<a id="sym-431794"></a>

## FAvfMediaTextureSample::GetOutputDim

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 97 · prototype

```
FIntPoint FAvfMediaTextureSample::GetOutputDim() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431646)

<a id="sym-431795"></a>

## FAvfMediaTextureSample::GetStride

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 98 · prototype

```
uint32 FAvfMediaTextureSample::GetStride() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431647)

<a id="sym-431796"></a>

## FAvfMediaTextureSample::GetTexture

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 99 · prototype

```
FRHITexture * FAvfMediaTextureSample::GetTexture() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431648)

<a id="sym-431797"></a>

## FAvfMediaTextureSample::GetTime

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 100 · prototype

```
FMediaTimeStamp FAvfMediaTextureSample::GetTime() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431649)

<a id="sym-431798"></a>

## FAvfMediaTextureSample::IsCacheable

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 101 · prototype

```
bool FAvfMediaTextureSample::IsCacheable() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431650)

<a id="sym-431799"></a>

## FAvfMediaTextureSample::IsOutputSrgb

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 102 · prototype

```
bool FAvfMediaTextureSample::IsOutputSrgb() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431651)

<a id="sym-431800"></a>

## FAvfMediaTextureSample::Reset

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 103 · prototype

```
void FAvfMediaTextureSample::Reset()
```

[Разбор связанной реализации](symbols-0432.md#sym-431653)

<a id="sym-431801"></a>

## FAvfMediaTextureSample::ShutdownPoolable

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 107 · prototype

```
void FAvfMediaTextureSample::ShutdownPoolable()
```

[Разбор связанной реализации](symbols-0432.md#sym-431652)

<a id="sym-431802"></a>

## FAvfMediaTextureSample::UnlockAndReleasePixelBuffer

Plugins/Media/AvfMedia/Source/AvfMedia/Public/AvfMediaTextureSample.h, строка 111 · prototype

```
void FAvfMediaTextureSample::UnlockAndReleasePixelBuffer()
```

[Разбор связанной реализации](symbols-0432.md#sym-431654)

<a id="sym-431803"></a>

## IAvfMediaModule::CreatePlayer

Plugins/Media/AvfMedia/Source/AvfMedia/Public/IAvfMediaModule.h, строка 26 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IAvfMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-431804"></a>

## IAvfMediaModule::~IAvfMediaModule

Plugins/Media/AvfMedia/Source/AvfMedia/Public/IAvfMediaModule.h, строка 31 · prototype

```
IAvfMediaModule::~IAvfMediaModule()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-431805"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogAvfMediaCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-431806"></a>

## FAvfMediaCaptureModule::EnumerateCaptureDevices

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 61 · function

```
void FAvfMediaCaptureModule::EnumerateCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos,EMediaCaptureDeviceType TargetDeviceType)
```

AST с фрагментами · строки 61–131

```
63 Объявляет — SCOPED_AUTORELEASE_POOL NSMutableArray* DeviceTypes = [[NSMutableArray alloc] init];
67 Объявляет — FString Scheme;
68 Объявляет — AVMediaType MediaType;
69 Если (TargetDeviceType == EMediaCaptureDeviceType::Audio)
71   Записывает в Scheme значение TEXT("audcap://")
72   Записывает в MediaType значение AVMediaTypeAudio
73   Ветка препроцессора — #if USE_NEW_CAPTURE_DEVICE_TYPE_API
74     Фрагмент с неоднозначным синтаксисом — [DeviceTypes addObject: AVCaptureDeviceTypeMicrophone]
74     Операция — ;
75     Ветка препроцессора — #else
76       Фрагмент с неоднозначным синтаксисом — [DeviceTypes addObject: AVCaptureDeviceTypeBuiltInMicrophone]
76       Операция — ;
79 Иначе
79   Если (TargetDeviceType == EMediaCaptureDeviceType::Video)
81     Записывает в Scheme значение TEXT("vidcap://")
82     Записывает в MediaType значение AVMediaTypeVideo
83     Фрагмент с неоднозначным синтаксисом — [DeviceTypes addObject: AVCaptureDeviceTypeBuiltInWideAngleCamera]
83     Операция — ;
85     Ветка препроцессора — #if PLATFORM_IOS
86       Фрагмент с неоднозначным синтаксисом — [DeviceTypes addObject: AVCaptureDeviceTypeBuiltInUltraWideCamera]; [DeviceTypes addObject: AVCaptureDeviceTypeBuiltInTelephotoCamera]
87       Операция — ;
90     Ветка препроцессора — #if USE_NEW_CAPTURE_DEVICE_TYPE_API
91       Фрагмент с неоднозначным синтаксисом — [DeviceTypes addObject: AVCaptureDeviceTypeExternal]
91       Операция — ;
92       Ветка препроцессора — #elif PLATFORM_MAC
95         Фрагмент с неоднозначным синтаксисом — [DeviceTypes addObject: AVCaptureDeviceTypeExternalUnknown]
95         Операция — ;
99 Если ([DeviceTypes count] == 0)
101   Завершает вызов без значения
104 Объявляет — AVCaptureDeviceDiscoverySession* LocalDiscoverySession = [AVCaptureDeviceDiscoverySession discoverySessionWithDeviceTypes: DeviceTypes mediaType: nil position: AVCaptureDevicePositionUnspecified];
107 Если (LocalDiscoverySession != nil)
109   Объявляет — NSArray<AVCaptureDevice*>* Devices = LocalDiscoverySession.devices;
110   Цикл — for(uint32 i = 0; i < Devices.count; ++i)
112     Объявляет — AVCaptureDevice* AvailableDevice = Devices[i];
116     Если (![AvailableDevice hasMediaType: MediaType]) { continue; } FMediaCaptureDeviceInfo DeviceInfo; DeviceInfo.Type = TargetDeviceType
123       Операция — ;
124     Записывает в DeviceInfo.DisplayName значение FText::FromString(FString(AvailableDevice.localizedName))
125     Записывает в DeviceInfo.Url значение Scheme + FString(AvailableDevice.uniqueID)
126     Записывает в DeviceInfo.Info значение FString(AvailableDevice.manufacturer)
128     Вызывает OutDeviceInfos.Add(MoveTemp(DeviceInfo))
```

<a id="sym-431807"></a>

## FAvfMediaCaptureModule::EnumerateAudioCaptureDevices

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 135 · function

```
void FAvfMediaCaptureModule::EnumerateAudioCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

Передаёт управление EnumerateCaptureDevices с аргументами OutDeviceInfos, EMediaCaptureDeviceType::Audio. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает EnumerateCaptureDevices(OutDeviceInfos, EMediaCaptureDeviceType::Audio)
```

<a id="sym-431808"></a>

## FAvfMediaCaptureModule::EnumerateVideoCaptureDevices

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 140 · function

```
void FAvfMediaCaptureModule::EnumerateVideoCaptureDevices(TArray<FMediaCaptureDeviceInfo> & OutDeviceInfos)
```

Передаёт управление EnumerateCaptureDevices с аргументами OutDeviceInfos, EMediaCaptureDeviceType::Video. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает EnumerateCaptureDevices(OutDeviceInfos, EMediaCaptureDeviceType::Video)
```

<a id="sym-431809"></a>

## FAvfMediaCaptureModule::CanPlayUrl

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 147 · function

```
bool FAvfMediaCaptureModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 147–150

```
149 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-431810"></a>

## FAvfMediaCaptureModule::GetPlayabilityConfidenceScore

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 152 · function

```
int32 FAvfMediaCaptureModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 152–179

```
154 Объявляет — FString Scheme;
155 Объявляет — FString Location;
158 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
160   Если (OutErrors != nullptr)
162     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
165   Возвращает 0
168 Если (!SupportedUriSchemes.Contains(Scheme))
170   Если (OutErrors != nullptr)
172     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
175   Возвращает 0
178 Возвращает 100
```

<a id="sym-431811"></a>

## FAvfMediaCaptureModule::CreatePlayer

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 181 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FAvfMediaCaptureModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 181–184

```
183 Возвращает MakeShared<FAvfMediaCapturePlayer, ESPMode::ThreadSafe>(EventSink)
```

<a id="sym-431812"></a>

## FAvfMediaCaptureModule::GetDisplayName

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 186 · function

```
FText FAvfMediaCaptureModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaCaptureDisplayName", "Apple AV Foundation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает LOCTEXT("MediaCaptureDisplayName", "Apple AV Foundation")
```

<a id="sym-431813"></a>

## FAvfMediaCaptureModule::GetPlayerName

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 191 · function

```
FName FAvfMediaCaptureModule::GetPlayerName() const
```

AST · строки 191–195

```
193 Объявляет — static FName PlayerName(TEXT("AvfMediaCapture"));
194 Возвращает PlayerName
```

<a id="sym-431814"></a>

## FAvfMediaCaptureModule::GetPlayerPluginGUID

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 197 · function

```
FGuid FAvfMediaCaptureModule::GetPlayerPluginGUID() const
```

AST · строки 197–201

```
199 Объявляет — static FGuid PlayerPluginGUID(0xcf78bfd2, 0x0c1111ed, 0x861d0242, 0xac120002);
200 Возвращает PlayerPluginGUID
```

<a id="sym-431815"></a>

## FAvfMediaCaptureModule::GetSupportedPlatforms

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 203 · function

```
const TArray<FString> & FAvfMediaCaptureModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 203–206

```
205 Возвращает SupportedPlatforms
```

<a id="sym-431816"></a>

## FAvfMediaCaptureModule::SupportsFeature

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 208 · function

```
bool FAvfMediaCaptureModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 208–212

```
210 Возвращает ((Feature == EMediaFeature::AudioSamples) || (Feature == EMediaFeature::VideoSamples))
```

<a id="sym-431817"></a>

## FAvfMediaCaptureModule::StartupModule

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 218 · function

```
void FAvfMediaCaptureModule::StartupModule()
```

AST · строки 218–235

```
221 Вызывает SupportedUriSchemes.Add(TEXT("vidcap"))
222 Вызывает SupportedUriSchemes.Add(TEXT("audcap"))
225 Вызывает SupportedPlatforms.Add(TEXT("Mac"))
226 Вызывает SupportedPlatforms.Add(TEXT("iOS"))
229 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
230 Если (MediaModule != nullptr)
232   Вызывает MediaModule->RegisterPlayerFactory(*this)
233   Вызывает MediaModule->RegisterCaptureSupport(*this)
```

<a id="sym-431818"></a>

## FAvfMediaCaptureModule::ShutdownModule

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 237 · function

```
void FAvfMediaCaptureModule::ShutdownModule()
```

AST · строки 237–246

```
240 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
241 Если (MediaModule != nullptr)
243   Вызывает MediaModule->UnregisterPlayerFactory(*this)
244   Вызывает MediaModule->UnregisterCaptureSupport(*this)
```

<a id="sym-431819"></a>

## IMPLEMENT_MODULE

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCaptureModule.cpp, строка 260 · prototype

```
IMPLEMENT_MODULE(FAvfMediaCaptureModule,AvfMediaCapture)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-431820"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/AvfMediaCapturePrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvfMediaCapture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the AvfMediaCapture module.
```

<a id="sym-431821"></a>

## sampleBufferCallback

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCaptureHelper.cpp, строка 312 · prototype

```
self. sampleBufferCallback(sampleBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-431822"></a>

## notificationCallback

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCaptureHelper.cpp, строка 320 · prototype

```
self. notificationCallback(notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-431823"></a>

## FStringFromAppleFourCharWordCode

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 15 · function

```
FString FStringFromAppleFourCharWordCode(uint32 Word)
```

AST · строки 15–26

```
17 Объявляет — char TypeCode[5];
19 Записывает в TypeCode[0] значение ((char*)&Word)[3]
20 Записывает в TypeCode[1] значение ((char*)&Word)[2]
21 Записывает в TypeCode[2] значение ((char*)&Word)[1]
22 Записывает в TypeCode[3] значение ((char*)&Word)[0]
23 Записывает в TypeCode[4] значение 0
25 Возвращает FString((char*)(&TypeCode))
```

<a id="sym-431824"></a>

## InterleaveCopy

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 29 · function

```
void InterleaveCopy(void * DestPtr,void * SrcPtr,size_t NumChannels,size_t NumFrames,size_t SrcFrameOffset,size_t SrcNumFrames)
```

AST · строки 29–42

```
31 Объявляет — T* DestPtrType = (T*)DestPtr;
32 Объявляет — T* SrcPtrType = (T*)SrcPtr;
34 Цикл — for(size_t SrcFrameIdx = 0;SrcFrameIdx < SrcNumFrames;++SrcFrameIdx)
36   Объявляет — size_t GlobalSrcFrameIdx = SrcFrameOffset + SrcFrameIdx;
37   Объявляет — size_t ChannelIdx = GlobalSrcFrameIdx / NumFrames;
38   Объявляет — size_t DestFrameIdx = (NumChannels * (GlobalSrcFrameIdx % NumFrames)) + ChannelIdx;
40   Записывает в DestPtrType[DestFrameIdx] значение SrcPtrType[SrcFrameIdx]
```

<a id="sym-431825"></a>

## FAvfMediaCapturePlayer::FAvfMediaCapturePlayer

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 44 · function

```
FAvfMediaCapturePlayer::FAvfMediaCapturePlayer(IMediaEventSink & InEventSink)
```

AST · строки 44–55

```
45 Инициализирует — : EventSink(InEventSink) , MediaSamples(MakeShared<FMediaSamples, ESPMode::ThreadSafe>()) , MediaCaptureHelper(nil) , MetalTextureCache(NULL) , CurrentRate(0.f) , CurrentTime(FTimespan::MinValue()) #if PLATFORM_MAC && WITH_EDITOR , ThrottleDuration(0.0) , LastConsumedTimeStamp(0.0)
55 Пустое тело функции.
```

<a id="sym-431826"></a>

## FAvfMediaCapturePlayer::~FAvfMediaCapturePlayer

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 57 · function

```
FAvfMediaCapturePlayer::~FAvfMediaCapturePlayer()
```

AST · строки 57–66

```
59 Вызывает Close()
61 Если (MetalTextureCache != NULL)
63   Вызывает CFRelease(MetalTextureCache)
64   Записывает в MetalTextureCache значение NULL
```

<a id="sym-431827"></a>

## FAvfMediaCapturePlayer::GetCache

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 70 · function

```
IMediaCache & FAvfMediaCapturePlayer::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 70–73

```
72 Возвращает *this
```

<a id="sym-431828"></a>

## FAvfMediaCapturePlayer::GetControls

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 75 · function

```
IMediaControls & FAvfMediaCapturePlayer::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 75–78

```
77 Возвращает *this
```

<a id="sym-431829"></a>

## FAvfMediaCapturePlayer::GetInfo

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 80 · function

```
FString FAvfMediaCapturePlayer::GetInfo() const
```

Возвращает результат FString с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FString("")
```

<a id="sym-431830"></a>

## FAvfMediaCapturePlayer::GetPlayerPluginGUID

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 85 · function

```
FGuid FAvfMediaCapturePlayer::GetPlayerPluginGUID() const
```

AST · строки 85–89

```
87 Объявляет — static FGuid PlayerPluginGUID(0xcf78bfd2, 0x0c1111ed, 0x861d0242, 0xac120002);
88 Возвращает PlayerPluginGUID
```

<a id="sym-431831"></a>

## FAvfMediaCapturePlayer::GetSamples

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 91 · function

```
IMediaSamples & FAvfMediaCapturePlayer::GetSamples()
```

Границы Ctags · строки 91–94

```
93 Возвращает *MediaSamples.Get()
```

<a id="sym-431832"></a>

## FAvfMediaCapturePlayer::GetStats

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 96 · function

```
FString FAvfMediaCapturePlayer::GetStats() const
```

Возвращает результат FString с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FString("")
```

<a id="sym-431833"></a>

## FAvfMediaCapturePlayer::GetTracks

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 101 · function

```
IMediaTracks & FAvfMediaCapturePlayer::GetTracks()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 101–104

```
103 Возвращает *this
```

<a id="sym-431834"></a>

## FAvfMediaCapturePlayer::GetUrl

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 106 · function

```
FString FAvfMediaCapturePlayer::GetUrl() const
```

AST · строки 106–109

```
108 Возвращает URL
```

<a id="sym-431835"></a>

## FAvfMediaCapturePlayer::GetMediaName

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 111 · function

```
FText FAvfMediaCapturePlayer::GetMediaName() const
```

AST с фрагментами · строки 111–119

```
113 Объявляет — FScopeLock Lock(&CriticalSection);
114 Если (MediaCaptureHelper != nil)
116   Возвращает FText::FromString(FString([MediaCaptureHelper getCaptureDeviceName]))
118 Возвращает FText()
```

<a id="sym-431836"></a>

## FAvfMediaCapturePlayer::GetView

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 121 · function

```
IMediaView & FAvfMediaCapturePlayer::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 121–124

```
123 Возвращает *this
```

<a id="sym-431837"></a>

## FAvfMediaCapturePlayer::Close

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 126 · function

```
void FAvfMediaCapturePlayer::Close()
```

AST с фрагментами · строки 126–148

```
128 Операция — SCOPED_AUTORELEASE_POOL
130 Объявляет — FScopeLock Lock(&CriticalSection);
132 Записывает в CurrentRate значение 0.f
133 Записывает в CurrentTime значение FTimespan::MinValue()
134 Записывает в URL значение FString()
136 Ветка препроцессора — #if PLATFORM_MAC && WITH_EDITOR
137   Записывает в ThrottleDuration значение 0.0
138   Записывает в LastConsumedTimeStamp значение 0.0
141 Если (MediaCaptureHelper != nil)
143   Фрагмент с неоднозначным синтаксисом — [MediaCaptureHelper release]
143   Операция — ;
144   Записывает в MediaCaptureHelper значение nil
146   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaClosed)
```

<a id="sym-431838"></a>

## FAvfMediaCapturePlayer::HandleAuthStatusError

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 150 · function

```
void FAvfMediaCapturePlayer::HandleAuthStatusError(EAvfMediaCaptureAuthStatus AuthStatus,AVMediaType MediaType)
```

AST · строки 150–193

```
152 Объявляет — FString ErrorString;
154 Выбор ветви — switch(AuthStatus)
156   Ветка EAvfMediaCaptureAuthStatus::Authorized
157   Ветка EAvfMediaCaptureAuthStatus::NotDetermined
160     Выходит из ближайшего цикла или switch — break;
162   Ветка EAvfMediaCaptureAuthStatus::MissingInfoPListEntry
164     Записывает в ErrorString значение NSLOCTEXT("AvfMediaCapture", "AvfMediaCapture_DeviceFail_MissingInfoPListEntry", "Cannot start capture: Missing Info.plist entry: ").ToString() + (MediaType == AVMediaTypeVideo ? TEXT("\"NSCameraUsageDescription\"") : TEXT("\"NSMicrophoneUsageDescription\""))
165     Выходит из ближайшего цикла или switch — break;
167   Ветка EAvfMediaCaptureAuthStatus::Restricted
169     Записывает в ErrorString значение NSLOCTEXT("AvfMediaCapture", "AvfMediaCapture_DeviceFail_Restricted", "Cannot start capture: Restricted").ToString()
170     Выходит из ближайшего цикла или switch — break;
172   Ветка EAvfMediaCaptureAuthStatus::Denied
174     Записывает в ErrorString значение NSLOCTEXT("AvfMediaCapture", "AvfMediaCapture_DeviceFail_Denied", "Cannot start capture: Denied").ToString()
175     Выходит из ближайшего цикла или switch — break;
177   Ветка default
179     Записывает в ErrorString значение NSLOCTEXT("AvfMediaCapture", "AvfMediaCapture_DeviceFail_Unknown", "Cannot start capture: Unknown reason").ToString()
180     Выходит из ближайшего цикла или switch — break;
184 Если (ErrorString.Len() > 0)
186   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
188   Обновляет ErrorString операцией += с FString(TEXT(" (")) + URL + FString(TEXT(")"))
189   Объявляет — FText Msg = FText::FromString(ErrorString);
190   Объявляет — FText Title = NSLOCTEXT("AvfMediaCapture", "AvfMediaCapture_DeviceFail", "Capture Device Start Failed");
191   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Msg, Title)
```

<a id="sym-431839"></a>

## FAvfMediaCapturePlayer::CreateCaptureSession

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 195 · function

```
void FAvfMediaCapturePlayer::CreateCaptureSession(NSString * DeviceIDString,AVMediaType MediaType)
```

AST с фрагментами · строки 195–224

```
197 Операция — SCOPED_AUTORELEASE_POOL
199 Объявляет — FScopeLock Lock(&CriticalSection);
201 Если (MediaCaptureHelper == nil)
204   Операция — MediaCaptureHelper
204   Фрагмент с неоднозначным синтаксисом — = [[AvfMediaCaptureHelper alloc] init: MediaType]
205   Объявляет — BOOL bResult = [MediaCaptureHelper setupCaptureSession: DeviceIDString sampleBufferCallback: ^(CMSampleBufferRef SampleBuffer) { this->NewSampleBufferAvailable(SampleBuffer); } notificationCallback:^(NSNotification* Notification) { this->CaptureSystemNotification(Notification); }];
214   Если (bResult)
216     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpened)
217     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
219   Иначе
221     Вызывает Close()
```

<a id="sym-431840"></a>

## FAvfMediaCapturePlayer::Open

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 226 · function

```
bool FAvfMediaCapturePlayer::Open(const FString & Url,const IMediaOptions * Options)
```

AST с фрагментами · строки 226–288

```
228 Операция — SCOPED_AUTORELEASE_POOL
230 Вызывает Close()
232 Объявляет — FScopeLock Lock(&CriticalSection);
234 Объявляет — FString DeviceType;
235 Объявляет — FString DeviceID;
237 Вызывает Url.Split(TEXT("://"), &DeviceType, &DeviceID)
239 Если ((DeviceType.StartsWith(TEXT("vidcap")) || DeviceType.StartsWith(TEXT("audcap"))) && DeviceID.Len() > 0)
241   Записывает в URL значение Url
242   Объявляет — AVMediaType MediaType = DeviceType.StartsWith(TEXT("vidcap")) ? AVMediaTypeVideo : AVMediaTypeAudio;
244   Объявляет — NSString* nsDeviceID = DeviceID.GetNSString();
246   Объявляет — EAvfMediaCaptureAuthStatus CaptureAuthStatus = [AvfMediaCaptureHelper authorizationStatusForMediaType:MediaType];
247   Выбор ветви — switch(CaptureAuthStatus)
249     Ветка EAvfMediaCaptureAuthStatus::Authorized
251       Вызывает CreateCaptureSession(nsDeviceID, MediaType)
252       Выходит из ближайшего цикла или switch — break;
254     Ветка EAvfMediaCaptureAuthStatus::NotDetermined
256       Объявляет — TWeakPtr<FAvfMediaCapturePlayer, ESPMode::ThreadSafe> WeakPtr = this->AsWeak();
257       Фрагмент с неоднозначным синтаксисом — [AvfMediaCaptureHelper requestAccessForMediaType:MediaType completionCallback:^(EAvfMediaCaptureAuthStatus ResultStatus) { TSharedPtr<FAvfMediaCapturePlayer, ESPMode::ThreadSafe> StrongPtr = WeakPtr.Pin()
259       Операция — ;
260       Если (StrongPtr.IsValid())
262         Если (ResultStatus == EAvfMediaCaptureAuthStatus::Authorized)
264           Вызывает StrongPtr->CreateCaptureSession(nsDeviceID, MediaType)
266         Иначе
268           Вызывает StrongPtr->HandleAuthStatusError(ResultStatus, MediaType)
271       Фрагмент с неоднозначным синтаксисом — ]
271       Операция — ;
272       Выходит из ближайшего цикла или switch — break;
274   Ветка EAvfMediaCaptureAuthStatus::MissingInfoPListEntry
275   Ветка EAvfMediaCaptureAuthStatus::Restricted
276   Ветка EAvfMediaCaptureAuthStatus::Denied
277   Ветка default
279     Вызывает HandleAuthStatusError(CaptureAuthStatus, MediaType)
280     Выходит из ближайшего цикла или switch — break;
284 Возвращает MediaCaptureHelper != nil || CaptureAuthStatus == EAvfMediaCaptureAuthStatus::NotDetermined
```

<a id="sym-431841"></a>

## FAvfMediaCapturePlayer::Open

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 290 · function

```
bool FAvfMediaCapturePlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 290–294

```
293 Возвращает false
```

<a id="sym-431842"></a>

## FAvfMediaCapturePlayer::GetPlayerFeatureFlag

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 296 · function

```
bool FAvfMediaCapturePlayer::GetPlayerFeatureFlag(EFeatureFlag Flag) const
```

AST · строки 296–299

```
298 Возвращает Flag == EFeatureFlag::PlayerSelectsDefaultTracks ? true : false
```

<a id="sym-431843"></a>

## FAvfMediaCapturePlayer::GetAudioTrackFormat

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 303 · function

```
bool FAvfMediaCapturePlayer::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST с фрагментами · строки 303–336

```
305 Операция — SCOPED_AUTORELEASE_POOL
307 Объявляет — FScopeLock Lock(&CriticalSection);
308 Если (TrackIndex == 0 && FormatIndex >= 0)
310   Объявляет — NSArray<AVCaptureDeviceFormat*>* deviceFormats = [MediaCaptureHelper getCaptureDeviceAvailableFormats];
312   Если (FormatIndex < deviceFormats.count)
314     Объявляет — AVCaptureDeviceFormat* availableFormat = deviceFormats[FormatIndex];
316     Если (CMFormatDescriptionGetMediaType(availableFormat.formatDescription) == kCMMediaType_Audio)
318       Объявляет — CMAudioFormatDescriptionRef AudioFormatDescription = (CMAudioFormatDescriptionRef)availableFormat.formatDescription;
319       Объявляет — AudioStreamBasicDescription const* ASBD = CMAudioFormatDescriptionGetStreamBasicDescription(AudioFormatDescription);
321       Записывает в OutFormat.BitsPerSample значение ASBD->mBitsPerChannel
322       Записывает в OutFormat.NumChannels значение ASBD->mChannelsPerFrame
323       Записывает в OutFormat.SampleRate значение (uint32)ASBD->mSampleRate
324       Записывает в OutFormat.TypeName значение FStringFromAppleFourCharWordCode(ASBD->mFormatID)
326       Если ((ASBD->mFormatFlags & kAudioFormatFlagIsNonMixable) != 0)
328         Обновляет OutFormat.TypeName операцией += с TEXT(" (Non-Mixable)")
331       Возвращает true
335 Возвращает false
```

<a id="sym-431844"></a>

## FAvfMediaCapturePlayer::GetNumTracks

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 338 · function

```
int32 FAvfMediaCapturePlayer::GetNumTracks(EMediaTrackType TrackType) const
```

AST с фрагментами · строки 338–354

```
340 Операция — SCOPED_AUTORELEASE_POOL
342 Объявляет — FScopeLock Lock(&CriticalSection);
343 Если (MediaCaptureHelper != nil)
345   Объявляет — AVMediaType MediaType = [MediaCaptureHelper getCaptureDeviceMediaType];
346   Если ( (TrackType == EMediaTrackType::Video && MediaType == AVMediaTypeVideo) || (TrackType == EMediaTrackType::Audio && MediaType == AVMediaTypeAudio) )
350     Возвращает 1
353 Возвращает 0
```

<a id="sym-431845"></a>

## FAvfMediaCapturePlayer::GetNumTrackFormats

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 356 · function

```
int32 FAvfMediaCapturePlayer::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST с фрагментами · строки 356–389

```
358 Операция — SCOPED_AUTORELEASE_POOL
360 Если (TrackIndex == 0)
362   Объявляет — FScopeLock Lock(&CriticalSection);
363   Если (MediaCaptureHelper != nil)
365     Объявляет — AVMediaType MediaType;
366     Выбор ветви — switch (TrackType)
367       Ветка EMediaTrackType::Audio
368         Записывает в MediaType значение AVMediaTypeAudio
369         Выходит из ближайшего цикла или switch — break;
370       Ветка EMediaTrackType::Video
371         Записывает в MediaType значение AVMediaTypeVideo
372         Выходит из ближайшего цикла или switch — break;
373       Ветка default
374         Возвращает 0
377     Фрагмент с неоднозначным синтаксисом — if ([[MediaCaptureHelper getCaptureDeviceMediaType] isEqualToString: MediaType]) { return [[MediaCaptureHelper getCaptureDeviceAvailableFormats] count];
381   Иначе
383     Возвращает 0
```

<a id="sym-431846"></a>

## FAvfMediaCapturePlayer::GetSelectedTrack

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 391 · function

```
int32 FAvfMediaCapturePlayer::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST с фрагментами · строки 391–407

```
393 Операция — SCOPED_AUTORELEASE_POOL
395 Объявляет — FScopeLock Lock(&CriticalSection);
396 Если (MediaCaptureHelper != nil)
398   Объявляет — AVMediaType MediaType = [MediaCaptureHelper getCaptureDeviceMediaType];
399   Если ( (TrackType == EMediaTrackType::Video && MediaType == AVMediaTypeVideo) || (TrackType == EMediaTrackType::Audio && MediaType == AVMediaTypeAudio) )
403     Возвращает 0
406 Возвращает INDEX_NONE
```

<a id="sym-431847"></a>

## FAvfMediaCapturePlayer::GetTrackDisplayName

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 409 · function

```
FText FAvfMediaCapturePlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает FText()
```

<a id="sym-431848"></a>

## FAvfMediaCapturePlayer::GetTrackFormat

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 414 · function

```
int32 FAvfMediaCapturePlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST с фрагментами · строки 414–433

```
416 Операция — SCOPED_AUTORELEASE_POOL
418 Если (TrackIndex == 0)
420   Объявляет — FScopeLock Lock(&CriticalSection);
421   Если (MediaCaptureHelper != nil)
423     Объявляет — AVMediaType MediaType = [MediaCaptureHelper getCaptureDeviceMediaType];
424     Если ( (TrackType == EMediaTrackType::Video && MediaType == AVMediaTypeVideo) || (TrackType == EMediaTrackType::Audio && MediaType == AVMediaTypeAudio) )
428       Возвращает [MediaCaptureHelper getCaptureDeviceActiveFormatIndex]
432 Возвращает INDEX_NONE
```

<a id="sym-431849"></a>

## FAvfMediaCapturePlayer::GetTrackLanguage

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 435 · function

```
FString FAvfMediaCapturePlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает FString()
```

<a id="sym-431850"></a>

## FAvfMediaCapturePlayer::GetTrackName

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 440 · function

```
FString FAvfMediaCapturePlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает FString()
```

<a id="sym-431851"></a>

## FAvfMediaCapturePlayer::GetVideoTrackFormat

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 445 · function

```
bool FAvfMediaCapturePlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST с фрагментами · строки 445–496

```
447 Операция — SCOPED_AUTORELEASE_POOL
449 Объявляет — FScopeLock Lock(&CriticalSection);
451 Если (TrackIndex == 0 && FormatIndex >= 0)
453   Объявляет — NSArray<AVCaptureDeviceFormat*>* deviceFormats = [MediaCaptureHelper getCaptureDeviceAvailableFormats];
454   Если (FormatIndex < deviceFormats.count)
456     Объявляет — AVCaptureDeviceFormat* availableFormat = deviceFormats[FormatIndex];
457     Если (CMFormatDescriptionGetMediaType(availableFormat.formatDescription) == kCMMediaType_Video)
459       Объявляет — float fMinRate = FLT_MAX;
460       Объявляет — float fMaxRate = FLT_MIN;
462       Объявляет — NSArray<AVFrameRateRange*>* rateRanges = availableFormat.videoSupportedFrameRateRanges;
463       Цикл — for(uint32 i = 0;i < rateRanges.count;++i)
465         Объявляет — AVFrameRateRange* range = rateRanges[i];
466         Если (range.maxFrameRate > fMaxRate)
468           Записывает в fMaxRate значение range.maxFrameRate
470         Если (range.minFrameRate < fMinRate)
472           Записывает в fMinRate значение range.minFrameRate
477       Если (fMinRate > fMaxRate)
479         Записывает в fMinRate значение fMaxRate = 30.f
482       Объявляет — CMVideoDimensions Dimensions = CMVideoFormatDescriptionGetDimensions(availableFormat.formatDescription);
484       Записывает в OutFormat.Dim значение FIntPoint(Dimensions.width, Dimensions.height)
485       Записывает в OutFormat.FrameRate значение fMaxRate
486       Записывает в OutFormat.FrameRates значение TRange<float>(fMinRate, fMaxRate)
488       Объявляет — FourCharCode subTypeCode = CMFormatDescriptionGetMediaSubType(availableFormat.formatDescription);
489       Записывает в OutFormat.TypeName значение FStringFromAppleFourCharWordCode(subTypeCode)
491       Возвращает true
495 Возвращает false
```

<a id="sym-431852"></a>

## FAvfMediaCapturePlayer::SelectTrack

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 498 · function

```
bool FAvfMediaCapturePlayer::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

Результат определяет оператор == для левого операнда TrackIndex и правого операнда 0.

AST · строки 498–501

```
500 Возвращает TrackIndex == 0
```

<a id="sym-431853"></a>

## FAvfMediaCapturePlayer::SetTrackFormat

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 503 · function

```
bool FAvfMediaCapturePlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST с фрагментами · строки 503–519

```
505 Операция — SCOPED_AUTORELEASE_POOL
507 Если (TrackIndex == 0)
509   Объявляет — FScopeLock Lock(&CriticalSection);
510   Если (TrackType == EMediaTrackType::Video || TrackType == EMediaTrackType::Audio)
512     Фрагмент с неоднозначным синтаксисом — if ([MediaCaptureHelper setCaptureDeviceActiveFormatIndex:FormatIndex]) { return true; }
518 Возвращает false
```

<a id="sym-431854"></a>

## FAvfMediaCapturePlayer::CanControl

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 523 · function

```
bool FAvfMediaCapturePlayer::CanControl(EMediaControl Control) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 523–526

```
525 Возвращает false
```

<a id="sym-431855"></a>

## FAvfMediaCapturePlayer::GetDuration

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 528 · function

```
FTimespan FAvfMediaCapturePlayer::GetDuration() const
```

Возвращает результат FTimespan::MaxValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает FTimespan::MaxValue()
```

<a id="sym-431856"></a>

## FAvfMediaCapturePlayer::GetRate

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 533 · function

```
float FAvfMediaCapturePlayer::GetRate() const
```

AST · строки 533–537

```
535 Объявляет — FScopeLock Lock(&CriticalSection);
536 Возвращает CurrentRate
```

<a id="sym-431857"></a>

## FAvfMediaCapturePlayer::GetState

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 539 · function

```
EMediaState FAvfMediaCapturePlayer::GetState() const
```

AST с фрагментами · строки 539–556

```
541 Операция — SCOPED_AUTORELEASE_POOL
543 Объявляет — FScopeLock Lock(&CriticalSection);
544 Если (MediaCaptureHelper != nil)
546   Если (CurrentRate == 0.f && ![MediaCaptureHelper isCaptureRunning]) { return EMediaState::Paused; }
550     Операция — else { return EMediaState::Playing
```

<a id="sym-431858"></a>

## FAvfMediaCapturePlayer::GetStatus

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 558 · function

```
EMediaStatus FAvfMediaCapturePlayer::GetStatus() const
```

AST · строки 558–561

```
560 Возвращает EMediaStatus::None
```

<a id="sym-431859"></a>

## FAvfMediaCapturePlayer::GetSupportedRates

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 563 · function

```
TRangeSet<float> FAvfMediaCapturePlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

AST · строки 563–571

```
565 Объявляет — TRangeSet<float> Result;
567 Вызывает Result.Add(TRange<float>{0.0f})
568 Вызывает Result.Add(TRange<float>{1.0f})
570 Возвращает Result
```

<a id="sym-431860"></a>

## FAvfMediaCapturePlayer::GetTime

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 573 · function

```
FTimespan FAvfMediaCapturePlayer::GetTime() const
```

AST · строки 573–577

```
575 Объявляет — FScopeLock Lock(&CriticalSection);
576 Возвращает CurrentTime
```

<a id="sym-431861"></a>

## FAvfMediaCapturePlayer::IsLooping

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 579 · function

```
bool FAvfMediaCapturePlayer::IsLooping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 579–582

```
581 Возвращает false
```

<a id="sym-431862"></a>

## FAvfMediaCapturePlayer::Seek

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 584 · function

```
bool FAvfMediaCapturePlayer::Seek(const FTimespan & Time)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 584–587

```
586 Возвращает false
```

<a id="sym-431863"></a>

## FAvfMediaCapturePlayer::SetLooping

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 589 · function

```
bool FAvfMediaCapturePlayer::SetLooping(bool Looping)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 589–592

```
591 Возвращает false
```

<a id="sym-431864"></a>

## FAvfMediaCapturePlayer::SetRate

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 594 · function

```
bool FAvfMediaCapturePlayer::SetRate(float Rate)
```

AST с фрагментами · строки 594–613

```
596 Объявляет — SCOPED_AUTORELEASE_POOL FScopeLock Lock(&CriticalSection);
599 Если (Rate != CurrentRate)
601   Если (Rate == 0.f && CurrentRate != 0.f)
603     Фрагмент с неоднозначным синтаксисом — [MediaCaptureHelper stopCaptureSession]
603     Операция — ;
605   Иначе
605     Если (Rate != 0.f && CurrentRate == 0.f)
607       Фрагмент с неоднозначным синтаксисом — [MediaCaptureHelper startCaptureSession]
607       Операция — ;
610   Записывает в CurrentRate значение Rate
612 Возвращает true
```

<a id="sym-431865"></a>

## FAvfMediaCapturePlayer::CaptureSystemNotification

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 615 · function

```
void FAvfMediaCapturePlayer::CaptureSystemNotification(NSNotification * Notification)
```

AST с фрагментами · строки 615–649

```
617 Объявляет — NSString* NotificationName = Notification.name;
618 Если (NotificationName == AVCaptureSessionRuntimeErrorNotification)
620   Вызывает Close()
622 Иначе
622   Если (NotificationName == AVCaptureSessionDidStartRunningNotification)
624     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
626   Иначе
626     Если (NotificationName == AVCaptureSessionDidStopRunningNotification)
628       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackSuspended)
630     Иначе
630       Если (NotificationName == AVCaptureSessionWasInterruptedNotification)
632         Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackSuspended)
634       Иначе
634         Если (NotificationName == AVCaptureSessionInterruptionEndedNotification)
636           Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
638 Ветка препроцессора — #if PLATFORM_MAC && WITH_EDITOR
639   Объявляет — else if (NotificationName == NSApplicationDidBecomeActiveNotification)
641   Записывает в ThrottleDuration значение 0.0
643   Объявляет — else if (NotificationName == NSApplicationWillResignActiveNotification)
645   Объявляет — const UEditorPerformanceSettings* PerformanceSettings = GetDefault<UEditorPerformanceSettings>();
646   Записывает в ThrottleDuration значение PerformanceSettings->bThrottleCPUWhenNotForeground ? 1.0 : 0.0
```

<a id="sym-431866"></a>

## FAvfMediaCapturePlayer::NewSampleBufferAvailable

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 651 · function

```
void FAvfMediaCapturePlayer::NewSampleBufferAvailable(CMSampleBufferRef SampleBuffer)
```

AST · строки 651–679

```
653 Если (!CMSampleBufferIsValid(SampleBuffer) || !CMSampleBufferDataIsReady(SampleBuffer))
655   Завершает вызов без значения
658 Объявляет — FScopeLock Lock(&CriticalSection);
660 Если (CurrentRate == 0.f)
662   Завершает вызов без значения
666 Объявляет — CMFormatDescriptionRef FormatDescription = CMSampleBufferGetFormatDescription(SampleBuffer);
667 Если (FormatDescription != NULL)
669   Объявляет — CMMediaType MediaType = CMFormatDescriptionGetMediaType(FormatDescription);
670   Если (MediaType == kCMMediaType_Audio)
672     Вызывает ProcessSampleBufferAudio(SampleBuffer)
674   Иначе
674     Если (MediaType == kCMMediaType_Video)
676       Вызывает ProcessSampleBufferVideo(SampleBuffer)
```

<a id="sym-431867"></a>

## FAvfMediaCapturePlayer::UpdateInternalTime

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 681 · function

```
FTimespan FAvfMediaCapturePlayer::UpdateInternalTime(CMSampleBufferRef SampleBuffer,FTimespan const & ComputedBufferDuration)
```

AST · строки 681–708

```
683 Объявляет — FTimespan SampleDuration(0);
686 Объявляет — CMTime SampleBufferDuration = CMSampleBufferGetDuration(SampleBuffer);
687 Если ((SampleBufferDuration.flags & kCMTimeFlags_Valid) == kCMTimeFlags_Valid)
689   Записывает в SampleDuration значение FTimespan::FromSeconds(CMTimeGetSeconds(SampleBufferDuration))
693 Если (SampleDuration.IsZero())
695   Записывает в SampleDuration значение ComputedBufferDuration
698 Если (CurrentTime == FTimespan::MinValue())
700   Записывает в CurrentTime значение FTimespan::Zero()
702 Иначе
702   Если (CurrentTime >= FTimespan::Zero())
704     Обновляет CurrentTime операцией += с SampleDuration
707 Возвращает SampleDuration
```

<a id="sym-431868"></a>

## FAvfMediaCapturePlayer::ProcessSampleBufferVideo

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 710 · function

```
void FAvfMediaCapturePlayer::ProcessSampleBufferVideo(CMSampleBufferRef SampleBuffer)
```

AST с фрагментами · строки 710–779

```
712 Вызывает check(SampleBuffer)
714 Объявляет — FTimespan SampleDuration = UpdateInternalTime(SampleBuffer, FTimespan::FromSeconds(1.0 / 60.0));
716 Ветка препроцессора — #if PLATFORM_MAC && WITH_EDITOR
718   Объявляет — double PlatformTime = FPlatformTime::Seconds();
719   Если (ThrottleDuration > 0.0 && (PlatformTime - LastConsumedTimeStamp) < ThrottleDuration)
721     Завершает вызов без значения
723   Записывает в LastConsumedTimeStamp значение PlatformTime
726 Объявляет — CVPixelBufferRef PixelBuffer = CMSampleBufferGetImageBuffer(SampleBuffer);
727 Если (PixelBuffer)
729   Вызывает check(CMSampleBufferGetNumSamples(SampleBuffer) == 1)
730   Вызывает check(!CVPixelBufferIsPlanar(PixelBuffer))
732   Если (!MetalTextureCache)
734     Объявляет — id<MTLDevice> Device = (__bridge id<MTLDevice>)GetIMetalDynamicRHI()->RHIGetDevice();
735     Вызывает check(Device)
737     Объявляет — CVReturn Return = CVMetalTextureCacheCreate(kCFAllocatorDefault, nullptr, Device, nullptr, &MetalTextureCache);
738     Вызывает check(Return == kCVReturnSuccess)
741   Объявляет — int32 Width = CVPixelBufferGetWidth(PixelBuffer);
742   Объявляет — int32 Height = CVPixelBufferGetHeight(PixelBuffer);
744   Объявляет — CVMetalTextureRef TextureRef = nullptr;
745   Объявляет — CVReturn Result = CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, PixelBuffer, nullptr, MTLPixelFormatBGRA8Unorm_sRGB, Width, Height, 0, &TextureRef);
746   Вызывает check(Result == kCVReturnSuccess)
747   Вызывает check(TextureRef)
749   Объявляет — FIntPoint Dim(Width, Height);
753   Вызывает CFRetain(PixelBuffer)
755   Вызывает ENQUEUE_RENDER_COMMAND(FAvfMediaCapturePlayer_ProcessSampleBufferVideo_CreateTexture)( [WeakPlayer = this->AsWeak(), Dim, SampleDuration, TextureRef, PixelBuffer](FRHICommandListImmediate& RHICmdList) { if (const TSharedPtr<FAvfMediaCapturePlayer> Player = WeakPlayer.Pin()) { IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI(); TRefCountPtr<FRHITexture> ShaderResource = MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_B8G8R8A8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, TextureRef); CFRelease(TextureRef); TSharedRef<FAvfMediaTextureSample, ESPMode::ThreadSafe> VideoSample = Player->VideoSamplePool.AcquireShared(); VideoSample->Initialize(ShaderResource, Dim, Dim, Player->CurrentTime, SampleDuration, PixelBuffer); CFRelease(PixelBuffer); Player->MediaSamples->AddVideo(VideoSample); } else { // Player was destroyed — still need to release our retains CFRelease(TextureRef); CFRelease(PixelBuffer); } })
```

<a id="sym-431869"></a>

## FAvfMediaCapturePlayer::ProcessSampleBufferVideo::__anon1a9274860102

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 757 · function

```
FAvfMediaCapturePlayer::ProcessSampleBufferVideo::__anon1a9274860102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 757–777

```
756 Захват лямбды — [WeakPlayer = this->AsWeak(), Dim, SampleDuration, TextureRef, PixelBuffer]
758 Если (const TSharedPtr<FAvfMediaCapturePlayer> Player = WeakPlayer.Pin())
760   Объявляет — IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI();
762   Объявляет — TRefCountPtr<FRHITexture> ShaderResource = MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_B8G8R8A8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, TextureRef);
763   Вызывает CFRelease(TextureRef)
765   Объявляет — TSharedRef<FAvfMediaTextureSample, ESPMode::ThreadSafe> VideoSample = Player->VideoSamplePool.AcquireShared();
766   Вызывает VideoSample->Initialize(ShaderResource, Dim, Dim, Player->CurrentTime, SampleDuration, PixelBuffer)
767   Вызывает CFRelease(PixelBuffer)
769   Вызывает Player->MediaSamples->AddVideo(VideoSample)
771 Иначе
774   Вызывает CFRelease(TextureRef)
775   Вызывает CFRelease(PixelBuffer)
```

<a id="sym-431870"></a>

## FAvfMediaCapturePlayer::ProcessSampleBufferAudio

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.cpp, строка 781 · function

```
void FAvfMediaCapturePlayer::ProcessSampleBufferAudio(CMSampleBufferRef SampleBuffer)
```

AST · строки 781–894

```
783 Вызывает check(SampleBuffer)
786 Объявляет — CMFormatDescriptionRef FormatDescription = CMSampleBufferGetFormatDescription(SampleBuffer);
787 Если (FormatDescription != NULL && CMFormatDescriptionGetMediaType(FormatDescription) == kCMMediaType_Audio)
789   Объявляет — CMAudioFormatDescriptionRef AudioFormatDescription = (CMAudioFormatDescriptionRef)FormatDescription;
790   Объявляет — AudioStreamBasicDescription const* ASBD = CMAudioFormatDescriptionGetStreamBasicDescription(AudioFormatDescription);
791   Вызывает check(ASBD)
793   Объявляет — CMBlockBufferRef BlockBuffer = CMSampleBufferGetDataBuffer(SampleBuffer);
794   Если (BlockBuffer != NULL)
796     Объявляет — const size_t BufferSize = CMBlockBufferGetDataLength(BlockBuffer);
797     Объявляет — const size_t BitDepth = ASBD->mBitsPerChannel;
798     Объявляет — const size_t NumChannels = ASBD->mChannelsPerFrame;
801     Объявляет — const size_t NumFrames = CMSampleBufferGetNumSamples(SampleBuffer);
804     Вызывает check(NumFrames == BufferSize / NumChannels / (BitDepth / 8))
807     Объявляет — EMediaAudioSampleFormat SampleFormat = EMediaAudioSampleFormat::Undefined;
808     Если ((ASBD->mFormatFlags & kLinearPCMFormatFlagIsFloat) != 0)
810       Если (BitDepth == 32)
810         Записывает в SampleFormat значение EMediaAudioSampleFormat::Float
811       Иначе
811         Если (BitDepth == 64)
811           Записывает в SampleFormat значение EMediaAudioSampleFormat::Double
813     Иначе
815       Если (BitDepth == 32)
815         Записывает в SampleFormat значение EMediaAudioSampleFormat::Int32
816       Иначе
816         Если (BitDepth == 24)
816           Записывает в SampleFormat значение EMediaAudioSampleFormat::Undefined
817         Иначе
817           Если (BitDepth == 16)
817             Записывает в SampleFormat значение EMediaAudioSampleFormat::Int16
818           Иначе
818             Если (BitDepth == 8)
818               Записывает в SampleFormat значение EMediaAudioSampleFormat::Int8
821     Объявляет — FTimespan SampleDuration = UpdateInternalTime(SampleBuffer, FTimespan::FromSeconds(((double)NumFrames) / ASBD->mSampleRate));
823     Если (SampleFormat != EMediaAudioSampleFormat::Undefined)
825       Объявляет — TSharedRef<FAvfMediaAudioSample, ESPMode::ThreadSafe> AudioSample = AudioSamplePool.AcquireShared();
826       Если (AudioSample->Initialize(BufferSize, NumFrames, NumChannels, ASBD->mSampleRate, CurrentTime, SampleDuration, SampleFormat))
834         Объявляет — size_t CurrentOffset = 0;
835         Объявляет — uint8* DestData = AudioSample->GetMutableBuffer();
837         Цикл с условием — while(CurrentOffset < BufferSize)
839           Объявляет — char* SrcData = NULL;
841           Объявляет — size_t LengthAtOffset = 0;
842           Объявляет — size_t BlockTotalSize = 0;
844           Если (CMBlockBufferGetDataPointer(BlockBuffer, CurrentOffset, &LengthAtOffset, &BlockTotalSize, &SrcData) != noErr)
846             Выходит из ближайшего цикла или switch — break;
849           Если (LengthAtOffset == 0)
851             Выходит из ближайшего цикла или switch — break;
854           Вызывает checkf((CurrentOffset + LengthAtOffset) <= BufferSize, TEXT("Buffer overflow"))
855           Вызывает checkf(BlockTotalSize == BufferSize, TEXT("Total CMBlockBuffer size does not match data pointer total sizes"))
856           Вызывает checkf(CMBlockBufferIsRangeContiguous(BlockBuffer, CurrentOffset, LengthAtOffset), TEXT("Returned data pointer for CMBlockBuffer range is not contiguous"))
858           Если (SrcData != NULL)
860             Если ((ASBD->mFormatFlags & kAudioFormatFlagIsNonInterleaved) == 0 || NumChannels == 1)
863               Вызывает FMemory::Memcpy(DestData + CurrentOffset, SrcData, LengthAtOffset)
865             Иначе
868               Объявляет — size_t SrcNumFrames = LengthAtOffset / (BitDepth / 8);
869               Объявляет — size_t SrcFrameOffset = CurrentOffset / (BitDepth / 8);
871               Если (SampleFormat == EMediaAudioSampleFormat::Float)
871                 Вызывает InterleaveCopy<float>(DestData, SrcData, NumChannels, NumFrames, SrcFrameOffset, SrcNumFrames)
872               Иначе
872                 Если (SampleFormat == EMediaAudioSampleFormat::Double)
872                   Вызывает InterleaveCopy<double>(DestData, SrcData, NumChannels, NumFrames, SrcFrameOffset, SrcNumFrames)
873                 Иначе
873                   Если (SampleFormat == EMediaAudioSampleFormat::Int32)
873                     Вызывает InterleaveCopy<int32>(DestData, SrcData, NumChannels, NumFrames, SrcFrameOffset, SrcNumFrames)
874                   Иначе
874                     Если (SampleFormat == EMediaAudioSampleFormat::Int16)
874                       Вызывает InterleaveCopy<int16>(DestData, SrcData, NumChannels, NumFrames, SrcFrameOffset, SrcNumFrames)
875                     Иначе
875                       Если (SampleFormat == EMediaAudioSampleFormat::Int8)
875                         Вызывает InterleaveCopy<int8>(DestData, SrcData, NumChannels, NumFrames, SrcFrameOffset, SrcNumFrames)
876                       Иначе
876                         Выходит из ближайшего цикла или switch — break;
880           Обновляет CurrentOffset операцией += с LengthAtOffset
883         Если (CurrentOffset < BufferSize)
886           Вызывает FMemory::Memset(DestData, 0, BufferSize)
889         Вызывает MediaSamples->AddAudio(AudioSample)
```

<a id="sym-431871"></a>

## FAvfMediaCapturePlayer::FAvfMediaCapturePlayer

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 33 · prototype

```
FAvfMediaCapturePlayer::FAvfMediaCapturePlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0432.md#sym-431825)

<a id="sym-431872"></a>

## FAvfMediaCapturePlayer::~FAvfMediaCapturePlayer

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 34 · prototype

```
FAvfMediaCapturePlayer::~FAvfMediaCapturePlayer()
```

[Разбор связанной реализации](symbols-0432.md#sym-431826)

<a id="sym-431873"></a>

## FAvfMediaCapturePlayer::Close

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 38 · prototype

```
void FAvfMediaCapturePlayer::Close()
```

[Разбор связанной реализации](symbols-0432.md#sym-431837)

Комментарий исходника

```
IMediaPlayer Interface
```

<a id="sym-431874"></a>

## FAvfMediaCapturePlayer::GetCache

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 39 · prototype

```
IMediaCache & FAvfMediaCapturePlayer::GetCache()
```

[Разбор связанной реализации](symbols-0432.md#sym-431827)

<a id="sym-431875"></a>

## FAvfMediaCapturePlayer::GetControls

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 40 · prototype

```
IMediaControls & FAvfMediaCapturePlayer::GetControls()
```

[Разбор связанной реализации](symbols-0432.md#sym-431828)

<a id="sym-431876"></a>

## FAvfMediaCapturePlayer::GetInfo

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 41 · prototype

```
FString FAvfMediaCapturePlayer::GetInfo() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431829)

<a id="sym-431877"></a>

## FAvfMediaCapturePlayer::GetPlayerPluginGUID

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 42 · prototype

```
FGuid FAvfMediaCapturePlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431830)

<a id="sym-431878"></a>

## FAvfMediaCapturePlayer::GetSamples

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 43 · prototype

```
IMediaSamples & FAvfMediaCapturePlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0432.md#sym-431831)

<a id="sym-431879"></a>

## FAvfMediaCapturePlayer::GetStats

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 44 · prototype

```
FString FAvfMediaCapturePlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431832)

<a id="sym-431880"></a>

## FAvfMediaCapturePlayer::GetTracks

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 45 · prototype

```
IMediaTracks & FAvfMediaCapturePlayer::GetTracks()
```

[Разбор связанной реализации](symbols-0432.md#sym-431833)

<a id="sym-431881"></a>

## FAvfMediaCapturePlayer::GetUrl

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 46 · prototype

```
FString FAvfMediaCapturePlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431834)

<a id="sym-431882"></a>

## FAvfMediaCapturePlayer::GetView

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 47 · prototype

```
IMediaView & FAvfMediaCapturePlayer::GetView()
```

[Разбор связанной реализации](symbols-0432.md#sym-431836)

<a id="sym-431883"></a>

## FAvfMediaCapturePlayer::Open

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 48 · prototype

```
bool FAvfMediaCapturePlayer::Open(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0432.md#sym-431840)

<a id="sym-431884"></a>

## FAvfMediaCapturePlayer::Open

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 49 · prototype

```
bool FAvfMediaCapturePlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0432.md#sym-431841)

<a id="sym-431885"></a>

## FAvfMediaCapturePlayer::GetMediaName

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 50 · prototype

```
FText FAvfMediaCapturePlayer::GetMediaName() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431835)

<a id="sym-431886"></a>

## FAvfMediaCapturePlayer::GetPlayerFeatureFlag

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 51 · prototype

```
bool FAvfMediaCapturePlayer::GetPlayerFeatureFlag(EFeatureFlag Flag) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431842)

<a id="sym-431887"></a>

## FAvfMediaCapturePlayer::GetAudioTrackFormat

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 54 · prototype

```
bool FAvfMediaCapturePlayer::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431843)

Комментарий исходника

```
IMediaTracks Interface
```

<a id="sym-431888"></a>

## FAvfMediaCapturePlayer::GetNumTracks

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 55 · prototype

```
int32 FAvfMediaCapturePlayer::GetNumTracks(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431844)

<a id="sym-431889"></a>

## FAvfMediaCapturePlayer::GetNumTrackFormats

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 56 · prototype

```
int32 FAvfMediaCapturePlayer::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431845)

<a id="sym-431890"></a>

## FAvfMediaCapturePlayer::GetSelectedTrack

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 57 · prototype

```
int32 FAvfMediaCapturePlayer::GetSelectedTrack(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431846)

<a id="sym-431891"></a>

## FAvfMediaCapturePlayer::GetTrackDisplayName

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 58 · prototype

```
FText FAvfMediaCapturePlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431847)

<a id="sym-431892"></a>

## FAvfMediaCapturePlayer::GetTrackFormat

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 59 · prototype

```
int32 FAvfMediaCapturePlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431848)

<a id="sym-431893"></a>

## FAvfMediaCapturePlayer::GetTrackLanguage

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 60 · prototype

```
FString FAvfMediaCapturePlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431849)

<a id="sym-431894"></a>

## FAvfMediaCapturePlayer::GetTrackName

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 61 · prototype

```
FString FAvfMediaCapturePlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431850)

<a id="sym-431895"></a>

## FAvfMediaCapturePlayer::GetVideoTrackFormat

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 62 · prototype

```
bool FAvfMediaCapturePlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431851)

<a id="sym-431896"></a>

## FAvfMediaCapturePlayer::SelectTrack

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 63 · prototype

```
bool FAvfMediaCapturePlayer::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0432.md#sym-431852)

<a id="sym-431897"></a>

## FAvfMediaCapturePlayer::SetTrackFormat

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 64 · prototype

```
bool FAvfMediaCapturePlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0432.md#sym-431853)

<a id="sym-431898"></a>

## FAvfMediaCapturePlayer::CanControl

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 69 · prototype

```
bool FAvfMediaCapturePlayer::CanControl(EMediaControl Control) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431854)

Комментарий исходника

```
IMediaControls Interface
```

<a id="sym-431899"></a>

## FAvfMediaCapturePlayer::GetDuration

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 70 · prototype

```
FTimespan FAvfMediaCapturePlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431855)

<a id="sym-431900"></a>

## FAvfMediaCapturePlayer::GetRate

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 71 · prototype

```
float FAvfMediaCapturePlayer::GetRate() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431856)

<a id="sym-431901"></a>

## FAvfMediaCapturePlayer::GetState

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 72 · prototype

```
EMediaState FAvfMediaCapturePlayer::GetState() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431857)

<a id="sym-431902"></a>

## FAvfMediaCapturePlayer::GetStatus

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 73 · prototype

```
EMediaStatus FAvfMediaCapturePlayer::GetStatus() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431858)

<a id="sym-431903"></a>

## FAvfMediaCapturePlayer::GetSupportedRates

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 74 · prototype

```
TRangeSet<float> FAvfMediaCapturePlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

[Разбор связанной реализации](symbols-0432.md#sym-431859)

<a id="sym-431904"></a>

## FAvfMediaCapturePlayer::GetTime

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 75 · prototype

```
FTimespan FAvfMediaCapturePlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431860)

<a id="sym-431905"></a>

## FAvfMediaCapturePlayer::IsLooping

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 76 · prototype

```
bool FAvfMediaCapturePlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0432.md#sym-431861)

<a id="sym-431906"></a>

## FAvfMediaCapturePlayer::Seek

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 77 · prototype

```
bool FAvfMediaCapturePlayer::Seek(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-0432.md#sym-431862)

<a id="sym-431907"></a>

## FAvfMediaCapturePlayer::SetLooping

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 78 · prototype

```
bool FAvfMediaCapturePlayer::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-0432.md#sym-431863)

<a id="sym-431908"></a>

## FAvfMediaCapturePlayer::SetRate

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 79 · prototype

```
bool FAvfMediaCapturePlayer::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-0432.md#sym-431864)

<a id="sym-431909"></a>

## FAvfMediaCapturePlayer::CreateCaptureSession

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 83 · prototype

```
void FAvfMediaCapturePlayer::CreateCaptureSession(NSString * deviceIDString,AVMediaType MediaType)
```

[Разбор связанной реализации](symbols-0432.md#sym-431839)

<a id="sym-431910"></a>

## FAvfMediaCapturePlayer::CaptureSystemNotification

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 84 · prototype

```
void FAvfMediaCapturePlayer::CaptureSystemNotification(NSNotification * Notification)
```

[Разбор связанной реализации](symbols-0432.md#sym-431865)

<a id="sym-431911"></a>

## FAvfMediaCapturePlayer::HandleAuthStatusError

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 85 · prototype

```
void FAvfMediaCapturePlayer::HandleAuthStatusError(EAvfMediaCaptureAuthStatus AuthStatus,AVMediaType MediaType)
```

[Разбор связанной реализации](symbols-0432.md#sym-431838)

<a id="sym-431912"></a>

## FAvfMediaCapturePlayer::UpdateInternalTime

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 87 · prototype

```
FTimespan FAvfMediaCapturePlayer::UpdateInternalTime(CMSampleBufferRef SampleBuffer,FTimespan const & ComputedBufferDuration)
```

[Разбор связанной реализации](symbols-0432.md#sym-431867)

<a id="sym-431913"></a>

## FAvfMediaCapturePlayer::NewSampleBufferAvailable

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 89 · prototype

```
void FAvfMediaCapturePlayer::NewSampleBufferAvailable(CMSampleBufferRef SampleBuffer)
```

[Разбор связанной реализации](symbols-0432.md#sym-431866)

<a id="sym-431914"></a>

## FAvfMediaCapturePlayer::ProcessSampleBufferVideo

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 90 · prototype

```
void FAvfMediaCapturePlayer::ProcessSampleBufferVideo(CMSampleBufferRef SampleBuffer)
```

[Разбор связанной реализации](symbols-0432.md#sym-431868)

<a id="sym-431915"></a>

## FAvfMediaCapturePlayer::ProcessSampleBufferAudio

Plugins/Media/AvfMedia/Source/AvfMediaCapture/Private/Player/AvfMediaCapturePlayer.h, строка 91 · prototype

```
void FAvfMediaCapturePlayer::ProcessSampleBufferAudio(CMSampleBufferRef SampleBuffer)
```

[Разбор связанной реализации](symbols-0432.md#sym-431870)

<a id="sym-431916"></a>

## UAvfFileMediaSourceFactory::UAvfFileMediaSourceFactory

Plugins/Media/AvfMedia/Source/AvfMediaEditor/Private/AvfFileMediaSourceFactory.cpp, строка 16 · function

```
UAvfFileMediaSourceFactory::UAvfFileMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–38

```
17 Инициализирует — : Super(ObjectInitializer)
19 Вызывает Formats.Add(TEXT("3g2;3G2 Multimedia Stream"))
20 Вызывает Formats.Add(TEXT("3gp;3GP Video Stream"))
21 Вызывает Formats.Add(TEXT("3gp2;3GPP2 Multimedia File"))
22 Вызывает Formats.Add(TEXT("3gpp;3GPP Multimedia File"))
23 Вызывает Formats.Add(TEXT("ac3;AC-3 Audio File"))
24 Вызывает Formats.Add(TEXT("amr;Adaptive Multi-Rate Audio"))
25 Вызывает Formats.Add(TEXT("au;Audio File"))
26 Вызывает Formats.Add(TEXT("bwf;Broadcast Wave Audio"))
27 Вызывает Formats.Add(TEXT("caf;Core Audio"))
28 Вызывает Formats.Add(TEXT("cdda;Compact Disc Digital Audio"))
29 Вызывает Formats.Add(TEXT("m4a;Apple MPEG-4 Audio"))
30 Вызывает Formats.Add(TEXT("m4v;Apple MPEG-4 Video"))
31 Вызывает Formats.Add(TEXT("mov;Apple QuickTime Movie"))
32 Вызывает Formats.Add(TEXT("mp4;MPEG-4 Movie"))
33 Вызывает Formats.Add(TEXT("sdv;Samsung Digital Video"))
34 Вызывает Formats.Add(TEXT("snd;Sound File"))
36 Записывает в SupportedClass значение UFileMediaSource::StaticClass()
37 Записывает в bEditorImport значение true
```

<a id="sym-431917"></a>

## UAvfFileMediaSourceFactory::FactoryCanImport

Plugins/Media/AvfMedia/Source/AvfMediaEditor/Private/AvfFileMediaSourceFactory.cpp, строка 44 · function

```
bool UAvfFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-431918"></a>

## UAvfFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/AvfMedia/Source/AvfMediaEditor/Private/AvfFileMediaSourceFactory.cpp, строка 50 · function

```
UObject * UAvfFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 50–56

```
52 Объявляет — UFileMediaSource* MediaSource = NewObject<UFileMediaSource>(InParent, InClass, InName, Flags);
53 Вызывает MediaSource->SetFilePath(CurrentFilename)
55 Возвращает MediaSource
```

<a id="sym-431919"></a>

## UAvfFileMediaSourceFactory::FactoryCanImport

Plugins/Media/AvfMedia/Source/AvfMediaEditor/Private/AvfFileMediaSourceFactory.h, строка 24 · prototype

```
bool UAvfFileMediaSourceFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0432.md#sym-431917)

<a id="sym-431920"></a>

## UAvfFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/AvfMedia/Source/AvfMediaEditor/Private/AvfFileMediaSourceFactory.h, строка 25 · prototype

```
UObject * UAvfFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0432.md#sym-431918)

<a id="sym-431921"></a>

## FAvfMediaEditorModule::StartupModule

Plugins/Media/AvfMedia/Source/AvfMediaEditor/Private/AvfMediaEditorModule.cpp, строка 17 · function

```
void FAvfMediaEditorModule::StartupModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-431922"></a>

## FAvfMediaEditorModule::ShutdownModule

Plugins/Media/AvfMedia/Source/AvfMediaEditor/Private/AvfMediaEditorModule.cpp, строка 18 · function

```
void FAvfMediaEditorModule::ShutdownModule()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-431923"></a>

## IMPLEMENT_MODULE

Plugins/Media/AvfMedia/Source/AvfMediaEditor/Private/AvfMediaEditorModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FAvfMediaEditorModule,AvfMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-431924"></a>

## UAvfMediaSettings::UAvfMediaSettings

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryClasses.cpp, строка 6 · function

```
UAvfMediaSettings::UAvfMediaSettings()
```

AST · строки 6–8

```
7 Инициализирует — : NativeAudioOut(false)
8 Пустое тело функции.
```

<a id="sym-431925"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogAvfMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-431926"></a>

## FAvfMediaFactoryModule::CanPlayUrl

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 43 · function

```
bool FAvfMediaFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 43–46

```
45 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-431927"></a>

## FAvfMediaFactoryModule::GetPlayabilityConfidenceScore

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 48 · function

```
int32 FAvfMediaFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 48–91

```
50 Объявляет — FString Scheme;
51 Объявляет — FString Location;
54 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
56   Если (OutErrors != nullptr)
58     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
61   Возвращает 0
64 Если (!SupportedUriSchemes.Contains(Scheme))
66   Если (OutErrors != nullptr)
68     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
71   Возвращает 0
75 Если (Scheme == TEXT("file"))
77   Объявляет — const FString Extension = FPaths::GetExtension(Location, false);
79   Если (!SupportedFileExtensions.Contains(Extension))
81     Если (OutErrors != nullptr)
83       Вызывает OutErrors->Add(FText::Format(LOCTEXT("ExtensionNotSupported", "The file extension '{0}' is not supported"), FText::FromString(Extension)))
86     Возвращает 0
90 Возвращает 80
```

<a id="sym-431928"></a>

## FAvfMediaFactoryModule::CreatePlayer

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 93 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FAvfMediaFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 93–97

```
95 Объявляет — auto AvfMediaModule = FModuleManager::LoadModulePtr<IAvfMediaModule>("AvfMedia");
96 Возвращает (AvfMediaModule != nullptr) ? AvfMediaModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-431929"></a>

## FAvfMediaFactoryModule::GetDisplayName

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 99 · function

```
FText FAvfMediaFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "Apple AV Foundation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает LOCTEXT("MediaPlayerDisplayName", "Apple AV Foundation")
```

<a id="sym-431930"></a>

## FAvfMediaFactoryModule::GetPlayerName

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 104 · function

```
FName FAvfMediaFactoryModule::GetPlayerName() const
```

AST · строки 104–108

```
106 Объявляет — static FName PlayerName(TEXT("AvfMedia"));
107 Возвращает PlayerName
```

<a id="sym-431931"></a>

## FAvfMediaFactoryModule::GetPlayerPluginGUID

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 110 · function

```
FGuid FAvfMediaFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 110–114

```
112 Объявляет — static FGuid PlayerPluginGUID(0xef660169, 0xa304472b, 0xb69e1281, 0xc1687654);
113 Возвращает PlayerPluginGUID
```

<a id="sym-431932"></a>

## FAvfMediaFactoryModule::GetSupportedPlatforms

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 116 · function

```
const TArray<FString> & FAvfMediaFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 116–119

```
118 Возвращает SupportedPlatforms
```

<a id="sym-431933"></a>

## FAvfMediaFactoryModule::SupportsFeature

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 121 · function

```
bool FAvfMediaFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 121–129

```
123 Возвращает ((Feature == EMediaFeature::AudioSamples) || (Feature == EMediaFeature::AudioTracks) || (Feature == EMediaFeature::CaptionTracks) || (Feature == EMediaFeature::OverlaySamples) || (Feature == EMediaFeature::VideoSamples) || (Feature == EMediaFeature::VideoTracks))
```

<a id="sym-431934"></a>

## FAvfMediaFactoryModule::StartupModule

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 135 · function

```
void FAvfMediaFactoryModule::StartupModule()
```

AST · строки 135–191

```
138 Вызывает SupportedUriSchemes.Add(TEXT("file"))
139 Вызывает SupportedUriSchemes.Add(TEXT("http"))
140 Вызывает SupportedUriSchemes.Add(TEXT("https"))
143 Вызывает SupportedPlatforms.Add(TEXT("iOS"))
144 Вызывает SupportedPlatforms.Add(TEXT("Mac"))
147 Вызывает SupportedFileExtensions.Add(TEXT("3g2"))
148 Вызывает SupportedFileExtensions.Add(TEXT("3gp"))
149 Вызывает SupportedFileExtensions.Add(TEXT("3gp2"))
150 Вызывает SupportedFileExtensions.Add(TEXT("3gpp"))
151 Вызывает SupportedFileExtensions.Add(TEXT("ac3"))
152 Вызывает SupportedFileExtensions.Add(TEXT("aif"))
153 Вызывает SupportedFileExtensions.Add(TEXT("aifc"))
154 Вызывает SupportedFileExtensions.Add(TEXT("aiff"))
155 Вызывает SupportedFileExtensions.Add(TEXT("amr"))
156 Вызывает SupportedFileExtensions.Add(TEXT("au"))
157 Вызывает SupportedFileExtensions.Add(TEXT("bwf"))
158 Вызывает SupportedFileExtensions.Add(TEXT("caf"))
159 Вызывает SupportedFileExtensions.Add(TEXT("cdda"))
160 Вызывает SupportedFileExtensions.Add(TEXT("m4a"))
161 Вызывает SupportedFileExtensions.Add(TEXT("m4v"))
162 Вызывает SupportedFileExtensions.Add(TEXT("mov"))
163 Вызывает SupportedFileExtensions.Add(TEXT("mp4"))
164 Вызывает SupportedFileExtensions.Add(TEXT("qt"))
165 Вызывает SupportedFileExtensions.Add(TEXT("sdv"))
166 Вызывает SupportedFileExtensions.Add(TEXT("snd"))
167 Вызывает SupportedFileExtensions.Add(TEXT("wav"))
168 Вызывает SupportedFileExtensions.Add(TEXT("wave"))
170 Ветка препроцессора — #if WITH_EDITOR
172   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
174   Если (SettingsModule != nullptr)
176     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "AvfMedia", LOCTEXT("AvfMediaSettingsName", "AVF Media"), LOCTEXT("AvfMediaSettingsDescription", "Configure the AVF Media plug-in."), GetMutableDefault<UAvfMediaSettings>() );
185 Объявляет — auto MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
187 Если (MediaModule != nullptr)
189   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-431935"></a>

## FAvfMediaFactoryModule::ShutdownModule

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 193 · function

```
void FAvfMediaFactoryModule::ShutdownModule()
```

AST · строки 193–212

```
196 Объявляет — auto MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
198 Если (MediaModule != nullptr)
200   Вызывает MediaModule->UnregisterPlayerFactory(*this)
203 Ветка препроцессора — #if WITH_EDITOR
205   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
207   Если (SettingsModule != nullptr)
209     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "AvfMedia")
```

<a id="sym-431936"></a>

## IMPLEMENT_MODULE

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryModule.cpp, строка 229 · prototype

```
IMPLEMENT_MODULE(FAvfMediaFactoryModule,AvfMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-431937"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Private/AvfMediaFactoryPrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvfMediaFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the AvfMedia module.
```

<a id="sym-431938"></a>

## UAvfMediaSettings::UAvfMediaSettings

Plugins/Media/AvfMedia/Source/AvfMediaFactory/Public/AvfMediaSettings.h, строка 25 · prototype

```
UE_API UAvfMediaSettings::UAvfMediaSettings()
```

[Разбор связанной реализации](symbols-0432.md#sym-431924)

Комментарий исходника

```
Default constructor.
```

<a id="sym-431939"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/AvidDNxHDDecoderElectraModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogAvidDNxHDElectraDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-431940"></a>

## FAvidDNxHDElectraDecoderModule::StartupModule

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/AvidDNxHDDecoderElectraModule.cpp, строка 17 · function

```
void FAvidDNxHDElectraDecoderModule::StartupModule()
```

AST · строки 17–22

```
19 Ветка препроцессора — #if PLATFORM_WINDOWS
20   Вызывает FElectraMediaAvidDNxHDDecoder::Startup()
```

<a id="sym-431941"></a>

## FAvidDNxHDElectraDecoderModule::ShutdownModule

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/AvidDNxHDDecoderElectraModule.cpp, строка 24 · function

```
void FAvidDNxHDElectraDecoderModule::ShutdownModule()
```

AST · строки 24–29

```
26 Ветка препроцессора — #if PLATFORM_WINDOWS
27   Вызывает FElectraMediaAvidDNxHDDecoder::Shutdown()
```

<a id="sym-431942"></a>

## FAvidDNxHDElectraDecoderModule::SupportsDynamicReloading

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/AvidDNxHDDecoderElectraModule.cpp, строка 31 · function

```
bool FAvidDNxHDElectraDecoderModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–35

```
34 Возвращает false
```

<a id="sym-431943"></a>

## IMPLEMENT_MODULE

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/AvidDNxHDDecoderElectraModule.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FAvidDNxHDElectraDecoderModule,AvidDNxHDDecoderElectra)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-431944"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/AvidDNxHDDecoderElectraModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvidDNxHDElectraDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-431945"></a>

## FVideoDecoderOutputAvidDNxHDElectra::~FVideoDecoderOutputAvidDNxHDElectra

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 42 · function

```
FVideoDecoderOutputAvidDNxHDElectra::~FVideoDecoderOutputAvidDNxHDElectra()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-431946"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetPTS

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 46 · function

```
FTimespan FVideoDecoderOutputAvidDNxHDElectra::GetPTS() const
```

AST · строки 46–49

```
48 Возвращает PTS
```

<a id="sym-431947"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetUserValue

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 50 · function

```
uint64 FVideoDecoderOutputAvidDNxHDElectra::GetUserValue() const
```

AST · строки 50–53

```
52 Возвращает UserValue
```

<a id="sym-431948"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetOutputType

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 55 · function

```
EOutputType FVideoDecoderOutputAvidDNxHDElectra::GetOutputType() const
```

AST · строки 55–58

```
57 Возвращает EOutputType::Output
```

<a id="sym-431949"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetWidth

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 60 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetWidth() const
```

AST · строки 60–63

```
62 Возвращает ImageWidth
```

<a id="sym-431950"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetHeight

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 64 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetHeight() const
```

AST · строки 64–67

```
66 Возвращает ImageHeight
```

<a id="sym-431951"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetDecodedWidth

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 68 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetDecodedWidth() const
```

AST · строки 68–71

```
70 Возвращает Width
```

<a id="sym-431952"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetDecodedHeight

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 72 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetDecodedHeight() const
```

AST · строки 72–75

```
74 Возвращает Height
```

<a id="sym-431953"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetCropValues

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 76 · function

```
FElectraVideoDecoderOutputCropValues FVideoDecoderOutputAvidDNxHDElectra::GetCropValues() const
```

AST · строки 76–79

```
78 Возвращает Crop
```

<a id="sym-431954"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetAspectRatioW

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 80 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetAspectRatioW() const
```

AST · строки 80–83

```
82 Возвращает AspectW
```

<a id="sym-431955"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetAspectRatioH

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 84 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetAspectRatioH() const
```

AST · строки 84–87

```
86 Возвращает AspectH
```

<a id="sym-431956"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetFrameRateNumerator

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 88 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetFrameRateNumerator() const
```

AST · строки 88–91

```
90 Возвращает FrameRateN
```

<a id="sym-431957"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetFrameRateDenominator

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 92 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetFrameRateDenominator() const
```

AST · строки 92–95

```
94 Возвращает FrameRateD
```

<a id="sym-431958"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetNumberOfBits

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 96 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetNumberOfBits() const
```

AST · строки 96–99

```
98 Возвращает NumBits
```

<a id="sym-431959"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetExtraValues

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 100 · function

```
void FVideoDecoderOutputAvidDNxHDElectra::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-431960"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetPlatformOutputHandle

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 104 · function

```
void * FVideoDecoderOutputAvidDNxHDElectra::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 104–111

```
106 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::ImageBuffers)
108   Возвращает static_cast<IElectraDecoderVideoOutputImageBuffers*>(const_cast<FVideoDecoderOutputAvidDNxHDElectra*>(this))
110 Возвращает nullptr
```

<a id="sym-431961"></a>

## FVideoDecoderOutputAvidDNxHDElectra::CopyPlatformImage

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 112 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FVideoDecoderOutputAvidDNxHDElectra::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 112–115

```
114 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-431962"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetCodec4CC

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 118 · function

```
uint32 FVideoDecoderOutputAvidDNxHDElectra::GetCodec4CC() const
```

AST · строки 118–121

```
120 Возвращает Codec4CC
```

<a id="sym-431963"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetNumberOfBuffers

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 122 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetNumberOfBuffers() const
```

AST · строки 122–125

```
124 Возвращает 1
```

<a id="sym-431964"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetBufferDataByIndex

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 126 · function

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> FVideoDecoderOutputAvidDNxHDElectra::GetBufferDataByIndex(int32 InBufferIndex) const
```

AST · строки 126–133

```
128 Если (InBufferIndex == 0)
130   Возвращает Buffer
132 Возвращает nullptr
```

<a id="sym-431965"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetBufferTextureByIndex

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 134 · function

```
void * FVideoDecoderOutputAvidDNxHDElectra::GetBufferTextureByIndex(int32 InBufferIndex) const
```

AST · строки 134–143

```
136 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
137   Если (InBufferIndex == 0)
139     Возвращает GPUBuffer.Resource.GetReference()
142 Возвращает nullptr
```

<a id="sym-431966"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetBufferTextureSyncByIndex

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 144 · function

```
bool FVideoDecoderOutputAvidDNxHDElectra::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

AST · строки 144–154

```
146 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
147   Если (InBufferIndex == 0)
149     Записывает в SyncObject значение { GPUBuffer.Fence.GetReference(), GPUBuffer.FenceValue, nullptr }
150     Возвращает true
153 Возвращает false
```

<a id="sym-431967"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetBufferFormatByIndex

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 155 · function

```
EPixelFormat FVideoDecoderOutputAvidDNxHDElectra::GetBufferFormatByIndex(int32 InBufferIndex) const
```

AST · строки 155–162

```
157 Если (InBufferIndex == 0)
159   Возвращает BufferFormat
161 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-431968"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetBufferEncodingByIndex

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 163 · function

```
EElectraTextureSamplePixelEncoding FVideoDecoderOutputAvidDNxHDElectra::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

AST · строки 163–170

```
165 Если (InBufferIndex == 0)
167   Возвращает BufferEncoding
169 Возвращает EElectraTextureSamplePixelEncoding::Native
```

<a id="sym-431969"></a>

## FVideoDecoderOutputAvidDNxHDElectra::GetBufferPitchByIndex

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 171 · function

```
int32 FVideoDecoderOutputAvidDNxHDElectra::GetBufferPitchByIndex(int32 InBufferIndex) const
```

AST · строки 171–178

```
173 Если (InBufferIndex == 0)
175   Возвращает Pitch
177 Возвращает 0
```

<a id="sym-431970"></a>

## FVideoDecoderAvidDNxHDElectra::GetConfigurationOptions

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 212 · function

```
void FVideoDecoderAvidDNxHDElectra::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 212–216

```
214 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)5))
215 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
```

<a id="sym-431971"></a>

## FVideoDecoderAvidDNxHDElectra::FVideoDecoderAvidDNxHDElectra

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 218 · prototype

```
FVideoDecoderAvidDNxHDElectra::FVideoDecoderAvidDNxHDElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0433.md#sym-432007)

<a id="sym-431972"></a>

## FVideoDecoderAvidDNxHDElectra::~FVideoDecoderAvidDNxHDElectra

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 219 · prototype

```
FVideoDecoderAvidDNxHDElectra::~FVideoDecoderAvidDNxHDElectra()
```

[Разбор связанной реализации](symbols-0433.md#sym-432008)

<a id="sym-431973"></a>

## FVideoDecoderAvidDNxHDElectra::GetType

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 221 · function

```
IElectraDecoder::EType FVideoDecoderAvidDNxHDElectra::GetType() const
```

AST · строки 221–224

```
223 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-431974"></a>

## FVideoDecoderAvidDNxHDElectra::GetFeatures

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 226 · prototype

```
void FVideoDecoderAvidDNxHDElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432009)

<a id="sym-431975"></a>

## FVideoDecoderAvidDNxHDElectra::GetError

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 228 · prototype

```
FError FVideoDecoderAvidDNxHDElectra::GetError() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432010)

<a id="sym-431976"></a>

## FVideoDecoderAvidDNxHDElectra::Close

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 230 · prototype

```
void FVideoDecoderAvidDNxHDElectra::Close()
```

[Разбор связанной реализации](symbols-0433.md#sym-432012)

<a id="sym-431977"></a>

## FVideoDecoderAvidDNxHDElectra::IsCompatibleWith

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 231 · prototype

```
IElectraDecoder::ECSDCompatibility FVideoDecoderAvidDNxHDElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0433.md#sym-432013)

<a id="sym-431978"></a>

## FVideoDecoderAvidDNxHDElectra::ResetToCleanStart

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 232 · prototype

```
bool FVideoDecoderAvidDNxHDElectra::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0433.md#sym-432014)

<a id="sym-431979"></a>

## FVideoDecoderAvidDNxHDElectra::DecodeAccessUnit

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 234 · prototype

```
EDecoderError FVideoDecoderAvidDNxHDElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0433.md#sym-432016)

<a id="sym-431980"></a>

## FVideoDecoderAvidDNxHDElectra::SendEndOfData

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 235 · prototype

```
EDecoderError FVideoDecoderAvidDNxHDElectra::SendEndOfData()
```

[Разбор связанной реализации](symbols-0433.md#sym-432017)

<a id="sym-431981"></a>

## FVideoDecoderAvidDNxHDElectra::Flush

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 236 · prototype

```
EDecoderError FVideoDecoderAvidDNxHDElectra::Flush()
```

[Разбор связанной реализации](symbols-0433.md#sym-432018)

<a id="sym-431982"></a>

## FVideoDecoderAvidDNxHDElectra::HaveOutput

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 237 · prototype

```
EOutputStatus FVideoDecoderAvidDNxHDElectra::HaveOutput()
```

[Разбор связанной реализации](symbols-0433.md#sym-432019)

<a id="sym-431983"></a>

## FVideoDecoderAvidDNxHDElectra::GetOutput

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 238 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderAvidDNxHDElectra::GetOutput()
```

[Разбор связанной реализации](symbols-0433.md#sym-432020)

<a id="sym-431984"></a>

## FVideoDecoderAvidDNxHDElectra::CreateBitstreamProcessor

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 240 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FVideoDecoderAvidDNxHDElectra::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–241

```
241 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-431985"></a>

## FVideoDecoderAvidDNxHDElectra::Suspend

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 243 · function

```
void FVideoDecoderAvidDNxHDElectra::Suspend()
```

AST · строки 243–244

```
244 Пустое тело функции.
```

<a id="sym-431986"></a>

## FVideoDecoderAvidDNxHDElectra::Resume

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 245 · function

```
void FVideoDecoderAvidDNxHDElectra::Resume()
```

AST · строки 245–246

```
246 Пустое тело функции.
```

<a id="sym-431987"></a>

## FVideoDecoderAvidDNxHDElectra::PostError

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 249 · prototype

```
bool FVideoDecoderAvidDNxHDElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0433.md#sym-432011)

<a id="sym-431988"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::PrepareForDecoding

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 260 · prototype

```
int32 FVideoDecoderAvidDNxHDElectra::FDecoderHandle::PrepareForDecoding(const void * InInput,uint32 InInputSize,int32 InNumDecodeThreads,bool bIgnoreAlpha)
```

[Разбор связанной реализации](symbols-0433.md#sym-432021)

<a id="sym-431989"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::GetNumOutputBits

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 261 · function

```
int32 FVideoDecoderAvidDNxHDElectra::FDecoderHandle::GetNumOutputBits() const
```

AST · строки 261–262

```
262 Возвращает NumOutputBits
```

<a id="sym-431990"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::Decode

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 263 · prototype

```
int32 FVideoDecoderAvidDNxHDElectra::FDecoderHandle::Decode(uint8 * OutBufferData,uint32 OutBufferSize,const void * InInput,uint32 InInputSize)
```

[Разбор связанной реализации](symbols-0433.md#sym-432023)

<a id="sym-431991"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::Reset

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 264 · prototype

```
void FVideoDecoderAvidDNxHDElectra::FDecoderHandle::Reset()
```

[Разбор связанной реализации](symbols-0433.md#sym-432024)

<a id="sym-431992"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::SetupDecompressStruct

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 265 · prototype

```
bool FVideoDecoderAvidDNxHDElectra::FDecoderHandle::SetupDecompressStruct()
```

[Разбор связанной реализации](symbols-0433.md#sym-432022)

<a id="sym-431993"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::GetNumberOfOutputColorBitsPerPixel

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 266 · prototype

```
int32 FVideoDecoderAvidDNxHDElectra::FDecoderHandle::GetNumberOfOutputColorBitsPerPixel(DNX_ComponentType_t InOutputComponentType)
```

[Разбор связанной реализации](symbols-0433.md#sym-432025)

<a id="sym-431994"></a>

## FAvidDNxHDVideoDecoderElectraFactory::Make4CC

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 300 · function

```
uint32 FAvidDNxHDVideoDecoderElectraFactory::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 300–303

```
302 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-431995"></a>

## FAvidDNxHDVideoDecoderElectraFactory::~FAvidDNxHDVideoDecoderElectraFactory

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 305 · function

```
FAvidDNxHDVideoDecoderElectraFactory::~FAvidDNxHDVideoDecoderElectraFactory()
```

AST · строки 305–306

```
306 Пустое тело функции.
```

<a id="sym-431996"></a>

## FAvidDNxHDVideoDecoderElectraFactory::GetListOfFactories

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 308 · function

```
void FAvidDNxHDVideoDecoderElectraFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 308–311

```
310 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-431997"></a>

## FAvidDNxHDVideoDecoderElectraFactory::GetConfigurationOptions

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 313 · function

```
void FAvidDNxHDVideoDecoderElectraFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FVideoDecoderAvidDNxHDElectra::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает FVideoDecoderAvidDNxHDElectra::GetConfigurationOptions(OutOptions)
```

<a id="sym-431998"></a>

## FAvidDNxHDVideoDecoderElectraFactory::SupportsDecoding

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 318 · function

```
int32 FAvidDNxHDVideoDecoderElectraFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 318–345

```
320 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
322   Возвращает 0
324 Выбор ветви — switch(InCodecFormat.FourCC)
326   Ветка Make4CC('A','V','d','h')
328     Если (InCodecFormat.HumanReadableFormatInfo.IsEmpty())
330       Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, FVariant(FString(TEXT("Avid DNxHD"))))
332     Иначе
334       Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::HumanReadableFormatName, InCodecFormat.HumanReadableFormatInfo)
336     Вызывает OutFormatInfo.Emplace(IElectraDecoderFormatInfo::IsEveryFrameKeyframe, FVariant(true))
337     Возвращает 1
339   Ветка default
341     Выходит из ближайшего цикла или switch — break;
344 Возвращает 0
```

<a id="sym-431999"></a>

## FAvidDNxHDVideoDecoderElectraFactory::CreateDecoder

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 347 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FAvidDNxHDVideoDecoderElectraFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 347–350

```
349 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? MakeShared<FVideoDecoderAvidDNxHDElectra, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-432000"></a>

## FAvidDNxHDVideoDecoderElectraFactory::GetProviderInformation

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 353 · function

```
const IProviderInformation & FAvidDNxHDVideoDecoderElectraFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 353–354

```
354 Возвращает *this
```

