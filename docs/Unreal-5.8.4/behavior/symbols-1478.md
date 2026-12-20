# Записи 1477001–1478000

[По модулям](README.md) · [Предыдущий том](symbols-1477.md) · [Следующий том](symbols-1479.md)

<a id="sym-1477001"></a>

## UMovieSceneCaptureProtocolBase::TickImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 186 · function

```
void UMovieSceneCaptureProtocolBase::TickImpl()
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1477002"></a>

## UMovieSceneCaptureProtocolBase::WarmUpImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 191 · function

```
void UMovieSceneCaptureProtocolBase::WarmUpImpl()
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1477003"></a>

## UMovieSceneCaptureProtocolBase::StartCaptureImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 198 · function

```
bool UMovieSceneCaptureProtocolBase::StartCaptureImpl()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 198–201

```
200 Возвращает true
```

<a id="sym-1477004"></a>

## UMovieSceneCaptureProtocolBase::CaptureFrameImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 208 · function

```
void UMovieSceneCaptureProtocolBase::CaptureFrameImpl(const FFrameMetrics & FrameMetrics)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1477005"></a>

## UMovieSceneCaptureProtocolBase::PauseCaptureImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 213 · function

```
void UMovieSceneCaptureProtocolBase::PauseCaptureImpl()
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1477006"></a>

## UMovieSceneCaptureProtocolBase::BeginFinalizeImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 218 · function

```
void UMovieSceneCaptureProtocolBase::BeginFinalizeImpl()
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1477007"></a>

## UMovieSceneCaptureProtocolBase::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 224 · function

```
bool UMovieSceneCaptureProtocolBase::HasFinishedProcessingImpl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 224–224

```
224 Возвращает true
```

<a id="sym-1477008"></a>

## UMovieSceneCaptureProtocolBase::FinalizeImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 229 · function

```
void UMovieSceneCaptureProtocolBase::FinalizeImpl()
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-1477009"></a>

## UMovieSceneCaptureProtocolBase::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 236 · function

```
void UMovieSceneCaptureProtocolBase::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1477010"></a>

## UMovieSceneCaptureProtocolBase::OnReleaseConfigImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 241 · function

```
void UMovieSceneCaptureProtocolBase::OnReleaseConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1477011"></a>

## UMovieSceneCaptureProtocolBase::OnLoadConfigImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 246 · function

```
void UMovieSceneCaptureProtocolBase::OnLoadConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-1477012"></a>

## UMovieSceneCaptureProtocolBase::CanWriteToFileImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 256 · prototype

```
bool UMovieSceneCaptureProtocolBase::CanWriteToFileImpl(const TCHAR * InFilename,bool bOverwriteExisting) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476828)

Комментарий исходника

```
Test whether this capture protocol thinks the file should be written to. Only called when we're not overwriting existing files.
By default, we simply test for the file's existence, however this can be overridden to afford complex behaviour like
writing out multiple video files for different file names
@param InFilename 			The filename to test
@param bOverwriteExisting	Whether we are allowed to overwrite existing files
@return Whether we should deem this file writable or not
```

<a id="sym-1477013"></a>

## UMovieSceneCaptureProtocolBase::GenerateFilenameImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 257 · prototype

```
FString UMovieSceneCaptureProtocolBase::GenerateFilenameImpl(const FFrameMetrics & FrameMetrics,const TCHAR * Extension,const FString * NameFormatString=nullptr) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476831)

<a id="sym-1477014"></a>

## UMovieSceneCaptureProtocolBase::EnsureFileWritableImpl

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 258 · prototype

```
void UMovieSceneCaptureProtocolBase::EnsureFileWritableImpl(const FString & File) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476830)

<a id="sym-1477015"></a>

## UMovieSceneImageCaptureProtocolBase::UMovieSceneImageCaptureProtocolBase

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 287 · function

```
UMovieSceneImageCaptureProtocolBase::UMovieSceneImageCaptureProtocolBase(const FObjectInitializer & ObjInit)
```

AST · строки 287–289

```
288 Инициализирует — : UMovieSceneCaptureProtocolBase(ObjInit)
289 Пустое тело функции.
```

<a id="sym-1477016"></a>

## UMovieSceneAudioCaptureProtocolBase::UMovieSceneAudioCaptureProtocolBase

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 302 · function

```
UMovieSceneAudioCaptureProtocolBase::UMovieSceneAudioCaptureProtocolBase(const FObjectInitializer & ObjInit)
```

AST · строки 302–304

```
303 Инициализирует — : UMovieSceneCaptureProtocolBase(ObjInit)
304 Пустое тело функции.
```

<a id="sym-1477017"></a>

## FFrameMetrics::FFrameMetrics

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 314 · function

```
FFrameMetrics::FFrameMetrics()
```

AST · строки 314–314

```
314 Инициализирует — : TotalElapsedTime(0), FrameDelta(0), FrameNumber(0), NumDroppedFrames(0)
314 Пустое тело функции.
```

<a id="sym-1477018"></a>

## FFrameMetrics::FFrameMetrics

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 316 · function

```
FFrameMetrics::FFrameMetrics(float InTotalElapsedTime,float InFrameDelta,int32 InFrameNumber,int32 InNumDroppedFrames)
```

AST · строки 316–319

```
317 Инициализирует — : TotalElapsedTime(InTotalElapsedTime), FrameDelta(InFrameDelta), FrameNumber(InFrameNumber), NumDroppedFrames(InNumDroppedFrames)
318 Пустое тело функции.
```

<a id="sym-1477019"></a>

## ICaptureStrategy::~ICaptureStrategy

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 342 · prototype

```
ICaptureStrategy::~ICaptureStrategy()
```

Явное объявление · строки 342–342

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1477020"></a>

## ICaptureStrategy::OnInitialize

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 344 · prototype

```
void ICaptureStrategy::OnInitialize()
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477021"></a>

## ICaptureStrategy::OnStop

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 345 · prototype

```
void ICaptureStrategy::OnStop()
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477022"></a>

## ICaptureStrategy::ShouldSynchronizeFrames

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 346 · function

```
bool ICaptureStrategy::ShouldSynchronizeFrames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 346–346

```
346 Возвращает true
```

<a id="sym-1477023"></a>

## ICaptureStrategy::ShouldPresent

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 348 · prototype

```
bool ICaptureStrategy::ShouldPresent(double CurrentTimeSeconds,uint32 FrameIndex) const
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477024"></a>

## ICaptureStrategy::GetDroppedFrames

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 349 · prototype

```
int32 ICaptureStrategy::GetDroppedFrames(double CurrentTimeSeconds,uint32 FrameIndex) const
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477025"></a>

## ICaptureProtocolHost::GetSettings

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 357 · prototype

```
const FMovieSceneCaptureSettings & ICaptureProtocolHost::GetSettings() const
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477026"></a>

## ICaptureProtocolHost::GetFrameNumberOffset

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 360 · prototype

```
const int32 ICaptureProtocolHost::GetFrameNumberOffset() const
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477027"></a>

## ICaptureProtocolHost::GetCaptureFrameRate

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 363 · prototype

```
FFrameRate ICaptureProtocolHost::GetCaptureFrameRate() const
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477028"></a>

## ICaptureProtocolHost::GetCaptureStrategy

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 366 · prototype

```
const ICaptureStrategy & ICaptureProtocolHost::GetCaptureStrategy() const
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477029"></a>

## ICaptureProtocolHost::ResolveFileFormat

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 369 · prototype

```
FString ICaptureProtocolHost::ResolveFileFormat(const FString & Format,const FFrameMetrics & FrameMetrics) const
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477030"></a>

## ICaptureProtocolHost::GetEstimatedCaptureDurationSeconds

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureProtocolBase.h, строка 374 · prototype

```
double ICaptureProtocolHost::GetEstimatedCaptureDurationSeconds() const
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1477031"></a>

## FCaptureResolution::FCaptureResolution

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureSettings.h, строка 17 · function

```
FCaptureResolution::FCaptureResolution(int32 InX=0,int32 InY=0)
```

AST · строки 17–17

```
17 Инициализирует — : ResX(InX), ResY(InY)
17 Пустое тело функции.
```

<a id="sym-1477032"></a>

## FMovieSceneCaptureSettings::FMovieSceneCaptureSettings

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureSettings.h, строка 32 · prototype

```
FMovieSceneCaptureSettings::FMovieSceneCaptureSettings()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476763)

<a id="sym-1477033"></a>

## FMovieSceneCaptureSettings::GetFrameRate

Source/Runtime/MovieSceneCapture/Public/MovieSceneCaptureSettings.h, строка 137 · function

```
FFrameRate FMovieSceneCaptureSettings::GetFrameRate() const
```

Выбирает возвращаемое выражение по условию bUseCustomFrameRate. При истинном условии вычисляется CustomFrameRate, при ложном — FrameRate.

AST · строки 137–137

```
137 Возвращает bUseCustomFrameRate ? CustomFrameRate : FrameRate
```

<a id="sym-1477034"></a>

## UMasterAudioSubmixCaptureProtocol::UMasterAudioSubmixCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/Protocols/AudioCaptureProtocol.h, строка 36 · function

```
UMasterAudioSubmixCaptureProtocol::UMasterAudioSubmixCaptureProtocol(const FObjectInitializer & Init)
```

AST · строки 36–46

```
37 Инициализирует — : UMovieSceneAudioCaptureProtocolBase(Init) , TotalGameRecordingTime(0.0) , TotalPlatformRecordingTime(0.0) , GameRecordingStartTime(0.0) , PlatformRecordingStartTime(0.0) , bHasSetup(false)
45 Записывает в FileName значение TEXT("{world}")
```

<a id="sym-1477035"></a>

## UMasterAudioSubmixCaptureProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/AudioCaptureProtocol.h, строка 49 · function

```
bool UMasterAudioSubmixCaptureProtocol::SetupImpl()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–53

```
52 Возвращает true
```

<a id="sym-1477036"></a>

## UMasterAudioSubmixCaptureProtocol::StartCaptureImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/AudioCaptureProtocol.h, строка 55 · function

```
bool UMasterAudioSubmixCaptureProtocol::StartCaptureImpl()
```

AST · строки 55–79

```
57 Если (!bHasSetup)
60   Если (GetWorld() && GetWorld()->GetGameViewport())
63     Записывает в GetWorld()->GetGameViewport()->bDisableWorldRendering значение true
66   Вызывает UAudioMixerBlueprintLibrary::StartRecordingOutput(GetWorld(), CaptureHost->GetEstimatedCaptureDurationSeconds())
67   Записывает в bHasSetup значение true
69 Иначе
71   Вызывает UE_LOGF(LogTemp, Warning, "Audio Recording Resumed")
72   Вызывает UAudioMixerBlueprintLibrary::ResumeRecordingOutput(GetWorld())
76 Записывает в GameRecordingStartTime значение GetWorld()->TimeSeconds
77 Записывает в PlatformRecordingStartTime значение FPlatformTime::Seconds()
78 Возвращает true
```

<a id="sym-1477037"></a>

## UMasterAudioSubmixCaptureProtocol::PauseCaptureImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/AudioCaptureProtocol.h, строка 81 · function

```
void UMasterAudioSubmixCaptureProtocol::PauseCaptureImpl()
```

AST · строки 81–103

```
84 Вызывает UAudioMixerBlueprintLibrary::PauseRecordingOutput(GetWorld())
88 Если (FAudioDeviceHandle AudioDevice = GEngine->GetActiveAudioDevice())
90   Вызывает AudioDevice->StopAllSounds(true)
95 Обновляет TotalGameRecordingTime операцией += с GetWorld()->TimeSeconds - GameRecordingStartTime
96 Обновляет TotalPlatformRecordingTime операцией += с FPlatformTime::Seconds() - PlatformRecordingStartTime
98 Вызывает UE_LOGF(LogTemp, Warning, "Audio Recording Paused. Adding: %f seconds to GameRecording. Adding: %f seconds to Platform Recording.", GetWorld()->TimeSeconds - GameRecordingStartTime, FPlatformTime::Seconds() - PlatformRecordingStartTime)
101 Записывает в GameRecordingStartTime значение -1.0
102 Записывает в PlatformRecordingStartTime значение -1.0
```

<a id="sym-1477038"></a>

## UMasterAudioSubmixCaptureProtocol::BeginFinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/AudioCaptureProtocol.h, строка 105 · function

```
void UMasterAudioSubmixCaptureProtocol::BeginFinalizeImpl()
```

AST · строки 105–125

```
107 Если (GetWorld() && GetWorld()->GetGameViewport())
110   Записывает в GetWorld()->GetGameViewport()->bDisableWorldRendering значение false
114 Объявляет — FString FormattedFileName = CaptureHost->ResolveFileFormat(FileName, FFrameMetrics());
115 Объявляет — FString AbsoluteDirectory = FPaths::ConvertRelativePathToFull(CaptureHost->GetSettings().OutputDirectory.Path);
116 Вызывает UAudioMixerBlueprintLibrary::StopRecordingOutput(GetWorld(), EAudioRecordingExportType::WavFile, FormattedFileName, AbsoluteDirectory)
119 Объявляет — double Difference = TotalGameRecordingTime - TotalPlatformRecordingTime;
120 Если (!FMath::IsNearlyZero(Difference, 0.05))
123   Вызывает UE_LOGF(LogMovieSceneCapture, Warning, "Game Time is out of sync with Platform Time during audio recording. This is usually an indication that the sequence could not play back at full speed, and audio will most likely be desynchronized. Platform Time took %f seconds longer than Game Time.", Difference)
```

<a id="sym-1477039"></a>

## UCompositionGraphCaptureProtocol::UCompositionGraphCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/Protocols/CompositionGraphCaptureProtocol.h, строка 55 · function

```
UCompositionGraphCaptureProtocol::UCompositionGraphCaptureProtocol(const FObjectInitializer & Init)
```

AST · строки 55–58

```
56 Инициализирует — : Super(Init) , bDisableScreenPercentage(true)
58 Пустое тело функции.
```

<a id="sym-1477040"></a>

## UCompositionGraphCaptureProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/CompositionGraphCaptureProtocol.h, строка 87 · prototype

```
bool UCompositionGraphCaptureProtocol::SetupImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476707)

Комментарий исходника

```
~ UMovieSceneCaptureProtocolBase implementation
```

<a id="sym-1477041"></a>

## UCompositionGraphCaptureProtocol::CaptureFrameImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/CompositionGraphCaptureProtocol.h, строка 88 · prototype

```
void UCompositionGraphCaptureProtocol::CaptureFrameImpl(const FFrameMetrics & FrameMetrics)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476711)

<a id="sym-1477042"></a>

## UCompositionGraphCaptureProtocol::TickImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/CompositionGraphCaptureProtocol.h, строка 89 · prototype

```
void UCompositionGraphCaptureProtocol::TickImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476713)

<a id="sym-1477043"></a>

## UCompositionGraphCaptureProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/CompositionGraphCaptureProtocol.h, строка 90 · prototype

```
void UCompositionGraphCaptureProtocol::FinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476710)

<a id="sym-1477044"></a>

## UCompositionGraphCaptureProtocol::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/CompositionGraphCaptureProtocol.h, строка 91 · prototype

```
bool UCompositionGraphCaptureProtocol::HasFinishedProcessingImpl() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476712)

<a id="sym-1477045"></a>

## UCompositionGraphCaptureProtocol::OnReleaseConfigImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/CompositionGraphCaptureProtocol.h, строка 92 · prototype

```
void UCompositionGraphCaptureProtocol::OnReleaseConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476708)

<a id="sym-1477046"></a>

## UCompositionGraphCaptureProtocol::OnLoadConfigImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/CompositionGraphCaptureProtocol.h, строка 93 · prototype

```
void UCompositionGraphCaptureProtocol::OnLoadConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476709)

<a id="sym-1477047"></a>

## UFrameGrabberProtocol::UFrameGrabberProtocol

Source/Runtime/MovieSceneCapture/Public/Protocols/FrameGrabberProtocol.h, строка 20 · function

```
UFrameGrabberProtocol::UFrameGrabberProtocol(const FObjectInitializer & ObjectInit)
```

AST · строки 20–24

```
21 Инициализирует — : Super(ObjectInit) , DesiredPixelFormat(PF_B8G8R8A8) , RingBufferSize(3)
24 Пустое тело функции.
```

<a id="sym-1477048"></a>

## UFrameGrabberProtocol::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/FrameGrabberProtocol.h, строка 35 · prototype

```
bool UFrameGrabberProtocol::HasFinishedProcessingImpl() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476735)

Комментарий исходника

```
~ UMovieSceneCaptureProtocolBase Implementation
```

<a id="sym-1477049"></a>

## UFrameGrabberProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/FrameGrabberProtocol.h, строка 36 · prototype

```
bool UFrameGrabberProtocol::SetupImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476736)

<a id="sym-1477050"></a>

## UFrameGrabberProtocol::CaptureFrameImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/FrameGrabberProtocol.h, строка 37 · prototype

```
void UFrameGrabberProtocol::CaptureFrameImpl(const FFrameMetrics & FrameMetrics)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476738)

<a id="sym-1477051"></a>

## UFrameGrabberProtocol::TickImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/FrameGrabberProtocol.h, строка 38 · prototype

```
void UFrameGrabberProtocol::TickImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476739)

<a id="sym-1477052"></a>

## UFrameGrabberProtocol::BeginFinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/FrameGrabberProtocol.h, строка 39 · prototype

```
void UFrameGrabberProtocol::BeginFinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476737)

<a id="sym-1477053"></a>

## UFrameGrabberProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/FrameGrabberProtocol.h, строка 40 · prototype

```
void UFrameGrabberProtocol::FinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476740)

<a id="sym-1477054"></a>

## UImageSequenceProtocol::UImageSequenceProtocol

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 23 · prototype

```
UImageSequenceProtocol::UImageSequenceProtocol(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476741)

<a id="sym-1477055"></a>

## UImageSequenceProtocol::GetFramePayload

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 28 · prototype

```
FFramePayloadPtr UImageSequenceProtocol::GetFramePayload(const FFrameMetrics & FrameMetrics)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476748)

Комментарий исходника

```
~UFrameGrabberProtocol implementation
```

<a id="sym-1477056"></a>

## UImageSequenceProtocol::ProcessFrame

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 29 · prototype

```
void UImageSequenceProtocol::ProcessFrame(FCapturedFrameData Frame)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476749)

<a id="sym-1477057"></a>

## UImageSequenceProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 33 · prototype

```
bool UImageSequenceProtocol::SetupImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476744)

Комментарий исходника

```
~ UMovieSceneCaptureProtocol implementation
```

<a id="sym-1477058"></a>

## UImageSequenceProtocol::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 34 · prototype

```
void UImageSequenceProtocol::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476750)

<a id="sym-1477059"></a>

## UImageSequenceProtocol::BeginFinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 35 · prototype

```
void UImageSequenceProtocol::BeginFinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476746)

<a id="sym-1477060"></a>

## UImageSequenceProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 36 · prototype

```
void UImageSequenceProtocol::FinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476747)

<a id="sym-1477061"></a>

## UImageSequenceProtocol::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 37 · prototype

```
bool UImageSequenceProtocol::HasFinishedProcessingImpl() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476745)

<a id="sym-1477062"></a>

## UImageSequenceProtocol::OnReleaseConfigImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 38 · prototype

```
void UImageSequenceProtocol::OnReleaseConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476743)

<a id="sym-1477063"></a>

## UImageSequenceProtocol::OnLoadConfigImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 39 · prototype

```
void UImageSequenceProtocol::OnLoadConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476742)

<a id="sym-1477064"></a>

## UImageSequenceProtocol::GetCompressionQuality

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 50 · function

```
int32 UImageSequenceProtocol::GetCompressionQuality() const
```

AST · строки 50–50

```
50 Возвращает 0
```

<a id="sym-1477065"></a>

## UCompressedImageSequenceProtocol::UCompressedImageSequenceProtocol

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 73 · function

```
UCompressedImageSequenceProtocol::UCompressedImageSequenceProtocol(const FObjectInitializer & ObjInit)
```

AST · строки 73–77

```
74 Инициализирует — : Super(ObjInit)
76 Записывает в CompressionQuality значение 100
```

<a id="sym-1477066"></a>

## UCompressedImageSequenceProtocol::GetCompressionQuality

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 81 · function

```
int32 UCompressedImageSequenceProtocol::GetCompressionQuality() const
```

AST · строки 81–81

```
81 Возвращает CompressionQuality
```

<a id="sym-1477067"></a>

## UCompressedImageSequenceProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 82 · prototype

```
bool UCompressedImageSequenceProtocol::SetupImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476751)

<a id="sym-1477068"></a>

## UCompressedImageSequenceProtocol::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 83 · prototype

```
void UCompressedImageSequenceProtocol::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476752)

<a id="sym-1477069"></a>

## UImageSequenceProtocol_BMP::UImageSequenceProtocol_BMP

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 93 · function

```
UImageSequenceProtocol_BMP::UImageSequenceProtocol_BMP(const FObjectInitializer & ObjInit)
```

AST · строки 93–97

```
94 Инициализирует — : Super(ObjInit)
96 Записывает в Format значение EImageFormat::BMP
```

<a id="sym-1477070"></a>

## UImageSequenceProtocol_PNG::UImageSequenceProtocol_PNG

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 107 · function

```
UImageSequenceProtocol_PNG::UImageSequenceProtocol_PNG(const FObjectInitializer & ObjInit)
```

AST · строки 107–111

```
108 Инициализирует — : Super(ObjInit)
110 Записывает в Format значение EImageFormat::PNG
```

<a id="sym-1477071"></a>

## UImageSequenceProtocol_JPG::UImageSequenceProtocol_JPG

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 121 · function

```
UImageSequenceProtocol_JPG::UImageSequenceProtocol_JPG(const FObjectInitializer & ObjInit)
```

AST · строки 121–125

```
122 Инициализирует — : Super(ObjInit)
124 Записывает в Format значение EImageFormat::JPEG
```

<a id="sym-1477072"></a>

## UImageSequenceProtocol_EXR::UImageSequenceProtocol_EXR

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 143 · prototype

```
UImageSequenceProtocol_EXR::UImageSequenceProtocol_EXR(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476753)

<a id="sym-1477073"></a>

## UImageSequenceProtocol_EXR::GetCompressionQuality

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 146 · function

```
int32 UImageSequenceProtocol_EXR::GetCompressionQuality() const
```

AST · строки 146–146

```
146 Возвращает bCompressed ? (int32)EImageCompressionQuality::Default : (int32)EImageCompressionQuality::Uncompressed
```

<a id="sym-1477074"></a>

## UImageSequenceProtocol_EXR::SetupImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 147 · prototype

```
bool UImageSequenceProtocol_EXR::SetupImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476754)

<a id="sym-1477075"></a>

## UImageSequenceProtocol_EXR::FinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 148 · prototype

```
void UImageSequenceProtocol_EXR::FinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476755)

<a id="sym-1477076"></a>

## UImageSequenceProtocol_EXR::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/ImageSequenceProtocol.h, строка 149 · prototype

```
void UImageSequenceProtocol_EXR::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476756)

<a id="sym-1477077"></a>

## FCapturedPixelsID::ToString

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 24 · prototype

```
FString FCapturedPixelsID::ToString() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476835)

Комментарий исходника

```
Convert this strream ID to a string
```

<a id="sym-1477078"></a>

## UUserDefinedCaptureProtocol::UUserDefinedCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 52 · prototype

```
UUserDefinedCaptureProtocol::UUserDefinedCaptureProtocol(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476836)

<a id="sym-1477079"></a>

## UUserDefinedCaptureProtocol::OnPreTick

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 61 · prototype

```
void UUserDefinedCaptureProtocol::OnPreTick()
```

Явное объявление · строки 61–61

```
61 Объявляет событие UUserDefinedCaptureProtocol::OnPreTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477080"></a>

## UUserDefinedCaptureProtocol::OnTick

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 67 · prototype

```
void UUserDefinedCaptureProtocol::OnTick()
```

Явное объявление · строки 67–67

```
67 Объявляет событие UUserDefinedCaptureProtocol::OnTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477081"></a>

## UUserDefinedCaptureProtocol::OnSetup

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 74 · prototype

```
bool UUserDefinedCaptureProtocol::OnSetup()
```

Явное объявление · строки 74–74

```
74 Событие UUserDefinedCaptureProtocol::OnSetup допускает переопределение в Blueprint. Нативная точка реализации — OnSetup_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1478.md#sym-1477082)

<a id="sym-1477082"></a>

## UUserDefinedCaptureProtocol::OnSetup_Implementation

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 75 · function

```
bool UUserDefinedCaptureProtocol::OnSetup_Implementation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-1477083"></a>

## UUserDefinedCaptureProtocol::OnWarmUp

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 81 · prototype

```
void UUserDefinedCaptureProtocol::OnWarmUp()
```

Явное объявление · строки 81–81

```
81 Объявляет событие UUserDefinedCaptureProtocol::OnWarmUp для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477084"></a>

## UUserDefinedCaptureProtocol::OnStartCapture

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 87 · prototype

```
void UUserDefinedCaptureProtocol::OnStartCapture()
```

Явное объявление · строки 87–87

```
87 Объявляет событие UUserDefinedCaptureProtocol::OnStartCapture для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477085"></a>

## UUserDefinedCaptureProtocol::OnCaptureFrame

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 93 · prototype

```
void UUserDefinedCaptureProtocol::OnCaptureFrame()
```

Явное объявление · строки 93–93

```
93 Объявляет событие UUserDefinedCaptureProtocol::OnCaptureFrame для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477086"></a>

## UUserDefinedCaptureProtocol::OnPauseCapture

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 99 · prototype

```
void UUserDefinedCaptureProtocol::OnPauseCapture()
```

Явное объявление · строки 99–99

```
99 Объявляет событие UUserDefinedCaptureProtocol::OnPauseCapture для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477087"></a>

## UUserDefinedCaptureProtocol::OnBeginFinalize

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 105 · prototype

```
void UUserDefinedCaptureProtocol::OnBeginFinalize()
```

Явное объявление · строки 105–105

```
105 Объявляет событие UUserDefinedCaptureProtocol::OnBeginFinalize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477088"></a>

## UUserDefinedCaptureProtocol::OnCanFinalize

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 112 · prototype

```
bool UUserDefinedCaptureProtocol::OnCanFinalize() const
```

Явное объявление · строки 112–112

```
112 Событие UUserDefinedCaptureProtocol::OnCanFinalize допускает переопределение в Blueprint. Нативная точка реализации — OnCanFinalize_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1478.md#sym-1477089)

<a id="sym-1477089"></a>

## UUserDefinedCaptureProtocol::OnCanFinalize_Implementation

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 113 · function

```
bool UUserDefinedCaptureProtocol::OnCanFinalize_Implementation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-1477090"></a>

## UUserDefinedCaptureProtocol::OnFinalize

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 120 · prototype

```
void UUserDefinedCaptureProtocol::OnFinalize()
```

Явное объявление · строки 120–120

```
120 Объявляет событие UUserDefinedCaptureProtocol::OnFinalize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477091"></a>

## UUserDefinedCaptureProtocol::OnPixelsReceived

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 127 · prototype

```
void UUserDefinedCaptureProtocol::OnPixelsReceived(const FCapturedPixels & Pixels,const FCapturedPixelsID & ID,FFrameMetrics FrameMetrics)
```

Явное объявление · строки 127–127

```
127 Объявляет событие UUserDefinedCaptureProtocol::OnPixelsReceived для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1477092"></a>

## UUserDefinedCaptureProtocol::ResolveBuffer

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 139 · prototype

```
void UUserDefinedCaptureProtocol::ResolveBuffer(UTexture * Buffer,const FCapturedPixelsID & BufferID)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476848)

Комментарий исходника

```
Resolve the specified buffer and pass it directly to the specified handler when done (does not pass to any bound streams)

@param Buffer          The desired buffer to save
@param BufferID        The ID of this buffer that is passed to the pixel handler (e.g. a composition pass name).
```

<a id="sym-1477093"></a>

## UUserDefinedCaptureProtocol::StartCapturingFinalPixels

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 148 · prototype

```
void UUserDefinedCaptureProtocol::StartCapturingFinalPixels(const FCapturedPixelsID & StreamID)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476842)

Комментарий исходника

```
Instruct this protocol to start capturing LDR final pixels (including slate widgets and burn-ins)

@param StreamID        The identifier to use for the final pixels buffer
```

<a id="sym-1477094"></a>

## UUserDefinedCaptureProtocol::StopCapturingFinalPixels

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 155 · prototype

```
void UUserDefinedCaptureProtocol::StopCapturingFinalPixels()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476843)

Комментарий исходника

```
Instruct this protocol to stop capturing LDR final pixels
```

<a id="sym-1477095"></a>

## UUserDefinedCaptureProtocol::GenerateFilename

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 162 · prototype

```
FString UUserDefinedCaptureProtocol::GenerateFilename(const FFrameMetrics & InFrameMetrics) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476851)

Комментарий исходника

```
Generate a filename for the current frame
```

<a id="sym-1477096"></a>

## UUserDefinedCaptureProtocol::GetCurrentFrameMetrics

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 169 · function

```
FFrameMetrics UUserDefinedCaptureProtocol::GetCurrentFrameMetrics() const
```

AST · строки 169–172

```
171 Возвращает CachedFrameMetrics
```

<a id="sym-1477097"></a>

## UUserDefinedCaptureProtocol::OnPixelsReceivedImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 179 · prototype

```
void UUserDefinedCaptureProtocol::OnPixelsReceivedImpl(const FCapturedPixels & Pixels,const FCapturedPixelsID & StreamID,FFrameMetrics FrameMetrics)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476850)

Комментарий исходника

```
Called when image pixel data is ready to be processed
```

<a id="sym-1477098"></a>

## UUserDefinedCaptureProtocol::ReportOutstandingWork

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 185 · prototype

```
void UUserDefinedCaptureProtocol::ReportOutstandingWork(int32 NumNewOperations)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476853)

Комментарий исходника

```
INTERNAL: Report that the protocol is dispatching the specified number of asynchronous tasks that need to be completed
before this protocol can be finalized
```

<a id="sym-1477099"></a>

## UUserDefinedCaptureProtocol::PreTickImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 190 · prototype

```
void UUserDefinedCaptureProtocol::PreTickImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476837)

Комментарий исходника

```
~ Begin UMovieSceneCaptureProtocolBase implementation
```

<a id="sym-1477100"></a>

## UUserDefinedCaptureProtocol::TickImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 191 · prototype

```
void UUserDefinedCaptureProtocol::TickImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476838)

<a id="sym-1477101"></a>

## UUserDefinedCaptureProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 192 · prototype

```
bool UUserDefinedCaptureProtocol::SetupImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476839)

<a id="sym-1477102"></a>

## UUserDefinedCaptureProtocol::WarmUpImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 193 · prototype

```
void UUserDefinedCaptureProtocol::WarmUpImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476840)

<a id="sym-1477103"></a>

## UUserDefinedCaptureProtocol::StartCaptureImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 194 · prototype

```
bool UUserDefinedCaptureProtocol::StartCaptureImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476841)

<a id="sym-1477104"></a>

## UUserDefinedCaptureProtocol::CaptureFrameImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 195 · prototype

```
void UUserDefinedCaptureProtocol::CaptureFrameImpl(const FFrameMetrics & FrameMetrics)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476847)

<a id="sym-1477105"></a>

## UUserDefinedCaptureProtocol::BeginFinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 196 · prototype

```
void UUserDefinedCaptureProtocol::BeginFinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476844)

<a id="sym-1477106"></a>

## UUserDefinedCaptureProtocol::HasFinishedProcessingImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 197 · prototype

```
bool UUserDefinedCaptureProtocol::HasFinishedProcessingImpl() const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476845)

<a id="sym-1477107"></a>

## UUserDefinedCaptureProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 198 · prototype

```
void UUserDefinedCaptureProtocol::FinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476846)

<a id="sym-1477108"></a>

## UUserDefinedCaptureProtocol::AddFormatMappingsImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 199 · prototype

```
void UUserDefinedCaptureProtocol::AddFormatMappingsImpl(TMap<FString,FStringFormatArg> & FormatMappings) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476852)

<a id="sym-1477109"></a>

## UUserDefinedCaptureProtocol::GetWorld

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 203 · function

```
UWorld * UUserDefinedCaptureProtocol::GetWorld() const
```

AST · строки 203–203

```
203 Возвращает World
```

<a id="sym-1477110"></a>

## UUserDefinedImageCaptureProtocol::UUserDefinedImageCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 242 · prototype

```
UUserDefinedImageCaptureProtocol::UUserDefinedImageCaptureProtocol(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476854)

<a id="sym-1477111"></a>

## UUserDefinedImageCaptureProtocol::GenerateFilenameForBuffer

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 267 · prototype

```
FString UUserDefinedImageCaptureProtocol::GenerateFilenameForBuffer(UTexture * Buffer,const FCapturedPixelsID & StreamID)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476859)

Комментарий исходника

```
Generate a filename for the specified buffer using this protocol's file name formatter

@param Buffer          The desired buffer to generate a filename for
@param StreamID        The ID of the stream for this buffer (e.g. a composition pass name)
@return A fully qualified file name
```

<a id="sym-1477112"></a>

## UUserDefinedImageCaptureProtocol::GenerateFilenameForCurrentFrame

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 276 · prototype

```
FString UUserDefinedImageCaptureProtocol::GenerateFilenameForCurrentFrame()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476858)

Комментарий исходника

```
Generate a filename for the current frame using this protocol's file name formatter

@return A fully qualified file name for the current frame number
```

<a id="sym-1477113"></a>

## UUserDefinedImageCaptureProtocol::WriteImageToDisk

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 285 · prototype

```
void UUserDefinedImageCaptureProtocol::WriteImageToDisk(const FCapturedPixels & PixelData,const FCapturedPixelsID & StreamID,const FFrameMetrics & FrameMetrics,bool bCopyImageData=false)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476860)

Комментарий исходника

```
Generate a filename for the current frame using this protocol's file name formatter

@return A fully qualified file name for the current frame number
```

<a id="sym-1477114"></a>

## UUserDefinedImageCaptureProtocol::OnReleaseConfigImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 290 · prototype

```
void UUserDefinedImageCaptureProtocol::OnReleaseConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476855)

Комментарий исходника

```
~ Begin UMovieSceneCaptureProtocolBase implementation
```

<a id="sym-1477115"></a>

## UUserDefinedImageCaptureProtocol::OnLoadConfigImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 291 · prototype

```
void UUserDefinedImageCaptureProtocol::OnLoadConfigImpl(FMovieSceneCaptureSettings & InSettings)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476856)

<a id="sym-1477116"></a>

## UUserDefinedImageCaptureProtocol::OnFileWritten

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 299 · prototype

```
void UUserDefinedImageCaptureProtocol::OnFileWritten()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476862)

Комментарий исходника

```
Called on the main thread when an async operation dispatched from this class has completed (either successfully or otherwise)
```

<a id="sym-1477117"></a>

## UUserDefinedImageCaptureProtocol::GenerateFilename

Source/Runtime/MovieSceneCapture/Public/Protocols/UserDefinedCaptureProtocol.h, строка 304 · prototype

```
FString UUserDefinedImageCaptureProtocol::GenerateFilename(const FFrameMetrics & InFrameMetrics) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476857)

Комментарий исходника

```
~ Begin UUserDefinedCaptureProtocol implementation
```

<a id="sym-1477118"></a>

## UVideoCaptureProtocol::UVideoCaptureProtocol

Source/Runtime/MovieSceneCapture/Public/Protocols/VideoCaptureProtocol.h, строка 20 · function

```
UVideoCaptureProtocol::UVideoCaptureProtocol(const FObjectInitializer & Init)
```

AST · строки 20–24

```
21 Инициализирует — : Super(Init) , bUseCompression(true) , CompressionQuality(75)
24 Пустое тело функции.
```

<a id="sym-1477119"></a>

## UVideoCaptureProtocol::SetupImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/VideoCaptureProtocol.h, строка 35 · prototype

```
bool UVideoCaptureProtocol::SetupImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476863)

<a id="sym-1477120"></a>

## UVideoCaptureProtocol::FinalizeImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/VideoCaptureProtocol.h, строка 36 · prototype

```
void UVideoCaptureProtocol::FinalizeImpl()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476867)

<a id="sym-1477121"></a>

## UVideoCaptureProtocol::GetFramePayload

Source/Runtime/MovieSceneCapture/Public/Protocols/VideoCaptureProtocol.h, строка 37 · prototype

```
FFramePayloadPtr UVideoCaptureProtocol::GetFramePayload(const FFrameMetrics & FrameMetrics)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476865)

<a id="sym-1477122"></a>

## UVideoCaptureProtocol::ProcessFrame

Source/Runtime/MovieSceneCapture/Public/Protocols/VideoCaptureProtocol.h, строка 38 · prototype

```
void UVideoCaptureProtocol::ProcessFrame(FCapturedFrameData Frame)
```

[Разбор связанной реализации](symbols-1477.md#sym-1476866)

<a id="sym-1477123"></a>

## UVideoCaptureProtocol::CanWriteToFileImpl

Source/Runtime/MovieSceneCapture/Public/Protocols/VideoCaptureProtocol.h, строка 39 · prototype

```
bool UVideoCaptureProtocol::CanWriteToFileImpl(const TCHAR * InFilename,bool bOverwriteExisting) const
```

[Разбор связанной реализации](symbols-1477.md#sym-1476868)

<a id="sym-1477124"></a>

## UVideoCaptureProtocol::ConditionallyCreateWriter

Source/Runtime/MovieSceneCapture/Public/Protocols/VideoCaptureProtocol.h, строка 43 · prototype

```
void UVideoCaptureProtocol::ConditionallyCreateWriter()
```

[Разбор связанной реализации](symbols-1477.md#sym-1476864)

<a id="sym-1477125"></a>

## UMovieSceneReplaceableActorBinding::GetInnerSpawnableClass

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 20 · function

```
TSubclassOf<UMovieSceneSpawnableBindingBase> UMovieSceneReplaceableActorBinding::GetInnerSpawnableClass() const
```

Возвращает результат UMovieSceneSpawnableActorBinding::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UMovieSceneSpawnableActorBinding::StaticClass()
```

<a id="sym-1477126"></a>

## UMovieSceneReplaceableActorBinding::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 28 · function

```
FText UMovieSceneReplaceableActorBinding::GetBindingTypePrettyName() const
```

Возвращает результат LOCTEXT с аргументами "MovieSceneReplaceableActorBinding", "Replaceable Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("MovieSceneReplaceableActorBinding", "Replaceable Actor")
```

<a id="sym-1477127"></a>

## UMovieSceneReplaceableActorBinding_BPBase::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 33 · function

```
FText UMovieSceneReplaceableActorBinding_BPBase::GetBindingTypePrettyName() const
```

AST · строки 33–36

```
35 Возвращает BindingTypePrettyName.IsEmpty() ? GetClass()->GetDisplayNameText() : BindingTypePrettyName
```

<a id="sym-1477128"></a>

## UMovieSceneReplaceableActorBinding_BPBase::GetBindingTrackIconTooltip

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 38 · function

```
FText UMovieSceneReplaceableActorBinding_BPBase::GetBindingTrackIconTooltip() const
```

AST · строки 38–41

```
40 Возвращает BindingTypeTooltip.IsEmpty() ? Super::GetBindingTrackIconTooltip() : BindingTypeTooltip
```

<a id="sym-1477129"></a>

## UMovieSceneReplaceableActorBinding_BPBase::OnBindingAddedOrChanged

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 44 · function

```
void UMovieSceneReplaceableActorBinding_BPBase::OnBindingAddedOrChanged(UMovieScene & OwnerMovieScene)
```

AST · строки 44–58

```
46 Если ((PreviewSpawnableType == nullptr && PreviewSpawnable) || (PreviewSpawnableType != nullptr && (!PreviewSpawnable || PreviewSpawnable->GetClass() != PreviewSpawnableType)))
49   Если (PreviewSpawnableType == nullptr)
51     Записывает в PreviewSpawnable значение nullptr
53   Иначе
55     Записывает в PreviewSpawnable значение NewObject<UMovieSceneSpawnableBindingBase>(&OwnerMovieScene, PreviewSpawnableType, NAME_None, RF_Transactional)
```

<a id="sym-1477130"></a>

## UMovieSceneReplaceableActorBinding_BPBase::CreateCustomBindingFromBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 61 · function

```
UMovieSceneCustomBinding * UMovieSceneReplaceableActorBinding_BPBase::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 61–74

```
64 Объявляет — UMovieSceneReplaceableActorBinding_BPBase* NewCustomBinding = nullptr;
66 Объявляет — const FName TemplateName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), SourceObject ? SourceObject->GetFName() : GetClass()->GetFName());
67 Объявляет — const FName InstancedBindingName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), *FString(TemplateName.ToString() + TEXT("_CustomBinding")));
69 Записывает в NewCustomBinding значение NewObject<UMovieSceneReplaceableActorBinding_BPBase>(&OwnerMovieScene, GetClass(), InstancedBindingName, RF_Transactional)
71 Записывает в NewCustomBinding->PreviewSpawnable значение NewCustomBinding->CreateInnerSpawnable(SourceObject, OwnerMovieScene)
72 Вызывает NewCustomBinding->InitReplaceableBinding(SourceObject, OwnerMovieScene)
73 Возвращает NewCustomBinding
```

<a id="sym-1477131"></a>

## UMovieSceneReplaceableActorBinding_BPBase::ResolveRuntimeBindingInternal

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 77 · function

```
FMovieSceneBindingResolveResult UMovieSceneReplaceableActorBinding_BPBase::ResolveRuntimeBindingInternal(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 77–81

```
79 Объявляет — FMovieSceneBindingResolveContext ResolveContext { SharedPlaybackState->GetPlaybackContext(), FMovieSceneBindingProxy(ResolveParams.ObjectBindingID, ResolveParams.Sequence)};
80 Возвращает BP_ResolveRuntimeBinding(ResolveContext)
```

<a id="sym-1477132"></a>

## UMovieSceneReplaceableActorBinding_BPBase::InitReplaceableBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 83 · function

```
void UMovieSceneReplaceableActorBinding_BPBase::InitReplaceableBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

Передаёт управление BP_InitReplaceableBinding с аргументами SourceObject, &OwnerMovieScene. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает BP_InitReplaceableBinding(SourceObject, &OwnerMovieScene)
```

<a id="sym-1477133"></a>

## UMovieSceneReplaceableActorBinding_BPBase::SupportsBindingCreationFromObject

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 88 · function

```
bool UMovieSceneReplaceableActorBinding_BPBase::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

Возвращает результат BP_SupportsBindingCreationFromObject с аргументами SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает BP_SupportsBindingCreationFromObject(SourceObject)
```

<a id="sym-1477134"></a>

## UMovieSceneReplaceableActorBinding_BPBase::BP_InitReplaceableBinding_Implementation

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 93 · function

```
void UMovieSceneReplaceableActorBinding_BPBase::BP_InitReplaceableBinding_Implementation(UObject * SourceObject,UMovieScene * OwnerMovieScene)
```

AST · строки 93–96

```
94 Пустое тело функции.
```

<a id="sym-1477135"></a>

## UMovieSceneReplaceableActorBinding_BPBase::BP_SupportsBindingCreationFromObject_Implementation

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableActorBinding.cpp, строка 98 · function

```
bool UMovieSceneReplaceableActorBinding_BPBase::BP_SupportsBindingCreationFromObject_Implementation(const UObject * SourceObject) const
```

AST · строки 98–102

```
101 Возвращает SourceObject && SourceObject->IsA<AActor>()
```

<a id="sym-1477136"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.cpp, строка 22 · function

```
FText UMovieSceneReplaceableDirectorBlueprintBinding::GetBindingTypePrettyName() const
```

Возвращает результат LOCTEXT с аргументами "MovieSceneReplaceableDirectorBlueprintBinding", "Replaceable from Director Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("MovieSceneReplaceableDirectorBlueprintBinding", "Replaceable from Director Blueprint")
```

<a id="sym-1477137"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::OnBindingAddedOrChanged

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.cpp, строка 28 · function

```
void UMovieSceneReplaceableDirectorBlueprintBinding::OnBindingAddedOrChanged(UMovieScene & OwnerMovieScene)
```

AST · строки 28–42

```
30 Если ((PreviewSpawnableType == nullptr && PreviewSpawnable) || (PreviewSpawnableType != nullptr && (!PreviewSpawnable || PreviewSpawnable->GetClass() != PreviewSpawnableType)))
33   Если (PreviewSpawnableType == nullptr)
35     Записывает в PreviewSpawnable значение nullptr
37   Иначе
39     Записывает в PreviewSpawnable значение NewObject<UMovieSceneSpawnableBindingBase>(&OwnerMovieScene, PreviewSpawnableType, NAME_None, RF_Transactional)
```

<a id="sym-1477138"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::CreateCustomBindingFromBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.cpp, строка 44 · function

```
UMovieSceneCustomBinding * UMovieSceneReplaceableDirectorBlueprintBinding::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 44–63

```
47 Объявляет — UMovieSceneReplaceableDirectorBlueprintBinding* NewCustomBinding = nullptr;
49 Объявляет — const FName TemplateName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), SourceObject ? SourceObject->GetFName() : GetClass()->GetFName());
50 Объявляет — const FName InstancedBindingName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), *FString(TemplateName.ToString() + TEXT("_CustomBinding")));
52 Записывает в NewCustomBinding значение NewObject<UMovieSceneReplaceableDirectorBlueprintBinding>(&OwnerMovieScene, GetClass(), InstancedBindingName, RF_Transactional)
55 Если (!NewCustomBinding->PreviewSpawnableType && UMovieScene::IsCustomBindingClassAllowed(UMovieSceneSpawnableActorBinding::StaticClass()))
57   Записывает в NewCustomBinding->PreviewSpawnableType значение UMovieSceneSpawnableActorBinding::StaticClass()
60 Записывает в NewCustomBinding->PreviewSpawnable значение NewCustomBinding->CreateInnerSpawnable(SourceObject, OwnerMovieScene)
61 Вызывает NewCustomBinding->InitReplaceableBinding(SourceObject, OwnerMovieScene)
62 Возвращает NewCustomBinding
```

<a id="sym-1477139"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::PostDuplicate

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.cpp, строка 66 · function

```
void UMovieSceneReplaceableDirectorBlueprintBinding::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 66–87

```
68 Вызывает Super::PostDuplicate(DuplicateMode)
73 Если (DynamicBinding.Function && GetTypedOuter<UMovieScene>() != nullptr)
75   Объявляет — UPackage* FunctionPackage = DynamicBinding.Function->GetPackage();
76   Объявляет — UPackage* Package = GetPackage();
78   Если (Package != FunctionPackage)
80     Записывает в DynamicBinding.Function значение nullptr
81     Записывает в DynamicBinding.ResolveParamsProperty значение nullptr
82     Ветка препроцессора — #if WITH_EDITORONLY_DATA
83       Записывает в DynamicBinding.WeakEndpoint значение nullptr
```

<a id="sym-1477140"></a>

## UMovieSceneReplaceableDirectorBlueprintBinding::ResolveRuntimeBindingInternal

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneReplaceableDirectorBlueprintBinding.cpp, строка 89 · function

```
FMovieSceneBindingResolveResult UMovieSceneReplaceableDirectorBlueprintBinding::ResolveRuntimeBindingInternal(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 89–96

```
91 Объявляет — FMovieSceneBindingResolveResult ResolveResult;
92 Объявляет — FMovieSceneDynamicBindingResolveResult DynamicResolveResult = FMovieSceneDynamicBindingInvoker::ResolveDynamicBinding(SharedPlaybackState, ResolveParams.Sequence, ResolveParams.SequenceID, ResolveParams.ObjectBindingID, DynamicBinding);
93 Записывает в ResolveResult.Objects значение DynamicResolveResult.Objects
94 Записывает в ResolveResult.Object значение DynamicResolveResult.Object
95 Возвращает ResolveResult
```

<a id="sym-1477141"></a>

## UE::MovieSceneTracks::FArchiveClearExternalReferences::FArchiveClearExternalReferences

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 43 · function

```
UE::MovieSceneTracks::FArchiveClearExternalReferences::FArchiveClearExternalReferences(UObject * InSearchObject,const TMap<UObject *,UObject * > & InReplacementMap,UPackage * InDestPackage)
```

AST · строки 43–47

```
44 Инициализирует — : Super(InSearchObject, InReplacementMap, InDestPackage, EArchiveReplaceObjectFlags::NullPrivateRefs | EArchiveReplaceObjectFlags::DelayStart )
46 Вызывает SerializeSearchObject()
```

<a id="sym-1477142"></a>

## UE::MovieSceneTracks::FArchiveClearExternalReferences::GetRemovedObjects

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 49 · function

```
const TArray<UObject * > & UE::MovieSceneTracks::FArchiveClearExternalReferences::GetRemovedObjects() const
```

Границы Ctags · строки 49–49

```
49 Возвращает RemovedObjects
```

<a id="sym-1477143"></a>

## UE::MovieSceneTracks::FArchiveClearExternalReferences::operator <<

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 51 · function

```
FArchive & UE::MovieSceneTracks::FArchiveClearExternalReferences::operator <<(UObject * & Obj)
```

Границы Ctags · строки 51–62

```
53 Объявляет — UObject* Original = Obj;
54 Вызывает Super::operator<<(Obj)
56 Если (Original && !Obj)
58   Вызывает RemovedObjects.AddUnique(Original)
61 Возвращает *this
```

<a id="sym-1477144"></a>

## UE::MovieSceneTracks::LogRemovedExternalObjects

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 65 · function

```
void UE::MovieSceneTracks::LogRemovedExternalObjects(UObject * ReferencingObject,const TArray<UObject * > & InRemovedObjects)
```

AST · строки 65–79

```
67 Если (InRemovedObjects.IsEmpty())
69   Завершает вызов без значения
72 Объявляет — const FString List = FString::JoinBy(InRemovedObjects, TEXT(", "), [](UObject* Object) { return ensure(Object) ? Object->GetPathName() : TEXT("null"); });
76 Вызывает UE_LOGF(LogMovieScene, Warning, "While saving %ls, the following references were cleared because they were private and external: %ls", *ReferencingObject->GetPathName(), *List )
```

<a id="sym-1477145"></a>

## UE::MovieSceneTracks::LogRemovedExternalObjects::__anon15dfb7f40102

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 73 · function

```
UE::MovieSceneTracks::LogRemovedExternalObjects::__anon15dfb7f40102(UObject* Object)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Возвращает ensure(Object) ? Object->GetPathName() : TEXT("null")
```

<a id="sym-1477146"></a>

## UMovieSceneSpawnableActorBindingBase::SpawnObjectInternal

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 82 · function

```
UObject * UMovieSceneSpawnableActorBindingBase::SpawnObjectInternal(UWorld * WorldContext,FName SpawnName,const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 82–202

```
84 Объявляет — const EObjectFlags SpawnObjectFlags = RF_Transient | RF_Transactional;
86 Объявляет — TSubclassOf<AActor> ActorClass = GetActorClass();
87 Если (!ActorClass || ActorClass->HasAllClassFlags(CLASS_NewerVersionExists))
89   Возвращает nullptr
92 Объявляет — AActor* ActorTemplate = GetActorTemplate();
94 Объявляет — FString SpawnLabel;
96 Ветка препроцессора — #if WITH_EDITOR
97   Объявляет — const IConsoleVariable* AllowSetActorLabelCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("LevelSequence.EnableReadableActorLabelsForSpawnables"));
98   Объявляет — const bool bAllowSetActorLabel = AllowSetActorLabelCvar && AllowSetActorLabelCvar->GetBool();
102   Если ((WorldContext->WorldType == EWorldType::Editor) || bAllowSetActorLabel)
104     Если (FMovieScenePossessable* Possessable = MovieScene.FindPossessable(BindingId))
106       Объявляет — UMovieSceneSequence* Sequence = MovieScene.GetTypedOuter<UMovieSceneSequence>();
107       Объявляет — const FMovieSceneBindingReferences* BindingReferences = Sequence ? Sequence->GetBindingReferences() : nullptr;
109       Если (ActorTemplate && BindingReferences && BindingReferences->GetReferences(BindingId).Num() > 1)
112         Записывает в SpawnLabel значение ActorTemplate->GetActorLabel()
114       Иначе
116         Записывает в SpawnLabel значение Possessable->GetName()
119     Иначе
121       Записывает в SpawnLabel значение GetDesiredBindingName()
122       Если (SpawnLabel.Len() == 0)
124         Записывает в SpawnLabel значение SpawnName.ToString()
131 Объявляет — FActorSpawnParameters SpawnInfo;
133 Записывает в SpawnInfo.Name значение SpawnName
134 Записывает в SpawnInfo.ObjectFlags значение SpawnObjectFlags
135 Ветка препроцессора — #if WITH_EDITOR
136   Записывает в SpawnInfo.InitialActorLabel значение SpawnLabel
138 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
140 Записывает в SpawnInfo.bDeferConstruction значение true
141 Записывает в SpawnInfo.Template значение ActorTemplate
142 Записывает в SpawnInfo.OverrideLevel значение WorldContext->PersistentLevel
145 Если (ActorTemplate)
148   Перебор — for (UActorComponent* Component : ActorTemplate->GetComponents())
150     Если (UParticleSystemComponent* ParticleComponent = Cast<UParticleSystemComponent>(Component))
153       Вызывает ParticleComponent->SetActiveFlag(false)
154       Записывает в Component->bAutoActivate значение false
159 Объявляет — FTransform SpawnTransformToUse = GetSpawnTransform();
161 Объявляет — AActor* SpawnedActor = WorldContext->SpawnActorAbsolute(ActorClass, SpawnTransformToUse, SpawnInfo);
162 Если (!SpawnedActor)
164   Возвращает nullptr
167 Если (bNetAddressableName)
169   Вызывает SpawnedActor->SetNetAddressable()
172 Если (UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker())
174   Если (UMovieSceneDeferredComponentMovementSystem* DeferredMovementSystem = Linker->FindSystem<UMovieSceneDeferredComponentMovementSystem>())
176     Перебор — for (UActorComponent* ActorComponent : SpawnedActor->GetComponents())
178       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent))
180         Вызывает DeferredMovementSystem->DeferMovementUpdates(SceneComponent)
190 Ветка препроцессора — #if WITH_EDITOR
191   Записывает в SpawnedActor->bIsEditorPreviewActor значение false
195 Вызывает SpawnedActor->Tags.AddUnique(SequencerActorTag)
198 Объявляет — const bool bIsDefaultTransform = true;
199 Вызывает SpawnedActor->FinishSpawning(SpawnTransformToUse, bIsDefaultTransform)
201 Возвращает SpawnedActor
```

<a id="sym-1477147"></a>

## UMovieSceneSpawnableActorBindingBase::DestroySpawnedObjectInternal

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 204 · function

```
void UMovieSceneSpawnableActorBindingBase::DestroySpawnedObjectInternal(UObject * Object)
```

AST · строки 204–220

```
206 Объявляет — AActor* Actor = Cast<AActor>(Object);
207 Если (!ensure(Actor))
209   Завершает вызов без значения
212 Объявляет — UWorld* World = Actor->GetWorld();
213 Если (World)
215   Объявляет — UE::Net::FScopedIgnoreStaticActorDestruction ScopedIgnoreDestruction;
216   Объявляет — const bool bNetForce = false;
217   Объявляет — const bool bShouldModifyLevel = false;
218   Вызывает World->DestroyActor(Actor, bNetForce, bShouldModifyLevel)
```

<a id="sym-1477148"></a>

## UMovieSceneSpawnableActorBindingBase::AutoSetNetAddressableName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 222 · function

```
void UMovieSceneSpawnableActorBindingBase::AutoSetNetAddressableName()
```

AST · строки 222–231

```
224 Записывает в bNetAddressableName значение false
226 Объявляет — AActor* ActorTemplatePtr = GetActorTemplate();
227 Если (ActorTemplatePtr && ActorTemplatePtr->FindComponentByClass<UStaticMeshComponent>() != nullptr)
229   Записывает в bNetAddressableName значение true
```

<a id="sym-1477149"></a>

## UMovieSceneSpawnableActorBindingBase::GetSpawnTransform

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 233 · function

```
FTransform UMovieSceneSpawnableActorBindingBase::GetSpawnTransform() const
```

AST · строки 233–247

```
235 Объявляет — FTransform ReturnSpawnTransform;
237 Если (AActor* ActorTemplatePtr = GetActorTemplate())
239   Если (USceneComponent* RootComponent = ActorTemplatePtr->GetRootComponent())
241     Вызывает ReturnSpawnTransform.SetTranslation(RootComponent->GetRelativeLocation())
242     Вызывает ReturnSpawnTransform.SetRotation(RootComponent->GetRelativeRotation().Quaternion())
243     Вызывает ReturnSpawnTransform.SetScale3D(RootComponent->GetRelativeScale3D())
246 Возвращает ReturnSpawnTransform
```

<a id="sym-1477150"></a>

## GetLevelStreamingHelper

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 250 · function

```
ULevelStreaming * GetLevelStreamingHelper(const FName & DesiredLevelName,const UWorld * World)
```

AST · строки 250–283

```
252 Если (DesiredLevelName == NAME_None)
254   Возвращает nullptr
257 Объявляет — const TArray<ULevelStreaming*>& StreamingLevels = World->GetStreamingLevels();
258 Объявляет — FString SafeLevelNameString = DesiredLevelName.ToString();
259 Если (FPackageName::IsShortPackageName(SafeLevelNameString))
262   Вызывает SafeLevelNameString.InsertAt(0, '/')
265 Ветка препроцессора — #if WITH_EDITOR
266   Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(World);
267   Если (WorldContext && WorldContext->PIEInstance != INDEX_NONE)
269     Записывает в SafeLevelNameString значение UWorld::ConvertToPIEPackageName(SafeLevelNameString, WorldContext->PIEInstance)
274 Перебор — for (ULevelStreaming* LevelStreaming : StreamingLevels)
276   Если (LevelStreaming && LevelStreaming->GetWorldAssetPackageName().EndsWith(SafeLevelNameString, ESearchCase::IgnoreCase))
278     Возвращает LevelStreaming
282 Возвращает nullptr
```

<a id="sym-1477151"></a>

## UMovieSceneSpawnableActorBinding::GetWorldContext

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 285 · function

```
UWorld * UMovieSceneSpawnableActorBinding::GetWorldContext(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 285–311

```
287 Объявляет — UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext();
288 Объявляет — UWorld* WorldContext = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
290 Объявляет — FName DesiredLevelName = LevelName;
291 Если (DesiredLevelName != NAME_None)
293   Если (WorldContext && WorldContext->GetFName() == DesiredLevelName)
297   Иначе
299     Объявляет — ULevelStreaming* LevelStreaming = GetLevelStreamingHelper(DesiredLevelName, WorldContext);
300     Если (LevelStreaming && LevelStreaming->GetWorldAsset().IsValid())
302       Записывает в WorldContext значение LevelStreaming->GetWorldAsset().Get()
304     Иначе
306       Вызывает UE_LOGF(LogMovieScene, Warning, "Can't find sublevel '%ls' to spawn into, defaulting to Persistent level", *DesiredLevelName.ToString())
310 Возвращает WorldContext
```

<a id="sym-1477152"></a>

## UMovieSceneSpawnableActorBindingBase::GetSpawnName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 313 · function

```
FName UMovieSceneSpawnableActorBindingBase::GetSpawnName(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 313–342

```
317 Объявляет — UWorld* WorldContext = GetWorldContext(SharedPlaybackState);
318 Объявляет — const bool bUseNetAddressableName = bNetAddressableName && WorldContext && (WorldContext->WorldType != EWorldType::Editor) && (WorldContext->GetNetMode() != ENetMode::NM_Standalone);
319 Объявляет — FString DesiredBindingName = GetDesiredBindingName();
320 Если (FMovieScenePossessable* Possessable = MovieScene.FindPossessable(BindingId))
322   Если (DesiredBindingName.IsEmpty())
324     Записывает в DesiredBindingName значение Possessable->GetName()
327   Ветка препроцессора — #if WITH_EDITOR
328     Объявляет — UClass* ActorClass = GetActorClass();
329     Если (bUseNetAddressableName)
331       Возвращает GetNetAddressableName(SharedPlaybackState, BindingId, TemplateID, DesiredBindingName)
333     Иначе
333       Если (ensure(WorldContext != nullptr && WorldContext->PersistentLevel))
335         Возвращает MakeUniqueObjectName(WorldContext->PersistentLevel, ActorClass ? ActorClass : AActor::StaticClass(), *DesiredBindingName)
337     Ветка препроцессора — #else
338       Возвращает bUseNetAddressableName ? GetNetAddressableName(SharedPlaybackState, BindingId, TemplateID, DesiredBindingName) : NAME_None
341 Возвращает NAME_None
```

<a id="sym-1477153"></a>

## UMovieSceneSpawnableActorBindingBase::GetNetAddressableName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 344 · function

```
FName UMovieSceneSpawnableActorBindingBase::GetNetAddressableName(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,const FGuid & BindingId,FMovieSceneSequenceID SequenceID,const FString & BaseName) const
```

AST · строки 344–389

```
346 Объявляет — UObject* AddressingContext = nullptr;
348 Если (IMovieScenePlayer* Player = UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState))
350   Записывает в AddressingContext значение Player->AsUObject()
352 Если (!AddressingContext)
354   Если (UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext())
356     Записывает в AddressingContext значение PlaybackContext
360 Если (!AddressingContext)
362   Возвращает NAME_None
365 Объявляет — TStringBuilder<128> AddressableName;
368 Вызывает AddressableName.Append(*BaseName, BaseName.Len())
371 Вызывает AddressableName.Appendf(TEXT("_0x%08X"), SequenceID.GetInternalValue())
374 Вызывает AddressableName.Appendf(TEXT("_%08X%08X%08X%08X"), BindingId.A, BindingId.B, BindingId.C, BindingId.D)
377 Если (AActor* OuterActor = AddressingContext->GetTypedOuter<AActor>())
379   Вызывает AddressableName.AppendChar(TEXT('_'))
380   Вызывает OuterActor->GetFName().AppendString(AddressableName)
382 Иначе
384   Вызывает AddressableName.AppendChar(TEXT('_'))
385   Вызывает AddressingContext->GetFName().AppendString(AddressableName)
388 Возвращает FName(AddressableName.Len(), AddressableName.GetData())
```

<a id="sym-1477154"></a>

## UMovieSceneSpawnableActorBinding::GetActorClass

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 391 · function

```
TSubclassOf<AActor> UMovieSceneSpawnableActorBinding::GetActorClass() const
```

AST · строки 391–398

```
393 Если (AActor* ActorTemplatePtr = GetActorTemplate())
395   Возвращает ActorTemplatePtr->GetClass()
397 Возвращает nullptr
```

<a id="sym-1477155"></a>

## FIsSpawnable::FIsSpawnable

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 403 · function

```
FIsSpawnable::FIsSpawnable()
```

AST · строки 403–403

```
403 Инициализирует — : bIsSpawnable(false)
403 Пустое тело функции.
```

<a id="sym-1477156"></a>

## FIsSpawnable::FIsSpawnable

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 404 · function

```
FIsSpawnable::FIsSpawnable(bool bInIsSpawnable)
```

AST · строки 404–404

```
404 Инициализирует — : bIsSpawnable(bInIsSpawnable)
404 Пустое тело функции.
```

<a id="sym-1477157"></a>

## FIsSpawnable::IsDefault

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 406 · function

```
bool FIsSpawnable::IsDefault() const
```

Возвращает результат применения оператора ! к bIsSpawnable.

AST · строки 406–406

```
406 Возвращает !bIsSpawnable
```

<a id="sym-1477158"></a>

## UMovieSceneSpawnableActorBinding::SetObjectTemplate

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 411 · function

```
void UMovieSceneSpawnableActorBinding::SetObjectTemplate(UObject * InObjectTemplate)
```

AST · строки 411–422

```
413 Вызывает ensure(InObjectTemplate == nullptr || InObjectTemplate->IsA<AActor>())
414 Вызывает checkf(InObjectTemplate == nullptr || !InObjectTemplate->HasAnyFlags(RF_ClassDefaultObject), TEXT("Setting CDOs as object templates is not supported. Please use the class directly."))
415 Записывает в ActorTemplate значение Cast<AActor>(InObjectTemplate)
416 Если (ActorTemplate)
419   Вызывает FMovieSceneSpawnable::MarkSpawnableTemplate(*ActorTemplate)
421 Вызывает AutoSetNetAddressableName()
```

<a id="sym-1477159"></a>

## UMovieSceneSpawnableActorBinding::CopyObjectTemplate

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 424 · function

```
void UMovieSceneSpawnableActorBinding::CopyObjectTemplate(UObject * InSourceObject,UMovieSceneSequence & MovieSceneSequence)
```

AST · строки 424–453

```
426 Если (!InSourceObject)
428   Завершает вызов без значения
430 Вызывает ensure(InSourceObject->IsA<AActor>())
431 Если (AActor* SourceActor = Cast<AActor>(InSourceObject))
433   Объявляет — const FName ActorName = ActorTemplate ? ActorTemplate->GetFName() : SourceActor->GetFName();
435   Если (ActorTemplate)
437     Объявляет — const FString NewName = MakeUniqueObjectName(MovieSceneSequence.GetMovieScene(), GetActorClass(), "ExpiredSpawnable").ToString();
439     Вызывает ActorTemplate->Rename(*NewName, nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
440     Вызывает ActorTemplate->MarkAsGarbage()
441     Записывает в ActorTemplate значение nullptr
444   Записывает в ActorTemplate значение Cast<AActor>(MovieSceneSequence.MakeSpawnableTemplateFromInstance(*SourceActor, ActorName))
446   Вызывает check(ActorTemplate)
449   Вызывает FMovieSceneSpawnable::MarkSpawnableTemplate(*ActorTemplate)
451   Вызывает MovieSceneSequence.MarkPackageDirty()
```

<a id="sym-1477160"></a>

## UMovieSceneSpawnableActorBinding::SupportsBindingCreationFromObject

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 455 · function

```
bool UMovieSceneSpawnableActorBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

AST · строки 455–485

```
457 Если (!SourceObject)
460   Возвращает true
462 Иначе
462   Если (SourceObject->IsA<AActor>())
464     Возвращает true
466   Иначе
466     Если (const UBlueprint* SourceBlueprint = Cast<const UBlueprint>(SourceObject))
468       Возвращает SourceBlueprint->GeneratedClass->IsChildOf(AActor::StaticClass())
470 Ветка препроцессора — #if WITH_EDITORONLY_DATA
471   Вложенное определение — else if (const UBlueprintGeneratedClass* SourceBlueprintGeneratedClass = Cast<const UBlueprintGeneratedClass>(SourceObject))
479 Вложенное определение — else if (const UClass* InClass = Cast<const UClass>(SourceObject))
484 Возвращает false
```

<a id="sym-1477161"></a>

## UMovieSceneSpawnableActorBinding::CreateNewCustomBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 487 · function

```
UMovieSceneCustomBinding * UMovieSceneSpawnableActorBinding::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 487–593

```
489 Объявляет — UMovieSceneSpawnableActorBinding* NewCustomBinding = nullptr;
491 Объявляет — const FName TemplateName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), SourceObject ? SourceObject->GetFName() : TEXT("EmptyBinding"));
492 Объявляет — const FName InstancedBindingName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), *FString(TemplateName.ToString() + TEXT("_CustomBinding")));
494 Объявляет — auto CreateBinding = [&]() { return NewObject<UMovieSceneSpawnableActorBinding>(&OwnerMovieScene, GetClass(), InstancedBindingName, RF_Transactional); };
500 Если (AActor* Actor = Cast<AActor>(SourceObject))
503   Вызывает Actor->Tags.Remove(SequencerActorTag)
504   Вызывает Actor->Tags.Remove(SequencerPreviewActorTag)
508   Объявляет — const bool bWasTransactional = Actor->HasAnyFlags(RF_Transactional);
509   Если (!bWasTransactional)
511     Вызывает Actor->SetFlags(RF_Transactional)
514   Записывает в NewCustomBinding значение CreateBinding()
516   Если (NewCustomBinding)
518     Объявляет — AActor* SpawnedActor = Cast<AActor>(StaticDuplicateObject(Actor, &OwnerMovieScene, TemplateName, RF_AllFlags & ~RF_Transient));
519     Вызывает SpawnedActor->DetachFromActor(FDetachmentTransformRules(EDetachmentRule::KeepRelative, false))
520     Ветка препроцессора — #if WITH_EDITORONLY_DATA
521       Записывает в SpawnedActor->bIsEditorPreviewActor значение false
523     Вызывает NewCustomBinding->SetObjectTemplate(SpawnedActor)
525     Если (!bWasTransactional)
527       Вызывает Actor->ClearFlags(RF_Transactional)
535     Объявляет — UPackage* NewPackage = SpawnedActor->GetOutermost();
536     Объявляет — const UE::MovieSceneTracks::FArchiveClearExternalReferences ReplaceActorInvalidReferences(SpawnedActor, {}, NewPackage);
539     Вызывает UE::MovieSceneTracks::LogRemovedExternalObjects(this, ReplaceActorInvalidReferences.GetRemovedObjects())
543 Иначе
543   Если (UBlueprint* SourceBlueprint = Cast<UBlueprint>(SourceObject))
545     Если (!OwnerMovieScene.GetClass()->IsChildOf(SourceBlueprint->GeneratedClass->ClassWithin) || !SourceBlueprint->GeneratedClass->IsChildOf(AActor::StaticClass()))
547       Возвращает nullptr
549     Записывает в NewCustomBinding значение CreateBinding()
550     Если (NewCustomBinding)
552       Вызывает NewCustomBinding->SetObjectTemplate(NewObject<UObject>(NewCustomBinding, SourceBlueprint->GeneratedClass, TemplateName, RF_Transactional))
555 Ветка препроцессора — #if WITH_EDITORONLY_DATA
556   Вложенное определение — else if (UBlueprintGeneratedClass* SourceBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(SourceObject))
575 Если (!NewCustomBinding)
577   Если (UClass* InClass = Cast<UClass>(SourceObject ? SourceObject : AActor::StaticClass()))
579     Если (!InClass->IsChildOf(AActor::StaticClass()))
581       Возвращает nullptr
584     Записывает в NewCustomBinding значение CreateBinding()
585     Если (NewCustomBinding)
587       Вызывает NewCustomBinding->SetObjectTemplate(NewObject<UObject>(&OwnerMovieScene, InClass, TemplateName, RF_Transactional))
592 Возвращает NewCustomBinding
```

<a id="sym-1477162"></a>

## UMovieSceneSpawnableActorBinding::CreateNewCustomBinding::__anon15dfb7f40202

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 495 · function

```
UMovieSceneSpawnableActorBinding::CreateNewCustomBinding::__anon15dfb7f40202()
```

Лямбда AST · строки 495–497

```
494 Захват лямбды — [&]
496 Возвращает NewObject<UMovieSceneSpawnableActorBinding>(&OwnerMovieScene, GetClass(), InstancedBindingName, RF_Transactional)
```

<a id="sym-1477163"></a>

## UMovieSceneSpawnableActorBinding::SupportsConversionFromBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 596 · function

```
bool UMovieSceneSpawnableActorBinding::SupportsConversionFromBinding(const FMovieSceneBindingReference & BindingReference,const UObject * SourceObject) const
```

Возвращает результат SupportsBindingCreationFromObject с аргументами SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–599

```
598 Возвращает SupportsBindingCreationFromObject(SourceObject)
```

<a id="sym-1477164"></a>

## UMovieSceneSpawnableActorBinding::CreateCustomBindingFromBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 601 · function

```
UMovieSceneCustomBinding * UMovieSceneSpawnableActorBinding::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

Возвращает результат CreateNewCustomBinding с аргументами SourceObject, OwnerMovieScene. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает CreateNewCustomBinding(SourceObject, OwnerMovieScene)
```

<a id="sym-1477165"></a>

## UMovieSceneSpawnableActorBinding::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 606 · function

```
FText UMovieSceneSpawnableActorBinding::GetBindingTypePrettyName() const
```

Возвращает результат LOCTEXT с аргументами "MovieSceneSpawnableActorBinding", "Spawnable Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает LOCTEXT("MovieSceneSpawnableActorBinding", "Spawnable Actor")
```

<a id="sym-1477166"></a>

## UMovieSceneSpawnableActorBinding::PostDuplicate

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableActorBinding.cpp, строка 612 · function

```
void UMovieSceneSpawnableActorBinding::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 612–632

```
614 Вызывает Super::PostDuplicate(DuplicateMode)
618 Если (ActorTemplate != nullptr)
621   Если (UMovieScene* OuterMovieScene = GetTypedOuter<UMovieScene>(); OuterMovieScene != nullptr && ActorTemplate->GetTypedOuter<UMovieScene>() != OuterMovieScene)
625     Записывает в ActorTemplate значение Cast<AActor>(StaticDuplicateObject(ActorTemplate, OuterMovieScene))
626     Если (ActorTemplate)
628       Вызывает FMovieSceneSpawnable::MarkSpawnableTemplate(*ActorTemplate)
```

<a id="sym-1477167"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::SpawnObjectInternal

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 15 · function

```
UObject * UMovieSceneSpawnableDirectorBlueprintBinding::SpawnObjectInternal(UWorld * WorldContext,FName SpawnName,const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 15–27

```
17 Объявляет — FMovieSceneDynamicBindingResolveResult ResolveResult = FMovieSceneDynamicBindingInvoker::ResolveDynamicBinding(SharedPlaybackState, MovieScene.GetTypedOuter<UMovieSceneSequence>(), TemplateID, BindingId, DynamicBinding);
19 Перебор — for (TObjectPtr<UObject> Object : ResolveResult.Objects)
21   Если (Object.Get())
23     Возвращает Object.Get()
26 Возвращает nullptr
```

<a id="sym-1477168"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::DestroySpawnedObjectInternal

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 29 · function

```
void UMovieSceneSpawnableDirectorBlueprintBinding::DestroySpawnedObjectInternal(UObject * Object)
```

AST · строки 29–60

```
31 Объявляет — AActor* Actor = Cast<AActor>(Object);
32 Если (!Actor)
35   Завершает вызов без значения
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (GIsEditor)
43     Перебор — for (UActorComponent* Component : Actor->GetComponents())
45       Если (Component)
47         Вызывает Component->ClearFlags(RF_Transactional)
53 Объявляет — UWorld* World = Actor->GetWorld();
54 Если (World)
56   Объявляет — const bool bNetForce = false;
57   Объявляет — const bool bShouldModifyLevel = false;
58   Вызывает World->DestroyActor(Actor, bNetForce, bShouldModifyLevel)
```

<a id="sym-1477169"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetWorldContext

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 62 · function

```
UWorld * UMovieSceneSpawnableDirectorBlueprintBinding::GetWorldContext(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 62–67

```
64 Объявляет — UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext();
65 Объявляет — UWorld* WorldContext = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
66 Возвращает WorldContext
```

<a id="sym-1477170"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetSpawnName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 69 · function

```
FName UMovieSceneSpawnableDirectorBlueprintBinding::GetSpawnName(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 69–91

```
73 Объявляет — UWorld* WorldContext = GetWorldContext(SharedPlaybackState);
74 Объявляет — FString DesiredBindingName = GetDesiredBindingName();
75 Если (FMovieScenePossessable* Possessable = MovieScene.FindPossessable(BindingId))
77   Если (DesiredBindingName.IsEmpty())
79     Записывает в DesiredBindingName значение Possessable->GetName()
83 Ветка препроцессора — #if WITH_EDITOR
84   Объявляет — UClass* ObjectClass = GetBoundObjectClass();
85   Если (ensure(WorldContext != nullptr && WorldContext->PersistentLevel))
87     Возвращает MakeUniqueObjectName(WorldContext->PersistentLevel.Get(), ObjectClass ? ObjectClass : UObject::StaticClass(), *DesiredBindingName)
90 Возвращает *DesiredBindingName
```

<a id="sym-1477171"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::SupportsBindingCreationFromObject

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 93 · function

```
bool UMovieSceneSpawnableDirectorBlueprintBinding::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-1477172"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::CreateNewCustomBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 98 · function

```
UMovieSceneCustomBinding * UMovieSceneSpawnableDirectorBlueprintBinding::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 98–106

```
100 Объявляет — UMovieSceneSpawnableDirectorBlueprintBinding* NewCustomBinding = nullptr;
102 Объявляет — const FName TemplateName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), SourceObject ? SourceObject->GetFName() : GetClass()->GetFName());
103 Объявляет — const FName InstancedBindingName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), *FString(TemplateName.ToString() + TEXT("_CustomBinding")));
105 Возвращает NewObject<UMovieSceneSpawnableDirectorBlueprintBinding>(&OwnerMovieScene, UMovieSceneSpawnableDirectorBlueprintBinding::StaticClass(), InstancedBindingName, RF_Transactional)
```

<a id="sym-1477173"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::SupportsConversionFromBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 109 · function

```
bool UMovieSceneSpawnableDirectorBlueprintBinding::SupportsConversionFromBinding(const FMovieSceneBindingReference & BindingReference,const UObject * SourceObject) const
```

Возвращает результат SupportsBindingCreationFromObject с аргументами SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает SupportsBindingCreationFromObject(SourceObject)
```

<a id="sym-1477174"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::CreateCustomBindingFromBinding

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 114 · function

```
UMovieSceneCustomBinding * UMovieSceneSpawnableDirectorBlueprintBinding::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

Возвращает результат CreateNewCustomBinding с аргументами SourceObject, OwnerMovieScene. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает CreateNewCustomBinding(SourceObject, OwnerMovieScene)
```

<a id="sym-1477175"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetBindingTypePrettyName

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 119 · function

```
FText UMovieSceneSpawnableDirectorBlueprintBinding::GetBindingTypePrettyName() const
```

Возвращает результат LOCTEXT с аргументами "UMovieSceneSpawnableDirectorBlueprintBinding", "Spawnable from Director Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает LOCTEXT("UMovieSceneSpawnableDirectorBlueprintBinding", "Spawnable from Director Blueprint")
```

<a id="sym-1477176"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::GetBindingTrackIconTooltip

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 124 · function

```
FText UMovieSceneSpawnableDirectorBlueprintBinding::GetBindingTrackIconTooltip() const
```

Возвращает результат LOCTEXT с аргументами "CustomSpawnableDirectorBlueprintTooltip", "This item is spawned by sequencer by a user-specified Director Blueprint endpoint.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает LOCTEXT("CustomSpawnableDirectorBlueprintTooltip", "This item is spawned by sequencer by a user-specified Director Blueprint endpoint.")
```

<a id="sym-1477177"></a>

## UMovieSceneSpawnableDirectorBlueprintBinding::PostDuplicate

Source/Runtime/MovieSceneTracks/Private/Bindings/MovieSceneSpawnableDirectorBlueprintBinding.cpp, строка 130 · function

```
void UMovieSceneSpawnableDirectorBlueprintBinding::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 130–151

```
132 Вызывает Super::PostDuplicate(DuplicateMode)
137 Если (DynamicBinding.Function && GetTypedOuter<UMovieScene>() != nullptr)
139   Объявляет — UPackage* FunctionPackage = DynamicBinding.Function->GetPackage();
140   Объявляет — UPackage* Package = GetPackage();
142   Если (Package != FunctionPackage)
144     Записывает в DynamicBinding.Function значение nullptr
145     Записывает в DynamicBinding.ResolveParamsProperty значение nullptr
146     Ветка препроцессора — #if WITH_EDITORONLY_DATA
147       Записывает в DynamicBinding.WeakEndpoint значение nullptr
```

<a id="sym-1477178"></a>

## FMovieSceneActorReferenceChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 7 · function

```
bool FMovieSceneActorReferenceChannel::Evaluate(FFrameTime InTime,FMovieSceneActorReferenceKey & OutValue) const
```

AST · строки 7–18

```
9 Если (KeyTimes.Num())
11   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(KeyTimes, InTime.FrameNumber)-1);
12   Записывает в OutValue значение KeyValues[Index]
13   Возвращает true
16 Записывает в OutValue значение DefaultValue
17 Возвращает true
```

<a id="sym-1477179"></a>

## FMovieSceneActorReferenceChannel::GetKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 20 · function

```
void FMovieSceneActorReferenceChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 20–23

```
22 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1477180"></a>

## FMovieSceneActorReferenceChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 25 · function

```
void FMovieSceneActorReferenceChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 25–28

```
27 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1477181"></a>

## FMovieSceneActorReferenceChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 30 · function

```
void FMovieSceneActorReferenceChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 30–33

```
32 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1477182"></a>

## FMovieSceneActorReferenceChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 35 · function

```
void FMovieSceneActorReferenceChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 35–38

```
37 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1477183"></a>

## FMovieSceneActorReferenceChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 40 · function

```
void FMovieSceneActorReferenceChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 40–43

```
42 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1477184"></a>

## FMovieSceneActorReferenceChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 45 · function

```
void FMovieSceneActorReferenceChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 45–56

```
48 Если (GetData().GetTimes().Num() > 0)
50   Объявляет — FMovieSceneActorReferenceKey Value;
51   Вызывает Evaluate(InTime, Value)
52   Вызывает GetData().UpdateOrAddKey(InTime, Value)
55 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1477185"></a>

## FMovieSceneActorReferenceChannel::GetHandle

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 58 · function

```
FKeyHandle FMovieSceneActorReferenceChannel::GetHandle(int32 Index)
```

AST · строки 58–61

```
60 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1477186"></a>

## FMovieSceneActorReferenceChannel::GetIndex

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 63 · function

```
int32 FMovieSceneActorReferenceChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 63–66

```
65 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1477187"></a>

## FMovieSceneActorReferenceChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 68 · function

```
void FMovieSceneActorReferenceChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 68–71

```
70 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1477188"></a>

## FMovieSceneActorReferenceChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 73 · function

```
TRange<FFrameNumber> FMovieSceneActorReferenceChannel::ComputeEffectiveRange() const
```

AST · строки 73–76

```
75 Возвращает GetData().GetTotalRange()
```

<a id="sym-1477189"></a>

## FMovieSceneActorReferenceChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 78 · function

```
int32 FMovieSceneActorReferenceChannel::GetNumKeys() const
```

Возвращает результат KeyTimes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает KeyTimes.Num()
```

<a id="sym-1477190"></a>

## FMovieSceneActorReferenceChannel::Reset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 83 · function

```
void FMovieSceneActorReferenceChannel::Reset()
```

AST · строки 83–89

```
85 Вызывает KeyTimes.Reset()
86 Вызывает KeyValues.Reset()
87 Вызывает KeyHandles.Reset()
88 Записывает в DefaultValue значение FMovieSceneActorReferenceKey()
```

<a id="sym-1477191"></a>

## FMovieSceneActorReferenceChannel::Offset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 91 · function

```
void FMovieSceneActorReferenceChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 91–94

```
93 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1477192"></a>

## FMovieSceneActorReferenceChannel::ClearDefault

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneActorReferenceChannel.cpp, строка 96 · function

```
void FMovieSceneActorReferenceChannel::ClearDefault()
```

AST · строки 96–99

```
98 Записывает в DefaultValue значение FMovieSceneActorReferenceKey()
```

<a id="sym-1477193"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::GetKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 7 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 7–10

```
9 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1477194"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 12 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 12–15

```
14 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1477195"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 17 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 17–20

```
19 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1477196"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 22 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 22–25

```
24 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1477197"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 27 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 27–30

```
29 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1477198"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 32 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 32–35

```
34 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1477199"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 37 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 37–40

```
39 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1477200"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 42 · function

```
TRange<FFrameNumber> FMovieSceneCameraShakeSourceTriggerChannel::ComputeEffectiveRange() const
```

AST · строки 42–45

```
44 Возвращает GetData().GetTotalRange()
```

<a id="sym-1477201"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 47 · function

```
int32 FMovieSceneCameraShakeSourceTriggerChannel::GetNumKeys() const
```

Возвращает результат KeyTimes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает KeyTimes.Num()
```

<a id="sym-1477202"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::Reset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 52 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::Reset()
```

AST · строки 52–57

```
54 Вызывает KeyTimes.Reset()
55 Вызывает KeyValues.Reset()
56 Вызывает KeyHandles.Reset()
```

<a id="sym-1477203"></a>

## FMovieSceneCameraShakeSourceTriggerChannel::Offset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneCameraShakeSourceTriggerChannel.cpp, строка 59 · function

```
void FMovieSceneCameraShakeSourceTriggerChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 59–62

```
61 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1477204"></a>

## FMovieSceneDoublePerlinNoiseChannel::FMovieSceneDoublePerlinNoiseChannel

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannel.cpp, строка 9 · function

```
FMovieSceneDoublePerlinNoiseChannel::FMovieSceneDoublePerlinNoiseChannel()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1477205"></a>

## FMovieSceneDoublePerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannel.cpp, строка 13 · function

```
double FMovieSceneDoublePerlinNoiseChannel::Evaluate(double InSeconds) const
```

Возвращает результат Evaluate с аргументами PerlinNoiseParams, InSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Evaluate(PerlinNoiseParams, InSeconds)
```

<a id="sym-1477206"></a>

## FMovieSceneDoublePerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannel.cpp, строка 18 · function

```
bool FMovieSceneDoublePerlinNoiseChannel::Evaluate(const UMovieSceneSection * InSection,FFrameTime InTime,double & OutValue) const
```

AST · строки 18–32

```
20 Если (ensure(InSection))
22   Объявляет — UMovieScene* MovieScene = InSection->GetTypedOuter<UMovieScene>();
23   Если (MovieScene)
25     Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
26     Объявляет — const double Seconds = TickResolution.AsSeconds(InTime);
27     Записывает в OutValue значение Evaluate(Seconds)
28     Возвращает true
31 Возвращает false
```

<a id="sym-1477207"></a>

## FMovieSceneDoublePerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannel.cpp, строка 34 · function

```
double FMovieSceneDoublePerlinNoiseChannel::Evaluate(const FPerlinNoiseParams & InParams,double InSeconds)
```

AST · строки 34–39

```
36 Объявляет — double Result = static_cast<double>(FMath::PerlinNoise1D((InSeconds + InParams.Offset) * InParams.Frequency));
37 Обновляет Result операцией *= с InParams.Amplitude
38 Возвращает Result
```

<a id="sym-1477208"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::InitializeOverride

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannelContainer.cpp, строка 11 · function

```
void UMovieSceneDoublePerlinNoiseChannelContainer::InitializeOverride(FMovieSceneChannel * InChannel)
```

Передаёт управление PerlinNoiseChannel.PerlinNoiseParams.RandomizeOffset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает PerlinNoiseChannel.PerlinNoiseParams.RandomizeOffset()
```

<a id="sym-1477209"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::SupportsOverride

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannelContainer.cpp, строка 16 · function

```
bool UMovieSceneDoublePerlinNoiseChannelContainer::SupportsOverride(FName DefaultChannelTypeName) const
```

AST · строки 16–19

```
18 Возвращает FMovieSceneDoubleChannel::StaticStruct()->GetFName() == DefaultChannelTypeName
```

<a id="sym-1477210"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannelContainer.cpp, строка 21 · function

```
void UMovieSceneDoublePerlinNoiseChannelContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & OverrideParams,const UE::MovieScene::FEntityImportParams & ImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 21–35

```
23 Объявляет — using namespace UE::MovieScene;
25 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
26 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
28 Объявляет — TComponentTypeID<double> ResultComponent = OverrideParams.ResultComponent.ReinterpretCast<double>();
30 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(TracksComponents->DoublePerlinNoiseChannel, PerlinNoiseChannel.PerlinNoiseParams) .Add(ResultComponent, TNumericLimits<double>::Max()) )
```

<a id="sym-1477211"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::AddChannelProxy

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannelContainer.cpp, строка 38 · function

```
FMovieSceneChannelHandle UMovieSceneDoublePerlinNoiseChannelContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData,const FMovieSceneChannelMetaData & MetaData)
```

AST · строки 38–43

```
40 Объявляет — FMovieSceneChannelMetaData NoiseMetaData(MetaData);
41 Записывает в NoiseMetaData.bCanBeKeyed значение false
42 Возвращает ProxyData.AddWithDefaultEditorData(PerlinNoiseChannel, NoiseMetaData)
```

<a id="sym-1477212"></a>

## UMovieSceneDoublePerlinNoiseChannelContainer::AddChannelProxy

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneDoublePerlinNoiseChannelContainer.cpp, строка 45 · function

```
void UMovieSceneDoublePerlinNoiseChannelContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData)
```

Передаёт управление ProxyData.Add с аргументами PerlinNoiseChannel. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ProxyData.Add(PerlinNoiseChannel)
```

<a id="sym-1477213"></a>

## FMovieSceneEvent::GetBoundObjectPropertyClass

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEvent.cpp, строка 8 · function

```
UClass * FMovieSceneEvent::GetBoundObjectPropertyClass() const
```

AST · строки 8–19

```
10 Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Ptrs.BoundObjectProperty.Get()))
12   Возвращает ObjectProperty->PropertyClass
14 Иначе
14   Если (FInterfaceProperty* InterfaceProperty = CastField<FInterfaceProperty>(Ptrs.BoundObjectProperty.Get()))
16     Возвращает InterfaceProperty->InterfaceClass
18 Возвращает nullptr
```

<a id="sym-1477214"></a>

## FMovieSceneEventChannel::GetKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 7 · function

```
void FMovieSceneEventChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 7–10

```
9 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1477215"></a>

## FMovieSceneEventChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 12 · function

```
void FMovieSceneEventChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 12–15

```
14 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1477216"></a>

## FMovieSceneEventChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 17 · function

```
void FMovieSceneEventChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 17–20

```
19 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1477217"></a>

## FMovieSceneEventChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 22 · function

```
void FMovieSceneEventChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 22–25

```
24 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1477218"></a>

## FMovieSceneEventChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 27 · function

```
void FMovieSceneEventChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 27–30

```
29 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1477219"></a>

## FMovieSceneEventChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 32 · function

```
void FMovieSceneEventChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 32–35

```
34 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1477220"></a>

## FMovieSceneEventChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 37 · function

```
void FMovieSceneEventChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 37–40

```
39 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1477221"></a>

## FMovieSceneEventChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 43 · function

```
TRange<FFrameNumber> FMovieSceneEventChannel::ComputeEffectiveRange() const
```

AST · строки 43–46

```
45 Возвращает GetData().GetTotalRange()
```

<a id="sym-1477222"></a>

## FMovieSceneEventChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 48 · function

```
int32 FMovieSceneEventChannel::GetNumKeys() const
```

Возвращает результат KeyTimes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает KeyTimes.Num()
```

<a id="sym-1477223"></a>

## FMovieSceneEventChannel::Reset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 53 · function

```
void FMovieSceneEventChannel::Reset()
```

AST · строки 53–58

```
55 Вызывает KeyTimes.Reset()
56 Вызывает KeyValues.Reset()
57 Вызывает KeyHandles.Reset()
```

<a id="sym-1477224"></a>

## FMovieSceneEventChannel::Offset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 60 · function

```
void FMovieSceneEventChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 60–63

```
62 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1477225"></a>

## FMovieSceneEventChannel::GetHandle

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 65 · function

```
FKeyHandle FMovieSceneEventChannel::GetHandle(int32 Index)
```

AST · строки 65–68

```
67 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1477226"></a>

## FMovieSceneEventChannel::GetIndex

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneEventChannel.cpp, строка 70 · function

```
int32 FMovieSceneEventChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 70–73

```
72 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1477227"></a>

## FMovieSceneFloatPerlinNoiseChannel::FMovieSceneFloatPerlinNoiseChannel

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannel.cpp, строка 9 · function

```
FMovieSceneFloatPerlinNoiseChannel::FMovieSceneFloatPerlinNoiseChannel()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1477228"></a>

## FMovieSceneFloatPerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannel.cpp, строка 13 · function

```
float FMovieSceneFloatPerlinNoiseChannel::Evaluate(double InSeconds) const
```

Возвращает результат Evaluate с аргументами PerlinNoiseParams, InSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Evaluate(PerlinNoiseParams, InSeconds)
```

<a id="sym-1477229"></a>

## FMovieSceneFloatPerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannel.cpp, строка 18 · function

```
bool FMovieSceneFloatPerlinNoiseChannel::Evaluate(const UMovieSceneSection * InSection,FFrameTime InTime,float & OutValue) const
```

AST · строки 18–32

```
20 Если (ensure(InSection))
22   Объявляет — UMovieScene* MovieScene = InSection->GetTypedOuter<UMovieScene>();
23   Если (MovieScene)
25     Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
26     Объявляет — const double Seconds = TickResolution.AsSeconds(InTime);
27     Записывает в OutValue значение Evaluate(Seconds)
28     Возвращает true
31 Возвращает false
```

<a id="sym-1477230"></a>

## FMovieSceneFloatPerlinNoiseChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannel.cpp, строка 34 · function

```
float FMovieSceneFloatPerlinNoiseChannel::Evaluate(const FPerlinNoiseParams & InParams,double InSeconds)
```

AST · строки 34–39

```
36 Объявляет — float Result = FMath::PerlinNoise1D((InSeconds + InParams.Offset) * InParams.Frequency);
37 Обновляет Result операцией *= с InParams.Amplitude
38 Возвращает Result
```

<a id="sym-1477231"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::InitializeOverride

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannelContainer.cpp, строка 12 · function

```
void UMovieSceneFloatPerlinNoiseChannelContainer::InitializeOverride(FMovieSceneChannel * InChannel)
```

Передаёт управление PerlinNoiseChannel.PerlinNoiseParams.RandomizeOffset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает PerlinNoiseChannel.PerlinNoiseParams.RandomizeOffset()
```

<a id="sym-1477232"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::SupportsOverride

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannelContainer.cpp, строка 17 · function

```
bool UMovieSceneFloatPerlinNoiseChannelContainer::SupportsOverride(FName DefaultChannelTypeName) const
```

AST · строки 17–20

```
19 Возвращает FMovieSceneFloatChannel::StaticStruct()->GetFName() == DefaultChannelTypeName
```

<a id="sym-1477233"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannelContainer.cpp, строка 22 · function

```
void UMovieSceneFloatPerlinNoiseChannelContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & OverrideParams,const UE::MovieScene::FEntityImportParams & ImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 22–36

```
24 Объявляет — using namespace UE::MovieScene;
26 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
27 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
29 Объявляет — TComponentTypeID<double> ResultComponent = OverrideParams.ResultComponent.ReinterpretCast<double>();
31 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(TracksComponents->FloatPerlinNoiseChannel, PerlinNoiseChannel.PerlinNoiseParams) .Add(ResultComponent, TNumericLimits<float>::Max()) )
```

<a id="sym-1477234"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::AddChannelProxy

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannelContainer.cpp, строка 39 · function

```
FMovieSceneChannelHandle UMovieSceneFloatPerlinNoiseChannelContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData,const FMovieSceneChannelMetaData & MetaData)
```

AST · строки 39–44

```
41 Объявляет — FMovieSceneChannelMetaData NoiseMetaData(MetaData);
42 Записывает в NoiseMetaData.bCanBeKeyed значение false
43 Возвращает ProxyData.AddWithDefaultEditorData(PerlinNoiseChannel, NoiseMetaData)
```

<a id="sym-1477235"></a>

## UMovieSceneFloatPerlinNoiseChannelContainer::AddChannelProxy

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneFloatPerlinNoiseChannelContainer.cpp, строка 46 · function

```
void UMovieSceneFloatPerlinNoiseChannelContainer::AddChannelProxy(FName ChannelName,FMovieSceneChannelProxyData & ProxyData)
```

Передаёт управление ProxyData.Add с аргументами PerlinNoiseChannel. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает ProxyData.Add(PerlinNoiseChannel)
```

<a id="sym-1477236"></a>

## FMovieSceneStringChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 11 · function

```
const FString * FMovieSceneStringChannel::Evaluate(FFrameTime InTime) const
```

AST · строки 11–20

```
13 Если (Times.Num())
15   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, InTime.FrameNumber)-1);
16   Возвращает &Values[Index]
19 Возвращает bHasDefaultValue ? &DefaultValue : nullptr
```

<a id="sym-1477237"></a>

## FMovieSceneStringChannel::SerializeFromMismatchedTag

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 22 · function

```
bool FMovieSceneStringChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 22–53

```
24 Объявляет — static const FName StringCurveName("StringCurve");
25 Если (Tag.GetType().IsStruct(StringCurveName))
27   Объявляет — FStringCurve StringCurve;
28   Вызывает FStringCurve::StaticStruct()->SerializeItem(Slot, &StringCurve, nullptr)
30   Объявляет — FString NewDefault = StringCurve.GetDefaultValue();
31   Если (NewDefault.Len())
33     Записывает в bHasDefaultValue значение true
34     Записывает в DefaultValue значение MoveTemp(NewDefault)
37   Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
39   Вызывает Times.Reserve(StringCurve.GetNumKeys())
40   Вызывает Values.Reserve(StringCurve.GetNumKeys())
41   Объявляет — int32 Index = 0;
42   Перебор — for (const FStringCurveKey& Key : StringCurve.GetKeys())
44     Объявляет — FFrameNumber KeyTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, Key.Time);
46     Объявляет — FString Val(Key.Value);
47     Вызывает ConvertInsertAndSort<FString>(Index++, KeyTime, Val, Times, Values)
49   Возвращает true
52 Возвращает false
```

<a id="sym-1477238"></a>

## FMovieSceneStringChannel::GetKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 55 · function

```
void FMovieSceneStringChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 55–58

```
57 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1477239"></a>

## FMovieSceneStringChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 60 · function

```
void FMovieSceneStringChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 60–63

```
62 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1477240"></a>

## FMovieSceneStringChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 65 · function

```
void FMovieSceneStringChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 65–68

```
67 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1477241"></a>

## FMovieSceneStringChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 70 · function

```
void FMovieSceneStringChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 70–73

```
72 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1477242"></a>

## FMovieSceneStringChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 75 · function

```
void FMovieSceneStringChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 75–78

```
77 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1477243"></a>

## FMovieSceneStringChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 80 · function

```
void FMovieSceneStringChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 80–93

```
83 Если (GetData().GetTimes().Num() > 0)
85   Если (const FString* CurrentValue = Evaluate(InTime))
87     Объявляет — FString Value(*CurrentValue);
88     Вызывает GetData().UpdateOrAddKey(InTime, *Value)
92 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1477244"></a>

## FMovieSceneStringChannel::GetHandle

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 95 · function

```
FKeyHandle FMovieSceneStringChannel::GetHandle(int32 Index)
```

AST · строки 95–98

```
97 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1477245"></a>

## FMovieSceneStringChannel::GetIndex

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 100 · function

```
int32 FMovieSceneStringChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 100–103

```
102 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1477246"></a>

## FMovieSceneStringChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 105 · function

```
void FMovieSceneStringChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 105–108

```
107 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1477247"></a>

## FMovieSceneStringChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 110 · function

```
TRange<FFrameNumber> FMovieSceneStringChannel::ComputeEffectiveRange() const
```

AST · строки 110–113

```
112 Возвращает GetData().GetTotalRange()
```

<a id="sym-1477248"></a>

## FMovieSceneStringChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 115 · function

```
int32 FMovieSceneStringChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает Times.Num()
```

<a id="sym-1477249"></a>

## FMovieSceneStringChannel::Reset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 120 · function

```
void FMovieSceneStringChannel::Reset()
```

AST · строки 120–126

```
122 Вызывает Times.Reset()
123 Вызывает Values.Reset()
124 Вызывает KeyHandles.Reset()
125 Записывает в bHasDefaultValue значение false
```

<a id="sym-1477250"></a>

## FMovieSceneStringChannel::Optimize

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 128 · function

```
void FMovieSceneStringChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

Передаёт управление UE::MovieScene::Optimize с аргументами this, InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает UE::MovieScene::Optimize(this, InParameters)
```

<a id="sym-1477251"></a>

## FMovieSceneStringChannel::Offset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 133 · function

```
void FMovieSceneStringChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 133–136

```
135 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1477252"></a>

## FMovieSceneStringChannel::ClearDefault

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneStringChannel.cpp, строка 138 · function

```
void FMovieSceneStringChannel::ClearDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в bHasDefaultValue значение false
```

<a id="sym-1477253"></a>

## FMovieSceneTextChannel::SetPackage

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 12 · function

```
void FMovieSceneTextChannel::SetPackage(UPackage * InPackage)
```

Выполняет присваивание Package из InPackage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в Package значение InPackage
```

<a id="sym-1477254"></a>

## FMovieSceneTextChannel::GetPackage

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 17 · function

```
UPackage * FMovieSceneTextChannel::GetPackage() const
```

Возвращает результат Package.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Package.Get()
```

<a id="sym-1477255"></a>

## FMovieSceneTextChannel::Evaluate

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 23 · function

```
const FText * FMovieSceneTextChannel::Evaluate(FFrameTime InTime) const
```

AST · строки 23–31

```
25 Если (Times.Num())
27   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, InTime.FrameNumber)-1);
28   Возвращает &Values[Index]
30 Возвращает bHasDefaultValue ? &DefaultValue : nullptr
```

<a id="sym-1477256"></a>

## FMovieSceneTextChannel::GetKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 33 · function

```
void FMovieSceneTextChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 33–38

```
37 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1477257"></a>

## FMovieSceneTextChannel::GetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 40 · function

```
void FMovieSceneTextChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 40–43

```
42 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1477258"></a>

## FMovieSceneTextChannel::SetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 45 · function

```
void FMovieSceneTextChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 45–48

```
47 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1477259"></a>

## FMovieSceneTextChannel::DuplicateKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 50 · function

```
void FMovieSceneTextChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 50–53

```
52 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1477260"></a>

## FMovieSceneTextChannel::DeleteKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 55 · function

```
void FMovieSceneTextChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 55–58

```
57 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1477261"></a>

## FMovieSceneTextChannel::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 60 · function

```
void FMovieSceneTextChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 60–72

```
63 Если (GetData().GetTimes().Num() > 0)
65   Если (const FText* CurrentValue = Evaluate(InTime))
67     Объявляет — FText Value(*CurrentValue);
68     Вызывает GetData().UpdateOrAddKey(InTime, Value)
71 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1477262"></a>

## FMovieSceneTextChannel::RemapTimes

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 74 · function

```
void FMovieSceneTextChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 74–77

```
76 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1477263"></a>

## FMovieSceneTextChannel::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 79 · function

```
TRange<FFrameNumber> FMovieSceneTextChannel::ComputeEffectiveRange() const
```

AST · строки 79–82

```
81 Возвращает GetData().GetTotalRange()
```

<a id="sym-1477264"></a>

## FMovieSceneTextChannel::GetNumKeys

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 84 · function

```
int32 FMovieSceneTextChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Times.Num()
```

<a id="sym-1477265"></a>

## FMovieSceneTextChannel::Reset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 89 · function

```
void FMovieSceneTextChannel::Reset()
```

AST · строки 89–95

```
91 Вызывает Times.Reset()
92 Вызывает Values.Reset()
93 Вызывает KeyHandles.Reset()
94 Записывает в bHasDefaultValue значение false
```

<a id="sym-1477266"></a>

## FMovieSceneTextChannel::Offset

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 97 · function

```
void FMovieSceneTextChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 97–100

```
99 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1477267"></a>

## FMovieSceneTextChannel::Optimize

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 102 · function

```
void FMovieSceneTextChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

Передаёт управление UE::MovieScene::Optimize с аргументами this, InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает UE::MovieScene::Optimize(this, InParameters)
```

<a id="sym-1477268"></a>

## FMovieSceneTextChannel::ClearDefault

Source/Runtime/MovieSceneTracks/Private/Channels/MovieSceneTextChannel.cpp, строка 107 · function

```
void FMovieSceneTextChannel::ClearDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в bHasDefaultValue значение false
```

<a id="sym-1477269"></a>

## FMovieSceneDirectorBlueprintConditionInvoker::EvaluateDirectorBlueprintCondition

Source/Runtime/MovieSceneTracks/Private/Conditions/MovieSceneDirectorBlueprintCondition.cpp, строка 18 · function

```
bool FMovieSceneDirectorBlueprintConditionInvoker::EvaluateDirectorBlueprintCondition(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,const FMovieSceneDirectorBlueprintConditionData & DirectorBlueprintConditionData)
```

AST · строки 18–60

```
20 Объявляет — using namespace UE::MovieScene;
22 Объявляет — UFunction* ConditionFunc = DirectorBlueprintConditionData.Function.Get();
23 Если (!ConditionFunc)
26   Возвращает true
31 Объявляет — FSequenceDirectorPlaybackCapability* DirectorCapability = SharedPlaybackState->FindCapability<FSequenceDirectorPlaybackCapability>();
32 Если (!DirectorCapability)
34   Объявляет — TSharedRef<FSharedPlaybackState> MutableState = ConstCastSharedRef<FSharedPlaybackState>(SharedPlaybackState);
35   Записывает в DirectorCapability значение &MutableState->AddCapability<FSequenceDirectorPlaybackCapability>()
38 Объявляет — UObject* DirectorInstance = DirectorCapability->GetOrCreateDirectorInstance(SharedPlaybackState, SequenceID);
39 Если (!DirectorInstance)
41   Ветка препроцессора — #if !NO_LOGGING
42     Вызывает UE_LOGF(LogMovieScene, Warning, "%ls: Failed to evaluate director blueprint condition '%ls' because no director instance was available.", *SharedPlaybackState->GetRootSequence()->GetName(), *ConditionFunc->GetName())
47   Возвращает true
50 Вызывает UE_LOGF(LogMovieScene, VeryVerbose, "%ls: Evaluating director blueprint condition '%ls' with function '%ls'.", *SharedPlaybackState->GetRootSequence()->GetName(), *LexToString(BindingGuid), *ConditionFunc->GetName())
54 Объявляет — TArray<TObjectPtr<UObject>> BoundObjects;
55 Вызывает Algo::Transform(SharedPlaybackState->FindBoundObjects(BindingGuid, SequenceID), BoundObjects, [](const TWeakObjectPtr<> BoundObject) { return BoundObject.Get(); })
57 Объявляет — FMovieSceneConditionContext ConditionContext{ SharedPlaybackState->GetPlaybackContext(), FMovieSceneBindingProxy(BindingGuid, SharedPlaybackState->GetSequence(SequenceID)), BoundObjects };
59 Возвращает InvokeDirectorBlueprintCondition(DirectorInstance, DirectorBlueprintConditionData, ConditionContext)
```

<a id="sym-1477270"></a>

## FMovieSceneDirectorBlueprintConditionInvoker::EvaluateDirectorBlueprintCondition::__anon5741eb470102

Source/Runtime/MovieSceneTracks/Private/Conditions/MovieSceneDirectorBlueprintCondition.cpp, строка 55 · function

```
FMovieSceneDirectorBlueprintConditionInvoker::EvaluateDirectorBlueprintCondition::__anon5741eb470102(const TWeakObjectPtr<> BoundObject)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает BoundObject.Get()
```

<a id="sym-1477271"></a>

## FMovieSceneDirectorBlueprintConditionInvoker::InvokeDirectorBlueprintCondition

Source/Runtime/MovieSceneTracks/Private/Conditions/MovieSceneDirectorBlueprintCondition.cpp, строка 62 · function

```
bool FMovieSceneDirectorBlueprintConditionInvoker::InvokeDirectorBlueprintCondition(UObject * DirectorInstance,const FMovieSceneDirectorBlueprintConditionData & DirectorBlueprintConditionData,const FMovieSceneConditionContext & ConditionContext)
```

AST с фрагментами · строки 62–148

```
64 Объявляет — bool Result = false;
67 Объявляет — UFunction* ConditionFunc = DirectorBlueprintConditionData.Function.Get();
68 Если (!ensure(ConditionFunc))
70   Возвращает Result
73 Ветка препроцессора — #if WITH_EDITOR
75   Если (!ConditionFunc->HasMetaData(FBlueprintMetadata::MD_CallInEditor) || ConditionFunc->GetMetaData(FBlueprintMetadata::MD_CallInEditor) != TEXT("true"))
77     Если (ConditionContext.WorldContext)
79       Объявляет — const UWorld* World = ConditionContext.WorldContext->GetWorld();
80       Если (World && World->IsEditorWorld() && !World->IsPlayInEditor())
82         Возвращает Result
89 Объявляет — uint8* Parameters = (uint8*)FMemory_Alloca(ConditionFunc->ParmsSize + ConditionFunc->MinAlignment);
90 Записывает в Parameters значение Align(Parameters, ConditionFunc->MinAlignment)
93 Вызывает FMemory::Memzero(Parameters, ConditionFunc->ParmsSize)
95 Объявляет — FBoolProperty* ReturnProp = nullptr;
96 Цикл — for (TFieldIterator<FProperty> It(ConditionFunc); It; ++It)
98   Объявляет — FProperty* LocalProp = *It;
99   Вызывает checkSlow(LocalProp)
100   Если (!LocalProp->HasAnyPropertyFlags(CPF_ZeroConstructor) && LocalProp->HasAllPropertyFlags(CPF_Parm))
102     Вызывает LocalProp->InitializeValue_InContainer(Parameters)
105   Если (LocalProp->HasAnyPropertyFlags(CPF_ReturnParm))
107     Вызывает ensureMsgf(ReturnProp == nullptr, TEXT("Found more than one return parameter in blueprint condition resolver function!"))
109     Записывает в ReturnProp значение CastFieldChecked<FBoolProperty>(LocalProp)
114 Если (FProperty* ConditionContextProp = DirectorBlueprintConditionData.ConditionContextProperty.Get())
116   Вызывает ConditionContextProp->SetValue_InContainer(Parameters, &ConditionContext)
119 Ветка препроцессора — #if WITH_EDITOR
122   Если (ReturnProp != nullptr)
124     Если (ensureMsgf(ReturnProp != nullptr, TEXT("The director blueprint condition evaluation function has no return value of type bool")))
125       Операция — 
129 Вызывает DirectorInstance->ProcessEvent(ConditionFunc, Parameters)
132 Вызывает ReturnProp->GetValue_InContainer(Parameters, static_cast<void*>(&Result))
136 Цикл — for (TFieldIterator<FProperty> It(ConditionFunc); It; ++It)
138   Объявляет — FProperty* LocalProp = *It;
139   Вызывает checkSlow(LocalProp)
141   Если (LocalProp->HasAllPropertyFlags(CPF_Parm))
143     Вызывает It->DestroyValue_InContainer(Parameters)
147 Возвращает Result
```

<a id="sym-1477272"></a>

## UMovieSceneDirectorBlueprintCondition::EvaluateConditionInternal

Source/Runtime/MovieSceneTracks/Private/Conditions/MovieSceneDirectorBlueprintCondition.cpp, строка 150 · function

```
bool UMovieSceneDirectorBlueprintCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

Возвращает результат FMovieSceneDirectorBlueprintConditionInvoker::EvaluateDirectorBlueprintCondition с аргументами BindingGuid, SequenceID, SharedPlaybackState, DirectorBlueprintConditionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FMovieSceneDirectorBlueprintConditionInvoker::EvaluateDirectorBlueprintCondition(BindingGuid, SequenceID, SharedPlaybackState, DirectorBlueprintConditionData)
```

<a id="sym-1477273"></a>

## UMovieScenePlatformCondition::EvaluateConditionInternal

Source/Runtime/MovieSceneTracks/Private/Conditions/MovieScenePlatformCondition.cpp, строка 11 · function

```
bool UMovieScenePlatformCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 11–15

```
13 Объявляет — FString PlatformName = UGameplayStatics::GetPlatformName();
14 Возвращает ValidPlatforms.Contains(*PlatformName)
```

<a id="sym-1477274"></a>

## UMovieSceneScalabilityCondition::EvaluateConditionInternal

Source/Runtime/MovieSceneTracks/Private/Conditions/MovieSceneScalabilityCondition.cpp, строка 9 · function

```
bool UMovieSceneScalabilityCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 9–70

```
11 Объявляет — using namespace Scalability;
12 Объявляет — const FQualityLevels& QualityLevels = GetQualityLevels();
14 Объявляет — int32 CurrentLevel = 0;
16 Выбор ветви — switch (Group)
18   Ветка EMovieSceneScalabilityConditionGroup::ViewDistance
19     Записывает в CurrentLevel значение QualityLevels.ViewDistanceQuality
20     Выходит из ближайшего цикла или switch — break;
21   Ветка EMovieSceneScalabilityConditionGroup::AntiAliasing
22     Записывает в CurrentLevel значение QualityLevels.AntiAliasingQuality
23     Выходит из ближайшего цикла или switch — break;
24   Ветка EMovieSceneScalabilityConditionGroup::Shadow
25     Записывает в CurrentLevel значение QualityLevels.ShadowQuality
26     Выходит из ближайшего цикла или switch — break;
27   Ветка EMovieSceneScalabilityConditionGroup::GlobalIllumination
28     Записывает в CurrentLevel значение QualityLevels.GlobalIlluminationQuality
29     Выходит из ближайшего цикла или switch — break;
30   Ветка EMovieSceneScalabilityConditionGroup::Reflection
31     Записывает в CurrentLevel значение QualityLevels.ReflectionQuality
32     Выходит из ближайшего цикла или switch — break;
33   Ветка EMovieSceneScalabilityConditionGroup::PostProcess
34     Записывает в CurrentLevel значение QualityLevels.PostProcessQuality
35     Выходит из ближайшего цикла или switch — break;
36   Ветка EMovieSceneScalabilityConditionGroup::Texture
37     Записывает в CurrentLevel значение QualityLevels.TextureQuality
38     Выходит из ближайшего цикла или switch — break;
39   Ветка EMovieSceneScalabilityConditionGroup::Effects
40     Записывает в CurrentLevel значение QualityLevels.EffectsQuality
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EMovieSceneScalabilityConditionGroup::Foliage
43     Записывает в CurrentLevel значение QualityLevels.FoliageQuality
44     Выходит из ближайшего цикла или switch — break;
45   Ветка EMovieSceneScalabilityConditionGroup::Shading
46     Записывает в CurrentLevel значение QualityLevels.ShadingQuality
47     Выходит из ближайшего цикла или switch — break;
48   Ветка EMovieSceneScalabilityConditionGroup::Landscape
49     Записывает в CurrentLevel значение QualityLevels.LandscapeQuality
50     Выходит из ближайшего цикла или switch — break;
53 Объявляет — int32 CompareValue = (int32)Level;
55 Выбор ветви — switch (Operator)
57   Ветка EMovieSceneScalabilityConditionOperator::LessThan
58     Возвращает CurrentLevel < CompareValue
59   Ветка EMovieSceneScalabilityConditionOperator::LessThanOrEqualTo
60     Возвращает CurrentLevel <= CompareValue
61   Ветка EMovieSceneScalabilityConditionOperator::EqualTo
62     Возвращает CurrentLevel == CompareValue
63   Ветка EMovieSceneScalabilityConditionOperator::GreaterThanOrEqualTo
64     Возвращает CurrentLevel >= CompareValue
65   Ветка EMovieSceneScalabilityConditionOperator::GreaterThan
66     Возвращает CurrentLevel > CompareValue
69 Возвращает false
```

<a id="sym-1477275"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::UMovieSceneInterrogatedPropertyInstantiatorSystem

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 18 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::UMovieSceneInterrogatedPropertyInstantiatorSystem(const FObjectInitializer & ObjInit)
```

AST · строки 18–40

```
19 Инициализирует — : Super(ObjInit)
21 Объявляет — using namespace UE::MovieScene;
23 Записывает в BuiltInComponents значение FBuiltInComponentTypes::Get()
25 Записывает в RecomposerImpl.OnGetPropertyInfo значение FOnGetPropertyRecomposerPropertyInfo::CreateUObject( this, &UMovieSceneInterrogatedPropertyInstantiatorSystem::FindPropertyFromSource)
28 Записывает в RelevantComponent значение BuiltInComponents->Interrogation.InputKey
29 Обновляет SystemCategories операцией |= с FSystemInterrogator::GetInterrogationCategory()
31 Если (HasAnyFlags(RF_ClassDefaultObject))
33   Вызывает DefineComponentProducer(GetClass(), BuiltInComponents->BlendChannelInput)
34   Вызывает DefineComponentProducer(GetClass(), BuiltInComponents->SymbolicTags.CreatesEntities)
36   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneInitialValueSystem::StaticClass())
39 Вызывает CleanFastPathMask.Set(BuiltInComponents->Interrogation.OutputKey)
```

<a id="sym-1477276"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 42 · function

```
bool UMovieSceneInterrogatedPropertyInstantiatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 42–47

```
44 Объявляет — using namespace UE::MovieScene;
46 Возвращает InLinker->EntityManager.Contains(FEntityComponentFilter().All({ BuiltInComponents->PropertyBinding, BuiltInComponents->Interrogation.InputKey }))
```

<a id="sym-1477277"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::FindPropertyFromSource

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 49 · function

```
UE::MovieScene::FPropertyRecomposerPropertyInfo UMovieSceneInterrogatedPropertyInstantiatorSystem::FindPropertyFromSource(FMovieSceneEntityID EntityID,UObject * Object) const
```

AST · строки 49–58

```
51 Объявляет — using namespace UE::MovieScene;
53 Если (const FPropertyInfo* Property = PropertyTracker.FindOutput(EntityID))
55   Возвращает FPropertyRecomposerPropertyInfo { Property->BlendChannel, Property->Blender.Get(), Property->PropertyEntityID }
57 Возвращает FPropertyRecomposerPropertyInfo::Invalid()
```

<a id="sym-1477278"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlendChannel

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 60 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::FValueRecompositionResult UMovieSceneInterrogatedPropertyInstantiatorSystem::RecomposeBlendChannel(const UE::MovieScene::FPropertyDefinition & PropertyDefinition,int32 ChannelCompositeIndex,const UE::MovieScene::FDecompositionQuery & InQuery,double InCurrentValue)
```

AST · строки 60–95

```
62 Объявляет — using namespace UE::MovieScene;
64 Объявляет — FValueRecompositionResult Result(InCurrentValue, InQuery.Entities.Num());
66 Если (InQuery.Entities.Num() == 0)
68   Возвращает Result
71 Объявляет — const FPropertyInfo* Property = PropertyTracker.FindOutput(InQuery.Entities[0]);
72 Если (!Property || Property->BlendChannel == INVALID_BLEND_CHANNEL)
74   Возвращает Result
77 Объявляет — UMovieSceneBlenderSystem* Blender = Property->Blender.Get();
78 Если (!Blender)
80   Возвращает Result
83 Объявляет — FValueDecompositionParams Params;
84 Записывает в Params.Query значение InQuery
85 Записывает в Params.PropertyEntityID значение Property->PropertyEntityID
86 Записывает в Params.DecomposeBlendChannel значение Property->BlendChannel
87 Записывает в Params.PropertyTag значение PropertyDefinition.PropertyType
89 Объявляет — TArrayView<const FPropertyCompositeDefinition> Composites = BuiltInComponents->PropertyRegistry.GetComposites(PropertyDefinition);
90 Вызывает check(Composites.IsValidIndex(ChannelCompositeIndex))
92 Вызывает PropertyDefinition.Handler->RecomposeBlendChannel(PropertyDefinition, Composites, ChannelCompositeIndex, Params, Blender, InCurrentValue, Result.Values)
94 Возвращает Result
```

<a id="sym-1477279"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::PropertySupportsFastPath

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 98 · function

```
bool UMovieSceneInterrogatedPropertyInstantiatorSystem::PropertySupportsFastPath(TArrayView<const FMovieSceneEntityID> Inputs,FPropertyInfo * Output) const
```

AST · строки 98–125

```
100 Объявляет — using namespace UE::MovieScene;
103 Если (Output->BlendChannel != INVALID_BLEND_CHANNEL || Output->PropertyEntityID.IsValid())
105   Возвращает false
107 Иначе
107   Если (Inputs.Num() > 1)
109     Возвращает false
112 Перебор — for (FMovieSceneEntityID Input : Inputs)
114   Объявляет — FComponentMask Type = Linker->EntityManager.GetEntityType(Input);
115   Если (Type.Contains(BuiltInComponents->Tags.RelativeBlend) || Type.Contains(BuiltInComponents->Tags.AdditiveBlend) || Type.Contains(BuiltInComponents->Tags.OverrideBlend) || Type.Contains(BuiltInComponents->Tags.AdditiveFromBaseBlend) || Type.Contains(BuiltInComponents->WeightAndEasingResult))
121     Возвращает false
124 Возвращает true
```

<a id="sym-1477280"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::ResolveBlenderClass

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 127 · function

```
UClass * UMovieSceneInterrogatedPropertyInstantiatorSystem::ResolveBlenderClass(const UE::MovieScene::FPropertyDefinition & PropertyDefinition,TArrayView<const FMovieSceneEntityID> Inputs) const
```

AST · строки 127–149

```
129 Объявляет — using namespace UE::MovieScene;
131 Объявляет — UClass* BlenderClass = PropertyDefinition.BlenderSystemClass;
133 Перебор — for (FMovieSceneEntityID Input : Inputs)
135   Объявляет — TOptionalComponentReader<TSubclassOf<UMovieSceneBlenderSystem>> BlenderTypeComponent = Linker->EntityManager.ReadComponent(Input, BuiltInComponents->BlenderType);
136   Если (BlenderTypeComponent)
138     Записывает в BlenderClass значение BlenderTypeComponent->Get()
139     Выходит из ближайшего цикла или switch — break;
143 Если (!ensureMsgf(BlenderClass, TEXT("No default blender class specified on property, and no custom blender specified on entities. Falling back to double blender.")))
145   Записывает в BlenderClass значение UMovieScenePiecewiseDoubleBlenderSystem::StaticClass()
148 Возвращает BlenderClass
```

<a id="sym-1477281"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::InitializeOutput

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 151 · function

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::InitializeOutput(UE::MovieScene::FInterrogationKey Key,TArrayView<const FMovieSceneEntityID> Inputs,FPropertyInfo * Output,UE::MovieScene::FEntityOutputAggregate Aggregate)
```

AST · строки 151–156

```
153 Объявляет — using namespace UE::MovieScene;
155 Вызывает UpdateOutput(Key, Inputs, Output, Aggregate)
```

<a id="sym-1477282"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 158 · function

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput(UE::MovieScene::FInterrogationKey Key,TArrayView<const FMovieSceneEntityID> Inputs,FPropertyInfo * Output,UE::MovieScene::FEntityOutputAggregate Aggregate)
```

AST · строки 158–288

```
160 Объявляет — using namespace UE::MovieScene;
162 Вызывает check(Inputs.Num() > 0)
164 Объявляет — auto FindPropertyIndex = [this, Input = Inputs[0]](const FPropertyDefinition& InDefinition) { return this->Linker->EntityManager.HasComponent(Input, InDefinition.PropertyType); };
168 Объявляет — TArrayView<const FPropertyDefinition> Properties = BuiltInComponents->PropertyRegistry.GetProperties();
170 Объявляет — const FPropertyDefinition* PropertyDefinition = Algo::FindByPredicate(Properties, FindPropertyIndex);
171 Вызывает check(PropertyDefinition)
173 Если (PropertySupportsFastPath(Inputs, Output))
175   Вызывает Linker->EntityManager.AddComponent(Inputs[0], BuiltInComponents->Interrogation.OutputKey, Key)
177   Если (PropertyDefinition->MetaDataTypes.Num() > 0)
179     Объявляет — FComponentMask NewMask;
180     Перебор — for (FComponentTypeID Component : PropertyDefinition->MetaDataTypes)
182       Вызывает NewMask.Set(Component)
184     Вызывает Linker->EntityManager.AddComponents(Inputs[0], NewMask)
186   Завершает вызов без значения
189 Объявляет — TArrayView<const FPropertyCompositeDefinition> Composites = BuiltInComponents->PropertyRegistry.GetComposites(*PropertyDefinition);
192 Объявляет — UClass* BlenderClass = ResolveBlenderClass(*PropertyDefinition, Inputs);
194 Объявляет — UMovieSceneBlenderSystem* ExistingBlender = Output->Blender.Get();
195 Если (ExistingBlender && BlenderClass != ExistingBlender->GetClass())
197   Объявляет — const FMovieSceneBlendChannelID BlendChannel(ExistingBlender->GetBlenderSystemID(), Output->BlendChannel);
198   Вызывает ExistingBlender->ReleaseBlendChannel(BlendChannel)
199   Записывает в Output->BlendChannel значение INVALID_BLEND_CHANNEL
202 Объявляет — UMovieSceneBlenderSystem* BlenderSystem = CastChecked<UMovieSceneBlenderSystem>(Linker->LinkSystem(BlenderClass));
203 Записывает в Output->Blender значение BlenderSystem
205 Объявляет — const bool bWasAlreadyBlended = Output->BlendChannel != INVALID_BLEND_CHANNEL;
206 Если (!bWasAlreadyBlended)
208   Объявляет — const FMovieSceneBlendChannelID BlendChannel = Output->Blender->AllocateBlendChannel();
209   Записывает в Output->BlendChannel значение BlendChannel.ChannelID
212 Объявляет — FComponentMask NewMask;
213 Объявляет — FComponentMask OldMask;
215 Если (PropertyDefinition->MetaDataTypes.Num() > 0)
217   Перебор — for (FComponentTypeID Component : PropertyDefinition->MetaDataTypes)
219     Вызывает NewMask.Set(Component)
223 Если (!bWasAlreadyBlended)
225   Вызывает NewMask.Set(PropertyDefinition->InitialValueType)
227   Цикл — for (int32 CompositeIndex = 0; CompositeIndex < Composites.Num(); ++CompositeIndex)
229     Объявляет — const FComponentTypeID CompositeType = Composites[CompositeIndex].ComponentTypeID;
231     Объявляет — const bool bHasChannel = Algo::FindByPredicate(Inputs, [this, CompositeType](FMovieSceneEntityID Input) { return this->Linker->EntityManager.HasComponent(Input, CompositeType); }) != nullptr;
232     Если (bHasChannel)
234       Вызывает NewMask.Set(CompositeType)
237   Вызывает NewMask.Set(PropertyDefinition->PropertyType)
239   Объявляет — const FMovieSceneBlendChannelID BlendChannel(Output->Blender->GetBlenderSystemID(), Output->BlendChannel);
242   Объявляет — FMovieSceneEntityID NewEntityID = FEntityBuilder() .Add(BuiltInComponents->Interrogation.OutputKey, Key) .Add(BuiltInComponents->BlendChannelOutput, BlendChannel) .AddTag(BuiltInComponents->Tags.NeedsLink) .AddTag(BlenderSystem->GetBlenderTypeTag()) .AddMutualComponents() .CreateEntity(&Linker->EntityManager, NewMask);
250   Если (Output->PropertyEntityID)
253     Вызывает Linker->EntityManager.CopyComponents(Output->PropertyEntityID, NewEntityID, Linker->EntityManager.GetComponents()->GetMigrationMask())
256     Вызывает Linker->EntityManager.AddComponent(Output->PropertyEntityID, BuiltInComponents->BlendChannelInput, BlendChannel)
257     Вызывает Linker->EntityManager.RemoveComponents(Output->PropertyEntityID, CleanFastPathMask)
260   Записывает в Output->PropertyEntityID значение NewEntityID
262 Иначе
264   Объявляет — FComponentMask NewEntityType = Linker->EntityManager.GetEntityType(Output->PropertyEntityID);
267   Цикл — for (int32 CompositeIndex = 0; CompositeIndex < Composites.Num(); ++CompositeIndex)
269     Объявляет — const FComponentTypeID CompositeType = Composites[CompositeIndex].ComponentTypeID;
271     Объявляет — const bool bHasChannel = Algo::FindByPredicate(Inputs, [this, CompositeType](FMovieSceneEntityID Input) { return this->Linker->EntityManager.HasComponent(Input, CompositeType); }) != nullptr;
272     Записывает в NewEntityType[CompositeType] значение bHasChannel
275   Вызывает NewEntityType.Set(PropertyDefinition->PropertyType)
277   Вызывает Linker->EntityManager.ChangeEntityType(Output->PropertyEntityID, NewEntityType)
281 Перебор — for (FMovieSceneEntityID Input : Inputs)
283   Объявляет — const FMovieSceneBlendChannelID BlendChannel(Output->Blender->GetBlenderSystemID(), Output->BlendChannel);
284   Вызывает Linker->EntityManager.AddComponent(Input, BuiltInComponents->BlendChannelInput, BlendChannel)
285   Вызывает Linker->EntityManager.AddComponent(Input, BlenderSystem->GetBlenderTypeTag())
286   Вызывает Linker->EntityManager.RemoveComponents(Input, CleanFastPathMask)
```

<a id="sym-1477283"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput::__anon3f4eaf780102

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 165 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput::__anon3f4eaf780102(const FPropertyDefinition& InDefinition)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this, Input = Inputs[0]]
166 Возвращает this->Linker->EntityManager.HasComponent(Input, InDefinition.PropertyType)
```

<a id="sym-1477284"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput::__anon3f4eaf780202

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 231 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput::__anon3f4eaf780202(FMovieSceneEntityID Input)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — [this, CompositeType]
231 Возвращает this->Linker->EntityManager.HasComponent(Input, CompositeType)
```

<a id="sym-1477285"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput::__anon3f4eaf780302

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 271 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::UpdateOutput::__anon3f4eaf780302(FMovieSceneEntityID Input)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [this, CompositeType]
271 Возвращает this->Linker->EntityManager.HasComponent(Input, CompositeType)
```

<a id="sym-1477286"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::DestroyOutput

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 290 · function

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::DestroyOutput(UE::MovieScene::FInterrogationKey Key,FPropertyInfo * Output,UE::MovieScene::FEntityOutputAggregate Aggregate)
```

AST · строки 290–301

```
292 Если (Output->BlendChannel != INVALID_BLEND_CHANNEL)
294   Если (UMovieSceneBlenderSystem* Blender = Output->Blender.Get())
296     Объявляет — const FMovieSceneBlendChannelID BlendChannel(Blender->GetBlenderSystemID(), Output->BlendChannel);
297     Вызывает Blender->ReleaseBlendChannel(BlendChannel)
299   Вызывает Linker->EntityManager.AddComponents(Output->PropertyEntityID, BuiltInComponents->FinishedMask)
```

<a id="sym-1477287"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 303 · function

```
void UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 303–341

```
305 Вызывает PropertyTracker.Initialize(this)
307 Объявляет — using namespace UE::MovieScene;
310 Объявляет — TArrayView<const FPropertyDefinition> AllProperties = BuiltInComponents->PropertyRegistry.GetProperties();
312 Объявляет — auto LinkCallback = [this, AllProperties](const FEntityAllocation* Allocation, TRead<FInterrogationKey> InterrogationChannels) { const int32 PropertyDefinitionIndex = Algo::IndexOfByPredicate(AllProperties, [=](const FPropertyDefinition& InDefinition){ return Allocation->HasComponent(InDefinition.PropertyType); }); if (PropertyDefinitionIndex != INDEX_NONE) { this->PropertyTracker.VisitLinkedAllocation(Allocation, InterrogationChannels); } };
320 Объявляет — auto UnlinkCallback = [this, AllProperties](const FEntityAllocation* Allocation) { const int32 PropertyDefinitionIndex = Algo::IndexOfByPredicate(AllProperties, [=](const FPropertyDefinition& InDefinition){ return Allocation->HasComponent(InDefinition.PropertyType); }); if (PropertyDefinitionIndex != INDEX_NONE) { this->PropertyTracker.VisitUnlinkedAllocation(Allocation); } };
330 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->Interrogation.InputKey) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerAllocation(&Linker->EntityManager, LinkCallback)
335 Вызывает FEntityTaskBuilder() .FilterAll({ BuiltInComponents->Interrogation.InputKey, BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerAllocation(&Linker->EntityManager, UnlinkCallback)
340 Вызывает PropertyTracker.ProcessInvalidatedOutputs(Linker, *this)
```

<a id="sym-1477288"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun::__anon3f4eaf780402

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 313 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun::__anon3f4eaf780402(const FEntityAllocation* Allocation, TRead<FInterrogationKey> InterrogationChannels)
```

Лямбда AST · строки 313–319

```
312 Захват лямбды — [this, AllProperties]
314 Объявляет — const int32 PropertyDefinitionIndex = Algo::IndexOfByPredicate(AllProperties, [=](const FPropertyDefinition& InDefinition){ return Allocation->HasComponent(InDefinition.PropertyType); });
315 Если (PropertyDefinitionIndex != INDEX_NONE)
317   Вызывает this->PropertyTracker.VisitLinkedAllocation(Allocation, InterrogationChannels)
```

<a id="sym-1477289"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun::__anon3f4eaf780402::__anon3f4eaf780502

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 314 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun::__anon3f4eaf780402::__anon3f4eaf780502(const FPropertyDefinition& InDefinition)
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [=]
314 Возвращает Allocation->HasComponent(InDefinition.PropertyType)
```

<a id="sym-1477290"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun::__anon3f4eaf780602

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 321 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun::__anon3f4eaf780602(const FEntityAllocation* Allocation)
```

Лямбда AST · строки 321–327

```
320 Захват лямбды — [this, AllProperties]
322 Объявляет — const int32 PropertyDefinitionIndex = Algo::IndexOfByPredicate(AllProperties, [=](const FPropertyDefinition& InDefinition){ return Allocation->HasComponent(InDefinition.PropertyType); });
323 Если (PropertyDefinitionIndex != INDEX_NONE)
325   Вызывает this->PropertyTracker.VisitUnlinkedAllocation(Allocation)
```

<a id="sym-1477291"></a>

## UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun::__anon3f4eaf780602::__anon3f4eaf780702

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogatedPropertyInstantiator.cpp, строка 322 · function

```
UMovieSceneInterrogatedPropertyInstantiatorSystem::OnRun::__anon3f4eaf780602::__anon3f4eaf780702(const FPropertyDefinition& InDefinition)
```

Лямбда AST · строки 322–322

```
322 Захват лямбды — [=]
322 Возвращает Allocation->HasComponent(InDefinition.PropertyType)
```

<a id="sym-1477292"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 36 · function

```
bool UE::MovieScene::operator ==(FImportedInterrogationEntityKey A,FImportedInterrogationEntityKey B)
```

AST · строки 36–39

```
38 Возвращает A.InterrogationKey == B.InterrogationKey && A.Entity == B.Entity
```

<a id="sym-1477293"></a>

## UE::MovieScene::operator !=

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 40 · function

```
bool UE::MovieScene::operator !=(FImportedInterrogationEntityKey A,FImportedInterrogationEntityKey B)
```

AST · строки 40–43

```
42 Возвращает !(A == B)
```

<a id="sym-1477294"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 44 · function

```
uint32 UE::MovieScene::GetTypeHash(const FImportedInterrogationEntityKey & In)
```

AST · строки 44–47

```
46 Возвращает HashCombine(GetTypeHash(In.InterrogationKey), GetTypeHash(In.Entity))
```

<a id="sym-1477295"></a>

## UE::MovieScene::FSystemInterrogatorEntityTracker::TrackEntity

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 55 · function

```
void UE::MovieScene::FSystemInterrogatorEntityTracker::TrackEntity(const FInterrogationKey & InterrogationKey,const FMovieSceneEvaluationFieldEntityKey & EntityKey,FMovieSceneEntityID EntityID)
```

Передаёт управление ImportedEntities.Add с аргументами FImportedInterrogationEntityKey{ InterrogationKey, EntityKey }, EntityID. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает ImportedEntities.Add(FImportedInterrogationEntityKey{ InterrogationKey, EntityKey }, EntityID)
```

<a id="sym-1477296"></a>

## UE::MovieScene::FSystemInterrogatorEntityTracker::FindTrackedEntity

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 60 · function

```
FMovieSceneEntityID UE::MovieScene::FSystemInterrogatorEntityTracker::FindTrackedEntity(const FInterrogationKey & InterrogationKey,const FMovieSceneEvaluationFieldEntityKey & EntityKey)
```

Возвращает результат ImportedEntities.FindRef с аргументами FImportedInterrogationEntityKey{ InterrogationKey, EntityKey }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает ImportedEntities.FindRef(FImportedInterrogationEntityKey{ InterrogationKey, EntityKey })
```

<a id="sym-1477297"></a>

## UE::MovieScene::FSystemInterrogatorEntityTracker::Reset

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 65 · function

```
void UE::MovieScene::FSystemInterrogatorEntityTracker::Reset()
```

Передаёт управление ImportedEntities.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает ImportedEntities.Reset()
```

<a id="sym-1477298"></a>

## UE::MovieScene::FInterrogationChannels::FInterrogationChannels

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 72 · function

```
UE::MovieScene::FInterrogationChannels::FInterrogationChannels()
```

Передаёт управление ActiveChannelBits.Add с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 72–76

```
75 Вызывает ActiveChannelBits.Add(false)
```

<a id="sym-1477299"></a>

## UE::MovieScene::FInterrogationChannels::~FInterrogationChannels

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 78 · function

```
UE::MovieScene::FInterrogationChannels::~FInterrogationChannels()
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1477300"></a>

## UE::MovieScene::FInterrogationChannels::Reset

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 81 · function

```
void UE::MovieScene::FInterrogationChannels::Reset()
```

AST · строки 81–92

```
83 Вызывает Interrogations.Empty()
84 Вызывает ActiveChannelBits.Empty()
87 Вызывает ActiveChannelBits.Add(false)
89 Вызывает ObjectToChannel.Empty()
91 Вызывает SparseChannelInfo.Empty()
```

<a id="sym-1477301"></a>

## UE::MovieScene::FInterrogationChannels::AllocateChannel

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 94 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::AllocateChannel(FInterrogationChannel ParentChannel,const FMovieScenePropertyBinding & PropertyBinding)
```

AST · строки 94–111

```
96 Если (!ensureMsgf(ActiveChannelBits.Num() < MAX_int32, TEXT("Reached the maximum available number of interrogation channels")))
98   Возвращает FInterrogationChannel::Invalid()
101 Объявляет — FInterrogationChannel Channel = FInterrogationChannel::FromIndex(ActiveChannelBits.Num());
102 Вызывает ActiveChannelBits.Add(false)
104 Если (ParentChannel || !PropertyBinding.PropertyPath.IsNone())
106   Объявляет — FInterrogationChannelInfo& ChannelInfo = SparseChannelInfo.Get(Channel);
107   Записывает в ChannelInfo.ParentChannel значение ParentChannel
108   Записывает в ChannelInfo.PropertyBinding значение PropertyBinding
110 Возвращает Channel
```

<a id="sym-1477302"></a>

## UE::MovieScene::FInterrogationChannels::AllocateChannel

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 113 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::AllocateChannel(UObject * Object,const FMovieScenePropertyBinding & PropertyBinding)
```

AST · строки 113–116

```
115 Возвращает AllocateChannel(Object, FInterrogationChannel::Invalid(), PropertyBinding)
```

<a id="sym-1477303"></a>

## UE::MovieScene::FInterrogationChannels::AllocateChannel

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 118 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::AllocateChannel(UObject * Object,FInterrogationChannel ParentChannel,const FMovieScenePropertyBinding & PropertyBinding)
```

AST · строки 118–127

```
120 Объявляет — FInterrogationChannel NewChannel = AllocateChannel(ParentChannel, PropertyBinding);
121 Если (NewChannel)
123   Вызывает ObjectToChannel.Add(Object, NewChannel)
124   Записывает в SparseChannelInfo.Get(NewChannel).WeakObject значение Object
126 Возвращает NewChannel
```

<a id="sym-1477304"></a>

## UE::MovieScene::FInterrogationChannels::FindChannel

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 129 · function

```
FInterrogationChannel UE::MovieScene::FInterrogationChannels::FindChannel(UObject * Object)
```

Возвращает результат ObjectToChannel.FindRef с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает ObjectToChannel.FindRef(Object)
```

<a id="sym-1477305"></a>

## UE::MovieScene::FInterrogationChannels::ActivateChannel

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 134 · function

```
void UE::MovieScene::FInterrogationChannels::ActivateChannel(FInterrogationChannel InChannel)
```

AST · строки 134–137

```
136 Записывает в ActiveChannelBits[InChannel.AsIndex()] значение true
```

<a id="sym-1477306"></a>

## UE::MovieScene::FInterrogationChannels::DeactivateChannel

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 139 · function

```
void UE::MovieScene::FInterrogationChannels::DeactivateChannel(FInterrogationChannel InChannel)
```

AST · строки 139–142

```
141 Записывает в ActiveChannelBits[InChannel.AsIndex()] значение false
```

<a id="sym-1477307"></a>

## UE::MovieScene::FInterrogationChannels::AddInterrogation

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 144 · function

```
int32 UE::MovieScene::FInterrogationChannels::AddInterrogation(const FInterrogationParams & Params)
```

AST · строки 144–155

```
146 Если (!ensureMsgf(Interrogations.Num() != MAX_int32, TEXT("Reached the maximum available number of interrogation channels")))
148   Возвращает INDEX_NONE
151 Объявляет — const int32 InterrogationIndex = Interrogations.Num();
152 Вызывает Interrogations.Add(Params)
154 Возвращает InterrogationIndex
```

<a id="sym-1477308"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 157 · function

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,USceneComponent * SceneComponent,TArray<FTransform> & OutTransforms) const
```

AST · строки 157–164

```
159 Объявляет — FInterrogationChannel Channel = ObjectToChannel.FindRef(SceneComponent);
160 Если (Channel)
162   Вызывает QueryWorldSpaceTransforms(Linker, Channel, OutTransforms)
```

<a id="sym-1477309"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 166 · function

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,USceneComponent * SceneComponent,TArray<FIntermediate3DTransform> & OutTransforms) const
```

AST · строки 166–173

```
168 Объявляет — FInterrogationChannel Channel = ObjectToChannel.FindRef(SceneComponent);
169 Если (Channel)
171   Вызывает QueryLocalSpaceTransforms(Linker, Channel, OutTransforms)
```

<a id="sym-1477310"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 175 · function

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,FInterrogationChannel Channel,TArray<FTransform> & OutTransforms) const
```

AST · строки 175–180

```
177 Объявляет — TBitArray<> ChannelMask(false, Channel.AsIndex()+1);
178 Записывает в ChannelMask[Channel.AsIndex()] значение true
179 Вызывает QueryWorldSpaceTransforms(Linker, ChannelMask, [&OutTransforms](FInterrogationChannel)-> TArray<FTransform>& { return OutTransforms; })
```

<a id="sym-1477311"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50102

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 179 · function

```
TArray<FTransform> & UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50102(FInterrogationChannel)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&OutTransforms]
179 Возвращает OutTransforms
```

<a id="sym-1477312"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 182 · function

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,FInterrogationChannel Channel,TArray<FIntermediate3DTransform> & OutTransforms) const
```

AST · строки 182–187

```
184 Объявляет — TBitArray<> ChannelMask(false, Channel.AsIndex()+1);
185 Записывает в ChannelMask[Channel.AsIndex()] значение true
186 Вызывает QueryLocalSpaceTransforms(Linker, ChannelMask, [&OutTransforms](FInterrogationChannel) -> TArray<FIntermediate3DTransform>& { return OutTransforms; })
```

<a id="sym-1477313"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50202

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 186 · function

```
TArray<FIntermediate3DTransform> & UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50202(FInterrogationChannel)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [&OutTransforms]
186 Возвращает OutTransforms
```

<a id="sym-1477314"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 189 · function

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,TSparseArray<TArray<FTransform>> & OutTransformsByChannel) const
```

AST · строки 189–204

```
191 Объявляет — TBitArray<> AllChannels(true, GetNumChannels());
193 Вызывает OutTransformsByChannel.Reserve(GetNumChannels())
194 Цикл — for (int32 Index = 0; Index < GetNumChannels(); ++Index)
196   Если (!OutTransformsByChannel.IsValidIndex(Index))
198     Вызывает OutTransformsByChannel.Insert(Index, TArray<FTransform>())
200   Вызывает OutTransformsByChannel[Index].Reset(Interrogations.Num())
203 Вызывает QueryWorldSpaceTransforms(Linker, AllChannels, [&OutTransformsByChannel](FInterrogationChannel Channel) -> TArray<FTransform>& { return OutTransformsByChannel[Channel.AsIndex()]; })
```

<a id="sym-1477315"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50302

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 203 · function

```
TArray<FTransform> & UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50302(FInterrogationChannel Channel)
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [&OutTransformsByChannel]
203 Возвращает OutTransformsByChannel[Channel.AsIndex()]
```

<a id="sym-1477316"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 206 · function

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,TSparseArray<TArray<FIntermediate3DTransform>> & OutTransformsByChannel) const
```

AST · строки 206–221

```
208 Объявляет — TBitArray<> AllChannels(true, GetNumChannels());
210 Вызывает OutTransformsByChannel.Reserve(GetNumChannels())
211 Цикл — for (int32 Index = 0; Index < GetNumChannels(); ++Index)
213   Если (!OutTransformsByChannel.IsValidIndex(Index))
215     Вызывает OutTransformsByChannel.Insert(Index, TArray<FIntermediate3DTransform>())
217   Вызывает OutTransformsByChannel[Index].Reset(Interrogations.Num())
220 Вызывает QueryLocalSpaceTransforms(Linker, AllChannels, [&OutTransformsByChannel](FInterrogationChannel Channel) -> TArray<FIntermediate3DTransform>& { return OutTransformsByChannel[Channel.AsIndex()]; })
```

<a id="sym-1477317"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50402

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 220 · function

```
TArray<FIntermediate3DTransform> & UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50402(FInterrogationChannel Channel)
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — [&OutTransformsByChannel]
220 Возвращает OutTransformsByChannel[Channel.AsIndex()]
```

<a id="sym-1477318"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 223 · function

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,const TBitArray<> & ChannelsToQuery,TSparseArray<TArray<FTransform>> & OutTransformsByChannel) const
```

AST · строки 223–235

```
225 Цикл — for (TConstSetBitIterator<> ChannelBit(ChannelsToQuery); ChannelBit; ++ChannelBit)
227   Если (!OutTransformsByChannel.IsValidIndex(ChannelBit.GetIndex()))
229     Вызывает OutTransformsByChannel.Insert(ChannelBit.GetIndex(), TArray<FTransform>())
231   Вызывает OutTransformsByChannel[ChannelBit.GetIndex()].Reset(Interrogations.Num())
234 Вызывает QueryWorldSpaceTransforms(Linker, ChannelsToQuery, [&OutTransformsByChannel](FInterrogationChannel Channel) -> TArray<FTransform>& { return OutTransformsByChannel[Channel.AsIndex()]; })
```

<a id="sym-1477319"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50502

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 234 · function

```
TArray<FTransform> & UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50502(FInterrogationChannel Channel)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [&OutTransformsByChannel]
234 Возвращает OutTransformsByChannel[Channel.AsIndex()]
```

<a id="sym-1477320"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 237 · function

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,const TBitArray<> & ChannelsToQuery,TSparseArray<TArray<FIntermediate3DTransform>> & OutTransformsByChannel) const
```

AST · строки 237–249

```
239 Цикл — for (TConstSetBitIterator<> ChannelBit(ChannelsToQuery); ChannelBit; ++ChannelBit)
241   Если (!OutTransformsByChannel.IsValidIndex(ChannelBit.GetIndex()))
243     Вызывает OutTransformsByChannel.Insert(ChannelBit.GetIndex(), TArray<FIntermediate3DTransform>())
245   Вызывает OutTransformsByChannel[ChannelBit.GetIndex()].Reset(Interrogations.Num())
248 Вызывает QueryLocalSpaceTransforms(Linker, ChannelsToQuery, [&OutTransformsByChannel](FInterrogationChannel Channel) -> TArray<FIntermediate3DTransform>& { return OutTransformsByChannel[Channel.AsIndex()]; })
```

<a id="sym-1477321"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50602

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 248 · function

```
TArray<FIntermediate3DTransform> & UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50602(FInterrogationChannel Channel)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [&OutTransformsByChannel]
248 Возвращает OutTransformsByChannel[Channel.AsIndex()]
```

<a id="sym-1477322"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 252 · function

```
void UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,const TBitArray<> & ChannelsToQuery,GetOutputForChannelType && OnGetOutputForChannel) const
```

AST · строки 252–482

```
254 Объявляет — const int32 NumTransforms = Interrogations.Num();
255 Объявляет — const int32 NumChannels = GetNumChannels();
257 Объявляет — TSparseArray<TArray<FTransform>> VariableTransformsByChannel;
258 Объявляет — TSparseArray<FTransform> BaseValues;
260 Объявляет — TBitArray<> PredicateBits(false, NumChannels);
263 Объявляет — TArray<int32> NumRecursiveChildren;
264 Вызывает NumRecursiveChildren.SetNum(NumChannels)
267 Цикл — for (TConstSetBitIterator<> ChannelBit(ChannelsToQuery); ChannelBit; ++ChannelBit)
269   Объявляет — int32 NumChildren = 0;
271   Объявляет — FInterrogationChannel Channel = FInterrogationChannel::FromIndex(ChannelBit.GetIndex());
272   Если ((bool)ActiveChannelBits[Channel.AsIndex()] == false && SparseChannelInfo.FindObject(Channel) == nullptr)
274     Переходит к следующей итерации — continue;
277   Вызывает OnGetOutputForChannel(Channel).SetNum(NumTransforms)
280   Цикл с условием — while (Channel.IsValid())
282     Объявляет — const int32 ThisChannelIndex = Channel.AsIndex();
283     Записывает в PredicateBits[ThisChannelIndex] значение true
285     Записывает в NumRecursiveChildren[ThisChannelIndex] значение FMath::Max(NumRecursiveChildren[ThisChannelIndex], NumChildren)
288     Объявляет — FTransform BaseValue = FTransform::Identity;
290     Объявляет — const FInterrogationChannelInfo* ChannelInfo = SparseChannelInfo.Find(Channel);
291     Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ChannelInfo ? ChannelInfo->WeakObject.Get() : nullptr))
293       Записывает в BaseValue значение SceneComponent->GetRelativeTransform()
297     Если (!BaseValues.IsValidIndex(ThisChannelIndex))
299       Вызывает BaseValues.Insert(ThisChannelIndex, BaseValue)
303     Если (ActiveChannelBits[ThisChannelIndex] == true && !VariableTransformsByChannel.IsValidIndex(ThisChannelIndex))
305       Вызывает VariableTransformsByChannel.Insert(ThisChannelIndex, TArray<FTransform>())
306       Вызывает VariableTransformsByChannel[ThisChannelIndex].SetNum(Interrogations.Num())
309     Записывает в Channel значение ChannelInfo ? ChannelInfo->ParentChannel : FInterrogationChannel::Invalid()
310     Операция — ++NumChildren
315 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
316 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
320 Объявляет — auto PopulateComplete = [&VariableTransformsByChannel, PredicateBits](FInterrogationKey InterrogationKey, double LocationX, double LocationY, double LocationZ, double RotationX, double RotationY, double RotationZ, double ScaleX, double ScaleY, double ScaleZ) { const int32 ChannelIndex = InterrogationKey.Channel.AsIndex(); if (PredicateBits[ChannelIndex] == true) { VariableTransformsByChannel[ChannelIndex][InterrogationKey.InterrogationIndex] = FTransform( FRotator(RotationY, RotationZ, RotationX), FVector(LocationX, LocationY, LocationZ), FVector(ScaleX, ScaleY, ScaleZ) ); } };
337 Вызывает FEntityTaskBuilder() .Read(Components->Interrogation.OutputKey) .ReadAllOf( Components->DoubleResult[0], Components->DoubleResult[1], Components->DoubleResult[2], Components->DoubleResult[3], Components->DoubleResult[4], Components->DoubleResult[5], Components->DoubleResult[6], Components->DoubleResult[7], Components->DoubleResult[8]) .FilterAll({ TracksComponents->ComponentTransform.PropertyTag }) .Iterate_PerEntity(&Linker->EntityManager, PopulateComplete)
349 Объявляет — FComponentMask CompleteMask;
350 Цикл — for (int32 Index = 0; Index < 9; ++Index)
352   Вызывает CompleteMask.Set(Components->DoubleResult[Index])
355 Объявляет — FEntityComponentFilter Filter;
356 Вызывает Filter.Any(CompleteMask)
357 Вызывает Filter.Deny(CompleteMask)
359 Если (Linker->EntityManager.Contains(Filter))
361   Объявляет — auto PopulatePartial = [&VariableTransformsByChannel, &PredicateBits, &BaseValues, Components](const FEntityAllocation* Allocation, const FInterrogationKey* Keys) { const int32 Num = Allocation->Num(); TOptionalComponentReader<double> DoubleComponents[9]; for (int32 Index = 0; Index < 9; ++Index) { DoubleComponents[Index] = Allocation->TryReadComponents(Components->DoubleResult[Index]); } for (int32 ComponentIndex = 0; ComponentIndex < Num; ++ComponentIndex) { FInterrogationKey InterrogationKey = Keys[ComponentIndex]; const int32 ChannelIndex = InterrogationKey.Channel.AsIndex(); if (PredicateBits[ChannelIndex] == true) { FTransform Transform = BaseValues[ChannelIndex]; FVector Location = Transform.GetTranslation(); FRotator Rotation = Transform.GetRotation().Rotator(); FVector Scale = Transform.GetScale3D(); if (DoubleComponents[0]) { Location.X = DoubleComponents[0][ComponentIndex]; } if (DoubleComponents[1]) { Location.Y = DoubleComponents[1][ComponentIndex]; } if (DoubleComponents[2]) { Location.Z = DoubleComponents[2][ComponentIndex]; } if (DoubleComponents[3]) { Rotation.Roll = DoubleComponents[3][ComponentIndex]; } if (DoubleComponents[4]) { Rotation.Pitch = DoubleComponents[4][ComponentIndex]; } if (DoubleComponents[5]) { Rotation.Yaw = DoubleComponents[5][ComponentIndex]; } if (DoubleComponents[6]) { Scale.X = DoubleComponents[6][ComponentIndex]; } if (DoubleComponents[7]) { Scale.Y = DoubleComponents[7][ComponentIndex]; } if (DoubleComponents[8]) { Scale.Z = DoubleComponents[8][ComponentIndex]; } VariableTransformsByChannel[ChannelIndex][InterrogationKey.InterrogationIndex] = FTransform(Rotation, Location, Scale); } } };
398   Вызывает FEntityTaskBuilder() .Read(Components->Interrogation.OutputKey) .FilterAny(CompleteMask) .FilterOut(CompleteMask) .FilterAll({ TracksComponents->ComponentTransform.PropertyTag }) .Iterate_PerAllocation(&Linker->EntityManager, PopulatePartial)
411 Объявляет — TArray<FInterrogationChannel> ChannelsByDepth;
412 Цикл — for (TConstSetBitIterator<> ChannelBit(PredicateBits); ChannelBit; ++ChannelBit)
414   Вызывает ChannelsByDepth.Add(FInterrogationChannel::FromIndex(ChannelBit.GetIndex()))
416 Вызывает Algo::Sort(ChannelsByDepth, [&NumRecursiveChildren](FInterrogationChannel A, FInterrogationChannel B){ return NumRecursiveChildren[A.AsIndex()] > NumRecursiveChildren[B.AsIndex()]; })
418 Перебор — for (FInterrogationChannel Channel : ChannelsByDepth)
420   Объявляет — TArray<FTransform>& ChannelOutput = OnGetOutputForChannel(Channel);
422   Объявляет — const int32 ChannelIndex = Channel.AsIndex();
425   Объявляет — FInterrogationChannel Parent = SparseChannelInfo.FindParent(Channel);
426   Объявляет — FTransform OffsetFromAnimatedParent = FTransform::Identity;
428   Объявляет — bool bProcessedTransforms = false;
431   Цикл с условием — while (Parent)
434     Если (VariableTransformsByChannel.IsValidIndex(Parent.AsIndex()))
436       Объявляет — TArray<FTransform>& ParentTransforms = VariableTransformsByChannel[Parent.AsIndex()];
439       Если (VariableTransformsByChannel.IsValidIndex(ChannelIndex))
441         Объявляет — TArray<FTransform>& ChildTransforms = VariableTransformsByChannel[ChannelIndex];
442         Цикл — for (int32 Index = 0; Index < Interrogations.Num(); ++Index)
444           Записывает в ChildTransforms[Index] значение ChildTransforms[Index] * OffsetFromAnimatedParent * ParentTransforms[Index]
446         Записывает в ChannelOutput значение ChildTransforms
448       Иначе
450         Цикл — for (int32 Index = 0; Index < Interrogations.Num(); ++Index)
452           Записывает в ChannelOutput[Index] значение BaseValues[ChannelIndex] * OffsetFromAnimatedParent * ParentTransforms[Index]
456       Записывает в bProcessedTransforms значение true
457       Выходит из ближайшего цикла или switch — break;
460     Записывает в OffsetFromAnimatedParent значение BaseValues[Parent.AsIndex()] * OffsetFromAnimatedParent
461     Записывает в Parent значение SparseChannelInfo.FindParent(Parent)
464   Если (!bProcessedTransforms)
466     Если (VariableTransformsByChannel.IsValidIndex(ChannelIndex))
468       Объявляет — TArray<FTransform>& ChildTransforms = VariableTransformsByChannel[ChannelIndex];
469       Цикл — for (int32 Index = 0; Index < Interrogations.Num(); ++Index)
471         Записывает в ChannelOutput[Index] значение ChildTransforms[Index] * OffsetFromAnimatedParent
475     Иначе
475       Перебор — for (FTransform& Transform : ChannelOutput)
477         Записывает в Transform значение OffsetFromAnimatedParent
```

<a id="sym-1477323"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50702

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 324 · function

```
UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50702(FInterrogationKey InterrogationKey, double LocationX, double LocationY, double LocationZ, double RotationX, double RotationY, double RotationZ, double ScaleX, double ScaleY, double ScaleZ)
```

Лямбда AST · строки 324–335

```
320 Захват лямбды — [&VariableTransformsByChannel, PredicateBits]
325 Объявляет — const int32 ChannelIndex = InterrogationKey.Channel.AsIndex();
327 Если (PredicateBits[ChannelIndex] == true)
329   Записывает в VariableTransformsByChannel[ChannelIndex][InterrogationKey.InterrogationIndex] значение FTransform( FRotator(RotationY, RotationZ, RotationX), FVector(LocationX, LocationY, LocationZ), FVector(ScaleX, ScaleY, ScaleZ) )
```

<a id="sym-1477324"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50802

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 362 · function

```
UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50802(const FEntityAllocation* Allocation, const FInterrogationKey* Keys)
```

Лямбда AST · строки 362–396

```
361 Захват лямбды — [&VariableTransformsByChannel, &PredicateBits, &BaseValues, Components]
363 Объявляет — const int32 Num = Allocation->Num();
365 Объявляет — TOptionalComponentReader<double> DoubleComponents[9];
366 Цикл — for (int32 Index = 0; Index < 9; ++Index)
368   Записывает в DoubleComponents[Index] значение Allocation->TryReadComponents(Components->DoubleResult[Index])
371 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Num; ++ComponentIndex)
373   Объявляет — FInterrogationKey InterrogationKey = Keys[ComponentIndex];
374   Объявляет — const int32 ChannelIndex = InterrogationKey.Channel.AsIndex();
375   Если (PredicateBits[ChannelIndex] == true)
377     Объявляет — FTransform Transform = BaseValues[ChannelIndex];
379     Объявляет — FVector Location = Transform.GetTranslation();
380     Объявляет — FRotator Rotation = Transform.GetRotation().Rotator();
381     Объявляет — FVector Scale = Transform.GetScale3D();
383     Если (DoubleComponents[0])
383       Записывает в Location.X значение DoubleComponents[0][ComponentIndex]
384     Если (DoubleComponents[1])
384       Записывает в Location.Y значение DoubleComponents[1][ComponentIndex]
385     Если (DoubleComponents[2])
385       Записывает в Location.Z значение DoubleComponents[2][ComponentIndex]
386     Если (DoubleComponents[3])
386       Записывает в Rotation.Roll значение DoubleComponents[3][ComponentIndex]
387     Если (DoubleComponents[4])
387       Записывает в Rotation.Pitch значение DoubleComponents[4][ComponentIndex]
388     Если (DoubleComponents[5])
388       Записывает в Rotation.Yaw значение DoubleComponents[5][ComponentIndex]
389     Если (DoubleComponents[6])
389       Записывает в Scale.X значение DoubleComponents[6][ComponentIndex]
390     Если (DoubleComponents[7])
390       Записывает в Scale.Y значение DoubleComponents[7][ComponentIndex]
391     Если (DoubleComponents[8])
391       Записывает в Scale.Z значение DoubleComponents[8][ComponentIndex]
393     Записывает в VariableTransformsByChannel[ChannelIndex][InterrogationKey.InterrogationIndex] значение FTransform(Rotation, Location, Scale)
```

<a id="sym-1477325"></a>

## UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50902

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 416 · function

```
UE::MovieScene::FInterrogationChannels::QueryWorldSpaceTransforms::__anon62c041d50902(FInterrogationChannel A, FInterrogationChannel B)
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — [&NumRecursiveChildren]
416 Возвращает NumRecursiveChildren[A.AsIndex()] > NumRecursiveChildren[B.AsIndex()]
```

<a id="sym-1477326"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 485 · function

```
void UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms(UMovieSceneEntitySystemLinker * Linker,const TBitArray<> & ChannelsToQuery,GetOutputForChannelType && OnGetOutputForChannel) const
```

AST · строки 485–614

```
487 Объявляет — const int32 NumTransforms = Interrogations.Num();
489 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
490 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
492 Объявляет — TSparseArray<FIntermediate3DTransform> BaseValues;
493 Объявляет — TBitArray<> PredicateBits(false, GetNumChannels());
496 Цикл — for (TConstSetBitIterator<> ChannelBit(ChannelsToQuery); ChannelBit; ++ChannelBit)
498   Объявляет — FInterrogationChannel Channel = FInterrogationChannel::FromIndex(ChannelBit.GetIndex());
499   Если ((bool)ActiveChannelBits[Channel.AsIndex()] == false && SparseChannelInfo.FindObject(Channel) == nullptr)
501     Переходит к следующей итерации — continue;
504   Объявляет — FIntermediate3DTransform BaseValue;
506   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(SparseChannelInfo.FindObject(Channel)))
508     Записывает в BaseValue значение FIntermediate3DTransform(SceneComponent->GetRelativeLocation(), SceneComponent->GetRelativeRotation(), SceneComponent->GetRelativeScale3D())
511   Если (!BaseValues.IsValidIndex(ChannelBit.GetIndex()))
513     Вызывает BaseValues.Insert(ChannelBit.GetIndex(), BaseValue)
516   Если (ActiveChannelBits[ChannelBit.GetIndex()] == true)
518     Вызывает OnGetOutputForChannel(Channel).SetNum(NumTransforms)
519     Записывает в PredicateBits[ChannelBit.GetIndex()] значение true
521   Иначе
524     Объявляет — TArray<FIntermediate3DTransform>& Array = OnGetOutputForChannel(Channel);
525     Вызывает Array.SetNum(NumTransforms)
526     Перебор — for (FIntermediate3DTransform& Transform : Array)
528       Записывает в Transform значение BaseValue
535 Объявляет — auto PopulateComplete = [&OnGetOutputForChannel, &PredicateBits](FInterrogationKey InterrogationKey, double LocationX, double LocationY, double LocationZ, double RotationX, double RotationY, double RotationZ, double ScaleX, double ScaleY, double ScaleZ) { if (PredicateBits[InterrogationKey.Channel.AsIndex()] == true) { OnGetOutputForChannel(InterrogationKey.Channel)[InterrogationKey.InterrogationIndex] = FIntermediate3DTransform( LocationX, LocationY, LocationZ, RotationY, RotationZ, RotationX, ScaleX, ScaleY, ScaleZ ); } };
550 Вызывает FEntityTaskBuilder() .Read(Components->Interrogation.OutputKey) .ReadAllOf( Components->DoubleResult[0], Components->DoubleResult[1], Components->DoubleResult[2], Components->DoubleResult[3], Components->DoubleResult[4], Components->DoubleResult[5], Components->DoubleResult[6], Components->DoubleResult[7], Components->DoubleResult[8]) .FilterAll({ TracksComponents->ComponentTransform.PropertyTag }) .Iterate_PerEntity(&Linker->EntityManager, PopulateComplete)
562 Объявляет — FComponentMask CompleteMask;
563 Цикл — for (int32 Index = 0; Index < 9; ++Index)
565   Вызывает CompleteMask.Set(Components->DoubleResult[Index])
568 Объявляет — FEntityComponentFilter Filter;
569 Вызывает Filter.Any(CompleteMask)
570 Вызывает Filter.Deny(CompleteMask)
572 Если (Linker->EntityManager.Contains(Filter))
574   Объявляет — auto PopulatePartial = [&OnGetOutputForChannel, &PredicateBits, &BaseValues, Components](const FEntityAllocation* Allocation, const FInterrogationKey* Keys) { const int32 Num = Allocation->Num(); TOptionalComponentReader<double> DoubleComponents[9]; for (int32 Index = 0; Index < 9; ++Index) { DoubleComponents[Index] = Allocation->TryReadComponents(Components->DoubleResult[Index]); } for (int32 ComponentIndex = 0; ComponentIndex < Num; ++ComponentIndex) { FInterrogationKey InterrogationKey = Keys[ComponentIndex]; if (PredicateBits[InterrogationKey.Channel.AsIndex()] == true) { FIntermediate3DTransform Transform = BaseValues[ComponentIndex]; if (DoubleComponents[0]) { Transform.T_X = DoubleComponents[0][ComponentIndex]; } if (DoubleComponents[1]) { Transform.T_Y = DoubleComponents[1][ComponentIndex]; } if (DoubleComponents[2]) { Transform.T_Z = DoubleComponents[2][ComponentIndex]; } if (DoubleComponents[3]) { Transform.R_X = DoubleComponents[3][ComponentIndex]; } if (DoubleComponents[4]) { Transform.R_Y = DoubleComponents[4][ComponentIndex]; } if (DoubleComponents[5]) { Transform.R_Z = DoubleComponents[5][ComponentIndex]; } if (DoubleComponents[6]) { Transform.S_X = DoubleComponents[6][ComponentIndex]; } if (DoubleComponents[7]) { Transform.S_Y = DoubleComponents[7][ComponentIndex]; } if (DoubleComponents[8]) { Transform.S_Z = DoubleComponents[8][ComponentIndex]; } OnGetOutputForChannel(InterrogationKey.Channel)[InterrogationKey.InterrogationIndex] = Transform; } } };
606   Вызывает FEntityTaskBuilder() .Read(Components->Interrogation.OutputKey) .FilterAny(CompleteMask) .FilterOut(CompleteMask) .FilterAll({ TracksComponents->ComponentTransform.PropertyTag }) .Iterate_PerAllocation(&Linker->EntityManager, PopulatePartial)
```

<a id="sym-1477327"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50a02

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 539 · function

```
UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50a02(FInterrogationKey InterrogationKey, double LocationX, double LocationY, double LocationZ, double RotationX, double RotationY, double RotationZ, double ScaleX, double ScaleY, double ScaleZ)
```

Лямбда AST · строки 539–548

```
535 Захват лямбды — [&OnGetOutputForChannel, &PredicateBits]
540 Если (PredicateBits[InterrogationKey.Channel.AsIndex()] == true)
542   Записывает в OnGetOutputForChannel(InterrogationKey.Channel)[InterrogationKey.InterrogationIndex] значение FIntermediate3DTransform( LocationX, LocationY, LocationZ, RotationY, RotationZ, RotationX, ScaleX, ScaleY, ScaleZ )
```

<a id="sym-1477328"></a>

## UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50b02

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 575 · function

```
UE::MovieScene::FInterrogationChannels::QueryLocalSpaceTransforms::__anon62c041d50b02(const FEntityAllocation* Allocation, const FInterrogationKey* Keys)
```

Лямбда AST · строки 575–604

```
574 Захват лямбды — [&OnGetOutputForChannel, &PredicateBits, &BaseValues, Components]
576 Объявляет — const int32 Num = Allocation->Num();
578 Объявляет — TOptionalComponentReader<double> DoubleComponents[9];
579 Цикл — for (int32 Index = 0; Index < 9; ++Index)
581   Записывает в DoubleComponents[Index] значение Allocation->TryReadComponents(Components->DoubleResult[Index])
584 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Num; ++ComponentIndex)
586   Объявляет — FInterrogationKey InterrogationKey = Keys[ComponentIndex];
587   Если (PredicateBits[InterrogationKey.Channel.AsIndex()] == true)
589     Объявляет — FIntermediate3DTransform Transform = BaseValues[ComponentIndex];
591     Если (DoubleComponents[0])
591       Записывает в Transform.T_X значение DoubleComponents[0][ComponentIndex]
592     Если (DoubleComponents[1])
592       Записывает в Transform.T_Y значение DoubleComponents[1][ComponentIndex]
593     Если (DoubleComponents[2])
593       Записывает в Transform.T_Z значение DoubleComponents[2][ComponentIndex]
594     Если (DoubleComponents[3])
594       Записывает в Transform.R_X значение DoubleComponents[3][ComponentIndex]
595     Если (DoubleComponents[4])
595       Записывает в Transform.R_Y значение DoubleComponents[4][ComponentIndex]
596     Если (DoubleComponents[5])
596       Записывает в Transform.R_Z значение DoubleComponents[5][ComponentIndex]
597     Если (DoubleComponents[6])
597       Записывает в Transform.S_X значение DoubleComponents[6][ComponentIndex]
598     Если (DoubleComponents[7])
598       Записывает в Transform.S_Y значение DoubleComponents[7][ComponentIndex]
599     Если (DoubleComponents[8])
599       Записывает в Transform.S_Z значение DoubleComponents[8][ComponentIndex]
601     Записывает в OnGetOutputForChannel(InterrogationKey.Channel)[InterrogationKey.InterrogationIndex] значение Transform
```

<a id="sym-1477329"></a>

## UE::MovieScene::FInterrogationChannels::QueryTransformOrigins

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 616 · function

```
void UE::MovieScene::FInterrogationChannels::QueryTransformOrigins(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneSequenceHierarchy * Hierarchy,TArray<FTransform> & OutTransformOrigins,TArray<FMovieSceneSequenceID> & FocusedSubsequenceHierarchy,const UObject * InstanceData) const
```

AST · строки 616–735

```
618 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
620 Объявляет — TArray<TPair<FMovieSceneSequenceID, FMovieSceneSequenceID>> ChildToParentMapping;
624 Объявляет — TArray<TOptional<FTransform>> TransformOrigins;
626 Вызывает TransformOrigins.Init(TOptional<FTransform>(), Interrogations.Num() * FocusedSubsequenceHierarchy.Num())
628 Объявляет — const IMovieSceneTransformOrigin* RawInterface = Cast<const IMovieSceneTransformOrigin>(InstanceData);
631 Объявляет — const bool bHasInterface = RawInterface || (InstanceData && InstanceData->GetClass()->ImplementsInterface(UMovieSceneTransformOrigin::StaticClass()));
632 Если (bHasInterface)
635   Объявляет — const FTransform TransformOrigin = RawInterface ? RawInterface->GetTransformOrigin() : IMovieSceneTransformOrigin::Execute_BP_GetTransformOrigin(InstanceData);
637   Цикл — for (int32 OriginIndex = 0; OriginIndex < Interrogations.Num(); OriginIndex++)
639     Записывает в TransformOrigins[OriginIndex] значение TransformOrigin
644 Объявляет — auto GatherTransformOrigins = [Components, Hierarchy, &ChildToParentMapping, &TransformOrigins, &FocusedSubsequenceHierarchy, &InstanceData, this] (const FEntityAllocation* Allocation, const FMovieSceneSequenceID* SequenceIDs, const FInterrogationKey* InputKeys) { const int32 NumAllocations = Allocation->Num(); const int32 StrideSize = Interrogations.Num(); TOptionalComponentReader<double> DoubleComponents[6]; for (int32 Index = 0; Index < 6; ++Index) { DoubleComponents[Index] = Allocation->TryReadComponents(Components->DoubleResult[Index]); } for (int32 ComponentIndex = 0; ComponentIndex < NumAllocations; ++ComponentIndex) { const FMovieSceneSequenceID CurrentSequence = SequenceIDs[ComponentIndex]; const FInterrogationKey InterrogationKey = InputKeys[ComponentIndex]; if (const FMovieSceneSequenceHierarchyNode* HierarchyNode = Hierarchy->FindNode(CurrentSequence)) { // If one of the sequences isn't in the focused hierarchy, ignore it. This would be a sibling subsequence on the same track, and blending is not supported. // @todo support blending, and full subsequence hierarchies if (FocusedSubsequenceHierarchy.IndexOfByKey(CurrentSequence) == INDEX_NONE || FocusedSubsequenceHierarchy.IndexOfByKey(HierarchyNode->ParentID) == INDEX_NONE) { continue; } ChildToParentMapping.AddUnique(TPair<FMovieSceneSequenceID, FMovieSceneSequenceID>(CurrentSequence, HierarchyNode->ParentID)); } FVector Translation = FVector::ZeroVector; FRotator Rotation = FRotator::ZeroRotator; if (DoubleComponents[0]) { Translation.X = DoubleComponents[0][ComponentIndex]; } if (DoubleComponents[1]) { Translation.Y = DoubleComponents[1][ComponentIndex]; } if (DoubleComponents[2]) { Translation.Z = DoubleComponents[2][ComponentIndex]; } if (DoubleComponents[3]) { Rotation.Roll = DoubleComponents[3][ComponentIndex]; } if (DoubleComponents[4]) { Rotation.Pitch = DoubleComponents[4][ComponentIndex]; } if (DoubleComponents[5]) { Rotation.Yaw = DoubleComponents[5][ComponentIndex]; } const int32 SequenceIndex = FocusedSubsequenceHierarchy.IndexOfByKey(CurrentSequence); if (SequenceIndex == INDEX_NONE) { continue; } const int32 TransformIndex = InterrogationKey.InterrogationIndex + (SequenceIndex * StrideSize); const FTransform TransformOrigin = FTransform(Rotation, Translation); TransformOrigins[TransformIndex] = TransformOrigin; } };
695 Вызывает FEntityTaskBuilder() .Read(Components->SequenceID) .Read(Components->Interrogation.InputKey) .FilterAll({Components->Tags.SubInstance}) .FilterAll({Components->Tags.ImportedEntity}) .Iterate_PerAllocation(&Linker->EntityManager, GatherTransformOrigins)
703 Вызывает Algo::Sort(ChildToParentMapping, [](TPair<FMovieSceneSequenceID, FMovieSceneSequenceID> A, TPair<FMovieSceneSequenceID, FMovieSceneSequenceID> B){return A.Key == B.Value;})
706 Перебор — for (const TPair<FMovieSceneSequenceID, FMovieSceneSequenceID>& ChildParentPair : ChildToParentMapping)
708   Объявляет — const int32 ParentIndexStart = FocusedSubsequenceHierarchy.IndexOfByKey(ChildParentPair.Value) * Interrogations.Num();
709   Объявляет — const int32 ChildIndexStart = FocusedSubsequenceHierarchy.IndexOfByKey(ChildParentPair.Key) * Interrogations.Num();
711   Цикл — for (int32 InterrogationIndex = 0; InterrogationIndex < Interrogations.Num(); ++InterrogationIndex)
713     Объявляет — const int32 ParentIndex = ParentIndexStart + InterrogationIndex;
714     Объявляет — const int32 ChildIndex = ChildIndexStart + InterrogationIndex;
717     Если (TransformOrigins[ParentIndex].IsSet())
719       Объявляет — const FTransform ParentTransform = TransformOrigins[ParentIndex].GetValue();
721       Объявляет — const bool bIsChildSet = TransformOrigins[ChildIndex].IsSet();
723       Записывает в TransformOrigins[ChildIndex] значение bIsChildSet ? TransformOrigins[ChildIndex].GetValue() * ParentTransform : ParentTransform
728 Объявляет — const int32 FocusedSequenceIndex = (FocusedSubsequenceHierarchy.Num() - 1) * Interrogations.Num();
730 Цикл — for (int32 OutTransformIndex = 0; OutTransformIndex < Interrogations.Num(); ++OutTransformIndex)
732   Объявляет — FTransform CurrentTransform = TransformOrigins[FocusedSequenceIndex + OutTransformIndex].IsSet() ? TransformOrigins[FocusedSequenceIndex + OutTransformIndex].GetValue() : FTransform::Identity;
733   Вызывает OutTransformOrigins.Add(CurrentTransform)
```

<a id="sym-1477330"></a>

## UE::MovieScene::FInterrogationChannels::QueryTransformOrigins::__anon62c041d50c02

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 646 · function

```
UE::MovieScene::FInterrogationChannels::QueryTransformOrigins::__anon62c041d50c02(const FEntityAllocation* Allocation, const FMovieSceneSequenceID* SequenceIDs, const FInterrogationKey* InputKeys)
```

Лямбда AST · строки 646–693

```
644 Захват лямбды — [Components, Hierarchy, &ChildToParentMapping, &TransformOrigins, &FocusedSubsequenceHierarchy, &InstanceData, this]
647 Объявляет — const int32 NumAllocations = Allocation->Num();
648 Объявляет — const int32 StrideSize = Interrogations.Num();
650 Объявляет — TOptionalComponentReader<double> DoubleComponents[6];
651 Цикл — for (int32 Index = 0; Index < 6; ++Index)
653   Записывает в DoubleComponents[Index] значение Allocation->TryReadComponents(Components->DoubleResult[Index])
656 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumAllocations; ++ComponentIndex)
658   Объявляет — const FMovieSceneSequenceID CurrentSequence = SequenceIDs[ComponentIndex];
659   Объявляет — const FInterrogationKey InterrogationKey = InputKeys[ComponentIndex];
661   Если (const FMovieSceneSequenceHierarchyNode* HierarchyNode = Hierarchy->FindNode(CurrentSequence))
665     Если (FocusedSubsequenceHierarchy.IndexOfByKey(CurrentSequence) == INDEX_NONE || FocusedSubsequenceHierarchy.IndexOfByKey(HierarchyNode->ParentID) == INDEX_NONE)
667       Переходит к следующей итерации — continue;
669     Вызывает ChildToParentMapping.AddUnique(TPair<FMovieSceneSequenceID, FMovieSceneSequenceID>(CurrentSequence, HierarchyNode->ParentID))
672   Объявляет — FVector Translation = FVector::ZeroVector;
673   Объявляет — FRotator Rotation = FRotator::ZeroRotator;
675   Если (DoubleComponents[0])
675     Записывает в Translation.X значение DoubleComponents[0][ComponentIndex]
676   Если (DoubleComponents[1])
676     Записывает в Translation.Y значение DoubleComponents[1][ComponentIndex]
677   Если (DoubleComponents[2])
677     Записывает в Translation.Z значение DoubleComponents[2][ComponentIndex]
678   Если (DoubleComponents[3])
678     Записывает в Rotation.Roll значение DoubleComponents[3][ComponentIndex]
679   Если (DoubleComponents[4])
679     Записывает в Rotation.Pitch значение DoubleComponents[4][ComponentIndex]
680   Если (DoubleComponents[5])
680     Записывает в Rotation.Yaw значение DoubleComponents[5][ComponentIndex]
682   Объявляет — const int32 SequenceIndex = FocusedSubsequenceHierarchy.IndexOfByKey(CurrentSequence);
683   Если (SequenceIndex == INDEX_NONE)
685     Переходит к следующей итерации — continue;
687   Объявляет — const int32 TransformIndex = InterrogationKey.InterrogationIndex + (SequenceIndex * StrideSize);
688   Объявляет — const FTransform TransformOrigin = FTransform(Rotation, Translation);
690   Записывает в TransformOrigins[TransformIndex] значение TransformOrigin
```

<a id="sym-1477331"></a>

## UE::MovieScene::FInterrogationChannels::QueryTransformOrigins::__anon62c041d50d02

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 703 · function

```
UE::MovieScene::FInterrogationChannels::QueryTransformOrigins::__anon62c041d50d02(TPair<FMovieSceneSequenceID, FMovieSceneSequenceID> A, TPair<FMovieSceneSequenceID, FMovieSceneSequenceID> B)
```

Лямбда AST · строки 703–703

```
703 Захват лямбды — []
703 Возвращает A.Key == B.Value
```

<a id="sym-1477332"></a>

## UE::MovieScene::FSystemInterrogator::GetInterrogationCategory

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 737 · function

```
EEntitySystemCategory UE::MovieScene::FSystemInterrogator::GetInterrogationCategory()
```

AST · строки 737–741

```
739 Объявляет — static EEntitySystemCategory Interrogation = UMovieSceneEntitySystem::RegisterCustomSystemCategory();
740 Возвращает Interrogation
```

<a id="sym-1477333"></a>

## UE::MovieScene::FSystemInterrogator::GetExcludedFromInterrogationCategory

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 743 · function

```
EEntitySystemCategory UE::MovieScene::FSystemInterrogator::GetExcludedFromInterrogationCategory()
```

AST · строки 743–747

```
745 Объявляет — static EEntitySystemCategory ExcludedFromInterrogation = UMovieSceneEntitySystem::RegisterCustomSystemCategory();
746 Возвращает ExcludedFromInterrogation
```

<a id="sym-1477334"></a>

## UE::MovieScene::FSystemInterrogator::FSystemInterrogator

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 749 · function

```
UE::MovieScene::FSystemInterrogator::FSystemInterrogator()
```

AST · строки 749–759

```
751 Записывает в InitialValueCache значение FInitialValueCache::GetGlobalInitialValues()
753 Записывает в Linker значение NewObject<UMovieSceneEntitySystemLinker>(GetTransientPackage())
754 Вызывает Linker->SetLinkerRole(EEntitySystemLinkerRole::Interrogation)
755 Вызывает Linker->GetSystemFilter().DisallowCategory(FSystemInterrogator::GetExcludedFromInterrogationCategory())
757 Вызывает Linker->AddExtension(IInterrogationExtension::GetExtensionID(), static_cast<IInterrogationExtension*>(this))
758 Вызывает Linker->AddExtension(InitialValueCache.Get())
```

<a id="sym-1477335"></a>

## UE::MovieScene::FSystemInterrogator::~FSystemInterrogator

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 761 · function

```
UE::MovieScene::FSystemInterrogator::~FSystemInterrogator()
```

AST · строки 761–763

```
762 Пустое тело функции.
```

<a id="sym-1477336"></a>

## UE::MovieScene::FSystemInterrogator::AddReferencedObjects

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 765 · function

```
void UE::MovieScene::FSystemInterrogator::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Linker. Сам вызов записан как отдельная инструкция.

AST · строки 765–768

```
767 Вызывает Collector.AddReferencedObject(Linker)
```

<a id="sym-1477337"></a>

## UE::MovieScene::FSystemInterrogator::GetReferencerName

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 770 · function

```
FString UE::MovieScene::FSystemInterrogator::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSystemInterrogator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–773

```
772 Возвращает TEXT("FSystemInterrogator")
```

<a id="sym-1477338"></a>

## UE::MovieScene::FSystemInterrogator::Reset

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 775 · function

```
void UE::MovieScene::FSystemInterrogator::Reset()
```

AST · строки 775–789

```
777 Если (EntityTracker)
779   Вызывает EntityTracker->Reset()
782 Вызывает EntitiesScratch.Empty()
783 Записывает в EntityComponentField значение FMovieSceneEntityComponentField()
785 Вызывает Channels.Reset()
786 Вызывает ExtraMetaData.Reset()
788 Вызывает Linker->Reset()
```

<a id="sym-1477339"></a>

## UE::MovieScene::FSystemInterrogator::ImportTrack

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 791 · function

```
void UE::MovieScene::FSystemInterrogator::ImportTrack(UMovieSceneTrack * Track,FInterrogationChannel InChannel,FMovieSceneSequenceID SequenceID)
```

AST · строки 791–794

```
793 Вызывает ImportTrack(Track, Track->FindObjectBindingGuid(), InChannel, SequenceID)
```

<a id="sym-1477340"></a>

## UE::MovieScene::FSystemInterrogator::ImportTrack

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 796 · function

```
void UE::MovieScene::FSystemInterrogator::ImportTrack(UMovieSceneTrack * Track,const FGuid & ObjectBindingID,FInterrogationChannel InChannel,FMovieSceneSequenceID SequenceID)
```

AST · строки 796–856

```
798 Если (Track->IsEvalDisabled())
800   Завершает вызов без значения
803 Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, &Linker->EntityManager);
805 Объявляет — const FMovieSceneTrackEvaluationField& EvaluationField = Track->GetEvaluationField();
807 Объявляет — FMovieSceneEntityComponentFieldBuilder FieldBuilder(&EntityComponentField);
808 Записывает в FieldBuilder.GetSharedMetaData().ObjectBindingID значение ObjectBindingID
812 Объявляет — const int32 SharedMetaDataIndex = FieldBuilder.GetSharedMetaDataIndex();
813 Объявляет — UMovieSceneSequence* OwningSequence = Track->GetTypedOuter<UMovieSceneSequence>();
814 Если (!ExtraMetaData.IsValidIndex(SharedMetaDataIndex))
816   Вызывает ExtraMetaData.Insert(SharedMetaDataIndex, FExtraMetaData{ FInterrogationInstance { OwningSequence }, InChannel, SequenceID })
818 Иначе
820   Объявляет — const FExtraMetaData& InterrogationMetaData = ExtraMetaData[SharedMetaDataIndex];
821   Вызывает ensure(InterrogationMetaData.InterrogationInstance.Sequence == OwningSequence && InterrogationMetaData.InterrogationChannel == InChannel)
824 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : EvaluationField.Entries)
826   Объявляет — IMovieSceneEntityProvider* EntityProvider = Cast<IMovieSceneEntityProvider>(Entry.Section);
828   Если (!EntityProvider || Entry.Range.IsEmpty())
830     Переходит к следующей итерации — continue;
833   Если (Track->IsRowEvalDisabled(Entry.Section->GetRowIndex()))
835     Переходит к следующей итерации — continue;
838   Объявляет — FMovieSceneEvaluationFieldEntityMetaData MetaData;
840   Записывает в MetaData.ForcedTime значение Entry.ForcedTime
841   Записывает в MetaData.Flags значение Entry.Flags
842   Записывает в MetaData.bEvaluateInSequencePreRoll значение Track->EvalOptions.bEvaluateInPreroll
843   Записывает в MetaData.bEvaluateInSequencePostRoll значение Track->EvalOptions.bEvaluateInPostroll
845   Записывает в MetaData.Condition значение MovieSceneHelpers::GetSequenceCondition(Track, Entry.Section)
847   Если (!EntityProvider->PopulateEvaluationField(Entry.Range, MetaData, &FieldBuilder))
849     Объявляет — const int32 EntityIndex = FieldBuilder.FindOrAddEntity(Entry.Section, 0);
850     Объявляет — const int32 MetaDataIndex = FieldBuilder.AddMetaData(MetaData);
851     Вызывает FieldBuilder.AddPersistentEntity(Entry.Range, EntityIndex, MetaDataIndex)
855 Вызывает Channels.ActivateChannel(InChannel)
```

<a id="sym-1477341"></a>

## UE::MovieScene::FSystemInterrogator::AddInterrogation

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 858 · function

```
int32 UE::MovieScene::FSystemInterrogator::AddInterrogation(const FInterrogationParams & Params)
```

AST · строки 858–880

```
860 Объявляет — const int32 NewInterrogationIndex = Channels.AddInterrogation(Params);
861 Если (NewInterrogationIndex == INDEX_NONE)
863   Возвращает INDEX_NONE
866 Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, &Linker->EntityManager);
868 Объявляет — TRange<FFrameNumber> UnusedEntityRange;
871 Вызывает EntitiesScratch.Reset()
872 Вызывает EntityComponentField.QueryPersistentEntities(Params.Time.FrameNumber, UnusedEntityRange, EntitiesScratch)
874 Перебор — for (const FMovieSceneEvaluationFieldEntityQuery& Query : EntitiesScratch)
876   Вызывает InterrogateEntity(NewInterrogationIndex, Query)
879 Возвращает NewInterrogationIndex
```

<a id="sym-1477342"></a>

## UE::MovieScene::FSystemInterrogator::InterrogateEntity

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 882 · function

```
void UE::MovieScene::FSystemInterrogator::InterrogateEntity(int32 InterrogationIndex,const FMovieSceneEvaluationFieldEntityQuery & Query)
```

AST · строки 882–924

```
884 Объявляет — UObject* EntityOwner = Query.Entity.Key.EntityOwner.Get();
885 Объявляет — IMovieSceneEntityProvider* Provider = Cast<IMovieSceneEntityProvider>(EntityOwner);
886 Если (!Provider)
888   Завершает вызов без значения
891 Объявляет — FEntityImportParams Params;
892 Записывает в Params.EntityID значение Query.Entity.Key.EntityID
893 Записывает в Params.EntityMetaData значение EntityComponentField.FindMetaData(Query)
894 Записывает в Params.SharedMetaData значение EntityComponentField.FindSharedMetaData(Query)
896 Записывает в Params.InterrogationKey.Channel значение FInterrogationChannel::Default()
897 Записывает в Params.InterrogationKey.InterrogationIndex значение InterrogationIndex
899 Объявляет — const int32 SharedMetaDataIndex = Query.Entity.SharedMetaDataIndex;
900 Если (SharedMetaDataIndex != INDEX_NONE && ensure(ExtraMetaData.IsValidIndex(SharedMetaDataIndex)))
902   Объявляет — const FExtraMetaData& InterrogationMetaData = ExtraMetaData[SharedMetaDataIndex];
903   Записывает в Params.InterrogationKey.Channel значение InterrogationMetaData.InterrogationChannel
904   Записывает в Params.InterrogationInstance значение InterrogationMetaData.InterrogationInstance
905   Записывает в Params.Sequence.SequenceID значение InterrogationMetaData.InterrogationSequenceID
908 Объявляет — FImportedEntity ImportedEntity;
909 Вызывает Provider->InterrogateEntity(Linker, Params, &ImportedEntity)
911 Если (!ImportedEntity.IsEmpty())
913   Если (UMovieSceneSection* Section = Cast<UMovieSceneSection>(EntityOwner))
915     Вызывает Section->BuildDefaultComponents(Linker, Params, &ImportedEntity)
918   Объявляет — const FMovieSceneEntityID NewEntityID = ImportedEntity.Manufacture(Params, &Linker->EntityManager);
919   Если (EntityTracker)
921     Вызывает EntityTracker->TrackEntity(Params.InterrogationKey, Query.Entity.Key, NewEntityID)
```

<a id="sym-1477343"></a>

## UE::MovieScene::FSystemInterrogator::Update

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 926 · function

```
void UE::MovieScene::FSystemInterrogator::Update()
```

AST · строки 926–970

```
928 Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, &Linker->EntityManager);
930 Вызывает Linker->EntityManager.AddMutualComponents()
931 Вызывает Linker->LinkRelevantSystems()
933 Объявляет — TArrayView<const FInterrogationParams> Interrogations = Channels.GetInterrogations();
936 Вызывает FEntityTaskBuilder() .Read(FBuiltInComponentTypes::Get()->Interrogation.InputKey) .Write(FBuiltInComponentTypes::Get()->EvalTime) .FilterNone({ FBuiltInComponentTypes::Get()->Tags.FixedTime }) .Iterate_PerEntity( &Linker->EntityManager, [&Interrogations](const FInterrogationKey& InterrogationKey, FFrameTime& OutEvalTime) { const FInterrogationParams& InterrogationParams(Interrogations[InterrogationKey.InterrogationIndex]); OutEvalTime = InterrogationParams.Time; })
949 Вызывает FEntityTaskBuilder() .Read(FBuiltInComponentTypes::Get()->Interrogation.InputKey) .Read(FBuiltInComponentTypes::Get()->Interrogation.Instance) .Write(FBuiltInComponentTypes::Get()->EvalSeconds) .FilterNone({ FBuiltInComponentTypes::Get()->Tags.FixedTime }) .Iterate_PerEntity( &Linker->EntityManager, [&Interrogations](const FInterrogationKey& InterrogationKey, const FInterrogationInstance& InterrogationInstance, double& OutEvalSeconds) { const FInterrogationParams& InterrogationParams(Interrogations[InterrogationKey.InterrogationIndex]); if (ensure(InterrogationInstance.Sequence && InterrogationInstance.Sequence->GetMovieScene())) { const FFrameRate& TickResolution = InterrogationInstance.Sequence->GetMovieScene()->GetTickResolution(); OutEvalSeconds = TickResolution.AsSeconds(InterrogationParams.Time); } })
966 Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
967 Вызывает Runner->Flush()
969 Вызывает Linker->EntityManager.IncrementSystemSerial()
```

<a id="sym-1477344"></a>

## UE::MovieScene::FSystemInterrogator::Update::__anon62c041d50e02

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 943 · function

```
UE::MovieScene::FSystemInterrogator::Update::__anon62c041d50e02(const FInterrogationKey& InterrogationKey, FFrameTime& OutEvalTime)
```

Лямбда AST · строки 943–946

```
942 Захват лямбды — [&Interrogations]
944 Объявляет — const FInterrogationParams& InterrogationParams(Interrogations[InterrogationKey.InterrogationIndex]);
945 Записывает в OutEvalTime значение InterrogationParams.Time
```

<a id="sym-1477345"></a>

## UE::MovieScene::FSystemInterrogator::Update::__anon62c041d50f02

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 957 · function

```
UE::MovieScene::FSystemInterrogator::Update::__anon62c041d50f02(const FInterrogationKey& InterrogationKey, const FInterrogationInstance& InterrogationInstance, double& OutEvalSeconds)
```

Лямбда AST · строки 957–964

```
956 Захват лямбды — [&Interrogations]
958 Объявляет — const FInterrogationParams& InterrogationParams(Interrogations[InterrogationKey.InterrogationIndex]);
959 Если (ensure(InterrogationInstance.Sequence && InterrogationInstance.Sequence->GetMovieScene()))
961   Объявляет — const FFrameRate& TickResolution = InterrogationInstance.Sequence->GetMovieScene()->GetTickResolution();
962   Записывает в OutEvalSeconds значение TickResolution.AsSeconds(InterrogationParams.Time)
```

<a id="sym-1477346"></a>

## UE::MovieScene::FSystemInterrogator::TrackImportedEntities

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 972 · function

```
void UE::MovieScene::FSystemInterrogator::TrackImportedEntities(bool bInTrackImportedEntities)
```

AST · строки 972–982

```
974 Если (bInTrackImportedEntities && !EntityTracker)
976   Записывает в EntityTracker значение MakeUnique<FSystemInterrogatorEntityTracker>()
978 Иначе
978   Если (!bInTrackImportedEntities)
980     Вызывает EntityTracker.Reset()
```

<a id="sym-1477347"></a>

## UE::MovieScene::FSystemInterrogator::FindEntityFromOwner

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 984 · function

```
FMovieSceneEntityID UE::MovieScene::FSystemInterrogator::FindEntityFromOwner(FInterrogationKey InterrogationKey,UObject * Owner,uint32 EntityID) const
```

AST · строки 984–992

```
986 Если (!ensureMsgf(EntityTracker.IsValid(), TEXT("FindEntityFromOwner called on an interrogator that was not tracking entities")))
988   Возвращает FMovieSceneEntityID::Invalid()
991 Возвращает EntityTracker->FindTrackedEntity(InterrogationKey, FMovieSceneEvaluationFieldEntityKey { Owner, EntityID })
991 Операция — ;
```

<a id="sym-1477348"></a>

## UE::MovieScene::FSystemInterrogator::ImportLocalTransforms

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 994 · function

```
FInterrogationChannel UE::MovieScene::FSystemInterrogator::ImportLocalTransforms(USceneComponent * SceneComponent,IMovieScenePlayer * InPlayer,FMovieSceneSequenceID SequenceID)
```

AST · строки 994–1049

```
996 Вызывает check(SceneComponent)
998 Объявляет — FMovieSceneEvaluationState* State = InPlayer->GetEvaluationState();
999 Объявляет — UMovieSceneSequence* Sequence = State->FindSequence(SequenceID);
1000 Если (!Sequence)
1002   Возвращает FInterrogationChannel::Invalid()
1005 Объявляет — FInterrogationChannel ParentChannel;
1006 Если (USceneComponent* AttachParent = SceneComponent->GetAttachParent())
1008   Записывает в ParentChannel значение Channels.FindChannel(AttachParent)
1011 Объявляет — FInterrogationChannel Channel = Channels.FindChannel(SceneComponent);
1012 Если (!Channel.IsValid())
1014   Записывает в Channel значение Channels.AllocateChannel(SceneComponent, ParentChannel, FMovieScenePropertyBinding("Transform", TEXT("Transform")))
1017 Если (!Channel.IsValid())
1019   Возвращает FInterrogationChannel::Invalid()
1023 Объявляет — FGuid ObjectBindingID = State->FindCachedObjectId(*SceneComponent, SequenceID, *InPlayer);
1024 Если (ObjectBindingID.IsValid())
1026   Объявляет — const FMovieSceneBinding* Binding = Sequence->GetMovieScene()->FindBinding(ObjectBindingID);
1027   Если (ensure(Binding))
1029     Вызывает ImportTransformTracks(*Binding, Channel)
1034 Объявляет — AActor* Owner = SceneComponent->GetOwner();
1035 Если (SceneComponent == Owner->GetRootComponent())
1037   Объявляет — FGuid OwnerObjectBindingID = State->FindCachedObjectId(*Owner, SequenceID, *InPlayer);
1038   Если (OwnerObjectBindingID.IsValid())
1040     Объявляет — const FMovieSceneBinding* Binding = Sequence->GetMovieScene()->FindBinding(OwnerObjectBindingID);
1041     Если (ensure(Binding))
1043       Вызывает ImportTransformTracks(*Binding, Channel)
1048 Возвращает Channel
```

<a id="sym-1477349"></a>

## UE::MovieScene::FSystemInterrogator::ImportTransformHierarchy

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 1051 · function

```
FInterrogationChannel UE::MovieScene::FSystemInterrogator::ImportTransformHierarchy(USceneComponent * SceneComponent,IMovieScenePlayer * InPlayer,FMovieSceneSequenceID SequenceID)
```

AST · строки 1051–1061

```
1053 Вызывает check(SceneComponent)
1055 Если (USceneComponent* AttachParent = SceneComponent->GetAttachParent())
1057   Вызывает ImportTransformHierarchy(AttachParent, InPlayer, SequenceID)
1060 Возвращает ImportLocalTransforms(SceneComponent, InPlayer, SequenceID)
```

<a id="sym-1477350"></a>

## UE::MovieScene::FSystemInterrogator::ImportTransformTracks

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 1063 · function

```
void UE::MovieScene::FSystemInterrogator::ImportTransformTracks(const FMovieSceneBinding & Binding,FInterrogationChannel Channel)
```

AST · строки 1063–1072

```
1065 Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
1067   Если (Track->IsA<UMovieScene3DTransformTrack>())
1069     Вызывает ImportTrack(Track, Binding.GetObjectGuid(), Channel)
```

<a id="sym-1477351"></a>

## UE::MovieScene::FSystemInterrogator::FindPropertyOutputEntityIDs

Source/Runtime/MovieSceneTracks/Private/EntitySystem/Interrogation/MovieSceneInterrogationLinker.cpp, строка 1074 · function

```
void UE::MovieScene::FSystemInterrogator::FindPropertyOutputEntityIDs(const FPropertyDefinition & PropertyDefinition,FInterrogationChannel Channel,TArray<FMovieSceneEntityID> & OutEntityIDs) const
```

AST · строки 1074–1103

```
1076 Объявляет — UMovieSceneInterrogatedPropertyInstantiatorSystem* PropertyInstantiator = Linker->LinkSystem<UMovieSceneInterrogatedPropertyInstantiatorSystem>();
1077 Вызывает check(PropertyInstantiator)
1079 Объявляет — TArrayView<const FInterrogationParams> Interrogations = Channels.GetInterrogations();
1080 Вызывает OutEntityIDs.SetNum(Interrogations.Num())
1082 Цикл — for (int32 Index = 0; Index < Interrogations.Num(); ++Index)
1084   Объявляет — FInterrogationKey Key(Channel, Index);
1085   Объявляет — const UMovieSceneInterrogatedPropertyInstantiatorSystem::FPropertyInfo* PropertyInfo = PropertyInstantiator->FindPropertyInfo(Key);
1086   Если (ensure(PropertyInfo))
1088     Если (PropertyInfo->PropertyEntityID.IsValid())
1090       Записывает в OutEntityIDs[Index] значение PropertyInfo->PropertyEntityID
1092     Иначе
1094       Объявляет — TArray<FMovieSceneEntityID> InputEntityIDs;
1095       Вызывает PropertyInstantiator->FindEntityIDs(Key, InputEntityIDs)
1096       Если (ensure(InputEntityIDs.Num() == 1))
1098         Записывает в OutEntityIDs[Index] значение InputEntityIDs[0]
```

<a id="sym-1477352"></a>

## F3DPathExecutionToken::F3DPathExecutionToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.cpp, строка 23 · function

```
F3DPathExecutionToken::F3DPathExecutionToken(FMovieSceneObjectBindingID InPathBindingID,float InTiming,MovieScene3DPathSection_Axis InFrontAxisEnum,MovieScene3DPathSection_Axis InUpAxisEnum,bool bInFollow,bool bInReverse,bool bInForceUpright)
```

AST · строки 23–31

```
24 Инициализирует — : PathBindingID(InPathBindingID) , Timing(InTiming) , FrontAxisEnum(InFrontAxisEnum) , UpAxisEnum(InUpAxisEnum) , bFollow(bInFollow) , bReverse(bInReverse) , bForceUpright(bInForceUpright)
31 Пустое тело функции.
```

<a id="sym-1477353"></a>

## F3DPathExecutionToken::Eval

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.cpp, строка 33 · function

```
void F3DPathExecutionToken::Eval(USceneComponent * SceneComponent,USplineComponent * SplineComponent,FVector & OutTranslation,FRotator & OutRotation)
```

AST · строки 33–124

```
35 Если (Timing < 0.f)
37   Записывает в Timing значение 0.f
39 Иначе
39   Если (Timing > 1.f)
41     Записывает в Timing значение 1.f
44 Если (bReverse)
46   Записывает в Timing значение 1.f - Timing
49 Объявляет — const bool UseConstantVelocity = true;
50 Записывает в OutTranslation значение SplineComponent->GetWorldLocationAtTime(Timing, UseConstantVelocity)
51 Записывает в OutRotation значение SplineComponent->GetWorldRotationAtTime(Timing, UseConstantVelocity)
53 Объявляет — FMatrix NewRotationMatrix = FRotationMatrix(OutRotation);
55 Объявляет — FVector UpAxis(0, 0, 0);
56 Если (UpAxisEnum == MovieScene3DPathSection_Axis::X)
58   Записывает в UpAxis значение FVector(1, 0, 0)
60 Иначе
60   Если (UpAxisEnum == MovieScene3DPathSection_Axis::NEG_X)
62     Записывает в UpAxis значение FVector(-1, 0, 0)
64   Иначе
64     Если (UpAxisEnum == MovieScene3DPathSection_Axis::Y)
66       Записывает в UpAxis значение FVector(0, 1, 0)
68     Иначе
68       Если (UpAxisEnum == MovieScene3DPathSection_Axis::NEG_Y)
70         Записывает в UpAxis значение FVector(0, -1, 0)
72       Иначе
72         Если (UpAxisEnum == MovieScene3DPathSection_Axis::Z)
74           Записывает в UpAxis значение FVector(0, 0, 1)
76         Иначе
76           Если (UpAxisEnum == MovieScene3DPathSection_Axis::NEG_Z)
78             Записывает в UpAxis значение FVector(0, 0, -1)
81 Объявляет — FVector FrontAxis(0, 0, 0);
82 Если (FrontAxisEnum == MovieScene3DPathSection_Axis::X)
84   Записывает в FrontAxis значение FVector(1, 0, 0)
86 Иначе
86   Если (FrontAxisEnum == MovieScene3DPathSection_Axis::NEG_X)
88     Записывает в FrontAxis значение FVector(-1, 0, 0)
90   Иначе
90     Если (FrontAxisEnum == MovieScene3DPathSection_Axis::Y)
92       Записывает в FrontAxis значение FVector(0, 1, 0)
94     Иначе
94       Если (FrontAxisEnum == MovieScene3DPathSection_Axis::NEG_Y)
96         Записывает в FrontAxis значение FVector(0, -1, 0)
98       Иначе
98         Если (FrontAxisEnum == MovieScene3DPathSection_Axis::Z)
100           Записывает в FrontAxis значение FVector(0, 0, 1)
102         Иначе
102           Если (FrontAxisEnum == MovieScene3DPathSection_Axis::NEG_Z)
104             Записывает в FrontAxis значение FVector(0, 0, -1)
108 Обновляет FrontAxis операцией *= с FVector(-1, -1, -1)
110 Объявляет — FMatrix AxisRotator = FRotationMatrix::MakeFromXZ(FrontAxis, UpAxis);
111 Записывает в NewRotationMatrix значение AxisRotator * NewRotationMatrix
112 Записывает в OutRotation значение NewRotationMatrix.Rotator()
114 Если (bForceUpright)
116   Записывает в OutRotation.Pitch значение 0.f
117   Записывает в OutRotation.Roll значение 0.f
120 Если (!bFollow)
122   Записывает в OutRotation значение SceneComponent->GetRelativeTransform().GetRotation().Rotator()
```

<a id="sym-1477354"></a>

## F3DPathExecutionToken::Execute

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.cpp, строка 127 · function

```
void F3DPathExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 127–171

```
129 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PathTrack_TokenExecute)
131 Объявляет — USplineComponent* SplineComponent = nullptr;
134 Перебор — for (TWeakObjectPtr<> PathTarget : PathBindingID.ResolveBoundObjects(Operand.SequenceID, Player))
136   Если (AActor* Actor = Cast<AActor>(PathTarget.Get()))
138     Записывает в SplineComponent значение Actor->FindComponentByClass<USplineComponent>()
139     Если (SplineComponent)
141       Выходит из ближайшего цикла или switch — break;
146 Если (SplineComponent == nullptr)
148   Завершает вызов без значения
151 Перебор — for (TWeakObjectPtr<> Object : Player.FindBoundObjects(Operand))
153   Объявляет — UObject* ObjectPtr = Object.Get();
154   Объявляет — USceneComponent* SceneComponent = ObjectPtr ? MovieSceneHelpers::SceneComponentFromRuntimeObject(ObjectPtr) : nullptr;
156   Если (SceneComponent)
158     Вызывает Player.SavePreAnimatedState(*SceneComponent, FMobilityTokenProducer::GetAnimTypeID(), FMobilityTokenProducer())
159     Вызывает Player.SavePreAnimatedState(*SceneComponent, F3DTransformTokenProducer::GetAnimTypeID(), F3DTransformTokenProducer())
161     Объявляет — FVector Location;
162     Объявляет — FRotator Rotation;
163     Вызывает Eval(SceneComponent, SplineComponent, Location, Rotation)
165     Вызывает SceneComponent->SetMobility(EComponentMobility::Movable)
167     Объявляет — UE::MovieScene::FIntermediate3DTransform Transform(Location, Rotation, FVector(1.0));
168     Вызывает UE::MovieScene::FIntermediate3DTransform::ApplyTranslationAndRotationTo(SceneComponent, Transform)
```

<a id="sym-1477355"></a>

## FMovieScene3DPathSectionTemplate::FMovieScene3DPathSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.cpp, строка 182 · function

```
FMovieScene3DPathSectionTemplate::FMovieScene3DPathSectionTemplate(const UMovieScene3DPathSection & Section)
```

AST · строки 182–191

```
183 Инициализирует — : PathBindingID(Section.GetConstraintBindingID()) , TimingCurve(Section.GetTimingChannel()) , FrontAxisEnum(Section.GetFrontAxisEnum()) , UpAxisEnum(Section.GetUpAxisEnum()) , bFollow(Section.GetFollow()) , bReverse(Section.GetReverse()) , bForceUpright(Section.GetForceUpright())
190 Пустое тело функции.
```

<a id="sym-1477356"></a>

## FMovieScene3DPathSectionTemplate::Evaluate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.cpp, строка 193 · function

```
void FMovieScene3DPathSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST с фрагментами · строки 193–202

```
195 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_PathTrack_Evaluate)
197 Объявляет — float Timing = 0.f;
198 Если (TimingCurve.Evaluate(Context.GetTime(), Timing))
200   Вызывает ExecutionTokens.Add(F3DPathExecutionToken(PathBindingID, Timing, FrontAxisEnum, UpAxisEnum, bFollow, bReverse, bForceUpright))
```

<a id="sym-1477357"></a>

## FMovieScene3DPathSectionTemplate::FMovieScene3DPathSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.h, строка 19 · function

```
FMovieScene3DPathSectionTemplate::FMovieScene3DPathSectionTemplate()
```

AST · строки 19–25

```
20 Инициализирует — : FrontAxisEnum(MovieScene3DPathSection_Axis::X) , UpAxisEnum(MovieScene3DPathSection_Axis::X) , bFollow(false) , bReverse(false) , bForceUpright(false)
25 Пустое тело функции.
```

<a id="sym-1477358"></a>

## FMovieScene3DPathSectionTemplate::FMovieScene3DPathSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.h, строка 26 · prototype

```
FMovieScene3DPathSectionTemplate::FMovieScene3DPathSectionTemplate(const UMovieScene3DPathSection & Section)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477355)

<a id="sym-1477359"></a>

## FMovieScene3DPathSectionTemplate::GetScriptStructImpl

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.h, строка 58 · function

```
UScriptStruct & FMovieScene3DPathSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 58–58

```
58 Возвращает *StaticStruct()
```

<a id="sym-1477360"></a>

## FMovieScene3DPathSectionTemplate::Evaluate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScene3DPathTemplate.h, строка 59 · prototype

```
void FMovieScene3DPathSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477356)

<a id="sym-1477361"></a>

## FMovieSceneBaseCacheSectionTemplateParameters::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneBaseCacheTemplate.cpp, строка 10 · function

```
float FMovieSceneBaseCacheSectionTemplateParameters::MapTimeToAnimation(const FMovieSceneBaseCacheParams & BaseParams,float ComponentDuration,FFrameTime InPosition,FFrameRate InTickResolution) const
```

AST · строки 10–40

```
12 Объявляет — const float SequenceLength = ComponentDuration;
13 Объявляет — const FFrameTime AnimationLength = SequenceLength * InTickResolution;
14 Объявляет — const int32 LengthInFrames = AnimationLength.FrameNumber.Value + (int)(AnimationLength.GetSubFrame() + 0.5f) + 1;
17 Объявляет — const bool bLooping = (SectionEndTime.Value - SectionStartTime.Value + BaseParams.StartFrameOffset + BaseParams.EndFrameOffset) > LengthInFrames;
19 Записывает в InPosition значение FMath::Clamp(InPosition, FFrameTime(SectionStartTime), FFrameTime(SectionEndTime - 1))
21 Объявляет — const float SectionPlayRate = BaseParams.PlayRate;
22 Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(SectionPlayRate) ? 1.0f : SectionPlayRate;
24 Объявляет — const float FirstLoopSeqLength = SequenceLength - InTickResolution.AsSeconds(BaseParams.FirstLoopStartFrameOffset + BaseParams.StartFrameOffset + BaseParams.EndFrameOffset);
25 Объявляет — const float SeqLength = SequenceLength - InTickResolution.AsSeconds(BaseParams.StartFrameOffset + BaseParams.EndFrameOffset);
27 Объявляет — float AnimPosition = FFrameTime::FromDecimal((InPosition - SectionStartTime).AsDecimal() * AnimPlayRate) / InTickResolution;
28 Обновляет AnimPosition операцией += с InTickResolution.AsSeconds(BaseParams.FirstLoopStartFrameOffset)
29 Если (SeqLength > 0.f && (bLooping || !FMath::IsNearlyEqual(AnimPosition, SeqLength, 1e-4f)))
31   Записывает в AnimPosition значение FMath::Fmod(AnimPosition, SeqLength)
33 Обновляет AnimPosition операцией += с InTickResolution.AsSeconds(BaseParams.StartFrameOffset)
34 Если (BaseParams.bReverse)
36   Записывает в AnimPosition значение SequenceLength - AnimPosition
39 Возвращает AnimPosition
```

<a id="sym-1477362"></a>

## FCameraShakePreviewer::FCameraShakePreviewer

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 12 · function

```
FCameraShakePreviewer::FCameraShakePreviewer(UWorld * InWorld)
```

AST · строки 12–21

```
13 Инициализирует — : World(InWorld) , LastDeltaTime(0.f) , LastLocationModifier(FVector::ZeroVector) , LastRotationModifier(FRotator::ZeroRotator) , LastFOVModifier(0.f)
20 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FCameraShakePreviewer::OnObjectsReplaced)
```

<a id="sym-1477363"></a>

## FCameraShakePreviewer::~FCameraShakePreviewer

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 23 · function

```
FCameraShakePreviewer::~FCameraShakePreviewer()
```

AST · строки 23–31

```
25 Если (!ensureMsgf(RegisteredViewportClients.Num() == 0, TEXT("Forgot to call UnRegisterViewModifiers!")))
27   Вызывает UnRegisterViewModifiers()
30 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1477364"></a>

## FCameraShakePreviewer::AddCameraShake

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 33 · function

```
UCameraShakeBase * FCameraShakePreviewer::AddCameraShake(const FCameraShakePreviewerAddParams & Params)
```

AST · строки 33–49

```
35 Объявляет — FCameraShakeBaseStartParams StartParams;
36 Записывает в StartParams.Scale значение Params.Scale
37 Записывает в StartParams.PlaySpace значение Params.PlaySpace
38 Записывает в StartParams.UserPlaySpaceRot значение Params.UserPlaySpaceRot
39 Записывает в StartParams.DurationOverride значение Params.DurationOverride
41 Объявляет — UCameraShakeBase* NewShake = NewObject<UCameraShakeBase>(World, Params.ShakeClass);
42 Вызывает NewShake->StartShake(StartParams)
44 Вызывает ActiveShakes.Add({ StartParams, NewShake, Params.SourceComponent, Params.GlobalStartTime })
46 Вызывает UE_LOGF(LogMovieScene, Verbose, "CameraShakePreviewer::AddCameraShake '%ls'", *GetNameSafe(NewShake))
48 Возвращает NewShake
```

<a id="sym-1477365"></a>

## FCameraShakePreviewer::RemoveCameraShake

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 51 · function

```
void FCameraShakePreviewer::RemoveCameraShake(UCameraShakeBase * ShakeInstance)
```

AST · строки 51–67

```
53 Объявляет — const bool bImmediately = true;
54 Цикл — for (int32 i = ActiveShakes.Num() - 1; i >= 0; --i)
56   Объявляет — FPreviewCameraShakeInfo& ActiveShake = ActiveShakes[i];
57   Если (ActiveShake.ShakeInstance == ShakeInstance)
59     Вызывает UE_LOGF(LogMovieScene, Verbose, "CameraShakePreviewer::RemoveCameraShake '%ls'", *GetNameSafe(ActiveShake.ShakeInstance))
61     Вызывает ActiveShake.ShakeInstance->StopShake(bImmediately)
62     Вызывает ActiveShake.ShakeInstance->TeardownShake()
63     Вызывает ActiveShakes.RemoveAt(i, 1)
64     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1477366"></a>

## FCameraShakePreviewer::RemoveAllCameraShakesFromSource

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 69 · function

```
void FCameraShakePreviewer::RemoveAllCameraShakesFromSource(const UCameraShakeSourceComponent * SourceComponent)
```

AST · строки 69–86

```
71 Объявляет — int32 NumRemoved = 0;
72 Объявляет — const bool bImmediately = true;
73 Цикл — for (int32 i = ActiveShakes.Num() - 1; i >= 0; --i)
75   Объявляет — FPreviewCameraShakeInfo& ActiveShake = ActiveShakes[i];
76   Если (ActiveShake.SourceComponent.Get() == SourceComponent && ActiveShake.ShakeInstance != nullptr)
78     Вызывает ActiveShake.ShakeInstance->StopShake(bImmediately)
79     Вызывает ActiveShake.ShakeInstance->TeardownShake()
80     Вызывает ActiveShakes.RemoveAt(i, 1)
81     Операция — ++NumRemoved
84 Вызывает UE_LOGF(LogMovieScene, Verbose, "CameraShakePreviewer::RemoveAllCameraShakesFromSource '%ls', %d removed", *GetNameSafe(SourceComponent), NumRemoved)
```

<a id="sym-1477367"></a>

## FCameraShakePreviewer::RemoveAllCameraShakes

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 88 · function

```
void FCameraShakePreviewer::RemoveAllCameraShakes()
```

AST · строки 88–101

```
90 Объявляет — const bool bImmediately = true;
91 Перебор — for (FPreviewCameraShakeInfo& ActiveShake : ActiveShakes)
93   Если (ActiveShake.ShakeInstance)
95     Вызывает ActiveShake.ShakeInstance->StopShake(bImmediately)
96     Вызывает ActiveShake.ShakeInstance->TeardownShake()
99 Вызывает UE_LOGF(LogMovieScene, Verbose, "CameraShakePreviewer::RemoveAllCameraShakes, %d removed", ActiveShakes.Num())
100 Вызывает ActiveShakes.Empty()
```

<a id="sym-1477368"></a>

## FCameraShakePreviewer::GetActiveCameraShakes

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 103 · function

```
void FCameraShakePreviewer::GetActiveCameraShakes(TArray<FActiveCameraShakeInfo> & ActiveCameraShakes) const
```

AST · строки 103–112

```
105 Перебор — for (const FPreviewCameraShakeInfo& ActiveShake : ActiveShakes)
107   Объявляет — FActiveCameraShakeInfo ShakeInfo;
108   Записывает в ShakeInfo.ShakeInstance значение ActiveShake.ShakeInstance
109   Записывает в ShakeInfo.ShakeSource значение ActiveShake.SourceComponent
110   Вызывает ActiveCameraShakes.Add(ShakeInfo)
```

<a id="sym-1477369"></a>

## FCameraShakePreviewer::Update

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 114 · function

```
void FCameraShakePreviewer::Update(float DeltaTime,bool bIsPlaying)
```

AST · строки 114–123

```
116 Записывает в LastDeltaTime значение DeltaTime
117 Вызывает LastScrubTime.Reset()
119 Если (!bIsPlaying)
121   Вызывает ResetModifiers()
```

<a id="sym-1477370"></a>

## FCameraShakePreviewer::Scrub

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 125 · function

```
void FCameraShakePreviewer::Scrub(float ScrubTime)
```

AST · строки 125–131

```
127 Вызывает LastDeltaTime.Reset()
128 Записывает в LastScrubTime значение ScrubTime
130 Вызывает ResetModifiers()
```

<a id="sym-1477371"></a>

## FCameraShakePreviewer::ResetModifiers

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 133 · function

```
void FCameraShakePreviewer::ResetModifiers()
```

AST · строки 133–141

```
135 Записывает в LastLocationModifier значение FVector::ZeroVector
136 Записывает в LastRotationModifier значение FRotator::ZeroRotator
137 Записывает в LastFOVModifier значение 0.f
139 Вызывает LastPostProcessSettings.Reset()
140 Вызывает LastPostProcessBlendWeights.Reset()
```

<a id="sym-1477372"></a>

## FCameraShakePreviewer::ModifyView

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 143 · function

```
void FCameraShakePreviewer::ModifyView(FEditorViewportViewModifierParams & Params)
```

Передаёт управление OnModifyView с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает OnModifyView(Params)
```

<a id="sym-1477373"></a>

## FCameraShakePreviewer::OnModifyView

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 148 · function

```
void FCameraShakePreviewer::OnModifyView(FEditorViewportViewModifierParams & Params)
```

AST · строки 148–229

```
150 Операция — FMinimalViewInfo& InOutPOV(Params.ViewInfo)
151 Объявляет — const FMinimalViewInfo OriginalPOV(Params.ViewInfo);
155 Если (LastDeltaTime.IsSet() || LastScrubTime.IsSet())
157   Вызывает LastPostProcessSettings.Reset()
158   Вызывает LastPostProcessBlendWeights.Reset()
160   Перебор — for (FPreviewCameraShakeInfo& ActiveShake : ActiveShakes)
162     Если (ActiveShake.ShakeInstance != nullptr)
164       Объявляет — float CurShakeAlpha = 1.f;
166       Если (ActiveShake.SourceComponent.IsValid())
168         Объявляет — const UCameraShakeSourceComponent* SourceComponent = ActiveShake.SourceComponent.Get();
169         Объявляет — const float AttenuationFactor = SourceComponent->GetAttenuationFactor(InOutPOV.Location);
170         Обновляет CurShakeAlpha операцией *= с AttenuationFactor
173       Если (LastDeltaTime.IsSet())
175         Вызывает ActiveShake.ShakeInstance->UpdateAndApplyCameraShake(LastDeltaTime.GetValue(), CurShakeAlpha, InOutPOV)
177       Иначе
177         Если (LastScrubTime.IsSet())
179           Объявляет — float RelativeScrubTime = LastScrubTime.GetValue() - ActiveShake.StartTime;
180           Вызывает ActiveShake.ShakeInstance->ScrubAndApplyCameraShake(RelativeScrubTime, CurShakeAlpha, InOutPOV)
183       Если (InOutPOV.PostProcessBlendWeight > 0.f)
185         Вызывает Params.AddPostProcessBlend(InOutPOV.PostProcessSettings, InOutPOV.PostProcessBlendWeight)
186         Вызывает LastPostProcessSettings.Add(InOutPOV.PostProcessSettings)
187         Вызывает LastPostProcessBlendWeights.Add(InOutPOV.PostProcessBlendWeight)
189       Записывает в InOutPOV.PostProcessSettings значение FPostProcessSettings()
190       Записывает в InOutPOV.PostProcessBlendWeight значение 0.f
194   Записывает в LastLocationModifier значение InOutPOV.Location - OriginalPOV.Location
195   Записывает в LastRotationModifier значение InOutPOV.Rotation - OriginalPOV.Rotation
196   Записывает в LastFOVModifier значение InOutPOV.FOV - OriginalPOV.FOV
198   Вызывает LastDeltaTime.Reset()
199   Вызывает LastScrubTime.Reset()
202   Цикл — for (int32 i = ActiveShakes.Num() - 1; i >= 0; i--)
204     Объявляет — const FPreviewCameraShakeInfo& ShakeInfo = ActiveShakes[i];
205     Если (ShakeInfo.ShakeInstance == nullptr || ShakeInfo.ShakeInstance->IsFinished() || ShakeInfo.SourceComponent.IsStale())
207       Если (ShakeInfo.ShakeInstance != nullptr)
209         Вызывает ShakeInfo.ShakeInstance->TeardownShake()
212       Вызывает UE_LOGF(LogMovieScene, Verbose, "CameraShakePreviewer::OnModifyView, '%ls' finished or stale", *GetNameSafe(ShakeInfo.ShakeInstance))
214       Вызывает ActiveShakes.RemoveAt(i, 1)
218 Иначе
220   Обновляет InOutPOV.Location операцией += с LastLocationModifier
221   Обновляет InOutPOV.Rotation операцией += с LastRotationModifier
222   Обновляет InOutPOV.FOV операцией += с LastFOVModifier
224   Цикл — for (int32 PPIndex = 0; PPIndex < LastPostProcessSettings.Num(); ++PPIndex)
226     Вызывает Params.AddPostProcessBlend(LastPostProcessSettings[PPIndex], LastPostProcessBlendWeights[PPIndex])
```

<a id="sym-1477374"></a>

## FCameraShakePreviewer::RegisterViewModifiers

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 231 · function

```
void FCameraShakePreviewer::RegisterViewModifiers(bool bIgnoreDuplicateRegistration)
```

AST · строки 231–234

```
233 Вызывает RegisterViewModifiers([](FLevelEditorViewportClient*) { return true; }, bIgnoreDuplicateRegistration)
```

<a id="sym-1477375"></a>

## FCameraShakePreviewer::RegisterViewModifiers::__anon5cb1231b0102

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 233 · function

```
FCameraShakePreviewer::RegisterViewModifiers::__anon5cb1231b0102(FLevelEditorViewportClient*)
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает true
```

<a id="sym-1477376"></a>

## FCameraShakePreviewer::RegisterViewModifiers

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 236 · function

```
void FCameraShakePreviewer::RegisterViewModifiers(FViewportFilter ViewportFilter,bool bIgnoreDuplicateRegistration)
```

AST · строки 236–256

```
238 Если (GEditor == nullptr)
240   Завершает вызов без значения
246 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
248   Если (LevelVC && LevelVC->GetViewMode() != VMI_Unknown && LevelVC->GetWorld() == World && ViewportFilter(LevelVC))
253     Вызывает RegisterViewModifier(LevelVC, bIgnoreDuplicateRegistration)
```

<a id="sym-1477377"></a>

## FCameraShakePreviewer::RegisterViewModifier

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 258 · function

```
void FCameraShakePreviewer::RegisterViewModifier(FLevelEditorViewportClient * ViewportClient,bool bIgnoreDuplicateRegistration)
```

AST · строки 258–275

```
260 Если (RegisteredViewportClients.Contains(ViewportClient))
263   Вызывает ensureMsgf(bIgnoreDuplicateRegistration, TEXT("Given viewport is already registered."))
264   Завершает вызов без значения
267 Вызывает UE_LOGF(LogMovieScene, Verbose, "CameraShakePreviewer::RegisterViewModifier")
268 Вызывает RegisteredViewportClients.Add(ViewportClient)
269 Вызывает ViewportClient->ViewModifiers.AddRaw(this, &FCameraShakePreviewer::OnModifyView)
270 Если (RegisteredViewportClients.Num() == 1)
273   Вызывает GEditor->OnLevelViewportClientListChanged().AddRaw(this, &FCameraShakePreviewer::OnLevelViewportClientListChanged)
```

<a id="sym-1477378"></a>

## FCameraShakePreviewer::UnRegisterViewModifiers

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 278 · function

```
void FCameraShakePreviewer::UnRegisterViewModifiers()
```

AST · строки 278–294

```
280 Если (GEditor == nullptr)
282   Завершает вызов без значения
285 Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
287 Перебор — for (FLevelEditorViewportClient* ViewportClient : RegisteredViewportClients)
289   Вызывает ViewportClient->ViewModifiers.RemoveAll(this)
291 Вызывает UE_LOGF(LogMovieScene, Verbose, "CameraShakePreviewer::UnRegisterViewModifiers, %d unregistered", RegisteredViewportClients.Num())
293 Вызывает RegisteredViewportClients.Reset()
```

<a id="sym-1477379"></a>

## FCameraShakePreviewer::UnRegisterViewModifier

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 296 · function

```
void FCameraShakePreviewer::UnRegisterViewModifier(FLevelEditorViewportClient * ViewportClient)
```

AST · строки 296–311

```
298 Объявляет — const int32 NumRemoved = RegisteredViewportClients.Remove(ViewportClient);
299 Если (ensureMsgf(NumRemoved > 0, TEXT("The given viewport client wasn't registered.")))
301   Вызывает UE_LOGF(LogMovieScene, Verbose, "CameraShakePreviewer::UnRegisterViewModifier")
304   Если (RegisteredViewportClients.IsEmpty())
306     Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
309   Вызывает ViewportClient->ViewModifiers.RemoveAll(this)
```

<a id="sym-1477380"></a>

## FCameraShakePreviewer::OnLevelViewportClientListChanged

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 313 · function

```
void FCameraShakePreviewer::OnLevelViewportClientListChanged()
```

AST · строки 313–338

```
315 Если (GEditor != nullptr)
319   Объявляет — TSet<FLevelEditorViewportClient*> PreviousViewportClients(RegisteredViewportClients);
320   Объявляет — TSet<FLevelEditorViewportClient*> NewViewportClients(GEditor->GetLevelViewportClients());
321   Записывает в RegisteredViewportClients значение PreviousViewportClients.Intersect(NewViewportClients).Array()
325   Если (RegisteredViewportClients.IsEmpty())
327     Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
332   Объявляет — TSet<FLevelEditorViewportClient*> RemovedViewportClients = PreviousViewportClients.Difference(NewViewportClients);
333   Перебор — for (FLevelEditorViewportClient* RemovedViewportClient : RemovedViewportClients)
335     Вызывает RemovedViewportClient->ViewModifiers.RemoveAll(this)
```

<a id="sym-1477381"></a>

## FCameraShakePreviewer::AddReferencedObjects

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 340 · function

```
void FCameraShakePreviewer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 340–349

```
342 Перебор — for (FPreviewCameraShakeInfo& ActiveShake : ActiveShakes)
344   Если (ActiveShake.ShakeInstance)
346     Вызывает Collector.AddReferencedObject(ActiveShake.ShakeInstance)
```

<a id="sym-1477382"></a>

## FCameraShakePreviewer::OnObjectsReplaced

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneCameraShakePreviewer.cpp, строка 351 · function

```
void FCameraShakePreviewer::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 351–371

```
353 Объявляет — const bool bImmediately = true;
354 Цикл — for (int32 i = ActiveShakes.Num() - 1; i >= 0; i--)
356   Объявляет — FPreviewCameraShakeInfo& ActiveShake = ActiveShakes[i];
357   Если (UObject* const * NewShakeInstance = ReplacementMap.Find(ActiveShake.ShakeInstance))
361     Вызывает ActiveShake.ShakeInstance->StopShake(bImmediately)
362     Вызывает ActiveShake.ShakeInstance->TeardownShake()
364     Записывает в ActiveShake.ShakeInstance значение Cast<UCameraShakeBase>(*NewShakeInstance)
365     Если (ensure(ActiveShake.ShakeInstance))
367       Вызывает ActiveShake.ShakeInstance->StartShake(ActiveShake.StartParams)
```

<a id="sym-1477383"></a>

## FMovieSceneEventData::FMovieSceneEventData

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.cpp, строка 25 · function

```
FMovieSceneEventData::FMovieSceneEventData(const FEventPayload & InPayload,float InGlobalPosition)
```

AST · строки 25–25

```
25 Инициализирует — : Payload(InPayload), GlobalPosition(InGlobalPosition)
25 Пустое тело функции.
```

<a id="sym-1477384"></a>

## FEventTrackExecutionToken::FEventTrackExecutionToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.cpp, строка 35 · function

```
FEventTrackExecutionToken::FEventTrackExecutionToken(TArray<FMovieSceneEventData> InEvents)
```

AST · строки 35–35

```
35 Инициализирует — : Events(MoveTemp(InEvents))
35 Пустое тело функции.
```

<a id="sym-1477385"></a>

## FEventTrackExecutionToken::Execute

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.cpp, строка 38 · function

```
void FEventTrackExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 38–82

```
40 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_EventTrack_TokenExecute)
42 Объявляет — TArray<float> PerformanceCaptureEventPositions;
45 Объявляет — TArray<UObject*> EventContexts = Player.GetEventContexts();
47 Перебор — for (UObject* EventContextObject : EventContexts)
49   Если (!EventContextObject)
51     Переходит к следующей итерации — continue;
54   Перебор — for (FMovieSceneEventData& Event : Events)
56     Ветка препроцессора — #if !UE_BUILD_SHIPPING
57       Если (Event.Payload.EventName == NAME_PerformanceCapture)
59         Вызывает PerformanceCaptureEventPositions.Add(Event.GlobalPosition)
62     Вызывает TriggerEvent(Event, *EventContextObject, Player)
66 Ветка препроцессора — #if !UE_BUILD_SHIPPING
67   Если (PerformanceCaptureEventPositions.Num())
69     Объявляет — UObject* PlaybackContext = Player.GetPlaybackContext();
70     Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
71     Если (World)
73       Объявляет — FString LevelSequenceName = Player.GetEvaluationTemplate().GetSequence(MovieSceneSequenceID::Root)->GetName();
75       Перебор — for (float EventPosition : PerformanceCaptureEventPositions)
77         Вызывает GEngine->PerformanceCapture(World, World->GetName(), LevelSequenceName, EventPosition)
```

<a id="sym-1477386"></a>

## FEventTrackExecutionToken::TriggerEvent

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.cpp, строка 84 · function

```
void FEventTrackExecutionToken::TriggerEvent(FMovieSceneEventData & Event,UObject & EventContextObject,IMovieScenePlayer & Player)
```

AST · строки 84–139

```
86 Объявляет — UFunction* EventFunction = EventContextObject.FindFunction(Event.Payload.EventName);
88 Если (EventFunction == nullptr)
91   Завершает вызов без значения
93 Иначе
95   Объявляет — FStructOnScope ParameterStruct(nullptr);
96   Вызывает Event.Payload.Parameters.GetInstance(ParameterStruct)
98   Объявляет — uint8* Parameters = ParameterStruct.GetStructMemory();
100   Объявляет — const UStruct* Struct = ParameterStruct.GetStruct();
101   Если (EventFunction->ReturnValueOffset != MAX_uint16)
103     Вызывает UE_LOGF(LogMovieScene, Warning, "Sequencer Event Track: Cannot trigger events that return values (for event '%ls').", *Event.Payload.EventName.ToString())
104     Завершает вызов без значения
106   Иначе
108     Объявляет — TFieldIterator<FProperty> ParamIt(EventFunction);
109     Объявляет — TFieldIterator<FProperty> ParamInstanceIt(Struct);
110     Цикл — for (int32 NumParams = 0; ParamIt || ParamInstanceIt; ++NumParams, ++ParamIt, ++ParamInstanceIt)
112       Если (!ParamInstanceIt)
114         Вызывает UE_LOGF(LogMovieScene, Warning, "Sequencer Event Track: Parameter count mismatch for event '%ls'. Required parameter of type '%ls' at index '%d'.", *Event.Payload.EventName.ToString(), *ParamIt->GetName(), NumParams)
115         Завершает вызов без значения
117       Иначе
117         Если (!ParamIt)
120           Вызывает UE_LOGF(LogMovieScene, Warning, "Sequencer Event Track: Parameter count mismatch for event '%ls'. Parameter struct contains too many parameters ('%ls' is superfluous at index '%d'.", *Event.Payload.EventName.ToString(), *ParamInstanceIt->GetName(), NumParams)
121           Завершает вызов без значения
123         Иначе
123           Если (!ParamInstanceIt->SameType(*ParamIt) || ParamInstanceIt->GetOffset_ForUFunction() != ParamIt->GetOffset_ForUFunction() || ParamInstanceIt->GetSize() != ParamIt->GetSize())
125             Вызывает UE_LOGF(LogMovieScene, Warning, "Sequencer Event Track: Parameter type mismatch for event '%ls' ('%ls' != '%ls').", *Event.Payload.EventName.ToString(), *ParamInstanceIt->GetClass()->GetName(), *ParamIt->GetClass()->GetName() )
130             Завершает вызов без значения
137   Вызывает EventContextObject.ProcessEvent(EventFunction, Parameters)
```

<a id="sym-1477387"></a>

## FMovieSceneEventSectionTemplate::FMovieSceneEventSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.cpp, строка 145 · function

```
FMovieSceneEventSectionTemplate::FMovieSceneEventSectionTemplate(const UMovieSceneEventSection & Section,const UMovieSceneEventTrack & Track)
```

AST · строки 145–150

```
146 Инициализирует — : EventData(Section.GetEventData()) , bFireEventsWhenForwards(Track.bFireEventsWhenForwards) , bFireEventsWhenBackwards(Track.bFireEventsWhenBackwards)
149 Пустое тело функции.
```

<a id="sym-1477388"></a>

## FMovieSceneEventSectionTemplate::EvaluateSwept

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.cpp, строка 152 · function

```
void FMovieSceneEventSectionTemplate::EvaluateSwept(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const TRange<FFrameNumber> & SweptRange,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 152–213

```
157 Если (Context.GetStatus() == EMovieScenePlayerStatus::Stopped || Context.IsSilent())
159   Завершает вызов без значения
162 Объявляет — const bool bBackwards = Context.GetDirection() == EPlayDirection::Backwards;
164 Если ((!bBackwards && !bFireEventsWhenForwards) || (bBackwards && !bFireEventsWhenBackwards))
167   Завершает вызов без значения
170 Объявляет — TArray<FMovieSceneEventData> Events;
172 Объявляет — TArrayView<const FFrameNumber> KeyTimes = EventData.GetKeyTimes();
173 Объявляет — TArrayView<const FEventPayload> KeyValues = EventData.GetKeyValues();
175 Объявляет — const int32 First = bBackwards ? KeyTimes.Num() - 1 : 0;
176 Объявляет — const int32 Last = bBackwards ? 0 : KeyTimes.Num() - 1;
177 Объявляет — const int32 Inc = bBackwards ? -1 : 1;
182 Объявляет — TOptional<FFrameTime> RootTime = Context.GetRootToSequenceTransform().Inverse().TryTransformTime(Context.GetTime());
184 Объявляет — const float PositionInSeconds = RootTime.Get(0) / Context.GetFrameRate();
186 Если (bBackwards)
189   Цикл — for (int32 KeyIndex = KeyTimes.Num() - 1; KeyIndex >= 0; --KeyIndex)
191     Объявляет — FFrameNumber Time = KeyTimes[KeyIndex];
192     Если (SweptRange.Contains(Time))
194       Вызывает Events.Add(FMovieSceneEventData(KeyValues[KeyIndex], PositionInSeconds))
199 Иначе
199   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyTimes.Num(); ++KeyIndex)
201     Объявляет — FFrameNumber Time = KeyTimes[KeyIndex];
202     Если (SweptRange.Contains(Time))
204       Вызывает Events.Add(FMovieSceneEventData(KeyValues[KeyIndex], PositionInSeconds))
209 Если (Events.Num())
211   Вызывает ExecutionTokens.Add(FEventTrackExecutionToken(MoveTemp(Events)))
```

<a id="sym-1477389"></a>

## FMovieSceneEventSectionTemplate::FMovieSceneEventSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.h, строка 23 · function

```
FMovieSceneEventSectionTemplate::FMovieSceneEventSectionTemplate()
```

AST · строки 23–23

```
23 Инициализирует — : bFireEventsWhenForwards(false), bFireEventsWhenBackwards(false)
23 Пустое тело функции.
```

<a id="sym-1477390"></a>

## FMovieSceneEventSectionTemplate::FMovieSceneEventSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.h, строка 24 · prototype

```
FMovieSceneEventSectionTemplate::FMovieSceneEventSectionTemplate(const UMovieSceneEventSection & Section,const UMovieSceneEventTrack & Track)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477387)

<a id="sym-1477391"></a>

## FMovieSceneEventSectionTemplate::GetScriptStructImpl

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.h, строка 37 · function

```
UScriptStruct & FMovieSceneEventSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 37–37

```
37 Возвращает *StaticStruct()
```

<a id="sym-1477392"></a>

## FMovieSceneEventSectionTemplate::EvaluateSwept

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneEventTemplate.h, строка 38 · prototype

```
void FMovieSceneEventSectionTemplate::EvaluateSwept(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const TRange<FFrameNumber> & SweptRange,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477388)

<a id="sym-1477393"></a>

## FMovieSceneParameterSectionTemplate::FMovieSceneParameterSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParameterTemplate.cpp, строка 12 · function

```
FMovieSceneParameterSectionTemplate::FMovieSceneParameterSectionTemplate(const UMovieSceneParameterSection & Section)
```

AST · строки 12–20

```
13 Инициализирует — : Scalars(Section.GetScalarParameterNamesAndCurves()) , Bools(Section.GetBoolParameterNamesAndCurves()) , Vector2Ds(Section.GetVector2DParameterNamesAndCurves()) , Vectors(Section.GetVectorParameterNamesAndCurves()) , Colors(Section.GetColorParameterNamesAndCurves()) , Transforms(Section.GetTransformParameterNamesAndCurves())
19 Пустое тело функции.
```

<a id="sym-1477394"></a>

## FMovieSceneParameterSectionTemplate::EvaluateCurves

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParameterTemplate.cpp, строка 22 · function

```
void FMovieSceneParameterSectionTemplate::EvaluateCurves(const FMovieSceneContext & Context,FEvaluatedParameterSectionValues & Values) const
```

AST · строки 22–115

```
24 Объявляет — const FFrameTime Time = Context.GetTime();
26 Перебор — for ( const FScalarParameterNameAndCurve& Scalar : Scalars )
28   Объявляет — float Value = 0;
29   Если (Scalar.ParameterCurve.Evaluate(Time, Value))
31     Вызывает Values.ScalarValues.Emplace(Scalar.ParameterName, Value)
35 Перебор — for (const FBoolParameterNameAndCurve& Bool : Bools)
37   Объявляет — bool Value = false;
38   Если (Bool.ParameterCurve.Evaluate(Time, Value))
40     Вызывает Values.BoolValues.Emplace(Bool.ParameterName, Value)
44 Перебор — for (const FVector2DParameterNameAndCurves& Vector : Vector2Ds)
46   Объявляет — FVector2f Value(ForceInitToZero);
48   Объявляет — bool bAnyEvaluated = false;
49   Обновляет bAnyEvaluated операцией |= с Vector.XCurve.Evaluate(Time, Value.X)
50   Обновляет bAnyEvaluated операцией |= с Vector.YCurve.Evaluate(Time, Value.Y)
52   Если (bAnyEvaluated)
54     Вызывает Values.Vector2DValues.Emplace(Vector.ParameterName, FVector2D(Value))
59 Перебор — for ( const FVectorParameterNameAndCurves& Vector : Vectors )
61   Объявляет — FVector3f Value(ForceInitToZero);
63   Объявляет — bool bAnyEvaluated = false;
64   Обновляет bAnyEvaluated операцией |= с Vector.XCurve.Evaluate(Time, Value.X)
65   Обновляет bAnyEvaluated операцией |= с Vector.YCurve.Evaluate(Time, Value.Y)
66   Обновляет bAnyEvaluated операцией |= с Vector.ZCurve.Evaluate(Time, Value.Z)
68   Если (bAnyEvaluated)
70     Вызывает Values.VectorValues.Emplace(Vector.ParameterName, (FVector)Value)
74 Перебор — for ( const FColorParameterNameAndCurves& Color : Colors )
76   Объявляет — FLinearColor ColorValue = FLinearColor::White;
78   Объявляет — bool bAnyEvaluated = false;
79   Обновляет bAnyEvaluated операцией |= с Color.RedCurve.Evaluate( Time, ColorValue.R)
80   Обновляет bAnyEvaluated операцией |= с Color.GreenCurve.Evaluate(Time, ColorValue.G)
81   Обновляет bAnyEvaluated операцией |= с Color.BlueCurve.Evaluate( Time, ColorValue.B)
82   Обновляет bAnyEvaluated операцией |= с Color.AlphaCurve.Evaluate(Time, ColorValue.A)
84   Если (bAnyEvaluated)
86     Вызывает Values.ColorValues.Emplace(Color.ParameterName, ColorValue)
90 Перебор — for (const FTransformParameterNameAndCurves& Transform : Transforms)
92   Объявляет — FVector3f Translation, Scale(FVector3f::OneVector);
93   Объявляет — FRotator3f Rotator;
94   Объявляет — bool bAnyEvaluated = false;
95   Обновляет bAnyEvaluated операцией |= с Transform.Translation[0].Evaluate(Time,Translation[0])
96   Обновляет bAnyEvaluated операцией |= с Transform.Translation[1].Evaluate(Time, Translation[1])
97   Обновляет bAnyEvaluated операцией |= с Transform.Translation[2].Evaluate(Time, Translation[2])
99   Обновляет bAnyEvaluated операцией |= с Transform.Rotation[0].Evaluate(Time, Rotator.Roll)
100   Обновляет bAnyEvaluated операцией |= с Transform.Rotation[1].Evaluate(Time, Rotator.Pitch)
101   Обновляет bAnyEvaluated операцией |= с Transform.Rotation[2].Evaluate(Time, Rotator.Yaw)
105   Обновляет bAnyEvaluated операцией |= с Transform.Scale[0].Evaluate(Time, Scale[0])
106   Обновляет bAnyEvaluated операцией |= с Transform.Scale[1].Evaluate(Time, Scale[1])
107   Обновляет bAnyEvaluated операцией |= с Transform.Scale[2].Evaluate(Time, Scale[2])
109   Если (bAnyEvaluated)
111     Объявляет — FTransformParameterNameAndValue NameAndValue(Transform.ParameterName, (FVector)Translation, FRotator(Rotator), (FVector)Scale);
112     Вызывает Values.TransformValues.Emplace(NameAndValue)
```

<a id="sym-1477395"></a>

## FParticleParameterPreAnimatedToken::FParticleParameterPreAnimatedToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 22 · function

```
FParticleParameterPreAnimatedToken::FParticleParameterPreAnimatedToken()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1477396"></a>

## FParticleParameterPreAnimatedToken::FParticleParameterPreAnimatedToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 24 · prototype

```
FParticleParameterPreAnimatedToken::FParticleParameterPreAnimatedToken(FParticleParameterPreAnimatedToken &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1477397"></a>

## FParticleParameterPreAnimatedToken::operator =

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 25 · prototype

```
FParticleParameterPreAnimatedToken & FParticleParameterPreAnimatedToken::operator =(FParticleParameterPreAnimatedToken &&)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1477398"></a>

## FParticleParameterPreAnimatedToken::RestoreState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 27 · function

```
void FParticleParameterPreAnimatedToken::RestoreState(UObject & Object,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 27–45

```
29 Объявляет — UParticleSystemComponent* ParticleSystemComponent = CastChecked<UParticleSystemComponent>(&Object);
31 Перебор — for (TNameAndValue<float>& Value : ScalarValues)
33   Вызывает ParticleSystemComponent->SetFloatParameter(Value.Name, Value.Value)
36 Перебор — for (TNameAndValue<FVector>& Value : VectorValues)
38   Вызывает ParticleSystemComponent->SetVectorParameter(Value.Name, Value.Value)
41 Перебор — for (TNameAndValue<FLinearColor>& Value : ColorValues)
43   Вызывает ParticleSystemComponent->SetColorParameter(Value.Name, Value.Value)
```

<a id="sym-1477399"></a>

## FParticleParameterPreAnimatedTokenProducer::CacheExistingState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 56 · function

```
IMovieScenePreAnimatedTokenPtr FParticleParameterPreAnimatedTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 56–79

```
58 Объявляет — UParticleSystemComponent* ParticleSystemComponent = CastChecked<UParticleSystemComponent>(&Object);
60 Объявляет — FParticleParameterPreAnimatedToken Token;
62 Перебор — for (const FParticleSysParam& Param : ParticleSystemComponent->GetAsyncInstanceParameters())
64   Выбор ветви — switch (Param.ParamType)
66     Ветка PSPT_Scalar
67       Вызывает Token.ScalarValues.Add( TNameAndValue<float>{ Param.Name, Param.Scalar } )
68       Выходит из ближайшего цикла или switch — break;
69     Ветка PSPT_Vector
70       Вызывает Token.VectorValues.Add( TNameAndValue<FVector>{ Param.Name, Param.Vector } )
71       Выходит из ближайшего цикла или switch — break;
72     Ветка PSPT_Color
73       Вызывает Token.ColorValues.Add( TNameAndValue<FLinearColor>{ Param.Name, Param.Color } )
74       Выходит из ближайшего цикла или switch — break;
78 Возвращает MoveTemp(Token)
```

<a id="sym-1477400"></a>

## FParticleParameterExecutionToken::FParticleParameterExecutionToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 84 · prototype

```
FParticleParameterExecutionToken::FParticleParameterExecutionToken()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1477401"></a>

## FParticleParameterExecutionToken::FParticleParameterExecutionToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 86 · prototype

```
FParticleParameterExecutionToken::FParticleParameterExecutionToken(FParticleParameterExecutionToken &&)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1477402"></a>

## FParticleParameterExecutionToken::operator =

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 87 · prototype

```
FParticleParameterExecutionToken & FParticleParameterExecutionToken::operator =(FParticleParameterExecutionToken &&)
```

Явное объявление · строки 87–87

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1477403"></a>

## FParticleParameterExecutionToken::FParticleParameterExecutionToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 90 · prototype

```
FParticleParameterExecutionToken::FParticleParameterExecutionToken(const FParticleParameterExecutionToken &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1477404"></a>

## FParticleParameterExecutionToken::operator =

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 91 · prototype

```
FParticleParameterExecutionToken & FParticleParameterExecutionToken::operator =(const FParticleParameterExecutionToken &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1477405"></a>

## FParticleParameterExecutionToken::Execute

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 93 · function

```
void FParticleParameterExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 93–126

```
95 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_ParticleParameterTrack_TokenExecute)
97 Перебор — for (TWeakObjectPtr<>& WeakObject : Player.FindBoundObjects(Operand))
99   Объявляет — UParticleSystemComponent* ParticleSystemComponent = Cast<UParticleSystemComponent>(WeakObject.Get());
100   Если (!ParticleSystemComponent)
102     Объявляет — AEmitter* Emitter = Cast<AEmitter>(WeakObject.Get());
103     Записывает в ParticleSystemComponent значение Emitter ? Emitter->GetParticleSystemComponent() : nullptr
106   Если (!ParticleSystemComponent)
108     Переходит к следующей итерации — continue;
111   Вызывает Player.SavePreAnimatedState(*ParticleSystemComponent, TMovieSceneAnimTypeID<FParticleParameterExecutionToken>(), FParticleParameterPreAnimatedTokenProducer())
113   Перебор — for ( const FScalarParameterNameAndValue& ScalarNameAndValue : Values.ScalarValues )
115     Вызывает ParticleSystemComponent->SetFloatParameter( ScalarNameAndValue.ParameterName, ScalarNameAndValue.Value )
117   Перебор — for ( const FVectorParameterNameAndValue& VectorNameAndValue : Values.VectorValues )
119     Вызывает ParticleSystemComponent->SetVectorParameter( VectorNameAndValue.ParameterName, VectorNameAndValue.Value )
121   Перебор — for ( const FColorParameterNameAndValue& ColorNameAndValue : Values.ColorValues )
123     Вызывает ParticleSystemComponent->SetColorParameter( ColorNameAndValue.ParameterName, ColorNameAndValue.Value )
```

<a id="sym-1477406"></a>

## FMovieSceneParticleParameterSectionTemplate::FMovieSceneParticleParameterSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 131 · function

```
FMovieSceneParticleParameterSectionTemplate::FMovieSceneParticleParameterSectionTemplate(const UMovieSceneParameterSection & Section,const UMovieSceneParticleParameterTrack & Track)
```

AST · строки 131–134

```
132 Инициализирует — : FMovieSceneParameterSectionTemplate(Section)
133 Пустое тело функции.
```

<a id="sym-1477407"></a>

## FMovieSceneParticleParameterSectionTemplate::Evaluate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.cpp, строка 136 · function

```
void FMovieSceneParticleParameterSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 136–143

```
138 Объявляет — FParticleParameterExecutionToken ExecutionToken;
140 Вызывает EvaluateCurves(Context, ExecutionToken.Values)
142 Вызывает ExecutionTokens.Add(MoveTemp(ExecutionToken))
```

<a id="sym-1477408"></a>

## FMovieSceneParticleParameterSectionTemplate::FMovieSceneParticleParameterSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.h, строка 17 · function

```
FMovieSceneParticleParameterSectionTemplate::FMovieSceneParticleParameterSectionTemplate()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1477409"></a>

## FMovieSceneParticleParameterSectionTemplate::FMovieSceneParticleParameterSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.h, строка 18 · prototype

```
FMovieSceneParticleParameterSectionTemplate::FMovieSceneParticleParameterSectionTemplate(const UMovieSceneParameterSection & Section,const UMovieSceneParticleParameterTrack & Track)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477406)

<a id="sym-1477410"></a>

## FMovieSceneParticleParameterSectionTemplate::GetScriptStructImpl

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.h, строка 22 · function

```
UScriptStruct & FMovieSceneParticleParameterSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 22–22

```
22 Возвращает *StaticStruct()
```

<a id="sym-1477411"></a>

## FMovieSceneParticleParameterSectionTemplate::Evaluate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleParameterTemplate.h, строка 23 · prototype

```
void FMovieSceneParticleParameterSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477407)

<a id="sym-1477412"></a>

## GetFXSystemComponentFromObject

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 16 · function

```
UFXSystemComponent * GetFXSystemComponentFromObject(UObject * Object)
```

AST · строки 16–26

```
18 Если (AEmitter* Emitter = Cast<AEmitter>(Object))
20   Возвращает Emitter->GetParticleSystemComponent()
22 Иначе
24   Возвращает Cast<UFXSystemComponent>(Object)
```

<a id="sym-1477413"></a>

## FActivePreAnimatedToken::FActivePreAnimatedToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 31 · function

```
FActivePreAnimatedToken::FActivePreAnimatedToken(UObject & InObject)
```

AST · строки 31–47

```
33 Записывает в bCurrentlyActive значение false
35 Если (AEmitter* Emitter = Cast<AEmitter>(&InObject))
37   Записывает в bCurrentlyActive значение Emitter->bCurrentlyActive
39 Иначе
41   Объявляет — UFXSystemComponent* FXSystemComponent = GetFXSystemComponentFromObject(&InObject);
42   Если (FXSystemComponent != nullptr)
44     Записывает в bCurrentlyActive значение FXSystemComponent->IsActive()
```

<a id="sym-1477414"></a>

## FActivePreAnimatedToken::RestoreState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 49 · function

```
void FActivePreAnimatedToken::RestoreState(UObject & InObject,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 49–56

```
51 Объявляет — UFXSystemComponent* FXSystemComponent = GetFXSystemComponentFromObject(&InObject);
52 Если (FXSystemComponent)
54   Вызывает FXSystemComponent->SetActive(bCurrentlyActive, true)
```

<a id="sym-1477415"></a>

## FActiveTokenProducer::GetAnimTypeID

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 64 · function

```
FMovieSceneAnimTypeID FActiveTokenProducer::GetAnimTypeID()
```

AST · строки 64–67

```
66 Возвращает TMovieSceneAnimTypeID<FActiveTokenProducer>()
```

<a id="sym-1477416"></a>

## FActiveTokenProducer::CacheExistingState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 70 · function

```
IMovieScenePreAnimatedTokenPtr FActiveTokenProducer::CacheExistingState(UObject & Object) const
```

Возвращает результат FActivePreAnimatedToken с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FActivePreAnimatedToken(Object)
```

<a id="sym-1477417"></a>

## FParticleTrackExecutionToken::FParticleTrackExecutionToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 81 · function

```
FParticleTrackExecutionToken::FParticleTrackExecutionToken(EParticleKey InParticleKey)
```

AST · строки 81–83

```
82 Инициализирует — : ParticleKey(InParticleKey)
83 Пустое тело функции.
```

<a id="sym-1477418"></a>

## FParticleTrackExecutionToken::Execute

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 86 · function

```
void FParticleTrackExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 86–116

```
88 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_ParticleTrack_TokenExecute)
90 Перебор — for (TWeakObjectPtr<> Object : Player.FindBoundObjects(Operand))
92   Объявляет — UObject* ObjectPtr = Object.Get();
93   Объявляет — UFXSystemComponent* FXSystemComponent = GetFXSystemComponentFromObject(ObjectPtr);
95   Если (FXSystemComponent)
97     Вызывает Player.SavePreAnimatedState(*ObjectPtr, FActiveTokenProducer::GetAnimTypeID(), FActiveTokenProducer())
99     Если ( ParticleKey == EParticleKey::Activate)
101       Если ( !FXSystemComponent->IsActive() )
103         Вызывает FXSystemComponent->SetActive(true, true)
106     Иначе
106       Если ( ParticleKey == EParticleKey::Deactivate )
108         Вызывает FXSystemComponent->SetActive(false, true)
110       Иначе
110         Если ( ParticleKey == EParticleKey::Trigger )
112           Вызывает FXSystemComponent->ActivateSystem(true)
```

<a id="sym-1477419"></a>

## FMovieSceneParticleSectionTemplate::FMovieSceneParticleSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 122 · function

```
FMovieSceneParticleSectionTemplate::FMovieSceneParticleSectionTemplate(const UMovieSceneParticleSection & Section)
```

AST · строки 122–125

```
123 Инициализирует — : ParticleKeys(Section.ParticleKeys)
124 Пустое тело функции.
```

<a id="sym-1477420"></a>

## FMovieSceneParticleSectionTemplate::Evaluate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.cpp, строка 127 · function

```
void FMovieSceneParticleSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 127–176

```
129 Объявляет — const bool bPlaying = Context.GetDirection() == EPlayDirection::Forwards && Context.GetRange().Size<FFrameTime>() >= FFrameTime(0);
131 Если (!bPlaying)
133   Вызывает ExecutionTokens.Add(FParticleTrackExecutionToken(EParticleKey::Deactivate))
135 Иначе
137   Объявляет — TRange<FFrameNumber> PlaybackRange = Context.GetFrameNumberRange();
139   Объявляет — TMovieSceneChannelData<const uint8> ChannelData = ParticleKeys.GetData();
142   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
143   Объявляет — TArrayView<const uint8> Values = ChannelData.GetValues();
145   Объявляет — FFrameNumber ExclusiveEndFrame = UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange.GetUpperBound());
147   Объявляет — int32 LastKeyIndex = Algo::UpperBound(Times, ExclusiveEndFrame)-1;
150   Если (LastKeyIndex >= 0 && Times[LastKeyIndex] >= ExclusiveEndFrame)
152     Операция — --LastKeyIndex
155   Если (LastKeyIndex >= 0)
157     Объявляет — EParticleKey ParticleKey((EParticleKey)Values[LastKeyIndex]);
160     Если (ParticleKey == EParticleKey::Trigger)
162       Если (PlaybackRange.Contains(Times[LastKeyIndex]))
164         Объявляет — FParticleTrackExecutionToken NewToken(ParticleKey);
165         Вызывает ExecutionTokens.Add(MoveTemp(NewToken))
169     Иначе
171       Объявляет — FParticleTrackExecutionToken NewToken(ParticleKey);
172       Вызывает ExecutionTokens.Add(MoveTemp(NewToken))
```

<a id="sym-1477421"></a>

## FMovieSceneParticleSectionTemplate::FMovieSceneParticleSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.h, строка 19 · function

```
FMovieSceneParticleSectionTemplate::FMovieSceneParticleSectionTemplate()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1477422"></a>

## FMovieSceneParticleSectionTemplate::FMovieSceneParticleSectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.h, строка 20 · prototype

```
FMovieSceneParticleSectionTemplate::FMovieSceneParticleSectionTemplate(const UMovieSceneParticleSection & Section)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477419)

<a id="sym-1477423"></a>

## FMovieSceneParticleSectionTemplate::GetScriptStructImpl

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.h, строка 27 · function

```
UScriptStruct & FMovieSceneParticleSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 27–27

```
27 Возвращает *StaticStruct()
```

<a id="sym-1477424"></a>

## FMovieSceneParticleSectionTemplate::Evaluate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneParticleTemplate.h, строка 28 · prototype

```
void FMovieSceneParticleSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477420)

<a id="sym-1477425"></a>

## __anon277d6e210111::SanitizeBoolPropertyName

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScenePropertyTemplates.cpp, строка 21 · function

```
FName __anon277d6e210111::SanitizeBoolPropertyName(FName InPropertyName)
```

AST · строки 21–26

```
23 Объявляет — FString PropertyVarName = InPropertyName.ToString();
24 Вызывает PropertyVarName.RemoveFromStart("b", ESearchCase::CaseSensitive)
25 Возвращает FName(*PropertyVarName)
```

<a id="sym-1477426"></a>

## FMovieSceneBoolPropertySectionTemplate::FMovieSceneBoolPropertySectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScenePropertyTemplates.cpp, строка 36 · function

```
FMovieSceneBoolPropertySectionTemplate::FMovieSceneBoolPropertySectionTemplate(const UMovieSceneBoolSection & Section,const UMovieScenePropertyTrack & Track)
```

AST · строки 36–41

```
37 Инициализирует — : FMovieScenePropertySectionTemplate(Track.GetPropertyName(), Track.GetPropertyPath().ToString()) , BoolCurve(Section.GetChannel())
40 Записывает в PropertyData.PropertyName значение SanitizeBoolPropertyName(PropertyData.PropertyName)
```

<a id="sym-1477427"></a>

## FMovieSceneBoolPropertySectionTemplate::Evaluate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScenePropertyTemplates.cpp, строка 43 · function

```
void FMovieSceneBoolPropertySectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 43–56

```
45 Если (!UE::MovieScene::GBooleanPropertyLegacyTemplate)
47   Завершает вызов без значения
51 Объявляет — bool Result = false;
52 Если (BoolCurve.Evaluate(Context.GetTime(), Result))
54   Вызывает ExecutionTokens.Add(TPropertyTrackExecutionToken<bool>(Result))
```

<a id="sym-1477428"></a>

## FMovieSceneBoolPropertySectionTemplate::FMovieSceneBoolPropertySectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScenePropertyTemplates.h, строка 32 · function

```
FMovieSceneBoolPropertySectionTemplate::FMovieSceneBoolPropertySectionTemplate()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1477429"></a>

## FMovieSceneBoolPropertySectionTemplate::FMovieSceneBoolPropertySectionTemplate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScenePropertyTemplates.h, строка 33 · prototype

```
FMovieSceneBoolPropertySectionTemplate::FMovieSceneBoolPropertySectionTemplate(const UMovieSceneBoolSection & Section,const UMovieScenePropertyTrack & Track)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477426)

<a id="sym-1477430"></a>

## FMovieSceneBoolPropertySectionTemplate::GetScriptStructImpl

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScenePropertyTemplates.h, строка 37 · function

```
UScriptStruct & FMovieSceneBoolPropertySectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 37–37

```
37 Возвращает *StaticStruct()
```

<a id="sym-1477431"></a>

## FMovieSceneBoolPropertySectionTemplate::SetupOverrides

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScenePropertyTemplates.h, строка 38 · function

```
void FMovieSceneBoolPropertySectionTemplate::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами RequiresSetupFlag. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает EnableOverrides(RequiresSetupFlag)
```

<a id="sym-1477432"></a>

## FMovieSceneBoolPropertySectionTemplate::Evaluate

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieScenePropertyTemplates.h, строка 39 · prototype

```
void FMovieSceneBoolPropertySectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477427)

<a id="sym-1477433"></a>

## FMobilityPreAnimatedToken::FMobilityPreAnimatedToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 11 · function

```
FMobilityPreAnimatedToken::FMobilityPreAnimatedToken(USceneComponent & SceneComponent)
```

Выполняет присваивание Mobility из SceneComponent.Mobility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в Mobility значение SceneComponent.Mobility
```

<a id="sym-1477434"></a>

## FMobilityPreAnimatedToken::RestoreState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 16 · function

```
void FMobilityPreAnimatedToken::RestoreState(UObject & InObject,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 16–20

```
18 Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(&InObject);
19 Вызывает SceneComponent->SetMobility(Mobility)
```

<a id="sym-1477435"></a>

## FMobilityTokenProducer::GetAnimTypeID

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 26 · function

```
FMovieSceneAnimTypeID FMobilityTokenProducer::GetAnimTypeID()
```

AST · строки 26–29

```
28 Возвращает TMovieSceneAnimTypeID<FMobilityTokenProducer>()
```

<a id="sym-1477436"></a>

## FMobilityTokenProducer::CacheExistingState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 32 · function

```
IMovieScenePreAnimatedTokenPtr FMobilityTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 32–36

```
34 Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(&Object);
35 Возвращает FMobilityPreAnimatedToken(*SceneComponent)
```

<a id="sym-1477437"></a>

## F3DTransformTrackToken::Apply

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 38 · function

```
void F3DTransformTrackToken::Apply(USceneComponent & SceneComponent) const
```

AST · строки 38–64

```
41 Объявляет — FVector PreviousPosition = SceneComponent.GetComponentLocation();
45 Объявляет — AActor* Actor = SceneComponent.GetOwner();
46 Объявляет — USceneComponent* RootComponent = Actor ? Actor->GetRootComponent() : nullptr;
47 Объявляет — bool bIsSimulatingPhysics = RootComponent ? RootComponent->IsSimulatingPhysics() : false;
49 Вызывает SceneComponent.SetRelativeLocationAndRotation(Translation, Rotation, false, nullptr, bIsSimulatingPhysics ? ETeleportType::ResetPhysics : ETeleportType::None)
50 Вызывает SceneComponent.SetRelativeScale3D(Scale)
53 Вызывает SceneComponent.SetRelativeLocation_Direct(Translation)
54 Вызывает SceneComponent.SetRelativeRotation_Direct(Rotation)
56 Объявляет — double DeltaTime = FApp::GetDeltaTime();
57 Если (DeltaTime > 0)
60   Объявляет — FVector CurrentPosition = SceneComponent.GetComponentLocation();
61   Объявляет — FVector ComponentVelocity = (CurrentPosition - PreviousPosition) / DeltaTime;
62   Записывает в SceneComponent.ComponentVelocity значение ComponentVelocity
```

<a id="sym-1477438"></a>

## F3DTransformTrackPreAnimatedToken::F3DTransformTrackPreAnimatedToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 70 · function

```
F3DTransformTrackPreAnimatedToken::F3DTransformTrackPreAnimatedToken(USceneComponent & SceneComponent)
```

AST · строки 70–77

```
72 Объявляет — FTransform ExistingTransform = SceneComponent.GetRelativeTransform();
74 Записывает в Translation значение ExistingTransform.GetTranslation()
75 Записывает в Rotation значение ExistingTransform.Rotator()
76 Записывает в Scale значение ExistingTransform.GetScale3D()
```

<a id="sym-1477439"></a>

## F3DTransformTrackPreAnimatedToken::RestoreState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 79 · function

```
void F3DTransformTrackPreAnimatedToken::RestoreState(UObject & InObject,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 79–84

```
81 Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(&InObject);
83 Вызывает Apply(*SceneComponent)
```

<a id="sym-1477440"></a>

## F3DTransformTokenProducer::GetAnimTypeID

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 87 · function

```
FMovieSceneAnimTypeID F3DTransformTokenProducer::GetAnimTypeID()
```

AST · строки 87–90

```
89 Возвращает TMovieSceneAnimTypeID<F3DTransformTokenProducer>()
```

<a id="sym-1477441"></a>

## F3DTransformTokenProducer::CacheExistingState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.cpp, строка 93 · function

```
IMovieScenePreAnimatedTokenPtr F3DTransformTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 93–97

```
95 Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(&Object);
96 Возвращает F3DTransformTrackPreAnimatedToken(*SceneComponent)
```

<a id="sym-1477442"></a>

## FMobilityTokenProducer::GetAnimTypeID

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.h, строка 13 · prototype

```
FMovieSceneAnimTypeID FMobilityTokenProducer::GetAnimTypeID()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477435)

<a id="sym-1477443"></a>

## FMobilityTokenProducer::CacheExistingState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.h, строка 16 · prototype

```
IMovieScenePreAnimatedTokenPtr FMobilityTokenProducer::CacheExistingState(UObject & Object) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477436)

<a id="sym-1477444"></a>

## F3DTransformTrackToken::F3DTransformTrackToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.h, строка 22 · function

```
F3DTransformTrackToken::F3DTransformTrackToken()
```

AST · строки 22–24

```
22 Инициализирует — : Translation(FVector::ZeroVector), Rotation(FRotator::ZeroRotator), Scale(FVector::OneVector)
23 Пустое тело функции.
```

<a id="sym-1477445"></a>

## F3DTransformTrackToken::F3DTransformTrackToken

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.h, строка 26 · function

```
F3DTransformTrackToken::F3DTransformTrackToken(FVector InTranslation,FRotator InRotation,FVector InScale)
```

AST · строки 26–29

```
27 Инициализирует — : Translation(InTranslation), Rotation(InRotation), Scale(InScale)
28 Пустое тело функции.
```

<a id="sym-1477446"></a>

## F3DTransformTrackToken::Apply

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.h, строка 35 · prototype

```
void F3DTransformTrackToken::Apply(USceneComponent & SceneComponent) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477437)

<a id="sym-1477447"></a>

## F3DTransformTokenProducer::GetAnimTypeID

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.h, строка 40 · prototype

```
FMovieSceneAnimTypeID F3DTransformTokenProducer::GetAnimTypeID()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477440)

<a id="sym-1477448"></a>

## F3DTransformTokenProducer::CacheExistingState

Source/Runtime/MovieSceneTracks/Private/Evaluation/MovieSceneTemplateCommon.h, строка 43 · prototype

```
IMovieScenePreAnimatedTokenPtr F3DTransformTokenProducer::CacheExistingState(UObject & Object) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477441)

<a id="sym-1477449"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/MovieSceneTracks/Private/MovieSceneHitProxy.cpp, строка 6 · prototype

```
IMPLEMENT_HIT_PROXY(HMovieSceneKeyProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1477450"></a>

## HMovieSceneKeyProxy::HMovieSceneKeyProxy

Source/Runtime/MovieSceneTracks/Private/MovieSceneHitProxy.cpp, строка 8 · function

```
HMovieSceneKeyProxy::HMovieSceneKeyProxy(class UMovieSceneTrack * InTrack,const FTrajectoryKey & InKey)
```

AST · строки 8–12

```
9 Инициализирует — : HHitProxy(HPP_UI) , MovieSceneTrack(InTrack) , Key(InKey)
12 Пустое тело функции.
```

<a id="sym-1477451"></a>

## HMovieSceneKeyProxy::GetMouseCursor

Source/Runtime/MovieSceneTracks/Private/MovieSceneHitProxy.cpp, строка 14 · function

```
EMouseCursor::Type HMovieSceneKeyProxy::GetMouseCursor()
```

AST · строки 14–17

```
16 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1477452"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/MovieSceneTracks/Private/MovieSceneSkeletalAnimationRootHitProxy.cpp, строка 8 · prototype

```
IMPLEMENT_HIT_PROXY(HMovieSceneSkeletalAnimationRootHitProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1477453"></a>

## HMovieSceneSkeletalAnimationRootHitProxy::HMovieSceneSkeletalAnimationRootHitProxy

Source/Runtime/MovieSceneTracks/Private/MovieSceneSkeletalAnimationRootHitProxy.cpp, строка 10 · function

```
HMovieSceneSkeletalAnimationRootHitProxy::HMovieSceneSkeletalAnimationRootHitProxy(UMovieSceneSkeletalAnimationSection * InSection,USkeletalMeshComponent * InSkelMeshComp)
```

AST · строки 10–15

```
11 Инициализирует — : HHitProxy(HPP_UI) , AnimSection(InSection) , SkelMeshComp(InSkelMeshComp)
14 Пустое тело функции.
```

<a id="sym-1477454"></a>

## HMovieSceneSkeletalAnimationRootHitProxy::GetMouseCursor

Source/Runtime/MovieSceneTracks/Private/MovieSceneSkeletalAnimationRootHitProxy.cpp, строка 17 · function

```
EMouseCursor::Type HMovieSceneSkeletalAnimationRootHitProxy::GetMouseCursor()
```

AST · строки 17–20

```
19 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-1477455"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 50 · function

```
void UE::MovieScene::ConvertOperationalProperty(int64 In,int8 & Out)
```

AST · строки 50–66

```
52 Объявляет — static constexpr int8 Min = std::numeric_limits<int8>::lowest();
53 Объявляет — static constexpr int8 Max = std::numeric_limits<int8>::max();
54 Если (In > static_cast<int64>(Max))
56   Записывает в Out значение Max
58 Иначе
58   Если (In < static_cast<int64>(Min))
60     Записывает в Out значение Min
62   Иначе
64     Записывает в Out значение static_cast<int8>(In)
```

<a id="sym-1477456"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 67 · function

```
void UE::MovieScene::ConvertOperationalProperty(int64 In,int16 & Out)
```

AST · строки 67–83

```
69 Объявляет — static constexpr int16 Min = std::numeric_limits<int16>::lowest();
70 Объявляет — static constexpr int16 Max = std::numeric_limits<int16>::max();
71 Если (In > static_cast<int64>(Max))
73   Записывает в Out значение Max
75 Иначе
75   Если (In < static_cast<int64>(Min))
77     Записывает в Out значение Min
79   Иначе
81     Записывает в Out значение static_cast<int16>(In)
```

<a id="sym-1477457"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 84 · function

```
void UE::MovieScene::ConvertOperationalProperty(int64 In,int32 & Out)
```

AST · строки 84–100

```
86 Объявляет — static constexpr int32 Min = std::numeric_limits<int32>::lowest();
87 Объявляет — static constexpr int32 Max = std::numeric_limits<int32>::max();
88 Если (In > static_cast<int64>(Max))
90   Записывает в Out значение Max
92 Иначе
92   Если (In < static_cast<int64>(Min))
94     Записывает в Out значение Min
96   Иначе
98     Записывает в Out значение static_cast<int32>(In)
```

<a id="sym-1477458"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 105 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediate3DTransform & In,FEulerTransform & Out)
```

AST · строки 105–110

```
107 Записывает в Out.Location значение In.GetTranslation()
108 Записывает в Out.Rotation значение In.GetRotation()
109 Записывает в Out.Scale значение In.GetScale()
```

<a id="sym-1477459"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 111 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FEulerTransform & In,FIntermediate3DTransform & Out)
```

AST · строки 111–114

```
113 Записывает в Out значение FIntermediate3DTransform(In.Location, In.Rotation, In.Scale)
```

<a id="sym-1477460"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 116 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediate3DTransform & In,FTransform & Out)
```

AST · строки 116–119

```
118 Записывает в Out значение FTransform(In.GetRotation().Quaternion(), In.GetTranslation(), In.GetScale())
```

<a id="sym-1477461"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 120 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FTransform & In,FIntermediate3DTransform & Out)
```

AST · строки 120–127

```
122 Объявляет — FVector Location = In.GetTranslation();
123 Объявляет — FRotator Rotation = In.GetRotation().Rotator();
124 Объявляет — FVector Scale = In.GetScale3D();
126 Записывает в Out значение FIntermediate3DTransform(Location, Rotation, Scale)
```

<a id="sym-1477462"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 132 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateColor & InColor,FColor & Out)
```

AST · строки 132–135

```
134 Записывает в Out значение InColor.GetColor()
```

<a id="sym-1477463"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 137 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateColor & InColor,FLinearColor & Out)
```

AST · строки 137–140

```
139 Записывает в Out значение InColor.GetLinearColor()
```

<a id="sym-1477464"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 142 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateColor & InColor,FSlateColor & Out)
```

AST · строки 142–145

```
144 Записывает в Out значение InColor.GetSlateColor()
```

<a id="sym-1477465"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 147 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FColor & InColor,FIntermediateColor & OutIntermediate)
```

AST · строки 147–150

```
149 Записывает в OutIntermediate значение FIntermediateColor(InColor)
```

<a id="sym-1477466"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 152 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FLinearColor & InColor,FIntermediateColor & OutIntermediate)
```

AST · строки 152–155

```
154 Записывает в OutIntermediate значение FIntermediateColor(InColor)
```

<a id="sym-1477467"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 157 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FSlateColor & InColor,FIntermediateColor & OutIntermediate)
```

AST · строки 157–160

```
159 Записывает в OutIntermediate значение FIntermediateColor(InColor)
```

<a id="sym-1477468"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 166 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FFloatIntermediateVector & InVector,FVector2f & Out)
```

AST · строки 166–169

```
168 Записывает в Out значение FVector2f(InVector.X, InVector.Y)
```

<a id="sym-1477469"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 171 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FFloatIntermediateVector & InVector,FVector3f & Out)
```

AST · строки 171–174

```
173 Записывает в Out значение FVector3f(InVector.X, InVector.Y, InVector.Z)
```

<a id="sym-1477470"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 176 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FFloatIntermediateVector & InVector,FVector4f & Out)
```

AST · строки 176–179

```
178 Записывает в Out значение FVector4f(InVector.X, InVector.Y, InVector.Z, InVector.W)
```

<a id="sym-1477471"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 181 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FVector2f & In,FFloatIntermediateVector & Out)
```

AST · строки 181–184

```
183 Записывает в Out значение FFloatIntermediateVector(In.X, In.Y)
```

<a id="sym-1477472"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 186 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FVector3f & In,FFloatIntermediateVector & Out)
```

AST · строки 186–189

```
188 Записывает в Out значение FFloatIntermediateVector(In.X, In.Y, In.Z)
```

<a id="sym-1477473"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 191 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FVector4f & In,FFloatIntermediateVector & Out)
```

AST · строки 191–194

```
193 Записывает в Out значение FFloatIntermediateVector(In.X, In.Y, In.Z, In.W)
```

<a id="sym-1477474"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 196 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FDoubleIntermediateVector & InVector,FVector2d & Out)
```

AST · строки 196–199

```
198 Записывает в Out значение FVector2d(InVector.X, InVector.Y)
```

<a id="sym-1477475"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 201 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FDoubleIntermediateVector & InVector,FVector3d & Out)
```

AST · строки 201–204

```
203 Записывает в Out значение FVector3d(InVector.X, InVector.Y, InVector.Z)
```

<a id="sym-1477476"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 206 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FDoubleIntermediateVector & InVector,FVector4d & Out)
```

AST · строки 206–209

```
208 Записывает в Out значение FVector4d(InVector.X, InVector.Y, InVector.Z, InVector.W)
```

<a id="sym-1477477"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 211 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FVector2d & In,FDoubleIntermediateVector & Out)
```

AST · строки 211–214

```
213 Записывает в Out значение FDoubleIntermediateVector(In.X, In.Y)
```

<a id="sym-1477478"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 216 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FVector3d & In,FDoubleIntermediateVector & Out)
```

AST · строки 216–219

```
218 Записывает в Out значение FDoubleIntermediateVector(In.X, In.Y, In.Z)
```

<a id="sym-1477479"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 221 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FVector4d & In,FDoubleIntermediateVector & Out)
```

AST · строки 221–224

```
223 Записывает в Out значение FDoubleIntermediateVector(In.X, In.Y, In.Z, In.W)
```

<a id="sym-1477480"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 226 · function

```
void UE::MovieScene::ConvertOperationalProperty(float In,double & Out)
```

AST · строки 226–229

```
228 Записывает в Out значение static_cast<double>(In)
```

<a id="sym-1477481"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 231 · function

```
void UE::MovieScene::ConvertOperationalProperty(double In,float & Out)
```

AST · строки 231–234

```
233 Записывает в Out значение static_cast<float>(In)
```

<a id="sym-1477482"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 236 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FObjectComponent & In,UObject * & Out)
```

AST · строки 236–239

```
238 Записывает в Out значение In.GetObject()
```

<a id="sym-1477483"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 241 · function

```
void UE::MovieScene::ConvertOperationalProperty(UObject * In,FObjectComponent & Out)
```

AST · строки 241–244

```
243 Записывает в Out значение FObjectComponent::Strong(In)
```

<a id="sym-1477484"></a>

## UE::MovieScene::GetSkeletalMeshAnimationMode

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 246 · function

```
uint8 UE::MovieScene::GetSkeletalMeshAnimationMode(const UObject * Object)
```

AST · строки 246–250

```
248 Объявляет — const USkeletalMeshComponent* SkeletalMeshComponent = CastChecked<const USkeletalMeshComponent>(Object);
249 Возвращает SkeletalMeshComponent->GetAnimationMode()
```

<a id="sym-1477485"></a>

## UE::MovieScene::SetSkeletalMeshAnimationMode

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 252 · function

```
void UE::MovieScene::SetSkeletalMeshAnimationMode(UObject * Object,uint8 InAnimationMode)
```

AST · строки 252–257

```
254 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = CastChecked<USkeletalMeshComponent>(Object);
255 Объявляет — constexpr bool bForceInitAnimScriptInstance = false;
256 Вызывает SkeletalMeshComponent->SetAnimationMode((EAnimationMode::Type)InAnimationMode, bForceInitAnimScriptInstance)
```

<a id="sym-1477486"></a>

## UE::MovieScene::FIntermediate3DTransform::ApplyTo

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 259 · function

```
void UE::MovieScene::FIntermediate3DTransform::ApplyTo(USceneComponent * SceneComponent) const
```

Передаёт управление ApplyTransformTo с аргументами SceneComponent, *this. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает ApplyTransformTo(SceneComponent, *this)
```

<a id="sym-1477487"></a>

## UE::MovieScene::FIntermediate3DTransform::ApplyTransformTo

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 264 · function

```
void UE::MovieScene::FIntermediate3DTransform::ApplyTransformTo(USceneComponent * SceneComponent,const FIntermediate3DTransform & Transform)
```

AST · строки 264–283

```
266 Объявляет — double DeltaTime = FApp::GetDeltaTime();
267 Если (DeltaTime <= 0)
269   Вызывает SetComponentTransform(SceneComponent, Transform)
271 Иначе
274   Объявляет — FVector PreviousPosition = SceneComponent->GetComponentLocation();
276   Вызывает SetComponentTransform(SceneComponent, Transform)
279   Объявляет — FVector CurrentPosition = SceneComponent->GetComponentLocation();
280   Объявляет — FVector ComponentVelocity = (CurrentPosition - PreviousPosition) / DeltaTime;
281   Записывает в SceneComponent->ComponentVelocity значение ComponentVelocity
```

<a id="sym-1477488"></a>

## UE::MovieScene::FIntermediate3DTransform::ApplyTranslationAndRotationTo

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 285 · function

```
void UE::MovieScene::FIntermediate3DTransform::ApplyTranslationAndRotationTo(USceneComponent * SceneComponent,const FIntermediate3DTransform & Transform)
```

AST · строки 285–304

```
287 Объявляет — double DeltaTime = FApp::GetDeltaTime();
288 Если (DeltaTime <= 0)
290   Вызывает SetComponentTranslationAndRotation(SceneComponent, Transform)
292 Иначе
295   Объявляет — FVector PreviousPosition = SceneComponent->GetComponentLocation();
297   Вызывает SetComponentTranslationAndRotation(SceneComponent, Transform)
300   Объявляет — FVector CurrentPosition = SceneComponent->GetComponentLocation();
301   Объявляет — FVector ComponentVelocity = (CurrentPosition - PreviousPosition) / DeltaTime;
302   Записывает в SceneComponent->ComponentVelocity значение ComponentVelocity
```

<a id="sym-1477489"></a>

## UE::MovieScene::FComponentAttachParamsDestination::ResolveAttachment

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 306 · function

```
USceneComponent * UE::MovieScene::FComponentAttachParamsDestination::ResolveAttachment(AActor * InParentActor) const
```

AST · строки 306–346

```
308 Если (SocketName != NAME_None)
310   Если (ComponentName != NAME_None )
312     Объявляет — TInlineComponentArray<USceneComponent*> PotentialAttachComponents(InParentActor);
313     Перебор — for (USceneComponent* PotentialAttachComponent : PotentialAttachComponents)
315       Если (PotentialAttachComponent->GetFName() == ComponentName && PotentialAttachComponent->DoesSocketExist(SocketName))
317         Возвращает PotentialAttachComponent
321   Иначе
321     Если (InParentActor->GetRootComponent()->DoesSocketExist(SocketName))
323       Возвращает InParentActor->GetRootComponent()
326 Иначе
326   Если (ComponentName != NAME_None )
328     Объявляет — TInlineComponentArray<USceneComponent*> PotentialAttachComponents(InParentActor);
329     Перебор — for (USceneComponent* PotentialAttachComponent : PotentialAttachComponents)
331       Если (PotentialAttachComponent->GetFName() == ComponentName)
333         Возвращает PotentialAttachComponent
338 Если (InParentActor->GetDefaultAttachComponent())
340   Возвращает InParentActor->GetDefaultAttachComponent()
342 Иначе
344   Возвращает InParentActor->GetRootComponent()
```

<a id="sym-1477490"></a>

## UE::MovieScene::FComponentAttachParams::ApplyAttach

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 348 · function

```
void UE::MovieScene::FComponentAttachParams::ApplyAttach(USceneComponent * ChildComponentToAttach,USceneComponent * NewAttachParent,const FName & SocketName) const
```

AST · строки 348–366

```
350 Если (ChildComponentToAttach->GetAttachParent() != NewAttachParent || ChildComponentToAttach->GetAttachSocketName() != SocketName)
354   Объявляет — MovieSceneHelpers::FMovieSceneScopedPackageDirtyGuard DirtyFlagGuard(ChildComponentToAttach);
356   Объявляет — FAttachmentTransformRules AttachmentRules(AttachmentLocationRule, AttachmentRotationRule, AttachmentScaleRule, false);
357   Вызывает ChildComponentToAttach->AttachToComponent(NewAttachParent, AttachmentRules, SocketName)
362 Если (ChildComponentToAttach->GetAttachParent())
364   Записывает в ChildComponentToAttach->ComponentVelocity значение ChildComponentToAttach->GetAttachParent()->GetComponentVelocity()
```

<a id="sym-1477491"></a>

## UE::MovieScene::FComponentDetachParams::ApplyDetach

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 368 · function

```
void UE::MovieScene::FComponentDetachParams::ApplyDetach(USceneComponent * ChildComponentToAttach,USceneComponent * NewAttachParent,const FName & SocketName) const
```

AST · строки 368–384

```
371 Если (!NewAttachParent)
373   Объявляет — MovieSceneHelpers::FMovieSceneScopedPackageDirtyGuard DirtyFlagGuard(ChildComponentToAttach);
375   Объявляет — FDetachmentTransformRules DetachmentRules(DetachmentLocationRule, DetachmentRotationRule, DetachmentScaleRule, false);
376   Вызывает ChildComponentToAttach->DetachFromComponent(DetachmentRules)
378 Иначе
380   Объявляет — MovieSceneHelpers::FMovieSceneScopedPackageDirtyGuard DirtyFlagGuard(ChildComponentToAttach);
382   Вызывает ChildComponentToAttach->AttachToComponent(NewAttachParent, FAttachmentTransformRules::KeepRelativeTransform, SocketName)
```

<a id="sym-1477492"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 389 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FActorReferenceComponent & InComponentData,TObjectPtr<AActor> & Out)
```

AST · строки 389–392

```
391 Записывает в Out значение InComponentData.WeakActor.Get()
```

<a id="sym-1477493"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 394 · function

```
void UE::MovieScene::ConvertOperationalProperty(const FActorReferenceComponent & InComponentData,TSoftObjectPtr<AActor> & Out)
```

AST · строки 394–397

```
396 Записывает в Out значение InComponentData.WeakActor.Get()
```

<a id="sym-1477494"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 399 · function

```
void UE::MovieScene::ConvertOperationalProperty(TObjectPtr<AActor> const InActor,FActorReferenceComponent & Out)
```

AST · строки 399–406

```
405 Записывает в Out.WeakActor значение InActor.Get()
```

<a id="sym-1477495"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 408 · function

```
void UE::MovieScene::ConvertOperationalProperty(TSoftObjectPtr<AActor> const InActor,FActorReferenceComponent & Out)
```

AST · строки 408–412

```
411 Записывает в Out.WeakActor значение InActor.Get()
```

<a id="sym-1477496"></a>

## UE::MovieScene::FFloatParameterHandler::MakeInitialValueProcessor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 424 · function

```
TSharedPtr<IInitialValueProcessor> UE::MovieScene::FFloatParameterHandler::MakeInitialValueProcessor(const FPropertyDefinition & Definition)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 424–427

```
426 Возвращает nullptr
```

<a id="sym-1477497"></a>

## UE::MovieScene::FColorParameterHandler::MakeInitialValueProcessor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 432 · function

```
TSharedPtr<IInitialValueProcessor> UE::MovieScene::FColorParameterHandler::MakeInitialValueProcessor(const FPropertyDefinition & Definition)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 432–435

```
434 Возвращает nullptr
```

<a id="sym-1477498"></a>

## UE::MovieScene::FBoolHandler::DispatchInitializePropertyMetaDataTasks

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 440 · function

```
void UE::MovieScene::FBoolHandler::DispatchInitializePropertyMetaDataTasks(const FPropertyDefinition & Definition,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 440–467

```
442 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
443 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
445 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .Read(BuiltInComponents->PropertyBinding) .Write(TrackComponents->Bool.MetaDataComponents.GetType<0>()) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, [](UObject* Object, const FMovieScenePropertyBinding& Binding, FBoolPropertyTraits::FBoolMetaData& OutMetaData) { OutMetaData.BitFieldSize = 0; OutMetaData.BitIndex = 0; FTrackInstancePropertyBindings Bindings(Binding.PropertyName, Binding.PropertyPath.ToString()); ensure(Bindings.HasValidBinding(*Object)); FBoolProperty* BoundProperty = CastField<FBoolProperty>(Bindings.GetProperty(*Object)); if (BoundProperty && !BoundProperty->IsNativeBool()) { auto FieldMask = BoundProperty->GetFieldMask(); static_assert(std::is_same_v<decltype(FieldMask), uint8>, "Unexpected size of field mask returned from FBoolProperty::FieldMask"); OutMetaData.BitFieldSize = static_cast<uint8>(BoundProperty->GetElementSize()); OutMetaData.BitIndex = static_cast<uint8>(FMath::CountTrailingZeros(FieldMask)); } })
```

<a id="sym-1477499"></a>

## UE::MovieScene::FBoolHandler::DispatchInitializePropertyMetaDataTasks::__anonb78690560102

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 451 · function

```
UE::MovieScene::FBoolHandler::DispatchInitializePropertyMetaDataTasks::__anonb78690560102(UObject* Object, const FMovieScenePropertyBinding& Binding, FBoolPropertyTraits::FBoolMetaData& OutMetaData)
```

Лямбда AST · строки 451–466

```
450 Захват лямбды — []
452 Записывает в OutMetaData.BitFieldSize значение 0
453 Записывает в OutMetaData.BitIndex значение 0
455 Объявляет — FTrackInstancePropertyBindings Bindings(Binding.PropertyName, Binding.PropertyPath.ToString());
456 Вызывает ensure(Bindings.HasValidBinding(*Object))
457 Объявляет — FBoolProperty* BoundProperty = CastField<FBoolProperty>(Bindings.GetProperty(*Object));
458 Если (BoundProperty && !BoundProperty->IsNativeBool())
460   Объявляет — auto FieldMask = BoundProperty->GetFieldMask();
461   Операция — static_assert(std::is_same_v<decltype(FieldMask), uint8>, "Unexpected size of field mask returned from FBoolProperty::FieldMask");
463   Записывает в OutMetaData.BitFieldSize значение static_cast<uint8>(BoundProperty->GetElementSize())
464   Записывает в OutMetaData.BitIndex значение static_cast<uint8>(FMath::CountTrailingZeros(FieldMask))
```

<a id="sym-1477500"></a>

## UE::MovieScene::FComponentTransformHandler::GetPreAnimatedStateStorage

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 472 · function

```
TSharedPtr<IPreAnimatedStorage> UE::MovieScene::FComponentTransformHandler::GetPreAnimatedStateStorage(const FPropertyDefinition & Definition,FPreAnimatedStateExtension * Container)
```

AST · строки 472–475

```
474 Возвращает Container->GetOrCreateStorage<FPreAnimatedComponentTransformStorage>()
```

<a id="sym-1477501"></a>

## UE::MovieScene::FComponentTransformHandler::ScheduleSetterTasks

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 476 · function

```
void UE::MovieScene::FComponentTransformHandler::ScheduleSetterTasks(const FPropertyDefinition & Definition,TArrayView<const FPropertyCompositeDefinition> Composites,const FPropertyStats & Stats,IEntitySystemScheduler * TaskScheduler,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 476–479

```
478 Вызывает ScheduleSetterTasksImpl(Definition, Composites, Stats, TaskScheduler, Linker, FEntityComponentFilter().None({ FMovieSceneTracksComponentTypes::Get()->Tags.AnimMixerPoseProducer }))
```

<a id="sym-1477502"></a>

## UE::MovieScene::FObjectHandler::DispatchInitializePropertyMetaDataTasks

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 484 · function

```
void UE::MovieScene::FObjectHandler::DispatchInitializePropertyMetaDataTasks(const FPropertyDefinition & Definition,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 484–516

```
486 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
487 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
489 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .Read(BuiltInComponents->PropertyBinding) .ReadOptional(BuiltInComponents->CustomPropertyIndex) .Write(TrackComponents->Object.MetaDataComponents.GetType<0>()) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, [TrackComponents](UObject* Object, const FMovieScenePropertyBinding& Binding, const FCustomPropertyIndex* OptionalCustomPropertyIndex, FObjectPropertyTraits::FObjectMetadata& OutMetaData) { if (OptionalCustomPropertyIndex) { if (const auto* CustomObjectMetaData = TrackComponents->Accessors.Object.MetaData.Find(OptionalCustomPropertyIndex->Value)) { OutMetaData.ObjectClass = CustomObjectMetaData->AllowedClass.Get(); OutMetaData.bAllowsClear = CustomObjectMetaData->bAllowsClear; return; } } FTrackInstancePropertyBindings Bindings(Binding.PropertyName, Binding.PropertyPath.ToString()); ensure(Bindings.HasValidBinding(*Object)); FObjectPropertyBase* BoundProperty = CastField<FObjectPropertyBase>(Bindings.GetProperty(*Object)); if (BoundProperty) { OutMetaData.ObjectClass = BoundProperty->PropertyClass; OutMetaData.bAllowsClear = !BoundProperty->HasAnyPropertyFlags(CPF_NoClear); } })
```

<a id="sym-1477503"></a>

## UE::MovieScene::FObjectHandler::DispatchInitializePropertyMetaDataTasks::__anonb78690560202

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 496 · function

```
UE::MovieScene::FObjectHandler::DispatchInitializePropertyMetaDataTasks::__anonb78690560202(UObject* Object, const FMovieScenePropertyBinding& Binding, const FCustomPropertyIndex* OptionalCustomPropertyIndex, FObjectPropertyTraits::FObjectMetadata& OutMetaData)
```

Лямбда AST · строки 496–515

```
495 Захват лямбды — [TrackComponents]
497 Если (OptionalCustomPropertyIndex)
499   Если (const auto* CustomObjectMetaData = TrackComponents->Accessors.Object.MetaData.Find(OptionalCustomPropertyIndex->Value))
501     Записывает в OutMetaData.ObjectClass значение CustomObjectMetaData->AllowedClass.Get()
502     Записывает в OutMetaData.bAllowsClear значение CustomObjectMetaData->bAllowsClear
503     Завершает вызов без значения
507 Объявляет — FTrackInstancePropertyBindings Bindings(Binding.PropertyName, Binding.PropertyPath.ToString());
508 Вызывает ensure(Bindings.HasValidBinding(*Object))
509 Объявляет — FObjectPropertyBase* BoundProperty = CastField<FObjectPropertyBase>(Bindings.GetProperty(*Object));
510 Если (BoundProperty)
512   Записывает в OutMetaData.ObjectClass значение BoundProperty->PropertyClass
513   Записывает в OutMetaData.bAllowsClear значение !BoundProperty->HasAnyPropertyFlags(CPF_NoClear)
```

<a id="sym-1477504"></a>

## UE::MovieScene::FActorReferenceHandler::DispatchInitializePropertyMetaDataTasks

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 521 · function

```
void UE::MovieScene::FActorReferenceHandler::DispatchInitializePropertyMetaDataTasks(const FPropertyDefinition & Definition,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 521–559

```
523 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
524 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
526 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .Read(BuiltInComponents->PropertyBinding) .ReadOptional(BuiltInComponents->CustomPropertyIndex) .Write(TrackComponents->ActorReference.MetaDataComponents.GetType<0>()) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, [TrackComponents](UObject* Object, const FMovieScenePropertyBinding& Binding, const FCustomPropertyIndex* OptionalCustomPropertyIndex, FActorReferencePropertyTraits::FActorReferenceMetaData& OutMetaData) { if (OptionalCustomPropertyIndex) { if (const auto* CustomMetaData = TrackComponents->Accessors.ActorReference.MetaData.Find(OptionalCustomPropertyIndex->Value)) { OutMetaData.Type = CustomMetaData->Type; return; } } FTrackInstancePropertyBindings Bindings(Binding.PropertyName, Binding.PropertyPath.ToString()); ensure(Bindings.HasValidBinding(*Object)); FProperty* BoundProperty = Bindings.GetProperty(*Object); if (FObjectProperty* BoundObjectProperty = CastField<FObjectProperty>(BoundProperty)) { OutMetaData.Type = EActorReferenceType::ObjectPointer; } else if (FSoftObjectProperty* BoundSoftObjectProperty = CastField<FSoftObjectProperty>(BoundProperty)) { OutMetaData.Type = EActorReferenceType::SoftObjectPointer; } else { ensureAlwaysMsgf(false, TEXT("Unsupported actor reference type for property '%s' on object '%s'"), *Bindings.GetPropertyPath(), *GetNameSafe(Object)); } })
```

<a id="sym-1477505"></a>

## UE::MovieScene::FActorReferenceHandler::DispatchInitializePropertyMetaDataTasks::__anonb78690560302

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 533 · function

```
UE::MovieScene::FActorReferenceHandler::DispatchInitializePropertyMetaDataTasks::__anonb78690560302(UObject* Object, const FMovieScenePropertyBinding& Binding, const FCustomPropertyIndex* OptionalCustomPropertyIndex, FActorReferencePropertyTraits::FActorReferenceMetaData& OutMetaData)
```

Лямбда AST · строки 533–558

```
532 Захват лямбды — [TrackComponents]
534 Если (OptionalCustomPropertyIndex)
536   Если (const auto* CustomMetaData = TrackComponents->Accessors.ActorReference.MetaData.Find(OptionalCustomPropertyIndex->Value))
538     Записывает в OutMetaData.Type значение CustomMetaData->Type
539     Завершает вызов без значения
543 Объявляет — FTrackInstancePropertyBindings Bindings(Binding.PropertyName, Binding.PropertyPath.ToString());
544 Вызывает ensure(Bindings.HasValidBinding(*Object))
545 Объявляет — FProperty* BoundProperty = Bindings.GetProperty(*Object);
546 Если (FObjectProperty* BoundObjectProperty = CastField<FObjectProperty>(BoundProperty))
548   Записывает в OutMetaData.Type значение EActorReferenceType::ObjectPointer
550 Иначе
550   Если (FSoftObjectProperty* BoundSoftObjectProperty = CastField<FSoftObjectProperty>(BoundProperty))
552     Записывает в OutMetaData.Type значение EActorReferenceType::SoftObjectPointer
554   Иначе
556     Вызывает ensureAlwaysMsgf(false, TEXT("Unsupported actor reference type for property '%s' on object '%s'"), *Bindings.GetPropertyPath(), *GetNameSafe(Object))
```

<a id="sym-1477506"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::FMovieSceneTracksComponentTypes

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 562 · function

```
UE::MovieScene::FMovieSceneTracksComponentTypes::FMovieSceneTracksComponentTypes()
```

AST · строки 562–971

```
564 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
565 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
567 Вызывает ComponentRegistry->NewPropertyType(Bool, TEXT("bool"))
568 Вызывает ComponentRegistry->NewPropertyType(Byte, TEXT("byte"))
569 Вызывает ComponentRegistry->NewPropertyType(Enum, TEXT("enum"))
570 Вызывает ComponentRegistry->NewPropertyType(Float, TEXT("float"))
571 Вызывает ComponentRegistry->NewPropertyType(Double, TEXT("double"))
572 Вызывает ComponentRegistry->NewPropertyType(Color, TEXT("color"))
573 Вызывает ComponentRegistry->NewPropertyType(Integer, TEXT("int32"))
574 Вызывает ComponentRegistry->NewPropertyType(FloatVector, TEXT("float vector"))
575 Вызывает ComponentRegistry->NewPropertyType(DoubleVector, TEXT("double vector"))
576 Вызывает ComponentRegistry->NewPropertyType(String, TEXT("FString"))
577 Вызывает ComponentRegistry->NewPropertyType(Text, TEXT("FText"))
578 Вызывает ComponentRegistry->NewPropertyType(Object, TEXT("Object"))
579 Вызывает ComponentRegistry->NewPropertyType(ActorReference, TEXT("Actor Reference"))
581 Вызывает ComponentRegistry->NewPropertyType(Transform, TEXT("FTransform"))
582 Вызывает ComponentRegistry->NewPropertyType(EulerTransform, TEXT("FEulerTransform"))
583 Вызывает ComponentRegistry->NewPropertyType(ComponentTransform, TEXT("Component Transform"))
585 Вызывает ComponentRegistry->NewPropertyType(Rotator, TEXT("FRotator"))
587 Вызывает ComponentRegistry->NewPropertyType(FloatParameter, TEXT("float parameter"))
588 Вызывает ComponentRegistry->NewPropertyType(ColorParameter, TEXT("color parameter"))
590 Вызывает ComponentRegistry->NewPropertyType(Parameters.Bool, TEXT("Bool parameter"))
591 Вызывает ComponentRegistry->NewPropertyType(Parameters.Byte, TEXT("Byte parameter"))
592 Вызывает ComponentRegistry->NewPropertyType(Parameters.Integer, TEXT("Integer parameter"))
593 Вызывает ComponentRegistry->NewPropertyType(Parameters.Scalar, TEXT("Scalar parameter"))
594 Вызывает ComponentRegistry->NewPropertyType(Parameters.Vector2, TEXT("Vector2 parameter"))
595 Вызывает ComponentRegistry->NewPropertyType(Parameters.Vector3, TEXT("Vector3 parameter"))
596 Вызывает ComponentRegistry->NewPropertyType(Parameters.Color, TEXT("Color parameter"))
597 Вызывает ComponentRegistry->NewPropertyType(Parameters.Transform, TEXT("Transform parameter"))
599 Вызывает Color.MetaDataComponents.Initialize(BuiltInComponents->VariantPropertyTypeIndex)
600 Вызывает Double.MetaDataComponents.Initialize(BuiltInComponents->VariantPropertyTypeIndex)
601 Вызывает Integer.MetaDataComponents.Initialize(BuiltInComponents->VariantPropertyTypeIndex)
602 Вызывает Transform.MetaDataComponents.Initialize(BuiltInComponents->VariantPropertyTypeIndex)
603 Вызывает FloatVector.MetaDataComponents.Initialize(BuiltInComponents->VariantPropertyTypeIndex)
604 Вызывает DoubleVector.MetaDataComponents.Initialize(BuiltInComponents->VariantPropertyTypeIndex)
606 Вызывает Bool.MetaDataComponents.Initialize(ComponentRegistry, TEXT("Bool Bitfield"))
607 Вызывает Object.MetaDataComponents.Initialize(ComponentRegistry, TEXT("Object Class"))
608 Вызывает ActorReference.MetaDataComponents.Initialize(ComponentRegistry, TEXT("Actor Reference Type"))
610 Вызывает ComponentRegistry->NewComponentType(&QuaternionRotationChannel[0], TEXT("Quaternion Rotation Channel 0"))
611 Вызывает ComponentRegistry->NewComponentType(&QuaternionRotationChannel[1], TEXT("Quaternion Rotation Channel 1"))
612 Вызывает ComponentRegistry->NewComponentType(&QuaternionRotationChannel[2], TEXT("Quaternion Rotation Channel 2"))
614 Вызывает ComponentRegistry->NewComponentType(&RotatorChannel[0], TEXT("Rotator Channel Y (Pitch)"))
615 Вызывает ComponentRegistry->NewComponentType(&RotatorChannel[1], TEXT("Rotator Channel Z (Yaw)"))
616 Вызывает ComponentRegistry->NewComponentType(&RotatorChannel[2], TEXT("Rotator Channel X (Roll)"))
618 Вызывает ComponentRegistry->NewComponentType(&ConstraintChannel, TEXT("Constraint Channel"))
620 Вызывает ComponentRegistry->NewComponentType(&ActorReferenceChannel, TEXT("Actor Reference Channel"))
621 Вызывает ComponentRegistry->NewComponentType(&ActorReferenceResult, TEXT("Actor Reference Result"))
623 Вызывает ComponentRegistry->NewComponentType(&AttachParent, TEXT("Attach Parent"))
624 Вызывает ComponentRegistry->NewComponentType(&AttachComponent, TEXT("Attachment Component"))
625 Вызывает ComponentRegistry->NewComponentType(&AttachParentBinding, TEXT("Attach Parent Binding"))
626 Вызывает ComponentRegistry->NewComponentType(&FloatPerlinNoiseChannel, TEXT("Float Perlin Noise Channel"))
627 Вызывает ComponentRegistry->NewComponentType(&DoublePerlinNoiseChannel, TEXT("Double Perlin Noise Channel"))
629 Вызывает ComponentRegistry->NewComponentType(&SkeletalAnimation, TEXT("Skeletal Animation"))
631 Вызывает ComponentRegistry->NewComponentType(&LevelVisibility, TEXT("Level Visibility"))
632 Вызывает ComponentRegistry->NewComponentType(&DataLayer, TEXT("Data Layer"))
634 Вызывает ComponentRegistry->NewComponentType(&ComponentMaterialInfo, TEXT("Component Material Info"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
635 Вызывает ComponentRegistry->NewComponentType(&BoundMaterial, TEXT("Bound Material"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
636 Вызывает ComponentRegistry->NewComponentType(&MPC, TEXT("Material Parameter Collection"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
638 Вызывает ComponentRegistry->NewComponentType(&BoolParameterName, TEXT("Bool Parameter Name"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
639 Вызывает ComponentRegistry->NewComponentType(&ScalarParameterName, TEXT("Scalar Parameter Name"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
640 Вызывает ComponentRegistry->NewComponentType(&Vector2DParameterName, TEXT("Vector2D Parameter Name"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
641 Вызывает ComponentRegistry->NewComponentType(&VectorParameterName, TEXT("Vector Parameter Name"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
642 Вызывает ComponentRegistry->NewComponentType(&ColorParameterName, TEXT("Color Parameter Name"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
643 Вызывает ComponentRegistry->NewComponentType(&TransformParameterName, TEXT("Transform Parameter Name"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
644 Вызывает ComponentRegistry->NewComponentType(&GenericParameterName, TEXT("Parameter Name"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
646 Вызывает ComponentRegistry->NewComponentType(&ScalarMaterialParameterInfo, TEXT("Scalar Material Parameter Info"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
647 Вызывает ComponentRegistry->NewComponentType(&ColorMaterialParameterInfo, TEXT("Color Material Parameter Info"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
648 Вызывает ComponentRegistry->NewComponentType(&VectorMaterialParameterInfo, TEXT("Vector Material Parameter Info"), EComponentTypeFlags::CopyToChildren | EComponentTypeFlags::CopyToOutput)
650 Вызывает ComponentRegistry->NewComponentType(&Fade, TEXT("Fade"), EComponentTypeFlags::CopyToChildren)
652 Вызывает ComponentRegistry->NewComponentType(&PropertyNotify, TEXT("PropertyNotify"), EComponentTypeFlags::CopyToChildren)
654 Вызывает ComponentRegistry->NewComponentType(&Audio, TEXT("Audio"), EComponentTypeFlags::CopyToChildren)
655 Вызывает ComponentRegistry->NewComponentType(&AudioInputs, TEXT("Audio Inputs"), EComponentTypeFlags::CopyToChildren)
656 Вызывает ComponentRegistry->NewComponentType(&AudioTriggerName, TEXT("Audio Trigger Name"), EComponentTypeFlags::CopyToChildren)
658 Вызывает ComponentRegistry->NewComponentType(&CameraShake, TEXT("Camera Shake"), EComponentTypeFlags::CopyToChildren)
659 Вызывает ComponentRegistry->NewComponentType(&CameraShakeInstance, TEXT("Camera Shake Instance"), EComponentTypeFlags::Preserved)
661 Записывает в Tags.BoundMaterialChanged значение ComponentRegistry->NewTag(TEXT("Bound Material Changed"))
662 Вызывает FBuiltInComponentTypes::Get()->RequiresInstantiationMask.Set(Tags.BoundMaterialChanged)
664 Записывает в Tags.Slomo значение ComponentRegistry->NewTag(TEXT("Slomo"))
665 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.Slomo, Tags.Slomo)
667 Записывает в Tags.Visibility значение ComponentRegistry->NewTag(TEXT("Visibility"))
668 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.Visibility, Tags.Visibility)
672 Записывает в Tags.CustomPrimitiveData значение ComponentRegistry->NewTag(TEXT("Custom Primitive Data"))
674 Записывает в Tags.AnimMixerPoseProducer значение ComponentRegistry->NewTag(TEXT("Anim Mixer Pose Producer"))
678 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Bool, TEXT("Apply bool Properties")) .AddSoleChannel(BuiltInComponents->BoolResult) .SetBlenderSystem<UMovieScenePiecewiseBoolBlenderSystem>() .SetDefaultTrackType(UMovieSceneBoolTrack::StaticClass()) .SetCustomAccessors(&Accessors.Bool) .Commit(FBoolHandler())
687 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(Transform, TEXT("Apply Transform Properties")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediate3DTransform::T_X) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediate3DTransform::T_Y) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediate3DTransform::T_Z) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediate3DTransform::R_X) .AddComposite(BuiltInComponents->DoubleResult[4], &FIntermediate3DTransform::R_Y) .AddComposite(BuiltInComponents->DoubleResult[5], &FIntermediate3DTransform::R_Z) .AddComposite(BuiltInComponents->DoubleResult[6], &FIntermediate3DTransform::S_X) .AddComposite(BuiltInComponents->DoubleResult[7], &FIntermediate3DTransform::S_Y) .AddComposite(BuiltInComponents->DoubleResult[8], &FIntermediate3DTransform::S_Z) .SetCustomAccessors(&Accessors.Transform) .SetDefaultTrackType(UMovieSceneTransformTrack::StaticClass()) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit()
704 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(Rotator, TEXT("Apply FRotator Properties")) .AddComposite(BuiltInComponents->DoubleResult[0], &FRotator::Pitch) .AddComposite(BuiltInComponents->DoubleResult[1], &FRotator::Yaw) .AddComposite(BuiltInComponents->DoubleResult[2], &FRotator::Roll) // Use this blender since we want over rotation 720deg = 2 cycles instead of 720deg = 0, we could later add support for multiple interpolation .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit()
714 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Byte, TEXT("Apply Byte Properties")) .AddSoleChannel(BuiltInComponents->ByteResult) .SetBlenderSystem<UMovieScenePiecewiseByteBlenderSystem>() .SetCustomAccessors(&Accessors.Byte) .Commit()
723 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Enum, TEXT("Apply Enum Properties")) .AddSoleChannel(BuiltInComponents->ByteResult) .SetCustomAccessors(&Accessors.Enum) .Commit()
730 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Integer, TEXT("Apply Integer Properties")) .AddSoleChannel(BuiltInComponents->IntegerResult) .SetDefaultTrackType(UMovieSceneIntegerTrack::StaticClass()) .SetBlenderSystem<UMovieScenePiecewiseIntegerBlenderSystem>() .SetCustomAccessors(&Accessors.Integer) .Commit()
739 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Float, TEXT("Apply float Properties")) .AddSoleChannel(BuiltInComponents->DoubleResult[0]) .SetDefaultTrackType(UMovieSceneFloatTrack::StaticClass()) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&Accessors.Float) .Commit(FFloatHandler())
748 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Double, TEXT("Apply Double Properties")) .AddSoleChannel(BuiltInComponents->DoubleResult[0]) .SetDefaultTrackType(UMovieSceneDoubleTrack::StaticClass()) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&Accessors.Double) .Commit()
757 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(Color, TEXT("Apply Color Properties")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediateColor::R) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediateColor::G) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediateColor::B) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediateColor::A) .SetDefaultTrackType(UMovieSceneColorTrack::StaticClass()) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&Accessors.Color) .Commit()
769 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(String, TEXT("Apply String Properties")) .AddSoleChannel(BuiltInComponents->StringResult) .Commit()
775 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Text, TEXT("Apply Text Properties")) .AddSoleChannel(BuiltInComponents->TextResult) .Commit()
781 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Object, TEXT("Apply Object Properties")) .AddSoleChannel(BuiltInComponents->ObjectResult) .SetCustomAccessors(&Accessors.Object) .Commit(FObjectHandler())
788 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(ActorReference, TEXT("Apply Actor Reference Properties")) .AddSoleChannel(ActorReferenceResult) .SetCustomAccessors(&Accessors.ActorReference) .Commit(FActorReferenceHandler())
795 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(FloatParameter, TEXT("Apply Float Parameters")) .AddSoleChannel(BuiltInComponents->DoubleResult[0]) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit(FFloatParameterHandler())
800 Вызывает BuiltInComponents->PropertyRegistry.DefineProperty(Parameters.Scalar, TEXT("Scalar Parameters")) .AddSoleChannel(BuiltInComponents->DoubleResult[0]) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit()
807 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(ColorParameter, TEXT("Apply Color Parameters")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediateColor::R) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediateColor::G) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediateColor::B) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediateColor::A) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit(FColorParameterHandler())
815 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(Parameters.Color, TEXT("Color Parameters")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediateColor::R) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediateColor::G) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediateColor::B) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediateColor::A) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit()
823 Вызывает Accessors.Byte.Add( USkeletalMeshComponent::StaticClass(), USkeletalMeshComponent::GetAnimationModePropertyNameChecked(), GetSkeletalMeshAnimationMode, SetSkeletalMeshAnimationMode)
826 Вызывает Accessors.Enum.Add( USkeletalMeshComponent::StaticClass(), USkeletalMeshComponent::GetAnimationModePropertyNameChecked(), GetSkeletalMeshAnimationMode, SetSkeletalMeshAnimationMode)
832 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(FloatVector, TEXT("Apply FloatVector Properties")) .AddComposite(BuiltInComponents->DoubleResult[0], &FFloatIntermediateVector::X) .AddComposite(BuiltInComponents->DoubleResult[1], &FFloatIntermediateVector::Y) .AddComposite(BuiltInComponents->DoubleResult[2], &FFloatIntermediateVector::Z) .AddComposite(BuiltInComponents->DoubleResult[3], &FFloatIntermediateVector::W) .SetDefaultTrackType(UMovieSceneFloatVectorTrack::StaticClass()) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&Accessors.FloatVector) .Commit()
842 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(Parameters.Vector2, TEXT("Vector2 Parameters")) .AddComposite(BuiltInComponents->DoubleResult[0], &FFloatIntermediateVector::X) .AddComposite(BuiltInComponents->DoubleResult[1], &FFloatIntermediateVector::Y) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit()
848 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(Parameters.Vector3, TEXT("Vector3 Parameters")) .AddComposite(BuiltInComponents->DoubleResult[0], &FFloatIntermediateVector::X) .AddComposite(BuiltInComponents->DoubleResult[1], &FFloatIntermediateVector::Y) .AddComposite(BuiltInComponents->DoubleResult[2], &FFloatIntermediateVector::Z) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit()
855 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(DoubleVector, TEXT("Apply DoubleVector Properties")) .AddComposite(BuiltInComponents->DoubleResult[0], &FDoubleIntermediateVector::X) .AddComposite(BuiltInComponents->DoubleResult[1], &FDoubleIntermediateVector::Y) .AddComposite(BuiltInComponents->DoubleResult[2], &FDoubleIntermediateVector::Z) .AddComposite(BuiltInComponents->DoubleResult[3], &FDoubleIntermediateVector::W) .SetDefaultTrackType(UMovieSceneDoubleVectorTrack::StaticClass()) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&Accessors.DoubleVector) .Commit()
867 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(EulerTransform, TEXT("Apply FEulerTransform Properties")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediate3DTransform::T_X) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediate3DTransform::T_Y) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediate3DTransform::T_Z) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediate3DTransform::R_X) .AddComposite(BuiltInComponents->DoubleResult[4], &FIntermediate3DTransform::R_Y) .AddComposite(BuiltInComponents->DoubleResult[5], &FIntermediate3DTransform::R_Z) .AddComposite(BuiltInComponents->DoubleResult[6], &FIntermediate3DTransform::S_X) .AddComposite(BuiltInComponents->DoubleResult[7], &FIntermediate3DTransform::S_Y) .AddComposite(BuiltInComponents->DoubleResult[8], &FIntermediate3DTransform::S_Z) .SetDefaultTrackType(UMovieSceneEulerTransformTrack::StaticClass()) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit()
881 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(Parameters.Transform, TEXT("Transform Parameters")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediate3DTransform::T_X) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediate3DTransform::T_Y) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediate3DTransform::T_Z) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediate3DTransform::R_X) .AddComposite(BuiltInComponents->DoubleResult[4], &FIntermediate3DTransform::R_Y) .AddComposite(BuiltInComponents->DoubleResult[5], &FIntermediate3DTransform::R_Z) .AddComposite(BuiltInComponents->DoubleResult[6], &FIntermediate3DTransform::S_X) .AddComposite(BuiltInComponents->DoubleResult[7], &FIntermediate3DTransform::S_Y) .AddComposite(BuiltInComponents->DoubleResult[8], &FIntermediate3DTransform::S_Z) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .Commit()
897 Вызывает BuiltInComponents->PropertyRegistry.DefineCompositeProperty(ComponentTransform, TEXT("Call USceneComponent::SetRelativeTransform")) .AddComposite(BuiltInComponents->DoubleResult[0], &FIntermediate3DTransform::T_X) .AddComposite(BuiltInComponents->DoubleResult[1], &FIntermediate3DTransform::T_Y) .AddComposite(BuiltInComponents->DoubleResult[2], &FIntermediate3DTransform::T_Z) .AddComposite(BuiltInComponents->DoubleResult[3], &FIntermediate3DTransform::R_X) .AddComposite(BuiltInComponents->DoubleResult[4], &FIntermediate3DTransform::R_Y) .AddComposite(BuiltInComponents->DoubleResult[5], &FIntermediate3DTransform::R_Z) .AddComposite(BuiltInComponents->DoubleResult[6], &FIntermediate3DTransform::S_X) .AddComposite(BuiltInComponents->DoubleResult[7], &FIntermediate3DTransform::S_Y) .AddComposite(BuiltInComponents->DoubleResult[8], &FIntermediate3DTransform::S_Z) .SetBlenderSystem<UMovieScenePiecewiseDoubleBlenderSystem>() .SetCustomAccessors(&Accessors.ComponentTransform) .Commit(FComponentTransformHandler())
914 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(QuaternionRotationChannel); ++Index)
916   Вызывает ComponentRegistry->Factories.DuplicateChildComponent(QuaternionRotationChannel[Index])
917   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(QuaternionRotationChannel[Index], BuiltInComponents->DoubleResult[Index + 3])
918   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(QuaternionRotationChannel[Index], BuiltInComponents->EvalTime)
923 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(RotatorChannel); ++Index)
925   Вызывает ComponentRegistry->Factories.DuplicateChildComponent(RotatorChannel[Index])
926   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(RotatorChannel[Index], BuiltInComponents->DoubleResult[Index])
927   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(RotatorChannel[Index], BuiltInComponents->EvalTime)
932 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(ConstraintChannel)
933 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(ConstraintChannel, BuiltInComponents->EvalTime)
937 Вызывает ComponentRegistry->Factories.DefineChildComponent(AttachParentBinding, AttachParent)
939 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(AttachParentBinding)
940 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(AttachComponent)
944 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(FloatPerlinNoiseChannel)
945 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(FloatPerlinNoiseChannel, BuiltInComponents->EvalSeconds)
947 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(DoublePerlinNoiseChannel)
948 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(DoublePerlinNoiseChannel, BuiltInComponents->EvalSeconds)
952 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(SkeletalAnimation)
953 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.AnimMixerPoseProducer, Tags.AnimMixerPoseProducer)
957 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.CustomPrimitiveData, Tags.CustomPrimitiveData)
961 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(CameraShake, CameraShakeInstance)
965 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(ActorReferenceChannel)
966 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(ActorReferenceResult)
967 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(ActorReferenceChannel, ActorReferenceResult)
968 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(ActorReferenceChannel, BuiltInComponents->EvalTime)
970 Вызывает InitializeMovieSceneTracksAccessors(this)
```

<a id="sym-1477507"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::~FMovieSceneTracksComponentTypes

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 973 · function

```
UE::MovieScene::FMovieSceneTracksComponentTypes::~FMovieSceneTracksComponentTypes()
```

AST · строки 973–975

```
974 Пустое тело функции.
```

<a id="sym-1477508"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::Destroy

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 977 · function

```
void UE::MovieScene::FMovieSceneTracksComponentTypes::Destroy()
```

AST · строки 977–981

```
979 Вызывает GMovieSceneTracksComponentTypes.Reset()
980 Записывает в GMovieSceneTracksComponentTypesDestroyed значение true
```

<a id="sym-1477509"></a>

## UE::MovieScene::FMovieSceneTracksComponentTypes::Get

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 983 · function

```
FMovieSceneTracksComponentTypes * UE::MovieScene::FMovieSceneTracksComponentTypes::Get()
```

AST · строки 983–991

```
985 Если (!GMovieSceneTracksComponentTypes.IsValid())
987   Вызывает check(!GMovieSceneTracksComponentTypesDestroyed)
988   Вызывает GMovieSceneTracksComponentTypes.Reset(new FMovieSceneTracksComponentTypes)
990 Возвращает GMovieSceneTracksComponentTypes.Get()
```

<a id="sym-1477510"></a>

## FPerlinNoiseParams::FPerlinNoiseParams

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 996 · function

```
FPerlinNoiseParams::FPerlinNoiseParams()
```

AST · строки 996–1001

```
997 Инициализирует — : Frequency(4.0f) , Amplitude(1.0f) , Offset(0)
1000 Пустое тело функции.
```

<a id="sym-1477511"></a>

## FPerlinNoiseParams::FPerlinNoiseParams

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 1003 · function

```
FPerlinNoiseParams::FPerlinNoiseParams(float InFrequency,double InAmplitude)
```

AST · строки 1003–1008

```
1004 Инициализирует — : Frequency(InFrequency) , Amplitude(InAmplitude) , Offset(0)
1007 Пустое тело функции.
```

<a id="sym-1477512"></a>

## FPerlinNoiseParams::RandomizeOffset

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksComponentTypes.cpp, строка 1010 · function

```
void FPerlinNoiseParams::RandomizeOffset(float InMaxOffset)
```

AST · строки 1010–1013

```
1012 Записывает в Offset значение FMath::FRand() * InMaxOffset
```

<a id="sym-1477513"></a>

## UE::MovieScene::GetComponentTransform

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 19 · function

```
FIntermediate3DTransform UE::MovieScene::GetComponentTransform(const UObject * Object)
```

AST · строки 19–24

```
21 Объявляет — const USceneComponent* SceneComponent = CastChecked<const USceneComponent>(Object);
22 Объявляет — FIntermediate3DTransform Result(SceneComponent->GetRelativeLocation(), SceneComponent->GetRelativeRotation(), SceneComponent->GetRelativeScale3D());
23 Возвращает Result
```

<a id="sym-1477514"></a>

## UE::MovieScene::SetComponentTranslationAndRotation

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 26 · function

```
void UE::MovieScene::SetComponentTranslationAndRotation(USceneComponent * SceneComponent,const FIntermediate3DTransform & Transform)
```

AST · строки 26–42

```
31 Объявляет — AActor* Actor = SceneComponent->GetOwner();
32 Объявляет — USceneComponent* RootComponent = Actor ? Actor->GetRootComponent() : nullptr;
33 Объявляет — bool bIsSimulatingPhysics = RootComponent ? RootComponent->IsSimulatingPhysics() : false;
35 Объявляет — FVector Translation = Transform.GetTranslation();
36 Объявляет — FRotator Rotation = Transform.GetRotation();
37 Вызывает SceneComponent->SetRelativeLocationAndRotation(Translation, Rotation, false, nullptr, bIsSimulatingPhysics ? ETeleportType::ResetPhysics : ETeleportType::None)
40 Вызывает SceneComponent->SetRelativeLocation_Direct(Translation)
41 Вызывает SceneComponent->SetRelativeRotation_Direct(Rotation)
```

<a id="sym-1477515"></a>

## UE::MovieScene::SetComponentTransform

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 44 · function

```
void UE::MovieScene::SetComponentTransform(USceneComponent * SceneComponent,const FIntermediate3DTransform & Transform)
```

AST · строки 44–81

```
49 Объявляет — AActor* Actor = SceneComponent->GetOwner();
50 Объявляет — USceneComponent* RootComponent = Actor ? Actor->GetRootComponent() : nullptr;
51 Объявляет — const bool bIsSimulatingPhysics = RootComponent ? RootComponent->IsSimulatingPhysics() : false;
53 Объявляет — FVector Translation = Transform.GetTranslation();
54 Объявляет — FRotator Rotation = Transform.GetRotation();
55 Объявляет — FTransform NewTransform(Rotation, Translation, Transform.GetScale());
56 Если (!NewTransform.IsValid())
58   Ветка препроцессора — #if !NO_LOGGING
59     Если (UE_LOG_ACTIVE(LogMovieScene, Warning))
61       Вызывает UE_LOGF(LogMovieScene, Warning, "SetComponentTransform: Trying to set new transform with bad data: %ls", *NewTransform.ToString())
64   Завершает вызов без значения
67 Объявляет — const bool bFlipped = FMath::Sign(NewTransform.GetDeterminant()) != FMath::Sign(SceneComponent->GetComponentTransform().GetDeterminant());
69 Вызывает SceneComponent->SetRelativeTransform(NewTransform, false, nullptr, bIsSimulatingPhysics ? ETeleportType::ResetPhysics : ETeleportType::None)
72 Вызывает SceneComponent->SetRelativeLocation_Direct(Translation)
73 Вызывает SceneComponent->SetRelativeRotation_Direct(Rotation)
77 Если (bFlipped)
79   Вызывает SceneComponent->MarkRenderStateDirty()
```

<a id="sym-1477516"></a>

## UE::MovieScene::SetComponentTransformAndVelocity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 83 · function

```
void UE::MovieScene::SetComponentTransformAndVelocity(UObject * Object,const FIntermediate3DTransform & InTransform)
```

AST · строки 83–86

```
85 Вызывает UE::MovieScene::FIntermediate3DTransform::ApplyTransformTo(CastChecked<USceneComponent>(Object), InTransform)
```

<a id="sym-1477517"></a>

## UE::MovieScene::GetLightComponentLightColor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 88 · function

```
FIntermediateColor UE::MovieScene::GetLightComponentLightColor(const UObject * Object)
```

AST · строки 88–92

```
90 Объявляет — const ULightComponent* LightComponent = CastChecked<const ULightComponent>(Object);
91 Возвращает FIntermediateColor(LightComponent->GetLightColor())
```

<a id="sym-1477518"></a>

## UE::MovieScene::SetLightComponentLightColor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 94 · function

```
void UE::MovieScene::SetLightComponentLightColor(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 94–104

```
101 Объявляет — const bool bConvertBackToSRgb = true;
102 Объявляет — ULightComponent* LightComponent = CastChecked<ULightComponent>(Object);
103 Вызывает LightComponent->SetLightColor(InColor.GetLinearColor(), bConvertBackToSRgb)
```

<a id="sym-1477519"></a>

## UE::MovieScene::GetLightComponentIntensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 106 · function

```
float UE::MovieScene::GetLightComponentIntensity(const UObject * Object)
```

AST · строки 106–110

```
108 Объявляет — const ULightComponent* LightComponent = CastChecked<const ULightComponent>(Object);
109 Возвращает LightComponent->Intensity
```

<a id="sym-1477520"></a>

## UE::MovieScene::SetLightComponentIntensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 112 · function

```
void UE::MovieScene::SetLightComponentIntensity(UObject * Object,float InIntensity)
```

AST · строки 112–116

```
114 Объявляет — ULightComponent* LightComponent = CastChecked<ULightComponent>(Object);
115 Вызывает LightComponent->SetIntensity(InIntensity)
```

<a id="sym-1477521"></a>

## UE::MovieScene::GetLightComponentVolumetricScatteringIntensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 118 · function

```
float UE::MovieScene::GetLightComponentVolumetricScatteringIntensity(const UObject * Object)
```

AST · строки 118–122

```
120 Объявляет — const ULightComponent* LightComponent = CastChecked<const ULightComponent>(Object);
121 Возвращает LightComponent->VolumetricScatteringIntensity
```

<a id="sym-1477522"></a>

## UE::MovieScene::SetLightComponentVolumetricScatteringIntensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 124 · function

```
void UE::MovieScene::SetLightComponentVolumetricScatteringIntensity(UObject * Object,float InVolumetricScatteringIntensity)
```

AST · строки 124–128

```
126 Объявляет — ULightComponent* LightComponent = CastChecked<ULightComponent>(Object);
127 Вызывает LightComponent->SetVolumetricScatteringIntensity(InVolumetricScatteringIntensity)
```

<a id="sym-1477523"></a>

## UE::MovieScene::GetLightComponentIndirectLightingIntensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 130 · function

```
float UE::MovieScene::GetLightComponentIndirectLightingIntensity(const UObject * Object)
```

AST · строки 130–134

```
132 Объявляет — const ULightComponent* LightComponent = CastChecked<const ULightComponent>(Object);
133 Возвращает LightComponent->IndirectLightingIntensity
```

<a id="sym-1477524"></a>

## UE::MovieScene::SetLightComponentIndirectLightingIntensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 136 · function

```
void UE::MovieScene::SetLightComponentIndirectLightingIntensity(UObject * Object,float InIndirectLightingIntensity)
```

AST · строки 136–140

```
138 Объявляет — ULightComponent* LightComponent = CastChecked<ULightComponent>(Object);
139 Вызывает LightComponent->SetIndirectLightingIntensity(InIndirectLightingIntensity)
```

<a id="sym-1477525"></a>

## UE::MovieScene::GetDirectionalLightComponentLightSourceAngle

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 142 · function

```
float UE::MovieScene::GetDirectionalLightComponentLightSourceAngle(const UObject * Object)
```

AST · строки 142–146

```
144 Объявляет — const UDirectionalLightComponent* DirectionalLightComponent = CastChecked<UDirectionalLightComponent>(Object);
145 Возвращает DirectionalLightComponent->LightSourceAngle
```

<a id="sym-1477526"></a>

## UE::MovieScene::SetDirectionalLightComponentLightSourceAngle

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 148 · function

```
void UE::MovieScene::SetDirectionalLightComponentLightSourceAngle(UObject * Object,float InLightSourceAngle)
```

AST · строки 148–152

```
150 Объявляет — UDirectionalLightComponent* DirectionalLightComponent = CastChecked<UDirectionalLightComponent>(Object);
151 Вызывает DirectionalLightComponent->SetLightSourceAngle(InLightSourceAngle)
```

<a id="sym-1477527"></a>

## UE::MovieScene::GetSkyLightComponentLightColor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 154 · function

```
FIntermediateColor UE::MovieScene::GetSkyLightComponentLightColor(const UObject * Object)
```

AST · строки 154–158

```
156 Объявляет — const USkyLightComponent* SkyLightComponent = CastChecked<const USkyLightComponent>(Object);
157 Возвращает FIntermediateColor(SkyLightComponent->GetLightColor())
```

<a id="sym-1477528"></a>

## UE::MovieScene::SetSkyLightComponentLightColor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 160 · function

```
void UE::MovieScene::SetSkyLightComponentLightColor(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 160–168

```
166 Объявляет — USkyLightComponent* SkyLightComponent = CastChecked<USkyLightComponent>(Object);
167 Вызывает SkyLightComponent->SetLightColor(InColor.GetLinearColor())
```

<a id="sym-1477529"></a>

## UE::MovieScene::GetSkyLightComponentIntensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 170 · function

```
float UE::MovieScene::GetSkyLightComponentIntensity(const UObject * Object)
```

AST · строки 170–174

```
172 Объявляет — const USkyLightComponent* SkyLightComponent = CastChecked<const USkyLightComponent>(Object);
173 Возвращает SkyLightComponent->Intensity
```

<a id="sym-1477530"></a>

## UE::MovieScene::SetSkyLightComponentIntensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 176 · function

```
void UE::MovieScene::SetSkyLightComponentIntensity(UObject * Object,float InIntensity)
```

AST · строки 176–180

```
178 Объявляет — USkyLightComponent* SkyLightComponent = CastChecked<USkyLightComponent>(Object);
179 Вызывает SkyLightComponent->SetIntensity(InIntensity)
```

<a id="sym-1477531"></a>

## UE::MovieScene::GetSkyLightComponentRealtimeCapture

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 182 · function

```
bool UE::MovieScene::GetSkyLightComponentRealtimeCapture(const UObject * Object,FBoolPropertyTraits::FBoolMetaData InMetadata)
```

AST · строки 182–186

```
184 Объявляет — const USkyLightComponent* SkyLightComponent = CastChecked<const USkyLightComponent>(Object);
185 Возвращает SkyLightComponent->bRealTimeCapture
```

<a id="sym-1477532"></a>

## UE::MovieScene::SetSkyLightComponentRealtimeCapture

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 188 · function

```
void UE::MovieScene::SetSkyLightComponentRealtimeCapture(UObject * Object,FBoolPropertyTraits::FBoolMetaData InMetadata,bool bInRealtimeCapture)
```

AST · строки 188–192

```
190 Объявляет — USkyLightComponent* SkyLightComponent = CastChecked<USkyLightComponent>(Object);
191 Вызывает SkyLightComponent->SetRealTimeCapture(bInRealtimeCapture)
```

<a id="sym-1477533"></a>

## UE::MovieScene::GetSkyAtmosphereComponentMieScatteringScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 194 · function

```
float UE::MovieScene::GetSkyAtmosphereComponentMieScatteringScale(const UObject * Object)
```

AST · строки 194–198

```
196 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
197 Возвращает SkyAtmosphereComponent->MieScatteringScale
```

<a id="sym-1477534"></a>

## UE::MovieScene::SetSkyAtmosphereComponentMieScatteringScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 200 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentMieScatteringScale(UObject * Object,float InMieScatteringScale)
```

AST · строки 200–204

```
202 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
203 Вызывает SkyAtmosphereComponent->SetMieScatteringScale(InMieScatteringScale)
```

<a id="sym-1477535"></a>

## UE::MovieScene::GetSkyAtmosphereComponentMieExponentialDistribution

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 206 · function

```
float UE::MovieScene::GetSkyAtmosphereComponentMieExponentialDistribution(const UObject * Object)
```

AST · строки 206–210

```
208 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
209 Возвращает SkyAtmosphereComponent->MieExponentialDistribution
```

<a id="sym-1477536"></a>

## UE::MovieScene::SetSkyAtmosphereComponentMieExponentialDistribution

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 212 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentMieExponentialDistribution(UObject * Object,float InMieExponentialDistribution)
```

AST · строки 212–216

```
214 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
215 Вызывает SkyAtmosphereComponent->SetMieExponentialDistribution(InMieExponentialDistribution)
```

<a id="sym-1477537"></a>

## UE::MovieScene::GetSkyAtmosphereComponentOtherAbsorptionScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 218 · function

```
float UE::MovieScene::GetSkyAtmosphereComponentOtherAbsorptionScale(const UObject * Object)
```

AST · строки 218–222

```
220 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
221 Возвращает SkyAtmosphereComponent->OtherAbsorptionScale
```

<a id="sym-1477538"></a>

## UE::MovieScene::SetSkyAtmosphereComponentOtherAbsorptionScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 224 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentOtherAbsorptionScale(UObject * Object,float InOtherAbsorptionScale)
```

AST · строки 224–228

```
226 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
227 Вызывает SkyAtmosphereComponent->SetOtherAbsorptionScale(InOtherAbsorptionScale)
```

<a id="sym-1477539"></a>

## UE::MovieScene::GetSkyAtmosphereComponentOtherAbsorption

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 230 · function

```
FIntermediateColor UE::MovieScene::GetSkyAtmosphereComponentOtherAbsorption(const UObject * Object)
```

AST · строки 230–234

```
232 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
233 Возвращает FIntermediateColor(SkyAtmosphereComponent->OtherAbsorption)
```

<a id="sym-1477540"></a>

## UE::MovieScene::SetSkyAtmosphereComponentOtherAbsorption

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 236 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentOtherAbsorption(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 236–240

```
238 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
239 Вызывает SkyAtmosphereComponent->SetOtherAbsorption(InColor.GetLinearColor())
```

<a id="sym-1477541"></a>

## UE::MovieScene::GetSkyAtmosphereComponentRayleighScatteringScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 242 · function

```
float UE::MovieScene::GetSkyAtmosphereComponentRayleighScatteringScale(const UObject * Object)
```

AST · строки 242–246

```
244 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
245 Возвращает SkyAtmosphereComponent->RayleighScatteringScale
```

<a id="sym-1477542"></a>

## UE::MovieScene::SetSkyAtmosphereComponentRayleighScatteringScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 248 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentRayleighScatteringScale(UObject * Object,float InRayleighScatteringScale)
```

AST · строки 248–252

```
250 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
251 Вызывает SkyAtmosphereComponent->SetRayleighScatteringScale(InRayleighScatteringScale)
```

<a id="sym-1477543"></a>

## UE::MovieScene::GetSkyAtmosphereComponentRayleighExponentialDistribution

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 254 · function

```
float UE::MovieScene::GetSkyAtmosphereComponentRayleighExponentialDistribution(const UObject * Object)
```

AST · строки 254–258

```
256 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
257 Возвращает SkyAtmosphereComponent->RayleighExponentialDistribution
```

<a id="sym-1477544"></a>

## UE::MovieScene::SetSkyAtmosphereComponentRayleighExponentialDistribution

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 260 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentRayleighExponentialDistribution(UObject * Object,float InRayleighExponentialDistribution)
```

AST · строки 260–264

```
262 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
263 Вызывает SkyAtmosphereComponent->SetRayleighExponentialDistribution(InRayleighExponentialDistribution)
```

<a id="sym-1477545"></a>

## UE::MovieScene::GetSkyAtmosphereComponentAerialPerspectiveViewDistanceScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 266 · function

```
float UE::MovieScene::GetSkyAtmosphereComponentAerialPerspectiveViewDistanceScale(const UObject * Object)
```

AST · строки 266–270

```
268 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
269 Возвращает SkyAtmosphereComponent->AerialPespectiveViewDistanceScale
```

<a id="sym-1477546"></a>

## UE::MovieScene::SetSkyAtmosphereComponentAerialPerspectiveViewDistanceScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 272 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentAerialPerspectiveViewDistanceScale(UObject * Object,float InAerialPerspectiveViewDistanceScale)
```

AST · строки 272–276

```
274 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
275 Вызывает SkyAtmosphereComponent->SetAerialPespectiveViewDistanceScale(InAerialPerspectiveViewDistanceScale)
```

<a id="sym-1477547"></a>

## UE::MovieScene::GetSkyAtmosphereComponentMieAbsorption

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 278 · function

```
FIntermediateColor UE::MovieScene::GetSkyAtmosphereComponentMieAbsorption(const UObject * Object)
```

AST · строки 278–284

```
282 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
283 Возвращает FIntermediateColor(SkyAtmosphereComponent->MieAbsorption)
```

<a id="sym-1477548"></a>

## UE::MovieScene::SetSkyAtmosphereComponentMieAbsorption

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 286 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentMieAbsorption(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 286–292

```
290 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
291 Вызывает SkyAtmosphereComponent->SetMieAbsorption(InColor.GetLinearColor())
```

<a id="sym-1477549"></a>

## UE::MovieScene::GetSkyAtmosphereComponentMieScattering

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 294 · function

```
FIntermediateColor UE::MovieScene::GetSkyAtmosphereComponentMieScattering(const UObject * Object)
```

AST · строки 294–300

```
298 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
299 Возвращает FIntermediateColor(SkyAtmosphereComponent->MieScattering)
```

<a id="sym-1477550"></a>

## UE::MovieScene::SetSkyAtmosphereComponentMieScattering

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 302 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentMieScattering(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 302–308

```
306 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
307 Вызывает SkyAtmosphereComponent->SetMieScattering(InColor.GetLinearColor())
```

<a id="sym-1477551"></a>

## UE::MovieScene::GetSkyAtmosphereComponentRayleighScattering

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 310 · function

```
FIntermediateColor UE::MovieScene::GetSkyAtmosphereComponentRayleighScattering(const UObject * Object)
```

AST · строки 310–316

```
314 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
315 Возвращает FIntermediateColor(SkyAtmosphereComponent->RayleighScattering)
```

<a id="sym-1477552"></a>

## UE::MovieScene::SetSkyAtmosphereComponentRayleighScattering

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 318 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentRayleighScattering(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 318–324

```
322 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
323 Вызывает SkyAtmosphereComponent->SetRayleighScattering(InColor.GetLinearColor())
```

<a id="sym-1477553"></a>

## UE::MovieScene::GetSkyAtmosphereComponentSkyLuminanceFactor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 326 · function

```
FIntermediateColor UE::MovieScene::GetSkyAtmosphereComponentSkyLuminanceFactor(const UObject * Object)
```

AST · строки 326–332

```
330 Объявляет — const USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<const USkyAtmosphereComponent>(Object);
331 Возвращает FIntermediateColor(SkyAtmosphereComponent->SkyLuminanceFactor)
```

<a id="sym-1477554"></a>

## UE::MovieScene::SetSkyAtmosphereComponentSkyLuminanceFactor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 334 · function

```
void UE::MovieScene::SetSkyAtmosphereComponentSkyLuminanceFactor(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 334–340

```
338 Объявляет — USkyAtmosphereComponent* SkyAtmosphereComponent = CastChecked<USkyAtmosphereComponent>(Object);
339 Вызывает SkyAtmosphereComponent->SetSkyLuminanceFactor(InColor.GetLinearColor())
```

<a id="sym-1477555"></a>

## UE::MovieScene::GetMassScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 342 · function

```
float UE::MovieScene::GetMassScale(const UObject * Object)
```

AST · строки 342–346

```
344 Объявляет — const UPrimitiveComponent* PrimitiveComponent = CastChecked<const UPrimitiveComponent>(Object);
345 Возвращает PrimitiveComponent->GetMassScale()
```

<a id="sym-1477556"></a>

## UE::MovieScene::SetMassScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 348 · function

```
void UE::MovieScene::SetMassScale(UObject * Object,float InMassScale)
```

AST · строки 348–352

```
350 Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Object);
351 Вызывает PrimitiveComponent->SetMassScale(NAME_None, InMassScale)
```

<a id="sym-1477557"></a>

## UE::MovieScene::GetLightingChannel0

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 354 · function

```
bool UE::MovieScene::GetLightingChannel0(const UObject * Object,FBoolPropertyTraits::FBoolMetaData InMetadata)
```

AST · строки 354–368

```
356 Если (Object->IsA<ULightComponent>())
358   Объявляет — const ULightComponent* LightComponent = CastChecked<const ULightComponent>(Object);
359   Возвращает LightComponent->LightingChannels.bChannel0
361 Иначе
361   Если (Object->IsA<UPrimitiveComponent>())
363     Объявляет — const UPrimitiveComponent* PrimitiveComponent = CastChecked<const UPrimitiveComponent>(Object);
364     Возвращает PrimitiveComponent->LightingChannels.bChannel0
366 Вызывает ensureMsgf(false, TEXT("GetLightingChannel0 with unknown object %s"), *GetNameSafe(Object))
367 Возвращает false
```

<a id="sym-1477558"></a>

## UE::MovieScene::SetLightingChannel0

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 370 · function

```
void UE::MovieScene::SetLightingChannel0(UObject * Object,FBoolPropertyTraits::FBoolMetaData InMetadata,bool bInLightingChannel0)
```

AST · строки 370–385

```
372 Если (Object->IsA<ULightComponent>())
374   Объявляет — ULightComponent* LightComponent = CastChecked<ULightComponent>(Object);
375   Вызывает LightComponent->SetLightingChannels(bInLightingChannel0, LightComponent->LightingChannels.bChannel1, LightComponent->LightingChannels.bChannel2)
376   Завершает вызов без значения
378 Иначе
378   Если (Object->IsA<UPrimitiveComponent>())
380     Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Object);
381     Вызывает PrimitiveComponent->SetLightingChannels(bInLightingChannel0, PrimitiveComponent->LightingChannels.bChannel1, PrimitiveComponent->LightingChannels.bChannel2)
382     Завершает вызов без значения
384 Вызывает ensureMsgf(false, TEXT("SetLightingChannel0 with unknown object %s"), *GetNameSafe(Object))
```

<a id="sym-1477559"></a>

## UE::MovieScene::GetLightingChannel1

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 387 · function

```
bool UE::MovieScene::GetLightingChannel1(const UObject * Object,FBoolPropertyTraits::FBoolMetaData InMetadata)
```

AST · строки 387–401

```
389 Если (Object->IsA<ULightComponent>())
391   Объявляет — const ULightComponent* LightComponent = CastChecked<const ULightComponent>(Object);
392   Возвращает LightComponent->LightingChannels.bChannel1
394 Иначе
394   Если (Object->IsA<UPrimitiveComponent>())
396     Объявляет — const UPrimitiveComponent* PrimitiveComponent = CastChecked<const UPrimitiveComponent>(Object);
397     Возвращает PrimitiveComponent->LightingChannels.bChannel1
399 Вызывает ensureMsgf(false, TEXT("GetLightingChannel1 with unknown object %s"), *GetNameSafe(Object))
400 Возвращает false
```

<a id="sym-1477560"></a>

## UE::MovieScene::SetLightingChannel1

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 403 · function

```
void UE::MovieScene::SetLightingChannel1(UObject * Object,FBoolPropertyTraits::FBoolMetaData InMetadata,bool bInLightingChannel1)
```

AST · строки 403–418

```
405 Если (Object->IsA<ULightComponent>())
407   Объявляет — ULightComponent* LightComponent = CastChecked<ULightComponent>(Object);
408   Вызывает LightComponent->SetLightingChannels(LightComponent->LightingChannels.bChannel0, bInLightingChannel1, LightComponent->LightingChannels.bChannel2)
409   Завершает вызов без значения
411 Иначе
411   Если (Object->IsA<UPrimitiveComponent>())
413     Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Object);
414     Вызывает PrimitiveComponent->SetLightingChannels(PrimitiveComponent->LightingChannels.bChannel0, bInLightingChannel1, PrimitiveComponent->LightingChannels.bChannel2)
415     Завершает вызов без значения
417 Вызывает ensureMsgf(false, TEXT("SetLightingChannel1 with unknown object %s"), *GetNameSafe(Object))
```

<a id="sym-1477561"></a>

## UE::MovieScene::GetLightingChannel2

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 420 · function

```
bool UE::MovieScene::GetLightingChannel2(const UObject * Object,FBoolPropertyTraits::FBoolMetaData InMetadata)
```

AST · строки 420–434

```
422 Если (Object->IsA<ULightComponent>())
424   Объявляет — const ULightComponent* LightComponent = CastChecked<const ULightComponent>(Object);
425   Возвращает LightComponent->LightingChannels.bChannel2
427 Иначе
427   Если (Object->IsA<UPrimitiveComponent>())
429     Объявляет — const UPrimitiveComponent* PrimitiveComponent = CastChecked<const UPrimitiveComponent>(Object);
430     Возвращает PrimitiveComponent->LightingChannels.bChannel2
432 Вызывает ensureMsgf(false, TEXT("GetLightingChannel2 with unknown object %s"), *GetNameSafe(Object))
433 Возвращает false
```

<a id="sym-1477562"></a>

## UE::MovieScene::SetLightingChannel2

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 436 · function

```
void UE::MovieScene::SetLightingChannel2(UObject * Object,FBoolPropertyTraits::FBoolMetaData InMetadata,bool bInLightingChannel2)
```

AST · строки 436–451

```
438 Если (Object->IsA<ULightComponent>())
440   Объявляет — ULightComponent* LightComponent = CastChecked<ULightComponent>(Object);
441   Вызывает LightComponent->SetLightingChannels(LightComponent->LightingChannels.bChannel0, LightComponent->LightingChannels.bChannel1, bInLightingChannel2)
442   Завершает вызов без значения
444 Иначе
444   Если (Object->IsA<UPrimitiveComponent>())
446     Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Object);
447     Вызывает PrimitiveComponent->SetLightingChannels(PrimitiveComponent->LightingChannels.bChannel0, PrimitiveComponent->LightingChannels.bChannel1, bInLightingChannel2)
448     Завершает вызов без значения
450 Вызывает ensureMsgf(false, TEXT("SetLightingChannel2 with unknown object %s"), *GetNameSafe(Object))
```

<a id="sym-1477563"></a>

## UE::MovieScene::GetExponentialHeightFogComponentFogDensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 453 · function

```
float UE::MovieScene::GetExponentialHeightFogComponentFogDensity(const UObject * Object)
```

AST · строки 453–457

```
455 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
456 Возвращает ExponentialHeightFogComponent->FogDensity
```

<a id="sym-1477564"></a>

## UE::MovieScene::SetExponentialHeightFogComponentFogDensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 459 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentFogDensity(UObject * Object,float InFogDensity)
```

AST · строки 459–463

```
461 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
462 Вызывает ExponentialHeightFogComponent->SetFogDensity(InFogDensity)
```

<a id="sym-1477565"></a>

## UE::MovieScene::GetExponentialHeightFogComponentFogHeightFalloff

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 465 · function

```
float UE::MovieScene::GetExponentialHeightFogComponentFogHeightFalloff(const UObject * Object)
```

AST · строки 465–469

```
467 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
468 Возвращает ExponentialHeightFogComponent->FogHeightFalloff
```

<a id="sym-1477566"></a>

## UE::MovieScene::SetExponentialHeightFogComponentFogHeightFalloff

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 471 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentFogHeightFalloff(UObject * Object,float InFogHeightFalloff)
```

AST · строки 471–475

```
473 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
474 Вызывает ExponentialHeightFogComponent->SetFogHeightFalloff(InFogHeightFalloff)
```

<a id="sym-1477567"></a>

## UE::MovieScene::GetExponentialHeightFogComponentFogMaxOpacity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 477 · function

```
float UE::MovieScene::GetExponentialHeightFogComponentFogMaxOpacity(const UObject * Object)
```

AST · строки 477–481

```
479 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
480 Возвращает ExponentialHeightFogComponent->FogMaxOpacity
```

<a id="sym-1477568"></a>

## UE::MovieScene::SetExponentialHeightFogComponentFogMaxOpacity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 483 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentFogMaxOpacity(UObject * Object,float InFogMaxOpacity)
```

AST · строки 483–487

```
485 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
486 Вызывает ExponentialHeightFogComponent->SetFogMaxOpacity(InFogMaxOpacity)
```

<a id="sym-1477569"></a>

## UE::MovieScene::GetExponentialHeightFogComponentDirectionalInscatteringExponent

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 489 · function

```
float UE::MovieScene::GetExponentialHeightFogComponentDirectionalInscatteringExponent(const UObject * Object)
```

AST · строки 489–493

```
491 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
492 Возвращает ExponentialHeightFogComponent->DirectionalInscatteringExponent
```

<a id="sym-1477570"></a>

## UE::MovieScene::SetExponentialHeightFogComponentDirectionalInscatteringExponent

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 495 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentDirectionalInscatteringExponent(UObject * Object,float InDirectionalInscatteringExponent)
```

AST · строки 495–499

```
497 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
498 Вызывает ExponentialHeightFogComponent->SetDirectionalInscatteringExponent(InDirectionalInscatteringExponent)
```

<a id="sym-1477571"></a>

## UE::MovieScene::GetExponentialHeightFogComponentStartDistance

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 501 · function

```
float UE::MovieScene::GetExponentialHeightFogComponentStartDistance(const UObject * Object)
```

AST · строки 501–505

```
503 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
504 Возвращает ExponentialHeightFogComponent->StartDistance
```

<a id="sym-1477572"></a>

## UE::MovieScene::SetExponentialHeightFogComponentStartDistance

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 507 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentStartDistance(UObject * Object,float InStartDistance)
```

AST · строки 507–511

```
509 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
510 Вызывает ExponentialHeightFogComponent->SetStartDistance(InStartDistance)
```

<a id="sym-1477573"></a>

## UE::MovieScene::GetExponentialHeightFogComponentVolumetricFogExtinctionScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 513 · function

```
float UE::MovieScene::GetExponentialHeightFogComponentVolumetricFogExtinctionScale(const UObject * Object)
```

AST · строки 513–517

```
515 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
516 Возвращает ExponentialHeightFogComponent->VolumetricFogExtinctionScale
```

<a id="sym-1477574"></a>

## UE::MovieScene::SetExponentialHeightFogComponentVolumetricFogExtinctionScale

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 519 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentVolumetricFogExtinctionScale(UObject * Object,float InVolumetricFogExtinctionScale)
```

AST · строки 519–523

```
521 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
522 Вызывает ExponentialHeightFogComponent->SetVolumetricFogExtinctionScale(InVolumetricFogExtinctionScale)
```

<a id="sym-1477575"></a>

## UE::MovieScene::GetExponentialHeightFogComponentVolumetricFogStartDistance

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 525 · function

```
float UE::MovieScene::GetExponentialHeightFogComponentVolumetricFogStartDistance(const UObject * Object)
```

AST · строки 525–529

```
527 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
528 Возвращает ExponentialHeightFogComponent->VolumetricFogStartDistance
```

<a id="sym-1477576"></a>

## UE::MovieScene::SetExponentialHeightFogComponentVolumetricFogStartDistance

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 531 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentVolumetricFogStartDistance(UObject * Object,float InVolumetricFogStartDistance)
```

AST · строки 531–535

```
533 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
534 Вызывает ExponentialHeightFogComponent->SetVolumetricFogStartDistance(InVolumetricFogStartDistance)
```

<a id="sym-1477577"></a>

## UE::MovieScene::GetExponentialHeightFogComponentVolumetricFogNearFadeInDistance

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 537 · function

```
float UE::MovieScene::GetExponentialHeightFogComponentVolumetricFogNearFadeInDistance(const UObject * Object)
```

AST · строки 537–541

```
539 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
540 Возвращает ExponentialHeightFogComponent->VolumetricFogNearFadeInDistance
```

<a id="sym-1477578"></a>

## UE::MovieScene::SetExponentialHeightFogComponentVolumetricFogNearFadeInDistance

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 543 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentVolumetricFogNearFadeInDistance(UObject * Object,float InVolumetricFogNearFadeInDistance)
```

AST · строки 543–547

```
545 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
546 Вызывает ExponentialHeightFogComponent->SetVolumetricFogNearFadeInDistance(InVolumetricFogNearFadeInDistance)
```

<a id="sym-1477579"></a>

## UE::MovieScene::GetExponentialHeightFogComponentDirectionalInscatteringColor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 549 · function

```
FIntermediateColor UE::MovieScene::GetExponentialHeightFogComponentDirectionalInscatteringColor(const UObject * Object)
```

AST · строки 549–553

```
551 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
552 Возвращает FIntermediateColor(ExponentialHeightFogComponent->DirectionalInscatteringLuminance)
```

<a id="sym-1477580"></a>

## UE::MovieScene::SetExponentialHeightFogComponentDirectionalInscatteringColor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 555 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentDirectionalInscatteringColor(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 555–559

```
557 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
558 Вызывает ExponentialHeightFogComponent->SetDirectionalInscatteringColor(InColor.GetLinearColor())
```

<a id="sym-1477581"></a>

## UE::MovieScene::GetExponentialHeightFogComponentFogInscatteringColor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 561 · function

```
FIntermediateColor UE::MovieScene::GetExponentialHeightFogComponentFogInscatteringColor(const UObject * Object)
```

AST · строки 561–565

```
563 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
564 Возвращает FIntermediateColor(ExponentialHeightFogComponent->FogInscatteringLuminance)
```

<a id="sym-1477582"></a>

## UE::MovieScene::SetExponentialHeightFogComponentFogInscatteringColor

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 567 · function

```
void UE::MovieScene::SetExponentialHeightFogComponentFogInscatteringColor(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 567–571

```
569 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
570 Вызывает ExponentialHeightFogComponent->SetFogInscatteringColor(InColor.GetLinearColor())
```

<a id="sym-1477583"></a>

## UE::MovieScene::GetExponentialHeightFogVolumetricFogAlbedo

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 573 · function

```
FIntermediateColor UE::MovieScene::GetExponentialHeightFogVolumetricFogAlbedo(const UObject * Object)
```

AST · строки 573–579

```
577 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
578 Возвращает FIntermediateColor(ExponentialHeightFogComponent->VolumetricFogAlbedo)
```

<a id="sym-1477584"></a>

## UE::MovieScene::SetExponentialHeightFogVolumetricFogAlbedo

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 581 · function

```
void UE::MovieScene::SetExponentialHeightFogVolumetricFogAlbedo(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 581–587

```
585 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
586 Вызывает ExponentialHeightFogComponent->SetVolumetricFogAlbedo(InColor.GetColor())
```

<a id="sym-1477585"></a>

## UE::MovieScene::GetSecondFogDataFogDensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 589 · function

```
float UE::MovieScene::GetSecondFogDataFogDensity(const UObject * Object)
```

AST · строки 589–593

```
591 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
592 Возвращает ExponentialHeightFogComponent->SecondFogData.FogDensity
```

<a id="sym-1477586"></a>

## UE::MovieScene::SetSecondFogDataFogDensity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 595 · function

```
void UE::MovieScene::SetSecondFogDataFogDensity(UObject * Object,float InFogDensity)
```

AST · строки 595–599

```
597 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
598 Вызывает ExponentialHeightFogComponent->SetSecondFogDensity(InFogDensity)
```

<a id="sym-1477587"></a>

## UE::MovieScene::GetSecondFogDataFogHeightFalloff

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 601 · function

```
float UE::MovieScene::GetSecondFogDataFogHeightFalloff(const UObject * Object)
```

AST · строки 601–605

```
603 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
604 Возвращает ExponentialHeightFogComponent->SecondFogData.FogHeightFalloff
```

<a id="sym-1477588"></a>

## UE::MovieScene::SetSecondFogDataFogHeightFalloff

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 607 · function

```
void UE::MovieScene::SetSecondFogDataFogHeightFalloff(UObject * Object,float InFogHeightFalloff)
```

AST · строки 607–611

```
609 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
610 Вызывает ExponentialHeightFogComponent->SetSecondFogHeightFalloff(InFogHeightFalloff)
```

<a id="sym-1477589"></a>

## UE::MovieScene::GetSecondFogDataFogHeightOffset

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 613 · function

```
float UE::MovieScene::GetSecondFogDataFogHeightOffset(const UObject * Object)
```

AST · строки 613–617

```
615 Объявляет — const UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<const UExponentialHeightFogComponent>(Object);
616 Возвращает ExponentialHeightFogComponent->SecondFogData.FogHeightOffset
```

<a id="sym-1477590"></a>

## UE::MovieScene::SetSecondFogDataFogHeightOffset

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 619 · function

```
void UE::MovieScene::SetSecondFogDataFogHeightOffset(UObject * Object,float InFogHeightOffset)
```

AST · строки 619–623

```
621 Объявляет — UExponentialHeightFogComponent* ExponentialHeightFogComponent = CastChecked<UExponentialHeightFogComponent>(Object);
622 Вызывает ExponentialHeightFogComponent->SetSecondFogHeightOffset(InFogHeightOffset)
```

<a id="sym-1477591"></a>

## UE::MovieScene::GetLocalFogVolumeComponentRadialFogExtinction

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 625 · function

```
float UE::MovieScene::GetLocalFogVolumeComponentRadialFogExtinction(const UObject * Object)
```

AST · строки 625–629

```
627 Объявляет — const ULocalFogVolumeComponent* LocalFogVolumeComponent = CastChecked<ULocalFogVolumeComponent>(Object);
628 Возвращает LocalFogVolumeComponent->RadialFogExtinction
```

<a id="sym-1477592"></a>

## UE::MovieScene::SetLocalFogVolumeComponentRadialFogExtinction

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 631 · function

```
void UE::MovieScene::SetLocalFogVolumeComponentRadialFogExtinction(UObject * Object,float InRadialFogExtinction)
```

AST · строки 631–635

```
633 Объявляет — ULocalFogVolumeComponent* LocalFogVolumeComponent = CastChecked<ULocalFogVolumeComponent>(Object);
634 Вызывает LocalFogVolumeComponent->SetRadialFogExtinction(InRadialFogExtinction)
```

<a id="sym-1477593"></a>

## UE::MovieScene::GetLocalFogVolumeComponentFogAlbedo

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 637 · function

```
FIntermediateColor UE::MovieScene::GetLocalFogVolumeComponentFogAlbedo(const UObject * Object)
```

AST · строки 637–641

```
639 Объявляет — const ULocalFogVolumeComponent* LocalFogVolumeComponent = CastChecked<ULocalFogVolumeComponent>(Object);
640 Возвращает FIntermediateColor(LocalFogVolumeComponent->FogAlbedo)
```

<a id="sym-1477594"></a>

## UE::MovieScene::SetLocalFogVolumeComponentFogAlbedo

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 643 · function

```
void UE::MovieScene::SetLocalFogVolumeComponentFogAlbedo(UObject * Object,const FIntermediateColor & InColor)
```

AST · строки 643–647

```
645 Объявляет — ULocalFogVolumeComponent* LocalFogVolumeComponent = CastChecked<ULocalFogVolumeComponent>(Object);
646 Вызывает LocalFogVolumeComponent->SetFogAlbedo(InColor.GetLinearColor())
```

<a id="sym-1477595"></a>

## UE::MovieScene::GetSkeletalMeshAsset

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 649 · function

```
FObjectComponent UE::MovieScene::GetSkeletalMeshAsset(const UObject * Object,FObjectPropertyTraits::FObjectMetadata ObjectMetadata)
```

AST · строки 649–653

```
651 Объявляет — const USkeletalMeshComponent* SkeletalMeshComponent = CastChecked<const USkeletalMeshComponent>(Object);
652 Возвращает FObjectComponent::Strong(SkeletalMeshComponent->GetSkeletalMeshAsset())
```

<a id="sym-1477596"></a>

## UE::MovieScene::SetSkeletalMeshAsset

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 655 · function

```
void UE::MovieScene::SetSkeletalMeshAsset(UObject * Object,FObjectPropertyTraits::FObjectMetadata ObjectMetadata,const FObjectComponent & InSkeletalMeshAsset)
```

AST · строки 655–659

```
657 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = CastChecked<USkeletalMeshComponent>(Object);
658 Вызывает SkeletalMeshComponent->SetSkeletalMeshAsset(Cast<USkeletalMesh>(InSkeletalMeshAsset.GetObject()))
```

<a id="sym-1477597"></a>

## UE::MovieScene::GetSkeletalMesh_DEPRECATED

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 661 · function

```
FObjectComponent UE::MovieScene::GetSkeletalMesh_DEPRECATED(const UObject * Object,FObjectPropertyTraits::FObjectMetadata ObjectMetadata)
```

AST с фрагментами · строки 661–667

```
663 Объявляет — const USkinnedMeshComponent* SkinnedMeshComponent = CastChecked<const USkinnedMeshComponent>(Object);
664 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FObjectComponent::Strong(SkinnedMeshComponent->GetSkeletalMesh_DEPRECATED());
666 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1477598"></a>

## UE::MovieScene::SetSkeletalMesh_DEPRECATED

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 669 · function

```
void UE::MovieScene::SetSkeletalMesh_DEPRECATED(UObject * Object,FObjectPropertyTraits::FObjectMetadata ObjectMetadata,const FObjectComponent & InSkeletalMeshAsset)
```

AST с фрагментами · строки 669–675

```
671 Объявляет — USkinnedMeshComponent* SkinnedMeshComponent = CastChecked<USkinnedMeshComponent>(Object);
672 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SkinnedMeshComponent->SetSkeletalMesh_DEPRECATED(Cast<USkeletalMesh>(InSkeletalMeshAsset.GetObject()));
674 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1477599"></a>

## UE::MovieScene::InitializeMovieSceneTracksAccessors

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.cpp, строка 677 · function

```
void UE::MovieScene::InitializeMovieSceneTracksAccessors(FMovieSceneTracksComponentTypes * TracksComponents)
```

AST · строки 677–850

```
682 Вызывает TracksComponents->Accessors.Color.Add( ULightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(ULightComponent, LightColor), GetLightComponentLightColor, SetLightComponentLightColor)
686 Вызывает TracksComponents->Accessors.Float.Add( ULightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(ULightComponent, Intensity), GetLightComponentIntensity, SetLightComponentIntensity)
690 Вызывает TracksComponents->Accessors.Float.Add( ULightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(ULightComponent, VolumetricScatteringIntensity), GetLightComponentVolumetricScatteringIntensity, SetLightComponentVolumetricScatteringIntensity)
694 Вызывает TracksComponents->Accessors.Float.Add( ULightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(ULightComponent, IndirectLightingIntensity), GetLightComponentIndirectLightingIntensity, SetLightComponentIndirectLightingIntensity)
698 Объявляет — const FString LightingChannel0Path = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightingChannels), GET_MEMBER_NAME_STRING_CHECKED(FLightingChannels, bChannel0));
699 Вызывает TracksComponents->Accessors.Bool.Add( ULightComponent::StaticClass(), *LightingChannel0Path, GetLightingChannel0, SetLightingChannel0)
703 Объявляет — const FString LightingChannel1Path = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightingChannels), GET_MEMBER_NAME_STRING_CHECKED(FLightingChannels, bChannel1));
704 Вызывает TracksComponents->Accessors.Bool.Add( ULightComponent::StaticClass(), *LightingChannel1Path, GetLightingChannel1, SetLightingChannel1)
708 Объявляет — const FString LightingChannel2Path = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(ULightComponent, LightingChannels), GET_MEMBER_NAME_STRING_CHECKED(FLightingChannels, bChannel2));
709 Вызывает TracksComponents->Accessors.Bool.Add( ULightComponent::StaticClass(), *LightingChannel2Path, GetLightingChannel2, SetLightingChannel2)
714 Вызывает TracksComponents->Accessors.Float.Add( UDirectionalLightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UDirectionalLightComponent, LightSourceAngle), GetDirectionalLightComponentLightSourceAngle, SetDirectionalLightComponentLightSourceAngle)
719 Вызывает TracksComponents->Accessors.Color.Add( USkyLightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyLightComponent, LightColor), GetSkyLightComponentLightColor, SetSkyLightComponentLightColor)
722 Вызывает TracksComponents->Accessors.Float.Add( USkyLightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyLightComponent, Intensity), GetSkyLightComponentIntensity, SetSkyLightComponentIntensity)
725 Вызывает TracksComponents->Accessors.Bool.Add( USkyLightComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyLightComponent, bRealTimeCapture), GetSkyLightComponentRealtimeCapture, SetSkyLightComponentRealtimeCapture)
730 Вызывает TracksComponents->Accessors.Float.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, MieScatteringScale), GetSkyAtmosphereComponentMieScatteringScale, SetSkyAtmosphereComponentMieScatteringScale)
733 Вызывает TracksComponents->Accessors.Float.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, MieExponentialDistribution), GetSkyAtmosphereComponentMieExponentialDistribution, SetSkyAtmosphereComponentMieExponentialDistribution)
736 Вызывает TracksComponents->Accessors.Float.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, OtherAbsorptionScale), GetSkyAtmosphereComponentOtherAbsorptionScale, SetSkyAtmosphereComponentOtherAbsorptionScale)
739 Вызывает TracksComponents->Accessors.Float.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, RayleighExponentialDistribution), GetSkyAtmosphereComponentRayleighExponentialDistribution, SetSkyAtmosphereComponentRayleighExponentialDistribution)
742 Вызывает TracksComponents->Accessors.Float.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, RayleighScatteringScale), GetSkyAtmosphereComponentRayleighScatteringScale, SetSkyAtmosphereComponentRayleighScatteringScale)
745 Вызывает TracksComponents->Accessors.Float.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, AerialPespectiveViewDistanceScale), GetSkyAtmosphereComponentAerialPerspectiveViewDistanceScale, SetSkyAtmosphereComponentAerialPerspectiveViewDistanceScale)
748 Вызывает TracksComponents->Accessors.Color.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, MieAbsorption), GetSkyAtmosphereComponentMieAbsorption, SetSkyAtmosphereComponentMieAbsorption)
751 Вызывает TracksComponents->Accessors.Color.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, MieScattering), GetSkyAtmosphereComponentMieScattering, SetSkyAtmosphereComponentMieScattering)
754 Вызывает TracksComponents->Accessors.Color.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, OtherAbsorption), GetSkyAtmosphereComponentOtherAbsorption, SetSkyAtmosphereComponentOtherAbsorption)
757 Вызывает TracksComponents->Accessors.Color.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, RayleighScattering), GetSkyAtmosphereComponentRayleighScattering, SetSkyAtmosphereComponentRayleighScattering)
760 Вызывает TracksComponents->Accessors.Color.Add( USkyAtmosphereComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(USkyAtmosphereComponent, SkyLuminanceFactor), GetSkyAtmosphereComponentSkyLuminanceFactor, SetSkyAtmosphereComponentSkyLuminanceFactor)
765 Объявляет — const FString MassScalePath = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UPrimitiveComponent, BodyInstance), GET_MEMBER_NAME_STRING_CHECKED(FBodyInstance, MassScale));
766 Вызывает TracksComponents->Accessors.Float.Add( UPrimitiveComponent::StaticClass(), *MassScalePath, GetMassScale, SetMassScale)
770 Объявляет — const FString PrimitiveLightingChannel0Path = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UPrimitiveComponent, LightingChannels), GET_MEMBER_NAME_STRING_CHECKED(FLightingChannels, bChannel0));
771 Вызывает TracksComponents->Accessors.Bool.Add( UPrimitiveComponent::StaticClass(), *PrimitiveLightingChannel0Path, GetLightingChannel0, SetLightingChannel0)
775 Объявляет — const FString PrimitiveLightingChannel1Path = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UPrimitiveComponent, LightingChannels), GET_MEMBER_NAME_STRING_CHECKED(FLightingChannels, bChannel1));
776 Вызывает TracksComponents->Accessors.Bool.Add( UPrimitiveComponent::StaticClass(), *PrimitiveLightingChannel1Path, GetLightingChannel1, SetLightingChannel1)
780 Объявляет — const FString PrimitiveLightingChannel2Path = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UPrimitiveComponent, LightingChannels), GET_MEMBER_NAME_STRING_CHECKED(FLightingChannels, bChannel2));
781 Вызывает TracksComponents->Accessors.Bool.Add( UPrimitiveComponent::StaticClass(), *PrimitiveLightingChannel2Path, GetLightingChannel2, SetLightingChannel2)
786 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, FogDensity), GetExponentialHeightFogComponentFogDensity, SetExponentialHeightFogComponentFogDensity)
789 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, FogHeightFalloff), GetExponentialHeightFogComponentFogHeightFalloff, SetExponentialHeightFogComponentFogHeightFalloff)
792 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, DirectionalInscatteringExponent), GetExponentialHeightFogComponentDirectionalInscatteringExponent, SetExponentialHeightFogComponentDirectionalInscatteringExponent)
795 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, StartDistance), GetExponentialHeightFogComponentStartDistance, SetExponentialHeightFogComponentStartDistance)
798 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, VolumetricFogStartDistance), GetExponentialHeightFogComponentVolumetricFogStartDistance, SetExponentialHeightFogComponentVolumetricFogStartDistance)
801 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, VolumetricFogNearFadeInDistance), GetExponentialHeightFogComponentVolumetricFogNearFadeInDistance, SetExponentialHeightFogComponentVolumetricFogNearFadeInDistance)
804 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, VolumetricFogExtinctionScale), GetExponentialHeightFogComponentVolumetricFogExtinctionScale, SetExponentialHeightFogComponentVolumetricFogExtinctionScale)
807 Вызывает TracksComponents->Accessors.Color.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, DirectionalInscatteringLuminance), GetExponentialHeightFogComponentDirectionalInscatteringColor, SetExponentialHeightFogComponentDirectionalInscatteringColor)
810 Вызывает TracksComponents->Accessors.Color.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, FogInscatteringLuminance), GetExponentialHeightFogComponentFogInscatteringColor, SetExponentialHeightFogComponentFogInscatteringColor)
813 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, FogMaxOpacity), GetExponentialHeightFogComponentFogMaxOpacity, SetExponentialHeightFogComponentFogMaxOpacity)
816 Вызывает TracksComponents->Accessors.Color.Add( UExponentialHeightFogComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UExponentialHeightFogComponent, VolumetricFogAlbedo), GetExponentialHeightFogVolumetricFogAlbedo, SetExponentialHeightFogVolumetricFogAlbedo)
819 Объявляет — const FString SecondFogDataFogDensityPath = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UExponentialHeightFogComponent, SecondFogData), GET_MEMBER_NAME_STRING_CHECKED(FExponentialHeightFogData, FogDensity));
820 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), *SecondFogDataFogDensityPath, GetSecondFogDataFogDensity, SetSecondFogDataFogDensity)
823 Объявляет — const FString SecondFogDataFogHeightFalloffPath = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UExponentialHeightFogComponent, SecondFogData), GET_MEMBER_NAME_STRING_CHECKED(FExponentialHeightFogData, FogHeightFalloff));
824 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), *SecondFogDataFogHeightFalloffPath, GetSecondFogDataFogHeightFalloff, SetSecondFogDataFogHeightFalloff)
827 Объявляет — const FString SecondFogDataFogHeightOffsetPath = FString::Printf(TEXT("%s.%s"), GET_MEMBER_NAME_STRING_CHECKED(UExponentialHeightFogComponent, SecondFogData), GET_MEMBER_NAME_STRING_CHECKED(FExponentialHeightFogData, FogHeightOffset));
828 Вызывает TracksComponents->Accessors.Float.Add( UExponentialHeightFogComponent::StaticClass(), *SecondFogDataFogHeightOffsetPath, GetSecondFogDataFogHeightOffset, SetSecondFogDataFogHeightOffset)
833 Вызывает TracksComponents->Accessors.Float.Add( ULocalFogVolumeComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(ULocalFogVolumeComponent, RadialFogExtinction), GetLocalFogVolumeComponentRadialFogExtinction, SetLocalFogVolumeComponentRadialFogExtinction)
836 Вызывает TracksComponents->Accessors.Color.Add( ULocalFogVolumeComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(ULocalFogVolumeComponent, FogAlbedo), GetLocalFogVolumeComponentFogAlbedo, SetLocalFogVolumeComponentFogAlbedo)
841 Вызывает TracksComponents->Accessors.ComponentTransform.Add(USceneComponent::StaticClass(), "Transform", &GetComponentTransform, &SetComponentTransformAndVelocity)
844 Вызывает TracksComponents->Accessors.Object.Add(USkeletalMeshComponent::StaticClass(), "SkeletalMeshAsset", &GetSkeletalMeshAsset, &SetSkeletalMeshAsset, { USkeletalMeshComponent::StaticClass(), true })
847 Вызывает TracksComponents->Accessors.Object.Add(USkinnedMeshComponent::StaticClass(), "SkeletalMesh", &GetSkeletalMesh_DEPRECATED, &SetSkeletalMesh_DEPRECATED, { USkinnedMeshComponent::StaticClass() , true})
```

<a id="sym-1477600"></a>

## UE::MovieScene::InitializeMovieSceneTracksAccessors

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.h, строка 16 · prototype

```
void UE::MovieScene::InitializeMovieSceneTracksAccessors(FMovieSceneTracksComponentTypes * TracksComponents)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477599)

<a id="sym-1477601"></a>

## UE::MovieScene::GetComponentTransform

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.h, строка 18 · prototype

```
FIntermediate3DTransform UE::MovieScene::GetComponentTransform(const UObject * Object)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477513)

<a id="sym-1477602"></a>

## UE::MovieScene::SetComponentTranslationAndRotation

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.h, строка 19 · prototype

```
void UE::MovieScene::SetComponentTranslationAndRotation(USceneComponent * SceneComponent,const FIntermediate3DTransform & Transform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477514)

<a id="sym-1477603"></a>

## UE::MovieScene::SetComponentTransform

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.h, строка 20 · prototype

```
void UE::MovieScene::SetComponentTransform(USceneComponent * SceneComponent,const FIntermediate3DTransform & Transform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477515)

<a id="sym-1477604"></a>

## UE::MovieScene::SetComponentTransformAndVelocity

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksCustomAccessors.h, строка 21 · prototype

```
void UE::MovieScene::SetComponentTransformAndVelocity(UObject * Object,const FIntermediate3DTransform & InTransform)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477516)

<a id="sym-1477605"></a>

## DEFINE_STAT

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksModule.cpp, строка 15 · prototype

```
DEFINE_STAT(MovieSceneEval_ReinitializeBoundMaterials)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1477606"></a>

## FMovieSceneTracksModule::StartupModule

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksModule.cpp, строка 24 · function

```
void FMovieSceneTracksModule::StartupModule()
```

AST · строки 24–41

```
26 Объявляет — IMovieSceneModule& MovieSceneModule = IMovieSceneModule::Get();
28 Вызывает MovieSceneModule.RegisterEvaluationGroupParameters( IMovieSceneTracksModule::GetEvaluationGroupName(EBuiltInEvaluationGroup::PreEvaluation), FMovieSceneEvaluationGroupParameters(0x8FFF))
32 Вызывает MovieSceneModule.RegisterEvaluationGroupParameters( IMovieSceneTracksModule::GetEvaluationGroupName(EBuiltInEvaluationGroup::SpawnObjects), FMovieSceneEvaluationGroupParameters(0x0FFF))
36 Вызывает MovieSceneModule.RegisterEvaluationGroupParameters( IMovieSceneTracksModule::GetEvaluationGroupName(EBuiltInEvaluationGroup::PostEvaluation), FMovieSceneEvaluationGroupParameters(0x0008))
40 Вызывает UE::MovieScene::FMovieSceneTracksComponentTypes::Get()
```

<a id="sym-1477607"></a>

## FMovieSceneTracksModule::ShutdownModule

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksModule.cpp, строка 43 · function

```
void FMovieSceneTracksModule::ShutdownModule()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1477608"></a>

## IMovieSceneTracksModule::GetEvaluationGroupName

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksModule.cpp, строка 48 · function

```
FName IMovieSceneTracksModule::GetEvaluationGroupName(EBuiltInEvaluationGroup::Type InEvalGroup)
```

AST · строки 48–57

```
50 Объявляет — static FName Names[] = { "PreEvaluation", "SpawnObjects", "PostEvaluation", };
55 Вызывает check(InEvalGroup >= 0 && InEvalGroup < UE_ARRAY_COUNT(Names))
56 Возвращает Names[InEvalGroup]
```

<a id="sym-1477609"></a>

## IMPLEMENT_MODULE

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksModule.cpp, строка 59 · prototype

```
IMPLEMENT_MODULE(FMovieSceneTracksModule,MovieSceneTracks)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1477610"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 17 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(uint8 Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 17–20

```
19 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneByteChannel>(Value, 0), NAME_None))
```

<a id="sym-1477611"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 22 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(int64 Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 22–25

```
24 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneIntegerChannel>(Value, 0), NAME_None))
```

<a id="sym-1477612"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 27 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(double Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 27–30

```
29 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value, 0), NAME_None))
```

<a id="sym-1477613"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 32 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(float Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 32–35

```
34 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneFloatChannel>(Value, 0), NAME_None))
```

<a id="sym-1477614"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 37 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FString & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 37–40

```
39 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneStringChannel>(Value, 0), NAME_None))
```

<a id="sym-1477615"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 42 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FText & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 42–45

```
44 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneTextChannel>(Value, 0), NAME_None))
```

<a id="sym-1477616"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 47 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FRotator & Rotator,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 47–52

```
49 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 0, Rotator, Pitch))
50 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 1, Rotator, Yaw))
51 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 2, Rotator, Roll))
```

<a id="sym-1477617"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 54 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FFloatIntermediateVector & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 54–60

```
56 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneFloatChannel, 0, Value, X))
57 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneFloatChannel, 1, Value, Y))
58 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneFloatChannel, 2, Value, Z))
59 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneFloatChannel, 3, Value, W))
```

<a id="sym-1477618"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 62 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FDoubleIntermediateVector & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 62–68

```
64 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 0, Value, X))
65 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 1, Value, Y))
66 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 2, Value, Z))
67 Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneDoubleChannel, 3, Value, W))
```

<a id="sym-1477619"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 70 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FIntermediateColor & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 70–87

```
72 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(&Property);
73 Если (StructProperty && StructProperty->Struct == FSlateColor::StaticStruct())
75   Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneFloatChannel>(Value.R, 0), FName("SpecifiedColor.R")))
76   Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneFloatChannel>(Value.G, 1), FName("SpecifiedColor.G")))
77   Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneFloatChannel>(Value.B, 2), FName("SpecifiedColor.B")))
78   Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneFloatChannel>(Value.A, 3), FName("SpecifiedColor.A")))
80 Иначе
82   Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneFloatChannel, 0, Value, R))
83   Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneFloatChannel, 1, Value, G))
84   Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneFloatChannel, 2, Value, B))
85   Вызывает OutUnpackedValues.Add(UE_MOVIESCENE_UNPACKED_MEMBER(FMovieSceneFloatChannel, 3, Value, A))
```

<a id="sym-1477620"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksPropertyTraits.cpp, строка 89 · function

```
void UE::MovieScene::UnpackChannelsFromOperational(const FIntermediate3DTransform & Value,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

AST · строки 89–100

```
91 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.T_X, 0), FName("Location.X")))
92 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.T_Y, 1), FName("Location.Y")))
93 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.T_Z, 2), FName("Location.Z")))
94 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.R_X, 3), FName("Rotation.X")))
95 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.R_Y, 4), FName("Rotation.Y")))
96 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.R_Z, 5), FName("Rotation.Z")))
97 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.S_X, 6), FName("Scale.X")))
98 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.S_Y, 7), FName("Scale.Y")))
99 Вызывает OutUnpackedValues.Add(FUnpackedChannelValue(TIndexedChannelValue<FMovieSceneDoubleChannel>(Value.S_Z, 8), FName("Scale.Z")))
```

<a id="sym-1477621"></a>

## UMovieSceneTracksSettings::UMovieSceneTracksSettings

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksSettings.cpp, строка 7 · function

```
UMovieSceneTracksSettings::UMovieSceneTracksSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в bPreviewCameraCutsInSimulate значение true
```

<a id="sym-1477622"></a>

## UMovieSceneTracksSettings::SetPreviewCameraCutsInSimulate

Source/Runtime/MovieSceneTracks/Private/MovieSceneTracksSettings.cpp, строка 13 · function

```
void UMovieSceneTracksSettings::SetPreviewCameraCutsInSimulate(bool bInPreviewCameraCutsInSimulate)
```

AST · строки 13–20

```
15 Если (bInPreviewCameraCutsInSimulate != bPreviewCameraCutsInSimulate)
17   Записывает в bPreviewCameraCutsInSimulate значение bInPreviewCameraCutsInSimulate
18   Вызывает SaveConfig()
```

<a id="sym-1477623"></a>

## UE::MovieScene::FTemporaryMobilityScope::FTemporaryMobilityScope

Source/Runtime/MovieSceneTracks/Private/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.cpp, строка 30 · function

```
UE::MovieScene::FTemporaryMobilityScope::FTemporaryMobilityScope(UObject * Object)
```

AST · строки 30–38

```
31 Инициализирует — : SceneComponent(Cast<USceneComponent>(Object)) , PreviousMobility(SceneComponent ? SceneComponent->Mobility.GetValue() : EComponentMobility::Movable)
34 Если (PreviousMobility != EComponentMobility::Movable)
36   Вызывает SceneComponent->SetMobility(EComponentMobility::Movable)
```

<a id="sym-1477624"></a>

## UE::MovieScene::FTemporaryMobilityScope::~FTemporaryMobilityScope

Source/Runtime/MovieSceneTracks/Private/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.cpp, строка 39 · function

```
UE::MovieScene::FTemporaryMobilityScope::~FTemporaryMobilityScope()
```

AST · строки 39–51

```
41 Если (PreviousMobility != EComponentMobility::Movable)
43   Вызывает SceneComponent->SetMobility(PreviousMobility)
47 Если (CVarResetComponentVelocity->GetInt() > 0)
49   Записывает в SceneComponent->ComponentVelocity значение FVector(0.f)
```

<a id="sym-1477625"></a>

## UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Private/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.cpp, строка 58 · function

```
void UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue(UObject * InObject,const FCustomPropertyAccessor & BaseCustomAccessor,const FIntermediate3DTransform & CachedTransform)
```

AST · строки 58–64

```
60 Объявляет — FTemporaryMobilityScope TemporaryMobilityScope(InObject);
62 Объявляет — const TCustomPropertyAccessor<TraitsType>& CustomAccessor = static_cast<const TCustomPropertyAccessor<TraitsType>&>(BaseCustomAccessor);
63 Вызывает (*CustomAccessor.Functions.Setter)(InObject, CachedTransform)
```

<a id="sym-1477626"></a>

## UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Private/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.cpp, строка 66 · function

```
void UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue(UObject * InObject,uint16 PropertyOffset,const FIntermediate3DTransform & CachedTransform)
```

AST · строки 66–72

```
68 Объявляет — FTemporaryMobilityScope TemporaryMobilityScope(InObject);
70 Объявляет — StorageType* PropertyAddress = reinterpret_cast<StorageType*>( reinterpret_cast<uint8*>(InObject) + PropertyOffset );
71 Записывает в *PropertyAddress значение CachedTransform
```

<a id="sym-1477627"></a>

## UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue

Source/Runtime/MovieSceneTracks/Private/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.cpp, строка 74 · function

```
void UE::MovieScene::FComponentTransformPreAnimatedTraits::SetObjectPropertyValue(UObject * InObject,FTrackInstancePropertyBindings * PropertyBindings,const FIntermediate3DTransform & CachedTransform)
```

AST · строки 74–79

```
76 Объявляет — FTemporaryMobilityScope TemporaryMobilityScope(InObject);
78 Вызывает PropertyBindings->CallFunction<StorageType>(*InObject, CachedTransform)
```

<a id="sym-1477628"></a>

## UE::MovieScene::FPreAnimatedComponentTransformStorage::FPreAnimatedComponentTransformStorage

Source/Runtime/MovieSceneTracks/Private/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.cpp, строка 81 · function

```
UE::MovieScene::FPreAnimatedComponentTransformStorage::FPreAnimatedComponentTransformStorage()
```

AST · строки 81–83

```
82 Инициализирует — : TPreAnimatedPropertyStorage<FComponentTransformPreAnimatedTraits>(FBuiltInComponentTypes::Get()->PropertyRegistry.GetDefinition(FMovieSceneTracksComponentTypes::Get()->ComponentTransform.CompositeID))
83 Пустое тело функции.
```

<a id="sym-1477629"></a>

## UE::MovieScene::FPreAnimatedComponentTransformStorage::CachePreAnimatedTransforms

Source/Runtime/MovieSceneTracks/Private/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.cpp, строка 85 · function

```
void UE::MovieScene::FPreAnimatedComponentTransformStorage::CachePreAnimatedTransforms(const FCachePreAnimatedValueParams & Params,TArrayView<UObject * const> BoundObjects,TOptional<TFunctionRef<bool (int32)>> Predicate)
```

AST · строки 85–96

```
88 Цикл — for (int32 Index = 0; Index < BoundObjects.Num(); ++Index)
90   Объявляет — UObject* BoundObject = BoundObjects[Index];
91   Если (BoundObject && (!Predicate || (*Predicate)(Index)))
93     Вызывает CachePreAnimatedTransform(Params, BoundObject)
```

<a id="sym-1477630"></a>

## UE::MovieScene::FPreAnimatedComponentTransformStorage::CachePreAnimatedTransform

Source/Runtime/MovieSceneTracks/Private/PreAnimatedState/MovieScenePreAnimatedComponentTransformStorage.cpp, строка 98 · function

```
void UE::MovieScene::FPreAnimatedComponentTransformStorage::CachePreAnimatedTransform(const FCachePreAnimatedValueParams & Params,UObject * BoundObject)
```

AST · строки 98–151

```
100 Вызывает check(BoundObject)
102 Объявляет — static FMovieScenePropertyBinding PropertyBinding("Transform", TEXT("Transform"));
104 Объявляет — TOptional<FResolvedProperty> Property = FPropertyRegistry::ResolveProperty(BoundObject, PropertyBinding, CustomAccessors);
105 Если (!Property)
107   Завершает вызов без значения
110 Объявляет — TTuple<FObjectKey, FName> Key{ BoundObject, PropertyBinding.PropertyPath };
112 Объявляет — FPreAnimatedStorageGroupHandle GroupHandle = this->Traits.MakeGroup(BoundObject);
113 Объявляет — FPreAnimatedStorageIndex StorageIndex = this->GetOrCreateStorageIndex(Key);
115 Объявляет — FPreAnimatedStateEntry Entry{ GroupHandle, FPreAnimatedStateCachedValueHandle{ StorageID, StorageIndex } };
117 Вызывает ParentExtension->EnsureMetaData(Entry)
119 Объявляет — EPreAnimatedStorageRequirement StorageRequirement = ParentExtension->GetStorageRequirement(Entry);
120 Если (!this->IsStorageRequirementSatisfied(StorageIndex, StorageRequirement))
122   Объявляет — StorageType NewValue;
124   Если (const uint16* Fast = Property->TryGet<uint16>())
126     Вызывает NewValue.Binding.template Set<uint16>(*Fast)
127     Вызывает FComponentTransformPropertyTraits::GetObjectPropertyValue(BoundObject, *Fast, NewValue.Data)
129   Иначе
129     Если (const FCustomPropertyIndex* CustomIndex = Property->TryGet<FCustomPropertyIndex>())
131       Объявляет — const FCustomPropertyAccessor& Accessor = CustomAccessors[CustomIndex->Value];
133       Вызывает NewValue.Binding.template Set<const FCustomPropertyAccessor*>(&Accessor)
134       Вызывает FComponentTransformPropertyTraits::GetObjectPropertyValue(BoundObject, Accessor, NewValue.Data)
136     Иначе
138       Объявляет — const TSharedPtr<FTrackInstancePropertyBindings>& Bindings = Property->Get<TSharedPtr<FTrackInstancePropertyBindings>>();
140       Вызывает NewValue.Binding.template Set<TSharedPtr<FTrackInstancePropertyBindings>>(Bindings)
141       Вызывает FComponentTransformPropertyTraits::GetObjectPropertyValue(BoundObject, Bindings.Get(), NewValue.Data)
144   Вызывает this->AssignPreAnimatedValue(StorageIndex, StorageRequirement, MoveTemp(NewValue))
147 Если (Params.bForcePersist)
149   Вызывает this->ForciblyPersistStorage(StorageIndex)
```

<a id="sym-1477631"></a>

## UMovieScene3DAttachSection::UMovieScene3DAttachSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DAttachSection.cpp, строка 12 · function

```
UMovieScene3DAttachSection::UMovieScene3DAttachSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–28

```
13 Инициализирует — : Super( ObjectInitializer )
15 Записывает в AttachSocketName значение NAME_None
16 Записывает в AttachComponentName значение NAME_None
17 Записывает в AttachmentLocationRule значение EAttachmentRule::KeepRelative
18 Записывает в AttachmentRotationRule значение EAttachmentRule::KeepRelative
19 Записывает в AttachmentScaleRule значение EAttachmentRule::KeepRelative
20 Записывает в DetachmentLocationRule значение EDetachmentRule::KeepRelative
21 Записывает в DetachmentRotationRule значение EDetachmentRule::KeepRelative
22 Записывает в DetachmentScaleRule значение EDetachmentRule::KeepRelative
24 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
```

<a id="sym-1477632"></a>

## UMovieScene3DAttachSection::SetAttachTargetID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DAttachSection.cpp, строка 31 · function

```
void UMovieScene3DAttachSection::SetAttachTargetID(const FMovieSceneObjectBindingID & InAttachBindingID)
```

AST · строки 31–37

```
33 Если (TryModify())
35   Записывает в ConstraintBindingID значение InAttachBindingID
```

<a id="sym-1477633"></a>

## UMovieScene3DAttachSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DAttachSection.cpp, строка 39 · function

```
void UMovieScene3DAttachSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 39–64

```
41 Объявляет — using namespace UE::MovieScene;
43 Если (!ConstraintBindingID.GetGuid().IsValid() || !Params.GetObjectBindingID().IsValid())
45   Завершает вызов без значения
48 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
49 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
51 Объявляет — FAttachmentComponent AttachComponent = { FComponentAttachParamsDestination { AttachSocketName, AttachComponentName }, FComponentAttachParams{ AttachmentLocationRule, AttachmentRotationRule, AttachmentScaleRule }, FComponentDetachParams{ DetachmentLocationRule, DetachmentRotationRule, DetachmentScaleRule } };
57 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponentTypes->GenericObjectBinding, Params.GetObjectBindingID()) .Add(BuiltInComponentTypes->BoundObjectResolver, MovieSceneHelpers::ResolveSceneComponentBoundObject) .Add(TrackComponents->AttachParentBinding, ConstraintBindingID) .Add(TrackComponents->AttachComponent, AttachComponent) )
```

<a id="sym-1477634"></a>

## UMovieScene3DConstraintSection::UMovieScene3DConstraintSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DConstraintSection.cpp, строка 11 · function

```
UMovieScene3DConstraintSection::UMovieScene3DConstraintSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super( ObjectInitializer )
14 Записывает в bSupportsInfiniteRange значение true
```

<a id="sym-1477635"></a>

## UMovieScene3DConstraintSection::OnBindingIDsUpdated

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DConstraintSection.cpp, строка 17 · function

```
void UMovieScene3DConstraintSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 17–28

```
19 Объявляет — UE::MovieScene::FFixedObjectBindingID FixedBindingID = ConstraintBindingID.ResolveToFixed(LocalSequenceID, SharedPlaybackState);
21 Если (OldFixedToNewFixedMap.Contains(FixedBindingID))
23   Вызывает Modify()
25   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy();
26   Вызывает SetConstraintBindingID(OldFixedToNewFixedMap[FixedBindingID].ConvertToRelative(LocalSequenceID, Hierarchy))
```

<a id="sym-1477636"></a>

## UMovieScene3DConstraintSection::GetReferencedBindings

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DConstraintSection.cpp, строка 30 · function

```
void UMovieScene3DConstraintSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

AST · строки 30–33

```
32 Вызывает OutBindings.Add(ConstraintBindingID.GetGuid())
```

<a id="sym-1477637"></a>

## UMovieScene3DConstraintSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DConstraintSection.cpp, строка 35 · function

```
void UMovieScene3DConstraintSection::PostLoad()
```

AST · строки 35–47

```
37 Вызывает Super::PostLoad()
39 Если (ConstraintId_DEPRECATED.IsValid())
41   Если (!ConstraintBindingID.IsValid())
43     Записывает в ConstraintBindingID значение UE::MovieScene::FRelativeObjectBindingID(ConstraintId_DEPRECATED)
45   Вызывает ConstraintId_DEPRECATED.Invalidate()
```

<a id="sym-1477638"></a>

## UMovieScene3DPathSection::UMovieScene3DPathSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DPathSection.cpp, строка 10 · function

```
UMovieScene3DPathSection::UMovieScene3DPathSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–28

```
11 Инициализирует — : Super( ObjectInitializer ) , FrontAxisEnum(MovieScene3DPathSection_Axis::Y) , UpAxisEnum(MovieScene3DPathSection_Axis::Z) , bFollow (true) , bReverse (false) , bForceUpright (false)
18 Ветка препроцессора — #if WITH_EDITOR
20   Объявляет — static const FMovieSceneChannelMetaData MetaData("Timing", NSLOCTEXT("MovieScene3DPathSection", "TimingArea", "Timing"));
21   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(TimingCurve, MetaData, TMovieSceneExternalValue<float>())
23   Ветка препроцессора — #else
25     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(TimingCurve)
```

<a id="sym-1477639"></a>

## UMovieScene3DPathSection::InitialPlacement

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DPathSection.cpp, строка 30 · function

```
void UMovieScene3DPathSection::InitialPlacement(const TArray<UMovieSceneSection * > & Sections,FFrameNumber InStartTime,int32 Duration,bool bAllowMultipleRows)
```

AST · строки 30–40

```
32 Вызывает Super::InitialPlacement(Sections, InStartTime, Duration, bAllowMultipleRows)
34 Объявляет — TMovieSceneChannelData<FMovieSceneFloatValue> KeyData = TimingCurve.GetData();
35 Вызывает KeyData.UpdateOrAddKey(InStartTime, FMovieSceneFloatValue(0.f))
36 Если (Duration > 0)
38   Вызывает KeyData.UpdateOrAddKey(InStartTime + Duration, FMovieSceneFloatValue(1.f))
```

<a id="sym-1477640"></a>

## UMovieScene3DPathSection::Eval

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DPathSection.cpp, строка 42 · function

```
void UMovieScene3DPathSection::Eval(USceneComponent * SceneComponent,FFrameTime Position,USplineComponent * SplineComponent,FVector & OutTranslation,FRotator & OutRotation) const
```

AST · строки 42–136

```
44 Объявляет — float Timing = 0.f;
45 Вызывает TimingCurve.Evaluate( Position, Timing )
47 Если (Timing < 0.f)
49   Записывает в Timing значение 0.f
51 Иначе
51   Если (Timing > 1.f)
53     Записывает в Timing значение 1.f
56 Если (bReverse)
58   Записывает в Timing значение 1.f - Timing
61 Объявляет — const bool UseConstantVelocity = true;
62 Записывает в OutTranslation значение SplineComponent->GetWorldLocationAtTime(Timing, UseConstantVelocity)
63 Записывает в OutRotation значение SplineComponent->GetWorldRotationAtTime(Timing, UseConstantVelocity)
65 Объявляет — FMatrix NewRotationMatrix = FRotationMatrix(OutRotation);
67 Объявляет — FVector UpAxis(0, 0, 0);
68 Если (UpAxisEnum == MovieScene3DPathSection_Axis::X)
70   Записывает в UpAxis значение FVector(1, 0, 0)
72 Иначе
72   Если (UpAxisEnum == MovieScene3DPathSection_Axis::NEG_X)
74     Записывает в UpAxis значение FVector(-1, 0, 0)
76   Иначе
76     Если (UpAxisEnum == MovieScene3DPathSection_Axis::Y)
78       Записывает в UpAxis значение FVector(0, 1, 0)
80     Иначе
80       Если (UpAxisEnum == MovieScene3DPathSection_Axis::NEG_Y)
82         Записывает в UpAxis значение FVector(0, -1, 0)
84       Иначе
84         Если (UpAxisEnum == MovieScene3DPathSection_Axis::Z)
86           Записывает в UpAxis значение FVector(0, 0, 1)
88         Иначе
88           Если (UpAxisEnum == MovieScene3DPathSection_Axis::NEG_Z)
90             Записывает в UpAxis значение FVector(0, 0, -1)
93 Объявляет — FVector FrontAxis(0, 0, 0);
94 Если (FrontAxisEnum == MovieScene3DPathSection_Axis::X)
96   Записывает в FrontAxis значение FVector(1, 0, 0)
98 Иначе
98   Если (FrontAxisEnum == MovieScene3DPathSection_Axis::NEG_X)
100     Записывает в FrontAxis значение FVector(-1, 0, 0)
102   Иначе
102     Если (FrontAxisEnum == MovieScene3DPathSection_Axis::Y)
104       Записывает в FrontAxis значение FVector(0, 1, 0)
106     Иначе
106       Если (FrontAxisEnum == MovieScene3DPathSection_Axis::NEG_Y)
108         Записывает в FrontAxis значение FVector(0, -1, 0)
110       Иначе
110         Если (FrontAxisEnum == MovieScene3DPathSection_Axis::Z)
112           Записывает в FrontAxis значение FVector(0, 0, 1)
114         Иначе
114           Если (FrontAxisEnum == MovieScene3DPathSection_Axis::NEG_Z)
116             Записывает в FrontAxis значение FVector(0, 0, -1)
120 Обновляет FrontAxis операцией *= с FVector(-1, -1, -1)
122 Объявляет — FMatrix AxisRotator = FRotationMatrix::MakeFromXZ(FrontAxis, UpAxis);
123 Записывает в NewRotationMatrix значение AxisRotator * NewRotationMatrix
124 Записывает в OutRotation значение NewRotationMatrix.Rotator()
126 Если (bForceUpright)
128   Записывает в OutRotation.Pitch значение 0.f
129   Записывает в OutRotation.Roll значение 0.f
132 Если (!bFollow)
134   Записывает в OutRotation значение SceneComponent->GetRelativeTransform().GetRotation().Rotator()
```

<a id="sym-1477641"></a>

## UMovieScene3DPathSection::SetPathBindingID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DPathSection.cpp, строка 139 · function

```
void UMovieScene3DPathSection::SetPathBindingID(const FMovieSceneObjectBindingID & InPathBindingID)
```

AST · строки 139–145

```
141 Если (TryModify())
143   Записывает в ConstraintBindingID значение InPathBindingID
```

<a id="sym-1477642"></a>

## __anon29847c450111::ReverseSwizzleFunc

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 29 · function

```
FIntVector4 __anon29847c450111::ReverseSwizzleFunc(const FIntVector4 & InSwizzle)
```

AST · строки 29–47

```
31 Объявляет — FIntVector4 ReverseSwizzle;
32 Цикл — for (int32 i = 0; i < 4; ++i)
34   Объявляет — int32 Index = 0;
35   Цикл — for (int32 j = 0; j < 4; ++j)
37     Если (InSwizzle[j] == i)
39       Записывает в Index значение j
40       Выходит из ближайшего цикла или switch — break;
43   Записывает в ReverseSwizzle[i] значение Index
46 Возвращает ReverseSwizzle
```

<a id="sym-1477643"></a>

## F3DTransformChannelEditorData::F3DTransformChannelEditorData

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 52 · function

```
F3DTransformChannelEditorData::F3DTransformChannelEditorData(EMovieSceneTransformChannel Mask,int SortOrderStart)
```

AST · строки 52–202

```
54 Объявляет — static const TSet<FName> PropertyMetaDataKeys = { "UIMin", "UIMax", "SliderExponent", "LinearDeltaSensitivity", "Delta", "ClampMin", "ClampMax", "ForceUnits", "WheelStep" };
56 Объявляет — auto MakeSubPropertyMap = [](FName FTransformName, FName FEulerTransformName)->TMap<FName, FName> { return { { TBaseStructure<FTransform>::Get()->GetFName(), FTransformName }, { TBaseStructure<FEulerTransform>::Get()->GetFName(), FEulerTransformName } }; };
65 Объявляет — const FProperty* RelativeLocationProperty = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeLocationPropertyName());
66 Объявляет — const FProperty* RelativeRotationProperty = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeRotationPropertyName());
67 Объявляет — const FProperty* RelativeScale3DProperty = USceneComponent::StaticClass()->FindPropertyByName(USceneComponent::GetRelativeScale3DPropertyName());
69 Объявляет — const EAxisList::Type XAxis = EAxisList::Forward;
70 Объявляет — const EAxisList::Type YAxis = EAxisList::Left;
71 Объявляет — const EAxisList::Type ZAxis = EAxisList::Up;
73 Объявляет — const FIntVector4 Swizzle = AxisDisplayInfo::GetTransformAxisSwizzle();
74 Объявляет — const FIntVector4 ReverseSwizzle = ReverseSwizzleFunc(Swizzle);
75 Объявляет — const int32 TranslationOrderOffset = 0;
76 Объявляет — const int32 RotationOrderOffset = TranslationOrderOffset + 3;
77 Объявляет — const int32 ScaleOrderOffset = RotationOrderOffset + 3;
79 Объявляет — FText LocationGroup = NSLOCTEXT("MovieSceneTransformSection", "Location", "Location");
80 Объявляет — FText RotationGroup = NSLOCTEXT("MovieSceneTransformSection", "Rotation", "Rotation");
81 Объявляет — FText ScaleGroup = NSLOCTEXT("MovieSceneTransformSection", "Scale", "Scale");
83 Вызывает MetaData[0].SetIdentifiers("Location.X", AxisDisplayInfo::GetAxisDisplayName(XAxis), LocationGroup)
84 Записывает в MetaData[0].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Translation.X"), TEXT("Location.X"))
85 Записывает в MetaData[0].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::TranslationX)
86 Записывает в MetaData[0].Color значение AxisDisplayInfo::GetAxisColor(XAxis)
87 Записывает в MetaData[0].SortOrder значение SortOrderStart + TranslationOrderOffset + ReverseSwizzle[0]
88 Записывает в MetaData[0].bCanCollapseToTrack значение false
89 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
91   Вызывает MetaData[0].PropertyMetaData.Add(PropertyMetaDataKey, RelativeLocationProperty->GetMetaData(PropertyMetaDataKey))
94 Вызывает MetaData[1].SetIdentifiers("Location.Y", AxisDisplayInfo::GetAxisDisplayName(YAxis), LocationGroup)
95 Записывает в MetaData[1].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Translation.Y"), TEXT("Location.Y"))
96 Записывает в MetaData[1].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::TranslationY)
97 Записывает в MetaData[1].Color значение AxisDisplayInfo::GetAxisColor(YAxis)
98 Записывает в MetaData[1].SortOrder значение SortOrderStart + TranslationOrderOffset + ReverseSwizzle[1]
99 Записывает в MetaData[1].bCanCollapseToTrack значение false
100 Записывает в MetaData[1].bInvertValue значение AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward
101 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
103   Вызывает MetaData[1].PropertyMetaData.Add(PropertyMetaDataKey, RelativeLocationProperty->GetMetaData(PropertyMetaDataKey))
106 Вызывает MetaData[2].SetIdentifiers("Location.Z", AxisDisplayInfo::GetAxisDisplayName(ZAxis), LocationGroup)
107 Записывает в MetaData[2].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Translation.Z"), TEXT("Location.Z"))
108 Записывает в MetaData[2].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::TranslationZ)
109 Записывает в MetaData[2].Color значение AxisDisplayInfo::GetAxisColor(ZAxis)
110 Записывает в MetaData[2].SortOrder значение SortOrderStart + TranslationOrderOffset + ReverseSwizzle[2]
111 Записывает в MetaData[2].bCanCollapseToTrack значение false
112 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
114   Вызывает MetaData[2].PropertyMetaData.Add(PropertyMetaDataKey, RelativeLocationProperty->GetMetaData(PropertyMetaDataKey))
118 Вызывает MetaData[3].SetIdentifiers("Rotation.X", NSLOCTEXT("MovieSceneTransformSection", "RotationX", "Roll"), RotationGroup)
119 Записывает в MetaData[3].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Rotation.X"), TEXT("Rotation.Roll"))
120 Записывает в MetaData[3].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::RotationX)
121 Записывает в MetaData[3].Color значение AxisDisplayInfo::GetAxisColor(XAxis)
122 Записывает в MetaData[3].SortOrder значение SortOrderStart + RotationOrderOffset + 0
123 Записывает в MetaData[3].bCanCollapseToTrack значение false
124 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
126   Вызывает MetaData[3].PropertyMetaData.Add(PropertyMetaDataKey, RelativeRotationProperty->GetMetaData(PropertyMetaDataKey))
129 Вызывает MetaData[4].SetIdentifiers("Rotation.Y", NSLOCTEXT("MovieSceneTransformSection", "RotationY", "Pitch"), RotationGroup)
130 Записывает в MetaData[4].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Rotation.Y"), TEXT("Rotation.Pitch"))
131 Записывает в MetaData[4].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::RotationY)
132 Записывает в MetaData[4].Color значение AxisDisplayInfo::GetAxisColor(YAxis)
133 Записывает в MetaData[4].SortOrder значение SortOrderStart + RotationOrderOffset + 1
134 Записывает в MetaData[4].bCanCollapseToTrack значение false
135 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
137   Вызывает MetaData[4].PropertyMetaData.Add(PropertyMetaDataKey, RelativeRotationProperty->GetMetaData(PropertyMetaDataKey))
140 Вызывает MetaData[5].SetIdentifiers("Rotation.Z", NSLOCTEXT("MovieSceneTransformSection", "RotationZ", "Yaw"), RotationGroup)
141 Записывает в MetaData[5].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Rotation.Z"), TEXT("Rotation.Yaw"))
142 Записывает в MetaData[5].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::RotationZ)
143 Записывает в MetaData[5].Color значение AxisDisplayInfo::GetAxisColor(ZAxis)
144 Записывает в MetaData[5].SortOrder значение SortOrderStart + RotationOrderOffset + 2
145 Записывает в MetaData[5].bCanCollapseToTrack значение false
146 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
148   Вызывает MetaData[5].PropertyMetaData.Add(PropertyMetaDataKey, RelativeRotationProperty->GetMetaData(PropertyMetaDataKey))
152 Вызывает MetaData[6].SetIdentifiers("Scale.X", AxisDisplayInfo::GetAxisDisplayName(XAxis), ScaleGroup)
153 Записывает в MetaData[6].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Scale3D.X"), TEXT("Scale.X"))
154 Записывает в MetaData[6].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::ScaleX)
155 Записывает в MetaData[6].Color значение AxisDisplayInfo::GetAxisColor(XAxis)
156 Записывает в MetaData[6].SortOrder значение SortOrderStart + ScaleOrderOffset + ReverseSwizzle[0]
157 Записывает в MetaData[6].bCanCollapseToTrack значение false
158 Записывает в MetaData[6].bCanPreserveRatio значение true
159 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
161   Вызывает MetaData[6].PropertyMetaData.Add(PropertyMetaDataKey, RelativeScale3DProperty->GetMetaData(PropertyMetaDataKey))
164 Вызывает MetaData[7].SetIdentifiers("Scale.Y", AxisDisplayInfo::GetAxisDisplayName(YAxis), ScaleGroup)
165 Записывает в MetaData[7].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Scale3D.Y"), TEXT("Scale.Y"))
166 Записывает в MetaData[7].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::ScaleY)
167 Записывает в MetaData[7].Color значение AxisDisplayInfo::GetAxisColor(YAxis)
168 Записывает в MetaData[7].SortOrder значение SortOrderStart + ScaleOrderOffset + ReverseSwizzle[1]
169 Записывает в MetaData[7].bCanCollapseToTrack значение false
170 Записывает в MetaData[7].bCanPreserveRatio значение true
171 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
173   Вызывает MetaData[7].PropertyMetaData.Add(PropertyMetaDataKey, RelativeScale3DProperty->GetMetaData(PropertyMetaDataKey))
176 Вызывает MetaData[8].SetIdentifiers("Scale.Z", AxisDisplayInfo::GetAxisDisplayName(ZAxis), ScaleGroup)
177 Записывает в MetaData[8].SubPropertyPathMap значение MakeSubPropertyMap(TEXT("Scale3D.Z"), TEXT("Scale.Z"))
178 Записывает в MetaData[8].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::ScaleZ)
179 Записывает в MetaData[8].Color значение AxisDisplayInfo::GetAxisColor(ZAxis)
180 Записывает в MetaData[8].SortOrder значение SortOrderStart + ScaleOrderOffset + ReverseSwizzle[2]
181 Записывает в MetaData[8].bCanCollapseToTrack значение false
182 Записывает в MetaData[8].bCanPreserveRatio значение true
183 Перебор — for (const FName& PropertyMetaDataKey : PropertyMetaDataKeys)
185   Вызывает MetaData[8].PropertyMetaData.Add(PropertyMetaDataKey, RelativeScale3DProperty->GetMetaData(PropertyMetaDataKey))
189 Вызывает MetaData[9].SetIdentifiers("Weight", NSLOCTEXT("MovieSceneTransformSection", "Weight", "Weight"))
190 Записывает в MetaData[9].bEnabled значение EnumHasAllFlags(Mask, EMovieSceneTransformChannel::Weight)
193 Записывает в ExternalValues[0].OnGetExternalValue значение ExtractTranslationX
194 Записывает в ExternalValues[1].OnGetExternalValue значение ExtractTranslationY
195 Записывает в ExternalValues[2].OnGetExternalValue значение ExtractTranslationZ
196 Записывает в ExternalValues[3].OnGetExternalValue значение ExtractRotationX
197 Записывает в ExternalValues[4].OnGetExternalValue значение ExtractRotationY
198 Записывает в ExternalValues[5].OnGetExternalValue значение ExtractRotationZ
199 Записывает в ExternalValues[6].OnGetExternalValue значение ExtractScaleX
200 Записывает в ExternalValues[7].OnGetExternalValue значение ExtractScaleY
201 Записывает в ExternalValues[8].OnGetExternalValue значение ExtractScaleZ
```

<a id="sym-1477644"></a>

## F3DTransformChannelEditorData::F3DTransformChannelEditorData::__anon29847c450202

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 57 · function

```
TMap<FName,FName> F3DTransformChannelEditorData::F3DTransformChannelEditorData::__anon29847c450202(FName FTransformName, FName FEulerTransformName)
```

Лямбда AST · строки 57–63

```
56 Захват лямбды — []
58 Возвращает { { TBaseStructure<FTransform>::Get()->GetFName(), FTransformName }, { TBaseStructure<FEulerTransform>::Get()->GetFName(), FEulerTransformName } }
```

<a id="sym-1477645"></a>

## F3DTransformChannelEditorData::GetTranslation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 204 · function

```
TOptional<FVector> F3DTransformChannelEditorData::GetTranslation(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 204–238

```
206 Объявляет — const UStruct* TransformStruct = Bindings ? Bindings->GetPropertyStruct(InObject) : nullptr;
208 Если (TransformStruct)
210   Если (TransformStruct == TBaseStructure<FTransform>::Get())
212     Если (TOptional<FTransform> Transform = Bindings->GetOptionalValue<FTransform>(InObject))
214       Возвращает Transform->GetTranslation()
217   Иначе
217     Если (TransformStruct == TBaseStructure<FEulerTransform>::Get())
219       Если (TOptional<FEulerTransform> EulerTransform = Bindings->GetOptionalValue<FEulerTransform>(InObject))
221         Возвращает EulerTransform->Location
225 Иначе
225   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(&InObject))
227     Возвращает SceneComponent->GetRelativeTransform().GetTranslation()
229   Иначе
229     Если (AActor* Actor = Cast<AActor>(&InObject))
231       Если (USceneComponent* RootComponent = Actor->GetRootComponent())
233         Возвращает RootComponent->GetRelativeTransform().GetTranslation()
237 Возвращает TOptional<FVector>()
```

<a id="sym-1477646"></a>

## F3DTransformChannelEditorData::GetRotator

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 240 · function

```
TOptional<FRotator> F3DTransformChannelEditorData::GetRotator(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 240–274

```
242 Объявляет — const UStruct* TransformStruct = Bindings ? Bindings->GetPropertyStruct(InObject) : nullptr;
244 Если (TransformStruct)
246   Если (TransformStruct == TBaseStructure<FTransform>::Get())
248     Если (TOptional<FTransform> Transform = Bindings->GetOptionalValue<FTransform>(InObject))
250       Возвращает Transform->GetRotation().Rotator()
253   Иначе
253     Если (TransformStruct == TBaseStructure<FEulerTransform>::Get())
255       Если (TOptional<FEulerTransform> EulerTransform = Bindings->GetOptionalValue<FEulerTransform>(InObject))
257         Возвращает EulerTransform->Rotation
261 Иначе
261   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(&InObject))
263     Возвращает SceneComponent->GetRelativeRotation()
265   Иначе
265     Если (AActor* Actor = Cast<AActor>(&InObject))
267       Если (USceneComponent* RootComponent = Actor->GetRootComponent())
269         Возвращает RootComponent->GetRelativeRotation()
273 Возвращает TOptional<FRotator>()
```

<a id="sym-1477647"></a>

## F3DTransformChannelEditorData::GetScale

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 276 · function

```
TOptional<FVector> F3DTransformChannelEditorData::GetScale(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 276–310

```
278 Объявляет — const UStruct* TransformStruct = Bindings ? Bindings->GetPropertyStruct(InObject) : nullptr;
280 Если (TransformStruct)
282   Если (TransformStruct == TBaseStructure<FTransform>::Get())
284     Если (TOptional<FTransform> Transform = Bindings->GetOptionalValue<FTransform>(InObject))
286       Возвращает Transform->GetScale3D()
289   Иначе
289     Если (TransformStruct == TBaseStructure<FEulerTransform>::Get())
291       Если (TOptional<FEulerTransform> EulerTransform = Bindings->GetOptionalValue<FEulerTransform>(InObject))
293         Возвращает EulerTransform->Scale
297 Иначе
297   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(&InObject))
299     Возвращает SceneComponent->GetRelativeTransform().GetScale3D()
301   Иначе
301     Если (AActor* Actor = Cast<AActor>(&InObject))
303       Если (USceneComponent* RootComponent = Actor->GetRootComponent())
305         Возвращает RootComponent->GetRelativeTransform().GetScale3D()
309 Возвращает TOptional<FVector>()
```

<a id="sym-1477648"></a>

## F3DTransformChannelEditorData::ExtractTranslationX

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 312 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractTranslationX(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 312–316

```
314 Объявляет — TOptional<FVector> Translation = GetTranslation(InObject, Bindings);
315 Возвращает Translation.IsSet() ? Translation->X : TOptional<double>()
```

<a id="sym-1477649"></a>

## F3DTransformChannelEditorData::ExtractTranslationY

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 317 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractTranslationY(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 317–321

```
319 Объявляет — TOptional<FVector> Translation = GetTranslation(InObject, Bindings);
320 Возвращает Translation.IsSet() ? Translation->Y : TOptional<double>()
```

<a id="sym-1477650"></a>

## F3DTransformChannelEditorData::ExtractTranslationZ

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 322 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractTranslationZ(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 322–326

```
324 Объявляет — TOptional<FVector> Translation = GetTranslation(InObject, Bindings);
325 Возвращает Translation.IsSet() ? Translation->Z : TOptional<double>()
```

<a id="sym-1477651"></a>

## F3DTransformChannelEditorData::ExtractRotationX

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 328 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractRotationX(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 328–332

```
330 Объявляет — TOptional<FRotator> Rotator = GetRotator(InObject, Bindings);
331 Возвращает Rotator.IsSet() ? Rotator->Roll : TOptional<double>()
```

<a id="sym-1477652"></a>

## F3DTransformChannelEditorData::ExtractRotationY

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 333 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractRotationY(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 333–337

```
335 Объявляет — TOptional<FRotator> Rotator = GetRotator(InObject, Bindings);
336 Возвращает Rotator.IsSet() ? Rotator->Pitch : TOptional<double>()
```

<a id="sym-1477653"></a>

## F3DTransformChannelEditorData::ExtractRotationZ

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 338 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractRotationZ(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 338–342

```
340 Объявляет — TOptional<FRotator> Rotator = GetRotator(InObject, Bindings);
341 Возвращает Rotator.IsSet() ? Rotator->Yaw : TOptional<double>()
```

<a id="sym-1477654"></a>

## F3DTransformChannelEditorData::ExtractScaleX

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 344 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractScaleX(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 344–348

```
346 Объявляет — TOptional<FVector> Scale = GetScale(InObject, Bindings);
347 Возвращает Scale.IsSet() ? Scale->X : TOptional<double>()
```

<a id="sym-1477655"></a>

## F3DTransformChannelEditorData::ExtractScaleY

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 349 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractScaleY(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 349–353

```
351 Объявляет — TOptional<FVector> Scale = GetScale(InObject, Bindings);
352 Возвращает Scale.IsSet() ? Scale->Y : TOptional<double>()
```

<a id="sym-1477656"></a>

## F3DTransformChannelEditorData::ExtractScaleZ

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 354 · function

```
TOptional<double> F3DTransformChannelEditorData::ExtractScaleZ(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 354–358

```
356 Объявляет — TOptional<FVector> Scale = GetScale(InObject, Bindings);
357 Возвращает Scale.IsSet() ? Scale->Z : TOptional<double>()
```

<a id="sym-1477657"></a>

## FMovieScene3DLocationKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 372 · function

```
void FMovieScene3DLocationKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

Передаёт управление KeyStructInterop.Apply с аргументами Time. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает KeyStructInterop.Apply(Time)
```

<a id="sym-1477658"></a>

## FMovieScene3DRotationKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 381 · function

```
void FMovieScene3DRotationKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

Передаёт управление KeyStructInterop.Apply с аргументами Time. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает KeyStructInterop.Apply(Time)
```

<a id="sym-1477659"></a>

## FMovieScene3DScaleKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 390 · function

```
void FMovieScene3DScaleKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

Передаёт управление KeyStructInterop.Apply с аргументами Time. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает KeyStructInterop.Apply(Time)
```

<a id="sym-1477660"></a>

## FMovieScene3DTransformKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 399 · function

```
void FMovieScene3DTransformKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

Передаёт управление KeyStructInterop.Apply с аргументами Time. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает KeyStructInterop.Apply(Time)
```

<a id="sym-1477661"></a>

## UMovieScene3DTransformSection::UMovieScene3DTransformSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 420 · function

```
UMovieScene3DTransformSection::UMovieScene3DTransformSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 420–449

```
421 Инициализирует — : Super(ObjectInitializer) , bUseQuaternionInterpolation(false) #if WITH_EDITORONLY_DATA , Show3DTrajectory(EShow3DTrajectory::EST_OnlyWhenSelected)
427 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
434 Записывает в TransformMask значение EMovieSceneTransformChannel::AllTransform
435 Записывает в BlendType значение EMovieSceneBlendType::Absolute
436 Записывает в bSupportsInfiniteRange значение true
438 Вызывает Translation[0].SetDefault(0.f)
439 Вызывает Translation[1].SetDefault(0.f)
440 Вызывает Translation[2].SetDefault(0.f)
442 Вызывает Rotation[0].SetDefault(0.f)
443 Вызывает Rotation[1].SetDefault(0.f)
444 Вызывает Rotation[2].SetDefault(0.f)
446 Вызывает Scale[0].SetDefault(1.f)
447 Вызывает Scale[1].SetDefault(1.f)
448 Вызывает Scale[2].SetDefault(1.f)
```

<a id="sym-1477662"></a>

## UMovieScene3DTransformSection::OnBindingIDsUpdated

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 451 · function

```
void UMovieScene3DTransformSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 451–467

```
453 Если (Constraints)
455   Перебор — for (FConstraintAndActiveChannel& ConstraintChannel : Constraints->ConstraintsChannels)
457     Если (UTickableTransformConstraint* TransformConstraint = Cast< UTickableTransformConstraint>(ConstraintChannel.GetConstraint()))
460       Если (TransformConstraint->ParentTRSHandle)
462         Вызывает TransformConstraint->ParentTRSHandle->OnBindingIDsUpdated(OldFixedToNewFixedMap, LocalSequenceID, SharedPlaybackState)
```

<a id="sym-1477663"></a>

## UMovieScene3DTransformSection::GetReferencedBindings

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 469 · function

```
void UMovieScene3DTransformSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

AST · строки 469–488

```
471 Если (Constraints)
473   Перебор — for (FConstraintAndActiveChannel& ConstraintChannel : Constraints->ConstraintsChannels)
475     Если (UTickableTransformConstraint* TransformConstraint = Cast< UTickableTransformConstraint>(ConstraintChannel.GetConstraint().Get()))
477       Если (TransformConstraint->ChildTRSHandle && TransformConstraint->ChildTRSHandle->ConstraintBindingID.IsValid())
479         Вызывает OutBindings.Add(TransformConstraint->ChildTRSHandle->ConstraintBindingID.GetGuid())
481       Если (TransformConstraint->ParentTRSHandle && TransformConstraint->ParentTRSHandle->ConstraintBindingID.IsValid())
483         Вызывает OutBindings.Add(TransformConstraint->ParentTRSHandle->ConstraintBindingID.GetGuid())
```

<a id="sym-1477664"></a>

## UMovieScene3DTransformSection::PreSave

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 490 · function

```
void UMovieScene3DTransformSection::PreSave(FObjectPreSaveContext SaveContext)
```

Передаёт управление Super::PreSave с аргументами SaveContext. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает Super::PreSave(SaveContext)
```

<a id="sym-1477665"></a>

## UMovieScene3DTransformSection::BuildEntity

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 496 · function

```
void UMovieScene3DTransformSection::BuildEntity(BaseBuilderType & InBaseBuilder,UMovieSceneEntitySystemLinker * Linker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 496–606

```
499 Объявляет — using namespace UE::MovieScene;
501 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
502 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
503 Объявляет — UMovieScenePropertyTrack* Track = GetTypedOuter<UMovieScenePropertyTrack>();
505 Вызывает check(Track)
507 Объявляет — const bool bIsComponentTransform = Track->IsA<UMovieScene3DTransformTrack>();
508 Объявляет — const bool bIsEulerTransform = Track->IsA<UMovieSceneEulerTransformTrack>();
510 Объявляет — FComponentTypeID PropertyTag = TrackComponents->Transform.PropertyTag;
511 Если (bIsComponentTransform)
513   Записывает в PropertyTag значение TrackComponents->ComponentTransform.PropertyTag
515 Иначе
515   Если (bIsEulerTransform)
517     Записывает в PropertyTag значение TrackComponents->EulerTransform.PropertyTag
520 Объявляет — EMovieSceneTransformChannel Channels = TransformMask.GetChannels();
522 Объявляет — const bool ActiveChannelsMask[] = { EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationX) && Translation[0].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationY) && Translation[1].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::TranslationZ) && Translation[2].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationX) && Rotation[0].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationY) && Rotation[1].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::RotationZ) && Rotation[2].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::ScaleX) && Scale[0].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::ScaleY) && Scale[1].HasAnyData(), EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::ScaleZ) && Scale[2].HasAnyData(), };
534 Если (!Algo::AnyOf(ActiveChannelsMask))
536   Завершает вызов без значения
539 Объявляет — TComponentTypeID<FSourceDoubleChannel> RotationChannel[3];
540 Если (!bUseQuaternionInterpolation)
542   Записывает в RotationChannel[0] значение BuiltInComponentTypes->DoubleChannel[3]
543   Записывает в RotationChannel[1] значение BuiltInComponentTypes->DoubleChannel[4]
544   Записывает в RotationChannel[2] значение BuiltInComponentTypes->DoubleChannel[5]
546 Иначе
548   Записывает в RotationChannel[0] значение TrackComponents->QuaternionRotationChannel[0]
549   Записывает в RotationChannel[1] значение TrackComponents->QuaternionRotationChannel[1]
550   Записывает в RotationChannel[2] значение TrackComponents->QuaternionRotationChannel[2]
554 Объявляет — const FName ChannelOverrideName = ChannelOverrideNames.GetChannelName(Params.EntityID);
559 Если (ChannelOverrideName != NAME_None)
561   Если (!ensureMsgf(OverrideRegistry && OverrideRegistry->ContainsChannel(ChannelOverrideName), TEXT("We received an entity ID that corresponds to an override channel, but no such override channel exists in the registry.")))
564     Завершает вызов без значения
567   Объявляет — const int32 ChannelOverrideIndex = (Params.EntityID - ChannelOverrideNames.IndexOffset);
568   Если (ChannelOverrideIndex == 9)
570     Если (EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::Weight))
572       Вызывает OutImportedEntity->AddBuilder(InBaseBuilder.AddTag(PropertyTag))
574       Объявляет — FChannelOverrideEntityImportParams OverrideParams{ ChannelOverrideName, BuiltInComponentTypes->WeightResult };
575       Вызывает OverrideRegistry->ImportEntityImpl(OverrideParams, Params, OutImportedEntity)
578   Иначе
580     Если (ActiveChannelsMask[ChannelOverrideIndex])
582       Вызывает OutImportedEntity->AddBuilder(InBaseBuilder.AddTag(PropertyTag))
584       Объявляет — FChannelOverrideEntityImportParams OverrideParams{ ChannelOverrideName, BuiltInComponentTypes->DoubleResult[ChannelOverrideIndex] };
585       Вызывает OverrideRegistry->ImportEntityImpl(OverrideParams, Params, OutImportedEntity)
588   Завершает вызов без значения
592 Вызывает OutImportedEntity->AddBuilder( InBaseBuilder .AddConditional(BuiltInComponentTypes->DoubleChannel[0], &Translation[0], ActiveChannelsMask[0] && !IsChannelOverriden(OverrideRegistry, TEXT("Location.X"))) .AddConditional(BuiltInComponentTypes->DoubleChannel[1], &Translation[1], ActiveChannelsMask[1] && !IsChannelOverriden(OverrideRegistry, TEXT("Location.Y"))) .AddConditional(BuiltInComponentTypes->DoubleChannel[2], &Translation[2], ActiveChannelsMask[2] && !IsChannelOverriden(OverrideRegistry, TEXT("Location.Z"))) .AddConditional(RotationChannel[0], &Rotation[0], ActiveChannelsMask[3] && !IsChannelOverriden(OverrideRegistry, TEXT("Rotation.X"))) .AddConditional(RotationChannel[1], &Rotation[1], ActiveChannelsMask[4] && !IsChannelOverriden(OverrideRegistry, TEXT("Rotation.Y"))) .AddConditional(RotationChannel[2], &Rotation[2], ActiveChannelsMask[5] && !IsChannelOverriden(OverrideRegistry, TEXT("Rotation.Z"))) .AddConditional(BuiltInComponentTypes->DoubleChannel[6], &Scale[0], ActiveChannelsMask[6] && !IsChannelOverriden(OverrideRegistry, TEXT("Scale.X"))) .AddConditional(BuiltInComponentTypes->DoubleChannel[7], &Scale[1], ActiveChannelsMask[7] && !IsChannelOverriden(OverrideRegistry, TEXT("Scale.Y"))) .AddConditional(BuiltInComponentTypes->DoubleChannel[8], &Scale[2], ActiveChannelsMask[8] && !IsChannelOverriden(OverrideRegistry, TEXT("Scale.Z"))) .AddConditional(BuiltInComponentTypes->WeightChannel, &ManualWeight, EnumHasAnyFlags(Channels, EMovieSceneTransformChannel::Weight) && ManualWeight.HasAnyData() && !IsChannelOverriden(OverrideRegistry, TEXT("Weight"))) .AddTag(PropertyTag) )
```

<a id="sym-1477666"></a>

## UMovieScene3DTransformSection::PopulateConstraintEntities

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 608 · function

```
void UMovieScene3DTransformSection::PopulateConstraintEntities(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 608–625

```
610 Вызывает check(Constraints)
612 Объявляет — using namespace UE::MovieScene;
614 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
619 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints->ConstraintsChannels.Num(); ++ConstraintIndex)
622   Объявляет — const uint32 EntityID = ConstraintIndex | ConstraintTypeMask;
623   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, this, EntityID, MetaDataIndex)
```

<a id="sym-1477667"></a>

## UMovieScene3DTransformSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 628 · function

```
bool UMovieScene3DTransformSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 628–643

```
630 Если (Constraints)
632   Вызывает PopulateConstraintEntities(EffectiveRange, InMetaData, OutFieldBuilder)
634 Если (OverrideRegistry)
637   Вызывает OverrideRegistry->PopulateEvaluationFieldImpl(EffectiveRange, InMetaData, OutFieldBuilder, *this)
642 Возвращает false
```

<a id="sym-1477668"></a>

## UMovieScene3DTransformSection::ImportConstraintEntity

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 645 · function

```
void UMovieScene3DTransformSection::ImportConstraintEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 645–677

```
647 Объявляет — using namespace UE::MovieScene;
649 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
650 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
653 Объявляет — FGuid ObjectBindingID = Params.GetObjectBindingID();
654 Если (ObjectBindingID.IsValid())
657   Объявляет — const int32 ConstraintIndex = static_cast<int32>(Params.EntityID & ~ConstraintTypeMask);
659   Вызывает checkf(Constraints->ConstraintsChannels.IsValidIndex(ConstraintIndex), TEXT("Encoded constraint (%d) index is not valid within array size %d. Data must have been manipulated without re-compilaition."), ConstraintIndex, Constraints->ConstraintsChannels.Num())
661   Если (Constraints->ConstraintsChannels[ConstraintIndex].GetConstraint().Get())
663     Объявляет — FGuid ConstraintID = Constraints->ConstraintsChannels[ConstraintIndex].GetConstraint()->ConstraintID;
666     Объявляет — FConstraintComponentData ComponentData;
667     Записывает в ComponentData.ConstraintID значение ConstraintID
668     Записывает в ComponentData.Section значение this
669     Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponentTypes->BoundObjectResolver, MovieSceneHelpers::ResolveSceneComponentBoundObject) .Add(BuiltInComponentTypes->GenericObjectBinding, ObjectBindingID) .Add(TrackComponents->ConstraintChannel, ComponentData) )
```

<a id="sym-1477669"></a>

## UMovieScene3DTransformSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 679 · function

```
void UMovieScene3DTransformSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 679–703

```
681 Объявляет — using namespace UE::MovieScene;
683 Если ((Params.EntityID & ConstraintTypeMask) != 0 && Constraints)
685   Вызывает ImportConstraintEntity(EntityLinker, Params, OutImportedEntity)
686   Завершает вызов без значения
689 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
690 Объявляет — UMovieScenePropertyTrack* Track = GetTypedOuter<UMovieScenePropertyTrack>();
692 Вызывает check(Track)
694 Объявляет — FGuid ObjectBindingID = Params.GetObjectBindingID();
696 Объявляет — auto BaseBuilder = FEntityBuilder() .Add(BuiltInComponentTypes->PropertyBinding, Track->GetPropertyBinding()) // 3D Transform tracks use a scene component binding by default. Every other transform property track must be bound directly to the object. .AddConditional(BuiltInComponentTypes->BoundObjectResolver, MovieSceneHelpers::ResolveSceneComponentBoundObject, Track->IsA<UMovieScene3DTransformTrack>()) .AddConditional(BuiltInComponentTypes->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid());
702 Вызывает BuildEntity(BaseBuilder, EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1477670"></a>

## UMovieScene3DTransformSection::InterrogateEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 705 · function

```
void UMovieScene3DTransformSection::InterrogateEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 705–713

```
707 Объявляет — using namespace UE::MovieScene;
709 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
711 Объявляет — auto BaseBuilder = FEntityBuilder().AddDefaulted(BuiltInComponentTypes->EvalTime);
712 Вызывает BuildEntity(BaseBuilder, EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1477671"></a>

## UMovieScene3DTransformSection::GetMask

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 715 · function

```
FMovieSceneTransformMask UMovieScene3DTransformSection::GetMask() const
```

AST · строки 715–718

```
717 Возвращает TransformMask
```

<a id="sym-1477672"></a>

## UMovieScene3DTransformSection::SetMask

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 720 · function

```
void UMovieScene3DTransformSection::SetMask(FMovieSceneTransformMask NewMask)
```

AST · строки 720–724

```
722 Записывает в TransformMask значение NewMask
723 Записывает в ChannelProxy значение nullptr
```

<a id="sym-1477673"></a>

## UMovieScene3DTransformSection::GetMaskByName

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 726 · function

```
FMovieSceneTransformMask UMovieScene3DTransformSection::GetMaskByName(const FName & InName) const
```

AST · строки 726–783

```
728 Если (InName.ToString() == NSLOCTEXT("MovieSceneTransformSection", "Location", "Location").ToString())
730   Возвращает EMovieSceneTransformChannel::Translation
732 Иначе
732   Если (InName == TEXT("Location.X"))
734     Возвращает EMovieSceneTransformChannel::TranslationX
736   Иначе
736     Если (InName == TEXT("Location.Y"))
738       Возвращает EMovieSceneTransformChannel::TranslationY
740     Иначе
740       Если (InName == TEXT("Location.Z"))
742         Возвращает EMovieSceneTransformChannel::TranslationZ
744       Иначе
744         Если (InName.ToString() == NSLOCTEXT("MovieSceneTransformSection", "Rotation", "Rotation").ToString())
746           Возвращает EMovieSceneTransformChannel::Rotation
748         Иначе
748           Если (InName == TEXT("Rotation.X"))
750             Возвращает EMovieSceneTransformChannel::RotationX
752           Иначе
752             Если (InName == TEXT("Rotation.Y"))
754               Возвращает EMovieSceneTransformChannel::RotationY
756             Иначе
756               Если (InName == TEXT("Rotation.Z"))
758                 Возвращает EMovieSceneTransformChannel::RotationZ
760               Иначе
760                 Если (InName.ToString() == NSLOCTEXT("MovieSceneTransformSection", "Scale", "Scale").ToString())
762                   Возвращает EMovieSceneTransformChannel::Scale
764                 Иначе
764                   Если (InName == TEXT("Scale.X"))
766                     Возвращает EMovieSceneTransformChannel::ScaleX
768                   Иначе
768                     Если (InName == TEXT("Scale.Y"))
770                       Возвращает EMovieSceneTransformChannel::ScaleY
772                     Иначе
772                       Если (InName == TEXT("Scale.Z"))
774                         Возвращает EMovieSceneTransformChannel::ScaleZ
777 Объявляет — FString ConstraintString = NSLOCTEXT("MovieSceneTransformSection", "Constraint", "Constraint").ToString();
778 Если (InName.ToString().Contains(ConstraintString))
780   Возвращает EMovieSceneTransformChannel::None
782 Возвращает EMovieSceneTransformChannel::All
```

<a id="sym-1477674"></a>

## UMovieScene3DTransformSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 785 · function

```
EMovieSceneChannelProxyType UMovieScene3DTransformSection::CacheChannelProxy()
```

AST · строки 785–870

```
787 Объявляет — using namespace UE::MovieScene;
789 Объявляет — FMovieSceneChannelProxyData Channels;
791 Ветка препроцессора — #if WITH_EDITOR
793   Объявляет — auto GetValidConstraint = [](FConstraintAndActiveChannel& ConstraintChannel) { return ConstraintChannel.GetConstraint().Get(); };
800 Объявляет — int32 NumConstraints = 0;
801 Если (Constraints)
803   Перебор — for (FConstraintAndActiveChannel& ConstraintChannel : Constraints->ConstraintsChannels)
805     Ветка препроцессора — #if WITH_EDITOR
806       Объявляет — TWeakObjectPtr<UTickableConstraint> WeakConstraint = GetValidConstraint(ConstraintChannel);
807       Если (WeakConstraint.IsValid())
809         Объявляет — FText ConstraintGroup = NSLOCTEXT("MovieSceneTransformSection", "Constraints", "Constraints");
810         Объявляет — const FName& ConstraintName = WeakConstraint->GetFName();
811         Записывает в ConstraintChannel.ActiveChannel.ExtraLabel значение [WeakConstraint] { if (WeakConstraint.IsValid()) { constexpr TCHAR ParentChildDelimiter[] = TEXT("|"); FString ParentStr; WeakConstraint->GetLabel().Split(ParentChildDelimiter, &ParentStr, nullptr); if (!ParentStr.IsEmpty()) { return ParentStr; } } static const FString DummyStr; return DummyStr; }
825         Объявляет — const FText DisplayText = FText::FromString(WeakConstraint->GetTypeLabel());
826         Объявляет — FMovieSceneChannelMetaData MetaData(ConstraintName, DisplayText, ConstraintGroup, true /*bInEnabled*/);
827         Записывает в MetaData.SortOrder значение NumConstraints++
828         Записывает в MetaData.bCanCollapseToTrack значение false
829         Вызывает Channels.Add(ConstraintChannel.ActiveChannel, MetaData, TMovieSceneExternalValue<bool>())
831       Ветка препроцессора — #else
832         Вызывает Channels.Add(ConstraintChannel.ActiveChannel)
838 Ветка препроцессора — #if WITH_EDITOR
840   Объявляет — F3DTransformChannelEditorData EditorData(TransformMask.GetChannels(), NumConstraints);
842   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Location.X"), Translation[0], EditorData.MetaData[0], EditorData.ExternalValues[0])
843   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Location.Y"), Translation[1], EditorData.MetaData[1], EditorData.ExternalValues[1])
844   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Location.Z"), Translation[2], EditorData.MetaData[2], EditorData.ExternalValues[2])
845   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Rotation.X"), Rotation[0], EditorData.MetaData[3], EditorData.ExternalValues[3])
846   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Rotation.Y"), Rotation[1], EditorData.MetaData[4], EditorData.ExternalValues[4])
847   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Rotation.Z"), Rotation[2], EditorData.MetaData[5], EditorData.ExternalValues[5])
848   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Scale.X"), Scale[0], EditorData.MetaData[6], EditorData.ExternalValues[6])
849   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Scale.Y"), Scale[1], EditorData.MetaData[7], EditorData.ExternalValues[7])
850   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Scale.Z"), Scale[2], EditorData.MetaData[8], EditorData.ExternalValues[8])
851   Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Weight"), ManualWeight, EditorData.MetaData[9], EditorData.WeightExternalValue)
853   Ветка препроцессора — #else
855     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Location.X"), Translation[0])
856     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Location.Y"), Translation[1])
857     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Location.Z"), Translation[2])
858     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Rotation.X"), Rotation[0])
859     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Rotation.Y"), Rotation[1])
860     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Rotation.Z"), Rotation[2])
861     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Scale.X"), Scale[0])
862     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Scale.Y"), Scale[1])
863     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Scale.Z"), Scale[2])
864     Вызывает AddChannelProxy(Channels, OverrideRegistry, TEXT("Weight"), ManualWeight)
868 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
869 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-1477675"></a>

## UMovieScene3DTransformSection::CacheChannelProxy::__anon29847c450302

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 794 · function

```
UMovieScene3DTransformSection::CacheChannelProxy::__anon29847c450302(FConstraintAndActiveChannel& ConstraintChannel)
```

Лямбда AST · строки 794–796

```
793 Захват лямбды — []
795 Возвращает ConstraintChannel.GetConstraint().Get()
```

<a id="sym-1477676"></a>

## UMovieScene3DTransformSection::CacheChannelProxy::__anon29847c450402

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 812 · function

```
UMovieScene3DTransformSection::CacheChannelProxy::__anon29847c450402
```

Лямбда AST · строки 812–824

```
811 Захват лямбды — [WeakConstraint]
813 Если (WeakConstraint.IsValid())
815   Объявляет — constexpr TCHAR ParentChildDelimiter[] = TEXT("|");
816   Объявляет — FString ParentStr;
816   Вызывает WeakConstraint->GetLabel().Split(ParentChildDelimiter, &ParentStr, nullptr)
817   Если (!ParentStr.IsEmpty())
819     Возвращает ParentStr
822 Объявляет — static const FString DummyStr;
823 Возвращает DummyStr
```

<a id="sym-1477677"></a>

## UMovieScene3DTransformSection::GetKeyStruct

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 876 · function

```
TSharedPtr<FStructOnScope> UMovieScene3DTransformSection::GetKeyStruct(TArrayView<const FKeyHandle> KeyHandles)
```

AST · строки 876–1087

```
878 Если (!ChannelProxy)
880   Вызывает GetChannelProxy()
883 Объявляет — FMovieSceneChannelHandle LocationXChannel, LocationYChannel, LocationZChannel;
884 Объявляет — FMovieSceneChannelHandle RotationXChannel, RotationYChannel, RotationZChannel;
885 Объявляет — FMovieSceneChannelHandle ScaleXChannel, ScaleYChannel, ScaleZChannel;
887 Ветка препроцессора — #if WITH_EDITOR
888   Записывает в LocationXChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Location.X")
889   Записывает в LocationYChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Location.Y")
890   Записывает в LocationZChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Location.Z")
892   Записывает в RotationXChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Rotation.X")
893   Записывает в RotationYChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Rotation.Y")
894   Записывает в RotationZChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Rotation.Z")
896   Записывает в ScaleXChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Scale.X")
897   Записывает в ScaleYChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Scale.Y")
898   Записывает в ScaleZChannel значение ChannelProxy->GetChannelByName<FMovieSceneDoubleChannel>("Scale.Z")
901 Объявляет — int32 AnyLocationKeys = 0;
902 Объявляет — int32 AnyRotationKeys = 0;
903 Объявляет — int32 AnyScaleKeys = 0;
905 Объявляет — TOptional<TTuple<FKeyHandle, FFrameNumber>> LocationKeys[3];
906 Если (LocationXChannel.Get())
908   Записывает в LocationKeys[0] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(LocationXChannel.Get()), KeyHandles)
909   Операция — AnyLocationKeys++
911 Если (LocationYChannel.Get())
913   Записывает в LocationKeys[1] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(LocationYChannel.Get()), KeyHandles)
914   Операция — AnyLocationKeys++
916 Если (LocationZChannel.Get())
918   Записывает в LocationKeys[2] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(LocationZChannel.Get()), KeyHandles)
919   Операция — AnyLocationKeys++
922 Объявляет — TOptional<TTuple<FKeyHandle, FFrameNumber>> RotationKeys[3];
923 Если (RotationXChannel.Get())
925   Записывает в RotationKeys[0] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(RotationXChannel.Get()), KeyHandles)
926   Операция — AnyRotationKeys++
928 Если (RotationYChannel.Get())
930   Записывает в RotationKeys[1] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(RotationYChannel.Get()), KeyHandles)
931   Операция — AnyRotationKeys++
933 Если (RotationZChannel.Get())
935   Записывает в RotationKeys[2] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(RotationZChannel.Get()), KeyHandles)
936   Операция — AnyRotationKeys++
939 Объявляет — TOptional<TTuple<FKeyHandle, FFrameNumber>> ScaleKeys[3];
940 Если (ScaleXChannel.Get())
942   Записывает в ScaleKeys[0] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(ScaleXChannel.Get()), KeyHandles)
943   Операция — AnyScaleKeys++
945 Если (ScaleYChannel.Get())
947   Записывает в ScaleKeys[1] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(ScaleYChannel.Get()), KeyHandles)
948   Операция — AnyScaleKeys++
950 Если (ScaleZChannel.Get())
952   Записывает в ScaleKeys[2] значение FMovieSceneChannelValueHelper::FindFirstKey(static_cast<FMovieSceneDoubleChannel*>(ScaleZChannel.Get()), KeyHandles)
953   Операция — AnyScaleKeys++
957 Если (AnyLocationKeys + AnyRotationKeys + AnyScaleKeys > 1)
959   Объявляет — TSharedRef<FStructOnScope> KeyStruct = MakeShareable(new FStructOnScope(FMovieScene3DTransformKeyStruct::StaticStruct()));
960   Объявляет — auto Struct = (FMovieScene3DTransformKeyStruct*)KeyStruct->GetStructMemory();
962   Если (LocationKeys[0].IsSet())
964     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(LocationXChannel.GetChannelIndex()), &Struct->Location.X, LocationKeys[0]))
967   Если (LocationKeys[1].IsSet())
969     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(LocationYChannel.GetChannelIndex()), &Struct->Location.Y, LocationKeys[1]))
972   Если (LocationKeys[2].IsSet())
974     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(LocationZChannel.GetChannelIndex()), &Struct->Location.Z, LocationKeys[2]))
977   Если (RotationKeys[0].IsSet())
979     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(RotationXChannel.GetChannelIndex()), &Struct->Rotation.Roll, RotationKeys[0]))
982   Если (RotationKeys[1].IsSet())
984     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(RotationYChannel.GetChannelIndex()), &Struct->Rotation.Pitch, RotationKeys[1]))
987   Если (RotationKeys[2].IsSet())
989     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(RotationZChannel.GetChannelIndex()), &Struct->Rotation.Yaw, RotationKeys[2]))
992   Если (ScaleKeys[0].IsSet())
994     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(ScaleXChannel.GetChannelIndex()), &Struct->Scale.X, ScaleKeys[0]))
997   Если (ScaleKeys[1].IsSet())
999     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(ScaleYChannel.GetChannelIndex()), &Struct->Scale.Y, ScaleKeys[1]))
1002   Если (ScaleKeys[2].IsSet())
1004     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(ScaleZChannel.GetChannelIndex()), &Struct->Scale.Z, ScaleKeys[2]))
1007   Вызывает Struct->KeyStructInterop.SetStartingValues()
1008   Записывает в Struct->Time значение Struct->KeyStructInterop.GetUnifiedKeyTime().Get(0)
1009   Возвращает KeyStruct
1012 Если (AnyLocationKeys)
1014   Объявляет — TSharedRef<FStructOnScope> KeyStruct = MakeShareable(new FStructOnScope(FMovieScene3DLocationKeyStruct::StaticStruct()));
1015   Объявляет — auto Struct = (FMovieScene3DLocationKeyStruct*)KeyStruct->GetStructMemory();
1017   Если (LocationKeys[0].IsSet())
1019     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(LocationXChannel.GetChannelIndex()), &Struct->Location.X, LocationKeys[0]))
1022   Если (LocationKeys[1].IsSet())
1024     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(LocationYChannel.GetChannelIndex()), &Struct->Location.Y, LocationKeys[1]))
1027   Если (LocationKeys[2].IsSet())
1029     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(LocationZChannel.GetChannelIndex()), &Struct->Location.Z, LocationKeys[2]))
1032   Вызывает Struct->KeyStructInterop.SetStartingValues()
1033   Записывает в Struct->Time значение Struct->KeyStructInterop.GetUnifiedKeyTime().Get(0)
1034   Возвращает KeyStruct
1037 Если (AnyRotationKeys)
1039   Объявляет — TSharedRef<FStructOnScope> KeyStruct = MakeShareable(new FStructOnScope(FMovieScene3DRotationKeyStruct::StaticStruct()));
1040   Объявляет — auto Struct = (FMovieScene3DRotationKeyStruct*)KeyStruct->GetStructMemory();
1042   Если (RotationKeys[0].IsSet())
1044     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(RotationXChannel.GetChannelIndex()), &Struct->Rotation.Roll, RotationKeys[0]))
1047   Если (RotationKeys[1].IsSet())
1049     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(RotationYChannel.GetChannelIndex()), &Struct->Rotation.Pitch, RotationKeys[1]))
1052   Если (RotationKeys[2].IsSet())
1054     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(RotationZChannel.GetChannelIndex()), &Struct->Rotation.Yaw, RotationKeys[2]))
1057   Вызывает Struct->KeyStructInterop.SetStartingValues()
1058   Записывает в Struct->Time значение Struct->KeyStructInterop.GetUnifiedKeyTime().Get(0)
1059   Возвращает KeyStruct
1062 Если (AnyScaleKeys)
1064   Объявляет — TSharedRef<FStructOnScope> KeyStruct = MakeShareable(new FStructOnScope(FMovieScene3DScaleKeyStruct::StaticStruct()));
1065   Объявляет — auto Struct = (FMovieScene3DScaleKeyStruct*)KeyStruct->GetStructMemory();
1067   Если (ScaleKeys[0].IsSet())
1069     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(ScaleXChannel.GetChannelIndex()), &Struct->Scale.X, ScaleKeys[0]))
1072   Если (ScaleKeys[1].IsSet())
1074     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(ScaleYChannel.GetChannelIndex()), &Struct->Scale.Y, ScaleKeys[1]))
1077   Если (ScaleKeys[2].IsSet())
1079     Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneDoubleChannel>(ScaleZChannel.GetChannelIndex()), &Struct->Scale.Z, ScaleKeys[2]))
1081   Вызывает Struct->KeyStructInterop.SetStartingValues()
1082   Записывает в Struct->Time значение Struct->KeyStructInterop.GetUnifiedKeyTime().Get(0)
1083   Возвращает KeyStruct
1086 Возвращает nullptr
```

<a id="sym-1477678"></a>

## UMovieScene3DTransformSection::GetUseQuaternionInterpolation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1089 · function

```
bool UMovieScene3DTransformSection::GetUseQuaternionInterpolation() const
```

AST · строки 1089–1092

```
1091 Возвращает bUseQuaternionInterpolation
```

<a id="sym-1477679"></a>

## UMovieScene3DTransformSection::SetUseQuaternionInterpolation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1094 · function

```
void UMovieScene3DTransformSection::SetUseQuaternionInterpolation(bool bInUseQuaternionInterpolation)
```

Выполняет присваивание bUseQuaternionInterpolation из bInUseQuaternionInterpolation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1094–1097

```
1096 Записывает в bUseQuaternionInterpolation значение bInUseQuaternionInterpolation
```

<a id="sym-1477680"></a>

## UMovieScene3DTransformSection::ShowCurveForChannel

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1099 · function

```
bool UMovieScene3DTransformSection::ShowCurveForChannel(const void * ChannelPtr) const
```

AST · строки 1099–1106

```
1101 Если (GetUseQuaternionInterpolation())
1103   Возвращает ChannelPtr != &Rotation[0] && ChannelPtr != &Rotation[1] && ChannelPtr != &Rotation[2]
1105 Возвращает true
```

<a id="sym-1477681"></a>

## UMovieScene3DTransformSection::SetBlendType

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1108 · function

```
void UMovieScene3DTransformSection::SetBlendType(EMovieSceneBlendType InBlendType)
```

AST · строки 1108–1126

```
1110 Вызывает Super::SetBlendType(InBlendType)
1111 Если (GetSupportedBlendTypes().Contains(InBlendType))
1113   Если (InBlendType == EMovieSceneBlendType::Absolute)
1115     Вызывает Scale[0].SetDefault(1.f)
1116     Вызывает Scale[1].SetDefault(1.f)
1117     Вызывает Scale[2].SetDefault(1.f)
1119   Иначе
1119     Если (InBlendType == EMovieSceneBlendType::Additive || InBlendType == EMovieSceneBlendType::Relative)
1121       Вызывает Scale[0].SetDefault(0.f)
1122       Вызывает Scale[1].SetDefault(0.f)
1123       Вызывает Scale[2].SetDefault(0.f)
```

<a id="sym-1477682"></a>

## UMovieScene3DTransformSection::HasConstraintChannel

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1128 · function

```
bool UMovieScene3DTransformSection::HasConstraintChannel(const FGuid & InGuid) const
```

AST · строки 1128–1138

```
1130 Если (Constraints)
1132   Возвращает Constraints->ConstraintsChannels.ContainsByPredicate([InGuid](const FConstraintAndActiveChannel& InChannel) { return InChannel.GetConstraint().Get() ? InChannel.GetConstraint()->ConstraintID == InGuid : false; })
1137 Возвращает false
```

<a id="sym-1477683"></a>

## UMovieScene3DTransformSection::HasConstraintChannel::__anon29847c450502

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1133 · function

```
UMovieScene3DTransformSection::HasConstraintChannel::__anon29847c450502(const FConstraintAndActiveChannel& InChannel)
```

Лямбда AST · строки 1133–1135

```
1132 Захват лямбды — [InGuid]
1134 Возвращает InChannel.GetConstraint().Get() ? InChannel.GetConstraint()->ConstraintID == InGuid : false
```

<a id="sym-1477684"></a>

## UMovieScene3DTransformSection::GetConstraintChannel

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1140 · function

```
FConstraintAndActiveChannel * UMovieScene3DTransformSection::GetConstraintChannel(const FGuid & InConstraintID)
```

AST · строки 1140–1151

```
1142 Если (Constraints)
1144   Объявляет — const int32 Index = Constraints->ConstraintsChannels.IndexOfByPredicate([InConstraintID](const FConstraintAndActiveChannel& InChannel) { return InChannel.GetConstraint().Get() ? InChannel.GetConstraint()->ConstraintID == InConstraintID : false; });
1148   Возвращает (Index != INDEX_NONE) ? &(Constraints->ConstraintsChannels[Index]) : nullptr
1150 Возвращает nullptr
```

<a id="sym-1477685"></a>

## UMovieScene3DTransformSection::GetConstraintChannel::__anon29847c450602

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1145 · function

```
UMovieScene3DTransformSection::GetConstraintChannel::__anon29847c450602(const FConstraintAndActiveChannel& InChannel)
```

Лямбда AST · строки 1145–1147

```
1144 Захват лямбды — [InConstraintID]
1146 Возвращает InChannel.GetConstraint().Get() ? InChannel.GetConstraint()->ConstraintID == InConstraintID : false
```

<a id="sym-1477686"></a>

## UMovieScene3DTransformSection::GetConstraintsChannels

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1153 · function

```
TArray<FConstraintAndActiveChannel> & UMovieScene3DTransformSection::GetConstraintsChannels()
```

Границы Ctags · строки 1153–1161

```
1155 Объявляет — static TArray< FConstraintAndActiveChannel> EmptyChannels;
1156 Если (Constraints)
1158   Возвращает Constraints->ConstraintsChannels
1160 Возвращает EmptyChannels
```

<a id="sym-1477687"></a>

## UMovieScene3DTransformSection::GetConstraintsChannels

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1163 · function

```
const TArray<FConstraintAndActiveChannel> & UMovieScene3DTransformSection::GetConstraintsChannels() const
```

Границы Ctags · строки 1163–1171

```
1165 Объявляет — static TArray< FConstraintAndActiveChannel> EmptyChannels;
1166 Если (Constraints)
1168   Возвращает Constraints->ConstraintsChannels
1170 Возвращает EmptyChannels
```

<a id="sym-1477688"></a>

## UMovieScene3DTransformSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1173 · function

```
void UMovieScene3DTransformSection::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1173–1176

```
1175 Вызывает Super::PostLoad()
```

<a id="sym-1477689"></a>

## UMovieScene3DTransformSection::Modify

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1179 · function

```
bool UMovieScene3DTransformSection::Modify(bool bAlwaysMarkDirty)
```

AST · строки 1179–1190

```
1181 Объявляет — using namespace UE::MovieScene;
1182 Если (Constraints)
1184   Вызывает Constraints->SetFlags(RF_Transactional)
1185   Вызывает Constraints->Modify(bAlwaysMarkDirty)
1187 Объявляет — bool bModified = Super::Modify(bAlwaysMarkDirty);
1189 Возвращает bModified
```

<a id="sym-1477690"></a>

## UMovieScene3DTransformSection::PostDuplicate

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1192 · function

```
void UMovieScene3DTransformSection::PostDuplicate(bool bDuplicateForPIE)
```

Передаёт управление Super::PostDuplicate с аргументами bDuplicateForPIE. Сам вызов записан как отдельная инструкция.

AST · строки 1192–1195

```
1194 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1477691"></a>

## UMovieScene3DTransformSection::AddConstraintChannel

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1197 · function

```
void UMovieScene3DTransformSection::AddConstraintChannel(UTickableConstraint * InConstraint)
```

AST · строки 1197–1223

```
1199 Вызывает Modify()
1200 Если (!Constraints)
1202   Записывает в Constraints значение NewObject<UMovieScene3DTransformSectionConstraints>(this, NAME_None, RF_Public| RF_Transactional)
1204 Если (InConstraint && !HasConstraintChannel(InConstraint->ConstraintID))
1206   Вызывает Constraints->SetFlags(RF_Transactional)
1207   Вызывает Constraints->Modify()
1208   Объявляет — const int32 NewIndex = Constraints->ConstraintsChannels.Add(FConstraintAndActiveChannel(InConstraint));
1210   Объявляет — FMovieSceneConstraintChannel* ExistingChannel = &Constraints->ConstraintsChannels[NewIndex].ActiveChannel;
1214   Вызывает InConstraint->Rename(nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1216   Вызывает CacheChannelProxy()
1218   Если (OnConstraintChannelAdded.IsBound())
1220     Вызывает OnConstraintChannelAdded.Broadcast(this, ExistingChannel)
```

<a id="sym-1477692"></a>

## UMovieScene3DTransformSection::ReplaceConstraint

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1225 · function

```
void UMovieScene3DTransformSection::ReplaceConstraint(const FName InConstraintName,UTickableConstraint * InConstraint)
```

AST · строки 1225–1240

```
1227 Если (Constraints)
1229   Объявляет — const int32 Index = Constraints->ConstraintsChannels.IndexOfByPredicate([InConstraintName](const FConstraintAndActiveChannel& InChannel) { return InChannel.GetConstraint().Get() ? InChannel.GetConstraint()->GetFName() == InConstraintName : false; });
1233   Если (Index != INDEX_NONE)
1235     Вызывает Modify()
1236     Записывает в Constraints->ConstraintsChannels[Index].GetConstraint() значение InConstraint
1237     Вызывает CacheChannelProxy()
```

<a id="sym-1477693"></a>

## UMovieScene3DTransformSection::ReplaceConstraint::__anon29847c450702

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1230 · function

```
UMovieScene3DTransformSection::ReplaceConstraint::__anon29847c450702(const FConstraintAndActiveChannel& InChannel)
```

Лямбда AST · строки 1230–1232

```
1229 Захват лямбды — [InConstraintName]
1231 Возвращает InChannel.GetConstraint().Get() ? InChannel.GetConstraint()->GetFName() == InConstraintName : false
```

<a id="sym-1477694"></a>

## UMovieScene3DTransformSection::RemoveConstraintChannel

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1242 · function

```
void UMovieScene3DTransformSection::RemoveConstraintChannel(const UTickableConstraint * InConstraint)
```

AST · строки 1242–1262

```
1244 Если (bDoNotRemoveChannel == true)
1246   Завершает вызов без значения
1248 Если (Constraints)
1250   Объявляет — const int32 Index = Constraints->ConstraintsChannels.IndexOfByPredicate([InConstraint](const FConstraintAndActiveChannel& InChannel) { return InChannel.GetConstraint().Get() ? InChannel.GetConstraint().Get() == InConstraint : false; });
1255   Если (Constraints->ConstraintsChannels.IsValidIndex(Index))
1257     Вызывает Modify()
1258     Вызывает Constraints->ConstraintsChannels.RemoveAt(Index)
1259     Вызывает CacheChannelProxy()
```

<a id="sym-1477695"></a>

## UMovieScene3DTransformSection::RemoveConstraintChannel::__anon29847c450802

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1251 · function

```
UMovieScene3DTransformSection::RemoveConstraintChannel::__anon29847c450802(const FConstraintAndActiveChannel& InChannel)
```

Лямбда AST · строки 1251–1253

```
1250 Захват лямбды — [InConstraint]
1252 Возвращает InChannel.GetConstraint().Get() ? InChannel.GetConstraint().Get() == InConstraint : false
```

<a id="sym-1477696"></a>

## UMovieScene3DTransformSection::GetChannelOverrideRegistry

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1264 · function

```
UMovieSceneSectionChannelOverrideRegistry * UMovieScene3DTransformSection::GetChannelOverrideRegistry(bool bCreateIfMissing)
```

AST · строки 1264–1271

```
1266 Если (bCreateIfMissing && OverrideRegistry == nullptr)
1268   Записывает в OverrideRegistry значение NewObject<UMovieSceneSectionChannelOverrideRegistry>(this, NAME_None, RF_Transactional)
1270 Возвращает OverrideRegistry
```

<a id="sym-1477697"></a>

## UMovieScene3DTransformSection::GetChannelOverrideProviderTraits

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1273 · function

```
UE::MovieScene::FChannelOverrideProviderTraitsHandle UMovieScene3DTransformSection::GetChannelOverrideProviderTraits() const
```

AST · строки 1273–1302

```
1275 Операция — struct F3DTransformChannelOverrideProviderTraits : UE::MovieScene::FChannelOverrideProviderTraits { FName GetDefaultChannelTypeName(FName ChannelName) const override { if (ChannelName == TEXT("Weight")) { return FMovieSceneFloatChannel::StaticStruct()->GetFName(); } else { return FMovieSceneDoubleChannel::StaticStruct()->GetFName(); } } int32 GetChannelOverrideEntityID(FName ChannelName) const override { return UMovieScene3DTransformSection::ChannelOverrideNames.GetIndex(ChannelName); } FName GetChannelOverrideName(int32 EntityID) const override { return UMovieScene3DTransformSection::ChannelOverrideNames.GetChannelName(EntityID); } }
1300 Объявляет — F3DTransformChannelOverrideProviderTraits Traits;
1301 Возвращает UE::MovieScene::FChannelOverrideProviderTraitsHandle(Traits)
```

<a id="sym-1477698"></a>

## UMovieScene3DTransformSection::GetChannelOverrideProviderTraits::F3DTransformChannelOverrideProviderTraits::GetDefaultChannelTypeName

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1277 · function

```
FName UMovieScene3DTransformSection::GetChannelOverrideProviderTraits::F3DTransformChannelOverrideProviderTraits::GetDefaultChannelTypeName(FName ChannelName) const
```

AST · строки 1277–1287

```
1279 Если (ChannelName == TEXT("Weight"))
1281   Возвращает FMovieSceneFloatChannel::StaticStruct()->GetFName()
1283 Иначе
1285   Возвращает FMovieSceneDoubleChannel::StaticStruct()->GetFName()
```

<a id="sym-1477699"></a>

## UMovieScene3DTransformSection::GetChannelOverrideProviderTraits::F3DTransformChannelOverrideProviderTraits::GetChannelOverrideEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1289 · function

```
int32 UMovieScene3DTransformSection::GetChannelOverrideProviderTraits::F3DTransformChannelOverrideProviderTraits::GetChannelOverrideEntityID(FName ChannelName) const
```

Возвращает результат UMovieScene3DTransformSection::ChannelOverrideNames.GetIndex с аргументами ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1292

```
1291 Возвращает UMovieScene3DTransformSection::ChannelOverrideNames.GetIndex(ChannelName)
```

<a id="sym-1477700"></a>

## UMovieScene3DTransformSection::GetChannelOverrideProviderTraits::F3DTransformChannelOverrideProviderTraits::GetChannelOverrideName

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1294 · function

```
FName UMovieScene3DTransformSection::GetChannelOverrideProviderTraits::F3DTransformChannelOverrideProviderTraits::GetChannelOverrideName(int32 EntityID) const
```

Возвращает результат UMovieScene3DTransformSection::ChannelOverrideNames.GetChannelName с аргументами EntityID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1294–1297

```
1296 Возвращает UMovieScene3DTransformSection::ChannelOverrideNames.GetChannelName(EntityID)
```

<a id="sym-1477701"></a>

## UMovieScene3DTransformSection::OnConstraintsChanged

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1304 · function

```
void UMovieScene3DTransformSection::OnConstraintsChanged()
```

Выполняет присваивание ChannelProxy из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1304–1307

```
1306 Записывает в ChannelProxy значение nullptr
```

<a id="sym-1477702"></a>

## UMovieScene3DTransformSection::OnChannelOverridesChanged

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1309 · function

```
void UMovieScene3DTransformSection::OnChannelOverridesChanged()
```

Выполняет присваивание ChannelProxy из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1309–1312

```
1311 Записывает в ChannelProxy значение nullptr
```

<a id="sym-1477703"></a>

## UMovieScene3DTransformSection::PostPaste

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1317 · function

```
void UMovieScene3DTransformSection::PostPaste()
```

AST · строки 1317–1329

```
1319 Вызывает Super::PostPaste()
1321 Если (OverrideRegistry)
1323   Вызывает OverrideRegistry->OnPostPaste()
1325 Если (Constraints)
1327   Вызывает Constraints->ClearFlags(RF_Transient)
```

<a id="sym-1477704"></a>

## UMovieScene3DTransformSectionConstraints::PostEditUndo

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScene3DTransformSection.cpp, строка 1331 · function

```
void UMovieScene3DTransformSectionConstraints::PostEditUndo()
```

AST · строки 1331–1341

```
1333 Вызывает Super::PostEditUndo()
1334 Если (UMovieScene3DTransformSection* Section = GetTypedOuter<UMovieScene3DTransformSection>())
1336   Если (IMovieSceneConstrainedSection* ConstrainedSection = Cast<IMovieSceneConstrainedSection>(Section))
1338     Вызывает ConstrainedSection->OnConstraintsChanged()
```

<a id="sym-1477705"></a>

## UMovieSceneActorReferenceSection::UMovieSceneActorReferenceSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneActorReferenceSection.cpp, строка 13 · function

```
UMovieSceneActorReferenceSection::UMovieSceneActorReferenceSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–27

```
14 Инициализирует — : Super( ObjectInitializer )
16 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
18 Ветка препроцессора — #if WITH_EDITOR
20   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ActorReferenceData, FMovieSceneChannelMetaData())
22   Ветка препроцессора — #else
24     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ActorReferenceData)
```

<a id="sym-1477706"></a>

## UMovieSceneActorReferenceSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneActorReferenceSection.cpp, строка 29 · function

```
void UMovieSceneActorReferenceSection::PostLoad()
```

AST · строки 29–58

```
31 Вызывает Super::PostLoad()
33 Если (ActorGuidStrings_DEPRECATED.Num())
35   Объявляет — TArray<FGuid> Guids;
37   Перебор — for (const FString& ActorGuidString : ActorGuidStrings_DEPRECATED)
39     Объявляет — FGuid& ActorGuid = Guids[Guids.Emplace()];
40     Вызывает FGuid::Parse( ActorGuidString, ActorGuid)
43   Если (Guids.IsValidIndex(ActorGuidIndexCurve_DEPRECATED.GetDefaultValue()))
45     Объявляет — FMovieSceneObjectBindingID DefaultValue = UE::MovieScene::FRelativeObjectBindingID(Guids[ActorGuidIndexCurve_DEPRECATED.GetDefaultValue()]);
46     Вызывает ActorReferenceData.SetDefault(DefaultValue)
49   Цикл — for (auto It = ActorGuidIndexCurve_DEPRECATED.GetKeyIterator(); It; ++It)
51     Если (ensure(Guids.IsValidIndex(It->Value)))
53       Объявляет — FMovieSceneObjectBindingID BindingID = UE::MovieScene::FRelativeObjectBindingID(Guids[It->Value]);
54       Вызывает ActorReferenceData.UpgradeLegacyTime(this, It->Time, BindingID)
```

<a id="sym-1477707"></a>

## UMovieSceneActorReferenceSection::OnBindingIDsUpdated

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneActorReferenceSection.cpp, строка 60 · function

```
void UMovieSceneActorReferenceSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 60–87

```
62 Объявляет — UE::MovieScene::FFixedObjectBindingID DefaultFixedBindingID = ActorReferenceData.GetDefault().Object.ResolveToFixed(LocalSequenceID, SharedPlaybackState);
64 Если (OldFixedToNewFixedMap.Contains(DefaultFixedBindingID))
66   Вызывает Modify()
68   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy();
69   Объявляет — FMovieSceneActorReferenceKey NewDefaultValue = ActorReferenceData.GetDefault();
70   Записывает в NewDefaultValue.Object значение OldFixedToNewFixedMap[DefaultFixedBindingID].ConvertToRelative(LocalSequenceID, Hierarchy)
72   Вызывает ActorReferenceData.SetDefault(NewDefaultValue)
75 Перебор — for (FMovieSceneActorReferenceKey& Key : ActorReferenceData.GetData().GetValues())
77   Объявляет — UE::MovieScene::FFixedObjectBindingID KeyFixedBindingID = Key.Object.ResolveToFixed(LocalSequenceID, SharedPlaybackState);
79   Если (OldFixedToNewFixedMap.Contains(KeyFixedBindingID))
81     Вызывает Modify()
83     Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy();
84     Записывает в Key.Object значение OldFixedToNewFixedMap[KeyFixedBindingID].ConvertToRelative(LocalSequenceID, Hierarchy)
```

<a id="sym-1477708"></a>

## UMovieSceneActorReferenceSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneActorReferenceSection.cpp, строка 89 · function

```
void UMovieSceneActorReferenceSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 89–98

```
91 Объявляет — using namespace UE::MovieScene;
93 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
95 Вызывает FPropertyTrackEntityImportHelper(TracksComponents->ActorReference) .Add(TracksComponents->ActorReferenceChannel, &ActorReferenceData) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1477709"></a>

## UMovieSceneAudioSection::OnUseRepeatingCVarChanged

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 32 · function

```
void UMovieSceneAudioSection::OnUseRepeatingCVarChanged(IConsoleVariable *)
```

AST · строки 32–40

```
34 Вызывает check(IsInGameThread())
36 Вызывает ForEachObjectOfClass(UMovieSceneAudioSection::StaticClass(), [](UObject* Object) { CastChecked<UMovieSceneAudioSection>(Object)->UpdateCompletionMode(); })
```

<a id="sym-1477710"></a>

## UMovieSceneAudioSection::OnUseRepeatingCVarChanged::__anonebd99ae40102

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 37 · function

```
UMovieSceneAudioSection::OnUseRepeatingCVarChanged::__anonebd99ae40102(UObject* Object)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Вызывает CastChecked<UMovieSceneAudioSection>(Object)->UpdateCompletionMode()
```

<a id="sym-1477711"></a>

## UMovieSceneAudioSection::OnUsePlayUntilFinishedCVarChanged

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 52 · function

```
void UMovieSceneAudioSection::OnUsePlayUntilFinishedCVarChanged(IConsoleVariable *)
```

AST · строки 52–63

```
54 Вызывает check(IsInGameThread())
56 Вызывает ForEachObjectOfClass(UMovieSceneAudioSection::StaticClass(), [](UObject* Object) { UMovieSceneAudioSection* Section = CastChecked<UMovieSceneAudioSection>(Object); Section->Modify(); Section->UpdateCompletionMode(); Section->MarkAsChanged(); })
```

<a id="sym-1477712"></a>

## UMovieSceneAudioSection::OnUsePlayUntilFinishedCVarChanged::__anonebd99ae40202

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 57 · function

```
UMovieSceneAudioSection::OnUsePlayUntilFinishedCVarChanged::__anonebd99ae40202(UObject* Object)
```

Лямбда AST · строки 57–62

```
56 Захват лямбды — []
58 Объявляет — UMovieSceneAudioSection* Section = CastChecked<UMovieSceneAudioSection>(Object);
59 Вызывает Section->Modify()
60 Вызывает Section->UpdateCompletionMode()
61 Вызывает Section->MarkAsChanged()
```

<a id="sym-1477713"></a>

## FAudioChannelEditorData::FAudioChannelEditorData

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 83 · function

```
FAudioChannelEditorData::FAudioChannelEditorData()
```

AST · строки 83–88

```
85 Вызывает Data[0].SetIdentifiers("Volume", NSLOCTEXT("MovieSceneAudioSection", "SoundVolumeText", "Volume"))
86 Вызывает Data[1].SetIdentifiers("Pitch", NSLOCTEXT("MovieSceneAudioSection", "PitchText", "Pitch"))
87 Вызывает Data[2].SetIdentifiers("AttachActor", NSLOCTEXT("MovieSceneAudioSection", "AttachActorText", "Attach"))
```

<a id="sym-1477714"></a>

## __anonebd99ae40311::GetStartOffsetAtTrimTime

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 99 · function

```
FFrameNumber __anonebd99ae40311::GetStartOffsetAtTrimTime(FQualifiedFrameTime TrimTime,FFrameNumber StartOffset,FFrameNumber StartFrame)
```

AST · строки 99–102

```
101 Возвращает StartOffset + TrimTime.Time.FrameNumber - StartFrame
```

<a id="sym-1477715"></a>

## UE::MovieScene::EncodeEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 121 · function

```
uint32 UE::MovieScene::EncodeEntityID(int32 InIndex,EAudioSectionEntityType InEntityType)
```

AST · строки 121–125

```
123 Вызывает check(InIndex >= 0 && InIndex < int32(0x00FFFFFF))
124 Возвращает static_cast<uint32>(InIndex) | ((uint8)InEntityType << 24)
```

<a id="sym-1477716"></a>

## UE::MovieScene::DecodeEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 126 · function

```
void UE::MovieScene::DecodeEntityID(uint32 InEntityID,int32 & OutIndex,EAudioSectionEntityType & OutEntityType)
```

AST · строки 126–130

```
128 Записывает в OutIndex значение static_cast<int32>(InEntityID & 0x00FFFFFF)
129 Записывает в OutEntityType значение (EAudioSectionEntityType)(InEntityID >> 24)
```

<a id="sym-1477717"></a>

## UMovieSceneAudioSection::UMovieSceneAudioSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 134 · function

```
UMovieSceneAudioSection::UMovieSceneAudioSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 134–158

```
135 Инициализирует — : Super( ObjectInitializer )
137 Записывает в Sound значение nullptr
138 Записывает в StartOffset_DEPRECATED значение AudioDeprecatedMagicNumber
139 Записывает в AudioStartTime_DEPRECATED значение AudioDeprecatedMagicNumber
140 Записывает в AudioDilationFactor_DEPRECATED значение AudioDeprecatedMagicNumber
141 Записывает в AudioVolume_DEPRECATED значение AudioDeprecatedMagicNumber
142 Записывает в bLooping значение true
143 Записывает в bRepeating значение false
144 Записывает в bSuppressSubtitles значение false
145 Записывает в bOverrideAttenuation значение false
146 Записывает в BlendType значение EMovieSceneBlendType::Absolute
148 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
152 Записывает в CachedCompletionMode значение EvalOptions.CompletionMode
154 Вызывает SoundVolume.SetDefault(1.f)
155 Вызывает PitchMultiplier.SetDefault(1.f)
157 Вызывает UpdateCompletionMode()
```

<a id="sym-1477718"></a>

## MovieSceneAudioSectionPrivate::IsDeterministic

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 165 · function

```
bool MovieSceneAudioSectionPrivate::IsDeterministic(const USoundNode * Node)
```

AST · строки 165–186

```
167 Если (!Node)
169   Возвращает true
172 Если (Node->IsA<USoundNodeRandom>() || Node->IsA<USoundNodeBranch>())
174   Возвращает false
177 Перебор — for (const USoundNode* Child : Node->ChildNodes)
179   Если (!IsDeterministic(Child))
181     Возвращает false
185 Возвращает true
```

<a id="sym-1477719"></a>

## MovieSceneAudioSectionPrivate::IsPlayUntilFinishedCompatible

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 188 · function

```
bool MovieSceneAudioSectionPrivate::IsPlayUntilFinishedCompatible(const USoundBase * Sound)
```

AST · строки 188–204

```
190 Если (!Sound || !Sound->IsOneShot())
192   Возвращает false
195 Если (Sound->IsA<USoundCue>())
197   Объявляет — const USoundCue* Cue = CastChecked<USoundCue>(Sound);
199   Возвращает IsDeterministic(Cue->FirstNode)
203 Возвращает true
```

<a id="sym-1477720"></a>

## MovieSceneAudioSectionPrivate::AddInputChannels

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 207 · function

```
void MovieSceneAudioSectionPrivate::AddInputChannels(UMovieSceneAudioSection * InSection,FMovieSceneChannelProxyData & InChannelProxyData)
```

AST · строки 207–221

```
209 Вызывает InSection->ForEachInput([&InChannelProxyData](FName InName, const ChannelType& InChannel) { #if WITH_EDITOR FMovieSceneChannelMetaData Data; FText TextName = FText::FromName(InName); Data.SetIdentifiers(FName(InName.ToString() + GetGeneratedTypeName<ChannelType>()), TextName, TextName); InChannelProxyData.Add(const_cast<ChannelType&>(InChannel), Data, TMovieSceneExternalValue<ValueType>::Make()); #else //WITH_EDITOR InChannelProxyData.Add(const_cast<ChannelType&>(InChannel)); #endif //WITH_EDITOR })
```

<a id="sym-1477721"></a>

## MovieSceneAudioSectionPrivate::AddInputChannels::__anonebd99ae40402

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 210 · function

```
MovieSceneAudioSectionPrivate::AddInputChannels::__anonebd99ae40402(FName InName, const ChannelType& InChannel)
```

Лямбда AST · строки 210–220

```
209 Захват лямбды — [&InChannelProxyData]
211 Ветка препроцессора — #if WITH_EDITOR
212   Объявляет — FMovieSceneChannelMetaData Data;
213   Объявляет — FText TextName = FText::FromName(InName);
214   Вызывает Data.SetIdentifiers(FName(InName.ToString() + GetGeneratedTypeName<ChannelType>()), TextName, TextName)
215   Вызывает InChannelProxyData.Add(const_cast<ChannelType&>(InChannel), Data, TMovieSceneExternalValue<ValueType>::Make())
216   Ветка препроцессора — #else //WITH_EDITOR
217     Вызывает InChannelProxyData.Add(const_cast<ChannelType&>(InChannel))
```

<a id="sym-1477722"></a>

## UMovieSceneAudioSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 224 · function

```
EMovieSceneChannelProxyType UMovieSceneAudioSection::CacheChannelProxy()
```

AST · строки 224–266

```
227 Объявляет — FMovieSceneChannelProxyData Channels;
229 Объявляет — UMovieSceneAudioTrack* AudioTrack = Cast<UMovieSceneAudioTrack>(GetOuter());
230 Объявляет — UMovieScene* MovieScene = AudioTrack ? Cast<UMovieScene>(AudioTrack->GetOuter()) : nullptr;
231 Объявляет — const bool bHasAttachData = MovieScene && MovieScene->ContainsTrack(*AudioTrack);
233 Ветка препроцессора — #if WITH_EDITOR
235   Объявляет — FAudioChannelEditorData EditorData;
236   Вызывает Channels.Add(SoundVolume, EditorData.Data[0], TMovieSceneExternalValue<float>())
237   Вызывает Channels.Add(PitchMultiplier, EditorData.Data[1], TMovieSceneExternalValue<float>())
239   Если (bHasAttachData)
241     Вызывает Channels.Add(AttachActorData, EditorData.Data[2])
244   Ветка препроцессора — #else
246     Вызывает Channels.Add(SoundVolume)
247     Вызывает Channels.Add(PitchMultiplier)
248     Если (bHasAttachData)
250       Вызывает Channels.Add(AttachActorData)
255 Объявляет — using namespace MovieSceneAudioSectionPrivate;
256 Вызывает SetupSoundInputParameters(Sound)
257 Вызывает AddInputChannels<FMovieSceneFloatChannel, float>(this, Channels)
258 Вызывает AddInputChannels<FMovieSceneBoolChannel, bool>(this, Channels)
259 Вызывает AddInputChannels<FMovieSceneIntegerChannel, int32>(this, Channels)
260 Вызывает AddInputChannels<FMovieSceneStringChannel, FString>(this, Channels)
261 Вызывает AddInputChannels<FMovieSceneAudioTriggerChannel, bool>(this, Channels)
263 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
265 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-1477723"></a>

## UMovieSceneAudioSection::GetPlaybackSound

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 268 · function

```
USoundBase * UMovieSceneAudioSection::GetPlaybackSound() const
```

Возвращает результат UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset с аргументами Sound, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(Sound, this)
```

<a id="sym-1477724"></a>

## UMovieSceneAudioSection::PopulateInitialAnchors

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 273 · function

```
void UMovieSceneAudioSection::PopulateInitialAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

AST · строки 273–281

```
275 Объявляет — UMovieSceneSectionAnchorsDecoration* Decoration = FindDecoration<UMovieSceneSectionAnchorsDecoration>();
276 Если (Decoration && HasStartFrame() && HasEndFrame())
278   Объявляет — FFrameNumber StartTime = GetInclusiveStartFrame();
279   Вызывает OutAnchors.Add(Decoration->StartAnchor, FMovieSceneScalingAnchor{ StartTime, (GetExclusiveEndFrame() - StartTime).Value })
```

<a id="sym-1477725"></a>

## UMovieSceneAudioSection::PopulateAnchors

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 283 · function

```
void UMovieSceneAudioSection::PopulateAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

AST · строки 283–305

```
285 Объявляет — UMovieSceneSectionAnchorsDecoration* Decoration = FindDecoration<UMovieSceneSectionAnchorsDecoration>();
286 Если (Decoration && HasStartFrame() && HasEndFrame())
288   Объявляет — USoundBase* ReferenceSound = GetSound();
289   Объявляет — USoundBase* PlaybackSound = GetPlaybackSound();
291   Если (PlaybackSound && ReferenceSound && ReferenceSound != PlaybackSound)
293     Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
294     Объявляет — const float ReferenceDuration = MovieSceneHelpers::GetSoundDuration(ReferenceSound);
295     Объявляет — const float PlaybackDuration = MovieSceneHelpers::GetSoundDuration(PlaybackSound);
297     Объявляет — FFrameNumber StartTime = GetInclusiveStartFrame();
298     Объявляет — FFrameNumber EndTime = GetExclusiveEndFrame();
300     Объявляет — int32 SectionLength = FMath::CeilToInt32((EndTime.Value - StartTime.Value) * double(PlaybackDuration / ReferenceDuration));
302     Вызывает OutAnchors.Add(Decoration->StartAnchor, FMovieSceneScalingAnchor{ StartTime, SectionLength })
```

<a id="sym-1477726"></a>

## UMovieSceneAudioSection::GetSourceObject

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 307 · function

```
UObject * UMovieSceneAudioSection::GetSourceObject() const
```

Возвращает результат GetSound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает GetSound()
```

<a id="sym-1477727"></a>

## UMovieSceneAudioSection::SetupSoundInputParameters

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 312 · function

```
void UMovieSceneAudioSection::SetupSoundInputParameters(USoundBase * InSoundBase)
```

AST · строки 312–401

```
322 Если (InSoundBase && !IsRunningCookCommandlet())
324   Вызывает InSoundBase->InitResources()
326   Объявляет — TArray<FAudioParameter> DefaultParams;
327   Вызывает InSoundBase->GetAllDefaultParameters(DefaultParams)
329   Объявляет — TSet<FName> OrphanedFloatInputs;
330   Вызывает Inputs_Float.GetKeys(OrphanedFloatInputs)
331   Объявляет — TSet<FName> OrphanedTriggerInputs;
332   Вызывает Inputs_Trigger.GetKeys(OrphanedTriggerInputs)
333   Объявляет — TSet<FName> OrphanedBoolInputs;
334   Вызывает Inputs_Bool.GetKeys(OrphanedBoolInputs)
335   Объявляет — TSet<FName> OrphanedIntInputs;
336   Вызывает Inputs_Int.GetKeys(OrphanedIntInputs)
337   Объявляет — TSet<FName> OrphanedStringInputs;
338   Вызывает Inputs_String.GetKeys(OrphanedStringInputs)
340   Перебор — for (const FAudioParameter& Param : DefaultParams)
342     Выбор ветви — switch (Param.ParamType)
344       Ветка EAudioParameterType::Float
346         Вызывает Inputs_Float.FindOrAdd(Param.ParamName, FMovieSceneFloatChannel{}).SetDefault(Param.FloatParam)
347         Вызывает OrphanedFloatInputs.Remove(Param.ParamName)
348         Выходит из ближайшего цикла или switch — break;
350       Ветка EAudioParameterType::Trigger
352         Вызывает Inputs_Trigger.FindOrAdd(Param.ParamName, FMovieSceneAudioTriggerChannel{})
353         Вызывает OrphanedTriggerInputs.Remove(Param.ParamName)
354         Выходит из ближайшего цикла или switch — break;
356       Ветка EAudioParameterType::Boolean
358         Вызывает Inputs_Bool.FindOrAdd(Param.ParamName, FMovieSceneBoolChannel{}).SetDefault(Param.BoolParam)
359         Вызывает OrphanedBoolInputs.Remove(Param.ParamName)
360         Выходит из ближайшего цикла или switch — break;
362       Ветка EAudioParameterType::Integer
364         Вызывает Inputs_Int.FindOrAdd(Param.ParamName, FMovieSceneIntegerChannel{}).SetDefault(Param.IntParam)
365         Вызывает OrphanedIntInputs.Remove(Param.ParamName)
366         Выходит из ближайшего цикла или switch — break;
368       Ветка EAudioParameterType::String
370         Вызывает Inputs_String.FindOrAdd(Param.ParamName, FMovieSceneStringChannel{}).SetDefault(Param.StringParam)
371         Вызывает OrphanedStringInputs.Remove(Param.ParamName)
372         Выходит из ближайшего цикла или switch — break;
374       Ветка default
376         Выходит из ближайшего цикла или switch — break;
380   Перебор — for (const FName& Name : OrphanedFloatInputs)
382     Вызывает Inputs_Float.Remove(Name)
384   Перебор — for (const FName& Name : OrphanedTriggerInputs)
386     Вызывает Inputs_Trigger.Remove(Name)
388   Перебор — for (const FName& Name : OrphanedBoolInputs)
390     Вызывает Inputs_Bool.Remove(Name)
392   Перебор — for (const FName& Name : OrphanedIntInputs)
394     Вызывает Inputs_Int.Remove(Name)
396   Перебор — for (const FName& Name : OrphanedStringInputs)
398     Вызывает Inputs_String.Remove(Name)
```

<a id="sym-1477728"></a>

## UMovieSceneAudioSection::SetLooping

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 403 · function

```
void UMovieSceneAudioSection::SetLooping(bool bInLooping)
```

AST · строки 403–407

```
405 Записывает в bLooping значение bInLooping
406 Вызывает UpdateCompletionMode()
```

<a id="sym-1477729"></a>

## UMovieSceneAudioSection::SetRepeating

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 409 · function

```
void UMovieSceneAudioSection::SetRepeating(bool bInRepeating)
```

AST · строки 409–413

```
411 Записывает в bRepeating значение bInRepeating
412 Вызывает UpdateCompletionMode()
```

<a id="sym-1477730"></a>

## UMovieSceneAudioSection::IsRepeating

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 415 · function

```
bool UMovieSceneAudioSection::IsRepeating() const
```

Выбирает возвращаемое выражение по условию bUseRepeatingForAudioSectionsCVar. При истинном условии вычисляется bRepeating, при ложном — bLooping.

AST · строки 415–418

```
417 Возвращает bUseRepeatingForAudioSectionsCVar ? bRepeating : bLooping
```

<a id="sym-1477731"></a>

## UMovieSceneAudioSection::IsSoundLoopingAsset

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 420 · function

```
bool UMovieSceneAudioSection::IsSoundLoopingAsset() const
```

AST · строки 420–423

```
422 Возвращает Sound && !Sound->IsOneShot()
```

<a id="sym-1477732"></a>

## UMovieSceneAudioSection::IsLoopingOrRepeating

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 425 · function

```
bool UMovieSceneAudioSection::IsLoopingOrRepeating() const
```

AST · строки 425–433

```
427 Если (IsSoundLoopingAsset())
429   Возвращает true
432 Возвращает IsRepeating()
```

<a id="sym-1477733"></a>

## UMovieSceneAudioSection::IsRepeatingCVarEnabled

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 435 · function

```
bool UMovieSceneAudioSection::IsRepeatingCVarEnabled()
```

AST · строки 435–438

```
437 Возвращает bUseRepeatingForAudioSectionsCVar
```

<a id="sym-1477734"></a>

## UMovieSceneAudioSection::IsPlayUntilFinishedEditable

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 440 · function

```
bool UMovieSceneAudioSection::IsPlayUntilFinishedEditable() const
```

AST · строки 440–443

```
442 Возвращает bUsePlayUntilFinishedForAudioSectionsCVar && bSoundIsPlayUntilFinishedCompatible
```

<a id="sym-1477735"></a>

## UMovieSceneAudioSection::IsPlayUntilFinishedActive

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 445 · function

```
bool UMovieSceneAudioSection::IsPlayUntilFinishedActive() const
```

AST · строки 445–448

```
447 Возвращает bUsePlayUntilFinishedForAudioSectionsCVar && bPlayUntilFinished
```

<a id="sym-1477736"></a>

## UMovieSceneAudioSection::SetPlayUntilFinished

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 450 · function

```
void UMovieSceneAudioSection::SetPlayUntilFinished(bool bInPlayUntilFinished)
```

AST · строки 450–460

```
452 Если (bPlayUntilFinished == bInPlayUntilFinished)
454   Завершает вызов без значения
457 Вызывает Modify()
458 Записывает в bPlayUntilFinished значение bInPlayUntilFinished
459 Вызывает MarkAsChanged()
```

<a id="sym-1477737"></a>

## UMovieSceneAudioSection::ComputeDeterministicSoundEndFrame

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 462 · function

```
TOptional<FFrameNumber> UMovieSceneAudioSection::ComputeDeterministicSoundEndFrame() const
```

AST · строки 462–483

```
464 Если (!Sound || !Sound->IsOneShot() || Sound->IsProcedurallyGenerated() || !HasStartFrame())
466   Возвращает TOptional<FFrameNumber>()
469 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
470 Если (!MovieScene)
472   Возвращает TOptional<FFrameNumber>()
475 Объявляет — const float SoundDuration = MovieSceneHelpers::GetSoundDuration(Sound);
476 Если (SoundDuration <= 0.f || SoundDuration == INDEFINITELY_LOOPING_DURATION)
478   Возвращает TOptional<FFrameNumber>()
481 Объявляет — const FFrameRate FrameRate = MovieScene->GetTickResolution();
482 Возвращает GetInclusiveStartFrame() + (SoundDuration * FrameRate).FloorToFrame() - StartFrameOffset
```

<a id="sym-1477738"></a>

## UMovieSceneAudioSection::UpdateCompletionMode

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 485 · function

```
void UMovieSceneAudioSection::UpdateCompletionMode()
```

AST · строки 485–505

```
487 Записывает в EvalOptions.bCanEditCompletionMode значение !bUsePlayUntilFinishedForAudioSectionsCVar
489 Если (bUsePlayUntilFinishedForAudioSectionsCVar)
492   Записывает в EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
493   Завершает вызов без значения
497 Если (IsLoopingOrRepeating())
499   Записывает в EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
501 Иначе
503   Записывает в EvalOptions.CompletionMode значение CachedCompletionMode
```

<a id="sym-1477739"></a>

## UMovieSceneAudioSection::RefreshPlayUntilFinishedCompatibilityAndMigrate

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 507 · function

```
void UMovieSceneAudioSection::RefreshPlayUntilFinishedCompatibilityAndMigrate()
```

AST · строки 507–521

```
509 Записывает в bSoundIsPlayUntilFinishedCompatible значение MovieSceneAudioSectionPrivate::IsPlayUntilFinishedCompatible(Sound)
511 Если (GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AudioSectionPlayUntilFinished)
517   Записывает в bPlayUntilFinished значение (Sound && bSoundIsPlayUntilFinishedCompatible && EvalOptions.CompletionMode == EMovieSceneCompletionMode::KeepState)
520 Вызывает UpdateCompletionMode()
```

<a id="sym-1477740"></a>

## UMovieSceneAudioSection::ComputePlayUntilFinishedRange

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 523 · function

```
TRange<FFrameNumber> UMovieSceneAudioSection::ComputePlayUntilFinishedRange() const
```

AST · строки 523–565

```
525 Если (!bUsePlayUntilFinishedForAudioSectionsCVar || !bPlayUntilFinished || !bSoundIsPlayUntilFinishedCompatible || !HasStartFrame() || !HasEndFrame())
531   Возвращает GetRange()
534 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
535 Если (!MovieScene)
537   Возвращает GetRange()
540 Объявляет — FFrameNumber ExtendedEnd = GetExclusiveEndFrame();
542 Если (Sound && !Sound->IsProcedurallyGenerated())
548   Если (TOptional<FFrameNumber> SoundEndFrame = ComputeDeterministicSoundEndFrame())
550     Записывает в ExtendedEnd значение FMath::Max(ExtendedEnd, *SoundEndFrame)
553 Иначе
557   Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
558   Если (PlaybackRange.HasUpperBound())
560     Записывает в ExtendedEnd значение FMath::Max(ExtendedEnd, PlaybackRange.GetUpperBoundValue())
564 Возвращает TRange<FFrameNumber>(GetInclusiveStartFrame(), ExtendedEnd)
```

<a id="sym-1477741"></a>

## UMovieSceneAudioSection::GetOffsetTime

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 567 · function

```
TOptional<FFrameTime> UMovieSceneAudioSection::GetOffsetTime() const
```

AST · строки 567–570

```
569 Возвращает TOptional<FFrameTime>(StartFrameOffset)
```

<a id="sym-1477742"></a>

## UMovieSceneAudioSection::MigrateFrameTimes

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 572 · function

```
void UMovieSceneAudioSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

AST · строки 572–579

```
574 Если (StartFrameOffset.Value > 0)
576   Объявляет — FFrameNumber NewStartFrameOffset = ConvertFrameTime(FFrameTime(StartFrameOffset), SourceRate, DestinationRate).FloorToFrame();
577   Записывает в StartFrameOffset значение NewStartFrameOffset
```

<a id="sym-1477743"></a>

## UMovieSceneAudioSection::Serialize

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 581 · function

```
void UMovieSceneAudioSection::Serialize(FArchive & Ar)
```

AST · строки 581–585

```
583 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
584 Вызывает Super::Serialize(Ar)
```

<a id="sym-1477744"></a>

## UMovieSceneAudioSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 587 · function

```
void UMovieSceneAudioSection::PostLoad()
```

AST · строки 587–659

```
589 Вызывает Super::PostLoad()
591 Если (AudioDilationFactor_DEPRECATED != AudioDeprecatedMagicNumber)
593   Вызывает PitchMultiplier.SetDefault(AudioDilationFactor_DEPRECATED)
595   Записывает в AudioDilationFactor_DEPRECATED значение AudioDeprecatedMagicNumber
598 Если (AudioVolume_DEPRECATED != AudioDeprecatedMagicNumber)
600   Вызывает SoundVolume.SetDefault(AudioVolume_DEPRECATED)
602   Записывает в AudioVolume_DEPRECATED значение AudioDeprecatedMagicNumber
605 Объявляет — TOptional<double> StartOffsetToUpgrade;
606 Если (AudioStartTime_DEPRECATED != AudioDeprecatedMagicNumber)
610   Если (AudioStartTime_DEPRECATED != 0.f && HasStartFrame())
612     Записывает в StartOffsetToUpgrade значение GetInclusiveStartFrame() / GetTypedOuter<UMovieScene>()->GetTickResolution() - AudioStartTime_DEPRECATED
614   Записывает в AudioStartTime_DEPRECATED значение AudioDeprecatedMagicNumber
617 Если (StartOffset_DEPRECATED != AudioDeprecatedMagicNumber)
619   Записывает в StartOffsetToUpgrade значение StartOffset_DEPRECATED
621   Записывает в StartOffset_DEPRECATED значение AudioDeprecatedMagicNumber
624 Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
626 Если (StartOffsetToUpgrade.IsSet())
628   Объявляет — FFrameRate DisplayRate = GetTypedOuter<UMovieScene>()->GetDisplayRate();
629   Объявляет — FFrameRate TickResolution = GetTypedOuter<UMovieScene>()->GetTickResolution();
631   Записывает в StartFrameOffset значение ConvertFrameTime(FFrameTime::FromDecimal(DisplayRate.AsDecimal() * StartOffsetToUpgrade.GetValue()), DisplayRate, TickResolution).FrameNumber
634 Если (GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AudioSectionRepeating)
638   Записывает в bRepeating значение bLooping
641 Если (Sound && !IsInGameThread())
646   Объявляет — TWeakObjectPtr<UMovieSceneAudioSection> WeakThis(this);
647   Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis]() { if (TStrongObjectPtr<UMovieSceneAudioSection> Section = WeakThis.Pin()) { Section->RefreshPlayUntilFinishedCompatibilityAndMigrate(); } })
655 Иначе
657   Вызывает RefreshPlayUntilFinishedCompatibilityAndMigrate()
```

<a id="sym-1477745"></a>

## UMovieSceneAudioSection::PostLoad::__anonebd99ae40502

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 648 · function

```
UMovieSceneAudioSection::PostLoad::__anonebd99ae40502()
```

Лямбда AST · строки 648–653

```
647 Захват лямбды — [WeakThis]
649 Если (TStrongObjectPtr<UMovieSceneAudioSection> Section = WeakThis.Pin())
651   Вызывает Section->RefreshPlayUntilFinishedCompatibilityAndMigrate()
```

<a id="sym-1477746"></a>

## UMovieSceneAudioSection::PostEditChangeProperty

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 662 · function

```
void UMovieSceneAudioSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 662–702

```
664 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
667 Если (PropertyChangedEvent.MemberProperty)
669   Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty->GetFName();
670   Объявляет — const FName EvalOptionsName = GET_MEMBER_NAME_CHECKED(UMovieSceneSection, EvalOptions);
671   Если (PropertyName == EvalOptionsName)
674     Записывает в CachedCompletionMode значение EvalOptions.CompletionMode
682 Объявляет — const bool bIsSoundProperty = PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMovieSceneAudioSection, Sound);
683 Объявляет — const bool bInvalidateChannelProxy = ( !PropertyChangedEvent.MemberProperty || bIsSoundProperty );
684 Вызывает SetSoundInternal(Sound, bInvalidateChannelProxy, bIsSoundProperty)
686 Если (Sound)
690   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
691   Объявляет — const bool bHasDeterministicDuration = !IsRepeating() && !Sound->IsProcedurallyGenerated() && Sound->IsOneShot() && MovieScene;
692   Если (bHasDeterministicDuration)
695     Объявляет — const float SoundDuration = MovieSceneHelpers::GetSoundDuration(Sound);
696     Объявляет — const FFrameRate FrameRate = MovieScene->GetTickResolution();
697     Объявляет — const FFrameNumber MaxFrame = (SoundDuration * FrameRate).FloorToFrame();
699     Записывает в StartFrameOffset значение FMath::Min(StartFrameOffset, MaxFrame)
```

<a id="sym-1477747"></a>

## UMovieSceneAudioSection::GetAutoSizeRange

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 705 · function

```
TOptional<TRange<FFrameNumber>> UMovieSceneAudioSection::GetAutoSizeRange() const
```

AST · строки 705–733

```
707 Если (!Sound)
709   Возвращает TRange<FFrameNumber>()
712 Объявляет — const FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
717 Объявляет — FFrameTime DurationToUse = 1.f * FrameRate;
720 Если (Sound->IsOneShot() && !Sound->IsProcedurallyGenerated())
722   Объявляет — const float SoundDuration = MovieSceneHelpers::GetSoundDuration(Sound);
724   Вызывает check(SoundDuration != INDEFINITELY_LOOPING_DURATION)
725   Если (SoundDuration > 0)
727     Записывает в DurationToUse значение FMath::Max(SoundDuration * FrameRate - StartFrameOffset, FFrameTime(1))
731 Объявляет — const int32 IFrameNumber = DurationToUse.FrameNumber.Value + static_cast<int32>(DurationToUse.GetSubFrame() + 0.5f);
732 Возвращает TRange<FFrameNumber>(GetInclusiveStartFrame(), GetInclusiveStartFrame() + IFrameNumber)
```

<a id="sym-1477748"></a>

## UMovieSceneAudioSection::TrimSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 736 · function

```
void UMovieSceneAudioSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

AST · строки 736–768

```
738 Вызывает SetFlags(RF_Transactional)
740 Если (TryModify())
743   Объявляет — const FFrameNumber PreTrimEnd = HasEndFrame() ? GetExclusiveEndFrame() : FFrameNumber(MAX_int32);
745   Если (bTrimLeft)
747     Записывает в StartFrameOffset значение HasStartFrame() ? GetStartOffsetAtTrimTime(TrimTime, StartFrameOffset, GetInclusiveStartFrame()) : 0
750   Вызывает Super::TrimSection(TrimTime, bTrimLeft, bDeleteKeys)
756   Если (!bTrimLeft && bPlayUntilFinished && HasEndFrame())
758     Если (TOptional<FFrameNumber> SoundEndFrame = ComputeDeterministicSoundEndFrame())
760       Если (PreTrimEnd >= *SoundEndFrame && GetExclusiveEndFrame() < *SoundEndFrame)
763         Записывает в bPlayUntilFinished значение false
```

<a id="sym-1477749"></a>

## UMovieSceneAudioSection::SplitSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 770 · function

```
UMovieSceneSection * UMovieSceneAudioSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

AST · строки 770–787

```
772 Объявляет — const FFrameNumber InitialStartFrameOffset = StartFrameOffset;
774 Объявляет — const FFrameNumber NewOffset = HasStartFrame() ? GetStartOffsetAtTrimTime(SplitTime, StartFrameOffset, GetInclusiveStartFrame()) : 0;
776 Объявляет — UMovieSceneSection* NewSection = Super::SplitSection(SplitTime, bDeleteKeys);
777 Если (NewSection != nullptr)
779   Объявляет — UMovieSceneAudioSection* NewAudioSection = Cast<UMovieSceneAudioSection>(NewSection);
780   Записывает в NewAudioSection->StartFrameOffset значение NewOffset
784 Записывает в StartFrameOffset значение InitialStartFrameOffset
786 Возвращает NewSection
```

<a id="sym-1477750"></a>

## UMovieSceneAudioSection::SetSound

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 789 · function

```
void UMovieSceneAudioSection::SetSound(USoundBase * InSound)
```

Передаёт управление SetSoundInternal с аргументами InSound, true, true. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает SetSoundInternal(InSound, true, true)
```

<a id="sym-1477751"></a>

## UMovieSceneAudioSection::SetSoundInternal

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 794 · function

```
void UMovieSceneAudioSection::SetSoundInternal(USoundBase * InSound,const bool bInvalidateChannelProxy,const bool bSoundChanged)
```

AST · строки 794–830

```
800 Записывает в Sound значение InSound
804 Записывает в bSoundIsPlayUntilFinishedCompatible значение MovieSceneAudioSectionPrivate::IsPlayUntilFinishedCompatible(Sound)
806 Если (bSoundChanged && InSound)
811   Записывает в bLooping значение !Sound->IsOneShot()
815   Если (bUsePlayUntilFinishedForAudioSectionsCVar)
818     Обновляет bPlayUntilFinished операцией &= с bSoundIsPlayUntilFinishedCompatible
824 Если (bInvalidateChannelProxy)
826   Вызывает InvalidateChannelProxy()
829 Вызывает UpdateCompletionMode()
```

<a id="sym-1477752"></a>

## UMovieSceneAudioSection::SetDefaultActorKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 832 · function

```
void UMovieSceneAudioSection::SetDefaultActorKey(const FMovieSceneObjectBindingID & NewBinding)
```

AST · строки 832–839

```
834 Вызывает Modify()
835 Объявляет — FMovieSceneActorReferenceKey Key = AttachActorData.GetDefault();
836 Записывает в Key.Object значение NewBinding
838 Вызывает AttachActorData.SetDefault(Key)
```

<a id="sym-1477753"></a>

## UMovieSceneAudioSection::GetAttachComponent

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 841 · function

```
USceneComponent * UMovieSceneAudioSection::GetAttachComponent(const AActor * InParentActor,const FMovieSceneActorReferenceKey & Key) const
```

AST · строки 841–884

```
843 Объявляет — FName AttachComponentName = Key.ComponentName;
844 Объявляет — FName AttachSocketName = Key.SocketName;
846 Если (AttachSocketName != NAME_None)
848   Если (AttachComponentName != NAME_None)
850     Объявляет — TInlineComponentArray<USceneComponent*> PotentialAttachComponents(InParentActor);
851     Перебор — for (USceneComponent* PotentialAttachComponent : PotentialAttachComponents)
853       Если (PotentialAttachComponent->GetFName() == AttachComponentName && PotentialAttachComponent->DoesSocketExist(AttachSocketName))
855         Возвращает PotentialAttachComponent
859   Иначе
859     Если (InParentActor->GetRootComponent()->DoesSocketExist(AttachSocketName))
861       Возвращает InParentActor->GetRootComponent()
864 Иначе
864   Если (AttachComponentName != NAME_None)
866     Объявляет — TInlineComponentArray<USceneComponent*> PotentialAttachComponents(InParentActor);
867     Перебор — for (USceneComponent* PotentialAttachComponent : PotentialAttachComponents)
869       Если (PotentialAttachComponent->GetFName() == AttachComponentName)
871         Возвращает PotentialAttachComponent
876 Если (InParentActor->GetDefaultAttachComponent())
878   Возвращает InParentActor->GetDefaultAttachComponent()
880 Иначе
882   Возвращает InParentActor->GetRootComponent()
```

<a id="sym-1477754"></a>

## UMovieSceneAudioSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 886 · function

```
bool UMovieSceneAudioSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 886–981

```
888 Объявляет — using namespace UE::MovieScene;
892 Объявляет — FMovieSceneEvaluationFieldEntityMetaData MetaData = InMetaData;
893 Если (!MetaData.bEvaluateInSequencePreRoll)
895   Записывает в MetaData.bEvaluateInSequencePreRoll значение true
898 Объявляет — int32 MetaDataIndex = OutFieldBuilder->AddMetaData(MetaData);
903 Объявляет — const TRange<FFrameNumber> ExtendedRange = ComputePlayUntilFinishedRange();
905 Объявляет — const bool bIsATrailingSegment = TRangeBound<FFrameNumber>::MaxUpper(EffectiveRange.GetUpperBound(), ExtendedRange.GetUpperBound()) == ExtendedRange.GetUpperBound();
906 Объявляет — const bool bExtendsThisSegment = ExtendedRange.GetUpperBound() != EffectiveRange.GetUpperBound() && bIsATrailingSegment && IsPlayUntilFinishedActive();
909 Объявляет — const TRange<FFrameNumber> MainEntityRange = bExtendsThisSegment ? TRange<FFrameNumber>(EffectiveRange.GetLowerBound(), ExtendedRange.GetUpperBound()) : EffectiveRange;
914 Объявляет — int32 MainEntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(0, EAudioSectionEntityType::MainEntity));
915 Вызывает OutFieldBuilder->AddPersistentEntity(MainEntityRange, MainEntityIndex, MetaDataIndex)
920 Если (DefaultStreamingPreRollSecondsCVar > 0.f && !EnumHasAnyFlags(InMetaData.Flags, ESectionEvaluationFlags::PreRoll) && GetPreRollFrames() == 0 && HasStartFrame())
925   Если (const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>())
927     Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
928     Объявляет — const FFrameNumber PreRollDuration = (DefaultStreamingPreRollSecondsCVar * TickResolution).FloorToFrame();
929     Если (PreRollDuration.Value > 0)
931       Объявляет — const FFrameNumber SectionStart = GetInclusiveStartFrame();
932       Объявляет — const TRange<FFrameNumber> AutoPreRollRange( TRangeBound<FFrameNumber>::Inclusive(SectionStart - PreRollDuration), TRangeBound<FFrameNumber>::Exclusive(SectionStart));
936       Объявляет — FMovieSceneEvaluationFieldEntityMetaData PreRollMetaData = MetaData;
937       Обновляет PreRollMetaData.Flags операцией |= с ESectionEvaluationFlags::PreRoll
939       Объявляет — const int32 PreRollMetaDataIndex = OutFieldBuilder->AddMetaData(PreRollMetaData);
940       Вызывает OutFieldBuilder->AddPersistentEntity(AutoPreRollRange, MainEntityIndex, PreRollMetaDataIndex)
948 Объявляет — int32 NumInputDataEntities = FMath::DivideAndRoundUp(Inputs_Float.Num(), NumUniqueFloatChannelsPerEntity);
949 Записывает в NumInputDataEntities значение FMath::Max(NumInputDataEntities, Inputs_String.Num())
950 Записывает в NumInputDataEntities значение FMath::Max(NumInputDataEntities, Inputs_Bool.Num())
951 Записывает в NumInputDataEntities значение FMath::Max(NumInputDataEntities, Inputs_Int.Num())
954 Цикл — for (int32 InputDataEntity = 0; InputDataEntity < NumInputDataEntities; ++InputDataEntity)
956   Объявляет — int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(InputDataEntity, EAudioSectionEntityType::InputsEntity));
957   Вызывает OutFieldBuilder->AddPersistentEntity(MainEntityRange, EntityIndex, MetaDataIndex)
961 Объявляет — TArray<FName> AudioTriggerNames;
962 Вызывает Inputs_Trigger.GetKeys(AudioTriggerNames)
963 Вызывает AudioTriggerNames.Sort(FNameLexicalLess())
964 Цикл — for (int32 TriggerIndex = 0; TriggerIndex < AudioTriggerNames.Num(); ++TriggerIndex)
966   Объявляет — FMovieSceneAudioTriggerChannel& TriggerChannel = Inputs_Trigger[AudioTriggerNames[TriggerIndex]];
967   Объявляет — TArrayView<const FFrameNumber> Times = TriggerChannel.GetTimes();
968   Цикл — for (int32 Index = 0; Index < Times.Num(); ++Index)
970     Если (EffectiveRange.Contains(Times[Index]))
972       Объявляет — TRange<FFrameNumber> TriggerRange(Times[Index]);
973       Объявляет — int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(TriggerIndex, EAudioSectionEntityType::TriggerEntity));
974       Вызывает OutFieldBuilder->AddOneShotEntity(TriggerRange, EntityIndex, MetaDataIndex)
980 Возвращает true
```

<a id="sym-1477755"></a>

## UMovieSceneAudioSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneAudioSection.cpp, строка 983 · function

```
void UMovieSceneAudioSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 983–1114

```
985 Объявляет — using namespace UE::MovieScene;
987 Если (!Sound)
989   Завершает вызов без значения
992 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
993 Объявляет — const FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
995 Объявляет — const FGuid ObjectBindingID = Params.GetObjectBindingID();
997 Объявляет — int32 EntityIndex;
998 Объявляет — EAudioSectionEntityType EntityType;
999 Вызывает DecodeEntityID(Params.EntityID, EntityIndex, EntityType)
1001 Если (EntityType == EAudioSectionEntityType::MainEntity)
1003   Объявляет — const bool bHasSectionPreRoll = Params.EntityMetaData && EnumHasAnyFlags(Params.EntityMetaData->Flags, ESectionEvaluationFlags::PreRoll);
1004   Объявляет — const bool bInPreRoll = bHasSectionPreRoll;
1007   Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddTagConditional(BuiltInComponents->Tags.Root, !ObjectBindingID.IsValid()) .Add(TrackComponents->Audio, FMovieSceneAudioComponentData{ this }) .Add(BuiltInComponents->FloatChannel[static_cast<int32>(EBuiltinFloatChannel::VolumeChannel)], &SoundVolume) .Add(BuiltInComponents->FloatChannel[static_cast<int32>(EBuiltinFloatChannel::PitchChannel)], &PitchMultiplier) .AddTagConditional(BuiltInComponents->Tags.PreRoll, bInPreRoll) )
1017 Иначе
1017   Если (EntityType == EAudioSectionEntityType::InputsEntity)
1020     Объявляет — TArray<FName> InputNames;
1021     Объявляет — FMovieSceneAudioInputData InputData;
1025     Объявляет — int32 FloatInputStartIndex = EntityIndex * NumUniqueFloatChannelsPerEntity;
1026     Если (FloatInputStartIndex < Inputs_Float.Num())
1028       Объявляет — int32 FloatInputNum = FMath::Min(NumUniqueFloatChannelsPerEntity, Inputs_Float.Num() - FloatInputStartIndex);
1029       Вызывает Inputs_Float.GetKeys(InputNames)
1030       Цикл — for (int32 Offset = 0; Offset < FloatInputNum; ++Offset)
1032         Записывает в InputData.FloatInputs[Offset + static_cast<int32>(EBuiltinFloatChannel::Count)] значение InputNames[FloatInputStartIndex + Offset]
1037     Объявляет — int32 OtherInputStartIndex = EntityIndex;
1038     Если (OtherInputStartIndex < Inputs_String.Num())
1040       Вызывает InputNames.Reset()
1041       Вызывает Inputs_String.GetKeys(InputNames)
1042       Записывает в InputData.StringInput значение InputNames[OtherInputStartIndex]
1044     Если (OtherInputStartIndex < Inputs_Bool.Num())
1046       Вызывает InputNames.Reset()
1047       Вызывает Inputs_Bool.GetKeys(InputNames)
1048       Записывает в InputData.BoolInput значение InputNames[OtherInputStartIndex]
1050     Если (OtherInputStartIndex < Inputs_Int.Num())
1052       Вызывает InputNames.Reset()
1053       Вызывает Inputs_Int.GetKeys(InputNames)
1054       Записывает в InputData.IntInput значение InputNames[OtherInputStartIndex]
1059     Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddTagConditional(BuiltInComponents->Tags.Root, !ObjectBindingID.IsValid()) .Add(TrackComponents->Audio, FMovieSceneAudioComponentData{ this }) .Add(TrackComponents->AudioInputs, InputData) )
1066     Цикл — for (int32 Index = static_cast<int32>(EBuiltinFloatChannel::Count); Index < FMovieSceneAudioInputData::NumFloatChannels; ++Index)
1068       Объявляет — FName InputName = InputData.FloatInputs[Index];
1069       Если (!InputName.IsNone())
1071         Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponents->FloatChannel[Index], &Inputs_Float[InputName]) )
1077     Если (!InputData.StringInput.IsNone())
1079       Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponents->StringChannel, &Inputs_String[InputData.StringInput]) )
1084     Если (!InputData.BoolInput.IsNone())
1086       Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponents->BoolChannel, &Inputs_Bool[InputData.BoolInput]) )
1091     Если (!InputData.IntInput.IsNone())
1093       Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponents->IntegerChannel, &Inputs_Int[InputData.IntInput]) )
1099   Иначе
1099     Если (EntityType == EAudioSectionEntityType::TriggerEntity)
1103       Объявляет — TArray<FName> AudioTriggerNames;
1104       Вызывает Inputs_Trigger.GetKeys(AudioTriggerNames)
1105       Вызывает AudioTriggerNames.Sort(FNameLexicalLess())
1106       Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .AddTagConditional(BuiltInComponents->Tags.Root, !ObjectBindingID.IsValid()) .Add(TrackComponents->Audio, FMovieSceneAudioComponentData{ this }) .Add(TrackComponents->AudioTriggerName, AudioTriggerNames[EntityIndex]) )
```

<a id="sym-1477756"></a>

## FMovieSceneBaseCacheParams::FMovieSceneBaseCacheParams

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 11 · function

```
FMovieSceneBaseCacheParams::FMovieSceneBaseCacheParams()
```

AST · строки 11–15

```
13 Записывает в PlayRate значение 1.f
14 Записывает в bReverse значение false
```

<a id="sym-1477757"></a>

## UMovieSceneBaseCacheSection::UMovieSceneBaseCacheSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 17 · function

```
UMovieSceneBaseCacheSection::UMovieSceneBaseCacheSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–26

```
18 Инициализирует — : Super(ObjectInitializer), ParamsPtr(nullptr)
20 Записывает в BlendType значение EMovieSceneBlendType::Absolute
21 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
23 Ветка препроцессора — #if WITH_EDITOR
24   Вызывает InitializePlayRate()
```

<a id="sym-1477758"></a>

## UMovieSceneBaseCacheSection::GetOffsetTime

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 28 · function

```
TOptional<FFrameTime> UMovieSceneBaseCacheSection::GetOffsetTime() const
```

AST · строки 28–31

```
30 Возвращает ParamsPtr ? TOptional<FFrameTime>(ParamsPtr->FirstLoopStartFrameOffset) : TOptional<FFrameTime>(FFrameNumber())
```

<a id="sym-1477759"></a>

## UMovieSceneBaseCacheSection::GetAutoSizeRange

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 33 · function

```
TOptional<TRange<FFrameNumber>> UMovieSceneBaseCacheSection::GetAutoSizeRange() const
```

AST · строки 33–45

```
35 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
36 Если (ParamsPtr && MovieScene)
38   Объявляет — const FFrameRate FrameRate = MovieScene->GetTickResolution();
39   Объявляет — const FFrameTime AnimationLength = ParamsPtr->GetSequenceLength() * FrameRate;
40   Объявляет — const int32 IFrameNumber = AnimationLength.FrameNumber.Value + static_cast<int32>(AnimationLength.GetSubFrame() + 0.5f);
42   Возвращает TRange<FFrameNumber>(GetInclusiveStartFrame(), GetInclusiveStartFrame() + IFrameNumber + 1)
44 Возвращает TRange<FFrameNumber>(0, 1)
```

<a id="sym-1477760"></a>

## UMovieSceneBaseCacheSection::TrimSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 47 · function

```
void UMovieSceneBaseCacheSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

AST · строки 47–63

```
49 Вызывает SetFlags(RF_Transactional)
51 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
52 Если (TryModify() && ParamsPtr && MovieScene)
54   Если (bTrimLeft)
56     Объявляет — FFrameRate FrameRate = MovieScene->GetTickResolution();
58     Записывает в ParamsPtr->FirstLoopStartFrameOffset значение HasStartFrame() ? GetFirstLoopStartOffsetAtTrimTime(TrimTime, *ParamsPtr, GetInclusiveStartFrame(), FrameRate) : 0
61   Вызывает Super::TrimSection(TrimTime, bTrimLeft, bDeleteKeys)
```

<a id="sym-1477761"></a>

## UMovieSceneBaseCacheSection::SplitSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 65 · function

```
UMovieSceneSection * UMovieSceneBaseCacheSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

AST · строки 65–89

```
67 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
68 Если (ParamsPtr && MovieScene)
70   Объявляет — const FFrameNumber InitialFirstLoopStartFrameOffset = ParamsPtr->FirstLoopStartFrameOffset;
72   Объявляет — FFrameRate FrameRate = MovieScene->GetTickResolution();
74   Объявляет — const FFrameNumber NewOffset = HasStartFrame() ? GetFirstLoopStartOffsetAtTrimTime(SplitTime, *ParamsPtr, GetInclusiveStartFrame(), FrameRate) : 0;
76   Объявляет — UMovieSceneSection* NewSection = Super::SplitSection(SplitTime, bDeleteKeys);
77   Если (NewSection != nullptr)
79     Объявляет — UMovieSceneBaseCacheSection* NewChaosCacheSection = Cast<UMovieSceneBaseCacheSection>(NewSection);
80     Записывает в NewChaosCacheSection->ParamsPtr->FirstLoopStartFrameOffset значение NewOffset
84   Записывает в ParamsPtr->FirstLoopStartFrameOffset значение InitialFirstLoopStartFrameOffset
86   Возвращает NewSection
88 Возвращает nullptr
```

<a id="sym-1477762"></a>

## UMovieSceneBaseCacheSection::GetSnapTimes

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 91 · function

```
void UMovieSceneBaseCacheSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

AST · строки 91–127

```
93 Вызывает Super::GetSnapTimes(OutSnapTimes, bGetSectionBorders)
94 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
95 Если (ParamsPtr && MovieScene)
97   Объявляет — const FFrameRate FrameRate = MovieScene->GetTickResolution();
98   Объявляет — const FFrameNumber StartFrame = GetInclusiveStartFrame();
99   Объявляет — const FFrameNumber EndFrame = GetExclusiveEndFrame() - 1;
101   Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(ParamsPtr->PlayRate) ? 1.0f : ParamsPtr->PlayRate;
102   Объявляет — const float SeqLengthSeconds = ParamsPtr->GetSequenceLength() - FrameRate.AsSeconds(ParamsPtr->StartFrameOffset + ParamsPtr->EndFrameOffset) / AnimPlayRate;
103   Объявляет — const float FirstLoopSeqLengthInSeconds = SeqLengthSeconds - FrameRate.AsSeconds(ParamsPtr->FirstLoopStartFrameOffset) / AnimPlayRate;
105   Объявляет — const FFrameTime SequenceFrameLength = SeqLengthSeconds * FrameRate;
106   Объявляет — const FFrameTime FirstLoopSequenceFrameLength = FirstLoopSeqLengthInSeconds * FrameRate;
107   Если (SequenceFrameLength.FrameNumber > 1)
110     Объявляет — bool IsFirstLoop = true;
111     Объявляет — FFrameTime CurrentTime = StartFrame;
112     Цикл с условием — while (CurrentTime < EndFrame)
114       Вызывает OutSnapTimes.Add(CurrentTime.FrameNumber)
115       Если (IsFirstLoop)
117         Обновляет CurrentTime операцией += с FirstLoopSequenceFrameLength
118         Записывает в IsFirstLoop значение false
120       Иначе
122         Обновляет CurrentTime операцией += с SequenceFrameLength
```

<a id="sym-1477763"></a>

## UMovieSceneBaseCacheSection::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 129 · function

```
float UMovieSceneBaseCacheSection::MapTimeToAnimation(float ComponentDuration,FFrameTime InPosition,FFrameRate InTickResolution) const
```

AST · строки 129–137

```
131 Если (ParamsPtr)
133   Объявляет — const FMovieSceneBaseCacheSectionTemplateParameters TemplateParamsPtr(GetInclusiveStartFrame(), GetExclusiveEndFrame());
134   Возвращает TemplateParamsPtr.MapTimeToAnimation(*ParamsPtr, ComponentDuration, InPosition, InTickResolution)
136 Возвращает 0.0f
```

<a id="sym-1477764"></a>

## UMovieSceneBaseCacheSection::PreEditChange

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 140 · function

```
void UMovieSceneBaseCacheSection::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 140–148

```
142 Если (ParamsPtr)
145   Записывает в PreviousPlayRate значение ParamsPtr->PlayRate
147 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1477765"></a>

## UMovieSceneBaseCacheSection::PostEditChangeProperty

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 150 · function

```
void UMovieSceneBaseCacheSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 150–168

```
153 Если (ParamsPtr && PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.Property->GetFName() == TEXT("PlayRate"))
156   Объявляет — const float NewPlayRate = ParamsPtr->PlayRate;
158   Если (!FMath::IsNearlyZero(NewPlayRate))
160     Объявляет — const float CurrentDuration = UE::MovieScene::DiscreteSize(GetRange());
161     Объявляет — const float NewDuration = CurrentDuration * (PreviousPlayRate / NewPlayRate);
162     Вызывает SetEndFrame(GetInclusiveStartFrame() + FMath::FloorToInt(NewDuration))
164     Записывает в PreviousPlayRate значение NewPlayRate
167 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1477766"></a>

## UMovieSceneBaseCacheSection::InitializePlayRate

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneBaseCacheSection.cpp, строка 170 · function

```
void UMovieSceneBaseCacheSection::InitializePlayRate()
```

AST · строки 170–173

```
172 Записывает в PreviousPlayRate значение ParamsPtr ? ParamsPtr->PlayRate : 0.0f
```

<a id="sym-1477767"></a>

## UMovieSceneByteSection::UMovieSceneByteSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneByteSection.cpp, строка 14 · function

```
UMovieSceneByteSection::UMovieSceneByteSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–34

```
15 Инициализирует — : Super( ObjectInitializer )
17 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
24 Записывает в bSupportsInfiniteRange значение true
25 Ветка препроцессора — #if WITH_EDITOR
27   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ByteCurve, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<uint8>::Make())
29   Ветка препроцессора — #else
31     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ByteCurve)
```

<a id="sym-1477768"></a>

## UMovieSceneByteSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneByteSection.cpp, строка 36 · function

```
bool UMovieSceneByteSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 36–40

```
38 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
39 Возвращает true
```

<a id="sym-1477769"></a>

## UMovieSceneByteSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneByteSection.cpp, строка 42 · function

```
void UMovieSceneByteSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 42–70

```
44 Объявляет — using namespace UE::MovieScene;
46 Если (!ByteCurve.HasAnyData())
48   Завершает вызов без значения
51 Объявляет — const UMovieSceneByteTrack* ParentByteTrack = GetTypedOuter<UMovieSceneByteTrack>();
52 Объявляет — const UEnum* EnumClass = ParentByteTrack ? ParentByteTrack->GetEnum() : nullptr;
54 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
55 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
57 Если (EnumClass)
59   Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Enum) .Add(Components->ByteChannel, &ByteCurve) .Commit(this, Params, OutImportedEntity)
63 Иначе
65   Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Byte) .Add(Components->ByteChannel, &ByteCurve) .Add(Components->BlenderType, UMovieScenePiecewiseByteBlenderSystem::StaticClass()) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1477770"></a>

## FMovieSceneCVarOverrides::SetFromString

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCVarSection.cpp, строка 10 · function

```
void FMovieSceneCVarOverrides::SetFromString(const FString & InString)
```

AST · строки 10–45

```
12 Вызывает ValuesByCVar.Reset()
15 Объявляет — TArray<FString> AllLines;
16 Объявляет — const bool bCullEmpty = true;
17 Вызывает InString.ParseIntoArray(AllLines, LINE_TERMINATOR, bCullEmpty)
20 Объявляет — TArray<FString> SplitLines;
21 Перебор — for (const FString& Line : AllLines)
23   Объявляет — TArray<FString> NewStrings;
24   Вызывает Line.ParseIntoArray(NewStrings, TEXT(","), bCullEmpty)
26   Вызывает SplitLines.Append(NewStrings)
30 Перебор — for (const FString& Line : SplitLines)
33   Объявляет — TArray<FString> OutArray;
34   Объявляет — const TCHAR* Delimiters[] = { TEXT(","), TEXT(" ") };
35   Вызывает Line.ParseIntoArray(OutArray, Delimiters, UE_ARRAY_COUNT(Delimiters), bCullEmpty)
36   Если (OutArray.Num() != 2)
39     Вызывает UE_LOGF(LogMovieScene, Warning, "Could not parse \"%ls\" into a key/value pair. Expected format: \"foo=5.5\" or \"foo 5.5\"!", *Line)
40     Переходит к следующей итерации — continue;
43   Вызывает ValuesByCVar.Add(OutArray[0], OutArray[1])
```

<a id="sym-1477771"></a>

## FMovieSceneCVarOverrides::GetString

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCVarSection.cpp, строка 47 · function

```
void FMovieSceneCVarOverrides::GetString(TStringBuilder<256> & OutBuilder) const
```

AST · строки 47–60

```
49 Перебор — for (const TPair<FString, FString>& Pair : ValuesByCVar)
51   Если (OutBuilder.Len() != 0)
53     Обновляет OutBuilder операцией += с TEXT(", ")
56   Обновляет OutBuilder операцией += с Pair.Key
57   Обновляет OutBuilder операцией += с TEXT(" ")
58   Обновляет OutBuilder операцией += с Pair.Value
```

<a id="sym-1477772"></a>

## FMovieSceneCVarOverrides::GetString

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCVarSection.cpp, строка 62 · function

```
FString FMovieSceneCVarOverrides::GetString() const
```

AST · строки 62–67

```
64 Объявляет — TStringBuilder<256> CVarString;
65 Вызывает GetString(CVarString)
66 Возвращает CVarString.ToString()
```

<a id="sym-1477773"></a>

## UMovieSceneCVarSection::UMovieSceneCVarSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCVarSection.cpp, строка 69 · function

```
UMovieSceneCVarSection::UMovieSceneCVarSection(const FObjectInitializer & Init)
```

AST · строки 69–79

```
70 Инициализирует — : Super(Init)
72 Вызывает SetRange(TRange<FFrameNumber>::All())
74 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
76 Вызывает SetBlendType(EMovieSceneBlendType::Absolute)
78 Записывает в bSupportsInfiniteRange значение true
```

<a id="sym-1477774"></a>

## UMovieSceneCVarSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCVarSection.cpp, строка 81 · function

```
void UMovieSceneCVarSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST с фрагментами · строки 81–92

```
83 Объявляет — using namespace UE::MovieScene;
85 Вложенное определение — FMovieSceneTrackInstanceComponent TrackInstance { decltype(FMovieSceneTrackInstanceComponent::Owner)(this), UMovieSceneCVarTrackInstance::StaticClass() }
85 Операция — ;
87 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddTag(FBuiltInComponentTypes::Get()->Tags.Root) .Add(FBuiltInComponentTypes::Get()->TrackInstance, TrackInstance) )
```

<a id="sym-1477775"></a>

## UMovieSceneCVarSection::SetFromString

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCVarSection.cpp, строка 94 · function

```
void UMovieSceneCVarSection::SetFromString(const FString & InString)
```

Передаёт управление ConsoleVariables.SetFromString с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ConsoleVariables.SetFromString(InString)
```

<a id="sym-1477776"></a>

## UMovieSceneCVarSection::GetString

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCVarSection.cpp, строка 99 · function

```
FString UMovieSceneCVarSection::GetString() const
```

AST · строки 99–117

```
101 Объявляет — TStringBuilder<256> ResultBuilder;
103 Перебор — for (const FMovieSceneConsoleVariableCollection& Collection : ConsoleVariableCollections)
105   Если (UObject* Object = Collection.Interface.GetObject())
107     Если (ResultBuilder.Len() != 0)
109       Обновляет ResultBuilder операцией += с TEXT(", ")
111     Обновляет ResultBuilder операцией += с Object->GetName()
115 Вызывает ConsoleVariables.GetString(ResultBuilder)
116 Возвращает ResultBuilder.ToString()
```

<a id="sym-1477777"></a>

## UMovieSceneCameraCutSection::UMovieSceneCameraCutSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraCutSection.cpp, строка 30 · function

```
UMovieSceneCameraCutSection::UMovieSceneCameraCutSection(const FObjectInitializer & Init)
```

AST · строки 30–39

```
31 Инициализирует — : Super(Init)
33 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
38 Вызывает SetBlendType(EMovieSceneBlendType::Absolute)
```

<a id="sym-1477778"></a>

## UMovieSceneCameraCutSection::OnBindingIDsUpdated

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraCutSection.cpp, строка 41 · function

```
void UMovieSceneCameraCutSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 41–52

```
43 Объявляет — UE::MovieScene::FFixedObjectBindingID FixedBindingID = CameraBindingID.ResolveToFixed(LocalSequenceID, SharedPlaybackState);
45 Если (OldFixedToNewFixedMap.Contains(FixedBindingID))
47   Вызывает Modify()
49   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy();
50   Записывает в CameraBindingID значение OldFixedToNewFixedMap[FixedBindingID].ConvertToRelative(LocalSequenceID, Hierarchy)
```

<a id="sym-1477779"></a>

## UMovieSceneCameraCutSection::GetReferencedBindings

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraCutSection.cpp, строка 54 · function

```
void UMovieSceneCameraCutSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

AST · строки 54–57

```
56 Вызывает OutBindings.Add(CameraBindingID.GetGuid())
```

<a id="sym-1477780"></a>

## UMovieSceneCameraCutSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraCutSection.cpp, строка 59 · function

```
void UMovieSceneCameraCutSection::PostLoad()
```

AST · строки 59–71

```
61 Вызывает Super::PostLoad()
63 Если (CameraGuid_DEPRECATED.IsValid())
65   Если (!CameraBindingID.IsValid())
67     Записывает в CameraBindingID значение UE::MovieScene::FRelativeObjectBindingID(CameraGuid_DEPRECATED)
69   Вызывает CameraGuid_DEPRECATED.Invalidate()
```

<a id="sym-1477781"></a>

## UMovieSceneCameraCutSection::GetFirstCamera

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraCutSection.cpp, строка 73 · function

```
UCameraComponent * UMovieSceneCameraCutSection::GetFirstCamera(IMovieScenePlayer & Player,FMovieSceneSequenceID SequenceID) const
```

AST · строки 73–88

```
75 Перебор — for (TWeakObjectPtr<> WeakObject : CameraBindingID.ResolveBoundObjects(SequenceID, Player))
77   Если (UObject* Object = WeakObject.Get())
79     Объявляет — UCameraComponent* Camera = MovieSceneHelpers::CameraComponentFromRuntimeObject(Object);
80     Если (Camera)
82       Возвращает Camera
87 Возвращает nullptr
```

<a id="sym-1477782"></a>

## UMovieSceneCameraCutSection::PostEditChangeProperty

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraCutSection.cpp, строка 92 · function

```
void UMovieSceneCameraCutSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 92–104

```
94 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
96 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
97 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMovieSceneCameraCutSection, SectionRange))
99   Если (UMovieSceneCameraCutTrack* Track = GetTypedOuter<UMovieSceneCameraCutTrack>())
101     Вызывает Track->OnSectionMoved(*this, EPropertyChangeType::ValueSet)
```

<a id="sym-1477783"></a>

## UMovieSceneCameraCutSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraCutSection.cpp, строка 108 · function

```
void UMovieSceneCameraCutSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST с фрагментами · строки 108–119

```
110 Объявляет — using namespace UE::MovieScene;
112 Вложенное определение — FMovieSceneTrackInstanceComponent TrackInstance { decltype(FMovieSceneTrackInstanceComponent::Owner)(this), UMovieSceneCameraCutTrackInstance::StaticClass() }
112 Операция — ;
114 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddTag(FBuiltInComponentTypes::Get()->Tags.Root) .Add(FBuiltInComponentTypes::Get()->TrackInstance, TrackInstance) )
```

<a id="sym-1477784"></a>

## UMovieSceneCameraCutSection::ComputeInitialCameraCutTransform

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraCutSection.cpp, строка 121 · function

```
void UMovieSceneCameraCutSection::ComputeInitialCameraCutTransform()
```

AST · строки 121–180

```
123 Объявляет — using namespace UE::MovieScene;
126 Записывает в bHasInitialCameraCutTransform значение false
129 Если (!GetRange().HasLowerBound())
131   Завершает вызов без значения
135 Объявляет — UMovieScene3DTransformTrack* CameraTransformTrack = nullptr;
136 Если (CameraBindingID.IsValid())
138   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
139   Вызывает check(MovieScene)
141   Если (const FMovieSceneBinding* Binding = MovieScene->FindBinding(CameraBindingID.GetGuid()))
143     Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
145       Записывает в CameraTransformTrack значение Cast<UMovieScene3DTransformTrack>(Track)
146       Если (CameraTransformTrack)
148         Выходит из ближайшего цикла или switch — break;
155 Если (CameraTransformTrack == nullptr)
157   Завершает вызов без значения
161 Объявляет — FSystemInterrogator Interrogator;
163 Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, &Interrogator.GetLinker()->EntityManager);
165 Вызывает Interrogator.ImportTrack(CameraTransformTrack, FInterrogationChannel::Default())
167 Вызывает Interrogator.AddInterrogation(GetTrueRange().GetLowerBoundValue())
169 Вызывает Interrogator.Update()
171 Объявляет — TArray<FTransform> TempTransforms;
172 Вызывает Interrogator.QueryWorldSpaceTransforms(FInterrogationChannel::Default(), TempTransforms)
174 Если (TempTransforms.Num() > 0)
177   Записывает в InitialCameraCutTransform значение TempTransforms[0]
178   Записывает в bHasInitialCameraCutTransform значение true
```

<a id="sym-1477785"></a>

## UMovieSceneCameraShakeSection::UMovieSceneCameraShakeSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSection.cpp, строка 10 · function

```
UMovieSceneCameraShakeSection::UMovieSceneCameraShakeSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–22

```
11 Инициализирует — : Super( ObjectInitializer )
13 Записывает в ShakeClass_DEPRECATED значение nullptr
14 Записывает в PlayScale_DEPRECATED значение 1.f
15 Записывает в PlaySpace_DEPRECATED значение ECameraShakePlaySpace::CameraLocal
16 Записывает в UserDefinedPlaySpace_DEPRECATED значение FRotator::ZeroRotator
18 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
```

<a id="sym-1477786"></a>

## UMovieSceneCameraShakeSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSection.cpp, строка 24 · function

```
void UMovieSceneCameraShakeSection::PostLoad()
```

AST · строки 24–47

```
26 Если (ShakeClass_DEPRECATED != nullptr)
28   Записывает в ShakeData.ShakeClass значение ShakeClass_DEPRECATED
31 Если (PlayScale_DEPRECATED != 1.f)
33   Записывает в ShakeData.PlayScale значение PlayScale_DEPRECATED
36 Если (PlaySpace_DEPRECATED != ECameraShakePlaySpace::CameraLocal)
38   Записывает в ShakeData.PlaySpace значение PlaySpace_DEPRECATED
41 Если (UserDefinedPlaySpace_DEPRECATED != FRotator::ZeroRotator)
43   Записывает в ShakeData.UserDefinedPlaySpace значение UserDefinedPlaySpace_DEPRECATED
46 Вызывает Super::PostLoad()
```

<a id="sym-1477787"></a>

## UMovieSceneCameraShakeSection::GetSourceObject

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSection.cpp, строка 49 · function

```
UObject * UMovieSceneCameraShakeSection::GetSourceObject() const
```

AST · строки 49–52

```
51 Возвращает ShakeData.ShakeClass
```

<a id="sym-1477788"></a>

## UMovieSceneCameraShakeSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSection.cpp, строка 54 · function

```
void UMovieSceneCameraShakeSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 54–74

```
56 Объявляет — using namespace UE::MovieScene;
58 Если (!ShakeData.ShakeClass)
60   Завершает вызов без значения
63 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
64 Объявляет — const FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
66 Объявляет — const FGuid ObjectBindingID = Params.GetObjectBindingID();
67 Объявляет — FMovieSceneCameraShakeComponentData ComponentData(ShakeData, *this);
69 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .Add(TrackComponents->CameraShake, ComponentData) )
```

<a id="sym-1477789"></a>

## UMovieSceneCameraShakeSourceShakeSection::UMovieSceneCameraShakeSourceShakeSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSourceShakeSection.cpp, строка 8 · function

```
UMovieSceneCameraShakeSourceShakeSection::UMovieSceneCameraShakeSourceShakeSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super( ObjectInitializer )
11 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
```

<a id="sym-1477790"></a>

## UMovieSceneCameraShakeSourceShakeSection::GetSourceObject

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSourceShakeSection.cpp, строка 14 · function

```
UObject * UMovieSceneCameraShakeSourceShakeSection::GetSourceObject() const
```

AST · строки 14–17

```
16 Возвращает ShakeData.ShakeClass
```

<a id="sym-1477791"></a>

## UMovieSceneCameraShakeSourceShakeSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSourceShakeSection.cpp, строка 19 · function

```
void UMovieSceneCameraShakeSourceShakeSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 19–34

```
21 Объявляет — using namespace UE::MovieScene;
23 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
24 Объявляет — const FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
26 Объявляет — const FGuid ObjectBindingID = Params.GetObjectBindingID();
27 Объявляет — FMovieSceneCameraShakeComponentData ComponentData(ShakeData, *this);
29 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponents->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .Add(TrackComponents->CameraShake, ComponentData) )
```

<a id="sym-1477792"></a>

## UMovieSceneCameraShakeSourceTriggerSection::UMovieSceneCameraShakeSourceTriggerSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSourceTriggerSection.cpp, строка 12 · function

```
UMovieSceneCameraShakeSourceTriggerSection::UMovieSceneCameraShakeSourceTriggerSection(const FObjectInitializer & Init)
```

AST · строки 12–20

```
13 Инициализирует — : Super(Init)
15 Ветка препроцессора — #if WITH_EDITOR
16   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(Channel, FMovieSceneChannelMetaData())
17   Ветка препроцессора — #else
18     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(Channel)
```

<a id="sym-1477793"></a>

## UMovieSceneCameraShakeSourceTriggerSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSourceTriggerSection.cpp, строка 22 · function

```
bool UMovieSceneCameraShakeSourceTriggerSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 22–37

```
24 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
26 Объявляет — TArrayView<const FFrameNumber> Times = Channel.GetData().GetTimes();
27 Цикл — for (int32 Index = 0; Index < Times.Num(); ++Index)
29   Если (EffectiveRange.Contains(Times[Index]))
31     Объявляет — TRange<FFrameNumber> Range(Times[Index]);
32     Вызывает OutFieldBuilder->AddOneShotEntity(Range, this, Index, MetaDataIndex)
36 Возвращает true
```

<a id="sym-1477794"></a>

## UMovieSceneCameraShakeSourceTriggerSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCameraShakeSourceTriggerSection.cpp, строка 39 · function

```
void UMovieSceneCameraShakeSourceTriggerSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 39–62

```
41 Объявляет — using namespace UE::MovieScene;
43 Объявляет — const int32 ShakeIndex = static_cast<int32>(Params.EntityID);
45 Объявляет — TArrayView<const FFrameNumber> Times = Channel.GetData().GetTimes();
46 Объявляет — TArrayView<const FMovieSceneCameraShakeSourceTrigger> Shakes = Channel.GetData().GetValues();
47 Если (!ensureMsgf( Shakes.IsValidIndex(ShakeIndex), TEXT("Attempting to import a camera shake entity for an invalid index (Index: %d, Num: %d)"), ShakeIndex, Shakes.Num()))
51   Завершает вызов без значения
54 Объявляет — UMovieSceneCameraShakeInstantiatorSystem* ShakeSystem = EntityLinker->LinkSystem<UMovieSceneCameraShakeInstantiatorSystem>();
55 Если (ensure(ShakeSystem))
57   Вызывает ShakeSystem->AddShakeTrigger(Params.Sequence.InstanceHandle, Params.GetObjectBindingID(), Times[ShakeIndex], Shakes[ShakeIndex])
60   Вызывает EntityLinker->EntityManager.MimicStructureChanged()
```

<a id="sym-1477795"></a>

## UMovieSceneCinematicShotSection::UMovieSceneCinematicShotSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCinematicShotSection.cpp, строка 11 · function

```
UMovieSceneCinematicShotSection::UMovieSceneCinematicShotSection(const FObjectInitializer & ObjInitializer)
```

AST · строки 11–13

```
12 Инициализирует — : Super(ObjInitializer)
13 Пустое тело функции.
```

<a id="sym-1477796"></a>

## UMovieSceneCinematicShotSection::GetShotDisplayName

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCinematicShotSection.cpp, строка 15 · function

```
FString UMovieSceneCinematicShotSection::GetShotDisplayName() const
```

AST · строки 15–22

```
17 Если (ShotDisplayName.IsEmpty() && GetSequence())
19   Возвращает GetSequence()->GetName()
21 Возвращает ShotDisplayName
```

<a id="sym-1477797"></a>

## UMovieSceneCinematicShotSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCinematicShotSection.cpp, строка 24 · function

```
void UMovieSceneCinematicShotSection::PostLoad()
```

AST · строки 24–33

```
26 Вызывает Super::PostLoad()
28 Если (!DisplayName_DEPRECATED.IsEmpty())
30   Записывает в ShotDisplayName значение DisplayName_DEPRECATED.ToString()
31   Записывает в DisplayName_DEPRECATED значение FText::GetEmpty()
```

<a id="sym-1477798"></a>

## FColorSectionEditorData::FColorSectionEditorData

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 17 · function

```
FColorSectionEditorData::FColorSectionEditorData()
```

AST · строки 17–46

```
19 Вызывает MetaData[0].SetIdentifiers("Color.R", FCommonChannelData::ChannelR)
20 Записывает в MetaData[0].SubPropertyPath значение TEXT("R")
21 Записывает в MetaData[0].SortOrder значение 0
22 Записывает в MetaData[0].Color значение FCommonChannelData::RedChannelColor
23 Записывает в MetaData[0].bCanCollapseToTrack значение false
25 Вызывает MetaData[1].SetIdentifiers("Color.G", FCommonChannelData::ChannelG)
26 Записывает в MetaData[1].SubPropertyPath значение TEXT("G")
27 Записывает в MetaData[1].SortOrder значение 1
28 Записывает в MetaData[1].Color значение FCommonChannelData::GreenChannelColor
29 Записывает в MetaData[1].bCanCollapseToTrack значение false
31 Вызывает MetaData[2].SetIdentifiers("Color.B", FCommonChannelData::ChannelB)
32 Записывает в MetaData[2].SubPropertyPath значение TEXT("B")
33 Записывает в MetaData[2].SortOrder значение 2
34 Записывает в MetaData[2].Color значение FCommonChannelData::BlueChannelColor
35 Записывает в MetaData[2].bCanCollapseToTrack значение false
37 Вызывает MetaData[3].SetIdentifiers("Color.A", FCommonChannelData::ChannelA)
38 Записывает в MetaData[3].SubPropertyPath значение TEXT("A")
39 Записывает в MetaData[3].SortOrder значение 3
40 Записывает в MetaData[3].bCanCollapseToTrack значение false
42 Записывает в ExternalValues[0].OnGetExternalValue значение ExtractChannelR
43 Записывает в ExternalValues[1].OnGetExternalValue значение ExtractChannelG
44 Записывает в ExternalValues[2].OnGetExternalValue значение ExtractChannelB
45 Записывает в ExternalValues[3].OnGetExternalValue значение ExtractChannelA
```

<a id="sym-1477799"></a>

## FColorSectionEditorData::GetPropertyValue

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 48 · function

```
FLinearColor FColorSectionEditorData::GetPropertyValue(UObject & InObject,FTrackInstancePropertyBindings & Bindings)
```

AST · строки 48–71

```
50 Объявляет — const FName SlateColorName("SlateColor");
52 Объявляет — const UStruct* ColorStruct = Bindings.GetPropertyStruct(InObject);
53 Если (ColorStruct != nullptr)
55   Если (ColorStruct->GetFName() == SlateColorName)
57     Возвращает Bindings.GetCurrentValue<FSlateColor>(InObject).GetSpecifiedColor()
60   Если (ColorStruct->GetFName() == NAME_LinearColor)
62     Возвращает Bindings.GetCurrentValue<FLinearColor>(InObject)
65   Если (ColorStruct->GetFName() == NAME_Color)
67     Возвращает Bindings.GetCurrentValue<FColor>(InObject)
70 Возвращает FLinearColor(0.f,0.f,0.f,0.f)
```

<a id="sym-1477800"></a>

## FColorSectionEditorData::ExtractChannelR

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 73 · function

```
TOptional<float> FColorSectionEditorData::ExtractChannelR(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 73–76

```
75 Возвращает Bindings ? GetPropertyValue(InObject, *Bindings).R : TOptional<float>()
```

<a id="sym-1477801"></a>

## FColorSectionEditorData::ExtractChannelG

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 77 · function

```
TOptional<float> FColorSectionEditorData::ExtractChannelG(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 77–80

```
79 Возвращает Bindings ? GetPropertyValue(InObject, *Bindings).G : TOptional<float>()
```

<a id="sym-1477802"></a>

## FColorSectionEditorData::ExtractChannelB

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 81 · function

```
TOptional<float> FColorSectionEditorData::ExtractChannelB(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 81–84

```
83 Возвращает Bindings ? GetPropertyValue(InObject, *Bindings).B : TOptional<float>()
```

<a id="sym-1477803"></a>

## FColorSectionEditorData::ExtractChannelA

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 85 · function

```
TOptional<float> FColorSectionEditorData::ExtractChannelA(UObject & InObject,FTrackInstancePropertyBindings * Bindings)
```

AST · строки 85–88

```
87 Возвращает Bindings ? GetPropertyValue(InObject, *Bindings).A : TOptional<float>()
```

<a id="sym-1477804"></a>

## FMovieSceneColorKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 98 · function

```
void FMovieSceneColorKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

Передаёт управление KeyStructInterop.Apply с аргументами Time. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает KeyStructInterop.Apply(Time)
```

<a id="sym-1477805"></a>

## UMovieSceneColorSection::UMovieSceneColorSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 107 · function

```
UMovieSceneColorSection::UMovieSceneColorSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 107–139

```
108 Инициализирует — : Super(ObjectInitializer)
110 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
116 Записывает в BlendType значение EMovieSceneBlendType::Absolute
117 Записывает в bSupportsInfiniteRange значение true
119 Объявляет — FMovieSceneChannelProxyData Channels;
121 Ветка препроцессора — #if WITH_EDITOR
123   Объявляет — static FColorSectionEditorData EditorData;
124   Вызывает Channels.Add(RedCurve, EditorData.MetaData[0], EditorData.ExternalValues[0])
125   Вызывает Channels.Add(GreenCurve, EditorData.MetaData[1], EditorData.ExternalValues[1])
126   Вызывает Channels.Add(BlueCurve, EditorData.MetaData[2], EditorData.ExternalValues[2])
127   Вызывает Channels.Add(AlphaCurve, EditorData.MetaData[3], EditorData.ExternalValues[3])
129   Ветка препроцессора — #else
131     Вызывает Channels.Add(RedCurve)
132     Вызывает Channels.Add(GreenCurve)
133     Вызывает Channels.Add(BlueCurve)
134     Вызывает Channels.Add(AlphaCurve)
138 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-1477806"></a>

## UMovieSceneColorSection::GetKeyStruct

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 144 · function

```
TSharedPtr<FStructOnScope> UMovieSceneColorSection::GetKeyStruct(TArrayView<const FKeyHandle> KeyHandles)
```

AST · строки 144–163

```
146 Если (!ChannelProxy)
148   Вызывает GetChannelProxy()
151 Объявляет — TSharedRef<FStructOnScope> KeyStruct = MakeShareable(new FStructOnScope(FMovieSceneColorKeyStruct::StaticStruct()));
152 Объявляет — auto Struct = (FMovieSceneColorKeyStruct*)KeyStruct->GetStructMemory();
154 Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneFloatChannel>(0), &Struct->Color.R, KeyHandles))
155 Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneFloatChannel>(1), &Struct->Color.G, KeyHandles))
156 Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneFloatChannel>(2), &Struct->Color.B, KeyHandles))
157 Вызывает Struct->KeyStructInterop.Add(FMovieSceneChannelValueHelper(ChannelProxy->MakeHandle<FMovieSceneFloatChannel>(3), &Struct->Color.A, KeyHandles))
159 Вызывает Struct->KeyStructInterop.SetStartingValues()
160 Записывает в Struct->Time значение Struct->KeyStructInterop.GetUnifiedKeyTime().Get(0)
162 Возвращает KeyStruct
```

<a id="sym-1477807"></a>

## UMovieSceneColorSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 165 · function

```
bool UMovieSceneColorSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 165–169

```
167 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
168 Возвращает true
```

<a id="sym-1477808"></a>

## UMovieSceneColorSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneColorSection.cpp, строка 171 · function

```
void UMovieSceneColorSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 171–189

```
173 Объявляет — using namespace UE::MovieScene;
175 Если (!RedCurve.HasAnyData() && !GreenCurve.HasAnyData() && !BlueCurve.HasAnyData() && !AlphaCurve.HasAnyData())
177   Завершает вызов без значения
180 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
181 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
183 Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Color) .AddConditional(Components->FloatChannel[0], &RedCurve, RedCurve.HasAnyData()) .AddConditional(Components->FloatChannel[1], &GreenCurve, GreenCurve.HasAnyData()) .AddConditional(Components->FloatChannel[2], &BlueCurve, BlueCurve.HasAnyData()) .AddConditional(Components->FloatChannel[3], &AlphaCurve, AlphaCurve.HasAnyData()) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1477809"></a>

## UE::MovieScene::EncodeMaterialParameterEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 21 · function

```
uint32 UE::MovieScene::EncodeMaterialParameterEntityID(int32 InIndex,uint8 InType)
```

AST · строки 21–25

```
23 Вызывает check(InIndex >= 0 && InIndex < int32(0x00FFFFFF))
24 Возвращает static_cast<uint32>(InIndex) | (uint32(InType) << 24)
```

<a id="sym-1477810"></a>

## UE::MovieScene::DecodeMaterialParameterEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 26 · function

```
void UE::MovieScene::DecodeMaterialParameterEntityID(uint32 InEntityID,int32 & OutIndex,uint8 & OutType)
```

AST · строки 26–31

```
29 Записывает в OutIndex значение static_cast<int32>(InEntityID & 0x00FFFFFF)
30 Записывает в OutType значение InEntityID >> 24
```

<a id="sym-1477811"></a>

## FScalarMaterialParameterInfoAndCurve::FScalarMaterialParameterInfoAndCurve

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 36 · function

```
FScalarMaterialParameterInfoAndCurve::FScalarMaterialParameterInfoAndCurve(const FMaterialParameterInfo & InParameterInfo)
```

Выполняет присваивание ParameterInfo из InParameterInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в ParameterInfo значение InParameterInfo
```

<a id="sym-1477812"></a>

## FColorMaterialParameterInfoAndCurves::FColorMaterialParameterInfoAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 41 · function

```
FColorMaterialParameterInfoAndCurves::FColorMaterialParameterInfoAndCurves(const FMaterialParameterInfo & InParameterInfo)
```

Выполняет присваивание ParameterInfo из InParameterInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в ParameterInfo значение InParameterInfo
```

<a id="sym-1477813"></a>

## UMovieSceneComponentMaterialParameterSection::UMovieSceneComponentMaterialParameterSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 46 · function

```
UMovieSceneComponentMaterialParameterSection::UMovieSceneComponentMaterialParameterSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–51

```
47 Инициализирует — : Super(ObjectInitializer)
49 Записывает в bSupportsInfiniteRange значение true
50 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
```

<a id="sym-1477814"></a>

## UMovieSceneComponentMaterialParameterSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 53 · function

```
EMovieSceneChannelProxyType UMovieSceneComponentMaterialParameterSection::CacheChannelProxy()
```

AST · строки 53–155

```
55 Объявляет — FMovieSceneChannelProxyData Channels;
57 Ветка препроцессора — #if WITH_EDITOR
59   Объявляет — auto GetMaterialParameterDisplayText = [](const FText& ParameterName, const FString& InLayerName, const FString& InAssetName) { FText DisplayName = ParameterName; if (!InLayerName.IsEmpty() && !InAssetName.IsEmpty()) { DisplayName = FText::Format(LOCTEXT("MaterialParameterDisplayText", "{0} ({1}.{2})"), ParameterName, FText::FromString(InLayerName), FText::FromString(InAssetName)); } return DisplayName; };
68   Объявляет — auto GetMaterialParameterPath = [](const FName& ParameterName, const FString& InLayerName, const FString& InAssetName) { FString Path = ParameterName.ToString(); if (!InLayerName.IsEmpty() && !InAssetName.IsEmpty()) { Path = FString::Printf(TEXT("%s.%s.%s"), *InLayerName, *InAssetName, *ParameterName.ToString()); } return Path; };
77   Объявляет — auto GetMaterialParameterTooltipText = [](IMovieScenePlayer* Player, FGuid BindingID, FMovieSceneSequenceID SequenceID, FString ParameterPath) { return FText::Format(LOCTEXT("MaterialParameterPath", "Path: {0}"), FText::FromString(ParameterPath)); };
81   Объявляет — int32 SortOrder = 0;
82   Перебор — for (FScalarMaterialParameterInfoAndCurve& Scalar : ScalarParameterInfosAndCurves)
84     Объявляет — FString ParameterPath = *GetMaterialParameterPath(Scalar.ParameterInfo.Name, Scalar.ParameterLayerName, Scalar.ParameterAssetName);
85     Объявляет — FText ParameterDisplayName = GetMaterialParameterDisplayText(FText::FromName(Scalar.ParameterInfo.Name), Scalar.ParameterLayerName, Scalar.ParameterAssetName);
86     Объявляет — FMovieSceneChannelMetaData MetaData(*ParameterPath, ParameterDisplayName);
88     Вызывает MetaData.GetTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath)
89     Записывает в MetaData.bCanCollapseToTrack значение false
90     Записывает в MetaData.SortOrder значение SortOrder++
91     Вызывает Channels.Add(Scalar.ParameterCurve, MetaData, TMovieSceneExternalValue<float>())
93   Перебор — for (FColorMaterialParameterInfoAndCurves& Color : ColorParameterInfosAndCurves)
95     Объявляет — FString ParameterPath = GetMaterialParameterPath(Color.ParameterInfo.Name, Color.ParameterLayerName, Color.ParameterAssetName);
96     Объявляет — FText ParameterDisplayName = GetMaterialParameterDisplayText(FText::FromName(Color.ParameterInfo.Name), Color.ParameterLayerName, Color.ParameterAssetName);
97     Объявляет — FText Group = FText::FromString(ParameterPath);
99     Объявляет — FText RChannelDisplayName = !Color.ParameterChannelNames.R.IsEmpty() ? Color.ParameterChannelNames.R : FCommonChannelData::ChannelR;
100     Объявляет — FText GChannelDisplayName = !Color.ParameterChannelNames.G.IsEmpty() ? Color.ParameterChannelNames.G : FCommonChannelData::ChannelG;
101     Объявляет — FText BChannelDisplayName = !Color.ParameterChannelNames.B.IsEmpty() ? Color.ParameterChannelNames.B : FCommonChannelData::ChannelB;
102     Объявляет — FText AChannelDisplayName = !Color.ParameterChannelNames.A.IsEmpty() ? Color.ParameterChannelNames.A : FCommonChannelData::ChannelA;
104     Объявляет — FMovieSceneChannelMetaData MetaData_R(*(ParameterPath + TEXT("R")), RChannelDisplayName, Group);
105     Вызывает MetaData_R.GetTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath + TEXT(".R"))
106     Записывает в MetaData_R.SortOrder значение SortOrder++
107     Записывает в MetaData_R.Color значение FCommonChannelData::RedChannelColor
108     Вызывает MetaData_R.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, ParameterDisplayName.ToString())
109     Вызывает MetaData_R.GetGroupTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath)
111     Объявляет — FMovieSceneChannelMetaData MetaData_G(*(ParameterPath + TEXT("G")), GChannelDisplayName, Group);
112     Вызывает MetaData_G.GetTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath + TEXT(".G"))
113     Записывает в MetaData_G.SortOrder значение SortOrder++
114     Записывает в MetaData_G.Color значение FCommonChannelData::GreenChannelColor
115     Вызывает MetaData_G.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, ParameterDisplayName.ToString())
116     Вызывает MetaData_G.GetGroupTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath)
118     Объявляет — FMovieSceneChannelMetaData MetaData_B(*(ParameterPath + TEXT("B")), BChannelDisplayName, Group);
119     Вызывает MetaData_B.GetTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath + TEXT(".B"))
120     Записывает в MetaData_B.SortOrder значение SortOrder++
121     Записывает в MetaData_B.Color значение FCommonChannelData::BlueChannelColor
122     Вызывает MetaData_B.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, ParameterDisplayName.ToString())
123     Вызывает MetaData_B.GetGroupTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath)
125     Объявляет — FMovieSceneChannelMetaData MetaData_A(*(ParameterPath + TEXT("A")), AChannelDisplayName, Group);
126     Вызывает MetaData_A.GetTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath + TEXT(".A"))
127     Записывает в MetaData_A.SortOrder значение SortOrder++
128     Вызывает MetaData_A.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, ParameterDisplayName.ToString())
129     Вызывает MetaData_A.GetGroupTooltipTextDelegate.BindLambda(GetMaterialParameterTooltipText, ParameterPath)
131     Вызывает Channels.Add(Color.RedCurve, MetaData_R, TMovieSceneExternalValue<float>())
132     Вызывает Channels.Add(Color.GreenCurve, MetaData_G, TMovieSceneExternalValue<float>())
133     Вызывает Channels.Add(Color.BlueCurve, MetaData_B, TMovieSceneExternalValue<float>())
134     Вызывает Channels.Add(Color.AlphaCurve, MetaData_A, TMovieSceneExternalValue<float>())
136   Ветка препроцессора — #else
138     Перебор — for (FScalarMaterialParameterInfoAndCurve& Scalar : ScalarParameterInfosAndCurves)
140       Вызывает Channels.Add(Scalar.ParameterCurve)
143     Перебор — for (FColorMaterialParameterInfoAndCurves& Color : ColorParameterInfosAndCurves)
145       Вызывает Channels.Add(Color.RedCurve)
146       Вызывает Channels.Add(Color.GreenCurve)
147       Вызывает Channels.Add(Color.BlueCurve)
148       Вызывает Channels.Add(Color.AlphaCurve)
152 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
154 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-1477815"></a>

## UMovieSceneComponentMaterialParameterSection::CacheChannelProxy::__anon8aa6f5f50102

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 60 · function

```
UMovieSceneComponentMaterialParameterSection::CacheChannelProxy::__anon8aa6f5f50102(const FText& ParameterName, const FString& InLayerName, const FString& InAssetName)
```

Лямбда AST · строки 60–67

```
59 Захват лямбды — []
61 Объявляет — FText DisplayName = ParameterName;
62 Если (!InLayerName.IsEmpty() && !InAssetName.IsEmpty())
64   Записывает в DisplayName значение FText::Format(LOCTEXT("MaterialParameterDisplayText", "{0} ({1}.{2})"), ParameterName, FText::FromString(InLayerName), FText::FromString(InAssetName))
66 Возвращает DisplayName
```

<a id="sym-1477816"></a>

## UMovieSceneComponentMaterialParameterSection::CacheChannelProxy::__anon8aa6f5f50202

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 69 · function

```
UMovieSceneComponentMaterialParameterSection::CacheChannelProxy::__anon8aa6f5f50202(const FName& ParameterName, const FString& InLayerName, const FString& InAssetName)
```

Лямбда AST · строки 69–76

```
68 Захват лямбды — []
70 Объявляет — FString Path = ParameterName.ToString();
71 Если (!InLayerName.IsEmpty() && !InAssetName.IsEmpty())
73   Записывает в Path значение FString::Printf(TEXT("%s.%s.%s"), *InLayerName, *InAssetName, *ParameterName.ToString())
75 Возвращает Path
```

<a id="sym-1477817"></a>

## UMovieSceneComponentMaterialParameterSection::CacheChannelProxy::__anon8aa6f5f50302

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 78 · function

```
UMovieSceneComponentMaterialParameterSection::CacheChannelProxy::__anon8aa6f5f50302(IMovieScenePlayer* Player, FGuid BindingID, FMovieSceneSequenceID SequenceID, FString ParameterPath)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — []
79 Возвращает FText::Format(LOCTEXT("MaterialParameterPath", "Path: {0}"), FText::FromString(ParameterPath))
```

<a id="sym-1477818"></a>

## UMovieSceneComponentMaterialParameterSection::PostEditImport

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 157 · function

```
void UMovieSceneComponentMaterialParameterSection::PostEditImport()
```

AST · строки 157–162

```
159 Вызывает Super::PostEditImport()
161 Вызывает CacheChannelProxy()
```

<a id="sym-1477819"></a>

## UMovieSceneComponentMaterialParameterSection::PostEditUndo

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 164 · function

```
void UMovieSceneComponentMaterialParameterSection::PostEditUndo()
```

AST · строки 164–169

```
166 Вызывает Super::PostEditUndo()
168 Вызывает CacheChannelProxy()
```

<a id="sym-1477820"></a>

## UMovieSceneComponentMaterialParameterSection::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 171 · function

```
void UMovieSceneComponentMaterialParameterSection::AddScalarParameterKey(const FMaterialParameterInfo & InParameterInfo,FFrameNumber InTime,float InValue,const FString & InLayerName,const FString & InAssetName,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 171–200

```
173 Объявляет — FMovieSceneFloatChannel* ExistingChannel = nullptr;
174 Перебор — for (FScalarMaterialParameterInfoAndCurve& ScalarParameterInfoAndCurve : ScalarParameterInfosAndCurves)
176   Если (ScalarParameterInfoAndCurve.ParameterInfo == InParameterInfo)
178     Записывает в ExistingChannel значение &ScalarParameterInfoAndCurve.ParameterCurve
179     Выходит из ближайшего цикла или switch — break;
182 Если (ExistingChannel == nullptr)
184   Объявляет — const int32 NewIndex = ScalarParameterInfosAndCurves.Add(FScalarMaterialParameterInfoAndCurve(InParameterInfo));
185   Ветка препроцессора — #if WITH_EDITOR
186     Записывает в ScalarParameterInfosAndCurves[NewIndex].ParameterLayerName значение InLayerName
187     Записывает в ScalarParameterInfosAndCurves[NewIndex].ParameterAssetName значение InAssetName
189   Записывает в ExistingChannel значение &ScalarParameterInfosAndCurves[NewIndex].ParameterCurve
190   Вызывает CacheChannelProxy()
193 Объявляет — EMovieSceneKeyInterpolation Interpolation = GetInterpolationMode(ExistingChannel, InTime, DefaultInterpolation);
194 Вызывает AddKeyToChannel(ExistingChannel, InTime, InValue, Interpolation)
196 Если (TryModify())
198   Вызывает SetRange(TRange<FFrameNumber>::Hull(TRange<FFrameNumber>(InTime), GetRange()))
```

<a id="sym-1477821"></a>

## UMovieSceneComponentMaterialParameterSection::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 202 · function

```
void UMovieSceneComponentMaterialParameterSection::AddColorParameterKey(const FMaterialParameterInfo & InParameterInfo,FFrameNumber InTime,FLinearColor InValue,const FString & InLayerName,const FString & InAssetName,const FParameterChannelNames & InChannelNames,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 202–243

```
204 Объявляет — FColorMaterialParameterInfoAndCurves* ExistingCurves = nullptr;
205 Перебор — for (FColorMaterialParameterInfoAndCurves& ColorParameterInfoAndCurve : ColorParameterInfosAndCurves)
207   Если (ColorParameterInfoAndCurve.ParameterInfo == InParameterInfo)
209     Записывает в ExistingCurves значение &ColorParameterInfoAndCurve
210     Выходит из ближайшего цикла или switch — break;
213 Если (ExistingCurves == nullptr)
215   Объявляет — int32 NewIndex = ColorParameterInfosAndCurves.Add(FColorMaterialParameterInfoAndCurves(InParameterInfo));
216   Записывает в ExistingCurves значение &ColorParameterInfosAndCurves[NewIndex]
217   Ветка препроцессора — #if WITH_EDITOR
218     Записывает в ColorParameterInfosAndCurves[NewIndex].ParameterLayerName значение InLayerName
219     Записывает в ColorParameterInfosAndCurves[NewIndex].ParameterAssetName значение InAssetName
220     Записывает в ColorParameterInfosAndCurves[NewIndex].ParameterChannelNames значение InChannelNames
222   Вызывает CacheChannelProxy()
225 Объявляет — EMovieSceneKeyInterpolation RedInterpolation = GetInterpolationMode(&ExistingCurves->RedCurve, InTime, DefaultInterpolation);
226 Вызывает AddKeyToChannel(&ExistingCurves->RedCurve, InTime, InValue.R, RedInterpolation)
228 Объявляет — EMovieSceneKeyInterpolation GreenInterpolation = GetInterpolationMode(&ExistingCurves->GreenCurve, InTime, DefaultInterpolation);
229 Вызывает AddKeyToChannel(&ExistingCurves->GreenCurve, InTime, InValue.G, GreenInterpolation)
231 Объявляет — EMovieSceneKeyInterpolation BlueInterpolation = GetInterpolationMode(&ExistingCurves->BlueCurve, InTime, DefaultInterpolation);
232 Вызывает AddKeyToChannel(&ExistingCurves->BlueCurve, InTime, InValue.B, BlueInterpolation)
234 Объявляет — EMovieSceneKeyInterpolation AlphaInterpolation = GetInterpolationMode(&ExistingCurves->AlphaCurve, InTime, DefaultInterpolation);
235 Вызывает AddKeyToChannel(&ExistingCurves->AlphaCurve, InTime, InValue.A, AlphaInterpolation)
239 Если (TryModify())
241   Вызывает SetRange(TRange<FFrameNumber>::Hull(TRange<FFrameNumber>(InTime), GetRange()))
```

<a id="sym-1477822"></a>

## UMovieSceneComponentMaterialParameterSection::RemoveScalarParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 245 · function

```
bool UMovieSceneComponentMaterialParameterSection::RemoveScalarParameter(const FMaterialParameterInfo & InParameterInfo)
```

AST · строки 245–257

```
247 Цикл — for (int32 i = 0; i < ScalarParameterInfosAndCurves.Num(); i++)
249   Если (ScalarParameterInfosAndCurves[i].ParameterInfo == InParameterInfo)
251     Вызывает ScalarParameterInfosAndCurves.RemoveAt(i)
252     Вызывает CacheChannelProxy()
253     Возвращает true
256 Возвращает false
```

<a id="sym-1477823"></a>

## UMovieSceneComponentMaterialParameterSection::RemoveColorParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 259 · function

```
bool UMovieSceneComponentMaterialParameterSection::RemoveColorParameter(const FMaterialParameterInfo & InParameterInfo)
```

AST · строки 259–271

```
261 Цикл — for (int32 i = 0; i < ColorParameterInfosAndCurves.Num(); i++)
263   Если (ColorParameterInfosAndCurves[i].ParameterInfo == InParameterInfo)
265     Вызывает ColorParameterInfosAndCurves.RemoveAt(i)
266     Вызывает CacheChannelProxy()
267     Возвращает true
270 Возвращает false
```

<a id="sym-1477824"></a>

## UMovieSceneComponentMaterialParameterSection::RemoveScalarParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 274 · function

```
bool UMovieSceneComponentMaterialParameterSection::RemoveScalarParameter(FName InParameterPath)
```

AST · строки 274–299

```
276 Объявляет — TArray<FString> ParameterPathArray;
277 Вызывает InParameterPath.ToString().ParseIntoArray(ParameterPathArray, TEXT("."))
278 Цикл — for (int32 i = 0; i < ScalarParameterInfosAndCurves.Num(); i++)
280   Объявляет — bool bFound = false;
281   Если (ParameterPathArray.Num() == 3)
283     Записывает в bFound значение ScalarParameterInfosAndCurves[i].ParameterLayerName == *ParameterPathArray[0] && ScalarParameterInfosAndCurves[i].ParameterAssetName == ParameterPathArray[1] && ScalarParameterInfosAndCurves[i].ParameterInfo.Name == ParameterPathArray[2]
287   Иначе
287     Если (ParameterPathArray.Num() == 1)
289       Записывает в bFound значение ScalarParameterInfosAndCurves[i].ParameterInfo.Name == *ParameterPathArray[0]
291   Если (bFound)
293     Вызывает ScalarParameterInfosAndCurves.RemoveAt(i)
294     Вызывает CacheChannelProxy()
295     Возвращает true
298 Возвращает false
```

<a id="sym-1477825"></a>

## UMovieSceneComponentMaterialParameterSection::RemoveColorParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 301 · function

```
bool UMovieSceneComponentMaterialParameterSection::RemoveColorParameter(FName InParameterPath)
```

AST · строки 301–326

```
303 Объявляет — TArray<FString> ParameterPathArray;
304 Вызывает InParameterPath.ToString().ParseIntoArray(ParameterPathArray, TEXT("."))
305 Цикл — for (int32 i = 0; i < ColorParameterInfosAndCurves.Num(); i++)
307   Объявляет — bool bFound = false;
308   Если (ParameterPathArray.Num() == 3)
310     Записывает в bFound значение ColorParameterInfosAndCurves[i].ParameterLayerName == *ParameterPathArray[0] && ColorParameterInfosAndCurves[i].ParameterAssetName == ParameterPathArray[1] && ColorParameterInfosAndCurves[i].ParameterInfo.Name == ParameterPathArray[2]
314   Иначе
314     Если (ParameterPathArray.Num() == 1)
316       Записывает в bFound значение ColorParameterInfosAndCurves[i].ParameterInfo.Name == *ParameterPathArray[0]
318   Если (bFound)
320     Вызывает ColorParameterInfosAndCurves.RemoveAt(i)
321     Вызывает CacheChannelProxy()
322     Возвращает true
325 Возвращает false
```

<a id="sym-1477826"></a>

## UMovieSceneComponentMaterialParameterSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 329 · function

```
void UMovieSceneComponentMaterialParameterSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 329–393

```
331 Объявляет — using namespace UE::MovieScene;
333 Объявляет — uint8 ParameterType = 0;
334 Объявляет — int32 EntityIndex = 0;
335 Вызывает DecodeMaterialParameterEntityID(Params.EntityID, EntityIndex, ParameterType)
337 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
338 Объявляет — FMovieSceneTracksComponentTypes* TracksComponentTypes = FMovieSceneTracksComponentTypes::Get();
340 Объявляет — FGuid ObjectBindingID = Params.GetObjectBindingID();
343 Объявляет — FComponentMaterialInfo MaterialInfo;
344 Если (UMovieSceneComponentMaterialTrack* MaterialTrack = GetTypedOuter<UMovieSceneComponentMaterialTrack>())
346   Записывает в MaterialInfo значение MaterialTrack->GetMaterialInfo()
349 Объявляет — TEntityBuilder<TAddConditional<FGuid>> BaseBuilder = FEntityBuilder() .AddConditional(BuiltInComponentTypes->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid());
352 Выбор ветви — switch (ParameterType)
354   Ветка 0
356     Объявляет — const FScalarMaterialParameterInfoAndCurve& Scalar = ScalarParameterInfosAndCurves[EntityIndex];
358     Если (Scalar.ParameterCurve.HasAnyData())
360       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->ScalarMaterialParameterInfo, Scalar.ParameterInfo) .Add(BuiltInComponentTypes->FloatChannel[0], &Scalar.ParameterCurve) .Add(TracksComponentTypes->ComponentMaterialInfo, MaterialInfo) // If the section has no valid blend type (legacy data), make it use absolute blending. // Otherwise, the base section class will add the appropriate blend type tag in BuildDefaultComponents. .AddTagConditional(BuiltInComponentTypes->Tags.AbsoluteBlend, !GetBlendType().IsValid()) )
370     Выходит из ближайшего цикла или switch — break;
372   Ветка 1
374     Объявляет — const FColorMaterialParameterInfoAndCurves& Color = ColorParameterInfosAndCurves[EntityIndex];
375     Если (Color.RedCurve.HasAnyData() || Color.GreenCurve.HasAnyData() || Color.BlueCurve.HasAnyData() || Color.AlphaCurve.HasAnyData())
377       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->ColorMaterialParameterInfo, Color.ParameterInfo) .AddConditional(BuiltInComponentTypes->FloatChannel[0], &Color.RedCurve, Color.RedCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[1], &Color.GreenCurve, Color.GreenCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[2], &Color.BlueCurve, Color.BlueCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[3], &Color.AlphaCurve, Color.AlphaCurve.HasAnyData()) .Add(TracksComponentTypes->ComponentMaterialInfo, MaterialInfo) // If the section has no valid blend type (legacy data), make it use absolute blending. // Otherwise, the base section class will add the appropriate blend type tag in BuildDefaultComponents. .AddTagConditional(BuiltInComponentTypes->Tags.AbsoluteBlend, !GetBlendType().IsValid()) )
390     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1477827"></a>

## UMovieSceneComponentMaterialParameterSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 395 · function

```
bool UMovieSceneComponentMaterialParameterSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 395–404

```
403 Возвращает true
```

<a id="sym-1477828"></a>

## UMovieSceneComponentMaterialParameterSection::ExternalPopulateEvaluationField

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneComponentMaterialParameterSection.cpp, строка 406 · function

```
void UMovieSceneComponentMaterialParameterSection::ExternalPopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 406–426

```
408 Объявляет — using namespace UE::MovieScene;
410 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
413 Объявляет — const int32 NumScalarID = ScalarParameterInfosAndCurves.Num();
414 Объявляет — const int32 NumColorID = ColorParameterInfosAndCurves.Num();
416 Цикл — for (int32 Index = 0; Index < NumScalarID; ++Index)
418   Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeMaterialParameterEntityID(Index, 0));
419   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
421 Цикл — for (int32 Index = 0; Index < NumColorID; ++Index)
423   Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeMaterialParameterEntityID(Index, 1));
424   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
```

<a id="sym-1477829"></a>

## IMovieSceneConstrainedSection::IMovieSceneConstrainedSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneConstrainedSection.cpp, строка 8 · function

```
IMovieSceneConstrainedSection::IMovieSceneConstrainedSection()
```

AST · строки 8–10

```
8 Инициализирует — : bDoNotRemoveChannel(false)
9 Пустое тело функции.
```

<a id="sym-1477830"></a>

## IMovieSceneConstrainedSection::SetDoNoRemoveChannel

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneConstrainedSection.cpp, строка 13 · function

```
void IMovieSceneConstrainedSection::SetDoNoRemoveChannel(bool bInDoNotRemoveChannel)
```

Выполняет присваивание bDoNotRemoveChannel из bInDoNotRemoveChannel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в bDoNotRemoveChannel значение bInDoNotRemoveChannel
```

<a id="sym-1477831"></a>

## IMovieSceneConstrainedSection::FindConstraint

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneConstrainedSection.cpp, строка 18 · function

```
UTickableConstraint * IMovieSceneConstrainedSection::FindConstraint(const FName InConstraintName) const
```

AST · строки 18–27

```
20 Объявляет — const TArray<FConstraintAndActiveChannel>& Constraints = GetConstraintsChannels();
21 Объявляет — const int32 ConstraintIndex = Constraints.IndexOfByPredicate([InConstraintName](const FConstraintAndActiveChannel& ConstraintChannel) { UTickableConstraint* Constraint = ConstraintChannel.GetConstraint().Get(); return Constraint && Constraint->GetFName() == InConstraintName; });
26 Возвращает ConstraintIndex != INDEX_NONE ? Constraints[ConstraintIndex].GetConstraint() : nullptr
```

<a id="sym-1477832"></a>

## IMovieSceneConstrainedSection::FindConstraint::__anon67d0086c0102

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneConstrainedSection.cpp, строка 22 · function

```
IMovieSceneConstrainedSection::FindConstraint::__anon67d0086c0102(const FConstraintAndActiveChannel& ConstraintChannel)
```

Лямбда AST · строки 22–25

```
21 Захват лямбды — [InConstraintName]
23 Объявляет — UTickableConstraint* Constraint = ConstraintChannel.GetConstraint().Get();
24 Возвращает Constraint && Constraint->GetFName() == InConstraintName
```

<a id="sym-1477833"></a>

## IMovieSceneConstrainedSection::FindConstraint

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneConstrainedSection.cpp, строка 29 · function

```
UTickableConstraint * IMovieSceneConstrainedSection::FindConstraint(FMovieSceneChannel * InChannel) const
```

AST · строки 29–38

```
31 Объявляет — const TArray<FConstraintAndActiveChannel>& Constraints = GetConstraintsChannels();
32 Объявляет — const int32 ConstraintIndex = Constraints.IndexOfByPredicate([InChannel](const FConstraintAndActiveChannel& ConstraintChannel) { return (InChannel && &ConstraintChannel.ActiveChannel == InChannel); });
37 Возвращает ConstraintIndex != INDEX_NONE ? Constraints[ConstraintIndex].GetConstraint() : nullptr
```

<a id="sym-1477834"></a>

## IMovieSceneConstrainedSection::FindConstraint::__anon67d0086c0202

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneConstrainedSection.cpp, строка 33 · function

```
IMovieSceneConstrainedSection::FindConstraint::__anon67d0086c0202(const FConstraintAndActiveChannel& ConstraintChannel)
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [InChannel]
34 Возвращает (InChannel && &ConstraintChannel.ActiveChannel == InChannel)
```

<a id="sym-1477835"></a>

## IMovieSceneConstrainedSection::RemoveConstraint

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneConstrainedSection.cpp, строка 41 · function

```
bool IMovieSceneConstrainedSection::RemoveConstraint(UWorld * InWorld,const FName InConstraintName,const bool bDoNotCompensate) const
```

AST · строки 41–49

```
43 Объявляет — UTickableConstraint* Constraint = FindConstraint(InConstraintName);
44 Если (InWorld && Constraint)
46   Возвращает FConstraintsManagerController::Get(InWorld).RemoveConstraint(Constraint, bDoNotCompensate)
48 Возвращает false
```

<a id="sym-1477836"></a>

## IMovieSceneConstrainedSection::RemoveAllConstraints

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneConstrainedSection.cpp, строка 51 · function

```
bool IMovieSceneConstrainedSection::RemoveAllConstraints(UWorld * InWorld,const bool bDoNotCompensate) const
```

AST · строки 51–68

```
53 Объявляет — bool bRemoved = false;
55 Если (InWorld)
57   Объявляет — const TArray<FConstraintAndActiveChannel> ConstraintAndActiveChannels = GetConstraintsChannels();
58   Перебор — for (const FConstraintAndActiveChannel& ActiveChannel : ConstraintAndActiveChannels)
60     Если (FConstraintsManagerController::Get(InWorld).RemoveConstraint(ActiveChannel.GetConstraint(), bDoNotCompensate))
62       Записывает в bRemoved значение true
67 Возвращает bRemoved
```

<a id="sym-1477837"></a>

## UE::MovieScene::EncodeEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 21 · function

```
uint32 UE::MovieScene::EncodeEntityID(int16 InIndex,uint8 InType,uint8 InOffset)
```

AST · строки 21–25

```
23 Вызывает check(InIndex >= 0 && InIndex < int32(0x0000FFFF))
24 Возвращает static_cast<uint32>(InIndex) | (uint32(InType) << 24) | uint32(InOffset) << 16
```

<a id="sym-1477838"></a>

## UE::MovieScene::DecodeEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 26 · function

```
void UE::MovieScene::DecodeEntityID(uint32 InEntityID,int16 & OutIndex,uint8 & OutType,uint8 & OutOffset)
```

AST · строки 26–32

```
29 Записывает в OutIndex значение static_cast<int16>(InEntityID & 0x0000FFFF)
30 Записывает в OutType значение InEntityID >> 24
31 Записывает в OutOffset значение static_cast<uint8>((InEntityID >> 16) & 0x000000FF)
```

<a id="sym-1477839"></a>

## UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 37 · function

```
void UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy()
```

AST · строки 37–253

```
39 Объявляет — FMovieSceneChannelProxyData Channels;
41 Ветка препроцессора — #if WITH_EDITOR
43   Объявляет — UMovieSceneCustomPrimitiveDataTrack* CPDTrack = GetTypedOuter<UMovieSceneCustomPrimitiveDataTrack>();
44   Объявляет — auto GetCPDTooltipText = [CPDTrack](IMovieScenePlayer* Player, FGuid ObjectBindingID, FMovieSceneSequenceID SequenceID, int32 StartIndex, EMaterialParameterType ParameterType, FText ParameterTypeText) { auto GetMaterialParameterLayerName = [](const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo) { FString LayerName; if (Layers.EditorOnly.LayerNames.IsValidIndex(InParameterInfo.Index)) { LayerName = Layers.GetLayerName(InParameterInfo.Index).ToString(); } return LayerName; }; auto GetMaterialParameterAssetName = [](const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo) { FString AssetName; if (InParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && Layers.Layers.IsValidIndex(InParameterInfo.Index)) { AssetName = Layers.Layers[InParameterInfo.Index]->GetName(); } else if (InParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && Layers.Blends.IsValidIndex(InParameterInfo.Index)) { AssetName = Layers.Blends[InParameterInfo.Index]->GetName(); } return AssetName; }; auto GetMaterialParameterDisplayName = [](const FMaterialParameterInfo& InParameterInfo, const FString& InMaterialName, const FString& InLayerName, const FString& InAssetName, uint8 CPDIndex) { FText DisplayName = FText::Format(LOCTEXT("MaterialAndParameterDisplayName", "{0} (Index: {1}, Asset: {2})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName)); if (!InLayerName.IsEmpty() && !InAssetName.IsEmpty()) { DisplayName = FText::Format(LOCTEXT("MaterialParameterDisplayName", "{0} (Index: {1}, Asset: {2}.{3}.{4})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName), FText::FromString(InLayerName), FText::FromString(InAssetName)); } return DisplayName; }; TSortedMap<uint8, TArray<FCustomPrimitiveDataMaterialParametersData>> CPDMetadata; CPDTrack->GetCPDMaterialData(*Player, ObjectBindingID, SequenceID, CPDMetadata); if (const TArray<FCustomPrimitiveDataMaterialParametersData>* DataArray = CPDMetadata.Find(StartIndex)) { FTextBuilder UsedInMaterialTextBuilder; UsedInMaterialTextBuilder.AppendLine(FText::Format(LOCTEXT("CustomPrimitiveData_Tooltip_HasMaterials", "Custom Primitize Data of type {0} starting at data index {1}. Used for material parameter(s):"), ParameterTypeText, FText::AsNumber(StartIndex))); for (const FCustomPrimitiveDataMaterialParametersData& Data : *DataArray) { if (Data.MaterialParameterType == ParameterType && Data.MaterialAsset.IsValid()) { FMaterialLayersFunctions Layers; Data.MaterialAsset->GetMaterialLayers(Layers); FString LayerName = GetMaterialParameterLayerName(Layers, Data.ParameterInfo); FString AssetName = GetMaterialParameterAssetName(Layers, Data.ParameterInfo); FText MaterialDisplayName = GetMaterialParameterDisplayName(Data.ParameterInfo, Data.MaterialAsset->GetName(), LayerName, AssetName, StartIndex); UsedInMaterialTextBuilder.AppendLine(MaterialDisplayName); } } return UsedInMaterialTextBuilder.ToText(); } else { return FText::Format(LOCTEXT("CustomPrimitiveData_Tooltip_NoMaterials", "Custom Primitive Data of type {0} starting at data index {1}. Not used in materials."), ParameterTypeText, FText::AsNumber(StartIndex)); } };
111   Записывает в ChannelsUsedBitmap значение 0
112   Вызывает check(CPDTrack)
113   Перебор — for (FScalarParameterNameAndCurve& Scalar : GetScalarParameterNamesAndCurves())
115     Объявляет — FMovieSceneChannelMetaData MetaData(Scalar.ParameterName, FText::Format(LOCTEXT("CustomPrimitiveData_Scalar_DisplayName", "Scalar (Index {0})"), FText::FromName(Scalar.ParameterName)));
117     Вызывает check(Scalar.ParameterName.ToString().IsNumeric())
118     Объявляет — uint64 StartIndex = FCString::Atoi(*Scalar.ParameterName.ToString());
119     Вызывает check(StartIndex >= 0 && StartIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloats)
122     Записывает в MetaData.bCanCollapseToTrack значение false
123     Записывает в MetaData.SortOrder значение StartIndex
124     Обновляет ChannelsUsedBitmap операцией |= с ((uint64)1 << StartIndex)
126     Вызывает MetaData.GetTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::Scalar, LOCTEXT("CustomPrimitiveData_ParameterType_Scalar", "Scalar"))
128     Вызывает Channels.Add(Scalar.ParameterCurve, MetaData, TMovieSceneExternalValue<float>())
131   Перебор — for (FVector2DParameterNameAndCurves& Vector2D : GetVector2DParameterNamesAndCurves())
133     Объявляет — FString ParameterString = Vector2D.ParameterName.ToString();
134     Вызывает check(ParameterString.IsNumeric())
135     Объявляет — uint64 StartIndex = FCString::Atoi64(*ParameterString);
136     Вызывает check(StartIndex >= 0 && StartIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloats - 1)
137     Обновляет ChannelsUsedBitmap операцией |= с ((uint64)0b11 << StartIndex)
138     Объявляет — FText Group = FText::FromString(ParameterString);
139     Объявляет — FString GroupDisplayName = FText::Format(LOCTEXT("CustomPrimitiveData_Vector2D_DisplayName", "Vector2D (Index {0})"), FText::FromName(Vector2D.ParameterName)).ToString();
141     Объявляет — FMovieSceneChannelMetaData MetaData_X = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".X")), FCommonChannelData::ChannelX, Group);
142     Записывает в MetaData_X.SortOrder значение StartIndex
143     Вызывает MetaData_X.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
144     Вызывает MetaData_X.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::None, LOCTEXT("CustomPrimitiveData_ParameterType_Vector2D", "Vector2D"))
146     Объявляет — FMovieSceneChannelMetaData MetaData_Y = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Y")), FCommonChannelData::ChannelY, Group);
147     Записывает в MetaData_Y.SortOrder значение StartIndex + 1
148     Вызывает MetaData_Y.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
149     Вызывает MetaData_Y.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::None, LOCTEXT("CustomPrimitiveData_ParameterType_Vector2D", "Vector2D"))
151     Вызывает Channels.Add(Vector2D.XCurve, MetaData_X, TMovieSceneExternalValue<float>())
152     Вызывает Channels.Add(Vector2D.YCurve, MetaData_Y, TMovieSceneExternalValue<float>())
155   Перебор — for (FVectorParameterNameAndCurves& Vector : GetVectorParameterNamesAndCurves())
157     Объявляет — FString ParameterString = Vector.ParameterName.ToString();
158     Вызывает check(ParameterString.IsNumeric())
159     Объявляет — uint64 StartIndex = FCString::Atoi64(*ParameterString);
160     Вызывает check(StartIndex >= 0 && StartIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloats - 2)
161     Обновляет ChannelsUsedBitmap операцией |= с ((uint64)0b111 << StartIndex)
162     Объявляет — FText Group = FText::FromString(ParameterString);
163     Объявляет — FString GroupDisplayName = FText::Format(LOCTEXT("CustomPrimitiveData_Vector_DisplayName", "Vector (Index {0})"), FText::FromName(Vector.ParameterName)).ToString();
165     Объявляет — FMovieSceneChannelMetaData MetaData_X = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".X")), FCommonChannelData::ChannelX, Group);
166     Записывает в MetaData_X.SortOrder значение StartIndex
167     Вызывает MetaData_X.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
168     Вызывает MetaData_X.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::Vector, LOCTEXT("CustomPrimitiveData_ParameterType_Vector", "Vector"))
170     Объявляет — FMovieSceneChannelMetaData MetaData_Y = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Y")), FCommonChannelData::ChannelY, Group);
171     Записывает в MetaData_Y.SortOrder значение StartIndex + 1
172     Вызывает MetaData_Y.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
173     Вызывает MetaData_Y.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::Vector, LOCTEXT("CustomPrimitiveData_ParameterType_Vector", "Vector"))
175     Объявляет — FMovieSceneChannelMetaData MetaData_Z = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Z")), FCommonChannelData::ChannelZ, Group);
176     Записывает в MetaData_Z.SortOrder значение StartIndex + 2
177     Вызывает MetaData_Z.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
178     Вызывает MetaData_Z.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::Vector, LOCTEXT("CustomPrimitiveData_ParameterType_Vector", "Vector"))
180     Вызывает Channels.Add(Vector.XCurve, MetaData_X, TMovieSceneExternalValue<float>())
181     Вызывает Channels.Add(Vector.YCurve, MetaData_Y, TMovieSceneExternalValue<float>())
182     Вызывает Channels.Add(Vector.ZCurve, MetaData_Z, TMovieSceneExternalValue<float>())
185   Перебор — for (FColorParameterNameAndCurves& Color : GetColorParameterNamesAndCurves())
187     Объявляет — FString ParameterString = Color.ParameterName.ToString();
188     Вызывает check(ParameterString.IsNumeric())
189     Объявляет — uint64 StartIndex = FCString::Atoi64(*ParameterString);
190     Вызывает check(StartIndex >= 0 && StartIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloats - 3)
191     Обновляет ChannelsUsedBitmap операцией |= с ((uint64)0b1111 << StartIndex)
192     Объявляет — FText Group = FText::FromString(ParameterString);
193     Объявляет — FString GroupDisplayName = FText::Format(LOCTEXT("CustomPrimitiveData_Color_DisplayName", "Color (Index {0})"), FText::FromName(Color.ParameterName)).ToString();
195     Объявляет — FMovieSceneChannelMetaData MetaData_R(*(ParameterString + TEXT("R")), FCommonChannelData::ChannelR, Group);
196     Записывает в MetaData_R.SortOrder значение StartIndex
197     Записывает в MetaData_R.Color значение FCommonChannelData::RedChannelColor
198     Вызывает MetaData_R.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
199     Вызывает MetaData_R.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::Vector, LOCTEXT("CustomPrimitiveData_ParameterType_Color", "Color"))
201     Объявляет — FMovieSceneChannelMetaData MetaData_G(*(ParameterString + TEXT("G")), FCommonChannelData::ChannelG, Group);
202     Записывает в MetaData_G.SortOrder значение StartIndex + 1
203     Записывает в MetaData_G.Color значение FCommonChannelData::GreenChannelColor
204     Вызывает MetaData_G.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
205     Вызывает MetaData_G.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::Vector, LOCTEXT("CustomPrimitiveData_ParameterType_Color", "Color"))
207     Объявляет — FMovieSceneChannelMetaData MetaData_B(*(ParameterString + TEXT("B")), FCommonChannelData::ChannelB, Group);
208     Записывает в MetaData_B.SortOrder значение StartIndex + 2
209     Записывает в MetaData_B.Color значение FCommonChannelData::BlueChannelColor
210     Вызывает MetaData_B.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
211     Вызывает MetaData_B.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::Vector, LOCTEXT("CustomPrimitiveData_ParameterType_Color", "Color"))
213     Объявляет — FMovieSceneChannelMetaData MetaData_A(*(ParameterString + TEXT("A")), FCommonChannelData::ChannelA, Group);
214     Вызывает MetaData_A.PropertyMetaData.Add(FCommonChannelData::GroupDisplayName, GroupDisplayName)
215     Вызывает MetaData_A.GetGroupTooltipTextDelegate.BindLambda(GetCPDTooltipText, StartIndex, EMaterialParameterType::Vector, LOCTEXT("CustomPrimitiveData_ParameterType_Color", "Color"))
216     Записывает в MetaData_A.SortOrder значение StartIndex + 3
218     Вызывает Channels.Add(Color.RedCurve, MetaData_R, TMovieSceneExternalValue<float>())
219     Вызывает Channels.Add(Color.GreenCurve, MetaData_G, TMovieSceneExternalValue<float>())
220     Вызывает Channels.Add(Color.BlueCurve, MetaData_B, TMovieSceneExternalValue<float>())
221     Вызывает Channels.Add(Color.AlphaCurve, MetaData_A, TMovieSceneExternalValue<float>())
223   Ветка препроцессора — #else
225     Перебор — for (FScalarParameterNameAndCurve& Scalar : GetScalarParameterNamesAndCurves())
227       Вызывает Channels.Add(Scalar.ParameterCurve)
229     Перебор — for (FVector2DParameterNameAndCurves& Vector2D : GetVector2DParameterNamesAndCurves())
231       Вызывает Channels.Add(Vector2D.XCurve)
232       Вызывает Channels.Add(Vector2D.YCurve)
235     Перебор — for (FVectorParameterNameAndCurves& Vector : GetVectorParameterNamesAndCurves())
237       Вызывает Channels.Add(Vector.XCurve)
238       Вызывает Channels.Add(Vector.YCurve)
239       Вызывает Channels.Add(Vector.ZCurve)
242     Перебор — for (FColorParameterNameAndCurves& Color : GetColorParameterNamesAndCurves())
244       Вызывает Channels.Add(Color.RedCurve)
245       Вызывает Channels.Add(Color.GreenCurve)
246       Вызывает Channels.Add(Color.BlueCurve)
247       Вызывает Channels.Add(Color.AlphaCurve)
252 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-1477840"></a>

## UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy::__anone92f60400102

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 45 · function

```
UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy::__anone92f60400102(IMovieScenePlayer* Player, FGuid ObjectBindingID, FMovieSceneSequenceID SequenceID, int32 StartIndex, EMaterialParameterType ParameterType, FText ParameterTypeText)
```

Лямбда AST · строки 45–109

```
44 Захват лямбды — [CPDTrack]
46 Объявляет — auto GetMaterialParameterLayerName = [](const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo) { FString LayerName; if (Layers.EditorOnly.LayerNames.IsValidIndex(InParameterInfo.Index)) { LayerName = Layers.GetLayerName(InParameterInfo.Index).ToString(); } return LayerName; };
55 Объявляет — auto GetMaterialParameterAssetName = [](const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo) { FString AssetName; if (InParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && Layers.Layers.IsValidIndex(InParameterInfo.Index)) { AssetName = Layers.Layers[InParameterInfo.Index]->GetName(); } else if (InParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && Layers.Blends.IsValidIndex(InParameterInfo.Index)) { AssetName = Layers.Blends[InParameterInfo.Index]->GetName(); } return AssetName; };
69 Объявляет — auto GetMaterialParameterDisplayName = [](const FMaterialParameterInfo& InParameterInfo, const FString& InMaterialName, const FString& InLayerName, const FString& InAssetName, uint8 CPDIndex) { FText DisplayName = FText::Format(LOCTEXT("MaterialAndParameterDisplayName", "{0} (Index: {1}, Asset: {2})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName)); if (!InLayerName.IsEmpty() && !InAssetName.IsEmpty()) { DisplayName = FText::Format(LOCTEXT("MaterialParameterDisplayName", "{0} (Index: {1}, Asset: {2}.{3}.{4})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName), FText::FromString(InLayerName), FText::FromString(InAssetName)); } return DisplayName; };
84 Объявляет — TSortedMap<uint8, TArray<FCustomPrimitiveDataMaterialParametersData>> CPDMetadata;
85 Вызывает CPDTrack->GetCPDMaterialData(*Player, ObjectBindingID, SequenceID, CPDMetadata)
86 Если (const TArray<FCustomPrimitiveDataMaterialParametersData>* DataArray = CPDMetadata.Find(StartIndex))
88   Объявляет — FTextBuilder UsedInMaterialTextBuilder;
89   Вызывает UsedInMaterialTextBuilder.AppendLine(FText::Format(LOCTEXT("CustomPrimitiveData_Tooltip_HasMaterials", "Custom Primitize Data of type {0} starting at data index {1}. Used for material parameter(s):"), ParameterTypeText, FText::AsNumber(StartIndex)))
90   Перебор — for (const FCustomPrimitiveDataMaterialParametersData& Data : *DataArray)
92     Если (Data.MaterialParameterType == ParameterType && Data.MaterialAsset.IsValid())
94       Объявляет — FMaterialLayersFunctions Layers;
95       Вызывает Data.MaterialAsset->GetMaterialLayers(Layers)
96       Объявляет — FString LayerName = GetMaterialParameterLayerName(Layers, Data.ParameterInfo);
97       Объявляет — FString AssetName = GetMaterialParameterAssetName(Layers, Data.ParameterInfo);
98       Объявляет — FText MaterialDisplayName = GetMaterialParameterDisplayName(Data.ParameterInfo, Data.MaterialAsset->GetName(), LayerName, AssetName, StartIndex);
100       Вызывает UsedInMaterialTextBuilder.AppendLine(MaterialDisplayName)
103   Возвращает UsedInMaterialTextBuilder.ToText()
105 Иначе
107   Возвращает FText::Format(LOCTEXT("CustomPrimitiveData_Tooltip_NoMaterials", "Custom Primitive Data of type {0} starting at data index {1}. Not used in materials."), ParameterTypeText, FText::AsNumber(StartIndex))
```

<a id="sym-1477841"></a>

## UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy::__anone92f60400102::__anone92f60400202

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 47 · function

```
UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy::__anone92f60400102::__anone92f60400202(const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo)
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — []
48 Объявляет — FString LayerName;
49 Если (Layers.EditorOnly.LayerNames.IsValidIndex(InParameterInfo.Index))
51   Записывает в LayerName значение Layers.GetLayerName(InParameterInfo.Index).ToString()
53 Возвращает LayerName
```

<a id="sym-1477842"></a>

## UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy::__anone92f60400102::__anone92f60400302

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 56 · function

```
UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy::__anone92f60400102::__anone92f60400302(const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo)
```

Лямбда AST · строки 56–67

```
55 Захват лямбды — []
57 Объявляет — FString AssetName;
58 Если (InParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && Layers.Layers.IsValidIndex(InParameterInfo.Index))
60   Записывает в AssetName значение Layers.Layers[InParameterInfo.Index]->GetName()
62 Иначе
62   Если (InParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && Layers.Blends.IsValidIndex(InParameterInfo.Index))
64     Записывает в AssetName значение Layers.Blends[InParameterInfo.Index]->GetName()
66 Возвращает AssetName
```

<a id="sym-1477843"></a>

## UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy::__anone92f60400102::__anone92f60400402

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 70 · function

```
UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy::__anone92f60400102::__anone92f60400402(const FMaterialParameterInfo& InParameterInfo, const FString& InMaterialName, const FString& InLayerName, const FString& InAssetName, uint8 CPDIndex)
```

Лямбда AST · строки 70–82

```
69 Захват лямбды — []
71 Объявляет — FText DisplayName = FText::Format(LOCTEXT("MaterialAndParameterDisplayName", "{0} (Index: {1}, Asset: {2})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName));
72 Если (!InLayerName.IsEmpty() && !InAssetName.IsEmpty())
74   Записывает в DisplayName значение FText::Format(LOCTEXT("MaterialParameterDisplayName", "{0} (Index: {1}, Asset: {2}.{3}.{4})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName), FText::FromString(InLayerName), FText::FromString(InAssetName))
81 Возвращает DisplayName
```

<a id="sym-1477844"></a>

## UMovieSceneCustomPrimitiveDataSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 255 · function

```
void UMovieSceneCustomPrimitiveDataSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 255–356

```
257 Объявляет — using namespace UE::MovieScene;
259 Объявляет — IMovieSceneParameterSectionExtender* Extender = GetImplementingOuter<IMovieSceneParameterSectionExtender>();
260 Если (!ensureMsgf(Extender, TEXT("It is not valid for a UMovieSceneParameterSection to be used for importing entities outside of an outer chain that implements IMovieSceneParameterSectionExtender")))
262   Завершает вызов без значения
265 Объявляет — uint8 ParameterType = 0;
266 Объявляет — int16 EntityIndex = 0;
267 Объявляет — uint8 Offset = 0;
268 Вызывает DecodeEntityID(Params.EntityID, EntityIndex, ParameterType, Offset)
270 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
271 Объявляет — FMovieSceneTracksComponentTypes* TracksComponentTypes = FMovieSceneTracksComponentTypes::Get();
273 Объявляет — FGuid ObjectBindingID = Params.GetObjectBindingID();
275 Объявляет — TEntityBuilder<TAddConditional<FGuid>> BaseBuilder = FEntityBuilder() .AddConditional(BuiltInComponentTypes->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid());
278 Объявляет — auto GetParameterName = [](FName BaseOffsetName, uint8 Offset) { if (Offset == 0) { return BaseOffsetName; } FString BaseOffsetString = BaseOffsetName.ToString(); check(BaseOffsetString.IsNumeric()); int BaseOffset = FCString::Atoi(*BaseOffsetString); return FName(FString::FromInt(BaseOffset + Offset)); };
290 Выбор ветви — switch (ParameterType)
292   Ветка 0
294     Объявляет — const FScalarParameterNameAndCurve& Scalar = ScalarParameterNamesAndCurves[EntityIndex];
296     Если (Scalar.ParameterCurve.HasAnyData())
298       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->ScalarParameterName, Scalar.ParameterName) .Add(BuiltInComponentTypes->FloatChannel[0], &Scalar.ParameterCurve) )
304     Выходит из ближайшего цикла или switch — break;
306   Ветка 1
308     Объявляет — const FVector2DParameterNameAndCurves& Vector2D = Vector2DParameterNamesAndCurves[EntityIndex];
309     Вызывает check(Offset >= 0 && Offset <= 1)
310     Объявляет — const FMovieSceneFloatChannel& Vector2DCurve = Offset == 0 ? Vector2D.XCurve : Vector2D.YCurve;
311     Если (Vector2DCurve.HasAnyData())
313       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->ScalarParameterName, GetParameterName(Vector2D.ParameterName, Offset)) .AddConditional(BuiltInComponentTypes->FloatChannel[0], &Vector2DCurve, Vector2DCurve.HasAnyData()) )
319     Выходит из ближайшего цикла или switch — break;
321   Ветка 2
323     Объявляет — const FVectorParameterNameAndCurves& Vector = VectorParameterNamesAndCurves[EntityIndex];
325     Вызывает check(Offset >= 0 && Offset <= 2)
326     Объявляет — const FMovieSceneFloatChannel& VectorCurve = Offset == 0 ? Vector.XCurve : Offset == 1 ? Vector.YCurve : Vector.ZCurve;
327     Если (VectorCurve.HasAnyData())
329       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->ScalarParameterName, GetParameterName(Vector.ParameterName, Offset)) .AddConditional(BuiltInComponentTypes->FloatChannel[0], &VectorCurve, VectorCurve.HasAnyData()) )
335     Выходит из ближайшего цикла или switch — break;
337   Ветка 3
339     Объявляет — const FColorParameterNameAndCurves& Color = ColorParameterNamesAndCurves[EntityIndex];
340     Вызывает check(Offset >= 0 && Offset <= 3)
341     Объявляет — const FMovieSceneFloatChannel& ColorCurve = Offset == 0 ? Color.RedCurve : Offset == 1 ? Color.GreenCurve : Offset == 2 ? Color.BlueCurve : Color.AlphaCurve;
342     Если (ColorCurve.HasAnyData())
344       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->ScalarParameterName, GetParameterName(Color.ParameterName, Offset)) .AddTag(TracksComponentTypes->Tags.CustomPrimitiveData) .AddConditional(BuiltInComponentTypes->FloatChannel[0], &ColorCurve, ColorCurve.HasAnyData()) )
351     Выходит из ближайшего цикла или switch — break;
355 Вызывает Extender->ExtendEntity(this, EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1477845"></a>

## UMovieSceneCustomPrimitiveDataSection::ImportEntityImpl::__anone92f60400502

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 279 · function

```
UMovieSceneCustomPrimitiveDataSection::ImportEntityImpl::__anone92f60400502(FName BaseOffsetName, uint8 Offset)
```

Лямбда AST · строки 279–288

```
278 Захват лямбды — []
280 Если (Offset == 0)
282   Возвращает BaseOffsetName
284 Объявляет — FString BaseOffsetString = BaseOffsetName.ToString();
285 Вызывает check(BaseOffsetString.IsNumeric())
286 Объявляет — int BaseOffset = FCString::Atoi(*BaseOffsetString);
287 Возвращает FName(FString::FromInt(BaseOffset + Offset))
```

<a id="sym-1477846"></a>

## UMovieSceneCustomPrimitiveDataSection::ExternalPopulateEvaluationField

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneCustomPrimitiveDataSection.cpp, строка 358 · function

```
void UMovieSceneCustomPrimitiveDataSection::ExternalPopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 358–403

```
360 Объявляет — using namespace UE::MovieScene;
362 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
366 Объявляет — const int32 NumScalarID = ScalarParameterNamesAndCurves.Num();
367 Объявляет — const int32 NumVector2DID = Vector2DParameterNamesAndCurves.Num();
368 Объявляет — const int32 NumVectorID = VectorParameterNamesAndCurves.Num();
369 Объявляет — const int32 NumColorID = ColorParameterNamesAndCurves.Num();
371 Цикл — for (int32 Index = 0; Index < NumScalarID; ++Index)
373   Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 0, 0));
374   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
376 Цикл — for (int32 Index = 0; Index < NumVector2DID; ++Index)
378   Объявляет — const int32 EntityIndex0 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 1, 0));
379   Объявляет — const int32 EntityIndex1 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 1, 1));
380   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex0, MetaDataIndex)
381   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex1, MetaDataIndex)
383 Цикл — for (int32 Index = 0; Index < NumVectorID; ++Index)
385   Объявляет — const int32 EntityIndex0 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 2, 0));
386   Объявляет — const int32 EntityIndex1 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 2, 1));
387   Объявляет — const int32 EntityIndex2 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 2, 2));
388   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex0, MetaDataIndex)
389   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex1, MetaDataIndex)
390   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex2, MetaDataIndex)
392 Цикл — for (int32 Index = 0; Index < NumColorID; ++Index)
394   Объявляет — const int32 EntityIndex0 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 3, 0));
395   Объявляет — const int32 EntityIndex1 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 3, 1));
396   Объявляет — const int32 EntityIndex2 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 3, 2));
397   Объявляет — const int32 EntityIndex3 = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 3, 3));
398   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex0, MetaDataIndex)
399   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex1, MetaDataIndex)
400   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex2, MetaDataIndex)
401   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex3, MetaDataIndex)
```

<a id="sym-1477847"></a>

## UMovieSceneDataLayerSection::UMovieSceneDataLayerSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 9 · function

```
UMovieSceneDataLayerSection::UMovieSceneDataLayerSection(const FObjectInitializer & ObjInit)
```

AST · строки 9–17

```
10 Инициализирует — : Super(ObjInit)
12 Записывает в DesiredState значение EDataLayerRuntimeState::Activated
13 Записывает в PrerollState значение EDataLayerRuntimeState::Activated
14 Записывает в bFlushOnActivated значение true
15 Записывает в bFlushOnUnload значение false
16 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::RestoreState)
```

<a id="sym-1477848"></a>

## UMovieSceneDataLayerSection::GetDesiredState

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 19 · function

```
EDataLayerRuntimeState UMovieSceneDataLayerSection::GetDesiredState() const
```

AST · строки 19–22

```
21 Возвращает DesiredState
```

<a id="sym-1477849"></a>

## UMovieSceneDataLayerSection::SetDesiredState

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 24 · function

```
void UMovieSceneDataLayerSection::SetDesiredState(EDataLayerRuntimeState InDesiredState)
```

Выполняет присваивание DesiredState из InDesiredState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в DesiredState значение InDesiredState
```

<a id="sym-1477850"></a>

## UMovieSceneDataLayerSection::GetPrerollState

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 29 · function

```
EDataLayerRuntimeState UMovieSceneDataLayerSection::GetPrerollState() const
```

AST · строки 29–32

```
31 Возвращает PrerollState
```

<a id="sym-1477851"></a>

## UMovieSceneDataLayerSection::SetPrerollState

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 34 · function

```
void UMovieSceneDataLayerSection::SetPrerollState(EDataLayerRuntimeState InPrerollState)
```

Выполняет присваивание PrerollState из InPrerollState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в PrerollState значение InPrerollState
```

<a id="sym-1477852"></a>

## UMovieSceneDataLayerSection::GetFlushOnActivated

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 39 · function

```
bool UMovieSceneDataLayerSection::GetFlushOnActivated() const
```

AST · строки 39–42

```
41 Возвращает bFlushOnActivated
```

<a id="sym-1477853"></a>

## UMovieSceneDataLayerSection::SetFlushOnActivated

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 44 · function

```
void UMovieSceneDataLayerSection::SetFlushOnActivated(bool bInFlushOnActivated)
```

Выполняет присваивание bFlushOnActivated из bInFlushOnActivated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в bFlushOnActivated значение bInFlushOnActivated
```

<a id="sym-1477854"></a>

## UMovieSceneDataLayerSection::GetFlushOnUnload

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 49 · function

```
bool UMovieSceneDataLayerSection::GetFlushOnUnload() const
```

AST · строки 49–52

```
51 Возвращает bFlushOnUnload
```

<a id="sym-1477855"></a>

## UMovieSceneDataLayerSection::SetFlushOnUnload

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 54 · function

```
void UMovieSceneDataLayerSection::SetFlushOnUnload(bool bInFlushOnUnload)
```

Выполняет присваивание bFlushOnUnload из bInFlushOnUnload. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в bFlushOnUnload значение bInFlushOnUnload
```

<a id="sym-1477856"></a>

## UMovieSceneDataLayerSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDataLayerSection.cpp, строка 59 · function

```
void UMovieSceneDataLayerSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST с фрагментами · строки 59–69

```
61 Объявляет — using namespace UE::MovieScene;
63 Вложенное определение — FMovieSceneDataLayerComponentData ComponentData{decltype(FMovieSceneDataLayerComponentData::Section)(this) }
63 Операция — ;
65 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(FMovieSceneTracksComponentTypes::Get()->DataLayer, ComponentData) )
```

<a id="sym-1477857"></a>

## UMovieSceneDoubleSection::UMovieSceneDoubleSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDoubleSection.cpp, строка 19 · function

```
UMovieSceneDoubleSection::UMovieSceneDoubleSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super( ObjectInitializer )
22 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
23 Записывает в BlendType значение EMovieSceneBlendType::Absolute
24 Записывает в bSupportsInfiniteRange значение true
```

<a id="sym-1477858"></a>

## UMovieSceneDoubleSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDoubleSection.cpp, строка 27 · function

```
EMovieSceneChannelProxyType UMovieSceneDoubleSection::CacheChannelProxy()
```

AST · строки 27–40

```
29 Ветка препроцессора — #if WITH_EDITOR
31   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(DoubleCurve, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<double>::Make())
33   Ветка препроцессора — #else
35     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(DoubleCurve)
39 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-1477859"></a>

## UMovieSceneDoubleSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDoubleSection.cpp, строка 42 · function

```
bool UMovieSceneDoubleSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 42–46

```
44 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
45 Возвращает true
```

<a id="sym-1477860"></a>

## UMovieSceneDoubleSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneDoubleSection.cpp, строка 48 · function

```
void UMovieSceneDoubleSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 48–63

```
50 Объявляет — using namespace UE::MovieScene;
52 Если (!DoubleCurve.HasAnyData())
54   Завершает вызов без значения
57 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
58 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
60 Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Double) .Add(Components->DoubleChannel[0], &DoubleCurve) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1477861"></a>

## UMovieSceneEnumSection::UMovieSceneEnumSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEnumSection.cpp, строка 13 · function

```
UMovieSceneEnumSection::UMovieSceneEnumSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–32

```
14 Инициализирует — : Super( ObjectInitializer )
16 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
22 Записывает в bSupportsInfiniteRange значение true
23 Ветка препроцессора — #if WITH_EDITOR
25   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(EnumCurve, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<uint8>::Make())
27   Ветка препроцессора — #else
29     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(EnumCurve)
```

<a id="sym-1477862"></a>

## UMovieSceneEnumSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEnumSection.cpp, строка 34 · function

```
bool UMovieSceneEnumSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 34–38

```
36 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
37 Возвращает true
```

<a id="sym-1477863"></a>

## UMovieSceneEnumSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEnumSection.cpp, строка 40 · function

```
void UMovieSceneEnumSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 40–55

```
42 Объявляет — using namespace UE::MovieScene;
44 Если (!EnumCurve.HasAnyData())
46   Завершает вызов без значения
49 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
50 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
52 Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Enum) .Add(Components->ByteChannel, &EnumCurve) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1477864"></a>

## UMovieSceneEventRepeaterSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventRepeaterSection.cpp, строка 19 · function

```
void UMovieSceneEventRepeaterSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 19–87

```
21 Объявляет — using namespace UE::MovieScene;
23 Если (Event.Ptrs.Function == nullptr)
25   Завершает вызов без значения
28 Объявляет — UMovieSceneEventTrack* EventTrack = GetTypedOuter<UMovieSceneEventTrack>();
29 Объявляет — const FSequenceInstance& ThisInstance = EntityLinker->GetInstanceRegistry()->GetInstance(Params.Sequence.InstanceHandle);
30 Объявляет — FMovieSceneContext Context = ThisInstance.GetContext();
32 Если (Context.IsSilent())
34   Завершает вызов без значения
36 Иначе
36   Если (Context.GetDirection() == EPlayDirection::Forwards && !EventTrack->bFireEventsWhenForwards)
38     Завершает вызов без значения
40   Иначе
40     Если (Context.GetDirection() == EPlayDirection::Backwards && !EventTrack->bFireEventsWhenBackwards)
42       Завершает вызов без значения
44     Иначе
44       Если (!GetRange().Contains(Context.GetTime().FrameNumber))
46         Завершает вызов без значения
49 Объявляет — UMovieSceneEventSystem* EventSystem = nullptr;
50 Объявляет — bool bMimicChanged = false;
52 Если (EventTrack->EventPosition == EFireEventsAtPosition::AtStartOfEvaluation)
54   Записывает в bMimicChanged значение true
55   Записывает в EventSystem значение EntityLinker->LinkSystem<UMovieScenePreSpawnEventSystem>()
57 Иначе
57   Если (EventTrack->EventPosition == EFireEventsAtPosition::AfterSpawn)
59     Записывает в bMimicChanged значение true
60     Записывает в EventSystem значение EntityLinker->LinkSystem<UMovieScenePostSpawnEventSystem>()
62   Иначе
64     Записывает в EventSystem значение EntityLinker->LinkSystem<UMovieScenePostEvalEventSystem>()
67 Объявляет — TOptional<FFrameTime> RootTime = Context.GetSequenceToRootSequenceTransform().TryTransformTime(Context.GetTime());
68 Если (!RootTime)
70   Завершает вызов без значения
73 Объявляет — FMovieSceneEventTriggerData TriggerData = { Event.Ptrs, Params.GetObjectBindingID(), ThisInstance.GetSequenceID(), RootTime.GetValue() };
80 Вызывает EventSystem->AddEvent(ThisInstance.GetRootInstanceHandle(), TriggerData)
82 Если (bMimicChanged)
85   Вызывает EntityLinker->EntityManager.MimicStructureChanged()
```

<a id="sym-1477865"></a>

## UMovieSceneEventRepeaterSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventRepeaterSection.cpp, строка 89 · function

```
bool UMovieSceneEventRepeaterSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 89–93

```
91 Вызывает OutFieldBuilder->AddOneShotEntity(EffectiveRange, this, 0, OutFieldBuilder->AddMetaData(InMetaData))
92 Возвращает true
```

<a id="sym-1477866"></a>

## FEventParameterArchive::operator <<

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 45 · function

```
FArchive & FEventParameterArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 45–49

```
47 Вызывает Value.SerializePath(*this)
48 Возвращает *this
```

<a id="sym-1477867"></a>

## FEventParameterArchive::operator <<

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 52 · function

```
FArchive & FEventParameterArchive::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 52–63

```
54 Объявляет — FSoftObjectPath Ref = Value.ToSoftObjectPath();
55 Операция — *this << Ref
57 Если (IsLoading())
59   Записывает в Value значение FSoftObjectPtr(Ref)
62 Возвращает *this
```

<a id="sym-1477868"></a>

## FEventParameterArchive::operator <<

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 66 · function

```
FArchive & FEventParameterArchive::operator <<(UObject * & Res)
```

Границы Ctags · строки 66–66

```
66 Вызывает SetError()
66 Возвращает *this
```

<a id="sym-1477869"></a>

## FEventParameterArchive::operator <<

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 67 · function

```
FArchive & FEventParameterArchive::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 67–67

```
67 Вызывает SetError()
67 Возвращает *this
```

<a id="sym-1477870"></a>

## FEventParameterArchive::operator <<

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 68 · function

```
FArchive & FEventParameterArchive::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 68–68

```
68 Вызывает SetError()
68 Возвращает *this
```

<a id="sym-1477871"></a>

## FEventParameterWriter::FEventParameterWriter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 76 · function

```
FEventParameterWriter::FEventParameterWriter(TArray<uint8> & InBytes)
```

AST · строки 76–83

```
77 Инициализирует — : Bytes(InBytes)
79 Записывает в ArNoDelta значение true
80 Вызывает this->SetIsSaving(true)
81 Вызывает this->SetIsPersistent(true)
82 Вызывает UsingCustomVersion(EventParameterVersionGUID)
```

<a id="sym-1477872"></a>

## FEventParameterWriter::Write

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 90 · function

```
void FEventParameterWriter::Write(UScriptStruct * StructPtr,uint8 * Source)
```

AST · строки 90–116

```
92 Объявляет — FArchive& Ar = *this;
95 Объявляет — uint32 Magic = VersionMagicNumber;
96 Операция — Ar << Magic
99 Объявляет — int64 CVOffsetPos = Tell();
101 Объявляет — int32 CVOffset = 0;
102 Операция — Ar << CVOffset
105 Вызывает StructPtr->SerializeTaggedProperties(Ar, Source, StructPtr, nullptr)
107 Записывает в CVOffset значение Tell()
110 Объявляет — FCustomVersionContainer CustomVersions = GetCustomVersions();
111 Вызывает CustomVersions.Serialize(*this)
114 Вызывает Seek(CVOffsetPos)
115 Операция — Ar << CVOffset
```

<a id="sym-1477873"></a>

## FEventParameterWriter::GetArchiveName

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 118 · function

```
FString FEventParameterWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FEventParameterWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает TEXT("FEventParameterWriter")
```

<a id="sym-1477874"></a>

## FEventParameterWriter::Serialize

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 123 · function

```
void FEventParameterWriter::Serialize(void * Data,int64 Num)
```

AST · строки 123–139

```
125 Объявляет — const int64 NumBytesToAdd = Offset + Num - Bytes.Num();
126 Если (NumBytesToAdd > 0)
128   Объявляет — const int64 NewArrayCount = Bytes.Num() + NumBytesToAdd;
129   Вызывает check(NewArrayCount < MAX_int32)
131   Вызывает Bytes.AddUninitialized( (int32)NumBytesToAdd )
134 Если (Num)
136   Вызывает FMemory::Memcpy(&Bytes[Offset], Data, Num)
137   Обновляет Offset операцией += с Num
```

<a id="sym-1477875"></a>

## FEventParameterReader::FEventParameterReader

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 148 · function

```
FEventParameterReader::FEventParameterReader(const TArray<uint8> & InBytes)
```

AST · строки 148–153

```
149 Инициализирует — : Bytes(InBytes)
151 Вызывает this->SetIsLoading(true)
152 Вызывает UsingCustomVersion(EventParameterVersionGUID)
```

<a id="sym-1477876"></a>

## FEventParameterReader::Read

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 160 · function

```
void FEventParameterReader::Read(UScriptStruct * StructPtr,uint8 * Dest)
```

AST · строки 160–199

```
162 Объявляет — bool bHasCustomVersion = false;
164 Если (Bytes.Num() >= 8)
166   Объявляет — uint32 Magic = 0;
167   Операция — *this << Magic
169   Если (Magic == VersionMagicNumber)
171     Объявляет — int32 CVOffset = 0;
172     Операция — *this << CVOffset
174     Объявляет — int64 DataStartPos = Tell();
175     Вызывает Seek(CVOffset)
178     Объявляет — FCustomVersionContainer CustomVersions;
179     Вызывает CustomVersions.Serialize(*this)
180     Вызывает SetCustomVersions(CustomVersions)
183     Вызывает Seek(DataStartPos)
185     Записывает в bHasCustomVersion значение true
189 Если (!bHasCustomVersion)
192   Вызывает SetCustomVersion(EventParameterVersionGUID, EEventParameterVersion::First, "EventParameter")
194   Вызывает Seek(0)
198 Вызывает StructPtr->SerializeTaggedProperties(*this, Dest, StructPtr, nullptr)
```

<a id="sym-1477877"></a>

## FEventParameterReader::GetArchiveName

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 201 · function

```
FString FEventParameterReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FEventParameterReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает TEXT("FEventParameterReader")
```

<a id="sym-1477878"></a>

## FEventParameterReader::Serialize

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 206 · function

```
void FEventParameterReader::Serialize(void * Data,int64 Num)
```

AST · строки 206–221

```
208 Если (Num && !IsError())
211   Если (Offset + Num <= Bytes.Num())
213     Вызывает FMemory::Memcpy(Data, &Bytes[Offset], Num)
214     Обновляет Offset операцией += с Num
216   Иначе
218     Вызывает SetError()
```

<a id="sym-1477879"></a>

## operator ==

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 227 · function

```
bool operator ==(const FMovieSceneEventParameters & A,const FMovieSceneEventParameters & B)
```

AST · строки 227–251

```
229 Объявляет — UScriptStruct* StructA = A.GetStructType();
230 Объявляет — UScriptStruct* StructB = B.GetStructType();
232 Если (StructA != StructB)
234   Возвращает false
237 Если (!StructA)
239   Возвращает true
242 Объявляет — FStructOnScope StructContainerA(StructA);
243 Вызывает A.GetInstance(StructContainerA)
244 Объявляет — uint8* InstA = StructContainerA.GetStructMemory();
246 Объявляет — FStructOnScope StructContainerB(StructB);
247 Вызывает B.GetInstance(StructContainerB)
248 Объявляет — uint8* InstB = StructContainerB.GetStructMemory();
250 Возвращает InstA ? StructA->CompareScriptStruct(InstA, InstB, 0) : InstB == nullptr
```

<a id="sym-1477880"></a>

## operator !=

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 253 · function

```
bool operator !=(const FMovieSceneEventParameters & A,const FMovieSceneEventParameters & B)
```

AST · строки 253–256

```
255 Возвращает !(A == B)
```

<a id="sym-1477881"></a>

## FMovieSceneEventParameters::OverwriteWith

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 258 · function

```
void FMovieSceneEventParameters::OverwriteWith(uint8 * InstancePtr)
```

AST · строки 258–270

```
260 Вызывает check(InstancePtr)
262 Если (UScriptStruct* StructPtr = GetStructType())
264   Вызывает FEventParameterWriter(StructBytes).Write(StructPtr, InstancePtr)
266 Иначе
268   Вызывает StructBytes.Reset()
```

<a id="sym-1477882"></a>

## FMovieSceneEventParameters::GetInstance

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 272 · function

```
void FMovieSceneEventParameters::GetInstance(FStructOnScope & OutStruct) const
```

AST · строки 272–293

```
274 Объявляет — UScriptStruct* StructPtr = GetStructType();
275 Вызывает OutStruct.Initialize(StructPtr)
277 Ветка препроцессора — #if WITH_EDITOR
278   Если (UUserDefinedStruct* UDS = Cast<UUserDefinedStruct>(StructPtr))
280     Вызывает UDS->InitializeDefaultValue(OutStruct.GetStructMemory())
284 Объявляет — uint8* Memory = OutStruct.GetStructMemory();
285 Если (StructPtr && StructPtr->GetStructureSize() > 0 && StructBytes.Num())
288   Объявляет — FEventParameterReader ParamReader(StructBytes);
289   Вызывает ParamReader.SetUEVer(PackageFileVersion)
290   Вызывает ParamReader.SetLicenseeUEVer(LicenseePackageFileVersion)
291   Вызывает ParamReader.Read(StructPtr, Memory)
```

<a id="sym-1477883"></a>

## FMovieSceneEventParameters::Serialize

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 295 · function

```
bool FMovieSceneEventParameters::Serialize(FArchive & Ar)
```

AST · строки 295–319

```
297 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
299 Если (Ar.IsLoading() && Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::EventSectionParameterStringAssetRef)
301   Объявляет — UScriptStruct* StructPtr = nullptr;
302   Операция — Ar << StructPtr
303   Записывает в StructType значение StructPtr
305 Иначе
307   Операция — Ar << StructType
310 Операция — Ar << StructBytes
312 Если (Ar.IsLoading())
314   Записывает в PackageFileVersion значение Ar.UEVer()
315   Записывает в LicenseePackageFileVersion значение Ar.LicenseeUEVer()
318 Возвращает true
```

<a id="sym-1477884"></a>

## FMovieSceneEventSectionData::PostSerialize

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 322 · function

```
void FMovieSceneEventSectionData::PostSerialize(const FArchive & Ar)
```

AST · строки 322–339

```
325 Если (KeyTimes_DEPRECATED.Num())
327   Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
329   Объявляет — TArray<FEventPayload> OldValues = KeyValues;
330   Вызывает Times.Reset(KeyTimes_DEPRECATED.Num())
331   Вызывает KeyValues.Reset(KeyTimes_DEPRECATED.Num())
332   Цикл — for (int32 Index = 0; Index < KeyTimes_DEPRECATED.Num(); ++Index)
334     Объявляет — FFrameNumber KeyTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, KeyTimes_DEPRECATED[Index]);
335     Вызывает ConvertInsertAndSort<FEventPayload>(Index, KeyTime, OldValues[Index], Times, KeyValues)
337   Вызывает KeyTimes_DEPRECATED.Empty()
```

<a id="sym-1477885"></a>

## FMovieSceneEventSectionData::GetKeys

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 342 · function

```
void FMovieSceneEventSectionData::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 342–345

```
344 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1477886"></a>

## FMovieSceneEventSectionData::GetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 347 · function

```
void FMovieSceneEventSectionData::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 347–350

```
349 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1477887"></a>

## FMovieSceneEventSectionData::SetKeyTimes

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 352 · function

```
void FMovieSceneEventSectionData::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 352–355

```
354 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1477888"></a>

## FMovieSceneEventSectionData::DuplicateKeys

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 357 · function

```
void FMovieSceneEventSectionData::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 357–360

```
359 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1477889"></a>

## FMovieSceneEventSectionData::DeleteKeys

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 362 · function

```
void FMovieSceneEventSectionData::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 362–365

```
364 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1477890"></a>

## FMovieSceneEventSectionData::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 367 · function

```
void FMovieSceneEventSectionData::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 367–370

```
369 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1477891"></a>

## FMovieSceneEventSectionData::RemapTimes

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 372 · function

```
void FMovieSceneEventSectionData::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 372–375

```
374 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1477892"></a>

## FMovieSceneEventSectionData::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 377 · function

```
TRange<FFrameNumber> FMovieSceneEventSectionData::ComputeEffectiveRange() const
```

AST · строки 377–380

```
379 Возвращает GetData().GetTotalRange()
```

<a id="sym-1477893"></a>

## FMovieSceneEventSectionData::GetNumKeys

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 382 · function

```
int32 FMovieSceneEventSectionData::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Times.Num()
```

<a id="sym-1477894"></a>

## FMovieSceneEventSectionData::Reset

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 387 · function

```
void FMovieSceneEventSectionData::Reset()
```

AST · строки 387–392

```
389 Вызывает Times.Reset()
390 Вызывает KeyValues.Reset()
391 Вызывает KeyHandles.Reset()
```

<a id="sym-1477895"></a>

## FMovieSceneEventSectionData::Offset

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 394 · function

```
void FMovieSceneEventSectionData::Offset(FFrameNumber DeltaPosition)
```

AST · строки 394–397

```
396 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1477896"></a>

## FMovieSceneEventSectionData::GetHandle

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 400 · function

```
FKeyHandle FMovieSceneEventSectionData::GetHandle(int32 Index)
```

AST · строки 400–403

```
402 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1477897"></a>

## FMovieSceneEventSectionData::GetIndex

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 405 · function

```
int32 FMovieSceneEventSectionData::GetIndex(FKeyHandle Handle)
```

AST · строки 405–408

```
407 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1477898"></a>

## UMovieSceneEventSection::UMovieSceneEventSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 413 · function

```
UMovieSceneEventSection::UMovieSceneEventSection()
```

AST · строки 413–430

```
415 Ветка препроцессора — #if WITH_EDITORONLY_DATA
416   Записывает в bIsInfinite_DEPRECATED значение true
418 Записывает в bSupportsInfiniteRange значение true
419 Вызывает SetRange(TRange<FFrameNumber>::All())
421 Ветка препроцессора — #if WITH_EDITOR
423   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(EventData, FMovieSceneChannelMetaData())
425   Ветка препроцессора — #else
427     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(EventData)
```

<a id="sym-1477899"></a>

## UMovieSceneEventSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSection.cpp, строка 432 · function

```
void UMovieSceneEventSection::PostLoad()
```

AST · строки 432–450

```
434 Если (Events_DEPRECATED.GetKeys().Num())
436   Объявляет — TMovieSceneChannelData<FEventPayload> ChannelData = EventData.GetData();
438   Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
440   Перебор — for (FNameCurveKey EventKey : Events_DEPRECATED.GetKeys())
442     Объявляет — FFrameNumber KeyTime = UpgradeLegacyMovieSceneTime(this, LegacyFrameRate, EventKey.Time);
443     Вызывает ChannelData.AddKey(KeyTime, FEventPayload(EventKey.Value))
446   Вызывает MarkAsChanged()
449 Вызывает Super::PostLoad()
```

<a id="sym-1477900"></a>

## UMovieSceneEventSectionBase::OnPostCompile

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSectionBase.cpp, строка 20 · function

```
void UMovieSceneEventSectionBase::OnPostCompile(UBlueprint * Blueprint)
```

AST · строки 20–61

```
22 Если (Blueprint->GeneratedClass)
24   Перебор — for (FMovieSceneEvent& EntryPoint : GetAllEntryPoints())
26     Если (EntryPoint.CompiledFunctionName != NAME_None)
29       Записывает в EntryPoint.Ptrs.Function значение Blueprint->GeneratedClass->FindFunctionByName(EntryPoint.CompiledFunctionName)
31       Если (EntryPoint.Ptrs.Function && EntryPoint.BoundObjectPinName != NAME_None)
33         Записывает в EntryPoint.Ptrs.BoundObjectProperty значение EntryPoint.Ptrs.Function->FindPropertyByName(EntryPoint.BoundObjectPinName)
34         Вызывает check(!EntryPoint.Ptrs.BoundObjectProperty.Get() || EntryPoint.Ptrs.BoundObjectProperty->GetOwner<UObject>() == EntryPoint.Ptrs.Function)
35         Если (CastField<FObjectProperty>(EntryPoint.Ptrs.BoundObjectProperty.Get()) || CastField<FInterfaceProperty>(EntryPoint.Ptrs.BoundObjectProperty.Get()))
39       Иначе
41         Записывает в EntryPoint.Ptrs.BoundObjectProperty значение nullptr
44     Иначе
46       Записывает в EntryPoint.Ptrs.Function значение nullptr
47       Записывает в EntryPoint.Ptrs.BoundObjectProperty значение nullptr
50     Записывает в EntryPoint.CompiledFunctionName значение NAME_None
53   Если (!Blueprint->bIsRegeneratingOnLoad)
55     Вызывает MarkAsChanged()
56     Вызывает MarkPackageDirty()
60 Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-1477901"></a>

## UMovieSceneEventSectionBase::PostDuplicate

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSectionBase.cpp, строка 63 · function

```
void UMovieSceneEventSectionBase::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 63–68

```
65 Вызывает Super::PostDuplicate(bDuplicateForPIE)
67 Вызывает PostDuplicateSectionEvent.Execute(this)
```

<a id="sym-1477902"></a>

## UMovieSceneEventSectionBase::PostRename

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSectionBase.cpp, строка 70 · function

```
void UMovieSceneEventSectionBase::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 70–78

```
72 Если (OldOuter != GetOuter())
74   Вызывает Super::PostRename(OldOuter, OldName)
76   Вызывает PostDuplicateSectionEvent.Execute(this)
```

<a id="sym-1477903"></a>

## UMovieSceneEventSectionBase::RemoveForCook

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSectionBase.cpp, строка 80 · function

```
void UMovieSceneEventSectionBase::RemoveForCook()
```

AST · строки 80–85

```
82 Вызывает RemoveForCookEvent.Execute(this)
84 Вызывает Super::RemoveForCook()
```

<a id="sym-1477904"></a>

## UMovieSceneEventSectionBase::AttemptUpgrade

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSectionBase.cpp, строка 87 · function

```
void UMovieSceneEventSectionBase::AttemptUpgrade()
```

AST · строки 87–99

```
89 Если (!bDataUpgradeRequired)
91   Завершает вызов без значения
94 Объявляет — const bool bUpgradeSuccess = UpgradeLegacyEventEndpoint.IsBound() ? UpgradeLegacyEventEndpoint.Execute(this) : false;
95 Если (bUpgradeSuccess)
97   Записывает в bDataUpgradeRequired значение false
```

<a id="sym-1477905"></a>

## UMovieSceneEventSectionBase::UMovieSceneEventSectionBase

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSectionBase.cpp, строка 104 · function

```
UMovieSceneEventSectionBase::UMovieSceneEventSectionBase(const FObjectInitializer & ObjInit)
```

AST · строки 104–110

```
105 Инициализирует — : Super(ObjInit)
107 Ветка препроцессора — #if WITH_EDITOR
108   Записывает в bDataUpgradeRequired значение true
```

<a id="sym-1477906"></a>

## UMovieSceneEventSectionBase::Serialize

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventSectionBase.cpp, строка 112 · function

```
void UMovieSceneEventSectionBase::Serialize(FArchive & Ar)
```

AST · строки 112–134

```
114 Вызывает Ar.UsingCustomVersion(FMovieSceneEvaluationCustomVersion::GUID)
115 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
117 Вызывает Super::Serialize(Ar)
119 Ветка препроцессора — #if WITH_EDITOR
121   Если (Ar.IsLoading())
123     Если (Ar.CustomVer(FMovieSceneEvaluationCustomVersion::GUID) < FMovieSceneEvaluationCustomVersion::DeprecateEventGUIDs || Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::FixupCopiedEventSections)
126       Вызывает AttemptUpgrade()
128     Иначе
130       Записывает в bDataUpgradeRequired значение false
```

<a id="sym-1477907"></a>

## UMovieSceneEventTriggerSection::UMovieSceneEventTriggerSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventTriggerSection.cpp, строка 17 · function

```
UMovieSceneEventTriggerSection::UMovieSceneEventTriggerSection(const FObjectInitializer & ObjInit)
```

AST · строки 17–28

```
18 Инициализирует — : Super(ObjInit)
20 Записывает в bSupportsInfiniteRange значение true
21 Вызывает SetRange(TRange<FFrameNumber>::All())
23 Ветка препроцессора — #if WITH_EDITOR
25   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(EventChannel, FMovieSceneChannelMetaData())
```

<a id="sym-1477908"></a>

## UMovieSceneEventTriggerSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventTriggerSection.cpp, строка 30 · function

```
void UMovieSceneEventTriggerSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 30–106

```
32 Объявляет — using namespace UE::MovieScene;
34 Объявляет — const int32 EventIndex = static_cast<int32>(Params.EntityID);
36 Объявляет — TArrayView<const FFrameNumber> Times = EventChannel.GetData().GetTimes();
37 Объявляет — TArrayView<const FMovieSceneEvent> Events = EventChannel.GetData().GetValues();
38 Если (!ensureMsgf(Events.IsValidIndex(EventIndex), TEXT("Attempting to import an event entity for an invalid index (Index: %d, Num: %d)"), EventIndex, Events.Num()))
40   Завершает вызов без значения
43 Если (Events[EventIndex].Ptrs.Function == nullptr)
45   Завершает вызов без значения
48 Объявляет — UMovieSceneEventTrack* EventTrack = GetTypedOuter<UMovieSceneEventTrack>();
49 Объявляет — const FSequenceInstance& ThisInstance = EntityLinker->GetInstanceRegistry()->GetInstance(Params.Sequence.InstanceHandle);
50 Объявляет — FMovieSceneContext Context = ThisInstance.GetContext();
55 Если (Context.GetStatus() == EMovieScenePlayerStatus::Stopped || Context.IsSilent())
57   Завершает вызов без значения
59 Иначе
59   Если (Context.GetDirection() == EPlayDirection::Forwards && !EventTrack->bFireEventsWhenForwards)
61     Завершает вызов без значения
63   Иначе
63     Если (Context.GetDirection() == EPlayDirection::Backwards && !EventTrack->bFireEventsWhenBackwards)
65       Завершает вызов без значения
68 Объявляет — UMovieSceneEventSystem* EventSystem = nullptr;
69 Объявляет — bool bMimicChanged = false;
71 Если (EventTrack->EventPosition == EFireEventsAtPosition::AtStartOfEvaluation)
73   Записывает в bMimicChanged значение true
74   Записывает в EventSystem значение EntityLinker->LinkSystem<UMovieScenePreSpawnEventSystem>()
76 Иначе
76   Если (EventTrack->EventPosition == EFireEventsAtPosition::AfterSpawn)
78     Записывает в bMimicChanged значение true
79     Записывает в EventSystem значение EntityLinker->LinkSystem<UMovieScenePostSpawnEventSystem>()
81   Иначе
83     Записывает в EventSystem значение EntityLinker->LinkSystem<UMovieScenePostEvalEventSystem>()
86 Объявляет — TOptional<FFrameTime> RootTime = Context.GetSequenceToRootSequenceTransform().TryTransformTime(Times[EventIndex]);
87 Если (!RootTime)
89   Завершает вызов без значения
92 Объявляет — FMovieSceneEventTriggerData TriggerData = { Events[EventIndex].Ptrs, Params.GetObjectBindingID(), ThisInstance.GetSequenceID(), RootTime.GetValue() };
99 Вызывает EventSystem->AddEvent(ThisInstance.GetRootInstanceHandle(), TriggerData)
101 Если (bMimicChanged)
104   Вызывает EntityLinker->EntityManager.MimicStructureChanged()
```

<a id="sym-1477909"></a>

## UMovieSceneEventTriggerSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneEventTriggerSection.cpp, строка 108 · function

```
bool UMovieSceneEventTriggerSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 108–123

```
110 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
112 Объявляет — TArrayView<const FFrameNumber> Times = EventChannel.GetData().GetTimes();
113 Цикл — for (int32 Index = 0; Index < Times.Num(); ++Index)
115   Если (EffectiveRange.Contains(Times[Index]))
117     Объявляет — TRange<FFrameNumber> Range(Times[Index]);
118     Вызывает OutFieldBuilder->AddOneShotEntity(Range, this, Index, MetaDataIndex)
122 Возвращает true
```

<a id="sym-1477910"></a>

## UMovieSceneFadeSection::UMovieSceneFadeSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFadeSection.cpp, строка 15 · function

```
UMovieSceneFadeSection::UMovieSceneFadeSection()
```

AST · строки 15–42

```
16 Инициализирует — : FadeColor(FLinearColor::Black) , bFadeAudio(false)
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в bIsInfinite_DEPRECATED значение true
23 Вызывает SetRange(TRange<FFrameNumber>::All())
25 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
30 Записывает в BlendType значение EMovieSceneBlendType::Absolute
31 Записывает в bSupportsInfiniteRange значение true
33 Ветка препроцессора — #if WITH_EDITOR
35   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(FloatCurve, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<float>::Make())
37   Ветка препроцессора — #else
39     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(FloatCurve)
```

<a id="sym-1477911"></a>

## UMovieSceneFadeSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFadeSection.cpp, строка 44 · function

```
void UMovieSceneFadeSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 44–62

```
46 Объявляет — using namespace UE::MovieScene;
48 Если (!FloatCurve.HasAnyData())
50   Завершает вызов без значения
53 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
54 Объявляет — const FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
56 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddTag(BuiltInComponents->Tags.Root) .Add(BuiltInComponents->FloatChannel[0], &FloatCurve) .Add(TrackComponents->Fade, FFadeComponentData{ FadeColor, (bool)bFadeAudio }) )
```

<a id="sym-1477912"></a>

## UMovieSceneFloatSection::UMovieSceneFloatSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFloatSection.cpp, строка 20 · function

```
UMovieSceneFloatSection::UMovieSceneFloatSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–31

```
21 Инициализирует — : Super( ObjectInitializer )
23 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
29 Записывает в BlendType значение EMovieSceneBlendType::Absolute
30 Записывает в bSupportsInfiniteRange значение true
```

<a id="sym-1477913"></a>

## UMovieSceneFloatSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFloatSection.cpp, строка 33 · function

```
EMovieSceneChannelProxyType UMovieSceneFloatSection::CacheChannelProxy()
```

AST · строки 33–48

```
35 Объявляет — using namespace UE::MovieScene;
37 Ветка препроцессора — #if WITH_EDITOR
39   Записывает в ChannelProxy значение MakeChannelProxy(OverrideRegistry, FloatCurve, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<float>::Make())
41   Ветка препроцессора — #else
43     Записывает в ChannelProxy значение MakeChannelProxy(OverrideRegistry, FloatCurve)
47 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-1477914"></a>

## UMovieSceneFloatSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFloatSection.cpp, строка 50 · function

```
bool UMovieSceneFloatSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 50–54

```
52 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
53 Возвращает true
```

<a id="sym-1477915"></a>

## UMovieSceneFloatSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFloatSection.cpp, строка 56 · function

```
void UMovieSceneFloatSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 56–73

```
58 Объявляет — using namespace UE::MovieScene;
60 Если (!FloatCurve.HasAnyData() && (!OverrideRegistry || OverrideRegistry->NumChannels() == 0))
62   Завершает вызов без значения
65 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
66 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
68 Вызывает FPropertyTrackWithOverridableChannelsEntityImportHelper(TracksComponents->Float, this) .Add(Components->FloatChannel[0], &FloatCurve, // NAME_None below because we don't specify any names in CacheChannelProxy FChannelOverrideEntityImportParams{ NAME_None, Components->DoubleResult[0] }) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1477916"></a>

## UMovieSceneFloatSection::GetChannelOverrideRegistry

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFloatSection.cpp, строка 75 · function

```
UMovieSceneSectionChannelOverrideRegistry * UMovieSceneFloatSection::GetChannelOverrideRegistry(bool bCreateIfMissing)
```

AST · строки 75–82

```
77 Если (bCreateIfMissing && OverrideRegistry == nullptr)
79   Записывает в OverrideRegistry значение NewObject<UMovieSceneSectionChannelOverrideRegistry>(this, NAME_None, RF_Transactional)
81 Возвращает OverrideRegistry
```

<a id="sym-1477917"></a>

## UMovieSceneFloatSection::GetChannelOverrideProviderTraits

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFloatSection.cpp, строка 84 · function

```
UE::MovieScene::FChannelOverrideProviderTraitsHandle UMovieSceneFloatSection::GetChannelOverrideProviderTraits() const
```

AST · строки 84–89

```
87 Объявляет — UE::MovieScene::TSingleChannelOverrideProviderTraits<FMovieSceneFloatChannel> Traits(NAME_None);
88 Возвращает UE::MovieScene::FChannelOverrideProviderTraitsHandle(Traits)
```

<a id="sym-1477918"></a>

## UMovieSceneFloatSection::OnChannelOverridesChanged

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFloatSection.cpp, строка 91 · function

```
void UMovieSceneFloatSection::OnChannelOverridesChanged()
```

Выполняет присваивание ChannelProxy из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в ChannelProxy значение nullptr
```

<a id="sym-1477919"></a>

## UMovieSceneFloatSection::PostPaste

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneFloatSection.cpp, строка 98 · function

```
void UMovieSceneFloatSection::PostPaste()
```

AST · строки 98–106

```
100 Вызывает Super::PostPaste()
102 Если (OverrideRegistry)
104   Вызывает OverrideRegistry->OnPostPaste()
```

<a id="sym-1477920"></a>

## UMovieSceneIntegerSection::UMovieSceneIntegerSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneIntegerSection.cpp, строка 12 · function

```
UMovieSceneIntegerSection::UMovieSceneIntegerSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–32

```
13 Инициализирует — : Super( ObjectInitializer )
15 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
21 Записывает в BlendType значение EMovieSceneBlendType::Absolute
22 Записывает в bSupportsInfiniteRange значение true
23 Ветка препроцессора — #if WITH_EDITOR
25   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(IntegerCurve, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<int32>::Make())
27   Ветка препроцессора — #else
29     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(IntegerCurve)
```

<a id="sym-1477921"></a>

## UMovieSceneIntegerSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneIntegerSection.cpp, строка 34 · function

```
bool UMovieSceneIntegerSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 34–38

```
36 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
37 Возвращает true
```

<a id="sym-1477922"></a>

## UMovieSceneIntegerSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneIntegerSection.cpp, строка 40 · function

```
void UMovieSceneIntegerSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 40–56

```
42 Объявляет — using namespace UE::MovieScene;
44 Если (!IntegerCurve.HasAnyData())
46   Завершает вызов без значения
49 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
50 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
52 Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Integer) .Add(Components->IntegerChannel, &IntegerCurve) .Add(Components->BlenderType, UMovieScenePiecewiseIntegerBlenderSystem::StaticClass()) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1477923"></a>

## UMovieSceneLevelVisibilitySection::UMovieSceneLevelVisibilitySection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneLevelVisibilitySection.cpp, строка 10 · function

```
UMovieSceneLevelVisibilitySection::UMovieSceneLevelVisibilitySection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super( ObjectInitializer )
13 Записывает в Visibility значение ELevelVisibility::Visible
```

<a id="sym-1477924"></a>

## UMovieSceneLevelVisibilitySection::GetVisibility

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneLevelVisibilitySection.cpp, строка 17 · function

```
ELevelVisibility UMovieSceneLevelVisibilitySection::GetVisibility() const
```

AST · строки 17–20

```
19 Возвращает Visibility
```

<a id="sym-1477925"></a>

## UMovieSceneLevelVisibilitySection::SetVisibility

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneLevelVisibilitySection.cpp, строка 23 · function

```
void UMovieSceneLevelVisibilitySection::SetVisibility(ELevelVisibility InVisibility)
```

Выполняет присваивание Visibility из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в Visibility значение InVisibility
```

<a id="sym-1477926"></a>

## UMovieSceneLevelVisibilitySection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneLevelVisibilitySection.cpp, строка 28 · function

```
void UMovieSceneLevelVisibilitySection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST с фрагментами · строки 28–38

```
30 Объявляет — using namespace UE::MovieScene;
32 Вложенное определение — FLevelVisibilityComponentData LevelVisibilityData{decltype(FLevelVisibilityComponentData::Section)(this) }
32 Операция — ;
34 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(FMovieSceneTracksComponentTypes::Get()->LevelVisibility, LevelVisibilityData) )
```

<a id="sym-1477927"></a>

## UMovieSceneObjectPropertySection::UMovieSceneObjectPropertySection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneObjectPropertySection.cpp, строка 10 · function

```
UMovieSceneObjectPropertySection::UMovieSceneObjectPropertySection(const FObjectInitializer & ObjInit)
```

AST · строки 10–22

```
11 Инициализирует — : Super(ObjInit)
13 Записывает в bSupportsInfiniteRange значение true
14 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
15 Вызывает SetRange(TRange<FFrameNumber>::All())
17 Ветка препроцессора — #if WITH_EDITOR
18   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ObjectChannel, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<UObject*>::Make())
19   Ветка препроцессора — #else
20     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ObjectChannel)
```

<a id="sym-1477928"></a>

## UMovieSceneObjectPropertySection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneObjectPropertySection.cpp, строка 24 · function

```
void UMovieSceneObjectPropertySection::PostLoad()
```

AST · строки 24–47

```
26 Если (UMovieSceneObjectPropertyTrack* PropertyTrack = Cast<UMovieSceneObjectPropertyTrack>(GetOuter()))
28   Объявляет — UClass* PropertyTrackPropertyClass = PropertyTrack->PropertyClass;
29   Объявляет — UClass* ObjectChannelPropertyClass = ObjectChannel.GetPropertyClass();
30   Если (PropertyTrackPropertyClass != nullptr && ObjectChannelPropertyClass == nullptr)
32     Вызывает UE_LOGF(LogMovieScene, Warning, "Mismatch in property track's property class %ls and object channel's property class (null). Setting object channel's property class to %ls.", *PropertyTrackPropertyClass->GetName(), *PropertyTrackPropertyClass->GetName())
33     Вызывает ObjectChannel.SetPropertyClass(PropertyTrackPropertyClass)
35   Иначе
35     Если (ObjectChannelPropertyClass != nullptr && PropertyTrackPropertyClass == nullptr)
37       Вызывает UE_LOGF(LogMovieScene, Warning, "Mismatch in object channel's property class %ls and property track's property class (null). Setting property track's property class to %ls.", *ObjectChannelPropertyClass->GetName(), *ObjectChannelPropertyClass->GetName())
38       Записывает в PropertyTrack->PropertyClass значение ObjectChannelPropertyClass
40     Иначе
40       Если (PropertyTrackPropertyClass != nullptr && ObjectChannelPropertyClass != nullptr)
42         Вызывает ensureMsgf(PropertyTrackPropertyClass == ObjectChannelPropertyClass, TEXT("Mismatch in property track's property class %s and object channel's property class %s"), *PropertyTrackPropertyClass->GetName(), *ObjectChannelPropertyClass->GetName())
46 Вызывает Super::PostLoad()
```

<a id="sym-1477929"></a>

## UMovieSceneObjectPropertySection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneObjectPropertySection.cpp, строка 49 · function

```
bool UMovieSceneObjectPropertySection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 49–53

```
51 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, EffectiveRange, InMetaData, OutFieldBuilder)
52 Возвращает true
```

<a id="sym-1477930"></a>

## UMovieSceneObjectPropertySection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneObjectPropertySection.cpp, строка 55 · function

```
void UMovieSceneObjectPropertySection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 55–65

```
57 Объявляет — using namespace UE::MovieScene;
59 Объявляет — const FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
60 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
62 Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Object) .Add(Components->ObjectPathChannel, &ObjectChannel) .Commit(this, Params, OutImportedEntity)
```

<a id="sym-1477931"></a>

## UE::MovieScene::EncodeEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 18 · function

```
uint32 UE::MovieScene::EncodeEntityID(int32 InIndex,uint8 InType)
```

AST · строки 18–22

```
20 Вызывает check(InIndex >= 0 && InIndex < int32(0x00FFFFFF))
21 Возвращает static_cast<uint32>(InIndex) | (uint32(InType) << 24)
```

<a id="sym-1477932"></a>

## UE::MovieScene::DecodeEntityID

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 23 · function

```
void UE::MovieScene::DecodeEntityID(uint32 InEntityID,int32 & OutIndex,uint8 & OutType)
```

AST · строки 23–28

```
26 Записывает в OutIndex значение static_cast<int32>(InEntityID & 0x00FFFFFF)
27 Записывает в OutType значение InEntityID >> 24
```

<a id="sym-1477933"></a>

## IMovieSceneParameterSectionExtender::ExtendEntity

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 33 · function

```
void IMovieSceneParameterSectionExtender::ExtendEntity(UMovieSceneParameterSection * Section,UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

Передаёт управление ExtendEntityImpl с аргументами Section, EntityLinker, Params, OutImportedEntity. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает ExtendEntityImpl(Section, EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1477934"></a>

## UMovieSceneParameterSection::UMovieSceneParameterSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 38 · function

```
UMovieSceneParameterSection::UMovieSceneParameterSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–48

```
39 Инициализирует — : Super( ObjectInitializer )
41 Записывает в bSupportsInfiniteRange значение true
42 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
```

<a id="sym-1477935"></a>

## UMovieSceneParameterSection::Serialize

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 50 · function

```
void UMovieSceneParameterSection::Serialize(FArchive & Ar)
```

AST · строки 50–58

```
52 Вызывает Super::Serialize(Ar)
54 Если (Ar.IsLoading())
56   Вызывает ReconstructChannelProxy()
```

<a id="sym-1477936"></a>

## UMovieSceneParameterSection::PostEditImport

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 60 · function

```
void UMovieSceneParameterSection::PostEditImport()
```

AST · строки 60–65

```
62 Вызывает Super::PostEditImport()
64 Вызывает ReconstructChannelProxy()
```

<a id="sym-1477937"></a>

## UMovieSceneParameterSection::ReconstructChannelProxy

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 68 · function

```
void UMovieSceneParameterSection::ReconstructChannelProxy()
```

AST · строки 68–226

```
70 Объявляет — FMovieSceneChannelProxyData Channels;
72 Ветка препроцессора — #if WITH_EDITOR
74   Объявляет — int32 SortOrder = 0;
75   Перебор — for (FScalarParameterNameAndCurve& Scalar : GetScalarParameterNamesAndCurves())
77     Объявляет — FMovieSceneChannelMetaData MetaData(Scalar.ParameterName, FText::FromName(Scalar.ParameterName));
79     Записывает в MetaData.bCanCollapseToTrack значение false
80     Записывает в MetaData.SortOrder значение SortOrder++
81     Вызывает Channels.Add(Scalar.ParameterCurve, MetaData, TMovieSceneExternalValue<float>())
84   Перебор — for (FBoolParameterNameAndCurve& Bool : GetBoolParameterNamesAndCurves())
86     Объявляет — FMovieSceneChannelMetaData MetaData(Bool.ParameterName, FText::FromName(Bool.ParameterName));
88     Записывает в MetaData.bCanCollapseToTrack значение false
89     Записывает в MetaData.SortOrder значение SortOrder++
90     Вызывает Channels.Add(Bool.ParameterCurve, MetaData, TMovieSceneExternalValue<bool>())
92   Перебор — for (FVector2DParameterNameAndCurves& Vector2D : GetVector2DParameterNamesAndCurves())
94     Объявляет — FString ParameterString = Vector2D.ParameterName.ToString();
95     Объявляет — FText Group = FText::FromString(ParameterString);
96     Объявляет — FMovieSceneChannelMetaData MetaData_X = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".X")), FCommonChannelData::ChannelX, Group);
97     Записывает в MetaData_X.SortOrder значение SortOrder++
98     Объявляет — FMovieSceneChannelMetaData MetaData_Y = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Y")), FCommonChannelData::ChannelY, Group);
99     Записывает в MetaData_Y.SortOrder значение SortOrder++
101     Вызывает Channels.Add(Vector2D.XCurve, MetaData_X, TMovieSceneExternalValue<float>())
102     Вызывает Channels.Add(Vector2D.YCurve, MetaData_Y, TMovieSceneExternalValue<float>())
104   Перебор — for (FVectorParameterNameAndCurves& Vector : GetVectorParameterNamesAndCurves())
106     Объявляет — FString ParameterString = Vector.ParameterName.ToString();
107     Объявляет — FText Group = FText::FromString(ParameterString);
108     Объявляет — FMovieSceneChannelMetaData MetaData_X = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".X")), FCommonChannelData::ChannelX, Group);
109     Записывает в MetaData_X.SortOrder значение SortOrder++
110     Объявляет — FMovieSceneChannelMetaData MetaData_Y = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Y")), FCommonChannelData::ChannelY, Group);
111     Записывает в MetaData_Y.SortOrder значение SortOrder++
112     Объявляет — FMovieSceneChannelMetaData MetaData_Z = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Z")), FCommonChannelData::ChannelZ, Group);
113     Записывает в MetaData_Z.SortOrder значение SortOrder++
115     Вызывает Channels.Add(Vector.XCurve, MetaData_X, TMovieSceneExternalValue<float>())
116     Вызывает Channels.Add(Vector.YCurve, MetaData_Y, TMovieSceneExternalValue<float>())
117     Вызывает Channels.Add(Vector.ZCurve, MetaData_Z, TMovieSceneExternalValue<float>())
119   Перебор — for (FColorParameterNameAndCurves& Color : GetColorParameterNamesAndCurves())
121     Объявляет — FString ParameterString = Color.ParameterName.ToString();
122     Объявляет — FText Group = FText::FromString(ParameterString);
124     Объявляет — FMovieSceneChannelMetaData MetaData_R(*(ParameterString + TEXT("R")), FCommonChannelData::ChannelR, Group);
125     Записывает в MetaData_R.SortOrder значение SortOrder++
126     Записывает в MetaData_R.Color значение FCommonChannelData::RedChannelColor
128     Объявляет — FMovieSceneChannelMetaData MetaData_G(*(ParameterString + TEXT("G")), FCommonChannelData::ChannelG, Group);
129     Записывает в MetaData_G.SortOrder значение SortOrder++
130     Записывает в MetaData_G.Color значение FCommonChannelData::GreenChannelColor
132     Объявляет — FMovieSceneChannelMetaData MetaData_B(*(ParameterString + TEXT("B")), FCommonChannelData::ChannelB, Group);
133     Записывает в MetaData_B.SortOrder значение SortOrder++
134     Записывает в MetaData_B.Color значение FCommonChannelData::BlueChannelColor
136     Объявляет — FMovieSceneChannelMetaData MetaData_A(*(ParameterString + TEXT("A")), FCommonChannelData::ChannelA, Group);
137     Записывает в MetaData_A.SortOrder значение SortOrder++
139     Вызывает Channels.Add(Color.RedCurve, MetaData_R, TMovieSceneExternalValue<float>())
140     Вызывает Channels.Add(Color.GreenCurve, MetaData_G, TMovieSceneExternalValue<float>())
141     Вызывает Channels.Add(Color.BlueCurve, MetaData_B, TMovieSceneExternalValue<float>())
142     Вызывает Channels.Add(Color.AlphaCurve, MetaData_A, TMovieSceneExternalValue<float>())
145   Перебор — for (FTransformParameterNameAndCurves& Transform : GetTransformParameterNamesAndCurves())
147     Объявляет — FString ParameterString = Transform.ParameterName.ToString();
148     Объявляет — FText Group = FText::FromString(ParameterString);
150     Объявляет — FMovieSceneChannelMetaData MetaData_Tx = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Translation.X")), FCommonChannelData::ChannelX, Group);
151     Записывает в MetaData_Tx.SortOrder значение SortOrder++
152     Объявляет — FMovieSceneChannelMetaData MetaData_Ty = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Translation.Y")), FCommonChannelData::ChannelY, Group);
153     Записывает в MetaData_Ty.SortOrder значение SortOrder++
154     Объявляет — FMovieSceneChannelMetaData MetaData_Tz = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Translation.Z")), FCommonChannelData::ChannelZ, Group);
155     Записывает в MetaData_Tz.SortOrder значение SortOrder++
157     Вызывает Channels.Add(Transform.Translation[0], MetaData_Tx, TMovieSceneExternalValue<float>())
158     Вызывает Channels.Add(Transform.Translation[1], MetaData_Ty, TMovieSceneExternalValue<float>())
159     Вызывает Channels.Add(Transform.Translation[2], MetaData_Tz, TMovieSceneExternalValue<float>())
161     Объявляет — FMovieSceneChannelMetaData MetaData_Rx = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Rotation.X")), FCommonChannelData::ChannelX, Group);
162     Записывает в MetaData_Rx.SortOrder значение SortOrder++
163     Объявляет — FMovieSceneChannelMetaData MetaData_Ry = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Rotation.Y")), FCommonChannelData::ChannelY, Group);
164     Записывает в MetaData_Ry.SortOrder значение SortOrder++
165     Объявляет — FMovieSceneChannelMetaData MetaData_Rz = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Rotation.Z")), FCommonChannelData::ChannelZ, Group);
166     Записывает в MetaData_Rz.SortOrder значение SortOrder++
168     Вызывает Channels.Add(Transform.Rotation[0], MetaData_Rx, TMovieSceneExternalValue<float>())
169     Вызывает Channels.Add(Transform.Rotation[1], MetaData_Ry, TMovieSceneExternalValue<float>())
170     Вызывает Channels.Add(Transform.Rotation[2], MetaData_Rz, TMovieSceneExternalValue<float>())
172     Объявляет — FMovieSceneChannelMetaData MetaData_Sx = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Scale.X")), FCommonChannelData::ChannelX, Group);
173     Записывает в MetaData_Sx.SortOrder значение SortOrder++
174     Объявляет — FMovieSceneChannelMetaData MetaData_Sy = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Scale.Y")), FCommonChannelData::ChannelY, Group);
175     Записывает в MetaData_Sy.SortOrder значение SortOrder++
176     Объявляет — FMovieSceneChannelMetaData MetaData_Sz = FMovieSceneChannelMetaData(*(ParameterString + TEXT(".Scale.Z")), FCommonChannelData::ChannelZ, Group);
177     Записывает в MetaData_Sz.SortOrder значение SortOrder++
179     Вызывает Channels.Add(Transform.Scale[0], MetaData_Sx, TMovieSceneExternalValue<float>())
180     Вызывает Channels.Add(Transform.Scale[1], MetaData_Sy, TMovieSceneExternalValue<float>())
181     Вызывает Channels.Add(Transform.Scale[2], MetaData_Sz, TMovieSceneExternalValue<float>())
184   Ветка препроцессора — #else
186     Перебор — for (FScalarParameterNameAndCurve& Scalar : GetScalarParameterNamesAndCurves())
188       Вызывает Channels.Add(Scalar.ParameterCurve)
190     Перебор — for (FBoolParameterNameAndCurve& Bool : GetBoolParameterNamesAndCurves())
192       Вызывает Channels.Add(Bool.ParameterCurve)
194     Перебор — for (FVector2DParameterNameAndCurves& Vector2D : GetVector2DParameterNamesAndCurves())
196       Вызывает Channels.Add(Vector2D.XCurve)
197       Вызывает Channels.Add(Vector2D.YCurve)
199     Перебор — for (FColorParameterNameAndCurves& Color : GetColorParameterNamesAndCurves())
201       Вызывает Channels.Add(Color.RedCurve)
202       Вызывает Channels.Add(Color.GreenCurve)
203       Вызывает Channels.Add(Color.BlueCurve)
204       Вызывает Channels.Add(Color.AlphaCurve)
207     Перебор — for (FTransformParameterNameAndCurves& Transform : GetTransformParameterNamesAndCurves())
209       Вызывает Channels.Add(Transform.Translation[0])
210       Вызывает Channels.Add(Transform.Translation[1])
211       Вызывает Channels.Add(Transform.Translation[2])
213       Вызывает Channels.Add(Transform.Rotation[0])
214       Вызывает Channels.Add(Transform.Rotation[1])
215       Вызывает Channels.Add(Transform.Rotation[2])
217       Вызывает Channels.Add(Transform.Scale[0])
218       Вызывает Channels.Add(Transform.Scale[1])
219       Вызывает Channels.Add(Transform.Scale[2])
225 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-1477938"></a>

## UMovieSceneParameterSection::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 228 · function

```
void UMovieSceneParameterSection::AddScalarParameterKey(FName InParameterName,FFrameNumber InTime,float InValue,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 228–254

```
230 Объявляет — FMovieSceneFloatChannel* ExistingChannel = nullptr;
231 Перебор — for ( FScalarParameterNameAndCurve& ScalarParameterNameAndCurve : ScalarParameterNamesAndCurves )
233   Если ( ScalarParameterNameAndCurve.ParameterName == InParameterName )
235     Записывает в ExistingChannel значение &ScalarParameterNameAndCurve.ParameterCurve
236     Выходит из ближайшего цикла или switch — break;
239 Если ( ExistingChannel == nullptr )
241   Объявляет — const int32 NewIndex = ScalarParameterNamesAndCurves.Add( FScalarParameterNameAndCurve( InParameterName ) );
242   Записывает в ExistingChannel значение &ScalarParameterNamesAndCurves[NewIndex].ParameterCurve
244   Вызывает ReconstructChannelProxy()
247 Объявляет — EMovieSceneKeyInterpolation Interpolation = GetInterpolationMode(ExistingChannel, InTime, DefaultInterpolation);
248 Вызывает AddKeyToChannel(ExistingChannel, InTime, InValue, Interpolation)
250 Если (TryModify())
252   Вызывает SetRange(TRange<FFrameNumber>::Hull(TRange<FFrameNumber>(InTime), GetRange()))
```

<a id="sym-1477939"></a>

## UMovieSceneParameterSection::AddBoolParameterKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 256 · function

```
void UMovieSceneParameterSection::AddBoolParameterKey(FName InParameterName,FFrameNumber InTime,bool InValue)
```

AST · строки 256–281

```
258 Объявляет — FMovieSceneBoolChannel* ExistingChannel = nullptr;
259 Перебор — for (FBoolParameterNameAndCurve& BoolParameterNameAndCurve : BoolParameterNamesAndCurves)
261   Если (BoolParameterNameAndCurve.ParameterName == InParameterName)
263     Записывает в ExistingChannel значение &BoolParameterNameAndCurve.ParameterCurve
264     Выходит из ближайшего цикла или switch — break;
267 Если (ExistingChannel == nullptr)
269   Объявляет — const int32 NewIndex = BoolParameterNamesAndCurves.Add(FBoolParameterNameAndCurve(InParameterName));
270   Записывает в ExistingChannel значение &BoolParameterNamesAndCurves[NewIndex].ParameterCurve
272   Вызывает ReconstructChannelProxy()
275 Вызывает ExistingChannel->GetData().UpdateOrAddKey(InTime, InValue)
277 Если (TryModify())
279   Вызывает SetRange(TRange<FFrameNumber>::Hull(TRange<FFrameNumber>(InTime), GetRange()))
```

<a id="sym-1477940"></a>

## UMovieSceneParameterSection::AddVector2DParameterKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 284 · function

```
void UMovieSceneParameterSection::AddVector2DParameterKey(FName InParameterName,FFrameNumber InTime,FVector2D InValue,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 284–312

```
286 Объявляет — FVector2DParameterNameAndCurves* ExistingCurves = nullptr;
287 Перебор — for (FVector2DParameterNameAndCurves& VectorParameterNameAndCurve : Vector2DParameterNamesAndCurves)
289   Если (VectorParameterNameAndCurve.ParameterName == InParameterName)
291     Записывает в ExistingCurves значение &VectorParameterNameAndCurve
292     Выходит из ближайшего цикла или switch — break;
295 Если (ExistingCurves == nullptr)
297   Объявляет — int32 NewIndex = Vector2DParameterNamesAndCurves.Add(FVector2DParameterNameAndCurves(InParameterName));
298   Записывает в ExistingCurves значение &Vector2DParameterNamesAndCurves[NewIndex]
300   Вызывает ReconstructChannelProxy()
303 Объявляет — EMovieSceneKeyInterpolation XInterpolation = GetInterpolationMode(&ExistingCurves->XCurve, InTime, DefaultInterpolation);
304 Вызывает AddKeyToChannel(&ExistingCurves->XCurve, InTime, InValue.X, XInterpolation)
305 Объявляет — EMovieSceneKeyInterpolation YInterpolation = GetInterpolationMode(&ExistingCurves->YCurve, InTime, DefaultInterpolation);
306 Вызывает AddKeyToChannel(&ExistingCurves->YCurve, InTime, InValue.Y, YInterpolation)
308 Если (TryModify())
310   Вызывает SetRange(TRange<FFrameNumber>::Hull(TRange<FFrameNumber>(InTime), GetRange()))
```

<a id="sym-1477941"></a>

## UMovieSceneParameterSection::AddVectorParameterKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 314 · function

```
void UMovieSceneParameterSection::AddVectorParameterKey(FName InParameterName,FFrameNumber InTime,FVector InValue,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 314–344

```
316 Объявляет — FVectorParameterNameAndCurves* ExistingCurves = nullptr;
317 Перебор — for ( FVectorParameterNameAndCurves& VectorParameterNameAndCurve : VectorParameterNamesAndCurves )
319   Если ( VectorParameterNameAndCurve.ParameterName == InParameterName )
321     Записывает в ExistingCurves значение &VectorParameterNameAndCurve
322     Выходит из ближайшего цикла или switch — break;
325 Если ( ExistingCurves == nullptr )
327   Объявляет — int32 NewIndex = VectorParameterNamesAndCurves.Add( FVectorParameterNameAndCurves( InParameterName ) );
328   Записывает в ExistingCurves значение &VectorParameterNamesAndCurves[NewIndex]
330   Вызывает ReconstructChannelProxy()
333 Объявляет — EMovieSceneKeyInterpolation XInterpolation = GetInterpolationMode(&ExistingCurves->XCurve, InTime, DefaultInterpolation);
334 Вызывает AddKeyToChannel(&ExistingCurves->XCurve, InTime, InValue.X, XInterpolation)
335 Объявляет — EMovieSceneKeyInterpolation YInterpolation = GetInterpolationMode(&ExistingCurves->YCurve, InTime, DefaultInterpolation);
336 Вызывает AddKeyToChannel(&ExistingCurves->YCurve, InTime, InValue.Y, YInterpolation)
337 Объявляет — EMovieSceneKeyInterpolation ZInterpolation = GetInterpolationMode(&ExistingCurves->ZCurve, InTime, DefaultInterpolation);
338 Вызывает AddKeyToChannel(&ExistingCurves->ZCurve, InTime, InValue.Z, ZInterpolation)
340 Если (TryModify())
342   Вызывает SetRange(TRange<FFrameNumber>::Hull(TRange<FFrameNumber>(InTime), GetRange()))
```

<a id="sym-1477942"></a>

## UMovieSceneParameterSection::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 346 · function

```
void UMovieSceneParameterSection::AddColorParameterKey(FName InParameterName,FFrameNumber InTime,FLinearColor InValue,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 346–378

```
348 Объявляет — FColorParameterNameAndCurves* ExistingCurves = nullptr;
349 Перебор — for ( FColorParameterNameAndCurves& ColorParameterNameAndCurve : ColorParameterNamesAndCurves )
351   Если ( ColorParameterNameAndCurve.ParameterName == InParameterName )
353     Записывает в ExistingCurves значение &ColorParameterNameAndCurve
354     Выходит из ближайшего цикла или switch — break;
357 Если ( ExistingCurves == nullptr )
359   Объявляет — int32 NewIndex = ColorParameterNamesAndCurves.Add( FColorParameterNameAndCurves( InParameterName ) );
360   Записывает в ExistingCurves значение &ColorParameterNamesAndCurves[NewIndex]
362   Вызывает ReconstructChannelProxy()
365 Объявляет — EMovieSceneKeyInterpolation RedInterpolation = GetInterpolationMode(&ExistingCurves->RedCurve, InTime, DefaultInterpolation);
366 Вызывает AddKeyToChannel(&ExistingCurves->RedCurve, InTime, InValue.R, RedInterpolation)
367 Объявляет — EMovieSceneKeyInterpolation GreenInterpolation = GetInterpolationMode(&ExistingCurves->GreenCurve, InTime, DefaultInterpolation);
368 Вызывает AddKeyToChannel(&ExistingCurves->GreenCurve, InTime, InValue.G, GreenInterpolation)
369 Объявляет — EMovieSceneKeyInterpolation BlueInterpolation = GetInterpolationMode(&ExistingCurves->BlueCurve, InTime, DefaultInterpolation);
370 Вызывает AddKeyToChannel(&ExistingCurves->BlueCurve, InTime, InValue.B, BlueInterpolation)
371 Объявляет — EMovieSceneKeyInterpolation AlphaInterpolation = GetInterpolationMode(&ExistingCurves->AlphaCurve, InTime, DefaultInterpolation);
372 Вызывает AddKeyToChannel(&ExistingCurves->AlphaCurve, InTime, InValue.A, AlphaInterpolation)
374 Если (TryModify())
376   Вызывает SetRange(TRange<FFrameNumber>::Hull(TRange<FFrameNumber>(InTime), GetRange()))
```

<a id="sym-1477943"></a>

## UMovieSceneParameterSection::AddTransformParameterKey

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 380 · function

```
void UMovieSceneParameterSection::AddTransformParameterKey(FName InParameterName,FFrameNumber InTime,const FTransform & InValue,EMovieSceneKeyInterpolation DefaultInterpolation)
```

AST · строки 380–420

```
382 Объявляет — FTransformParameterNameAndCurves* ExistingCurves = nullptr;
383 Перебор — for (FTransformParameterNameAndCurves& TransformParameterNamesAndCurve : TransformParameterNamesAndCurves)
385   Если (TransformParameterNamesAndCurve.ParameterName == InParameterName)
387     Записывает в ExistingCurves значение &TransformParameterNamesAndCurve
388     Выходит из ближайшего цикла или switch — break;
391 Если (ExistingCurves == nullptr)
393   Объявляет — int32 NewIndex = TransformParameterNamesAndCurves.Add(FTransformParameterNameAndCurves(InParameterName));
394   Записывает в ExistingCurves значение &TransformParameterNamesAndCurves[NewIndex]
396   Вызывает ReconstructChannelProxy()
398 Объявляет — FVector Translation = InValue.GetTranslation();
399 Объявляет — FRotator Rotator = InValue.GetRotation().Rotator();
400 Объявляет — FVector Scale = InValue.GetScale3D();
404 Вызывает ExistingCurves->Translation[0].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Translation[0]))
405 Вызывает ExistingCurves->Translation[1].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Translation[1]))
406 Вызывает ExistingCurves->Translation[2].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Translation[2]))
408 Вызывает ExistingCurves->Rotation[0].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Rotator.Roll))
409 Вызывает ExistingCurves->Rotation[1].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Rotator.Pitch))
410 Вызывает ExistingCurves->Rotation[2].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Rotator.Yaw))
412 Вызывает ExistingCurves->Scale[0].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Scale[0]))
413 Вызывает ExistingCurves->Scale[1].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Scale[1]))
414 Вызывает ExistingCurves->Scale[2].GetData().UpdateOrAddKey(InTime, FMovieSceneFloatValue(Scale[2]))
416 Если (TryModify())
418   Вызывает SetRange(TRange<FFrameNumber>::Hull(TRange<FFrameNumber>(InTime), GetRange()))
```

<a id="sym-1477944"></a>

## UMovieSceneParameterSection::RemoveScalarParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 422 · function

```
bool UMovieSceneParameterSection::RemoveScalarParameter(FName InParameterName)
```

AST · строки 422–434

```
424 Цикл — for ( int32 i = 0; i < ScalarParameterNamesAndCurves.Num(); i++ )
426   Если ( ScalarParameterNamesAndCurves[i].ParameterName == InParameterName )
428     Вызывает ScalarParameterNamesAndCurves.RemoveAt(i)
429     Вызывает ReconstructChannelProxy()
430     Возвращает true
433 Возвращает false
```

<a id="sym-1477945"></a>

## UMovieSceneParameterSection::RemoveBoolParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 436 · function

```
bool UMovieSceneParameterSection::RemoveBoolParameter(FName InParameterName)
```

AST · строки 436–448

```
438 Цикл — for (int32 i = 0; i < BoolParameterNamesAndCurves.Num(); i++)
440   Если (BoolParameterNamesAndCurves[i].ParameterName == InParameterName)
442     Вызывает BoolParameterNamesAndCurves.RemoveAt(i)
443     Вызывает ReconstructChannelProxy()
444     Возвращает true
447 Возвращает false
```

<a id="sym-1477946"></a>

## UMovieSceneParameterSection::RemoveVector2DParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 450 · function

```
bool UMovieSceneParameterSection::RemoveVector2DParameter(FName InParameterName)
```

AST · строки 450–462

```
452 Цикл — for (int32 i = 0; i < Vector2DParameterNamesAndCurves.Num(); i++)
454   Если (Vector2DParameterNamesAndCurves[i].ParameterName == InParameterName)
456     Вызывает Vector2DParameterNamesAndCurves.RemoveAt(i)
457     Вызывает ReconstructChannelProxy()
458     Возвращает true
461 Возвращает false
```

<a id="sym-1477947"></a>

## UMovieSceneParameterSection::RemoveVectorParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 464 · function

```
bool UMovieSceneParameterSection::RemoveVectorParameter(FName InParameterName)
```

AST · строки 464–476

```
466 Цикл — for ( int32 i = 0; i < VectorParameterNamesAndCurves.Num(); i++ )
468   Если ( VectorParameterNamesAndCurves[i].ParameterName == InParameterName )
470     Вызывает VectorParameterNamesAndCurves.RemoveAt( i )
471     Вызывает ReconstructChannelProxy()
472     Возвращает true
475 Возвращает false
```

<a id="sym-1477948"></a>

## UMovieSceneParameterSection::RemoveColorParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 478 · function

```
bool UMovieSceneParameterSection::RemoveColorParameter(FName InParameterName)
```

AST · строки 478–490

```
480 Цикл — for ( int32 i = 0; i < ColorParameterNamesAndCurves.Num(); i++ )
482   Если ( ColorParameterNamesAndCurves[i].ParameterName == InParameterName )
484     Вызывает ColorParameterNamesAndCurves.RemoveAt( i )
485     Вызывает ReconstructChannelProxy()
486     Возвращает true
489 Возвращает false
```

<a id="sym-1477949"></a>

## UMovieSceneParameterSection::RemoveTransformParameter

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 492 · function

```
bool UMovieSceneParameterSection::RemoveTransformParameter(FName InParameterName)
```

AST · строки 492–504

```
494 Цикл — for (int32 i = 0; i < TransformParameterNamesAndCurves.Num(); i++)
496   Если (TransformParameterNamesAndCurves[i].ParameterName == InParameterName)
498     Вызывает TransformParameterNamesAndCurves.RemoveAt(i)
499     Вызывает ReconstructChannelProxy()
500     Возвращает true
503 Возвращает false
```

<a id="sym-1477950"></a>

## UMovieSceneParameterSection::GetScalarParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 506 · function

```
TArray<FScalarParameterNameAndCurve> & UMovieSceneParameterSection::GetScalarParameterNamesAndCurves()
```

Границы Ctags · строки 506–509

```
508 Возвращает ScalarParameterNamesAndCurves
```

<a id="sym-1477951"></a>

## UMovieSceneParameterSection::GetScalarParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 511 · function

```
const TArray<FScalarParameterNameAndCurve> & UMovieSceneParameterSection::GetScalarParameterNamesAndCurves() const
```

Границы Ctags · строки 511–514

```
513 Возвращает ScalarParameterNamesAndCurves
```

<a id="sym-1477952"></a>

## UMovieSceneParameterSection::GetBoolParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 516 · function

```
TArray<FBoolParameterNameAndCurve> & UMovieSceneParameterSection::GetBoolParameterNamesAndCurves()
```

Границы Ctags · строки 516–519

```
518 Возвращает BoolParameterNamesAndCurves
```

<a id="sym-1477953"></a>

## UMovieSceneParameterSection::GetBoolParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 521 · function

```
const TArray<FBoolParameterNameAndCurve> & UMovieSceneParameterSection::GetBoolParameterNamesAndCurves() const
```

Границы Ctags · строки 521–524

```
523 Возвращает BoolParameterNamesAndCurves
```

<a id="sym-1477954"></a>

## UMovieSceneParameterSection::GetVector2DParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 526 · function

```
TArray<FVector2DParameterNameAndCurves> & UMovieSceneParameterSection::GetVector2DParameterNamesAndCurves()
```

Границы Ctags · строки 526–529

```
528 Возвращает Vector2DParameterNamesAndCurves
```

<a id="sym-1477955"></a>

## UMovieSceneParameterSection::GetVector2DParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 531 · function

```
const TArray<FVector2DParameterNameAndCurves> & UMovieSceneParameterSection::GetVector2DParameterNamesAndCurves() const
```

Границы Ctags · строки 531–534

```
533 Возвращает Vector2DParameterNamesAndCurves
```

<a id="sym-1477956"></a>

## UMovieSceneParameterSection::GetVectorParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 536 · function

```
TArray<FVectorParameterNameAndCurves> & UMovieSceneParameterSection::GetVectorParameterNamesAndCurves()
```

Границы Ctags · строки 536–539

```
538 Возвращает VectorParameterNamesAndCurves
```

<a id="sym-1477957"></a>

## UMovieSceneParameterSection::GetVectorParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 541 · function

```
const TArray<FVectorParameterNameAndCurves> & UMovieSceneParameterSection::GetVectorParameterNamesAndCurves() const
```

Границы Ctags · строки 541–544

```
543 Возвращает VectorParameterNamesAndCurves
```

<a id="sym-1477958"></a>

## UMovieSceneParameterSection::GetColorParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 546 · function

```
TArray<FColorParameterNameAndCurves> & UMovieSceneParameterSection::GetColorParameterNamesAndCurves()
```

Границы Ctags · строки 546–549

```
548 Возвращает ColorParameterNamesAndCurves
```

<a id="sym-1477959"></a>

## UMovieSceneParameterSection::GetColorParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 551 · function

```
const TArray<FColorParameterNameAndCurves> & UMovieSceneParameterSection::GetColorParameterNamesAndCurves() const
```

Границы Ctags · строки 551–554

```
553 Возвращает ColorParameterNamesAndCurves
```

<a id="sym-1477960"></a>

## UMovieSceneParameterSection::GetTransformParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 556 · function

```
TArray<FTransformParameterNameAndCurves> & UMovieSceneParameterSection::GetTransformParameterNamesAndCurves()
```

Границы Ctags · строки 556–559

```
558 Возвращает TransformParameterNamesAndCurves
```

<a id="sym-1477961"></a>

## UMovieSceneParameterSection::GetTransformParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 561 · function

```
const TArray<FTransformParameterNameAndCurves> & UMovieSceneParameterSection::GetTransformParameterNamesAndCurves() const
```

Границы Ctags · строки 561–564

```
563 Возвращает TransformParameterNamesAndCurves
```

<a id="sym-1477962"></a>

## UMovieSceneParameterSection::GetParameterNames

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 566 · function

```
void UMovieSceneParameterSection::GetParameterNames(TSet<FName> & ParameterNames) const
```

AST · строки 566–584

```
568 Перебор — for ( const FScalarParameterNameAndCurve& ScalarParameterNameAndCurve : ScalarParameterNamesAndCurves )
570   Вызывает ParameterNames.Add( ScalarParameterNameAndCurve.ParameterName )
572 Перебор — for ( const FVectorParameterNameAndCurves& VectorParameterNameAndCurves : VectorParameterNamesAndCurves )
574   Вызывает ParameterNames.Add( VectorParameterNameAndCurves.ParameterName )
576 Перебор — for ( const FColorParameterNameAndCurves& ColorParameterNameAndCurves : ColorParameterNamesAndCurves )
578   Вызывает ParameterNames.Add( ColorParameterNameAndCurves.ParameterName )
580 Перебор — for (const FTransformParameterNameAndCurves& TransformParameterNamesAndCurve : TransformParameterNamesAndCurves)
582   Вызывает ParameterNames.Add(TransformParameterNamesAndCurve.ParameterName)
```

<a id="sym-1477963"></a>

## UMovieSceneParameterSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 586 · function

```
void UMovieSceneParameterSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 586–710

```
588 Объявляет — using namespace UE::MovieScene;
590 Объявляет — IMovieSceneParameterSectionExtender* Extender = GetImplementingOuter<IMovieSceneParameterSectionExtender>();
591 Если (!ensureMsgf(Extender, TEXT("It is not valid for a UMovieSceneParameterSection to be used for importing entities outside of an outer chain that implements IMovieSceneParameterSectionExtender")))
593   Завершает вызов без значения
596 Объявляет — uint8 ParameterType = 0;
597 Объявляет — int32 EntityIndex = 0;
598 Вызывает DecodeEntityID(Params.EntityID, EntityIndex, ParameterType)
600 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
601 Объявляет — FMovieSceneTracksComponentTypes* TracksComponentTypes = FMovieSceneTracksComponentTypes::Get();
603 Объявляет — FGuid ObjectBindingID = Params.GetObjectBindingID();
605 Объявляет — TEntityBuilder<TAddConditional<FGuid>> BaseBuilder = FEntityBuilder() .AddConditional(BuiltInComponentTypes->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid());
608 Выбор ветви — switch (ParameterType)
610   Ветка 0
612     Объявляет — const FScalarParameterNameAndCurve& Scalar = ScalarParameterNamesAndCurves[EntityIndex];
614     Если (Scalar.ParameterCurve.HasAnyData())
616       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->ScalarParameterName, Scalar.ParameterName) .Add(BuiltInComponentTypes->FloatChannel[0], &Scalar.ParameterCurve) )
622     Выходит из ближайшего цикла или switch — break;
624   Ветка 1
626     Объявляет — const FBoolParameterNameAndCurve& Bool = BoolParameterNamesAndCurves[EntityIndex];
628     Если (Bool.ParameterCurve.HasAnyData())
630       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->BoolParameterName, Bool.ParameterName) .Add(BuiltInComponentTypes->BoolChannel, &Bool.ParameterCurve) )
636     Выходит из ближайшего цикла или switch — break;
638   Ветка 2
640     Объявляет — const FVector2DParameterNameAndCurves& Vector2D = Vector2DParameterNamesAndCurves[EntityIndex];
641     Если (Vector2D.XCurve.HasAnyData() || Vector2D.YCurve.HasAnyData())
643       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->Vector2DParameterName, Vector2D.ParameterName) .AddConditional(BuiltInComponentTypes->FloatChannel[0], &Vector2D.XCurve, Vector2D.XCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[1], &Vector2D.YCurve, Vector2D.YCurve.HasAnyData()) )
650     Выходит из ближайшего цикла или switch — break;
652   Ветка 3
654     Объявляет — const FVectorParameterNameAndCurves& Vector = VectorParameterNamesAndCurves[EntityIndex];
656     Если (Vector.XCurve.HasAnyData() || Vector.YCurve.HasAnyData() || Vector.ZCurve.HasAnyData())
658       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->VectorParameterName, Vector.ParameterName) .AddConditional(BuiltInComponentTypes->FloatChannel[0], &Vector.XCurve, Vector.XCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[1], &Vector.YCurve, Vector.YCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[2], &Vector.ZCurve, Vector.ZCurve.HasAnyData()) )
666     Выходит из ближайшего цикла или switch — break;
668   Ветка 4
670     Объявляет — const FColorParameterNameAndCurves& Color = ColorParameterNamesAndCurves[EntityIndex];
671     Если (Color.RedCurve.HasAnyData() || Color.GreenCurve.HasAnyData() || Color.BlueCurve.HasAnyData() || Color.AlphaCurve.HasAnyData())
673       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->ColorParameterName, Color.ParameterName) .AddConditional(BuiltInComponentTypes->FloatChannel[0], &Color.RedCurve, Color.RedCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[1], &Color.GreenCurve, Color.GreenCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[2], &Color.BlueCurve, Color.BlueCurve.HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[3], &Color.AlphaCurve, Color.AlphaCurve.HasAnyData()) )
682     Выходит из ближайшего цикла или switch — break;
684   Ветка 5
686     Объявляет — const FTransformParameterNameAndCurves& Transform = TransformParameterNamesAndCurves[EntityIndex];
687     Если (Transform.Translation[0].HasAnyData() || Transform.Translation[1].HasAnyData() || Transform.Translation[2].HasAnyData() || Transform.Rotation[0].HasAnyData() || Transform.Rotation[1].HasAnyData() || Transform.Rotation[2].HasAnyData() || Transform.Scale[0].HasAnyData() || Transform.Scale[1].HasAnyData() || Transform.Scale[2].HasAnyData())
691       Вызывает OutImportedEntity->AddBuilder( BaseBuilder .Add(TracksComponentTypes->TransformParameterName, Transform.ParameterName) .AddConditional(BuiltInComponentTypes->FloatChannel[0], &Transform.Translation[0], Transform.Translation[0].HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[1], &Transform.Translation[1], Transform.Translation[1].HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[2], &Transform.Translation[2], Transform.Translation[2].HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[3], &Transform.Rotation[0], Transform.Rotation[0].HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[4], &Transform.Rotation[1], Transform.Rotation[1].HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[5], &Transform.Rotation[2], Transform.Rotation[2].HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[6], &Transform.Scale[0], Transform.Scale[0].HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[7], &Transform.Scale[1], Transform.Scale[1].HasAnyData()) .AddConditional(BuiltInComponentTypes->FloatChannel[8], &Transform.Scale[2], Transform.Scale[2].HasAnyData()) )
705     Выходит из ближайшего цикла или switch — break;
709 Вызывает Extender->ExtendEntity(this, EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1477964"></a>

## UMovieSceneParameterSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 712 · function

```
bool UMovieSceneParameterSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 712–717

```
716 Возвращает true
```

<a id="sym-1477965"></a>

## UMovieSceneParameterSection::ExternalPopulateEvaluationField

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParameterSection.cpp, строка 719 · function

```
void UMovieSceneParameterSection::ExternalPopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 719–787

```
721 Объявляет — using namespace UE::MovieScene;
723 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
726 Объявляет — const int32 NumScalarID = ScalarParameterNamesAndCurves.Num();
727 Объявляет — const int32 NumBoolID = BoolParameterNamesAndCurves.Num();
728 Объявляет — const int32 NumVector2DID = Vector2DParameterNamesAndCurves.Num();
729 Объявляет — const int32 NumVectorID = VectorParameterNamesAndCurves.Num();
730 Объявляет — const int32 NumColorID = ColorParameterNamesAndCurves.Num();
731 Объявляет — const int32 NumTransformID = TransformParameterNamesAndCurves.Num();
733 Цикл — for (int32 Index = 0; Index < NumScalarID; ++Index)
735   Если (ScalarParameterNamesAndCurves[Index].ParameterCurve.HasAnyData())
737     Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 0));
738     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
741 Цикл — for (int32 Index = 0; Index < NumBoolID; ++Index)
743   Если (BoolParameterNamesAndCurves[Index].ParameterCurve.HasAnyData())
745     Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 1));
746     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
749 Цикл — for (int32 Index = 0; Index < NumVector2DID; ++Index)
751   Объявляет — const FVector2DParameterNameAndCurves& Vector2D = Vector2DParameterNamesAndCurves[Index];
752   Если (Vector2D.XCurve.HasAnyData() || Vector2D.YCurve.HasAnyData())
754     Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 2));
755     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
758 Цикл — for (int32 Index = 0; Index < NumVectorID; ++Index)
760   Объявляет — const FVectorParameterNameAndCurves& Vector = VectorParameterNamesAndCurves[Index];
761   Если (Vector.XCurve.HasAnyData() || Vector.YCurve.HasAnyData() || Vector.ZCurve.HasAnyData())
763     Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 3));
764     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
767 Цикл — for (int32 Index = 0; Index < NumColorID; ++Index)
769   Объявляет — const FColorParameterNameAndCurves& Color = ColorParameterNamesAndCurves[Index];
770   Если (Color.RedCurve.HasAnyData() || Color.GreenCurve.HasAnyData() || Color.BlueCurve.HasAnyData() || Color.AlphaCurve.HasAnyData())
772     Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 4));
773     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
776 Цикл — for (int32 Index = 0; Index < NumTransformID; ++Index)
778   Объявляет — const FTransformParameterNameAndCurves& Transform = TransformParameterNamesAndCurves[Index];
779   Если (Transform.Translation[0].HasAnyData() || Transform.Translation[1].HasAnyData() || Transform.Translation[2].HasAnyData() || Transform.Rotation[0].HasAnyData() || Transform.Rotation[1].HasAnyData() || Transform.Rotation[2].HasAnyData() || Transform.Scale[0].HasAnyData() || Transform.Scale[1].HasAnyData() || Transform.Scale[2].HasAnyData())
783     Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, EncodeEntityID(Index, 5));
784     Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
```

<a id="sym-1477966"></a>

## FMovieSceneParticleChannel::FMovieSceneParticleChannel

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParticleSection.cpp, строка 10 · function

```
FMovieSceneParticleChannel::FMovieSceneParticleChannel()
```

AST · строки 10–13

```
12 Вызывает SetEnum(StaticEnum<EParticleKey>())
```

<a id="sym-1477967"></a>

## UMovieSceneParticleSection::UMovieSceneParticleSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneParticleSection.cpp, строка 15 · function

```
UMovieSceneParticleSection::UMovieSceneParticleSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–40

```
16 Инициализирует — : Super( ObjectInitializer )
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в bIsInfinite_DEPRECATED значение true
22 Вызывает SetRange(TRange<FFrameNumber>::All())
24 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToRestoreState ? EMovieSceneCompletionMode::KeepState : GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
31 Ветка препроцессора — #if WITH_EDITOR
33   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ParticleKeys, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<uint8>())
35   Ветка препроцессора — #else
37     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(ParticleKeys)
```

<a id="sym-1477968"></a>

## UMovieScenePrimitiveMaterialSection::UMovieScenePrimitiveMaterialSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScenePrimitiveMaterialSection.cpp, строка 19 · function

```
UMovieScenePrimitiveMaterialSection::UMovieScenePrimitiveMaterialSection(const FObjectInitializer & ObjInit)
```

AST · строки 19–33

```
20 Инициализирует — : Super(ObjInit)
22 Записывает в bSupportsInfiniteRange значение true
23 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
24 Вызывает SetRange(TRange<FFrameNumber>::All())
26 Вызывает MaterialChannel.SetPropertyClass(UMaterialInterface::StaticClass())
28 Ветка препроцессора — #if WITH_EDITOR
29   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MaterialChannel, FMovieSceneChannelMetaData(), TMovieSceneExternalValue<UObject*>::Make())
30   Ветка препроцессора — #else
31     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MaterialChannel)
```

<a id="sym-1477969"></a>

## UMovieScenePrimitiveMaterialSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScenePrimitiveMaterialSection.cpp, строка 35 · function

```
bool UMovieScenePrimitiveMaterialSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 35–90

```
37 Объявляет — using namespace UE::MovieScene;
39 Объявляет — TMovieSceneChannelData<const FMovieSceneObjectPathChannelKeyValue> ChannelData = MaterialChannel.GetData();
41 Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
42 Объявляет — TArrayView<const FMovieSceneObjectPathChannelKeyValue> Values = ChannelData.GetValues();
44 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
46 Если (Times.Num() == 0)
48   Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, PrimitiveMaterialParameterSectionDefaultValueID);
49   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
50   Возвращает true
54 Объявляет — TRangeBound<FFrameNumber> StartBound = EffectiveRange.GetLowerBound();
57 Объявляет — int32 ValueIndex = FMath::Min(StartBound.IsOpen() ? 0 : Algo::UpperBound(Times, UE::MovieScene::DiscreteInclusiveLower(StartBound)), Times.Num()-1);
58 Если (!Times.IsValidIndex(ValueIndex))
60   Возвращает true
63 Объявляет — int32 LastEntityIndex = OutFieldBuilder->FindOrAddEntity(this, ValueIndex);
65 Цикл — for ( ; ValueIndex < Times.Num(); ++ValueIndex)
67   Если (!EffectiveRange.Contains(Times[ValueIndex]))
69     Выходит из ближайшего цикла или switch — break;
73   Объявляет — TRange<FFrameNumber> Range(StartBound, TRangeBound<FFrameNumber>::Exclusive(Times[ValueIndex]));
74   Если (!Range.IsEmpty())
76     Вызывает OutFieldBuilder->AddPersistentEntity(Range, LastEntityIndex, MetaDataIndex)
78     Записывает в StartBound значение TRangeBound<FFrameNumber>::Inclusive(Times[ValueIndex])
79     Записывает в LastEntityIndex значение OutFieldBuilder->FindOrAddEntity(this, ValueIndex)
83 Объявляет — TRange<FFrameNumber> TailRange(StartBound, EffectiveRange.GetUpperBound());
84 Если (!TailRange.IsEmpty())
86   Вызывает OutFieldBuilder->AddPersistentEntity(TailRange, LastEntityIndex, MetaDataIndex)
89 Возвращает true
```

<a id="sym-1477970"></a>

## UMovieScenePrimitiveMaterialSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieScenePrimitiveMaterialSection.cpp, строка 92 · function

```
void UMovieScenePrimitiveMaterialSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * Linker,const FEntityImportParams & ImportParams,FImportedEntity * OutImportedEntity)
```

AST · строки 92–125

```
94 Объявляет — using namespace UE::MovieScene;
96 Объявляет — UMovieScenePrimitiveMaterialTrack* Track = GetTypedOuter<UMovieScenePrimitiveMaterialTrack>();
97 Вызывает check(Track)
99 Объявляет — const FComponentMaterialInfo& MaterialInfo = Track->GetMaterialInfo();
101 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
102 Объявляет — FMovieSceneTracksComponentTypes* TracksComponentTypes = FMovieSceneTracksComponentTypes::Get();
104 Объявляет — FMovieSceneObjectPathChannelKeyValue ValueToImport;
106 Если (ImportParams.EntityID == PrimitiveMaterialParameterSectionDefaultValueID)
109   Записывает в ValueToImport значение MaterialChannel.GetDefault()
111 Иначе
113   Объявляет — const int32 ChannelValueIndex = static_cast<int32>(ImportParams.EntityID);
114   Записывает в ValueToImport значение MaterialChannel.GetData().GetValues()[ChannelValueIndex]
117 Объявляет — FGuid ObjectBindingID = ImportParams.GetObjectBindingID();
119 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(BuiltInComponentTypes->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .Add(BuiltInComponentTypes->ObjectResult, FObjectComponent::Strong(ValueToImport.Get())) .Add(TracksComponentTypes->ComponentMaterialInfo, MaterialInfo) )
```

<a id="sym-1477971"></a>

## FRotatorSectionEditorData::FRotatorSectionEditorData

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneRotatorSection.cpp, строка 14 · function

```
FRotatorSectionEditorData::FRotatorSectionEditorData()
```

AST · строки 14–36

```
16 Вызывает MetaData[0].SetIdentifiers(TEXT("Rotation.Y"), FCommonChannelData::ChannelY)
17 Записывает в MetaData[0].SubPropertyPath значение TEXT("Pitch")
18 Записывает в MetaData[0].SortOrder значение 1
19 Записывает в MetaData[0].Color значение FCommonChannelData::GreenChannelColor
20 Записывает в MetaData[0].bCanCollapseToTrack значение false
21 Записывает в ExternalValues[0].OnGetExternalValue значение ExtractChannelY
23 Вызывает MetaData[1].SetIdentifiers(TEXT("Rotation.Z"), FCommonChannelData::ChannelZ)
24 Записывает в MetaData[1].SubPropertyPath значение TEXT("Yaw")
25 Записывает в MetaData[1].SortOrder значение 2
26 Записывает в MetaData[1].Color значение FCommonChannelData::BlueChannelColor
27 Записывает в MetaData[1].bCanCollapseToTrack значение false
28 Записывает в ExternalValues[1].OnGetExternalValue значение ExtractChannelZ
30 Вызывает MetaData[2].SetIdentifiers(TEXT("Rotation.X"), FCommonChannelData::ChannelX)
31 Записывает в MetaData[2].SubPropertyPath значение TEXT("Roll")
32 Записывает в MetaData[2].SortOrder значение 0
33 Записывает в MetaData[2].Color значение FCommonChannelData::RedChannelColor
34 Записывает в MetaData[2].bCanCollapseToTrack значение false
35 Записывает в ExternalValues[2].OnGetExternalValue значение ExtractChannelX
```

<a id="sym-1477972"></a>

## FRotatorSectionEditorData::GetPropertyValue

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneRotatorSection.cpp, строка 38 · function

```
FRotator FRotatorSectionEditorData::GetPropertyValue(const UObject & InObject,FTrackInstancePropertyBindings & InBindings)
```

AST · строки 38–49

```
40 Если (const UStruct* RotatorStruct = InBindings.GetPropertyStruct(InObject))
42   Если (RotatorStruct->GetFName() == NAME_Rotator)
44     Возвращает InBindings.GetCurrentValue<FRotator>(InObject)
48 Возвращает FRotator::ZeroRotator
```

<a id="sym-1477973"></a>

## FRotatorSectionEditorData::ExtractChannelX

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneRotatorSection.cpp, строка 51 · function

```
TOptional<double> FRotatorSectionEditorData::ExtractChannelX(UObject & InObject,FTrackInstancePropertyBindings * InBindings)
```

AST · строки 51–54

```
53 Возвращает InBindings ? GetPropertyValue(InObject, *InBindings).Roll : TOptional<double>()
```

<a id="sym-1477974"></a>

## FRotatorSectionEditorData::ExtractChannelY

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneRotatorSection.cpp, строка 56 · function

```
TOptional<double> FRotatorSectionEditorData::ExtractChannelY(UObject & InObject,FTrackInstancePropertyBindings * InBindings)
```

AST · строки 56–59

```
58 Возвращает InBindings ? GetPropertyValue(InObject, *InBindings).Pitch : TOptional<double>()
```

<a id="sym-1477975"></a>

## FRotatorSectionEditorData::ExtractChannelZ

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneRotatorSection.cpp, строка 61 · function

```
TOptional<double> FRotatorSectionEditorData::ExtractChannelZ(UObject & InObject,FTrackInstancePropertyBindings * InBindings)
```

AST · строки 61–64

```
63 Возвращает InBindings ? GetPropertyValue(InObject, *InBindings).Yaw : TOptional<double>()
```

<a id="sym-1477976"></a>

## UMovieSceneRotatorSection::UMovieSceneRotatorSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneRotatorSection.cpp, строка 71 · function

```
UMovieSceneRotatorSection::UMovieSceneRotatorSection(const FObjectInitializer & InObjectInitializer)
```

AST · строки 71–96

```
72 Инициализирует — : Super(InObjectInitializer)
74 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::ProjectDefault)
75 Записывает в bSupportsInfiniteRange значение true
76 Записывает в BlendType значение EMovieSceneBlendType::Absolute
78 Вызывает Rotation[0].SetDefault(0.f)
79 Вызывает Rotation[1].SetDefault(0.f)
80 Вызывает Rotation[2].SetDefault(0.f)
82 Объявляет — FMovieSceneChannelProxyData Channels;
84 Ветка препроцессора — #if WITH_EDITOR
85   Объявляет — static FRotatorSectionEditorData EditorData;
86   Вызывает Channels.Add(Rotation[0], EditorData.MetaData[0], EditorData.ExternalValues[0])
87   Вызывает Channels.Add(Rotation[1], EditorData.MetaData[1], EditorData.ExternalValues[1])
88   Вызывает Channels.Add(Rotation[2], EditorData.MetaData[2], EditorData.ExternalValues[2])
89   Ветка препроцессора — #else
90     Вызывает Channels.Add(Rotation[0])
91     Вызывает Channels.Add(Rotation[1])
92     Вызывает Channels.Add(Rotation[2])
95 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-1477977"></a>

## UMovieSceneRotatorSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneRotatorSection.cpp, строка 98 · function

```
bool UMovieSceneRotatorSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & InEffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 98–102

```
100 Вызывает FMovieScenePropertyTrackEntityImportHelper::PopulateEvaluationField(*this, InEffectiveRange, InMetaData, OutFieldBuilder)
101 Возвращает true
```

<a id="sym-1477978"></a>

## UMovieSceneRotatorSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneRotatorSection.cpp, строка 104 · function

```
void UMovieSceneRotatorSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * InEntityLinker,const FEntityImportParams & InParams,FImportedEntity * OutImportedEntity)
```

AST · строки 104–121

```
106 Если (!Rotation[0].HasAnyData() && !Rotation[1].HasAnyData() && !Rotation[2].HasAnyData())
108   Завершает вызов без значения
111 Объявляет — using namespace UE::MovieScene;
113 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
114 Объявляет — const FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
116 Вызывает FPropertyTrackEntityImportHelper(TracksComponents->Rotator) .AddConditional(BuiltInComponents->DoubleChannel[0], &Rotation[0], Rotation[0].HasAnyData()) .AddConditional(BuiltInComponents->DoubleChannel[1], &Rotation[1], Rotation[1].HasAnyData()) .AddConditional(BuiltInComponents->DoubleChannel[2], &Rotation[2], Rotation[2].HasAnyData()) .Commit(this, InParams, OutImportedEntity)
```

<a id="sym-1477979"></a>

## FMovieSceneSkeletalAnimationParams::FMovieSceneSkeletalAnimationParams

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 40 · function

```
FMovieSceneSkeletalAnimationParams::FMovieSceneSkeletalAnimationParams()
```

AST · строки 40–54

```
42 Записывает в Animation значение nullptr
43 Записывает в MirrorDataTable значение nullptr
44 Записывает в StartOffset_DEPRECATED значение SkeletalDeprecatedMagicNumber
45 Записывает в EndOffset_DEPRECATED значение SkeletalDeprecatedMagicNumber
46 Записывает в PlayRate значение 1.f
47 Записывает в bReverse значение false
48 Записывает в SlotName значение DefaultSlotName
49 Вызывает Weight.SetDefault(1.f)
50 Записывает в bSkipAnimNotifiers значение false
51 Записывает в bForceCustomMode значение false
52 Записывает в SwapRootBone значение ESwapRootBone::SwapRootBone_None
53 Записывает в bLinearPlaybackWhenScaled значение false
```

<a id="sym-1477980"></a>

## FMovieSceneSkeletalAnimationParams::MakeTransform

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 56 · function

```
FMovieSceneSequenceTransform FMovieSceneSkeletalAnimationParams::MakeTransform(const FFrameRate & OuterFrameRate,const TRange<FFrameNumber> & OuterRange,UAnimSequenceBase * OverrideSequence,bool bClampToOuterRange,bool bForceLoop) const
```

AST · строки 56–86

```
58 Если (!OverrideSequence)
60   Записывает в OverrideSequence значение Animation
63 Если (!OverrideSequence)
65   Возвращает FMovieSceneSequenceTransform()
68 Объявляет — const double SequenceLength = OverrideSequence->GetPlayLength();
69 Объявляет — const FFrameTime AnimationLength = SequenceLength * OuterFrameRate;
70 Объявляет — const int32 LengthInFrames = AnimationLength.FrameNumber.Value + (int)(AnimationLength.GetSubFrame() + 0.5f) + 1;
72 Объявляет — const bool bLooping = bForceLoop || ((UE::MovieScene::DiscreteSize(OuterRange) + FirstLoopStartFrameOffset + StartFrameOffset + EndFrameOffset) > LengthInFrames);
74 Объявляет — FMovieSceneSectionTimingParametersSeconds TimingParams = { PlayRate.ShallowCopy(), StartFrameOffset / OuterFrameRate, EndFrameOffset / OuterFrameRate, FirstLoopStartFrameOffset / OuterFrameRate, bLooping, !bLooping, bReverse, bClampToOuterRange };
85 Возвращает TimingParams.MakeTransform(OuterFrameRate, OuterRange, SequenceLength, OverrideSequence->RateScale)
```

<a id="sym-1477981"></a>

## FMovieSceneSkeletalAnimationParams::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 88 · function

```
double FMovieSceneSkeletalAnimationParams::MapTimeToAnimation(const UMovieSceneSection * InSection,FFrameTime InPosition,FFrameRate InTickResolution,UAnimSequenceBase * OverrideSequence) const
```

AST · строки 88–93

```
90 Объявляет — const FFrameNumber SectionStartTime = InSection->GetInclusiveStartFrame();
91 Объявляет — const FFrameNumber SectionEndTime = InSection->GetExclusiveEndFrame();
92 Возвращает MapTimeToAnimation(SectionStartTime, SectionEndTime, InPosition, InTickResolution, OverrideSequence)
```

<a id="sym-1477982"></a>

## FMovieSceneSkeletalAnimationParams::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 95 · function

```
double FMovieSceneSkeletalAnimationParams::MapTimeToAnimation(FFrameNumber InSectionStartTime,FFrameNumber InSectionEndTime,FFrameTime InPosition,FFrameRate InTickResolution,UAnimSequenceBase * OverrideSequence) const
```

AST · строки 95–98

```
97 Возвращает MakeTransform(InTickResolution, TRange<FFrameNumber>(InSectionStartTime, InSectionEndTime), OverrideSequence).TransformTime(InPosition).AsDecimal()
```

<a id="sym-1477983"></a>

## UMovieSceneSkeletalAnimationSection::UMovieSceneSkeletalAnimationSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 100 · function

```
UMovieSceneSkeletalAnimationSection::UMovieSceneSkeletalAnimationSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 100–133

```
101 Инициализирует — : Super( ObjectInitializer )
103 Записывает в AnimSequence_DEPRECATED значение nullptr
104 Записывает в Animation_DEPRECATED значение nullptr
105 Записывает в StartOffset_DEPRECATED значение 0.f
106 Записывает в EndOffset_DEPRECATED значение 0.f
107 Записывает в PlayRate_DEPRECATED значение 1.f
108 Записывает в bReverse_DEPRECATED значение false
109 Записывает в SlotName_DEPRECATED значение DefaultSlotName
110 Ветка препроцессора — #if WITH_EDITORONLY_DATA
111   Записывает в bShowSkeleton значение false
114 Записывает в BlendType значение EMovieSceneBlendType::Absolute
115 Вызывает EvalOptions.EnableAndSetCompletionMode (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
120 Записывает в StartLocationOffset значение FVector::ZeroVector
121 Записывает в StartRotationOffset значение FRotator::ZeroRotator
122 Записывает в bMatchWithPrevious значение true
123 Записывает в MatchedBoneName значение NAME_None
124 Записывает в MatchedLocationOffset значение FVector::ZeroVector
125 Записывает в MatchedRotationOffset значение FRotator::ZeroRotator
127 Записывает в bMatchTranslation значение true
128 Записывает в bMatchRotationYaw значение true
129 Записывает в bMatchRotationRoll значение false
130 Записывает в bMatchRotationPitch значение false
131 Записывает в bMatchIncludeZHeight значение false
132 Записывает в bDebugForceTickPose значение false
```

<a id="sym-1477984"></a>

## UMovieSceneSkeletalAnimationSection::GetAnimation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 135 · function

```
UAnimSequenceBase * UMovieSceneSkeletalAnimationSection::GetAnimation() const
```

AST · строки 135–138

```
137 Возвращает Params.Animation
```

<a id="sym-1477985"></a>

## UMovieSceneSkeletalAnimationSection::GetPlaybackAnimation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 141 · function

```
UAnimSequenceBase * UMovieSceneSkeletalAnimationSection::GetPlaybackAnimation() const
```

Возвращает результат UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset с аргументами Params.Animation, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(Params.Animation, this)
```

<a id="sym-1477986"></a>

## UMovieSceneSkeletalAnimationSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 147 · function

```
EMovieSceneChannelProxyType UMovieSceneSkeletalAnimationSection::CacheChannelProxy()
```

AST · строки 147–186

```
149 Объявляет — FMovieSceneChannelProxyData Channels;
151 Если (Params.PlayRate.GetType() == EMovieSceneTimeWarpType::Custom)
153   Объявляет — UMovieSceneTimeWarpGetter* Custom = Params.PlayRate.AsCustom();
154   Если (Custom)
156     Вызывает Custom->PopulateChannelProxy(Channels, UMovieSceneTimeWarpGetter::EAllowTopLevelChannels::No)
160 Перебор — for (UObject* Decoration : GetDecorations())
162   Если (IMovieSceneChannelDecoration* ChannelDecoration = Cast<IMovieSceneChannelDecoration>(Decoration))
165     Вызывает ChannelDecoration->PopulateChannelProxy(Channels)
171 Ветка препроцессора — #if WITH_EDITOR
173   Объявляет — static FMovieSceneChannelMetaData MetaData("Weight", LOCTEXT("WeightChannelName", "Weight"));
174   Записывает в MetaData.bCanCollapseToTrack значение false
176   Вызывает Channels.Add(Params.Weight, MetaData, TMovieSceneExternalValue<float>())
178   Ветка препроцессора — #else
180     Вызывает Channels.Add(Params.Weight)
184 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
185 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-1477987"></a>

## UMovieSceneSkeletalAnimationSection::DeleteChannels

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 188 · function

```
void UMovieSceneSkeletalAnimationSection::DeleteChannels(TArrayView<const FName> ChannelNames)
```

AST · строки 188–207

```
190 Объявляет — bool bDeletedAny = false;
192 Если (Params.PlayRate.GetType() == EMovieSceneTimeWarpType::Custom && TryModify())
194   Если (UMovieSceneTimeWarpGetter* Getter = Params.PlayRate.AsCustom())
196     Перебор — for (FName ChannelName : ChannelNames)
198       Обновляет bDeletedAny операцией |= с Getter->DeleteChannel(Params.PlayRate, ChannelName)
203 Если (bDeletedAny)
205   Записывает в ChannelProxy значение nullptr
```

<a id="sym-1477988"></a>

## UMovieSceneSkeletalAnimationSection::GetOffsetTime

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 209 · function

```
TOptional<FFrameTime> UMovieSceneSkeletalAnimationSection::GetOffsetTime() const
```

AST · строки 209–212

```
211 Возвращает TOptional<FFrameTime>(Params.FirstLoopStartFrameOffset)
```

<a id="sym-1477989"></a>

## UMovieSceneSkeletalAnimationSection::MigrateFrameTimes

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 214 · function

```
void UMovieSceneSkeletalAnimationSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

AST · строки 214–232

```
216 Если (Params.StartFrameOffset.Value > 0)
218   Объявляет — FFrameNumber NewStartFrameOffset = ConvertFrameTime(FFrameTime(Params.StartFrameOffset), SourceRate, DestinationRate).FloorToFrame();
219   Записывает в Params.StartFrameOffset значение NewStartFrameOffset
222 Если (Params.EndFrameOffset.Value > 0)
224   Объявляет — FFrameNumber NewEndFrameOffset = ConvertFrameTime(FFrameTime(Params.EndFrameOffset), SourceRate, DestinationRate).FloorToFrame();
225   Записывает в Params.EndFrameOffset значение NewEndFrameOffset
227 Если (Params.FirstLoopStartFrameOffset.Value > 0)
229   Объявляет — FFrameNumber NewFirstLoopStartFrameOffset = ConvertFrameTime(FFrameTime(Params.FirstLoopStartFrameOffset), SourceRate, DestinationRate).FloorToFrame();
230   Записывает в Params.FirstLoopStartFrameOffset значение NewFirstLoopStartFrameOffset
```

<a id="sym-1477990"></a>

## UMovieSceneSkeletalAnimationSection::Serialize

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 234 · function

```
void UMovieSceneSkeletalAnimationSection::Serialize(FArchive & Ar)
```

AST · строки 234–238

```
236 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
237 Вызывает Super::Serialize(Ar)
```

<a id="sym-1477991"></a>

## UMovieSceneSkeletalAnimationSection::PostLoad

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 240 · function

```
void UMovieSceneSkeletalAnimationSection::PostLoad()
```

AST · строки 240–333

```
242 Если (AnimSequence_DEPRECATED)
244   Записывает в Params.Animation значение AnimSequence_DEPRECATED
247 Если (Animation_DEPRECATED != nullptr)
249   Записывает в Params.Animation значение Animation_DEPRECATED
252 Если (StartOffset_DEPRECATED != 0.f)
254   Записывает в Params.StartOffset_DEPRECATED значение StartOffset_DEPRECATED
257 Если (EndOffset_DEPRECATED != 0.f)
259   Записывает в Params.EndOffset_DEPRECATED значение EndOffset_DEPRECATED
262 Если (PlayRate_DEPRECATED != 1.f)
264   Записывает в Params.PlayRate значение PlayRate_DEPRECATED
267 Если (bReverse_DEPRECATED != false)
269   Записывает в Params.bReverse значение bReverse_DEPRECATED
272 Если (SlotName_DEPRECATED != DefaultSlotName)
274   Записывает в Params.SlotName значение SlotName_DEPRECATED
277 Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
279 Если (MovieScene)
281   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
282   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
284   Если (Params.StartOffset_DEPRECATED != SkeletalDeprecatedMagicNumber)
286     Записывает в Params.StartFrameOffset значение ConvertFrameTime(FFrameTime::FromDecimal(DisplayRate.AsDecimal() * Params.StartOffset_DEPRECATED), DisplayRate, TickResolution).FrameNumber
288     Записывает в Params.StartOffset_DEPRECATED значение SkeletalDeprecatedMagicNumber
291   Если (Params.EndOffset_DEPRECATED != SkeletalDeprecatedMagicNumber)
293     Записывает в Params.EndFrameOffset значение ConvertFrameTime(FFrameTime::FromDecimal(DisplayRate.AsDecimal() * Params.EndOffset_DEPRECATED), DisplayRate, TickResolution).FrameNumber
295     Записывает в Params.EndOffset_DEPRECATED значение SkeletalDeprecatedMagicNumber
300 Если (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::ConvertEnableRootMotionToForceRootLock)
302   Объявляет — UAnimSequence* AnimSeq = Cast<UAnimSequence>(Params.Animation);
303   Если (AnimSeq && AnimSeq->bEnableRootMotion && !AnimSeq->bForceRootLock)
310     Записывает в AnimSeq->bForceRootLock значение true
311     Вызывает AnimSeq->MarkPackageDirty()
313     Ветка препроцессора — #if WITH_EDITOR
314       Если (!IsRunningGame())
316         Объявляет — static FName NAME_LoadErrors("LoadErrors");
317         Объявляет — FMessageLog LoadErrors(NAME_LoadErrors);
319         Объявляет — TSharedRef<FTokenizedMessage> Message = LoadErrors.Warning();
320         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("RootMotionFixUp1", "The Animation ")))
321         Вызывает Message->AddToken(FAssetNameToken::Create(AnimSeq->GetPathName(), FText::FromString(GetNameSafe(AnimSeq))))
322         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("RootMotionFixUp2", "will be set to ForceRootLock on. Please save the animation if you want to keep this change.")))
323         Вызывает Message->SetSeverity(EMessageSeverity::Warning)
324         Вызывает LoadErrors.Notify()
328     Вызывает UE_LOGF(LogMovieScene, Warning, "%ls Animation has set ForceRootLock to be used in Sequencer. If this animation is used in anywhere else using root motion, that will cause conflict.", *AnimSeq->GetName())
332 Вызывает Super::PostLoad()
```

<a id="sym-1477992"></a>

## UMovieSceneSkeletalAnimationSection::GetAutoSizeRange

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 335 · function

```
TOptional<TRange<FFrameNumber>> UMovieSceneSkeletalAnimationSection::GetAutoSizeRange() const
```

AST · строки 335–356

```
337 Если (UMovieScene* MovieScene = GetTypedOuter<UMovieScene>())
339   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
340   Объявляет — FMovieSceneInverseSequenceTransform InnerToOuterTransform = Params.MakeTransform(TickResolution, GetRange()).Inverse();
342   Объявляет — FFrameTime AnimationLength = Params.GetSequenceLength() * TickResolution;
343   Объявляет — int32 IFrameNumber = AnimationLength.FrameNumber.Value + static_cast<int32>(AnimationLength.GetSubFrame() + 0.5f) + 1;
345   Объявляет — FFrameTime InnerStartTime = Params.StartFrameOffset + Params.FirstLoopStartFrameOffset;
346   Объявляет — FFrameTime InnerEndTime = IFrameNumber - Params.EndFrameOffset;
348   Объявляет — TOptional<FFrameTime> OuterStartTime = InnerToOuterTransform.TryTransformTime(InnerStartTime);
349   Объявляет — TOptional<FFrameTime> OuterEndTime = InnerToOuterTransform.TryTransformTime(InnerEndTime);
350   Если (OuterStartTime.IsSet() && OuterEndTime.IsSet())
352     Возвращает TRange<FFrameNumber>(GetInclusiveStartFrame(), GetInclusiveStartFrame() + (OuterEndTime.GetValue() - OuterStartTime.GetValue()).FrameNumber)
355 Возвращает TOptional<TRange<FFrameNumber>>()
```

<a id="sym-1477993"></a>

## UMovieSceneSkeletalAnimationSection::TrimSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 358 · function

```
void UMovieSceneSkeletalAnimationSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

AST · строки 358–375

```
360 Вызывает SetFlags(RF_Transactional)
362 Если (TryModify())
364   Если (bTrimLeft)
366     Объявляет — FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
367     Объявляет — FMovieSceneSequenceTransform OuterToInnerTransform = Params.MakeTransform(FrameRate, GetRange());
369     Объявляет — FFrameTime AnimationTimeInSeconds = OuterToInnerTransform.TransformTime(TrimTime.Time);
370     Записывает в Params.FirstLoopStartFrameOffset значение (AnimationTimeInSeconds.AsDecimal() * FrameRate).FrameNumber
373   Вызывает Super::TrimSection(TrimTime, bTrimLeft, bDeleteKeys)
```

<a id="sym-1477994"></a>

## UMovieSceneSkeletalAnimationSection::SplitSection

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 377 · function

```
UMovieSceneSection * UMovieSceneSkeletalAnimationSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

AST · строки 377–439

```
380 Ветка препроцессора — #if WITH_EDITOR
382   Объявляет — TOptional<FTransform> RootTransform;
383   Объявляет — FName BoneName;
384   Объявляет — UMovieSceneCommonAnimationTrack* Track = GetTypedOuter<UMovieSceneCommonAnimationTrack>();
386   Если (Track)
388     Объявляет — int32 BoneIndex = SetBoneIndexForRootMotionCalculations(Track->bBlendFirstChildOfRoot);
389     Объявляет — FMovieSceneSkeletalAnimRootMotionTrackParams* RootMotionParams = GetRootMotionParams();
390     Если (RootMotionParams->bHaveRootMotion)
392       Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(Params.Animation); AnimSequence && AnimSequence->GetSkeleton())
394         Объявляет — const FReferenceSkeleton& RefSkeleton = AnimSequence->GetSkeleton()->GetReferenceSkeleton();
395         Записывает в RootTransform значение Track->GetRootMotion(SplitTime.Time)
396         Если (RootTransform.IsSet())
398           Записывает в BoneName значение RefSkeleton.GetBoneName(BoneIndex)
406 Объявляет — const FFrameNumber InitialFirstLoopStartFrameOffset = Params.FirstLoopStartFrameOffset;
408 Объявляет — FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
409 Объявляет — FMovieSceneSequenceTransform OuterToInnerTransform = Params.MakeTransform(FrameRate, GetRange());
411 Объявляет — FFrameTime AnimationTimeInSeconds = OuterToInnerTransform.TransformTime(SplitTime.Time);
412 Объявляет — const FFrameNumber NewOffset = (AnimationTimeInSeconds.AsDecimal() * FrameRate).FrameNumber;
414 Объявляет — UMovieSceneSkeletalAnimationSection* NewSection = Cast<UMovieSceneSkeletalAnimationSection>(Super::SplitSection(SplitTime, bDeleteKeys));
415 Если (NewSection != nullptr)
417   Записывает в NewSection->Params.FirstLoopStartFrameOffset значение NewOffset
419   Ветка препроцессора — #if WITH_EDITOR
421     Если (RootTransform.IsSet())
423       Записывает в NewSection->bMatchTranslation значение NewSection->bMatchIncludeZHeight = true
424       Записывает в NewSection->bMatchRotationYaw значение NewSection->bMatchRotationPitch = NewSection->bMatchRotationRoll = true
425       Записывает в NewSection->bMatchWithPrevious значение true
426       Записывает в NewSection->MatchedLocationOffset значение FVector(0.0, 0.0, 0.0)
427       Записывает в NewSection->MatchedRotationOffset значение FRotator(0.0, 0.0, 0.0)
428       Если (NewSection->GetRootMotionParams())
430         Записывает в NewSection->GetRootMotionParams()->bRootMotionsDirty значение true
437 Записывает в Params.FirstLoopStartFrameOffset значение InitialFirstLoopStartFrameOffset
438 Возвращает NewSection
```

<a id="sym-1477995"></a>

## UMovieSceneSkeletalAnimationSection::GetSnapTimes

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 442 · function

```
void UMovieSceneSkeletalAnimationSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

AST · строки 442–476

```
444 Объявляет — using namespace UE::MovieScene;
446 Вызывает Super::GetSnapTimes(OutSnapTimes, bGetSectionBorders)
448 Объявляет — const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
449 Объявляет — const FFrameNumber StartFrame = GetInclusiveStartFrame();
450 Объявляет — const FFrameNumber EndFrame = GetExclusiveEndFrame();
452 Если (!MovieScene)
454   Завершает вызов без значения
457 Объявляет — auto VisitBoundary = [&OutSnapTimes](FFrameTime InTime) { OutSnapTimes.Add(InTime.RoundToFrame()); return true; };
463 Объявляет — FMovieSceneSequenceTransform OuterToInnerTransform = Params.MakeTransform(MovieScene->GetTickResolution(), GetRange());
465 Если (!OuterToInnerTransform.ExtractBoundariesWithinRange(StartFrame, EndFrame, VisitBoundary))
467   Объявляет — FMovieSceneInverseSequenceTransform InnerToOuterTransform = OuterToInnerTransform.Inverse();
469   Объявляет — TOptional<FFrameTime> AnimEnd = InnerToOuterTransform.TryTransformTime(FFrameTime::FromDecimal(Params.GetSequenceLength()));
471   Если (AnimEnd && AnimEnd.GetValue() < EndFrame)
473     Вызывает VisitBoundary(AnimEnd.GetValue())
```

<a id="sym-1477996"></a>

## UMovieSceneSkeletalAnimationSection::GetSnapTimes::__anon4c68d8470202

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 458 · function

```
UMovieSceneSkeletalAnimationSection::GetSnapTimes::__anon4c68d8470202(FFrameTime InTime)
```

Лямбда AST · строки 458–461

```
457 Захват лямбды — [&OutSnapTimes]
459 Вызывает OutSnapTimes.Add(InTime.RoundToFrame())
460 Возвращает true
```

<a id="sym-1477997"></a>

## UMovieSceneSkeletalAnimationSection::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 478 · function

```
double UMovieSceneSkeletalAnimationSection::MapTimeToAnimation(FFrameTime InPosition,FFrameRate InTickResolution) const
```

Возвращает результат Params.MapTimeToAnimation с аргументами this, InPosition, InTickResolution. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает Params.MapTimeToAnimation(this, InPosition, InTickResolution)
```

<a id="sym-1477998"></a>

## UMovieSceneSkeletalAnimationSection::GetTotalWeightValue

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 483 · function

```
float UMovieSceneSkeletalAnimationSection::GetTotalWeightValue(FFrameTime InTime) const
```

AST · строки 483–488

```
485 Объявляет — float ManualWeight = 1.f;
486 Вызывает Params.Weight.Evaluate(InTime, ManualWeight)
487 Возвращает ManualWeight * EvaluateEasing(InTime)
```

<a id="sym-1477999"></a>

## UMovieSceneSkeletalAnimationSection::SetRange

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 490 · function

```
void UMovieSceneSkeletalAnimationSection::SetRange(const TRange<FFrameNumber> & NewRange)
```

AST · строки 490–497

```
492 Вызывает UMovieSceneSection::SetRange(NewRange)
493 Если (GetRootMotionParams())
495   Записывает в GetRootMotionParams()->bRootMotionsDirty значение true
```

<a id="sym-1478000"></a>

## UMovieSceneSkeletalAnimationSection::SetStartFrame

Source/Runtime/MovieSceneTracks/Private/Sections/MovieSceneSkeletalAnimationSection.cpp, строка 498 · function

```
void UMovieSceneSkeletalAnimationSection::SetStartFrame(TRangeBound<FFrameNumber> NewStartFrame)
```

AST · строки 498–506

```
500 Вызывает UMovieSceneSection::SetStartFrame(NewStartFrame)
501 Если (GetRootMotionParams())
503   Записывает в GetRootMotionParams()->bRootMotionsDirty значение true
```

